//! LiveTranscript: a fala virando texto enquanto a pessoa fala.
//! **Não existe no coss ui** (extensão, ver [`super`]).
//!
//! Parece o [`super::StreamingText`], mas o texto de um modelo que ouve tem uma
//! diferença: ele **muda de ideia**. "a dress" vira "address" uma palavra
//! depois. Por isso:
//!
//! - o palpite aparece mais claro, e ganha a cor do texto quando o modelo o
//!   confirma;
//! - numa correção, só as palavras que mudaram entram de novo. As outras são
//!   achadas pelo começo e pelo fim do texto, e não piscam;
//! - as palavras de um bloco saem uma depois da outra, não todas de uma vez.
//!
//! O reconhecimento é do app: ele entrega tudo o que se ouviu até agora.

use std::cell::Cell;
use std::ops::Range;
use std::rc::Rc;
use std::time::{Duration, Instant};

use crate::kit::{
    App, ElementId, InteractiveElement as _, IntoElement, ParentElement as _, RenderOnce, Role,
    SharedString, StatefulInteractiveElement as _, Styled as _, Window, canvas, div,
    prelude::FluentBuilder as _, px,
};
use crate::style::ease;
use crate::theme::{ActiveTheme, with_alpha};

use super::caret::{BOX, CaretHandle, paint_caret};
use super::mix;
use super::motion::{Glide, HeightHandle, frame_now, smooth_height};
use super::streaming_text::words;
use super::tinted_text::TintedText;
use super::voice::{Meter, VoiceLevel};

/// A entrada de uma palavra.
const FADE: Duration = Duration::from_millis(260);
/// Do palpite à certeza.
const SETTLE: Duration = Duration::from_millis(320);
/// Entre uma palavra e a seguinte do mesmo bloco.
const STEP: Duration = Duration::from_millis(38);
/// Um bloco comprido sai inteiro neste tempo.
const LONGEST: Duration = Duration::from_millis(900);

/// O texto do que a pessoa diz agora. Herda fonte, tamanho, linha e cor de quem
/// está em volta.
#[derive(IntoElement)]
pub struct LiveTranscript {
    id: ElementId,
    text: SharedString,
    settled: usize,
    known: usize,
    level: Option<VoiceLevel>,
    hug: Option<f32>,
    progress: Option<Rc<Progress>>,
}

/// O que quem monta a peça precisa saber dela.
pub(crate) struct Progress {
    /// Ainda há algo se mexendo.
    pub moving: Cell<bool>,
    /// Ainda há palavras que não apareceram.
    pub unseen: Cell<bool>,
}

impl Default for Progress {
    /// Antes do primeiro desenho, tudo falta.
    fn default() -> Self {
        Self {
            moving: Cell::new(true),
            unseen: Cell::new(true),
        }
    }
}

impl LiveTranscript {
    /// `text` é tudo o que se ouviu até agora, com o palpite.
    pub fn new(id: impl Into<ElementId>, text: impl Into<SharedString>) -> Self {
        let text = text.into();
        Self {
            id: id.into(),
            settled: text.len(),
            text,
            known: 0,
            level: None,
            hug: None,
            progress: None,
        }
    }

    /// Até que byte o modelo já tem certeza (padrão: tudo). O resto é palpite.
    pub fn settled(mut self, settled: usize) -> Self {
        self.settled = settled.min(self.text.len());
        self
    }

    /// Até que byte o texto já estava ali antes de a peça aparecer: isso não
    /// entra animando.
    pub fn known(mut self, known: usize) -> Self {
        self.known = known.min(self.text.len());
        self
    }

    /// Um ponto depois da última palavra, que cresce com a voz.
    pub fn caret(mut self, level: &VoiceLevel) -> Self {
        self.level = Some(level.clone());
        self
    }

    /// Só a largura do texto, até `max` px (num balão de conversa). A largura
    /// desliza: sem isto, cada palavra empurraria o balão de uma vez.
    pub fn hug(mut self, max: f32) -> Self {
        self.hug = Some(max);
        self
    }

    /// Conta, a cada quadro, em que pé está.
    pub(crate) fn progress(mut self, progress: &Rc<Progress>) -> Self {
        self.progress = Some(progress.clone());
        self
    }
}

