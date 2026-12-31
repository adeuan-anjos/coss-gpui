//! O Progress sem valor (`indeterminate_motion`) numa janela de teste.

use std::cell::Cell;
use std::rc::Rc;
use std::time::Duration;

use coss_gpui::kit::{
    Bounds, Context, Hsla, IntoElement, ParentElement as _, Render, Styled as _, Window, div, px,
};
use coss_gpui::{ActiveTheme as _, Progress, ProgressIndicator, ProgressTrack};
use gpui::{TestAppContext, VisualTestContext};

struct View {
    value: Rc<Cell<Option<f32>>>,
    motion: bool,
}

const WIDTH: f32 = 300.;

impl Render for View {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().size_full().child(
            div().w(px(WIDTH)).child(
                Progress::new(self.value.get())
                    .id("bar")
                    .indeterminate_motion(self.motion)
                    .indeterminate_text("aguardando")
                    .child(
                        ProgressTrack::new()
                            .h(px(4.))
                            .child(ProgressIndicator::new()),
                    ),
            ),
        )
    }
}

fn open(cx: &mut TestAppContext, motion: bool) -> (Rc<Cell<Option<f32>>>, &mut VisualTestContext) {
    cx.update(coss_gpui::init);
    let executor = cx.executor();
    coss_gpui::clock::set_source(Some(Box::new(move || executor.now())));
    let value = Rc::new(Cell::new(None));
    let view = View {
        value: value.clone(),
        motion,
    };
    let (_, cx) = cx.add_window_view(move |_, _| view);
    cx.simulate_accessibility_activation();
    (value, cx)
}

/// O que está pintado por cima do trilho depois de `ms`.
fn piece(cx: &mut VisualTestContext, ms: u64) -> Option<(Bounds<f32>, Hsla)> {
    cx.executor().advance_clock(Duration::from_millis(ms));
    cx.update(|window, cx| {
        window.refresh();
        window.draw(cx).clear(cx);
    });
    let (scale, quads, track) = cx.update(|window, cx| {
        let track = cx.theme().input;
        (window.scale_factor(), window.painted_quads(), track)
    });
    let mut quads = quads.iter().filter_map(|quad| {
        let bounds = quad.bounds.map(|value| value.as_f32() / scale);
        Some((bounds, quad.background.as_solid()?))
    });
    quads.rfind(|(bounds, color)| bounds.size.height <= 4. && *color != track)
}

#[gpui::test]
fn without_the_option_only_the_track_shows(cx: &mut TestAppContext) {
    let (_, cx) = open(cx, false);
    assert!(piece(cx, 0).is_none());
    assert!(piece(cx, 500).is_none());
}

#[gpui::test]
fn a_piece_slides_and_becomes_the_bar(cx: &mut TestAppContext) {
    let (value, cx) = open(cx, true);
    let (muted, primary) = cx.update(|_, cx| (cx.theme().muted_foreground, cx.theme().primary));
    // Começa fora do trilho.
    assert!(piece(cx, 0).is_none());
    let (middle, color) = piece(cx, 575).expect("no meio");
    assert_eq!(color, muted);
    assert!((middle.origin.x - WIDTH / 3.).abs() < 1., "{middle:?}");
    assert!((middle.size.width - WIDTH / 3.).abs() < 1., "{middle:?}");
    assert_eq!(middle.size.height, 4.);
    // Nada passa das pontas.
    for _ in 0..40 {
        if let Some((bounds, _)) = piece(cx, 31) {
            assert!(bounds.origin.x >= 0.);
            assert!(bounds.origin.x + bounds.size.width <= WIDTH + 0.01);
        }
    }

    // O valor chega: sai de onde o trecho está, sem pular.
    let before = piece(cx, 1060).expect("um trecho").0;
    value.set(Some(80.));
    let first = piece(cx, 0).expect("a barra").0;
    assert!(
        (first.origin.x - before.origin.x).abs() < 1.,
        "{first:?} {before:?}"
    );
    assert!((first.size.width - before.size.width).abs() < 1.);
    let (done, color) = piece(cx, 600).expect("a barra");
    assert_eq!(color, primary);
    assert_eq!((done.origin.x, done.size.width), (0., WIDTH * 0.8));
}

