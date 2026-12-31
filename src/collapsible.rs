//! Collapsible — `apps/ui/registry/default/ui/collapsible.tsx` do coss ui.
//!
//! O `Collapsible.Root` do Base UI guarda se o painel está aberto; o
//! `Collapsible.Trigger` é um botão que alterna (`aria-expanded`,
//! `data-panel-open`); o `Collapsible.Panel` some quando fechado e, no coss,
//! anima a altura: `h-(--collapsible-panel-height) overflow-hidden
//! transition-[height] duration-200 data-starting-style:h-0
//! data-ending-style:h-0` (curva padrão do Tailwind, [`style::ease`]).
//!
//! Como o gatilho e o painel podem ficar em qualquer lugar dentro da raiz (o
//! `ChatCollapsibleMessage` põe o painel numa grade e o gatilho depois dela),
//! a raiz entrega um [`CollapsibleState`] ao conteúdo, que monta as peças:
//!
//! ```ignore
//! Collapsible::new("recovery").content(|state, _, _| {
//!     div()
//!         .child(state.trigger("trigger").child("Show recovery keys"))
//!         .child(state.panel().child(keys))
//! })
//! ```
//!
//! [`style::ease`]: crate::style::ease

use std::rc::Rc;
use std::time::Duration;

#[allow(unused_imports)] // só sem o recurso `gpui-anjos`
use crate::engine::prelude::*;
use crate::kit::{
    AnyElement, App, ClickEvent, ElementId, InteractiveElement as _, IntoElement, ParentElement,
    RenderOnce, StatefulInteractiveElement as _, StyleRefinement, Styled, Window,
    base::{MotionReveal, StyledExt as _},
    div,
    prelude::FluentBuilder as _,
};
use crate::style::{Transition, ease};

/// `duration-200` do painel.
pub const PANEL_DURATION: Duration = Duration::from_millis(200);

/// Um quadro (60 Hz). O Base UI pinta o primeiro quadro de uma troca no
/// estado de partida e só no quadro seguinte tira o `data-starting-style`
/// (`useTransitionStatus`: `'starting'` → `AnimationFrame.request` →
/// `'idle'`); no Collapsible (`useTransitionStatus(open, true, true)`) o
/// `data-ending-style` também espera um quadro (`deferEndingState`). A
/// transição do CSS, então, começa um quadro depois do clique.
pub(crate) const STARTING_FRAME: Duration = Duration::from_micros(16_667);

type OpenChange = Rc<dyn Fn(bool, &mut Window, &mut App)>;
type Toggle = Rc<dyn Fn(&mut Window, &mut App)>;
type HoverHandler = Box<dyn Fn(&bool, &mut Window, &mut App)>;
type Content = Box<dyn FnOnce(&CollapsibleState, &mut Window, &mut App) -> AnyElement>;

struct Inner {
    open: bool,
    height: Transition,
}

/// Collapsible: a raiz, com o estado aberto/fechado.
#[derive(IntoElement)]
pub struct Collapsible {
    id: ElementId,
    open: Option<bool>,
    default_open: bool,
    on_open_change: Vec<OpenChange>,
    content: Option<Content>,
    style: StyleRefinement,
}

impl Collapsible {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            open: None,
            default_open: false,
            on_open_change: Vec::new(),
            content: None,
            style: StyleRefinement::default(),
        }
    }

    /// Controlado: o painel segue este valor (`open` do Base UI).
    pub fn open(mut self, open: bool) -> Self {
        self.open = Some(open);
        self
    }

    /// Não controlado: estado inicial (`defaultOpen`).
    pub fn default_open(mut self, open: bool) -> Self {
        self.default_open = open;
        self
    }

    /// `onOpenChange`: chamado quando o gatilho pede para abrir ou fechar.
    /// Vários ouvintes podem ser registrados.
    pub fn on_open_change(
        mut self,
        handler: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_open_change.push(Rc::new(handler));
        self
    }

    /// O conteúdo da raiz, montado com as peças do [`CollapsibleState`].
    pub fn content<E: IntoElement>(
        mut self,
        build: impl FnOnce(&CollapsibleState, &mut Window, &mut App) -> E + 'static,
    ) -> Self {
        self.content = Some(Box::new(move |state, window, cx| {
            build(state, window, cx).into_any_element()
        }));
        self
    }
}

impl Styled for Collapsible {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// O estado do Collapsible entregue ao conteúdo: se está aberto e as peças
/// ligadas a ele (gatilho e painel).
#[derive(Clone)]
pub struct CollapsibleState {
    id: ElementId,
    open: bool,
    /// Altura do painel de 0 a 1 (`--collapsible-panel-height`).
    progress: f32,
    toggle: Toggle,
}

impl CollapsibleState {
    /// `data-panel-open`: o painel está aberto (ou abrindo).
    pub fn is_open(&self) -> bool {
        self.open
    }

    /// O painel existe: aberto, ou ainda fechando. Fora disso, montar o conteúdo
    /// dele é trabalho jogado fora.
    pub(crate) fn is_mounted(&self) -> bool {
        self.open || self.progress > 0.
    }

    /// Quanto do painel se vê, de 0 a 1, já com a curva.
    pub(crate) fn progress(&self) -> f32 {
        self.progress
    }

    /// Alterna, como um clique no gatilho.
    pub fn toggle(&self, window: &mut Window, cx: &mut App) {
        (self.toggle)(window, cx);
    }

