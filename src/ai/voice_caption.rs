//! VoiceCaption: o que o agente diz agora, em cima do compositor, durante uma
//! chamada. Uma frase por vez, que se acende no passo da fala, sobre ondas que
//! se mexem com a voz.
//! **Não existe no coss ui** (extensão, ver [`super`]).
//!
//! A frase aparece inteira, com o que ainda não foi dito apagado: as letras não
//! andam enquanto ele fala, e a pessoa pode ler na frente. Quando ela acaba, sobe
//! e dá lugar à seguinte.
//!
//! O espaço se abre quando a chamada começa e se fecha quando ela acaba. No meio
//! ele tem sempre a mesma altura, também no silêncio: a conversa em cima não sobe
//! e desce a cada fala.

use std::cell::{Cell, RefCell};
use std::f64::consts::{PI, TAU};
use std::ops::Range;
use std::rc::Rc;
use std::time::{Duration, Instant};

use crate::kit::{
    App, Bounds, ElementId, Hsla, InteractiveElement as _, IntoElement, ParentElement as _,
    PathBuilder, Pixels, RenderOnce, Role, SharedString, StatefulInteractiveElement as _,
    Styled as _, Window, canvas, div, linear_color_stop, linear_gradient, point,
    prelude::FluentBuilder as _, px,
};
use crate::style::{Transition, ease};
use crate::theme::{ActiveTheme, radius, with_alpha};

use super::mix;
use super::motion::{Glide, Spring, SpringStep, frame_now, spring_time};
use super::tinted_text::TintedText;
use super::voice::{Meter, VoiceLevel, VoiceState};

/// O espaço se abrindo e se fechando.
const OPEN: Duration = Duration::from_millis(420);
/// Uma frase entra; a de antes sai mais depressa, para não se embolarem.
const ENTER: Duration = Duration::from_millis(380);
const LEAVE: Duration = Duration::from_millis(240);
/// Quanto a frase sobe ao entrar e ao sair.
const RISE: f32 = 12.;
/// Uma frase mais comprida que isto, em letras (as chinesas e japonesas valem duas), é dita em partes: cada uma cabe
/// numa linha da coluna de 460 px.
const LONG: usize = 58;
/// Quantas letras se acendem ao mesmo tempo.
const EDGE: f32 = 7.;
/// Os pontos de cada onda.
const POINTS: usize = 56;
/// A altura das ondas, na parte da altura da peça.
const WAVES: f32 = 0.62;
/// Onde as ondas começam, a partir da borda: depois da dobra do canto do
/// [`crate::Composer`]. Em cima da curva, a ponta parecia cortada.
const INSET: f32 = radius::XL + 4.;
/// Cada onda: opacidade, altura, quantas voltas cabem na largura e a velocidade.
const LAYERS: [(f32, f32, f64, f64); 3] = [
    (0.16, 1., 1.3, 1.),
    (0.22, 0.74, 2.1, -1.35),
    (0.3, 0.46, 2.9, 1.8),
];

/// As frases de `text`: cortadas na pontuação e, as compridas, na vírgula ou no
/// espaço mais perto do meio. Uma frase já fechada não muda quando chega mais
/// texto. `more`: ainda vem mais, então a última, aberta, fica de fora. `long`: a
/// partir de quantas letras uma frase é cortada. `done`: as já fechadas, de onde a
/// conta continua.
fn phrases(text: &str, more: bool, long: usize, done: Vec<Range<usize>>) -> Vec<Range<usize>> {
    let mut start = done.last().map_or(0, |range| range.end);
    let base = start;
    let mut out = done;
    let mut push = |range: Range<usize>| {
        let piece = &text[range.clone()];
        let from = range.start + (piece.len() - piece.trim_start().len());
        let to = from + piece.trim().len();
        if from < to {
            split_long(text, from..to, long, &mut out);
        }
    };
    let mut chars = text[base..]
        .char_indices()
        .map(|(ix, c)| (base + ix, c))
        .peekable();
    while let Some((ix, c)) = chars.next() {
        let next = chars.peek().map(|(_, c)| *c);
        let end = ix + c.len_utf8();
        let closes = match c {
            '\n' => true,
            // Uma aspa que a fecha pode vir no próximo pacote.
            '。' | '！' | '？' => next.is_some() || !more,
            // "3.5" e "main.rs" não acabam no ponto; e o fim do texto que ainda chega
            // pode ser o começo de "...".
            '.' => match next {
                None => !more,
                Some(next) if is_closing(next) => true,
                Some(next) if next.is_whitespace() => {
                    // "Dr. Silva", "1. Abra", "etc. e": o ponto não acaba a frase. Quem
                    // decide é a palavra seguinte; sem ela ainda, espera.
                    match text[end..].chars().find(|c| !c.is_whitespace()) {
                        None => !more,
                        Some(next) => !is_abbreviation(&text[start..ix], next.is_lowercase()),
                    }
                }
                Some(_) => false,
            },
            '!' | '?' | '…' | ':' | ';' => {
                next.map_or(!more, |next| next.is_whitespace() || is_closing(next))
            }
            c if is_closing(c) => text[..ix]
                .trim_end_matches(is_closing)
                .chars()
                .next_back()
                .is_some_and(|before| match before {
                    '。' | '！' | '？' => next.is_some() || !more,
                    '.' | '!' | '?' | '…' => next.map_or(!more, char::is_whitespace),
                    _ => false,
                }),
            _ => false,
        };
        // O fecho de aspas fica com a frase dele.
        if closes && !next.is_some_and(is_closing) {
            push(start..end);
            start = end;
        }
    }
    if !more {
        push(start..text.len());
    }
    out
}

