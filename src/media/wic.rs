//! Imagens pelo WIC (recurso `wic`): HEIC/HEIF, AVIF e o que mais o Windows
//! decodificar, já na orientação da foto e reduzidas a um lado máximo, para
//! uma foto de 48 MP não subir inteira para a placa de vídeo.
//!
//! PNG, JPEG, BMP, GIF e WebP o GPUI já decodifica sozinho (`img(caminho)`,
//! com a orientação EXIF e os quadros dos animados); [`is_animated`] diz
//! quando deixar com ele, porque o WIC entrega só o primeiro quadro.
//!
//! [`decode`] bloqueia: chame fora da thread da interface (o executor de
//! fundo do GPUI). Inicia o COM da thread em modo multithread se ainda não
//! estiver iniciado.

use std::io::Read as _;
use std::os::windows::ffi::OsStrExt as _;
use std::path::Path;
use std::sync::Arc;

use windows::Win32::Foundation::GENERIC_READ;
use windows::Win32::Graphics::Imaging::{
    CLSID_WICImagingFactory, GUID_ContainerFormatGif, GUID_ContainerFormatHeif,
    GUID_WICPixelFormat32bppBGRA, IWICBitmapSource, IWICImagingFactory, WICBitmapDitherTypeNone,
    WICBitmapInterpolationModeHighQualityCubic, WICBitmapPaletteTypeCustom,
    WICDecodeMetadataCacheOnDemand,
};
use windows::Win32::System::Com::StructuredStorage::PROPVARIANT;
use windows::Win32::System::Com::{
    CLSCTX_INPROC_SERVER, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx, CoUninitialize,
};
use windows::core::{HRESULT, Interface as _, PCWSTR, w};

use crate::kit::RenderImage;

/// Por que a imagem não abriu.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ImageError {
    /// O arquivo não abriu.
    File,
    /// O formato existe, mas o Windows não tem o decodificador (HEIC sem a
    /// extensão HEVC, por exemplo): ofereça abrir no programa padrão.
    CodecMissing,
    /// Não é uma imagem, ou está corrompida.
    Format,
}

impl std::fmt::Display for ImageError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::File => "o arquivo não abriu",
            Self::CodecMissing => "o Windows não tem o decodificador deste formato",
            Self::Format => "não é uma imagem válida",
        })
    }
}

impl std::error::Error for ImageError {}

/// A imagem decodificada.
#[derive(Clone)]
pub struct StillImage {
    pub image: Arc<RenderImage>,
    /// Tamanho da imagem entregue (depois da orientação e da redução).
    pub width: u32,
    pub height: u32,
    /// Tamanho original, já na orientação da foto.
    pub original: (u32, u32),
    /// A orientação EXIF lida (1 a 8; 1 sem marca).
    pub orientation: u16,
}

/// Se o arquivo é animado (GIF com mais de um quadro ou WebP com `ANIM`):
/// nesse caso use `img(caminho)` do GPUI, que toca os quadros.
pub fn is_animated(path: &Path) -> bool {
    let mut head = [0u8; 21];
    let Ok(mut file) = std::fs::File::open(path) else {
        return false;
    };
    if file.read_exact(&mut head).is_err() {
        return false;
    }
    if &head[..4] == b"RIFF" && &head[8..16] == b"WEBPVP8X" {
        return head[20] & 0x02 != 0;
    }
    if &head[..4] == b"GIF8" {
        return gif_frames(path).is_some_and(|n| n > 1);
    }
    false
}

fn gif_frames(path: &Path) -> Option<u32> {
    let _com = Com::init();
    unsafe {
        let factory: IWICImagingFactory =
            CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER).ok()?;
        let wide = wide(path);
        let decoder = factory
            .CreateDecoderFromFilename(
                PCWSTR(wide.as_ptr()),
                None,
                GENERIC_READ,
                WICDecodeMetadataCacheOnDemand,
            )
            .ok()?;
        (decoder.GetContainerFormat().ok()? == GUID_ContainerFormatGif).then_some(())?;
        decoder.GetFrameCount().ok()
    }
}

