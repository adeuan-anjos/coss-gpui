//! As [`PageTabs`] com o mouse e o teclado de verdade, num app que guarda a
//! lista: fechar, abrir, arrastar e a largura das abas.

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::Duration;

use coss_gpui::kit::{
    Bounds, Context, InteractiveElement as _, IntoElement, KeyUpEvent, Keystroke, Modifiers,
    MouseButton, MouseDownEvent, MouseUpEvent, ParentElement as _, Pixels, PlatformInput, Point,
    Render, ScrollDelta, ScrollEvent, Styled as _, Window, div, point, px, size,
};
use coss_gpui::{PageTab, PageTabs, dnd::array_move, probe};
use gpui::{TestAppContext, VisualTestContext};

/// O app: a lista, a página aberta e o que foi pedido.
struct App {
    pages: Vec<String>,
    shown: String,
    log: Vec<String>,
    /// Pergunta antes de fechar: a aba fica.
    keeps: bool,
}

type Shared = Rc<RefCell<App>>;

struct View(Shared);

impl Render for View {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let app = self.0.borrow();
        let on = || self.0.clone();
        let (show, close, reorder, add) = (on(), on(), on(), on());
        let tabs = PageTabs::new("t")
            .value(app.shown.clone())
            .tabs(app.pages.iter().map(|page| {
                PageTab::new(page.clone())
                    .label(format!("Page {page}"))
                    .unsaved(page == "u")
                    .closable(page != "fixed")
            }))
            .on_value_change(move |page, _, _| {
                let mut app = show.borrow_mut();
                app.log.push(format!("show {page}"));
                app.shown = page.to_string();
            })
            .on_close(move |page, _, _| {
                let mut app = close.borrow_mut();
                app.log.push(format!("close {page}"));
                if app.keeps {
                    return;
                }
                let ix = app.pages.iter().position(|p| *p == *page).unwrap();
                app.pages.remove(ix);
                if app.shown == *page {
                    let last = app.pages.len().saturating_sub(1);
                    app.shown = app.pages.get(ix.min(last)).cloned().unwrap_or_default();
                }
            })
            .on_reorder(move |from, to, _, _| {
                let mut app = reorder.borrow_mut();
                app.log.push(format!("move {from} {to}"));
                array_move(&mut app.pages, from, to);
            })
            .on_add(move |_, _| {
                let mut app = add.borrow_mut();
                let page = format!("new{}", app.pages.len());
                app.pages.push(page.clone());
                app.shown = page;
            });
        let covered = COVER.with(|cover| cover.borrow().as_ref().is_some_and(|c| c.get()));
        let cover = covered.then(|| div().absolute().inset_0().occlude());
        div().size_full().relative().child(tabs).children(cover)
    }
}

thread_local! {
    /// Uma camada por cima de tudo, no teste que a usa.
    static COVER: RefCell<Option<Rc<Cell<bool>>>> = const { RefCell::new(None) };
}

