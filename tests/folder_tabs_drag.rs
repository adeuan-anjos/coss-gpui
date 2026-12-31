//! Mudar de lugar as abas da [`FolderTabs`], sozinhas e pelo `Dnd`: dentro da
//! faixa, para outra faixa, para um alvo comum, e um item comum para a faixa.

use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

use coss_gpui::dnd::Modifier;
use coss_gpui::kit::{
    Bounds, Context, InteractiveElement as _, IntoElement, KeyUpEvent, Keystroke, Modifiers,
    MouseButton, ParentElement as _, Pixels, Point, Render, SharedString,
    StatefulInteractiveElement as _, Styled as _, Window, div, point, prelude::FluentBuilder as _,
    px, size,
};
use coss_gpui::{
    Button, ButtonSize, Dnd, DndArea, DndEvent, DraggedTab, FolderTabs, IconName, TabsPanel,
    TabsTab, probe,
};
use gpui::{TestAppContext, VisualTestContext};

/// O app: duas faixas de nomes de tamanhos diferentes, um alvo e um cartão.
struct App {
    a: Vec<String>,
    b: Vec<String>,
    dnd: Option<Dnd>,
    reorders: bool,
    receives: bool,
    /// Só o cartão entra em `b`.
    picky: bool,
    refuses: bool,
    /// Desabilitadas, além da que se chama "off".
    off: Vec<String>,
    /// `b` fica fora do `Dnd`.
    detached: bool,
    /// O arraste só anda para cima e para baixo.
    vertical: bool,
    /// Quem está em volta das faixas ouve o clique.
    clicks: bool,
    /// A alça que leva a faixa `a` inteira, no começo dela, e um botão no fim.
    grip: bool,
    /// O que mais muda numa faixa.
    change: Change,
    log: Vec<String>,
}

type Change = Rc<dyn Fn(&str, FolderTabs) -> FolderTabs>;
type Shared = Rc<RefCell<App>>;

struct View(Shared);

fn strip(app: &Shared, id: &'static str) -> FolderTabs {
    let state = app.borrow();
    let names = if id == "a" { &state.a } else { &state.b };
    let mut tabs = names.iter().fold(FolderTabs::new(id), |tabs, name| {
        tabs.tab(
            TabsTab::new(name.clone())
                .icon(IconName::Users)
                .label(name.clone())
                .disabled(name == "off" || state.off.contains(name)),
        )
        .panel(TabsPanel::new(name.clone()).child(name.clone()))
    });
    let list = |app: &mut App, id: &str| match id {
        "a" => std::mem::take(&mut app.a),
        _ => std::mem::take(&mut app.b),
    };
    let put = |app: &mut App, id: &str, names: Vec<String>| match id {
        "a" => app.a = names,
        _ => app.b = names,
    };
    if state.reorders {
        let app = app.clone();
        tabs = tabs.on_reorder(move |from, to, _, _| {
            let mut app = app.borrow_mut();
            app.log.push(format!("move {id} {from} {to}"));
            let mut names = list(&mut app, id);
            let name = names.remove(from);
            names.insert(to, name);
            put(&mut app, id, names);
        });
    }
    let detached = state.detached && id == "b";
    if let Some(dnd) = state.dnd.as_ref().filter(|_| !detached) {
        tabs = tabs.dnd(dnd);
    }
    if state.picky {
        tabs = tabs.accept_with(|source| source.data::<DraggedTab>().is_none());
    }
    if state.receives && !detached {
        let app = app.clone();
        tabs = tabs.on_receive(move |event, ix, _, _| {
            let mut app = app.borrow_mut();
            let tab = event.source.data::<DraggedTab>().cloned();
            let name = tab
                .as_ref()
                .map_or("card".into(), |tab| tab.value.to_string());
            app.log.push(format!("receive {id} {name} {ix}"));
            if app.refuses {
                return;
            }
            if let Some(tab) = tab {
                let from = if tab.strip == "a".into() { "a" } else { "b" };
                let mut names = list(&mut app, from);
                names.retain(|other| *other != name);
                put(&mut app, from, names);
            }
            let mut names = list(&mut app, id);
            names.insert(ix, name);
            put(&mut app, id, names);
        });
    }
    (state.change)(id, tabs.w(px(500.)).h(px(100.)))
}

impl Render for View {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let app = &self.0;
        let strips = div()
            .size_full()
            .flex()
            .flex_col()
            .items_start()
            .gap(px(50.))
            .child(match (app.borrow().grip, app.borrow().dnd.clone()) {
                (true, Some(dnd)) => dnd
                    .draggable("whole")
                    .label("the panel")
                    .child(
                        strip(app, "a").start(dnd.handle("whole")).end(
                            Button::new("more")
                                .icon(IconName::Plus)
                                .size(ButtonSize::IconSm),
                        ),
                    )
                    .into_any_element(),
                _ => strip(app, "a").into_any_element(),
            })
            .child(strip(app, "b"));
        let clicked = app.clone();
        let strips = strips.id("strips").when(app.borrow().clicks, move |this| {
            this.on_click(move |_, _, _| clicked.borrow_mut().log.push("click".into()))
        });
        let dnd = app.borrow().dnd.clone();
        let Some(dnd) = dnd else {
            return strips.into_any_element();
        };
        let place = dnd.droppable("place").w(px(200.)).h(px(50.));
        let card = dnd.draggable("card").overlay(|_, _| {
            let mark = probe::here(|| "flying".into(), "card", probe::square(), None);
            div().relative().size(px(40.)).children(mark)
        });
        let card = card.w(px(200.)).h(px(50.)).child("card");
        let app = app.clone();
        let vertical = app.borrow().vertical.then_some(Modifier::VerticalAxis);
        DndArea::new("area", &dnd)
            .modifiers(vertical)
            .on_end(move |event: &DndEvent, _, _| {
                let target = event.target.as_ref().map(|target| target.id.to_string());
                let target = target.unwrap_or("nothing".into());
                let what = if event.canceled { "cancel" } else { "end" };
                app.borrow_mut().log.push(format!("{what} {target}"));
            })
            .child(strips.child(place).child(card))
            .into_any_element()
    }
}