/// Decodifica o primeiro quadro de `path` em BGRA, na orientação da foto e
/// com o maior lado até `max_side` pixels.
pub fn decode(path: &Path, max_side: u32) -> Result<StillImage, ImageError> {
    let _com = Com::init();
    unsafe { decode_inner(path, max_side.max(1)) }.map_err(|error| match classify(error) {
        // Sem decodificador: só é "falta o codec" se o arquivo for mesmo
        // de um formato de imagem conhecido; senão, não é imagem.
        ImageError::CodecMissing if !known_container(path) => ImageError::Format,
        other => other,
    })
}

/// HEIF/HEIC/AVIF (caixa `ftyp` com a marca) ou JPEG XL, pela assinatura.
fn known_container(path: &Path) -> bool {
    let mut head = [0u8; 12];
    let Ok(mut file) = std::fs::File::open(path) else {
        return false;
    };
    if file.read_exact(&mut head).is_err() {
        return false;
    }
    let brands: [&[u8; 4]; 8] = [
        b"heic", b"heix", b"hevc", b"hevx", b"mif1", b"msf1", b"avif", b"avis",
    ];
    (&head[4..8] == b"ftyp" && brands.iter().any(|b| &head[8..12] == *b))
        || head[..2] == [0xFF, 0x0A]
        || head
            == [
                0, 0, 0, 0x0C, b'J', b'X', b'L', b' ', 0x0D, 0x0A, 0x87, 0x0A,
            ]
}

/// O maior lado que `decode` entrega, qualquer que seja o pedido.
pub const MAX_DECODE_SIDE: u32 = 16_384;

unsafe fn decode_inner(path: &Path, max_side: u32) -> windows::core::Result<StillImage> {
    unsafe {
        let factory: IWICImagingFactory =
            CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER)?;
        let wide = wide(path);
        let decoder = factory.CreateDecoderFromFilename(
            PCWSTR(wide.as_ptr()),
            None,
            GENERIC_READ,
            WICDecodeMetadataCacheOnDemand,
        )?;
        let frame = decoder.GetFrame(0)?;
        let (mut width, mut height) = (0u32, 0u32);
        frame.GetSize(&mut width, &mut height)?;
        // HEIF/AVIF: o codec já aplica a rotação do contêiner (`irot`/`imir`),
        // e a orientação EXIF guardada dentro é só informativa (ISO 23008-12);
        // aplicá-la giraria a foto duas vezes.
        let heif = decoder
            .GetContainerFormat()
            .is_ok_and(|format| format == GUID_ContainerFormatHeif);
        let orientation = if heif {
            1
        } else {
            frame
                .GetMetadataQueryReader()
                .ok()
                .and_then(|reader| {
                    let mut value = PROPVARIANT::default();
                    reader
                        .GetMetadataByName(w!("System.Photo.Orientation"), &mut value)
                        .ok()?;
                    u16::try_from(&value).ok()
                })
                .filter(|o| (1..=8).contains(o))
                .unwrap_or(1)
        };

        // Reduz primeiro (girar uma imagem menor custa menos memória). O teto
        // fixo mantém o tamanho do buffer e a linha dentro de `u32`.
        let max_side = max_side.clamp(1, MAX_DECODE_SIDE);
        let longest = width.max(height).max(1);
        let mut source: IWICBitmapSource = frame.cast()?;
        if longest > max_side {
            let ratio = max_side as f64 / longest as f64;
            let w = ((width as f64 * ratio).round() as u32).max(1);
            let h = ((height as f64 * ratio).round() as u32).max(1);
            let scaler = factory.CreateBitmapScaler()?;
            scaler.Initialize(&source, w, h, WICBitmapInterpolationModeHighQualityCubic)?;
            source = scaler.cast()?;
        }
        let converter = factory.CreateFormatConverter()?;
        converter.Initialize(
            &source,
            &GUID_WICPixelFormat32bppBGRA,
            WICBitmapDitherTypeNone,
            None,
            0.,
            WICBitmapPaletteTypeCustom,
        )?;
        let (mut out_w, mut out_h) = (0u32, 0u32);
        converter.GetSize(&mut out_w, &mut out_h)?;
        let invalid = || windows::core::Error::from(HRESULT(0x8898_2F07_u32 as i32));
        let stride = out_w.checked_mul(4).ok_or_else(invalid)?;
        let size = (stride as usize)
            .checked_mul(out_h as usize)
            .filter(|size| u32::try_from(*size).is_ok())
            .ok_or_else(invalid)?;
        let mut pixels = vec![0u8; size];
        converter.CopyPixels(std::ptr::null(), stride, &mut pixels)?;
        // O giro em memória: o `IWICBitmapFlipRotator` relê o JPEG por coluna
        // (161 s numa foto de 12 MP).
        let (pixels, out_w, out_h) = orient(pixels, out_w, out_h, orientation);
        let buffer = image::RgbaImage::from_raw(out_w, out_h, pixels)
            .ok_or_else(|| windows::core::Error::from(HRESULT(0x8898_2F07_u32 as i32)))?;
        let swapped = matches!(orientation, 5..=8);
        Ok(StillImage {
            image: Arc::new(RenderImage::new([image::Frame::new(buffer)])),
            width: out_w,
            height: out_h,
            original: if swapped {
                (height, width)
            } else {
                (width, height)
            },
            orientation,
        })
    }
}

