//! Tooltip — `apps/ui/registry/default/ui/tooltip.tsx` do coss ui.
//!
//! O texto aparece acima do gatilho (`side="top"`, `sideOffset={4}`) depois de
//! 600 ms com o ponteiro parado sobre ele, o `delay` padrão do Base UI, e some
//! assim que o ponteiro sai. Com o foco do teclado no gatilho
//! (`:focus-visible`), aparece na hora e some quando o foco sai. Não recebe foco: o gatilho continua focável e
//! clicável normalmente.
//!
//! ```ignore
//! Tooltip::new("copy", Button::new("copy-btn").icon(IconName::Copy))
//!     .content("Copy to clipboard");
//! ```
//!
//! Diferença conhecida: a entrada do original anima `opacity` e `scale` (98% →
//! 100%); o GPUI não escala elementos, então só a opacidade é animada.
//!
//! | Classe do original | Aqui |
//! |---|---|
//! | `relative flex rounded-md border bg-popover text-popover-foreground text-xs shadow-md/5` e o reflexo `before:pointer-events-none before:absolute before:inset-0 before:rounded-[calc(var(--radius-md)-1px)] before:shadow-[0_1px_--theme(--color-black/4%)] dark:before:shadow-[0_-1px_--theme(--color-white/6%)]` | `style::popup_surface` com `radius::MD` e `shadow_md(0.05)` |
//! | `px-(--viewport-inline-padding) py-1 [--viewport-inline-padding:--spacing(2)]` | `px(8)`, `py(4)` |
//! | `size-full overflow-clip h-(--popup-height,auto) w-(--popup-width,auto)` | o balão tem o tamanho do texto |
//! | `z-50 h-(--positioner-height) w-(--positioner-width) max-w-(--available-width)` | o posicionador do `gpui-base` (camada `deferred`, ajustado à janela) |
//! | `origin-(--transform-origin) data-starting-style:scale-98 data-ending-style:scale-98 transition-[width,height,scale,opacity]` | só a opacidade (acima) |
//! | `text-balance` | `.text_balance()` (o GPUI modificado equilibra as linhas, como o navegador) |
//! | `transition-[top,left,right,bottom,transform] data-instant:transition-none data-instant:duration-0` e a troca suave de conteúdo `**:data-current:data-ending-style:opacity-0 **:data-current:data-starting-style:opacity-0 **:data-previous:data-ending-style:opacity-0 **:data-previous:data-starting-style:opacity-0 **:data-current:w-[calc(var(--popup-width)-2*var(--viewport-inline-padding)-2px)] **:data-previous:w-[calc(var(--popup-width)-2*var(--viewport-inline-padding)-2px)] **:data-previous:truncate **:data-current:opacity-100 **:data-previous:opacity-100 **:data-current:transition-opacity **:data-previous:transition-opacity` | **Not ported**: no coss, passar de um gatilho a outro sem fechar desliza o balão e troca o texto com fade (`TooltipProvider`); aqui cada tooltip abre e fecha sozinho |

use std::time::Duration;

use crate::base_popup::Popup;
#[allow(unused_imports)]
use crate::engine::prelude::*;
use crate::kit::{
    AnyElement, App, AvailableSpace, ElementId, InteractiveElement, IntoElement, MouseButton,
    ParentElement, Pixels, Point, RenderOnce, SharedString, Size, StatefulInteractiveElement as _,
    Styled, Window,
    base::{POPUP_PRIORITY, TestSupportExt as _},
    div, point,
    prelude::FluentBuilder as _,
    px, size,
};
use crate::popup::{Align, Side, anchor, focus_visible_within, hover_state};
use crate::style::{TRANSITION, ease, popup_surface, shadow_md};
use crate::theme::{ActiveTheme, radius};

/// `delay` padrão do `Tooltip.Root` do Base UI.
pub const DEFAULT_DELAY: Duration = Duration::from_millis(600);

/// TooltipPopup: o balão do tooltip, também usado pelo Popover com
/// `tooltip_style`.
///
/// `rounded-md border bg-popover text-xs shadow-md/5`, com `px-2 py-1`.
pub(crate) fn tooltip_surface(theme: &crate::Theme, content: AnyElement) -> crate::kit::Div {
    popup_surface(theme, radius::MD, shadow_md(0.05)) // bg-popover text-popover-foreground
        // `text-balance`
        .text_balance()
        .text_size(px(12.))
        .line_height(px(16.))
        .child(div().relative().px(px(8.)).py(px(4.)).child(content))
}

/// O balão sem gatilho, por cima de tudo, onde `place` disser a partir do
/// tamanho dele: a dica que segue os pontos de um gráfico. Chame no `prepaint`.
/// Não recebe o ponteiro.
pub(crate) fn defer_balloon(
    theme: &crate::Theme,
    content: AnyElement,
    opacity: f32,
    place: impl FnOnce(Size<Pixels>) -> Point<Pixels>,
    window: &mut Window,
    cx: &mut App,
) {
    let mut balloon = tooltip_surface(theme, content)
        .opacity(opacity)
        .into_any_element();
    let free = size(AvailableSpace::MaxContent, AvailableSpace::MaxContent);
    let wide = balloon.layout_as_root(free, window, cx);
    let view = window.viewport_size();
    let edge = px(crate::popup::COLLISION_PADDING);
    let at = place(wide);
    let at = point(
        at.x.min(view.width - edge - wide.width).max(edge),
        at.y.min(view.height - edge - wide.height).max(edge),
    );
    window.defer_draw(balloon, at, POPUP_PRIORITY, None);
}