#[derive(Clone, Copy, Debug)]
struct Word {
    start: usize,
    end: usize,
    /// Quando entra, e com que opacidade começa: uma correção não some para
    /// voltar.
    born: Instant,
    from: f32,
    settled: Option<Instant>,
}

struct Ear {
    text: SharedString,
    settled: usize,
    known: usize,
    words: Vec<Word>,
    /// As primeiras palavras que já assentaram: num ditado longo, ninguém volta a
    /// olhar para elas.
    done: usize,
    /// Quando a última animação termina.
    until: Instant,
    /// O texto à vista, montado só quando muda.
    visible: SharedString,
    height: HeightHandle,
    width: Option<Glide>,
    caret: CaretHandle,
    meter: Meter,
    last: Instant,
}

/// As palavras de `text` com o lugar de cada uma, sem os espaços do fim.
fn pieces(text: &str) -> Vec<Range<usize>> {
    let mut at = 0;
    words(text)
        .map(|word| {
            let start = at;
            at += word.len();
            start..start + word.trim_end().len()
        })
        .filter(|range| !range.is_empty())
        .collect()
}

impl Ear {
    fn new(text: SharedString, settled: usize, known: usize, now: Instant) -> Self {
        let long_ago = now.checked_sub(Duration::from_secs(10)).unwrap_or(now);
        let mut ear = Self {
            text: SharedString::default(),
            settled: 0,
            known: 0,
            words: Vec::new(),
            done: 0,
            until: now,
            visible: SharedString::default(),
            height: HeightHandle::default(),
            width: None,
            caret: CaretHandle::default(),
            meter: Meter::default(),
            last: now,
        };
        if known > 0 {
            let old: SharedString = text[..text.floor_char_boundary(known)].to_string().into();
            let end = old.len();
            ear.hear(old, end, 0, long_ago);
            for word in &mut ear.words {
                (word.born, word.settled) = (long_ago, Some(long_ago));
            }
            ear.until = now;
        }
        ear.hear(text, settled, known, now);
        ear
    }

    /// Recebe o texto de agora. O que é novo até `known` já estava ali (o rascunho,
    /// que mudou por fora): não entra animando.
    fn hear(&mut self, text: SharedString, settled: usize, known: usize, now: Instant) {
        if text == self.text && settled == self.settled && known == self.known {
            return;
        }
        let new = pieces(&text);
        let old = std::mem::take(&mut self.words);
        let same = |a: &Word, b: &Range<usize>| self.text[a.start..a.end] == text[b.clone()];
        let shorter = old.len().min(new.len());
        let head = (0..shorter)
            .take_while(|ix| same(&old[*ix], &new[*ix]))
            .count();
        let tail = (0..shorter - head)
            .take_while(|ix| same(&old[old.len() - 1 - ix], &new[new.len() - 1 - ix]))
            .count();
        let replaced = old.len() - head - tail;
        // Palavras novas antes de outras que já se veem não esperam a vez: a fila
        // esconderia as de depois.
        let between = tail > 0 && old[old.len() - tail].born <= now;
        let long_ago = now.checked_sub(Duration::from_secs(10)).unwrap_or(now);
        // A fila que ainda sai: a próxima palavra entra depois dela.
        let mut turn = old
            .get(head.wrapping_sub(1))
            .map_or(now, |word| (word.born + STEP).max(now));
        for (ix, range) in new.iter().enumerate() {
            let kept = if ix < head {
                Some(old[ix])
            } else if ix >= new.len() - tail {
                Some(old[old.len() - (new.len() - ix)])
            } else {
                None
            };
            let corrected = (ix < head + replaced)
                .then(|| old.get(ix))
                .flatten()
                .filter(|word| word.born <= now);
            let mut word = match (kept, corrected) {
                // Já é rascunho: não espera mais a vez.
                (Some(word), _) if range.end <= known && word.born > now => Word {
                    born: long_ago,
                    ..word
                },
                (Some(word), _) => word,
                (None, _) if range.end <= known => Word {
                    start: 0,
                    end: 0,
                    born: long_ago,
                    from: 1.,
                    settled: Some(long_ago),
                },
                (None, Some(_)) => Word {
                    start: 0,
                    end: 0,
                    born: now,
                    from: 0.45,
                    settled: None,
                },
                (None, None) => {
                    let born = if between { now } else { turn };
                    turn += STEP;
                    Word {
                        start: 0,
                        end: 0,
                        born,
                        from: 0.,
                        settled: None,
                    }
                }
            };
            (word.start, word.end) = (range.start, range.end);
            word.settled = if range.end <= settled {
                Some(word.settled.unwrap_or(word.born.max(now)))
            } else {
                None
            };
            self.words.push(word);
        }
        // Toda a fila sai em [`LONGEST`], também quando ela cresce aos poucos: quem
        // fala depressa não pode deixar o texto cada vez mais para trás. Quem já
        // tinha hora não passa a esperar mais.
        let waiting = self.words.iter().filter(|word| word.born > now).count() as u32;
        let step = STEP.min(LONGEST / waiting.max(1));
        let mut turn = None;
        for word in self.words.iter_mut().filter(|word| word.born > now) {
            let next = turn.map_or(now + step, |turn| turn + step);
            let born = word.born.min(next);
            word.born = born;
            word.settled = word.settled.map(|_| born);
            turn = Some(born);
        }
        // Só conta como assentado o começo que não mudou e continua certo.
        let sure = self.words.iter().take_while(|word| word.settled.is_some());
        self.done = self.done.min(head).min(sure.count());
        for word in &self.words[self.done..] {
            self.until = self
                .until
                .max(word.born + FADE)
                .max(word.settled.map_or(now, |at| at + SETTLE));
        }
        self.text = text;
        self.settled = settled;
        self.known = known;
        self.visible = SharedString::default();
    }