const NAMES: [&str; 4] = ["Aa", "A much longer name", "Middle one", "Zz"];

fn open(
    cx: &mut TestAppContext,
    change: impl FnOnce(&mut App),
) -> (Shared, &mut VisualTestContext) {
    cx.update(coss_gpui::init);
    probe::enable();
    let executor = cx.executor();
    coss_gpui::clock::set_source(Some(Box::new(move || executor.now())));
    let mut app = App {
        a: NAMES.map(String::from).into(),
        b: ["One", "Two"].map(String::from).into(),
        dnd: None,
        reorders: true,
        receives: true,
        picky: false,
        refuses: false,
        off: Vec::new(),
        detached: false,
        vertical: false,
        clicks: false,
        grip: false,
        change: Rc::new(|_, tabs| tabs),
        log: Vec::new(),
    };
    change(&mut app);
    let app = Rc::new(RefCell::new(app));
    let view = app.clone();
    let (_, cx) = cx.add_window_view(move |_, _| View(view));
    cx.simulate_resize(size(px(800.), px(600.)));
    settle(cx);
    (app, cx)
}

fn with_dnd(app: &mut App) {
    app.dnd = Some(Dnd::new());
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

fn settle(cx: &mut VisualTestContext) {
    for _ in 0..32 {
        frame(cx);
    }
}

fn part(key: &str) -> Option<Bounds<Pixels>> {
    let part = probe::parts().into_iter().find(|p| p.key == key)?;
    Some(part.bounds)
}

/// O começo de uma aba.
#[track_caller]
fn left(strip: &str, ix: usize) -> f32 {
    part(&format!("{strip}/tab-{ix}")).unwrap().left().into()
}

#[track_caller]
fn width(strip: &str, ix: usize) -> f32 {
    let part = part(&format!("{strip}/tab-{ix}")).unwrap();
    part.size.width.into()
}

fn lefts(strip: &str) -> Vec<f32> {
    (0..)
        .map_while(|ix| part(&format!("{strip}/tab-{ix}")))
        .map(|bounds| bounds.left().into())
        .collect()
}

#[track_caller]
fn near(a: f32, b: f32) {
    assert!((a - b).abs() <= 1., "{a} != {b}");
}

/// Nas alturas das duas faixas, do alvo e do cartão.
const A: f32 = 20.;
const B: f32 = 170.;
const PLACE: f32 = 325.;
const CARD: f32 = 425.;

fn at(x: f32, y: f32) -> Point<Pixels> {
    point(px(x), px(y))
}

fn press(cx: &mut VisualTestContext, x: f32, y: f32) {
    cx.simulate_mouse_move(at(x, y), None, Modifiers::default());
    cx.simulate_mouse_down(at(x, y), MouseButton::Left, Modifiers::default());
    frame(cx);
}

fn go(cx: &mut VisualTestContext, x: f32, y: f32) {
    cx.simulate_mouse_move(at(x, y), Some(MouseButton::Left), Modifiers::default());
    frame(cx);
}

fn drag_to(cx: &mut VisualTestContext, x: f32, y: f32) {
    go(cx, x, y);
    go(cx, x, y);
    settle(cx);
}

fn let_go(cx: &mut VisualTestContext, x: f32, y: f32) {
    cx.simulate_mouse_up(at(x, y), MouseButton::Left, Modifiers::default());
}

fn release(cx: &mut VisualTestContext, x: f32, y: f32) {
    let_go(cx, x, y);
    settle(cx);
}

fn key(cx: &mut VisualTestContext, key: &'static str) {
    cx.simulate_keystrokes(key);
    cx.simulate_event(KeyUpEvent {
        keystroke: Keystroke::parse(key).unwrap(),
    });
}

fn log(app: &Shared) -> Vec<String> {
    std::mem::take(&mut app.borrow_mut().log)
}

/// Quantos cartões seguem o ponteiro.
fn cards(_: &mut VisualTestContext) -> usize {
    ["a", "b"]
        .iter()
        .filter(|id| part(&format!("{id}/card")).is_some())
        .count()
}

/// Com e sem o `Dnd`, o gesto na faixa é o mesmo.
#[gpui::test]
fn tabs_of_other_widths_change_places(cx: &mut TestAppContext) {
    for dnd in [false, true] {
        let (app, cx) = open(cx, |app| {
            if dnd {
                with_dnd(app)
            }
        });
        let before = lefts("a");
        let own = width("a", 0);
        press(cx, 10., A);
        // Menos da metade da vizinha: ela não sai.
        let half = width("a", 1) / 2.;
        drag_to(cx, 10. + half - 3., A);
        near(left("a", 0), half - 3.);
        near(left("a", 1), before[1]);
        drag_to(cx, 10. + half + 3., A);
        near(left("a", 0), half + 3.);
        near(left("a", 1), before[1] - own);
        near(left("a", 2), before[2]);
        release(cx, 10. + half + 3., A);
        assert_eq!(log(&app)[0], "move a 0 1");
        assert_eq!(app.borrow().a[..2], [NAMES[1], NAMES[0]]);
        // Cada uma no lugar, sem nada fora dele, e de volta.
        let after = lefts("a");
        near(after[1], width("a", 0));
        near(after[2], before[2]);
        let x = after[1] + 10.;
        press(cx, x, A);
        drag_to(cx, -200., A - if dnd { 0. } else { 500. });
        if !dnd {
            near(left("a", 1), 0.);
        }
        drag_to(cx, 0., A);
        release(cx, 0., A);
        assert_eq!(log(&app)[0], "move a 1 0");
        assert_eq!(lefts("a"), before);
    }
}

#[gpui::test]
fn a_dropped_tab_and_its_neighbours_glide(cx: &mut TestAppContext) {
    for dnd in [false, true] {
        let (_, cx) = open(cx, |app| {
            if dnd {
                with_dnd(app)
            }
        });
        press(cx, 10., A);
        go(cx, 60., A);
        let x = 10. + width("a", 1) / 2. + 5.;
        go(cx, x, A);
        frame(cx);
        let start = left("a", 0);
        let_go(cx, x, A);
        frame(cx);
        // A aba, que agora é a segunda, vai aos poucos; a outra segue de onde
        // estava, no meio do caminho.
        let mut last = left("a", 1);
        assert!((last - start).abs() < 45., "{start} -> {last}");
        let mut moved = 0;
        for _ in 0..16 {
            frame(cx);
            let now = left("a", 1);
            assert!((now - last).abs() < 45., "{last} -> {now}");
            moved += usize::from(now != last);
            last = now;
        }
        assert!(moved > 4, "{moved}");
        near(last, width("a", 0));
    }
}

#[gpui::test]
fn escape_puts_the_tab_back(cx: &mut TestAppContext) {
    for dnd in [false, true] {
        let (app, cx) = open(cx, |app| {
            if dnd {
                with_dnd(app)
            }
        });
        let before = lefts("a");
        press(cx, 10., A);
        drag_to(cx, 200., A);
        assert_ne!(lefts("a"), before);
        key(cx, "escape");
        settle(cx);
        assert_eq!(lefts("a"), before);
        release(cx, 200., A);
        assert_eq!(app.borrow().a, NAMES);
        assert_eq!(log(&app).len(), usize::from(dnd));
    }
}

#[gpui::test]
fn the_edge_scrolls_the_strip(cx: &mut TestAppContext) {
    for dnd in [false, true] {
        let (app, cx) = open(cx, |app| {
            app.a = (0..12).map(|ix| format!("Section {ix}")).collect();
            if dnd {
                with_dnd(app)
            }
        });
        press(cx, 10., A);
        drag_to(cx, 495., A);
        for _ in 0..80 {
            frame(cx);
        }
        release(cx, 495., A);
        assert_eq!(log(&app)[0], "move a 0 11");
        assert_eq!(app.borrow().a[11], "Section 0");
    }
}

/// Fora da faixa a aba é um cartão, e as outras fecham o espaço dela.
#[gpui::test]
fn a_tab_leaves_the_strip_and_comes_back(cx: &mut TestAppContext) {
    let (app, cx) = open(cx, with_dnd);
    let before = lefts("a");
    let own = width("a", 1);
    let grab = before[1] + 10.;
    press(cx, grab, A);
    drag_to(cx, grab + 8., A);
    assert_eq!(cards(cx), 0);
    // Um pouco além da borda ainda é a faixa.
    drag_to(cx, grab + 8., 48.);
    assert_eq!(cards(cx), 0);
    drag_to(cx, grab + 8., 80.);
    assert_eq!(cards(cx), 1);
    assert!(part("a/tab-1").is_none());
    near(left("a", 2), before[2] - own);
    // De volta.
    drag_to(cx, grab + 8., A);
    assert_eq!(cards(cx), 0);
    near(left("a", 1), before[1] + 8.);
    near(left("a", 2), before[2]);
    // Solta onde nada a recebe: volta ao lugar.
    drag_to(cx, 700., 80.);
    release(cx, 700., 80.);
    assert_eq!(log(&app), ["end nothing"]);
    assert_eq!(lefts("a"), before);
    assert_eq!(cards(cx), 0);
}

#[gpui::test]
fn a_tab_is_dropped_on_another_target(cx: &mut TestAppContext) {
    let (app, cx) = open(cx, with_dnd);
    let before = lefts("a");
    press(cx, before[2] + 10., A);
    drag_to(cx, 100., PLACE);
    let dnd = app.borrow().dnd.clone().unwrap();
    let source = dnd.source().unwrap();
    let tab = source.data::<DraggedTab>().unwrap().clone();
    assert_eq!((tab.strip, tab.value), ("a".into(), NAMES[2].into()));
    assert_eq!((source.group, source.index), (Some("a".into()), Some(2)));
    release(cx, 100., PLACE);
    assert_eq!(log(&app), ["end place"]);
}

/// A outra faixa abre o espaço no ponteiro e recebe a posição.
#[gpui::test]
fn a_tab_goes_to_another_strip(cx: &mut TestAppContext) {
    let (app, cx) = open(cx, with_dnd);
    let before = lefts("b");
    let own = width("a", 1);
    let grab = left("a", 1) + 10.;
    press(cx, grab, A);
    // O cartão com o começo pouco depois do meio da primeira.
    let x = 10. + width("b", 0) / 2. + 4.;
    drag_to(cx, x, B);
    assert_eq!(cards(cx), 1);
    near(left("b", 0), before[0]);
    near(left("b", 1), before[1] + own);
    // Antes da primeira.
    drag_to(cx, 10., B);
    near(left("b", 0), own);
    near(left("b", 1), before[1] + own);
    drag_to(cx, x, B);
    let_go(cx, x, B);
    // No primeiro quadro, nada pula: a aba parte do ponteiro e a vizinha já está
    // no lugar.
    frame(cx);
    assert_eq!(app.borrow().b, ["One", NAMES[1], "Two"]);
    near(left("b", 2), before[1] + own);
    let first = left("b", 1);
    assert!((first - (x - 10.)).abs() < 20., "{first}");
    assert_eq!(cards(cx), 0);
    settle(cx);
    assert_eq!(
        log(&app),
        [format!("receive b {} 1", NAMES[1]), "end b".into()]
    );
    assert_eq!(app.borrow().a, [NAMES[0], NAMES[2], NAMES[3]]);
    near(left("b", 1), before[1]);
    near(width("b", 1), own);
    near(left("a", 1), width("a", 0));
}

/// Uma peça qualquer do mesmo `Dnd`.
#[gpui::test]
fn a_card_becomes_a_tab(cx: &mut TestAppContext) {
    let (app, cx) = open(cx, with_dnd);
    let end = left("b", 1) + width("b", 1);
    press(cx, 50., CARD);
    drag_to(cx, end + 60., B);
    assert_eq!(lefts("b").len(), 2);
    let_go(cx, end + 60., B);
    settle(cx);
    assert_eq!(log(&app), ["receive b card 2", "end b"]);
    assert_eq!(app.borrow().b, ["One", "Two", "card"]);
    near(left("b", 2), end);
    // Numa faixa vazia.
    app.borrow_mut().a.clear();
    settle(cx);
    press(cx, 50., CARD);
    drag_to(cx, 300., A);
    release(cx, 300., A);
    assert_eq!(log(&app)[0], "receive a card 0");
    near(left("a", 0), 0.);
}

#[gpui::test]
fn a_strip_chooses_what_it_takes(cx: &mut TestAppContext) {
    // Sem `on_receive`, só as dela.
    let (app, cx) = open(cx, |app| {
        with_dnd(app);
        app.receives = false;
    });
    let before = lefts("b");
    press(cx, 10., A);
    drag_to(cx, 20., B);
    assert_eq!(lefts("b"), before);
    release(cx, 20., B);
    assert_eq!(log(&app), ["end nothing"]);

    let (app, cx) = open(cx, |app| {
        with_dnd(app);
        app.picky = true;
    });
    press(cx, 10., A);
    drag_to(cx, 20., B);
    release(cx, 20., B);
    assert_eq!(log(&app), ["end nothing"]);
    // As dela mudam de lugar mesmo assim.
    press(cx, 10., A);
    drag_to(cx, 200., A);
    release(cx, 200., A);
    assert!(log(&app)[0].starts_with("move a 0"));
}

/// O app desistiu ao receber: tudo volta.
#[gpui::test]
fn a_refused_tab_goes_back(cx: &mut TestAppContext) {
    let (app, cx) = open(cx, |app| {
        with_dnd(app);
        app.refuses = true;
    });
    let before = (lefts("a"), lefts("b"));
    press(cx, 10., A);
    drag_to(cx, 20., B);
    release(cx, 20., B);
    assert_eq!(log(&app).len(), 2);
    assert_eq!((lefts("a"), lefts("b")), before);
    assert_eq!(cards(cx), 0);
}

/// Soltar logo depois do movimento, sem um quadro entre os dois.
#[gpui::test]
fn a_quick_drop_counts_the_last_pointer_position(cx: &mut TestAppContext) {
    let (app, cx) = open(cx, with_dnd);
    let none = Modifiers::default();
    press(cx, 10., A);
    cx.simulate_mouse_move(at(480., A), Some(MouseButton::Left), none);
    release(cx, 480., A);
    assert_eq!(log(&app), ["move a 0 3", "end a"]);
    press(cx, 10., A);
    cx.simulate_mouse_move(at(480., B), Some(MouseButton::Left), none);
    release(cx, 480., B);
    assert_eq!(
        log(&app),
        [format!("receive b {} 2", NAMES[1]), "end b".into()]
    );
}

/// Um clique abre, uma vez só, e não arrasta.
#[gpui::test]
fn a_click_still_opens(cx: &mut TestAppContext) {
    let (app, cx) = open(cx, with_dnd);
    let x = left("a", 2) + 10.;
    press(cx, x, A);
    go(cx, x + 3., A);
    release(cx, x + 3., A);
    assert!(log(&app).is_empty());
    let active = |ix: usize| {
        let key = format!("a/tab-{ix}");
        let part = probe::parts().into_iter().find(|p| p.key == key);
        part.unwrap().value == Some(1.)
    };
    assert!(active(2));
    // Saindo a ativa, abre a vizinha, não a primeira.
    app.borrow_mut().a.remove(2);
    settle(cx);
    assert!(active(2));
}

#[gpui::test]
fn a_disabled_tab_stays(cx: &mut TestAppContext) {
    let (app, cx) = open(cx, |app| {
        with_dnd(app);
        app.a[1] = "off".into();
    });
    press(cx, left("a", 1) + 10., A);
    drag_to(cx, 300., A);
    release(cx, 300., A);
    assert!(log(&app).is_empty());
}

#[gpui::test]
fn the_keyboard_moves_a_tab(cx: &mut TestAppContext) {
    for dnd in [false, true] {
        let (app, cx) = open(cx, |app| {
            if dnd {
                with_dnd(app)
            }
        });
        press(cx, 10., A);
        release(cx, 10., A);
        key(cx, "ctrl-shift-pagedown");
        frame(cx);
        // Aos poucos.
        assert!(
            (1. ..width("a", 0)).contains(&left("a", 1)),
            "{}",
            left("a", 1)
        );
        settle(cx);
        key(cx, "ctrl-shift-pagedown");
        settle(cx);
        assert_eq!(log(&app), ["move a 0 1", "move a 1 2"]);
        key(cx, "ctrl-shift-pageup");
        settle(cx);
        key(cx, "ctrl-shift-pageup");
        settle(cx);
        // Na ponta, não há para onde ir.
        key(cx, "ctrl-shift-pageup");
        settle(cx);
        assert_eq!(log(&app), ["move a 2 1", "move a 1 0"]);
        assert_eq!(app.borrow().a, NAMES);
    }
}

/// Cada faixa é uma parada do Tab, e o painel dela outra, com ou sem o `Dnd`.
#[gpui::test]
fn dragging_adds_no_tab_stops(cx: &mut TestAppContext) {
    let mut counts = Vec::new();
    for dnd in [false, true] {
        let (_, cx) = open(cx, |app| {
            if dnd {
                with_dnd(app)
            }
        });
        cx.update(|window, cx| window.focus_next(cx));
        let first = cx.update(|window, cx| window.focused(cx)).unwrap();
        let mut stops = 1;
        loop {
            cx.update(|window, cx| window.focus_next(cx));
            if cx.update(|window, cx| window.focused(cx)).unwrap() == first {
                break;
            }
            stops += 1;
        }
        counts.push(stops);
    }
    // O cartão comum da tela de teste, que tem o foco dele.
    assert_eq!(counts, [4, 5]);
}

/// O item de quem usa: outro id, outro dado e outro cartão.
#[gpui::test]
fn the_app_changes_the_dragged_item(cx: &mut TestAppContext) {
    struct Custom(Dnd);
    impl Render for Custom {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let dnd = self.0.clone();
            let tabs = FolderTabs::new("a")
                .tab(TabsTab::new("x").label("x"))
                .tab(TabsTab::new("y").label("y"))
                .dnd(&self.0)
                .drag_item(move |value: &SharedString, _| {
                    dnd.draggable(SharedString::from(format!("mine-{value}")))
                        .data(42_u32)
                });
            DndArea::new("area", &self.0).child(tabs)
        }
    }
    cx.update(coss_gpui::init);
    probe::enable();
    let dnd = Dnd::new();
    let view = dnd.clone();
    let (_, cx) = cx.add_window_view(move |_, _| Custom(view));
    settle(cx);
    let before = lefts("a");
    press(cx, before[1] + 10., A);
    drag_to(cx, 5., A);
    // Sem `on_reorder`, a aba só sai da faixa: na faixa nada muda de lugar.
    near(left("a", 0), before[0]);
    let source = dnd.source().unwrap();
    assert_eq!(source.id, "mine-y".into());
    assert_eq!(source.data::<u32>(), Some(&42));
}

