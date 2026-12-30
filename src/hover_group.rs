//! Grupo de hover: o `group/<nome>` do Tailwind para o GPUI.
//!
//! No coss, a linha diz que é um grupo (`group/menu-item` no
//! `SidebarMenuItem`) e os filhos reagem ao estado dela
//! (`group-hover/menu-item:`, `group-focus-within/menu-item:`). Aqui a linha
//! cria um [`HoverGroup`], liga o hover e o foco dela a ele
//! ([`HoverGroup::on_hover`], [`HoverGroup::focus_handle`]) e entrega o grupo
//! aos filhos, que leem [`HoverGroup::active`]. O estado de menu aberto
//! (`data-[state=open]` do gatilho) entra por [`HoverGroup::on_open_change`],
//! ligado ao `Menu::on_open_change`.
//!
//! O foco dentro do grupo só conta quando veio do teclado
//! (`focus-visible`): depois de um clique a linha fica com o foco, e o que
//! aparece no hover ficaria preso à vista até clicar fora.

use std::cell::RefCell;
use std::rc::Rc;

use crate::kit::{
    AnyElement, App, Bounds, Div, ElementId, EntityId, FocusHandle, InteractiveElement as _,
    IntoElement as _, Pixels, Stateful, StatefulInteractiveElement as _, Window,
};

struct State {
    hovered: bool,
    open: bool,
    focus: FocusHandle,
    /// Onde a linha foi desenhada: só ela é refeita.
    view: EntityId,
}

/// Estado de hover, foco e menu aberto de uma linha, guardado entre os
/// quadros pelo id dela. Barato de clonar.
#[derive(Clone)]
pub struct HoverGroup(Rc<RefCell<State>>);

impl HoverGroup {
    /// O grupo da linha `id` (o mesmo a cada quadro).
    pub fn new(id: impl Into<ElementId>, window: &mut Window, cx: &mut App) -> Self {
        let view = window.current_view();
        let state = window
            .use_keyed_state(id, cx, |_, cx| {
                Rc::new(RefCell::new(State {
                    hovered: false,
                    open: false,
                    focus: cx.focus_handle(),
                    view,
                }))
            })
            .read(cx)
            .clone();
        state.borrow_mut().view = view;
        Self(state)
    }

    /// Foco da linha: ligue-o com `track_focus` no elemento da linha.
    pub fn focus_handle(&self) -> FocusHandle {
        self.0.borrow().focus.clone()
    }

    /// `group-hover`.
    pub fn hovered(&self) -> bool {
        self.0.borrow().hovered
    }

    /// Algum menu do grupo está aberto (`data-[state=open]`).
    pub fn open(&self) -> bool {
        self.0.borrow().open
    }

    /// Fecha o estado de menu aberto (o menu saiu da linha).
    pub fn clear_open(&self) {
        self.0.borrow_mut().open = false;
    }

    /// `group-focus-within`, só com o foco do teclado.
    pub fn keyboard_focus_within(&self, window: &Window, cx: &App) -> bool {
        self.focus_handle().contains_focused(window, cx) && window.last_input_was_keyboard()
    }

    /// Hover, foco do teclado dentro ou menu aberto: o que o `showOnHover` do
    /// `SidebarMenuAction` mostra.
    pub fn active(&self, window: &Window, cx: &App) -> bool {
        self.hovered() || self.open() || self.keyboard_focus_within(window, cx)
    }

    /// Para o `on_hover` do elemento da linha.
    pub fn on_hover(&self) -> impl Fn(&bool, &mut Window, &mut App) + 'static {
        let state = self.0.clone();
        move |hovered, _, cx| {
            state.borrow_mut().hovered = *hovered;
            let view = state.borrow().view;
            cx.notify(view);
        }
    }

    /// Para o `Menu::on_open_change` de um menu dentro da linha.
    pub fn on_open_change(&self) -> impl Fn(bool, &mut Window, &mut App) + 'static {
        let state = self.0.clone();
        move |open, _, cx| {
            state.borrow_mut().open = open;
            let view = state.borrow().view;
            cx.notify(view);
        }
    }
}

