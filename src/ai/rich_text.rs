//! O desenho do [`super::StreamingText`] com trechos clicáveis, negrito, títulos e
//! itens de lista. **Não existe no coss ui** (extensão, ver [`super`]).
//!
//! | Parte | Componente portado |
//! |---|---|
//! | trecho clicável | [`crate::Badge`] |
//! | letras | pintadas uma a uma, como no [`super::tinted_text`] |
//!
//! O GPUI não põe uma peça no meio de uma linha de texto. Aqui cada parágrafo é uma
//! linha só, comprida, com os lugares dos trechos já contados, e depois cortada na
//! largura que há. Os cortes só caem entre unidades ([`unit_end`]): a palavra, ou o
//! trecho com a pontuação encostada nele.
//!
//! Um parágrafo pronto não é medido de novo; do que cresce, só o último pedaço
//! ([`CHUNK`]). As letras vão da esquerda para a direita: árabe e hebraico não são
//! atendidos aqui.

use std::cell::RefCell;
use std::ops::Range;
use std::rc::Rc;
use std::sync::Arc;

use crate::badge::{Badge, BadgeSize, BadgeVariant};
use crate::kit::{
    AnyElement, App, AvailableSpace, Bounds, ClickEvent, Element, ElementId, Font, FontWeight,
    GlobalElementId, Hsla, InspectorElementId, InteractiveElement as _, IntoElement, LayoutId,
    LineLayout, ParentElement as _, Pixels, Point, Role, SharedString, Size,
    StatefulInteractiveElement as _, Style, Styled as _, TextRun, Window, div, point, px, size,
};
use crate::theme::with_alpha;
use unicode_segmentation::UnicodeSegmentation as _;

use super::streaming_text::splits;

/// O tamanho de um pedaço de texto medido de uma vez, em bytes.
const CHUNK: usize = 256;
/// O recuo de um item e o vão entre o marcador e o texto, para uma letra de 14 px
/// (`ps-6`, `gap-2`).
const INDENT: f32 = 24. / 14.;
const MARKER_GAP: f32 = 8. / 14.;

/// O que uma linha do texto é, quando não é um parágrafo.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TextBlock {
    /// Um título, de 1 (o maior) em diante.
    Heading(u8),
    /// Um item de lista. O marcador é desenhado, não faz parte do texto; a segunda
    /// linha do item alinha com o texto.
    Item {
        marker: SharedString,
        /// 0 é a lista de fora; 1, uma lista dentro dela.
        depth: u8,
    },
}

impl TextBlock {
    /// Um item com um ponto.
    pub fn bullet() -> Self {
        Self::Item {
            marker: "•".into(),
            depth: 0,
        }
    }

    /// Um item numerado.
    pub fn number(number: usize) -> Self {
        Self::Item {
            marker: format!("{number}.").into(),
            depth: 0,
        }
    }

    /// Quantas listas há em volta deste item.
    pub fn depth(mut self, level: u8) -> Self {
        if let Self::Item { depth, .. } = &mut self {
            *depth = level;
        }
        self
    }

    /// Quanto a letra cresce: `text-lg` e `text-base` em volta de um `text-sm`.
    fn scale(&self) -> f32 {
        match self {
            Self::Heading(0 | 1) => 18. / 14.,
            Self::Heading(2) => 16. / 14.,
            _ => 1.,
        }
    }
}

/// Um trecho clicável, com a posição dele na lista do app.
pub(super) type Link = (Range<usize>, usize);

/// O que o app marcou no texto, já arrumado: em ordem, dentro do texto e sem um por
/// cima do outro.
#[derive(Clone, Debug, Default)]
pub(super) struct Marks {
    pub links: Vec<Link>,
    pub strong: Vec<Range<usize>>,
    pub blocks: Vec<(usize, TextBlock)>,
}

