//! De quem é a tecla: a área que rola em volta de uma barra de botões, o menu
//! que nasce aberto e o menu de contexto pelo teclado.

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::Duration;

use coss_gpui::kit::{
    AnyElement, App, Context, FocusHandle, InteractiveElement as _, IntoElement, Modifiers,
    MouseButton, ParentElement as _, Render, ScrollHandle, Styled as _, Window, div, point, px,
    size,
};
use coss_gpui::{Button, ContextMenu, Menu, MenuItem, ScrollArea, Toolbar, ToolbarGroup};
use gpui::{TestAppContext, VisualTestContext};

type Build = Rc<dyn Fn(&mut Window, &mut App) -> AnyElement>;
type Log = Rc<RefCell<Vec<&'static str>>>;

struct View(Build);

impl Render for View {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div().size_full().child((self.0)(window, cx))
    }
}

fn open(
    cx: &mut TestAppContext,
    build: impl Fn(&mut Window, &mut App) -> AnyElement + 'static,
) -> &mut VisualTestContext {
    cx.update(coss_gpui::init);
    let executor = cx.executor();
    coss_gpui::clock::set_source(Some(Box::new(move || executor.now())));
    let (_, cx) = cx.add_window_view(move |_, _| View(Rc::new(build)));
    cx.simulate_resize(size(px(600.), px(400.)));
    settle(cx);
    cx
}

fn settle(cx: &mut VisualTestContext) {
    for _ in 0..20 {
        cx.executor().advance_clock(Duration::from_millis(16));
        cx.update(|window, cx| {
            window.refresh();
            window.draw(cx).clear(cx)
        });
        cx.run_until_parked();
    }
}

fn press(cx: &mut VisualTestContext, keys: &str) {
    cx.simulate_keystrokes(keys);
    settle(cx);
}

fn handles<const N: usize>(cx: &mut TestAppContext) -> [FocusHandle; N] {
    cx.update(|cx| std::array::from_fn(|_| cx.focus_handle()))
}

fn focused(cx: &mut VisualTestContext, handle: &FocusHandle) -> bool {
    cx.update(|window, _| handle.is_focused(window))
}

fn focus(cx: &mut VisualTestContext, handle: &FocusHandle) {
    cx.update(|window, cx| handle.focus(window, cx));
    settle(cx);
}

/// Uma caixa que recebe o foco, sem tecla própria.
fn target(handle: &FocusHandle) -> gpui::Div {
    div()
        .size(px(40.))
        .track_focus(&handle.clone().tab_stop(true))
}

/// Conteúdo de 900 por 900 numa área de 300 por 200.
fn area(handle: &ScrollHandle, child: impl IntoElement) -> ScrollArea {
    ScrollArea::new("area")
        .track_scroll(handle)
        .w(px(300.))
        .h(px(200.))
        .child(div().size(px(900.)).flex_none().child(child))
}

fn offset(handle: &ScrollHandle) -> (f32, f32) {
    let at = handle.offset();
    (-f32::from(at.x), -f32::from(at.y))
}

// ------------------------------------------------------------- ScrollArea

#[gpui::test]
fn a_toolbar_keeps_its_arrows_inside_a_scroll_area(cx: &mut TestAppContext) {
    for vertical in [false, true] {
        let scroll = ScrollHandle::new();
        let items: [FocusHandle; 3] = handles(cx);
        let cx = open(cx, {
            let (scroll, items) = (scroll.clone(), items.clone());
            move |_, _| {
                let bar = Toolbar::new("bar");
                let bar = if vertical { bar.vertical() } else { bar };
                let bar = bar.child(ToolbarGroup::new("group").children(items.iter().map(target)));
                area(&scroll, bar).into_any_element()
            }
        });
        focus(cx, &items[0]);
        let (forward, back) = if vertical {
            ("down", "up")
        } else {
            ("right", "left")
        };
        for (key, item) in [
            (forward, 1),
            (forward, 2),
            (back, 1),
            ("end", 2),
            ("home", 0),
        ] {
            press(cx, key);
            assert!(focused(cx, &items[item]), "{key} não foi ao botão {item}");
            assert_eq!(offset(&scroll), (0., 0.), "{key} rolou a área");
        }
        // As que a barra não usa rolam, como no navegador.
        press(cx, if vertical { "right" } else { "down" });
        let expected = if vertical { (40., 0.) } else { (0., 40.) };
        assert_eq!(offset(&scroll), expected);
        assert!(focused(cx, &items[0]));
    }
}

