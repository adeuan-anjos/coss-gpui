//! Skeleton — `apps/ui/registry/default/ui/skeleton.tsx` do coss ui.
//!
//! | Classe | Conversão |
//! |---|---|
//! | `rounded-sm` | raio padrão de 8 px, trocado pelos métodos de estilo |
//! | `[background:linear-gradient(120deg,transparent_40%,var(--skeleton-highlight),transparent_60%)_var(--color-muted)_0_0/200%_100%_fixed]` | `--muted` como cor de fundo do bloco e, por cima, a faixa de brilho: degradê de 120° numa imagem de 200% × 100% da janela, presa à janela (`fixed`) e repetida na horizontal |
//! | `[--skeleton-highlight:--alpha(var(--color-white)/64%)]` | brilho branco a 64% no tema claro |
//! | `dark:[--skeleton-highlight:--alpha(var(--color-white)/4%)]` | branco a 4% no escuro |
//! | `animate-skeleton` | `skeleton 2s -1s infinite linear`: a imagem anda de `0 0` até `-200% 0` (uma imagem inteira, 2 × a largura da janela) em 2 s, começando na metade; o relógio começa quando o bloco aparece, como a animação do CSS |
//!
//! Como a imagem é presa à janela, todos os skeletons brilham juntos, como uma
//! faixa só. Movimento reduzido não para nada: o `skeleton.tsx` não tem
//! `motion-reduce:`; quem quer parar usa [`Skeleton::animate`] (o
//! `motion-reduce:animate-none` do chat), e a faixa fica parada na posição
//! `0 0`, como no CSS.
//!
//! O GPUI pinta degradês de duas cores; a faixa (transparente → brilho →
//! transparente) é a subida e a descida em duas camadas, cada uma recortada
//! do seu lado da linha do meio da faixa. A linha é diagonal e o recorte do
//! GPUI é retangular, então, na coluna que a linha cruza, o recorte vai de
//! linha em linha de pixel físico. Cada camada é o bloco inteiro com os cantos
//! dele, então o desenho não depende da cor por trás do skeleton.

use crate::kit::{
    AbsoluteLength, AnyElement, App, Bounds, ContentMask, Corners, Hsla, IntoElement,
    ParentElement, Pixels, RenderOnce, StyleRefinement, Styled, Window, base::StyledExt as _,
    canvas, div, fill, linear_color_stop, linear_gradient, point, px,
};
use crate::theme::{ActiveTheme, radius, with_alpha};

/// Duração de um ciclo (`skeleton 2s`).
const CYCLE_SECONDS: f64 = 2.;
/// `-1s`: a animação começa na metade.
const DELAY_SECONDS: f64 = 1.;
/// Direção do `120deg` do CSS (para onde o degradê aponta).
const DIRECTION: (f32, f32) = (0.866_025_4, 0.5);

#[derive(IntoElement)]
pub struct Skeleton {
    style: StyleRefinement,
    animate: bool,
    highlight: Option<Hsla>,
    children: Vec<AnyElement>,
}

impl Skeleton {
    pub fn new() -> Self {
        Self {
            style: StyleRefinement::default(),
            animate: true,
            highlight: None,
            children: Vec::new(),
        }
    }

    /// `--skeleton-highlight`: a cor do meio da faixa.
    pub fn highlight(mut self, color: Hsla) -> Self {
        self.highlight = Some(color);
        self
    }

    /// `false` é o `animate-none`: a faixa fica parada na posição de origem
    /// do fundo (`0 0`), sem pedir quadros.
    pub fn animate(mut self, animate: bool) -> Self {
        self.animate = animate;
        self
    }
}

impl Default for Skeleton {
    fn default() -> Self {
        Self::new()
    }
}

