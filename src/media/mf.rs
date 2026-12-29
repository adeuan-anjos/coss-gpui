//! Vídeo e música pelo Media Foundation do Windows (recurso
//! `media-foundation`) — **não existe no coss ui**.
//!
//! Porte do player do app antigo (`zapzap/src/video.rs`: `IMFMediaEngine`
//! em modo *frame server*, aviso por `IMFMediaEngineNotify`, carga com prazo,
//! busca pausada com `FrameStep`), com duas mudanças:
//!
//! - **Placa de vídeo**: o engine decodifica no mesmo `ID3D11Device` do
//!   renderer do GPUI (`IMFDXGIDeviceManager`, `MF_MEDIA_ENGINE_DXGI_MANAGER`)
//!   e `TransferVideoFrame` escreve direto numa textura BGRA8 de um conjunto
//!   pequeno (três), desenhada pelo elemento `surface` sem voltar à CPU.
//! - **Thread da interface**: o engine é criado e usado na thread do GPUI,
//!   que é a mesma do renderer; o blit do quadro nunca se intercala com a
//!   sequência de desenho do renderer. Só a decodificação interna do Media
//!   Foundation roda nas threads dele, no contexto protegido
//!   (`SetMultithreadProtected`, correção 33 do fork).
//!
//! Reserva pela CPU (o caminho antigo): sem dispositivo externo (outro
//! renderer, proteção indisponível) ou com [`PlayerOptions::force_cpu`], o
//! engine roda sem gerenciador DXGI e o quadro vai por um bitmap WIC para um
//! `RenderImage` (medido em [`PlayerMetrics::cpu_copies`]).
//!
//! Todo som obedece a [`PlayerOptions::muted`]: os testes e medições tocam
//! mudos; o relógio do engine continua andando.

// Sem o GPUI modificado só existe o caminho pela CPU, e as partes comuns aos
// dois ficam com um caso só.
#![cfg_attr(
    not(feature = "gpui-anjos"),
    allow(unused_imports, unused_variables, unused_mut, irrefutable_let_patterns)
)]

use super::playback::{PlaybackEngine, PlaybackError, PlaybackState, PlaybackStatus, VideoFrame};
use crate::kit::{App, DevicePixels, RenderImage, Size, Window, size};
#[cfg(feature = "gpui-anjos")]
use crate::kit::{ExternalTexture, ExternalTextureSource};
use std::{
    ffi::c_void,
    path::{Path, PathBuf},
    sync::{
        Arc, Mutex,
        atomic::{AtomicU32, Ordering},
    },
    time::{Duration, Instant},
};
use windows::{
    Win32::{
        Foundation::{RECT, S_OK},
        Graphics::{Direct3D11::*, Dxgi::Common::*, Imaging::*},
        Media::MediaFoundation::*,
        System::Com::*,
    },
    core::{BSTR, Interface, implement},
};

/// Lado maior do quadro entregue (regra do projeto: visualizador até 2048 px).
pub const MAX_EDGE: u32 = 2048;
/// Texturas do conjunto: uma na tela, uma na cena seguinte, uma livre.
#[cfg(feature = "gpui-anjos")]
const POOL: usize = 3;
/// Prazo para a carga (o do player antigo).
const LOAD_TIMEOUT: Duration = Duration::from_secs(20);

/// Como abrir.
#[derive(Clone, Debug)]
pub struct PlayerOptions {
    pub muted: bool,
    pub volume: f32,
    pub autoplay: bool,
    /// Só a reserva pela CPU (medição e comparação).
    pub force_cpu: bool,
}

impl Default for PlayerOptions {
    fn default() -> Self {
        Self {
            muted: false,
            volume: 1.,
            autoplay: true,
            force_cpu: false,
        }
    }
}

/// Medidas do player, para os testes e o medidor. Instantes reais.
#[derive(Clone, Debug, Default)]
pub struct PlayerMetrics {
    pub opened_at: Option<Instant>,
    /// Primeiro quadro na textura (ou no bitmap), desde a abertura.
    pub first_frame: Option<Duration>,
    /// Quadros transferidos.
    pub transfers: u64,
    /// Quadros que passaram pela CPU (zero no caminho da placa de vídeo).
    pub cpu_copies: u64,
    /// PTS (100 ns) de cada quadro novo transferido, em ordem: perdas se
    /// contam contra a sequência do próprio arquivo.
    pub pts: Vec<i64>,
    /// PTS do último quadro entregue.
    pub last_pts: Option<i64>,
    /// `posição do engine − PTS` em cada quadro novo, em segundos.
    pub drift: Vec<f64>,
    /// Última busca: do pedido ao evento `SEEKED`, e ao primeiro quadro novo.
    pub seek_event: Option<Duration>,
    pub seek_frame: Option<Duration>,
    /// Caminho usado: placa de vídeo ou CPU.
    pub gpu: bool,
    /// Erro do engine: categoria (`MF_MEDIA_ENGINE_ERR`) e HRESULT estendido.
    pub error: Option<(u16, i32)>,
    /// Tempo da abertura na thread da interface (criar o engine e pedir a
    /// carga; a carga em si roda nas threads do Media Foundation).
    pub open_call: Option<Duration>,
    /// Tempo de cada `poll` na thread da interface: o maior e a soma.
    pub poll_max: Duration,
    pub poll_total: Duration,
    pub polls: u64,
}

