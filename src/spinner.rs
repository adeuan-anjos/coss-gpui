//! Spinner — `apps/ui/registry/default/ui/spinner.tsx` do coss ui.
//!
//! Original: `Loader2Icon` do Lucide com `animate-spin` (uma volta por
//! segundo, linear).

use crate::icon::{Icon, IconName};
use crate::kit::{App, Hsla, IntoElement, RenderOnce, Transformation, Window, radians};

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
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        // `animate-spin`: uma volta por segundo, linear. O ângulo sai do
        // relógio das animações em loop (`crate::clock::now`), como o
        // Skeleton: com o relógio congelado (`clock MS`) o quadro é o mesmo do
        // site. O `with_timed_transformation` do GPUI usava o relógio próprio
        // e o quadro comparado mudava a cada rodada (pista de pixels, 01/12/2026).
        let started = *window.use_state(cx, |_, _| crate::clock::now()).read(cx);
        let turn = (crate::clock::now() - started).as_secs_f32().fract();
        window.request_animation_frame();
        let icon = Icon::new(IconName::LoaderCircle)
            .size(self.size)
            .with_transformation(Transformation::rotate(radians(
                turn * std::f32::consts::TAU,
            )));
        match self.color {
            Some(color) => icon.color(color),
            None => icon,
        }
    }
}