/// Aplica a orientação EXIF (1 a 8) a pixels BGRA de `width` × `height`.
fn orient(pixels: Vec<u8>, width: u32, height: u32, orientation: u16) -> (Vec<u8>, u32, u32) {
    if !(2..=8).contains(&orientation) {
        return (pixels, width, height);
    }
    let (w, h) = (width as usize, height as usize);
    let swapped = orientation >= 5;
    let (out_w, out_h) = if swapped { (h, w) } else { (w, h) };
    let source = pixels.as_chunks::<4>().0;
    let mut out = vec![[0u8; 4]; w * h];
    for y in 0..h {
        for x in 0..w {
            // Onde o pixel (x, y) da imagem gravada vai parar na exibida.
            let (nx, ny) = match orientation {
                2 => (w - 1 - x, y),
                3 => (w - 1 - x, h - 1 - y),
                4 => (x, h - 1 - y),
                5 => (y, x),
                6 => (h - 1 - y, x),
                7 => (h - 1 - y, w - 1 - x),
                _ => (y, w - 1 - x),
            };
            out[ny * out_w + nx] = source[y * w + x];
        }
    }
    (out.into_flattened(), out_w as u32, out_h as u32)
}

fn classify(error: windows::core::Error) -> ImageError {
    let code = error.code().0 as u32;
    match code {
        // ERROR_FILE_NOT_FOUND, ERROR_PATH_NOT_FOUND, ERROR_ACCESS_DENIED,
        // ERROR_SHARING_VIOLATION.
        0x8007_0002 | 0x8007_0003 | 0x8007_0005 | 0x8007_0020 => ImageError::File,
        // WINCODEC_ERR_COMPONENTNOTFOUND: sem decodificador para o formato.
        0x8898_2F50 => ImageError::CodecMissing,
        // Erros do Media Foundation: o HEIF achou o arquivo, mas falta o HEVC.
        code if code & 0xFFFF_0000 == 0xC00D_0000 => ImageError::CodecMissing,
        _ => ImageError::Format,
    }
}

fn wide(path: &Path) -> Vec<u16> {
    path.as_os_str().encode_wide().chain(Some(0)).collect()
}

/// O COM da thread, desfeito no fim só se foi iniciado aqui.
struct Com(bool);

impl Com {
    fn init() -> Self {
        Self(unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) }.is_ok())
    }
}

impl Drop for Com {
    fn drop(&mut self) {
        if self.0 {
            unsafe { CoUninitialize() };
        }
    }
}