/// Hover entre irmãos: o `:has(~button:hover)` e o `button:hover~` do CSS,
/// com que um separador muda de cor ao lado do botão com hover (o Group e o
/// Toggle Group). O `group_hover` do GPUI só chega aos descendentes do
/// elemento do grupo, não aos irmãos dele; aqui o pai guarda a caixa de cada
/// filho ([`SiblingHover::attach`]) e acha o filho sob o ponteiro, que os
/// filhos leem no quadro seguinte ([`SiblingHover::hovered`]).
#[derive(Clone)]
pub(crate) struct SiblingHover(Rc<RefCell<SiblingState>>);

#[derive(Default)]
struct SiblingState {
    bounds: Vec<Bounds<Pixels>>,
    hovered: Option<usize>,
    /// `data-pressed` de cada filho visto no último layout
    /// ([`SiblingHover::probe`]) e o valor que o último render usou.
    pressed: Vec<Rc<std::cell::Cell<bool>>>,
    used: Vec<bool>,
    view: Option<EntityId>,
}

impl SiblingHover {
    /// O estado do pai `id` (o mesmo a cada quadro).
    pub(crate) fn new(id: impl Into<ElementId>, window: &mut Window, cx: &mut App) -> Self {
        let state = window
            .use_keyed_state(id, cx, |_, _| {
                Rc::new(RefCell::new(SiblingState::default()))
            })
            .read(cx)
            .clone();
        state.borrow_mut().view = Some(window.current_view());
        Self(state)
    }

    /// O filho sob o ponteiro, entre os que contam.
    pub(crate) fn hovered(&self) -> Option<usize> {
        self.0.borrow().hovered
    }

    /// Os filhos com `data-pressed` (os `count` primeiros), como o último
    /// layout os viu.
    pub(crate) fn pressed(&self, count: usize) -> Vec<bool> {
        let mut state = self.0.borrow_mut();
        while state.pressed.len() < count {
            state.pressed.push(Rc::default());
        }
        let used: Vec<bool> = state.pressed[..count].iter().map(|c| c.get()).collect();
        state.used = used.clone();
        used
    }

    /// Envolve o filho `index` para saber se o botão dele está com
    /// `data-pressed` ([`crate::button::PressedProbe`], sem caixa própria).
    /// Chame [`Self::pressed`] antes, no mesmo render.
    pub(crate) fn probe(&self, index: usize, child: AnyElement) -> AnyElement {
        let seen = self.0.borrow().pressed[index].clone();
        crate::button::PressedProbe { seen, child }.into_any_element()
    }

    /// Liga o pai (`parent`, com o `id` dele): só os filhos com
    /// `targets[i] == true` contam (um botão desabilitado não tem hover).
    pub(crate) fn attach(
        &self,
        parent: Div,
        id: impl Into<ElementId>,
        targets: Vec<bool>,
    ) -> Stateful<Div> {
        let prepainted = self.0.clone();
        let moved = self.0.clone();
        let left = self.0.clone();
        parent
            .on_children_prepainted(move |bounds, window, _| {
                let mut state = prepainted.borrow_mut();
                state.bounds = bounds;
                // O botão apertado é desenhado depois do separador que vem
                // antes dele: se mudou, mais um quadro.
                let changed = state
                    .used
                    .iter()
                    .zip(&state.pressed)
                    .any(|(used, seen)| *used != seen.get());
                if changed {
                    window.refresh();
                }
            })
            .id(id)
            .on_mouse_move(move |event, _, cx| {
                let mut state = moved.borrow_mut();
                let now = state
                    .bounds
                    .iter()
                    .position(|bounds| bounds.contains(&event.position))
                    .filter(|&ix| targets.get(ix).copied().unwrap_or(false));
                if now != state.hovered {
                    state.hovered = now;
                    if let Some(view) = state.view {
                        cx.notify(view);
                    }
                }
            })
            .on_hover(move |hovered, _, cx| {
                let mut state = left.borrow_mut();
                if !*hovered
                    && state.hovered.take().is_some()
                    && let Some(view) = state.view
                {
                    cx.notify(view);
                }
            })
    }
}