    /// Até que byte o texto já saiu.
    fn shown(&self, now: Instant) -> usize {
        self.words[self.done..]
            .iter()
            // A primeira que ainda espera segura as de depois.
            .take_while(|word| word.born <= now)
            .last()
            .or_else(|| self.words[..self.done].last())
            .map_or(0, |word| word.end)
    }

    fn visible(&mut self, end: usize) -> SharedString {
        if self.visible.len() != end {
            self.visible = if end == self.text.len() {
                self.text.clone()
            } else {
                self.text[..end].to_string().into()
            };
        }
        self.visible.clone()
    }
}

/// A opacidade e a certeza (0 a 1) de uma palavra.
fn look(word: &Word, now: Instant) -> (f32, f32) {
    let ratio = |from: Instant, length: Duration| {
        ease((now.saturating_duration_since(from).as_secs_f32() / length.as_secs_f32()).min(1.))
    };
    let shown = word.from + (1. - word.from) * ratio(word.born, FADE);
    (shown, word.settled.map_or(0., |at| ratio(at, SETTLE)))
}

impl RenderOnce for LiveTranscript {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let now = frame_now(window, cx);
        let reduce = cx.reduce_motion();
        let state = window.use_keyed_state((self.id.clone(), "ear"), cx, |_, _| {
            Ear::new(self.text.clone(), self.settled, self.known, now)
        });
        let listening = self.level.is_some();
        let level = self.level.as_ref().map_or(0., VoiceLevel::get);
        let (visible, fresh, moving, unseen, height, caret, volume) = state.update(cx, |ear, _| {
            ear.hear(self.text.clone(), self.settled, self.known, now);
            let dt = now.saturating_duration_since(ear.last).as_secs_f64();
            ear.last = now;
            let end = if reduce {
                ear.text.trim_end().len()
            } else {
                ear.shown(now)
            };
            // Só as palavras que ainda mudam de cor: antes delas, a de sempre.
            while let Some(word) = ear.words.get(ear.done)
                && look(word, now) == (1., 1.)
            {
                ear.done += 1;
            }
            let first = ear.done;
            let fresh: Vec<_> = ear.words[first..]
                .iter()
                .map(|word| {
                    let (shown, sure) = look(word, now);
                    let sure = if reduce && word.settled.is_some() {
                        1.
                    } else {
                        sure
                    };
                    (word.end, if reduce { 1. } else { shown }, sure)
                })
                .collect();
            (
                ear.visible(end),
                (
                    ear.words.get(first).map_or(usize::MAX, |word| word.start),
                    fresh,
                ),
                !reduce && now < ear.until,
                // A última já se lê.
                !reduce && ear.words.last().is_some_and(|word| look(word, now).0 < 0.4),
                ear.height.clone(),
                ear.caret.clone(),
                ear.meter.step(level, dt),
            )
        });
        if moving || listening {
            window.request_animation_frame();
        }