#[gpui::test]
fn the_keys_a_child_leaves_scroll_the_area(cx: &mut TestAppContext) {
    let scroll = ScrollHandle::new();
    let [child] = handles(cx);
    let cx = open(cx, {
        let (scroll, child) = (scroll.clone(), child.clone());
        move |_, _| area(&scroll, target(&child)).into_any_element()
    });
    focus(cx, &child);
    for (key, expected) in [
        ("down", (0., 40.)),
        ("up", (0., 0.)),
        ("right", (40., 0.)),
        ("left", (0., 0.)),
        ("end", (0., 700.)),
        ("home", (0., 0.)),
        ("pagedown", (0., 175.)),
        ("pageup", (0., 0.)),
        // Num botão, o Espaço é dele; com modificador, a tecla é de um atalho.
        ("space", (0., 0.)),
        ("ctrl-end", (0., 0.)),
    ] {
        press(cx, key);
        assert_eq!(offset(&scroll), expected, "{key}");
    }
}

#[gpui::test]
fn the_area_itself_still_scrolls_by_every_key(cx: &mut TestAppContext) {
    let scroll = ScrollHandle::new();
    let cx = open(cx, {
        let scroll = scroll.clone();
        move |_, _| area(&scroll, div()).into_any_element()
    });
    cx.update(|window, cx| window.focus_next(cx));
    settle(cx);
    for (key, expected) in [
        ("down", (0., 40.)),
        ("right", (40., 40.)),
        ("left", (0., 40.)),
        ("space", (0., 215.)),
        ("shift-space", (0., 40.)),
        ("end", (0., 700.)),
        ("home", (0., 0.)),
    ] {
        press(cx, key);
        assert_eq!(offset(&scroll), expected, "{key}");
    }
}

/// Uma área dentro da outra: a de dentro rola uma vez por tecla; na borda dela,
/// a de fora continua.
#[gpui::test]
fn an_inner_area_at_its_edge_hands_the_key_to_the_outer_one(cx: &mut TestAppContext) {
    let (outer, inner) = (ScrollHandle::new(), ScrollHandle::new());
    let [child] = handles(cx);
    let cx = open(cx, {
        let (outer, inner, child) = (outer.clone(), inner.clone(), child.clone());
        move |_, _| {
            let inside = ScrollArea::new("inner")
                .vertical(true)
                .track_scroll(&inner)
                .w(px(200.))
                .h(px(100.))
                .child(div().h(px(130.)).flex_none().child(target(&child)));
            area(&outer, inside).into_any_element()
        }
    });
    let viewport = cx.update(|window, cx| {
        child.focus(window, cx);
        window.focus_prev(cx);
        window.focused(cx).unwrap()
    });
    for from in [child, viewport] {
        inner.set_offset(point(px(0.), px(0.)));
        outer.set_offset(point(px(0.), px(0.)));
        focus(cx, &from);
        press(cx, "down");
        assert_eq!((offset(&inner).1, offset(&outer).1), (30., 0.));
        press(cx, "down");
        assert_eq!((offset(&inner).1, offset(&outer).1), (30., 40.));
    }
}

// ------------------------------------------------------------------- Menu

fn log_item(name: &'static str, log: &Log) -> MenuItem {
    let log = log.clone();
    MenuItem::new(name).on_click(move |_, _| log.borrow_mut().push(name))
}

#[gpui::test]
fn a_menu_born_open_takes_the_keyboard_and_gives_it_back(cx: &mut TestAppContext) {
    let log = Log::default();
    let [before] = handles(cx);
    let shown = Rc::new(Cell::new(false));
    let changes = Rc::new(RefCell::new(Vec::new()));
    let cx = open(cx, {
        let (log, before, shown) = (log.clone(), before.clone(), shown.clone());
        let changes = changes.clone();
        move |_, _| {
            let changes = changes.clone();
            let menu = shown.get().then(|| {
                Menu::new("menu", Button::new("trigger").label("Open"))
                    .default_open(true)
                    .on_open_change(move |open, _, _| changes.borrow_mut().push(open))
                    .item(log_item("one", &log))
                    .item(log_item("two", &log))
            });
            div()
                .child(target(&before))
                .children(menu)
                .into_any_element()
        }
    });
    focus(cx, &before);
    shown.set(true);
    settle(cx);
    assert!(!focused(cx, &before), "o menu não recebeu o foco");
    press(cx, "down");
    press(cx, "down");
    press(cx, "enter");
    assert_eq!(*log.borrow(), ["two"]);
    assert!(focused(cx, &before), "o foco não voltou");
    // Nascer aberto não é uma mudança.
    assert_eq!(*changes.borrow(), [false]);
    press(cx, "down");
    assert_eq!(*log.borrow(), ["two"]);
}