#[gpui::test]
fn reduced_motion_fills_the_track_and_rests(cx: &mut TestAppContext) {
    let (value, cx) = open(cx, true);
    cx.update(|_, cx| cx.set_reduce_motion(true));
    let muted = cx.update(|_, cx| cx.theme().muted_foreground);
    for ms in [0, 300] {
        let (bounds, color) = piece(cx, ms).expect("o trilho cheio");
        assert_eq!((bounds.origin.x, bounds.size.width), (0., WIDTH));
        assert_eq!(color.a, muted.a * 0.4);
    }
    value.set(Some(50.));
    let (bounds, _) = piece(cx, 0).expect("a barra");
    assert_eq!(bounds.size.width, WIDTH / 2.);
}

#[gpui::test]
fn a_screen_reader_hears_the_given_text(cx: &mut TestAppContext) {
    let (value, cx) = open(cx, true);
    let tree = |cx: &mut VisualTestContext| {
        piece(cx, 0);
        cx.update(|window, _| window.debug_a11y_tree_json())
            .unwrap()
    };
    let waiting = tree(cx);
    assert!(waiting.contains("aguardando"), "{waiting}");
    assert!(!waiting.contains("\"numeric_value\""), "{waiting}");
    value.set(Some(40.));
    assert!(tree(cx).contains("40%"));
}

#[gpui::test]
fn a_second_value_during_the_passage_never_goes_back(cx: &mut TestAppContext) {
    let (value, cx) = open(cx, true);
    piece(cx, 0);
    value.set(Some(10.));
    piece(cx, 0);
    piece(cx, 450);
    value.set(Some(90.));
    let mut last = piece(cx, 0).expect("a barra").0.size.width;
    assert!(last < WIDTH * 0.15, "{last}");
    for _ in 0..70 {
        let width = piece(cx, 10).expect("a barra").0.size.width;
        assert!(width >= last - 0.01, "{last} {width}");
        assert!(width - last < WIDTH * 0.1, "{last} {width}");
        last = width;
    }
    assert_eq!(last, WIDTH * 0.9);
}

struct Pair;

impl Render for Pair {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let bar = |value| {
            div()
                .h(px(20.))
                .w(px(WIDTH))
                .child(Progress::new(value).indeterminate_motion(true))
        };
        div().size_full().child(bar(None)).child(bar(Some(80.)))
    }
}

#[gpui::test]
fn bars_without_an_id_do_not_mix(cx: &mut TestAppContext) {
    cx.update(coss_gpui::init);
    let executor = cx.executor();
    coss_gpui::clock::set_source(Some(Box::new(move || executor.now())));
    let (_, cx) = cx.add_window_view(|_, _| Pair);
    let mut moved = Vec::new();
    for _ in 0..12 {
        cx.executor().advance_clock(Duration::from_millis(100));
        cx.update(|window, cx| {
            window.refresh();
            window.draw(cx).clear(cx);
        });
        let (scale, quads, muted, primary) = cx.update(|window, cx| {
            let theme = cx.theme();
            let colors = (theme.muted_foreground, theme.primary);
            (
                window.scale_factor(),
                window.painted_quads(),
                colors.0,
                colors.1,
            )
        });
        let find = |color: Hsla| {
            let quad = quads
                .iter()
                .find(|quad| quad.background.as_solid() == Some(color))?;
            Some(quad.bounds.map(|value| value.as_f32() / scale))
        };
        let bar = find(primary).expect("a barra com valor");
        assert_eq!((bar.origin.x, bar.size.width), (0., WIDTH * 0.8));
        moved.extend(find(muted).map(|bounds| bounds.origin.x as i32));
    }
    moved.dedup();
    assert!(moved.len() > 4, "{moved:?}");
}

struct Spoken(Rc<Cell<Option<f32>>>);

impl Render for Spoken {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().size_full().child(
            Progress::new(self.0.get())
                .id("spoken")
                .value_text("45%, faltam 2 min")
                .indeterminate_text("aguardando"),
        )
    }
}

#[gpui::test]
fn the_value_text_replaces_only_the_percentage(cx: &mut TestAppContext) {
    cx.update(coss_gpui::init);
    let value = Rc::new(Cell::new(Some(45.)));
    let view = Spoken(value.clone());
    let (_, cx) = cx.add_window_view(move |_, _| view);
    cx.simulate_accessibility_activation();
    let mut tree = || {
        cx.update(|window, cx| {
            window.refresh();
            window.draw(cx).clear(cx);
        });
        cx.update(|window, _| window.debug_a11y_tree_json())
            .unwrap()
    };
    let now = tree();
    assert!(now.contains("\"45%, faltam 2 min\""), "{now}");
    assert!(!now.contains("\"45%\""), "{now}");
    // Sem valor, vale o outro texto.
    value.set(None);
    let now = tree();
    assert!(
        now.contains("aguardando") && !now.contains("faltam"),
        "{now}"
    );
}
