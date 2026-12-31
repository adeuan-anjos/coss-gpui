//! A árvore com colunas: teclado do padrão Treegrid, a caixa de três estados,
//! a escolha com Shift, o menu da linha e o leitor de tela.

use std::cell::{Cell, RefCell};
use std::collections::BTreeSet;
use std::rc::Rc;
use std::time::Duration;

use coss_gpui::kit::{
    AppContext as _, Context, IntoElement, Modifiers, MouseButton, ParentElement as _, Pixels,
    Point, Render, SharedString, Styled as _, Window, div, point, px, size,
};
use coss_gpui::{MenuItem, TreeColumn, TreeGrid, TreeGridEvent, TreeGridState, TreeRow};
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

// ------------------------------------------------- o estado do app e o movimento

/// A árvore de um app que guarda o estado: `sizes` folhas em cada ramo.
struct Kept {
    state: gpui::Entity<TreeGridState>,
    sticky: bool,
    single: bool,
}

impl Render for Kept {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().size_full().child(
            div().w(px(600.)).h(px(440.)).child(
                TreeGrid::new("kept")
                    .state(&self.state)
                    .column(TreeColumn::new("Name"))
                    .row_height(40.)
                    .branch_bands(true)
                    .sticky_branches(self.sticky)
                    .single(self.single),
            ),
        )
    }
}

fn disks(sizes: &[usize]) -> Vec<TreeRow> {
    let disk = |(disk, size): (usize, &usize)| {
        let leaf = |ix| TreeRow::new(format!("{disk}-{ix}"), format!("Leaf {disk}-{ix}"));
        TreeRow::new(format!("d{disk}"), format!("Disk {disk}"))
            .branch()
            .children((0..*size).map(leaf))
    };
    sizes.iter().enumerate().map(disk).collect()
}

type Events = Rc<RefCell<Vec<TreeGridEvent>>>;

fn kept<'a>(
    cx: &'a mut TestAppContext,
    sizes: &[usize],
) -> (
    gpui::Entity<TreeGridState>,
    Events,
    &'a mut VisualTestContext,
) {
    kept_as(cx, sizes, false, |_, _, _| {})
}

/// `before`: o que o app faz antes de a árvore aparecer.
fn kept_as<'a>(
    cx: &'a mut TestAppContext,
    sizes: &[usize],
    single: bool,
    before: impl FnOnce(&mut TreeGridState, &mut Window, &mut Context<TreeGridState>),
) -> (
    gpui::Entity<TreeGridState>,
    Events,
    &'a mut VisualTestContext,
) {
    cx.update(coss_gpui::init);
    let executor = cx.executor();
    coss_gpui::clock::set_source(Some(Box::new(move || executor.now())));
    coss_gpui::probe::enable();
    let rows = disks(sizes);
    let state = cx.new(TreeGridState::new);
    state.update(cx, |state, cx| state.set_rows(rows, cx));
    let events = Events::default();
    let heard = events.clone();
    let own = state.clone();
    cx.update(|cx| {
        cx.subscribe(&own, move |_, event, _| heard.borrow_mut().push(*event))
            .detach()
    });
    let (_, cx) = cx.add_window_view(move |window, cx| {
        own.update(cx, |state, cx| before(state, window, cx));
        Kept {
            state: own,
            sticky: true,
            single,
        }
    });
    cx.simulate_resize(size(px(600.), px(440.)));
    tick(cx);
    tick(cx);
    (state, events, cx)
}

/// Um quadro só, de 16 ms.
fn tick(cx: &mut VisualTestContext) {
    cx.executor().advance_clock(Duration::from_millis(16));
    coss_gpui::probe::clear();
    cx.update(|window, cx| {
        window.refresh();
        window.draw(cx).clear(cx)
    });
    cx.run_until_parked();
}

fn rest(cx: &mut VisualTestContext) {
    for _ in 0..40 {
        tick(cx);
    }
}

/// O alto de uma linha montada, contado da área (o cabeçalho tem 40, mais 1 da divisória).
fn top(key: &str) -> Option<f32> {
    coss_gpui::probe::parts()
        .into_iter()
        .find(|part| part.key == format!("kept/row-{key}"))
        .map(|part| f32::from(part.bounds.top()) - 41.)
}