fn is_closing(c: char) -> bool {
    matches!(c, '"' | '\'' | ')' | ']' | '”' | '’' | '»')
}

/// O que vem antes de um ponto que não acaba frase: um título, uma inicial, o número
/// de uma lista. `goes_on`: a palavra seguinte é minúscula. Sozinha ela não diz nada
/// ("Pronto. systemd reiniciou"), mas decide um "etc.".
fn is_abbreviation(phrase: &str, goes_on: bool) -> bool {
    const SOFT: [&str; 6] = ["etc", "ex", "aprox", "approx", "cf", "al"];
    const SHORT: [&str; 21] = [
        "dr", "dra", "sr", "sra", "srta", "mr", "mrs", "ms", "prof", "profa", "st", "vs", "nº",
        "fig", "pg", "pág", "av", "art", "inc", "e.g", "i.e",
    ];
    let phrase = phrase.trim_start();
    let word = phrase.rsplit(char::is_whitespace).next().unwrap_or("");
    let word = word.trim_start_matches(['(', '[', '"', '“', '‘']);
    let one = word.chars().count() == 1;
    // Uma letra só ("J. Silva") ou o número que abre a linha ("1. Abra"); um número no
    // fim de uma frase a acaba.
    one && word.chars().all(char::is_uppercase)
        || !word.is_empty() && word == phrase && word.chars().all(|c| c.is_ascii_digit())
        || SHORT.contains(&word.to_lowercase().as_str())
        || goes_on && SOFT.contains(&word.to_lowercase().as_str())
}

/// Quanto um texto ocupa, em letras latinas.
fn length(text: &str) -> usize {
    text.chars()
        .map(|c| {
            if super::streaming_text::is_wide(c) || c as u32 >= 0x1f000 {
                2
            } else {
                1
            }
        })
        .sum()
}

/// Corta uma frase comprida em partes parecidas.
fn split_long(text: &str, range: Range<usize>, long: usize, out: &mut Vec<Range<usize>>) {
    let piece = &text[range.clone()];
    let count = piece.chars().count();
    if length(piece) <= long || count < 2 {
        out.push(range);
        return;
    }
    let middle = count as f32 / 2.;
    let best = piece
        .char_indices()
        .enumerate()
        .filter(|(_, (ix, c))| c.is_whitespace() && *ix > 0)
        .min_by_key(|(nth, (ix, _))| {
            let away = (*nth as f32 - middle).abs();
            // Uma vírgula vale andar um pouco mais.
            let comma = piece[..*ix].ends_with([',', '—', '–']);
            (away - if comma { 18. } else { 0. }) as i32
        })
        .map(|(_, (ix, c))| (range.start + ix, range.start + ix + c.len_utf8()));
    // Sem espaço nenhum (chinês, japonês, um endereço), no meio mesmo.
    let (left, right) = best.unwrap_or_else(|| {
        let ix = piece
            .char_indices()
            .nth(count / 2)
            .map_or(piece.len(), |(ix, _)| ix);
        (range.start + ix, range.start + ix)
    });
    let trim = |range: Range<usize>| {
        let piece = &text[range.clone()];
        let from = range.start + piece.len() - piece.trim_start().len();
        from..from + piece.trim().len()
    };
    split_long(text, trim(range.start..left), long, out);
    split_long(text, trim(right..range.end), long, out);
}

