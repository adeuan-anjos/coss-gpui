//! VoiceOrb: a presença do agente numa conversa por voz. Um disco com ondas em
//! volta, que incham com o volume.
//! **Não existe no coss ui** (extensão, ver [`super`]).

use std::cell::RefCell;
use std::f64::consts::TAU;
use std::rc::Rc;

use crate::kit::{
    AnyElement, App, Bounds, ElementId, Hsla, InteractiveElement as _, IntoElement, ParentElement,
    PathBuilder, Pixels, RenderOnce, Styled as _, Window, canvas, div, point,
    prelude::FluentBuilder as _, px,
};
use crate::theme::{ActiveTheme, with_alpha};

use super::motion::{Spring, SpringStep, spring_time};
use super::voice::{Meter, VoiceLevel, VoiceState};
use super::{loop_time, mix};

const POINTS: usize = 72;
/// O raio do disco, na parte do lado que ele ocupa.
const CORE: f32 = 0.27;
/// As ondas de fora para dentro: opacidade, quanto passa do disco, lóbulos e
/// sentido em que giram.
const WAVES: [(f32, f32, f64, f64); 3] = [
    (0.1, 1., 2., 1.),
    (0.16, 0.68, 3., -0.8),
    (0.26, 0.36, 2., 1.5),
];

/// O que cada estado pede: a folga das ondas, o quanto o volume as estica, o
/// quanto ondulam e a velocidade.
fn wanted(state: VoiceState) -> [f32; 4] {
    match state {
        VoiceState::Connecting => [0.25, 0., 0.1, 2.4],
        VoiceState::Listening => [0.3, 0.6, 0.14, 1.1],
        VoiceState::Thinking => [0.42, 0., 0.42, 3.4],
        VoiceState::Speaking => [0.3, 0.7, 0.3, 1.9],
        VoiceState::Muted => [0.12, 0., 0.06, 0.5],
        VoiceState::Ended => [0., 0., 0., 0.],
    }
}

struct Orb {
    last: f64,
    springs: [Spring; 4],
    /// O quanto da cor é a do texto apagado: mudo ou encerrado.
    quiet: Spring,
    meter: Meter,
    /// As ondas giram pela soma do caminho: mudar a velocidade não as faz saltar.
    phase: f64,
}

struct Drawing {
    slack: f32,
    ripple: f32,
    level: f32,
    quiet: f32,
    phase: f64,
}

impl Orb {
    fn new(state: VoiceState, t: f64) -> Self {
        Self {
            last: t,
            springs: wanted(state).map(Spring::new),
            quiet: Spring::new(quiet(state)),
            meter: Meter::default(),
            phase: 0.,
        }
    }

    fn advance(&mut self, state: VoiceState, level: f32, t: f64) -> Drawing {
        let dt = spring_time(&mut self.last, t);
        let step = SpringStep::new(9., 0.85, dt);
        let mut values = [0.; 4];
        for (ix, target) in wanted(state).into_iter().enumerate() {
            values[ix] = self.springs[ix].step(target, &step).max(0.);
        }
        let [slack, stretch, ripple, speed] = values;
        self.phase += f64::from(speed) * dt;
        let level = self.meter.step(level, dt);
        // Ligando, as ondas respiram juntas.
        let breath = 0.06 * (t / 1.6 * TAU).sin() as f32 * slack / 0.3;
        Drawing {
            slack: (slack + breath + stretch * level).max(0.),
            ripple: ripple * (0.45 + 0.55 * level.max(1. - stretch)),
            level,
            quiet: self
                .quiet
                .step(quiet(state), &SpringStep::new(9., 0.95, dt))
                .clamp(0., 1.),
            phase: self.phase,
        }
    }
}

fn quiet(state: VoiceState) -> f32 {
    match state {
        VoiceState::Muted | VoiceState::Ended => 1.,
        _ => 0.,
    }
}

impl Drawing {
    /// O raio da onda `ix` neste ângulo, em lados da peça.
    fn radius(&self, ix: usize, angle: f64) -> f32 {
        let (_, reach, lobes, turn) = WAVES[ix];
        let spin = self.phase * turn;
        let wave = (angle * lobes + spin).sin() * 0.6
            + (angle * (lobes + 1.) - spin * 0.7 + ix as f64).sin() * 0.4;
        let past = reach * self.slack * (1. + self.ripple * wave as f32);
        // Nunca passa da caixa: perto da borda, estica cada vez menos.
        let room = 0.5 - CORE;
        CORE + room * (1. - (-past * 1.9).exp())
    }
}

fn paint(
    points: impl Iterator<Item = (f32, f32)>,
    bounds: Bounds<Pixels>,
    color: Hsla,
    window: &mut Window,
) {
    let side = bounds.size.width;
    let mut path = PathBuilder::fill();
    for (ix, (x, y)) in points.enumerate() {
        let at = bounds.center() + point(side * x, side * y);
        if ix == 0 {
            path.move_to(at);
        } else {
            path.line_to(at);
        }
    }
    path.close();
    if let Ok(path) = path.build() {
        window.paint_path(path, color);
    }
}