fn mounted() -> usize {
    let parts = coss_gpui::probe::parts();
    parts.iter().filter(|part| part.kind == "tree-row").count()
}

fn press(cx: &mut VisualTestContext, x: f32, y: f32) {
    cx.simulate_click(point(px(x), px(41. + y)), Modifiers::default());
    tick(cx);
}

fn wheel(cx: &mut VisualTestContext, by: f32) {
    cx.simulate_event(gpui::ScrollEvent {
        position: point(px(200.), px(300.)),
        delta: gpui::ScrollDelta::Pixels(point(px(0.), px(-by))),
        ..Default::default()
    });
    tick(cx);
}

#[gpui::test]
fn the_app_keeps_the_state(cx: &mut TestAppContext) {
    let (state, events, cx) = kept(cx, &[3, 2]);
    press(cx, 200., 20.);
    rest(cx);
    assert_eq!(*events.borrow(), [TreeGridEvent::Expanded]);
    press(cx, 200., 60.);
    assert_eq!(events.borrow().last(), Some(&TreeGridEvent::Selected));
    state.read_with(cx, |state, _| {
        assert!(state.is_expanded("d0") && !state.is_expanded("d1"));
        assert!(state.is_selected("0-0") && !state.is_selected("d0"));
        assert_eq!(joined(&state.selected()), "0-0");
    });
    // O app muda sem se ouvir.
    events.borrow_mut().clear();
    state.update(cx, |state, cx| {
        state.set_selected(["0-0", "0-1", "0-2", "1-1"], cx);
        let row = TreeRow::new("0-1", "Moving");
        assert!(state.update_row(row, cx) && !state.update_row(TreeRow::new("x", "x"), cx));
    });
    // Uma busca que esconde o resto não perde a escolha, nem quando se marca tudo.
    state.update(cx, |state, cx| {
        let found = TreeRow::new("d1", "Disk 1").child(TreeRow::new("1-0", "Leaf"));
        state.set_rows([found], cx)
    });
    tick(cx);
    assert!(events.borrow().is_empty());
    press(cx, CHECK - 10., -20.);
    state.read_with(cx, |state, _| {
        assert_eq!(state.selected_count(), 5);
        assert_eq!(joined(&state.selected()), "0-0 0-1 0-2 1-0 1-1");
    });
    let rows = disks(&[3, 2]);
    state.update(cx, |state, cx| state.set_rows(rows, cx));
    state.read_with(cx, |state, _| {
        assert!(state.is_selected("d0") && state.is_selected("d1") && state.is_expanded("d0"));
    });
}

#[gpui::test]
fn a_branch_opens_and_closes_little_by_little(cx: &mut TestAppContext) {
    let (_, _, cx) = kept(cx, &[4, 2]);
    // Fechados: 40 da linha e 1 entre os ramos.
    assert_eq!(top("d1"), Some(41.));
    press(cx, 200., 20.);
    let mut before = 41.;
    let mut steps = Vec::new();
    for _ in 0..25 {
        let now = top("d1").unwrap();
        assert!(now >= before, "voltou de {before} para {now}");
        steps.push(now - before);
        before = now;
        tick(cx);
    }
    assert_eq!(before, 41. + 160.);
    assert!(steps.iter().all(|step| *step < 30.), "saltou: {steps:?}");
    assert_eq!(top("0-0"), Some(40.));
    // No meio do caminho, voltar atrás continua de onde está.
    press(cx, 200., 20.);
    for _ in 0..9 {
        tick(cx);
    }
    let half = top("d1").unwrap();
    assert!(half > 60. && half < 190., "{half}");
    press(cx, 200., 20.);
    let back = top("d1").unwrap();
    assert!((back - half).abs() < 12., "{half} e depois {back}");
    rest(cx);
    assert_eq!(top("d1"), Some(201.));
}

