//! O desenho do [`super::StreamingText`] com trechos clicáveis, negrito, títulos e
//! itens de lista. **Não existe no coss ui** (extensão, ver [`super`]).
//!
//! | Parte | Componente portado |
//! |---|---|
//! | trecho clicável | [`crate::Badge`], ou o `Link` do GPUI Kit por cima das letras |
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
    AnyElement, App, AvailableSpace, Bounds, ClickEvent, CursorStyle, DispatchPhase, Element,
    ElementId, Font, FontWeight, GlobalElementId, Hitbox, HitboxBehavior, Hsla, InspectorElementId,
    InteractiveElement as _, IntoElement, LayoutId, LineLayout, MouseButton, MouseDownEvent,
    ParentElement as _, Pixels, Point, Role, SharedString, Size, StatefulInteractiveElement as _,
    Style, Styled as _, TextRun, UnderlineStyle, Window, div, fill, point,
    prelude::FluentBuilder as _, px, size,
};
use crate::theme::{ActiveTheme as _, Theme, over, radius, with_alpha};
use crate::tooltip::Tooltip;
use unicode_segmentation::UnicodeSegmentation as _;

use super::streaming_text::splits;
use super::text_selection::TextSelection;
use crate::chat::grapheme_floor;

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

/// O desenho de um trecho clicável do [`super::StreamingText`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TextLinkStyle {
    /// Uma etiqueta ([`crate::Badge`]): sai inteira, e a linha não quebra dentro dela.
    #[default]
    Badge,
    /// As letras do próprio texto, na cor de um link e sublinhadas. A linha pode
    /// quebrar no meio.
    Underline,
}

/// Um trecho clicável, com a posição dele na lista do app.
pub(super) type Link = (Range<usize>, usize);

