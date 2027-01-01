//! Visualizador de mídia — **Não existe no coss ui** (extensão do
//! coss-gpui).
//!
//! A tela que abre uma foto, um vídeo, uma música, um PDF ou outro arquivo de
//! uma conversa, por cima da janela inteira. O coss não tem visualizador
//! (o chat dele não tem anexos); a tela é só a composição de peças próprias,
//! cada uma com página, estados e roteiros, montadas com componentes
//! portados. Não toca nem lê nada: recebe o estado ([`ViewerContent`], com o
//! [`PlaybackState`] do player) e as capacidades do aplicativo e devolve
//! intenções ([`ViewerIntent`]). Quem abre o arquivo, baixa, toca e guarda é
//! o aplicativo.
//!
//! | Parte | Componente |
//! |---|---|
//! | fundo | `bg-background` do tema (claro ou escuro), como o resto da janela |
//! | cabeçalho | [`crate::MediaViewerHeader`]: autor, data, posição "3 de 15", guardar, abrir e fechar |
//! | palco e setas de anexo | [`crate::MediaStage`] e [`crate::media_stage::pan_zoom`] (foto, página, vídeo; pela roda com [`MediaViewer::wheel_zoom`]) |
//! | vídeo | o quadro da placa de vídeo (elemento `surface`) ou da CPU (`img`) |
//! | música | capa `rounded-xl` ou o [`crate::EmptyMedia`] com o ícone [`IconName::Music`] |
//! | área de controles | sempre presente, [`CONTROLS_HEIGHT`] px: [`crate::MediaPlayerControls`] (vídeo, música); [`crate::PageNavigator`] no meio e [`crate::ZoomControls`] à direita (PDF); só o zoom (foto); vazia nos outros |
//! | carregando | [`crate::Spinner`]; baixando, [`crate::Progress`] |
//! | erro, arquivo sem prévia | [`crate::Empty`] com ícone, título, descrição e botões |
//! | miniaturas | [`crate::ThumbnailStrip`] |
//! | linhas | [`crate::Separator`] |
//! | foco | preso dentro (`focus_trap`), papel de diálogo; Esc fecha |
//!
//! **Layout estável.** Cabeçalho, palco, setas, área de controles e faixa
//! têm o mesmo lugar e o mesmo tamanho para qualquer tipo de anexo e
//! qualquer estado (carregando, baixando, erro): só o conteúdo muda. As
//! ações do cabeçalho não dependem do tipo; o zoom fica na área de
//! controles, sempre à direita.
//!
//! **Duas navegações.** As setas laterais (esquerda e direita) trocam de
//! anexo; o cabeçalho diz a posição ("3 de 15"). As páginas de um PDF
//! trocam pelas setas para cima e para baixo da área de controles, ao lado
//! de "Página 3 de 120".
//!
//! **Teclado** (contexto `MediaViewer`): Esc fecha; ←/→ anterior e próximo;
//! Espaço ou K toca e pausa; J e L voltam e avançam 5 s; M liga e desliga o
//! som; `+`, `-` e `0` aproximam, afastam e voltam ao tamanho que cabe;
//! Page Up e Page Down (ou ↑ e ↓) trocam a página do PDF. Um controle com o
//! foco fica com as teclas dele (as setas no [`crate::Slider`], o Espaço no
//! [`crate::Button`]), como em qualquer formulário; num botão, as setas
//! ainda trocam de item.
//!
//! **Janela.** O visualizador cobre a janela inteira: o cabeçalho fica no
//! lugar da barra de título ([`MediaViewer::header_height`] com a altura
//! dela), o espaço livre arrasta a janela ([`MediaViewer::drag_region`]) e,
//! se o aplicativo quiser, os controles da janela vão no fim
//! ([`MediaViewer::header_end`]).
//!
//! **Foco ao fechar.** Quem abriu guarda o foco anterior e o devolve na
//! intenção [`ViewerIntent::Close`] (a bolha pode ter saído da lista
//! virtual: o aplicativo decide onde o foco cai).

use std::rc::Rc;
use std::sync::Arc;
use std::time::Duration;

use crate::button::{Button, ButtonVariant};
use crate::empty::{Empty, EmptyContent, EmptyHeader, EmptyMedia, EmptyMediaVariant};
use crate::icon::IconName;
use crate::kit::base::FocusTrapElement as _;
use crate::kit::base::actions::Cancel;
use crate::kit::{
    AnyElement, App, ElementId, FocusHandle, FontWeight, ImageSource, InteractiveElement as _,
    IntoElement, KeyBinding, ObjectFit, ParentElement as _, Pixels, RenderImage, RenderOnce, Role,
    SharedString, StatefulInteractiveElement as _, Styled as _, StyledImage as _, Window, div, img,
    prelude::FluentBuilder as _, px,
};
use crate::media::playback::{PlaybackIntent, PlaybackState, PlaybackStatus, VideoFrame};
use crate::media_controls::{MediaPlayerControls, PlayerLabels};
use crate::media_header::{HeaderAction, MediaViewerHeader};
use crate::media_stage::{MediaStage, StageLabels, pan_zoom_fit, pan_zoom_wheel};
use crate::page_navigator::{PageLabels, PageNavigator};
use crate::progress::Progress;
use crate::separator::Separator;
use crate::spinner::Spinner;
use crate::theme::ActiveTheme as _;
use crate::thumbnail_strip::{ThumbnailItem, ThumbnailStrip};
pub use crate::zoom_controls::{ZOOM_MAX, ZOOM_MIN, ZOOM_STEP, step_zoom};
use crate::zoom_controls::{ZoomControls, ZoomLabels};

