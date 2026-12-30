//! A roda de opções: clicar e clicar, segurar e soltar, o botão do meio, as
//! bordas da janela e o teclado.

use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

use coss_gpui::kit::{
    AnyElement, App, AppContext as _, Context, FocusHandle, InputEvent as _,
    InteractiveElement as _, IntoElement, Modifiers, MouseButton, MouseDownEvent, MouseMoveEvent,
    MouseUpEvent, ParentElement as _, Pixels, Point, Render, StatefulInteractiveElement as _,
    Styled as _, Window, div, point, prelude::FluentBuilder as _, px, size,
};
use coss_gpui::{RadialMenu, RadialMenuItem, RadialMenuStyle};
use gpui::{TestAppContext, VisualTestContext};

type Log = Rc<RefCell<Vec<String>>>;
type Build = Rc<dyn Fn(&mut Window, &mut App) -> AnyElement>;

struct Ghost;

impl Render for Ghost {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
    }
}

struct View(Build);

impl Render for View {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div().size_full().relative().child((self.0)(window, cx))
    }
}

#[derive(Clone, Copy)]
struct Setup {
    at: (f32, f32),
    removable: bool,
    button: MouseButton,
    draggable: bool,
}

const MIDDLE: Setup = Setup {
    at: (280., 280.),
    removable: true,
    button: MouseButton::Left,
    draggable: false,
};

/// Uma casa de 40 px em `at`, com quatro opções (cima, direita, baixo,
/// esquerda); a de baixo está desabilitada.
fn open(cx: &mut TestAppContext, setup: Setup) -> (&mut VisualTestContext, Log, FocusHandle) {
    cx.update(coss_gpui::init);
    let executor = cx.executor();
    coss_gpui::clock::set_source(Some(Box::new(move || executor.now())));
    let log = Log::default();
    let focus = cx.update(|cx| cx.focus_handle());
    let build: Build = Rc::new({
        let (log, focus) = (log.clone(), focus.clone());
        move |_, _| {
            let note = |text: &'static str| {
                let log = log.clone();
                move |_: &mut Window, _: &mut App| log.borrow_mut().push(text.into())
            };
            let changes = log.clone();
            let cell = div()
                .id("cell")
                .size(px(40.))
                .track_focus(&focus.clone().tab_stop(true))
                .when(setup.draggable, |cell| {
                    cell.on_drag((), |_, _, _, cx| cx.new(|_| Ghost))
                });
            let menu = RadialMenu::new("wheel", cell)
                .mouse_button(setup.button)
                .item(RadialMenuItem::new("up").on_click(note("up")))
                .item(RadialMenuItem::new("right").on_click(note("right")))
                .item(
                    RadialMenuItem::new("down")
                        .disabled(true)
                        .on_click(note("down")),
                )
                .item(RadialMenuItem::new("left").on_click(note("left")))
                .on_open_change(move |open, _, _| {
                    changes
                        .borrow_mut()
                        .push(if open { "open" } else { "close" }.into())
                })
                .when(setup.removable, |menu| menu.on_remove(note("remove")));
            div()
                .absolute()
                .left(px(setup.at.0))
                .top(px(setup.at.1))
                .child(menu)
                .into_any_element()
        }
    });
    let (_, cx) = cx.add_window_view(move |_, _| View(build));
    cx.simulate_resize(size(px(600.), px(600.)));
    settle(cx);
    (cx, log, focus)
}

fn settle(cx: &mut VisualTestContext) {
    for _ in 0..15 {
        cx.executor().advance_clock(Duration::from_millis(16));
        cx.update(|window, cx| {
            window.refresh();
            window.draw(cx).clear(cx)
        });
        cx.run_until_parked();
    }
}

fn at(x: f32, y: f32) -> Point<Pixels> {
    point(px(x), px(y))
}

fn down(cx: &mut VisualTestContext, x: f32, y: f32, button: MouseButton, count: usize) {
    cx.simulate_event(MouseDownEvent {
        position: at(x, y),
        modifiers: Modifiers::none(),
        button,
        click_count: count,
        first_mouse: false,
    });
    settle(cx);
}

fn up(cx: &mut VisualTestContext, x: f32, y: f32, button: MouseButton, count: usize) {
    cx.simulate_event(MouseUpEvent {
        position: at(x, y),
        modifiers: Modifiers::none(),
        button,
        click_count: count,
    });
    settle(cx);
}

fn hover(cx: &mut VisualTestContext, x: f32, y: f32, held: Option<MouseButton>) {
    cx.simulate_mouse_move(at(x, y), held, Modifiers::none());
    settle(cx);
}

