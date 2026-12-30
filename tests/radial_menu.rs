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
use coss_gpui::{RadialMenu, RadialMenuItem};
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
