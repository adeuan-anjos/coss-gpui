//! StreamingText: o texto do modelo chegando, palavra por palavra.
//! **Não existe no coss ui** (extensão, ver [`super`]).
//!
//! O app entrega o texto inteiro que já tem, a cada quadro; a peça descobre o
//! que é novo. Duas coisas a fazem parecer escrita, e não colada:
//!
//! - **o ritmo**: o modelo manda blocos irregulares; aqui as palavras saem num
//!   passo constante, que acelera com o que está na fila. Nos blocos de um
//!   modelo o atraso fica numa fração de segundo ([`CATCH_UP`]);
//! - **a entrada**: cada palavra aparece desbotando. Só a cor muda, e só
//!   palavras completas saem, então uma palavra nunca começa numa linha e pula
//!   para a outra;
//! - **a altura**: uma linha nova desliza para dentro, e o cursor anda até a
//!   palavra, em vez de os dois saltarem ([`super::motion`]).

use std::ops::Range;
use std::time::{Duration, Instant};

use crate::kit::{
    App, ElementId, InteractiveElement as _, IntoElement, ParentElement as _, RenderOnce, Role,
    SharedString, StatefulInteractiveElement as _, Styled as _, Window, canvas, div,
    prelude::FluentBuilder as _,
};
use crate::style::{Transition, ease};
use crate::theme::with_alpha;

use super::caret::{BOX, CaretHandle, paint_caret};
use super::motion::{HeightHandle, frame_now, smooth_height};
use super::tinted_text::TintedText;

/// A entrada de uma palavra.
const FADE: Duration = Duration::from_millis(320);
/// O passo é o que esvaziaria a fila de agora neste tempo.
const CATCH_UP: f32 = 0.35;
/// Quanto o passo demora para mudar: o modelo manda blocos, e um passo que
/// acelera a cada um deles e freia no meio lê-se aos soluços.
const STEADY: f32 = 0.25;
/// O passo mais lento, em letras por segundo.
const SLOWEST: f32 = 45.;
/// O cursor sai de cena assim que não vem mais nada.
const CARET_FADE: Duration = Duration::from_millis(200);
/// Um texto que aparece pela primeira vez com mais que isto (em bytes) já vinha
/// de antes.
const JOINED: usize = 120;

/// O texto de uma resposta. Herda fonte, tamanho, linha e cor de quem está em
/// volta.
#[derive(IntoElement)]
pub struct StreamingText {
    id: ElementId,
    text: SharedString,
    streaming: bool,
    paced: bool,
    caret: bool,
    fade: Duration,
}

impl StreamingText {
    /// `text` é tudo o que chegou até agora.
    pub fn new(id: impl Into<ElementId>, text: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            text: text.into(),
            streaming: false,
            paced: true,
            caret: false,
            fade: FADE,
        }
    }

    /// Ainda vem mais. Um texto que nasce sem isto aparece inteiro, sem
    /// animar: é a conversa de ontem.
    pub fn streaming(mut self, streaming: bool) -> Self {
        self.streaming = streaming;
        self
    }

    /// Solta as palavras num passo constante (padrão). Desligado, cada bloco
    /// aparece quando chega.
    pub fn paced(mut self, paced: bool) -> Self {
        self.paced = paced;
        self
    }

    /// Um ponto depois da última palavra enquanto há texto por vir.
    pub fn caret(mut self, caret: bool) -> Self {
        self.caret = caret;
        self
    }

    /// Quanto dura a entrada de uma palavra (padrão: 320 ms).
    pub fn fade(mut self, fade: Duration) -> Self {
        self.fade = fade;
        self
    }
}

/// O que já saiu, e o que ainda está entrando.
struct Writer {
    text: SharedString,
    /// Até onde o texto está à vista, em bytes.
    shown: usize,
    /// Os trechos que ainda desbotam, e quando saíram.
    fresh: Vec<(Range<usize>, Instant)>,
    /// Letras que o ritmo já liberou e ainda não encheram uma palavra.
    credit: f32,
    /// Não havia fila no último quadro.
    idle: bool,
    /// O passo de agora, em letras por segundo.
    rate: f32,
    last: Instant,
    /// O texto à vista, montado só quando ele muda.
    visible: SharedString,
    visible_to: usize,
    height: HeightHandle,
    caret: CaretHandle,
    caret_shown: Transition,
}

impl Writer {
    fn new(text: SharedString, streaming: bool, now: Instant) -> Self {
        Self {
            shown: if streaming { 0 } else { text.len() },
            text,
            fresh: Vec::new(),
            credit: 0.,
            idle: true,
            rate: SLOWEST,
            last: now,
            visible: SharedString::default(),
            visible_to: usize::MAX,
            height: HeightHandle::default(),
            caret: CaretHandle::default(),
            caret_shown: Transition::at(
                if streaming { 1. } else { 0. },
                CARET_FADE,
                Duration::ZERO,
                ease,
            ),
        }
    }

