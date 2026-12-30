//! O leque de ações: abrir, escolher, fechar, clicar depressa e o teclado.

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::Duration;

use coss_gpui::kit::{
    AnyElement, App, Context, InputEvent as _, IntoElement, KeyDownEvent, KeyUpEvent, Keystroke,
    Modifiers, MouseButton, MouseDownEvent, MouseUpEvent, ParentElement as _, Pixels, Point,
    Render, Styled as _, Window, div, point, px, size,
};
use coss_gpui::{FanMenu, Popover, RadialMenuItem};
use gpui::{TestAppContext, VisualTestContext};

type Log = Rc<RefCell<Vec<String>>>;
type Build = Rc<dyn Fn(&mut Window, &mut App) -> AnyElement>;

struct View(Build);

impl Render for View {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div().size_full().relative().child((self.0)(window, cx))
    }
}

/// Um botão com o centro em `at` e três ações: a, b (desabilitada) e c.
fn open(cx: &mut TestAppContext, at: (f32, f32)) -> (&mut VisualTestContext, Log) {
    show(cx, move |fan| {
        div()
            .absolute()
            .left(px(at.0 - 20.))
            .top(px(at.1 - 20.))
            .child(fan)
            .into_any_element()
    })
}

/// O mesmo leque dentro de `place`.
fn show(
    cx: &mut TestAppContext,
    place: impl Fn(FanMenu) -> AnyElement + 'static,
) -> (&mut VisualTestContext, Log) {
    cx.update(coss_gpui::init);
    let executor = cx.executor();
    coss_gpui::clock::set_source(Some(Box::new(move || executor.now())));
    let log = Log::default();
    let build: Build = Rc::new({
        let log = log.clone();
        move |_, _| {
            let item = |name: &'static str| {
                let log = log.clone();
                RadialMenuItem::new(name).on_click(move |_, _| log.borrow_mut().push(name.into()))
            };
            let changes = log.clone();
            place(
                FanMenu::new("fan")
                    .item(item("a"))
                    .item(item("b").disabled(true))
                    .item(item("c"))
                    .on_open_change(move |open, _, _| {
                        let text = if open { "open" } else { "close" };
                        changes.borrow_mut().push(text.into())
                    }),
            )
        }
    });
    let (_, cx) = cx.add_window_view(move |_, _| View(build));
    cx.simulate_resize(size(px(600.), px(400.)));
    frames(cx, 3);
    (cx, log)
}

fn frames(cx: &mut VisualTestContext, count: usize) {
    for _ in 0..count {
        cx.executor().advance_clock(Duration::from_millis(16));
        cx.update(|window, cx| {
            window.refresh();
            window.draw(cx).clear(cx)
        });
        cx.run_until_parked();
    }
}

/// O tempo de abrir ou fechar por inteiro.
const REST: usize = 40;

fn at(x: f32, y: f32) -> Point<Pixels> {
    point(px(x), px(y))
}

fn click(cx: &mut VisualTestContext, x: f32, y: f32, wait: usize) {
    let none = Modifiers::none();
    cx.simulate_mouse_move(at(x, y), None, none);
    frames(cx, 1);
    cx.simulate_mouse_down(at(x, y), MouseButton::Left, none);
    frames(cx, 1);
    cx.simulate_mouse_up(at(x, y), MouseButton::Left, none);
    frames(cx, wait);
}

fn press(cx: &mut VisualTestContext, keys: &'static str) {
    for key in keys.split(' ') {
        cx.simulate_keystrokes(key);
        frames(cx, 3);
        // O botão do GPUI clica ao soltar a tecla, que o simulador não manda.
        cx.simulate_event(KeyUpEvent {
            keystroke: Keystroke::parse(key).unwrap(),
        });
        frames(cx, 3);
    }
    frames(cx, REST);
}

fn take(log: &Log) -> Vec<String> {
    std::mem::take(&mut *log.borrow_mut())
}

/// Do centro do botão às ações: 60 px, a 58° para cada lado.
const SIDE: (f32, f32) = (51., 32.);

#[gpui::test]
fn it_opens_picks_and_closes(cx: &mut TestAppContext) {
    let (cx, log) = open(cx, (300., 200.));
    click(cx, 300., 200., REST);
    assert_eq!(take(&log), ["open"]);
    click(cx, 300. + SIDE.0, 200. - SIDE.1, REST);
    assert_eq!(take(&log), ["close", "c"]);
    // Pelo próprio botão, por fora e entre as bolas.
    for (x, y) in [(300., 200.), (20., 20.), (300., 172.)] {
        click(cx, 300., 200., REST);
        click(cx, x, y, REST);
        assert_eq!(take(&log), ["open", "close"], "({x}, {y})");
    }
    // A desabilitada não faz nada.
    click(cx, 300., 200., REST);
    click(cx, 300., 140., REST);
    assert_eq!(take(&log), ["open"]);
}

