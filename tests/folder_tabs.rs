//! As [`FolderTabs`] com o mouse, a roda e o teclado de verdade numa janela de
//! teste. As medidas são as dos vídeos (ver `src/folder_tabs.rs`).

use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

use coss_gpui::kit::{
    App, Bounds, Context, Edges, IntoElement, KeyUpEvent, Keystroke, Modifiers, MouseButton,
    ParentElement as _, Pixels, Point, Render, ScrollDelta, ScrollEvent, Styled as _, Window, div,
    point, px, size,
};
use coss_gpui::{FolderTabs, IconName, TabsPanel, TabsSize, TabsTab, probe};
use gpui::{TestAppContext, VisualTestContext};

type Changes = Rc<RefCell<Vec<String>>>;
type Build = Rc<dyn Fn() -> FolderTabs>;

struct View {
    changes: Changes,
    build: Build,
}

impl Render for View {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let changes = self.changes.clone();
        let tabs = (self.build)().on_value_change(move |value, _: &mut Window, _: &mut App| {
            changes.borrow_mut().push(value.to_string())
        });
        div().size_full().child(tabs)
    }
}

/// As abas "Section N" do intervalo.
fn sections(range: std::ops::Range<usize>) -> FolderTabs {
    range.fold(FolderTabs::new("t"), |tabs, ix| {
        let name = format!("Section {ix}");
        tabs.tab(TabsTab::new(name.clone()).label(name.clone()))
            .panel(TabsPanel::new(name.clone()).child(name))
    })
}

fn open(
    cx: &mut TestAppContext,
    build: fn(FolderTabs) -> FolderTabs,
) -> (Changes, &mut VisualTestContext) {
    open_with(cx, move || build(sections(0..9)))
}

fn open_with(
    cx: &mut TestAppContext,
    build: impl Fn() -> FolderTabs + 'static,
) -> (Changes, &mut VisualTestContext) {
    cx.update(coss_gpui::init);
    probe::enable();
    let executor = cx.executor();
    coss_gpui::clock::set_source(Some(Box::new(move || executor.now())));
    let changes = Changes::default();
    let (_, cx) = cx.add_window_view({
        let (changes, build) = (changes.clone(), Rc::new(build));
        move |_, _| View { changes, build }
    });
    resize(cx, WIDTH);
    (changes, cx)
}

fn resize(cx: &mut VisualTestContext, width: f32) {
    cx.simulate_resize(size(px(width), px(200.)));
    settle(cx);
}

/// As abas de um intervalo que o teste muda com a janela aberta.
fn changing(range: std::ops::Range<usize>) -> Rc<RefCell<std::ops::Range<usize>>> {
    Rc::new(RefCell::new(range))
}

fn frame(cx: &mut VisualTestContext) {
    cx.executor().advance_clock(Duration::from_millis(16));
    probe::clear();
    cx.update(|window, cx| {
        window.refresh();
        window.draw(cx).clear(cx)
    });
    cx.run_until_parked();
}

/// O tempo de uma rolagem inteira (400 ms) e um pouco mais.
fn settle(cx: &mut VisualTestContext) {
    for _ in 0..32 {
        frame(cx);
    }
}

fn value(part: &str) -> Option<f32> {
    let key = format!("t/{part}");
    probe::parts()
        .into_iter()
        .find(|p| p.key == key)
        .and_then(|p| p.value)
}

fn tab(ix: usize) -> (f32, f32) {
    let key = format!("t/tab-{ix}");
    let part = probe::parts().into_iter().find(|p| p.key == key).unwrap();
    (part.bounds.left().into(), part.bounds.right().into())
}

fn scrolled() -> f32 {
    value("list").unwrap()
}

const WIDTH: f32 = 447.;
/// O desbotado inteiro, que uma aba levada à vista não toca.
const FADE: f32 = 69.;
const PREVIOUS: f32 = 20.;
const NEXT: f32 = 427.;

fn at(x: f32) -> Point<Pixels> {
    point(px(x), px(20.))
}

fn click(cx: &mut VisualTestContext, x: f32) {
    let none = Modifiers::default();
    cx.simulate_mouse_move(at(x), None, none);
    frame(cx);
    cx.simulate_mouse_down(at(x), MouseButton::Left, none);
    cx.simulate_mouse_up(at(x), MouseButton::Left, none);
    frame(cx);
}