#[gpui::test]
fn the_rows_that_leave_are_only_seen(cx: &mut TestAppContext) {
    let (state, events, cx) = kept(cx, &[4, 2]);
    cx.simulate_accessibility_activation();
    press(cx, 200., 20.);
    rest(cx);
    assert!(json(cx).contains("Leaf 0-1"));
    press(cx, 200., 20.);
    tick(cx);
    events.borrow_mut().clear();
    let told = cx
        .update(|window, _| window.debug_a11y_tree_json())
        .expect("sem árvore");
    assert!(!told.contains("Leaf 0-"), "{told}");
    // Ainda há altura, mas o clique ali não marca nada.
    assert!(top("d1").unwrap() > 100.);
    press(cx, 200., 60.);
    assert!(events.borrow().is_empty());
    assert_eq!(state.read_with(cx, |state, _| state.selected_count()), 0);
}

#[gpui::test]
fn with_reduced_motion_it_is_there_at_once(cx: &mut TestAppContext) {
    let (_, _, cx) = kept(cx, &[4, 2]);
    cx.update(|_, cx| cx.set_reduce_motion(true));
    press(cx, 200., 20.);
    assert_eq!(top("d1"), Some(201.));
    press(cx, 200., 20.);
    assert_eq!(top("d1"), Some(41.));
}

#[gpui::test]
fn the_branch_stays_on_top_while_its_rows_roll(cx: &mut TestAppContext) {
    let (_, _, cx) = kept(cx, &[50, 50]);
    press(cx, 200., 20.);
    rest(cx);
    wheel(cx, 700.);
    assert_eq!(top("d0"), Some(0.), "preso no alto");
    // O clique é dele, e não da folha que passa por baixo; ele fica onde estava.
    press(cx, 200., 20.);
    assert_eq!(top("d0"), Some(0.));
    let mut before = f32::MAX;
    for _ in 0..30 {
        assert_eq!(top("d0"), Some(0.));
        let now = top("d1").unwrap_or(400.);
        assert!(now <= before);
        before = now;
        tick(cx);
    }
    assert_eq!(before, 41.);
    // O ramo seguinte empurra o de antes para fora.
    press(cx, 200., 20.);
    rest(cx);
    press(cx, 24., -20.);
    rest(cx);
    wheel(cx, 40. + 50. * 40. - 25.);
    assert_eq!(top("d1"), Some(26.));
    assert_eq!(top("d0"), Some(-15.));
}

#[gpui::test]
fn the_arrows_do_not_hide_a_row_under_the_branch(cx: &mut TestAppContext) {
    let (state, _, cx) = kept(cx, &[50, 2]);
    press(cx, 200., 20.);
    rest(cx);
    for _ in 0..30 {
        cx.simulate_keystrokes("down");
        tick(cx);
    }
    assert!(top("0-29").is_some_and(|at| at <= 360.));
    for ix in (0..29).rev() {
        cx.simulate_keystrokes("up");
        tick(cx);
        let at = top(&format!("0-{ix}")).unwrap();
        assert!(at >= 40., "0-{ix} em {at}, embaixo do ramo");
    }
    cx.simulate_keystrokes("end");
    tick(cx);
    assert!(top("d1").is_some_and(|at| at <= 360.));
    // Fechar com o foco dentro leva o foco ao ramo.
    cx.simulate_keystrokes("up");
    tick(cx);
    state.update_in(cx, |state, window, cx| {
        state.set_expanded(Vec::<String>::new(), window, cx)
    });
    rest(cx);
    cx.simulate_keystrokes("space");
    tick(cx);
    assert!(state.read_with(cx, |state, _| state.is_selected("d0")));
}

/// Num ramo enorme só existe o que se vê, também enquanto ele abre e fecha, e o fim da
/// animação não muda nada de lugar.
#[gpui::test]
fn a_huge_branch_mounts_only_what_is_seen(cx: &mut TestAppContext) {
    let (_, _, cx) = kept(cx, &[20_000, 20_000]);
    press(cx, 200., 20.);
    for _ in 0..30 {
        assert!(mounted() <= 14, "{}", mounted());
        tick(cx);
    }
    assert_eq!(top("0-0"), Some(40.));
    wheel(cx, 300_000.);
    assert_eq!(top("d0"), Some(0.));
    let seen: Vec<_> = (7490..7510).map(|ix| top(&format!("0-{ix}"))).collect();
    assert!(seen.iter().flatten().count() >= 9);
    // Fechar rolado no meio mostra o que se via, encolhendo.
    press(cx, 200., 20.);
    rest(cx);
    assert_eq!((top("d0"), top("d1")), (Some(0.), Some(41.)));
}

