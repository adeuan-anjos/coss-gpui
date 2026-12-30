//! VoiceWave: o som que o microfone ouve, agora.
//! **Não existe no coss ui** (extensão, ver [`super`]).
//!
//! A onda de um áudio já gravado é a do [`crate::Slider::waveform`]; esta é a
//! de um som que ainda acontece. Ela anda pelo relógio do monitor, não a cada
//! bloco do microfone: os blocos chegam em intervalos desiguais, e a onda
//! andaria aos soluços.

use std::cell::RefCell;
use std::collections::VecDeque;
use std::rc::Rc;
use std::time::{Duration, Instant};

use crate::kit::{
    App, Bounds, ContentMask, ElementId, Hsla, InteractiveElement as _, IntoElement,
    ParentElement as _, Pixels, RenderOnce, Styled as _, Window, canvas, div, fill, point,
    prelude::FluentBuilder as _, px, size,
};
use crate::theme::with_alpha;

use super::motion::frame_now;
use super::voice::{Meter, VoiceLevel};

/// A largura de uma barra e a distância até a seguinte.
const BAR: f32 = 2.;
const PITCH: f32 = 4.;
/// Quanto tempo cabe em cada barra da onda que anda.
const SLOT: f64 = 0.05;
/// O silêncio ainda é um ponto.
const DOT: f32 = 2.;
/// A ponta mais antiga some neste tanto de px.
const FADE: f32 = 32.;

/// A beirada desbotada de uma onda que se abre.
const EDGE: f32 = 56.;
/// Quanto o brilho da espera leva para atravessar.
const SWEEP: Duration = Duration::from_millis(1500);

/// O brilho da espera em `x` (0 a 1 da largura): um morro que entra por um lado
/// e sai pelo outro antes de recomeçar.
fn glow(x: f32, sweep: f32) -> f32 {
    const WIDE: f32 = 0.17;
    let away = (x - (sweep * (1. + 5. * WIDE) - 2.5 * WIDE)) / WIDE;
    (-away * away).exp()
}

/// O jeito da onda.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum VoiceWaveKind {
    /// Os últimos segundos, andando para a esquerda: uma gravação.
    #[default]
    History,
    /// Umas poucas barras no lugar, subindo e descendo: quem fala agora (até 256).
    Bars(usize),
}

struct Wave {
    last: Instant,
    meter: Meter,
    /// As barras já fechadas, da mais nova para a mais velha.
    bars: VecDeque<f32>,
    /// O pico da barra que está entrando, e quanto do tempo dela passou.
    peak: f32,
    filled: f64,
    time: f64,
}

impl Wave {
    fn new(now: Instant) -> Self {
        Self {
            last: now,
            meter: Meter::default(),
            bars: VecDeque::new(),
            peak: 0.,
            filled: 0.,
            time: 0.,
        }
    }

    /// Anda até `now`. Guarda no máximo `room` barras.
    fn advance(&mut self, level: f32, room: usize, now: Instant) {
        // Uma pausa longa (a janela minimizada) não precisa preencher horas.
        let dt = now
            .saturating_duration_since(self.last)
            .as_secs_f64()
            .min(SLOT * room.max(1) as f64);
        self.last = now;
        self.time += dt;
        self.meter.step(level, dt);
        self.filled += dt / SLOT;
        while self.filled >= 1. {
            self.filled -= 1.;
            self.bars.push_front(self.peak);
            self.peak = self.meter.at;
        }
        self.peak = self.peak.max(self.meter.at);
        self.bars.truncate(room);
    }
}

/// A altura (0 a 1) da barra `ix` de `count`, com o volume `level`: as do meio
/// sobem mais, e cada uma no seu passo.
fn bar_level(ix: usize, count: usize, level: f32, time: f64) -> f32 {
    let half = (count.max(2) - 1) as f32 / 2.;
    let side = (ix as f32 - half).abs() / half;
    let step = ix as f64 * 1.7;
    let beat = 0.5 + 0.5 * ((time * (6.3 + (step * 1.3).sin() * 1.9) + step).sin() as f32);
    (level * (1. - 0.45 * side) * (0.45 + 0.55 * beat)).clamp(0., 1.)
}

