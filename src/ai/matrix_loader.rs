//! MatrixLoader: uma grade de pontos que se acendem em padrões, para a espera
//! em que ainda não há nada a mostrar.
//! **Não existe no coss ui** (extensão, ver [`super`]).
//!
//! Cada padrão é uma função: a posição do ponto e o momento do ciclo dão o
//! brilho dele, de 0 a 1. Um padrão próprio é outra função
//! ([`MatrixPattern::Custom`]). O último instante de cada ciclo encosta no
//! primeiro, então a volta não dá salto.

use std::time::Duration;

use crate::kit::{
    App, Bounds, Hsla, IntoElement, Pixels, RenderOnce, Styled as _, Window, canvas, fill, point,
    px, size,
};
use crate::theme::with_alpha;

/// O brilho de um ponto apagado.
const REST: f32 = 0.16;
/// Quanto da célula o ponto ocupa.
const DOT: f32 = 0.68;

/// O desenho que corre pela grade.
#[derive(Clone, Copy, Debug, Default)]
pub enum MatrixPattern {
    /// Uma onda na diagonal.
    #[default]
    Wave,
    /// Anéis que saem do centro.
    Ripple,
    /// Um cometa dando a volta pela borda.
    Orbit,
    /// Gotas que caem, cada coluna no seu tempo.
    Rain,
    /// Uma linha que desce e sobe.
    Scan,
    /// Colunas que sobem e descem, como um equalizador.
    Bars,
    /// Um ponto que percorre a grade inteira, linha por linha.
    Snake,
    /// `f(coluna, linha, lado da grade, ciclo de 0 a 1)` devolve o brilho.
    Custom(fn(usize, usize, usize, f32) -> f32),
}

impl MatrixPattern {
    /// Os padrões prontos.
    pub const ALL: [Self; 7] = [
        Self::Wave,
        Self::Ripple,
        Self::Orbit,
        Self::Rain,
        Self::Scan,
        Self::Bars,
        Self::Snake,
    ];

    fn period(self) -> Duration {
        Duration::from_millis(match self {
            Self::Wave | Self::Custom(_) => 1400,
            Self::Ripple => 1600,
            Self::Orbit => 1100,
            Self::Rain => 1500,
            Self::Scan => 1600,
            Self::Bars => 1800,
            Self::Snake => 2000,
        })
    }

    /// O brilho do ponto (`x`, `y`) de uma grade `n` × `n`, com `t` de 0 a 1.
    fn level(self, x: usize, y: usize, n: usize, t: f32) -> f32 {
        let last = (n.max(2) - 1) as f32;
        let (fx, fy) = (x as f32, y as f32);
        // Um morro de uma volta: 1 no pico, 0 do outro lado do ciclo.
        let hill = |phase: f32, sharp: f32| {
            (0.5 + 0.5 * (phase * std::f32::consts::TAU).cos()).powf(sharp)
        };
        // Uma cauda: cheia na cabeça e some para trás dela.
        let tail = |behind: f32, length: f32| (1. - behind / length).max(0.);
        // Uma cabeça que passa por `count` pontos num ciclo: cada um acende
        // enquanto ela chega, não de uma vez, e a volta que se vê é contínua.
        let comet = |place: f32, count: f32, length: f32| {
            let behind = (t - place).rem_euclid(1.);
            let coming = 1. - (1. - behind) * count;
            tail(behind, length).powf(1.4).max(coming.max(0.))
        };
        match self {
            Self::Wave => hill(t - (fx + fy) / (2. * last) * 0.75, 2.),
            Self::Ripple => {
                let half = last / 2.;
                let distance = (fx - half).hypot(fy - half) / half.hypot(half);
                hill(t - distance * 0.6, 2.5)
            }
            Self::Orbit => match ring_index(x, y, n) {
                Some((ix, count)) => comet(ix as f32 / count as f32, count as f32, 0.55),
                None => 0.,
            },
            Self::Rain => {
                // Passos fixos e diferentes: parece sorteado e repete igual.
                let start = (x * 7 % 5) as f32 / 5.;
                // Começa uma casa acima da grade: a primeira linha também acende aos
                // poucos.
                let head = (t + start).fract() * (n as f32 * 1.7 + 1.) - 1.;
                let behind = head - fy;
                if behind < 0. {
                    (1. + behind).max(0.)
                } else {
                    tail(behind, 2.6)
                }
            }
            Self::Scan => {
                let at = (0.5 - 0.5 * (t * std::f32::consts::TAU).cos()) * last;
                tail((fy - at).abs(), 1.4)
            }
            Self::Bars => {
                let wave = |k: f32, shift: f32| {
                    0.5 + 0.5 * ((t * k + shift) * std::f32::consts::TAU).sin()
                };
                let shift = (x * 3 % 5) as f32 / 5.;
                let height = 0.6 + (wave(1., shift) * 0.6 + wave(2., shift * 2.) * 0.4) * last;
                (height - (last - fy)).clamp(0., 1.)
            }
            Self::Snake => {
                let column = if y.is_multiple_of(2) { x } else { n - 1 - x };
                let count = (n * n) as f32;
                comet((y * n + column) as f32 / count, count, 0.36)
            }
            Self::Custom(level) => level(x, y, n, t),
        }
        .clamp(0., 1.)
    }
}

/// O lugar de um ponto da borda, no sentido do relógio a partir do canto de
/// cima à esquerda, e quantos há. `None` para os de dentro.
fn ring_index(x: usize, y: usize, n: usize) -> Option<(usize, usize)> {
    let last = n - 1;
    let count = (4 * last).max(1);
    if y == 0 {
        Some((x, count))
    } else if x == last {
        Some((last + y, count))
    } else if y == last {
        Some((3 * last - x, count))
    } else if x == 0 {
        Some((4 * last - y, count))
    } else {
        None
    }
}