fn wheel_event(cx: &mut VisualTestContext, delta: ScrollDelta) {
    cx.simulate_event(ScrollEvent {
        position: at(20.),
        delta,
        ..Default::default()
    });
}

/// O trackpad.
fn wheel(cx: &mut VisualTestContext, dx: f32, dy: f32) {
    wheel_event(cx, ScrollDelta::Pixels(point(px(dx), px(dy))));
    settle(cx);
}

/// A roda de um mouse comum com Shift, que o fork anima.
fn notch(cx: &mut VisualTestContext, lines: f32) {
    wheel_event(cx, ScrollDelta::Lines(point(lines, 0.)));
}

fn part(name: &str) -> Option<Bounds<Pixels>> {
    let key = format!("t/{name}");
    let part = probe::parts().into_iter().find(|p| p.key == key)?;
    Some(part.bounds)
}

/// A aba está inteira fora dos desbotados (ou a faixa não rola mais).
#[track_caller]
fn in_view(ix: usize, width: f32) {
    let (left, right) = tab(ix);
    let start = value("previous").is_none();
    let end = value("next").is_none();
    assert!(left >= if start { 0. } else { FADE - 1. }, "{left}");
    assert!(
        right <= width - if end { -0.1 } else { FADE - 1. },
        "{right}"
    );
}

#[gpui::test]
fn an_arrow_moves_the_readable_width(cx: &mut TestAppContext) {
    let (_, cx) = open(cx, |tabs| tabs);
    assert_eq!(value("previous"), None);
    click(cx, NEXT);
    for _ in 0..4 {
        frame(cx);
    }
    // Anda aos poucos, e chega à largura menos os dois desbotados.
    assert!((1. ..300.).contains(&scrolled()), "{}", scrolled());
    settle(cx);
    assert!((scrolled() - 309.).abs() < 1., "{}", scrolled());
}

#[gpui::test]
fn two_quick_clicks_add_up(cx: &mut TestAppContext) {
    let (_, cx) = open(cx, |tabs| tabs);
    click(cx, NEXT);
    click(cx, NEXT);
    settle(cx);
    assert!(scrolled() > 400., "{}", scrolled());
}

/// Defeito de 30/12/2026: na ponta, a seta ficava desligada até o ponteiro sair,
/// e a aba de baixo parecia bloqueada. Agora ela some, e só um clique da mesma
/// série rápida não abre a aba.
#[gpui::test]
fn the_tab_under_the_arrow_answers_without_moving_the_pointer(cx: &mut TestAppContext) {
    for (arrow, last) in [(PREVIOUS, "Section 0"), (NEXT, "Section 8")] {
        let (changes, cx) = open(cx, |tabs| tabs.default_value("Section 4"));
        for _ in 0..20 {
            click(cx, arrow);
            for _ in 0..6 {
                frame(cx);
            }
        }
        assert!(changes.borrow().is_empty(), "{changes:?}");
        assert_eq!(value(if arrow == NEXT { "next" } else { "previous" }), None);
        // Uma pausa, com o ponteiro parado.
        for _ in 0..20 {
            frame(cx);
        }
        click(cx, arrow);
        assert_eq!(*changes.borrow(), [last]);
    }
}

/// Quem sai do lugar da seta e volta já quer a aba.
#[gpui::test]
fn a_click_elsewhere_ends_the_series(cx: &mut TestAppContext) {
    let (changes, cx) = open(cx, |tabs| tabs.default_value("Section 3"));
    leave_at_the_start(cx);
    click(cx, PREVIOUS);
    assert!(changes.borrow().is_empty());
    click(cx, 200.);
    let opened = changes.borrow().len();
    assert_eq!(opened, 1);
    click(cx, PREVIOUS);
    assert_eq!(changes.borrow().last().unwrap(), "Section 0");
}

