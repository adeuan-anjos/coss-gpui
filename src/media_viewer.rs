//! Visualizador de mídia — **Não existe no coss ui** (extensão do
//! coss-gpui).
//!
//! A tela que abre uma foto, um vídeo, uma música, um PDF ou outro arquivo de
//! uma conversa, por cima da janela inteira. O coss não tem visualizador
//! (o chat dele não tem anexos); o desenho é próprio, montado só com
//! componentes portados, e não toca nem lê nada: recebe o estado
//! ([`ViewerContent`], com o [`PlaybackState`] do player) e as capacidades
//! do aplicativo e devolve intenções ([`ViewerIntent`]). Quem abre o
//! arquivo, baixa, toca e guarda é o aplicativo.
//!
//! | Parte | De onde vem |
//! |---|---|
//! | fundo | `bg-background` do tema (claro ou escuro), como o resto da janela |
//! | cabeçalho | [`crate::Avatar`] 32, nome `text-sm font-medium` e data `text-xs text-muted-foreground` (os do [`crate::ChatMessageInfo`]), ações [`crate::Button`] `ghost` `icon` com [`crate::Tooltip`] |
//! | linhas | [`crate::Separator`] |
//! | anterior e próximo | [`crate::Button`] `outline` `icon` nas bordas do palco |
//! | foto, página do PDF | `img` com `object-contain`; zoom em múltiplos do tamanho que cabe |
//! | vídeo | o quadro da placa de vídeo (elemento `surface`) ou da CPU (`img`) |
//! | música | capa `rounded-xl` ou o [`crate::EmptyMedia`] com o ícone [`IconName::Music`] |
//! | barra do player | [`crate::Button`] `ghost`, [`crate::Slider`] (posição e volume), tempos `text-xs tabular-nums text-muted-foreground` |
//! | carregando | [`crate::Spinner`]; baixando, [`crate::Progress`] |
//! | erro, arquivo sem prévia | [`crate::Empty`] com ícone, título, descrição e botões |
//! | miniaturas | `img` `object-cover` `size-14 rounded-lg`; as outras com opacidade 50 % |
//! | foco | preso dentro (`focus_trap`), papel de diálogo; Esc fecha |
//!
//! **Teclado** (contexto `MediaViewer`): Esc fecha; ←/→ anterior e próximo;
//! Espaço ou K toca e pausa; J e L voltam e avançam 5 s; M liga e desliga o
//! som; `+`, `-` e `0` aproximam, afastam e voltam ao tamanho que cabe;
//! Page Up e Page Down trocam a página do PDF. Um controle com o foco fica
//! com as teclas dele (as setas no [`crate::Slider`], o Espaço no
//! [`crate::Button`]), como em qualquer formulário; num botão, as setas
//! ainda trocam de item.
//!
//! **Janela.** O visualizador cobre a janela inteira: o aplicativo passa os
//! controles da janela em [`MediaViewer::header_end`] e o arraste da janela
//! fica no espaço livre do cabeçalho ([`MediaViewer::drag_region`]).
//!
//! **Foco ao fechar.** Quem abriu guarda o foco anterior e o devolve na
//! intenção [`ViewerIntent::Close`] (a bolha pode ter saído da lista
//! virtual: o aplicativo decide onde o foco cai).

use std::rc::Rc;
use std::sync::Arc;
use std::time::Duration;

use crate::avatar::Avatar;
use crate::button::{Button, ButtonSize, ButtonVariant};
use crate::chat_media::format_duration;
use crate::empty::{Empty, EmptyContent, EmptyHeader, EmptyMedia, EmptyMediaVariant};
use crate::icon::{Icon, IconName};
use crate::kit::base::FocusTrapElement as _;
use crate::kit::base::actions::Cancel;
use crate::kit::{
    AnyElement, App, CursorStyle, ElementId, FocusHandle, FontWeight, ImageSource,
    InteractiveElement as _, IntoElement, KeyBinding, MouseButton, ObjectFit, ParentElement as _,
    Pixels, Point, RenderImage, RenderOnce, Role, ScrollHandle, SharedString,
    StatefulInteractiveElement as _, Styled as _, StyledImage as _, Window, WindowControlArea,
    container_query, div, img, prelude::FluentBuilder as _, px, relative, surface,
};
use crate::media::playback::{PlaybackIntent, PlaybackState, PlaybackStatus, VideoFrame};
use crate::progress::Progress;
use crate::separator::Separator;
use crate::spinner::Spinner;
use crate::style::tabular_nums;
use crate::theme::ActiveTheme as _;
use crate::tooltip::Tooltip;