        let color = window.text_style().color;
        let guess = mix(color, cx.theme().muted_foreground, 0.85);
        let end = visible.len();
        let (from, fresh) = fresh;
        let styled = TintedText::new(visible.clone(), move |ix| {
            if ix < from {
                return None;
            }
            let word = fresh.partition_point(|(end, ..)| *end <= ix);
            let (_, shown, sure) = fresh.get(word).or(fresh.last())?;
            Some(with_alpha(mix(guess, color, *sure), *shown))
        });
        let layout = styled.layout().clone();

        // A largura do texto numa linha só, até o limite: é a do balão.
        let hug = self.hug.map(|max| {
            let style = window.text_style();
            let size = style.font_size.to_pixels(window.rem_size());
            let width = visible
                .split('\n')
                .map(|line| {
                    let run = style.to_run(line.len());
                    let line = SharedString::from(line.to_string());
                    f32::from(
                        window
                            .text_system()
                            .shape_line(line, size, &[run], None)
                            .width,
                    )
                })
                .fold(0., f32::max);
            let extra = if listening { BOX + 5. } else { 1. };
            let target = (width + extra).ceil().min(max);
            let (at, sliding) = state.update(cx, |ear, _| {
                let glide = ear.width.get_or_insert(Glide::new(target, now));
                if reduce {
                    *glide = Glide::new(target, now);
                }
                (glide.toward(target, now), glide.moving())
            });
            if sliding {
                window.request_animation_frame();
            }
            (target, at, sliding)
        });
        if let Some(progress) = &self.progress {
            progress.moving.set(moving);
            progress.unseen.set(unseen);
        }