impl Marks {
    /// `streaming`: um trecho que vai até o fim do texto ainda pode crescer.
    pub(super) fn tidy(mut self, text: &str, streaming: bool) -> Self {
        let inside = |range: &Range<usize>| {
            let at = |mut ix: usize| {
                ix = ix.min(text.len());
                while !text.is_char_boundary(ix) {
                    ix -= 1;
                }
                ix
            };
            at(range.start)..at(range.end.max(range.start))
        };
        for (range, _) in &mut self.links {
            *range = inside(range);
            let label = &text[range.clone()];
            let label = &label[..label.find('\n').unwrap_or(label.len())];
            range.end = range.start + label.len();
            // Num que ainda cresce, o espaço do fim é do meio dele. Nos outros não é
            // de ninguém: o texto à vista não o tem.
            if !streaming || range.end < text.len() {
                range.end = range.start + label.trim_end().len();
            }
            range.start = range.end - text[range.clone()].trim_start().len();
        }
        self.links.retain(|(range, _)| !range.is_empty());
        self.links.sort_by_key(|(range, _)| range.start);
        let mut last = 0;
        self.links.retain(|(range, _)| {
            let free = range.start >= last;
            if free {
                last = range.end;
            }
            free
        });
        for range in &mut self.strong {
            *range = inside(range);
        }
        self.strong.retain(|range| !range.is_empty());
        self.strong.sort_by_key(|range| range.start);
        self.strong.dedup_by(|next, before| {
            let joined = next.start <= before.end;
            if joined {
                before.end = before.end.max(next.end);
            }
            joined
        });
        // Um bloco vale para a linha em que o byte dele está. Um que ainda não chegou
        // espera.
        self.blocks.retain(|(at, _)| *at <= text.len());
        for (at, _) in &mut self.blocks {
            let from = inside(&(*at..*at)).start;
            *at = text[..from].rfind('\n').map_or(0, |ix| ix + 1);
        }
        self.blocks.sort_by_key(|(at, _)| *at);
        self.blocks.dedup_by_key(|(at, _)| *at);
        self
    }

    fn links_in(&self, range: Range<usize>) -> &[Link] {
        let from = self
            .links
            .partition_point(|(link, _)| link.start < range.start);
        let to = self
            .links
            .partition_point(|(link, _)| link.end <= range.end);
        &self.links[from..to.max(from)]
    }

    fn strong_in(&self, range: Range<usize>) -> impl Iterator<Item = Range<usize>> + '_ {
        let from = self.strong.partition_point(|part| part.end <= range.start);
        self.strong[from..]
            .iter()
            .take_while(move |part| part.start < range.end)
            .map(move |part| part.start.max(range.start)..part.end.min(range.end))
    }

    fn block_at(&self, start: usize) -> Option<&TextBlock> {
        let ix = self.blocks.binary_search_by_key(&start, |(at, _)| *at);
        ix.ok().map(|ix| &self.blocks[ix].1)
    }
}

/// O fim da unidade que começa em `start`: uma palavra com os espaços depois dela,
/// ou um trecho com o que encosta nele dos dois lados. Ela sai inteira, e a linha não
/// quebra dentro dela.
pub(super) fn unit_end(text: &str, start: usize, links: &[Link]) -> usize {
    let mut next = links.partition_point(|(link, _)| link.end <= start);
    let mut at = start;
    let mut before = '\0';
    while let Some(c) = text[at..].chars().next() {
        if let Some((link, _)) = links.get(next)
            && link.start <= at
        {
            at = link.end.min(text.len());
            next += 1;
            before = '\0';
            continue;
        }
        if c.is_whitespace() {
            let limit = links
                .get(next)
                .map_or(text.len(), |(link, _)| link.start.min(text.len()));
            let rest = &text[at..limit];
            return at + (rest.len() - rest.trim_start().len());
        }
        if at > start && splits(before, c) {
            return at;
        }
        before = c;
        at += c.len_utf8();
    }
    at
}

/// Até onde as unidades a partir de `from` já estão fechadas.
pub(super) fn ready_end(text: &str, from: usize, links: &[Link]) -> usize {
    let mut at = from;
    loop {
        let end = unit_end(text, at, links);
        if end == at {
            return at;
        }
        if end == text.len() {
            let growing = links.last().is_some_and(|(link, _)| link.end == end);
            // A pontuação que ainda pode vir encosta na última letra, também em chinês.
            let closed = text.ends_with(char::is_whitespace);
            return if closed && !growing { end } else { at };
        }
        at = end;
    }
}

/// O que muda a medida das letras.
#[derive(Clone, Debug, PartialEq)]
struct Look {
    font: Font,
    size: Pixels,
    line: Pixels,
    scale: f32,
}

impl Look {
    fn snap(&self, value: f32) -> f32 {
        (value * self.scale).round() / self.scale
    }

    /// `parts` são os pedaços em negrito, contados do começo de `text`.
    fn shape(
        &self,
        text: &str,
        size: Pixels,
        weight: FontWeight,
        parts: impl Iterator<Item = Range<usize>>,
        window: &Window,
    ) -> Arc<LineLayout> {
        let run = |len: usize, weight: FontWeight| TextRun {
            len,
            font: Font {
                weight,
                ..self.font.clone()
            },
            color: crate::kit::black(),
            background_color: None,
            underline: None,
            strikethrough: None,
        };
        let mut runs = Vec::new();
        let mut at = 0;
        for part in parts {
            if part.start > at {
                runs.push(run(part.start - at, weight));
            }
            runs.push(run(part.len(), FontWeight::SEMIBOLD));
            at = part.end;
        }
        if at < text.len() {
            runs.push(run(text.len() - at, weight));
        }
        window
            .text_system()
            .layout_line(SharedString::from(text.to_string()), size, &runs, None)
    }
}