fn open<'a>(
    cx: &'a mut TestAppContext,
    pages: &[&str],
    width: f32,
) -> (Shared, &'a mut VisualTestContext) {
    cx.update(coss_gpui::init);
    probe::enable();
    let executor = cx.executor();
    coss_gpui::clock::set_source(Some(Box::new(move || executor.now())));
    let app = Rc::new(RefCell::new(App {
        pages: pages.iter().map(|page| page.to_string()).collect(),
        shown: pages[0].to_string(),
        log: Vec::new(),
        keeps: false,
    }));
    let (_, cx) = cx.add_window_view({
        let app = app.clone();
        move |_, _| View(app)
    });
    cx.simulate_resize(size(px(width), px(200.)));
    settle(cx);
    (app, cx)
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

fn part(name: &str) -> Option<Bounds<Pixels>> {
    let key = format!("t/{name}");
    let part = probe::parts().into_iter().find(|p| p.key == key)?;
    Some(part.bounds)
}

fn tab(ix: usize) -> (f32, f32) {
    let bounds = part(&format!("tab-{ix}")).unwrap_or_else(|| panic!("sem a aba {ix}"));
    (bounds.left().into(), bounds.right().into())
}

fn width(ix: usize) -> f32 {
    tab(ix).1 - tab(ix).0
}

fn at(x: f32) -> Point<Pixels> {
    point(px(x), px(18.))
}

fn hover(cx: &mut VisualTestContext, position: Point<Pixels>) {
    cx.simulate_mouse_move(position, None, Modifiers::default());
    frame(cx);
    frame(cx);
}

fn click(cx: &mut VisualTestContext, x: f32) {
    hover(cx, at(x));
    let none = Modifiers::default();
    cx.simulate_mouse_down(at(x), MouseButton::Left, none);
    frame(cx);
    cx.simulate_mouse_up(at(x), MouseButton::Left, none);
    frame(cx);
    frame(cx);
}

/// O meio do fechar de uma aba com o ponteiro.
fn cross(ix: usize) -> f32 {
    tab(ix).1 - 4. - 4. - 10.
}

fn press(cx: &mut VisualTestContext, x: f32) {
    hover(cx, at(x));
    cx.simulate_mouse_down(at(x), MouseButton::Left, Modifiers::default());
    frame(cx);
}

fn drag_to(cx: &mut VisualTestContext, x: f32) {
    cx.simulate_mouse_move(at(x), Some(MouseButton::Left), Modifiers::default());
    settle(cx);
}

fn release(cx: &mut VisualTestContext, x: f32) {
    cx.simulate_mouse_up(at(x), MouseButton::Left, Modifiers::default());
    settle(cx);
}

fn log(app: &Shared) -> Vec<String> {
    std::mem::take(&mut app.borrow_mut().log)
}

fn pages(app: &Shared) -> String {
    app.borrow().pages.join(" ")
}

#[gpui::test]
fn tabs_share_the_width_and_then_scroll(cx: &mut TestAppContext) {
    let (_, cx) = open(cx, &["a", "b", "c"], 1000.);
    // Com sobra: a largura máxima, uma depois da outra, desde a borda.
    assert_eq!(tab(0), (0., 200.));
    assert_eq!(tab(2), (400., 600.));
    cx.simulate_resize(size(px(540.), px(200.)));
    settle(cx);
    assert!(width(0) < 170. && width(0) >= 140., "{}", width(0));
    assert_eq!(width(0), width(2));
    assert!(part("next").is_none());
    cx.simulate_resize(size(px(400.), px(200.)));
    settle(cx);
    assert_eq!(width(0), 140.);
    assert!(part("next").is_some());
}

#[gpui::test]
fn the_close_button_closes_without_opening(cx: &mut TestAppContext) {
    let (app, cx) = open(cx, &["a", "b", "c"], 1000.);
    hover(cx, at(300.));
    click(cx, cross(1));
    assert_eq!(log(&app), ["close b"]);
    assert_eq!(pages(&app), "a c");
}

/// O fechar da próxima aba fica sob o ponteiro parado.
#[gpui::test]
fn closing_in_a_row_does_not_move_the_button(cx: &mut TestAppContext) {
    let (app, cx) = open(cx, &["a", "b", "c", "d", "e"], 800.);
    let before = width(0);
    assert!(before < 200.);
    let x = cross(1);
    for _ in 0..3 {
        click(cx, x);
    }
    assert_eq!(log(&app), ["close b", "close c", "close d"]);
    assert_eq!(width(0), before);
    // Fora da faixa, elas crescem.
    hover(cx, point(px(300.), px(150.)));
    settle(cx);
    assert_eq!(width(0), 200.);
}

#[gpui::test]
fn closing_from_the_end_keeps_the_button_too(cx: &mut TestAppContext) {
    let (app, cx) = open(cx, &["a", "b", "c", "d", "e"], 800.);
    let x = cross(4);
    click(cx, x);
    settle(cx);
    assert!((cross(3) - x).abs() <= 1., "{} {x}", cross(3));
    assert_eq!(log(&app), ["close e"]);
}

#[gpui::test]
fn the_middle_button_closes(cx: &mut TestAppContext) {
    let (app, cx) = open(cx, &["a", "b", "fixed"], 1000.);
    for x in [300., 500.] {
        hover(cx, at(x));
        for event in [
            PlatformInput::MouseDown(MouseDownEvent {
                button: MouseButton::Middle,
                position: at(x),
                click_count: 1,
                ..Default::default()
            }),
            PlatformInput::MouseUp(MouseUpEvent {
                button: MouseButton::Middle,
                position: at(x),
                click_count: 1,
                ..Default::default()
            }),
        ] {
            cx.update(|window, cx| window.dispatch_event(event, cx));
        }
        settle(cx);
        hover(cx, point(px(300.), px(150.)));
    }
    assert_eq!(log(&app), ["close b"]);
}

#[gpui::test]
fn the_add_button_follows_the_last_tab(cx: &mut TestAppContext) {
    let (app, cx) = open(cx, &["a", "b"], 1000.);
    click(cx, 400. + 10. + 14.);
    settle(cx);
    assert_eq!(pages(&app), "a b new2");
    assert_eq!(app.borrow().shown, "new2");
    // Com a faixa cheia, ele continua à vista, no fim.
    cx.simulate_resize(size(px(360.), px(200.)));
    settle(cx);
    click(cx, 360. - 4. - 14.);
    settle(cx);
    assert_eq!(pages(&app), "a b new2 new3");
    // E a nova aba aparece inteira, depois de abrir espaço e rolar.
    settle(cx);
    assert!(tab(3).1 <= 360. - 42. + 0.1, "{:?}", tab(3));
}

#[gpui::test]
fn a_tab_opens_on_press_and_only_once(cx: &mut TestAppContext) {
    let (app, cx) = open(cx, &["a", "b", "c"], 1000.);
    press(cx, 260.);
    assert_eq!(log(&app), ["show b"]);
    release(cx, 260.);
    assert!(log(&app).is_empty());
    // Tremer um pouco não arrasta.
    press(cx, 260.);
    drag_to(cx, 263.);
    release(cx, 263.);
    assert!(log(&app).is_empty());
}

#[gpui::test]
fn dragging_moves_a_tab(cx: &mut TestAppContext) {
    let (app, cx) = open(cx, &["a", "b", "c", "d"], 1000.);
    press(cx, 50.);
    drag_to(cx, 140.);
    // Ela segue o ponteiro, e as outras ainda não.
    assert_eq!((tab(0).0, tab(1).0), (90., 200.));
    drag_to(cx, 300.);
    assert_eq!((tab(0).0, tab(1).0, tab(2).0), (250., 0., 400.));
    release(cx, 300.);
    assert_eq!(log(&app), ["move 0 1"]);
    assert_eq!(pages(&app), "b a c d");
    // No lugar, sem nada fora dele.
    assert_eq!([0, 1, 2, 3].map(|ix| tab(ix).0), [0., 200., 400., 600.]);
    // Para trás, até a ponta: não sai da faixa.
    press(cx, 650.);
    drag_to(cx, -300.);
    assert_eq!(tab(3).0, 0.);
    release(cx, -300.);
    assert_eq!(pages(&app), "d b a c");
}

#[gpui::test]
fn the_dropped_tab_glides_to_its_place(cx: &mut TestAppContext) {
    let (_, cx) = open(cx, &["a", "b", "c"], 1000.);
    press(cx, 50.);
    drag_to(cx, 310.);
    cx.simulate_mouse_up(at(310.), MouseButton::Left, Modifiers::default());
    frame(cx);
    let first = tab(1).0;
    assert!((200. ..261.).contains(&first), "{first}");
    frame(cx);
    frame(cx);
    assert!(tab(1).0 < first);
    settle(cx);
    assert_eq!(tab(1).0, 200.);
}

#[gpui::test]
fn escape_puts_the_tab_back(cx: &mut TestAppContext) {
    let (app, cx) = open(cx, &["a", "b", "c"], 1000.);
    press(cx, 50.);
    drag_to(cx, 450.);
    cx.simulate_keystrokes("escape");
    settle(cx);
    assert_eq!([0, 1, 2].map(|ix| tab(ix).0), [0., 200., 400.]);
    release(cx, 450.);
    assert!(log(&app).is_empty());
    assert_eq!(pages(&app), "a b c");
}

#[gpui::test]
fn a_closed_tab_ends_its_drag(cx: &mut TestAppContext) {
    let (app, cx) = open(cx, &["a", "b", "c"], 1000.);
    press(cx, 250.);
    drag_to(cx, 300.);
    app.borrow_mut().pages.remove(1);
    settle(cx);
    assert_eq!([0, 1].map(|ix| tab(ix).0), [0., 200.]);
    release(cx, 300.);
    assert_eq!(log(&app), ["show b"]);
}

#[gpui::test]
fn dragging_at_the_edge_scrolls(cx: &mut TestAppContext) {
    let (app, cx) = open(cx, &["a", "b", "c", "d", "e", "f"], 400.);
    press(cx, 50.);
    drag_to(cx, 350.);
    for _ in 0..80 {
        frame(cx);
    }
    release(cx, 350.);
    assert_eq!(log(&app), ["move 0 5"]);
    assert_eq!(pages(&app), "b c d e f a");
}

fn key(cx: &mut VisualTestContext, key: &'static str) {
    cx.simulate_keystrokes(key);
    cx.simulate_event(KeyUpEvent {
        keystroke: Keystroke::parse(key).unwrap(),
    });
    settle(cx);
}

#[gpui::test]
fn the_keyboard_opens_moves_and_closes(cx: &mut TestAppContext) {
    let (app, cx) = open(cx, &["a", "b", "c", "fixed"], 1000.);
    click(cx, 50.);
    hover(cx, point(px(300.), px(150.)));
    key(cx, "right");
    assert_eq!(log(&app), ["show b"]);
    key(cx, "ctrl-shift-pagedown");
    assert_eq!(log(&app), ["move 1 2"]);
    assert_eq!(pages(&app), "a c b fixed");
    key(cx, "ctrl-shift-pageup");
    key(cx, "ctrl-shift-pageup");
    // Na ponta, não há para onde ir.
    key(cx, "ctrl-shift-pageup");
    assert_eq!(log(&app), ["move 2 1", "move 1 0"]);
    key(cx, "delete");
    assert_eq!(log(&app), ["close b"]);
    // O foco passa para a aba aberta, e a fixa não fecha.
    key(cx, "end");
    key(cx, "delete");
    assert_eq!(log(&app), ["show fixed"]);
}

/// O app perguntou antes, e a pessoa desistiu.
#[gpui::test]
fn a_refused_close_changes_nothing(cx: &mut TestAppContext) {
    let (app, cx) = open(cx, &["a", "b", "c"], 1000.);
    app.borrow_mut().keeps = true;
    hover(cx, at(300.));
    click(cx, cross(1));
    settle(cx);
    assert_eq!(log(&app), ["close b"]);
    assert_eq!([0, 1, 2].map(|ix| tab(ix).0), [0., 200., 400.]);
}

#[gpui::test]
fn the_common_wheel_scrolls_the_strip(cx: &mut TestAppContext) {
    let (_, cx) = open(cx, &["a", "b", "c", "d", "e", "f"], 400.);
    let before = tab(0).0;
    cx.simulate_event(ScrollEvent {
        position: at(100.),
        delta: ScrollDelta::Lines(point(0., -1.)),
        ..Default::default()
    });
    settle(cx);
    assert!(tab(0).0 < before - 30., "{:?}", tab(0));
}

#[gpui::test]
fn the_last_tab_can_close(cx: &mut TestAppContext) {
    let (app, cx) = open(cx, &["a"], 1000.);
    click(cx, cross(0));
    settle(cx);
    assert_eq!(pages(&app), "");
    // O "+" volta ao começo da faixa.
    click(cx, 24.);
    settle(cx);
    assert_eq!(pages(&app), "new0");
    assert_eq!(tab(0), (0., 200.));
}

#[gpui::test]
fn a_screen_reader_hears_what_is_unsaved(cx: &mut TestAppContext) {
    let (_, cx) = open(cx, &["u", "b"], 1000.);
    cx.simulate_accessibility_activation();
    hover(cx, at(100.));
    settle(cx);
    let tree = cx
        .update(|window, _| window.debug_a11y_tree_json())
        .unwrap();
    assert!(tree.contains("Page u, unsaved"), "{tree}");
    assert!(tree.contains("Close Page u"));
    assert!(tree.contains("New tab"));
}

/// Os lados: reta na esquerda, curva na direita, e o pé na linha de baixo.
#[gpui::test]
fn the_left_side_is_straight_at_every_scale(cx: &mut TestAppContext) {
    let (_, cx) = open(cx, &["a", "b"], 1000.);
    for scale in [1., 1.25, 1.5, 1.75, 2., 3.] {
        cx.simulate_scale_factor_change(scale);
        settle(cx);
        let quads = cx.update(|window, _| window.painted_quads());
        let edges = |quad: &gpui::Quad| {
            let b = quad.border_widths;
            [b.top, b.right, b.bottom, b.left].map(|edge| edge.as_f32())
        };
        // A faixa tem só a linha de cima e a de baixo.
        let strip = quads
            .iter()
            .find(|quad| matches!(edges(quad), [t, r, b, l] if t > 0. && b > 0. && r + l == 0.))
            .unwrap();
        // A aba encostada: em cima e à direita.
        let body = quads
            .iter()
            .find(|quad| matches!(edges(quad), [t, r, b, l] if t > 0. && r > 0. && b + l == 0.))
            .unwrap_or_else(|| panic!("sem a aba reta a {scale}"));
        assert_eq!(body.bounds.left().as_f32(), 0.);
        assert_eq!(body.corner_radii.top_left.as_f32(), 0.);
        assert!(body.corner_radii.top_right.as_f32() > 0.);
        // Só um pé, o da direita, na mesma linha da faixa.
        let feet: Vec<_> = quads
            .iter()
            .filter(|quad| matches!(edges(quad), [t, _, b, _] if t == 0. && b > 0.))
            .collect();
        assert!(!feet.is_empty());
        for foot in feet {
            assert!(edges(foot)[3] > 0., "pé à esquerda a {scale}");
            assert_eq!(foot.bounds.bottom(), strip.bounds.bottom(), "a {scale}");
            let line = edges(body)[1];
            assert_eq!(
                foot.bounds.left().as_f32(),
                body.bounds.right().as_f32() - line
            );
        }
    }
}

/// Defeito de 29/12/2026, no Xadrez Digital a 150%: o arredondamento da largura
/// somava 2 px na faixa toda ao fechar a última aba, e a seta aparecia em cima do
/// fechar da nova última, com todas as abas à vista.
#[gpui::test]
fn no_arrow_covers_the_close_button_at_any_scale(cx: &mut TestAppContext) {
    let names = ["a", "b", "c", "d", "e", "f", "g", "h", "i"];
    let mut cases = 0;
    for scale in [1., 1.25, 1.5, 1.75, 2.] {
        let (app, cx) = open(cx, &names, 1000.);
        cx.simulate_scale_factor_change(scale);
        for step in 0..14 {
            let window = 703. + step as f32 * 61.3;
            {
                let mut app = app.borrow_mut();
                app.pages = names.map(String::from).to_vec();
                app.shown = "i".into();
            }
            cx.simulate_mouse_move(point(px(300.), px(150.)), None, Modifiers::default());
            settle(cx);
            cx.simulate_resize(size(px(window), px(200.)));
            settle(cx);
            settle(cx);
            let x = cross(names.len() - 1);
            hover(cx, at(x));
            for left in (1..names.len()).rev() {
                // A que resta ainda alcança o ponteiro.
                if (left + 1) as f32 * 200. - 28. < x {
                    break;
                }
                tap(cx, x);
                settle(cx);
                let what = format!("escala {scale}, janela {window}, restam {left}");
                assert_eq!(app.borrow().pages.len(), left, "{what}");
                assert!(part("next").is_none(), "{what}: seta sobre o fechar");
                cases += 1;
            }
        }
    }
    assert!(cases >= 200, "{cases}");
}

/// Na ponta, o fechar da última aba fica debaixo da seta: a série rápida de
/// cliques nela não fecha nada, e o clique depois de uma pausa fecha.
#[gpui::test]
fn quick_clicks_on_the_arrow_do_not_close_the_tab_below(cx: &mut TestAppContext) {
    let names = ["a", "b", "c", "d", "e", "f", "g", "h", "i"];
    let (app, cx) = open(cx, &names, 700.);
    let x = f32::from(part("next").unwrap().center().x);
    hover(cx, at(x));
    for _ in 0..15 {
        tap(cx, x);
        for _ in 0..6 {
            frame(cx);
        }
    }
    assert!(part("next").is_none());
    assert!(app.borrow().log.is_empty(), "{:?}", app.borrow().log);
    for _ in 0..20 {
        frame(cx);
    }
    tap(cx, x);
    assert_eq!(log(&app), ["close i"]);
}

/// Os defeitos da auditoria de 30/12/2026.
fn wait(cx: &mut VisualTestContext, ms: u64) {
    for _ in 0..ms / 16 {
        frame(cx);
    }
}

/// Nove abas sem o "+", com o que foi pedido.
fn nine(
    cx: &mut TestAppContext,
    window: f32,
) -> (Rc<RefCell<Vec<String>>>, &mut VisualTestContext) {
    let log: Rc<RefCell<Vec<String>>> = Rc::default();
    let shown = Rc::new(RefCell::new(String::from("a")));
    let cx = open_alone(cx, window, {
        let log = log.clone();
        move || {
            let (closed, opened, value) = (log.clone(), log.clone(), shown.clone());
            plain(&["a", "b", "c", "d", "e", "f", "g", "h", "i"])
                .value(shown.borrow().clone())
                .on_value_change(move |page, _, _| {
                    opened.borrow_mut().push(format!("show {page}"));
                    *value.borrow_mut() = page.to_string();
                })
                .on_close(move |page, _, _| closed.borrow_mut().push(format!("close {page}")))
        }
    });
    (log, cx)
}

fn scroll_to_the_end(cx: &mut VisualTestContext, pointer: f32) {
    cx.simulate_event(ScrollEvent {
        position: at(pointer),
        delta: ScrollDelta::Pixels(point(px(-5000.), px(0.))),
        ..Default::default()
    });
}

/// Clica na seta até ela sumir; devolve onde ela estava.
fn arrow_to_the_end(cx: &mut VisualTestContext) -> f32 {
    let x = f32::from(part("next").unwrap().center().x);
    hover(cx, at(x));
    while part("next").is_some() {
        tap(cx, x);
        wait(cx, 432);
    }
    x
}

/// O que se clica é a aba que está ali, e não a que ainda vai chegar.
#[gpui::test]
fn a_moving_tab_takes_its_clicks_along(cx: &mut TestAppContext) {
    for middle in [false, true] {
        let (app, cx) = open(cx, &["a", "b", "c", "d"], 1000.);
        let x = cross(1);
        hover(cx, at(x));
        tap(cx, x);
        assert!(tab(1).0 > 300., "{:?}", tab(1));
        if middle {
            middle_click(cx, 450.);
        } else {
            tap(cx, 450.);
        }
        let expected = if middle { "close c" } else { "show c" };
        assert_eq!(log(&app).last().unwrap(), expected);
    }
}

/// O arraste começado numa aba a caminho a leva de onde ela aparece.
#[gpui::test]
fn a_moving_tab_is_dragged_from_where_it_is(cx: &mut TestAppContext) {
    let (_, cx) = open(cx, &["a", "b", "c", "d"], 1000.);
    let x = cross(1);
    hover(cx, at(x));
    tap(cx, x);
    let before = tab(1).0;
    let at_x = before + 60.;
    let none = Modifiers::default();
    cx.simulate_mouse_down(at(at_x), MouseButton::Left, none);
    cx.simulate_mouse_move(at(at_x + 10.), Some(MouseButton::Left), none);
    frame(cx);
    let after = tab(1).0;
    assert!((after - before - 10.).abs() <= 1., "{before} -> {after}");
}

/// Uma camada por cima da faixa (um menu) fica com o clique dela.
#[gpui::test]
fn a_layer_over_the_strip_keeps_its_clicks(cx: &mut TestAppContext) {
    let covered = Rc::new(Cell::new(false));
    let (app, cx) = open(cx, &["a", "b", "c", "d", "e", "f", "g", "h"], 700.);
    COVER.with(|cover| *cover.borrow_mut() = Some(covered.clone()));
    settle(cx);
    // O próximo fechar.
    let x = cross(1);
    hover(cx, at(x));
    tap(cx, x);
    assert_eq!(log(&app), ["close b"]);
    covered.set(true);
    frame(cx);
    tap(cx, x);
    assert!(log(&app).is_empty());
    covered.set(false);
    settle(cx);
    // O lugar da seta: o clique que ela descartaria nem chega a ela, e a
    // proteção continua a contar do último na seta.
    let x = arrow_to_the_end(cx);
    covered.set(true);
    // Tantos cliques nela que, se contassem, a proteção não acabaria.
    for _ in 0..4 {
        frame(cx);
        tap(cx, x);
        wait(cx, 160);
    }
    assert!(log(&app).is_empty());
    covered.set(false);
    frame(cx);
    tap(cx, x);
    assert_eq!(log(&app), ["close h"]);
}

/// A proteção do clique a mais é só do botão esquerdo.
#[gpui::test]
fn the_middle_button_closes_where_the_arrow_was(cx: &mut TestAppContext) {
    let (log, cx) = nine(cx, 700.);
    let x = arrow_to_the_end(cx);
    middle_click(cx, x);
    assert_eq!(*log.borrow(), ["close i"]);
}

/// Rolar ou trocar de página acaba com a série de cliques na seta.
#[gpui::test]
fn another_gesture_ends_the_clicks_on_the_arrow(cx: &mut TestAppContext) {
    for keyboard in [false, true] {
        let (log, cx) = nine(cx, 700.);
        if keyboard {
            click(cx, 40.);
        }
        let x = f32::from(part("next").unwrap().center().x);
        hover(cx, at(x));
        tap(cx, x);
        if keyboard {
            cx.simulate_keystrokes("end");
            frame(cx);
        }
        scroll_to_the_end(cx, x);
        frame(cx);
        frame(cx);
        assert!(part("next").is_none());
        tap(cx, x);
        assert_eq!(log.borrow().last().unwrap(), "close i");
    }
}

/// Uma aba sem fechar, no lugar da que fechou, abre com o clique.
#[gpui::test]
fn a_tab_that_does_not_close_opens(cx: &mut TestAppContext) {
    let (app, cx) = open(cx, &["a", "b", "fixed", "d"], 1000.);
    let x = cross(1);
    hover(cx, at(x));
    tap(cx, x);
    wait(cx, 160);
    tap(cx, x);
    assert_eq!(log(&app), ["close b", "show fixed"]);
}

/// Na ponta não sobra seta, também quando o mínimo cai em meio pixel (112,5%).
#[gpui::test]
fn the_end_has_no_arrow_at_any_scale(cx: &mut TestAppContext) {
    for scale in [1., 1.125, 1.25, 1.375, 1.5, 1.75, 2., 2.25, 3.] {
        for window in [500., 700., 701.3] {
            let (_, cx) = nine(cx, window);
            cx.simulate_scale_factor_change(scale);
            settle(cx);
            scroll_to_the_end(cx, 100.);
            settle(cx);
            assert!(part("next").is_none(), "a {scale}, em {window}");
            assert!(part("previous").is_some());
        }
    }
}

/// O app escolhe a aba nova um quadro depois de criá-la.
#[gpui::test]
fn a_new_tab_chosen_a_little_later_is_there_at_once(cx: &mut TestAppContext) {
    let (app, cx) = open(cx, &["a", "b", "c", "d", "e", "f"], 700.);
    app.borrow_mut().pages.push("z".into());
    frame(cx);
    app.borrow_mut().shown = "z".into();
    frame(cx);
    assert!(tab(6).1 <= f32::from(part("list").unwrap().right()) + 1.);
    already_there(cx, "um quadro depois");
}

#[gpui::test]
fn the_first_tab_of_an_empty_strip_is_there_at_once(cx: &mut TestAppContext) {
    let (app, cx) = open(cx, &["a"], 700.);
    hover(cx, at(cross(0)));
    tap(cx, cross(0));
    settle(cx);
    {
        let mut app = app.borrow_mut();
        app.pages.push("z".into());
        app.shown = "z".into();
    }
    frame(cx);
    assert_eq!(f32::from(part("list").unwrap().right()), 200.);
    already_there(cx, "a primeira");
}

/// O prazo conta do fim da animação, também com um clique no meio dela.
#[gpui::test]
fn a_click_during_the_slide_does_not_shorten_the_wait(cx: &mut TestAppContext) {
    let (log, cx) = nine(cx, 700.);
    // Falta pouco: a seta some antes de a animação acabar.
    scroll_to_the_end(cx, 100.);
    settle(cx);
    cx.simulate_event(ScrollEvent {
        position: at(100.),
        delta: ScrollDelta::Pixels(point(px(6.), px(0.))),
        ..Default::default()
    });
    settle(cx);
    let x = f32::from(part("next").unwrap().center().x);
    hover(cx, at(x));
    tap(cx, x);
    let mut passed = 16;
    while part("next").is_some() {
        frame(cx);
        passed += 16;
    }
    assert!(passed < 330, "{passed}");
    tap(cx, x);
    // Mais de 300 ms depois deste clique, e menos de 300 do fim da animação.
    while passed < 660 {
        frame(cx);
        passed += 16;
    }
    tap(cx, x);
    assert!(log.borrow().is_empty(), "{log:?}");
}

/// Nada da aba levantada nem da que some passa do fim da faixa.
#[gpui::test]
fn nothing_is_painted_past_the_strip(cx: &mut TestAppContext) {
    let place = Rc::new(Cell::new((1., 420.)));
    let cx = open_alone(cx, 900., {
        let place = place.clone();
        move || {
            let (left, width) = place.get();
            PageTabs::new("t")
                .tabs(
                    ["a", "b", "c", "d", "e", "f"]
                        .map(|page| PageTab::new(page).label(page).unsaved(true)),
                )
                .on_reorder(|_, _, _, _| {})
                .ml(px(left))
                .w(px(width))
        }
    });
    cx.simulate_scale_factor_change(1.5);
    let mut tried = 0;
    for step in 0..400 {
        place.set((1. + step as f32 * 0.7, 420. + (step % 7) as f32 * 3.3));
        frame(cx);
        frame(cx);
        let right = f32::from(part("list").unwrap().right());
        // Só onde a conta passa um triz do pixel inteiro.
        let end = (right * 1.5).round();
        if right * 1.5 <= end {
            continue;
        }
        tried += 1;
        let from = tab(1).0 + 40.;
        press(cx, from);
        // A marca fica em cima do fim da faixa.
        for x in [from + 20., right - 82.] {
            cx.simulate_mouse_move(at(x), Some(MouseButton::Left), Modifiers::default());
            frame(cx);
        }
        // A marca de não salva da aba levantada, redonda.
        let mut seen = 0;
        for quad in quads(cx) {
            let width = quad.bounds.size.width.as_f32();
            if width > 15. || quad.corner_radii.top_left.as_f32() < width / 2. - 1. {
                continue;
            }
            seen += 1;
            let mask = quad.content_mask.bounds.right().as_f32();
            assert!(mask <= end, "em {:?}: {mask} passa de {end}", place.get());
        }
        assert!(seen > 0);
        release(cx, right - 82.);
        settle(cx);
        if tried == 5 {
            break;
        }
    }
    assert!(tried > 0);
}

/// O começo de cada aba na tela.
fn lefts() -> Vec<f32> {
    (0..20)
        .map_while(|ix| part(&format!("tab-{ix}")))
        .map(|bounds| bounds.left().into())
        .collect()
}

/// Aperta e solta sem mexer o ponteiro, num quadro só.
fn tap(cx: &mut VisualTestContext, x: f32) {
    let none = Modifiers::default();
    cx.simulate_mouse_down(at(x), MouseButton::Left, none);
    cx.simulate_mouse_up(at(x), MouseButton::Left, none);
    frame(cx);
}

/// Quadro a quadro, `value` vai de `from` a `to` sem pular nem voltar.
#[track_caller]
fn glides(cx: &mut VisualTestContext, from: f32, to: f32, value: impl Fn() -> f32) {
    let way = (to - from).signum();
    let mut before = from;
    let mut steps = 0;
    for _ in 0..16 {
        let now = value();
        let step = (now - before) * way;
        assert!(step >= -0.6, "voltou: {before} -> {now}");
        assert!(step <= (to - from).abs() * 0.45, "pulou: {before} -> {now}");
        steps += usize::from(step > 0.5);
        before = now;
        frame(cx);
    }
    assert!((before - to).abs() <= 0.6, "parou em {before}, não em {to}");
    assert!(steps >= 4, "só {steps} passos");
}

/// Defeito de 29/12/2026: ao fechar, as abas apareciam de uma vez no lugar novo.
#[gpui::test]
fn closing_slides_the_other_tabs(cx: &mut TestAppContext) {
    let (_, cx) = open(cx, &["a", "b", "c", "d"], 1000.);
    hover(cx, at(300.));
    tap(cx, cross(1));
    assert_eq!(lefts()[0], 0.);
    glides(cx, 400., 200., || tab(1).0);
    assert_eq!(lefts(), [0., 200., 400.]);
}

#[gpui::test]
fn the_width_grows_little_by_little(cx: &mut TestAppContext) {
    let (_, cx) = open(cx, &["a", "b", "c", "d", "e"], 800.);
    let narrow = width(0);
    hover(cx, at(200.));
    tap(cx, cross(1));
    settle(cx);
    assert_eq!(width(0), narrow);
    cx.simulate_mouse_move(point(px(300.), px(150.)), None, Modifiers::default());
    frame(cx);
    glides(cx, narrow, 189.5, || width(0));
}

/// Dois cliques no mesmo lugar, com a próxima ainda a caminho.
#[gpui::test]
fn quick_clicks_close_one_tab_each(cx: &mut TestAppContext) {
    for gap in [0, 1, 3, 6] {
        let (app, cx) = open(cx, &["a", "b", "c", "d", "e"], 800.);
        hover(cx, at(200.));
        let x = cross(1);
        hover(cx, at(x));
        for _ in 0..3 {
            tap(cx, x);
            for _ in 0..gap {
                frame(cx);
            }
        }
        assert_eq!(log(&app), ["close b", "close c", "close d"], "a cada {gap}");
        settle(cx);
        assert_eq!(lefts().len(), 2);
    }
}

/// Os lados das abas não mudam mais a partir deste quadro.
#[track_caller]
fn already_there(cx: &mut VisualTestContext, what: &str) {
    let places = || -> Vec<f32> { lefts().into_iter().chain([width(0)]).collect() };
    let first = places();
    for step in 0..48 {
        frame(cx);
        for (now, first) in places().iter().zip(&first) {
            assert!(
                (now - first).abs() <= 0.6,
                "{what}, quadro {step}: {first} -> {now}"
            );
        }
    }
}

/// Defeito de 29/12/2026: a aba nova levava 0,6 s para chegar (o espaço se
/// abria e só então a faixa rolava). Ela aparece pronta no primeiro quadro.
#[gpui::test]
fn a_new_tab_is_there_at_once(cx: &mut TestAppContext) {
    // Com lugar de sobra, encolhendo as outras, passando a rolar e já rolando.
    for (count, window) in [(2, 1000.), (5, 800.), (4, 620.), (9, 700.)] {
        let names: Vec<String> = (0..count).map(|ix| format!("p{ix}")).collect();
        let names: Vec<&str> = names.iter().map(String::as_str).collect();
        let (app, cx) = open(cx, &names, window);
        let what = format!("{count} abas em {window}");
        let add = f32::from(part("list").unwrap().right()) + 24.;
        hover(cx, at(add));
        tap(cx, add);
        assert_eq!(app.borrow().pages.len(), count + 1, "{what}");
        let view = part("list").unwrap();
        assert!(tab(count).0 >= -0.5, "{what}: {:?}", tab(count));
        assert!(
            tab(count).1 <= f32::from(view.right()) + 1.,
            "{what}: {:?}",
            tab(count)
        );
        assert!(part("next").is_none(), "{what}: seta sobre a aba nova");
        already_there(cx, &what);
        sound(&app, &what);
    }
}

/// Abrir várias em seguida, uma por quadro: todas entram, e a última à vista.
#[gpui::test]
fn tabs_open_as_fast_as_the_clicks(cx: &mut TestAppContext) {
    let (app, cx) = open(cx, &["a"], 800.);
    for count in 2..=12 {
        let add = f32::from(part("list").unwrap().right()) + 24.;
        hover(cx, at(add));
        tap(cx, add);
        assert_eq!(app.borrow().pages.len(), count);
        let end = f32::from(part("list").unwrap().right());
        assert!((tab(count - 1).1 - end).abs() <= 1., "{count}");
    }
    already_there(cx, "doze abas");
}

/// Uma aba que abre com outra ainda fechando: tudo vai para o lugar.
#[gpui::test]
fn opening_ends_the_movement_of_a_close(cx: &mut TestAppContext) {
    let (app, cx) = open(cx, &["a", "b", "c", "d", "e", "f", "g"], 700.);
    hover(cx, at(200.));
    tap(cx, cross(1));
    frame(cx);
    {
        let mut app = app.borrow_mut();
        app.pages.push("z".into());
        app.shown = "z".into();
    }
    frame(cx);
    already_there(cx, "abrir no meio do fechar");
    sound(&app, "abrir no meio do fechar");
}

#[gpui::test]
fn the_keyboard_slides_the_tabs_too(cx: &mut TestAppContext) {
    let (_, cx) = open(cx, &["a", "b", "c"], 1000.);
    click(cx, 50.);
    hover(cx, point(px(300.), px(150.)));
    cx.simulate_keystrokes("ctrl-shift-pagedown");
    frame(cx);
    glides(cx, 0., 200., || tab(1).0);
    assert_eq!(lefts(), [0., 200., 400.]);
}

/// Fechar no fim de uma faixa que rola: nada pula, e nada fica para trás.
#[gpui::test]
fn closing_at_the_end_of_a_scrolled_strip(cx: &mut TestAppContext) {
    let (app, cx) = open(cx, &["a", "b", "c", "d", "e", "f"], 400.);
    click(cx, 50.);
    key(cx, "end");
    let before = lefts();
    key_down(cx, "delete");
    assert_eq!(log(&app), ["show f", "close f"]);
    // As outras partem de onde estavam.
    for (now, before) in lefts().iter().zip(&before) {
        assert!((now - before).abs() < 70., "{now} {before}");
    }
    let mut last = lefts();
    for _ in 0..40 {
        frame(cx);
        let now = lefts();
        for (now, last) in now.iter().zip(&last) {
            assert!((now - last).abs() < 70., "{last} -> {now}");
        }
        last = now;
    }
    // A última encosta no fim da parte que rola.
    assert!((tab(4).1 - 358.).abs() < 1., "{:?}", tab(4));
}

fn key_down(cx: &mut VisualTestContext, key: &str) {
    cx.simulate_keystrokes(key);
    frame(cx);
}

/// A janela muda de tamanho: as abas acompanham na hora.
#[gpui::test]
fn resizing_the_window_does_not_animate(cx: &mut TestAppContext) {
    let (_, cx) = open(cx, &["a", "b", "c", "d", "e"], 1200.);
    cx.simulate_resize(size(px(800.), px(200.)));
    frame(cx);
    frame(cx);
    assert!((width(0) - 151.6).abs() < 1., "{}", width(0));
}

#[gpui::test]
fn reduced_motion_goes_straight_there(cx: &mut TestAppContext) {
    let (_, cx) = open(cx, &["a", "b", "c", "d"], 1000.);
    cx.update(|_, cx| cx.set_reduce_motion(true));
    hover(cx, at(300.));
    tap(cx, cross(1));
    assert_eq!(lefts(), [0., 200., 400.]);
}

/// A faixa sem o app em volta: para o que ela guarda sozinha.
struct Alone(Rc<dyn Fn() -> PageTabs>);

impl Render for Alone {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().size_full().child((self.0)())
    }
}

