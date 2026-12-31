//! A árvore com colunas: teclado do padrão Treegrid, a caixa de três estados,
//! a escolha com Shift, o menu da linha e o leitor de tela.

use std::cell::{Cell, RefCell};
use std::collections::BTreeSet;
use std::rc::Rc;
use std::time::Duration;

use coss_gpui::kit::{
    Context, IntoElement, Modifiers, MouseButton, ParentElement as _, Pixels, Point, Render,
    SharedString, Styled as _, Window, div, point, px, size,
};
use coss_gpui::{MenuItem, TreeColumn, TreeGrid, TreeRow};
use gpui::{TestAppContext, VisualTestContext};

type Build = fn(TreeGrid) -> TreeGrid;

#[derive(Clone, Default)]
struct Log {
    selected: Rc<RefCell<String>>,
    expanded: Rc<RefCell<String>>,
    opened: Rc<RefCell<String>>,
    ran: Rc<RefCell<String>>,
    /// Quantas vezes a escolha mudou.
    changes: Rc<Cell<usize>>,
}

struct View {
    log: Log,
    build: Build,
}

fn joined(keys: &BTreeSet<SharedString>) -> String {
    let keys: Vec<&str> = keys.iter().map(|key| key.as_ref()).collect();
    keys.join(" ")
}

/// a: a1 a2 a3 · b: b1 b2 · c: vazio
fn tree(log: &Log) -> TreeGrid {
    let ran = log.ran.clone();
    let leaf = |key: &'static str| TreeRow::new(key, key).cell("10").cell("1 MB");
    TreeGrid::new("tree")
        .accessibility_label("Storage")
        .column(TreeColumn::new("Name"))
        .column(TreeColumn::new("Games").width(80.).text_right())
        .column(TreeColumn::new("Size").width(80.).text_right())
        .row(
            TreeRow::new("a", "Disk A")
                .badge("Default")
                .menu(move || {
                    let ran = ran.clone();
                    vec![
                        MenuItem::new("Make default")
                            .on_click(move |_, _| *ran.borrow_mut() = "a".into()),
                    ]
                })
                .children(["a1", "a2", "a3"].map(leaf)),
        )
        .row(TreeRow::new("b", "Disk B").children(["b1", "b2"].map(leaf)))
        .row(TreeRow::new("c", "Disk C").branch())
}

impl Render for View {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let log = &self.log;
        let (selected, changes) = (log.selected.clone(), log.changes.clone());
        let (expanded, opened) = (log.expanded.clone(), log.opened.clone());
        let grid = tree(log)
            .on_select(move |keys, _, _| {
                changes.set(changes.get() + 1);
                *selected.borrow_mut() = joined(keys);
            })
            .on_expand(move |keys, _, _| *expanded.borrow_mut() = joined(keys))
            .on_open(move |key, _, _| *opened.borrow_mut() = key.to_string());
        div()
            .size_full()
            .child(div().w(px(600.)).h(px(400.)).child((self.build)(grid)))
    }
}

fn open(cx: &mut TestAppContext, build: Build) -> (Log, &mut VisualTestContext) {
    cx.update(coss_gpui::init);
    let executor = cx.executor();
    coss_gpui::clock::set_source(Some(Box::new(move || executor.now())));
    let log = Log::default();
    let kept = log.clone();
    let (_, cx) = cx.add_window_view(move |_, _| View { log: kept, build });
    cx.simulate_resize(size(px(700.), px(500.)));
    cx.simulate_accessibility_activation();
    frame(cx);
    (log, cx)
}

fn frame(cx: &mut VisualTestContext) {
    for _ in 0..3 {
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
        frame(cx);
    }
}

/// Os dois controles do cabeçalho vêm antes.
fn focus(cx: &mut VisualTestContext) {
    for _ in 0..3 {
        cx.update(|window, cx| window.focus_next(cx));
        frame(cx);
    }
}