/// Um pedaço de um parágrafo, no lugar dele na linha comprida.
struct Piece {
    range: Range<usize>,
    x: f32,
    width: f32,
    /// As letras; sem elas, é um trecho clicável.
    letters: Option<Arc<LineLayout>>,
    link: usize,
}

/// Uma linha à vista: os bytes dela e de onde a onde vai na linha comprida.
#[derive(Clone, Debug, PartialEq)]
struct Row {
    bytes: Range<usize>,
    left: f32,
    right: f32,
}

/// Um parágrafo, um título ou um item.
struct Line {
    range: Range<usize>,
    links: Vec<Link>,
    strong: Vec<Range<usize>>,
    block: Option<TextBlock>,
    marker: Option<Arc<LineLayout>>,
    /// Onde o texto começa.
    indent: f32,
    size: Pixels,
    height: f32,
    baseline: f32,
    pieces: Vec<Piece>,
    /// Onde a linha poderia ser cortada se uma unidade não coubesse: cada letra e
    /// cada trecho, com o lugar dele.
    stops: Vec<(usize, f32)>,
    width: f32,
    wrapped: Option<f32>,
    rows: Vec<Row>,
    top: f32,
}

impl Line {
    fn new(start: usize, block: Option<&TextBlock>, look: &Look, window: &Window) -> Self {
        let scale = block.map_or(1., TextBlock::scale);
        let size = look.size * scale;
        let height = match scale {
            1. => f32::from(look.line),
            scale => (f32::from(look.line) * scale).round(),
        };
        // A linha de base é a da fonte do texto, também com um emoji ou uma letra de
        // outra fonte no meio: quando ele chega, nada sobe nem desce.
        let sample = look.shape("0", size, look.font.weight, std::iter::empty(), window);
        let (ascent, descent) = (f32::from(sample.ascent), f32::from(sample.descent));
        let mut indent = 0.;
        let mut marker = None;
        if let Some(TextBlock::Item {
            marker: text,
            depth,
        }) = block
        {
            let em = f32::from(size);
            let letters = look.shape(text, size, look.font.weight, std::iter::empty(), window);
            let own = (em * INDENT).max(f32::from(letters.width) + em * MARKER_GAP);
            indent = look.snap(em * INDENT * f32::from(*depth) + own);
            marker = Some(letters);
        }
        Self {
            range: start..start,
            links: Vec::new(),
            strong: Vec::new(),
            block: block.cloned(),
            marker,
            indent,
            size,
            height,
            baseline: (height - ascent - descent) / 2. + ascent,
            pieces: Vec::new(),
            stops: Vec::new(),
            width: 0.,
            wrapped: None,
            rows: Vec::new(),
            top: 0.,
        }
    }

    fn is_heading(&self) -> bool {
        matches!(self.block, Some(TextBlock::Heading(_)))
    }

    /// As marcas dentro dela são as mesmas de quando foi medida.
    fn keeps(&self, marks: &Marks) -> bool {
        marks.block_at(self.range.start) == self.block.as_ref()
            && marks.links_in(self.range.clone()) == self.links
            && marks
                .strong_in(self.range.clone())
                .eq(self.strong.iter().cloned())
    }