    /// O primeiro quadro da peça. Um texto comprido que ainda chega já estava
    /// na tela antes (a pessoa rolou para longe, ou fechou e abriu o
    /// raciocínio): o que há aparece pronto, e só o que vier depois entra.
    fn mounted(text: SharedString, streaming: bool, now: Instant) -> Self {
        let shown = ready_end(&text, streaming);
        let mut writer = Self::new(text, streaming, now);
        if shown > JOINED {
            writer.shown = shown;
        }
        writer
    }

    /// Recebe o texto de agora e solta o que o ritmo permite. Devolve se
    /// ainda há o que animar.
    fn advance(
        &mut self,
        text: &SharedString,
        streaming: bool,
        paced: bool,
        fade: Duration,
        now: Instant,
    ) -> bool {
        if *text != self.text {
            // Outra resposta (gerar de novo): recomeça.
            if !text.starts_with(&self.text[..self.shown]) {
                let height = self.height.clone();
                *self = Self::new(text.clone(), streaming, now);
                self.height = height;
            }
            // O que já está à vista não mudou: um pedaço de palavra não refaz a
            // cópia do texto inteiro.
            self.text = text.clone();
        }
        let elapsed = now.saturating_duration_since(self.last).as_secs_f32();
        self.last = now;
        self.fresh
            .retain(|(_, at)| now.saturating_duration_since(*at) < fade);

        let ready = ready_end(&self.text, streaming).max(self.shown);
        let waiting = self.text[self.shown..ready].chars().count() as f32;
        if waiting == 0. {
            self.credit = 0.;
            self.idle = true;
        } else {
            // O tempo parado não vira letras: o bloco que chega depois de uma
            // pausa também sai aos poucos.
            let elapsed = if std::mem::take(&mut self.idle) {
                0.
            } else {
                elapsed
            };
            let wanted = (waiting / CATCH_UP).max(SLOWEST);
            self.rate += (wanted - self.rate) * (1. - (-elapsed / STEADY).exp());
            self.credit += self.rate * elapsed;
            let start = self.shown;
            for word in words(&self.text[start..ready]) {
                let length = word.chars().count() as f32;
                if paced && self.credit < length {
                    break;
                }
                self.credit -= length;
                let end = self.shown + word.len();
                self.fresh.push((self.shown..end, now));
                self.shown = end;
            }
            self.credit = self.credit.max(0.);
        }
        self.shown < ready || !self.fresh.is_empty()
    }

    /// O texto à vista, sem o espaço do fim.
    fn visible(&mut self) -> SharedString {
        if self.visible_to != self.shown {
            let end = self.text[..self.shown].trim_end().len();
            // Inteiro, é o próprio texto do app: nenhuma letra copiada.
            self.visible = if end == self.text.len() {
                self.text.clone()
            } else {
                self.text[..end].to_string().into()
            };
            self.visible_to = self.shown;
        }
        self.visible.clone()
    }

    /// Mostra tudo, sem animar (movimento reduzido).
    fn settle(&mut self, text: &SharedString) {
        if self.text != *text {
            self.text = text.clone();
            self.visible_to = usize::MAX;
        }
        self.shown = text.len();
        self.fresh.clear();
    }
}

/// Até onde o texto pode sair: enquanto vem mais, a última palavra espera o
/// espaço que a fecha.
fn ready_end(text: &str, streaming: bool) -> usize {
    if !streaming {
        return text.len();
    }
    text.char_indices()
        .rev()
        // Chinês e japonês não têm espaço: ali cada letra é um lugar de parar.
        .find(|(_, c)| c.is_whitespace() || is_wide(*c))
        .map_or(0, |(ix, c)| ix + c.len_utf8())
}

pub(super) fn is_wide(c: char) -> bool {
    matches!(c, '\u{3000}'..='\u{9fff}' | '\u{ac00}'..='\u{d7af}' | '\u{f900}'..='\u{ff60}')
}

/// As palavras, cada uma com os espaços que vêm depois dela.
pub(super) fn words(text: &str) -> impl Iterator<Item = &str> {
    let mut rest = text;
    std::iter::from_fn(move || {
        if rest.is_empty() {
            return None;
        }
        let mut space = false;
        let end = rest
            .char_indices()
            .find_map(|(ix, c)| {
                let split = ix > 0 && ((space && !c.is_whitespace()) || is_wide(c));
                space |= c.is_whitespace();
                split.then_some(ix)
            })
            .unwrap_or(rest.len());
        let (word, tail) = rest.split_at(end);
        rest = tail;
        Some(word)
    })
}

impl RenderOnce for StreamingText {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let now = frame_now(window, cx);
        let reduce = cx.reduce_motion();
        let (text, streaming) = (self.text, self.streaming);
        let state = window.use_keyed_state((self.id.clone(), "writer"), cx, |_, _| {
            Writer::mounted(text.clone(), streaming, now)
        });
        let wants_caret = self.caret;
        let (visible, shown, fresh, moving, height, caret, caret_shown) =
            state.update(cx, |state, _| {
                let moving = if reduce {
                    state.settle(&text);
                    false
                } else {
                    state.advance(&text, streaming, self.paced, self.fade, now)
                };
                let writing = streaming || state.shown < text.len();
                let target = if wants_caret && writing { 1. } else { 0. };
                state.caret_shown.set_motion(target, now, reduce);
                (
                    state.visible(),
                    state.shown,
                    state.fresh.clone(),
                    moving || state.caret_shown.running(now),
                    state.height.clone(),
                    state.caret.clone(),
                    state.caret_shown.value(now),
                )
            });
        if moving {
            window.request_animation_frame();
        }

