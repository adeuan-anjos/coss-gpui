//! Skeleton — `apps/ui/registry/default/ui/skeleton.tsx` do coss ui.
//!
//! Bloco `bg-muted rounded-sm` com um brilho que atravessa a tela: no CSS, um
//! `linear-gradient(120deg, transparent 40%, highlight, transparent 60%)` de
//! 200% da largura da janela, `background-attachment: fixed`, que anda 200% em
//! 2 s (`animate-skeleton`, começando na metade). Como o fundo é fixo na
//! janela, todos os skeletons brilham juntos, como uma faixa só.
//!
//! O GPUI pinta degradês de duas cores. A faixa é feita com duas camadas: o
//! brilho subindo até o meio da faixa e, por cima, a cor de base voltando a
//! cobrir na segunda metade. O resultado é idêntico ao CSS sobre uma
//! superfície lisa ([`Skeleton::surface`], `--background` por padrão).

use std::time::{SystemTime, UNIX_EPOCH};

use crate::kit::{
    App, Bounds, Hsla, IntoElement, ParentElement, Pixels, RenderOnce, StyleRefinement, Styled,
    Window, base::StyledExt as _, canvas, div, fill, linear_color_stop, linear_gradient,
    prelude::FluentBuilder as _, px,
};
use crate::theme::{ActiveTheme, over, radius, with_alpha};

/// Duração de um ciclo (`skeleton 2s`).
const CYCLE_SECONDS: f64 = 2.;
/// `-1s`: a animação começa na metade.
const DELAY_SECONDS: f64 = 1.;
/// Direção do `120deg` do CSS (para onde o degradê aponta).
const DIRECTION: (f32, f32) = (0.866_025_4, 0.5);

#[derive(IntoElement)]
pub struct Skeleton {
    style: StyleRefinement,
    surface: Option<Hsla>,
}

impl Skeleton {
    pub fn new() -> Self {
        Self {
            style: StyleRefinement::default(),
            surface: None,
        }
    }

    /// Cor por trás do skeleton (padrão: `--background`).
    pub fn surface(mut self, color: Hsla) -> Self {
        self.surface = Some(color);
        self
    }
}

impl Default for Skeleton {
    fn default() -> Self {
        Self::new()
    }
}