const CONTEXT: &str = "MediaViewer";

/// Passo das teclas J e L.
pub const SEEK_STEP: Duration = Duration::from_secs(5);
/// Altura da área de controles (a mesma para todo tipo de anexo).
pub const CONTROLS_HEIGHT: f32 = 56.;

crate::kit::actions!(
    media_viewer,
    [
        /// Item anterior.
        Previous,
        /// Próximo item.
        Next,
        /// Toca ou pausa.
        TogglePlay,
        /// Volta [`SEEK_STEP`].
        SeekBack,
        /// Avança [`SEEK_STEP`].
        SeekForward,
        /// Liga ou desliga o som.
        ToggleMute,
        /// Aproxima.
        ZoomIn,
        /// Afasta.
        ZoomOut,
        /// Volta ao tamanho que cabe.
        ZoomReset,
        /// Página anterior do PDF.
        PreviousPage,
        /// Próxima página do PDF.
        NextPage,
    ]
);

/// Os atalhos do visualizador.
pub fn init(cx: &mut App) {
    let c = Some(CONTEXT);
    cx.bind_keys([
        KeyBinding::new("escape", Cancel, c),
        KeyBinding::new("left", Previous, c),
        KeyBinding::new("right", Next, c),
        KeyBinding::new("space", TogglePlay, c),
        KeyBinding::new("k", TogglePlay, c),
        KeyBinding::new("j", SeekBack, c),
        KeyBinding::new("l", SeekForward, c),
        KeyBinding::new("m", ToggleMute, c),
        KeyBinding::new("=", ZoomIn, c),
        KeyBinding::new("+", ZoomIn, c),
        KeyBinding::new("shift-=", ZoomIn, c),
        KeyBinding::new("-", ZoomOut, c),
        KeyBinding::new("0", ZoomReset, c),
        KeyBinding::new("pageup", PreviousPage, c),
        KeyBinding::new("pagedown", NextPage, c),
        KeyBinding::new("up", PreviousPage, c),
        KeyBinding::new("down", NextPage, c),
    ]);
}

/// O tipo de um item (miniatura, ícone, controles).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ViewerKind {
    Image,
    Video,
    Audio,
    Pdf,
    Document,
}

impl ViewerKind {
    fn icon(self) -> IconName {
        match self {
            Self::Image => IconName::Image,
            Self::Video => IconName::Film,
            Self::Audio => IconName::Music,
            Self::Pdf | Self::Document => IconName::FileText,
        }
    }

    /// O código do tipo nas medidas dos roteiros.
    fn code(self) -> f32 {
        match self {
            Self::Image => 1.,
            Self::Video => 2.,
            Self::Audio => 3.,
            Self::Pdf => 4.,
            Self::Document => 5.,
        }
    }
}

/// Um item da galeria da conversa.
#[derive(Clone)]
pub struct ViewerItem {
    pub kind: ViewerKind,
    /// Nome para leitores de tela e miniatura sem imagem.
    pub name: SharedString,
    pub thumbnail: Option<ImageSource>,
}

/// Quem mandou e quando (o cabeçalho).
#[derive(Clone, Default)]
pub struct ViewerSender {
    pub name: SharedString,
    pub avatar: Option<ImageSource>,
    /// "Hoje às 14:32".
    pub subtitle: SharedString,
}

/// O que o palco mostra.
#[derive(Clone)]
pub enum ViewerContent {
    /// Abrindo (antes do primeiro quadro, da imagem ou da página).
    Loading,
    /// Baixando, de 0 a 1.
    Downloading {
        progress: f32,
    },
    /// Não abriu: o texto vem do aplicativo.
    Failed {
        title: SharedString,
        description: SharedString,
        /// Mostra "Tentar de novo" ([`ViewerIntent::Retry`]).
        retry: bool,
        /// Mostra "Abrir no programa padrão" ([`ViewerIntent::OpenExternal`]).
        open_external: bool,
    },
    Image(ImageSource),
    Video {
        frame: Option<VideoFrame>,
        state: PlaybackState,
    },
    Audio {
        cover: Option<ImageSource>,
        title: SharedString,
        artist: SharedString,
        state: PlaybackState,
    },
    Pdf {
        /// A página atual desenhada (`None`: ainda desenhando).
        page: Option<Arc<RenderImage>>,
        /// Página atual (de 0).
        index: usize,
        count: usize,
    },
    /// Sem prévia: nome, "PDF · 2 MB" e os botões de abrir e guardar.
    Document {
        name: SharedString,
        detail: SharedString,
        thumbnail: Option<ImageSource>,
    },
}

