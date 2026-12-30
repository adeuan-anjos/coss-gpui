//! Artifact: o que o agente criou (um documento, uma página, um arquivo), ao lado
//! da conversa.
//! **Não existe no coss ui** (extensão, ver [`super`]).
//!
//! Três peças: o [`ArtifactCard`], na conversa, que o abre; o [`ArtifactPanel`],
//! com o título, as vistas e as ações; e o [`ArtifactSplit`], que abre espaço para o
//! painel ao lado da conversa. Para uma divisória que se arrasta, use o
//! [`crate::Resizable`] no lugar dele.

use std::cell::Cell;
use std::rc::Rc;
use std::time::Duration;

use crate::button::{Button, ButtonSize, ButtonVariant};
use crate::frame::{
    FRAME_RADIUS, FrameDescription, FrameTitle, PANEL_RADIUS, frame_background, panel_surface,
};
use crate::icon::{Icon, IconName};
use crate::item::{Item, ItemContent, ItemMedia, ItemSize, ItemVariant};
use crate::kit::{
    AnyElement, App, Bounds, Element, ElementId, FocusHandle, GlobalElementId, InspectorElementId,
    InteractiveElement as _, IntoElement, LayoutId, ParentElement, Pixels, RenderOnce, Role,
    SharedString, StatefulInteractiveElement as _, Styled as _, Window, canvas, div,
    prelude::FluentBuilder as _, px,
};
use crate::segmented_control::{SegmentedControl, SegmentedControlItem, SegmentedControlSize};
use crate::style::{Transition, ease};
use crate::theme::ActiveTheme;

use super::motion::frame_now;
use super::{AgentStatus, AiText, StatusSpinner};

type Handler = Rc<dyn Fn(&mut Window, &mut App)>;
type OnView = Rc<dyn Fn(&SharedString, &mut Window, &mut App)>;

/// O cartão do resultado, na conversa.
#[derive(IntoElement)]
pub struct ArtifactCard {
    id: ElementId,
    title: SharedString,
    description: Option<SharedString>,
    icon: IconName,
    status: AgentStatus,
    open: bool,
    on_click: Option<Handler>,
}

impl ArtifactCard {
    pub fn new(id: impl Into<ElementId>, title: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            description: None,
            icon: IconName::FileText,
            status: AgentStatus::Complete,
            open: false,
            on_click: None,
        }
    }

    /// O que ele é: "Document · 3 pages".
    pub fn description(mut self, text: impl Into<SharedString>) -> Self {
        self.description = Some(text.into());
        self
    }

    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = icon;
        self
    }

    /// Ainda sendo criado, ou com erro.
    pub fn status(mut self, status: AgentStatus) -> Self {
        self.status = status;
        self
    }

    /// O painel dele está aberto.
    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    /// Abre o painel, ou o fecha.
    pub fn on_click(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for ArtifactCard {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let text = AiText::current(cx);
        let spoken = if self.open {
            text.artifact_close
        } else {
            text.artifact_open
        };
        let id = self.id;
        let mut content = ItemContent::new().title(self.title.clone());
        if let Some(text) = self.description {
            content = content.description(text);
        }
        let end = if self.status == AgentStatus::Complete {
            Icon::new(IconName::ChevronRight)
                .size(16.)
                .into_any_element()
        } else {
            StatusSpinner::new((id.clone(), "status"), self.status).into_any_element()
        };
        let key = id.clone();
        let item = Item::new((id, "item"))
            .variant(ItemVariant::Outline)
            .size(ItemSize::Sm)
            .checked(self.open)
            .media(ItemMedia::icon(self.icon))
            .content(content)
            .action(end)
            .accessibility_label(spoken(&self.title))
            .when_some(self.on_click, |this, handler| {
                this.on_click(move |_, window, cx| handler(window, cx))
            });
        div()
            .relative()
            .w_full()
            .min_w_0()
            .child(item)
            .children(crate::probe::here_interactive(
                || crate::probe::key(&key, "card"),
                "artifact-card",
                crate::probe::square(),
                Some(if self.open { 1. } else { 0. }),
            ))
    }
}

