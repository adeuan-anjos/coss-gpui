//! Mídia fora da conversa: reprodução, PDF, imagens e arquivos — **não
//! existe no coss ui** (extensão do coss-gpui).
//!
//! [`playback`] é o contrato sem motor, [`fake`] o motor falso dos testes e
//! [`edit`] o giro e o corte de fotos (só pixels)
//! (sempre compilados). Os motores ficam
//! atrás de recursos, para um app sem vídeo ou sem PDF não carregar o peso:
//!
//! | recurso | módulo | o quê |
//! |---|---|---|
//! | `media-foundation` | [`mf`] | vídeo e música pelo Media Foundation, quadro na placa de vídeo |
//! | `pdfium` | [`pdf`] | PDF pelo PDFium (DLL ao lado do executável, só com o recurso) |
//! | `wic` | [`wic`] | imagens pelo WIC: HEIC/HEIF, AVIF e fotos grandes reduzidas (animados e EXIF: o próprio GPUI) |
//! | `shell` | [`shell`] | miniatura do Windows (Office, capa da música) e abrir no programa padrão |
//!
//! Só Windows por enquanto. No Linux, o motor é escolhido depois: o
//! visualizador e o [`playback::PlaybackEngine`] já não dependem do Windows.

pub mod edit;
pub mod fake;
pub mod playback;

#[cfg(all(windows, feature = "media-foundation"))]
pub mod mf;

#[cfg(all(windows, feature = "pdfium"))]
pub mod pdf;

#[cfg(all(windows, feature = "wic"))]
pub mod wic;

#[cfg(all(windows, feature = "shell"))]
pub mod shell;
