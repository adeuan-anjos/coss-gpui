//! O marca-texto da busca dentro de um texto: os trechos achados, com o de agora mais
//! forte. **Não existe no coss ui** (extensão, ver [`super`]).
//!
//! É um fundo pintado atrás das letras, na cor `--warning`. O texto não sabe dele:
//! passar de um trecho ao outro não mede nem quebra nada de novo.

use std::ops::Range;

use crate::chat::row_spans;
use crate::kit::{Bounds, Hsla, Pixels, TextLayout, Window, fill, point};
use crate::theme::{Theme, with_alpha};

/// A opacidade de um trecho e a do trecho de agora.
const FOUND: f32 = 0.24;
const CURRENT: f32 = 0.64;

/// Os trechos achados, em bytes do texto.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Matches {
    ranges: Vec<Range<usize>>,
    current: Option<usize>,
}

impl Matches {
    pub(crate) fn new(
        ranges: impl IntoIterator<Item = Range<usize>>,
        current: Option<usize>,
    ) -> Self {
        Self {
            ranges: ranges.into_iter().collect(),
            current,
        }
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.ranges.is_empty()
    }

    /// O trecho de agora.
    pub(crate) fn current(&self) -> Option<Range<usize>> {
        self.ranges.get(self.current?).cloned()
    }

    /// Os que tocam em `part` de `text`, contados a partir do começo dela, com a cor de
    /// cada um. Um que caia no meio de uma letra encosta no começo dela.
    pub(crate) fn colors(
        &self,
        text: &str,
        part: Range<usize>,
        theme: &Theme,
    ) -> Vec<(Range<usize>, Hsla)> {
        let found = self.ranges.iter().enumerate();
        found
            .filter(|(_, range)| range.start < part.end && range.end > part.start)
            .filter_map(|(ix, range)| {
                let start = text.floor_char_boundary(range.start.max(part.start));
                let end = text.floor_char_boundary(range.end.min(part.end));
                let strong = self.current == Some(ix);
                let color = with_alpha(theme.warning, if strong { CURRENT } else { FOUND });
                (start < end).then(|| (start - part.start..end - part.start, color))
            })
            .collect()
    }
}

/// Os bytes de um texto do GPUI que estão à vista.
fn visible(layout: &TextLayout, window: &Window) -> Range<usize> {
    let clip = window.content_mask().bounds;
    let at = |position| match layout.index_for_position(position) {
        Ok(ix) | Err(ix) => ix,
    };
    let bounds: Bounds<Pixels> = layout.bounds();
    // Uma linha de sobra: a conta de uma ponta pode cair no fim da linha anterior.
    let line = layout.line_height();
    at(point(bounds.left(), clip.top() - line))..at(point(bounds.right(), clip.bottom() + line))
}

/// Pinta `spans` atrás de um texto do GPUI já no lugar.
pub(crate) fn paint(
    layout: &TextLayout,
    text: &str,
    spans: &[(Range<usize>, Hsla)],
    window: &mut Window,
) {
    if spans.is_empty() {
        return;
    }
    let seen = visible(layout, window);
    for (range, color) in spans {
        if range.start > seen.end || range.end < seen.start {
            continue;
        }
        for row in row_spans(layout, text, range) {
            window.paint_quad(fill(row, *color));
        }
    }
}
