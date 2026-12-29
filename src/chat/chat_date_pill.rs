//! ChatDatePill — `apps/ui/registry/default/chat/chat-date-pill.tsx` do coss ui.
//!
//! `pointer-events-none sticky top-4 z-20 mx-auto flex h-6 w-fit
//! items-center justify-center rounded-full border bg-popover/90 px-2
//! font-medium text-foreground text-xs backdrop-blur-xs`.
//!
//! `sticky top-4 z-20`: com [`ChatDatePill::sticky`], a pílula gruda a 16 px
//! do alto da conversa até o fim do grupo dela ([`crate::Sticky`], o
//! `position: sticky` que o GPUI não tem), por cima das mensagens.
//!
//! `backdrop-blur-xs`: `backdrop_blur(px(4.))`, as mensagens que passam por
//! baixo desfocadas com desvio padrão de 4 px (GPUI do fork, correção 26).
//! Só o renderer do Windows desenha o desfoque; nas outras plataformas a
//! pílula fica com o fundo a 90% sem ele (página "Browser vs GPUI").

use crate::base_popup::PopupReference;
#[allow(unused_imports)]
use crate::engine::prelude::*;
use crate::kit::{
    App, FontWeight, IntoElement, ParentElement, RenderOnce, SharedString, Styled, Window, div, px,
};
use crate::sticky::Sticky;
use crate::theme::{ActiveTheme, with_alpha};

/// ChatDatePill (`data-slot="chat-date-pill"`).
#[derive(IntoElement, Clone)]
pub struct ChatDatePill {
    text: SharedString,
}

impl ChatDatePill {
    pub fn new(text: impl Into<SharedString>) -> Self {
        Self { text: text.into() }
    }

    /// `sticky top-4`: grudada a 16 px do alto da área rolável até o fim de
    /// `container`, o grupo que contém a pílula (com
    /// [`PopupReference::measure`] como primeiro filho).
    pub fn sticky(self, container: &PopupReference) -> Sticky {
        // top-4
        Sticky::new(container, 16., move || self.clone().into_any_element())
    }
}

impl RenderOnce for ChatDatePill {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        // `mx-auto w-fit`: centralizada numa linha própria.
        div().flex().justify_center().child(
            div()
                .flex()
                .h(px(24.))
                .items_center()
                .justify_center()
                .rounded_full()
                .border_1()
                .border_color(theme.border)
                .bg(with_alpha(theme.popover, 0.9))
                .backdrop_blur(px(4.)) // backdrop-blur-xs
                .px(px(8.))
                .font_weight(FontWeight::MEDIUM)
                .text_color(theme.foreground)
                .text_size(px(12.))
                .line_height(px(16.))
                .child(self.text),
        )
    }
}