/// Uma peça de outra largura entra no meio: as abas vão do espaço aberto para o
/// da aba nova sem pular.
#[gpui::test]
fn the_space_of_a_card_becomes_the_tab(cx: &mut TestAppContext) {
    let (app, cx) = open(cx, |app| {
        with_dnd(app);
        app.a[1] = "A long one".into();
    });
    press(cx, 50., CARD);
    let x = left("a", 1) + 40.;
    drag_to(cx, x, A);
    // Com as abas quase na largura da faixa: o espaço aberto não sobra no fim,
    // ou a seta apareceria.
    assert!(left("a", 3) + width("a", 3) > 320.);
    assert!(part("flying").is_some());
    let open = left("a", 1);
    let_go(cx, x, A);
    frame(cx);
    assert_eq!(app.borrow().a[1], "card");
    assert!(part("flying").is_none());
    let mut last = left("a", 2);
    assert!((last - open).abs() < 25., "{open} -> {last}");
    for step in 0..20 {
        frame(cx);
        assert!(
            part("a/next").is_none(),
            "{step} {:?} {}",
            lefts("a"),
            width("a", 4)
        );
        let now = left("a", 2);
        assert!((now - last).abs() < 25., "{last} -> {now}");
        last = now;
    }
    near(last, left("a", 1) + width("a", 1));
}