/// O painel do resultado: uma moldura com o título em cima e o conteúdo num painel
/// dentro dela. Ocupa a altura de quem o contém.
#[derive(IntoElement)]
pub struct ArtifactPanel {
    id: ElementId,
    title: SharedString,
    description: Option<SharedString>,
    views: Vec<(SharedString, SharedString, IconName)>,
    view: SharedString,
    on_view: Option<OnView>,
    actions: Vec<AnyElement>,
    on_close: Option<Handler>,
    children: Vec<AnyElement>,
}

impl ArtifactPanel {
    pub fn new(id: impl Into<ElementId>, title: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            description: None,
            views: Vec::new(),
            view: SharedString::default(),
            on_view: None,
            actions: Vec::new(),
            on_close: None,
            children: Vec::new(),
        }
    }

    pub fn description(mut self, text: impl Into<SharedString>) -> Self {
        self.description = Some(text.into());
        self
    }

    /// Um jeito de ver o resultado ("Preview", "Code"). Com um só, as abas não
    /// aparecem.
    pub fn view(
        mut self,
        value: impl Into<SharedString>,
        label: impl Into<SharedString>,
        icon: IconName,
    ) -> Self {
        self.views.push((value.into(), label.into(), icon));
        self
    }

    /// O jeito em uso, e quem é avisado da troca. O filho do painel é o conteúdo
    /// dele.
    pub fn on_view(
        mut self,
        current: impl Into<SharedString>,
        handler: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.view = current.into();
        self.on_view = Some(Rc::new(handler));
        self
    }

    /// Uma ação, ao lado do fechar (copiar, baixar).
    pub fn action(mut self, action: impl IntoElement) -> Self {
        self.actions.push(action.into_any_element());
        self
    }

    pub fn on_close(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_close = Some(Rc::new(handler));
        self
    }
}

/// O conteúdo. Quem é comprido traz a própria [`crate::ScrollArea`].
impl ParentElement for ArtifactPanel {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for ArtifactPanel {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let id = self.id;
        let views = (self.views.len() > 1).then(|| {
            let on_view = self.on_view;
            self.views.into_iter().fold(
                SegmentedControl::new((id.clone(), "views"))
                    .size(SegmentedControlSize::Sm)
                    .accessibility_label(AiText::current(cx).artifact_view.clone())
                    .value(Some(self.view))
                    .on_change(move |value, window, cx| {
                        // Clicar na aba de agora não a desliga: sempre há uma vista.
                        if let (Some(on_view), Some(value)) = (&on_view, &value) {
                            on_view(value, window, cx);
                        }
                    }),
                |control, (value, label, icon)| {
                    control.item(
                        SegmentedControlItem::new(value)
                            .icon(icon)
                            .accessibility_label(label),
                    )
                },
            )
        });
        let close = self.on_close.map(|handler| {
            let key = id.clone();
            crate::probe::wrap(
                Button::new((id.clone(), "close"))
                    .size(ButtonSize::IconSm)
                    .variant(ButtonVariant::Ghost)
                    .icon(IconName::X)
                    .accessibility_label((AiText::current(cx).artifact_close)(&self.title))
                    .on_click(move |_, window, cx| handler(window, cx)),
                move || crate::probe::key(&key, "close"),
                "artifact-control",
                None,
                true,
            )
        });
        let key = id.clone();
        div()
            .id(id)
            .role(Role::Region)
            .aria_label(self.title.clone())
            .relative()
            .flex()
            .flex_col()
            .size_full()
            .min_w_0()
            .min_h_0()
            .rounded(px(FRAME_RADIUS))
            .bg(frame_background(&theme))
            .p(px(4.))
            .children(crate::probe::here(
                || crate::probe::key(&key, "panel"),
                "artifact-panel",
                crate::probe::square(),
                None,
            ))
            .child(
                div()
                    .flex()
                    .flex_none()
                    .items_center()
                    .gap(px(8.))
                    .pl(px(12.))
                    .pr(px(4.))
                    .py(px(8.))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .child(div().truncate().child(FrameTitle::new(self.title)))
                            .children(
                                self.description.map(|text| {
                                    div().truncate().child(FrameDescription::new(text))
                                }),
                            ),
                    )
                    .children(views)
                    .child(
                        div()
                            .flex()
                            .flex_none()
                            .gap(px(4.))
                            .children(self.actions)
                            .children(close),
                    ),
            )
            .child(
                panel_surface(div(), &theme, PANEL_RADIUS)
                    .flex_1()
                    .min_h_0()
                    .min_w_0()
                    .overflow_hidden()
                    .children(self.children),
            )
    }
}