    /// Cresce até `end`, medindo só o último pedaço, se o que veio antes dele não
    /// mudou.
    fn grow(&mut self, text: &str, end: usize, marks: &Marks, look: &Look, window: &Window) {
        let start = self.range.start;
        if self
            .pieces
            .last()
            .is_some_and(|last| last.letters.is_some())
        {
            self.pieces.pop();
        }
        let done = |line: &Self| line.pieces.last().map_or(start, |piece| piece.range.end);
        let from = done(self);
        let kept = start..from;
        let crossed = |(link, _): &&Link| link.start < from && link.end > from;
        let same = marks.links_in(kept.clone())
            == &self.links[..self.links.partition_point(|(link, _)| link.end <= from)]
            && !marks.links_in(start..end).iter().any(|link| crossed(&link))
            && marks.strong_in(kept).eq(self
                .strong
                .iter()
                .filter(|part| part.start < from)
                .map(|part| part.start..part.end.min(from)));
        if !same {
            self.pieces.clear();
        }
        let mut at = done(self);
        self.stops
            .truncate(self.stops.partition_point(|(byte, _)| *byte < at));
        let mut x = self.pieces.last().map_or(0., |piece| piece.x + piece.width);
        self.range.end = end;
        self.links = marks.links_in(start..end).to_vec();
        self.strong = marks.strong_in(start..end).collect();
        let weight = if self.is_heading() {
            FontWeight::SEMIBOLD
        } else {
            look.font.weight
        };
        while at < end {
            let next = self.links.partition_point(|(link, _)| link.end <= at);
            let next = self.links.get(next).cloned();
            if let Some((link, ix)) = next.clone().filter(|(link, _)| link.start <= at) {
                let width = link_width(&text[link.clone()], look, window);
                self.stops.push((at, x));
                self.pieces.push(Piece {
                    range: link.clone(),
                    x,
                    width,
                    letters: None,
                    link: ix,
                });
                x += width;
                at = link.end;
                continue;
            }
            let limit = next.map_or(end, |(link, _)| link.start);
            let mut to = at;
            while to < limit && to - at < CHUNK {
                to = unit_end(&text[..end], to, &self.links).min(limit);
            }
            // Uma palavra sem fim (um caminho, um código) também vai em pedaços: só os
            // que estão à vista são percorridos ao pintar.
            if to - at > 4 * CHUNK {
                let letters = text[at..to].grapheme_indices(true);
                let cut = letters.map(|(ix, _)| ix).find(|ix| *ix >= 4 * CHUNK);
                to = cut.map_or(to, |ix| at + ix);
            }
            let bold = marks
                .strong_in(at..to)
                .map(|part| part.start - at..part.end - at);
            let letters = look.shape(&text[at..to], self.size, weight, bold, window);
            for glyph in letters.runs.iter().flat_map(|run| run.glyphs.iter()) {
                let byte = at + glyph.index;
                if self.stops.last().is_none_or(|(last, _)| *last < byte) {
                    self.stops.push((byte, x + f32::from(glyph.position.x)));
                }
            }
            let width = f32::from(letters.width);
            self.pieces.push(Piece {
                range: at..to,
                x,
                width,
                letters: Some(letters),
                link: 0,
            });
            x += width;
            at = to;
        }
        self.width = x;
        self.wrapped = None;
    }

    fn x_at(&self, byte: usize) -> f32 {
        let ix = self.stops.partition_point(|(at, _)| *at < byte);
        self.stops.get(ix).map_or(self.width, |(_, x)| *x)
    }

    /// Corta a linha comprida em linhas de até `width`.
    fn wrap(&mut self, text: &str, width: f32) {
        if self.wrapped == Some(width) {
            return;
        }
        self.wrapped = Some(width);
        // Uma folga para as contas em ponto flutuante.
        let room = (width - self.indent).max(1.) + 0.01;
        let Range { start, end } = self.range;
        let mut rows = Vec::new();
        let (mut from, mut left, mut right) = (start, 0., 0.);
        let mut at = start;
        let mut unit = start;
        while at < end {
            // Uma unidade comprida tem muitos lugares de quebrar: o fim dela é
            // procurado uma vez só.
            if at >= unit {
                unit = unit_end(&text[..end], at, &self.links);
            }
            let to = self.break_after(text, at..unit);
            let words = text[at..to].trim_end().len();
            let (x, edge) = (self.x_at(at), self.x_at(at + words));
            // O espaço no fim da linha não conta, como no CSS.
            if edge - left > room && at > from {
                rows.push(Row {
                    bytes: from..at,
                    left,
                    right,
                });
                (from, left) = (at, x);
            }
            if edge - left > room {
                // Não cabe nem sozinha: quebra entre as letras.
                let first = self.stops.partition_point(|(byte, _)| *byte <= from);
                let last = self.stops.partition_point(|(byte, _)| *byte < at + words);
                for ix in first..last {
                    let (byte, x) = self.stops[ix];
                    let after = self.stops.get(ix + 1).map_or(edge, |(_, x)| x.min(edge));
                    if after - left > room {
                        rows.push(Row {
                            bytes: from..byte,
                            left,
                            right: x,
                        });
                        (from, left) = (byte, x);
                    }
                }
            }
            right = edge;
            at = to;
        }
        rows.push(Row {
            bytes: from..end,
            left,
            right,
        });
        self.rows = rows;
    }

    /// O próximo lugar em que a linha pode quebrar: o fim da unidade, ou depois de um
    /// hífen ou de uma barra dentro de uma palavra sem trecho.
    fn break_after(&self, text: &str, unit: Range<usize>) -> usize {
        let Range { start: at, end } = unit;
        let next = self.links.partition_point(|(link, _)| link.end <= at);
        if self
            .links
            .get(next)
            .is_some_and(|(link, _)| link.start < end)
        {
            return end;
        }
        let mut before = ['\0'; 2];
        for (ix, c) in text[at..end].char_indices() {
            if matches!(before[1], '-' | '–' | '—' | '/')
                && before[0].is_alphanumeric()
                && c.is_alphabetic()
            {
                return at + ix;
            }
            before = [before[1], c];
        }
        end
    }

    fn tall(&self) -> f32 {
        self.height * self.rows.len() as f32
    }

    fn row_of(&self, byte: usize) -> usize {
        let ix = self.rows.partition_point(|row| row.bytes.end <= byte);
        ix.min(self.rows.len().saturating_sub(1))
    }
}