/// Os eventos seguidos, sem nenhum quadro entre eles.
fn flick(cx: &mut VisualTestContext, from: (f32, f32), to: (f32, f32)) {
    let left = MouseButton::Left;
    let modifiers = Modifiers::none();
    cx.update(|window, cx| {
        let down = MouseDownEvent {
            position: at(from.0, from.1),
            modifiers,
            button: left,
            click_count: 1,
            first_mouse: false,
        };
        let moved = MouseMoveEvent {
            position: at(to.0, to.1),
            pressed_button: Some(left),
            modifiers,
        };
        let up = MouseUpEvent {
            position: at(to.0, to.1),
            modifiers,
            button: left,
            click_count: 1,
        };
        window.dispatch_event(down.to_platform_input(), cx);
        window.dispatch_event(moved.to_platform_input(), cx);
        window.dispatch_event(up.to_platform_input(), cx);
    });
    settle(cx);
}

fn click(cx: &mut VisualTestContext, x: f32, y: f32) {
    hover(cx, x, y, None);
    down(cx, x, y, MouseButton::Left, 1);
    up(cx, x, y, MouseButton::Left, 1);
}

fn press(cx: &mut VisualTestContext, keys: &str) {
    cx.simulate_keystrokes(keys);
    settle(cx);
}

fn take(log: &Log) -> Vec<String> {
    std::mem::take(&mut *log.borrow_mut())
}

#[gpui::test]
fn a_click_opens_and_another_picks(cx: &mut TestAppContext) {
    let (cx, log, _) = open(cx, MIDDLE);
    click(cx, 300., 300.);
    assert_eq!(take(&log), ["open"], "o clique parado só abre");
    click(cx, 380., 300.);
    assert_eq!(take(&log), ["close", "right"]);
    // De novo, no botão do meio.
    click(cx, 300., 300.);
    click(cx, 300., 300.);
    assert_eq!(take(&log), ["open", "close", "remove"]);
}

#[gpui::test]
fn a_double_click_only_opens(cx: &mut TestAppContext) {
    let (cx, log, _) = open(cx, MIDDLE);
    click(cx, 300., 300.);
    down(cx, 300., 300., MouseButton::Left, 2);
    up(cx, 300., 300., MouseButton::Left, 2);
    assert_eq!(take(&log), ["open"], "o segundo clique não remove");
    click(cx, 300., 300.);
    assert_eq!(take(&log), ["close", "remove"]);
}

#[gpui::test]
fn holding_picks_by_direction(cx: &mut TestAppContext) {
    let left = MouseButton::Left;
    // Dentro da roda, e bem fora dela.
    for (x, y, picked) in [
        (300., 230., "up"),
        (590., 310., "right"),
        (5., 290., "left"),
    ] {
        let (cx, log, _) = open(cx, MIDDLE);
        down(cx, 300., 300., left, 1);
        hover(cx, x, y, Some(left));
        up(cx, x, y, left, 1);
        assert_eq!(take(&log), ["open", "close", picked]);
    }
}

#[gpui::test]
fn holding_and_coming_back(cx: &mut TestAppContext) {
    let left = MouseButton::Left;
    for removable in [true, false] {
        let (cx, log, _) = open(
            cx,
            Setup {
                removable,
                ..MIDDLE
            },
        );
        down(cx, 300., 300., left, 1);
        hover(cx, 380., 300., Some(left));
        hover(cx, 302., 300., Some(left));
        up(cx, 302., 300., left, 1);
        if removable {
            assert_eq!(take(&log), ["open", "close", "remove"]);
        } else {
            assert_eq!(take(&log), ["open", "close"], "desistiu");
        }
    }
}

#[gpui::test]
fn a_disabled_option_keeps_the_wheel(cx: &mut TestAppContext) {
    let left = MouseButton::Left;
    let (cx, log, _) = open(cx, MIDDLE);
    down(cx, 300., 300., left, 1);
    hover(cx, 300., 380., Some(left));
    up(cx, 300., 380., left, 1);
    click(cx, 300., 380.);
    assert_eq!(take(&log), ["open"]);
    click(cx, 220., 300.);
    assert_eq!(take(&log), ["close", "left"]);
}

#[gpui::test]
fn a_click_outside_closes(cx: &mut TestAppContext) {
    let (cx, log, _) = open(cx, MIDDLE);
    // Longe, e no canto da caixa, fora do círculo.
    for (x, y) in [(20., 20.), (300. + 118., 300. + 118.)] {
        click(cx, 300., 300.);
        click(cx, x, y);
        assert_eq!(take(&log), ["open", "close"]);
    }
}