fn open_alone(
    cx: &mut TestAppContext,
    width: f32,
    build: impl Fn() -> PageTabs + 'static,
) -> &mut VisualTestContext {
    cx.update(coss_gpui::init);
    probe::enable();
    let executor = cx.executor();
    coss_gpui::clock::set_source(Some(Box::new(move || executor.now())));
    let build = Rc::new(build);
    let (_, cx) = cx.add_window_view(move |_, _| Alone(build));
    cx.simulate_resize(size(px(width), px(200.)));
    settle(cx);
    cx
}

fn plain(pages: &[&str]) -> PageTabs {
    PageTabs::new("t").tabs(
        pages
            .iter()
            .map(|page| PageTab::new(page.to_string()).label(page.to_string())),
    )
}

/// A posição da aba aberta.
fn shown() -> Option<usize> {
    (0..20).find(|ix| {
        let key = format!("t/tab-{ix}");
        probe::parts()
            .iter()
            .any(|part| part.key == key && part.value == Some(1.))
    })
}

fn middle_click(cx: &mut VisualTestContext, x: f32) {
    let down = PlatformInput::MouseDown(MouseDownEvent {
        button: MouseButton::Middle,
        position: at(x),
        click_count: 1,
        ..Default::default()
    });
    let up = PlatformInput::MouseUp(MouseUpEvent {
        button: MouseButton::Middle,
        position: at(x),
        click_count: 1,
        ..Default::default()
    });
    for event in [down, up] {
        cx.update(|window, cx| window.dispatch_event(event, cx));
    }
}

