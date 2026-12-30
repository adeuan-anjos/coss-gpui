//! AgentBot: o rosto do agente. Um corpo de uma cor só e dois olhos, que dizem
//! em que pé ele está: olha em volta, escuta, vira três pontos quando pensa,
//! troca de forma quando trabalha, pula quando termina.
//! **Não existe no coss ui** (extensão, ver [`super`]). Os desenhos e os
//! movimentos são do coss-gpui; não há imagem nem vídeo.
//!
//! O movimento tem três camadas:
//!
//! - cada [`BotMood`] é uma função do tempo que diz a [`Pose`] desejada;
//! - uma [`Spring`] por medida leva o corpo até ela. Trocar de humor no meio de
//!   um gesto guarda a velocidade: nada recomeça nem salta;
//! - por cima, o que é curto demais para uma mola: piscar e dar uma volta.
//!
//! Os olhos moram numa esfera, não num plano: ao virar o rosto eles se aproximam
//! da beirada e afinam, e numa volta inteira somem atrás e voltam pelo outro
//! lado.

use std::cell::RefCell;
use std::f32::consts::{PI, TAU};
use std::hash::{DefaultHasher, Hash as _, Hasher as _};
use std::rc::Rc;

use crate::kit::{
    App, Bounds, ElementId, Hsla, InteractiveElement as _, IntoElement, ParentElement as _,
    PathBuilder, Pixels, RenderOnce, Rgba, Role, SharedString, StatefulInteractiveElement as _,
    Styled as _, Window, canvas, div, point, prelude::FluentBuilder as _, px,
};
use crate::theme::{ActiveTheme, over};

use super::motion::{Spring, SpringStep, spring_time};
use super::voice::{Meter, VoiceLevel, VoiceState};
use super::{AgentStatus, loop_time};

/// Os pontos do contorno.
const POINTS: usize = 96;
/// O raio do corpo, na parte do lado que ele ocupa: sobra lugar para pular.
const BODY: f32 = 0.4;
/// O raio da esfera em que os olhos moram (o corpo tem 1).
const FACE: f32 = 0.78;
/// Uma volta inteira, em segundos.
const SPIN: f32 = 0.9;

/// O que o agente está fazendo ou sentindo.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BotMood {
    /// Olha em volta e pisca.
    #[default]
    Idle,
    Listening,
    /// Vira três pontos.
    Thinking,
    /// Troca de forma, com dois satélites em volta.
    Working,
    Speaking,
    /// Terminou: pula e sorri com os olhos.
    Happy,
    /// Espera uma resposta da pessoa.
    Asking,
    Surprised,
    /// Algo deu errado.
    Sad,
    Asleep,
}

impl BotMood {
    pub const ALL: [Self; 10] = [
        Self::Idle,
        Self::Listening,
        Self::Thinking,
        Self::Working,
        Self::Speaking,
        Self::Happy,
        Self::Asking,
        Self::Surprised,
        Self::Sad,
        Self::Asleep,
    ];

    /// O rosto acompanha o ponteiro neste humor.
    fn looks_around(self) -> bool {
        !matches!(self, Self::Thinking | Self::Working | Self::Asleep)
    }
}

impl From<AgentStatus> for BotMood {
    fn from(status: AgentStatus) -> Self {
        match status {
            AgentStatus::Pending => Self::Idle,
            AgentStatus::Running => Self::Working,
            AgentStatus::Complete => Self::Happy,
            AgentStatus::Error => Self::Sad,
        }
    }
}

impl From<VoiceState> for BotMood {
    fn from(state: VoiceState) -> Self {
        match state {
            VoiceState::Connecting | VoiceState::Thinking => Self::Thinking,
            VoiceState::Listening => Self::Listening,
            VoiceState::Speaking => Self::Speaking,
            VoiceState::Muted => Self::Idle,
            VoiceState::Ended => Self::Asleep,
        }
    }
}

/// O contorno do corpo.
#[derive(Clone, Copy, Debug, Default)]
pub enum BotShape {
    #[default]
    Round,
    Square,
    Pebble,
    Flower,
    Gem,
    Star,
    Drop,
    Cloud,
    Cat,
    /// `f(ângulo)` devolve o raio (perto de 1). O ângulo vai de 0 (a direita) a
    /// uma volta, no sentido do relógio.
    Custom(fn(f32) -> f32),
}

impl BotShape {
    /// As formas prontas.
    pub const ALL: [Self; 9] = [
        Self::Round,
        Self::Square,
        Self::Pebble,
        Self::Flower,
        Self::Gem,
        Self::Star,
        Self::Drop,
        Self::Cloud,
        Self::Cat,
    ];