#[gpui::test]
fn a_release_that_never_arrived(cx: &mut TestAppContext) {
    let left = MouseButton::Left;
    let (cx, log, _) = open(cx, MIDDLE);
    down(cx, 300., 300., left, 1);
    // O ponteiro volta sem o botão: a roda espera um clique.
    hover(cx, 380., 300., None);
    up(cx, 380., 300., left, 1);
    assert_eq!(take(&log), ["open"]);
    click(cx, 380., 300.);
    assert_eq!(take(&log), ["close", "right"]);
}

#[gpui::test]
fn near_the_edge_the_center_moves(cx: &mut TestAppContext) {
    let corner = Setup {
        at: (0., 0.),
        ..MIDDLE
    };
    let (cx, log, _) = open(cx, corner);
    // A roda fica a 5 px das bordas: o centro vai para (133, 133).
    click(cx, 20., 20.);
    assert_eq!(take(&log), ["open"]);
    click(cx, 133., 60.);
    assert_eq!(take(&log), ["close", "up"]);
    click(cx, 20., 20.);
    click(cx, 133., 133.);
    assert_eq!(take(&log), ["open", "close", "remove"]);
}

#[gpui::test]
fn the_keyboard_goes_around(cx: &mut TestAppContext) {
    let (cx, log, focus) = open(cx, MIDDLE);
    cx.update(|window, cx| focus.focus(window, cx));
    settle(cx);
    // Abre com a primeira destacada; a desabilitada fica de fora.
    for (keys, picked) in [
        ("enter enter", "up"),
        ("enter right enter", "right"),
        ("enter right right enter", "left"),
        ("enter left enter", "remove"),
        ("enter end enter", "remove"),
        ("enter pagedown pageup space", "up"),
        ("enter delete", "remove"),
    ] {
        for key in keys.split(' ') {
            press(cx, key);
        }
        assert_eq!(take(&log), ["open", "close", picked], "{keys}");
        assert!(
            cx.update(|window, _| focus.is_focused(window)),
            "{keys}: o foco volta ao gatilho"
        );
    }
    press(cx, "enter");
    press(cx, "escape");
    assert_eq!(take(&log), ["open", "close"]);
}

#[gpui::test]
fn the_right_button_opens(cx: &mut TestAppContext) {
    let right = MouseButton::Right;
    let (cx, log, focus) = open(
        cx,
        Setup {
            button: right,
            ..MIDDLE
        },
    );
    click(cx, 300., 300.);
    assert!(take(&log).is_empty(), "o esquerdo fica com o conteúdo");
    down(cx, 300., 300., right, 1);
    up(cx, 300., 300., right, 1);
    click(cx, 380., 300.);
    assert_eq!(take(&log), ["open", "close", "right"]);
    down(cx, 300., 300., right, 1);
    hover(cx, 300., 200., Some(right));
    up(cx, 300., 200., right, 1);
    assert_eq!(take(&log), ["open", "close", "up"]);
    cx.update(|window, cx| focus.focus(window, cx));
    settle(cx);
    press(cx, "enter");
    assert!(take(&log).is_empty());
    press(cx, "shift-f10");
    press(cx, "enter");
    assert_eq!(take(&log), ["open", "close", "up"]);
}

/// O nome tem a altura da linha dele, com um ícone ou com uma foto maior.
#[gpui::test]
fn a_tall_drawing_does_not_squeeze_the_name(cx: &mut TestAppContext) {
    cx.update(coss_gpui::init);
    coss_gpui::probe::enable();
    let executor = cx.executor();
    coss_gpui::clock::set_source(Some(Box::new(move || executor.now())));
    let build: Build = Rc::new(|_, _| {
        let cell = div().size(px(40.));
        let options =
            (0..5).map(|ix| RadialMenuItem::new(format!("Name {ix}")).child(div().size(px(36.))));
        div()
            .absolute()
            .left(px(280.))
            .top(px(280.))
            .child(RadialMenu::new("wheel", cell).items(options))
            .into_any_element()
    });
    let (_, cx) = cx.add_window_view(move |_, _| View(build));
    cx.simulate_resize(size(px(600.), px(600.)));
    settle(cx);
    click(cx, 300., 300.);
    let heights: Vec<f32> = coss_gpui::probe::parts()
        .iter()
        .filter(|part| part.kind == "radial-name")
        .map(|part| f32::from(part.bounds.size.height))
        .collect();
    assert_eq!(heights, [16.; 5]);
}

#[gpui::test]
fn a_double_click_with_a_wobble_only_opens(cx: &mut TestAppContext) {
    // No meio, e no canto da janela, onde a roda vai para dentro.
    for place in [(280., 280.), (0., 0.)] {
        let (cx, log, _) = open(
            cx,
            Setup {
                at: place,
                ..MIDDLE
            },
        );
        let (x, y) = (place.0 + 20., place.1 + 20.);
        click(cx, x, y);
        hover(cx, x + 12., y, None);
        hover(cx, x, y, None);
        down(cx, x, y, MouseButton::Left, 2);
        up(cx, x, y, MouseButton::Left, 2);
        assert_eq!(take(&log), ["open"]);
    }
}

