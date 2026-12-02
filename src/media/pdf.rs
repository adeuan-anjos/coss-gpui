//! PDF pelo PDFium (recurso `pdfium`): abrir, contar páginas e desenhar uma
//! página ou um recorte dela numa imagem, fora da thread da interface.
//!
//! A DLL não entra no binário nem é baixada pelo build: `tools/dev.ps1 pdfium`
//! baixa a versão fixada (SHA-256 conferido) e o app a distribui ao lado do
//! executável. [`PdfDocument::open`] a carrega da pasta do executável
//! (`LoadLibraryExW` com `LOAD_LIBRARY_SEARCH_APPLICATION_DIR`, sem a busca
//! no PATH) ou do caminho dado.
//!
//! O PDFium não é seguro entre threads: cada documento tem a própria thread
//! e toda chamada à biblioteca passa por uma trava global. O arquivo é lido
//! por blocos (`FPDF_LoadCustomDocument`), sem carregá-lo inteiro na memória.
//! A imagem sai em BGRA, o formato do [`RenderImage`] do GPUI; o bitmap do
//! PDFium é liberado logo após a cópia. As imagens desenhadas ficam no
//! [`PageCache`] da interface, que as tira do atlas ao sair.

use std::collections::VecDeque;
use std::ffi::{c_int, c_ulong, c_void};
use std::fs::File;
use std::os::windows::ffi::OsStrExt as _;
use std::os::windows::fs::FileExt as _;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock, mpsc};

use windows::Win32::Foundation::FreeLibrary;
use windows::Win32::System::LibraryLoader::{
    GetProcAddress, LOAD_LIBRARY_SEARCH_APPLICATION_DIR, LOAD_LIBRARY_SEARCH_DLL_LOAD_DIR,
    LOAD_LIBRARY_SEARCH_SYSTEM32, LoadLibraryExW,
};
use windows::core::{PCSTR, PCWSTR};

use crate::kit::{RenderImage, Window};

/// Maior lado de uma imagem desenhada, em pixels. Acima disso, desenhe um
/// recorte ([`PdfDocument::render`] com `region`).
pub const MAX_SIDE: u32 = 8192;

/// Por que o PDF não abriu ou a página não saiu.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PdfError {
    /// A DLL do PDFium não carregou (ausente ou incompatível).
    Library(String),
    /// O arquivo não abriu (não existe, sem permissão).
    File,
    /// Não é um PDF ou está corrompido.
    Format,
    /// Protegido por senha.
    Password,
    /// Recurso de segurança do PDF não suportado.
    Security,
    /// A página não existe ou não desenhou.
    Page,
    /// A thread do documento terminou.
    Closed,
}

impl std::fmt::Display for PdfError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Library(why) => write!(f, "PDFium indisponível: {why}"),
            Self::File => f.write_str("o arquivo não abriu"),
            Self::Format => f.write_str("não é um PDF válido"),
            Self::Password => f.write_str("PDF protegido por senha"),
            Self::Security => f.write_str("segurança do PDF não suportada"),
            Self::Page => f.write_str("a página não foi desenhada"),
            Self::Closed => f.write_str("o documento foi fechado"),
        }
    }
}

impl std::error::Error for PdfError {}

/// O documento aberto.
#[derive(Clone, Debug)]
pub struct PdfInfo {
    /// Tamanho de cada página em pontos (1/72 pol.), já com a rotação.
    pub pages: Vec<(f32, f32)>,
}

/// Uma página (ou recorte) desenhada.
#[derive(Clone)]
pub struct PdfRender {
    pub page: usize,
    pub image: Arc<RenderImage>,
    /// Tamanho da imagem em pixels.
    pub width: u32,
    pub height: u32,
    /// O recorte pedido (`None`: a página inteira).
    pub region: Option<Region>,
}

/// Recorte de uma página, em pixels da página desenhada em `scale`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Region {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
}

type Reply<T> = async_channel::Sender<Result<T, PdfError>>;

enum Request {
    Render {
        page: usize,
        scale: f32,
        region: Option<Region>,
        reply: Reply<PdfRender>,
    },
}