fn json(cx: &mut VisualTestContext) -> String {
    frame(cx);
    cx.update(|window, _| window.debug_a11y_tree_json())
        .expect("sem árvore")
}

/// O centro da linha `ix`: cabeçalho de 40, respiro de 8, linhas de 32 + 4.
fn row(x: f32, ix: usize) -> Point<Pixels> {
    point(px(x), px(40. + 8. + ix as f32 * 36. + 16.))
}

fn click(cx: &mut VisualTestContext, at: Point<Pixels>, modifiers: Modifiers) {
    cx.simulate_click(at, modifiers);
    frame(cx);
}

/// O meio da seta, da caixa e do nome no primeiro nível: 14 + 8 + 14.
const ARROW: f32 = 36.;
const CHECK: f32 = 64.;
const NAME: f32 = 160.;

#[gpui::test]
fn the_arrows_open_close_and_walk_the_tree(cx: &mut TestAppContext) {
    let (log, cx) = open(cx, |grid| grid);
    focus(cx);
    keys(cx, "right");
    assert_eq!(*log.expanded.borrow(), "a", "→ abre o ramo");
    keys(cx, "right space");
    assert_eq!(*log.selected.borrow(), "a1", "→ de novo desce ao filho");
    keys(cx, "right down space");
    assert_eq!(*log.selected.borrow(), "a1 a2", "→ numa folha não faz nada");
    keys(cx, "left left");
    assert_eq!(*log.expanded.borrow(), "", "← sobe ao pai, e depois fecha");
    // Fechado, o seguinte é o disco B; as pontas não dão a volta.
    keys(cx, "down space");
    assert_eq!(
        *log.selected.borrow(),
        "a1 a2 b1 b2",
        "um ramo vale por tudo nele"
    );
    keys(cx, "end down right down");
    assert_eq!(*log.expanded.borrow(), "c");
    keys(cx, "space");
    assert_eq!(log.changes.get(), 3, "um ramo vazio não tem o que marcar");
    keys(cx, "home space");
    assert_eq!(
        *log.selected.borrow(),
        "a1 a2 a3 b1 b2",
        "parte marcada: marca o resto"
    );
    keys(cx, "space");
    assert_eq!(*log.selected.borrow(), "b1 b2");
}

#[gpui::test]
fn shift_extends_and_shrinks_the_selection(cx: &mut TestAppContext) {
    let (log, cx) = open(cx, |grid| grid.default_expanded(["a", "b"]));
    focus(cx);
    keys(cx, "down shift-down");
    assert_eq!(*log.selected.borrow(), "a1 a2");
    keys(cx, "shift-down shift-down shift-down");
    assert_eq!(*log.selected.borrow(), "a1 a2 a3 b1");
    keys(cx, "shift-up shift-up");
    assert_eq!(*log.selected.borrow(), "a1 a2 a3", "voltar encolhe");
    // Uma nova âncora soma à escolha.
    keys(cx, "end up shift-up");
    assert_eq!(*log.selected.borrow(), "a1 a2 a3 b1 b2");
    keys(cx, "ctrl-a");
    assert_eq!(*log.selected.borrow(), "a1 a2 a3 b1 b2");
}

#[gpui::test]
fn the_pointer_opens_checks_and_extends(cx: &mut TestAppContext) {
    let (log, cx) = open(cx, |grid| grid);
    let none = Modifiers::default();
    click(cx, row(ARROW, 0), none);
    assert_eq!(*log.expanded.borrow(), "a");
    assert_eq!(*log.selected.borrow(), "", "a seta não marca");
    click(cx, row(CHECK, 0), none);
    assert_eq!(*log.selected.borrow(), "a1 a2 a3");
    assert_eq!(*log.expanded.borrow(), "a", "a caixa não abre nem fecha");
    click(cx, row(NAME, 0), none);
    assert_eq!(*log.expanded.borrow(), "");
    click(cx, row(NAME, 0), none);
    click(cx, row(NAME, 1), none);
    assert_eq!(*log.selected.borrow(), "a2 a3", "o nome da folha marca");
    keys(cx, "ctrl-a space");
    // De a1 (ativa) até a3.
    click(cx, row(NAME, 3), Modifiers::shift());
    assert_eq!(*log.selected.borrow(), "a1 a2 a3 b1 b2");
}