/// A largura do [`Badge`] com este nome, em pixels inteiros da tela: a mesma antes e
/// depois de ele aparecer.
fn link_width(label: &str, look: &Look, window: &Window) -> f32 {
    let metrics = BadgeSize::Default.metrics();
    let letters = look.shape(
        label,
        px(metrics.text_size),
        FontWeight::MEDIUM,
        std::iter::empty(),
        window,
    );
    let text = (f32::from(letters.width) * look.scale).ceil() / look.scale;
    (text + 2. * (metrics.padding_x + 1.)).max(metrics.height)
}

/// O texto medido, guardado de um quadro para o outro.
#[derive(Default)]
pub(super) struct RichLayout {
    text: SharedString,
    look: Option<Look>,
    lines: Vec<Line>,
    /// O trecho com o foco no último quadro: ele continua montado fora da vista.
    focused: Option<usize>,
    /// Quantas vezes o texto foi trocado por outro.
    round: usize,
    /// Quantos parágrafos foram medidos (para os testes).
    #[cfg(test)]
    shaped: usize,
}

pub(super) type RichHandle = Rc<RefCell<RichLayout>>;

/// Um trecho que precisa de um botão neste quadro.
struct Place {
    range: Range<usize>,
    link: usize,
    bounds: Bounds<Pixels>,
}

impl RichLayout {
    fn update(&mut self, text: &SharedString, marks: &Marks, look: Look, window: &Window) {
        let replaced = !text.starts_with(self.text.as_ref());
        if replaced {
            self.round += 1;
            self.focused = None;
        }
        if self.look.as_ref() != Some(&look) || replaced {
            self.lines.clear();
            self.look = Some(look.clone());
        }
        let grew = text.len() != self.text.len();
        self.text = text.clone();
        let last = self.lines.len().saturating_sub(1);
        let keep = self.lines[..last]
            .iter()
            .position(|line| !line.keeps(marks))
            .unwrap_or(last);
        self.lines.truncate(keep + 1);
        if let Some(line) = self.lines.last()
            && keep == last
            && !grew
            && line.keeps(marks)
        {
            return;
        }
        // A última cresce; se o que ela é mudou, começa de novo.
        let open = self.lines.pop();
        let mut start = open.as_ref().map_or(0, |line| line.range.start);
        let mut open = open.filter(|line| marks.block_at(start) == line.block.as_ref());
        loop {
            let end = text[start..].find('\n').map_or(text.len(), |ix| start + ix);
            let mut line = open
                .take()
                .unwrap_or_else(|| Line::new(start, marks.block_at(start), &look, window));
            line.grow(text, end, marks, &look, window);
            #[cfg(test)]
            {
                self.shaped += 1;
            }
            self.lines.push(line);
            if end == text.len() {
                return;
            }
            start = end + 1;
        }
    }

    /// Quebra em `width` (`None`: sem quebrar) e devolve o tamanho.
    fn wrap(&mut self, width: Option<f32>) -> Size<Pixels> {
        let width = width.unwrap_or(f32::INFINITY);
        let (mut top, mut wide) = (0., 0f32);
        for line in &mut self.lines {
            line.wrap(&self.text, width);
            line.top = top;
            top += line.tall();
            let rows = line.rows.iter().map(|row| row.right - row.left);
            wide = wide.max(line.indent + rows.fold(0., f32::max));
        }
        let scale = self.look.as_ref().map_or(1., |look| look.scale);
        size(px((wide * scale).ceil() / scale), px(top))
    }

    /// Os parágrafos entre `from` e `to`, contados do alto do texto.
    fn between(&self, from: f32, to: f32) -> Range<usize> {
        let first = self
            .lines
            .partition_point(|line| line.top + line.tall() <= from);
        let last = self.lines.partition_point(|line| line.top < to);
        first..last.max(first)
    }

