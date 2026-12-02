//! O Windows Shell (recurso `shell`): a miniatura que o Explorer mostra
//! (Office, PDF, vídeo, a capa de uma música) e abrir um arquivo no programa
//! padrão.
//!
//! Cada chamada roda numa thread STA própria (o que os extratores de
//! miniatura esperam) e bloqueia até terminar: chame fora da thread da
//! interface. [`open_external`] só abre arquivos locais com extensão da
//! lista [`OPEN_ALLOWED`] (documentos e mídia; nunca executáveis, scripts,
//! atalhos ou páginas), recusa caminhos de rede (`\\servidor\...`), URIs e
//! caminhos relativos.

use std::os::windows::ffi::OsStrExt as _;
use std::path::{Component, Path, PathBuf, Prefix};
use std::sync::Arc;

use windows::Win32::Foundation::SIZE;
use windows::Win32::Graphics::Gdi::{
    BI_RGB, BITMAP, BITMAPINFO, BITMAPINFOHEADER, CreateCompatibleDC, DIB_RGB_COLORS, DeleteDC,
    DeleteObject, GetDIBits, GetObjectW, HBITMAP, HGDIOBJ,
};
use windows::Win32::System::Com::{COINIT_APARTMENTTHREADED, CoInitializeEx, CoUninitialize};
use windows::Win32::UI::Shell::{
    IShellItemImageFactory, SEE_MASK_NOASYNC, SHCreateItemFromParsingName, SHELLEXECUTEINFOW,
    SIIGBF, SIIGBF_BIGGERSIZEOK, SIIGBF_ICONONLY, SIIGBF_THUMBNAILONLY, ShellExecuteExW,
};
use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;
use windows::core::{PCWSTR, w};

use crate::kit::RenderImage;

/// Extensões que [`open_external`] aceita (minúsculas, sem ponto).
pub const OPEN_ALLOWED: &[&str] = &[
    // Documentos.
    "pdf", "doc", "docx", "xls", "xlsx", "ppt", "pptx", "odt", "ods", "odp", "rtf", "txt", "csv",
    "epub", // Imagens.
    "jpg", "jpeg", "png", "gif", "webp", "heic", "heif", "avif", "bmp", "tif", "tiff",
    // Vídeo.
    "mp4", "mov", "m4v", "mkv", "webm", "avi", "wmv", "3gp", "ogv", // Áudio.
    "mp3", "m4a", "aac", "ogg", "oga", "opus", "wav", "flac", "wma", // Pacotes.
    "zip", "7z", "rar",
];

/// Por que não saiu miniatura ou o arquivo não abriu.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ShellError {
    /// Caminho de rede, URI, relativo, inexistente ou que não é arquivo.
    Path,
    /// Extensão fora de [`OPEN_ALLOWED`].
    NotAllowed,
    /// O Windows não tem miniatura (nem ícone) para o arquivo.
    NoThumbnail,
    /// O Windows não abriu o arquivo (sem programa associado, por exemplo).
    Failed,
}

impl std::fmt::Display for ShellError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Path => "caminho recusado",
            Self::NotAllowed => "tipo de arquivo não permitido",
            Self::NoThumbnail => "sem miniatura",
            Self::Failed => "o Windows não abriu o arquivo",
        })
    }
}

impl std::error::Error for ShellError {}

/// A miniatura em BGRA.
#[derive(Clone)]
pub struct Thumbnail {
    pub image: Arc<RenderImage>,
    pub width: u32,
    pub height: u32,
    /// `true`: é o ícone do tipo de arquivo, não uma prévia do conteúdo.
    pub is_icon: bool,
}

/// Se `path` passa nas regras de [`open_external`] (sem abrir nada).
pub fn can_open(path: &Path) -> bool {
    check(path, true).is_ok()
}

/// Abre `path` no programa padrão do Windows.
pub fn open_external(path: &Path) -> Result<(), ShellError> {
    let path = check(path, true)?;
    sta(move || {
        let wide = wide(&path);
        // `SEE_MASK_NOASYNC`: a thread STA termina logo depois; o Shell
        // conclui a ativação (DDE, COM, apps empacotados) antes de voltar.
        let mut info = SHELLEXECUTEINFOW {
            cbSize: std::mem::size_of::<SHELLEXECUTEINFOW>() as u32,
            fMask: SEE_MASK_NOASYNC,
            lpVerb: w!("open"),
            lpFile: PCWSTR(wide.as_ptr()),
            nShow: SW_SHOWNORMAL.0,
            ..Default::default()
        };
        unsafe { ShellExecuteExW(&mut info) }.map_err(|_| ShellError::Failed)
    })
}

