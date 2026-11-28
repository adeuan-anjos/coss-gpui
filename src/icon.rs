//! Ícones Lucide (lucide.dev, licença ISC), os mesmos que o coss ui usa.
//!
//! Cada ícone é o SVG original embutido no binário: traço de 2 px em
//! `currentColor`, caixa 24 × 24. O GPUI pinta o SVG com uma cor só, então a
//! cor vem de [`Icon::color`].

use crate::kit::{
    App, Hsla, IntoElement, RenderOnce, Styled, Svg, Transformation, Window, px, svg,
};
use crate::theme::ActiveTheme;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum IconName {
    Download,
    LoaderCircle,
    Moon,
    Plus,
    Sun,
}

impl IconName {
    fn svg(self) -> &'static str {
        match self {
            Self::Download => include_str!("icons/download.svg"),
            Self::LoaderCircle => include_str!("icons/loader-circle.svg"),
            Self::Moon => include_str!("icons/moon.svg"),
            Self::Plus => include_str!("icons/plus.svg"),
            Self::Sun => include_str!("icons/sun.svg"),
        }
    }
}

/// Tamanho padrão dos ícones dentro de botões (`size-4`).
pub const DEFAULT_SIZE: f32 = 16.;

#[derive(IntoElement)]
pub struct Icon {
    name: IconName,
    size: f32,
    color: Option<Hsla>,
    transformation: Option<Transformation>,
    timed: Option<crate::kit::TimedTransformation>,
}

impl Icon {
    pub fn new(name: IconName) -> Self {
        Self {
            name,
            size: DEFAULT_SIZE,
            color: None,
            transformation: None,
            timed: None,
        }
    }

    pub fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    /// Cor do traço. Sem cor, usa `--foreground`.
    pub fn color(mut self, color: Hsla) -> Self {
        self.color = Some(color);
        self
    }

    pub fn with_transformation(mut self, transformation: Transformation) -> Self {
        self.transformation = Some(transformation);
        self
    }

    /// Animação contínua (por exemplo, o giro do [`crate::Spinner`]).
    pub fn with_timed_transformation(
        mut self,
        transformation: crate::kit::TimedTransformation,
    ) -> Self {
        self.timed = Some(transformation);
        self
    }
}

impl RenderOnce for Icon {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let color = self.color.unwrap_or(cx.theme().foreground);
        let mut icon: Svg = svg()
            .data(self.name.svg().as_bytes())
            .size(px(self.size))
            .flex_shrink_0()
            .text_color(color);
        if let Some(timed) = self.timed {
            icon = icon.with_timed_transformation(timed);
        } else if let Some(transformation) = self.transformation {
            icon = icon.with_transformation(transformation);
        }
        icon
    }
}
