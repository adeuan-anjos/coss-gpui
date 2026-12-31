//! O Select: teclado do padrão Select-Only Combobox, o lugar da lista, o
//! gesto de apertar e arrastar, o Dialog em volta e o leitor de tela.

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::Duration;

use coss_gpui::kit::{
    AnyElement, App, Context, IntoElement, Modifiers, MouseButton, ParentElement as _, Pixels,
    Point, Render, SharedString, Styled as _, Window, div, point, px, size,
};
use coss_gpui::{Button, Dialog, DialogHandle, DialogPopup, Label, Select, SelectItem, Toolbar};
use gpui::{TestAppContext, VisualTestContext};

type Build = Rc<dyn Fn(&mut Window, &mut App) -> AnyElement>;

struct View(Build);

impl Render for View {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div().size_full().child((self.0)(window, cx))
    }
}

#[derive(Clone, Default)]
struct Log {
    values: Rc<RefCell<Vec<Vec<SharedString>>>>,
    open: Rc<Cell<bool>>,
}

impl Log {
    fn last(&self) -> String {
        let values = self.values.borrow();
        values.last().map_or(String::new(), |v| v.join(","))
    }
}

/// Ligado ao log e guardando a própria escolha.
fn logged(select: Select, log: &Log) -> Select {
    let (values, open) = (log.values.clone(), log.open.clone());
    select
        .on_values_change(move |new, _, _| values.borrow_mut().push(new.to_vec()))
        .on_open_change(move |now, _, _| open.set(now))
}

fn fruits() -> [SelectItem; 5] {
    [
        SelectItem::new("apple", "Apple"),
        SelectItem::new("banana", "Banana").disabled(true),
        SelectItem::new("blueberry", "Blueberry"),
        SelectItem::new("black", "Black Currant"),
        SelectItem::new("cherry", "Cherry"),
    ]
}

/// O gatilho em (200, 200), 200 por 32.
fn open(
    cx: &mut TestAppContext,
    build: impl Fn() -> Select + 'static,
) -> (Log, &mut VisualTestContext) {
    let log = Log::default();
    let kept = log.clone();
    let cx = window(cx, move |_, _| {
        div()
            .pt(px(200.))
            .pl(px(200.))
            .child(div().w(px(200.)).child(logged(build(), &kept)))
            .child(Button::new("after").label("After"))
            .into_any_element()
    });
    (log, cx)
}

fn window(
    cx: &mut TestAppContext,
    build: impl Fn(&mut Window, &mut App) -> AnyElement + 'static,
) -> &mut VisualTestContext {
    cx.update(coss_gpui::init);
    let executor = cx.executor();
    coss_gpui::clock::set_source(Some(Box::new(move || executor.now())));
    let (_, cx) = cx.add_window_view(move |_, _| View(Rc::new(build)));
    cx.simulate_resize(size(px(800.), px(600.)));
    cx.update(|window, _| window.activate_window());
    cx.simulate_accessibility_activation();
    settle(cx);
    cx
}

fn settle(cx: &mut VisualTestContext) {
    for _ in 0..4 {
        cx.executor().advance_clock(Duration::from_millis(16));
        cx.update(|window, cx| {
            window.refresh();
            window.draw(cx).clear(cx)
        });
        cx.run_until_parked();
    }
}

fn keys(cx: &mut VisualTestContext, keys: &str) {
    for key in keys.split(' ') {
        cx.simulate_keystrokes(key);
        settle(cx);
    }
}

fn at(x: f32, y: f32) -> Point<Pixels> {
    point(px(x), px(y))
}

const TRIGGER: (f32, f32) = (300., 216.);

fn click(cx: &mut VisualTestContext, x: f32, y: f32) {
    cx.simulate_click(at(x, y), Modifiers::default());
    settle(cx);
}

fn focus_by_tab(cx: &mut VisualTestContext) {
    cx.update(|window, cx| window.focus_next(cx));
    settle(cx);
}

fn tree(cx: &mut VisualTestContext) -> String {
    settle(cx);
    cx.update(|window, _| window.debug_a11y_tree_json())
        .expect("sem árvore")
}

