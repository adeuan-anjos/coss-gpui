//! Separator — `apps/ui/registry/default/ui/separator.tsx` do coss ui.
//!
//! `shrink-0 bg-border`; horizontal `h-px w-full`; vertical `w-px`, esticado
//! na altura do pai (`self-stretch`) a menos que a altura seja dada
//! (`not-[[class^='h-']]:self-stretch`). Os métodos de estilo fazem o papel do
//! `className` (`my-4`, `bg-primary/72`, `h-4`...).
//!
//! ```ignore
//! Separator::horizontal().my(px(16.));
//! Separator::vertical();
//! ```

use crate::kit::{
    AnyElement, App, Hsla, IntoElement, ParentElement, RenderOnce, StyleRefinement, Styled, Window,
    base::StyledExt as _, div, px,
};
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
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

impl Separator {
    pub fn new(orientation: Orientation) -> Self {
        Self {
            orientation,
            color: None,
            style: StyleRefinement::default(),
            children: Vec::new(),
        }
    }

    pub fn horizontal() -> Self {
        Self::new(Orientation::Horizontal)
    }

    pub fn vertical() -> Self {
        Self::new(Orientation::Vertical)
    }

    /// Troca a cor da linha (por exemplo, `theme.sidebar_border`); o mesmo
    /// que `.bg(color)`.
    pub fn color(mut self, color: Hsla) -> Self {
        self.color = Some(color);
        self
    }
}

/// Filhos por cima da linha, como o `before:` do `ToggleGroupSeparator`
/// (com `.relative()` na linha).
impl ParentElement for Separator {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl Styled for Separator {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for Separator {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let has_height = self.style.size.height.is_some();
        let line = div()
            .flex_shrink_0()
            .bg(self.color.unwrap_or(cx.theme().border));
        let line = match self.orientation {
            Orientation::Horizontal => line.h(px(1.)).w_full(),
            Orientation::Vertical if has_height => line.w(px(1.)),
            Orientation::Vertical => line.w(px(1.)).self_stretch(),
        };
        line.refine_style(&self.style).children(self.children)
    }
}