    fn radius(self, angle: f32) -> f32 {
        let (sin, cos) = angle.sin_cos();
        // Um morro em volta de um ângulo.
        let bump = |center: f32, width: f32| {
            let away = (angle - center + PI).rem_euclid(TAU) - PI;
            (-(away / width).powi(2)).exp()
        };
        match self {
            Self::Round => 1.,
            Self::Square => 0.9 / (cos.powi(4) + sin.powi(4)).powf(0.25),
            Self::Pebble => {
                0.98 + 0.06 * (2. * angle + 0.6).cos() + 0.04 * (3. * angle - 0.9).cos()
            }
            Self::Flower => 0.94 + 0.1 * (6. * angle + PI).cos(),
            Self::Gem => {
                // Um hexágono com os cantos redondos.
                let sides: f32 = (0..6)
                    .map(|ix| (angle - ix as f32 * PI / 3.).cos().max(0.).powi(16))
                    .sum();
                0.92 / sides.powf(1. / 16.)
            }
            Self::Star => 0.9 + 0.13 * (5. * angle + PI * 1.5).sin(),
            Self::Drop => 0.92 + 0.26 * bump(PI * 1.5, 0.42),
            Self::Cloud => {
                // A borda de cinco círculos juntos.
                const PUFFS: [(f32, f32, f32); 5] = [
                    (0., 0.24, 0.5),
                    (-0.46, 0.24, 0.5),
                    (0.48, 0.25, 0.49),
                    (-0.12, -0.2, 0.66),
                    (0.3, -0.06, 0.56),
                ];
                PUFFS
                    .iter()
                    .map(|(x, y, r)| {
                        let along = x * cos + y * sin;
                        let inside = r * r - (x * x + y * y - along * along);
                        along + inside.max(0.).sqrt()
                    })
                    .fold(0., f32::max)
            }
            Self::Cat => 0.92 + 0.32 * (bump(PI * 1.27, 0.16) + bump(PI * 1.73, 0.16)),
            Self::Custom(radius) => radius(angle),
        }
    }

    fn outline(self) -> [f32; POINTS] {
        std::array::from_fn(|ix| {
            let radius = self.radius(ix as f32 / POINTS as f32 * TAU);
            // Uma conta própria que falha num ângulo não pode chegar às molas.
            if radius.is_finite() {
                radius.clamp(0.2, 1.4)
            } else {
                1.
            }
        })
    }
}

/// As medidas de um instante. Comprimentos em raios do corpo, y para baixo.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Pose {
    x: f32,
    y: f32,
    /// Largo e alto: esticar numa direção achata na outra.
    wide: f32,
    tall: f32,
    /// A cabeça de lado.
    roll: f32,
    /// Para onde o rosto está virado.
    yaw: f32,
    pitch: f32,
    eye_wide: f32,
    eye_tall: f32,
    /// As pontas do olho para baixo (sorriso) ou para cima.
    eye_bend: f32,
    /// Os dois olhos inclinados, um ao contrário do outro. Negativo: caídos para
    /// fora, tristes.
    eye_slant: f32,
    /// Metade da distância entre os olhos, em radianos.
    eye_gap: f32,
    /// 0 é o corpo inteiro; 1, os três pontos.
    dots: f32,
    /// Os satélites do trabalho.
    orbit: f32,
}

const CHANNELS: usize = 14;

impl Pose {
    const REST: Self = Self {
        x: 0.,
        y: 0.,
        wide: 1.,
        tall: 1.,
        roll: 0.,
        yaw: 0.,
        pitch: -0.1,
        eye_wide: 0.095,
        eye_tall: 0.21,
        eye_bend: 0.,
        eye_slant: 0.,
        eye_gap: 0.34,
        dots: 0.,
        orbit: 0.,
    };

    fn channels(self) -> [f32; CHANNELS] {
        [
            self.x,
            self.y,
            self.wide,
            self.tall,
            self.roll,
            self.yaw,
            self.pitch,
            self.eye_wide,
            self.eye_tall,
            self.eye_bend,
            self.eye_slant,
            self.eye_gap,
            self.dots,
            self.orbit,
        ]
    }

    fn from_channels(c: [f32; CHANNELS]) -> Self {
        Self {
            x: c[0],
            y: c[1],
            wide: c[2],
            tall: c[3],
            roll: c[4],
            yaw: c[5],
            pitch: c[6],
            eye_wide: c[7].max(0.01),
            eye_tall: c[8].max(0.01),
            eye_bend: c[9],
            eye_slant: c[10],
            eye_gap: c[11],
            dots: c[12].clamp(0., 1.),
            orbit: c[13].clamp(0., 1.),
        }
    }

