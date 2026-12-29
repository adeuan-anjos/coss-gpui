//! A rolagem suave da roda por fora da área (`SmoothWheel`). Roda duas vezes:
//! aqui, sobre o fork, e em `tools/gate/no-fork`, sobre o GPUI oficial.

use std::time::Duration;

use coss_gpui::kit::{
    AnyElement, Context, InteractiveElement as _, IntoElement, ListAlignment, ListState,
    ParentElement as _, Pixels, Render, ScrollDelta, ScrollEvent, ScrollHandle,
    StatefulInteractiveElement as _, Styled as _, Window, div, list, point, px, size,
};
use coss_gpui::{ScrollArea, SmoothWheel};
use gpui::{TestAppContext, VisualTestContext};

struct View(Box<dyn Fn() -> AnyElement>);

impl Render for View {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().size_full().child((self.0)())
    }
}

fn open(
    cx: &mut TestAppContext,
    content: impl Fn() -> AnyElement + 'static,
) -> &mut VisualTestContext {
    cx.update(coss_gpui::init);
    let (_, cx) = cx.add_window_view(move |_, _| View(Box::new(content)));
    cx.simulate_resize(size(px(400.), px(400.)));
    frame(cx);
    frame(cx);
    cx
}

fn frame(cx: &mut VisualTestContext) {
    cx.executor().advance_clock(Duration::from_millis(16));
    cx.update(|window, cx| {
        window.refresh();
        window.draw(cx).clear(cx);
    });
    cx.run_until_parked();
}

fn scroll(cx: &mut VisualTestContext, delta: ScrollDelta) {
    cx.simulate_event(ScrollEvent {
        position: point(px(100.), px(100.)),
        delta,
        ..Default::default()
    });
}

/// Um clique da roda (três linhas); positivo desce.
fn notch(cx: &mut VisualTestContext, notches: f32) {
    scroll(cx, ScrollDelta::Lines(point(0., -3. * notches)));
}

fn page(handle: &ScrollHandle, height: f32) -> AnyElement {
    let area = div()
        .id("page")
        .size_full()
        .overflow_y_scroll()
        .track_scroll(handle)
        .child(div().w_full().h(px(height)));
    SmoothWheel::new("wheel", handle, area).into_any_element()
}

fn near(value: Pixels, expected: f32) {
    assert!(
        (f32::from(value) - expected).abs() < 0.5,
        "{value:?}, esperado {expected}"
    );
}

#[gpui::test]
fn a_notch_glides_100_px_in_200_ms(cx: &mut TestAppContext) {
    let handle = ScrollHandle::new();
    let cx = open(cx, {
        let handle = handle.clone();
        move || page(&handle, 2000.)
    });
    notch(cx, 1.);
    near(handle.offset().y, 0.);
    let mut last = px(0.);
    let mut largest = 0f32;
    for _ in 0..6 {
        frame(cx);
        let now = handle.offset().y;
        assert!(now < last, "parou em {now:?}");
        largest = largest.max(f32::from(last - now));
        last = now;
    }
    // No meio do caminho, e nunca um pulo.
    assert!(last > px(-60.) && last < px(-35.), "{last:?}");
    assert!(largest < 20., "{largest}");
    for _ in 0..8 {
        frame(cx);
    }
    near(handle.offset().y, -100.);
}

#[gpui::test]
fn notches_add_up_and_stop_at_the_edges(cx: &mut TestAppContext) {
    let handle = ScrollHandle::new();
    let cx = open(cx, {
        let handle = handle.clone();
        move || page(&handle, 650.)
    });
    notch(cx, 1.);
    frame(cx);
    frame(cx);
    // Dois cliques antes do mesmo quadro também somam.
    notch(cx, 0.5);
    notch(cx, 0.5);
    for _ in 0..30 {
        frame(cx);
    }
    near(handle.offset().y, -200.);
    notch(cx, 3.);
    for _ in 0..30 {
        frame(cx);
        assert!(handle.offset().y >= px(-250.));
    }
    near(handle.offset().y, -250.);
    notch(cx, -9.);
    for _ in 0..30 {
        frame(cx);
    }
    near(handle.offset().y, 0.);
}

/// O touchpad anda na hora, pixel por pixel, e assume uma animação em curso.
#[gpui::test]
fn the_touchpad_is_immediate_and_takes_over(cx: &mut TestAppContext) {
    let handle = ScrollHandle::new();
    let cx = open(cx, {
        let handle = handle.clone();
        move || page(&handle, 2000.)
    });
    scroll(cx, ScrollDelta::Pixels(point(px(0.), px(-7.))));
    near(handle.offset().y, -7.);
    notch(cx, 1.);
    for _ in 0..4 {
        frame(cx);
    }
    let middle = f32::from(handle.offset().y);
    scroll(cx, ScrollDelta::Pixels(point(px(0.), px(-5.))));
    for _ in 0..20 {
        frame(cx);
    }
    near(handle.offset().y, middle - 5.);
}