// Os defeitos da auditoria de 29/12/2026.

#[gpui::test]
fn nothing_closes_during_a_drag(cx: &mut TestAppContext) {
    let (app, cx) = open(cx, &["a", "b", "c"], 1000.);
    press(cx, 50.);
    drag_to(cx, 450.);
    middle_click(cx, 450.);
    assert!(log(&app).is_empty());
    release(cx, 450.);
    assert_eq!(log(&app), ["move 0 2"]);
}

/// O app tirou uma aba e o ponteiro soltou antes do quadro seguinte: a posição
/// entregue ainda é a da lista desenhada, e nunca passa do fim dela.
#[gpui::test]
fn a_quick_drop_counts_the_last_pointer_position(cx: &mut TestAppContext) {
    let (app, cx) = open(cx, &["a", "b", "c"], 1000.);
    press(cx, 50.);
    let none = Modifiers::default();
    cx.simulate_mouse_move(at(450.), Some(MouseButton::Left), none);
    cx.simulate_mouse_up(at(450.), MouseButton::Left, none);
    assert_eq!(log(&app), ["move 0 2"]);
    settle(cx);
    // Até sem nenhum movimento entre apertar e soltar.
    press(cx, 450.);
    cx.simulate_mouse_up(at(50.), MouseButton::Left, none);
    assert_eq!(log(&app), ["move 2 0"]);
}

