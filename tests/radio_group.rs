//! O grupo de rádio: uma parada do Tab, setas que escolhem e dão a volta
//! (também numa grade), o cartão clicável inteiro e o leitor de tela.

use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

use coss_gpui::kit::{
    Context, IntoElement, Modifiers, ParentElement as _, Render, SharedString, Styled as _, Window,
    div, point, px, size,
};
use coss_gpui::{Label, Radio, RadioGroup};
use gpui::{TestAppContext, VisualTestContext};

type Log = Rc<RefCell<Vec<SharedString>>>;

struct View {
    log: Log,
    build: fn(RadioGroup) -> RadioGroup,
}

impl Render for View {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let log = self.log.clone();
        let group = RadioGroup::new("group")
            .accessibility_label("Pieces")
            .on_change(move |value, _, _| log.borrow_mut().push(value.clone()));
        div()
            .size_full()
            .child(div().w(px(400.)).child((self.build)(group)))
            .child(RadioGroup::new("after").radio(Radio::new("z", Label::new("Z"))))
    }
}

fn open(
    cx: &mut TestAppContext,
    build: fn(RadioGroup) -> RadioGroup,
) -> (Log, &mut VisualTestContext) {
    cx.update(coss_gpui::init);
    let executor = cx.executor();
    coss_gpui::clock::set_source(Some(Box::new(move || executor.now())));
    let log = Log::default();
    let kept = log.clone();
    let (_, cx) = cx.add_window_view(move |_, _| View { log: kept, build });
    cx.simulate_resize(size(px(600.), px(400.)));
    cx.simulate_accessibility_activation();
    frame(cx);
    (log, cx)
}

fn frame(cx: &mut VisualTestContext) {
    cx.executor().advance_clock(Duration::from_millis(16));
    cx.update(|window, cx| {
        window.refresh();
        window.draw(cx).clear(cx)
    });
    cx.run_until_parked();
}

fn keys(cx: &mut VisualTestContext, keys: &str) {
    for key in keys.split(' ') {
        cx.simulate_keystrokes(key);
        frame(cx);
    }
}

fn tab(cx: &mut VisualTestContext) {
    cx.update(|window, cx| window.focus_next(cx));
    frame(cx);
}

fn abc(group: RadioGroup) -> RadioGroup {
    group.radios(["a", "b", "c", "d"].map(|v| Radio::new(v, Label::new(v)).disabled(v == "b")))
}

#[gpui::test]
fn the_arrows_choose_skip_and_wrap(cx: &mut TestAppContext) {
    let (log, cx) = open(cx, abc);
    tab(cx);
    assert!(log.borrow().is_empty(), "o foco sozinho não escolhe");
    keys(cx, "space down right down up left");
    // a, pula b, c, d, dá a volta em a, volta a d, c.
    assert_eq!(*log.borrow(), ["a", "c", "d", "a", "d", "c"]);
}

#[gpui::test]
fn the_group_is_one_tab_stop_on_the_choice(cx: &mut TestAppContext) {
    let (log, cx) = open(cx, |group| abc(group).default_value("c"));
    tab(cx);
    keys(cx, "down");
    assert_eq!(*log.borrow(), ["d"], "o Tab entra na escolhida");
    tab(cx);
    keys(cx, "down");
    assert_eq!(log.borrow().len(), 1, "o Tab seguinte sai do grupo");
}

#[gpui::test]
fn a_grid_of_cards_follows_the_reading_order(cx: &mut TestAppContext) {
    let (log, cx) = open(cx, |group| {
        group.cards(true).columns(3).radios(
            ["a", "b", "c", "d"]
                .map(|v| Radio::new(v, Label::new(v)).figure(div().w_full().h(px(60.)))),
        )
    });
    // A figura do segundo cartão da primeira linha.
    cx.simulate_click(point(px(200.), px(40.)), Modifiers::default());
    frame(cx);
    assert_eq!(*log.borrow(), ["b"]);
    keys(cx, "down down down");
    assert_eq!(*log.borrow(), ["b", "c", "d", "a"]);
}

#[gpui::test]
fn the_app_may_refuse_and_a_disabled_group_ignores(cx: &mut TestAppContext) {
    let (log, cx) = open(cx, |group| abc(group).value(Some("a")));
    tab(cx);
    keys(cx, "down");
    assert_eq!(*log.borrow(), ["c"]);
    let tree = cx
        .update(|window, _| window.debug_a11y_tree_json())
        .unwrap()
        .to_lowercase();
    for part in ["radiogroup", "radiobutton", "pieces"] {
        assert!(tree.contains(part), "falta {part:?} em {tree}");
    }
    assert_eq!(
        tree.matches("\"toggled\": \"true\"").count()
            + tree.matches("\"toggled\":\"true\"").count(),
        1,
        "{tree}"
    );
}

#[gpui::test]
fn a_disabled_group_ignores_the_pointer(cx: &mut TestAppContext) {
    let (log, cx) = open(cx, |group| abc(group).disabled(true));
    cx.simulate_click(point(px(8.), px(8.)), Modifiers::default());
    frame(cx);
    assert!(log.borrow().is_empty());
}

#[gpui::test]
fn enter_does_not_choose(cx: &mut TestAppContext) {
    let (log, cx) = open(cx, abc);
    tab(cx);
    for key in ["enter", "space"] {
        let keystroke = gpui::Keystroke::parse(key).unwrap();
        cx.simulate_event(gpui::KeyDownEvent {
            keystroke: keystroke.clone(),
            is_held: false,
            prefer_character_input: false,
        });
        cx.simulate_event(gpui::KeyUpEvent { keystroke });
        frame(cx);
        assert_eq!(log.borrow().len(), usize::from(key == "space"), "{key}");
    }
}

#[gpui::test]
fn a_repeated_value_does_not_stop_the_group(cx: &mut TestAppContext) {
    // Com o leitor de tela: dois nós iguais derrubariam o app.
    let (log, cx) = open(cx, |group| {
        group.radios(["x", "x", "y"].map(|v| Radio::new(v, Label::new(v))))
    });
    tab(cx);
    keys(cx, "space down down");
    assert_eq!(*log.borrow(), ["x", "y"]);
}
