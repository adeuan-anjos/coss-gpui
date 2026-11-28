//! Avatar — `apps/ui/registry/default/ui/avatar.tsx` do coss ui.
//!
//! Original: círculo `size-(--avatar-size, 32px)`, `overflow-hidden`,
//! `font-medium`, texto a 0,375 do tamanho com `leading-none`. A imagem cobre
//! o círculo (`object-cover`); o fallback (iniciais) fica em `bg-border`.
//! `AvatarGroup` ainda não foi portado.

use crate::kit::{
    App, FontWeight, ImageSource, IntoElement, ObjectFit, ParentElement, RenderOnce, SharedString,
    Styled, StyledImage, Window, div, img, px,
};
use crate::theme::ActiveTheme;

/// `--spacing(8)`.
pub const DEFAULT_SIZE: f32 = 32.;

#[derive(IntoElement)]
pub struct Avatar {
    size: f32,
    image: Option<ImageSource>,
    fallback: Option<SharedString>,
}

impl Avatar {
    pub fn new() -> Self {
        Self {
            size: DEFAULT_SIZE,
            image: None,
            fallback: None,
        }
    }

    /// Diâmetro em px (`--avatar-size`).
    pub fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    /// Foto; cobre o fallback quando carregada.
    pub fn image(mut self, image: impl Into<ImageSource>) -> Self {
        self.image = Some(image.into());
        self
    }

    /// Texto exibido sem foto (normalmente as iniciais).
    pub fn fallback(mut self, text: impl Into<SharedString>) -> Self {
        self.fallback = Some(text.into());
        self
    }

    /// Iniciais de um nome: primeira letra das duas primeiras palavras.
    pub fn initials(name: &str) -> SharedString {
        name.split_whitespace()
            .take(2)
            .filter_map(|word| word.chars().next())
            .flat_map(char::to_uppercase)
            .collect::<String>()
            .into()
    }
}

impl Default for Avatar {
    fn default() -> Self {
        Self::new()
    }
}

impl RenderOnce for Avatar {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let size = px(self.size);
        div()
            .relative()
            .flex_shrink_0()
            .size(size)
            .rounded_full()
            .overflow_hidden()
            .flex()
            .items_center()
            .justify_center()
            .bg(theme.border)
            .font_weight(FontWeight::MEDIUM)
            .text_size(size * 0.375)
            .line_height(size * 0.375)
            .children(self.fallback)
            .children(self.image.map(|image| {
                img(image)
                    .absolute()
                    .inset_0()
                    .size_full()
                    .rounded_full()
                    .object_fit(ObjectFit::Cover)
            }))
    }
}