#[gpui::test]
fn a_click_near_the_edge_of_a_moving_tab_does_not_close_it(cx: &mut TestAppContext) {
    let (app, cx) = open(cx, &["a", "b", "c"], 1000.);
    click(cx, 50.);
    cx.simulate_keystrokes("ctrl-shift-pagedown");
    frame(cx);
    log(&app);
    let corner = point(px(195.), px(2.));
    let none = Modifiers::default();
    cx.simulate_mouse_move(corner, None, none);
    cx.simulate_mouse_down(corner, MouseButton::Left, none);
    assert_eq!(log(&app), ["show b"]);
}

#[gpui::test]
fn a_refused_close_keeps_the_open_page(cx: &mut TestAppContext) {
    let cx = open_alone(cx, 1000., || {
        plain(&["a", "b", "c"])
            .default_value("b")
            .on_close(|_, _, _| {})
    });
    hover(cx, at(300.));
    click(cx, cross(1));
    settle(cx);
    assert_eq!(shown(), Some(1));
}

#[gpui::test]
fn the_neighbor_opens_when_the_open_page_closes(cx: &mut TestAppContext) {
    let pages = Rc::new(RefCell::new(vec!["a", "b", "c", "d"]));
    let cx = open_alone(cx, 1000., {
        let pages = pages.clone();
        move || {
            let close = pages.clone();
            plain(&pages.borrow())
                .default_value("c")
                .on_close(move |page, _, _| close.borrow_mut().retain(|p| **p != *page))
        }
    });
    hover(cx, at(500.));
    click(cx, cross(2));
    settle(cx);
    // A da direita, que tomou o lugar; sem ela, a da esquerda.
    assert_eq!(shown(), Some(2));
    click(cx, cross(2));
    settle(cx);
    assert_eq!(shown(), Some(1));
}