/// O custo do último fechamento de um player, medido com `Instant` real.
#[derive(Clone, Copy, Debug, Default)]
pub struct CloseMetrics {
    /// `IMFMediaEngine::Shutdown`.
    pub shutdown: Duration,
    /// A última referência ao engine solta.
    pub release: Duration,
    /// A parte do Media Foundation na thread que fecha: era o `MFShutdown`
    /// do último player; desde o desligamento adiado ([`PLATFORM_LINGER`]),
    /// só a contagem.
    pub mf_shutdown: Duration,
    /// Tudo o que o `close` segurou a thread que o chamou (a da interface).
    pub ui_thread: Duration,
}

static LAST_CLOSE: Mutex<Option<CloseMetrics>> = Mutex::new(None);

/// O custo do último `close` de um [`MfPlayer`] (medição e testes).
pub fn last_close() -> Option<CloseMetrics> {
    *LAST_CLOSE.lock().unwrap()
}

// Sinais do aviso do engine (bits).
const SIG_METADATA: u32 = 1;
const SIG_SEEKED: u32 = 2;
/// Quadros guardados para a medição de sincronia (`metrics.pts`/`drift`).
const METRICS_FRAMES: usize = 36_000;
const SIG_STEPPED: u32 = 4;
const SIG_ERROR: u32 = 8;
const SIG_ENDED: u32 = 16;
const SIG_FIRST_FRAME: u32 = 32;
const SIG_OTHER: u32 = 64;

#[implement(IMFMediaEngineNotify)]
struct Notify {
    signals: Arc<AtomicU32>,
    wake: async_channel::Sender<()>,
}

impl IMFMediaEngineNotify_Impl for Notify_Impl {
    fn EventNotify(&self, event: u32, _: usize, _: u32) -> windows::core::Result<()> {
        let flag = match event as i32 {
            e if e == MF_MEDIA_ENGINE_EVENT_LOADEDMETADATA.0 => SIG_METADATA,
            e if e == MF_MEDIA_ENGINE_EVENT_SEEKED.0 => SIG_SEEKED,
            e if e == MF_MEDIA_ENGINE_EVENT_FRAMESTEPCOMPLETED.0 => SIG_STEPPED,
            e if e == MF_MEDIA_ENGINE_EVENT_ERROR.0 => SIG_ERROR,
            e if e == MF_MEDIA_ENGINE_EVENT_ENDED.0 => SIG_ENDED,
            e if e == MF_MEDIA_ENGINE_EVENT_FIRSTFRAMEREADY.0 => SIG_FIRST_FRAME,
            _ => SIG_OTHER,
        };
        self.signals.fetch_or(flag, Ordering::AcqRel);
        // Fila cheia já acorda a sessão: o sinal fica nos bits.
        let _ = self.wake.try_send(());
        Ok(())
    }
}

/// Uma textura do conjunto. A cena do GPUI segura um `Arc` dela enquanto a
/// desenha; o player só a reescreve quando ninguém mais a segura.
#[cfg(feature = "gpui-anjos")]
struct Slot {
    texture: ID3D11Texture2D,
    size: Size<u32>,
}

// SAFETY: o dispositivo é protegido para várias threads, e a textura só é
// escrita na thread da interface.
#[cfg(feature = "gpui-anjos")]
unsafe impl Send for Slot {}
#[cfg(feature = "gpui-anjos")]
unsafe impl Sync for Slot {}

// SAFETY: `texture` vive enquanto o `Slot` vive.
#[cfg(feature = "gpui-anjos")]
unsafe impl ExternalTextureSource for Slot {
    fn native_texture(&self) -> *mut c_void {
        self.texture.as_raw()
    }
    fn size(&self) -> Size<DevicePixels> {
        size(
            DevicePixels(self.size.width as i32),
            DevicePixels(self.size.height as i32),
        )
    }
}

enum Output {
    #[cfg(feature = "gpui-anjos")]
    Gpu {
        manager: IMFDXGIDeviceManager,
        token: u32,
        device: ID3D11Device,
        generation: u64,
        pool: Vec<Arc<Slot>>,
    },
    Cpu {
        imaging: IWICImagingFactory,
        bitmap: Option<IWICBitmap>,
        /// O último quadro entregue, para soltá-lo do atlas ao trocar.
        last: Option<Arc<RenderImage>>,
    },
}

/// O Media Foundation do processo: quantos players o usam, se está ligado
/// (`MFStartup` feito), quando desligar e se a thread do desligamento já
/// está esperando.
struct Platform {
    users: u32,
    started: bool,
    shutdown_at: Option<Instant>,
    waiting: bool,
}

