//! Spinner — `apps/ui/registry/default/ui/spinner.tsx` do coss ui.
//!
//! Original: `Loader2Icon` do Lucide com `animate-spin` (uma volta por
//! segundo, linear).

use std::time::Duration;

use crate::icon::{Icon, IconName};
use crate::kit::{App, Hsla, IntoElement, RenderOnce, TimedTransformation, Transformation, Window};

/// O `Loader2Icon` sem classe de tamanho: 24 px, o `width`/`height` padrão do
/// Lucide (o `size-4` vem do contexto, como o `[&_svg]:size-4` do Button;
/// achado da comparação numérica: o exemplo do topo tinha 16 px).
pub const DEFAULT_SIZE: f32 = 24.;

#[derive(IntoElement)]
pub struct Spinner {
    size: f32,
    color: Option<Hsla>,
}

impl Spinner {
    pub fn new() -> Self {
        Self {
            size: DEFAULT_SIZE,
            color: None,
        }
    }

    pub fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    pub fn color(mut self, color: Hsla) -> Self {
        self.color = Some(color);
        self
    }
}

impl Default for Spinner {
    fn default() -> Self {
        Self::new()
    }
}

impl RenderOnce for Spinner {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let icon = Icon::new(IconName::LoaderCircle)
            .size(self.size)
            .with_timed_transformation(TimedTransformation::rotation(
                Duration::from_secs(1),
                Transformation::default(),
            ));
        match self.color {
            Some(color) => icon.color(color),
            None => icon,
        }
    }
}