/// A grade de pontos.
#[derive(IntoElement)]
pub struct MatrixLoader {
    pattern: MatrixPattern,
    size: f32,
    grid: usize,
    color: Option<Hsla>,
    duration: Option<Duration>,
    square: bool,
}

impl Default for MatrixLoader {
    fn default() -> Self {
        Self::new()
    }
}

impl MatrixLoader {
    pub fn new() -> Self {
        Self {
            pattern: MatrixPattern::default(),
            size: 20.,
            grid: 5,
            color: None,
            duration: None,
            square: false,
        }
    }

    pub fn pattern(mut self, pattern: MatrixPattern) -> Self {
        self.pattern = pattern;
        self
    }

    /// O lado, em px (padrão: 20).
    pub fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    /// Quantos pontos por lado (padrão: 5; de 2 a 16).
    pub fn grid(mut self, grid: usize) -> Self {
        self.grid = grid.clamp(2, 16);
        self
    }

    /// A cor dos pontos (padrão: a do texto em volta).
    pub fn color(mut self, color: Hsla) -> Self {
        self.color = Some(color);
        self
    }

    /// Tempo de um ciclo (padrão: o do padrão escolhido).
    pub fn duration(mut self, duration: Duration) -> Self {
        self.duration = Some(duration);
        self
    }

    /// Pontos quadrados, como pixels.
    pub fn square(mut self, square: bool) -> Self {
        self.square = square;
        self
    }
}

/// As caixas dos pontos em pixels da tela, todas do mesmo tamanho e à mesma
/// distância: a 125% e a 150%, sem isso, uns sairiam maiores que os outros.
/// Sem dois pixels para cada ponto, cabem menos pontos: devolve quantos.
fn cells(side: f32, grid: usize, scale: f32) -> (usize, f32, f32, f32) {
    let device = (side * scale).round();
    let grid = grid.min((device / 2.) as usize).max(1);
    let pitch = (device / grid as f32).floor().max(2.);
    let dot = (pitch * DOT).round().clamp(1., pitch - 1.);
    // O que sobrou da divisão vai igual para os dois lados.
    let used = pitch * grid as f32 - (pitch - dot);
    let start = ((device - used) / 2.).floor().max(0.);
    (grid, start / scale, pitch / scale, dot / scale)
}

impl RenderOnce for MatrixLoader {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let color = self.color.unwrap_or_else(|| window.text_style().color);
        let period = self.duration.unwrap_or_else(|| self.pattern.period());
        // Parado, um meio-tom igual em todos: ainda parece uma espera.
        let phase = super::loop_phase(period, window, cx);
        let Self {
            pattern,
            grid,
            square,
            size: side,
            ..
        } = self;
        canvas(
            |_, _, _| {},
            move |bounds: Bounds<Pixels>, _, window, _| {
                let scale = window.scale_factor();
                let snap = |value: Pixels| px((f32::from(value) * scale).round() / scale);
                let origin = point(snap(bounds.origin.x), snap(bounds.origin.y));
                let (grid, start, pitch, dot) = cells(side, grid, scale);
                let corner = if square { 0. } else { dot / 2. };
                for y in 0..grid {
                    for x in 0..grid {
                        let level = phase.map_or(0.4, |t| pattern.level(x, y, grid, t));
                        let at = point(px(start + pitch * x as f32), px(start + pitch * y as f32));
                        let alpha = REST + (1. - REST) * level;
                        window.paint_quad(
                            fill(
                                Bounds::new(origin + at, size(px(dot), px(dot))),
                                with_alpha(color, alpha),
                            )
                            .corner_radii(px(corner)),
                        );
                    }
                }
            },
        )
        .flex_none()
        .size(px(side))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_pattern_loops_without_a_jump() {
        for pattern in MatrixPattern::ALL {
            let mut lit = false;
            for y in 0..5 {
                for x in 0..5 {
                    let end = pattern.level(x, y, 5, 0.9999);
                    let start = pattern.level(x, y, 5, 0.);
                    assert!(
                        (end - start).abs() < 0.02,
                        "{pattern:?} em {x},{y}: {end} → {start}"
                    );
                    // A 240 quadros por segundo, nenhum ponto acende nem apaga
                    // mais de um quarto de uma vez.
                    let steps = (pattern.period().as_secs_f32() * 240.) as usize;
                    let at = |step: usize| pattern.level(x, y, 5, step as f32 / steps as f32);
                    let jump = (1..steps)
                        .map(|step| (at(step) - at(step - 1)).abs())
                        .fold(0., f32::max);
                    assert!(jump < 0.25, "{pattern:?} em {x},{y} pisca: {jump}");
                    lit |= (0..40).any(|t| pattern.level(x, y, 5, t as f32 / 40.) > 0.8);
                }
            }
            assert!(lit, "{pattern:?} nunca acende");
        }
    }

    #[test]
    fn dots_are_even_at_every_scale() {
        for scale in [1., 1.25, 1.5, 1.75, 2.] {
            for (side, grid) in [(16., 4), (20., 5), (24., 5), (32., 7), (64., 8), (16., 16)] {
                let (grid, start, pitch, dot) = cells(side, grid, scale);
                for value in [start, pitch, dot] {
                    let device = value * scale;
                    assert!((device - device.round()).abs() < 1e-3);
                }
                let end = start + pitch * grid as f32 - (pitch - dot);
                assert!(
                    dot > 0. && end <= side + 0.5,
                    "{side}/{grid} a {scale}: {end}"
                );
            }
        }
    }
}