/// A legenda viva de uma chamada.
#[derive(IntoElement)]
pub struct VoiceCaption {
    id: ElementId,
    state: VoiceState,
    level: VoiceLevel,
    text: SharedString,
    spoken: usize,
    streaming: bool,
    color: Option<Hsla>,
    height: f32,
}

impl VoiceCaption {
    /// Deixe-a sempre em cima do compositor: com [`VoiceState::Ended`] ela não
    /// ocupa lugar, e é ela que se abre e se fecha com a chamada.
    pub fn new(id: impl Into<ElementId>, state: VoiceState, level: &VoiceLevel) -> Self {
        Self {
            id: id.into(),
            state,
            level: level.clone(),
            text: SharedString::default(),
            spoken: 0,
            streaming: false,
            color: None,
            height: 96.,
        }
    }

    /// Tudo o que o agente diz nesta vez, e até que byte já disse. Fora da vez
    /// dele, nada.
    pub fn text(mut self, text: impl Into<SharedString>, spoken: usize) -> Self {
        self.text = text.into();
        self.spoken = spoken;
        self
    }

    /// Ainda chega texto: a frase aberta do fim espera a pontuação dela.
    pub fn streaming(mut self, streaming: bool) -> Self {
        self.streaming = streaming;
        self
    }

    /// A cor das ondas enquanto o agente fala (padrão: `--info`). Na vez da pessoa
    /// elas são neutras.
    pub fn color(mut self, color: Hsla) -> Self {
        self.color = Some(color);
        self
    }

    /// A altura, em px (padrão: 96; cabem duas linhas, para uma coluna estreita).
    pub fn height(mut self, height: f32) -> Self {
        self.height = height;
        self
    }
}

/// Uma frase na tela, entrando, no lugar ou saindo.
struct Layer {
    /// Onde ela começa no que é dito: duas frases iguais seguidas são duas.
    start: usize,
    text: SharedString,
    born: Instant,
    left: Option<Instant>,
    /// Quantas letras já se acenderam: desliza entre uma palavra e outra.
    lit: Glide,
    count: f32,
}

impl Layer {
    /// A opacidade e o deslocamento. Os dois tempos se multiplicam: trocada no meio
    /// da entrada, ela sai de onde estava.
    fn look(&self, now: Instant) -> (f32, f32) {
        let ratio = |from: Instant, length: Duration| {
            (now.saturating_duration_since(from).as_secs_f32() / length.as_secs_f32()).min(1.)
        };
        let entered = ease(ratio(self.born, ENTER));
        let gone = self.left.map_or(0., |at| ease(ratio(at, LEAVE)));
        (entered * (1. - gone), RISE * (1. - entered) - RISE * gone)
    }

    fn moving(&self, now: Instant) -> bool {
        now < self.born + ENTER || self.left.is_some() || self.lit.moving()
    }

    fn finished(&self, now: Instant) -> bool {
        self.left.is_some_and(|at| now >= at + LEAVE)
    }
}

struct Stage {
    open: Transition,
    layers: Vec<Layer>,
    /// O texto de que `cuts` saiu.
    text: SharedString,
    streaming: bool,
    cuts: Vec<Range<usize>>,
    /// A largura da coluna no último quadro, e o corte que ela pede.
    room: Rc<Cell<f32>>,
    long: usize,
    waves: Waves,
}