impl Styled for Skeleton {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// Parâmetros de uma camada de degradê do GPUI (ângulo e posições das duas
/// cores, de 0 a 1) para que a cor mude entre as distâncias `d0` e `d1`,
/// medidas a partir do centro da caixa na direção [`DIRECTION`].
///
/// O GPUI estica a direção pela proporção da caixa e mede as posições na
/// maior dimensão; aqui o ângulo é corrigido para a direção final ficar
/// paralela à do CSS.
fn gradient_stops(size: (f32, f32), d0: f32, d1: f32) -> (f32, f32, f32) {
    let (w, h) = size;
    let (ux, uy) = DIRECTION;
    let theta = (uy / ux * (w / h)).atan();
    let angle = theta.to_degrees() + 90.;
    let (mut dx, mut dy) = (theta.cos(), theta.sin());
    if w > h {
        dy *= h / w;
    } else {
        dx *= w / h;
    }
    let extent = if dx.abs() > dy.abs() { w } else { h };
    (angle, 0.5 + d0 / extent, 0.5 + d1 / extent)
}

/// Distâncias (a partir do centro do elemento) do começo, meio e fim da faixa
/// de brilho no instante `seconds`, na janela de tamanho `viewport`.
fn band(bounds: Bounds<Pixels>, viewport: (f32, f32), seconds: f64) -> (f32, f32, f32) {
    let (vw, vh) = viewport;
    let (ux, uy) = DIRECTION;
    let tile = 2. * vw;
    let length = tile * ux + vh * uy;
    let progress = ((seconds + DELAY_SECONDS) % CYCLE_SECONDS / CYCLE_SECONDS) as f32;
    let origin_x = progress * tile;
    let center = bounds.center();
    let (cx, cy) = (f32::from(center.x), f32::from(center.y));
    // Centro da imagem mais próxima do elemento, na direção da faixa.
    let base = origin_x + vw;
    let k = ((cx - base) / tile).round();
    let image_x = base + k * tile;
    let offset = (image_x - cx) * ux + (vh / 2. - cy) * uy;
    let at = |t: f32| (t - 0.5) * length + offset;
    (at(0.4), at(0.5), at(0.6))
}

impl RenderOnce for Skeleton {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let surface = self.surface.unwrap_or(theme.background);
        let base = over(theme.muted, surface);
        // `--alpha(white/64%)`, `dark:--alpha(white/4%)`.
        let highlight = Hsla {
            a: if theme.is_dark { 0.04 } else { 0.64 },
            ..crate::kit::white()
        };
        let corner = self
            .style
            .corner_radii
            .top_left
            .map(|r| r.to_pixels(px(16.)))
            .unwrap_or(px(radius::SM));
        div()
            .relative()
            .rounded(px(radius::SM))
            .bg(base)
            .refine_style(&self.style)
            // Movimento reduzido: só a cor de base, sem o brilho que anda.
            .when(!cx.reduce_motion(), |this| {
                this.child(
                    canvas(
                        |_, _, _| {},
                        move |bounds, _, window, _| {
                            let seconds = SystemTime::now()
                                .duration_since(UNIX_EPOCH)
                                .map(|d| d.as_secs_f64())
                                .unwrap_or(0.);
                            let viewport = window.viewport_size();
                            let (d0, d1, d2) = band(
                                bounds,
                                (f32::from(viewport.width), f32::from(viewport.height)),
                                seconds,
                            );
                            let size =
                                (f32::from(bounds.size.width), f32::from(bounds.size.height));
                            if size.0 > 0. && size.1 > 0. {
                                // Como no CSS, o raio não passa da metade do
                                // lado menor; o `rounded_full` chega como 9999
                                // px e o brilho do círculo sumia.
                                let corner =
                                    corner.min(bounds.size.width.min(bounds.size.height) / 2.);
                                let (angle, p0, p1) = gradient_stops(size, d0, d1);
                                window.paint_quad(
                                    fill(
                                        bounds,
                                        linear_gradient(
                                            angle,
                                            linear_color_stop(with_alpha(highlight, 0.), p0),
                                            linear_color_stop(highlight, p1),
                                        ),
                                    )
                                    .corner_radii(corner),
                                );
                                let (angle, p1, p2) = gradient_stops(size, d1, d2);
                                window.paint_quad(
                                    fill(
                                        bounds,
                                        linear_gradient(
                                            angle,
                                            linear_color_stop(with_alpha(base, 0.), p1),
                                            linear_color_stop(base, p2),
                                        ),
                                    )
                                    .corner_radii(corner),
                                );
                            }
                            window.request_animation_frame();
                        },
                    )
                    .absolute()
                    .top_0()
                    .left_0()
                    .size_full(),
                )
            })
    }
}

#[cfg(test)]
mod tests {
    use super::{DIRECTION, gradient_stops};

    /// A camada reproduz a direção do CSS: andando `d` px na direção da
    /// faixa a partir do centro, a posição do GPUI anda `d / extent`.
    #[test]
    fn stops_follow_the_css_direction() {
        for size in [(200., 20.), (20., 200.), (40., 40.)] {
            let (angle, p0, p1) = gradient_stops(size, -10., 10.);
            assert!(p0 < 0.5 && p1 > 0.5);
            // Reconstrói a direção como o shader e confere o paralelismo.
            let radians = (angle - 90.).to_radians();
            let (mut dx, mut dy) = (radians.cos(), radians.sin());
            if size.0 > size.1 {
                dy *= size.1 / size.0;
            } else {
                dx *= size.0 / size.1;
            }
            let len = (dx * dx + dy * dy).sqrt();
            let (nx, ny) = (dx / len, dy / len);
            assert!((nx - DIRECTION.0).abs() < 1e-4 && (ny - DIRECTION.1).abs() < 1e-4);
        }
    }
}
