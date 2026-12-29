//! ChatJumpToLatestButton — `apps/ui/registry/default/chat/chat-jump-to-latest-button.tsx`
//! do coss ui.
//!
//! Um invólucro `rounded-full bg-popover/90 backdrop-blur-xs` com um
//! `Button variant="outline" size="xs"` redondo (`gap-2 rounded-full`), o
//! `ArrowDown` e o texto. `backdrop-blur-xs`: `backdrop_blur(px(4.))`, a
//! conversa atrás desfocada com desvio padrão de 4 px (GPUI do fork,
//! correção 26; só o renderer do Windows desenha o desfoque, nas outras
//! plataformas o fundo fica a 90% sem ele, página "Browser vs GPUI").
//! `pointer-events-auto`: o botão recebe o ponteiro dentro da camada
//! `pointer-events-none` da conversa; `before:rounded-full`: o reflexo do
//! botão acompanha o raio redondo.

use std::rc::Rc;

use crate::button::{Button, ButtonSize, ButtonVariant};
#[allow(unused_imports)]
use crate::engine::prelude::*;
use crate::icon::IconName;
use crate::kit::{
    App, ClickEvent, ElementId, Hsla, IntoElement, ParentElement, RenderOnce, SharedString, Styled,
    Window, div, px,
};
use crate::theme::{ActiveTheme, with_alpha};

type ClickHandler = Rc<dyn Fn(&mut Window, &mut App)>;

/// ChatJumpToLatestButton (`data-slot="chat-jump-to-latest"`).
#[derive(IntoElement)]
pub struct ChatJumpToLatestButton {
    id: ElementId,
    label: SharedString,
    on_click: Option<ClickHandler>,
    surface: Option<Hsla>,
}

impl ChatJumpToLatestButton {
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            on_click: None,
            surface: None,
        }
    }

    /// Extensão: a superfície da conversa (padrão `--popover`), para o
    /// `bg-popover/90` do invólucro ([`super::ChatConversation::surface`]).
    pub fn surface(mut self, color: Hsla) -> Self {
        self.surface = Some(color);
        self
    }

    pub fn on_click(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for ChatJumpToLatestButton {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let on_click = self.on_click;
        let key = crate::probe::key(&self.id, "jump-latest");
        div()
            .relative()
            .children(crate::probe::here_interactive(
                || key,
                "jump-latest",
                crate::probe::square(),
                None,
            ))
            .rounded_full()
            .bg(with_alpha(self.surface.unwrap_or(theme.popover), 0.9))
            .backdrop_blur(px(4.)) // backdrop-blur-xs
            .child(
                Button::new(self.id)
                    .variant(ButtonVariant::Outline)
                    .size(ButtonSize::Xs)
                    .radius(999.)
                    .gap(8.)
                    .icon(IconName::ArrowDown)
                    .label(self.label)
                    .on_click(move |_: &ClickEvent, window, cx| {
                        if let Some(on_click) = &on_click {
                            on_click(window, cx);
                        }
                    }),
            )
    }
}