impl ViewerContent {
    fn playback(&self) -> Option<&PlaybackState> {
        match self {
            Self::Video { state, .. } | Self::Audio { state, .. } => Some(state),
            _ => None,
        }
    }

    /// Foto, página e vídeo ampliam (o vídeo pelo teclado e pela roda: a
    /// área de controles dele é do player).
    fn zoomable(&self) -> bool {
        matches!(self, Self::Image(_) | Self::Pdf { .. } | Self::Video { .. })
    }
}

/// O que a pessoa pediu.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ViewerIntent {
    Close,
    Previous,
    Next,
    Select(usize),
    Playback(PlaybackIntent),
    /// O zoom novo (já limitado a [`ZOOM_MIN`]..[`ZOOM_MAX`]).
    Zoom(f32),
    /// Página nova do PDF (de 0).
    Page(usize),
    OpenExternal,
    Save,
    Retry,
}

/// Os textos (o aplicativo traduz).
#[derive(Clone)]
pub struct ViewerLabels {
    pub close: SharedString,
    /// Seta lateral: o anexo anterior.
    pub previous: SharedString,
    /// Seta lateral: o próximo anexo.
    pub next: SharedString,
    pub play: SharedString,
    pub pause: SharedString,
    pub mute: SharedString,
    pub unmute: SharedString,
    pub seek: SharedString,
    pub volume: SharedString,
    pub zoom_in: SharedString,
    pub zoom_out: SharedString,
    /// Dica da porcentagem do zoom (volta ao tamanho que cabe).
    pub zoom_reset: SharedString,
    pub save: SharedString,
    pub open_external: SharedString,
    pub retry: SharedString,
    pub previous_page: SharedString,
    pub next_page: SharedString,
    /// "Página {page} de {count}".
    pub page: SharedString,
    /// A posição do anexo no cabeçalho: "{index} de {count}".
    pub position: SharedString,
    pub downloading: SharedString,
}

impl Default for ViewerLabels {
    fn default() -> Self {
        Self {
            close: "Close".into(),
            previous: "Previous attachment".into(),
            next: "Next attachment".into(),
            play: "Play".into(),
            pause: "Pause".into(),
            mute: "Mute".into(),
            unmute: "Unmute".into(),
            seek: "Seek".into(),
            volume: "Volume".into(),
            zoom_in: "Zoom in".into(),
            zoom_out: "Zoom out".into(),
            zoom_reset: "Fit to screen".into(),
            save: "Save".into(),
            open_external: "Open in default app".into(),
            retry: "Try again".into(),
            previous_page: "Previous page".into(),
            next_page: "Next page".into(),
            page: "Page {page} of {count}".into(),
            position: "{index} of {count}".into(),
            downloading: "Downloading…".into(),
        }
    }
}

type IntentHandler = Rc<dyn Fn(ViewerIntent, &mut Window, &mut App)>;

/// O visualizador. Sem estado: o aplicativo guarda o item atual, o zoom e o
/// player, e redesenha com o que mudou.
#[derive(IntoElement)]
pub struct MediaViewer {
    id: ElementId,
    focus: FocusHandle,
    items: Vec<ViewerItem>,
    index: usize,
    position: Option<(usize, usize)>,
    content: ViewerContent,
    sender: Option<ViewerSender>,
    zoom: f32,
    wheel_zoom: bool,
    can_save: bool,
    can_open_external: bool,
    labels: ViewerLabels,
    header_height: f32,
    header_end: Option<AnyElement>,
    drag_region: bool,
    avatar: bool,
    fit: Option<SharedString>,
    on_intent: Option<IntentHandler>,
}

impl MediaViewer {
    /// `focus`: o foco do visualizador (preso dentro dele). Foque-o ao abrir.
    pub fn new(id: impl Into<ElementId>, focus: &FocusHandle, content: ViewerContent) -> Self {
        Self {
            id: id.into(),
            focus: focus.clone(),
            items: Vec::new(),
            index: 0,
            position: None,
            content,
            sender: None,
            zoom: 1.,
            wheel_zoom: false,
            can_save: false,
            can_open_external: false,
            labels: ViewerLabels::default(),
            header_height: crate::media_header::HEADER_HEIGHT,
            header_end: None,
            drag_region: false,
            avatar: true,
            fit: None,
            on_intent: None,
        }
    }

    /// O cabeçalho sem o avatar: o que se abre não é de uma pessoa, e o nome do
    /// [`ViewerSender`] é o do arquivo. Sem [`Self::sender`], ele já não aparece.
    pub fn no_avatar(mut self) -> Self {
        self.avatar = false;
        self
    }

    /// O que os controles mostram no tamanho que cabe, no lugar de "100%"
    /// ([`ZoomControls::fit_label`]).
    pub fn fit_label(mut self, label: impl Into<SharedString>) -> Self {
        self.fit = Some(label.into());
        self
    }

    /// A galeria da conversa e o item atual (as miniaturas e as setas).
    pub fn items(mut self, items: Vec<ViewerItem>, index: usize) -> Self {
        self.index = index.min(items.len().saturating_sub(1));
        self.items = items;
        self
    }

