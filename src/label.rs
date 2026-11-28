//! Label — `apps/ui/registry/default/ui/label.tsx` do coss ui.
//!
//! `inline-flex items-center gap-2 font-medium text-sm/4 text-foreground`.
//! Aceita filhos (por exemplo, um checkbox antes do texto).

use crate::kit::{
    AnyElement, App, FontWeight, Hsla, IntoElement, ParentElement, RenderOnce, SharedString,
    Styled, Window, div, prelude::FluentBuilder as _, px,
};
use crate::theme::ActiveTheme;

#[derive(IntoElement)]
pub struct Label {
    text: Option<SharedString>,
    color: Option<Hsla>,
    children: Vec<AnyElement>,
}

impl Label {
    pub fn new(text: impl Into<SharedString>) -> Self {
        Self {
            text: Some(text.into()),
            color: None,
            children: Vec::new(),
        }
    }

    /// Label sem texto próprio, só com filhos.
    pub fn empty() -> Self {
        Self {
            text: None,
            color: None,
            children: Vec::new(),
        }
    }

    /// Cor do texto (padrão: `--foreground`).
    pub fn color(mut self, color: Hsla) -> Self {
        self.color = Some(color);
        self
    }
}

impl ParentElement for Label {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Label {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let color = self.color.unwrap_or(cx.theme().foreground);
        div()
            .flex()
            .items_center()
            .gap(px(8.))
            .font_weight(FontWeight::MEDIUM)
            .text_size(px(14.))
            .line_height(px(16.))
            .text_color(color)
            .children(self.children)
            .when_some(self.text, |this, text| this.child(text))
    }
}