#[gpui::test]
fn the_keys_open_move_and_choose(cx: &mut TestAppContext) {
    let (log, cx) = open(cx, || Select::new("s").items(fruits()));
    focus_by_tab(cx);
    for key in ["enter", "space", "down", "up", "alt-down"] {
        keys(cx, key);
        assert!(log.open.get(), "{key} abre");
        keys(cx, "escape");
        assert!(!log.open.get());
    }
    assert!(log.values.borrow().is_empty(), "o Esc não escolhe");
    // A desabilitada é pulada; as pontas não dão a volta.
    keys(cx, "down down enter");
    assert_eq!(log.last(), "blueberry");
    keys(cx, "enter end down enter");
    assert_eq!(log.last(), "cherry");
    keys(cx, "enter home up space");
    assert_eq!(log.last(), "apple");
    keys(cx, "enter pagedown alt-up");
    assert_eq!(log.last(), "cherry");
    assert!(!log.open.get());
}

#[gpui::test]
fn letters_find_an_option(cx: &mut TestAppContext) {
    let (log, cx) = open(cx, || Select::new("s").items(fruits()));
    focus_by_tab(cx);
    keys(cx, "enter c enter");
    assert_eq!(log.last(), "cherry");
    cx.executor().advance_clock(Duration::from_secs(1));
    // Aberto, com o espaço no meio do nome.
    keys(cx, "enter b l a c k space c");
    assert!(log.open.get(), "o espaço faz parte do nome");
    keys(cx, "enter");
    assert_eq!(log.last(), "black");
    cx.executor().advance_clock(Duration::from_secs(1));
    // Fechado, já escolhe.
    keys(cx, "a");
    assert_eq!(log.last(), "apple");
    assert!(!log.open.get());
}

#[gpui::test]
fn tab_closes_and_goes_on(cx: &mut TestAppContext) {
    let (log, cx) = open(cx, || Select::new("s").items(fruits()));
    focus_by_tab(cx);
    keys(cx, "enter down tab");
    assert!(!log.open.get());
    assert!(log.values.borrow().is_empty());
    keys(cx, "down");
    assert!(!log.open.get(), "o foco saiu do gatilho");
}

#[gpui::test]
fn a_click_opens_over_the_trigger_and_the_same_click_does_not_choose(cx: &mut TestAppContext) {
    let (log, cx) = open(cx, || {
        Select::new("s").default_value("blueberry").items(fruits())
    });
    click(cx, TRIGGER.0, TRIGGER.1);
    assert!(log.open.get());
    assert!(log.values.borrow().is_empty());
    // A escolhida está sobre o gatilho; a de baixo, 28 px depois.
    click(cx, TRIGGER.0, TRIGGER.1 + 28.);
    assert_eq!(log.last(), "black");
    assert!(!log.open.get());
    // Fora, fecha sem escolher.
    click(cx, TRIGGER.0, TRIGGER.1);
    click(cx, 700., 500.);
    assert!(!log.open.get());
    assert_eq!(log.values.borrow().len(), 1);
    // O foco ficou no gatilho.
    keys(cx, "enter");
    assert!(log.open.get());
}

#[gpui::test]
fn press_drag_and_release_chooses(cx: &mut TestAppContext) {
    let (log, cx) = open(cx, || Select::new("s").items(fruits()));
    let none = Modifiers::default();
    cx.simulate_mouse_down(at(TRIGGER.0, TRIGGER.1), MouseButton::Left, none);
    settle(cx);
    cx.executor().advance_clock(Duration::from_millis(400));
    let to = at(TRIGGER.0, TRIGGER.1 + 4. * 28.);
    cx.simulate_mouse_move(to, Some(MouseButton::Left), none);
    settle(cx);
    cx.simulate_mouse_up(to, MouseButton::Left, none);
    settle(cx);
    assert_eq!(log.last(), "cherry");
}

#[gpui::test]
fn below_the_trigger_when_asked(cx: &mut TestAppContext) {
    let (log, cx) = open(cx, || {
        Select::new("s")
            .align_item_with_trigger(false)
            .default_value("cherry")
            .items(fruits())
    });
    click(cx, TRIGGER.0, TRIGGER.1);
    // 232 + 4 + borda + p-1: a primeira linha começa em 241.
    click(cx, TRIGGER.0, 255.);
    assert_eq!(log.last(), "apple");
    // O gatilho aberto só fecha.
    click(cx, TRIGGER.0, TRIGGER.1);
    click(cx, TRIGGER.0, TRIGGER.1);
    assert!(!log.open.get());
}