const CONTEXT: &str = "MediaViewer";

/// Passo das teclas J e L.
pub const SEEK_STEP: Duration = Duration::from_secs(5);
/// Zoom: do tamanho que cabe (1) até 8 vezes, em passos de 25 %.
pub const ZOOM_MIN: f32 = 1.;
pub const ZOOM_MAX: f32 = 8.;
pub const ZOOM_STEP: f32 = 1.25;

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
        page: Arc<RenderImage>,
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

    fn zoomable(&self) -> bool {
        matches!(self, Self::Image(_) | Self::Pdf { .. })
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
    pub previous: SharedString,
    pub next: SharedString,
    pub play: SharedString,
    pub pause: SharedString,
    pub mute: SharedString,
    pub unmute: SharedString,
    pub seek: SharedString,
    pub volume: SharedString,
    pub zoom_in: SharedString,
    pub zoom_out: SharedString,
    pub save: SharedString,
    pub open_external: SharedString,
    pub retry: SharedString,
    pub previous_page: SharedString,
    pub next_page: SharedString,
    /// "Página {page} de {count}" sem os números: o visualizador mostra
    /// "3 / 120".
    pub page: SharedString,
    pub downloading: SharedString,
}

impl Default for ViewerLabels {
    fn default() -> Self {
        Self {
            close: "Close".into(),
            previous: "Previous".into(),
            next: "Next".into(),
            play: "Play".into(),
            pause: "Pause".into(),
            mute: "Mute".into(),
            unmute: "Unmute".into(),
            seek: "Seek".into(),
            volume: "Volume".into(),
            zoom_in: "Zoom in".into(),
            zoom_out: "Zoom out".into(),
            save: "Save".into(),
            open_external: "Open in default app".into(),
            retry: "Try again".into(),
            previous_page: "Previous page".into(),
            next_page: "Next page".into(),
            page: "Page".into(),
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
    content: ViewerContent,
    sender: Option<ViewerSender>,
    zoom: f32,
    can_save: bool,
    can_open_external: bool,
    labels: ViewerLabels,
    header_end: Option<AnyElement>,
    drag_region: bool,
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
            content,
            sender: None,
            zoom: 1.,
            can_save: false,
            can_open_external: false,
            labels: ViewerLabels::default(),
            header_end: None,
            drag_region: false,
            on_intent: None,
        }
    }

    /// A galeria da conversa e o item atual (as miniaturas e as setas).
    pub fn items(mut self, items: Vec<ViewerItem>, index: usize) -> Self {
        self.index = index.min(items.len().saturating_sub(1));
        self.items = items;
        self
    }

    pub fn sender(mut self, sender: ViewerSender) -> Self {
        self.sender = Some(sender);
        self
    }