/// O foco foi para outro lugar, e Esc ainda desfaz.
#[gpui::test]
fn escape_cancels_wherever_the_focus_is(cx: &mut TestAppContext) {
    let (app, cx) = open(cx, &["a", "b", "c"], 1000.);
    press(cx, 50.);
    drag_to(cx, 450.);
    cx.update(|window, cx| window.blur(cx));
    cx.simulate_keystrokes("escape");
    release(cx, 450.);
    assert!(log(&app).is_empty());
}

#[gpui::test]
fn the_keys_still_work_after_the_close_button(cx: &mut TestAppContext) {
    let (app, cx) = open(cx, &["a", "b", "c"], 1000.);
    click(cx, 50.);
    click(cx, cross(0));
    settle(cx);
    assert_eq!(log(&app), ["close a"]);
    key(cx, "right");
    assert_eq!(log(&app), ["show c"]);
    // Fechar outra aba também não tira o foco de onde ele estava.
    hover(cx, at(100.));
    click(cx, cross(0));
    settle(cx);
    key(cx, "delete");
    assert_eq!(log(&app), ["close b", "close c"]);
}

/// O app perguntou, e a pessoa ainda não respondeu (ou desistiu).
#[gpui::test]
fn a_pending_close_does_not_change_the_widths(cx: &mut TestAppContext) {
    let (app, cx) = open(cx, &["a", "b", "c", "d", "e"], 800.);
    let before = lefts();
    app.borrow_mut().keeps = true;
    hover(cx, at(700.));
    click(cx, cross(4));
    settle(cx);
    assert_eq!(lefts(), before);
    assert!(part("next").is_none());
}

#[gpui::test]
fn a_tab_opened_after_a_close_divides_the_space_again(cx: &mut TestAppContext) {
    let (app, cx) = open(cx, &["a", "b", "c", "d", "e"], 800.);
    let before = width(0);
    hover(cx, at(700.));
    click(cx, cross(4));
    settle(cx);
    assert!(width(0) > before);
    app.borrow_mut().pages.push("z".into());
    settle(cx);
    assert_eq!(width(0), before);
    assert!(part("next").is_none());
    // Trocar todas de uma vez também.
    click(cx, cross(4));
    app.borrow_mut().pages = ["1", "2", "3", "4", "5"].map(String::from).to_vec();
    settle(cx);
    assert_eq!(width(0), before);
}

#[gpui::test]
fn closing_the_last_of_a_scrolled_strip_keeps_the_end_in_view(cx: &mut TestAppContext) {
    let (app, cx) = open(cx, &["a", "b", "c", "d", "e", "f"], 400.);
    cx.simulate_event(ScrollEvent {
        position: at(100.),
        delta: ScrollDelta::Pixels(point(px(-2000.), px(0.))),
        ..Default::default()
    });
    settle(cx);
    hover(cx, at(250.));
    let x = cross(5);
    click(cx, x);
    settle(cx);
    assert_eq!(log(&app), ["close f"]);
    assert_eq!(width(4), 140.);
    assert!((cross(4) - x).abs() < 1., "{} {x}", cross(4));
}

#[gpui::test]
fn a_drag_follows_the_width_of_the_window(cx: &mut TestAppContext) {
    let (app, cx) = open(cx, &["a", "b", "c", "d"], 1000.);
    press(cx, 50.);
    drag_to(cx, 300.);
    cx.simulate_resize(size(px(642.), px(200.)));
    settle(cx);
    // Uma levantada, e as outras cada uma num lugar.
    let mut others: Vec<f32> = lefts()[1..].to_vec();
    others.sort_by(f32::total_cmp);
    let width = width(1);
    for left in others {
        let slot = left / width;
        assert!((slot - slot.round()).abs() < 0.02, "{left} de {width}");
    }
    release(cx, 300.);
    assert_eq!(lefts(), [0., 150., 300., 450.]);
    assert_eq!(log(&app), ["move 0 2"]);
}