/// O que o app marcou no texto, já arrumado: em ordem, dentro do texto e sem um por
/// cima do outro.
#[derive(Clone, Debug, Default)]
pub(super) struct Marks {
    /// Os que são etiquetas.
    pub links: Vec<Link>,
    /// Os que são letras do texto: não mudam a medida dele.
    pub anchors: Vec<Link>,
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
        for (range, _) in self.links.iter_mut().chain(&mut self.anchors) {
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
        let apart = |links: &mut Vec<Link>| {
            links.retain(|(range, _)| !range.is_empty());
            links.sort_by_key(|(range, _)| range.start);
            let mut last = 0;
            links.retain(|(range, _)| {
                let free = range.start >= last;
                if free {
                    last = range.end;
                }
                free
            });
        };
        apart(&mut self.links);
        let links = &self.links;
        self.anchors
            .retain(|(range, _)| touching(links, range.clone()).is_empty());
        apart(&mut self.anchors);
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

    /// Os trechos de letras que tocam em `range`.
    fn anchors_in(&self, range: Range<usize>) -> &[Link] {
        touching(&self.anchors, range)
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

fn touching(links: &[Link], range: Range<usize>) -> &[Link] {
    let from = links.partition_point(|(link, _)| link.end <= range.start);
    let to = links.partition_point(|(link, _)| link.start < range.end);
    &links[from..to.max(from)]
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
    /// A altura das letras: do alto da mais alta ao pé da mais baixa.
    letters: f32,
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
            letters: ascent + descent,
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
    /// O trecho de letras embaixo do ponteiro, e em qual pedaço dele.
    hovered: Option<(usize, usize)>,
    /// Quantas vezes o texto foi trocado por outro.
    round: usize,
    /// Quantos parágrafos foram medidos (para os testes).
    #[cfg(test)]
    shaped: usize,
}

pub(super) type RichHandle = Rc<RefCell<RichLayout>>;

/// Um trecho que precisa de um botão neste quadro.
#[derive(Clone)]
struct Place {
    range: Range<usize>,
    link: usize,
    bounds: Bounds<Pixels>,
    style: TextLinkStyle,
    /// Um trecho de letras que quebra tem um pedaço por linha.
    part: usize,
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
    fn places(
        &self,
        marks: &Marks,
        bounds: Bounds<Pixels>,
        clip: Bounds<Pixels>,
        all: bool,
    ) -> Vec<Place> {
        let mut lines: Vec<usize> = if all {
            (0..self.lines.len()).collect()
        } else {
            let page = f32::from(clip.size.height);
            let from = f32::from(clip.top() - bounds.top());
            let near = self.between(from - page, from + 2. * page);
            let has = |ix: &usize| {
                let line = &self.lines[*ix];
                !line.links.is_empty() || !marks.anchors_in(line.range.clone()).is_empty()
            };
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
        let mut places = Vec::new();
        for line in lines.into_iter().filter_map(|ix| self.lines.get(ix)) {
            for (range, link) in marks.anchors_in(line.range.clone()) {
                let rects = self.rects(range, f32::NEG_INFINITY, f32::INFINITY);
                for (part, rect) in rects.into_iter().enumerate() {
                    let y = f32::from(rect.top()) + (line.height - line.letters) / 2.;
                    places.push(Place {
                        range: range.start..range.end.min(line.range.end),
                        link: *link,
                        bounds: Bounds::new(
                            bounds.origin + point(rect.left(), px(y)),
                            size(rect.size.width, px(line.letters)),
                        ),
                        style: TextLinkStyle::Underline,
                        part,
                    });
                }
            }
            places.extend({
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
                        style: TextLinkStyle::Badge,
                        part: 0,
                    }
                })
            });
        }
        // O Tab segue a ordem do texto.
        places.sort_by_key(|place| (place.range.start, place.part));
        places
    }

    /// Os retângulos das letras de `range`, um por linha, contados do canto do texto.
    /// Só os das linhas entre `from` e `to`.
    pub(super) fn rects(&self, range: &Range<usize>, from: f32, to: f32) -> Vec<Bounds<Pixels>> {
        let mut out = Vec::new();
        for line in &self.lines[self.between(from, to)] {
            if line.range.end <= range.start {
                continue;
            }
            if line.range.start >= range.end {
                break;
            }
            let row_at = |y: f32| ((y - line.top) / line.height).floor().max(0.) as usize;
            let first = line
                .rows
                .partition_point(|row| row.bytes.end <= range.start);
            for ix in first.max(row_at(from))..line.rows.len() {
                let row = &line.rows[ix];
                let y = line.top + line.height * ix as f32;
                if row.bytes.start >= range.end || y >= to {
                    break;
                }
                let start = line.x_at(range.start.max(row.bytes.start));
                // O espaço em que a linha quebrou não aparece.
                let end = line.x_at(range.end.min(row.bytes.end)).min(row.right);
                if end > start {
                    out.push(Bounds::new(
                        point(px(line.indent + start - row.left), px(y)),
                        size(px(end - start), px(line.height)),
                    ));
                }
            }
        }
        out
    }

    /// O byte em `at`, contado do canto do texto: o lugar entre duas letras mais perto
    /// (`nearest`), ou o começo da letra embaixo. Fora do texto, vale a borda dele.
    pub(super) fn index_at(&self, at: Point<Pixels>, nearest: bool) -> usize {
        let (x, y) = (f32::from(at.x), f32::from(at.y));
        let line = self
            .lines
            .partition_point(|line| line.top + line.tall() <= y)
            .min(self.lines.len().saturating_sub(1));
        let Some(line) = self.lines.get(line) else {
            return 0;
        };
        let row = ((y - line.top) / line.height).max(0.) as usize;
        let Some(row) = line.rows.get(row.min(line.rows.len().saturating_sub(1))) else {
            return line.range.start;
        };
        let letters = &self.text[row.bytes.clone()];
        let last = row.bytes.start + letters.trim_end().len();
        let x = x - line.indent + row.left;
        let from = line.stops.partition_point(|(at, _)| *at < row.bytes.start);
        let to = line.stops.partition_point(|(at, _)| *at < last);
        let stops = &line.stops[from..to.max(from)];
        let after = stops.partition_point(|(_, left)| *left <= x);
        let Some((start, left)) = after.checked_sub(1).map(|ix| stops[ix]) else {
            return row.bytes.start;
        };
        let (end, right) = stops.get(after).copied().unwrap_or((last, row.right));
        let ix = if nearest && x > (left + right) / 2. {
            end
        } else {
            start
        };
        // Um emoji feito de vários não se corta.
        row.bytes.start + grapheme_floor(letters, ix - row.bytes.start)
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
        ink: impl Fn(usize) -> Option<Hsla>,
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
                paint_letters(marker, at, color, |_| Some((shown, None)), window);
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
                        row.bytes.contains(&byte).then(|| (tint(byte), ink(byte)))
                    };
                    paint_letters(letters, at, color, shown, window);
                }
            }
        }
    }
}

