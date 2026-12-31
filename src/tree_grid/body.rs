//! A área das linhas: só as que se veem são montadas, cada uma no lugar dela, com os
//! ramos que abrem ou fecham e os que ficam presos no alto.

use super::model::Line;
use super::row::Painter;
use super::state::Part;
#[allow(unused_imports)] // só sem o recurso `gpui-anjos`
use crate::engine::prelude::*;
use crate::kit::{
    AnyElement, App, AvailableSpace, Bounds, ContentMask, DispatchPhase, Element, ElementId,
    GlobalElementId, Hitbox, HitboxBehavior, InspectorElementId, InteractiveElement as _,
    IntoElement, LayoutId, ParentElement as _, Pixels, ScrollEvent, Style, Styled as _, Window,
    div, point, prelude::FluentBuilder as _, px, relative, size,
};
use crate::separator::Separator;

/// `-translate-y-2`: de onde as linhas de um ramo vêm ao abrir.
const SLIDE: f64 = 8.;

pub(super) struct Body {
    pub painter: Painter,
}

/// Uma linha pronta para montar.
struct Placed {
    line: Line,
    /// Do alto da área.
    top: f64,
    kind: Kind,
}

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Plain,
    /// De um ramo que se mexe: a área dele, quanto já se vê, e se ela sai.
    Folding {
        from: f64,
        to: f64,
        shown: f32,
        leaving: bool,
    },
    Pinned,
}

pub(super) struct Frame {
    hitbox: Hitbox,
    rows: Vec<(ContentMask<Pixels>, AnyElement)>,
}

impl Element for Body {
    type RequestLayoutState = ();
    type PrepaintState = Frame;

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
        cx: &mut App,
    ) -> (LayoutId, ()) {
        let mut style = Style::default();
        style.size.width = relative(1.).into();
        style.size.height = relative(1.).into();
        (window.request_layout(style, [], cx), ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) -> Frame {
        let now = window.frame_time(cx);
        let painter = &self.painter;
        let (placed, moving) = painter.state.update(cx, |state, cx| {
            let view = f64::from(f32::from(bounds.size.height));
            let moving = state.settle(now);
            let (parts, height) = state.parts(now);
            state.scroll.measure(height, 0., bounds.size);
            state.reveal_now(&parts);
            let rolling = state.wheel.advance(&state.scroll.clone(), cx);
            let (top, slot) = (state.scroll.top(), state.model.metrics().slot);
            let pins = state.pins(&parts);
            let mut placed = Vec::new();
            for part in &parts {
                match *part {
                    Part::Lines { from, to, shift } if from < to => {
                        let first = state.model.line_at(top - shift, from..to);
                        for line in first..to {
                            let at = state.model.top(line) + shift - top;
                            if at >= view {
                                break;
                            }
                            let own = state.model.lines[line];
                            let pinned = !own.notice && pins.iter().any(|pin| pin.node == own.node);
                            if at + slot > 0. && !pinned {
                                placed.push(Placed {
                                    line: own,
                                    top: at,
                                    kind: Kind::Plain,
                                });
                            }
                        }
                    }
                    Part::Lines { .. } => {}
                    Part::Fold {
                        ix,
                        top: start,
                        shown,
                    } => {
                        let fold = &state.folds[ix];
                        let open = state.fold_shown(ix, now);
                        let from = start - top;
                        let to = (from + shown).min(view);
                        for (line, at) in fold.lines.iter() {
                            let at = from + at - SLIDE * f64::from(1. - open);
                            if at < to && at + slot > from.max(0.) {
                                placed.push(Placed {
                                    line: *line,
                                    top: at,
                                    kind: Kind::Folding {
                                        from,
                                        to,
                                        shown: open,
                                        leaving: !fold.opening,
                                    },
                                });
                            }
                        }
                    }
                }
            }
            // Por último, e o de fora por cima: é ele que cobre os outros.
            placed.extend(pins.iter().rev().map(|pin| Placed {
                line: Line {
                    node: pin.node,
                    notice: false,
                },
                top: pin.at,
                kind: Kind::Pinned,
            }));
            (placed, moving || rolling)
        });
        if moving {
            window.request_animation_frame();
        }

        // No pixel do monitor: o texto não treme ao rolar.
        let scale = window.scale_factor();
        let snap = |value: f64| px((value as f32 * scale).round() / scale);
        let hitbox = window.insert_hitbox(bounds, HitboxBehavior::Normal);
        let (slot, padding) = {
            let metrics = painter.state.read(cx).model.metrics();
            (px(metrics.slot as f32), metrics.separator)
        };
        let gap = (slot - px(painter.height)) / 2.;
        let row_size = size(bounds.size.width, slot);
        let rows = placed
            .into_iter()
            .map(|placed| {
                let Placed { line, top, kind } = placed;
                let (leaving, shown) = match kind {
                    Kind::Folding { leaving, shown, .. } => (leaving, shown),
                    _ => (false, 1.),
                };
                let row = painter.row(line, leaving, now, window, cx);
                let outer = {
                    let node = painter.state.read(cx).model.at(line.node);
                    padding > 0. && node.level == 1 && line.node > 0 && !line.notice
                };
                let mut element = div()
                    .relative()
                    .size_full()
                    .py(gap)
                    .px(px(painter.sides.out))
                    .opacity(shown)
                    .when(kind == Kind::Pinned, |this| {
                        // O que rola por baixo não aparece nem recebe o ponteiro.
                        this.bg(painter.surface).block_mouse_except_scroll()
                    })
                    .child(row)
                    .when(outer, |this| {
                        this.child(
                            div()
                                .absolute()
                                .top(px(-1.))
                                .left_0()
                                .w_full()
                                .child(Separator::horizontal()),
                        )
                    })
                    .into_any_element();
                let origin = bounds.origin + point(px(0.), snap(top));
                let mask = match kind {
                    Kind::Folding { from, to, .. } => Bounds::from_corners(
                        point(bounds.left(), bounds.top() + snap(from).max(px(0.))),
                        point(bounds.right(), bounds.top() + snap(to)),
                    ),
                    _ => bounds,
                };
                let mask = ContentMask { bounds: mask };
                window.with_content_mask(Some(mask), |window| {
                    let space = row_size.map(AvailableSpace::Definite);
                    element.prepaint_as_root(origin, space, window, cx);
                });
                (mask, element)
            })
            .collect();
        Frame { hitbox, rows }
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        frame: &mut Frame,
        window: &mut Window,
        cx: &mut App,
    ) {
        for (mask, row) in &mut frame.rows {
            window.with_content_mask(Some(*mask), |window| row.paint(window, cx));
        }
        let view = window.current_view();
        let (hitbox, state) = (frame.hitbox.clone(), self.painter.state.clone());
        window.on_mouse_event(move |event: &ScrollEvent, phase, window, cx| {
            if phase != DispatchPhase::Bubble || !hitbox.should_handle_scroll(window) {
                return;
            }
            let own = state.read(cx);
            let (scroll, wheel) = (own.scroll.clone(), own.wheel.clone());
            // No fim, a roda é da área de fora, como no navegador.
            if wheel.wheel(&scroll, event, cx) {
                state.update(cx, |state, _| state.stop_reveal());
                cx.stop_propagation();
                cx.notify(view);
            }
        });
    }
}