/// Quanto o painel leva para entrar ou sair.
const OPEN: Duration = Duration::from_millis(380);
/// Com menos que isto para a conversa, o painel ocupa o lugar dela.
const CONVERSATION: f32 = 320.;

type Panel = Box<dyn FnOnce(&mut Window, &mut App) -> AnyElement>;

/// A conversa, e o painel que entra ao lado dela. Os dois na altura de quem os
/// contém.
#[derive(IntoElement)]
pub struct ArtifactSplit {
    id: ElementId,
    open: bool,
    width: f32,
    gap: f32,
    main: AnyElement,
    panel: Option<Panel>,
}

impl ArtifactSplit {
    pub fn new(id: impl Into<ElementId>, open: bool, conversation: impl IntoElement) -> Self {
        Self {
            id: id.into(),
            open,
            width: 420.,
            gap: 12.,
            main: conversation.into_any_element(),
            panel: None,
        }
    }

    /// A largura do painel (padrão: 420 px). Se não couber com a conversa, ele a
    /// cobre inteira.
    pub fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }

    /// Entre a conversa e o painel (padrão: 12 px).
    pub fn gap(mut self, gap: f32) -> Self {
        self.gap = gap;
        self
    }

    /// O painel. Só é montado aberto, ou enquanto se fecha.
    pub fn panel<E: IntoElement>(
        mut self,
        panel: impl FnOnce(&mut Window, &mut App) -> E + 'static,
    ) -> Self {
        self.panel = Some(Box::new(move |window, cx| {
            panel(window, cx).into_any_element()
        }));
        self
    }
}

/// Os dois cabem lado a lado em `room`.
fn fits(room: f32, wanted: f32, gap: f32) -> bool {
    room - wanted - gap >= CONVERSATION
}

/// A largura do painel e a do espaço que ele toma da conversa. `open` e `cover` vão de
/// 0 a 1: `cover` é quanto ele já passou para cima dela, por não caber ao lado.
fn widths(room: f32, wanted: f32, gap: f32, open: f32, cover: f32) -> (f32, f32) {
    let beside = wanted.min(room);
    (
        beside + (room - beside) * cover,
        (wanted + gap) * open * (1. - cover),
    )
}

/// Uma coisa que continua montada, com tudo o que guarda, mas não está ali: não se
/// desenha, não recebe teclado nem existe para o leitor de tela. O `invisible` do GPUI
/// só não a desenha.
struct Shelved(AnyElement);

impl Element for Shelved {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        (self.0.request_layout(window, cx), ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        _: &mut Window,
        _: &mut App,
    ) {
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        _: &mut (),
        _: &mut Window,
        _: &mut App,
    ) {
    }
}

struct State {
    open: Transition,
    cover: Transition,
    /// A largura de tudo, no último quadro.
    room: Rc<Cell<Option<f32>>>,
    main: FocusHandle,
    panel: FocusHandle,
    /// Quem tinha o foco na conversa quando o painel a cobriu.
    before: Option<FocusHandle>,
    covered: bool,
}