/// Uma faixa numa view em cache, dentro da área.
#[gpui::test]
fn a_cached_strip_follows_the_pointer(cx: &mut TestAppContext) {
    use coss_gpui::kit::{AnyView, AppContext as _, Entity, StyleRefinement};
    struct Strip(Dnd);
    impl Render for Strip {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            FolderTabs::new("a")
                .tab(TabsTab::new("x").label("A long name"))
                .tab(TabsTab::new("y").label("Another long name"))
                .on_reorder(|_, _, _, _| {})
                .dnd(&self.0)
        }
    }
    struct Outer(Dnd, Entity<Strip>);
    impl Render for Outer {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let style = StyleRefinement::default().w(px(500.)).h(px(100.));
            DndArea::new("area", &self.0).child(AnyView::from(self.1.clone()).cached(style))
        }
    }
    cx.update(coss_gpui::init);
    probe::enable();
    let (_, cx) = cx.add_window_view(move |_, cx| {
        let dnd = Dnd::new();
        Outer(dnd.clone(), cx.new(|_| Strip(dnd)))
    });
    settle(cx);
    press(cx, 10., A);
    // Sem pedir quadro: quem avisa é o arraste.
    let mut step = |x: f32| {
        cx.simulate_mouse_move(at(x, A), Some(MouseButton::Left), Modifiers::default());
        cx.run_until_parked();
        cx.update(|window, cx| window.draw(cx).clear(cx));
        left("a", 0)
    };
    step(20.);
    near(step(30.), 20.);
    near(step(45.), 35.);
}

