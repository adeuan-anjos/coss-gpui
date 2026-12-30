//! TintedText: um texto em que a cor de cada letra muda a cada quadro.
//! **Não existe no coss ui** (extensão, ver [`super`]).
//!
//! No GPUI, trocar a cor de um trecho (`with_highlights`) quebra o texto ali
//! também na hora de medir as letras. Com um brilho que anda, cada quadro pedia
//! uma medida nova ao sistema: 60 textos levavam 5 a 8 ms, e um em cada dez
//! quadros atrasava num monitor de 240 Hz, com a média ainda em 2 mil quadros por
//! segundo. E o ajuste entre duas letras vizinhas sumia onde o trecho quebrava, e
//! o texto podia tremer. Aqui o texto é medido uma vez, numa cor só, e cada letra
//! é pintada com a dela.

use crate::kit::{
    App, Bounds, Element, ElementId, GlobalElementId, Hsla, InspectorElementId, LayoutId, Pixels,
    SharedString, StyledText, TextAlign, TextLayout, Window, WrapBoundary, point, px,
};

/// A cor da letra que começa neste byte do texto; `None`, a do texto em volta.
type Tint = Box<dyn Fn(usize) -> Option<Hsla>>;

pub(super) struct TintedText {
    text: SharedString,
    styled: StyledText,
    tint: Tint,
}

impl TintedText {
    pub(super) fn new(
        text: impl Into<SharedString>,
        tint: impl Fn(usize) -> Option<Hsla> + 'static,
    ) -> Self {
        let text = text.into();
        Self {
            styled: StyledText::new(text.clone()),
            text,
            tint: Box::new(tint),
        }
    }

    /// Onde cada letra ficou, depois de medido.
    pub(super) fn layout(&self) -> &TextLayout {
        self.styled.layout()
    }

    /// As letras, uma a uma, como o GPUI as pinta: linha de base, quebras e
    /// posições vêm da medida dele. Só as linhas à vista são percorridas.
    fn paint_letters(&self, bounds: Bounds<Pixels>, window: &mut Window) {
        let layout = self.styled.layout();
        let line_height = layout.line_height();
        let style = window.text_style();
        let clip = window.content_mask().bounds;
        let mut top = bounds.top();
        let mut start = 0;
        for line in layout.line_layouts() {
            let letters = &line.unwrapped_layout;
            let wraps = &line.wrap_boundaries;
            let rows = wraps.len() + 1;
            let row_at = |y: Pixels| ((y - top) / line_height).floor().max(0.) as usize;
            let (first, last) = (row_at(clip.top()), row_at(clip.bottom()).min(rows - 1));
            if clip.bottom() < top {
                break;
            }
            let baseline = (line_height - letters.ascent - letters.descent) / 2. + letters.ascent;
            let x_at = |wrap: &WrapBoundary| {
                let run = &letters.runs[wrap.run_ix];
                run.glyphs
                    .get(wrap.glyph_ix)
                    .map_or(px(0.), |g| g.position.x)
            };
            for row in first..=last {
                // Uma linha à vista vai de uma quebra à seguinte.
                let from = row.checked_sub(1).map(|ix| wraps[ix]);
                let to = wraps.get(row);
                let left = from.as_ref().map_or(px(0.), x_at);
                // O espaço em que a linha quebrou não conta para alinhar.
                let end = to.map_or(letters.width, |wrap| {
                    let run = &letters.runs[wrap.run_ix];
                    let space = wrap
                        .glyph_ix
                        .checked_sub(1)
                        .and_then(|ix| run.glyphs.get(ix));
                    let blank = |ix: usize| {
                        self.text
                            .as_bytes()
                            .get(start + ix)
                            .is_some_and(u8::is_ascii_whitespace)
                    };
                    match space {
                        Some(glyph) if blank(glyph.index) => glyph.position.x,
                        _ => x_at(wrap),
                    }
                });
                let width = end - left;
                let shift = match style.text_align {
                    TextAlign::Left => px(0.),
                    TextAlign::Center => (bounds.size.width - width) / 2.,
                    TextAlign::Right => bounds.size.width - width,
                };
                let origin = point(
                    bounds.left() + shift - left,
                    top + line_height * row as f32 + baseline,
                );
                let first_run = from.map_or(0, |wrap| wrap.run_ix);
                let last_run = to.map_or(letters.runs.len(), |wrap| wrap.run_ix + 1);
                for run_ix in first_run..last_run {
                    let run = &letters.runs[run_ix];
                    let skip = from
                        .filter(|w| w.run_ix == run_ix)
                        .map_or(0, |w| w.glyph_ix);
                    let end = to
                        .filter(|w| w.run_ix == run_ix)
                        .map_or(usize::MAX, |w| w.glyph_ix);
                    for glyph in run.glyphs.iter().take(end).skip(skip) {
                        let at = origin + glyph.position;
                        let color = (self.tint)(start + glyph.index).unwrap_or(style.color);
                        let painted = if !glyph.is_emoji {
                            window.paint_glyph(at, run.font_id, glyph.id, letters.font_size, color)
                        } else if color.a >= style.color.a / 2. {
                            // O emoji tem as cores dele e o GPUI não o desbota sozinho:
                            // entra no meio da entrada da palavra.
                            window.paint_emoji(at, run.font_id, glyph.id, letters.font_size)
                        } else {
                            Ok(())
                        };
                        // Uma letra que a fonte não desenha não derruba o quadro.
                        debug_assert!(painted.is_ok(), "{painted:?}");
                    }
                }
            }
            top += line_height * rows as f32;
            start += letters.len + 1;
        }
    }
}

impl Element for TintedText {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        id: Option<&GlobalElementId>,
        inspector: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        self.styled.request_layout(id, inspector, window, cx)
    }

    fn prepaint(
        &mut self,
        id: Option<&GlobalElementId>,
        inspector: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        state: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        self.styled
            .prepaint(id, inspector, bounds, state, window, cx)
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        _: &mut (),
        window: &mut Window,
        _: &mut App,
    ) {
        window.paint_layer(|window| self.paint_letters(bounds, window));
    }
}