/// A onda de um som ao vivo.
#[derive(IntoElement)]
pub struct VoiceWave {
    id: ElementId,
    level: VoiceLevel,
    kind: VoiceWaveKind,
    active: bool,
    busy: f32,
    reveal: f32,
    height: f32,
    color: Option<Hsla>,
}

impl VoiceWave {
    pub fn new(id: impl Into<ElementId>, level: &VoiceLevel) -> Self {
        Self {
            id: id.into(),
            level: level.clone(),
            kind: VoiceWaveKind::default(),
            active: true,
            busy: 0.,
            reveal: 1.,
            height: 24.,
            color: None,
        }
    }

    pub fn kind(mut self, kind: VoiceWaveKind) -> Self {
        self.kind = match kind {
            VoiceWaveKind::Bars(count) => VoiceWaveKind::Bars(count.clamp(1, 256)),
            kind => kind,
        };
        self
    }

    /// Parada, ela fica como estava e não pede quadros (a não ser na espera, ver
    /// [`Self::busy`]).
    pub fn active(mut self, active: bool) -> Self {
        self.active = active;
        self
    }

    /// Quanto a onda já virou espera (0 a 1): as barras baixam e um brilho corre
    /// por elas. Só na [`VoiceWaveKind::History`].
    pub fn busy(mut self, busy: f32) -> Self {
        self.busy = busy.clamp(0., 1.);
        self
    }

    /// Quanto dela se vê (0 a 1), a partir da direita, com a beirada desbotada.
    pub(super) fn reveal(mut self, reveal: f32) -> Self {
        self.reveal = reveal;
        self
    }

    /// A altura, em px (padrão: 24).
    pub fn height(mut self, height: f32) -> Self {
        self.height = height;
        self
    }

    /// A cor das barras (padrão: a do texto em volta).
    pub fn color(mut self, color: Hsla) -> Self {
        self.color = Some(color);
        self
    }
}