/// Cliques seguidos, sem esperar o movimento: cada um vale.
#[gpui::test]
fn every_quick_click_counts(cx: &mut TestAppContext) {
    let (cx, log) = open(cx, (300., 200.));
    for wait in [0, 1, 4, 9] {
        for _ in 0..4 {
            click(cx, 300., 200., wait);
        }
        assert_eq!(
            take(&log),
            ["open", "close", "open", "close"].repeat(2)[..4],
            "{wait} quadros"
        );
        frames(cx, REST);
    }
}

#[gpui::test]
fn the_keyboard_goes_through(cx: &mut TestAppContext) {
    let (cx, log) = open(cx, (300., 200.));
    // O clique dá o foco ao botão, e o Esc o devolve.
    click(cx, 300., 200., REST);
    press(cx, "escape");
    take(&log);
    for (keys, expected) in [
        ("enter enter", "a"),
        ("enter right enter", "c"),
        ("enter left space", "c"),
        ("enter end home enter", "a"),
    ] {
        press(cx, keys);
        assert_eq!(take(&log), ["open", "close", expected], "{keys}");
    }
    // Esc e Tab só fecham, e o foco volta ao botão.
    for key in ["escape", "tab"] {
        press(cx, "enter");
        press(cx, key);
        assert_eq!(take(&log), ["open", "close"], "{key}");
    }
    press(cx, "enter enter");
    assert_eq!(take(&log), ["open", "close", "a"]);
}

/// No alto da janela, o leque abre para onde cabe.
#[gpui::test]
fn near_the_top_it_turns(cx: &mut TestAppContext) {
    coss_gpui::probe::enable();
    let (cx, log) = open(cx, (30., 30.));
    click(cx, 30., 30., REST);
    let actions: Vec<_> = coss_gpui::probe::parts()
        .into_iter()
        .filter(|part| part.kind == "fan-action")
        .map(|part| part.bounds)
        .collect();
    assert_eq!(actions.len(), 3);
    for bounds in &actions {
        assert!(
            bounds.left() >= px(4.) && bounds.top() >= px(4.),
            "{bounds:?}"
        );
    }
    let c = actions
        .iter()
        .max_by(|a, b| a.top().cmp(&b.top()).then(a.left().cmp(&b.left())))
        .unwrap()
        .center();
    click(cx, c.x.into(), c.y.into(), REST);
    assert_eq!(take(&log).len(), 3);
}

#[gpui::test]
fn reduced_motion_opens_at_once(cx: &mut TestAppContext) {
    coss_gpui::probe::enable();
    let (cx, log) = open(cx, (300., 200.));
    cx.update(|_, cx| cx.set_reduce_motion(true));
    click(cx, 300., 200., 1);
    click(cx, 300. - SIDE.0, 200. - SIDE.1, 1);
    assert_eq!(take(&log), ["open", "close", "a"]);
}

fn bounds(kind: &str) -> Vec<coss_gpui::kit::Bounds<Pixels>> {
    coss_gpui::probe::parts()
        .into_iter()
        .filter(|part| part.kind == kind)
        .map(|part| part.bounds)
        .collect()
}

/// Numa coluna que estica os filhos, o leque sai do botão, e não do meio dela.
#[gpui::test]
fn it_opens_from_the_button_in_a_stretched_column(cx: &mut TestAppContext) {
    coss_gpui::probe::enable();
    let (cx, _) = show(cx, |fan| {
        div()
            .absolute()
            .top(px(180.))
            .left(px(80.))
            .w(px(400.))
            .flex()
            .flex_col()
            .child(fan)
            .into_any_element()
    });
    click(cx, 100., 200., REST);
    let (trigger, close) = (bounds("fan-trigger")[0], bounds("fan-close")[0]);
    assert_eq!(trigger.center(), at(100., 200.));
    let away = close.center() - trigger.center();
    assert!(
        away.x.abs() <= px(0.5) && away.y.abs() <= px(0.5),
        "{away:?}"
    );
}

/// Dois cliques sem nenhum quadro entre eles: fecha e abre.
#[gpui::test]
fn two_clicks_in_one_frame_both_count(cx: &mut TestAppContext) {
    let (cx, log) = open(cx, (300., 200.));
    click(cx, 300., 200., REST);
    take(&log);
    cx.update(|window, cx| {
        for _ in 0..2 {
            let (button, position) = (MouseButton::Left, at(300., 200.));
            let modifiers = Modifiers::none();
            let down = MouseDownEvent {
                button,
                position,
                modifiers,
                click_count: 1,
                first_mouse: false,
            };
            let up = MouseUpEvent {
                button,
                position,
                modifiers,
                click_count: 1,
            };
            window.dispatch_event(down.to_platform_input(), cx);
            window.dispatch_event(up.to_platform_input(), cx);
        }
    });
    assert_eq!(take(&log), ["close", "open"]);
}

/// Enter preso ao escolher não abre de novo ao ser solto.
#[gpui::test]
fn a_held_key_does_not_open_it_again(cx: &mut TestAppContext) {
    let (cx, log) = open(cx, (300., 200.));
    click(cx, 300., 200., REST);
    press(cx, "right");
    take(&log);
    let keystroke = Keystroke::parse("enter").unwrap();
    for is_held in [false, true, true] {
        cx.simulate_event(KeyDownEvent {
            keystroke: keystroke.clone(),
            is_held,
            prefer_character_input: false,
        });
        frames(cx, 2);
    }
    cx.simulate_event(KeyUpEvent { keystroke });
    frames(cx, REST);
    assert_eq!(take(&log), ["close", "a"]);
}