impl RenderOnce for ArtifactSplit {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let now = frame_now(window, cx);
        let reduce = cx.reduce_motion();
        let wanted = if self.open { 1. } else { 0. };
        let state = window.use_keyed_state((self.id.clone(), "split"), cx, |_, cx| State {
            // Uma conversa que abre com o painel já o tem.
            open: Transition::at(wanted, OPEN, Duration::ZERO, ease),
            cover: Transition::at(0., OPEN, Duration::ZERO, ease),
            room: Rc::default(),
            main: cx.focus_handle(),
            panel: cx.focus_handle(),
            before: None,
            covered: false,
        });
        let room = state.read(cx).room.clone();
        let whole = room.get().unwrap_or(self.width + self.gap + CONVERSATION);
        let fits = fits(whole, self.width, self.gap);
        let (open, cover, moving) = state.update(cx, |state, _| {
            // Fechado, ou na primeira medida, não há passagem a mostrar: só com o painel
            // na tela a janela que encolhe o leva para cima da conversa aos poucos.
            let still = reduce || state.open.value(now) == 0. || room.get().is_none();
            state.open.set_motion(wanted, now, reduce);
            state
                .cover
                .set_motion(if fits { 0. } else { 1. }, now, still);
            (
                state.open.value(now),
                state.cover.value(now),
                state.open.running(now) || state.cover.running(now),
            )
        });
        if moving {
            window.request_animation_frame();
        }
        // Coberta, a conversa não pode ficar com o teclado: quem digitava escreveria num
        // campo que não vê. Na volta, o foco volta para onde estava.
        // Sem painel ainda (o conteúdo que carrega), a conversa segue na tela e com o
        // teclado.
        let covered = self.open && !fits && self.panel.is_some();
        let (main_focus, panel_focus) = {
            let state = state.read(cx);
            (state.main.clone(), state.panel.clone())
        };
        if state.read(cx).covered != covered {
            if covered && main_focus.contains_focused(window, cx) {
                let before = window.focused(cx);
                state.update(cx, |state, _| state.before = before);
                window.focus(&panel_focus, cx);
            } else if !covered
                && let Some(before) = state.update(cx, |state, _| state.before.take())
                && panel_focus.contains_focused(window, cx)
            {
                window.focus(&before, cx);
            }
            state.update(cx, |state, _| state.covered = covered);
        }
        let scale = window.scale_factor();
        let snap = |value: f32| px((value * scale).round() / scale);
        let (width, taken) = widths(whole, self.width, self.gap, open, cover);
        let panel = (open > 0.)
            .then_some(self.panel)
            .flatten()
            .map(|panel| panel(window, cx));
        // Inteira por baixo do painel, e parada.
        // Ao fechar, ela volta a existir no mesmo quadro em que recebe o foco.
        let hidden = covered && open == 1. && cover == 1.;
        let main = if hidden {
            Shelved(self.main).into_any_element()
        } else {
            self.main
        };
        let key = self.id.clone();
        div()
            .id(self.id)
            .relative()
            .size_full()
            .min_w_0()
            .min_h_0()
            .overflow_hidden()
            .child(
                canvas(
                    move |bounds, window, _| {
                        let width = f32::from(bounds.size.width);
                        if room.replace(Some(width)) != Some(width) {
                            window.request_animation_frame();
                        }
                    },
                    |_, _, _, _| {},
                )
                .absolute()
                .size_full(),
            )
            .children(crate::probe::here(
                || crate::probe::key(&key, "split"),
                "artifact-split",
                crate::probe::square(),
                Some(open),
            ))
            .child(
                div()
                    .track_focus(&main_focus)
                    .h_full()
                    .min_w_0()
                    .mr(snap(taken))
                    .child(main),
            )
            .children(panel.map(|panel| {
                div()
                    .id("panel")
                    .role(Role::Group)
                    .aria_label(AiText::current(cx).artifact_panel.clone())
                    .track_focus(&panel_focus)
                    .absolute()
                    .top_0()
                    .bottom_0()
                    // Entra inteiro, vindo da direita: o conteúdo já tem a largura final e
                    // não se quebra de novo a cada quadro.
                    .right(snap(-(width + self.gap) * (1. - open)))
                    .w(px(width))
                    // Por cima da conversa, o que está embaixo não aparece nem recebe o
                    // clique.
                    .when(cover > 0., |this| this.bg(theme.background).occlude())
                    .child(panel)
            }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_panel_never_squeezes_the_conversation() {
        // Cabe: a conversa cede o lugar aos poucos.
        assert_eq!(widths(1000., 420., 12., 0., 0.), (420., 0.));
        assert_eq!(widths(1000., 420., 12., 1., 0.), (420., 432.));
        // Não cabe: o painel cobre tudo.
        assert!(fits(752., 420., 12.) && !fits(751., 420., 12.));
        assert_eq!(widths(700., 420., 12., 1., 1.), (700., 0.));
        assert_eq!(widths(0., 420., 12., 1., 1.), (0., 0.));
        // A passagem de um jeito ao outro é contínua.
        let mut before = widths(751., 420., 12., 1., 0.);
        for step in 1..=100 {
            let now = widths(751., 420., 12., 1., step as f32 / 100.);
            assert!((now.0 - before.0).abs() < 5. && (now.1 - before.1).abs() < 5.);
            before = now;
        }
        assert_eq!(before, (751., 0.));
    }
}