    /// A posição no cabeçalho, de 1, quando a galeria é um recorte de uma
    /// maior (a conversa inteira): "120 de 342". Sem ela, a posição nos
    /// [`MediaViewer::items`].
    pub fn position(mut self, index: usize, count: usize) -> Self {
        self.position = Some((index, count));
        self
    }

    pub fn sender(mut self, sender: ViewerSender) -> Self {
        self.sender = Some(sender);
        self
    }

    /// O zoom da foto, da página ou do vídeo (1 = o tamanho que cabe).
    pub fn zoom(mut self, zoom: f32) -> Self {
        self.zoom = zoom.clamp(ZOOM_MIN, ZOOM_MAX);
        self
    }

    /// A roda do mouse (e a pinça do trackpad) amplia a foto, a página e o
    /// vídeo, ancorada no cursor, e emite [`ViewerIntent::Zoom`]; ampliada, a
    /// mídia anda pelo arraste. Sem esta opção, a roda só anda com a mídia
    /// ampliada. Gestos e números em [`crate::media_stage::pan_zoom_wheel`].
    pub fn wheel_zoom(mut self, wheel_zoom: bool) -> Self {
        self.wheel_zoom = wheel_zoom;
        self
    }

    /// Mostra "Guardar" ([`ViewerIntent::Save`]).
    pub fn can_save(mut self, can: bool) -> Self {
        self.can_save = can;
        self
    }

    /// Mostra "Abrir no programa padrão" ([`ViewerIntent::OpenExternal`]).
    pub fn can_open_external(mut self, can: bool) -> Self {
        self.can_open_external = can;
        self
    }

    pub fn labels(mut self, labels: ViewerLabels) -> Self {
        self.labels = labels;
        self
    }

    /// Altura do cabeçalho: a da barra de título do aplicativo, que ele
    /// cobre (padrão [`crate::media_header::HEADER_HEIGHT`]).
    pub fn header_height(mut self, height: f32) -> Self {
        self.header_height = height;
        self
    }

    /// Elemento no fim do cabeçalho, depois do fechar (os controles da
    /// janela, se o aplicativo os quiser ali).
    pub fn header_end(mut self, element: impl IntoElement) -> Self {
        self.header_end = Some(element.into_any_element());
        self
    }

    /// O espaço livre do cabeçalho arrasta a janela (a barra de título do
    /// aplicativo fica coberta pelo visualizador).
    pub fn drag_region(mut self, drag: bool) -> Self {
        self.drag_region = drag;
        self
    }