/// Fora do `Dnd`, a faixa não recebe mais nada.
#[gpui::test]
fn a_strip_that_left_the_dnd_takes_nothing(cx: &mut TestAppContext) {
    let (app, cx) = open(cx, with_dnd);
    app.borrow_mut().detached = true;
    settle(cx);
    press(cx, 10., A);
    drag_to(cx, 20., B);
    release(cx, 20., B);
    assert_eq!(log(&app), ["end nothing"]);
    // De volta, recebe.
    app.borrow_mut().detached = false;
    settle(cx);
    press(cx, 10., A);
    drag_to(cx, 10., B);
    release(cx, 10., B);
    assert_eq!(log(&app)[0], "receive b Aa 0");
}

#[gpui::test]
fn a_name_may_have_two_lines(cx: &mut TestAppContext) {
    let (app, cx) = open(cx, |app| app.a[0] = "Project\nNotes".into());
    let own = width("a", 0);
    app.borrow_mut().a.insert(1, "Notes of the\nyear".into());
    frame(cx);
    // Já no primeiro quadro, a conta é a do layout.
    let first = left("a", 2);
    settle(cx);
    near(first, left("a", 2));
    near(left("a", 1), own);
}

/// O app tirou a aba no meio do caminho: não há o que entregar.
#[gpui::test]
fn a_removed_tab_is_not_dropped(cx: &mut TestAppContext) {
    let (app, cx) = open(cx, with_dnd);
    press(cx, 10., A);
    drag_to(cx, 20., B);
    app.borrow_mut().a.remove(0);
    settle(cx);
    assert_eq!(log(&app), ["cancel b"]);
    assert_eq!(cards(cx), 0);
    release(cx, 20., B);
    assert!(log(&app).is_empty());
    assert_eq!(app.borrow().b, ["One", "Two"]);
}