#[gpui::test]
fn the_header_opens_and_selects_everything(cx: &mut TestAppContext) {
    let (log, cx) = open(cx, |grid| grid);
    let none = Modifiers::default();
    let head = |x: f32| point(px(x), px(20.));
    click(cx, head(ARROW), none);
    assert_eq!(*log.expanded.borrow(), "a b c");
    click(cx, head(ARROW), none);
    assert_eq!(*log.expanded.borrow(), "");
    click(cx, head(CHECK), none);
    assert_eq!(*log.selected.borrow(), "a1 a2 a3 b1 b2");
    click(cx, head(CHECK), none);
    assert_eq!(*log.selected.borrow(), "");
}

#[gpui::test]
fn one_menu_for_the_button_the_right_click_and_the_key(cx: &mut TestAppContext) {
    let (log, cx) = open(cx, |grid| grid);
    // "⋯": 600 − 14 − 8 − 12.
    click(cx, row(566., 0), Modifiers::default());
    assert!(json(cx).contains("Make default"));
    keys(cx, "down enter");
    assert_eq!(log.ran.take(), "a");
    assert_eq!(*log.expanded.borrow(), "", "o botão não abre o ramo");

    let none = Modifiers::default();
    cx.simulate_mouse_down(row(NAME, 0), MouseButton::Right, none);
    cx.simulate_mouse_up(row(NAME, 0), MouseButton::Right, none);
    frame(cx);
    keys(cx, "down enter");
    assert_eq!(log.ran.take(), "a");

    keys(cx, "shift-f10 enter");
    assert_eq!(
        log.ran.take(),
        "a",
        "pelo teclado, o primeiro já vem destacado"
    );
    keys(cx, "down shift-f10");
    assert!(!json(cx).contains("Make default"), "o disco B não tem menu");
}

#[gpui::test]
fn enter_opens_a_leaf_and_toggles_a_branch(cx: &mut TestAppContext) {
    let (log, cx) = open(cx, |grid| grid);
    focus(cx);
    keys(cx, "enter");
    assert_eq!(*log.expanded.borrow(), "a");
    keys(cx, "down enter");
    assert_eq!(*log.opened.borrow(), "a1");
}

#[gpui::test]
fn the_app_may_refuse_a_change(cx: &mut TestAppContext) {
    let (log, cx) = open(cx, |grid| grid.expanded(["a"]).selected(["a2"]));
    focus(cx);
    keys(cx, "left down space");
    assert_eq!(*log.expanded.borrow(), "");
    assert_eq!(*log.selected.borrow(), "a1 a2");
    keys(cx, "down space");
    assert_eq!(*log.selected.borrow(), "", "a escolha seguia sendo só a2");
}

#[gpui::test]
fn the_rows_are_one_tab_stop(cx: &mut TestAppContext) {
    let (log, cx) = open(cx, |grid| {
        // Mais linhas do que cabem: a área que rola não é outra parada.
        grid.rows((0..60).map(|n| TreeRow::new(format!("x{n}"), format!("x{n}"))))
    });
    focus(cx);
    keys(cx, "end space");
    assert_eq!(*log.selected.borrow(), "x59");
    cx.update(|window, cx| window.focus_next(cx));
    frame(cx);
    keys(cx, "space");
    assert_eq!(log.changes.get(), 1, "o Tab seguinte sai das linhas");
}

