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
//!
//! Com trechos clicáveis, negrito ou blocos, quem desenha é o [`super::rich_text`];
//! o ritmo e a entrada são os mesmos.

use std::ops::Range;
use std::rc::Rc;
use std::time::{Duration, Instant};

use crate::kit::{
    AnyElement, App, Bounds, ClickEvent, ElementId, InteractiveElement as _, IntoElement,
    ParentElement as _, Pixels, Point, RenderOnce, Role, SharedString,
    StatefulInteractiveElement as _, Styled as _, Window, canvas, div, point,
    prelude::FluentBuilder as _, px,
};
use crate::style::{Transition, ease};
use crate::theme::{ActiveTheme as _, with_alpha};

use super::caret::{BOX, CaretHandle, paint_caret};
use super::matches::{self, Matches};
use super::motion::{HeightHandle, frame_now, smooth_height};
use super::rich_text::{
    self, Extras, Link, Marks, OnContext, OnLink, RichHandle, RichText, TextBlock, TextLinkStyle,
    Tip,
};
use super::text_selection::TextSelection;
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
    /// `None`: nada marcado, e o texto é um só do começo ao fim.
    marks: Option<Marks>,
    active: Option<Option<usize>>,
    on_link: Option<OnLink>,
    link_style: Option<Box<dyn Fn(usize) -> TextLinkStyle>>,
    on_context: Option<OnContext>,
    tip: Option<Tip>,
    selection: Option<(TextSelection, i64)>,
    matches: Matches,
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
            marks: None,
            active: None,
            on_link: None,
            link_style: None,
            on_context: None,
            tip: None,
            selection: None,
            matches: Matches::default(),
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

    /// Trechos do texto que são botões, no meio da frase, com o desenho do
    /// [`crate::Badge`] `Secondary`. Os intervalos são em bytes de `text`; `on_click`
    /// recebe a posição do trecho em `ranges`.
    ///
    /// Um trecho sai inteiro, com a pontuação encostada nele, e a linha não quebra no
    /// meio. **Enquanto ele chega, dê o intervalo até o fim do texto**: ele espera o
    /// resto. O que já saiu não pode virar trecho depois sem andar de lugar.
    ///
    /// Num texto que pode ter trechos, chame também quando ainda não há nenhum: sem
    /// isto, o texto é medido de outro jeito e poderia quebrar noutro lugar.
    pub fn links(
        mut self,
        ranges: impl IntoIterator<Item = Range<usize>>,
        on_click: impl Fn(usize, &ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        let links = ranges.into_iter().enumerate();
        self.marks.get_or_insert_default().links = links.map(|(ix, range)| (range, ix)).collect();
        self.on_link = Some(Rc::new(on_click));
        self
    }

    /// O desenho de cada trecho de [`Self::links`], pela posição dele: a etiqueta
    /// (padrão) ou letras sublinhadas. O sublinhado chega palavra por palavra, sem
    /// esperar o trecho inteiro.
    pub fn link_style(mut self, style: impl Fn(usize) -> TextLinkStyle + 'static) -> Self {
        self.link_style = Some(Box::new(style));
        self
    }

    /// A dica de um trecho, com o ponteiro parado nele: o endereço.
    pub fn link_tooltip(mut self, tip: impl Fn(usize) -> Option<SharedString> + 'static) -> Self {
        self.tip = Some(Rc::new(tip));
        self
    }

    /// Avisa, a cada aperto do botão direito, o trecho embaixo do ponteiro, antes de o
    /// menu em volta abrir. Fora dos trechos, `None`, também com o ponteiro longe do
    /// texto: guarde o que vier por último.
    pub fn on_context_menu(
        mut self,
        handler: impl Fn(Option<usize>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_context = Some(Rc::new(handler));
        self
    }

    /// Deixa selecionar o texto, junto com os outros do mesmo grupo. `order` é o lugar
    /// dele entre eles, e não pode mudar enquanto a conversa cresce: uma mensagem antiga
    /// que entra acima ganha um número menor. Os trechos continuam clicáveis; arrastar
    /// por cima deles seleciona. O texto é medido como o que tem [`Self::links`]: da
    /// esquerda para a direita.
    pub fn selectable(mut self, selection: &TextSelection, order: i64) -> Self {
        self.marks.get_or_insert_default();
        self.selection = Some((selection.clone(), order));
        self
    }

    /// Os trechos achados por uma busca, em bytes de `text`, com o fundo marcado.
    /// `current` é a posição, em `ranges`, do trecho de agora, que fica mais forte.
    /// Marcar não muda nem quebra o texto.
    pub fn matches(
        mut self,
        ranges: impl IntoIterator<Item = Range<usize>>,
        current: Option<usize>,
    ) -> Self {
        self.matches = Matches::new(ranges, current);
        self
    }

    /// O trecho de agora, pela posição dele em [`Self::links`]: o `Badge` `Default`.
    /// O leitor de tela ouve qual é.
    pub fn active_link(mut self, link: Option<usize>) -> Self {
        self.active = Some(link);
        self
    }

    /// Trechos em semibold, em bytes de `text`.
    pub fn strong(mut self, ranges: impl IntoIterator<Item = Range<usize>>) -> Self {
        self.marks.get_or_insert_default().strong = ranges.into_iter().collect();
        self
    }

    /// As linhas que são título ou item de lista, pelo byte em que começam. As outras
    /// são parágrafos.
    pub fn blocks(mut self, blocks: impl IntoIterator<Item = (usize, TextBlock)>) -> Self {
        self.marks.get_or_insert_default().blocks = blocks.into_iter().collect();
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
    rich: RichHandle,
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
            rich: RichHandle::default(),
        }
    }

    /// O primeiro quadro da peça. Um texto comprido que ainda chega já estava
    /// na tela antes (a pessoa rolou para longe, ou fechou e abriu o
    /// raciocínio): o que há aparece pronto, e só o que vier depois entra.
    fn mounted(text: SharedString, streaming: bool, links: Option<&[Link]>, now: Instant) -> Self {
        let shown = released(&text, 0, streaming, links);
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
        links: Option<&[Link]>,
        now: Instant,
    ) -> bool {
        if *text != self.text {
            // Outra resposta (gerar de novo): recomeça.
            if !text.starts_with(&self.text[..self.shown]) {
                let (height, rich) = (self.height.clone(), self.rich.clone());
                *self = Self::new(text.clone(), streaming, now);
                self.height = height;
                self.rich = rich;
            }
            // O que já está à vista não mudou: um pedaço de palavra não refaz a
            // cópia do texto inteiro.
            self.text = text.clone();
        }
        let elapsed = now.saturating_duration_since(self.last).as_secs_f32();
        self.last = now;
        self.fresh
            .retain(|(_, at)| now.saturating_duration_since(*at) < fade);

        let ready = released(&self.text, self.shown, streaming, links).max(self.shown);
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
            while self.shown < ready {
                let rest = &self.text[self.shown..ready];
                let word = match links {
                    Some(links) => {
                        let end = rich_text::unit_end(&self.text, self.shown, links);
                        &self.text[self.shown..end.min(ready)]
                    }
                    None => words(rest).next().unwrap_or(rest),
                };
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

    /// Mostra o que há, sem animar (movimento reduzido). Um trecho clicável que ainda
    /// chega espera do mesmo jeito: pela metade, ele mudaria de tamanho.
    fn settle(&mut self, text: &SharedString, streaming: bool, links: Option<&[Link]>) {
        if self.text != *text {
            if !text.starts_with(&self.text[..self.shown]) {
                self.shown = 0;
            }
            self.text = text.clone();
            self.visible_to = usize::MAX;
        }
        self.shown = match links {
            Some(_) => released(text, self.shown, streaming, links).max(self.shown),
            None => text.len(),
        };
        self.fresh.clear();
    }
}

/// Até onde o texto pode sair, sabendo que já saiu até `from`.
fn released(text: &str, from: usize, streaming: bool, links: Option<&[Link]>) -> usize {
    match links {
        Some(links) if streaming => rich_text::ready_end(text, from, links),
        _ => ready_end(text, streaming),
    }
}

/// Até onde o texto pode sair: enquanto vem mais, a última palavra espera o
/// espaço que a fecha.
fn ready_end(text: &str, streaming: bool) -> usize {
    if !streaming {
        return text.len();
    }
    let mut after = None;
    for (ix, c) in text.char_indices().rev() {
        if c.is_whitespace() {
            return ix + c.len_utf8();
        }
        // Chinês e japonês não têm espaço: ali o texto pode parar entre duas letras. A
        // última espera a seguinte, que pode ser a pontuação que desce com ela.
        if let Some((end, next)) = after
            && splits(c, next)
        {
            return end;
        }
        after = Some((ix, c));
    }
    0
}

/// A linha pode quebrar entre estas duas letras de um texto sem espaços: antes de um
/// ideograma ou do que abre um par, e nunca antes da pontuação, de um sinal que
/// continua a sílaba, nem depois do que abre.
pub(super) fn splits(before: char, c: char) -> bool {
    let opens = |c: char| "（「『【《〈〔［｛“‘([{".contains(c);
    let follows = |c: char| "ー々ぁぃぅぇぉっゃゅょゎァィゥェォッャュョヮヵヶ".contains(c);
    is_wide(c) && (opens(c) || c.is_alphanumeric() && !follows(c)) && !opens(before)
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
        let mut before = '\0';
        let end = rest
            .char_indices()
            .find_map(|(ix, c)| {
                let split = ix > 0 && ((space && !c.is_whitespace()) || splits(before, c));
                space |= c.is_whitespace();
                before = c;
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
        let marks = self.marks.map(|mut marks| {
            if let Some(style) = &self.link_style {
                let drawn = |(_, ix): &Link| style(*ix) == TextLinkStyle::Badge;
                (marks.links, marks.anchors) = marks.links.into_iter().partition(drawn);
            }
            marks.tidy(&text, streaming)
        });
        if let Some((selection, order)) = &self.selection {
            selection.mount(&self.id, *order, &text, window, cx);
        }
        let links = marks.as_ref().map(|marks| marks.links.as_slice());
        let state = window.use_keyed_state((self.id.clone(), "writer"), cx, |_, _| {
            Writer::mounted(text.clone(), streaming, links, now)
        });
        let wants_caret = self.caret;
        let (visible, shown, fresh, moving, height, caret, caret_shown, rich) =
            state.update(cx, |state, _| {
                let moving = if reduce {
                    state.settle(&text, streaming, links);
                    false
                } else {
                    state.advance(&text, streaming, self.paced, self.fade, links, now)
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
                    state.rich.clone(),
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
                (range, ease(t.min(1.)))
            })
            .collect();
        // Com blocos, o leitor de tela ouve um por vez, com o papel de cada um.
        let outlined = marks.as_ref().is_some_and(|marks| !marks.blocks.is_empty());
        let theme = *cx.theme();
        let mut spans = self.matches.colors(&visible, 0..visible.len(), &theme);
        type End = Box<dyn Fn(Bounds<Pixels>, Pixels) -> Option<Point<Pixels>>>;
        let (styled, caret_at): (AnyElement, End) = match marks {
            Some(marks) => {
                let layout = rich.clone();
                if let Some((selection, order)) = &self.selection {
                    let range = selection.range(*order, visible.len(), cx);
                    spans.push((range, crate::field::selection_color(&theme)));
                }
                let text = RichText {
                    id: self.id.clone(),
                    text: visible,
                    marks,
                    layout: rich,
                    fresh,
                    active: self.active,
                    on_link: self.on_link,
                    extras: Extras {
                        on_context: self.on_context,
                        tip: self.tip,
                        selection: self.selection,
                        spans,
                    },
                };
                let at = move |bounds: Bounds<Pixels>, line: Pixels| {
                    let (end, height) = layout.borrow().end()?;
                    // No meio da altura da linha, também na de um título.
                    Some(bounds.origin + end + point(px(0.), (height - line) / 2.))
                };
                (text.into_any_element(), Box::new(at))
            }
            None => {
                let first = fresh.first().map_or(usize::MAX, |(range, _)| range.start);
                let marked = visible.clone();
                let styled = TintedText::new(visible, move |ix| {
                    if ix < first {
                        return None;
                    }
                    let word = fresh.partition_point(|(range, _)| range.end <= ix);
                    fresh.get(word).map(|(_, shown)| with_alpha(color, *shown))
                });
                let layout = styled.layout().clone();
                let place = layout.clone();
                let at = move |_, _| layout.position_for_index(end).filter(|_| end > 0);
                if spans.is_empty() {
                    (styled.into_any_element(), Box::new(at))
                } else {
                    // Antes das letras, e pintado quando elas já têm lugar.
                    let paint = move |_, _, window: &mut Window, _: &mut App| {
                        matches::paint(&place, &marked, &spans, window)
                    };
                    let behind = canvas(|_, _, _| {}, paint).absolute().size_0();
                    let styled = div().child(behind).child(styled);
                    (styled.into_any_element(), Box::new(at))
                }
            }
        };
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
                                caret_at(bounds, window.line_height()),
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
            .role(if outlined {
                Role::Group
            } else {
                Role::Paragraph
            })
            // O leitor de tela lê o texto inteiro, não a palavra do momento.
            .when(!outlined, |this| this.aria_label(text.clone()))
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
        writer.advance(&text.to_string().into(), streaming, true, FADE, None, now)
    }

    #[test]
    fn half_words_wait_and_the_end_releases_them() {
        assert_eq!(ready_end("one two thr", true), 8);
        assert_eq!(ready_end("one two thr", false), 11);
        assert_eq!(ready_end("one", true), 0);
        // A última letra espera a pontuação que pode vir com ela.
        assert_eq!(ready_end("你好", true), "你".len());
        assert_eq!(ready_end("你好。", true), "你".len());
        assert_eq!(ready_end("你好。吗", true), "你好。".len());
        assert_eq!(ready_end("走（你", true), "走".len());
        let split: Vec<_> = words("one  two\nthree 你好").collect();
        assert_eq!(split, ["one  ", "two\n", "three ", "你", "好"]);
        let split: Vec<_> = words("你好。走「カード」吧").collect();
        assert_eq!(split, ["你", "好。", "走", "「カー", "ド」", "吧"]);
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
            Writer::mounted(long.clone().into(), true, None, now).shown,
            long.len()
        );
        assert_eq!(
            Writer::mounted("first words ".into(), true, None, now).shown,
            0
        );
    }
}