#[gpui::test]
fn the_keyboard_keeps_the_tab_clear_of_the_fade(cx: &mut TestAppContext) {
    let (changes, cx) = open(cx, |tabs| tabs);
    click(cx, 60.);
    for ix in 1..9 {
        cx.simulate_keystrokes("right");
        settle(cx);
        let (left, right) = tab(ix);
        assert!(ix == 8 || right <= WIDTH - FADE + 0.6, "aba {ix}: {right}");
        assert!(left >= FADE - 0.6, "aba {ix}: {left}");
    }
    assert_eq!(changes.borrow().len(), 8);
    cx.simulate_keystrokes("home");
    settle(cx);
    assert_eq!(scrolled(), 0.);
    assert_eq!(changes.borrow().last().unwrap(), "Section 0");
}

#[gpui::test]
fn without_activation_the_keys_only_move_the_focus(cx: &mut TestAppContext) {
    let (changes, cx) = open(cx, |tabs| tabs.activate_on_focus(false));
    click(cx, 60.);
    cx.simulate_keystrokes("right");
    settle(cx);
    assert!(changes.borrow().is_empty());
    // O botão clica quando a tecla sobe.
    cx.simulate_keystrokes("enter");
    cx.simulate_event(KeyUpEvent {
        keystroke: Keystroke::parse("enter").unwrap(),
    });
    settle(cx);
    assert_eq!(*changes.borrow(), ["Section 1"]);
}

#[gpui::test]
fn tab_skips_the_arrows(cx: &mut TestAppContext) {
    let (_, cx) = open(cx, |tabs| tabs);
    click(cx, NEXT);
    settle(cx);
    assert!(value("previous").is_some());
    cx.update(|window, cx| window.blur(cx));
    let mut next = || {
        cx.update(|window, cx| {
            window.focus_next(cx);
            window.focused(cx).expect("nada com foco")
        })
    };
    // Só duas paradas, a aba ativa e o painel, com a seta à vista.
    let (tab, panel, again) = (next(), next(), next());
    assert!(tab != panel);
    assert!(tab == again);
}

#[gpui::test]
fn the_active_tab_stays_in_view_when_the_rail_narrows(cx: &mut TestAppContext) {
    let _window = open(cx, |tabs| tabs.default_value("Section 7"));
    let (left, right) = tab(7);
    assert!(left >= 68. && right <= 379., "{left} {right}");
}

#[gpui::test]
fn the_rail_scrolls_sideways_only(cx: &mut TestAppContext) {
    let (_, cx) = open(cx, |tabs| tabs);
    // A roda comum é da página.
    wheel(cx, 0., -100.);
    assert_eq!(scrolled(), 0.);
    wheel(cx, -100., 0.);
    assert!((scrolled() - 100.).abs() < 1., "{}", scrolled());
}

#[gpui::test]
fn the_wheel_takes_over_a_running_slide(cx: &mut TestAppContext) {
    let (_, cx) = open(cx, |tabs| tabs);
    click(cx, NEXT);
    for _ in 0..8 {
        frame(cx);
    }
    let before = scrolled();
    assert!(before > 100.);
    notch(cx, 1.);
    settle(cx);
    assert!(scrolled() < before, "{before} -> {}", scrolled());
}

/// Um passo de 1 px do trackpad também assume.
#[gpui::test]
fn a_slow_trackpad_takes_over_a_running_slide(cx: &mut TestAppContext) {
    let (_, cx) = open(cx, |tabs| tabs);
    click(cx, NEXT);
    for _ in 0..8 {
        frame(cx);
    }
    let before = scrolled();
    for _ in 0..10 {
        wheel_event(cx, ScrollDelta::Pixels(point(px(1.), px(0.))));
        frame(cx);
    }
    assert!(
        (before - 10. - scrolled()).abs() < 1.,
        "{before} -> {}",
        scrolled()
    );
}

/// E a seta assume uma roda que ainda anda.
#[gpui::test]
fn an_arrow_takes_over_a_running_wheel(cx: &mut TestAppContext) {
    let (_, cx) = open(cx, |tabs| tabs);
    notch(cx, -1.);
    frame(cx);
    frame(cx);
    let from = scrolled();
    click(cx, NEXT);
    settle(cx);
    let moved = scrolled() - from;
    assert!((300. ..340.).contains(&moved), "{moved}");
}

/// Os retângulos pintados, na ordem.
fn quads(cx: &mut VisualTestContext) -> Vec<gpui::Quad> {
    cx.update(|window, _| window.painted_quads())
}