/// Um PDF aberto. Soltar fecha o documento e encerra a thread dele.
pub struct PdfDocument {
    info: PdfInfo,
    requests: mpsc::Sender<Request>,
}

impl PdfDocument {
    /// Abre `path` numa thread nova. `library`: o caminho da `pdfium.dll`;
    /// `None` procura só na pasta do executável.
    pub async fn open(path: PathBuf, library: Option<PathBuf>) -> Result<Self, PdfError> {
        let (opened, opened_rx) = async_channel::bounded(1);
        let (requests, requests_rx) = mpsc::channel();
        std::thread::Builder::new()
            .name("coss-pdfium".into())
            .spawn(move || worker(path, library, opened, requests_rx))
            .map_err(|_| PdfError::Closed)?;
        let info = opened_rx.recv().await.map_err(|_| PdfError::Closed)??;
        Ok(Self { info, requests })
    }

    pub fn info(&self) -> &PdfInfo {
        &self.info
    }

    pub fn page_count(&self) -> usize {
        self.info.pages.len()
    }

    /// Desenha a página `page` com `scale` pixels por ponto (o recorte
    /// `region`, ou a página inteira limitada a [`MAX_SIDE`]).
    pub async fn render(
        &self,
        page: usize,
        scale: f32,
        region: Option<Region>,
    ) -> Result<PdfRender, PdfError> {
        let (reply, reply_rx) = async_channel::bounded(1);
        self.requests
            .send(Request::Render {
                page,
                scale,
                region,
                reply,
            })
            .map_err(|_| PdfError::Closed)?;
        reply_rx.recv().await.map_err(|_| PdfError::Closed)?
    }

    /// A escala em que a página `page` cabe em `width` × `height` pixels.
    pub fn fit_scale(&self, page: usize, width: f32, height: f32) -> f32 {
        let Some(&(w, h)) = self.info.pages.get(page) else {
            return 1.;
        };
        (width / w.max(1.)).min(height / h.max(1.)).max(0.01)
    }
}

/// Página, largura em pixels e recorte: outra escala ou outro recorte é
/// outra imagem.
type Key = (usize, u32, Option<(i32, i32, u32, u32)>);

fn key(page: usize, width: u32, region: Option<Region>) -> Key {
    (page, width, region.map(|r| (r.x, r.y, r.width, r.height)))
}

/// As últimas páginas desenhadas, do lado da interface. Ao passar da
/// capacidade, a mais antiga sai do atlas da janela.
pub struct PageCache {
    capacity: usize,
    entries: VecDeque<(Key, PdfRender)>,
}

impl PageCache {
    pub fn new(capacity: usize) -> Self {
        Self {
            capacity: capacity.max(1),
            entries: VecDeque::new(),
        }
    }

    /// A chave inclui a largura em pixels e o recorte: outra escala ou outro
    /// recorte é outra imagem.
    pub fn get(&mut self, page: usize, width: u32, region: Option<Region>) -> Option<PdfRender> {
        let wanted = key(page, width, region);
        let at = self.entries.iter().position(|(k, _)| *k == wanted)?;
        let entry = self.entries.remove(at)?;
        let render = entry.1.clone();
        self.entries.push_back(entry);
        Some(render)
    }

    pub fn insert(&mut self, render: PdfRender, window: &mut Window) {
        let key = key(render.page, render.width, render.region);
        if let Some(at) = self.entries.iter().position(|(k, _)| *k == key)
            && let Some((_, old)) = self.entries.remove(at)
        {
            let _ = window.drop_image(old.image);
        }
        self.entries.push_back((key, render));
        while self.entries.len() > self.capacity {
            if let Some((_, old)) = self.entries.pop_front() {
                let _ = window.drop_image(old.image);
            }
        }
    }