#[gpui::test]
fn only_the_left_button_picks(cx: &mut TestAppContext) {
    let (cx, log) = open(cx, (300., 200.));
    click(cx, 300., 200., REST);
    let (spot, none) = (at(300. + SIDE.0, 200. - SIDE.1), Modifiers::none());
    cx.simulate_mouse_move(spot, None, none);
    cx.simulate_mouse_down(spot, MouseButton::Left, none);
    frames(cx, 1);
    cx.simulate_mouse_down(spot, MouseButton::Right, none);
    cx.simulate_mouse_up(spot, MouseButton::Right, none);
    frames(cx, 2);
    assert_eq!(take(&log), ["open"]);
}

/// O canto da caixa de uma ação, desabilitada ou não, é fora do círculo dela.
#[gpui::test]
fn the_corner_of_an_action_is_outside(cx: &mut TestAppContext) {
    let (cx, log) = open(cx, (300., 200.));
    for (x, y) in [(300., 140.), (300. + SIDE.0, 200. - SIDE.1)] {
        click(cx, 300., 200., REST);
        click(cx, x + 17., y - 17., REST);
        assert_eq!(take(&log), ["open", "close"]);
    }
}

/// A janela encolhe com o leque aberto: ele vira para onde cabe.
#[gpui::test]
fn it_follows_the_window(cx: &mut TestAppContext) {
    coss_gpui::probe::enable();
    let (cx, _) = open(cx, (300., 200.));
    click(cx, 300., 200., REST);
    cx.simulate_resize(size(px(325.), px(400.)));
    frames(cx, 3);
    let actions = bounds("fan-action");
    assert_eq!(actions.len(), 3);
    for bounds in actions {
        assert!(bounds.right() <= px(321.), "{bounds:?}");
    }
}

/// Dentro de um popover pequeno, a ação fica fora dele, e o clique vale.
#[gpui::test]
fn it_works_inside_a_popover(cx: &mut TestAppContext) {
    coss_gpui::probe::enable();
    let fan: Rc<RefCell<Option<FanMenu>>> = Rc::default();
    let (cx, log) = show(cx, move |menu| {
        fan.replace(Some(menu));
        let fan = fan.clone();
        div()
            .absolute()
            .left(px(280.))
            .top(px(120.))
            .child(
                Popover::new("parent", div().size(px(40.)))
                    .default_open(true)
                    .content(move |_, _, _| div().children(fan.take())),
            )
            .into_any_element()
    });
    frames(cx, REST);
    let trigger = bounds("fan-trigger")[0].center();
    click(cx, trigger.x.into(), trigger.y.into(), REST);
    let action = bounds("fan-action")
        .into_iter()
        .min_by(|a, b| a.left().cmp(&b.left()))
        .unwrap()
        .center();
    click(cx, action.x.into(), action.y.into(), REST);
    assert_eq!(take(&log), ["open", "close", "a"]);
}

/// Outra ação que chega ao mesmo lugar no meio do clique não é escolhida, e o
/// teclado continua no leque.
#[gpui::test]
fn a_new_action_cancels_the_click(cx: &mut TestAppContext) {
    cx.update(coss_gpui::init);
    let executor = cx.executor();
    coss_gpui::clock::set_source(Some(Box::new(move || executor.now())));
    let log = Log::default();
    let name = Rc::new(Cell::new("a"));
    let build: Build = Rc::new({
        let (log, name) = (log.clone(), name.clone());
        move |_, _| {
            let (name, picked, changes) = (name.get(), log.clone(), log.clone());
            let item = RadialMenuItem::new(name)
                .on_click(move |_, _| picked.borrow_mut().push(name.into()));
            div()
                .absolute()
                .left(px(280.))
                .top(px(180.))
                .child(
                    FanMenu::new("fan")
                        .item(item)
                        .on_open_change(move |open, _, _| {
                            let text = if open { "open" } else { "close" };
                            changes.borrow_mut().push(text.into())
                        }),
                )
                .into_any_element()
        }
    });
    let (_, cx) = cx.add_window_view(move |_, _| View(build));
    cx.simulate_resize(size(px(600.), px(400.)));
    frames(cx, 3);
    click(cx, 300., 200., REST);
    let none = Modifiers::none();
    cx.simulate_mouse_move(at(300., 140.), None, none);
    cx.simulate_mouse_down(at(300., 140.), MouseButton::Left, none);
    frames(cx, 1);
    name.set("b");
    frames(cx, 1);
    cx.simulate_mouse_up(at(300., 140.), MouseButton::Left, none);
    frames(cx, 2);
    assert_eq!(take(&log), ["open"]);
    press(cx, "escape");
    assert_eq!(take(&log), ["close"]);
}