/// A esfera de voz.
#[derive(IntoElement)]
pub struct VoiceOrb {
    id: ElementId,
    state: VoiceState,
    level: Option<VoiceLevel>,
    size: f32,
    color: Option<Hsla>,
    children: Vec<AnyElement>,
}

impl VoiceOrb {
    pub fn new(id: impl Into<ElementId>, state: VoiceState) -> Self {
        Self {
            id: id.into(),
            state,
            level: None,
            size: 160.,
            color: None,
            children: Vec::new(),
        }
    }

    /// O volume de quem fala: o microfone enquanto ouve, a voz do agente enquanto
    /// ele responde.
    pub fn level(mut self, level: &VoiceLevel) -> Self {
        self.level = Some(level.clone());
        self
    }

    /// O lado, em px (padrão: 160), com as ondas.
    pub fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    /// A cor (padrão: `--foreground`).
    pub fn color(mut self, color: Hsla) -> Self {
        self.color = Some(color);
        self
    }
}

/// O que fica no meio, no lugar do disco: um [`super::AgentBot`], um
/// [`crate::Avatar`].
impl ParentElement for VoiceOrb {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for VoiceOrb {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let color = self.color.unwrap_or(theme.foreground);
        let state = self.state;
        let still = cx.reduce_motion();
        let t = loop_time(window, cx).as_secs_f64();
        let orb = window
            .use_keyed_state((self.id.clone(), "orb"), cx, |_, _| {
                Rc::new(RefCell::new(Orb::new(state, t)))
            })
            .read(cx)
            .clone();
        let settled = state == VoiceState::Ended && {
            let orb = orb.borrow();
            orb.springs[0].is_at(0.) && orb.quiet.is_at(1.)
        };
        if !still && !settled {
            window.request_animation_frame();
        }
        let level = match &self.level {
            Some(level) if state.has_sound() => level.get(),
            _ => 0.,
        };
        let core = self.children.is_empty();
        let key = self.id.clone();
        div()
            .id(self.id)
            .relative()
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .size(px(self.size))
            .children(crate::probe::here(
                || crate::probe::key(&key, "orb"),
                "voice-orb",
                crate::probe::square(),
                Some(state as u8 as f32),
            ))
            .child(
                canvas(
                    |_, _, _| {},
                    move |bounds: Bounds<Pixels>, _, window, _| {
                        if bounds.size.width <= px(0.) {
                            return;
                        }
                        let drawing = if still {
                            Orb::new(state, 0.).advance(state, 0., 0.)
                        } else {
                            orb.borrow_mut().advance(state, level, t)
                        };
                        let color = mix(color, theme.muted_foreground, drawing.quiet);
                        let turn = |ix: usize| ix as f64 / POINTS as f64 * TAU;
                        for (ix, wave) in WAVES.iter().enumerate() {
                            let ring = (0..POINTS).map(|point| {
                                let angle = turn(point);
                                let radius = drawing.radius(ix, angle);
                                (angle.cos() as f32 * radius, angle.sin() as f32 * radius)
                            });
                            paint(ring, bounds, with_alpha(color, wave.0), window);
                        }
                        if core {
                            let radius = CORE * (1. + 0.05 * drawing.level);
                            let ring = (0..POINTS).map(|point| {
                                let (sin, cos) = turn(point).sin_cos();
                                (cos as f32 * radius, sin as f32 * radius)
                            });
                            paint(ring, bounds, color, window);
                        }
                    },
                )
                .absolute()
                .top_0()
                .left_0()
                .size_full(),
            )
            .when(!core, |this| {
                this.child(div().relative().flex().flex_none().children(self.children))
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const STATES: [VoiceState; 6] = [
        VoiceState::Connecting,
        VoiceState::Listening,
        VoiceState::Thinking,
        VoiceState::Speaking,
        VoiceState::Muted,
        VoiceState::Ended,
    ];

    #[test]
    fn the_waves_never_leave_the_box_nor_jump() {
        for from in STATES {
            for to in STATES {
                let mut orb = Orb::new(from, 0.);
                let mut before = [f32::NAN; 3];
                for frame in 0..720u32 {
                    let t = f64::from(frame) / 240.;
                    // O volume muda aos degraus, como num microfone.
                    let level = if frame / 24 % 2 == 0 { 1. } else { 0.1 };
                    let state = if t < 1. { from } else { to };
                    let drawing = orb.advance(state, level, t);
                    for (ix, before) in before.iter_mut().enumerate() {
                        let radius = drawing.radius(ix, 0.7);
                        assert!((CORE..0.5).contains(&radius), "{state:?} {radius}");
                        // Num lado de 160 px, menos de 2,5 px por quadro.
                        let step = (radius - *before).abs();
                        assert!(step.is_nan() || step < 0.016, "{from:?} → {to:?}: {step}");
                        *before = radius;
                    }
                }
            }
        }
    }
}