    /// Tira tudo do atlas (ao fechar o visualizador).
    pub fn clear(&mut self, window: &mut Window) {
        for (_, render) in self.entries.drain(..) {
            let _ = window.drop_image(render.image);
        }
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

// ---------------------------------------------------------------------------
// A biblioteca.

type Doc = *mut c_void;
type Page = *mut c_void;
type Bitmap = *mut c_void;

#[repr(C)]
struct FileAccess {
    len: c_ulong,
    get_block: unsafe extern "C" fn(*mut c_void, c_ulong, *mut u8, c_ulong) -> c_int,
    param: *mut c_void,
}

#[repr(C)]
#[derive(Default)]
struct SizeF {
    width: f32,
    height: f32,
}

struct Library {
    load_custom_document: unsafe extern "C" fn(*mut FileAccess, *const u8) -> Doc,
    get_last_error: unsafe extern "C" fn() -> c_ulong,
    get_page_count: unsafe extern "C" fn(Doc) -> c_int,
    get_page_size: unsafe extern "C" fn(Doc, c_int, *mut SizeF) -> c_int,
    load_page: unsafe extern "C" fn(Doc, c_int) -> Page,
    close_page: unsafe extern "C" fn(Page),
    close_document: unsafe extern "C" fn(Doc),
    bitmap_create: unsafe extern "C" fn(c_int, c_int, c_int) -> Bitmap,
    bitmap_fill: unsafe extern "C" fn(Bitmap, c_int, c_int, c_int, c_int, u32) -> c_int,
    bitmap_buffer: unsafe extern "C" fn(Bitmap) -> *mut u8,
    bitmap_stride: unsafe extern "C" fn(Bitmap) -> c_int,
    bitmap_destroy: unsafe extern "C" fn(Bitmap),
    render_page: unsafe extern "C" fn(Bitmap, Page, c_int, c_int, c_int, c_int, c_int, c_int),
}

// Ponteiros de função de uma DLL que nunca é descarregada.
unsafe impl Send for Library {}
unsafe impl Sync for Library {}

/// A biblioteca carregada (uma vez por processo) e a trava das chamadas.
/// Só o sucesso fica guardado: depois de uma falha (DLL ausente), a próxima
/// abertura tenta de novo, com o caminho que ela trouxer.
static LIBRARY: OnceLock<Library> = OnceLock::new();
static LOADING: Mutex<()> = Mutex::new(());
static CALLS: Mutex<()> = Mutex::new(());

fn library(path: Option<&Path>) -> Result<&'static Library, PdfError> {
    if let Some(library) = LIBRARY.get() {
        return Ok(library);
    }
    let _loading = LOADING.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(library) = LIBRARY.get() {
        return Ok(library);
    }
    let loaded = unsafe { load_library(path) }.map_err(PdfError::Library)?;
    Ok(LIBRARY.get_or_init(|| loaded))
}

unsafe fn load_library(path: Option<&Path>) -> Result<Library, String> {
    let (name, flags) = match path {
        // `LOAD_LIBRARY_SEARCH_DLL_LOAD_DIR` exige um caminho absoluto.
        Some(path) => (
            std::path::absolute(path)
                .map_err(|e| format!("caminho do pdfium.dll inválido ({e})"))?
                .into_os_string(),
            LOAD_LIBRARY_SEARCH_DLL_LOAD_DIR | LOAD_LIBRARY_SEARCH_SYSTEM32,
        ),
        None => (
            "pdfium.dll".into(),
            LOAD_LIBRARY_SEARCH_APPLICATION_DIR | LOAD_LIBRARY_SEARCH_SYSTEM32,
        ),
    };
    let wide: Vec<u16> = name.encode_wide().chain(Some(0)).collect();
    let module = unsafe { LoadLibraryExW(PCWSTR(wide.as_ptr()), None, flags) }
        .map_err(|e| format!("pdfium.dll não carregou ({e})"))?;
    let symbol = |name: &'static [u8]| -> Result<unsafe extern "system" fn() -> isize, String> {
        unsafe { GetProcAddress(module, PCSTR(name.as_ptr())) }.ok_or_else(|| {
            format!(
                "símbolo {} ausente",
                String::from_utf8_lossy(&name[..name.len() - 1])
            )
        })
    };
    macro_rules! load {
        ($name:literal) => {
            unsafe { function(symbol(concat!($name, "\0").as_bytes())?) }
        };
    }
    let symbols = || -> Result<(unsafe extern "C" fn(), Library), String> {
        let init: unsafe extern "C" fn() = load!("FPDF_InitLibrary");
        let library = Library {
            load_custom_document: load!("FPDF_LoadCustomDocument"),
            get_last_error: load!("FPDF_GetLastError"),
            get_page_count: load!("FPDF_GetPageCount"),
            get_page_size: load!("FPDF_GetPageSizeByIndexF"),
            load_page: load!("FPDF_LoadPage"),
            close_page: load!("FPDF_ClosePage"),
            close_document: load!("FPDF_CloseDocument"),
            bitmap_create: load!("FPDFBitmap_Create"),
            bitmap_fill: load!("FPDFBitmap_FillRect"),
            bitmap_buffer: load!("FPDFBitmap_GetBuffer"),
            bitmap_stride: load!("FPDFBitmap_GetStride"),
            bitmap_destroy: load!("FPDFBitmap_Destroy"),
            render_page: load!("FPDF_RenderPageBitmap"),
        };
        Ok((init, library))
    };
    // Uma DLL sem algum símbolo (outra versão) é descarregada.
    let (init, library) = symbols().inspect_err(|_| {
        let _ = unsafe { FreeLibrary(module) };
    })?;
    unsafe { init() };
    Ok(library)
}