/// O app aplica a ordem nova alguns quadros depois de soltar.
#[gpui::test]
fn a_late_reorder_does_not_jump(cx: &mut TestAppContext) {
    let (app, cx) = open(cx, &["a", "b", "c"], 1000.);
    press(cx, 50.);
    drag_to(cx, 250.);
    let before = app.borrow().pages.clone();
    cx.simulate_mouse_up(at(250.), MouseButton::Left, Modifiers::default());
    let after = std::mem::replace(&mut app.borrow_mut().pages, before);
    for _ in 0..4 {
        frame(cx);
    }
    let x = tab(0).0;
    app.borrow_mut().pages = after;
    frame(cx);
    assert!((tab(1).0 - x).abs() < 60., "{x} -> {}", tab(1).0);
    settle(cx);
    assert_eq!(lefts(), [0., 200., 400.]);
}

#[gpui::test]
fn a_tab_with_a_tooltip_has_the_same_width(cx: &mut TestAppContext) {
    let cx = open_alone(cx, 1000., || {
        plain(&["b", "c"]).tab(PageTab::new("a").label("a").tooltip("A tip"))
    });
    settle(cx);
    assert_eq!([0, 1, 2].map(width), [200.; 3]);
    cx.simulate_resize(size(px(480.), px(200.)));
    settle(cx);
    assert_eq!([0, 1, 2].map(width), [160.; 3]);
}

/// Numa tela de toque não há ponteiro para sair da faixa.
#[gpui::test]
fn a_press_elsewhere_lets_the_widths_go(cx: &mut TestAppContext) {
    let (_, cx) = open(cx, &["a", "b", "c", "d", "e"], 800.);
    let before = width(0);
    hover(cx, at(200.));
    click(cx, cross(1));
    settle(cx);
    assert_eq!(width(0), before);
    let page = point(px(300.), px(150.));
    cx.simulate_mouse_down(page, MouseButton::Left, Modifiers::default());
    settle(cx);
    assert!(width(0) > before + 10.);
}

#[gpui::test]
fn repeated_values_do_not_share_a_drag(cx: &mut TestAppContext) {
    let moves = Rc::new(RefCell::new(Vec::new()));
    let cx = open_alone(cx, 1000., {
        let moves = moves.clone();
        move || {
            let moves = moves.clone();
            plain(&["a", "a", "a#1"])
                .on_reorder(move |from, to, _, _| moves.borrow_mut().push((from, to)))
        }
    });
    press(cx, 450.);
    drag_to(cx, 50.);
    release(cx, 50.);
    assert_eq!(*moves.borrow(), [(2, 0)]);
}

#[gpui::test]
fn a_minimum_over_the_maximum_wins(cx: &mut TestAppContext) {
    let cx = open_alone(cx, 600., || plain(&["a"]).min_width(300.).max_width(200.));
    settle(cx);
    assert_eq!(width(0), 300.);
    assert_eq!(f32::from(part("list").unwrap().size.width), 300.);
}

/// Sem valor nenhum, a primeira está aberta, e continua aberta ao mudar de lugar.
#[gpui::test]
fn moving_the_first_tab_does_not_change_the_open_page(cx: &mut TestAppContext) {
    let pages = Rc::new(RefCell::new(vec!["a", "b", "c"]));
    let cx = open_alone(cx, 1000., {
        let pages = pages.clone();
        move || {
            let reorder = pages.clone();
            plain(&pages.borrow())
                .on_reorder(move |from, to, _, _| array_move(&mut reorder.borrow_mut(), from, to))
        }
    });
    cx.update(|window, cx| window.focus_next(cx));
    key(cx, "ctrl-shift-pagedown");
    assert_eq!(*pages.borrow(), ["b", "a", "c"]);
    assert_eq!(shown(), Some(1));
}

/// Larguras quebradas: quem não muda de lugar não treme durante o movimento.
#[gpui::test]
fn still_tabs_stay_still(cx: &mut TestAppContext) {
    let pages = ["a", "b", "c", "d", "e", "f", "g", "h", "i", "j"];
    let (_, cx) = open(cx, &pages, 1547.);
    cx.simulate_scale_factor_change(1.);
    settle(cx);
    click(cx, 20.);
    settle(cx);
    let before = lefts();
    cx.simulate_keystrokes("ctrl-shift-pagedown");
    for _ in 0..14 {
        frame(cx);
        for (now, before) in lefts().iter().zip(&before).skip(2) {
            assert!((now - before).abs() <= 1., "{before} -> {now}");
        }
    }
}

fn quads(cx: &mut VisualTestContext) -> Vec<gpui::Quad> {
    cx.update(|window, _| window.painted_quads())
}

/// A bolinha só dá lugar ao fechar quando há um fechar.
#[gpui::test]
fn the_unsaved_mark_stays_without_a_close_button(cx: &mut TestAppContext) {
    let cx = open_alone(cx, 1000., || {
        plain(&["a"]).tab(PageTab::new("b").label("b").unsaved(true).closable(false))
    });
    let dots = |cx: &mut VisualTestContext| {
        quads(cx)
            .iter()
            .filter(|quad| quad.bounds.size.width.as_f32() == 16.)
            .filter(|quad| quad.bounds.size.height.as_f32() == 16.)
            .count()
    };
    let before = dots(cx);
    assert!(before > 0);
    hover(cx, at(300.));
    settle(cx);
    assert_eq!(dots(cx), before);
}

/// O anel de uma aba parada anda com ela.
#[gpui::test]
fn the_ring_of_a_quiet_tab_moves_with_it(cx: &mut TestAppContext) {
    let (_, cx) = open_alone_app(cx, &["a", "b", "c"]);
    click(cx, 50.);
    hover(cx, point(px(300.), px(150.)));
    key(cx, "right");
    cx.simulate_keystrokes("ctrl-shift-pagedown");
    frame(cx);
    let left = tab(2).0;
    assert!(left < 390., "{left}");
    let found = quads(cx).iter().any(|quad| {
        let b = quad.border_widths;
        [b.top, b.right, b.bottom, b.left].map(|edge| edge.as_f32()) == [4.; 4]
            && (quad.bounds.left().as_f32() / 2. - left - 4.).abs() < 1.
    });
    assert!(found, "sem anel em {left}");
}

/// Como `open`, com as setas só movendo o foco.
fn open_alone_app<'a>(
    cx: &'a mut TestAppContext,
    pages: &[&str],
) -> (Rc<RefCell<Vec<String>>>, &'a mut VisualTestContext) {
    let pages: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(
        pages.iter().map(|page| page.to_string()).collect(),
    ));
    let cx = open_alone(cx, 1000., {
        let pages = pages.clone();
        move || {
            let reorder = pages.clone();
            let names = pages.borrow();
            let names: Vec<&str> = names.iter().map(String::as_str).collect();
            plain(&names)
                .activate_on_focus(false)
                .on_reorder(move |from, to, _, _| array_move(&mut reorder.borrow_mut(), from, to))
        }
    });
    (pages, cx)
}

/// Defeito de 29/12/2026: com a faixa cheia, a seta de rolagem aparecia,
/// desligada, em cima do fechar da última aba, e o clique seguinte não fechava.
///
/// O ponteiro fica parado e cada clique fecha uma aba, em qualquer ponto da
/// faixa e com qualquer rolagem, até não haver mais nenhuma que caiba ali.
fn every_click_closes(cx: &mut TestAppContext, window: f32, pause: usize) {
    let names = ["a", "b", "c", "d", "e", "f", "g", "h", "i"];
    let mut cases = 0;
    {
        for scroll in [0., 37., 140., 230., 5000.] {
            for target in 0..names.len() {
                let (app, cx) = open(cx, &names, window);
                // Afasta o ponteiro e rola até o ponto.
                cx.simulate_event(ScrollEvent {
                    position: at(100.),
                    delta: ScrollDelta::Pixels(point(px(-scroll), px(0.))),
                    ..Default::default()
                });
                settle(cx);
                let end = f32::from(part("list").unwrap().right());
                let start = if part("previous").is_some() { 36. } else { 0. };
                let limit = if part("next").is_some() {
                    end - 36.
                } else {
                    end
                };
                let x = cross(target);
                if x - 10. < start || x + 10. > limit {
                    continue;
                }
                cases += 1;
                hover(cx, at(x));
                let what = format!("faixa {window}, rolagem {scroll}, aba {target}");
                for closed in 1..=names.len() {
                    // Enquanto a que resta alcança o ponteiro (200 px cada).
                    let left = names.len() - closed + 1;
                    if left as f32 * 200. - 28. < x {
                        break;
                    }
                    tap(cx, x);
                    for _ in 0..pause {
                        frame(cx);
                    }
                    let log = &app.borrow().log;
                    let closes = log.iter().filter(|line| line.starts_with("close")).count();
                    assert_eq!(closes, closed, "{what}, clique {closed}: {log:?}");
                }
                let opened = app
                    .borrow()
                    .pages
                    .iter()
                    .any(|page| page.starts_with("new"));
                assert!(!opened, "{what}: abriu uma aba");
            }
        }
    }
    assert!(cases >= 6, "{cases}");
}

