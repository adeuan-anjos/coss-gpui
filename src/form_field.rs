//! Field — `apps/ui/registry/default/ui/field.tsx` do coss ui (o módulo
//! `field` já é a moldura comum dos campos; por isso este se chama
//! `form_field`).
//!
//! | Parte | Classes do coss | Aqui |
//! |---|---|---|
//! | `Field` | `flex flex-col items-start gap-2` | coluna, espaço 8 |
//! | `FieldLabel` | `inline-flex items-center gap-2 font-medium text-base/4.5 text-foreground data-disabled:opacity-64 sm:text-sm/4` | as mesmas classes do [`crate::Label`]: é ele |
//! | `FieldDescription` | `text-muted-foreground text-xs` | 12 px, linha 16 |
//! | `FieldError` | `text-destructive-foreground text-xs` | 12 px, linha 16 |
//!
//! - Not ported: `text-base/4.5` do `FieldLabel` (só abaixo de `sm`; no desktop vale `sm:text-sm/4`, a medida do Label).
//! - Not ported: `FieldItem`, `FieldControl`, `FieldValidity` e a validação do Base UI (`validate`, `validationMode`, `data-disabled`); a página Field (os exemplos usam Checkbox, Select e Form, não portados).

use crate::kit::{
    AnyElement, App, IntoElement, ParentElement, RenderOnce, SharedString, StyleRefinement, Styled,
    Window, base::StyledExt as _, div, px,
};
use crate::theme::ActiveTheme;

pub use crate::label::Label as FieldLabel;

/// `Field`: rótulo, campo, descrição e erro em coluna.
#[derive(IntoElement, Default)]
pub struct Field {
    children: Vec<AnyElement>,
    style: StyleRefinement,
}

impl Field {
    pub fn new() -> Self {
        Self::default()
    }
}

impl ParentElement for Field {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl Styled for Field {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for Field {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .items_start()
            .gap(px(8.))
            .children(self.children)
            .refine_style(&self.style)
    }
}

/// `FieldDescription`: `text-muted-foreground text-xs`.
#[derive(IntoElement)]
pub struct FieldDescription {
    text: SharedString,
}

impl FieldDescription {
    pub fn new(text: impl Into<SharedString>) -> Self {
        Self { text: text.into() }
    }
}

impl RenderOnce for FieldDescription {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        div()
            .text_color(cx.theme().muted_foreground)
            .text_size(px(12.))
            .line_height(px(16.))
            .child(self.text)
    }
}

/// `FieldError`: `text-destructive-foreground text-xs`.
#[derive(IntoElement)]
pub struct FieldError {
    text: SharedString,
}

impl FieldError {
    pub fn new(text: impl Into<SharedString>) -> Self {
        Self { text: text.into() }
    }
}

impl RenderOnce for FieldError {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        div()
            .text_color(cx.theme().destructive_foreground)
            .text_size(px(12.))
            .line_height(px(16.))
            .child(self.text)
    }
}