/// O que a faixa aceita é o que ela recebe, com o tipo e o dado de agora.
#[gpui::test]
fn a_strip_judges_the_item_as_it_is_now(cx: &mut TestAppContext) {
    let kind = |kind: &'static str| -> Change {
        Rc::new(move |_, tabs| {
            tabs.drag_item(move |_, item| item.kind(kind))
                .accept_with(|source| source.kind.as_deref() == Some("file"))
        })
    };
    let (app, cx) = open(cx, |app| {
        with_dnd(app);
        app.change = kind("file");
    });
    press(cx, 10., A);
    drag_to(cx, 20., B);
    app.borrow_mut().change = kind("folder");
    settle(cx);
    release(cx, 20., B);
    assert_eq!(log(&app), ["end nothing"]);
}

#[gpui::test]
fn a_tab_disabled_on_the_way_goes_back(cx: &mut TestAppContext) {
    for dnd in [false, true] {
        let (app, cx) = open(cx, |app| {
            if dnd {
                with_dnd(app)
            }
        });
        let before = lefts("a");
        press(cx, 10., A);
        drag_to(cx, 200., A);
        app.borrow_mut().off.push(NAMES[0].into());
        settle(cx);
        assert_eq!(lefts("a"), before);
        release(cx, 200., A);
        assert_eq!(app.borrow().a, NAMES);
    }
}

#[gpui::test]
fn the_keyboard_leaves_a_disabled_tab(cx: &mut TestAppContext) {
    let (app, cx) = open(cx, |_| {});
    press(cx, 10., A);
    release(cx, 10., A);
    app.borrow_mut().off.push(NAMES[0].into());
    settle(cx);
    key(cx, "ctrl-shift-pagedown");
    settle(cx);
    assert!(log(&app).is_empty());
}

/// Sem reordenar, o gesto acaba, e não volta quando ela volta a reordenar.
#[gpui::test]
fn a_strip_that_stops_reordering_lets_the_tab_go(cx: &mut TestAppContext) {
    let (app, cx) = open(cx, |_| {});
    let before = lefts("a");
    press(cx, 10., A);
    drag_to(cx, 200., A);
    app.borrow_mut().reorders = false;
    settle(cx);
    app.borrow_mut().reorders = true;
    settle(cx);
    assert_eq!(lefts("a"), before);
    release(cx, 200., A);
    assert!(log(&app).is_empty());
}

#[gpui::test]
fn escape_in_another_window_is_not_for_the_strip(cx: &mut TestAppContext) {
    struct Other;
    impl Render for Other {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div()
        }
    }
    let (app, cx) = open(cx, |_| {});
    let other = cx.add_window(|_, _| Other);
    press(cx, 10., A);
    drag_to(cx, 480., A);
    TestAppContext::simulate_keystrokes(cx, other.into(), "escape");
    settle(cx);
    release(cx, 480., A);
    assert_eq!(log(&app), ["move a 0 3"]);
}

/// Só o id mudou: fora da faixa, o cartão, o dado e o nome são os da aba.
#[gpui::test]
fn another_id_keeps_the_card(cx: &mut TestAppContext) {
    let (app, cx) = open(cx, |app| {
        with_dnd(app);
        let dnd = app.dnd.clone().unwrap();
        app.change = Rc::new(move |_, tabs| {
            let dnd = dnd.clone();
            tabs.drag_item(move |value, _| {
                dnd.draggable(SharedString::from(format!("mine-{value}")))
            })
        });
    });
    press(cx, 10., A);
    drag_to(cx, 20., PLACE);
    assert_eq!(cards(cx), 1);
    let dnd = app.borrow().dnd.clone().unwrap();
    let source = dnd.source().unwrap();
    assert_eq!(source.id, "mine-Aa".into());
    assert_eq!(source.label, Some("Aa".into()));
    assert_eq!(source.data::<DraggedTab>().unwrap().value, "Aa");
}

#[gpui::test]
fn a_vertical_drag_keeps_the_order(cx: &mut TestAppContext) {
    let (app, cx) = open(cx, |app| {
        with_dnd(app);
        app.vertical = true;
    });
    let before = lefts("a");
    press(cx, 10., A);
    drag_to(cx, 300., A);
    assert_eq!(lefts("a"), before);
    release(cx, 300., A);
    assert_eq!(log(&app), ["end a"]);
}

/// Com a rolagem no fim, a faixa não pede mais quadros.
#[gpui::test]
fn the_edge_rests_at_the_end(cx: &mut TestAppContext) {
    let (_, cx) = open(cx, |app| {
        with_dnd(app);
        app.b = ["A long name", "Another name", "Third"]
            .map(String::from)
            .into();
        app.change = Rc::new(|_, tabs| tabs.w(px(250.)));
    });
    // Larguras que não caem num pixel inteiro.
    for scale in [1., 1.25, 1.5] {
        cx.simulate_scale_factor_change(scale);
        settle(cx);
        press(cx, 50., CARD);
        drag_to(cx, 245., B);
        let mut left = 1;
        for _ in 0..200 {
            cx.executor().advance_clock(Duration::from_millis(16));
            left = cx.update(|window, cx| {
                let count = window.simulate_next_frame(cx);
                window.draw(cx).clear(cx);
                count
            });
            cx.run_until_parked();
        }
        assert_eq!(left, 0, "{scale}");
        key(cx, "escape");
        release(cx, 245., B);
    }
}