#[gpui::test]
fn without_arrows_only_the_fade_is_left(cx: &mut TestAppContext) {
    let (_, cx) = open(cx, |tabs| tabs.arrows(false));
    wheel(cx, -100., 0.);
    assert_eq!((value("previous"), value("next")), (None, None));
    assert!((scrolled() - 100.).abs() < 1.);
    // As colunas de um pixel, cada vez mais fracas para dentro.
    let mut columns: Vec<(i32, f32)> = quads(cx)
        .iter()
        .filter(|quad| {
            device(quad.content_mask.bounds.size.width) <= 1. && quad.border_color.a > 0.
        })
        .map(|quad| {
            let x = device(quad.content_mask.bounds.origin.x);
            (x as i32, quad.border_color.a)
        })
        .collect();
    columns.sort_by(|a, b| a.partial_cmp(b).unwrap());
    columns.dedup_by_key(|column| column.0);
    let (left, right): (Vec<_>, Vec<_>) = columns.into_iter().partition(|(x, _)| *x < 100);
    assert!(left.len() > 30 && right.len() > 30, "{left:?} {right:?}");
    assert!(left.windows(2).all(|pair| pair[0].1 >= pair[1].1));
    assert!(right.windows(2).all(|pair| pair[0].1 <= pair[1].1));
}

fn edges(quad: &gpui::Quad) -> [f32; 4] {
    let b = quad.border_widths;
    [b.top, b.right, b.bottom, b.left].map(device)
}

fn sides(quad: &gpui::Quad) -> [f32; 4] {
    let b = quad.bounds;
    [b.top(), b.right(), b.bottom(), b.left()].map(device)
}

/// De onde a onde um retângulo aparece. O GPUI o pinta em pedaços (o meio e
/// quatro tiras), cada um com o seu recorte.
fn visible(quads: &[gpui::Quad], quad: &gpui::Quad) -> (f32, f32) {
    quads
        .iter()
        .filter(|piece| piece.bounds == quad.bounds)
        .map(|piece| piece.content_mask.bounds)
        .fold((f32::MAX, f32::MIN), |(from, to), mask| {
            (from.min(device(mask.left())), to.max(device(mask.right())))
        })
}

struct Shape {
    quads: Vec<gpui::Quad>,
    body: gpui::Quad,
    left_foot: Option<gpui::Quad>,
    right_foot: Option<gpui::Quad>,
    panel: gpui::Quad,
}

/// As caixas da aba ativa e do painel, pela forma: a aba não tem borda
/// embaixo; um pé só tem a de baixo e a de um lado.
fn shape(cx: &mut VisualTestContext) -> Shape {
    let quads = quads(cx);
    let find = |test: &dyn Fn([bool; 4]) -> bool| {
        quads
            .iter()
            .find(|quad| test(edges(quad).map(|edge| edge > 0.)))
            .copied()
    };
    let bar = quads
        .iter()
        .position(|quad| edges(quad).iter().all(|edge| *edge > 0.))
        .unwrap();
    let panel = quads[bar + 1..]
        .iter()
        .find(|quad| {
            edges(quad).iter().all(|edge| *edge > 0.)
                && quad.bounds.size.width == quads[bar].bounds.size.width
                && quad.bounds.top() > quads[bar].bounds.top()
        })
        .unwrap();
    Shape {
        body: find(&|[top, right, bottom, left]| top && right && !bottom && left).unwrap(),
        left_foot: find(&|[top, right, bottom, left]| !top && right && bottom && !left),
        right_foot: find(&|[top, right, bottom, left]| !top && !right && bottom && left),
        panel: *panel,
        quads,
    }
}