    /// Os trechos que ganham um botão. Fora da vista bastam os que o Tab alcança a
    /// seguir; com um leitor de tela, todos.
    fn places(&self, bounds: Bounds<Pixels>, clip: Bounds<Pixels>, all: bool) -> Vec<Place> {
        let mut lines: Vec<usize> = if all {
            (0..self.lines.len()).collect()
        } else {
            let page = f32::from(clip.size.height);
            let from = f32::from(clip.top() - bounds.top());
            let near = self.between(from - page, from + 2. * page);
            let has = |ix: &usize| !self.lines[*ix].links.is_empty();
            let count = self.lines.len();
            let focused = self.focused.map(|at| {
                let ix = self.lines.partition_point(|line| line.range.end <= at);
                ix.min(count.saturating_sub(1))
            });
            near.clone()
                .chain((0..count).find(has))
                .chain((0..near.start).rev().find(has))
                .chain((near.end..count).find(has))
                .chain((0..count).rev().find(has))
                .chain(focused)
                .chain(focused.and_then(|at| (0..at).rev().find(has)))
                .chain(focused.and_then(|at| (at + 1..count).find(has)))
                .collect()
        };
        lines.sort_unstable();
        lines.dedup();
        let tall = BadgeSize::Default.metrics().height;
        let snap = |value: f32| self.look.as_ref().map_or(value, |look| look.snap(value));
        let width = f32::from(bounds.size.width);
        lines
            .into_iter()
            .filter_map(|ix| self.lines.get(ix))
            .flat_map(|line| {
                let links = line.pieces.iter().filter(|piece| piece.letters.is_none());
                links.map(move |piece| {
                    let ix = line.row_of(piece.range.start);
                    let row = &line.rows[ix];
                    let x = line.indent + piece.x - row.left;
                    let y = line.top + line.height * ix as f32 + (line.height - tall) / 2.;
                    // Um nome mais largo que o texto inteiro é cortado na borda.
                    let wide = piece.width.min((width - x).max(tall));
                    Place {
                        range: piece.range.clone(),
                        link: piece.link,
                        bounds: Bounds::new(
                            point(
                                px(snap(f32::from(bounds.left()) + x)),
                                px(snap(f32::from(bounds.top()) + y)),
                            ),
                            size(px(wide), px(tall)),
                        ),
                    }
                })
            })
            .collect()
    }

    /// Depois da última letra, contado do canto do texto, com a altura da linha dela.
    pub(super) fn end(&self) -> Option<(Point<Pixels>, Pixels)> {
        let line = self.lines.last().filter(|_| !self.text.is_empty())?;
        let row = line.rows.last()?;
        let y = line.top + line.tall() - line.height;
        Some((
            point(px(line.indent + row.right - row.left), px(y)),
            px(line.height),
        ))
    }

    fn paint(
        &self,
        bounds: Bounds<Pixels>,
        color: Hsla,
        tint: impl Fn(usize) -> Option<f32>,
        window: &mut Window,
    ) {
        let clip = window.content_mask().bounds;
        let from = f32::from(clip.top() - bounds.top());
        let to = f32::from(clip.bottom() - bounds.top());
        for line in &self.lines[self.between(from, to)] {
            let row_at = |y: f32| ((y - line.top) / line.height).floor().max(0.) as usize;
            let last = row_at(to).min(line.rows.len().saturating_sub(1));
            if let Some(marker) = line.marker.as_ref().filter(|_| !line.range.is_empty()) {
                let gap = f32::from(line.size) * MARKER_GAP;
                let x = line.indent - gap - f32::from(marker.width);
                let at = bounds.origin + point(px(x), px(line.top + line.baseline));
                let shown = tint(line.range.start);
                paint_letters(marker, at, color, |_| Some(shown), window);
            }
            for ix in row_at(from)..=last {
                let row = &line.rows[ix];
                let y = line.top + line.height * ix as f32 + line.baseline;
                let first = line
                    .pieces
                    .partition_point(|piece| piece.range.end <= row.bytes.start);
                for piece in &line.pieces[first..] {
                    if piece.range.start >= row.bytes.end {
                        break;
                    }
                    let Some(letters) = &piece.letters else {
                        continue;
                    };
                    let x = line.indent + piece.x - row.left;
                    let at = bounds.origin + point(px(x), px(y));
                    let start = piece.range.start;
                    let shown = |glyph: usize| {
                        let byte = start + glyph;
                        row.bytes.contains(&byte).then(|| tint(byte))
                    };
                    paint_letters(letters, at, color, shown, window);
                }
            }
        }
    }
}

/// Pinta as letras a partir de `at`, na linha de base. `shown` diz quais, e quanto
/// cada uma já apareceu.
fn paint_letters(
    letters: &LineLayout,
    at: Point<Pixels>,
    color: Hsla,
    shown: impl Fn(usize) -> Option<Option<f32>>,
    window: &mut Window,
) {
    for run in &letters.runs {
        for glyph in run.glyphs.iter() {
            let Some(fade) = shown(glyph.index) else {
                continue;
            };
            let at = at + glyph.position;
            let painted = if !glyph.is_emoji {
                let color = fade.map_or(color, |fade| with_alpha(color, fade));
                window.paint_glyph(at, run.font_id, glyph.id, letters.font_size, color)
            } else if fade.is_none_or(|fade| fade >= color.a / 2.) {
                // O GPUI não desbota um emoji: ele entra no meio da entrada da palavra.
                window.paint_emoji(at, run.font_id, glyph.id, letters.font_size)
            } else {
                Ok(())
            };
            debug_assert!(painted.is_ok(), "{painted:?}");
        }
    }
}