impl ParentElement for Skeleton {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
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

/// Fração do ciclo em que a imagem está: `0` é a posição `0 0`; a animação
/// começa em `0.5` (`-1s`).
fn progress(elapsed: Option<f64>) -> f32 {
    match elapsed {
        Some(seconds) => ((seconds + DELAY_SECONDS) % CYCLE_SECONDS / CYCLE_SECONDS) as f32,
        None => 0.,
    }
}

/// Distâncias (a partir do centro do elemento, na direção [`DIRECTION`]) do
/// começo, meio e fim da faixa de brilho, com a imagem na fração `progress`
/// do ciclo, na janela de tamanho `viewport`.
///
/// A imagem tem 2 × a largura da janela e a altura dela; com `background-
/// position: X%`, ela fica em `(janela − imagem) × X` = `−largura × X`: de `0`
/// a `-200%` ela anda uma imagem inteira para a direita.
fn band(bounds: Bounds<Pixels>, viewport: (f32, f32), progress: f32) -> (f32, f32, f32) {
    let (vw, vh) = viewport;
    let (ux, uy) = DIRECTION;
    let tile = 2. * vw;
    let length = tile * ux + vh * uy;
    let origin_x = progress * tile;
    let center = bounds.center();
    let (cx, cy) = (f32::from(center.x), f32::from(center.y));
    // Centro da imagem repetida mais próxima do elemento.
    let base = origin_x + vw;
    let k = ((cx - base) / tile).round();
    let image_x = base + k * tile;
    let offset = (image_x - cx) * ux + (vh / 2. - cy) * uy;
    let at = |t: f32| (t - 0.5) * length + offset;
    (at(0.4), at(0.5), at(0.6))
}

/// Recortes de cada camada: a subida (antes da linha do meio da faixa) e a
/// descida (depois dela). `peak` é a distância da linha do meio a partir do
/// centro; `scale`, os pixels físicos por pixel lógico.
fn split(
    bounds: Bounds<Pixels>,
    peak: f32,
    scale: f32,
) -> (Vec<Bounds<Pixels>>, Vec<Bounds<Pixels>>) {
    let (ux, uy) = DIRECTION;
    let left = f32::from(bounds.left());
    let right = f32::from(bounds.right());
    let top = f32::from(bounds.top());
    let bottom = f32::from(bounds.bottom());
    let center = bounds.center();
    let (cx, cy) = (f32::from(center.x), f32::from(center.y));
    // x da linha do meio na altura `y`.
    let peak_x = |y: f32| cx + (peak - (y - cy) * uy) / ux;
    let rect = |x0: f32, y0: f32, x1: f32, y1: f32| {
        Bounds::from_corners(point(px(x0), px(y0)), point(px(x1), px(y1)))
    };
    // As divisas entre recortes caem na grade de pixels físicos: o GPUI
    // arredonda cada recorte para fora, ao pixel inteiro, e uma divisa no meio
    // de um pixel o deixava pintado pelas duas camadas (linha clara).
    let snap = |x: f32| (x * scale).round() / scale;
    let (mut rising, mut falling) = (Vec::new(), Vec::new());
    // A linha desce para a esquerda: no alto ela está mais à direita.
    let lo = snap(peak_x(bottom)).clamp(left, right);
    let hi = snap(peak_x(top)).clamp(left, right);
    if lo > left {
        rising.push(rect(left, top, lo, bottom));
    }
    if hi < right {
        falling.push(rect(hi, top, right, bottom));
    }
    if hi > lo {
        // Uma linha de pixel físico por vez, alinhada à grade da tela.
        let step = 1. / scale;
        let mut y = (top * scale).floor() / scale;
        while y < bottom {
            let (y0, y1) = (y.max(top), (y + step).min(bottom));
            let x = snap(peak_x((y0 + y1) / 2.)).clamp(lo, hi);
            if x > lo {
                rising.push(rect(lo, y0, x, y1));
            }
            if x < hi {
                falling.push(rect(x, y0, hi, y1));
            }
            y += step;
        }
    }
    (rising, falling)
}

impl RenderOnce for Skeleton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        // O relógio da animação começa quando o bloco aparece.
        let started = *window.use_state(cx, |_, _| crate::clock::now()).read(cx);
        let theme = cx.theme();
        // `--skeleton-highlight`.
        let highlight = self.highlight.unwrap_or(Hsla {
            a: if theme.is_dark { 0.04 } else { 0.64 },
            ..crate::kit::white()
        });
        // Os mesmos cantos que o fundo do bloco (`rounded-sm` e o que vier
        // dos métodos de estilo).
        let sm = AbsoluteLength::from(px(radius::SM));
        let radii = &self.style.corner_radii;
        let corners = Corners {
            top_left: radii.top_left.unwrap_or(sm),
            top_right: radii.top_right.unwrap_or(sm),
            bottom_right: radii.bottom_right.unwrap_or(sm),
            bottom_left: radii.bottom_left.unwrap_or(sm),
        };
        let animate = self.animate;
        div()
            .relative()
            .rounded(px(radius::SM)) // rounded-sm
            .bg(theme.muted)
            .refine_style(&self.style)
            .child(
                canvas(
                    |_, _, _| {},
                    move |bounds, _, window, _| {
                        if bounds.size.width <= px(0.) || bounds.size.height <= px(0.) {
                            return;
                        }
                        let elapsed =
                            animate.then(|| (crate::clock::now() - started).as_secs_f64());
                        let viewport = window.viewport_size();
                        let (d0, d1, d2) = band(
                            bounds,
                            (f32::from(viewport.width), f32::from(viewport.height)),
                            progress(elapsed),
                        );
                        let size = (f32::from(bounds.size.width), f32::from(bounds.size.height));
                        // Distâncias dos cantos do bloco, a partir do centro.
                        let reach = (size.0 * DIRECTION.0 + size.1 * DIRECTION.1) / 2.;
                        if reach > d0 && -reach < d2 {
                            // Como no fundo do `div`.
                            let corners = corners
                                .to_pixels(window.rem_size())
                                .clamp_radii_for_quad_size(bounds.size);
                            let layer = |from: f32, to: f32, a: Hsla, b: Hsla| {
                                let (angle, p0, p1) = gradient_stops(size, from, to);
                                fill(
                                    bounds,
                                    linear_gradient(
                                        angle,
                                        linear_color_stop(a, p0),
                                        linear_color_stop(b, p1),
                                    ),
                                )
                                .corner_radii(corners)
                            };
                            let clear = with_alpha(highlight, 0.);
                            let rising = layer(d0, d1, clear, highlight);
                            let falling = layer(d1, d2, highlight, clear);
                            let (rising_masks, falling_masks) =
                                split(bounds, d1, window.scale_factor());
                            for (quad, masks) in [(rising, rising_masks), (falling, falling_masks)]
                            {
                                for mask in masks {
                                    window.with_content_mask(
                                        Some(ContentMask { bounds: mask }),
                                        |window| window.paint_quad(quad.clone()),
                                    );
                                }
                            }
                        }
                        if animate {
                            window.request_animation_frame();
                        }
                    },
                )
                .absolute()
                .top_0()
                .left_0()
                .size_full(),
            )
            // O conteúdo fica por cima do fundo, como no CSS.
            .children(self.children)
    }
}