/// A miniatura de `path` com o maior lado perto de `size` pixels. Sem
/// prévia do conteúdo, `icon_fallback` decide se volta o ícone do tipo.
pub fn thumbnail(path: &Path, size: u32, icon_fallback: bool) -> Result<Thumbnail, ShellError> {
    let path = check(path, false)?;
    let size = size.clamp(16, 1024) as i32;
    sta(move || unsafe {
        let wide = wide(&path);
        let factory: IShellItemImageFactory =
            SHCreateItemFromParsingName(PCWSTR(wide.as_ptr()), None)
                .map_err(|_| ShellError::Path)?;
        let get = |flags: SIIGBF| factory.GetImage(SIZE { cx: size, cy: size }, flags);
        let (bitmap, is_icon) = match get(SIIGBF_THUMBNAILONLY | SIIGBF_BIGGERSIZEOK) {
            Ok(bitmap) => (bitmap, false),
            Err(_) if icon_fallback => (
                get(SIIGBF_ICONONLY).map_err(|_| ShellError::NoThumbnail)?,
                true,
            ),
            Err(_) => return Err(ShellError::NoThumbnail),
        };
        let pixels = read_bitmap(bitmap);
        let _ = DeleteObject(HGDIOBJ(bitmap.0));
        let (width, height, pixels) = pixels.ok_or(ShellError::NoThumbnail)?;
        let buffer =
            image::RgbaImage::from_raw(width, height, pixels).ok_or(ShellError::NoThumbnail)?;
        Ok(Thumbnail {
            image: Arc::new(RenderImage::new([image::Frame::new(buffer)])),
            width,
            height,
            is_icon,
        })
    })
}

/// O maior lado aceito de um bitmap do Shell (as miniaturas pedem até 1024).
const MAX_BITMAP_SIDE: i32 = 8192;

/// Os pixels do HBITMAP de 32 bits (alfa pré-multiplicado) em BGRA comum.
unsafe fn read_bitmap(bitmap: HBITMAP) -> Option<(u32, u32, Vec<u8>)> {
    unsafe {
        let mut info = BITMAP::default();
        let read = GetObjectW(
            HGDIOBJ(bitmap.0),
            std::mem::size_of::<BITMAP>() as i32,
            Some(&mut info as *mut BITMAP as *mut _),
        );
        // `SIIGBF_BIGGERSIZEOK` deixa o extrator devolver um bitmap maior que
        // o pedido: o teto mantém as contas dentro dos tipos.
        if read == 0
            || !(1..=MAX_BITMAP_SIDE).contains(&info.bmWidth)
            || !(1..=MAX_BITMAP_SIDE).contains(&info.bmHeight.saturating_abs())
        {
            return None;
        }
        let (width, height) = (info.bmWidth as u32, info.bmHeight.unsigned_abs());
        let mut header = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: width as i32,
                // Negativo: linhas de cima para baixo.
                biHeight: -(height as i32),
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB.0,
                ..Default::default()
            },
            ..Default::default()
        };
        let mut pixels = vec![0u8; width as usize * height as usize * 4];
        let dc = CreateCompatibleDC(None);
        if dc.is_invalid() {
            return None;
        }
        let lines = GetDIBits(
            dc,
            bitmap,
            0,
            height,
            Some(pixels.as_mut_ptr() as *mut _),
            &mut header,
            DIB_RGB_COLORS,
        );
        let _ = DeleteDC(dc);
        if lines == 0 {
            return None;
        }
        let opaque = pixels.as_chunks::<4>().0.iter().all(|p| p[3] == 0);
        for pixel in pixels.as_chunks_mut::<4>().0 {
            if opaque {
                // Bitmap sem alfa (o canal vem zerado): opaco.
                pixel[3] = 255;
            } else if pixel[3] != 0 && pixel[3] != 255 {
                let a = pixel[3] as u32;
                for c in &mut pixel[..3] {
                    *c = ((*c as u32 * 255 + a / 2) / a).min(255) as u8;
                }
            }
        }
        Some((width, height, pixels))
    }
}