#[gpui::test]
fn escape_closes_a_menu_born_open(cx: &mut TestAppContext) {
    let changes = Rc::new(RefCell::new(Vec::new()));
    let cx = open(cx, {
        let changes = changes.clone();
        move |_, _| {
            let changes = changes.clone();
            Menu::new("menu", Button::new("trigger").label("Open"))
                .default_open(true)
                .on_open_change(move |open, _, _| changes.borrow_mut().push(open))
                .item(MenuItem::new("one"))
                .into_any_element()
        }
    });
    press(cx, "escape");
    assert_eq!(*changes.borrow(), [false]);
}

// ------------------------------------------------------------ ContextMenu

fn logged(id: &'static str, inside: impl IntoElement, log: &Log, open: &Log) -> ContextMenu {
    let open = open.clone();
    ContextMenu::new(id, inside)
        .on_open_change(move |now, _, _| {
            if now {
                open.borrow_mut().push(id);
            }
        })
        .item(log_item("first", log))
        .item(log_item("last", log))
}

#[gpui::test]
fn the_menu_key_and_shift_f10_open_the_context_menu(cx: &mut TestAppContext) {
    let (log, opened) = (Log::default(), Log::default());
    let [outside, a, b] = handles(cx);
    let cx = open(cx, {
        let (log, opened) = (log.clone(), opened.clone());
        let (outside, a, b) = (outside.clone(), a.clone(), b.clone());
        move |_, _| {
            let inner = logged("inner", target(&b), &log, &opened);
            div()
                .child(target(&outside))
                .child(logged(
                    "outer",
                    div().child(target(&a)).child(inner),
                    &log,
                    &opened,
                ))
                .into_any_element()
        }
    });
    for key in ["menu", "shift-f10"] {
        // Sem o foco dentro de um gatilho, nada.
        focus(cx, &outside);
        press(cx, key);
        assert_eq!(*opened.borrow(), [""; 0], "{key}");
        // O gatilho mais perto do foco, com o primeiro item destacado.
        for (from, id) in [(&a, "outer"), (&b, "inner")] {
            focus(cx, from);
            press(cx, key);
            assert_eq!(opened.take(), [id], "{key}");
            // De novo, com o menu aberto: ele fica.
            press(cx, key);
            assert_eq!(*opened.borrow(), [""; 0], "{key}");
            press(cx, "enter");
            assert_eq!(log.take(), ["first"], "{key}");
            assert!(focused(cx, from), "o foco não voltou");
            press(cx, key);
            opened.take();
            press(cx, "down enter");
            assert_eq!(log.take(), ["last"], "{key}");
        }
    }
}

/// Pelo teclado, o menu abre na parte do gatilho que está à vista, e não onde
/// foi o último clique direito.
#[gpui::test]
fn the_keyboard_opens_it_over_the_visible_part_of_the_trigger(cx: &mut TestAppContext) {
    let (log, opened) = (Log::default(), Log::default());
    let scroll = ScrollHandle::new();
    let [child] = handles(cx);
    let cx = open(cx, {
        let (log, opened) = (log.clone(), opened.clone());
        let (scroll, child) = (scroll.clone(), child.clone());
        move |_, _| {
            let trigger = div().size(px(900.)).child(target(&child));
            area(&scroll, logged("menu", trigger, &log, &opened)).into_any_element()
        }
    });
    let right = |cx: &mut VisualTestContext, x: f32, y: f32| {
        cx.simulate_mouse_down(
            point(px(x), px(y)),
            MouseButton::Right,
            Modifiers::default(),
        );
        cx.simulate_mouse_up(
            point(px(x), px(y)),
            MouseButton::Right,
            Modifiers::default(),
        );
        settle(cx);
    };
    right(cx, 20., 20.);
    press(cx, "escape");
    focus(cx, &child);
    press(cx, "menu");
    assert_eq!(opened.borrow().len(), 2);
    // A área à vista tem 300 por 200: o primeiro item fica logo abaixo do meio.
    let at = point(px(150.), px(100. + 4. + 20.));
    cx.simulate_mouse_move(at, None, Modifiers::default());
    settle(cx);
    cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::default());
    cx.simulate_mouse_up(at, MouseButton::Left, Modifiers::default());
    settle(cx);
    assert_eq!(*log.borrow(), ["first"]);
}