    /// A pose que o humor pede: `t` é o relógio, `since` o tempo desde que o
    /// humor começou (em segundos), `level` o volume e `gaze` para onde olhar
    /// (de -1 a 1).
    fn wanted(mood: BotMood, t: f64, since: f32, level: f32, gaze: (f32, f32)) -> Self {
        // A fase em `f64`: num `f32`, o relógio de um app aberto há um dia anda aos
        // degraus de 16 ms.
        let turn = |period: f32| ((t / f64::from(period)).fract() * f64::from(TAU)) as f32;
        let wave = |period: f32| turn(period).sin();
        let breath = wave(3.8);
        let rest = Self {
            yaw: gaze.0 * 0.5,
            pitch: Self::REST.pitch + gaze.1 * 0.42,
            // O corpo também se inclina um pouco para onde olha.
            x: gaze.0 * 0.05,
            y: gaze.1 * 0.03 - 0.012 * breath,
            wide: 1. - 0.008 * breath,
            tall: 1. + 0.016 * breath,
            ..Self::REST
        };
        match mood {
            BotMood::Idle => rest,
            BotMood::Listening => Self {
                roll: 0.13 + 0.02 * breath,
                eye_wide: 0.105,
                eye_tall: 0.24,
                wide: rest.wide + 0.06 * level,
                tall: rest.tall + 0.06 * level,
                ..rest
            },
            BotMood::Thinking => Self {
                dots: 1.,
                ..Self::REST
            },
            BotMood::Working => {
                let turn = turn(WORK_TURN);
                Self {
                    orbit: 1.,
                    wide: 0.7,
                    tall: 0.7,
                    yaw: turn.cos() * 0.45,
                    pitch: turn.sin() * 0.32,
                    eye_wide: 0.11,
                    eye_tall: 0.2,
                    ..Self::REST
                }
            }
            BotMood::Speaking => Self {
                y: rest.y - 0.09 * level,
                wide: rest.wide - 0.05 * level,
                tall: rest.tall + 0.13 * level,
                roll: 0.05 * wave(2.9),
                eye_tall: 0.2 + 0.03 * level,
                ..rest
            },
            BotMood::Happy => {
                // Três pulos, cada um mais baixo, e depois um balanço.
                let hop = (since / 0.42).min(3.);
                let height = (hop * PI).sin().abs() * (1. - hop / 3.) * 0.2;
                Self {
                    y: rest.y - height,
                    wide: 1. - height * 0.3,
                    tall: 1. + height * 0.5,
                    roll: 0.07 * wave(2.2),
                    eye_wide: 0.16,
                    eye_tall: 0.055,
                    eye_bend: 0.13,
                    eye_gap: 0.38,
                    ..rest
                }
            }
            BotMood::Asking => Self {
                roll: 0.16 * wave(3.4),
                eye_wide: 0.13,
                eye_tall: 0.17,
                y: rest.y - 0.05 * wave(1.7).max(0.),
                ..rest
            },
            BotMood::Surprised => Self {
                eye_wide: 0.15,
                eye_tall: 0.19,
                eye_gap: 0.42,
                wide: 0.97,
                tall: 1.07,
                y: rest.y - 0.05,
                ..rest
            },
            BotMood::Sad => Self {
                y: rest.y + 0.06,
                wide: 1.03,
                tall: 0.94,
                pitch: rest.pitch + 0.3,
                eye_wide: 0.09,
                eye_tall: 0.15,
                eye_slant: -0.5,
                ..rest
            },
            BotMood::Asleep => {
                // A respiração vai sumindo: depois disso nada mais se mexe, e quem
                // dorme não pede quadros.
                let slow = wave(5.2) * (1. - smooth((since - 5.) / 3.));
                Self {
                    y: 0.08 - 0.02 * slow,
                    wide: 1.03 - 0.012 * slow,
                    tall: 0.94 + 0.03 * slow,
                    roll: 0.06,
                    pitch: 0.18,
                    eye_wide: 0.14,
                    eye_tall: 0.026,
                    eye_bend: -0.04,
                    ..Self::REST
                }
            }
        }
    }
}

/// Uma volta dos satélites, e quanto cada forma fica no corpo.
const WORK_TURN: f32 = 2.;
const WORK_SHAPE: f32 = 1.2;