pub(super) type OnLink = Rc<dyn Fn(usize, &ClickEvent, &mut Window, &mut App)>;

pub(super) struct RichText {
    pub id: ElementId,
    pub text: SharedString,
    pub marks: Marks,
    pub layout: RichHandle,
    /// Os trechos que ainda desbotam, em ordem, e quanto já apareceram.
    pub fresh: Vec<(Range<usize>, f32)>,
    /// `None`: o app não diz qual trecho é o de agora.
    pub active: Option<Option<usize>>,
    pub on_link: Option<OnLink>,
}

impl RichText {
    fn shown(&self, byte: usize) -> Option<f32> {
        if self.fresh.first().is_none_or(|(word, _)| byte < word.start) {
            return None;
        }
        let ix = self.fresh.partition_point(|(word, _)| word.end <= byte);
        self.fresh.get(ix).map(|(_, shown)| *shown)
    }

    fn link(&self, place: &Place) -> AnyElement {
        let label = self.text[place.range.clone()].trim_end().to_string();
        let Place {
            range,
            link,
            bounds,
        } = place;
        let (link, start) = (*link, range.start);
        let on = self.active.flatten() == Some(link);
        // Outro nome ou outro texto é outro botão: apertar um e soltar depois da troca
        // não aciona o que ficou no lugar dele.
        let round = self.layout.borrow().round;
        let name = SharedString::from(format!("link-{round}-{start}-{label}"));
        let mut badge = Badge::new((self.id.clone(), name))
            .variant(if on {
                BadgeVariant::Default
            } else {
                BadgeVariant::Secondary
            })
            .label(label)
            .w(bounds.size.width)
            .overflow_hidden();
        if self.active.is_some() {
            badge = badge.pressed(on);
        }
        if let Some(on_link) = self.on_link.clone() {
            badge = badge.on_click(move |event, window, cx| on_link(link, event, window, cx));
        }
        let key = crate::probe::key(&self.id, &format!("link-{start}"));
        div()
            .relative()
            .size_full()
            .opacity(self.shown(start).unwrap_or(1.))
            .child(badge)
            .children(crate::probe::here_interactive(
                move || key,
                "text-link",
                crate::probe::square(),
                Some(if on { 1. } else { 0. }),
            ))
            .into_any_element()
    }

    /// Para o leitor de tela: cada título, item e parágrafo no lugar dele.
    fn outline(&self, layout: &RichLayout, width: Pixels) -> Vec<(f32, Size<Pixels>, AnyElement)> {
        let node = |line: &Line, role: Role| {
            div()
                .id((self.id.clone(), format!("block-{}", line.range.start)))
                .role(role)
                .aria_label(self.text[line.range.clone()].to_string())
        };
        let written = |line: &&Line| !line.range.is_empty();
        let mut lines = layout.lines.iter().filter(written).peekable();
        let mut outline = Vec::new();
        while let Some(line) = lines.next() {
            let mut bottom = line.top + line.tall();
            let element = match &line.block {
                Some(TextBlock::Heading(level)) => {
                    node(line, Role::Heading).aria_level((*level).max(1).into())
                }
                Some(TextBlock::Item { .. }) => {
                    let item = |line: &Line| {
                        node(line, Role::ListItem)
                            .w_full()
                            .h(px(line.tall()))
                            .absolute()
                            .left_0()
                    };
                    let top = line.top;
                    let mut list = div()
                        .id((self.id.clone(), format!("list-{}", line.range.start)))
                        .role(Role::List)
                        .relative()
                        .child(item(line).top_0());
                    while let Some(next) =
                        lines.next_if(|line| matches!(line.block, Some(TextBlock::Item { .. })))
                    {
                        bottom = next.top + next.tall();
                        list = list.child(item(next).top(px(next.top - top)));
                    }
                    list
                }
                None => node(line, Role::Paragraph),
            };
            outline.push((
                line.top,
                size(width, px(bottom - line.top)),
                element.size_full().into_any_element(),
            ));
        }
        outline
    }
}