        let color = window.text_style().color;
        let end = visible.len();
        // Só o fim do texto ainda desbota: antes dele, a cor é a de sempre.
        let fresh: Vec<_> = fresh
            .into_iter()
            .map(|(range, at)| {
                let t = now.saturating_duration_since(at).as_secs_f32()
                    / self.fade.as_secs_f32().max(1e-3);
                (range, with_alpha(color, ease(t.min(1.))))
            })
            .collect();
        let first = fresh.first().map_or(usize::MAX, |(range, _)| range.start);
        let styled = TintedText::new(visible, move |ix| {
            if ix < first {
                return None;
            }
            let word = fresh.partition_point(|(range, _)| range.end <= ix);
            fresh.get(word).map(|(_, color)| *color)
        });
        let layout = styled.layout().clone();
        let key = self.id.clone();
        let written = div()
            .relative()
            .w_full()
            .min_w_0()
            // Prosa corrida: o cursor conta com isso.
            .text_left()
            .child(styled)
            .when(wants_caret, |this| {
                this.child(
                    canvas(
                        |_, _, _| {},
                        move |bounds, _, window, _| {
                            if caret_shown <= 0. {
                                return;
                            }
                            paint_caret(
                                &caret,
                                &layout,
                                end,
                                bounds,
                                (BOX, with_alpha(color, caret_shown)),
                                (now, reduce),
                                window,
                            );
                        },
                    )
                    .absolute()
                    .inset_0(),
                )
                // Sem palavra nenhuma o texto não tem altura.
                .min_h(window.line_height())
            });
        let live = streaming || moving;
        let (written, _) =
            smooth_height(&height, live, false, written.into_any_element(), window, cx);
        div()
            .id(self.id)
            .relative()
            .w_full()
            .min_w_0()
            .role(Role::Paragraph)
            // O leitor de tela lê o texto inteiro, não a palavra do momento.
            .aria_label(text.clone())
            .children(crate::probe::here(
                || crate::probe::key(&key, "text"),
                "streaming-text",
                crate::probe::square(),
                Some(shown as f32),
            ))
            .child(written)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(writer: &mut Writer, text: &str, streaming: bool, now: Instant) -> bool {
        writer.advance(&text.to_string().into(), streaming, true, FADE, now)
    }

    #[test]
    fn half_words_wait_and_the_end_releases_them() {
        assert_eq!(ready_end("one two thr", true), 8);
        assert_eq!(ready_end("one two thr", false), 11);
        assert_eq!(ready_end("one", true), 0);
        assert_eq!(ready_end("你好", true), "你好".len());
        let split: Vec<_> = words("one  two\nthree 你好").collect();
        assert_eq!(split, ["one  ", "two\n", "three ", "你", "好"]);
    }

    #[test]
    fn words_come_out_in_order_and_the_queue_drains() {
        let start = Instant::now();
        let text = "a long answer ".repeat(80);
        let mut writer = Writer::new("".into(), true, start);
        let mut seen = 0;
        for frame in 1..=200 {
            let now = start + Duration::from_millis(16 * frame);
            run(&mut writer, &text, true, now);
            assert!(writer.shown >= seen && text.is_char_boundary(writer.shown));
            seen = writer.shown;
        }
        assert_eq!(writer.shown, text.len());
        // Acabou de entrar tudo: nada mais pede quadro.
        assert!(!run(
            &mut writer,
            &text,
            false,
            start + Duration::from_secs(10)
        ));
    }

    #[test]
    fn a_pause_does_not_let_a_block_out_at_once() {
        let start = Instant::now();
        let mut writer = Writer::new("".into(), true, start);
        run(&mut writer, "", true, start);
        let later = start + Duration::from_secs(20);
        let block = "five words arrive all together ".repeat(4);
        run(&mut writer, &block, true, later);
        assert_eq!(writer.shown, 0);
        run(&mut writer, &block, true, later + Duration::from_millis(16));
        assert!(writer.shown < 20, "{}", writer.shown);
    }

    #[test]
    fn an_old_answer_is_there_at_once_and_a_new_one_starts_over() {
        let now = Instant::now();
        let mut writer = Writer::new("already here".into(), false, now);
        assert_eq!(writer.shown, 12);
        assert!(!run(&mut writer, "already here", false, now));
        run(&mut writer, "something else ", true, now);
        assert_eq!(writer.shown, 0);
        // Voltar a uma resposta no meio não a escreve de novo.
        let long = "word ".repeat(50);
        assert_eq!(
            Writer::mounted(long.clone().into(), true, now).shown,
            long.len()
        );
        assert_eq!(Writer::mounted("first words ".into(), true, now).shown, 0);
    }
}