#[gpui::test]
fn a_flick_faster_than_a_frame_picks(cx: &mut TestAppContext) {
    let (cx, log, _) = open(cx, MIDDLE);
    flick(cx, (300., 300.), (380., 300.));
    assert_eq!(take(&log), ["open", "close", "right"]);
    // Sem andar, só abre, e a roda não fica presa ao botão.
    flick(cx, (300., 300.), (300., 300.));
    assert_eq!(take(&log), ["open"]);
    hover(cx, 380., 300., Some(MouseButton::Left));
    up(cx, 380., 300., MouseButton::Left, 1);
    assert!(take(&log).is_empty());
}

#[gpui::test]
fn near_the_edge_a_drag_never_picks_the_other_side(cx: &mut TestAppContext) {
    let left = MouseButton::Left;
    let edge = Setup {
        at: (0., 280.),
        ..MIDDLE
    };
    let (cx, log, _) = open(cx, edge);
    // O centro vai para (133, 300): o aperto cai na fatia da esquerda.
    down(cx, 20., 300., left, 1);
    hover(cx, 60., 300., Some(left));
    up(cx, 60., 300., left, 1);
    assert_eq!(take(&log), ["open"], "a roda espera um clique");
    click(cx, 60., 300.);
    assert_eq!(take(&log), ["close", "left"]);
    down(cx, 20., 300., left, 1);
    hover(cx, 200., 300., Some(left));
    up(cx, 200., 300., left, 1);
    assert_eq!(take(&log), ["open", "close", "right"]);
}

#[gpui::test]
fn only_the_left_button_removes(cx: &mut TestAppContext) {
    let (left, right) = (MouseButton::Left, MouseButton::Right);
    let (cx, log, _) = open(cx, MIDDLE);
    click(cx, 300., 300.);
    down(cx, 300., 300., left, 1);
    down(cx, 300., 300., right, 1);
    up(cx, 300., 300., right, 1);
    assert_eq!(take(&log), ["open"]);
    up(cx, 300., 300., left, 1);
    // O canto da caixa do botão, fora do círculo.
    click(cx, 318., 318.);
    assert!(!take(&log).contains(&"remove".to_string()));
}

#[gpui::test]
fn another_button_does_not_cancel_the_gesture(cx: &mut TestAppContext) {
    let (left, right) = (MouseButton::Left, MouseButton::Right);
    let (cx, log, _) = open(
        cx,
        Setup {
            button: right,
            ..MIDDLE
        },
    );
    down(cx, 300., 300., right, 1);
    hover(cx, 330., 300., Some(left));
    hover(cx, 380., 300., Some(right));
    up(cx, 380., 300., right, 1);
    assert_eq!(take(&log), ["open", "close", "right"]);
}

#[gpui::test]
fn a_draggable_trigger_keeps_its_drag(cx: &mut TestAppContext) {
    let left = MouseButton::Left;
    let setup = Setup {
        draggable: true,
        ..MIDDLE
    };
    let (cx, log, _) = open(cx, setup);
    down(cx, 300., 300., left, 1);
    hover(cx, 310., 300., Some(left));
    hover(cx, 380., 300., Some(left));
    assert_eq!(take(&log), ["open", "close"]);
    assert!(
        cx.update(|_, cx| cx.has_active_drag()),
        "o arraste continua"
    );
    up(cx, 380., 300., left, 1);
    click(cx, 300., 300.);
    click(cx, 380., 300.);
    assert_eq!(take(&log), ["open", "close", "right"]);
}

#[gpui::test]
fn tab_leaves_the_wheel(cx: &mut TestAppContext) {
    for key in ["tab", "shift-tab"] {
        let (cx, log, focus) = open(cx, MIDDLE);
        cx.update(|window, cx| focus.focus(window, cx));
        settle(cx);
        press(cx, "enter");
        press(cx, key);
        assert_eq!(take(&log), ["open", "close"]);
        assert!(cx.update(|window, _| focus.is_focused(window)));
    }
}

#[gpui::test]
fn it_fits_a_small_window(cx: &mut TestAppContext) {
    let (cx, _, _) = open(
        cx,
        Setup {
            at: (50., 50.),
            ..MIDDLE
        },
    );
    coss_gpui::probe::enable();
    cx.simulate_resize(size(px(150.), px(150.)));
    settle(cx);
    click(cx, 70., 70.);
    let wheel = coss_gpui::probe::parts()
        .into_iter()
        .find(|part| part.kind == "radial-wheel")
        .expect("a roda aberta")
        .bounds;
    assert!(
        wheel.left() >= px(4.) && wheel.right() <= px(146.),
        "{wheel:?}"
    );
    assert!(
        wheel.top() >= px(4.) && wheel.bottom() <= px(146.),
        "{wheel:?}"
    );
}