impl Stage {
    /// Põe em cena a frase em que a fala está. Devolve qual é.
    fn say(&mut self, text: &SharedString, spoken: usize, streaming: bool, now: Instant) {
        let long = longest(self.room.get());
        if self.text != *text || self.streaming != streaming || self.long != long {
            // O texto cresceu: as frases já fechadas não mudam, e a conta segue da
            // última. Do começo a cada palavra, uma fala longa ficaria cada vez mais
            // cara.
            let grew = self.streaming && self.long == long && text.starts_with(self.text.as_ref());
            let done = if grew {
                std::mem::take(&mut self.cuts)
            } else {
                Vec::new()
            };
            self.text = text.clone();
            self.streaming = streaming;
            self.long = long;
            self.cuts = phrases(text, streaming, long, done);
        }
        let current = self
            .cuts
            .iter()
            .rfind(|range| range.start <= spoken)
            .or(self.cuts.first())
            .cloned();
        let shown = self.layers.last().filter(|layer| layer.left.is_none());
        let wanted = current
            .as_ref()
            .map(|range| (range.start, &text[range.clone()]));
        // A mesma frase, corrigida: muda no lugar. Como outra, ela sairia e entraria a
        // cada palpite, e ninguém a leria.
        let corrected = match (shown, wanted) {
            (Some(layer), Some((start, phrase))) => {
                // Enquanto ela ainda entra, ninguém a leu: qualquer palpite cabe nela.
                layer.start == start
                    && layer.text != phrase
                    && (alike(&layer.text, phrase) || now < layer.born + ENTER)
            }
            _ => false,
        };
        if corrected {
            if let (Some(layer), Some((_, phrase))) = (self.layers.last_mut(), wanted) {
                layer.count = phrase.chars().count() as f32;
                layer.text = phrase.to_string().into();
            }
        } else if shown.map(|layer| (layer.start, layer.text.as_ref())) != wanted {
            if let Some(layer) = self.layers.last_mut() {
                layer.left.get_or_insert(now);
            }
            if let Some((start, phrase)) = wanted {
                // A de antes sai primeiro; a primeira de todas não espera.
                let wait = if self.layers.is_empty() {
                    Duration::ZERO
                } else {
                    LEAVE / 3
                };
                self.layers.push(Layer {
                    start,
                    count: phrase.chars().count() as f32,
                    text: phrase.to_string().into(),
                    born: now + wait,
                    left: None,
                    lit: Glide::new(0., now),
                });
            }
        }
        if let (Some(range), Some(layer)) = (current, self.layers.last_mut()) {
            let upto = text.floor_char_boundary(spoken.clamp(range.start, range.end));
            let said = text[range.clone()][..upto - range.start].chars().count();
            // A última letra acende junto com o fim da fala.
            let front = said as f32 / layer.count.max(1.) * (layer.count + EDGE);
            layer.lit.toward(front, now);
        }
        // Quem já saía continua acendendo até sumir.
        for layer in &mut self.layers {
            if layer.left.is_some() {
                let all = layer.count + EDGE;
                layer.lit.toward(all, now);
            }
        }
        self.layers.retain(|layer| !layer.finished(now));
    }
}

/// Começam do mesmo jeito, por pelo menos metade da mais curta.
fn alike(a: &str, b: &str) -> bool {
    let same = a.chars().zip(b.chars()).take_while(|(a, b)| a == b).count();
    same * 2 >= a.chars().count().min(b.chars().count()).max(1)
}

/// A coluna do texto e a largura média de uma letra dele.
const COLUMN: f32 = 460.;
const LETTER: f32 = 7.9;

/// Quantas letras cabem numa coluna de `room` px: uma linha, ou duas numa coluna
/// estreita.
fn longest(room: f32) -> usize {
    if room <= 0. || room >= COLUMN {
        return LONG;
    }
    ((room / LETTER * 1.7) as usize).clamp(2, LONG)
}

/// O movimento das ondas.
struct Waves {
    last: f64,
    /// Altura em repouso, quanto a voz as levanta, velocidade, brilho que corre
    /// (pensando) e quanto da cor é a do agente.
    springs: [Spring; 5],
    meter: Meter,
    /// A soma do caminho: mudar a velocidade não as faz saltar.
    phase: f64,
    sweep: f64,
}

fn wanted(state: VoiceState) -> [f32; 5] {
    match state {
        VoiceState::Connecting => [0.16, 0., 0.9, 0.6, 0.5],
        VoiceState::Listening => [0.12, 0.5, 0.8, 0., 0.],
        VoiceState::Thinking => [0.12, 0., 1.4, 1., 1.],
        VoiceState::Speaking => [0.32, 0.86, 1.6, 0., 1.],
        VoiceState::Muted => [0.05, 0., 0.25, 0., 0.],
        VoiceState::Ended => [0., 0., 0.4, 0., 0.],
    }
}

/// Um quadro das ondas.
#[derive(Clone, Copy)]
struct Swell {
    height: f32,
    sweep: f32,
    glow: f32,
    agent: f32,
    phase: f64,
}

impl Waves {
    fn new(state: VoiceState, t: f64) -> Self {
        let mut springs = wanted(state).map(Spring::new);
        // Nascem do chão.
        springs[0] = Spring::new(0.);
        Self {
            last: t,
            springs,
            meter: Meter::default(),
            phase: 0.,
            sweep: 0.,
        }
    }

    /// Movimento reduzido: já no lugar. A altura diz o volume; nada corre.
    fn still(&mut self, state: VoiceState, level: f32) -> Swell {
        self.springs = wanted(state).map(Spring::new);
        let [rest, stretch, _, _, agent] = wanted(state);
        Swell {
            height: (rest + stretch * level).min(1.),
            sweep: 0.,
            glow: 0.,
            agent,
            phase: self.phase,
        }
    }