    /// O zoom da foto ou da página (1 = o tamanho que cabe).
    pub fn zoom(mut self, zoom: f32) -> Self {
        self.zoom = zoom.clamp(ZOOM_MIN, ZOOM_MAX);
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

    /// Elemento no fim do cabeçalho: os controles da janela do aplicativo.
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

/// Um botão de ícone com dica, medido nos roteiros.
fn icon_button(
    (id, part, handler): (&ElementId, &'static str, &Option<IntentHandler>),
    icon: IconName,
    label: SharedString,
    variant: ButtonVariant,
    value: Option<f32>,
    disabled: bool,
    intent: ViewerIntent,
) -> AnyElement {
    let handler = handler.clone();
    let button = Button::new((id.clone(), part))
        .variant(variant)
        .size(ButtonSize::Icon)
        .icon(icon)
        .disabled(disabled)
        .accessibility_label(label.clone())
        .on_click(move |_, window, cx| {
            if let Some(handler) = &handler {
                handler(intent, window, cx);
            }
        });
    let measured = crate::probe::wrap(
        button,
        || crate::probe::key(id, part),
        "viewer-action",
        value,
        !disabled,
    );
    Tooltip::new(
        (id.clone(), SharedString::from(format!("{part}-tip"))),
        measured,
    )
    .content(label)
    .into_any_element()
}

/// O zoom seguinte (para cima ou para baixo), limitado.
pub fn step_zoom(zoom: f32, up: bool) -> f32 {
    let next = if up {
        zoom * ZOOM_STEP
    } else {
        zoom / ZOOM_STEP
    };
    // Perto de 1, volta exatamente a 1 (o tamanho que cabe).
    let next = if (next - 1.).abs() < 0.01 { 1. } else { next };
    next.clamp(ZOOM_MIN, ZOOM_MAX)
}

impl RenderOnce for MediaViewer {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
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

        // Cabeçalho.
        let sender = self.sender.clone().unwrap_or_default();
        let avatar = {
            let mut avatar = Avatar::new()
                .size(32.)
                .fallback(Avatar::initials(&sender.name));
            if let Some(image) = sender.avatar.clone() {
                avatar = avatar.image(image);
            }
            avatar
        };
        let who = div()
            .flex()
            .min_w_0()
            .items_center()
            .gap(px(12.))
            .child(avatar)
            .child(
                div()
                    .flex()
                    .flex_col()
                    .min_w_0()
                    .child(
                        div()
                            .text_size(px(14.))
                            .line_height(px(20.))
                            .font_weight(FontWeight::MEDIUM)
                            .truncate()
                            .child(sender.name.clone()),
                    )
                    .child(
                        div()
                            .text_size(px(12.))
                            .line_height(px(16.))
                            .text_color(theme.muted_foreground)
                            .truncate()
                            .child(sender.subtitle.clone()),
                    ),
            );
        let mut actions: Vec<AnyElement> = Vec::new();
        if zoomable {
            actions.push(icon_button(
                (&id, "zoom-out", &handler),
                IconName::ZoomOut,
                labels.zoom_out.clone(),
                ButtonVariant::Ghost,
                Some(zoom),
                zoom <= ZOOM_MIN,
                ViewerIntent::Zoom(step_zoom(zoom, false)),
            ));
            actions.push(icon_button(
                (&id, "zoom-in", &handler),
                IconName::ZoomIn,
                labels.zoom_in.clone(),
                ButtonVariant::Ghost,
                Some(zoom),
                zoom >= ZOOM_MAX,
                ViewerIntent::Zoom(step_zoom(zoom, true)),
            ));
        }
        if self.can_save {
            actions.push(icon_button(
                (&id, "save", &handler),
                IconName::Download,
                labels.save.clone(),
                ButtonVariant::Ghost,
                None,
                false,
                ViewerIntent::Save,
            ));
        }
        if self.can_open_external {
            actions.push(icon_button(
                (&id, "open-external", &handler),
                IconName::ExternalLink,
                labels.open_external.clone(),
                ButtonVariant::Ghost,
                None,
                false,
                ViewerIntent::OpenExternal,
            ));
        }
        actions.push(icon_button(
            (&id, "close", &handler),
            IconName::X,
            labels.close.clone(),
            ButtonVariant::Ghost,
            None,
            false,
            ViewerIntent::Close,
        ));
        let spacer = div()
            .id((id.clone(), "drag"))
            .flex_1()
            .h_full()
            .when(self.drag_region, |this| {
                this.window_control_area(WindowControlArea::Drag)
            });
        let header = div()
            .flex()
            .flex_none()
            .h(px(56.))
            .pl(px(16.))
            .when(self.header_end.is_none(), |this| this.pr(px(8.)))
            .items_center()
            .gap(px(8.))
            .child(who)
            .child(spacer)
            .child(
                div()
                    .flex()
                    .flex_none()
                    .items_center()
                    .gap(px(4.))
                    .children(actions),
            )
            .children(self.header_end);

        // Palco.
        let stage_content = stage(
            &self.content,
            &id,
            zoom,
            &labels,
            &handler,
            &theme,
            self.can_open_external,
        );
        let mut stage = div()
            .id((id.clone(), "stage"))
            .relative()
            .flex()
            .flex_1()
            .min_h_0()
            .overflow_hidden()
            .items_center()
            .justify_center()
            .child(stage_content)
            .children(crate::probe::here(
                || crate::probe::key(&id, "stage"),
                "viewer-stage",
                crate::probe::square(),
                Some(index as f32 * 10. + kind.map(ViewerKind::code).unwrap_or(0.)),
            ));
        if count > 1 {
            let side = |part: &'static str, icon, label: SharedString, enabled: bool, intent| {
                icon_button(
                    (&id, part, &handler),
                    icon,
                    label,
                    ButtonVariant::Outline,
                    None,
                    !enabled,
                    intent,
                )
            };
            stage = stage
                .child(
                    div()
                        .absolute()
                        .left(px(16.))
                        .top(relative(0.5))
                        .mt(px(-18.))
                        .child(side(
                            "previous",
                            IconName::ChevronLeft,
                            labels.previous.clone(),
                            has_previous,
                            ViewerIntent::Previous,
                        )),
                )
                .child(
                    div()
                        .absolute()
                        .right(px(16.))
                        .top(relative(0.5))
                        .mt(px(-18.))
                        .child(side(
                            "next",
                            IconName::ChevronRight,
                            labels.next.clone(),
                            has_next,
                            ViewerIntent::Next,
                        )),
                );
        }

        // Barra do player ou das páginas.
        let bar = if let Some(state) = playback.clone() {
            Some(player_bar(&id, &state, &labels, &handler, &theme))
        } else {
            page.map(|(index, count)| page_bar(&id, index, count, &labels, &handler, &theme))
        };

        // Miniaturas. Centradas por dois espaçadores elásticos (não por
        // `justify_center`, que com mais miniaturas que a largura joga as
        // primeiras para fora, à esquerda, sem rolagem que alcance), e a
        // selecionada rolada para a vista quando muda.
        let strip_scroll = window
            .use_keyed_state((id.clone(), "strip-scroll"), cx, |_, _| {
                (ScrollHandle::new(), None::<usize>)
            })
            .clone();
        let (scroll, shown) = strip_scroll.read(cx).clone();
        if count > 1 && shown != Some(index) {
            // A selecionada no meio da faixa (inteira, longe das bordas),
            // pela largura do quadro anterior; no primeiro, outro quadro.
            // Sem faixa (um item só), nada a rolar nem a esperar.
            let width = scroll.bounds().size.width;
            if width > px(0.) {
                // Filhos: espaçador, miniaturas, espaçador; o `gap` também
                // separa os espaçadores (vazios quando a faixa transborda).
                let (pad, gap, side) = (px(16.), px(8.), px(56.));
                let step = side + gap;
                let content = pad * 2. + side * count as f32 + gap * (count + 1) as f32;
                let center = pad + gap + step * index as f32 + side / 2.;
                let x = (center - width / 2.).clamp(px(0.), (content - width).max(px(0.)));
                scroll.set_offset(crate::kit::point(-x, px(0.)));
                strip_scroll.update(cx, |state, _| state.1 = Some(index));
            } else {
                window.request_animation_frame();
            }
        }
        let strip = (count > 1).then(|| {
            div()
                .id((id.clone(), "strip"))
                .flex()
                .flex_none()
                .h(px(80.))
                .px(px(16.))
                .gap(px(8.))
                .items_center()
                .overflow_x_scroll()
                .track_scroll(&scroll)
                .child(div().flex_1())
                .children(self.items.iter().enumerate().map(|(i, item)| {
                    let handler = handler.clone();
                    let picture = match &item.thumbnail {
                        Some(source) => img(source.clone())
                            .size_full()
                            .object_fit(ObjectFit::Cover)
                            .into_any_element(),
                        None => div()
                            .size_full()
                            .flex()
                            .items_center()
                            .justify_center()
                            .bg(theme.secondary)
                            .text_color(theme.secondary_foreground)
                            .child(Icon::new(item.kind.icon()))
                            .into_any_element(),
                    };
                    div()
                        .id((id.clone(), SharedString::from(format!("thumb-{i}"))))
                        .relative()
                        .flex_none()
                        .size(px(56.))
                        .rounded(px(8.))
                        .overflow_hidden()
                        .cursor_pointer()
                        .when(i != index, |this| this.opacity(0.5))
                        .child(picture)
                        .on_click(move |_, window, cx| {
                            if let Some(handler) = &handler {
                                handler(ViewerIntent::Select(i), window, cx);
                            }
                        })
                        .children(crate::probe::here_interactive(
                            || crate::probe::key(&id, &format!("thumb-{i}")),
                            "viewer-thumb",
                            crate::kit::Corners::all(px(8.)),
                            Some((i == index) as u8 as f32),
                        ))
                }))
                .child(div().flex_1())
        });

        // Teclado.
        let key = |intent: ViewerIntent| {
            let emit = emit.clone();
            move |window: &mut Window, cx: &mut App| emit(intent, window, cx)
        };
        let seek_by = |forward: bool| {
            let ms = SEEK_STEP.as_millis() as i64;
            ViewerIntent::Playback(PlaybackIntent::SeekBy(if forward { ms } else { -ms }))
        };
        let close = key(ViewerIntent::Close);
        let previous = has_previous.then(|| key(ViewerIntent::Previous));
        let next = has_next.then(|| key(ViewerIntent::Next));
        let has_player = playback
            .as_ref()
            .is_some_and(|s| s.status == PlaybackStatus::Ready);
        let toggle = has_player.then(|| key(ViewerIntent::Playback(PlaybackIntent::TogglePlay)));
        let back = has_player.then(|| key(seek_by(false)));
        let forward = has_player.then(|| key(seek_by(true)));
        let mute = has_player.then(|| key(ViewerIntent::Playback(PlaybackIntent::ToggleMute)));
        let zoom_in =
            (zoomable && zoom < ZOOM_MAX).then(|| key(ViewerIntent::Zoom(step_zoom(zoom, true))));
        let zoom_out =
            (zoomable && zoom > ZOOM_MIN).then(|| key(ViewerIntent::Zoom(step_zoom(zoom, false))));
        let zoom_reset = (zoomable && zoom != 1.).then(|| key(ViewerIntent::Zoom(1.)));
        let page_up = page.and_then(|(i, _)| (i > 0).then(|| key(ViewerIntent::Page(i - 1))));
        let page_down = page.and_then(|(i, n)| (i + 1 < n).then(|| key(ViewerIntent::Page(i + 1))));

        // Com um controle focado (o Slider, um botão), as setas e o Espaço
        // são dele: o atalho propaga, e as setas que ele não usou (num botão)
        // ainda trocam de item pelo `on_key_down` daqui, que só as recebe se
        // o controle não as consumiu.
        let root_focus = self.focus.clone();
        let (fallback_previous, fallback_next) = (previous.clone(), next.clone());
        let fallback_focus = self.focus.clone();
        let only_root = move |window: &Window| root_focus.is_focused(window);
        let (only_root_next, only_root_toggle) = (only_root.clone(), only_root.clone());
        let _ = window;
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
            .when_some(bar, |this, bar| {
                this.child(Separator::horizontal()).child(bar)
            })
            .when_some(strip, |this, strip| {
                this.child(Separator::horizontal()).child(strip)
            })
            .focus_trap((id.clone(), "trap"), &self.focus)
    }
}

/// O deslocamento da imagem ampliada (por palco) e o arraste em curso.
#[derive(Clone, Copy, Default)]
struct Pan {
    zoom: f32,
    offset: Point<Pixels>,
    drag: Option<(Point<Pixels>, Point<Pixels>)>,
}

/// O conteúdo do palco.
fn stage(
    content: &ViewerContent,
    id: &ElementId,
    zoom: f32,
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
    // A foto ou a página: o palco menos a margem, vezes o zoom, centrada.
    // O `img` impõe a proporção da imagem à própria caixa e ignora tamanhos
    // relativos: o palco é medido e a caixa recebe tamanho e proporção fixos;
    // o `object_fit` encaixa a imagem dentro dela.
    //
    // Maior que o palco, a imagem anda pela roda do mouse e pelo arraste até
    // cada borda (o deslocamento volta a zero quando o zoom muda).
    let zoomed = |zoom: f32, picture: Box<dyn FnOnce(Pixels, Pixels) -> AnyElement>| {
        let id = id.clone();
        container_query(move |size, window, cx| {
            let inset = px(16.);
            let width = (size.width - inset * 2.).max(px(0.)) * zoom;
            let height = (size.height - inset * 2.).max(px(0.)) * zoom;
            let limit = Point::new(
                ((width - size.width) / 2. + inset).max(px(0.)),
                ((height - size.height) / 2. + inset).max(px(0.)),
            );
            let clamp = move |offset: Point<Pixels>| {
                Point::new(
                    offset.x.clamp(-limit.x, limit.x),
                    offset.y.clamp(-limit.y, limit.y),
                )
            };
            let pan = window.use_keyed_state((id.clone(), "pan"), cx, |_, _| Pan {
                zoom,
                ..Pan::default()
            });
            if pan.read(cx).zoom != zoom {
                pan.update(cx, |pan, _| {
                    *pan = Pan {
                        zoom,
                        ..Pan::default()
                    }
                });
            }
            let offset = clamp(pan.read(cx).offset);
            let pannable = limit.x > px(0.) || limit.y > px(0.);
            let (wheel, down, moved, up) = (pan.clone(), pan.clone(), pan.clone(), pan);
            div()
                .absolute()
                .left((size.width - width) / 2. + offset.x)
                .top((size.height - height) / 2. + offset.y)
                .w(width)
                .h(height)
                .child(picture(width, height))
                .children(crate::probe::here(
                    || crate::probe::key(&id, "pan"),
                    "viewer-pan",
                    crate::probe::square(),
                    Some(f32::from(offset.x.abs() + offset.y.abs())),
                ))
                .when(pannable, |this| {
                    this.cursor(CursorStyle::OpenHand)
                        .on_scroll(move |event, window, cx| {
                            let delta = event.delta.pixel_delta(px(20.));
                            wheel.update(cx, |pan, _| pan.offset = clamp(pan.offset + delta));
                            window.refresh();
                            cx.stop_propagation();
                        })
                        .on_mouse_down(MouseButton::Left, move |event, _, cx| {
                            down.update(cx, |pan, _| {
                                pan.drag = Some((event.position, clamp(pan.offset)))
                            });
                        })
                        .on_mouse_move(move |event, window, cx| {
                            let Some((start, origin)) = moved.read(cx).drag else {
                                return;
                            };
                            if event.pressed_button != Some(MouseButton::Left) {
                                moved.update(cx, |pan, _| pan.drag = None);
                                return;
                            }
                            let to = clamp(origin + (event.position - start));
                            moved.update(cx, |pan, _| pan.offset = to);
                            window.refresh();
                        })
                        .on_mouse_up(MouseButton::Left, move |_, _, cx| {
                            up.update(cx, |pan, _| pan.drag = None);
                        })
                })
        })
        .into_any_element()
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
                Box::new(move |w, h| {
                    img(source)
                        .w(w)
                        .h(h)
                        .aspect_ratio(w / h.max(px(1.)))
                        .object_fit(ObjectFit::Contain)
                        .into_any_element()
                })
            }))
            .children(probe("viewer-image", Some(zoom)))
            .into_any_element(),
        ViewerContent::Pdf { page, .. } => div()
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
                #[cfg(not(any(target_os = "macos", target_os = "ios")))]
                Some(VideoFrame::Gpu(texture)) => zoomed(
                    1.,
                    Box::new(move |w, h| {
                        surface(texture)
                            .w(w)
                            .h(h)
                            .aspect_ratio(w / h.max(px(1.)))
                            .object_fit(ObjectFit::Contain)
                            .into_any_element()
                    }),
                ),
                Some(VideoFrame::Cpu(image)) => zoomed(
                    1.,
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
                #[cfg(any(target_os = "macos", target_os = "ios"))]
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

/// Tocar, posição, tempos, som e volume.
fn player_bar(
    id: &ElementId,
    state: &PlaybackState,
    labels: &ViewerLabels,
    handler: &Option<IntentHandler>,
    theme: &crate::Theme,
) -> AnyElement {
    let ready = state.status == PlaybackStatus::Ready;
    let playing = state.playing;
    let toggle = icon_button(
        (id, "play", handler),
        if playing {
            IconName::Pause
        } else {
            IconName::Play
        },
        if playing {
            labels.pause.clone()
        } else {
            labels.play.clone()
        },
        ButtonVariant::Ghost,
        Some(playing as u8 as f32),
        !ready,
        ViewerIntent::Playback(PlaybackIntent::TogglePlay),
    );
    let muted = state.muted || state.volume == 0.;
    let mute = icon_button(
        (id, "mute", handler),
        if muted {
            IconName::VolumeX
        } else {
            IconName::Volume2
        },
        if muted {
            labels.unmute.clone()
        } else {
            labels.mute.clone()
        },
        ButtonVariant::Ghost,
        Some(muted as u8 as f32),
        !ready || !state.has_audio,
        ViewerIntent::Playback(PlaybackIntent::ToggleMute),
    );
    let duration = state.duration;
    let seek_handler = handler.clone();
    let seek = Slider::new((id.clone(), "seek"), state.fraction() * 1000.)
        .max(1000.)
        .large_step(50.)
        .disabled(!ready || duration.is_zero())
        .accessibility_label(labels.seek.clone())
        .on_value_change(move |value, window, cx| {
            if let Some(handler) = &seek_handler {
                let to = duration.mul_f32((value / 1000.).clamp(0., 1.));
                handler(ViewerIntent::Playback(PlaybackIntent::Seek(to)), window, cx);
            }
        })
        .flex_1();
    let volume_handler = handler.clone();
    let volume = Slider::new(
        (id.clone(), "volume"),
        if state.muted { 0. } else { state.volume * 100. },
    )
    .disabled(!ready || !state.has_audio)
    .accessibility_label(labels.volume.clone())
    .on_value_change(move |value, window, cx| {
        if let Some(handler) = &volume_handler {
            handler(
                ViewerIntent::Playback(PlaybackIntent::SetVolume(value / 100.)),
                window,
                cx,
            );
        }
    });
    let time = |d: Duration| {
        div()
            .flex_none()
            .text_size(px(12.))
            .line_height(px(16.))
            .text_color(theme.muted_foreground)
            .font_features(tabular_nums())
            .child(format_duration(d))
    };
    div()
        .flex()
        .flex_none()
        .h(px(56.))
        .px(px(16.))
        .gap(px(12.))
        .items_center()
        .child(toggle)
        .child(time(state.position))
        .child(
            div()
                .relative()
                .flex()
                .flex_1()
                .items_center()
                .child(seek)
                .children(crate::probe::here_interactive(
                    || crate::probe::key(id, "seek"),
                    "viewer-seek",
                    crate::probe::square(),
                    Some(state.fraction()),
                )),
        )
        .child(time(duration))
        .child(mute)
        .child(
            div()
                .relative()
                .flex()
                .flex_none()
                .w(px(176.)) // o mínimo do Slider do coss (min-w-44)
                .items_center()
                .child(volume)
                .children(crate::probe::here_interactive(
                    || crate::probe::key(id, "volume"),
                    "viewer-volume",
                    crate::probe::square(),
                    Some(if state.muted { 0. } else { state.volume }),
                )),
        )
        .into_any_element()
}

/// Página anterior, "3 / 120", próxima.
fn page_bar(
    id: &ElementId,
    index: usize,
    count: usize,
    labels: &ViewerLabels,
    handler: &Option<IntentHandler>,
    theme: &crate::Theme,
) -> AnyElement {
    div()
        .flex()
        .flex_none()
        .h(px(56.))
        .px(px(16.))
        .gap(px(12.))
        .items_center()
        .justify_center()
        .child(icon_button(
            (id, "page-previous", handler),
            IconName::ChevronLeft,
            labels.previous_page.clone(),
            ButtonVariant::Ghost,
            None,
            index == 0,
            ViewerIntent::Page(index.saturating_sub(1)),
        ))
        .child(
            div()
                .relative()
                .text_size(px(14.))
                .line_height(px(20.))
                .text_color(theme.muted_foreground)
                .font_features(tabular_nums())
                .id((id.clone(), "page-label"))
                .aria_label(labels.page.clone())
                .child(format!("{} / {}", index + 1, count))
                .children(crate::probe::here(
                    || crate::probe::key(id, "page"),
                    "viewer-page",
                    crate::probe::square(),
                    Some(index as f32),
                )),
        )
        .child(icon_button(
            (id, "page-next", handler),
            IconName::ChevronRight,
            labels.next_page.clone(),
            ButtonVariant::Ghost,
            None,
            index + 1 >= count,
            ViewerIntent::Page(index + 1),
        ))
        .into_any_element()
}

use crate::slider::Slider;

#[cfg(test)]
mod tests {
    use super::{ZOOM_MAX, ZOOM_MIN, step_zoom};

    #[test]
    fn zoom_steps_return_to_fit_and_stay_in_range() {
        let mut zoom = 1.;
        for _ in 0..3 {
            zoom = step_zoom(zoom, true);
        }
        assert!(zoom > 1.9 && zoom < 2.);
        for _ in 0..3 {
            zoom = step_zoom(zoom, false);
        }
        assert_eq!(zoom, 1.);
        assert_eq!(step_zoom(ZOOM_MIN, false), ZOOM_MIN);
        let mut zoom = 1.;
        for _ in 0..40 {
            zoom = step_zoom(zoom, true);
        }
        assert_eq!(zoom, ZOOM_MAX);
    }
}