/// O símbolo como o tipo de função do campo (todos do tamanho de um ponteiro).
unsafe fn function<T>(symbol: unsafe extern "system" fn() -> isize) -> T {
    assert_eq!(std::mem::size_of::<T>(), std::mem::size_of_val(&symbol));
    unsafe { std::mem::transmute_copy::<unsafe extern "system" fn() -> isize, T>(&symbol) }
}

unsafe extern "C" fn read_block(
    param: *mut c_void,
    position: c_ulong,
    buffer: *mut u8,
    size: c_ulong,
) -> c_int {
    if size == 0 {
        return 1;
    }
    if buffer.is_null() || param.is_null() {
        return 0;
    }
    let file = unsafe { &*(param as *const File) };
    let buffer = unsafe { std::slice::from_raw_parts_mut(buffer, size as usize) };
    let mut done = 0;
    while done < buffer.len() {
        match file.seek_read(&mut buffer[done..], position as u64 + done as u64) {
            Ok(0) | Err(_) => return 0,
            Ok(n) => done += n,
        }
    }
    1
}

/// Códigos do `FPDF_GetLastError`.
fn open_error(code: c_ulong) -> PdfError {
    match code {
        2 => PdfError::File,
        4 => PdfError::Password,
        5 => PdfError::Security,
        _ => PdfError::Format,
    }
}

fn worker(
    path: PathBuf,
    library_path: Option<PathBuf>,
    opened: Reply<PdfInfo>,
    requests: mpsc::Receiver<Request>,
) {
    let library = match library(library_path.as_deref()) {
        Ok(library) => library,
        Err(error) => {
            let _ = opened.send_blocking(Err(error));
            return;
        }
    };
    let Ok(file) = File::open(&path) else {
        let _ = opened.send_blocking(Err(PdfError::File));
        return;
    };
    let len = file.metadata().map(|m| m.len()).unwrap_or(0);
    if len == 0 || len > c_ulong::MAX as u64 {
        let _ = opened.send_blocking(Err(if len == 0 {
            PdfError::Format
        } else {
            PdfError::File
        }));
        return;
    }
    // O `FileAccess` e o arquivo vivem até o documento fechar.
    let file = Box::new(file);
    let mut access = Box::new(FileAccess {
        len: len as c_ulong,
        get_block: read_block,
        param: &*file as *const File as *mut c_void,
    });
    let (doc, info) = {
        let _lock = CALLS.lock().unwrap_or_else(|e| e.into_inner());
        let doc = unsafe { (library.load_custom_document)(&mut *access, std::ptr::null()) };
        if doc.is_null() {
            let code = unsafe { (library.get_last_error)() };
            drop(_lock);
            let _ = opened.send_blocking(Err(open_error(code)));
            return;
        }
        let count = unsafe { (library.get_page_count)(doc) }.max(0);
        let pages = (0..count)
            .map(|i| {
                let mut size = SizeF::default();
                unsafe { (library.get_page_size)(doc, i, &mut size) };
                (size.width, size.height)
            })
            .collect();
        (doc, PdfInfo { pages })
    };
    let pages = info.pages.clone();
    if opened.send_blocking(Ok(info)).is_ok() {
        while let Ok(request) = requests.recv() {
            match request {
                Request::Render {
                    page,
                    scale,
                    region,
                    reply,
                } => {
                    // Quem pediu desistiu (trocou de página, fechou): não rasteriza.
                    if reply.is_closed() {
                        continue;
                    }
                    let result = render(library, doc, &pages, page, scale, region);
                    let _ = reply.send_blocking(result);
                }
            }
        }
    }
    let _lock = CALLS.lock().unwrap_or_else(|e| e.into_inner());
    unsafe { (library.close_document)(doc) };
    drop(access);
    drop(file);
}