    fn advance(&mut self, state: VoiceState, level: f32, t: f64) -> Swell {
        let dt = spring_time(&mut self.last, t);
        let step = SpringStep::new(7., 0.9, dt);
        let targets = wanted(state);
        let mut values = [0.; 5];
        for (ix, spring) in self.springs.iter_mut().enumerate() {
            values[ix] = spring.step(targets[ix], &step).max(0.);
        }
        let [rest, stretch, speed, glow, agent] = values;
        self.phase += f64::from(speed) * dt;
        self.sweep = (self.sweep + dt / 1.9).fract();
        let level = self.meter.step(level, dt);
        Swell {
            height: (rest + stretch * level).min(1.),
            sweep: self.sweep as f32,
            glow: glow.min(1.),
            agent: agent.min(1.),
            phase: self.phase,
        }
    }
}

impl Swell {
    /// A altura (0 a 1) da onda `ix` em `x` (0 a 1 da largura). Nas pontas é zero:
    /// ela nasce rente à borda do compositor e morre nela, sem bico.
    fn at(&self, ix: usize, x: f32) -> f32 {
        let (_, tall, turns, speed) = LAYERS[ix];
        let x = f64::from(x);
        let edge = (x * PI).sin().max(0.).powf(1.8) as f32;
        let spin = self.phase * speed;
        let wave = (x * turns * TAU + spin * 1.7 + ix as f64 * 2.1).sin() * 0.6
            + (x * (turns + 0.9) * TAU - spin * 1.1 + ix as f64).sin() * 0.4;
        let swell = self.height * (0.62 + 0.38 * wave as f32);
        // Pensando, um morro atravessa de um lado ao outro.
        const WIDE: f32 = 0.15;
        let away = (x as f32 - (self.sweep * (1. + 5. * WIDE) - 2.5 * WIDE)) / WIDE;
        let hill = self.glow * 0.42 * (-away * away).exp();
        (tall * edge * (swell + hill)).clamp(0., 1.)
    }
}

fn paint(swell: Swell, bounds: Bounds<Pixels>, color: Hsla, fade: f32, window: &mut Window) {
    let inset = px(INSET).min(bounds.size.width / 4.);
    let (left, right) = (bounds.left() + inset, bounds.right() - inset);
    let (width, room) = (right - left, bounds.size.height * WAVES);
    for (ix, layer) in LAYERS.iter().enumerate() {
        let mut path = PathBuilder::fill();
        path.move_to(point(left, bounds.bottom()));
        let mut top = 0.;
        for step in 0..=POINTS {
            let x = step as f32 / POINTS as f32;
            let tall = swell.at(ix, x);
            top = f32::max(top, tall);
            path.line_to(point(left + width * x, bounds.bottom() - room * tall));
        }
        path.line_to(point(right, bounds.bottom()));
        path.close();
        // Rente ao chão não há o que ver.
        if top * f32::from(room) < 0.25 {
            continue;
        }
        if let Ok(path) = path.build() {
            let alpha = layer.0 * fade;
            window.paint_path(
                path,
                linear_gradient(
                    0.,
                    linear_color_stop(with_alpha(color, alpha), 0.),
                    linear_color_stop(with_alpha(color, alpha * 0.12), 1.),
                ),
            );
        }
    }
}

impl RenderOnce for VoiceCaption {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let now = frame_now(window, cx);
        let t = super::loop_time(window, cx).as_secs_f64();
        let reduce = cx.reduce_motion();
        let state = self.state;
        let calling = state != VoiceState::Ended;
        let stage = window
            .use_keyed_state((self.id.clone(), "stage"), cx, |_, _| {
                Rc::new(RefCell::new(Stage {
                    open: Transition::at(0., OPEN, Duration::ZERO, ease),
                    layers: Vec::new(),
                    text: SharedString::default(),
                    streaming: false,
                    cuts: Vec::new(),
                    room: Rc::default(),
                    long: LONG,
                    waves: Waves::new(state, t),
                }))
            })
            .read(cx)
            .clone();
        let mut scene = stage.borrow_mut();
        scene
            .open
            .set_motion(if calling { 1. } else { 0. }, now, reduce);
        let open = scene.open.value(now);
        let nothing = SharedString::default();
        let text = if calling { &self.text } else { &nothing };
        scene.say(text, self.spoken, self.streaming && calling, now);
        if reduce {
            scene.layers.retain(|layer| layer.left.is_none());
        }
        let quiet = matches!(state, VoiceState::Ended | VoiceState::Muted);
        let settled = reduce || scene.waves.springs[0].is_at(wanted(state)[0]);
        let room = scene.room.clone();
        if scene.open.running(now)
            || scene.layers.iter().any(|layer| layer.moving(now))
            || calling && !(quiet && settled)
        {
            window.request_animation_frame();
        }
        let phrase = scene
            .layers
            .last()
            .filter(|layer| layer.left.is_none())
            .map(|layer| layer.text.clone());