#[gpui::test]
fn below_and_without_a_choice_the_pointer_highlights_nothing(cx: &mut TestAppContext) {
    let (log, cx) = open(cx, || {
        Select::new("s")
            .align_item_with_trigger(false)
            .items(fruits())
    });
    click(cx, TRIGGER.0, TRIGGER.1);
    keys(cx, "enter");
    assert!(log.values.borrow().is_empty(), "não havia o que escolher");
    keys(cx, "enter enter");
    assert_eq!(log.last(), "apple", "pelo teclado, começa na primeira");
}

#[gpui::test]
fn many_choices_keep_the_list_open(cx: &mut TestAppContext) {
    let (log, cx) = open(cx, || Select::new("s").multiple(true).items(fruits()));
    focus_by_tab(cx);
    keys(cx, "enter enter down enter");
    assert_eq!(log.last(), "apple,blueberry");
    assert!(log.open.get());
    keys(cx, "enter");
    assert_eq!(log.last(), "apple", "de novo, desmarca");
}

#[gpui::test]
fn the_app_may_refuse_a_choice(cx: &mut TestAppContext) {
    let (log, cx) = open(cx, || {
        Select::new("s")
            .value(Some("apple"))
            .accessibility_label("Fruit")
            .items(fruits())
    });
    focus_by_tab(cx);
    keys(cx, "enter down enter");
    assert_eq!(log.last(), "blueberry");
    let tree = tree(cx);
    assert!(
        tree.contains("Apple") && !tree.contains("Blueberry"),
        "{tree}"
    );
}

#[gpui::test]
fn a_long_list_shows_the_highlight(cx: &mut TestAppContext) {
    let (log, cx) = open(cx, || {
        Select::new("s").items((0..60).map(|n| SelectItem::new(format!("{n}"), format!("n{n}"))))
    });
    focus_by_tab(cx);
    keys(cx, "enter end enter");
    assert_eq!(log.last(), "59");
    // Reaberta, a última está sobre o gatilho, e a de cima logo acima.
    keys(cx, "enter");
    click(cx, TRIGGER.0, TRIGGER.1 - 28.);
    assert_eq!(log.last(), "58");
}

#[gpui::test]
fn escape_closes_the_list_and_not_the_dialog(cx: &mut TestAppContext) {
    let log = Log::default();
    let slot: Rc<RefCell<Option<DialogHandle>>> = Rc::default();
    let cx = window(cx, {
        let (log, slot) = (log.clone(), slot.clone());
        move |window, cx| {
            let dialog = DialogHandle::new("dialog", window, cx);
            *slot.borrow_mut() = Some(dialog.clone());
            let log = log.clone();
            Dialog::new(&dialog)
                .popup(move |_, _, _| {
                    DialogPopup::new()
                        .show_close_button(false)
                        .child(logged(Select::new("s").items(fruits()), &log))
                })
                .into_any_element()
        }
    });
    let dialog = slot.borrow().clone().unwrap();
    cx.update(|window, cx| dialog.open(window, cx));
    for _ in 0..8 {
        settle(cx);
    }
    keys(cx, "enter");
    assert!(log.open.get());
    keys(cx, "escape");
    assert!(!log.open.get());
    assert!(cx.update(|_, cx| dialog.is_open(cx)), "o Dialog fica");
    keys(cx, "escape");
    assert!(!cx.update(|_, cx| dialog.is_open(cx)));
}

#[gpui::test]
fn a_disabled_select_does_nothing(cx: &mut TestAppContext) {
    let (log, cx) = open(cx, || Select::new("s").disabled(true).items(fruits()));
    click(cx, TRIGGER.0, TRIGGER.1);
    focus_by_tab(cx);
    keys(cx, "down");
    assert!(!log.open.get());
}