#[gpui::test]
fn a_screen_reader_hears_the_tree(cx: &mut TestAppContext) {
    let (_, cx) = open(cx, |grid| grid.default_expanded(["a", "c"]));
    focus(cx);
    keys(cx, "down");
    let tree = json(cx);
    let lower = tree.to_lowercase();
    for part in ["treegrid", "gridcell", "columnheader", "\"level\""] {
        assert!(lower.contains(part), "falta {part:?} em {tree}");
    }
    for part in [
        "Storage",
        "Disk A, Default",
        "a1, Games 10, Size 1 MB",
        "Select all",
    ] {
        assert!(tree.contains(part), "falta {part:?} em {tree}");
    }
}

#[gpui::test]
fn extending_after_another_choice_keeps_it(cx: &mut TestAppContext) {
    let (log, cx) = open(cx, |grid| grid.default_expanded(["a", "b"]));
    focus(cx);
    keys(cx, "down shift-down ctrl-a shift-down");
    assert_eq!(*log.selected.borrow(), "a1 a2 a3 b1 b2");
}

/// Uma árvore com a escolha guardada pelo app, que também a troca, e com uma
/// linha que some.
struct Owned {
    selected: Rc<RefCell<BTreeSet<SharedString>>>,
    rows: Rc<Cell<[bool; 4]>>,
}

impl Render for Owned {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (kept, view) = (self.selected.clone(), cx.entity());
        let rows = ["r1", "r2", "r3", "r4"].into_iter().zip(self.rows.get());
        div().size_full().child(
            TreeGrid::new("tree")
                .column(TreeColumn::new("Name"))
                .selected(self.selected.borrow().iter().cloned())
                .on_select(move |keys, _, cx| {
                    *kept.borrow_mut() = keys.clone();
                    view.update(cx, |_, cx| cx.notify());
                })
                .rows(
                    rows.filter(|(_, on)| *on)
                        .map(|(key, _)| TreeRow::new(key, key)),
                ),
        )
    }
}

type Selection = Rc<RefCell<BTreeSet<SharedString>>>;
type Rows = Rc<Cell<[bool; 4]>>;

fn owned(cx: &mut TestAppContext) -> (Selection, Rows, &mut VisualTestContext) {
    cx.update(coss_gpui::init);
    let executor = cx.executor();
    coss_gpui::clock::set_source(Some(Box::new(move || executor.now())));
    let selected = Selection::default();
    let rows = Rc::new(Cell::new([true; 4]));
    let view = Owned {
        selected: selected.clone(),
        rows: rows.clone(),
    };
    let (_, cx) = cx.add_window_view(move |_, _| view);
    cx.simulate_resize(size(px(700.), px(500.)));
    frame(cx);
    // Sem ramos, só a caixa do cabeçalho vem antes.
    for _ in 0..2 {
        cx.update(|window, cx| window.focus_next(cx));
        frame(cx);
    }
    (selected, rows, cx)
}

#[gpui::test]
fn extending_after_the_app_chooses_keeps_its_choice(cx: &mut TestAppContext) {
    let (selected, _, cx) = owned(cx);
    keys(cx, "shift-down");
    assert_eq!(joined(&selected.borrow()), "r1 r2");
    // Com o valor do app, a extensão ainda encolhe e cresce.
    keys(cx, "shift-down shift-up");
    assert_eq!(joined(&selected.borrow()), "r1 r2");
    *selected.borrow_mut() = BTreeSet::from(["r4".into()]);
    frame(cx);
    keys(cx, "shift-down");
    assert_eq!(joined(&selected.borrow()), "r2 r3 r4");
}

#[gpui::test]
fn extending_goes_on_when_the_first_row_is_gone(cx: &mut TestAppContext) {
    let (selected, rows, cx) = owned(cx);
    keys(cx, "shift-down");
    rows.set([false, true, true, true]);
    frame(cx);
    keys(cx, "shift-down");
    assert!(selected.borrow().contains("r3"), "{selected:?}");
}