impl Element for RichText {
    type RequestLayoutState = ();
    type PrepaintState = Vec<AnyElement>;

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        _: &mut App,
    ) -> (LayoutId, ()) {
        let style = window.text_style();
        let rem = window.rem_size();
        let look = Look {
            font: style.font(),
            size: style.font_size.to_pixels(rem),
            line: style.line_height_in_pixels(rem),
            scale: window.scale_factor(),
        };
        self.layout
            .borrow_mut()
            .update(&self.text, &self.marks, look, window);
        let layout = self.layout.clone();
        let id = window.request_measured_layout(Style::default(), move |known, free, _, _| {
            let width = known.width.or(match free.width {
                AvailableSpace::Definite(width) => Some(width),
                _ => None,
            });
            layout.borrow_mut().wrap(width.map(f32::from))
        });
        (id, ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) -> Vec<AnyElement> {
        let clip = window.content_mask().bounds;
        let reader = window.is_a11y_active();
        let (places, outline) = {
            let mut layout = self.layout.borrow_mut();
            layout.wrap(Some(f32::from(bounds.size.width)));
            let outline = if reader && !self.marks.blocks.is_empty() {
                self.outline(&layout, bounds.size.width)
            } else {
                Vec::new()
            };
            (layout.places(bounds, clip, reader), outline)
        };
        let mut children = Vec::new();
        for (top, size, mut element) in outline {
            let origin = bounds.origin + point(px(0.), px(top));
            element.prepaint_as_root(origin, size.map(AvailableSpace::Definite), window, cx);
            children.push(element);
        }
        let mut focused = None;
        for place in &places {
            let mut element = self.link(place);
            let space = place.bounds.size.map(AvailableSpace::Definite);
            if element
                .prepaint_as_root(place.bounds.origin, space, window, cx)
                .is_some()
            {
                focused = Some(place.range.start);
            }
            children.push(element);
        }
        let before = std::mem::replace(&mut self.layout.borrow_mut().focused, focused);
        // O Tab chegou a um fora da vista: a lista em volta anda até ele.
        if let Some(place) = places
            .iter()
            .find(|place| before != focused && Some(place.range.start) == focused)
            .filter(|place| place.bounds.intersect(&clip) != place.bounds)
        {
            window.request_autoscroll(place.bounds);
        }
        children
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        children: &mut Vec<AnyElement>,
        window: &mut Window,
        cx: &mut App,
    ) {
        let color = window.text_style().color;
        window.paint_layer(|window| {
            self.layout
                .borrow()
                .paint(bounds, color, |byte| self.shown(byte), window);
        });
        for child in children {
            child.paint(window, cx);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn links(text: &str, names: &[&str]) -> Vec<Link> {
        let marks = Marks {
            links: names
                .iter()
                .enumerate()
                .map(|(ix, name)| {
                    let at = text.find(name).unwrap();
                    (at..at + name.len(), ix)
                })
                .collect(),
            ..Marks::default()
        };
        marks.tidy(text, true).links
    }

    fn units<'a>(text: &'a str, links: &[Link]) -> Vec<&'a str> {
        let mut at = 0;
        std::iter::from_fn(|| {
            let end = unit_end(text, at, links);
            let unit = &text[at..end];
            at = end;
            (!unit.is_empty()).then_some(unit)
        })
        .collect()
    }

    #[test]
    fn a_link_leaves_whole_with_the_marks_around_it() {
        let text = "After (12. Nf3 d5), play\n1. e4! now";
        let marked = links(text, &["12. Nf3", "d5", "1. e4"]);
        assert_eq!(
            units(text, &marked),
            ["After ", "(12. Nf3 ", "d5), ", "play\n", "1. e4! ", "now"]
        );
        // Sem trechos, são as palavras de sempre; a pontuação chinesa não começa linha.
        assert_eq!(
            units("one  two\n你好。吗", &[]),
            ["one  ", "two\n", "你", "好。", "吗"]
        );
        let text = "走（1. e4）吧";
        assert_eq!(
            units(text, &links(text, &["1. e4"])),
            ["走", "（1. e4）", "吧"]
        );
    }

    #[test]
    fn a_link_that_is_still_arriving_waits() {
        // O espaço é do meio do trecho, que vai até o fim do que chegou.
        for text in ["Try 1. ", "Try 1. e", "Try 1. e4", "Try 1. e4!"] {
            let marks = Marks {
                links: vec![(4..text.len().min(9), 0)],
                ..Marks::default()
            };
            let marked = marks.tidy(text, true).links;
            assert_eq!(ready_end(text, 0, &marked), 4, "{text}");
        }
        let text = "Try 1. e4! ";
        assert_eq!(ready_end(text, 0, &links(text, &["1. e4"])), text.len());
    }

    #[test]
    fn marks_out_of_place_are_put_in_order() {
        let text = "héllo wörld\nline";
        let marks = Marks {
            links: vec![(7..999, 0), (0..2, 1), (3..8, 2), (5..5, 3), (900..950, 4)],
            strong: vec![(8..10), (0..3), (2..6), (40..50)],
            blocks: vec![(15, TextBlock::bullet()), (99, TextBlock::bullet())],
        }
        .tidy(text, false);
        // Um trecho não passa da linha, um intervalo no meio de uma letra recua, e dos
        // que se cruzam fica o primeiro.
        assert_eq!(marks.links, [(0..1, 1), (3..8, 2)]);
        assert_eq!(marks.strong, [0..6, 8..10]);
        assert_eq!(marks.blocks.len(), 1);
        assert_eq!(marks.blocks[0].0, text.find("line").unwrap());
    }
}