/// Defeito de 29/12/2026: a 150%, os pés saíam 1 pixel fora do lugar.
#[gpui::test]
fn the_feet_meet_the_tab_and_the_panel_at_every_scale(cx: &mut TestAppContext) {
    let (_, cx) = open(cx, |tabs| tabs.default_value("Section 1"));
    for scale in [1., 1.125, 1.25, 1.5, 1.75, 2., 2.5, 3.] {
        cx.simulate_scale_factor_change(scale);
        settle(cx);
        let shape = shape(cx);
        let [_, right, bottom, left] = sides(&shape.body);
        let line = edges(&shape.body)[3];
        for (foot, is_left) in [(shape.left_foot, true), (shape.right_foot, false)] {
            let foot = foot.unwrap();
            let [_, foot_right, foot_bottom, foot_left] = sides(&foot);
            // A linha do pé continua a do lado e a de cima do painel.
            if is_left {
                assert_eq!(foot_right, left + line, "esquerdo a {scale}");
            } else {
                assert_eq!(foot_left, right - line, "direito a {scale}");
            }
            assert_eq!(foot_bottom, bottom, "a {scale}");
            assert_eq!(edges(&foot)[2], line);
            assert_eq!(sides(&shape.panel)[0] + edges(&shape.panel)[0], bottom);
            // O recorte cai em pixels inteiros, com o tamanho do canto.
            let (from, to) = visible(&shape.quads, &foot);
            let radius: f32 = if is_left {
                device(foot.corner_radii.bottom_right)
            } else {
                device(foot.corner_radii.bottom_left)
            };
            assert_eq!(to - from, radius, "a {scale}");
        }
    }
}

/// A última aba perto da borda: o pé acaba antes de o canto do painel começar.
#[gpui::test]
fn the_last_foot_leaves_room_for_the_panel_corner(cx: &mut TestAppContext) {
    let (_, cx) = open_with(cx, || sections(0..3).default_value("Section 2"));
    let end = tab(2).1;
    for gap in [1., 4., 10., 20., 23., 40.] {
        resize(cx, end + gap);
        let shape = shape(cx);
        let corner = device(shape.panel.corner_radii.top_right);
        let straight = sides(&shape.panel)[1] - corner;
        if let Some(foot) = shape.right_foot {
            let (_, stop) = visible(&shape.quads, &foot);
            assert!(stop <= straight + 0.01, "folga {gap}: {stop} > {straight}");
        } else {
            // Encostada: sem fresta.
            assert!(gap < 8.);
            assert_eq!(sides(&shape.body)[1], sides(&shape.panel)[1], "folga {gap}");
        }
    }
    resize(cx, end);
    assert!(shape(cx).right_foot.is_none());
}

#[gpui::test]
fn tabs_added_before_the_active_one_do_not_hide_it(cx: &mut TestAppContext) {
    let range = changing(5..9);
    let (_, cx) = open_with(cx, {
        let range = range.clone();
        move || sections(range.borrow().clone()).default_value("Section 5")
    });
    *range.borrow_mut() = 0..9;
    settle(cx);
    in_view(5, WIDTH);
}

#[gpui::test]
fn a_value_that_arrives_late_comes_into_view(cx: &mut TestAppContext) {
    let range = changing(0..8);
    let (_, cx) = open_with(cx, {
        let range = range.clone();
        move || sections(range.borrow().clone()).value("Section 8")
    });
    *range.borrow_mut() = 0..9;
    settle(cx);
    in_view(8, WIDTH);
}

#[gpui::test]
fn longer_labels_and_a_new_value_at_once(cx: &mut TestAppContext) {
    let long = Rc::new(RefCell::new(false));
    let (_, cx) = open_with(cx, {
        let long = long.clone();
        move || {
            let long = *long.borrow();
            let suffix = if long { " with a longer name" } else { "" };
            (0..9)
                .fold(FolderTabs::new("t"), |tabs, ix| {
                    let name = format!("Section {ix}");
                    tabs.tab(TabsTab::new(name.clone()).label(format!("{name}{suffix}")))
                })
                .value(if long { "Section 6" } else { "Section 0" })
        }
    });
    *long.borrow_mut() = true;
    settle(cx);
    in_view(6, WIDTH);
}

#[gpui::test]
fn the_focused_tab_stays_in_view_when_the_rail_narrows(cx: &mut TestAppContext) {
    let (_, cx) = open(cx, |tabs| tabs.activate_on_focus(false));
    click(cx, 60.);
    cx.simulate_keystrokes("end");
    settle(cx);
    in_view(8, WIDTH);
    resize(cx, 300.);
    in_view(8, 300.);
}

#[gpui::test]
fn the_focus_of_a_removed_tab_goes_to_the_active_one(cx: &mut TestAppContext) {
    let range = changing(0..3);
    let (changes, cx) = open_with(cx, {
        let range = range.clone();
        move || sections(range.borrow().clone())
    });
    click(cx, tab(2).0 + 20.);
    *range.borrow_mut() = 0..2;
    settle(cx);
    cx.simulate_keystrokes("right");
    settle(cx);
    assert_eq!(*changes.borrow(), ["Section 2", "Section 1"]);
}