/// Trocar as opções entre apertar e soltar não escolhe a que chegou.
#[gpui::test]
fn new_options_cancel_the_click(cx: &mut TestAppContext) {
    cx.update(coss_gpui::init);
    let executor = cx.executor();
    coss_gpui::clock::set_source(Some(Box::new(move || executor.now())));
    let log = Log::default();
    let changed = Rc::new(std::cell::Cell::new(false));
    let build: Build = Rc::new({
        let (log, changed) = (log.clone(), changed.clone());
        move |_, _| {
            let names = if changed.get() {
                ["c", "d"]
            } else {
                ["a", "b"]
            };
            let options = names.map(|name| {
                let log = log.clone();
                RadialMenuItem::new(name).on_click(move |_, _| log.borrow_mut().push(name.into()))
            });
            div()
                .absolute()
                .left(px(280.))
                .top(px(280.))
                .child(RadialMenu::new("wheel", div().size(px(40.))).items(options))
                .into_any_element()
        }
    });
    let (_, cx) = cx.add_window_view(move |_, _| View(build));
    cx.simulate_resize(size(px(600.), px(600.)));
    settle(cx);
    click(cx, 300., 300.);
    hover(cx, 300., 230., None);
    down(cx, 300., 230., MouseButton::Left, 1);
    changed.set(true);
    settle(cx);
    up(cx, 300., 230., MouseButton::Left, 1);
    assert!(take(&log).is_empty());
    click(cx, 300., 230.);
    assert_eq!(take(&log), ["c"]);
}

/// O leitor de tela ouve a opção destacada, o botão do meio também.
#[gpui::test]
fn a_screen_reader_follows_the_keyboard(cx: &mut TestAppContext) {
    let (cx, _, focus) = open(cx, MIDDLE);
    cx.simulate_accessibility_activation();
    cx.update(|window, cx| focus.focus(window, cx));
    settle(cx);
    for (key, name) in [("enter", "up"), ("right", "right"), ("end", "Remove")] {
        press(cx, key);
        let tree = cx
            .update(|window, _| window.debug_a11y_tree_json())
            .unwrap();
        let of = tree.split("\"active_descendant_focus\":").nth(1);
        let id = of.and_then(|rest| rest.split('"').nth(1)).unwrap_or("");
        let node = tree.split(&format!("\"{id}\": {{")).nth(1).unwrap_or("");
        let label = node.split("\"label\": \"").nth(1).unwrap_or("");
        assert_eq!(label.split('"').next(), Some(name), "{key}");
    }
}

/// Só com ícones e com o botão no meio, o nome da opção apontada fica num balão
/// fora da roda, do lado em que cabe. Sem o botão, no meio; com os nomes à
/// vista, em lugar nenhum.
#[gpui::test]
fn the_name_leaves_the_middle_to_the_button(cx: &mut TestAppContext) {
    cx.update(coss_gpui::init);
    coss_gpui::probe::enable();
    let executor = cx.executor();
    coss_gpui::clock::set_source(Some(Box::new(move || executor.now())));
    let setup = Rc::new(std::cell::Cell::new((280., true, false)));
    let build: Build = Rc::new({
        let setup = setup.clone();
        move |_, _| {
            let (top, removable, labels) = setup.get();
            let menu = RadialMenu::new("wheel", div().size(px(40.)))
                .show_labels(labels)
                .when(removable, |menu| menu.on_remove(|_, _| {}))
                .items((0..12).map(|ix| RadialMenuItem::new(format!("Name {ix}"))));
            div()
                .absolute()
                .left(px(280.))
                .top(px(top))
                .child(menu)
                .into_any_element()
        }
    });
    let (_, cx) = cx.add_window_view(move |_, _| View(build));
    cx.simulate_resize(size(px(600.), px(600.)));
    // Só o que o quadro de agora desenha.
    let bounds = |cx: &mut VisualTestContext, kind: &str| {
        coss_gpui::probe::clear();
        settle(cx);
        coss_gpui::probe::parts()
            .into_iter()
            .find(|part| part.kind == kind)
            .map(|part| part.bounds)
    };
    for (top, removable, labels, side) in [
        (280., true, false, Some("above")),
        (0., true, false, Some("below")),
        (280., false, false, None),
        (280., true, true, None),
    ] {
        setup.set((top, removable, labels));
        settle(cx);
        click(cx, 300., top + 20.);
        assert_eq!(bounds(cx, "radial-balloon"), None, "nada apontado");
        let wheel = bounds(cx, "radial-wheel").expect("a roda aberta");
        hover(cx, 380., f32::from(wheel.center().y), None);
        let balloon = bounds(cx, "radial-balloon");
        match side {
            None => assert_eq!(balloon, None),
            Some(side) => {
                let balloon = balloon.expect("o balão");
                let above = balloon.bottom() <= wheel.top();
                assert_eq!(above, side == "above");
                assert!(above || balloon.top() >= wheel.bottom());
                assert!(balloon.top() >= px(0.) && balloon.bottom() <= px(600.));
            }
        }
        // De volta ao meio, o nome some.
        hover(cx, 300., f32::from(wheel.center().y), None);
        assert_eq!(bounds(cx, "radial-balloon"), None);
        press(cx, "escape");
    }
}