/// A última aba leva o foco para a outra faixa.
#[gpui::test]
fn the_last_tab_takes_the_focus_along(cx: &mut TestAppContext) {
    let (app, cx) = open(cx, |app| {
        with_dnd(app);
        app.a = vec!["Only".into()];
    });
    press(cx, 10., A);
    drag_to(cx, 10., B);
    release(cx, 10., B);
    assert_eq!(app.borrow().b, ["Only", "One", "Two"]);
    log(&app);
    key(cx, "ctrl-shift-pagedown");
    settle(cx);
    assert_eq!(log(&app), ["move b 0 1"]);
}

/// Uma aba de largura desconhecida chega, e o soltar vem antes do quadro
/// seguinte: a posição já conta com ela.
#[gpui::test]
fn a_drop_right_after_a_new_tab_finds_its_place(cx: &mut TestAppContext) {
    let custom = |strip: &'static str| -> Change {
        Rc::new(move |id, tabs| {
            if id != strip {
                return tabs;
            }
            let content = |_| div().w(px(60.)).into_any_element();
            tabs.tab(TabsTab::new("custom").child_with(content))
        })
    };
    let (app, cx) = open(cx, |app| {
        with_dnd(app);
        app.refuses = true;
    });
    press(cx, 50., CARD);
    drag_to(cx, 480., B);
    app.borrow_mut().change = custom("b");
    frame(cx);
    release(cx, 480., B);
    assert_eq!(log(&app)[0], "receive b card 3");

    let (app, cx) = open(cx, |_| {});
    let x = left("a", 3) + width("a", 3) / 2. - width("a", 0) + 13.;
    press(cx, 10., A);
    drag_to(cx, x, A);
    app.borrow_mut().change = custom("a");
    frame(cx);
    release(cx, x, A);
    assert_eq!(log(&app), ["move a 0 3"]);
}

#[gpui::test]
fn a_disabled_tab_does_not_open_by_itself(cx: &mut TestAppContext) {
    let (app, cx) = open(cx, |app| app.a = vec!["x".into(), "off".into()]);
    let open = |ix: usize| {
        let key = format!("a/tab-{ix}");
        let part = probe::parts().into_iter().find(|p| p.key == key);
        part.unwrap().value == Some(1.)
    };
    assert!(open(0));
    app.borrow_mut().a.remove(0);
    settle(cx);
    assert!(!open(0));
    // Desabilitada por um tempo, a de antes volta.
    app.borrow_mut().a = vec!["y".into(), "x".into()];
    app.borrow_mut().off = vec!["y".into(), "x".into()];
    settle(cx);
    assert!(!open(0) && !open(1));
    app.borrow_mut().off.clear();
    settle(cx);
    assert!(open(1));
}

/// Soltar a aba não é um clique em quem está em volta; um clique ainda é.
#[gpui::test]
fn a_drop_is_not_a_click_around_the_strip(cx: &mut TestAppContext) {
    for dnd in [false, true] {
        let (app, cx) = open(cx, |app| {
            app.clicks = true;
            if dnd {
                with_dnd(app)
            }
        });
        press(cx, 10., A);
        drag_to(cx, 480., A);
        release(cx, 480., A);
        let log_of_drop = log(&app);
        assert_eq!(log_of_drop[0], "move a 0 3");
        assert!(!log_of_drop.contains(&"click".to_string()));
        press(cx, 10., A);
        release(cx, 10., A);
        assert_eq!(log(&app), ["click"]);
    }
}

/// O app recusou, e logo depois abriu outra aba: ela não vem do ponteiro.
#[gpui::test]
fn a_tab_after_a_refused_drop_is_already_in_place(cx: &mut TestAppContext) {
    let (app, cx) = open(cx, |app| {
        with_dnd(app);
        app.refuses = true;
    });
    let end = left("b", 1) + width("b", 1);
    press(cx, 50., CARD);
    drag_to(cx, 480., B);
    let_go(cx, 480., B);
    frame(cx);
    app.borrow_mut().b.push("New".into());
    frame(cx);
    frame(cx);
    near(left("b", 2), end);
}

/// Qualquer mistura de gestos deixa as faixas inteiras.
#[gpui::test]
fn any_use_leaves_the_strips_sound(cx: &mut TestAppContext) {
    let (app, cx) = open(cx, |app| {
        with_dnd(app);
        app.a = (0..9)
            .map(|ix| format!("{ix}{}", "m".repeat(ix % 4)))
            .collect();
    });
    let mut seed = 7_u64;
    let mut roll = |sides: u64| {
        seed = seed
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        (seed >> 33) % sides
    };
    for turn in 0..150 {
        let y = [A, B][roll(2) as usize];
        press(cx, roll(500) as f32, y);
        for _ in 0..roll(4) + 1 {
            go(cx, roll(800) as f32, [A, B, 80., PLACE][roll(4) as usize]);
            for _ in 0..roll(12) {
                frame(cx);
            }
        }
        if roll(5) == 0 {
            key(cx, "escape");
        }
        let_go(cx, roll(500) as f32, [A, B, 80.][roll(3) as usize]);
        // Às vezes o próximo gesto vem no meio da animação.
        for _ in 0..roll(20) {
            frame(cx);
        }
        if roll(3) > 0 {
            continue;
        }
        cx.simulate_mouse_move(at(790., 590.), None, Modifiers::default());
        settle(cx);
        assert_eq!(cards(cx), 0, "{turn}");
        let count = app.borrow().a.len() + app.borrow().b.len();
        assert_eq!(count, 11, "{turn}");
        for id in ["a", "b"] {
            let lefts = lefts(id);
            for ix in 1..lefts.len() {
                near(lefts[ix], lefts[ix - 1] + width(id, ix - 1));
            }
            assert!(
                lefts.first().is_none_or(|left| *left <= 0.),
                "{turn} {lefts:?}"
            );
        }
    }
}

