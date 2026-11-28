//! Separator — `apps/ui/registry/default/ui/separator.tsx` do coss ui.
//!
//! Original: `shrink-0 bg-border`; horizontal `h-px w-full`; vertical `w-px`
//! esticado na altura do pai (`self-stretch`).

use crate::kit::{App, Hsla, IntoElement, RenderOnce, Styled, Window, div, px};
use crate::theme::ActiveTheme;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Orientation {
    #[default]
    Horizontal,
    Vertical,
}

/// Linha de 1 px na cor `--border` do tema.
#[derive(IntoElement)]
pub struct Separator {
    orientation: Orientation,
    color: Option<Hsla>,
}

impl Separator {
    pub fn new(orientation: Orientation) -> Self {
        Self {
            orientation,
            color: None,
        }
    }

    pub fn horizontal() -> Self {
        Self::new(Orientation::Horizontal)
    }

    pub fn vertical() -> Self {
        Self::new(Orientation::Vertical)
    }

    /// Troca a cor da linha (por exemplo, `theme.sidebar_border`).
    pub fn color(mut self, color: Hsla) -> Self {
        self.color = Some(color);
        self
    }
}

impl RenderOnce for Separator {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let line = div()
            .flex_shrink_0()
            .bg(self.color.unwrap_or(cx.theme().border));
        match self.orientation {
            Orientation::Horizontal => line.h(px(1.)).w_full(),
            Orientation::Vertical => line.w(px(1.)).self_stretch(),
        }
    }
}