    pub fn on_intent(
        mut self,
        handler: impl Fn(ViewerIntent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_intent = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for MediaViewer {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let aspect = content_aspect(&self.content, window, cx);
        let theme = *cx.theme();
        let id = self.id.clone();
        let handler = self.on_intent.clone();
        let emit = {
            let handler = handler.clone();
            move |intent: ViewerIntent, window: &mut Window, cx: &mut App| {
                if let Some(handler) = &handler {
                    handler(intent, window, cx);
                }
            }
        };
        let on = |intent: ViewerIntent| {
            let emit = emit.clone();
            move |window: &mut Window, cx: &mut App| emit(intent, window, cx)
        };
        let count = self.items.len();
        let index = self.index;
        let has_previous = index > 0;
        let has_next = index + 1 < count;
        let playback = self.content.playback().cloned();
        let zoomable = self.content.zoomable();
        let zoom = self.zoom;
        let page = match &self.content {
            ViewerContent::Pdf { index, count, .. } => Some((*index, *count)),
            _ => None,
        };
        let labels = self.labels.clone();
        let kind = self.items.get(index).map(|item| item.kind);
        let name = self
            .items
            .get(index)
            .map(|item| item.name.clone())
            .unwrap_or_default();

        // Cabeçalho: as ações não dependem do tipo do anexo.
        let show_avatar = self.avatar && self.sender.is_some();
        let sender = self.sender.clone().unwrap_or_default();
        let (shown, total) = self.position.unwrap_or((index + 1, count));
        let position = (total > 1).then(|| {
            SharedString::from(
                labels
                    .position
                    .replace("{index}", &shown.to_string())
                    .replace("{count}", &total.to_string()),
            )
        });
        let action = |part, icon, label: SharedString, intent| HeaderAction {
            part,
            icon,
            label,
            on_click: Rc::new(on(intent)),
        };
        let mut header = MediaViewerHeader::new(id.clone(), sender.name.clone())
            .avatar(sender.avatar.clone())
            .subtitle(sender.subtitle.clone())
            .position(position)
            .height(self.header_height)
            .drag_region(self.drag_region)
            .end(self.header_end)
            .when(!show_avatar, MediaViewerHeader::no_avatar);
        if self.can_save {
            header = header.action(action(
                "save",
                IconName::Download,
                labels.save.clone(),
                ViewerIntent::Save,
            ));
        }
        if self.can_open_external {
            header = header.action(action(
                "open-external",
                IconName::ExternalLink,
                labels.open_external.clone(),
                ViewerIntent::OpenExternal,
            ));
        }
        let header = header.close(action(
            "close",
            IconName::X,
            labels.close.clone(),
            ViewerIntent::Close,
        ));

        // Palco: o mesmo tamanho para todo tipo; as setas na metade dele.
        let stage = MediaStage::new(
            id.clone(),
            stage(
                &self.content,
                &id,
                (zoom, self.wheel_zoom, aspect),
                &labels,
                &handler,
                &theme,
                self.can_open_external,
            ),
        )
        .value(index as f32 * 10. + kind.map(ViewerKind::code).unwrap_or(0.))
        .arrows(count > 1)
        .on_previous(has_previous.then(|| on(ViewerIntent::Previous)))
        .on_next(has_next.then(|| on(ViewerIntent::Next)))
        .labels(StageLabels {
            previous: labels.previous.clone(),
            next: labels.next.clone(),
        });

        // Área de controles: sempre a mesma altura; o player ocupa a linha,
        // as páginas ficam no meio e o zoom sempre à direita.
        let zoom_controls = || {
            let emit = emit.clone();
            ZoomControls::new(id.clone(), zoom)
                .when_some(self.fit.clone(), |this, text| this.fit_label(text))
                .labels(ZoomLabels {
                    zoom_in: labels.zoom_in.clone(),
                    zoom_out: labels.zoom_out.clone(),
                    reset: labels.zoom_reset.clone(),
                })
                .on_change(move |to, window, cx| emit(ViewerIntent::Zoom(to), window, cx))
        };
        let (center, end): (Option<AnyElement>, Option<AnyElement>) = match (&playback, page) {
            (Some(_), _) => (None, None),
            (None, Some((page, pages))) => {
                let emit = emit.clone();
                (
                    Some(
                        PageNavigator::new(id.clone(), page, pages)
                            .labels(PageLabels {
                                previous_page: labels.previous_page.clone(),
                                next_page: labels.next_page.clone(),
                                page_of: labels.page.clone(),
                            })
                            .on_change(move |to, window, cx| {
                                emit(ViewerIntent::Page(to), window, cx)
                            })
                            .into_any_element(),
                    ),
                    Some(zoom_controls().into_any_element()),
                )
            }
            (None, None) if zoomable => (None, Some(zoom_controls().into_any_element())),
            _ => (None, None),
        };
        let controls = div()
            .relative()
            .flex()
            .flex_none()
            .h(px(CONTROLS_HEIGHT))
            .px(px(16.))
            .items_center()
            .map(|this| match &playback {
                Some(state) => {
                    let emit = emit.clone();
                    this.child(
                        MediaPlayerControls::new(id.clone(), state.clone())
                            .labels(PlayerLabels {
                                play: labels.play.clone(),
                                pause: labels.pause.clone(),
                                mute: labels.mute.clone(),
                                unmute: labels.unmute.clone(),
                                seek: labels.seek.clone(),
                                volume: labels.volume.clone(),
                            })
                            .on_intent(move |intent, window, cx| {
                                emit(ViewerIntent::Playback(intent), window, cx)
                            }),
                    )
                }
                None => this
                    .child(div().flex_1())
                    .children(center)
                    .child(div().flex().flex_1().justify_end().children(end)),
            })
            .children(crate::probe::here(
                || crate::probe::key(&id, "controls"),
                "viewer-controls",
                crate::probe::square(),
                Some(kind.map(ViewerKind::code).unwrap_or(0.)),
            ));

        // Miniaturas.
        let strip = (count > 1).then(|| {
            let emit = emit.clone();
            ThumbnailStrip::new(
                id.clone(),
                self.items
                    .iter()
                    .map(|item| ThumbnailItem {
                        icon: item.kind.icon(),
                        name: item.name.clone(),
                        thumbnail: item.thumbnail.clone(),
                    })
                    .collect(),
                index,
            )
            .on_select(move |i, window, cx| emit(ViewerIntent::Select(i), window, cx))
        });

        // Teclado.
        let seek_by = |forward: bool| {
            let ms = SEEK_STEP.as_millis() as i64;
            ViewerIntent::Playback(PlaybackIntent::SeekBy(if forward { ms } else { -ms }))
        };
        let close = on(ViewerIntent::Close);
        let previous = has_previous.then(|| on(ViewerIntent::Previous));
        let next = has_next.then(|| on(ViewerIntent::Next));
        let has_player = playback
            .as_ref()
            .is_some_and(|s| s.status == PlaybackStatus::Ready);
        let toggle = has_player.then(|| on(ViewerIntent::Playback(PlaybackIntent::TogglePlay)));
        let back = has_player.then(|| on(seek_by(false)));
        let forward = has_player.then(|| on(seek_by(true)));
        let mute = has_player.then(|| on(ViewerIntent::Playback(PlaybackIntent::ToggleMute)));
        let zoom_in =
            (zoomable && zoom < ZOOM_MAX).then(|| on(ViewerIntent::Zoom(step_zoom(zoom, true))));
        let zoom_out =
            (zoomable && zoom > ZOOM_MIN).then(|| on(ViewerIntent::Zoom(step_zoom(zoom, false))));
        let zoom_reset = (zoomable && zoom != 1.).then(|| on(ViewerIntent::Zoom(1.)));
        let page_up = page.and_then(|(i, _)| (i > 0).then(|| on(ViewerIntent::Page(i - 1))));
        let page_down = page.and_then(|(i, n)| (i + 1 < n).then(|| on(ViewerIntent::Page(i + 1))));

        // Com um controle focado (o Slider, um botão), as setas e o Espaço
        // são dele: o atalho propaga, e as setas que ele não usou (num botão)
        // ainda trocam de item pelo `on_key_down` daqui, que só as recebe se
        // o controle não as consumiu.
        let root_focus = self.focus.clone();
        let (fallback_previous, fallback_next) = (previous.clone(), next.clone());
        let fallback_focus = self.focus.clone();
        let only_root = move |window: &Window| root_focus.is_focused(window);
        let (only_root_next, only_root_toggle) = (only_root.clone(), only_root.clone());
        div()
            .id(id.clone())
            .absolute()
            .inset_0()
            .flex()
            .flex_col()
            .bg(theme.background)
            .text_color(theme.foreground)
            .occlude()
            .role(Role::Dialog)
            .aria_label(name)
            .key_context(CONTEXT)
            .track_focus(&self.focus)
            .on_action(move |_: &Cancel, window, cx| close(window, cx))
            .when_some(previous, |this, f| {
                this.on_action(move |_: &Previous, window, cx| {
                    if only_root(window) {
                        f(window, cx)
                    } else {
                        cx.propagate()
                    }
                })
            })
            .when_some(next, |this, f| {
                this.on_action(move |_: &Next, window, cx| {
                    if only_root_next(window) {
                        f(window, cx)
                    } else {
                        cx.propagate()
                    }
                })
            })
            .when_some(toggle, |this, f| {
                this.on_action(move |_: &TogglePlay, window, cx| {
                    if only_root_toggle(window) {
                        f(window, cx)
                    } else {
                        cx.propagate()
                    }
                })
            })
            .on_key_down(move |event, window, cx| {
                let keystroke = &event.keystroke;
                if fallback_focus.is_focused(window) || keystroke.modifiers.modified() {
                    return;
                }
                let action = match keystroke.key.as_str() {
                    "left" => fallback_previous.as_ref(),
                    "right" => fallback_next.as_ref(),
                    _ => None,
                };
                if let Some(f) = action {
                    f(window, cx);
                    cx.stop_propagation();
                }
            })
            .when_some(back, |this, f| {
                this.on_action(move |_: &SeekBack, window, cx| f(window, cx))
            })
            .when_some(forward, |this, f| {
                this.on_action(move |_: &SeekForward, window, cx| f(window, cx))
            })
            .when_some(mute, |this, f| {
                this.on_action(move |_: &ToggleMute, window, cx| f(window, cx))
            })
            .when_some(zoom_in, |this, f| {
                this.on_action(move |_: &ZoomIn, window, cx| f(window, cx))
            })
            .when_some(zoom_out, |this, f| {
                this.on_action(move |_: &ZoomOut, window, cx| f(window, cx))
            })
            .when_some(zoom_reset, |this, f| {
                this.on_action(move |_: &ZoomReset, window, cx| f(window, cx))
            })
            .when_some(page_up, |this, f| {
                this.on_action(move |_: &PreviousPage, window, cx| f(window, cx))
            })
            .when_some(page_down, |this, f| {
                this.on_action(move |_: &NextPage, window, cx| f(window, cx))
            })
            .on_scroll(|_, _, cx| cx.stop_propagation())
            .child(header)
            .child(Separator::horizontal())
            .child(stage)
            .child(Separator::horizontal())
            .child(controls)
            .when_some(strip, |this, strip| {
                this.child(Separator::horizontal()).child(strip)
            })
            .focus_trap((id.clone(), "trap"), &self.focus)
    }
}

/// A proporção (largura ÷ altura) da mídia já carregada: a página, o quadro
/// do vídeo, a foto. Sem carga (ou foto num cache de imagens do aplicativo,
/// que esta busca não consulta para não carregar duas vezes), `None`.
fn content_aspect(content: &ViewerContent, window: &mut Window, cx: &mut App) -> Option<f32> {
    let ratio = |size: crate::kit::Size<crate::kit::DevicePixels>| {
        (size.width.0 > 0 && size.height.0 > 0).then(|| size.width.0 as f32 / size.height.0 as f32)
    };
    match content {
        ViewerContent::Image(ImageSource::Render(image)) => ratio(image.size(0)),
        ViewerContent::Image(ImageSource::Resource(resource)) => window
            .get_asset::<crate::kit::ImgResourceLoader>(resource, cx)
            .and_then(Result::ok)
            .and_then(|image| ratio(image.size(0))),
        ViewerContent::Image(ImageSource::Custom(load)) => load(window, cx)
            .and_then(Result::ok)
            .and_then(|image| ratio(image.size(0))),
        ViewerContent::Pdf {
            page: Some(page), ..
        } => ratio(page.size(0)),
        ViewerContent::Video {
            frame: Some(VideoFrame::Cpu(image)),
            ..
        } => ratio(image.size(0)),
        #[cfg(all(
            feature = "gpui-anjos",
            not(any(target_os = "macos", target_os = "ios"))
        ))]
        ViewerContent::Video {
            frame: Some(VideoFrame::Gpu(texture)),
            ..
        } => ratio(texture.size()),
        _ => None,
    }
}

