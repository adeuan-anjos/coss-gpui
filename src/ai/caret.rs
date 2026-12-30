//! O ponto depois da última palavra de um texto que chega.
//! **Não existe no coss ui** (extensão, ver [`super`]).

use std::cell::Cell;
use std::rc::Rc;
use std::time::Instant;

use crate::kit::{Bounds, Hsla, Pixels, TextLayout, Window, fill, point, px, size};

use super::motion::Glide;

/// A linha em que o ponto está e o lugar nela, que desliza.
#[derive(Clone, Copy)]
pub(super) struct Caret {
    line: f32,
    x: Glide,
}

pub(super) type CaretHandle = Rc<Cell<Option<Caret>>>;

/// Pinta o ponto depois da letra `end` de `layout`, com `diameter` px. Pede
/// quadros enquanto desliza.
pub(super) fn paint_caret(
    caret: &CaretHandle,
    layout: &TextLayout,
    end: usize,
    bounds: Bounds<Pixels>,
    (diameter, color): (f32, Hsla),
    (now, reduce): (Instant, bool),
    window: &mut Window,
) {
    // Sem texto ainda, o ponto fica no começo da linha.
    let line = window.line_height();
    let (at, gap) = match layout.position_for_index(end) {
        Some(at) if end > 0 => (at, px(4.)),
        _ => (bounds.origin, px(0.)),
    };
    let x = f32::from(at.x + gap - bounds.origin.x);
    let y = f32::from(at.y - bounds.origin.y);
    // Na mesma linha ele desliza; na outra, já está lá: atravessar o texto de
    // volta distrairia.
    let mut now_at = match caret.get() {
        Some(before) if before.line == y && !reduce => before,
        _ => Caret {
            line: y,
            x: Glide::new(x, now),
        },
    };
    let x = now_at.x.toward(x, now);
    if now_at.x.moving() {
        window.request_animation_frame();
    }
    caret.set(Some(now_at));
    let center = point(bounds.origin.x + px(x + BOX / 2.), at.y + line / 2.);
    let half = px(diameter / 2.);
    window.paint_quad(
        fill(
            Bounds::new(center - point(half, half), size(px(diameter), px(diameter))),
            color,
        )
        .corner_radii(half),
    );
}

/// O lugar que o ponto ocupa, seja qual for o tamanho dele.
pub(super) const BOX: f32 = 8.;