#[gpui::test]
fn closing_in_a_row_in_a_narrow_strip(cx: &mut TestAppContext) {
    every_click_closes(cx, 400., 30);
}

#[gpui::test]
fn closing_in_a_row_in_a_wider_strip(cx: &mut TestAppContext) {
    every_click_closes(cx, 540., 30);
}

#[gpui::test]
fn closing_in_a_row_as_fast_as_possible(cx: &mut TestAppContext) {
    every_click_closes(cx, 700., 0);
}

#[gpui::test]
fn closing_in_a_row_during_the_movement(cx: &mut TestAppContext) {
    every_click_closes(cx, 700., 5);
}

#[gpui::test]
fn closing_in_a_row_in_a_wide_strip(cx: &mut TestAppContext) {
    every_click_closes(cx, 1000., 30);
}

/// Números ao acaso, os mesmos a cada vez.
struct Dice(u64);

impl Dice {
    fn roll(&mut self, sides: usize) -> usize {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        (self.0 >> 33) as usize % sides
    }
}

/// Parada, a faixa está sempre inteira: as abas em fila e do mesmo tamanho, só
/// com vazio no fim se couberem todas, e setas só onde falta alguma.
#[track_caller]
fn sound(app: &Shared, what: &str) {
    let app = app.borrow();
    let lefts = lefts();
    assert_eq!(lefts.len(), app.pages.len(), "{what}");
    if lefts.is_empty() {
        return;
    }
    assert!(shown().is_some(), "{what}: nenhuma aberta");
    let width = width(0);
    assert!((139.5..=200.5).contains(&width), "{what}: largura {width}");
    for (ix, left) in lefts.iter().enumerate() {
        let slot = lefts[0] + ix as f32 * width;
        assert!(
            (left - slot).abs() <= 1.5,
            "{what}: aba {ix} em {left}, não {slot}"
        );
    }
    let view = f32::from(part("list").unwrap().size.width);
    let end = lefts[0] + lefts.len() as f32 * width;
    assert!(lefts[0] <= 0.5, "{what}: vazio no começo, {}", lefts[0]);
    if lefts[0] < -0.5 {
        assert!(end >= view - 1.5, "{what}: vazio no fim, {end} de {view}");
    }
    assert_eq!(
        part("previous").is_some(),
        lefts[0] < -0.5,
        "{what}: seta anterior"
    );
    assert_eq!(
        part("next").is_some(),
        end > view + 1.,
        "{what}: seta seguinte"
    );
}

/// Nenhuma aba anda mais que `most` de um quadro para o outro.
#[track_caller]
fn smooth(cx: &mut VisualTestContext, app: &Shared, frames: usize, most: f32, what: &str) {
    let places =
        || -> Vec<(String, f32)> { app.borrow().pages.iter().cloned().zip(lefts()).collect() };
    let mut last = places();
    for _ in 0..frames {
        frame(cx);
        let now = places();
        for (name, left) in &now {
            let before = last.iter().find(|(other, _)| other == name);
            if let Some((_, before)) = before {
                let step = (left - before).abs();
                assert!(step <= most, "{what}: {name} de {before} para {left}");
            }
        }
        last = now;
    }
}

/// Uso ao acaso. A cada quadro, nenhuma aba salta; e, com o ponteiro fora, a
/// faixa volta ao normal.
fn wander(cx: &mut TestAppContext, seed: u64) {
    let (app, cx) = open(cx, &["a", "b", "c", "d", "e"], 700.);
    let mut dice = Dice(seed);
    let mut story: Vec<String> = Vec::new();
    let mut created = 0;
    let away = point(px(300.), px(150.));
    for _ in 0..60 {
        let count = app.borrow().pages.len();
        let before = app.borrow().pages.clone();
        let pick = if count > 0 { dice.roll(count) } else { 0 };
        let view = part("list").map_or(0., |list| f32::from(list.size.width));
        // Só no que se alcança com o mouse, fora das setas.
        let from = if part("previous").is_some() { 36. } else { 0. };
        let to = view - if part("next").is_some() { 36. } else { 0. };
        let reach = |x: f32| x - 10. >= from && x + 10. <= to;
        let mut resized = false;
        let action = match dice.roll(9) {
            0 | 1 if count > 0 && reach(cross(pick)) => {
                let x = cross(pick);
                hover(cx, at(x));
                tap(cx, x);
                format!("fecha {pick}")
            }
            2 if count > 0 && reach(tab(pick).0 + 40.) => {
                let x = tab(pick).0 + 40.;
                hover(cx, at(x));
                middle_click(cx, x);
                format!("meio {pick}")
            }
            3 if count < 9 => {
                hover(cx, at(view + 24.));
                tap(cx, view + 24.);
                // Nomes que não se repetem.
                created += 1;
                let mut app = app.borrow_mut();
                let name = format!("n{created}");
                if app.pages.len() > count {
                    *app.pages.last_mut().unwrap() = name.clone();
                    app.shown = name;
                }
                "abre".into()
            }
            4 if count > 1 && reach(tab(pick).0 + 40.) => {
                let x = tab(pick).0 + 40.;
                let to = dice.roll(view as usize) as f32;
                press(cx, x);
                cx.simulate_mouse_move(at(to), Some(MouseButton::Left), Modifiers::default());
                frame(cx);
                cx.simulate_mouse_up(at(to), MouseButton::Left, Modifiers::default());
                resized = true;
                format!("arrasta {pick} até {to}")
            }
            5 => {
                let width = 330. + dice.roll(900) as f32;
                cx.simulate_resize(size(px(width), px(200.)));
                resized = true;
                format!("janela {width}")
            }
            6 => {
                let lines = if dice.roll(2) == 0 { 2. } else { -2. };
                cx.simulate_event(ScrollEvent {
                    position: at(100.),
                    delta: ScrollDelta::Lines(point(0., lines)),
                    ..Default::default()
                });
                format!("roda {lines}")
            }
            7 if count > 1 => {
                // O próprio app fecha uma.
                let mut app = app.borrow_mut();
                let gone = app.pages.remove(pick);
                if app.shown == gone {
                    app.shown = app.pages[0].clone();
                }
                format!("app fecha {pick}")
            }
            _ => {
                let key = ["right", "left", "end", "home", "delete"][dice.roll(5)];
                cx.simulate_keystrokes(key);
                format!("tecla {key}")
            }
        };
        story.push(action);
        let what = format!("semente {seed}: {story:?}");
        // O primeiro quadro depois de mudar o tamanho ou soltar pode andar tudo.
        frame(cx);
        let frames = [0, 1, 3, 12][dice.roll(4)];
        smooth(
            cx,
            &app,
            frames,
            if resized { f32::MAX } else { 110. },
            &what,
        );
        let closed = before
            .iter()
            .filter(|page| !app.borrow().pages.contains(page))
            .count();
        assert!(closed <= 1, "{what}: fechou {closed}");
        if dice.roll(3) == 0 {
            cx.simulate_mouse_move(away, None, Modifiers::default());
            smooth(cx, &app, 64, 110., &what);
            sound(&app, &what);
        }
    }
}

#[gpui::test]
fn any_use_leaves_the_strip_sound(cx: &mut TestAppContext) {
    for seed in 1..=12 {
        wander(cx, seed);
    }
}

#[gpui::test]
fn any_other_use_leaves_the_strip_sound(cx: &mut TestAppContext) {
    for seed in 101..=112 {
        wander(cx, seed);
    }
}
