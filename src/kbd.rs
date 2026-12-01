//! Kbd — `apps/ui/registry/default/ui/kbd.tsx` do coss ui.
//!
//! Tecla ou atalho de teclado: `h-5 min-w-5 rounded-[.25rem] bg-muted px-1
//! font-medium text-xs text-muted-foreground`.

use crate::icon::{Icon, IconName};
use crate::kit::{
    AnyElement, App, FontWeight, IntoElement, ParentElement, RenderOnce, SharedString, Styled,
    Window, div, prelude::FluentBuilder as _, px,
};
use crate::theme::ActiveTheme;

/// `rounded-[.25rem]`.
pub const RADIUS: f32 = 4.;
/// Dentro do Input Group: `[&>kbd]:rounded-[calc(var(--radius)-5px)]`.
pub(crate) const INPUT_GROUP_RADIUS: f32 = 5.;

enum Part {
    Text(SharedString),
    Icon(IconName),
}

#[derive(IntoElement)]
pub struct Kbd {
    parts: Vec<Part>,
    pub(crate) radius: f32,
}

impl Kbd {
    /// Tecla com o texto indicado (`"⌘K"`, `"Ctrl"`, `"Enter"`).
    pub fn new(text: impl Into<SharedString>) -> Self {
        Self {
            parts: vec![Part::Text(text.into())],
            radius: RADIUS,
        }
    }

    /// Tecla só com ícone (`[&_svg]:size-3`).
    pub fn icon(icon: IconName) -> Self {
        Self {
            parts: vec![Part::Icon(icon)],
            radius: RADIUS,
        }
    }

    /// Acrescenta texto depois do conteúdo atual (`gap-1`).
    pub fn text(mut self, text: impl Into<SharedString>) -> Self {
        self.parts.push(Part::Text(text.into()));
        self
    }

    /// Acrescenta um ícone depois do conteúdo atual.
    pub fn with_icon(mut self, icon: IconName) -> Self {
        self.parts.push(Part::Icon(icon));
        self
    }
}

impl RenderOnce for Kbd {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let color = theme.muted_foreground;
        // Só texto: centralizado por `text-align` na área toda, não como
        // caixa (ver o mesmo caso no Badge).
        let text_only = self.parts.len() == 1 && matches!(self.parts[0], Part::Text(_));
        let parts: Vec<AnyElement> = self
            .parts
            .into_iter()
            .map(|part| match part {
                Part::Text(text) => div()
                    .when(text_only, |this| this.flex_grow(1.).text_center())
                    .child(text)
                    .into_any_element(),
                Part::Icon(icon) => Icon::new(icon).size(12.).color(color).into_any_element(),
            })
            .collect();
        let mut root = div();
        // `font-sans`: os símbolos de tecla caem na mesma fonte que o Chrome
        // usa (`style::symbol_fallbacks`).
        root.text_style().font_fallbacks = Some(crate::style::symbol_fallbacks());
        root.flex()
            .flex_shrink_0()
            .items_center()
            .justify_center()
            .gap(px(4.))
            .h(px(20.))
            .min_w(px(20.))
            .px(px(4.))
            .rounded(px(self.radius))
            .bg(theme.muted)
            .text_color(color)
            .text_size(px(12.))
            .line_height(px(16.))
            .font_weight(FontWeight::MEDIUM)
            .whitespace_nowrap()
            .children(parts)
    }
}

/// KbdGroup: várias teclas lado a lado (`inline-flex items-center gap-1`).
#[derive(IntoElement, Default)]
pub struct KbdGroup {
    items: Vec<AnyElement>,
}

impl KbdGroup {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn key(mut self, key: Kbd) -> Self {
        self.items.push(key.into_any_element());
        self
    }

    /// Texto solto entre as teclas, como o `+` de `Ctrl + B`.
    pub fn text(mut self, text: impl Into<SharedString>) -> Self {
        self.items.push(div().child(text.into()).into_any_element());
        self
    }
}

impl RenderOnce for KbdGroup {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div().flex().items_center().gap(px(4.)).children(self.items)
    }
}