#[gpui::test]
fn a_removed_tab_does_not_come_back_hovered(cx: &mut TestAppContext) {
    let range = changing(0..3);
    let (_, cx) = open_with(cx, {
        let range = range.clone();
        move || sections(range.borrow().clone())
    });
    cx.simulate_mouse_move(at(tab(2).0 + 20.), None, Modifiers::default());
    frame(cx);
    assert_eq!(value("tab-2"), Some(0.5));
    *range.borrow_mut() = 0..2;
    frame(cx);
    cx.simulate_mouse_move(point(px(200.), px(150.)), None, Modifiers::default());
    *range.borrow_mut() = 0..3;
    settle(cx);
    assert_eq!(value("tab-2"), Some(0.));
}

/// Vai e volta ao começo pelas setas: a da esquerda acabou de sumir.
fn leave_at_the_start(cx: &mut VisualTestContext) {
    click(cx, NEXT);
    settle(cx);
    click(cx, PREVIOUS);
    click(cx, PREVIOUS);
    for _ in 0..26 {
        frame(cx);
    }
    assert_eq!(scrolled(), 0.);
    assert_eq!(value("previous"), None);
}

/// A 112,5%, a seta começa meio pixel antes da conta em px.
#[gpui::test]
fn the_edge_of_an_arrow_belongs_to_it(cx: &mut TestAppContext) {
    let (changes, cx) = open(cx, |tabs| tabs.default_value("Section 3"));
    cx.simulate_scale_factor_change(1.125);
    settle(cx);
    leave_at_the_start(cx);
    let edge = point(px(20.), px(3.7));
    cx.simulate_mouse_down(edge, MouseButton::Left, Modifiers::default());
    cx.simulate_mouse_up(edge, MouseButton::Left, Modifiers::default());
    frame(cx);
    assert!(changes.borrow().is_empty(), "{changes:?}");
}

/// Encostada noutra peça, cada lado fica reto e sem linha; os outros, iguais.
#[gpui::test]
fn an_attached_side_is_straight_at_every_scale(cx: &mut TestAppContext) {
    let all = |on| Edges::all(on);
    let left = Edges {
        left: true,
        ..Edges::default()
    };
    let top = Edges {
        top: true,
        ..Edges::default()
    };
    let bottom = Edges {
        bottom: true,
        ..Edges::default()
    };
    let mut panels = 0;
    for (what, sides, value) in [
        ("embaixo", bottom, "Section 1"),
        ("tudo, primeira", all(true), "Section 0"),
        ("tudo, do meio", all(true), "Section 1"),
        ("tudo, última", all(true), "Section 2"),
        ("esquerda", left, "Section 0"),
        ("em cima", top, "Section 0"),
        ("nada", all(false), "Section 0"),
    ] {
        let (_, cx) = open_with(cx, move || {
            sections(0..3).attached(sides).default_value(value)
        });
        let end = tab(2).1;
        resize(cx, end);
        for scale in [1., 1.25, 1.5, 2.] {
            cx.simulate_scale_factor_change(scale);
            settle(cx);
            let what = format!("{what} a {scale}");
            let quads = quads(cx);
            let width = quads
                .iter()
                .map(|q| q.bounds.right().as_f32())
                .fold(0., f32::max);
            // A faixa, o painel e a aba, no lado em que tocam a borda.
            for quad in quads.iter().filter(|quad| {
                quad.content_mask.bounds.size.width.as_f32() >= width - 1.
                    && quad.bounds.size.height.as_f32() > 20. * scale
                    && quad.border_widths != Default::default()
            }) {
                let [up, right, down, left] = edges(quad);
                let c = quad.corner_radii;
                let [at_left, at_right] = [
                    quad.bounds.left().as_f32() <= 0.5,
                    quad.bounds.right().as_f32() >= width - 0.5,
                ];
                let at_top = quad.bounds.top().as_f32() <= 0.5;
                let height = quads
                    .iter()
                    .map(|q| q.bounds.bottom().as_f32())
                    .fold(0., f32::max);
                // O painel: vai até o fim embaixo e de um lado ao outro.
                if at_left && at_right && quad.bounds.bottom().as_f32() >= height - 0.5 {
                    panels += 1;
                    assert_eq!(down == 0., sides.bottom, "{what}: {quad:?}");
                    let flat = [sides.left || sides.bottom, sides.right || sides.bottom];
                    let round = [c.bottom_left, c.bottom_right].map(|c| c.as_f32() == 0.);
                    assert_eq!(round, flat, "{what}: {quad:?}");
                }
                if at_left {
                    assert_eq!(left == 0., sides.left, "{what}: {quad:?}");
                }
                if at_right {
                    assert_eq!(right == 0., sides.right, "{what}: {quad:?}");
                }
                if at_top {
                    assert_eq!(up == 0., sides.top, "{what}: {quad:?}");
                }
                if at_left && at_top {
                    let flat = sides.left || sides.top;
                    assert_eq!(c.top_left.as_f32() == 0., flat, "{what}: {quad:?}");
                }
                if at_right && at_top {
                    let flat = sides.right || sides.top;
                    assert_eq!(c.top_right.as_f32() == 0., flat, "{what}: {quad:?}");
                }
            }
        }
    }
    assert!(panels >= 7 * 4, "{panels}");
}