/// O conteúdo do palco. `(zoom, wheel_zoom, aspect)`: o zoom, se a roda
/// amplia e a proporção da mídia ([`content_aspect`]).
fn stage(
    content: &ViewerContent,
    id: &ElementId,
    (zoom, wheel_zoom, aspect): (f32, bool, Option<f32>),
    labels: &ViewerLabels,
    handler: &Option<IntentHandler>,
    theme: &crate::Theme,
    can_open_external: bool,
) -> AnyElement {
    let probe = |kind: &'static str, value: Option<f32>| {
        crate::probe::here(
            || crate::probe::key(id, "content"),
            kind,
            crate::probe::square(),
            value,
        )
    };
    // A foto, a página ou o vídeo: o palco menos a margem, vezes o zoom,
    // centrada ([`pan_zoom`]; pela roda, [`pan_zoom_wheel`]).
    // Com a proporção da mídia, a caixa é a da mídia e o arraste para na
    // borda dela ([`pan_zoom_fit`]).
    let zoomed = |zoom: f32, picture: Box<dyn FnOnce(Pixels, Pixels) -> AnyElement>| match (
        wheel_zoom,
        handler.clone(),
    ) {
        (true, Some(handler)) => pan_zoom_wheel(
            id,
            zoom,
            aspect,
            move |to, window, cx| handler(ViewerIntent::Zoom(to), window, cx),
            picture,
        ),
        _ => pan_zoom_fit(id, zoom, aspect, picture),
    };
    match content {
        ViewerContent::Loading => div()
            .relative()
            .child(Spinner::new().size(24.))
            .children(probe("viewer-loading", None))
            .into_any_element(),
        ViewerContent::Downloading { progress } => div()
            .relative()
            .flex()
            .flex_col()
            .w(px(256.))
            .gap(px(8.))
            .child(
                div()
                    .text_size(px(14.))
                    .line_height(px(20.))
                    .text_color(theme.muted_foreground)
                    .child(labels.downloading.clone()),
            )
            .child(Progress::new(Some(progress.clamp(0., 1.) * 100.)).id((id.clone(), "progress")))
            .children(crate::probe::here(
                || crate::probe::key(id, "progress"),
                "viewer-progress",
                crate::probe::square(),
                Some(*progress),
            ))
            .into_any_element(),
        ViewerContent::Failed {
            title,
            description,
            retry,
            open_external,
        } => {
            let mut buttons: Vec<AnyElement> = Vec::new();
            if *retry {
                buttons.push(text_button(
                    id,
                    "retry",
                    IconName::RefreshCw,
                    labels.retry.clone(),
                    ButtonVariant::Outline,
                    ViewerIntent::Retry,
                    handler,
                ));
            }
            if *open_external && can_open_external {
                buttons.push(text_button(
                    id,
                    "fallback-open",
                    IconName::ExternalLink,
                    labels.open_external.clone(),
                    ButtonVariant::Default,
                    ViewerIntent::OpenExternal,
                    handler,
                ));
            }
            div()
                .relative()
                .child(
                    Empty::new()
                        .header(
                            EmptyHeader::new()
                                .media(
                                    EmptyMedia::icon(IconName::TriangleAlert)
                                        .variant(EmptyMediaVariant::Icon),
                                )
                                .title(title.clone())
                                .description(description.clone()),
                        )
                        .when(!buttons.is_empty(), |this| {
                            this.content(
                                EmptyContent::new()
                                    .child(div().flex().gap(px(8.)).children(buttons)),
                            )
                        }),
                )
                .children(probe("viewer-error", None))
                .into_any_element()
        }
        ViewerContent::Image(source) => div()
            .absolute()
            .inset_0()
            .child(zoomed(zoom, {
                let source = source.clone();
                let image_id = (id.clone(), "image");
                Box::new(move |w, h| {
                    img(source)
                        .id(image_id)
                        .w(w)
                        .h(h)
                        .aspect_ratio(w / h.max(px(1.)))
                        .object_fit(ObjectFit::Contain)
                        .into_any_element()
                })
            }))
            .children(probe("viewer-image", Some(zoom)))
            .into_any_element(),
        ViewerContent::Pdf { page: None, .. } => div()
            .relative()
            .child(Spinner::new().size(24.))
            .children(probe("viewer-loading", None))
            .into_any_element(),
        ViewerContent::Pdf {
            page: Some(page), ..
        } => div()
            .absolute()
            .inset_0()
            .child(zoomed(zoom, {
                let page = page.clone();
                Box::new(move |w, h| {
                    img(ImageSource::Render(page))
                        .w(w)
                        .h(h)
                        .aspect_ratio(w / h.max(px(1.)))
                        .object_fit(ObjectFit::Contain)
                        .into_any_element()
                })
            }))
            .children(probe("viewer-pdf", Some(zoom)))
            .into_any_element(),
        ViewerContent::Video { frame, state } => {
            let picture = match frame.clone() {
                #[cfg(all(
                    feature = "gpui-anjos",
                    not(any(target_os = "macos", target_os = "ios"))
                ))]
                Some(VideoFrame::Gpu(texture)) => zoomed(
                    zoom,
                    Box::new(move |w, h| {
                        crate::kit::surface(texture)
                            .w(w)
                            .h(h)
                            .aspect_ratio(w / h.max(px(1.)))
                            .object_fit(ObjectFit::Contain)
                            .into_any_element()
                    }),
                ),
                Some(VideoFrame::Cpu(image)) => zoomed(
                    zoom,
                    Box::new(move |w, h| {
                        img(ImageSource::Render(image))
                            .w(w)
                            .h(h)
                            .aspect_ratio(w / h.max(px(1.)))
                            .object_fit(ObjectFit::Contain)
                            .into_any_element()
                    }),
                ),
                // Na Apple o `surface` do GPUI só desenha `CVPixelBuffer`; um
                // motor de lá entrega o quadro pela CPU.
                #[cfg(all(feature = "gpui-anjos", any(target_os = "macos", target_os = "ios")))]
                Some(VideoFrame::Gpu(_)) => div().into_any_element(),
                None => div().into_any_element(),
            };
            let busy = state.status == PlaybackStatus::Loading || state.seeking && frame.is_none();
            div()
                .absolute()
                .inset_0()
                .child(picture)
                .when(busy, |this| {
                    this.child(
                        div()
                            .absolute()
                            .inset_0()
                            .flex()
                            .items_center()
                            .justify_center()
                            .child(Spinner::new().size(24.)),
                    )
                })
                .children(probe("viewer-video", Some(state.position.as_secs_f32())))
                .into_any_element()
        }
        ViewerContent::Audio {
            cover,
            title,
            artist,
            state,
        } => {
            let art = match cover {
                Some(source) => div()
                    .size(px(192.))
                    .rounded(px(12.))
                    .overflow_hidden()
                    .child(img(source.clone()).size_full().object_fit(ObjectFit::Cover))
                    .into_any_element(),
                None => EmptyMedia::icon(IconName::Music)
                    .variant(EmptyMediaVariant::Icon)
                    .into_any_element(),
            };
            div()
                .relative()
                .flex()
                .flex_col()
                .items_center()
                .gap(px(16.))
                .child(art)
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .items_center()
                        .child(
                            div()
                                .text_size(px(16.))
                                .line_height(px(24.))
                                .font_weight(FontWeight::MEDIUM)
                                .child(title.clone()),
                        )
                        .child(
                            div()
                                .text_size(px(14.))
                                .line_height(px(20.))
                                .text_color(theme.muted_foreground)
                                .child(artist.clone()),
                        ),
                )
                .children(probe("viewer-audio", Some(state.position.as_secs_f32())))
                .into_any_element()
        }
        ViewerContent::Document {
            name,
            detail,
            thumbnail,
        } => {
            let media = match thumbnail {
                Some(source) => EmptyMedia::new().child(
                    div()
                        .size(px(160.))
                        .rounded(px(12.))
                        .overflow_hidden()
                        .child(
                            img(source.clone())
                                .size_full()
                                .object_fit(ObjectFit::Contain),
                        ),
                ),
                None => EmptyMedia::icon(IconName::FileText).variant(EmptyMediaVariant::Icon),
            };
            let mut buttons: Vec<AnyElement> = Vec::new();
            if can_open_external {
                buttons.push(text_button(
                    id,
                    "document-open",
                    IconName::ExternalLink,
                    labels.open_external.clone(),
                    ButtonVariant::Default,
                    ViewerIntent::OpenExternal,
                    handler,
                ));
            }
            div()
                .relative()
                .child(
                    Empty::new()
                        .header(
                            EmptyHeader::new()
                                .media(media)
                                .title(name.clone())
                                .description(detail.clone()),
                        )
                        .when(!buttons.is_empty(), |this| {
                            this.content(
                                EmptyContent::new()
                                    .child(div().flex().gap(px(8.)).children(buttons)),
                            )
                        }),
                )
                .children(probe("viewer-document", None))
                .into_any_element()
        }
    }
}

/// Um botão com texto (erro, documento).
fn text_button(
    id: &ElementId,
    part: &'static str,
    icon: IconName,
    label: SharedString,
    variant: ButtonVariant,
    intent: ViewerIntent,
    handler: &Option<IntentHandler>,
) -> AnyElement {
    let handler = handler.clone();
    let button = Button::new((id.clone(), part))
        .variant(variant)
        .icon(icon)
        .label(label)
        .on_click(move |_, window, cx| {
            if let Some(handler) = &handler {
                handler(intent, window, cx);
            }
        });
    crate::probe::wrap(
        button,
        || crate::probe::key(id, part),
        "viewer-action",
        None,
        true,
    )
}