/// Linhas novas acima do que se vê não empurram a tela.
#[gpui::test]
fn new_rows_do_not_move_what_is_seen(cx: &mut TestAppContext) {
    let (state, _, cx) = kept(cx, &[50, 50]);
    press(cx, 24., -20.);
    rest(cx);
    wheel(cx, 2500.);
    let before: Vec<_> = (0..50).map(|ix| top(&format!("1-{ix}"))).collect();
    assert!(before.iter().flatten().count() > 5);
    let rows = disks(&[80, 50]);
    state.update(cx, |state, cx| state.set_rows(rows, cx));
    tick(cx);
    let after: Vec<_> = (0..50).map(|ix| top(&format!("1-{ix}"))).collect();
    assert_eq!(after, before);
}

// ----------------------------------------------------- o que uma auditoria achou

fn flat(names: &[&'static str]) -> Vec<TreeRow> {
    names
        .iter()
        .map(|name| TreeRow::new(*name, *name))
        .collect()
}

type State = gpui::Entity<TreeGridState>;

fn give(state: &State, cx: &mut VisualTestContext, rows: Vec<TreeRow>) {
    state.update(cx, |state, cx| state.set_rows(rows, cx));
    tick(cx);
}

fn key(cx: &mut VisualTestContext, key: &str) {
    cx.simulate_keystrokes(key);
    tick(cx);
}

fn chosen(state: &State, cx: &mut VisualTestContext) -> String {
    state.read_with(cx, |state, _| joined(&state.selected()))
}

fn heard(cx: &mut VisualTestContext) -> String {
    cx.update(|window, _| window.debug_a11y_tree_json())
        .expect("sem árvore")
}

const FOUR: [&str; 4] = ["r1", "r2", "r3", "r4"];

/// Uma busca no meio não faz o Shift esquecer o que já estava escolhido, nem o que ela
/// ainda esconde.
#[gpui::test]
fn extending_after_a_search_keeps_the_old_choice(cx: &mut TestAppContext) {
    let (state, _, cx) = kept(cx, &[1]);
    give(&state, cx, flat(&FOUR));
    press(cx, 200., 20.);
    for step in ["space", "end", "space", "home", "shift-down"] {
        key(cx, step);
    }
    assert_eq!(chosen(&state, cx), "r1 r2 r4");
    give(&state, cx, flat(&FOUR[..2]));
    key(cx, "shift-up");
    assert_eq!(chosen(&state, cx), "r1 r4", "escondida, r4 continua");
    give(&state, cx, flat(&FOUR));
    key(cx, "shift-down");
    key(cx, "shift-down");
    assert_eq!(chosen(&state, cx), "r1 r2 r3 r4");
}

#[gpui::test]
fn so_it_does_with_the_choice_of_the_app(cx: &mut TestAppContext) {
    let (selected, rows, cx) = owned(cx);
    keys(cx, "end space home shift-down");
    assert_eq!(joined(&selected.borrow()), "r1 r2 r4");
    rows.set([true, true, false, false]);
    frame(cx);
    rows.set([true; 4]);
    frame(cx);
    keys(cx, "shift-down");
    assert_eq!(joined(&selected.borrow()), "r1 r2 r3 r4");
}

/// O ramo de dentro que fecha enquanto o de fora abre leva as linhas dele na hora.
#[gpui::test]
fn closing_inside_an_opening_branch_takes_its_rows(cx: &mut TestAppContext) {
    for wait in [6, 10, 14] {
        let mut cx = cx.clone();
        let (state, _, cx) = kept(&mut cx, &[1]);
        cx.simulate_accessibility_activation();
        let inner = TreeRow::new("in", "Inner").children(flat(&["leaf-x", "leaf-y"]));
        let outer = TreeRow::new("out", "Outer").child(inner);
        give(&state, cx, vec![outer, TreeRow::new("end", "End")]);
        state.update_in(cx, |state, window, cx| {
            state.set_expanded(["in"], window, cx)
        });
        tick(cx);
        press(cx, 200., 20.);
        for _ in 0..wait {
            tick(cx);
        }
        let (at, end) = (top("in").unwrap(), top("end").unwrap());
        assert!(top("leaf-x").is_some());
        press(cx, 200., at + 20.);
        assert!(!state.read_with(cx, |state, _| state.is_expanded("in")));
        for _ in 0..30 {
            assert_eq!((top("leaf-x"), top("leaf-y")), (None, None));
            assert!(!heard(cx).contains("leaf-x"));
            assert!(
                top("end").unwrap() <= end.max(82.),
                "a linha de baixo saltou"
            );
            tick(cx);
        }
        assert_eq!((top("in"), top("end")), (Some(40.), Some(81.)));
        assert_eq!(chosen(&state, cx), "");
    }
}

/// End enquanto um ramo abre: a linha em foco está à vista quando ele acaba.
#[gpui::test]
fn the_focus_stays_in_view_while_a_branch_opens(cx: &mut TestAppContext) {
    for wait in [1, 6, 15] {
        let mut cx = cx.clone();
        let (state, _, cx) = kept(&mut cx, &[50, 3]);
        press(cx, 200., 20.);
        for _ in 1..wait {
            tick(cx);
        }
        key(cx, "end");
        rest(cx);
        assert_eq!(top("d1"), Some(359.), "End depois de {wait} quadros");
        key(cx, "space");
        assert_eq!(chosen(&state, cx), "1-0 1-1 1-2");
        // Quem rola depois não é puxado de volta.
        wheel(cx, -600.);
        rest(cx);
        assert_eq!(top("d1"), None);
    }
}

/// A caixa, o "⋯" e o botão direito do ramo preso não mexem na rolagem.
#[gpui::test]
fn the_pinned_branch_does_not_roll_the_list(cx: &mut TestAppContext) {
    let (state, _, cx) = kept(cx, &[200, 3]);
    let mut all = disks(&[200, 3]);
    let first = all.remove(0).menu(|| vec![MenuItem::new("Go")]);
    all.insert(0, first);
    give(&state, cx, all);
    press(cx, 200., 20.);
    rest(cx);
    wheel(cx, 3000.);
    let seen = || {
        let leaf = |ix| top(&format!("0-{ix}"));
        (0..200).map(leaf).collect::<Vec<_>>()
    };
    let before = seen();
    assert!(before[0].is_none() && before.iter().flatten().count() > 5);
    press(cx, 52., 20.);
    assert!(state.read_with(cx, |state, _| state.is_selected("d0")));
    assert_eq!(seen(), before, "a caixa");
    let at = point(px(200.), px(61.));
    cx.simulate_mouse_down(at, MouseButton::Right, Modifiers::default());
    tick(cx);
    assert_eq!(seen(), before, "o menu");
    key(cx, "escape");
    // Pelo teclado, Home vai mesmo ao começo.
    key(cx, "home");
    assert_eq!(top("0-0"), Some(40.));
}

/// A linha em foco que uma busca escondeu recebe o foco de volta.
#[gpui::test]
fn the_focus_comes_back_with_its_row(cx: &mut TestAppContext) {
    let (state, _, cx) = kept(cx, &[1]);
    give(&state, cx, flat(&FOUR));
    press(cx, 200., 100.);
    key(cx, "space");
    // Duas buscas seguidas, a segunda só com os textos trocados.
    give(&state, cx, flat(&FOUR[..2]));
    give(&state, cx, flat(&FOUR[..2]));
    give(&state, cx, flat(&FOUR));
    key(cx, "space");
    assert_eq!(chosen(&state, cx), "r3");
    // Quem andou no meio da busca fica onde andou.
    give(&state, cx, flat(&FOUR[..2]));
    key(cx, "down");
    give(&state, cx, flat(&FOUR));
    key(cx, "space");
    assert_eq!(chosen(&state, cx), "r2 r3");
}

#[gpui::test]
fn so_it_does_without_a_state(cx: &mut TestAppContext) {
    let (selected, rows, cx) = owned(cx);
    keys(cx, "down down");
    rows.set([true, true, false, true]);
    frame(cx);
    rows.set([true; 4]);
    frame(cx);
    keys(cx, "space");
    assert_eq!(joined(&selected.borrow()), "r3");
}

/// O botão "⋯" de uma linha que sai é só desenho.
#[gpui::test]
fn the_button_of_a_leaving_row_is_not_heard(cx: &mut TestAppContext) {
    let (state, _, cx) = kept(cx, &[1]);
    cx.simulate_accessibility_activation();
    let leaf = TreeRow::new("leaf", "Leaf").menu(|| vec![MenuItem::new("Go")]);
    give(&state, cx, vec![TreeRow::new("a", "A").child(leaf)]);
    press(cx, 200., 20.);
    rest(cx);
    assert!(heard(cx).contains("Actions for Leaf"));
    press(cx, 200., 20.);
    for _ in 0..10 {
        assert!(!heard(cx).contains("Leaf"));
        tick(cx);
    }
}

/// Com a mesma chave em duas linhas, só a primeira existe, e o app fica sabendo.
#[gpui::test]
fn a_repeated_key_never_acts_on_another_row(cx: &mut TestAppContext) {
    let (state, _, cx) = kept(cx, &[1]);
    let rows = [("k", "One"), ("k", "Two"), ("z", "Three")];
    give(
        &state,
        cx,
        rows.map(|(key, name)| TreeRow::new(key, name)).into(),
    );
    press(cx, 200., 60.);
    assert_eq!(
        chosen(&state, cx),
        "z",
        "a segunda linha é a terceira do app"
    );
    key(cx, "ctrl-a");
    state.read_with(cx, |state, _| {
        assert_eq!(state.repeated_keys(), ["k"]);
        assert_eq!((state.selected_count(), state.selected().len()), (2, 2));
    });
    give(&state, cx, flat(&FOUR));
    assert!(state.read_with(cx, |state, _| state.repeated_keys().is_empty()));
}

/// O quadro custa o mesmo com mil folhas e com quatrocentas mil, soltas ou num ramo.
#[gpui::test]
fn a_frame_does_not_pay_for_every_row(cx: &mut TestAppContext) {
    let (state, _, cx) = kept(cx, &[1]);
    let mut time = |rows: Vec<TreeRow>| {
        give(&state, cx, rows);
        state.update_in(cx, |state, window, cx| {
            state.set_expanded(["d0"], window, cx)
        });
        rest(cx);
        let one = |_| {
            let start = std::time::Instant::now();
            tick(cx);
            start.elapsed()
        };
        (0..30).map(one).min().unwrap()
    };
    let loose = |count: usize| {
        let row = |ix| TreeRow::new(format!("k{ix}"), "Leaf");
        (0..count).map(row).collect::<Vec<_>>()
    };
    let (few, many) = (time(loose(1_000)), time(loose(400_000)));
    assert!(many < few * 3, "soltas: {few:?} e {many:?}");
    let (few, many) = (time(disks(&[1_000])), time(disks(&[400_000])));
    assert!(many < few * 3, "num ramo: {few:?} e {many:?}");
}

// ----------------------------------------------------------------- uma escolha só

/// Numa escolha só, a marca fica no lugar da seta do ramo: no segundo nível, 28 adiante.
const MARK: f32 = ARROW + 28.;

#[gpui::test]
fn one_leaf_takes_the_place_of_the_other(cx: &mut TestAppContext) {
    let (log, cx) = open(cx, |grid| grid.single(true).default_expanded(["a", "b"]));
    let (none, shift) = (Modifiers::default(), Modifiers::shift());
    // a · a1 a2 a3 · b · b1 b2 · c
    click(cx, row(NAME, 1), none);
    assert_eq!(*log.selected.borrow(), "a1");
    click(cx, row(MARK, 3), none);
    assert_eq!(*log.selected.borrow(), "a3");
    click(cx, row(NAME, 3), none);
    assert_eq!(log.changes.get(), 2, "a escolhida não se solta nem avisa");
    click(cx, row(NAME, 5), shift);
    assert_eq!(*log.selected.borrow(), "b1", "Shift não estende");
    // O ramo só abre e fecha, pelo nome, pela seta e com Shift.
    for (x, modifiers) in [(NAME, none), (ARROW, none), (NAME, shift)] {
        let before = log.expanded.borrow().clone();
        click(cx, row(x, 0), modifiers);
        assert_ne!(*log.expanded.borrow(), before);
    }
    assert_eq!(log.changes.get(), 3);
}

#[gpui::test]
fn the_keys_choose_one_leaf(cx: &mut TestAppContext) {
    let (log, cx) = open(cx, |grid| grid.single(true).default_expanded(["a", "b"]));
    // Sem "selecionar tudo", só o botão de expandir vem antes.
    for _ in 0..2 {
        cx.update(|window, cx| window.focus_next(cx));
        frame(cx);
    }
    keys(cx, "down space");
    assert_eq!(*log.selected.borrow(), "a1");
    keys(cx, "space ctrl-a shift-down shift-down");
    assert_eq!((log.changes.get(), &**log.selected.borrow()), (1, "a1"));
    keys(cx, "space");
    assert_eq!(*log.selected.borrow(), "a3", "Shift com a seta só anda");
    keys(cx, "enter");
    assert_eq!(*log.opened.borrow(), "a3");
    // Espaço num ramo o abre ou fecha.
    keys(cx, "home space");
    assert_eq!(*log.expanded.borrow(), "b");
    assert_eq!((log.changes.get(), &**log.selected.borrow()), (2, "a3"));
}

#[gpui::test]
fn a_double_click_chooses_once_and_opens(cx: &mut TestAppContext) {
    let (log, cx) = open(cx, |grid| grid.single(true).default_expanded(["a"]));
    let at = row(NAME, 2);
    for count in [1, 2] {
        cx.simulate_event(gpui::MouseDownEvent {
            button: MouseButton::Left,
            position: at,
            click_count: count,
            ..Default::default()
        });
        cx.simulate_event(gpui::MouseUpEvent {
            button: MouseButton::Left,
            position: at,
            click_count: count,
            ..Default::default()
        });
        frame(cx);
    }
    assert_eq!((&**log.selected.borrow(), log.changes.get()), ("a2", 1));
    assert_eq!(*log.opened.borrow(), "a2");
}

/// O app manda: a escolha dele vale, e de várias fica a primeira.
#[gpui::test]
fn a_single_choice_of_the_app_is_one(cx: &mut TestAppContext) {
    let (log, cx) = open(cx, |grid| {
        grid.single(true)
            .default_expanded(["a"])
            .selected(["a3", "a2", "b1"])
    });
    assert_eq!(json(cx).matches("\"selected\": true").count(), 1);
    click(cx, row(NAME, 1), Modifiers::default());
    assert_eq!(*log.selected.borrow(), "a1", "o pedido é de uma só");
    let tree = json(cx);
    let row = tree.split("\"accesskit_id\"");
    let mut chosen = row.filter(|node| node.contains("\"selected\": true"));
    assert!(
        chosen.next().unwrap().contains("a2"),
        "até o app a devolver"
    );
}

/// Só a escolhida está escolhida, e nenhuma linha tem caixa, inteira ou pela metade.
#[gpui::test]
fn a_screen_reader_hears_one_choice(cx: &mut TestAppContext) {
    let (_, cx) = open(cx, |grid| grid.single(true).default_expanded(["a", "b"]));
    click(cx, row(NAME, 2), Modifiers::default());
    let tree = json(cx);
    assert_eq!(tree.matches("\"selected\": true").count(), 1);
    let nodes = tree.split("\"accesskit_id\"");
    let chosen: Vec<_> = nodes
        .filter(|node| node.contains("\"selected\": true"))
        .collect();
    assert!(chosen[0].contains("a2, Games 10"), "{}", chosen[0]);
    for gone in ["toggled", "Select all", "multiselectable"] {
        assert!(!tree.contains(gone), "{gone} em {tree}");
    }
}

/// Escolher outra solta também a que uma busca escondeu.
#[gpui::test]
fn a_hidden_choice_is_let_go(cx: &mut TestAppContext) {
    let (state, events, cx) = kept_as(cx, &[3], true, |state, window, cx| {
        state.set_expanded(["d0"], window, cx);
        state.set_selected(["0-2"], cx);
    });
    give(&state, cx, flat(&["r1", "r2"]));
    assert_eq!(chosen(&state, cx), "0-2");
    press(cx, 200., 60.);
    assert_eq!(chosen(&state, cx), "r2");
    assert_eq!(*events.borrow(), [TreeGridEvent::Selected]);
    assert_eq!(state.read_with(cx, |state, _| state.selected_count()), 1);
}

/// A janela já abre na linha: no primeiro quadro, sem animar nem avisar.
#[gpui::test]
fn the_tree_opens_at_the_row(cx: &mut TestAppContext) {
    let (state, events, cx) = kept_as(cx, &[50, 100, 50], true, |state, window, cx| {
        state.set_selected(["1-70"], cx);
        assert!(state.reveal("1-70", window, cx));
        assert!(!state.reveal("nada", window, cx));
    });
    let at = top("1-70").expect("à vista");
    // No meio, entre o ramo preso (40) e o pé (399).
    assert!((at - 199.5).abs() <= 1., "{at}");
    rest(cx);
    assert_eq!(top("1-70"), Some(at), "não anda depois");
    assert!(events.borrow().is_empty());
    let open = state.read_with(cx, |state, _| joined(&state.expanded()));
    assert_eq!(open, "d1", "só o ramo em volta");
    // As setas partem dela.
    state.update_in(cx, |state, window, cx| {
        let focus = state.focus_handle(cx);
        window.focus(&focus, cx)
    });
    key(cx, "down");
    key(cx, "space");
    assert_eq!(chosen(&state, cx), "1-71");
}

/// Com a árvore à vista, o ramo abre e a lista vai até a linha; de novo, nada se mexe.
#[gpui::test]
fn a_row_comes_into_view_while_its_branch_opens(cx: &mut TestAppContext) {
    let (state, _, cx) = kept(cx, &[50, 50]);
    let go = |cx: &mut VisualTestContext, key: &'static str| {
        state.update_in(cx, |state, window, cx| state.reveal(key, window, cx));
        rest(cx);
        top(key).unwrap()
    };
    let at = go(cx, "0-45");
    assert!((40. ..=360.).contains(&at), "{at}");
    assert_eq!(go(cx, "0-45"), at);
    // De baixo para cima, ela não fica embaixo do ramo preso.
    assert!(go(cx, "0-3") >= 40.);
    let at = go(cx, "1-49");
    assert!((40. ..=360.).contains(&at), "{at}");
    // Quem rola depois não é puxado de volta.
    wheel(cx, -10_000.);
    rest(cx);
    assert!(top("0-0").is_some());
}

/// Trocar a escolhida custa o mesmo com mil folhas e com quatrocentas mil.
#[gpui::test]
fn choosing_one_does_not_pay_for_every_row(cx: &mut TestAppContext) {
    let (state, _, cx) = kept_as(cx, &[1], true, |_, _, _| {});
    let mut time = |rows: Vec<TreeRow>| {
        give(&state, cx, rows);
        state.update_in(cx, |state, window, cx| {
            state.set_expanded(["d0"], window, cx)
        });
        rest(cx);
        let one = |ix: usize| {
            let start = std::time::Instant::now();
            press(cx, 200., if ix.is_multiple_of(2) { 60. } else { 100. });
            start.elapsed()
        };
        let best = (0..30).map(one).min().unwrap();
        assert_eq!(chosen(&state, cx), "0-1");
        best
    };
    let (few, many) = (time(disks(&[1_000])), time(disks(&[400_000])));
    assert!(many < few * 3, "{few:?} e {many:?}");
}