/// A opacidade da seta não salta ao clicar perto da ponta.
#[gpui::test]
fn the_arrow_fades_from_where_it_was(cx: &mut TestAppContext) {
    let (_, cx) = open(cx, |tabs| tabs);
    cx.simulate_scale_factor_change(1.);
    settle(cx);
    wheel(cx, -5000., 0.);
    wheel(cx, 10., 0.);
    let x = f32::from(part("next").unwrap().center().x);
    cx.simulate_mouse_move(at(x), None, Modifiers::default());
    settle(cx);
    let alpha = |cx: &mut VisualTestContext| {
        // A borda da seta: a única caixa redonda deste tamanho ali.
        quads(cx)
            .iter()
            .filter(|quad| {
                let b = quad.bounds;
                b.left().as_f32() <= x
                    && b.right().as_f32() >= x
                    && (20. ..=34.).contains(&b.size.width.as_f32())
                    && (20. ..=34.).contains(&b.size.height.as_f32())
                    && quad.border_color.a > 0.
                    && quad.corner_radii.top_left.as_f32() > 0.
            })
            .map(|quad| quad.border_color.a)
            .fold(0., f32::max)
    };
    let before = alpha(cx);
    assert!(before > 0.);
    click(cx, x);
    let after = alpha(cx);
    assert!(after > before * 0.7, "{before} -> {after}");
    settle(cx);
    assert_eq!(alpha(cx), 0.);
}

/// Um fiapo de letra aparecia fora da faixa, em cima da linha da vizinha: a borda
/// caía em 1546,0001 pixels, e o recorte ia até 1547.
#[gpui::test]
fn no_tab_is_painted_past_the_rail(cx: &mut TestAppContext) {
    let mut seen = 0;
    for step in 0..40 {
        let left = 1. + step as f32 * 7.3;
        let (_, cx) = open_with(cx, move || {
            sections(0..9)
                .default_value("Section 0")
                .ml(px(left))
                .w(px(300.))
        });
        cx.simulate_scale_factor_change(1.5);
        resize(cx, 900.);
        settle(cx);
        let list = part("list").unwrap();
        let end = (f32::from(list.right()) * 1.5).round();
        // As linhas entre as abas são pintadas com elas.
        for quad in quads(cx).iter().filter(|quad| {
            let size = quad.bounds.size;
            size.width.as_f32() <= 2. && size.height.as_f32() <= 26.
        }) {
            seen += 1;
            let mask = quad.content_mask.bounds.right().as_f32();
            assert!(mask <= end, "a {left}: {mask} passa de {end}");
        }
    }
    assert!(seen >= 40, "{seen}");
}