fn with_grip(app: &mut App) {
    with_dnd(app);
    app.grip = true;
}

/// A alça e o botão ficam ao lado das abas, parados, e a faixa não muda de altura.
#[gpui::test]
fn a_piece_at_the_start_stays_put(cx: &mut TestAppContext) {
    let (_, cx) = open(cx, with_dnd);
    let plain = part("a/list").unwrap();
    let (other, first) = (part("b/list").unwrap(), left("a", 0));
    let mut cx = cx.new_app();
    let (app, cx) = open(&mut cx, |app| {
        with_grip(app);
        app.a.extend((0..8).map(|ix| format!("Another tab {ix}")));
    });
    let list = part("a/list").unwrap();
    assert_eq!(
        (list.top(), list.size.height),
        (plain.top(), plain.size.height)
    );
    assert_eq!(
        part("b/list").unwrap(),
        other,
        "o painel de baixo não desce"
    );
    let grip = part("whole/handle").unwrap();
    assert!(grip.left() >= px(0.) && grip.right() <= list.left());
    // As abas começam depois dela, e as setas também.
    near(left("a", 0), f32::from(list.left()));
    assert!(left("a", 0) > first + 30.);
    assert!(part("a/previous").is_none());
    let next = part("a/next").unwrap();
    assert!(next.right() <= list.right() && list.right() < px(470.));

    // Rolada, a alça não sai do lugar, e a seta da esquerda não a cobre.
    let middle = next.center();
    cx.simulate_click(middle, Modifiers::default());
    settle(cx);
    assert!(left("a", 0) < f32::from(grip.left()));
    assert_eq!(part("whole/handle").unwrap(), grip);
    assert!(part("a/previous").unwrap().left() >= list.left());
    // Uma aba que rolou para trás dela não recebe o clique.
    cx.simulate_click(grip.center(), Modifiers::default());
    settle(cx);
    assert!(log(&app).iter().all(|line| !line.starts_with("move")));
}

/// As posições continuam as das abas, dentro da faixa e vindo de outra.
#[gpui::test]
fn a_piece_at_the_start_does_not_count(cx: &mut TestAppContext) {
    let (app, cx) = open(cx, with_grip);
    let from = left("a", 0);
    press(cx, from + 10., A);
    drag_to(cx, left("a", 2) + 5., A);
    // Levantada, ela segue o ponteiro, e as outras abrem espaço no lugar certo.
    near(left("a", 1), from);
    let x = left("a", 2) + 5.;
    release(cx, x, A);
    assert_eq!(log(&app)[0], "move a 0 1");
    near(left("a", 0), from);

    press(cx, left("b", 0) + 10., B);
    drag_to(cx, from + 5., A);
    release(cx, from + 5., A);
    assert_eq!(log(&app)[0], "receive a One 0");
}

/// Em cima da alça ou do botão não é em cima da faixa.
#[gpui::test]
fn a_drop_on_the_start_is_not_on_the_strip(cx: &mut TestAppContext) {
    let (app, cx) = open(cx, with_grip);
    for key in ["whole/handle", "end"] {
        let x = match key {
            "end" => 480.,
            _ => f32::from(part(key).unwrap().center().x),
        };
        press(cx, left("b", 0) + 10., B);
        drag_to(cx, x, A);
        release(cx, x, A);
        assert_eq!(log(&app), ["end nothing"], "{key}");
    }
}

/// A alça leva o painel, e as abas continuam a sair uma a uma.
#[gpui::test]
fn the_grip_takes_the_whole_panel(cx: &mut TestAppContext) {
    let (app, cx) = open(cx, with_grip);
    let grip = part("whole/handle").unwrap().center();
    press(cx, grip.x.into(), grip.y.into());
    let dnd = app.borrow().dnd.clone().unwrap();
    drag_to(cx, 60., PLACE);
    assert!(dnd.is_source(&"whole".into()));
    release(cx, 60., PLACE);
    assert_eq!(log(&app), ["end place"]);

    press(cx, left("a", 1) + 20., A);
    drag_to(cx, 60., PLACE);
    assert!(!dnd.is_source(&"whole".into()));
    assert_eq!(cards(cx), 1);
    release(cx, 60., PLACE);
    assert_eq!(log(&app), ["end place"]);
}

/// Tab: a alça, a aba aberta, o botão do fim e o painel; e nenhum dos dois é uma aba.
#[gpui::test]
fn the_start_comes_before_the_tabs(cx: &mut TestAppContext) {
    let (_, cx) = open(cx, with_grip);
    cx.simulate_accessibility_activation();
    let mut heard = Vec::new();
    for _ in 0..4 {
        cx.update(|window, cx| window.focus_next(cx));
        settle(cx);
        let tree = cx
            .update(|window, _| window.debug_a11y_tree_json())
            .unwrap();
        // O papel do nó em foco.
        let after = |text: &str, key: &str| {
            let rest = text.split_once(key).unwrap().1;
            rest.split('"').next().unwrap().to_string()
        };
        let focus = after(&tree, "\"gpui_focus\": \"");
        let node = tree.split_once(&format!("\"{focus}\": {{")).unwrap().1;
        heard.push(after(node, "\"role\": \""));
    }
    assert_eq!(heard, ["Button", "Tab", "Button", "TabPanel"]);
}