/// A área de dentro anda sozinha; no fim dela, a de fora continua.
#[gpui::test]
fn nested_areas_take_turns(cx: &mut TestAppContext) {
    let (outer, inner) = (ScrollHandle::new(), ScrollHandle::new());
    let cx = open(cx, {
        let (outer, inner) = (outer.clone(), inner.clone());
        move || {
            let area = div()
                .id("outer")
                .size_full()
                .overflow_y_scroll()
                .track_scroll(&outer)
                .child(
                    div()
                        .w_full()
                        .h(px(300.))
                        .flex_shrink_0()
                        .child(page(&inner, 380.)),
                )
                .child(div().w_full().h(px(2000.)));
            SmoothWheel::new("outer-wheel", &outer, area).into_any_element()
        }
    });
    notch(cx, 1.);
    for _ in 0..30 {
        frame(cx);
    }
    near(inner.offset().y, -80.);
    near(outer.offset().y, 0.);
    notch(cx, 1.);
    for _ in 0..30 {
        frame(cx);
    }
    near(inner.offset().y, -80.);
    near(outer.offset().y, -100.);
}

#[gpui::test]
fn reduced_motion_does_not_animate(cx: &mut TestAppContext) {
    let handle = ScrollHandle::new();
    let cx = open(cx, {
        let handle = handle.clone();
        move || page(&handle, 2000.)
    });
    cx.update(|_, cx| cx.set_reduce_motion(true));
    notch(cx, 1.);
    let jumped = handle.offset().y;
    assert!(jumped < px(-20.), "{jumped:?}");
    for _ in 0..5 {
        frame(cx);
    }
    assert_eq!(handle.offset().y, jumped);
}

/// A conversa: presa ao fim, sobe suave, e páginas antigas que entram no
/// meio da animação não a tiram do lugar.
#[gpui::test]
fn a_list_glides_while_rows_enter_above(cx: &mut TestAppContext) {
    let state = ListState::new(60, ListAlignment::Bottom, px(100.));
    let cx = open(cx, {
        let state = state.clone();
        move || {
            let rows = list(state.clone(), |_, _, _| {
                div().w_full().h(px(50.)).into_any_element()
            })
            .size_full();
            SmoothWheel::new("wheel", &state, rows).into_any_element()
        }
    });
    let to_end = || state.max_offset_for_scrollbar().y + state.scroll_px_offset_for_scrollbar().y;
    near(to_end(), 0.);
    notch(cx, -1.);
    near(to_end(), 0.);
    for n in 0..60 {
        if [0, 4, 9].contains(&n) {
            state.splice(0..0, 30);
        }
        frame(cx);
        if n == 1 {
            assert!(to_end() > px(0.) && to_end() < px(20.), "{:?}", to_end());
        }
    }
    near(to_end(), 100.);
    // De volta ao fim, a lista volta a ficar presa nele.
    notch(cx, 2.);
    for _ in 0..30 {
        frame(cx);
    }
    near(to_end(), 0.);
    state.splice(60..60, 5);
    frame(cx);
    near(to_end(), 0.);
}

/// O app que leva a lista ao fim no meio da animação ganha dela.
#[gpui::test]
fn a_jump_by_the_app_ends_the_animation(cx: &mut TestAppContext) {
    let state = ListState::new(60, ListAlignment::Bottom, px(100.));
    let cx = open(cx, {
        let state = state.clone();
        move || {
            let rows = list(state.clone(), |_, _, _| {
                div().w_full().h(px(50.)).into_any_element()
            })
            .size_full();
            SmoothWheel::new("wheel", &state, rows).into_any_element()
        }
    });
    notch(cx, -1.);
    for _ in 0..5 {
        frame(cx);
    }
    state.splice(60..60, 1);
    state.scroll_to_end();
    for _ in 0..20 {
        frame(cx);
    }
    let to_end = state.max_offset_for_scrollbar().y + state.scroll_px_offset_for_scrollbar().y;
    near(to_end, 0.);
}

/// A `ScrollArea` anima nos dois casos: pelo fork ou pelo `SmoothWheel`.
#[gpui::test]
fn the_scroll_area_is_smooth(cx: &mut TestAppContext) {
    let handle = ScrollHandle::new();
    let cx = open(cx, {
        let handle = handle.clone();
        move || {
            ScrollArea::new("area")
                .track_scroll(&handle)
                .child(div().w_full().h(px(2000.)))
                .into_any_element()
        }
    });
    notch(cx, 1.);
    near(handle.offset().y, 0.);
    for _ in 0..6 {
        frame(cx);
    }
    let middle = handle.offset().y;
    assert!(middle < px(-20.) && middle > px(-80.), "{middle:?}");
    for _ in 0..20 {
        frame(cx);
    }
    near(handle.offset().y, -100.);
}
