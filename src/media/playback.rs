//! Reprodução de vídeo e música, sem motor — **não existe no coss ui**
//! (extensão do coss-gpui).
//!
//! O visualizador ([`crate::media_viewer`]) não toca nada: recebe o estado
//! ([`PlaybackState`]) e o quadro ([`VideoFrame`]) e devolve intenções. Quem
//! toca é um [`PlaybackEngine`]: o Media Foundation no Windows
//! ([`super::mf`], recurso `media-foundation`), um motor falso nos testes,
//! outro motor no Linux mais tarde. A [`MediaSession`] liga os dois: guarda o
//! motor, repassa os comandos e pede quadros à janela só enquanto toca.
//!
//! Contrato herdado do player do app antigo (`zapzap/src/video.rs`): um
//! player por vez, só arquivo local, um quadro em trânsito (o mais novo
//! substitui o anterior), erro de carga com mensagem clara, busca com o
//! vídeo pausado mostrando o quadro novo, e tudo solto ao fechar.

use crate::kit::{App, AppContext, Context, Entity, RenderImage, Size, Task, Window};
use std::{sync::Arc, time::Duration};

/// O quadro a desenhar.
#[derive(Clone, Debug)]
pub enum VideoFrame {
    /// Uma textura da placa de vídeo, no mesmo dispositivo do renderer (sem
    /// passar pela CPU). Desenhada pelo elemento `surface`. Só com o recurso
    /// `gpui-anjos`.
    #[cfg(feature = "gpui-anjos")]
    Gpu(crate::kit::ExternalTexture),
    /// Pixels na memória (caminho pela CPU, reserva medida).
    Cpu(Arc<RenderImage>),
}

impl PartialEq for VideoFrame {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            #[cfg(feature = "gpui-anjos")]
            (Self::Gpu(a), Self::Gpu(b)) => a == b,
            (Self::Cpu(a), Self::Cpu(b)) => Arc::ptr_eq(a, b),
            #[cfg(feature = "gpui-anjos")]
            _ => false,
        }
    }
}

/// Em que pé está a mídia.
#[derive(Clone, Debug, PartialEq, Default)]
pub enum PlaybackStatus {
    /// Abrindo o arquivo (antes dos metadados).
    #[default]
    Loading,
    /// Pronta: duração e trilhas conhecidas.
    Ready,
    /// Não abriu ou parou de tocar.
    Failed(PlaybackError),
}

/// Por que não tocou. O texto para a pessoa fica no aplicativo.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PlaybackError {
    /// O sistema não tem decodificador para o formato (abrir em outro
    /// programa resolve).
    Unsupported,
    /// O arquivo está danificado ou a decodificação falhou no meio.
    Decode,
    /// O arquivo sumiu ou não pôde ser lido.
    Missing,
    /// Outra falha do motor, com o detalhe técnico (para o registro).
    Other(String),
}

/// O que o visualizador precisa saber da reprodução.
#[derive(Clone, Debug, PartialEq)]
pub struct PlaybackState {
    pub status: PlaybackStatus,
    pub playing: bool,
    pub ended: bool,
    /// Buscando (entre o pedido e o quadro novo).
    pub seeking: bool,
    pub position: Duration,
    pub duration: Duration,
    pub muted: bool,
    /// Volume de 0 a 1.
    pub volume: f32,
    pub rate: f32,
    pub has_video: bool,
    pub has_audio: bool,
    /// Tamanho de exibição (já girado), quando há vídeo.
    pub video_size: Option<Size<u32>>,
}

impl Default for PlaybackState {
    fn default() -> Self {
        Self {
            status: PlaybackStatus::Loading,
            playing: false,
            ended: false,
            seeking: false,
            position: Duration::ZERO,
            duration: Duration::ZERO,
            muted: false,
            volume: 1.,
            rate: 1.,
            has_video: false,
            has_audio: false,
            video_size: None,
        }
    }
}

impl PlaybackState {
    /// A posição de 0 a 1 (para o controle de busca).
    pub fn fraction(&self) -> f32 {
        if self.duration.is_zero() {
            0.
        } else {
            (self.position.as_secs_f32() / self.duration.as_secs_f32()).clamp(0., 1.)
        }
    }

    pub fn is_ready(&self) -> bool {
        self.status == PlaybackStatus::Ready
    }
}