/// Uma roda de `count` opções ("0", "1"…) com o botão do meio, do jeito que
/// `shape` pedir, sobre uma casa de 40 px no meio de uma janela de `window` px.
fn shaped(
    cx: &mut TestAppContext,
    count: usize,
    window: f32,
    shape: impl Fn(RadialMenu) -> RadialMenu + 'static,
) -> (&mut VisualTestContext, Log, FocusHandle) {
    cx.update(coss_gpui::init);
    coss_gpui::probe::enable();
    let executor = cx.executor();
    coss_gpui::clock::set_source(Some(Box::new(move || executor.now())));
    let log = Log::default();
    let focus = cx.update(|cx| cx.focus_handle());
    let build: Build = Rc::new({
        let (log, focus) = (log.clone(), focus.clone());
        move |_, _| {
            let note = |text: String| {
                let log = log.clone();
                move |_: &mut Window, _: &mut App| log.borrow_mut().push(text.clone())
            };
            let cell = div()
                .size(px(40.))
                .track_focus(&focus.clone().tab_stop(true));
            let menu =
                RadialMenu::new("wheel", cell)
                    .show_labels(false)
                    .items((0..count).map(|ix| {
                        RadialMenuItem::new(ix.to_string()).on_click(note(ix.to_string()))
                    }))
                    .on_remove(note("remove".into()));
            div()
                .absolute()
                .left(px(window / 2. - 20.))
                .top(px(window / 2. - 20.))
                .child(shape(menu))
                .into_any_element()
        }
    });
    let (_, cx) = cx.add_window_view(move |_, _| View(build));
    cx.simulate_resize(size(px(window), px(window)));
    settle(cx);
    (cx, log, focus)
}

/// O ponto a `away` px do centro (400, 400), `degrees` graus do alto.
fn polar(degrees: f32, away: f32) -> (f32, f32) {
    let (sin, cos) = degrees.to_radians().sin_cos();
    (400. + sin * away, 400. - cos * away)
}

fn part(cx: &mut VisualTestContext, kind: &str) -> Option<gpui::Bounds<Pixels>> {
    coss_gpui::probe::clear();
    settle(cx);
    coss_gpui::probe::parts()
        .into_iter()
        .find(|part| part.kind == kind)
        .map(|part| part.bounds)
}

/// A roda do Xadrez Digital: vão grande, fatias curtas, meia fatia de giro.
fn board_wheel(menu: RadialMenu) -> RadialMenu {
    menu.size(300.)
        .hole(72.)
        .show_caption(false)
        .separated(true)
        .translucent(true)
        .style(RadialMenuStyle {
            corner_radius: 12.,
            gap: 6.,
            hub_gap: 6.,
            inset: 0.,
            content_offset: Some(-4.),
            start_angle: 15.,
            theme: Some(coss_gpui::Theme::light()),
            opacity: 0.45,
            blur: 12.,
            border_width: 2.,
            enter: Duration::ZERO,
            window_margin: 20.,
            ..Default::default()
        })
}

#[gpui::test]
fn the_three_ways_work_on_a_customized_wheel(cx: &mut TestAppContext) {
    let left = MouseButton::Left;
    let (cx, log, focus) = shaped(cx, 12, 800., board_wheel);
    for ix in 0..12 {
        // Logo depois de uma divisão e logo antes da outra.
        for part in [1., 29.] {
            let (x, y) = polar(ix as f32 * 30. + part, 110.);
            click(cx, 400., 400.);
            click(cx, x, y);
            assert_eq!(take(&log), [ix.to_string()], "clicar");
            down(cx, 400., 400., left, 1);
            hover(cx, x, y, Some(left));
            up(cx, x, y, left, 1);
            assert_eq!(take(&log), [ix.to_string()], "segurar");
        }
    }
    cx.update(|window, cx| focus.focus(window, cx));
    settle(cx);
    for (keys, picked) in [
        ("enter enter", "0"),
        ("enter right right enter", "2"),
        ("enter left left enter", "11"),
        ("enter delete", "remove"),
    ] {
        for key in keys.split(' ') {
            press(cx, key);
        }
        assert_eq!(take(&log), [picked], "{keys}");
    }
}