/// Recusa caminhos de rede, URIs, relativos e o que não é arquivo; com
/// `allowlist`, também a extensão fora de [`OPEN_ALLOWED`].
fn check(path: &Path, allowlist: bool) -> Result<PathBuf, ShellError> {
    let text = path.to_string_lossy();
    if text.contains("://") || text.starts_with(r"\\") || text.starts_with("//") {
        return Err(ShellError::Path);
    }
    match path.components().next() {
        Some(Component::Prefix(prefix)) if matches!(prefix.kind(), Prefix::Disk(_)) => {}
        _ => return Err(ShellError::Path),
    }
    // Dois-pontos só o da unidade: `a.exe:.pdf` é um fluxo alternativo do
    // NTFS, com a extensão do fluxo, não a do arquivo.
    if text.get(2..).is_some_and(|rest| rest.contains(':')) {
        return Err(ShellError::Path);
    }
    if !path.is_absolute() {
        return Err(ShellError::Path);
    }
    // Um link no próprio arquivo não é seguido (nem para olhar): o destino
    // pode estar na rede, e só olhar já abriria a conexão.
    match std::fs::symlink_metadata(path) {
        Ok(meta) if meta.is_file() && !meta.file_type().is_symlink() => {}
        _ => return Err(ShellError::Path),
    }
    // O caminho resolvido (links simbólicos, junções, `..`) passa pelas
    // mesmas regras: um `.pdf` que aponta para um `.exe` não abre.
    let resolved = std::fs::canonicalize(path).map_err(|_| ShellError::Path)?;
    let resolved_text = resolved.to_string_lossy();
    let resolved_text = match resolved_text.strip_prefix(r"\\?\") {
        Some(rest) if !rest.starts_with(r"UNC\") => rest.to_string(),
        Some(_) => return Err(ShellError::Path),
        None if resolved_text.starts_with(r"\\") => return Err(ShellError::Path),
        None => resolved_text.into_owned(),
    };
    if allowlist {
        for candidate in [path, Path::new(&resolved_text)] {
            let extension = candidate
                .extension()
                .and_then(|e| e.to_str())
                .map(str::to_ascii_lowercase)
                .unwrap_or_default();
            if !OPEN_ALLOWED.contains(&extension.as_str()) {
                return Err(ShellError::NotAllowed);
            }
        }
    }
    // O resolvido, com `\` (o Shell não aceita `/` no nome de análise).
    Ok(PathBuf::from(resolved_text))
}

/// Roda `f` numa thread com o COM em apartamento único e espera.
fn sta<T: Send + 'static>(
    f: impl FnOnce() -> Result<T, ShellError> + Send + 'static,
) -> Result<T, ShellError> {
    std::thread::Builder::new()
        .name("coss-shell".into())
        .spawn(move || {
            let init = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) }.is_ok();
            let result = f();
            if init {
                unsafe { CoUninitialize() };
            }
            result
        })
        .map_err(|_| ShellError::Failed)?
        .join()
        .unwrap_or(Err(ShellError::Failed))
}

fn wide(path: &Path) -> Vec<u16> {
    path.as_os_str().encode_wide().chain(Some(0)).collect()
}

/// O que o Windows sabe de um vídeo sem abri-lo: a duração e o tamanho do
/// quadro (as propriedades que o Explorer mostra).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct VideoInfo {
    pub duration: std::time::Duration,
    pub width: u32,
    pub height: u32,
}

/// A duração e o tamanho de `path` pelas propriedades do Shell
/// (`System.Media.Duration`, `System.Video.FrameWidth`/`FrameHeight`).
/// Sem alguma delas, `None`.
pub fn video_info(path: &Path) -> Option<VideoInfo> {
    use windows::Win32::Foundation::PROPERTYKEY;
    use windows::Win32::System::Com::StructuredStorage::{
        PropVariantToUInt32, PropVariantToUInt64,
    };
    use windows::Win32::UI::Shell::PropertiesSystem::{
        GPS_DEFAULT, IPropertyStore, SHGetPropertyStoreFromParsingName,
    };
    use windows::core::GUID;
    // {64440490-4C8B-11D1-8B70-080036B11A03}: propriedades de mídia;
    // {64440491-…}: de vídeo.
    const MEDIA: GUID = GUID::from_u128(0x64440490_4c8b_11d1_8b70_080036b11a03);
    const VIDEO: GUID = GUID::from_u128(0x64440491_4c8b_11d1_8b70_080036b11a03);
    let duration_key = PROPERTYKEY {
        fmtid: MEDIA,
        pid: 3,
    };
    let width_key = PROPERTYKEY {
        fmtid: VIDEO,
        pid: 3,
    };
    let height_key = PROPERTYKEY {
        fmtid: VIDEO,
        pid: 4,
    };
    let path = check(path, false).ok()?;
    sta(move || unsafe {
        let wide = wide(&path);
        let fail = |_| ShellError::NoThumbnail;
        let store: IPropertyStore =
            SHGetPropertyStoreFromParsingName(PCWSTR(wide.as_ptr()), None, GPS_DEFAULT)
                .map_err(fail)?;
        let duration =
            PropVariantToUInt64(&store.GetValue(&duration_key).map_err(fail)?).map_err(fail)?;
        let width =
            PropVariantToUInt32(&store.GetValue(&width_key).map_err(fail)?).map_err(fail)?;
        let height =
            PropVariantToUInt32(&store.GetValue(&height_key).map_err(fail)?).map_err(fail)?;
        if width == 0 || height == 0 {
            return Err(ShellError::NoThumbnail);
        }
        Ok(VideoInfo {
            // Em unidades de 100 ns.
            duration: std::time::Duration::from_nanos(duration.saturating_mul(100)),
            width,
            height,
        })
    })
    .ok()
}