/// Um motor de reprodução. Todos os métodos rodam na thread da interface.
pub trait PlaybackEngine {
    /// Chamado a cada quadro enquanto a sessão pede quadros, e quando o
    /// motor acorda a sessão ([`PlaybackEngine::wake`]). Atualiza o estado e,
    /// se houver quadro novo, o devolve.
    fn poll(&mut self, window: &mut Window, cx: &mut App) -> Option<VideoFrame>;
    fn state(&self) -> &PlaybackState;
    fn play(&mut self);
    fn pause(&mut self);
    /// Busca até `to` (limitado à duração). Pausado, mostra o quadro novo.
    fn seek(&mut self, to: Duration);
    fn set_muted(&mut self, muted: bool);
    fn set_volume(&mut self, volume: f32);
    fn set_rate(&mut self, rate: f32);
    /// Um canal que recebe um sinal quando algo muda fora dos quadros
    /// (metadados, busca concluída, erro, fim). `None`: o motor só muda
    /// dentro do [`PlaybackEngine::poll`].
    fn wake(&self) -> Option<async_channel::Receiver<()>> {
        None
    }
    /// Solta tudo agora (o `Drop` também solta).
    fn close(&mut self, window: &mut Window, cx: &mut App);
    /// O motor concreto (medidas, testes).
    fn as_any(&self) -> &dyn std::any::Any;
}

/// O que o visualizador pede à reprodução.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PlaybackIntent {
    TogglePlay,
    Seek(Duration),
    /// Pula `n` milissegundos para a frente ou para trás.
    SeekBy(i64),
    ToggleMute,
    SetVolume(f32),
    SetRate(f32),
}

/// Liga um motor ao visualizador: comandos, quadro atual e o pedido de
/// quadros à janela só enquanto toca (sem animação ociosa).
pub struct MediaSession {
    engine: Option<Box<dyn PlaybackEngine>>,
    state: PlaybackState,
    frame: Option<VideoFrame>,
    /// Abertura a que esta sessão pertence: a resposta de uma abertura antiga
    /// (troca rápida de anexo, tentar de novo) é descartada por ela.
    token: u64,
    _wake: Option<Task<()>>,
}

impl MediaSession {
    pub fn new(engine: Box<dyn PlaybackEngine>, token: u64, cx: &mut App) -> Entity<Self> {
        cx.new(|cx: &mut Context<Self>| {
            let wake = engine.wake().map(|wake| {
                cx.spawn(async move |this, cx| {
                    while wake.recv().await.is_ok() {
                        if this.update(cx, |_, cx| cx.notify()).is_err() {
                            break;
                        }
                    }
                })
            });
            let state = engine.state().clone();
            Self {
                engine: Some(engine),
                state,
                frame: None,
                token,
                _wake: wake,
            }
        })
    }

    pub fn token(&self) -> u64 {
        self.token
    }

    pub fn state(&self) -> &PlaybackState {
        &self.state
    }

    pub fn frame(&self) -> Option<&VideoFrame> {
        self.frame.as_ref()
    }

    /// Lê o motor. Chame ao desenhar o visualizador: enquanto toca (ou
    /// carrega, ou busca), pede o próximo quadro à janela.
    pub fn sync(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(engine) = self.engine.as_mut() else {
            return;
        };
        if let Some(frame) = engine.poll(window, cx) {
            self.frame = Some(frame);
        }
        self.state = engine.state().clone();
        let busy = self.state.playing
            || self.state.seeking
            || self.state.status == PlaybackStatus::Loading;
        if busy {
            let entity = cx.entity().downgrade();
            window.on_next_frame(move |_, cx| {
                let _ = entity.update(cx, |_, cx| cx.notify());
            });
        }
    }

    pub fn apply(&mut self, intent: PlaybackIntent, cx: &mut Context<Self>) {
        let Some(engine) = self.engine.as_mut() else {
            return;
        };
        match intent {
            PlaybackIntent::TogglePlay => {
                if engine.state().playing {
                    engine.pause();
                } else {
                    engine.play();
                }
            }
            PlaybackIntent::Seek(to) => engine.seek(to),
            PlaybackIntent::SeekBy(ms) => {
                let now = engine.state().position.as_millis() as i64;
                let duration = engine.state().duration.as_millis() as i64;
                let to = (now + ms).clamp(0, duration.max(0));
                engine.seek(Duration::from_millis(to as u64));
            }
            PlaybackIntent::ToggleMute => {
                let state = engine.state();
                if state.volume == 0. {
                    // Volume arrastado até zero mostra o ícone de mudo: o
                    // clique devolve o som (senão alternaria um mudo invisível).
                    engine.set_muted(false);
                    engine.set_volume(1.);
                } else {
                    let muted = state.muted;
                    engine.set_muted(!muted);
                }
            }
            PlaybackIntent::SetVolume(volume) => engine.set_volume(volume.clamp(0., 1.)),
            PlaybackIntent::SetRate(rate) => engine.set_rate(rate),
        }
        self.state = engine.state().clone();
        cx.notify();
    }

    /// Fecha o motor e solta o quadro (a textura volta ao motor, que a solta).
    pub fn close(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.frame = None;
        if let Some(mut engine) = self.engine.take() {
            engine.close(window, cx);
        }
        self._wake = None;
        cx.notify();
    }

    /// O motor, para medidas e testes (`downcast_ref`).
    pub fn engine(&self) -> Option<&dyn std::any::Any> {
        self.engine.as_deref().map(|engine| engine.as_any())
    }

    pub fn is_closed(&self) -> bool {
        self.engine.is_none()
    }
}