#[derive(IntoElement)]
pub struct Tooltip {
    id: ElementId,
    trigger: AnyElement,
    content: Option<AnyElement>,
    side: Side,
    align: Align,
    side_offset: f32,
    delay: Duration,
    max_width: Option<f32>,
    disabled: bool,
    default_open: bool,
    full_width: bool,
}

impl Tooltip {
    pub fn new(id: impl Into<ElementId>, trigger: impl IntoElement) -> Self {
        Self {
            id: id.into(),
            trigger: trigger.into_any_element(),
            content: None,
            side: Side::Top,
            align: Align::Center,
            side_offset: 4.,
            delay: DEFAULT_DELAY,
            max_width: None,
            disabled: false,
            full_width: false,
            default_open: false,
        }
    }

    /// Texto do tooltip.
    pub fn content(mut self, text: impl Into<SharedString>) -> Self {
        self.content = Some(div().child(text.into()).into_any_element());
        self
    }

    /// Conteúdo qualquer no lugar do texto.
    pub fn content_element(mut self, element: impl IntoElement) -> Self {
        self.content = Some(element.into_any_element());
        self
    }

    pub fn side(mut self, side: Side) -> Self {
        self.side = side;
        self
    }

    pub fn align(mut self, align: Align) -> Self {
        self.align = align;
        self
    }

    /// Distância do gatilho, em px (padrão 4).
    pub fn side_offset(mut self, offset: f32) -> Self {
        self.side_offset = offset;
        self
    }

    /// Tempo com o ponteiro parado antes de abrir (padrão 600 ms).
    pub fn delay(mut self, delay: Duration) -> Self {
        self.delay = delay;
        self
    }

    /// Largura máxima do balão, como `className="max-w-40"`.
    pub fn max_width(mut self, width: f32) -> Self {
        self.max_width = Some(width);
        self
    }

    /// Começa aberto (`defaultOpen`); depois segue o ponteiro normalmente.
    pub fn default_open(mut self, open: bool) -> Self {
        self.default_open = open;
        self
    }

    /// O gatilho ocupa a largura do pai (o `w-full` do `SidebarMenuButton`:
    /// no coss o gatilho é o próprio botão, sem elemento em volta).
    pub(crate) fn full_width(mut self) -> Self {
        self.full_width = true;
        self
    }

    /// Desliga o tooltip sem mudar o gatilho.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

impl RenderOnce for Tooltip {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let state = hover_state(self.id.clone(), self.default_open, window, cx);
        // O Base UI também abre o tooltip, sem espera, com o foco do teclado no
        // gatilho, e fecha quando o foco sai.
        let (focus, focus_visible) = focus_visible_within(self.id.clone(), window, cx);
        let open = !self.disabled && (state.read(cx).is_open() || focus_visible);
        let delay = self.delay;

        let trigger = div()
            .id((self.id.clone(), "trigger"))
            .track_focus(&focus)
            .flex()
            .when(self.full_width, |this| this.w_full())
            .on_hover({
                let state = state.clone();
                move |hovered, _, cx| {
                    state.update(cx, |state, cx| state.hover_trigger(*hovered, delay, cx));
                }
            })
            // Apertar o gatilho fecha o tooltip, como no Base UI. Na fase de
            // captura: um gatilho que consome o clique (o botão de um Menu)
            // não pode impedir isso.
            .capture_any_mouse_down({
                let state = state.clone();
                move |event, _, cx| {
                    if event.button == MouseButton::Left {
                        state.update(cx, |state, cx| state.close(cx));
                    }
                }
            })
            .child(self.trigger);

        // `transition-[scale,opacity]` com `data-starting-style:opacity-0` e
        // `data-ending-style:opacity-0`: entra e sai em 150 ms. Fechado, o
        // balão continua na tela até sumir (sem receber o ponteiro).
        let fade = window
            .use_keyed_state((self.id.clone(), "fade"), cx, |_, _| {
                std::rc::Rc::new(std::cell::RefCell::new(crate::style::Transition::at(
                    0.,
                    TRANSITION,
                    std::time::Duration::ZERO,
                    ease,
                )))
            })
            .read(cx)
            .clone();
        let now = crate::clock::instant();
        let reduce = cx.reduce_motion();
        let (opacity, fading) = {
            let mut fade = fade.borrow_mut();
            fade.set_motion(if open { 1. } else { 0. }, now, reduce);
            (fade.value(now), fade.running(now))
        };
        if fading {
            window.request_animation_frame();
        }
        let visible = open || opacity > 0.;

        let flip = crate::popup::Flip::state(self.id.clone(), window, cx);
        if !visible {
            flip.reset();
        }
        let side = flip.side(self.side);
        // A dica não segura a roda do mouse: rolando a conversa, uma dica que
        // abriu embaixo do ponteiro deixava a roda parada até ele se mexer.
        let popup = Popup::new(self.id.clone(), trigger)
            .pass_scroll()
            .flex()
            .when(self.full_width, |this| this.w_full())
            .anchor(anchor(side, self.align))
            .offset(px(self.side_offset))
            .margin(px(crate::popup::COLLISION_PADDING))
            .on_position(flip.observer(side, self.side_offset, window.viewport_size()));
        if !visible {
            return popup.into_any_element();
        }
        let Some(content) = self.content else {
            return popup.into_any_element();
        };
        let body = tooltip_surface(&theme, content)
            .child(flip.probe())
            .id((self.id.clone(), "popup"))
            .test_support()
            .when_some(self.max_width, |this, width| this.max_w(px(width)))
            .when(open, |this| {
                this.on_hover({
                    let state = state.clone();
                    move |hovered, _, cx| {
                        state.update(cx, |state, cx| state.hover_content(*hovered, cx));
                    }
                })
            })
            .opacity(opacity);
        popup.content(body).into_any_element()
    }
}