#[gpui::test]
fn a_screen_reader_hears_the_field_and_the_highlight(cx: &mut TestAppContext) {
    let (_, cx) = open(cx, || {
        Select::new("s")
            .default_value("apple")
            .accessibility_label("Fruit")
            .items(fruits())
    });
    focus_by_tab(cx);
    let closed = tree(cx).to_lowercase();
    for part in ["combobox", "fruit", "apple"] {
        assert!(closed.contains(part), "falta {part:?} em {closed}");
    }
    assert!(!closed.contains("listbox"));
    keys(cx, "enter down");
    let opened = tree(cx).to_lowercase();
    for part in ["listbox", "listboxoption", "blueberry", "cherry"] {
        assert!(opened.contains(part), "falta {part:?} em {opened}");
    }
}

/// Um Select sozinho num Dialog, com um botão atrás; devolve o Dialog aberto.
fn in_dialog(cx: &mut TestAppContext) -> (Log, DialogHandle, &mut VisualTestContext) {
    let log = Log::default();
    let slot: Rc<RefCell<Option<DialogHandle>>> = Rc::default();
    let cx = window(cx, {
        let (log, slot) = (log.clone(), slot.clone());
        move |window, cx| {
            let dialog = DialogHandle::new("dialog", window, cx);
            *slot.borrow_mut() = Some(dialog.clone());
            let log = log.clone();
            div()
                .child(Button::new("behind").label("Behind"))
                .child(Dialog::new(&dialog).popup(move |_, _, _| {
                    DialogPopup::new()
                        .show_close_button(false)
                        .child(logged(Select::new("s").items(fruits()), &log))
                }))
                .into_any_element()
        }
    });
    let dialog = slot.borrow().clone().unwrap();
    cx.update(|window, cx| dialog.open(window, cx));
    for _ in 0..8 {
        settle(cx);
    }
    (log, dialog, cx)
}

#[gpui::test]
fn tab_stays_in_the_dialog(cx: &mut TestAppContext) {
    let (log, dialog, cx) = in_dialog(cx);
    for tab in ["tab", "shift-tab", "enter tab", "enter shift-tab"] {
        keys(cx, tab);
        keys(cx, "enter");
        assert!(log.open.get(), "depois de {tab}, o foco segue no Select");
        keys(cx, "escape");
    }
    keys(cx, "tab escape");
    assert!(!cx.update(|_, cx| dialog.is_open(cx)), "o Esc fecha");
}

#[gpui::test]
fn an_empty_list_rests(cx: &mut TestAppContext) {
    let (log, renders) = (Log::default(), Rc::new(Cell::new(0)));
    let cx = window(cx, {
        let (log, renders) = (log.clone(), renders.clone());
        move |_, _| {
            renders.set(renders.get() + 1);
            logged(Select::new("s"), &log).into_any_element()
        }
    });
    focus_by_tab(cx);
    keys(cx, "enter");
    assert!(log.open.get());
    let mut half_second = || {
        let before = renders.get();
        for _ in 0..30 {
            cx.executor().advance_clock(Duration::from_millis(16));
            cx.update(|window, cx| {
                window.simulate_next_frame(cx);
            });
            cx.run_until_parked();
        }
        renders.get() - before
    };
    // A sombra do gatilho ainda termina de sumir.
    half_second();
    assert_eq!(half_second(), 0, "parada, não se redesenha");
    keys(cx, "escape");
    assert!(!log.open.get());
}

/// Aperta o gatilho, arrasta até `to` e solta logo, em passos.
fn quick_drag(cx: &mut VisualTestContext, to: Point<Pixels>) {
    let none = Modifiers::default();
    cx.simulate_mouse_down(at(TRIGGER.0, TRIGGER.1), MouseButton::Left, none);
    settle(cx);
    cx.simulate_mouse_move(to, Some(MouseButton::Left), none);
    settle(cx);
    cx.simulate_mouse_up(to, MouseButton::Left, none);
    settle(cx);
}

#[gpui::test]
fn a_quick_drag_chooses_too(cx: &mut TestAppContext) {
    let (log, cx) = open(cx, || Select::new("s").items(fruits()));
    quick_drag(cx, at(TRIGGER.0, TRIGGER.1 + 4. * 28.));
    assert_eq!(log.last(), "cherry");
    assert!(!log.open.get());
}

