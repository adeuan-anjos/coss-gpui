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

use crate::kit::{App, ElementId, FocusHandle, Window};

struct State {
    hovered: bool,
    open: bool,
    focus: FocusHandle,
}

/// Estado de hover, foco e menu aberto de uma linha, guardado entre os
/// quadros pelo id dela. Barato de clonar.
#[derive(Clone)]
pub struct HoverGroup(Rc<RefCell<State>>);

impl HoverGroup {
    /// O grupo da linha `id` (o mesmo a cada quadro).
    pub fn new(id: impl Into<ElementId>, window: &mut Window, cx: &mut App) -> Self {
        let state = window
            .use_keyed_state(id, cx, |_, cx| {
                Rc::new(RefCell::new(State {
                    hovered: false,
                    open: false,
                    focus: cx.focus_handle(),
                }))
            })
            .read(cx)
            .clone();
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
        move |hovered, window, _| {
            state.borrow_mut().hovered = *hovered;
            window.refresh();
        }
    }

    /// Para o `Menu::on_open_change` de um menu dentro da linha.
    pub fn on_open_change(&self) -> impl Fn(bool, &mut Window, &mut App) + 'static {
        let state = self.0.clone();
        move |open, window, _| {
            state.borrow_mut().open = open;
            window.refresh();
        }
    }
}