        let written = div()
            .relative()
            .w_full()
            .min_w_0()
            .min_h(window.line_height())
            .text_left()
            .child(styled)
            .when(listening, |this| {
                // Do tamanho de um ponto no silêncio ao do lugar dele na voz alta.
                let diameter = 4.5 + (BOX - 3.) * volume;
                this.child(
                    canvas(
                        |_, _, _| {},
                        move |bounds, _, window, _| {
                            paint_caret(
                                &caret,
                                layout.position_for_index(end).filter(|_| end > 0),
                                bounds,
                                (diameter, color),
                                (now, reduce),
                                window,
                            );
                        },
                    )
                    .absolute()
                    .inset_0(),
                )
            });
        let (written, _) = smooth_height(
            &height,
            moving || listening,
            false,
            written.into_any_element(),
            window,
            cx,
        );
        let key = self.id.clone();
        let sure = self.settled as f32;
        div()
            .id(self.id)
            .relative()
            .min_w_0()
            .role(Role::Paragraph)
            .aria_label(self.text)
            .children(crate::probe::here(
                || crate::probe::key(&key, "text"),
                "live-transcript",
                crate::probe::square(),
                Some(end as f32),
            ))
            .children(crate::probe::here(
                || crate::probe::key(&key, "settled"),
                "live-settled",
                crate::probe::square(),
                Some(sure),
            ))
            .map(|this| match hug {
                Some((target, at, sliding)) => this
                    .w(px(at))
                    .when(sliding, |this| this.overflow_x_hidden())
                    .child(div().w(px(target)).child(written)),
                None => this.w_full().child(written),
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ms(ms: u64) -> Duration {
        Duration::from_millis(ms)
    }

    #[test]
    fn a_correction_only_touches_its_own_words() {
        let start = Instant::now();
        let mut ear = Ear::new("keep the old a".into(), 8, 0, start);
        let later = start + ms(2000);
        ear.hear("keep the old address working".into(), 12, 0, later);
        let looks: Vec<_> = ear.words.iter().map(|word| look(word, later)).collect();
        // As três primeiras não piscam.
        assert!(looks[..3].iter().all(|(shown, _)| *shown == 1.));
        // A corrigida não some, e a nova entra do zero, na vez dela.
        assert!((0.4..0.6).contains(&looks[3].0), "{looks:?}");
        assert_eq!(looks[4].0, 0.);
        // O que já era certo continua certo.
        assert_eq!(looks[0].1, 1.);
        // Uma palavra corrigida no meio: as de depois também ficam.
        let after = later + ms(2000);
        ear.hear("keep an old address working".into(), 27, 0, after);
        let shown: Vec<_> = ear.words.iter().map(|word| look(word, after).0).collect();
        assert!(shown[1] < 1. && shown[0] == 1. && shown[2..].iter().all(|a| *a == 1.));
    }

    #[test]
    fn a_block_comes_out_word_by_word_and_all_of_it() {
        let start = Instant::now();
        let text = "one two three four five six";
        let ear = Ear::new(text.into(), text.len(), 0, start);
        let mut before = 0;
        for step in 0..60 {
            let shown = ear.shown(start + ms(step * 5));
            assert!(shown >= before && shown - before <= 6, "{before} → {shown}");
            before = shown;
        }
        assert_eq!(before, text.len());
        // Um bloco enorme não faz ninguém esperar.
        let long = "word ".repeat(2000);
        let ear = Ear::new(long.clone().into(), long.len(), 0, start);
        assert_eq!(ear.shown(start + ms(1000)), long.trim_end().len());
    }

    #[test]
    fn a_new_word_does_not_hide_the_ones_after_it() {
        let start = Instant::now();
        let mut ear = Ear::new("sim sim".into(), 7, 0, start);
        let later = start + ms(2000);
        let text = "sim agora mesmo sim";
        ear.hear(text.into(), text.len(), 0, later);
        assert_eq!(ear.shown(later), text.len());
        assert_eq!(look(&ear.words[3], later), (1., 1.));
    }

    #[test]
    fn a_fast_speaker_is_never_far_ahead() {
        let start = Instant::now();
        let mut ear = Ear::new("".into(), 0, 0, start);
        let mut text = String::new();
        for ix in 0..400 {
            text += "word ";
            ear.hear(text.clone().into(), 0, 0, start + ms(ix * 10));
        }
        let end = start + ms(3990);
        assert!(ear.words.last().unwrap().born <= end + LONGEST);
        // A ordem não muda.
        assert!(ear.words.windows(2).all(|w| w[0].born <= w[1].born));
    }

    #[test]
    fn one_more_word_does_not_delay_the_queue() {
        let start = Instant::now();
        let mut text = "word ".repeat(1000);
        let mut ear = Ear::new(text.clone().into(), 0, 0, start);
        let before = ear.words[999].born;
        text += "more";
        ear.hear(text.clone().into(), 0, 0, start + ms(450));
        assert!(ear.words[999].born <= before);
        // E o que virou rascunho aparece na hora.
        ear.hear(text.clone().into(), 0, text.len(), start + ms(460));
        assert_eq!(ear.shown(start + ms(460)), text.len());
    }

    #[test]
    fn the_draft_changes_without_a_show_and_doubt_comes_back() {
        let start = Instant::now();
        let mut ear = Ear::new("old draft said".into(), 14, 9, start);
        let later = start + ms(2000);
        ear.hear("three new words said".into(), 20, 15, later);
        assert!(ear.words.iter().all(|word| look(word, later) == (1., 1.)));
        // O modelo volta atrás numa certeza.
        ear.done = ear.words.len();
        ear.hear("three new words said".into(), 15, 15, later);
        assert_eq!((ear.done, look(&ear.words[3], later).1), (3, 0.));
    }

    #[test]
    fn what_was_there_does_not_come_in_again() {
        let start = Instant::now();
        let mut ear = Ear::new("Draft and more".into(), 14, 5, start);
        assert_eq!(look(&ear.words[0], start), (1., 1.));
        assert_eq!(look(&ear.words[1], start).0, 0.);
        // Ouvir o mesmo de novo não mexe em nada.
        let until = ear.until;
        ear.hear("Draft and more".into(), 14, 0, start + ms(500));
        assert_eq!(ear.until, until);
        // Apagar tudo e recomeçar não quebra.
        ear.hear("".into(), 0, 0, start + ms(600));
        assert_eq!(ear.shown(start + ms(700)), 0);
        ear.hear("日本語 ok".into(), 0, 0, start + ms(800));
        assert!(ear.shown(start + ms(2000)) == "日本語 ok".len());
    }
}