/// Pinta as letras a partir de `at`, na linha de base. `shown` diz quais, quanto cada
/// uma já apareceu e a cor dela, se não for a do texto.
fn paint_letters(
    letters: &LineLayout,
    at: Point<Pixels>,
    color: Hsla,
    shown: impl Fn(usize) -> Option<(Option<f32>, Option<Hsla>)>,
    window: &mut Window,
) {
    for run in &letters.runs {
        for glyph in run.glyphs.iter() {
            let Some((fade, ink)) = shown(glyph.index) else {
                continue;
            };
            let at = at + glyph.position;
            let painted = if !glyph.is_emoji {
                let color = ink.unwrap_or(color);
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
pub(super) type OnContext = Rc<dyn Fn(Option<usize>, &mut Window, &mut App)>;
pub(super) type Tip = Rc<dyn Fn(usize) -> Option<SharedString>>;

/// O que o app liga nos trechos e no texto, além do clique.
#[derive(Default)]
pub(super) struct Extras {
    pub on_context: Option<OnContext>,
    pub tip: Option<Tip>,
    /// O grupo de seleção e o lugar deste texto nele.
    pub selection: Option<(TextSelection, i64)>,
    /// Os fundos atrás das letras, em ordem: a busca e a seleção.
    pub spans: Vec<(Range<usize>, Hsla)>,
}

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
    pub extras: Extras,
}

/// O que o [`RichText`] guarda entre preparar e pintar.
pub(super) struct Ready {
    children: Vec<AnyElement>,
    places: Vec<Place>,
    hitbox: Option<Hitbox>,
}

impl RichText {
    fn shown(&self, byte: usize) -> Option<f32> {
        if self.fresh.first().is_none_or(|(word, _)| byte < word.start) {
            return None;
        }
        let ix = self.fresh.partition_point(|(word, _)| word.end <= byte);
        self.fresh.get(ix).map(|(_, shown)| *shown)
    }

    /// O clique num trecho, sem o de quem arrastou por cima dele.
    fn click(&self, link: usize) -> impl Fn(&ClickEvent, &mut Window, &mut App) + 'static {
        let on_link = self.on_link.clone();
        let selection = self.extras.selection.clone();
        move |event, window, cx| {
            let dragged = selection
                .as_ref()
                .is_some_and(|(selection, _)| selection.was_dragged(cx));
            if dragged && matches!(event, ClickEvent::Mouse(_)) {
                return;
            }
            if let Some(on_link) = &on_link {
                on_link(link, event, window, cx);
            }
        }
    }

    /// Um pedaço de um trecho de letras: elas são pintadas com o texto, e por cima vai
    /// só o que recebe o ponteiro e o foco.
    fn anchor(&self, place: &Place, window: &Window, cx: &App) -> AnyElement {
        let theme = cx.theme();
        let start = place.range.start;
        let layout = self.layout.borrow();
        let id = SharedString::from(format!("anchor-{}-{start}-{}", layout.round, place.part));
        let first = place.part == 0;
        let ringed = !first && layout.focused == Some(start) && window.last_input_was_keyboard();
        let theme = *theme;
        let (rich, view) = (self.layout.clone(), window.current_view());
        let here = (start, place.part);
        crate::kit::base::Link::new((self.id.clone(), id))
            .size_full()
            .rounded(px(radius::SM))
            .cursor_pointer()
            .tab_stop(first)
            .when(first, |this| {
                this.accessibility_label(self.text[place.range.clone()].trim_end().to_string())
            })
            .map(|this| crate::style::focus_visible_ring(this, &theme))
            .when(ringed, |this| crate::style::ringed(this, &theme))
            .on_hover(move |over, _, cx| {
                let hovered = &mut rich.borrow_mut().hovered;
                if *over {
                    *hovered = Some(here);
                } else if *hovered == Some(here) {
                    *hovered = None;
                }
                cx.notify(view);
            })
            .on_activate(self.click(place.link))
            .into_any_element()
    }

    fn link(&self, place: &Place, window: &Window, cx: &App) -> AnyElement {
        let element = match place.style {
            TextLinkStyle::Badge => self.badge(place, cx.theme()),
            TextLinkStyle::Underline => self.anchor(place, window, cx),
        };
        let start = place.range.start;
        let tip = self.extras.tip.as_ref().and_then(|tip| tip(place.link));
        let id = SharedString::from(format!("tip-{start}-{}", place.part));
        let sized = |element: AnyElement| {
            div()
                .w(place.bounds.size.width)
                .h(place.bounds.size.height)
                .child(element)
        };
        let element = match tip {
            Some(tip) => Tooltip::new((self.id.clone(), id), sized(element))
                .content(tip)
                .into_any_element(),
            None => element,
        };
        let on = self.active.flatten() == Some(place.link);
        let part = match place.part {
            0 => format!("link-{start}"),
            part => format!("link-{start}-{part}"),
        };
        let key = crate::probe::key(&self.id, &part);
        div()
            .relative()
            .size_full()
            .opacity(self.shown(start).unwrap_or(1.))
            .child(element)
            .children(crate::probe::here_interactive(
                move || key,
                "text-link",
                crate::probe::square(),
                Some(if on { 1. } else { 0. }),
            ))
            .into_any_element()
    }

    /// O sublinhado de um trecho de letras: acompanha a entrada de cada palavra.
    fn underline(&self, place: &Place, bounds: Bounds<Pixels>, color: Hsla, window: &mut Window) {
        let layout = self.layout.borrow();
        let mut at = place.range.start;
        while at < place.range.end {
            let next = self.fresh.partition_point(|(word, _)| word.end <= at);
            let (to, shown) = match self.fresh.get(next) {
                Some((word, shown)) if word.start <= at => (word.end, *shown),
                Some((word, _)) => (word.start, 1.),
                None => (place.range.end, 1.),
            };
            let to = to.min(place.range.end);
            for rect in layout.rects(&(at..to), f32::NEG_INFINITY, f32::INFINITY) {
                let line = layout.lines.partition_point(|line| line.range.end < at);
                let Some(line) = layout.lines.get(line) else {
                    continue;
                };
                // `underline-offset-4` do coss: 4 px abaixo da linha de base.
                let origin = bounds.origin + rect.origin + point(px(0.), px(line.baseline + 4.));
                window.paint_underline(
                    origin,
                    rect.size.width,
                    &UnderlineStyle {
                        thickness: px(1.),
                        color: Some(with_alpha(color, shown)),
                        wavy: false,
                    },
                );
            }
            at = to;
        }
    }

    fn badge(&self, place: &Place, theme: &Theme) -> AnyElement {
        let label = self.text[place.range.clone()].trim_end().to_string();
        let Place {
            range,
            link,
            bounds,
            ..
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
        // O marca-texto e a seleção entram no fundo da etiqueta, atrás das letras.
        let marked = |(part, _): &&(Range<usize>, Hsla)| {
            part.start < range.end && part.end > range.start && !part.is_empty()
        };
        let own = if on { theme.primary } else { theme.secondary };
        let ground = self.extras.spans.iter().filter(marked);
        if let Some(ground) = ground.fold(None, |ground, (_, color)| {
            Some(over(*color, ground.unwrap_or(own)))
        }) {
            badge = badge.bg(ground);
        }
        if self.on_link.is_some() {
            badge = badge.on_click(self.click(link));
        }
        badge.into_any_element()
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
    type PrepaintState = Ready;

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
    ) -> Ready {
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
            (layout.places(&self.marks, bounds, clip, reader), outline)
        };
        let extras = &self.extras;
        let hitbox = (extras.selection.is_some() || extras.on_context.is_some())
            .then(|| window.insert_hitbox(bounds, HitboxBehavior::Normal));
        if let Some(((selection, order), hitbox)) = extras.selection.as_ref().zip(hitbox.as_ref()) {
            selection.place(*order, bounds, hitbox, &self.layout, window, cx);
        }
        let mut children = Vec::new();
        for (top, size, mut element) in outline {
            let origin = bounds.origin + point(px(0.), px(top));
            element.prepaint_as_root(origin, size.map(AvailableSpace::Definite), window, cx);
            children.push(element);
        }
        let mut focused = None;
        for place in &places {
            // O leitor de tela ouve o trecho inteiro uma vez só.
            if reader && place.part > 0 {
                continue;
            }
            let mut element = self.link(place, window, cx);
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
        Ready {
            children,
            places,
            hitbox,
        }
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        ready: &mut Ready,
        window: &mut Window,
        cx: &mut App,
    ) {
        let color = window.text_style().color;
        let link = cx.theme().info_foreground;
        let hovered = self.layout.borrow().hovered.map(|(start, _)| start);
        // Embaixo do ponteiro, o sublinhado fica cheio.
        let line = |start: usize| {
            if hovered == Some(start) {
                link
            } else {
                with_alpha(link, 0.4)
            }
        };
        let clip = window.content_mask().bounds;
        let from = f32::from(clip.top() - bounds.top());
        let to = f32::from(clip.bottom() - bounds.top());
        window.paint_layer(|window| {
            for (range, color) in &self.extras.spans {
                for rect in self.layout.borrow().rects(range, from, to) {
                    let rect = Bounds::new(bounds.origin + rect.origin, rect.size);
                    window.paint_quad(fill(rect, *color));
                }
            }
        });
        let ink = |byte: usize| {
            (!self.marks.anchors.is_empty() && !self.marks.anchors_in(byte..byte + 1).is_empty())
                .then_some(link)
        };
        window.paint_layer(|window| {
            let shown = |byte| self.shown(byte);
            self.layout
                .borrow()
                .paint(bounds, color, shown, ink, window);
        });
        let anchors = |place: &&Place| place.style == TextLinkStyle::Underline && place.part == 0;
        for place in ready.places.iter().filter(anchors) {
            self.underline(place, bounds, line(place.range.start), window);
        }
        if let Some(hitbox) = &ready.hitbox {
            if self.extras.selection.is_some() {
                window.set_cursor_style(CursorStyle::IBeam, hitbox);
            }
            if let Some(on_context) = self.extras.on_context.clone() {
                context_target(on_context, hitbox.clone(), ready.places.clone(), window);
            }
        }
        for child in &mut ready.children {
            child.paint(window, cx);
        }
    }
}

/// Avisa, a cada aperto do botão direito, o trecho embaixo do ponteiro, antes de o menu
/// em volta abrir. Fora dos trechos, `None`: o alvo que o app guarda nunca é o de um
/// clique anterior. Os `None` vão na captura, para o texto do trecho falar por último.
fn context_target(on_context: OnContext, hitbox: Hitbox, places: Vec<Place>, window: &mut Window) {
    window.on_mouse_event(move |event: &MouseDownEvent, phase, window, cx| {
        if event.button != MouseButton::Right {
            return;
        }
        match phase {
            DispatchPhase::Capture => on_context(None, window, cx),
            DispatchPhase::Bubble if hitbox.is_hovered(window) => {
                let place = places
                    .iter()
                    .find(|place| place.bounds.contains(&event.position));
                if let Some(place) = place {
                    on_context(Some(place.link), window, cx);
                }
            }
            DispatchPhase::Bubble => {}
        }
    });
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
            // Um por cima de uma etiqueta não vale.
            anchors: vec![(4..12, 5), (9..12, 6)],
        }
        .tidy(text, false);
        // Um trecho não passa da linha, um intervalo no meio de uma letra recua, e dos
        // que se cruzam fica o primeiro.
        assert_eq!(marks.links, [(0..1, 1), (3..8, 2)]);
        assert_eq!(marks.anchors, [(8..12, 6)]);
        assert_eq!(marks.strong, [0..6, 8..10]);
        assert_eq!(marks.blocks.len(), 1);
        assert_eq!(marks.blocks[0].0, text.find("line").unwrap());
    }
}