static PLATFORM: Mutex<Platform> = Mutex::new(Platform {
    users: 0,
    started: false,
    shutdown_at: None,
    waiting: false,
});

/// Quanto o Media Foundation fica ligado depois do último player fechar.
/// O `MFShutdown` custa ~200 ms (medido em `tests/media_foundation.rs`,
/// passo 9): feito no `close`, ele segurava a thread da interface a cada
/// troca de um vídeo para outra mídia, e o vídeo seguinte pagava o
/// `MFStartup` de novo. Agora sai numa thread própria, depois deste prazo,
/// se nenhum player abriu nesse meio tempo.
///
/// Se o processo sair dentro do prazo, o `MFShutdown` não roda: o sistema
/// solta tudo o que o processo tinha (o Media Foundation não guarda nada
/// fora dele). Quem quiser o par `MFStartup`/`MFShutdown` fechado na saída
/// chama [`shutdown_platform`] antes de sair.
pub const PLATFORM_LINGER: Duration = Duration::from_secs(30);

/// Desliga o Media Foundation agora, se nenhum player estiver aberto (na
/// saída do aplicativo, fora da troca de mídia: custa ~200 ms). Devolve se
/// ele ficou desligado. Com um player aberto, não faz nada.
pub fn shutdown_platform() -> bool {
    let mut platform = PLATFORM.lock().unwrap();
    if platform.users > 0 {
        return false;
    }
    shutdown_locked(&mut platform);
    platform.shutdown_at = None;
    !platform.started
}

/// O `MFShutdown` com a trava na mão. Só marca desligado se ele deu certo:
/// numa falha, a contagem do Media Foundation continua com o nosso
/// `MFStartup`, e o próximo player usa a plataforma ligada sem outro.
fn shutdown_locked(platform: &mut Platform) {
    if platform.users > 0 || !platform.started {
        return;
    }
    // O `MFShutdown` não pede apartamento; a thread entra no MTA, como as
    // do próprio Media Foundation (na da interface, já com OLE, o
    // `CoInitializeEx` falha sem efeito e não é desfeito).
    let done = unsafe {
        let com = CoInitializeEx(None, COINIT_MULTITHREADED);
        let done = MFShutdown().is_ok();
        if com.is_ok() {
            CoUninitialize();
        }
        done
    };
    if done {
        platform.started = false;
    }
}

struct Startup;
impl Startup {
    fn new() -> windows::core::Result<Self> {
        let mut platform = PLATFORM.lock().unwrap();
        if !platform.started {
            unsafe { MFStartup(MF_VERSION, MFSTARTUP_FULL)? };
            platform.started = true;
        }
        platform.users += 1;
        // Um desligamento adiado que ainda não rodou fica sem efeito.
        platform.shutdown_at = None;
        Ok(Self)
    }
}
impl Drop for Startup {
    fn drop(&mut self) {
        let mut platform = PLATFORM.lock().unwrap();
        platform.users -= 1;
        if platform.users > 0 || !platform.started {
            return;
        }
        platform.shutdown_at = Some(Instant::now() + PLATFORM_LINGER);
        if platform.waiting {
            return;
        }
        // Uma thread só, fora da interface, que desliga depois do prazo (o
        // prazo anda a cada player que fecha). A trava fica com o
        // desligamento enquanto ele roda: um player que abre nesse instante
        // espera e liga de novo, nunca usa a plataforma pela metade.
        platform.waiting = std::thread::Builder::new()
            .name("coss-mf-shutdown".into())
            .spawn(|| {
                loop {
                    let at = PLATFORM.lock().unwrap().shutdown_at;
                    let now = Instant::now();
                    match at {
                        Some(at) if at > now => std::thread::sleep(at - now),
                        _ => {}
                    }
                    let mut platform = PLATFORM.lock().unwrap();
                    match platform.shutdown_at {
                        // Um player abriu: fica ligado.
                        None => {
                            platform.waiting = false;
                            return;
                        }
                        Some(at) if at > Instant::now() => continue,
                        Some(_) => {}
                    }
                    shutdown_locked(&mut platform);
                    platform.shutdown_at = None;
                    platform.waiting = false;
                    return;
                }
            })
            .is_ok();
        if !platform.waiting {
            // Sem thread (recurso esgotado): fica ligado até o fim do processo.
            platform.shutdown_at = None;
        }
    }
}

/// O player.
pub struct MfPlayer {
    engine: Option<IMFMediaEngine>,
    output: Option<Output>,
    signals: Arc<AtomicU32>,
    wake: async_channel::Receiver<()>,
    state: PlaybackState,
    metrics: PlayerMetrics,
    options: PlayerOptions,
    path: PathBuf,
    native: Size<u32>,
    frame_size: Size<u32>,
    last_pts: Option<i64>,
    /// Um quadro pedido fora do ritmo (busca pausada, troca de dispositivo).
    force_frame: bool,
    stepping: Option<Instant>,
    /// `Play` pedido durante o passo de quadro: o engine o ignoraria.
    play_after_step: bool,
    seek_started: Option<Instant>,
    _startup: Option<Startup>,
}