#[gpui::test]
fn a_shaky_click_only_opens(cx: &mut TestAppContext) {
    let (log, cx) = open(cx, || Select::new("s").items(fruits()));
    quick_drag(cx, at(TRIGGER.0 + 2., TRIGGER.1 + 5.));
    assert!(log.open.get());
    assert!(log.values.borrow().is_empty());
}

#[gpui::test]
fn releasing_outside_closes_the_list(cx: &mut TestAppContext) {
    let (log, cx) = open(cx, || Select::new("s").items(fruits()));
    quick_drag(cx, at(700., 550.));
    assert!(!log.open.get());
    assert!(log.values.borrow().is_empty());
    // Um clique inteiro a deixa aberta.
    click(cx, TRIGGER.0, TRIGGER.1);
    assert!(log.open.get());
}

#[gpui::test]
fn the_side_arrows_stay_in_an_open_list(cx: &mut TestAppContext) {
    let log = Log::default();
    let cx = window(cx, {
        let log = log.clone();
        move |_, _| {
            Toolbar::new("bar")
                .child(logged(Select::new("s").items(fruits()), &log))
                .child(Button::new("save").label("Save"))
                .into_any_element()
        }
    });
    focus_by_tab(cx);
    keys(cx, "enter right left down enter");
    assert_eq!(log.last(), "blueberry");
    // Fechado, a seta anda pela barra.
    keys(cx, "right enter");
    assert!(!log.open.get());
}

#[gpui::test]
fn losing_the_focus_closes_the_list(cx: &mut TestAppContext) {
    let (log, cx) = open(cx, || Select::new("s").items(fruits()));
    focus_by_tab(cx);
    keys(cx, "enter");
    assert!(log.open.get());
    cx.update(|window, cx| window.blur(cx));
    settle(cx);
    assert!(!log.open.get());
}

#[gpui::test]
fn end_opens_a_long_list_at_its_end(cx: &mut TestAppContext) {
    let (log, cx) = open(cx, || {
        Select::new("s")
            .items((0..60).map(|n| SelectItem::new(format!("{n}"), format!("Item {n}"))))
    });
    focus_by_tab(cx);
    keys(cx, "end");
    click(cx, TRIGGER.0, TRIGGER.1 + 28.);
    let clicked: usize = log.last().parse().unwrap();
    assert!(clicked > 30, "sob o ponteiro, a opção {clicked}");
}

#[gpui::test]
fn the_text_follows_the_order_of_the_choices(cx: &mut TestAppContext) {
    let seen: Rc<RefCell<String>> = Rc::default();
    let kept = seen.clone();
    let (log, cx) = open(cx, move || {
        let kept = kept.clone();
        Select::new("s")
            .multiple(true)
            .default_values(["blueberry", "cherry"])
            .align_item_with_trigger(false)
            .value_text(move |items| {
                let labels: Vec<_> = items.iter().map(|item| item.label().as_ref()).collect();
                *kept.borrow_mut() = labels.join(", ");
                "ok".into()
            })
            .items(fruits())
    });
    focus_by_tab(cx);
    keys(cx, "enter home enter");
    assert_eq!(log.last(), "blueberry,cherry,apple");
    assert_eq!(*seen.borrow(), "Blueberry, Cherry, Apple");
}

#[gpui::test]
fn a_repeated_value_is_chosen_once(cx: &mut TestAppContext) {
    let (_, cx) = open(cx, || {
        Select::new("s").default_value("x").items([
            SelectItem::new("x", "First"),
            SelectItem::new("x", "Second"),
        ])
    });
    assert!(tree(cx).contains("\"value\": \"First\""));
    focus_by_tab(cx);
    // Aberta com o leitor de tela: dois nós iguais derrubariam o app.
    keys(cx, "enter");
    let selected = tree(cx).matches("\"selected\": true").count();
    assert_eq!(selected, 2, "a primeira, na lista e no descendente ativo");
}

#[gpui::test]
fn the_label_of_a_disabled_select_does_not_focus_it(cx: &mut TestAppContext) {
    let (_, cx) = open(cx, || {
        Select::new("s")
            .disabled(true)
            .label(Label::new("Fruit"))
            .items(fruits())
    });
    click(cx, 215., 208.);
    assert!(cx.update(|window, cx| window.focused(cx).is_none()));
}