#[gpui::test]
fn the_center_goes_where_the_app_says(cx: &mut TestAppContext) {
    let left = MouseButton::Left;
    let asked = Rc::new(RefCell::new(Vec::new()));
    let (cx, log, focus) = shaped(cx, 4, 800., {
        let asked = asked.clone();
        move |menu| {
            let asked = asked.clone();
            menu.center_on(move |pointer, _| {
                asked.borrow_mut().push(pointer);
                match pointer {
                    Some(_) => at(400., 400.),
                    None => at(300., 500.),
                }
            })
        }
    });
    // No canto da casa, a roda abre no meio dela.
    click(cx, 385., 385.);
    assert_eq!(asked.take(), [Some(at(385., 385.))]);
    let wheel = part(cx, "radial-wheel").expect("a roda");
    assert_eq!(wheel.center(), at(400., 400.));
    click(cx, 480., 400.);
    assert_eq!(take(&log), ["1"]);
    // Segurando desde o canto, vale a direção a partir do meio da casa.
    down(cx, 385., 385., left, 1);
    hover(cx, 385., 300., Some(left));
    up(cx, 385., 300., left, 1);
    assert_eq!(take(&log), ["0"]);
    asked.take();
    cx.update(|window, cx| focus.focus(window, cx));
    settle(cx);
    press(cx, "enter");
    assert_eq!(asked.take(), [None]);
    let wheel = part(cx, "radial-wheel").expect("a roda");
    assert_eq!(wheel.center(), at(300., 500.));
    press(cx, "escape");
}

/// Com o centro longe do aperto, o gesto pode começar já na fatia: puxar reto
/// para fora escolhe; ficar no lugar ou puxar para dentro, não.
#[gpui::test]
fn a_drag_that_starts_on_a_slice_picks_it(cx: &mut TestAppContext) {
    let left = MouseButton::Left;
    let (cx, log, _) = shaped(cx, 12, 800., |menu| menu.center_on(|_, _| at(370., 424.)));
    // A 38 px do centro, na opção 2.
    let (x, y) = (400., 400.);
    for (to, picked) in [
        ((460., 352.), Some("2")),
        ((402., 399.), None),
        ((392., 406.), None),
    ] {
        down(cx, x, y, left, 1);
        hover(cx, to.0, to.1, Some(left));
        up(cx, to.0, to.1, left, 1);
        let picked: Vec<String> = picked.into_iter().map(Into::into).collect();
        assert_eq!(take(&log), picked, "{to:?}");
        press(cx, "escape");
    }
}

/// Numa janela em que o balão não cabe fora da roda, ele não cobre as opções.
#[gpui::test]
fn the_name_never_covers_an_option(cx: &mut TestAppContext) {
    let (cx, _, _) = shaped(cx, 12, 266., |menu| menu);
    click(cx, 133., 133.);
    hover(cx, 133., 40., None);
    let balloon = part(cx, "radial-balloon").expect("o nome");
    assert_eq!(balloon.center().y, px(133.));
}

/// Um centro perto da borda, ou que não é número, não tira a roda da janela.
#[gpui::test]
fn a_wild_center_stays_in_the_window(cx: &mut TestAppContext) {
    for (x, y, center) in [
        (-500., 9000., (133., 667.)),
        (f32::NAN, 0., (390., 390.)),
        (f32::INFINITY, 0., (390., 390.)),
    ] {
        let (cx, _, _) = shaped(cx, 4, 800., move |menu| {
            menu.center_on(move |_, _| at(x, y))
        });
        click(cx, 390., 390.);
        let wheel = part(cx, "radial-wheel").expect("a roda");
        assert_eq!(wheel.center(), at(center.0, center.1));
    }
}

#[gpui::test]
fn the_window_margin_keeps_the_wheel_away(cx: &mut TestAppContext) {
    for (margin, left) in [(5., 5.), (40., 40.), (0., 0.), (-9., 0.)] {
        let (cx, log, _) = shaped(cx, 4, 800., move |menu| {
            menu.separated(true)
                .center_on(|_, _| at(0., 400.))
                .style(RadialMenuStyle {
                    window_margin: margin,
                    ..Default::default()
                })
        });
        click(cx, 400., 400.);
        let wheel = part(cx, "radial-wheel").expect("a roda");
        assert_eq!(wheel.left(), px(left), "{margin}");
        // O mouse usa o centro de verdade.
        click(cx, left + 128., 320.);
        assert_eq!(take(&log), ["0"], "{margin}");
    }
}