        let lines: Vec<_> = scene
            .layers
            .iter()
            .map(|layer| {
                let (opacity, shift) = if reduce { (1., 0.) } else { layer.look(now) };
                let front = layer.lit.value();
                let starts: Vec<usize> = layer.text.char_indices().map(|(ix, _)| ix).collect();
                let text = TintedText::new(layer.text.clone(), move |byte| {
                    let ix = starts.binary_search(&byte).unwrap_or_else(|ix| ix) as f32;
                    let lit = ((front - ix) / EDGE).clamp(0., 1.);
                    let color = mix(theme.muted_foreground, theme.foreground, lit);
                    Some(with_alpha(color, opacity * (0.55 + 0.45 * lit)))
                });
                // Em pixels inteiros da tela, como todo texto que desliza.
                let scale = window.scale_factor();
                let shift = (shift * scale).round() / scale;
                div()
                    .absolute()
                    .left_0()
                    .right_0()
                    .top(px(shift))
                    .flex()
                    .justify_center()
                    .child(div().max_w(px(COLUMN)).text_center().child(text))
            })
            .collect();
        drop(scene);

        let level = if state.has_sound() {
            self.level.get()
        } else {
            0.
        };
        let agent = self.color.unwrap_or(theme.info);
        let height = self.height;
        let key = self.id.clone();
        let probe = crate::probe::here(
            || crate::probe::key(&key, "caption"),
            "voice-caption",
            crate::probe::square(),
            Some(phrase.as_ref().map_or(0., |phrase| phrase.len() as f32)),
        );
        // Fechada, não há nada para o leitor de tela nem lugar ocupado.
        let snapped = {
            let scale = window.scale_factor();
            (height * open * scale).round() / scale
        };
        div()
            .id(self.id)
            .relative()
            .flex_none()
            .w_full()
            .h(px(snapped))
            .overflow_hidden()
            .when(calling, |this| {
                this.role(Role::Status)
                    .aria_label(phrase.unwrap_or_default())
            })
            .children(probe)
            .when(open > 0., |this| {
                this.child(
                    // O conteúdo tem a altura inteira desde o começo, preso embaixo: ele
                    // aparece por trás da borda, sem se espremer.
                    div()
                        .absolute()
                        .bottom_0()
                        .left_0()
                        .right_0()
                        .h(px(height))
                        .child(
                            canvas(
                                |_, _, _| {},
                                move |bounds: Bounds<Pixels>, _, window, _| {
                                    if bounds.size.width <= px(0.) {
                                        return;
                                    }
                                    // Os 16 px de cada lado do texto.
                                    let column = f32::from(bounds.size.width) - 32.;
                                    if room.replace(column) != column {
                                        window.request_animation_frame();
                                    }
                                    let mut stage = stage.borrow_mut();
                                    let swell = if reduce {
                                        stage.waves.still(state, level)
                                    } else {
                                        stage.waves.advance(state, level, t)
                                    };
                                    let color = mix(theme.muted_foreground, agent, swell.agent);
                                    paint(swell, bounds, color, open, window);
                                },
                            )
                            .absolute()
                            .inset_0(),
                        )
                        .child(
                            div()
                                .absolute()
                                .top(px(16.))
                                .left(px(16.))
                                .right(px(16.))
                                .opacity(open)
                                .text_size(px(16.))
                                .line_height(px(24.))
                                .children(lines),
                        ),
                )
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cut(text: &str, more: bool) -> Vec<&str> {
        phrases(text, more, LONG, Vec::new())
            .into_iter()
            .map(|range| &text[range])
            .collect()
    }

    #[test]
    fn phrases_follow_the_punctuation() {
        assert_eq!(
            cut("Sure. Let me look at main.rs first… One moment!", false),
            ["Sure.", "Let me look at main.rs first…", "One moment!"]
        );
        assert_eq!(
            cut("It said \"no.\" Then 3.5 seconds", false),
            ["It said \"no.\"", "Then 3.5 seconds"]
        );
        // A frase aberta espera; a última pontuação pode ser o começo de "...".
        assert_eq!(cut("Sure. Let me lo", true), ["Sure."]);
        assert_eq!(cut("Sure.", true), Vec::<&str>::new());
        assert_eq!(cut("  \n ", false), Vec::<&str>::new());
        assert_eq!(cut("好的。我看看", false), ["好的。", "我看看"]);
    }

    #[test]
    fn a_dot_is_not_always_the_end() {
        assert_eq!(
            cut("Dr. Silva chegou. O Sr. J. Lima também.", false),
            ["Dr. Silva chegou.", "O Sr. J. Lima também."]
        );
        assert_eq!(
            cut("1. Abra o arquivo.\n2. Feche.", false),
            ["1. Abra o arquivo.", "2. Feche."]
        );
        assert_eq!(
            cut("Leva 30. Depois acaba.", false),
            ["Leva 30.", "Depois acaba."]
        );
        assert_eq!(
            cut("Pão, leite etc. e só.", false),
            ["Pão, leite etc. e só."]
        );
        assert_eq!(
            cut("Ele disse (\"sim.\") E saiu.", false),
            ["Ele disse (\"sim.\")", "E saiu."]
        );
        assert_eq!(
            cut("A instalação terminou. systemd está reiniciando", true),
            ["A instalação terminou."]
        );
        // Sem a palavra seguinte, ainda não se sabe.
        assert_eq!(cut("Leva 30. ", true), Vec::<&str>::new());
    }

    #[test]
    fn the_count_goes_on_from_the_last_phrase() {
        for text in [
            "One. Two is here! Then \"three.\" And a fourth one, a good deal longer than the others so that it is cut. End.",
            "他说“好。”下一句。再来！(完)",
        ] {
            let whole = phrases(text, false, LONG, Vec::new());
            let mut done = Vec::new();
            for (end, _) in text.char_indices() {
                done = phrases(&text[..end], true, LONG, done);
            }
            assert_eq!(phrases(text, false, LONG, done), whole);
        }
        assert_eq!(cut("他说“好。”下一句。", false), ["他说“好。”", "下一句。"]);
    }

    #[test]
    fn a_narrow_column_gets_short_phrases() {
        assert_eq!(longest(0.), LONG);
        assert_eq!(longest(900.), LONG);
        // Duas linhas de 24 px: o que cabe na altura da peça.
        for room in [18., 60., 148., 300., 459.] {
            assert!(longest(room) as f32 * LETTER <= room * 2.);
        }
    }

    #[test]
    fn a_correction_changes_in_place() {
        let start = Instant::now();
        let mut stage = stage();
        for (ix, text) in [
            "Can I run the install",
            "Can I run the installer",
            "Can I run this install?",
        ]
        .iter()
        .enumerate()
        {
            let now = start + Duration::from_millis(40 * ix as u64);
            stage.say(&(*text).into(), 5, false, now);
        }
        assert_eq!(stage.layers.len(), 1);
        assert_eq!(stage.layers[0].text, "Can I run this install?");
        // Dois palpites que se alternam: uma camada só, que chega a aparecer.
        let mut torn = super::tests::stage();
        for ix in 0..9u64 {
            let text = if ix % 2 == 0 {
                "Abra o painel"
            } else {
                "Mostre o painel"
            };
            torn.say(
                &text.into(),
                3,
                false,
                start + Duration::from_millis(40 * ix),
            );
        }
        assert_eq!(torn.layers.len(), 1);
        assert!(torn.layers[0].look(start + Duration::from_millis(330)).0 > 0.8);
        // Outra fala é outra frase.
        stage.say(
            &"All done!".into(),
            2,
            false,
            start + Duration::from_millis(500),
        );
        assert_eq!(stage.layers.len(), 2);
    }

    #[test]
    fn reduced_motion_rests_at_once() {
        let mut waves = Waves::new(VoiceState::Listening, 0.);
        let swell = waves.still(VoiceState::Speaking, 0.5);
        assert_eq!(swell.agent, 1.);
        assert!(waves.springs[0].is_at(wanted(VoiceState::Speaking)[0]));
    }

    #[test]
    fn long_phrases_are_cut_and_nothing_is_lost() {
        let text = "The last commit raised a version in the manifest and left the lockfile behind, so the frozen install in the pipeline stopped before running a single test.";
        let pieces = cut(text, false);
        assert!(
            pieces.len() == 4 && pieces[1].ends_with("behind,"),
            "{pieces:?}"
        );
        for text in [text, &"palavra ".repeat(200), &"字".repeat(900)] {
            let pieces = cut(text, false);
            assert!(pieces.iter().all(|piece| length(piece) <= LONG));
            let all = |text: &str| text.split_whitespace().collect::<String>();
            assert_eq!(all(&pieces.concat()), all(text));
        }
    }

    #[test]
    fn a_closed_phrase_does_not_change_when_more_arrives() {
        let text = "Sure. I found it: the last commit changed the manifest, and the lockfile stayed behind. Can I run the install?";
        let whole = cut(text, false);
        for (end, _) in text.char_indices() {
            let partial = cut(&text[..end], true);
            assert_eq!(partial, whole[..partial.len()], "em {end}");
        }
    }

    fn stage() -> Stage {
        Stage {
            open: Transition::at(0., OPEN, Duration::ZERO, ease),
            layers: Vec::new(),
            text: SharedString::default(),
            streaming: false,
            cuts: Vec::new(),
            room: Rc::default(),
            long: LONG,
            waves: Waves::new(VoiceState::Speaking, 0.),
        }
    }

    /// Falando depressa demais, com frases de uma palavra: nenhuma pisca, e no fim
    /// não sobra nenhuma.
    #[test]
    fn phrases_come_and_go_without_a_jump() {
        let start = Instant::now();
        let mut stage = stage();
        let text: SharedString = "One. Two. Three. Four, and that is all of it.".into();
        let mut before: Vec<(SharedString, f32, f32)> = Vec::new();
        for ms in 0..4000u64 {
            let now = start + Duration::from_millis(ms);
            let said = if ms < 3000 { text.clone() } else { "".into() };
            stage.say(&said, (ms / 25) as usize, false, now);
            let looks: Vec<_> = stage
                .layers
                .iter()
                .map(|layer| {
                    let (opacity, shift) = layer.look(now);
                    (layer.text.clone(), opacity, shift)
                })
                .collect();
            for (text, opacity, shift) in &looks {
                let old = before.iter().find(|(old, ..)| old == text);
                let (was, at) = old.map_or((0., *shift), |(_, was, at)| (*was, *at));
                assert!((opacity - was).abs() < 0.03, "{text} em {ms}");
                assert!((shift - at).abs() < 0.3, "{text} em {ms}");
            }
            // Quem sumiu já não se via.
            for (text, was, _) in &before {
                assert!(looks.iter().any(|(now, ..)| now == text) || *was < 0.05);
            }
            before = looks;
        }
        assert!(stage.layers.is_empty());
    }

    #[test]
    fn the_same_phrase_twice_is_said_twice() {
        let start = Instant::now();
        let mut stage = stage();
        let text: SharedString = "No. No.".into();
        stage.say(&text, 2, false, start);
        stage.say(&text, 5, false, start + Duration::from_millis(500));
        assert_eq!(stage.layers.len(), 2);
    }

    #[test]
    fn letters_light_up_with_the_voice() {
        let start = Instant::now();
        let mut stage = stage();
        let text: SharedString = "Can I run the install?".into();
        let mut last = 0.;
        for ms in 0..3000u64 {
            let now = start + Duration::from_millis(ms);
            stage.say(&text, (ms / 80) as usize, false, now);
            let lit = stage.layers[0].lit.value();
            assert!(lit >= last - 1e-3 && lit - last < 0.2, "{last} → {lit}");
            last = lit;
        }
        assert!(last >= text.len() as f32 + EDGE - 0.2);
    }

    #[test]
    fn the_waves_stay_inside_and_do_not_jump() {
        use VoiceState::*;
        for from in [Connecting, Listening, Thinking, Speaking, Muted] {
            for to in [Connecting, Listening, Thinking, Speaking, Muted, Ended] {
                let mut waves = Waves::new(from, 0.);
                let mut before = [f32::NAN; 3];
                for frame in 0..960u32 {
                    let t = f64::from(frame) / 240.;
                    let level = if frame / 24 % 2 == 0 { 1. } else { 0.1 };
                    let swell = waves.advance(if t < 2. { from } else { to }, level, t);
                    for (ix, before) in before.iter_mut().enumerate() {
                        assert_eq!(swell.at(ix, 0.), 0.);
                        let at = swell.at(ix, 0.43);
                        assert!((0. ..=1.).contains(&at));
                        // Em 64 px de onda, menos de 5 px por quadro.
                        assert!((at - *before).is_nan() || (at - *before).abs() < 0.075);
                        *before = at;
                    }
                }
            }
        }
    }
}