#[cfg(test)]
mod tests {
    use super::{DIRECTION, gradient_stops, split};
    use crate::kit::{Bounds, point, px, size};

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

    /// Os recortes das duas camadas cobrem o bloco inteiro, sem sobra nem
    /// sobreposição, e cada pedaço fica do lado certo da linha do meio.
    #[test]
    fn split_covers_the_box_once() {
        let bounds = Bounds::new(point(px(10.3), px(7.25)), size(px(224.), px(44.)));
        let scale = 2.;
        for peak in [-300., -40., -3., 0., 17.5, 60., 300.] {
            let (rising, falling) = split(bounds, peak, scale);
            let area = |b: &Bounds<_>| f32::from(b.size.width) * f32::from(b.size.height);
            let total: f32 = rising.iter().chain(&falling).map(area).sum();
            assert!((total - 224. * 44.).abs() < 0.01, "peak {peak}: {total}");
            // Cada pedaço fica do seu lado da linha do meio, a menos de meio
            // pixel físico dela (a distância cresce para a direita e para
            // baixo).
            let center = bounds.center();
            let distance = |x: f32, y: f32| {
                (x - f32::from(center.x)) * DIRECTION.0 + (y - f32::from(center.y)) * DIRECTION.1
                    - peak
            };
            // Divisas na grade: até meio pixel físico de cada lado.
            let slack = (0.5 * DIRECTION.0 + 0.5 * DIRECTION.1) / scale + 1e-4;
            for b in &rising {
                let farthest = distance(f32::from(b.right()), f32::from(b.bottom()));
                assert!(farthest <= slack, "subida depois da linha: {b:?}");
            }
            for b in &falling {
                let nearest = distance(f32::from(b.left()), f32::from(b.top()));
                assert!(nearest >= -slack, "descida antes da linha: {b:?}");
            }
            // Divisas internas na grade de pixels físicos (o GPUI arredonda o
            // recorte para fora); só as bordas do bloco podem ser fracionárias.
            let on_grid = |v: f32| ((v * scale) - (v * scale).round()).abs() < 1e-3;
            let edges =
                [bounds.left(), bounds.right(), bounds.top(), bounds.bottom()].map(f32::from);
            for b in rising.iter().chain(&falling) {
                for v in [b.left(), b.right(), b.top(), b.bottom()].map(f32::from) {
                    assert!(
                        on_grid(v) || edges.iter().any(|e| (e - v).abs() < 1e-4),
                        "divisa fora da grade: {v}"
                    );
                }
            }
            // Pedaços de uma camada não se sobrepõem.
            for list in [&rising, &falling] {
                for (i, a) in list.iter().enumerate() {
                    for b in &list[i + 1..] {
                        let inter = a.intersect(b);
                        assert!(area(&inter) < 1e-4, "sobreposição {a:?} {b:?}");
                    }
                }
            }
        }
    }
}