#[gpui::test]
fn a_narrow_rail_drops_the_arrows_and_still_scrolls(cx: &mut TestAppContext) {
    let (_, cx) = open(cx, |tabs| tabs);
    resize(cx, 40.);
    wheel(cx, -200., 0.);
    assert!((scrolled() - 200.).abs() < 1., "{}", scrolled());
    assert_eq!((part("previous"), part("next")), (None, None));
    // No meio da faixa, as abas aparecem.
    let covered = quads(cx).iter().any(|quad| {
        let mask = quad.content_mask.bounds;
        quad.border_color.a > 0.
            && device(mask.left()) < 20.
            && device(mask.right()) > 20.
            && device(mask.size.width) < 39.
    });
    assert!(!covered);
    // Com lugar para as duas, elas não se tocam.
    resize(cx, 110.);
    let (previous, next) = (part("previous").unwrap(), part("next").unwrap());
    assert!(previous.right() < next.left());
}

/// Um pixel da tela a mais já é uma aba cortada.
#[gpui::test]
fn one_hidden_pixel_shows_the_arrow(cx: &mut TestAppContext) {
    let (_, cx) = open_with(cx, || sections(0..5));
    cx.simulate_scale_factor_change(3.);
    settle(cx);
    let end = tab(4).1;
    resize(cx, end - 1. / 3.);
    assert_eq!(value("next"), Some(1.));
    resize(cx, end);
    assert_eq!(value("next"), None);
}

/// Dois valores iguais são erro de quem usa, mas a tela não pode travar: antes,
/// cada quadro pedia outro, e este teste não acabava.
#[gpui::test]
fn repeated_values_do_not_redraw_forever(cx: &mut TestAppContext) {
    let (changes, cx) = open_with(cx, || {
        sections(0..3).tab(TabsTab::new("Section 0").label("Again"))
    });
    cx.simulate_accessibility_activation();
    settle(cx);
    click(cx, tab(1).0 + 20.);
    click(cx, tab(3).0 + 20.);
    assert_eq!(*changes.borrow(), ["Section 1", "Section 0"]);
}

fn tree(cx: &mut VisualTestContext) -> String {
    cx.simulate_accessibility_activation();
    settle(cx);
    cx.update(|window, _| window.debug_a11y_tree_json())
        .unwrap()
}

#[gpui::test]
fn a_screen_reader_hears_the_name_of_a_tab(cx: &mut TestAppContext) {
    let (_, cx) = open(cx, |tabs| {
        tabs.tab(
            TabsTab::new("plain")
                .icon(IconName::Users)
                .label("Only text"),
        )
        .tab(
            TabsTab::new("named")
                .label("Short")
                .accessibility_label("The long name"),
        )
    });
    let tree = tree(cx);
    assert!(tree.contains("Only text"), "{tree}");
    assert!(tree.contains("The long name"));
    assert!(!tree.contains("Short"));
}

#[gpui::test]
fn the_focus_ring_is_over_the_tab(cx: &mut TestAppContext) {
    let (_, cx) = open_with(cx, || {
        sections(0..3).activate_on_focus(false).tab(
            TabsTab::new("own")
                .label("Own background")
                .bg(gpui::rgb(0xff0000)),
        )
    });
    click(cx, 60.);
    cx.simulate_keystrokes("end");
    settle(cx);
    let (left, _) = tab(3);
    let quads = quads(cx);
    // A janela de teste está a 200%.
    let at_tab = |quad: &&gpui::Quad| (device(quad.bounds.left()) / 2. - left - 4.).abs() < 1.;
    let ring = quads
        .iter()
        .position(|quad| at_tab(&quad) && edges(quad).iter().all(|edge| *edge == 4.))
        .expect("sem anel");
    let own = quads
        .iter()
        .position(|quad| at_tab(&quad) && edges(quad) == [0.; 4])
        .expect("sem fundo próprio");
    assert!(ring > own);
}

#[gpui::test]
fn a_tab_keeps_its_own_size(cx: &mut TestAppContext) {
    let (_, cx) = open_with(cx, || {
        FolderTabs::new("t")
            .tab(TabsTab::new("a").label("Same").size(TabsSize::Sm))
            .tab(TabsTab::new("b").label("Same"))
            .tab(TabsTab::new("c").label("Same").size(TabsSize::Lg))
    });
    settle(cx);
    let width = |ix| tab(ix).1 - tab(ix).0;
    assert!(width(0) < width(1) && width(1) < width(2));
    // A faixa tem a altura da maior.
    assert_eq!(part("list").unwrap().size.height, px(44.));
}

/// Pixels da tela.
fn device(value: gpui::ScaledPixels) -> f32 {
    value.as_f32()
}