impl RenderOnce for VoiceWave {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let now = frame_now(window, cx);
        let wave = window
            .use_keyed_state((self.id.clone(), "wave"), cx, |_, _| {
                Rc::new(RefCell::new(Wave::new(now)))
            })
            .read(cx)
            .clone();
        let color = self.color.unwrap_or_else(|| window.text_style().color);
        let (kind, active, level) = (self.kind, self.active, self.level.get());
        // Movimento reduzido: a altura ainda diz o volume, mas nada corre. O
        // histórico vira uma fila de barras no lugar.
        let reduce = cx.reduce_motion();
        let (busy, reveal) = (self.busy, self.reveal);
        let history = kind == VoiceWaveKind::History;
        let sweep =
            (busy > 0. && history).then(|| super::loop_phase(SWEEP, window, cx).unwrap_or(0.5));
        if active {
            window.request_animation_frame();
        }
        let key = self.id.clone();
        div()
            .id(self.id)
            .relative()
            .h(px(self.height))
            .map(|this| match kind {
                VoiceWaveKind::History => this.w_full().min_w_0(),
                VoiceWaveKind::Bars(count) => this
                    .flex_none()
                    .w(px((count.max(1) as f32) * PITCH - (PITCH - BAR))),
            })
            .children(crate::probe::here(
                || crate::probe::key(&key, "wave"),
                "voice-wave",
                crate::probe::square(),
                Some(if active { 1. } else { 0. }),
            ))
            .child(
                canvas(
                    |_, _, _| {},
                    move |bounds: Bounds<Pixels>, _, window, _| {
                        let mut wave = wave.borrow_mut();
                        let width = f32::from(bounds.size.width);
                        let room = (width / PITCH).ceil() as usize + 1;
                        if active {
                            wave.advance(level, room, now);
                        } else {
                            wave.last = now;
                        }
                        let bar = |x: f32, level: f32, alpha: f32, window: &mut Window| {
                            let height = f32::from(bounds.size.height);
                            let tall = DOT + (height - DOT).max(0.) * level;
                            let at = point(px(x), px((height - tall) / 2.));
                            window.paint_quad(
                                fill(
                                    Bounds::new(bounds.origin + at, size(px(BAR), px(tall))),
                                    with_alpha(color, alpha),
                                )
                                .corner_radii(px(BAR / 2.)),
                            );
                        };
                        match kind {
                            VoiceWaveKind::Bars(count) => {
                                for ix in 0..count {
                                    let time = if reduce { 0. } else { wave.time };
                                    let level = bar_level(ix, count, wave.meter.at, time);
                                    bar(ix as f32 * PITCH, level, 1., window);
                                }
                            }
                            VoiceWaveKind::History if reduce => {
                                let count = ((width + PITCH - BAR) / PITCH) as usize;
                                for ix in 0..count {
                                    let level = bar_level(ix, count, wave.meter.at, 0.);
                                    bar(ix as f32 * PITCH, level, reveal, window);
                                }
                            }
                            VoiceWaveKind::History => {
                                let mask = ContentMask { bounds };
                                let filled = wave.filled as f32;
                                window.with_content_mask(Some(mask), |window| {
                                    for ix in 0..=room {
                                        let x =
                                            width + (PITCH - BAR) - (ix as f32 + filled) * PITCH;
                                        let level = match ix.checked_sub(1) {
                                            None => wave.peak,
                                            Some(ix) => wave.bars.get(ix).copied().unwrap_or(0.),
                                        };
                                        let hidden = (width + EDGE) * (1. - reveal) - EDGE;
                                        let mut alpha = ((x + BAR) / FADE).clamp(0., 1.)
                                            * ((x - hidden) / EDGE).clamp(0., 1.);
                                        let mut level = level;
                                        if let Some(sweep) = sweep {
                                            let glow = glow(x / width.max(1.), sweep);
                                            level += (0.1 + 0.45 * glow - level) * busy;
                                            alpha *= 1. + (0.3 + 0.7 * glow - 1.) * busy;
                                        }
                                        if alpha > 0. {
                                            bar(x, level, alpha, window);
                                        }
                                    }
                                });
                            }
                        }
                    },
                )
                .size_full(),
            )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A posição e a altura da barra que entrou primeiro, quadro a quadro, com o
    /// microfone mandando um bloco novo a cada 20 ms.
    #[test]
    fn a_bar_moves_the_same_step_every_frame() {
        let start = Instant::now();
        let mut wave = Wave::new(start);
        let mut before = 0.;
        for frame in 1..=960u32 {
            let now = start + Duration::from_secs_f64(f64::from(frame) / 240.);
            wave.advance(0.5 + 0.5 * ((frame / 5) as f32).sin(), 400, now);
            let at = (wave.bars.len() as f64 + wave.filled) * f64::from(PITCH);
            let step = at - before;
            assert!((step - f64::from(PITCH) / SLOT / 240.).abs() < 1e-6);
            before = at;
        }
        assert_eq!(wave.bars.len(), 80);
    }

    #[test]
    fn the_glow_leaves_before_it_starts_over() {
        for x in [0., 0.5, 1.] {
            assert!(glow(x, 0.) < 0.01 && glow(x, 1.) < 0.01);
        }
        assert!(glow(0.5, 0.5) > 0.99);
    }

    #[test]
    fn a_long_pause_does_not_fill_forever() {
        let start = Instant::now();
        let mut wave = Wave::new(start);
        wave.advance(1., 50, start + Duration::from_secs(36_000));
        assert!(wave.bars.len() <= 50);
    }

    #[test]
    fn the_bars_rest_in_silence_and_stay_in_range() {
        for ix in 0..5 {
            assert_eq!(bar_level(ix, 5, 0., 3.2), 0.);
            for step in 0..200 {
                let level = bar_level(ix, 5, 1., f64::from(step) * 0.05);
                assert!((0. ..=1.).contains(&level));
            }
        }
    }
}