fn render(
    library: &Library,
    doc: Doc,
    pages: &[(f32, f32)],
    index: usize,
    scale: f32,
    region: Option<Region>,
) -> Result<PdfRender, PdfError> {
    let &(w, h) = pages.get(index).ok_or(PdfError::Page)?;
    let mut scale = scale.max(0.01);
    if region.is_none() {
        // A página inteira não passa de MAX_SIDE.
        scale = scale.min(MAX_SIDE as f32 / w.max(h).max(1.));
    }
    let full_w = (w * scale).round().max(1.) as i32;
    let full_h = (h * scale).round().max(1.) as i32;
    let requested = region;
    let region = region.unwrap_or(Region {
        x: 0,
        y: 0,
        width: full_w as u32,
        height: full_h as u32,
    });
    // O recorte começa dentro da página (sem negativos a negar no FFI).
    let region = Region {
        x: region.x.clamp(0, full_w),
        y: region.y.clamp(0, full_h),
        ..region
    };
    let width = region.width.clamp(1, MAX_SIDE);
    let height = region.height.clamp(1, MAX_SIDE);
    let mut pixels = vec![0u8; width as usize * height as usize * 4];
    {
        let _lock = CALLS.lock().unwrap_or_else(|e| e.into_inner());
        let page = unsafe { (library.load_page)(doc, index as c_int) };
        if page.is_null() {
            return Err(PdfError::Page);
        }
        let bitmap = unsafe { (library.bitmap_create)(width as c_int, height as c_int, 0) };
        if bitmap.is_null() {
            unsafe { (library.close_page)(page) };
            return Err(PdfError::Page);
        }
        unsafe {
            (library.bitmap_fill)(bitmap, 0, 0, width as c_int, height as c_int, 0xFFFF_FFFF);
            // FPDF_ANNOT: os campos e notas como o leitor os mostra.
            (library.render_page)(bitmap, page, -region.x, -region.y, full_w, full_h, 0, 0x01);
            let stride = (library.bitmap_stride)(bitmap).max(0) as usize;
            let buffer = (library.bitmap_buffer)(bitmap);
            let row = width as usize * 4;
            if buffer.is_null() || stride < row {
                (library.bitmap_destroy)(bitmap);
                (library.close_page)(page);
                return Err(PdfError::Page);
            }
            for y in 0..height as usize {
                let source = std::slice::from_raw_parts(buffer.add(y * stride), row);
                pixels[y * row..(y + 1) * row].copy_from_slice(source);
            }
            (library.bitmap_destroy)(bitmap);
            (library.close_page)(page);
        }
    }
    // BGRx do PDFium: o quarto byte vira alfa opaco (o GPUI lê BGRA).
    for pixel in pixels.as_chunks_mut::<4>().0 {
        pixel[3] = 255;
    }
    let buffer = image::RgbaImage::from_raw(width, height, pixels).ok_or(PdfError::Page)?;
    Ok(PdfRender {
        page: index,
        image: Arc::new(RenderImage::new([image::Frame::new(buffer)])),
        width,
        height,
        region: requested,
    })
}