/// Um número de 0 a 1 que parece sorteado e é sempre o mesmo para `n`.
fn noise(n: u64) -> f32 {
    let mut n = n.wrapping_add(0x9e37_79b9_7f4a_7c15);
    n = (n ^ (n >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    n = (n ^ (n >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    ((n ^ (n >> 31)) >> 40) as f32 / (1u64 << 24) as f32
}

fn smooth(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    t * t * (3. - 2. * t)
}

/// Quanto a pálpebra fecha (0 a 1): uma piscada a cada poucos segundos, às vezes
/// duas seguidas.
fn blink(t: f64, seed: u64) -> f32 {
    const EVERY: f64 = 3.6;
    let slot = (t / EVERY).floor();
    let pick = seed.wrapping_add(slot as u64);
    let at = (t - slot * EVERY) as f32 - 0.2 - noise(pick) * 2.4;
    let once = |at: f32| {
        if at < 0.08 {
            smooth(at / 0.08)
        } else {
            1. - smooth((at - 0.08) / 0.15)
        }
    };
    let twice = if noise(pick ^ 0xb1) < 0.25 {
        once(at - 0.3)
    } else {
        0.
    };
    once(at).max(twice)
}

/// Para onde ele olha sozinho: um lugar por vez, quase sempre em frente.
fn glance(t: f64, seed: u64) -> (f32, f32) {
    let slot = (t / 2.3).floor() as u64;
    let pick = seed.wrapping_add(slot.wrapping_mul(31));
    if noise(pick) < 0.45 {
        return (0., 0.);
    }
    (
        noise(pick ^ 0x51) * 1.7 - 0.85,
        noise(pick ^ 0xa7) * 1.3 - 0.7,
    )
}

/// O volume de uma fala sem som medido: sílabas e pausas.
fn murmur(t: f64) -> f32 {
    let syllable = 0.5 + 0.5 * (t * 17.).sin();
    let phrase = 0.5 + 0.5 * (t * 3.1 + (t * 1.3).sin()).sin();
    (syllable * phrase.sqrt()) as f32
}

/// O contorno de um olho em volta da origem.
fn eye(wide: f32, tall: f32, bend: f32) -> Vec<(f32, f32)> {
    const STEPS: usize = 14;
    let round = wide.min(tall);
    let edge = |ix: usize| {
        // Mais pontos perto das pontas, onde a curva fecha.
        let x = -wide * (ix as f32 / STEPS as f32 * PI).cos();
        let into = (x.abs() - (wide - round)).max(0.);
        let y = tall - round + (round * round - into * into).max(0.).sqrt();
        (x, y, bend * (x / wide).powi(2))
    };
    let top = (0..=STEPS).map(|ix| {
        let (x, y, bend) = edge(ix);
        (x, bend - y)
    });
    let bottom = (0..=STEPS).rev().map(|ix| {
        let (x, y, bend) = edge(ix);
        (x, bend + y)
    });
    top.chain(bottom).collect()
}

/// O rosto guardado entre os quadros.
struct Bot {
    mood: BotMood,
    changed: f64,
    springs: [Spring; CHANNELS],
    last: f64,
    meter: Meter,
    /// Quanto as piscadas valem: um olho que já é um traço não pisca.
    blinks: Spring,
    /// O contorno pedido, e uma mola por ponto: outra forma no meio do caminho
    /// guarda a velocidade.
    to: [f32; POINTS],
    outline: [Spring; POINTS],
    shape: BotShape,
    /// O contorno da forma pedida pelo app.
    own: [f32; POINTS],
    /// Qual forma do trabalho está no corpo.
    work: Option<usize>,
    poke: usize,
    /// Quando a volta de agora começou, e quantas ainda faltam depois dela.
    spun: Option<f64>,
    spins: usize,
}

impl Bot {
    fn new(mood: BotMood, shape: BotShape, poke: usize, t: f64) -> Self {
        let outline = shape.outline();
        let pose = Pose::wanted(mood, t, 10., 0., (0., 0.));
        Self {
            mood,
            // Quem nasce num humor já está nele: uma conversa de ontem não pula.
            changed: t - 10.,
            springs: pose.channels().map(Spring::new),
            last: t,
            meter: Meter::default(),
            blinks: Spring::new(blinks(mood)),
            to: outline,
            outline: outline.map(Spring::new),
            shape,
            own: outline,
            work: None,
            poke,
            spun: None,
            spins: 0,
        }
    }

    fn outline(&self) -> [f32; POINTS] {
        std::array::from_fn(|ix| (self.outline[ix].at as f32).max(0.05))
    }

    /// Nada mais vai mudar sozinho: dormindo há um tempo, e sem volta a dar.
    fn resting(&self, t: f64) -> bool {
        self.mood == BotMood::Asleep
            && t - self.changed > 8.5
            && self.spun.is_none()
            && self.spins == 0
            && self
                .outline
                .iter()
                .zip(self.to)
                .all(|(spring, to)| spring.is_at(to))
            && Pose::wanted(self.mood, t, 10., 0., (0., 0.))
                .channels()
                .iter()
                .zip(&self.springs)
                .all(|(target, spring)| spring.is_at(*target))
    }

    /// Anda até `t` e devolve o que desenhar.
    fn advance(&mut self, bot: &Look, gaze: Option<(f32, f32)>, t: f64, seed: u64) -> Drawing {
        let dt = spring_time(&mut self.last, t);
        if self.mood != bot.mood {
            self.mood = bot.mood;
            self.changed = t;
        }
        let since = (t - self.changed) as f32;

        let work = (bot.mood == BotMood::Working)
            .then(|| (since / WORK_SHAPE) as usize % WORK_SHAPES.len());
        // Uma forma própria pode depender de um valor que mudou: só o contorno diz.
        let custom = matches!(bot.shape, BotShape::Custom(_));
        if custom || std::mem::discriminant(&self.shape) != std::mem::discriminant(&bot.shape) {
            self.shape = bot.shape;
            self.own = bot.shape.outline();
        }
        self.to = match work {
            Some(ix) if self.work != work => WORK_SHAPES[ix].outline(),
            Some(_) => self.to,
            None => self.own,
        };
        self.work = work;
        let step = SpringStep::new(15., 0.6, dt);
        for (spring, to) in self.outline.iter_mut().zip(self.to) {
            spring.step(to, &step);
        }

        if self.poke != bot.poke {
            self.poke = bot.poke;
            // No meio de uma volta, a outra espera a vez dela.
            self.spins = (self.spins + 1).min(3);
        }
        if self.spun.is_none() && self.spins > 0 {
            self.spins -= 1;
            self.spun = Some(t);
        }

        let level = match &bot.level {
            Some(level) => level.get(),
            None if bot.mood == BotMood::Speaking => murmur(t),
            None => 0.,
        };
        let level = self.meter.step(level, dt);
        let gaze = gaze.unwrap_or_else(|| glance(t, seed));
        let wanted = Pose::wanted(bot.mood, t, since, level, gaze).channels();
        let mut values = [0.; CHANNELS];
        // O corpo é mais mole que o rosto; os pontos e os satélites não passam do
        // ponto.
        let steps = [(17., 0.52), (16., 0.8), (13., 0.95)]
            .map(|(omega, zeta)| SpringStep::new(omega, zeta, dt));
        for (ix, (spring, target)) in self.springs.iter_mut().zip(wanted).enumerate() {
            let step = match ix {
                0..=4 => &steps[0],
                5..=11 => &steps[1],
                _ => &steps[2],
            };
            values[ix] = spring.step(target, step);
        }
        let mut pose = Pose::from_channels(values);
        if let Some(from) = self.spun {
            let turn = (t - from) as f32 / SPIN;
            if turn >= 1. {
                self.spun = None;
            } else {
                pose.yaw += smooth(turn) * TAU;
                pose.y -= (turn * PI).sin().powi(2) * 0.2;
            }
        }
        let lid = blink(t, seed) * self.blinks.step(blinks(bot.mood), &steps[2]).clamp(0., 1.);
        Drawing {
            pose,
            lid,
            outline: self.outline(),
            time: t,
        }
    }
}

fn blinks(mood: BotMood) -> f32 {
    match mood {
        BotMood::Asleep | BotMood::Happy => 0.,
        _ => 1.,
    }
}

/// O quanto duas cores se distinguem (WCAG, de 1 a 21).
fn contrast(a: Hsla, b: Hsla) -> f32 {
    let light = |color: Hsla| {
        let color = Rgba::from(color);
        let linear = |c: f32| {
            if c <= 0.04045 {
                c / 12.92
            } else {
                ((c + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * linear(color.r) + 0.7152 * linear(color.g) + 0.0722 * linear(color.b)
    };
    let (a, b) = (light(a), light(b));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

const WORK_SHAPES: [BotShape; 4] = [
    BotShape::Flower,
    BotShape::Gem,
    BotShape::Star,
    BotShape::Square,
];

/// O que se pede ao rosto neste quadro.
struct Look {
    mood: BotMood,
    shape: BotShape,
    level: Option<VoiceLevel>,
    poke: usize,
}

struct Drawing {
    pose: Pose,
    lid: f32,
    outline: [f32; POINTS],
    time: f64,
}

type Ring = Vec<(f32, f32)>;

impl Drawing {
    /// O corpo e as bolinhas (na cor do corpo), e os olhos (na cor deles), em
    /// raios do corpo a partir do centro.
    fn rings(&self) -> (Vec<Ring>, Vec<Ring>) {
        let pose = self.pose;
        // Nos três pontos, o corpo é o do meio.
        const DOT: f32 = 0.21;
        let size = 1. + (DOT - 1.) * pose.dots;
        let beat = |ix: f64| ((self.time / 1.05 - ix * 0.16) * std::f64::consts::TAU).sin() as f32;
        let bounce = |ix: f64| -0.17 * beat(ix).max(0.) * pose.dots;
        let circle = |x: f32, y: f32, radius: f32| -> Ring {
            (0..28)
                .map(|ix| {
                    let (sin, cos) = (ix as f32 / 28. * TAU).sin_cos();
                    (x + cos * radius, y + sin * radius)
                })
                .collect()
        };

        let (sin, cos) = pose.roll.sin_cos();
        let middle = (pose.x, pose.y + bounce(1.));
        let place = |x: f32, y: f32| {
            let (x, y) = (x * pose.wide * size, y * pose.tall * size);
            (middle.0 + x * cos - y * sin, middle.1 + x * sin + y * cos)
        };
        let mut bodies = vec![
            (0..POINTS)
                .map(|ix| {
                    let (sin, cos) = (ix as f32 / POINTS as f32 * TAU).sin_cos();
                    // Um ponto da espera é redondo, seja qual for a forma.
                    let radius = self.outline[ix] + (1. - self.outline[ix]) * pose.dots;
                    place(cos * radius, sin * radius)
                })
                .collect(),
        ];
        if pose.dots > 0.02 {
            for (side, ix) in [(-1., 0.), (1., 2.)] {
                bodies.push(circle(side * 0.62 * pose.dots, bounce(ix), DOT * pose.dots));
            }
        }
        if pose.orbit > 0.02 {
            // Dois satélites, cada um com um rastro que diminui.
            for satellite in 0..2 {
                for trail in 0..4 {
                    let turn = (self.time / f64::from(WORK_TURN)).fract() as f32
                        + satellite as f32 / 2.
                        - trail as f32 * 0.045;
                    let (sin, cos) = (turn * TAU).sin_cos();
                    let radius = 0.1 * (1. - trail as f32 * 0.22) * pose.orbit;
                    // Saem de dentro do corpo.
                    let far = 0.5 + 0.53 * pose.orbit;
                    bodies.push(circle(cos * far, sin * far, radius));
                }
            }
        }

        let shown = (1. - pose.dots * 1.6).max(0.);
        let mut eyes = Vec::new();
        for side in [-1., 1.] {
            let yaw = pose.yaw + side * pose.eye_gap;
            let facing = yaw.cos();
            if facing <= 0.05 || shown <= 0.02 {
                continue;
            }
            let (x, y) = (yaw.sin() * FACE, pose.pitch.sin() * FACE);
            let tall = pose.eye_tall * (1. - self.lid * 0.88) * pose.pitch.cos() * shown;
            let wide = pose.eye_wide * facing * shown;
            let (sin, cos) = (pose.eye_slant * side).sin_cos();
            eyes.push(
                eye(wide, tall, pose.eye_bend * shown)
                    .into_iter()
                    .map(|(ex, ey)| place(x + ex * cos - ey * sin, y + ex * sin + ey * cos))
                    .collect(),
            );
        }
        (bodies, eyes)
    }
}

fn paint_ring(ring: &Ring, bounds: Bounds<Pixels>, color: Hsla, window: &mut Window) {
    let unit = bounds.size.width * BODY;
    let at = |(x, y): (f32, f32)| bounds.center() + point(unit * x, unit * y);
    let mut path = PathBuilder::fill();
    let Some((first, rest)) = ring.split_first() else {
        return;
    };
    path.move_to(at(*first));
    for next in rest {
        path.line_to(at(*next));
    }
    path.close();
    if let Ok(path) = path.build() {
        window.paint_path(path, color);
    }
}

/// O rosto animado de um agente.
#[derive(IntoElement)]
pub struct AgentBot {
    id: ElementId,
    look: Look,
    size: f32,
    color: Option<Hsla>,
    eye_color: Option<Hsla>,
    follow_pointer: bool,
    animated: bool,
    label: Option<SharedString>,
}

impl AgentBot {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            look: Look {
                mood: BotMood::default(),
                shape: BotShape::default(),
                level: None,
                poke: 0,
            },
            size: 64.,
            color: None,
            eye_color: None,
            follow_pointer: true,
            animated: true,
            label: None,
        }
    }

    /// Um [`BotMood`], ou o que vira um: [`AgentStatus`], [`VoiceState`].
    pub fn mood(mut self, mood: impl Into<BotMood>) -> Self {
        self.look.mood = mood.into();
        self
    }

    pub fn shape(mut self, shape: BotShape) -> Self {
        self.look.shape = shape;
        self
    }

    /// O lado, em px (padrão: 64). O corpo ocupa 80% dele: o resto é o espaço de
    /// pular e se esticar.
    pub fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    /// A cor do corpo (padrão: `--foreground`).
    pub fn color(mut self, color: Hsla) -> Self {
        self.color = Some(color);
        self
    }

    /// A cor dos olhos (padrão: a do tema que mais se destaca no corpo).
    pub fn eye_color(mut self, color: Hsla) -> Self {
        self.eye_color = Some(color);
        self
    }

    /// O volume da fala ou do microfone. Sem ele, quem fala mexe numa cadência de
    /// sílabas.
    pub fn level(mut self, level: &VoiceLevel) -> Self {
        self.look.level = Some(level.clone());
        self
    }

    /// Os olhos seguem o ponteiro (padrão). Sem isto, ele olha em volta sozinho.
    pub fn follow_pointer(mut self, follow: bool) -> Self {
        self.follow_pointer = follow;
        self
    }

    /// Cada vez que o número muda, ele dá uma volta.
    pub fn poke(mut self, count: usize) -> Self {
        self.look.poke = count;
        self
    }

    /// Parado na pose do humor (padrão: animado). Para listas longas: um rosto
    /// parado não pede quadros.
    pub fn animated(mut self, animated: bool) -> Self {
        self.animated = animated;
        self
    }

    /// O nome para o leitor de tela; sem ele, o desenho é decorativo.
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }
}

impl RenderOnce for AgentBot {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let color = self.color.unwrap_or(theme.foreground);
        let eyes = self.eye_color.unwrap_or_else(|| {
            // Claros sempre que se veem: numa cor viva, olhos escuros pesam.
            let (dark, light) = if theme.is_dark {
                (theme.background, theme.foreground)
            } else {
                (theme.foreground, theme.background)
            };
            // Um corpo translúcido tem a cor do que se vê por ele.
            if contrast(light, over(color, theme.background)) < 1.9 {
                dark
            } else {
                light
            }
        });
        let still = !self.animated || cx.reduce_motion();
        let t = loop_time(window, cx).as_secs_f64();
        let mut hasher = DefaultHasher::new();
        self.id.hash(&mut hasher);
        let seed = hasher.finish();
        let (look, follow) = (self.look, self.follow_pointer);
        let mood = look.mood;
        let bot = window
            .use_keyed_state((self.id.clone(), "bot"), cx, |_, _| {
                Rc::new(RefCell::new(Bot::new(mood, look.shape, look.poke, t)))
            })
            .read(cx)
            .clone();
        let key = self.id.clone();
        div()
            .id(self.id)
            .relative()
            .flex_none()
            .size(px(self.size))
            .children(crate::probe::here(
                || crate::probe::key(&key, "bot"),
                "agent-bot",
                crate::probe::square(),
                BotMood::ALL
                    .iter()
                    .position(|one| *one == mood)
                    .map(|ix| ix as f32),
            ))
            .child(
                canvas(
                    |_, _, _| {},
                    move |bounds: Bounds<Pixels>, _, window, _| {
                        if bounds.size.width <= px(0.) {
                            return;
                        }
                        let drawing = if still {
                            Bot::new(look.mood, look.shape, look.poke, 0.).still()
                        } else {
                            // Com o ponteiro fora da janela, ele volta a olhar sozinho.
                            let pointer = window.mouse_position();
                            let view = Bounds::new(point(px(0.), px(0.)), window.viewport_size());
                            let follow =
                                follow && look.mood.looks_around() && view.contains(&pointer);
                            let gaze = follow.then(|| {
                                let away = pointer - bounds.center();
                                let reach = f32::from(bounds.size.width) * 1.4;
                                let (x, y) = (f32::from(away.x) / reach, f32::from(away.y) / reach);
                                // Longe, o olhar já está no canto e não vai além.
                                let far = 1. + x.hypot(y);
                                (x / far, y / far)
                            });
                            let mut bot = bot.borrow_mut();
                            let drawing = bot.advance(&look, gaze, t, seed);
                            if !bot.resting(t) {
                                window.request_animation_frame();
                            }
                            drawing
                        };
                        let (bodies, holes) = drawing.rings();
                        for ring in &bodies {
                            paint_ring(ring, bounds, color, window);
                        }
                        for ring in &holes {
                            paint_ring(ring, bounds, eyes, window);
                        }
                    },
                )
                .size_full(),
            )
            .when_some(self.label, |this, label| {
                this.role(Role::Image).aria_label(label)
            })
    }
}

impl Bot {
    /// A pose de repouso, sem relógio.
    fn still(&self) -> Drawing {
        Drawing {
            pose: Pose::from_channels(self.springs.map(|spring| spring.at as f32)),
            lid: 0.,
            outline: self.outline(),
            time: 0.,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn look(mood: BotMood) -> Look {
        Look {
            mood,
            shape: BotShape::Round,
            level: None,
            poke: 0,
        }
    }

    /// Todo humor, trocando para todos os outros no meio do gesto: em nenhum
    /// quadro um ponto do corpo salta, e nada sai da caixa.
    #[test]
    fn no_mood_change_jumps() {
        const FPS: f64 = 240.;
        for from in BotMood::ALL {
            for to in BotMood::ALL {
                let mut bot = Bot::new(from, BotShape::Round, 0, 0.);
                let mut before: Option<Ring> = None;
                let mut before_eyes: Vec<Ring> = Vec::new();
                for frame in 0..(FPS * 3.) as u32 {
                    let t = f64::from(frame) / FPS;
                    let mood = if t < 0.77 { from } else { to };
                    let drawing = bot.advance(&look(mood), Some((0.6, -0.4)), t, 7);
                    let (mut bodies, eyes) = drawing.rings();
                    // Os olhos também não abrem nem fecham de uma vez.
                    if eyes.len() == before_eyes.len() {
                        for (now, old) in eyes.iter().flatten().zip(before_eyes.iter().flatten()) {
                            let step = (now.0 - old.0).hypot(now.1 - old.1);
                            assert!(step < 0.09, "{from:?} → {to:?}: olho salta {step} em {t}");
                        }
                    }
                    before_eyes = eyes;
                    let body = bodies.swap_remove(0);
                    for (ix, (x, y)) in body.iter().enumerate() {
                        assert!(
                            x.abs().max(y.abs()) * BODY < 0.56,
                            "{from:?} → {to:?} sai da caixa: {x} {y}"
                        );
                        if let Some(before) = &before {
                            let step = (x - before[ix].0).hypot(y - before[ix].1);
                            assert!(step < 0.06, "{from:?} → {to:?} salta {step} em {t}");
                        }
                    }
                    before = Some(body);
                }
            }
        }
    }

    #[test]
    fn the_path_does_not_depend_on_the_frame_rate() {
        let walk = |fps: f64| {
            let mut bot = Bot::new(BotMood::Idle, BotShape::Round, 0, 0.);
            let mut pose = Pose::REST;
            for frame in 1..=(fps * 0.3) as u32 {
                let t = f64::from(frame) / fps;
                pose = bot
                    .advance(&look(BotMood::Surprised), Some((0., 0.)), t, 7)
                    .pose;
            }
            pose
        };
        let (slow, fast) = (walk(60.), walk(1000.));
        for (a, b) in slow.channels().iter().zip(fast.channels()) {
            assert!((a - b).abs() < 0.02, "{a} {b}");
        }
    }

    #[test]
    fn a_spin_ends_where_it_began() {
        let mut bot = Bot::new(BotMood::Surprised, BotShape::Round, 0, 0.);
        let mut poked = look(BotMood::Surprised);
        poked.poke = 1;
        let mut hidden = false;
        let mut yaw = Vec::new();
        for frame in 0..480 {
            let t = f64::from(frame) / 240.;
            let drawing = bot.advance(&poked, Some((0., 0.)), t, 7);
            hidden |= drawing.rings().1.is_empty();
            yaw.push(drawing.pose.yaw);
        }
        assert!(hidden, "de costas, os olhos somem");
        assert!(yaw.last().unwrap().abs() < 0.01);
        assert!(bot.spun.is_none());
    }

    #[test]
    fn two_pokes_are_two_spins() {
        let mut bot = Bot::new(BotMood::Surprised, BotShape::Round, 0, 0.);
        let mut poked = look(BotMood::Surprised);
        let mut turns = 0;
        let mut was = false;
        for frame in 0..960 {
            // Dormindo há muito tempo, ela também não fica para depois.
            assert!(!(bot.spins > 0 && bot.resting(1e6)));
            poked.poke = (frame > 10) as usize + (frame > 60) as usize;
            bot.advance(&poked, Some((0., 0.)), f64::from(frame) / 240., 7);
            turns += usize::from(bot.spun.is_some() && !was);
            was = bot.spun.is_some();
        }
        // A segunda começa no quadro seguinte ao fim da primeira.
        assert_eq!((turns, bot.spins), (2, 0));
    }

    #[test]
    fn a_new_shape_in_the_middle_keeps_the_speed() {
        let mut bot = Bot::new(BotMood::Surprised, BotShape::Round, 0, 0.);
        let mut wants = look(BotMood::Surprised);
        let mut last = bot.outline()[0];
        let mut speed = 0.;
        for frame in 1..240 {
            wants.shape = if frame < 20 {
                BotShape::Star
            } else {
                BotShape::Square
            };
            bot.advance(&wants, Some((0., 0.)), f64::from(frame) / 240., 7);
            let at = bot.outline()[0];
            assert!(
                (at - last - speed).abs() < 0.0012,
                "tranco no quadro {frame}"
            );
            (speed, last) = (at - last, at);
        }
    }

    #[test]
    fn after_days_it_still_moves_every_frame() {
        let day = 86_400. * 5.;
        let at = |frame: f64| Pose::wanted(BotMood::Working, day + frame / 240., 9., 0., (0., 0.));
        for frame in 0..50 {
            assert_ne!(at(f64::from(frame)).yaw, at(f64::from(frame) + 1.).yaw);
        }
    }

    #[test]
    fn asleep_it_stops_asking_for_frames() {
        let mut bot = Bot::new(BotMood::Idle, BotShape::Round, 0, 0.);
        let mut t = 0.;
        while t < 12. {
            t += 1. / 240.;
            bot.advance(&look(BotMood::Asleep), None, t, 7);
        }
        assert!(bot.resting(t));
        // E acorda sem salto, mesmo horas depois.
        let before = bot.outline()[3];
        let asleep = bot.springs[8].at;
        bot.advance(&look(BotMood::Surprised), Some((0., 0.)), t + 7200., 7);
        assert!((bot.springs[8].at - asleep).abs() < 0.1 && !bot.resting(t + 7200.));
        assert!((bot.outline()[3] - before).abs() < 0.01);
    }

    #[test]
    fn eyes_can_be_seen_on_any_body() {
        let theme = crate::theme::Theme::light();
        let yellow = Hsla {
            h: 1. / 6.,
            s: 1.,
            l: 0.5,
            a: 1.,
        };
        assert!(contrast(theme.background, yellow) < 1.9);
        assert!(contrast(theme.foreground, yellow) > 10.);
    }

    #[test]
    fn blinks_are_short_and_close_all_the_way() {
        let closed: Vec<f32> = (0..240 * 40).map(|f| blink(f as f64 / 240., 3)).collect();
        assert!(closed.iter().any(|lid| *lid > 0.95));
        let shut = closed.iter().filter(|lid| **lid > 0.).count() as f32;
        assert!(shut / (closed.len() as f32) < 0.15);
        let jump = closed.windows(2).map(|w| (w[1] - w[0]).abs());
        assert!(jump.fold(0., f32::max) < 0.09);
    }

    #[test]
    fn shapes_are_closed_and_fit() {
        for shape in BotShape::ALL {
            let outline = shape.outline();
            for ix in 0..POINTS {
                let step = (outline[ix] - outline[(ix + 1) % POINTS]).abs();
                assert!(step < 0.13, "{shape:?} em {ix}: {step}");
                assert!((0.6..1.25).contains(&outline[ix]), "{shape:?} em {ix}");
            }
        }
    }
}
