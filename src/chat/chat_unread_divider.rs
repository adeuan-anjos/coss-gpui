//! ChatUnreadDivider — `apps/ui/registry/default/chat/chat-unread-divider.tsx`
//! do coss ui.
//!
//! `my-4 flex items-center gap-3 font-medium text-foreground text-xs`, com
//! uma linha `h-px flex-1 bg-input` de cada lado (a [`Separator`] na cor
//! `--input`).

use crate::kit::{
    App, FontWeight, IntoElement, ParentElement, RenderOnce, SharedString, StyleRefinement, Styled,
    Window, base::StyledExt as _, div, px,
};
use crate::separator::Separator;
use crate::theme::ActiveTheme;

/// ChatUnreadDivider (`data-slot="chat-unread-divider"`). Os métodos de
/// estilo fazem o papel do `className` (`my-0` na linha do tempo).
#[derive(IntoElement)]
pub struct ChatUnreadDivider {
    text: SharedString,
    style: StyleRefinement,
}

impl ChatUnreadDivider {
    pub fn new(text: impl Into<SharedString>) -> Self {
        Self {
            text: text.into(),
            style: StyleRefinement::default(),
        }
    }
}

impl Styled for ChatUnreadDivider {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for ChatUnreadDivider {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        div()
            .my(px(16.))
            .flex()
            .items_center()
            .gap(px(12.))
            .font_weight(FontWeight::MEDIUM)
            .text_color(theme.foreground)
            .text_size(px(12.))
            .line_height(px(16.))
            .refine_style(&self.style)
            .child(Separator::horizontal().color(theme.input).flex_1())
            .child(self.text)
            .child(Separator::horizontal().color(theme.input).flex_1())
    }
}