impl MfPlayer {
    /// Abre `path` na thread da interface. Falha cedo se o arquivo não existe;
    /// formato sem decodificador aparece depois como
    /// [`PlaybackError::Unsupported`].
    pub fn open(path: &Path, options: PlayerOptions, window: &mut Window) -> anyhow::Result<Self> {
        let open_started = Instant::now();
        // Só arquivo local: um caminho de rede nem é consultado (a consulta
        // já abriria a conexão, aqui na thread da interface).
        let text = path.to_string_lossy();
        anyhow::ensure!(
            !text.starts_with(r"\\") && !text.starts_with("//") && !text.contains("://"),
            "a mídia precisa ser um arquivo local"
        );
        let path = std::fs::canonicalize(path)?;
        anyhow::ensure!(path.is_file(), "a mídia precisa ser um arquivo local");
        let source = path.to_string_lossy();
        let source = source.strip_prefix(r"\\?\").unwrap_or(&source).to_string();
        anyhow::ensure!(
            !source.starts_with(r"UNC\"),
            "a mídia precisa ser um arquivo local"
        );
        let startup = Startup::new()?;
        let (sender, wake) = async_channel::bounded(1);
        let signals = Arc::new(AtomicU32::new(0));
        let notify: IMFMediaEngineNotify = Notify {
            signals: signals.clone(),
            wake: sender,
        }
        .into();

        // Placa de vídeo, se o renderer oferece o dispositivo.
        #[cfg(feature = "gpui-anjos")]
        let device = (!options.force_cpu)
            .then(|| window.external_texture_device())
            .flatten()
            .filter(|device| !device.software && device.video_support);
        let mut output = None;
        unsafe {
            let mut attributes = None;
            MFCreateAttributes(&mut attributes, 3)?;
            let attributes = attributes.unwrap();
            attributes.SetUnknown(&MF_MEDIA_ENGINE_CALLBACK, &notify)?;
            attributes.SetUINT32(
                &MF_MEDIA_ENGINE_VIDEO_OUTPUT_FORMAT,
                DXGI_FORMAT_B8G8R8A8_UNORM.0 as u32,
            )?;
            #[cfg(feature = "gpui-anjos")]
            {
                if let Some(device) = device {
                    let d3d = ID3D11Device::from_raw_borrowed(&device.native_device)
                        .ok_or_else(|| anyhow::anyhow!("dispositivo D3D11 nulo"))?
                        .clone();
                    let mut token = 0;
                    let mut manager = None;
                    MFCreateDXGIDeviceManager(&mut token, &mut manager)?;
                    let manager = manager.unwrap();
                    manager.ResetDevice(&d3d, token)?;
                    attributes.SetUnknown(&MF_MEDIA_ENGINE_DXGI_MANAGER, &manager)?;
                    output = Some(Output::Gpu {
                        manager,
                        token,
                        device: d3d,
                        generation: device.generation,
                        pool: Vec::new(),
                    });
                }
            }
            if output.is_none() {
                // O WIC exige COM nesta thread; a do GPUI já tem (OLE).
                let imaging: IWICImagingFactory =
                    CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER)?;
                output = Some(Output::Cpu {
                    imaging,
                    bitmap: None,
                    last: None,
                });
            }
            let flags = if is_audio_path(&path) {
                MF_MEDIA_ENGINE_AUDIOONLY.0 as u32
            } else {
                0
            };
            let factory: IMFMediaEngineClassFactory =
                CoCreateInstance(&CLSID_MFMediaEngineClassFactory, None, CLSCTX_INPROC_SERVER)?;
            let engine = factory.CreateInstance(flags, &attributes)?;
            let configure = || -> windows::core::Result<()> {
                engine.SetMuted(options.muted)?;
                engine.SetVolume(options.volume as f64)?;
                engine.SetAutoPlay(options.autoplay)?;
                engine.SetSource(&BSTR::from(source.as_str()))?;
                engine.Load()
            };
            // Falhou no meio: o engine encerra antes do `MFShutdown`.
            if let Err(error) = configure() {
                let _ = engine.Shutdown();
                return Err(error.into());
            }
            #[cfg(feature = "gpui-anjos")]
            let gpu = matches!(output, Some(Output::Gpu { .. }));
            #[cfg(not(feature = "gpui-anjos"))]
            let gpu = false;
            Ok(Self {
                engine: Some(engine),
                output,
                signals,
                wake,
                state: PlaybackState {
                    muted: options.muted,
                    volume: options.volume,
                    ..Default::default()
                },
                metrics: PlayerMetrics {
                    opened_at: Some(open_started),
                    open_call: Some(open_started.elapsed()),
                    gpu,
                    ..Default::default()
                },
                options,
                path,
                native: size(0, 0),
                frame_size: size(0, 0),
                last_pts: None,
                force_frame: false,
                stepping: None,
                play_after_step: false,
                seek_started: None,
                _startup: Some(startup),
            })
        }
    }

    pub fn metrics(&self) -> &PlayerMetrics {
        &self.metrics
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn options(&self) -> &PlayerOptions {
        &self.options
    }

    /// As texturas do conjunto, sem segurá-las: depois de fechar, todas devem
    /// ter sido soltas.
    #[cfg(feature = "gpui-anjos")]
    pub fn slots(&self) -> Vec<std::sync::Weak<dyn ExternalTextureSource>> {
        match &self.output {
            Some(Output::Gpu { pool, .. }) => pool
                .iter()
                .map(|slot| {
                    let slot: Arc<dyn ExternalTextureSource> = slot.clone();
                    Arc::downgrade(&slot)
                })
                .collect(),
            _ => Vec::new(),
        }
    }

    /// Lê o erro do engine e o traduz.
    fn read_error(&mut self, engine: &IMFMediaEngine) -> Option<PlaybackError> {
        let error = unsafe { engine.GetError() }.ok()?;
        let code = unsafe { error.GetErrorCode() };
        if code == 0 {
            return None;
        }
        let extended = unsafe { error.GetExtendedErrorCode() }
            .err()
            .map(|e| e.code().0)
            .unwrap_or(0);
        self.metrics.error = Some((code, extended));
        Some(classify_error(code, extended))
    }

    fn metadata(&mut self, engine: &IMFMediaEngine) {
        unsafe {
            let duration = engine.GetDuration();
            self.state.duration = if duration.is_finite() && duration > 0. {
                Duration::from_secs_f64(duration)
            } else {
                Duration::ZERO
            };
            self.state.has_video = engine.HasVideo().as_bool();
            self.state.has_audio = engine.HasAudio().as_bool();
            if self.state.has_video {
                let (mut width, mut height) = (0, 0);
                let _ = engine.GetNativeVideoSize(Some(&mut width), Some(&mut height));
                self.native = size(width, height);
                self.frame_size = fit(width, height, MAX_EDGE);
                self.state.video_size = Some(self.frame_size);
            }
        }
        self.state.status = PlaybackStatus::Ready;
        self.force_frame = true;
    }

    /// Uma textura livre do conjunto (criada na primeira vez), ou `None` se
    /// todas estão em uso: o quadro fica para o próximo ciclo.
    #[cfg(feature = "gpui-anjos")]
    fn free_slot(&mut self) -> Option<Arc<Slot>> {
        let frame_size = self.frame_size;
        let Some(Output::Gpu { device, pool, .. }) = self.output.as_mut() else {
            return None;
        };
        if let Some(slot) = pool
            .iter()
            .find(|slot| Arc::strong_count(slot) == 1 && slot.size == frame_size)
        {
            return Some(slot.clone());
        }
        pool.retain(|slot| slot.size == frame_size || Arc::strong_count(slot) > 1);
        if pool.len() >= POOL {
            return None;
        }
        let desc = D3D11_TEXTURE2D_DESC {
            Width: frame_size.width,
            Height: frame_size.height,
            MipLevels: 1,
            ArraySize: 1,
            Format: DXGI_FORMAT_B8G8R8A8_UNORM,
            SampleDesc: DXGI_SAMPLE_DESC {
                Count: 1,
                Quality: 0,
            },
            Usage: D3D11_USAGE_DEFAULT,
            BindFlags: (D3D11_BIND_SHADER_RESOURCE.0 | D3D11_BIND_RENDER_TARGET.0) as u32,
            CPUAccessFlags: 0,
            MiscFlags: 0,
        };
        let mut texture = None;
        unsafe { device.CreateTexture2D(&desc, None, Some(&mut texture)) }.ok()?;
        let slot = Arc::new(Slot {
            texture: texture?,
            size: frame_size,
        });
        pool.push(slot.clone());
        Some(slot)
    }

    /// O renderer recriou o dispositivo: o engine passa ao novo e o conjunto
    /// recomeça (as texturas antigas não são mais desenhadas).
    #[cfg(feature = "gpui-anjos")]
    fn follow_device(&mut self, window: &mut Window) {
        let Some(current) = window.external_texture_device() else {
            return;
        };
        let Some(Output::Gpu {
            manager,
            token,
            device,
            generation,
            pool,
        }) = self.output.as_mut()
        else {
            return;
        };
        if *generation == current.generation {
            return;
        }
        // O dispositivo novo não decodifica vídeo (WARP, sem suporte): o
        // player para com erro, como na abertura, em vez de entregar quadros
        // de um dispositivo que o renderer já não usa.
        if current.software || !current.video_support {
            *generation = current.generation;
            pool.clear();
            if let Some(engine) = &self.engine {
                let _ = unsafe { engine.Pause() };
            }
            self.state.playing = false;
            self.state.status = PlaybackStatus::Failed(PlaybackError::Other(
                "a placa de vídeo foi trocada por uma sem decodificação de vídeo".into(),
            ));
            return;
        }
        let Some(d3d) = (unsafe { ID3D11Device::from_raw_borrowed(&current.native_device) }) else {
            return;
        };
        if unsafe { manager.ResetDevice(d3d, *token) }.is_ok() {
            *device = d3d.clone();
            *generation = current.generation;
            pool.clear();
            self.force_frame = true;
        }
    }

    fn transfer(
        &mut self,
        engine: &IMFMediaEngine,
        cx: &mut App,
        window: &mut Window,
    ) -> Option<VideoFrame> {
        let rect = RECT {
            left: 0,
            top: 0,
            right: self.frame_size.width as i32,
            bottom: self.frame_size.height as i32,
        };
        #[cfg(feature = "gpui-anjos")]
        if matches!(self.output, Some(Output::Gpu { .. })) {
            let slot = self.free_slot()?;
            unsafe { engine.TransferVideoFrame(&slot.texture, None, &rect, None) }.ok()?;
            self.metrics.transfers += 1;
            return Some(VideoFrame::Gpu(ExternalTexture::new(slot)));
        }
        let (width, height) = (self.frame_size.width, self.frame_size.height);
        let Some(Output::Cpu {
            imaging,
            bitmap,
            last,
        }) = self.output.as_mut()
        else {
            return None;
        };
        if bitmap.is_none() {
            *bitmap = unsafe {
                imaging.CreateBitmap(
                    width,
                    height,
                    &GUID_WICPixelFormat32bppBGRA,
                    WICBitmapCacheOnLoad,
                )
            }
            .ok();
        }
        let target = bitmap.as_ref()?;
        unsafe { engine.TransferVideoFrame(target, None, &rect, None) }.ok()?;
        let mut bgra = vec![0u8; width as usize * height as usize * 4];
        unsafe { target.CopyPixels(std::ptr::null(), width * 4, &mut bgra) }.ok()?;
        // Opaco: o alfa do bitmap pode vir zerado.
        for px in bgra.as_chunks_mut::<4>().0 {
            px[3] = 255;
        }
        let buffer = image::RgbaImage::from_raw(width, height, bgra)?;
        let image = Arc::new(RenderImage::new([image::Frame::new(buffer)]));
        // O quadro anterior sai do atlas (o app antigo fazia o mesmo).
        if let Some(previous) = last.replace(image.clone()) {
            let _ = window.drop_image(previous);
        }
        let _ = cx;
        self.metrics.transfers += 1;
        self.metrics.cpu_copies += 1;
        Some(VideoFrame::Cpu(image))
    }
}

impl MfPlayer {
    /// O `poll` de verdade (o do trait mede o tempo dele na thread da
    /// interface).
    fn poll_engine(&mut self, window: &mut Window, cx: &mut App) -> Option<VideoFrame> {
        let engine = self.engine.clone()?;
        let signals = self.signals.swap(0, Ordering::AcqRel);
        if signals & SIG_ERROR != 0
            && let Some(error) = self.read_error(&engine)
        {
            self.state.status = PlaybackStatus::Failed(error);
            self.state.playing = false;
            return None;
        }
        if matches!(self.state.status, PlaybackStatus::Failed(_)) {
            return None;
        }
        if self.state.status == PlaybackStatus::Loading {
            let ready = signals & SIG_METADATA != 0 || {
                let duration = unsafe { engine.GetDuration() };
                duration.is_finite() && duration > 0.
            };
            if ready {
                self.metadata(&engine);
            } else if self
                .metrics
                .opened_at
                .is_some_and(|at| at.elapsed() > LOAD_TIMEOUT)
            {
                self.state.status =
                    PlaybackStatus::Failed(PlaybackError::Other("tempo esgotado ao abrir".into()));
                return None;
            } else {
                return None;
            }
        }
        if signals & SIG_STEPPED != 0 {
            self.stepping = None;
            self.force_frame = true;
            if std::mem::take(&mut self.play_after_step) {
                let _ = unsafe { engine.Play() };
            }
        }
        if signals & SIG_SEEKED != 0 {
            if let Some(at) = self.seek_started {
                self.metrics.seek_event = Some(at.elapsed());
            }
            self.force_frame = true;
        }
        if signals & SIG_FIRST_FRAME != 0 {
            self.force_frame = true;
        }
        if let Some(at) = self.stepping
            && at.elapsed() > Duration::from_secs(5)
        {
            self.stepping = None;
        }
        #[cfg(feature = "gpui-anjos")]
        self.follow_device(window);

        unsafe {
            let paused = engine.IsPaused().as_bool();
            let ended = engine.IsEnded().as_bool();
            self.state.ended = ended;
            self.state.playing = !paused && !ended;
            let position = engine.GetCurrentTime();
            if position.is_finite() && position >= 0. {
                self.state.position = Duration::from_secs_f64(position);
            }
            self.state.muted = engine.GetMuted().as_bool();
        }
        // A busca termina no `SEEKED` (o quadro novo, quando há vídeo, já
        // está pedido por `force_frame`); 5 s sem ele também encerram, para
        // a sessão não pedir quadros para sempre.
        self.state.seeking = self.stepping.is_some()
            || self.seek_started.is_some_and(|at| {
                self.metrics.seek_event.is_none() && at.elapsed() < Duration::from_secs(5)
            });

        if !self.state.has_video || self.frame_size.width == 0 {
            return None;
        }
        // S_OK: quadro novo; S_FALSE: vale o anterior. A projeção do `windows`
        // junta os dois, então o HRESULT é lido pela tabela.
        let mut pts = 0i64;
        let tick = unsafe { (engine.vtable().OnVideoStreamTick)(engine.as_raw(), &mut pts) };
        let fresh = tick == S_OK && self.last_pts != Some(pts);
        if !(fresh || self.force_frame) {
            return None;
        }
        let frame = self.transfer(&engine, cx, window)?;
        self.force_frame = false;
        if fresh {
            self.last_pts = Some(pts);
            self.metrics.last_pts = Some(pts);
            // Só os últimos quadros (10 min a 60 fps): a medição de sincronia
            // não cresce sem fim num vídeo longo.
            if self.metrics.pts.len() >= METRICS_FRAMES {
                self.metrics.pts.drain(..METRICS_FRAMES / 2);
                let half = self.metrics.drift.len().min(METRICS_FRAMES / 2);
                self.metrics.drift.drain(..half);
            }
            self.metrics.pts.push(pts);
            let position = unsafe { engine.GetCurrentTime() };
            self.metrics.drift.push(position - pts as f64 / 10_000_000.);
        }
        if self.metrics.first_frame.is_none() {
            self.metrics.first_frame = self.metrics.opened_at.map(|at| at.elapsed());
        }
        // O primeiro quadro novo depois do `SEEKED` (ou do passo de quadro).
        if fresh
            && let Some(at) = self.seek_started
            && self.metrics.seek_frame.is_none()
            && self.metrics.seek_event.is_some()
        {
            self.metrics.seek_frame = Some(at.elapsed());
        }
        Some(frame)
    }
}

impl PlaybackEngine for MfPlayer {
    fn poll(&mut self, window: &mut Window, cx: &mut App) -> Option<VideoFrame> {
        let started = Instant::now();
        let frame = self.poll_engine(window, cx);
        let spent = started.elapsed();
        self.metrics.poll_max = self.metrics.poll_max.max(spent);
        self.metrics.poll_total += spent;
        self.metrics.polls += 1;
        frame
    }

    fn state(&self) -> &PlaybackState {
        &self.state
    }

    fn play(&mut self) {
        let Some(engine) = &self.engine else { return };
        if self.stepping.is_some() {
            self.play_after_step = true;
            self.state.playing = true;
            return;
        }
        unsafe {
            if engine.IsEnded().as_bool() {
                let _ = engine.SetCurrentTime(0.);
            }
            let _ = engine.Play();
        }
        self.state.playing = true;
        self.state.ended = false;
    }

    fn pause(&mut self) {
        self.play_after_step = false;
        if let Some(engine) = &self.engine {
            let _ = unsafe { engine.Pause() };
        }
        self.state.playing = false;
    }

    fn seek(&mut self, to: Duration) {
        let Some(engine) = &self.engine else { return };
        let to = to.min(self.state.duration).as_secs_f64();
        unsafe {
            let paused = engine.IsPaused().as_bool();
            if engine.SetCurrentTime(to).is_err() {
                return;
            }
            // Pausado, o engine só atualiza o tempo: o passo de quadro
            // garante a imagem nova (o app antigo fazia o mesmo).
            if paused
                && let Ok(ex) = engine.cast::<IMFMediaEngineEx>()
                && ex.FrameStep(true).is_ok()
            {
                self.stepping = Some(Instant::now());
            }
        }
        self.state.position = Duration::from_secs_f64(to);
        self.seek_started = Some(Instant::now());
        self.metrics.seek_event = None;
        self.metrics.seek_frame = None;
        self.state.seeking = true;
        self.state.ended = false;
    }

    fn set_muted(&mut self, muted: bool) {
        if let Some(engine) = &self.engine {
            let _ = unsafe { engine.SetMuted(muted) };
        }
        self.state.muted = muted;
    }

    fn set_volume(&mut self, volume: f32) {
        if let Some(engine) = &self.engine {
            let _ = unsafe { engine.SetVolume(volume as f64) };
        }
        self.state.volume = volume;
        // Como o motor falso: subir o volume tira o mudo.
        if volume > 0. && self.state.muted {
            self.set_muted(false);
        }
    }

    fn set_rate(&mut self, rate: f32) {
        if let Some(engine) = &self.engine {
            let _ = unsafe { engine.SetPlaybackRate(rate as f64) };
        }
        self.state.rate = rate;
    }

    fn wake(&self) -> Option<async_channel::Receiver<()>> {
        Some(self.wake.clone())
    }

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }

    fn close(&mut self, window: &mut Window, _cx: &mut App) {
        let started = Instant::now();
        let mut metrics = CloseMetrics::default();
        if let Some(engine) = self.engine.take() {
            let t = Instant::now();
            unsafe {
                let _ = engine.Shutdown();
            }
            metrics.shutdown = t.elapsed();
            let t = Instant::now();
            drop(engine);
            metrics.release = t.elapsed();
        }
        if let Some(Output::Cpu {
            last: Some(last), ..
        }) = self.output.as_mut()
        {
            let _ = window.drop_image(last.clone());
        }
        self.output = None;
        let t = Instant::now();
        self._startup = None;
        metrics.mf_shutdown = t.elapsed();
        self.state.playing = false;
        metrics.ui_thread = started.elapsed();
        *LAST_CLOSE.lock().unwrap() = Some(metrics);
    }
}

impl Drop for MfPlayer {
    fn drop(&mut self) {
        if let Some(engine) = self.engine.take() {
            unsafe {
                let _ = engine.Shutdown();
            }
        }
    }
}

/// A categoria do engine e o HRESULT estendido, para a pessoa.
fn classify_error(code: u16, extended: i32) -> PlaybackError {
    // MF_E_TOPO_CODEC_NOT_FOUND, MF_E_UNSUPPORTED_BYTESTREAM_TYPE,
    // MF_E_INVALIDMEDIATYPE, MF_E_TOPO_UNSUPPORTED.
    const CODEC: [u32; 4] = [0xC00D5212, 0xC00D36C4, 0xC00D36B4, 0xC00D5213];
    const MISSING: [u32; 2] = [0x80070002, 0x80070003];
    let extended = extended as u32;
    if CODEC.contains(&extended) || code == MF_MEDIA_ENGINE_ERR_SRC_NOT_SUPPORTED.0 as u16 {
        PlaybackError::Unsupported
    } else if MISSING.contains(&extended) || code == MF_MEDIA_ENGINE_ERR_NETWORK.0 as u16 {
        PlaybackError::Missing
    } else if code == MF_MEDIA_ENGINE_ERR_DECODE.0 as u16 {
        PlaybackError::Decode
    } else {
        PlaybackError::Other(format!("Media Foundation {code}, 0x{extended:08X}"))
    }
}

/// O tamanho entregue: o nativo, com o lado maior até `max`.
pub fn fit(width: u32, height: u32, max: u32) -> Size<u32> {
    if width == 0 || height == 0 {
        return size(0, 0);
    }
    let scale = (max as f64 / width.max(height) as f64).min(1.);
    size(
        ((width as f64 * scale).round() as u32).max(1),
        ((height as f64 * scale).round() as u32).max(1),
    )
}

/// Arquivos de áudio abrem em modo só áudio.
pub fn is_audio_path(path: &Path) -> bool {
    matches!(
        path.extension()
            .and_then(|e| e.to_str())
            .map(|e| e.to_ascii_lowercase())
            .as_deref(),
        Some("mp3" | "m4a" | "aac" | "wav" | "flac" | "wma" | "opus" | "oga" | "ogg")
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frames_keep_aspect_ratio_within_the_viewer_limit() {
        assert_eq!(fit(3840, 2160, MAX_EDGE), size(2048, 1152));
        assert_eq!(fit(90, 160, MAX_EDGE), size(90, 160));
        assert_eq!(fit(0, 100, MAX_EDGE), size(0, 0));
    }

    #[test]
    fn engine_errors_map_to_what_the_person_can_do() {
        assert_eq!(classify_error(4, 0), PlaybackError::Unsupported);
        assert_eq!(
            classify_error(3, 0xC00D5212u32 as i32),
            PlaybackError::Unsupported
        );
        assert_eq!(classify_error(3, 0), PlaybackError::Decode);
        assert_eq!(classify_error(2, 0), PlaybackError::Missing);
    }

    /// Porte do teste do app antigo: com a fila de acordar cheia, a busca e o
    /// passo de quadro continuam registrados nos bits.
    #[test]
    fn a_full_wake_queue_keeps_seek_and_frame_step_completion() {
        let (sender, receiver) = async_channel::bounded(1);
        sender.try_send(()).unwrap();
        let signals = Arc::new(AtomicU32::new(0));
        let notify: IMFMediaEngineNotify = Notify {
            signals: signals.clone(),
            wake: sender,
        }
        .into();
        unsafe {
            notify
                .EventNotify(MF_MEDIA_ENGINE_EVENT_SEEKED.0 as u32, 0, 0)
                .unwrap();
            notify
                .EventNotify(MF_MEDIA_ENGINE_EVENT_FRAMESTEPCOMPLETED.0 as u32, 0, 0)
                .unwrap();
        }
        assert_eq!(signals.swap(0, Ordering::AcqRel), SIG_SEEKED | SIG_STEPPED);
        assert!(receiver.try_recv().is_ok());
    }
}