/// O nome pode sair do meio e do balão; o leitor de tela continua com ele.
#[gpui::test]
fn the_caption_can_be_turned_off(cx: &mut TestAppContext) {
    for show in [true, false] {
        let (cx, _, _) = shaped(cx, 4, 800., move |menu| menu.show_caption(show));
        cx.simulate_accessibility_activation();
        click(cx, 400., 400.);
        hover(cx, 480., 400., None);
        assert_eq!(part(cx, "radial-balloon").is_some(), show);
        let tree = cx
            .update(|window, _| window.debug_a11y_tree_json())
            .unwrap();
        assert!(tree.contains("\"label\": \"1\""), "{show}");
    }
}

/// O deslocamento leva o conteúdo na direção da opção, e o giro também.
#[gpui::test]
fn the_content_moves_along_its_slice(cx: &mut TestAppContext) {
    let place = |cx: &mut TestAppContext, offset, angle| {
        let (cx, _, _) = shaped(cx, 4, 800., move |menu| {
            menu.separated(true).style(RadialMenuStyle {
                content_offset: Some(offset),
                start_angle: angle,
                ..Default::default()
            })
        });
        click(cx, 400., 400.);
        part(cx, "radial-wheel");
        let option = coss_gpui::probe::parts()
            .into_iter()
            .find(|part| part.key.ends_with("option-0"))
            .expect("a opção")
            .bounds
            .center();
        (f32::from(option.x) - 400., f32::from(option.y) - 400.)
    };
    let near = |a: (f32, f32), b: (f32, f32)| (a.0 - b.0).hypot(a.1 - b.1) < 0.6;
    assert!(near(place(cx, 0., 0.), (0., -84.)));
    assert!(near(place(cx, 12., 0.), (0., -96.)));
    assert!(near(place(cx, -12., 90.), (72., 0.)));
    // Uma volta inteira, e para trás.
    assert!(near(place(cx, 0., 450.), (84., 0.)));
    assert!(near(place(cx, 0., -90.), (-84., 0.)));
    assert!(near(place(cx, 0., f32::NAN), (0., -84.)));
}

/// Num disco só, a borda mais grossa não empurra as opções.
#[gpui::test]
fn a_thick_border_leaves_the_options_in_place(cx: &mut TestAppContext) {
    let place = |cx: &mut TestAppContext, width| {
        let (cx, _, _) = shaped(cx, 4, 800., move |menu| {
            menu.style(RadialMenuStyle {
                border_width: width,
                ..Default::default()
            })
        });
        click(cx, 400., 400.);
        part(cx, "radial-option").expect("uma opção");
        let mut options: Vec<_> = coss_gpui::probe::parts()
            .into_iter()
            .filter(|part| part.kind == "radial-option")
            .map(|part| (part.key, part.bounds))
            .collect();
        options.sort_by(|a, b| a.0.cmp(&b.0));
        format!("{options:?}")
    };
    let usual = place(cx, 1.);
    assert_eq!(place(cx, 4.), usual);
    assert_eq!(place(cx, 0.), usual);
}

/// Nenhum valor quebra a roda: ela abre inteira na janela, e o teclado escolhe.
#[gpui::test]
fn extreme_values_still_make_a_wheel(cx: &mut TestAppContext) {
    let wild = [0., -50., 1e9, f32::INFINITY, f32::NEG_INFINITY, f32::NAN];
    for value in wild {
        for count in [0, 1, 2, 16] {
            for window in [150., 800.] {
                let (cx, log, focus) = shaped(cx, count, window, move |menu| {
                    menu.size(value)
                        .hole(value)
                        .separated(true)
                        .translucent(true)
                        .style(RadialMenuStyle {
                            corner_radius: value,
                            gap: value,
                            hub_gap: value,
                            inset: value,
                            content_offset: Some(value),
                            start_angle: value,
                            border_width: value,
                            opacity: value,
                            blur: value,
                            window_margin: value,
                            ..Default::default()
                        })
                });
                cx.update(|window, cx| focus.focus(window, cx));
                settle(cx);
                press(cx, "enter");
                let wheel = part(cx, "radial-wheel").expect("a roda");
                let what = format!("{value}, {count} opções, {window} px: {wheel:?}");
                assert!(wheel.size.width >= px(120.), "{what}");
                assert!(
                    wheel.left() >= px(0.) && wheel.right() <= px(window),
                    "{what}"
                );
                assert!(
                    wheel.top() >= px(0.) && wheel.bottom() <= px(window),
                    "{what}"
                );
                press(cx, "enter");
                let first = if count == 0 { "remove" } else { "0" };
                assert_eq!(take(&log), [first], "{what}");
            }
        }
    }
}