    /// `CollapsibleTrigger`: botão sem estilo próprio (o coss só repassa o
    /// `className`) que alterna o painel. `id` distingue gatilhos da mesma raiz.
    pub fn trigger(&self, id: impl Into<ElementId>) -> CollapsibleTrigger {
        CollapsibleTrigger {
            id: ElementId::Name(format!("{}-{}", self.id, id.into()).into()),
            open: self.open,
            toggle: self.toggle.clone(),
            on_hover: None,
            focus_ring: None,
            children: Vec::new(),
            style: StyleRefinement::default(),
        }
    }

    /// `CollapsiblePanel`: o painel com a altura animada. Fechado e parado,
    /// não desenha nada (o `hidden` do Base UI).
    pub fn panel(&self) -> CollapsiblePanel {
        CollapsiblePanel {
            id: ElementId::Name(format!("{}-panel", self.id).into()),
            progress: self.progress,
            open: self.open,
            children: Vec::new(),
            style: StyleRefinement::default(),
        }
    }
}

impl RenderOnce for Collapsible {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let view = window.current_view();
        let default_open = self.open.unwrap_or(self.default_open);
        let state = window.use_keyed_state(self.id.clone(), cx, |_, _| Inner {
            open: default_open,
            height: Transition::at(
                if default_open { 1. } else { 0. },
                PANEL_DURATION,
                STARTING_FRAME,
                ease,
            ),
        });
        // A hora em que o quadro aparece: pela de agora, o painel tremia.
        let now = window.frame_time(cx);
        let reduce = cx.reduce_motion();
        let (open, progress, running) = state.update(cx, |inner, _| {
            if let Some(open) = self.open {
                inner.open = open;
            }
            let target = if inner.open { 1. } else { 0. };
            if reduce {
                // `motion-reduce:transition-none` dos usos do coss.
                inner.height = Transition::at(target, PANEL_DURATION, Duration::ZERO, ease);
            }
            inner.height.set(target, now);
            (
                inner.open,
                inner.height.value(now),
                inner.height.running(now),
            )
        });
        if running {
            window.request_animation_frame();
        }

        let controlled = self.open.is_some();
        let listeners = self.on_open_change;
        let toggle: Toggle = {
            let state = state.clone();
            Rc::new(move |window, cx| {
                let next = !state.read(cx).open;
                if !controlled {
                    state.update(cx, |inner, cx| {
                        inner.open = next;
                        cx.notify();
                    });
                }
                for listener in &listeners {
                    listener(next, window, cx);
                }
                // Controlado, quem mudou foi o ouvinte.
                cx.notify(view);
            })
        };
        let collapsible = CollapsibleState {
            id: self.id,
            open,
            progress,
            toggle,
        };
        let content = self.content.map(|build| build(&collapsible, window, cx));
        div()
            .refine_style(&self.style)
            .when_some(content, |this, content| this.child(content))
    }
}

/// `CollapsibleTrigger` (`data-slot="collapsible-trigger"`).
#[derive(IntoElement)]
pub struct CollapsibleTrigger {
    id: ElementId,
    open: bool,
    toggle: Toggle,
    on_hover: Option<HoverHandler>,
    focus_ring: Option<Vec<crate::kit::BoxShadow>>,
    children: Vec<AnyElement>,
    style: StyleRefinement,
}

impl CollapsibleTrigger {
    /// `data-panel-open`, para estilos que dependem do painel aberto.
    pub fn is_open(&self) -> bool {
        self.open
    }

    /// Anel no foco do teclado (`focus-visible:ring-*` do `className`).
    pub fn focus_visible_ring(mut self, ring: Vec<crate::kit::BoxShadow>) -> Self {
        self.focus_ring = Some(ring);
        self
    }

    /// Avisa quando o ponteiro entra ou sai (para `hover:` com transição).
    pub fn on_hover(mut self, handler: impl Fn(&bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_hover = Some(Box::new(handler));
        self
    }
}

impl ParentElement for CollapsibleTrigger {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl Styled for CollapsibleTrigger {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for CollapsibleTrigger {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let toggle = self.toggle;
        crate::kit::base::Button::new(self.id)
            .aria_expanded(self.open)
            // O `<button>` do navegador não centraliza e herda a altura da
            // linha (`line-height: inherit` do preflight; 1.5 no `html`).
            .justify_start()
            .line_height(crate::kit::relative(1.5))
            .refine_style(&self.style)
            .on_click(move |_: &ClickEvent, window, cx| toggle(window, cx))
            .when_some(self.on_hover, |this, on_hover| this.on_hover(on_hover))
            .when_some(self.focus_ring, |this, ring| {
                this.focus_visible(move |style| style.shadow(ring.clone()))
            })
            .children(self.children)
    }
}

/// `CollapsiblePanel` (`data-slot="collapsible-panel"`).
#[derive(IntoElement)]
pub struct CollapsiblePanel {
    id: ElementId,
    progress: f32,
    open: bool,
    children: Vec<AnyElement>,
    style: StyleRefinement,
}

impl ParentElement for CollapsiblePanel {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl Styled for CollapsiblePanel {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for CollapsiblePanel {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let mounted = self.open || self.progress > 0.;
        if !mounted {
            // Fechado e parado: `hidden`, fora do layout (sem padding nem gap).
            return div().hidden();
        }
        div()
            .w_full()
            .min_w_0()
            .refine_style(&self.style)
            .when(mounted, |this| {
                let content = div().w_full().children(self.children).into_any_element();
                this.child(MotionReveal::new(self.id, self.progress, content))
            })
    }
}
