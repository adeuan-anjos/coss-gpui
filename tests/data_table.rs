//! A [`DataTable`] com o mouse, a roda e o teclado de verdade numa janela de
//! teste de 600 × 390: 40 px de cabeçalho e dez linhas de 35.

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::Duration;

use coss_gpui::kit::{
    AppContext as _, Context, Entity, IntoElement, KeyUpEvent, Keystroke, Modifiers, MouseButton,
    MouseDownEvent, MouseUpEvent, ParentElement as _, Pixels, PlatformInput, Point, Render,
    ScrollDelta, Styled as _, Window, div, point, px, size,
};
use coss_gpui::{
    ActiveTheme as _, BarPart, CellTone, ContextMenu, DataTable, DataTableState, MenuItem, RowSet,
    TableColumn, TableLayout, TableSort,
};
use gpui::{ScrollEvent, TestAppContext, VisualTestContext};

const MILLIONS: usize = 10_000_000;

#[derive(Clone, Default)]
struct Log {
    active: Rc<RefCell<Vec<usize>>>,
    opened: Rc<RefCell<Vec<usize>>>,
    /// As linhas cujo texto foi pedido.
    asked: Rc<RefCell<Vec<usize>>>,
    visible: Rc<RefCell<Vec<(usize, usize)>>>,
    checks: Rc<Cell<usize>>,
    pending: Rc<Cell<bool>>,
}

/// O que cada teste põe na tabela.
type Config = Rc<dyn Fn(DataTable) -> DataTable>;

struct View {
    state: Entity<DataTableState>,
    log: Log,
    config: Config,
}

impl Render for View {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let log = &self.log;
        let (active, opened) = (log.active.clone(), log.opened.clone());
        let (asked, pending) = (log.asked.clone(), log.pending.clone());
        let (visible, checks) = (log.visible.clone(), log.checks.clone());
        let state = self.state.clone();
        div().size_full().child((self.config)(
            DataTable::new("table", &self.state)
                .rows(move |ix, row, cx| {
                    // Quem dá o texto pode consultar o estado.
                    assert!(ix < state.read(cx).len());
                    asked.borrow_mut().push(ix);
                    if pending.get() {
                        return row.pending();
                    }
                    row.push(ix.to_string());
                    row.push("a text too long for the column ".repeat(6));
                })
                .on_active(move |ix, _, _| active.borrow_mut().push(ix))
                .on_open(move |ix, _, _| opened.borrow_mut().push(ix))
                .on_check(move |_, _, _| checks.set(checks.get() + 1))
                .on_visible(move |rows, _, _| visible.borrow_mut().push((rows.start, rows.end))),
        ))
    }
}

fn open(
    rows: usize,
    cx: &mut TestAppContext,
) -> (Entity<DataTableState>, Log, &mut VisualTestContext) {
    open_with(rows, cx, |table| {
        table
            .selectable(true)
            .column(TableColumn::new("Row").width(100.))
            .column(TableColumn::new("Text"))
    })
}

fn open_with(
    rows: usize,
    cx: &mut TestAppContext,
    config: impl Fn(DataTable) -> DataTable + 'static,
) -> (Entity<DataTableState>, Log, &mut VisualTestContext) {
    cx.update(coss_gpui::init);
    let executor = cx.executor();
    coss_gpui::clock::set_source(Some(Box::new(move || executor.now())));
    let log = Log::default();
    let state = cx.new(|cx| DataTableState::new(rows, cx));
    let (_, cx) = cx.add_window_view({
        let (state, log) = (state.clone(), log.clone());
        move |_, _| View {
            state,
            log,
            config: Rc::new(config),
        }
    });
    cx.simulate_resize(size(px(600.), px(390.)));
    frame(cx);
    (state, log, cx)
}

fn frame(cx: &mut VisualTestContext) {
    cx.executor().advance_clock(Duration::from_millis(16));
    cx.update(|window, cx| window.draw(cx).clear(cx));
    cx.run_until_parked();
}

/// O meio da linha `n` à vista, contada do alto.
fn row(n: usize) -> Point<Pixels> {
    point(px(300.), px(40. + 35. * n as f32 + 17.))
}

fn click(cx: &mut VisualTestContext, at: Point<Pixels>, clicks: usize, shift: bool) {
    let modifiers = Modifiers {
        shift,
        ..Default::default()
    };
    cx.simulate_mouse_move(at, None, modifiers);
    cx.simulate_event(MouseDownEvent {
        button: MouseButton::Left,
        position: at,
        modifiers,
        click_count: clicks,
        ..Default::default()
    });
    cx.simulate_event(MouseUpEvent {
        button: MouseButton::Left,
        position: at,
        modifiers,
        click_count: clicks,
    });
    frame(cx);
}

fn wheel(cx: &mut VisualTestContext, delta: ScrollDelta) {
    cx.simulate_event(ScrollEvent {
        position: row(3),
        delta,
        ..Default::default()
    });
    frame(cx);
}

fn pixels(y: f32) -> ScrollDelta {
    ScrollDelta::Pixels(point(px(0.), px(y)))
}

fn visible(state: &Entity<DataTableState>, cx: &VisualTestContext) -> (usize, usize) {
    state.read_with(cx, |state, _| {
        let rows = state.visible_rows();
        (rows.start, rows.end)
    })
}

#[gpui::test]
fn clicks_and_keys_report_the_row(cx: &mut TestAppContext) {
    let (state, log, cx) = open(MILLIONS, cx);
    click(cx, row(2), 1, false);
    assert_eq!(*log.active.borrow(), [2]);
    assert!(log.opened.borrow().is_empty());
    click(cx, row(2), 2, false);
    assert_eq!(*log.opened.borrow(), [2]);
    cx.simulate_keystrokes("down down enter");
    frame(cx);
    assert_eq!(*log.active.borrow(), [2, 3, 4]);
    assert_eq!(*log.opened.borrow(), [2, 4]);
    // Fim e começo: a linha ativa fica inteira à vista.
    cx.simulate_keystrokes("end");
    frame(cx);
    assert_eq!(visible(&state, cx), (MILLIONS - 10, MILLIONS));
    cx.simulate_keystrokes("up pageup");
    frame(cx);
    assert_eq!(state.read_with(cx, |s, _| s.active()), Some(MILLIONS - 11));
    assert_eq!(visible(&state, cx), (MILLIONS - 11, MILLIONS - 1));
    cx.simulate_keystrokes("home up");
    frame(cx);
    assert_eq!(visible(&state, cx), (0, 10));
}

/// O `f32` do GPUI anda de 32 em 32 px perto do fim de dez milhões de linhas.
#[gpui::test]
fn a_pixel_is_a_pixel_at_the_end(cx: &mut TestAppContext) {
    let (state, log, cx) = open(MILLIONS, cx);
    state.update(cx, |state, cx| state.scroll_to_row(MILLIONS - 1, cx));
    frame(cx);
    assert_eq!(visible(&state, cx), (MILLIONS - 10, MILLIONS));
    for step in 1..=35 {
        wheel(cx, pixels(1.));
        assert_eq!(visible(&state, cx).0, MILLIONS - 11, "{step} px");
    }
    wheel(cx, pixels(1.));
    assert_eq!(visible(&state, cx).0, MILLIONS - 12);
    // A linha clicada é a que está debaixo do ponteiro: 1 px da de cima.
    click(cx, point(px(300.), px(40.5)), 1, false);
    assert_eq!(log.active.borrow().last(), Some(&(MILLIONS - 12)));
}

#[gpui::test]
fn the_text_is_asked_once(cx: &mut TestAppContext) {
    let (state, log, cx) = open(MILLIONS, cx);
    log.asked.borrow_mut().clear();
    state.update(cx, |state, cx| state.reload(cx));
    frame(cx);
    assert_eq!(*log.asked.borrow(), (0..10).collect::<Vec<_>>());
    log.asked.borrow_mut().clear();
    // Redesenhar, passar o ponteiro e marcar não pedem nada de novo.
    cx.update(|window, _| window.refresh());
    frame(cx);
    click(cx, row(4), 1, false);
    assert!(log.asked.borrow().is_empty());
    // Uma linha a mais entra: só ela.
    wheel(cx, pixels(-35.));
    assert_eq!(*log.asked.borrow(), [10]);
    assert_eq!(log.visible.borrow().last(), Some(&(1, 11)));
    log.asked.borrow_mut().clear();
    // A que saiu foi esquecida.
    wheel(cx, pixels(35.));
    assert_eq!(*log.asked.borrow(), [0]);
    log.asked.borrow_mut().clear();
    state.update(cx, |state, cx| state.reload_rows(500..600, cx));
    frame(cx);
    assert!(log.asked.borrow().is_empty());
    state.update(cx, |state, cx| state.reload_rows(3..4, cx));
    frame(cx);
    assert_eq!(log.asked.borrow().len(), 10);
}

#[gpui::test]
fn the_wheel_glides_like_the_browser(cx: &mut TestAppContext) {
    let (state, _, cx) = open(MILLIONS, cx);
    wheel(cx, ScrollDelta::Lines(point(0., -3.)));
    assert_eq!(visible(&state, cx).0, 0);
    for _ in 0..20 {
        frame(cx);
    }
    // 100 px por clique: duas linhas e 30 px da terceira.
    assert_eq!(visible(&state, cx), (2, 13));
    // Contra o começo, para nele.
    wheel(cx, ScrollDelta::Lines(point(0., 9.)));
    for _ in 0..20 {
        frame(cx);
    }
    assert_eq!(visible(&state, cx), (0, 10));
}

#[gpui::test]
fn checks_are_ranges(cx: &mut TestAppContext) {
    let (state, log, cx) = open(MILLIONS, cx);
    let at = |n: usize| point(px(18.), row(n).y);
    let checked = |cx: &VisualTestContext| state.read_with(cx, |s, _| s.checked().clone());
    click(cx, at(1), 1, false);
    click(cx, at(6), 1, true);
    assert_eq!(checked(cx).iter().collect::<Vec<_>>(), [1, 2, 3, 4, 5, 6]);
    // A caixa não muda a linha ativa; o Espaço marca a ativa.
    assert!(log.active.borrow().is_empty());
    click(cx, row(3), 1, false);
    cx.simulate_keystrokes("space");
    assert_eq!(checked(cx).ranges().len(), 2);
    assert_eq!(log.checks.get(), 3);
    cx.simulate_keystrokes(if cfg!(target_os = "macos") {
        "cmd-a"
    } else {
        "ctrl-a"
    });
    assert_eq!(checked(cx), RowSet::all(MILLIONS));
    // A do cabeçalho desmarca tudo, também pelo Espaço, que ali é dela.
    click(cx, point(px(18.), px(20.)), 1, false);
    assert!(checked(cx).is_empty());
    cx.update(|window, cx| window.focus_next(cx));
    cx.update(|window, cx| window.focus_prev(cx));
    frame(cx);
    press(cx, "space");
    assert_eq!(checked(cx), RowSet::all(MILLIONS));
    // O Enter não alterna um Checkbox.
    press(cx, "enter");
    assert_eq!(checked(cx), RowSet::all(MILLIONS));
}

/// Como no Explorador de Arquivos, com e sem as caixas.
#[gpui::test]
fn many_rows_are_selected_with_ctrl_and_shift(cx: &mut TestAppContext) {
    let (state, log, cx) = open_with(MILLIONS, cx, |table| {
        table
            .multi_select(true)
            .column(TableColumn::new("Row").width(100.))
            .column(TableColumn::new("Text"))
    });
    let rows =
        |cx: &VisualTestContext| state.read_with(cx, |s, _| s.checked().iter().collect::<Vec<_>>());
    let ctrl = |cx: &mut VisualTestContext, n: usize, clicks: usize| {
        let modifiers = cx.update(|_, cx| Modifiers::secondary_key(cx));
        cx.simulate_event(MouseDownEvent {
            button: MouseButton::Left,
            position: row(n),
            modifiers,
            click_count: clicks,
            ..Default::default()
        });
        frame(cx);
    };
    click(cx, row(1), 1, false);
    assert_eq!(rows(cx), [1]);
    ctrl(cx, 4, 1);
    ctrl(cx, 6, 1);
    assert_eq!(rows(cx), [1, 4, 6]);
    ctrl(cx, 4, 1);
    assert_eq!(rows(cx), [1, 6]);
    // Desde a última em que se clicou, e sem as outras.
    click(cx, row(2), 1, true);
    assert_eq!(rows(cx), [2, 3, 4]);
    click(cx, row(5), 1, true);
    assert_eq!(rows(cx), [4, 5]);
    cx.simulate_keystrokes("shift-down shift-down");
    assert_eq!(rows(cx), [4, 5, 6, 7]);
    cx.simulate_keystrokes("shift-up");
    assert_eq!(rows(cx), [4, 5, 6]);
    cx.simulate_keystrokes("down");
    assert_eq!(rows(cx), [7]);
    // O mesmo clique de novo não muda nada, e não avisa.
    let told = log.checks.get();
    click(cx, row(7), 1, false);
    assert_eq!(log.checks.get(), told);
    // Dois cliques com Ctrl não abrem; sem ele, sim.
    ctrl(cx, 8, 2);
    assert!(log.opened.borrow().is_empty());
    click(cx, row(2), 2, false);
    assert_eq!(*log.opened.borrow(), [2]);
    assert_eq!(rows(cx), [2]);
    // Até o fim: um intervalo só.
    cx.simulate_keystrokes("shift-end");
    state.read_with(cx, |s, _| {
        assert_eq!(s.checked().ranges(), std::slice::from_ref(&(2..MILLIONS)))
    });
}

/// Sem a opção, um clique só ativa.
#[gpui::test]
fn a_click_alone_selects_nothing(cx: &mut TestAppContext) {
    let (state, _, cx) = open(MILLIONS, cx);
    click(cx, row(1), 1, false);
    click(cx, row(4), 1, true);
    cx.simulate_keystrokes("shift-down down");
    assert!(state.read_with(cx, |s, _| s.checked().is_empty()));
}

#[gpui::test]
fn another_length_drops_what_is_gone(cx: &mut TestAppContext) {
    let (state, _, cx) = open(MILLIONS, cx);
    state.update(cx, |state, cx| {
        state.set_checked(RowSet::all(MILLIONS), cx);
        state.set_active(Some(MILLIONS - 1), cx);
        state.scroll_to_row(MILLIONS - 1, cx);
    });
    frame(cx);
    state.update(cx, |state, cx| state.set_len(4, cx));
    frame(cx);
    assert_eq!(visible(&state, cx), (0, 4));
    state.read_with(cx, |state, _| {
        assert_eq!(state.active(), None);
        assert_eq!(state.checked(), &RowSet::all(4));
    });
    // Abaixo da última linha não há o que clicar.
    click(cx, row(7), 1, false);
    assert_eq!(state.read_with(cx, |s, _| s.active()), None);
    state.update(cx, |state, cx| state.set_len(0, cx));
    frame(cx);
    cx.simulate_keystrokes("down end space");
    frame(cx);
    assert_eq!(visible(&state, cx), (0, 0));
}

#[gpui::test]
fn pending_rows_are_asked_again_when_the_data_comes(cx: &mut TestAppContext) {
    let (state, log, cx) = open(20, cx);
    log.pending.set(true);
    state.update(cx, |state, cx| state.reload(cx));
    frame(cx);
    log.asked.borrow_mut().clear();
    log.pending.set(false);
    state.update(cx, |state, cx| state.reload_rows(0..20, cx));
    frame(cx);
    assert_eq!(*log.asked.borrow(), (0..10).collect::<Vec<_>>());
}

/// Quatro colunas de 200 px: 800 numa área de 586.
fn four(table: DataTable) -> DataTable {
    ["A", "B", "C", "D"]
        .into_iter()
        .fold(table, |table, title| {
            table.column(TableColumn::new(title).width(200.).sortable())
        })
}

/// No cabeçalho, a `x` da esquerda.
fn head(x: f32) -> Point<Pixels> {
    point(px(x), px(20.))
}

/// Uma tecla que desce e sobe: um botão só conta quando ela sobe.
fn press(cx: &mut VisualTestContext, key: &'static str) {
    cx.simulate_keystrokes(key);
    cx.simulate_event(KeyUpEvent {
        keystroke: Keystroke::parse(key).unwrap(),
    });
    frame(cx);
}

/// Aperta em `from`, anda até `to` aos poucos e solta.
fn drag(cx: &mut VisualTestContext, from: Point<Pixels>, to: Point<Pixels>) {
    let none = Modifiers::default();
    cx.simulate_mouse_move(from, None, none);
    cx.simulate_mouse_down(from, MouseButton::Left, none);
    frame(cx);
    for i in 1..=40 {
        let at = from + (to - from) * (i as f32 / 40.);
        cx.simulate_mouse_move(at, Some(MouseButton::Left), none);
        frame(cx);
    }
    cx.simulate_mouse_up(to, MouseButton::Left, none);
    for _ in 0..20 {
        frame(cx);
    }
}

#[gpui::test]
fn a_title_asks_for_an_order(cx: &mut TestAppContext) {
    let sorts = Rc::new(RefCell::new(Vec::new()));
    let (state, _, cx) = open_with(MILLIONS, cx, {
        let sorts = sorts.clone();
        move |table| {
            let sorts = sorts.clone();
            table
                .column(TableColumn::new("A").width(200.).sortable())
                .column(TableColumn::new("B").width(200.))
                .on_sort(move |sort, _, _| sorts.borrow_mut().push(sort))
        }
    });
    let by = |descending| {
        Some(TableSort {
            column: 0,
            descending,
        })
    };
    for _ in 0..3 {
        click(cx, head(50.), 1, false);
    }
    assert_eq!(*sorts.borrow(), [by(false), by(true), None]);
    // A outra coluna não ordena.
    click(cx, head(250.), 1, false);
    assert_eq!(sorts.borrow().len(), 3);
    // Pelo teclado: o Enter é do título em foco, não da linha ativa.
    click(cx, row(1), 1, false);
    // O Tab é do app; aqui, direto.
    cx.update(|window, cx| window.focus_next(cx));
    frame(cx);
    press(cx, "enter");
    assert_eq!(sorts.borrow().last(), Some(&by(false)));
    press(cx, "space");
    assert_eq!(sorts.borrow().last(), Some(&by(true)));
    assert_eq!(state.read_with(cx, |s, _| s.active()), Some(1));
}

#[gpui::test]
fn an_edge_changes_the_width(cx: &mut TestAppContext) {
    let saved = Rc::new(RefCell::new(Vec::<TableLayout>::new()));
    let (state, log, cx) = open_with(MILLIONS, cx, {
        let saved = saved.clone();
        move |table| {
            let saved = saved.clone();
            four(table)
                .resizable(true)
                .reorderable(true)
                .on_layout(move |layout, _, _| saved.borrow_mut().push(layout.clone()))
        }
    });
    let width = |cx: &VisualTestContext| state.read_with(cx, |s, _| s.layout().widths[0]);
    log.asked.borrow_mut().clear();
    drag(cx, head(200.), head(260.));
    assert_eq!(width(cx), Some(260.));
    // Um aviso só, no fim, sem ordenar nem mudar a coluna de lugar.
    assert_eq!(saved.borrow().len(), 1);
    state.read_with(cx, |state, _| {
        assert_eq!(state.sort(), None);
        assert_eq!(state.layout().order, [0, 1, 2, 3]);
    });
    // Os textos são os mesmos: nada é pedido de novo.
    assert!(log.asked.borrow().is_empty());
    // Até o mínimo, e nada além.
    drag(cx, head(260.), head(5.));
    assert_eq!(width(cx), Some(48.));
    // O clique duplo volta à largura da coluna.
    click(cx, head(48.), 1, false);
    click(cx, head(48.), 2, false);
    assert_eq!(width(cx), None);
    // Pelo teclado, num título em foco.
    click(cx, head(50.), 1, false);
    cx.simulate_keystrokes("shift-right shift-right shift-left");
    frame(cx);
    assert_eq!(width(cx), Some(210.));
}

#[gpui::test]
fn a_title_moves_its_column(cx: &mut TestAppContext) {
    let saved = Rc::new(Cell::new(0));
    let (state, log, cx) = open_with(MILLIONS, cx, {
        let saved = saved.clone();
        move |table| {
            let saved = saved.clone();
            four(table)
                .reorderable(true)
                .on_layout(move |_, _, _| saved.set(saved.get() + 1))
        }
    });
    let order = |cx: &VisualTestContext| state.read_with(cx, |s, _| s.layout().order.clone());
    log.asked.borrow_mut().clear();
    drag(cx, head(50.), head(270.));
    assert_eq!(order(cx), [1, 0, 2, 3]);
    assert_eq!(saved.get(), 1);
    assert!(log.asked.borrow().is_empty());
    // Arrastar não é clicar.
    assert_eq!(state.read_with(cx, |s, _| s.sort()), None);
    // O clique ainda ordena a que está embaixo dele agora.
    click(cx, head(50.), 1, false);
    assert_eq!(
        state.read_with(cx, |s, _| s.sort()).map(|s| s.column),
        Some(1)
    );
    // Esc no meio do caminho: tudo volta.
    let none = Modifiers::default();
    cx.simulate_mouse_down(head(50.), MouseButton::Left, none);
    for x in [60., 120., 200., 270.] {
        cx.simulate_mouse_move(head(x), Some(MouseButton::Left), none);
        frame(cx);
    }
    assert_eq!(order(cx), [0, 1, 2, 3]);
    cx.simulate_keystrokes("escape");
    cx.simulate_mouse_up(head(270.), MouseButton::Left, none);
    for _ in 0..20 {
        frame(cx);
    }
    assert_eq!(order(cx), [1, 0, 2, 3]);
    assert_eq!(saved.get(), 1);
}

#[gpui::test]
fn columns_that_do_not_fit_scroll(cx: &mut TestAppContext) {
    let (state, _, cx) = open_with(MILLIONS, cx, |table| four(table).scroll_x(true));
    // A barra de baixo tira 14 px: a última linha para antes dela.
    state.update(cx, |state, cx| state.scroll_to_row(MILLIONS - 1, cx));
    frame(cx);
    assert_eq!(visible(&state, cx), (MILLIONS - 10, MILLIONS));
    let sorted = |cx: &VisualTestContext| state.read_with(cx, |s, _| s.sort()).map(|s| s.column);
    // A 500 px está a terceira; rolada até o fim (214 px), a quarta.
    click(cx, head(500.), 1, false);
    assert_eq!(sorted(cx), Some(2));
    wheel(cx, ScrollDelta::Pixels(point(px(-1000.), px(0.))));
    click(cx, head(500.), 1, false);
    assert_eq!(sorted(cx), Some(3));
    // Shift deita a roda de um mouse comum; de volta ao começo.
    cx.simulate_event(ScrollEvent {
        position: row(3),
        delta: ScrollDelta::Lines(point(0., 9.)),
        modifiers: Modifiers {
            shift: true,
            ..Default::default()
        },
        ..Default::default()
    });
    for _ in 0..20 {
        frame(cx);
    }
    click(cx, head(500.), 1, false);
    assert_eq!(sorted(cx), Some(2));
    // As setas, 40 px por vez: 480 + 120 = 600, o começo da quarta.
    click(cx, row(1), 1, false);
    cx.simulate_keystrokes("right right right");
    frame(cx);
    click(cx, head(485.), 1, false);
    assert_eq!(sorted(cx), Some(3));
}

/// As linhas acabam 14 px antes da borda: 4 de folga, 6 da barra e 4 até ela.
#[gpui::test]
fn the_bar_has_room_on_both_sides(cx: &mut TestAppContext) {
    let (state, _, cx) = open(MILLIONS, cx);
    let active = |cx: &VisualTestContext| state.read_with(cx, |s, _| s.active());
    click(cx, point(px(588.), row(2).y), 1, false);
    assert_eq!(active(cx), None);
    click(cx, point(px(585.), row(2).y), 1, false);
    assert_eq!(active(cx), Some(2));
}

/// Sem as opções, o cabeçalho não responde a nada.
#[gpui::test]
fn everything_is_off_by_default(cx: &mut TestAppContext) {
    let (state, _, cx) = open_with(MILLIONS, cx, |table| {
        table
            .column(TableColumn::new("A").width(400.))
            .column(TableColumn::new("B").width(400.))
    });
    click(cx, head(50.), 1, false);
    drag(cx, head(400.), head(300.));
    drag(cx, head(50.), head(500.));
    wheel(cx, ScrollDelta::Pixels(point(px(-100.), px(0.))));
    cx.simulate_keystrokes("space ctrl-a");
    frame(cx);
    state.read_with(cx, |state, _| {
        assert_eq!(state.sort(), None);
        assert_eq!(state.layout().order, [0, 1]);
        assert_eq!(state.layout().widths, [None, None]);
        assert!(state.checked().is_empty());
    });
}

/// O leitor de tela recebe as linhas à vista, e só elas.
#[gpui::test]
fn a_screen_reader_hears_the_rows(cx: &mut TestAppContext) {
    let (state, _, cx) = open(MILLIONS, cx);
    let tree = |cx: &mut VisualTestContext| {
        cx.update(|window, _| window.refresh());
        frame(cx);
        cx.update(|window, _| window.debug_a11y_tree_json())
            .unwrap_or_default()
    };
    cx.simulate_accessibility_activation();
    let first = tree(cx);
    assert!(first.contains("Row: 0, Text: a text too long"), "{first}");
    assert!(first.contains("Row: 9, "));
    assert!(!first.contains("Row: 10, "));
    assert!(first.contains("ColumnHeader"));
    // A linha ativa é a que o leitor lê, com a marca dela.
    click(cx, row(2), 1, false);
    cx.simulate_keystrokes("space");
    let second = tree(cx);
    assert!(second.to_lowercase().contains("active"), "{second}");
    state.update(cx, |state, cx| state.scroll_to_row(MILLIONS - 1, cx));
    let last = tree(cx);
    assert!(last.contains("Row: 9999999, "));
    assert!(!last.contains("Row: 9, "));
}

/// O que vem de um arquivo do app pode ser de outra versão, ou estar errado.
#[gpui::test]
fn a_saved_layout_may_be_wrong(cx: &mut TestAppContext) {
    let (state, _, cx) = open_with(MILLIONS, cx, |table| four(table).resizable(true));
    let layout = |cx: &VisualTestContext| state.read_with(cx, |s, _| s.layout().clone());
    for (order, widths) in [
        (vec![0, 1, 2, 3], vec![]),
        (vec![0, 0, 9, 1], vec![None; 4]),
        (
            vec![3, 2, 1, 0],
            vec![Some(f32::NAN), Some(-9.), Some(f32::INFINITY), None],
        ),
    ] {
        state.update(cx, |state, cx| {
            state.set_layout(TableLayout { order, widths }, cx)
        });
        // Antes do quadro e depois dele.
        click(cx, head(400.), 1, false);
        click(cx, head(400.), 2, false);
        let mut order = layout(cx).order;
        order.sort_unstable();
        assert_eq!(order, [0, 1, 2, 3]);
        assert_eq!(layout(cx).widths.len(), 4);
    }
}

/// Duas tabelas de alturas diferentes mostram o mesmo estado.
#[gpui::test]
fn two_tables_share_a_state(cx: &mut TestAppContext) {
    cx.update(coss_gpui::init);
    let state = cx.new(|cx| DataTableState::new(MILLIONS, cx));
    struct Two(Entity<DataTableState>);
    impl Render for Two {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let table = |id: &'static str, height: f32| {
                DataTable::new(id, &self.0)
                    .row_height(height)
                    .column(TableColumn::new("A"))
                    .rows(|ix, row, _| row.push(ix.to_string()))
            };
            div()
                .size_full()
                .child(div().h(px(150.)).child(table("one", 35.)))
                .child(div().h(px(240.)).child(table("two", 70.)))
        }
    }
    let (_, cx) = cx.add_window_view({
        let state = state.clone();
        move |_, _| Two(state)
    });
    cx.simulate_resize(size(px(600.), px(390.)));
    frame(cx);
    for ix in [200, MILLIONS - 1, 0] {
        state.update(cx, |state, cx| state.scroll_to_row(ix, cx));
        frame(cx);
        frame(cx);
    }
    wheel(cx, pixels(-500.));
}

#[gpui::test]
fn the_rows_may_shrink_while_they_are_asked(cx: &mut TestAppContext) {
    cx.update(coss_gpui::init);
    let data = Rc::new(RefCell::new((0..50).collect::<Vec<usize>>()));
    let state = cx.new(|cx| DataTableState::new(50, cx));
    struct Shrinks(Entity<DataTableState>, Rc<RefCell<Vec<usize>>>);
    impl Render for Shrinks {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let (state, data) = (self.0.clone(), self.1.clone());
            DataTable::new("table", &self.0)
                .column(TableColumn::new("A"))
                .rows(move |ix, row, cx| {
                    row.push(data.borrow()[ix].to_string());
                    if data.borrow().len() > 1 {
                        data.borrow_mut().truncate(1);
                        state.update(cx, |state, cx| state.set_len(1, cx));
                    }
                })
        }
    }
    let (_, cx) = cx.add_window_view({
        let state = state.clone();
        move |_, _| Shrinks(state, data)
    });
    frame(cx);
    frame(cx);
    assert_eq!(visible(&state, cx), (0, 1));
}

#[gpui::test]
fn as_many_rows_as_there_can_be(cx: &mut TestAppContext) {
    let (state, _, cx) = open_with(usize::MAX, cx, |table| {
        table.selectable(true).column(TableColumn::new("A"))
    });
    click(cx, row(1), 1, false);
    cx.simulate_keystrokes("end pagedown down space ctrl-a");
    frame(cx);
    click(cx, row(3), 1, false);
    cx.simulate_keystrokes("pageup home");
    frame(cx);
    assert_eq!(state.read_with(cx, |s, _| s.active()), Some(0));
}

/// Um clique pode chegar antes do quadro que mostra a lista menor.
#[gpui::test]
fn a_click_on_a_row_that_is_gone(cx: &mut TestAppContext) {
    let (state, log, cx) = open(100, cx);
    let at = row(8);
    cx.simulate_mouse_move(at, None, Modifiers::default());
    cx.update(|window, cx| {
        // No mesmo passo: a janela ainda mostra as cem linhas.
        state.update(cx, |state, cx| state.set_len(3, cx));
        for clicks in [1, 2] {
            let event = MouseDownEvent {
                button: MouseButton::Left,
                position: at,
                click_count: clicks,
                ..Default::default()
            };
            window.dispatch_event(gpui::PlatformInput::MouseDown(event), cx);
        }
    });
    frame(cx);
    assert_eq!(state.read_with(cx, |s, _| s.active()), None);
    assert!(log.active.borrow().is_empty() && log.opened.borrow().is_empty());
}

/// A barra de baixo devolve a altura arredondada para `f32`: ela não pode mover
/// as linhas.
#[gpui::test]
fn the_bottom_bar_keeps_the_rows(cx: &mut TestAppContext) {
    let (state, _, cx) = open_with(MILLIONS, cx, |table| four(table).scroll_x(true));
    state.update(cx, |state, cx| state.scroll_to_row(MILLIONS - 1, cx));
    frame(cx);
    // 15 px antes do fim: em `f32`, já seria o fim.
    wheel(cx, pixels(15.));
    let before = visible(&state, cx);
    let bar = |x: f32| point(px(x), px(383.));
    drag(cx, bar(60.), bar(560.));
    assert_eq!(visible(&state, cx), before);
    wheel(cx, pixels(-14.));
    let near = visible(&state, cx);
    wheel(cx, pixels(-1.));
    // E a barra andou: a 500 px está a última coluna.
    click(cx, head(500.), 1, false);
    assert_eq!(
        state.read_with(cx, |s, _| s.sort()).map(|s| s.column),
        Some(3)
    );
    assert_eq!(near.1, MILLIONS);
}

#[gpui::test]
fn a_resize_can_be_given_up(cx: &mut TestAppContext) {
    let (on, saved) = (Rc::new(Cell::new(true)), Rc::new(Cell::new(0)));
    let (state, _, cx) = open_with(MILLIONS, cx, {
        let (on, saved) = (on.clone(), saved.clone());
        move |table| {
            let saved = saved.clone();
            four(table)
                .resizable(on.get())
                .on_layout(move |_, _, _| saved.set(saved.get() + 1))
        }
    });
    let width = |cx: &VisualTestContext| state.read_with(cx, |s, _| s.layout().widths[0]);
    let none = Modifiers::default();
    let grab = |cx: &mut VisualTestContext| {
        cx.simulate_mouse_move(head(200.), None, none);
        cx.simulate_mouse_down(head(200.), MouseButton::Left, none);
        frame(cx);
        cx.simulate_mouse_move(head(260.), Some(MouseButton::Left), none);
        frame(cx);
        assert_eq!(width(cx), Some(260.));
    };
    let finish = |cx: &mut VisualTestContext| {
        cx.simulate_mouse_move(head(300.), Some(MouseButton::Left), none);
        cx.simulate_mouse_up(head(300.), MouseButton::Left, none);
        frame(cx);
    };
    // Esc.
    grab(cx);
    cx.simulate_keystrokes("escape");
    finish(cx);
    assert_eq!(width(cx), None);
    // A opção desligada no meio.
    grab(cx);
    on.set(false);
    cx.update(|window, _| window.refresh());
    frame(cx);
    frame(cx);
    finish(cx);
    assert_eq!(width(cx), None);
    assert_eq!(saved.get(), 0);
    // Outro arranjo no meio.
    on.set(true);
    cx.update(|window, _| window.refresh());
    frame(cx);
    grab(cx);
    state.update(cx, |state, cx| state.set_layout(TableLayout::default(), cx));
    frame(cx);
    finish(cx);
    assert_eq!(width(cx), None);
}

/// Apertar e soltar a borda sem um quadro no meio a larga.
#[gpui::test]
fn a_click_between_two_frames_lets_the_border_go(cx: &mut TestAppContext) {
    let (state, _, cx) = open_with(MILLIONS, cx, |table| four(table).resizable(true));
    let none = Modifiers::default();
    cx.simulate_mouse_move(head(200.), None, none);
    cx.update(|window, cx| {
        window.dispatch_event(
            PlatformInput::MouseDown(MouseDownEvent {
                button: MouseButton::Left,
                position: head(200.),
                click_count: 1,
                ..Default::default()
            }),
            cx,
        );
        window.dispatch_event(
            PlatformInput::MouseUp(MouseUpEvent {
                button: MouseButton::Left,
                position: head(200.),
                click_count: 1,
                modifiers: none,
            }),
            cx,
        );
    });
    frame(cx);
    cx.simulate_mouse_move(head(260.), Some(MouseButton::Left), none);
    frame(cx);
    assert_eq!(state.read_with(cx, |s, _| s.layout().widths[0]), None);
}

/// Sem ordenar nem mudar de lugar, o título ainda recebe o foco.
#[gpui::test]
fn the_keyboard_resizes_any_column(cx: &mut TestAppContext) {
    for reorderable in [false, true] {
        let (state, _, cx) = open_with(MILLIONS, cx, move |table| {
            table
                .resizable(true)
                .reorderable(reorderable)
                .column(TableColumn::new("A").width(200.))
        });
        click(cx, row(1), 1, false);
        cx.update(|window, cx| window.focus_next(cx));
        frame(cx);
        cx.simulate_keystrokes("shift-right");
        frame(cx);
        let width = state.read_with(cx, |s, _| s.layout().widths[0]);
        assert_eq!(width, Some(210.), "reorderable: {reorderable}");
    }
}

#[gpui::test]
fn shift_turns_the_wheel_without_motion_too(cx: &mut TestAppContext) {
    let (state, _, cx) = open_with(MILLIONS, cx, |table| four(table).scroll_x(true));
    cx.update(|_, cx| {
        coss_gpui::kit::base::set_reduce_motion_preference(
            coss_gpui::kit::base::ReduceMotionPreference::Reduce,
            cx,
        )
    });
    cx.simulate_event(ScrollEvent {
        position: row(3),
        delta: ScrollDelta::Lines(point(0., -9.)),
        modifiers: Modifiers {
            shift: true,
            ..Default::default()
        },
        ..Default::default()
    });
    frame(cx);
    assert_eq!(visible(&state, cx).0, 0);
    click(cx, head(500.), 1, false);
    assert_eq!(
        state.read_with(cx, |s, _| s.sort()).map(|s| s.column),
        Some(3)
    );
}

#[gpui::test]
fn a_screen_reader_hears_no_hidden_title(cx: &mut TestAppContext) {
    let (state, _, cx) = open_with(MILLIONS, cx, |table| {
        table
            .header(false)
            .selectable(true)
            .column(TableColumn::new("Row"))
    });
    cx.simulate_accessibility_activation();
    cx.update(|window, _| window.refresh());
    frame(cx);
    frame(cx);
    let tree = cx
        .update(|window, _| window.debug_a11y_tree_json())
        .unwrap();
    assert!(!tree.contains("ColumnHeader"), "{tree}");
    assert!(tree.contains("Select row 1\""), "{tree}");
    assert!(state.read_with(cx, |s, _| s.checked().is_empty()));
}

/// Os tons vão de borda a borda da célula, e tudo o que diz o estado da linha
/// fica visível: o fundo por baixo, as linhas e a ativa por cima.
#[gpui::test]
fn a_tone_fills_the_cell_under_the_lines(cx: &mut TestAppContext) {
    let (state, _, cx) = open_with(5, cx, |table| {
        table
            .column_lines(true)
            .multi_select(true)
            .column(TableColumn::new("Player").width(100.))
            .columns((0..4).map(|n| TableColumn::new(n.to_string()).width(50.).text_center()))
            .rows(|ix, row, _| {
                row.push("Ada");
                // Uma linha sem tom, para comparar.
                if ix == 4 {
                    return;
                }
                row.push_toned("1", CellTone::Success);
                row.push_toned("½", CellTone::Neutral);
                row.push_toned("0", CellTone::Destructive);
                row.push_toned("Same player", CellTone::Void);
            })
    });
    click(cx, row(1), 1, false);
    cx.simulate_mouse_move(row(2), None, Modifiers::default());
    frame(cx);
    for dark in [false, true] {
        cx.update(|window, cx| {
            let theme = if dark {
                coss_gpui::Theme::dark()
            } else {
                coss_gpui::Theme::light()
            };
            cx.set_global(theme);
            window.refresh();
        });
        frame(cx);
        assert_eq!(state.read_with(cx, |state, _| state.active()), Some(1));
        let theme = cx.update(|_, cx| *cx.theme());
        let scale = cx.update(|window, _| window.scale_factor());
        let quads = cx.update(|window, _| window.painted_quads());
        let find = |x: f32, y: f32, width: f32, height: f32| -> Vec<usize> {
            let near = |a: gpui::ScaledPixels, b: f32| (a.as_f32() / scale - b).abs() < 0.01;
            (quads.iter().enumerate())
                .filter(|(_, quad)| {
                    let b = quad.bounds;
                    near(b.origin.x, x)
                        && near(b.origin.y, y)
                        && near(b.size.width, width)
                        && near(b.size.height, height)
                })
                .map(|(ix, _)| ix)
                .collect()
        };
        let wide = 600. - 14.;
        for n in 0..4 {
            let y = 40. + 35. * n as f32;
            let cells: Vec<usize> = (0..4)
                .map(|column| {
                    let found = find(100. + 50. * column as f32, y, 50., 35.);
                    assert_eq!(found.len(), 1, "linha {n}, coluna {column}");
                    found[0]
                })
                .collect();
            let colors = [0, 1, 2].map(|column| quads[cells[column]].background.as_solid());
            for (color, of) in (colors.iter()).zip([theme.success, theme.muted, theme.destructive])
            {
                let color = color.expect("uma cor lisa");
                assert_eq!((color.h, color.s, color.l), (of.h, of.s, of.l));
                // Translúcido: o hover e a seleção aparecem através dele.
                assert!(color.a > 0.03 && color.a < 0.2, "{color:?}");
            }
            assert_eq!(quads[cells[3]].background.as_solid(), None, "a hachura");
            let divider = find(0., y + 34., wide, 1.);
            assert_eq!(divider.len(), 1);
            assert!(divider[0] > cells[3], "a divisória fica por cima");
            let whole = find(0., y, wide, 35.);
            match n {
                // Selecionada e ativa: o fundo por baixo, o contorno por cima.
                1 => {
                    assert!(whole.len() > 2);
                    assert!(whole[0] < cells[0] && whole[1] > cells[3]);
                }
                2 => {
                    assert_eq!(whole.len(), 1, "o hover");
                    assert!(whole[0] < cells[0]);
                }
                _ => assert!(whole.is_empty()),
            }
            // As linhas entre as colunas vêm numa camada depois.
            for column in 0..4 {
                let line = find(99. + 50. * column as f32, 40., 1., 175.);
                assert_eq!(line.len(), 1);
                assert!(line[0] > cells[3]);
            }
        }
        assert!(find(100., 40. + 35. * 4., 50., 35.).is_empty());
    }
}

fn wide_table(table: DataTable, columns: usize) -> DataTable {
    table
        .scroll_x(true)
        .columns((0..columns).map(|n| {
            let column = TableColumn::new(format!("c{n}.")).width(50.);
            // Um só com gesto já faz o cabeçalho ser de elementos.
            if n == 0 { column.sortable() } else { column }
        }))
        .rows(move |_, row, _| {
            for _ in 0..columns {
                row.push_toned("1", CellTone::Success);
            }
        })
}

/// Milhares de colunas: só as à vista viram desenho, no começo, no meio e no
/// fim, e o cabeçalho também não monta todas.
#[gpui::test]
fn only_the_cells_in_view_are_drawn(cx: &mut TestAppContext) {
    let (_, _, cx) = open_with(100, cx, |table| wide_table(table, 5_000));
    cx.simulate_accessibility_activation();
    let mut last = None;
    for turn in 0..3 {
        cx.update(|window, _| window.refresh());
        frame(cx);
        let quads = cx.update(|window, _| window.painted_quads());
        let tones = (quads.iter())
            .filter(|quad| quad.bounds.size.width == quad.bounds.size.height * (50. / 35.))
            .count();
        // 12 ou 13 colunas em 10 ou 11 linhas.
        assert!((120..=143).contains(&tones), "{tones}");
        let tree = cx.update(|window, _| window.debug_a11y_tree_json());
        let titles = tree.unwrap().matches("\"ColumnHeader\"").count();
        assert!((12..=80).contains(&titles), "{titles}");
        assert_ne!(last.replace(turn), Some(turn));
        for _ in 0..40 {
            wheel(cx, ScrollDelta::Pixels(point(px(-4000.), px(0.))));
            frame(cx);
        }
    }
}

/// Com muitas colunas, a ordenável que está longe do começo ainda responde no
/// lugar em que aparece.
#[gpui::test]
fn a_title_far_to_the_side_still_sorts(cx: &mut TestAppContext) {
    let sorts = Rc::new(RefCell::new(Vec::new()));
    let (_, _, cx) = open_with(100, cx, {
        let sorts = sorts.clone();
        move |table| {
            let sorts = sorts.clone();
            table
                .scroll_x(true)
                .columns((0..1000).map(|n| {
                    TableColumn::new(n.to_string())
                        .width(50.)
                        .text_center()
                        .sortable()
                }))
                .on_sort(move |sort, _, _| sorts.borrow_mut().push(sort.unwrap().column))
        }
    });
    wheel(cx, ScrollDelta::Pixels(point(px(-25_000.), px(0.))));
    for _ in 0..40 {
        frame(cx);
    }
    click(cx, head(75.), 1, false);
    assert_eq!(*sorts.borrow(), [501]);
    // E o leitor de tela sabe qual coluna é.
    cx.simulate_accessibility_activation();
    cx.update(|window, _| window.refresh());
    frame(cx);
    let tree = cx.update(|window, _| window.debug_a11y_tree_json());
    let tree = tree.unwrap();
    let title = (tree.split("\"accesskit_id\""))
        .find(|node| node.contains("ColumnHeader") && node.contains("\"label\": \"501\""))
        .expect("o título da coluna 501");
    assert!(title.contains("\"column_index\": 501"), "{title}");
}

/// O texto de uma célula que não se aplica não aparece, mas é o nome dela.
#[gpui::test]
fn a_screen_reader_hears_the_name_of_a_void_cell(cx: &mut TestAppContext) {
    let (_, _, cx) = open_with(1, cx, |table| {
        table
            .columns(["a", "b", "c", "d"].map(TableColumn::new))
            .rows(|_, row, _| {
                row.push("Ada");
                row.push_toned("Same player", CellTone::Void);
                row.push_toned("", CellTone::Void);
                row.push_toned("1", CellTone::Success);
            })
    });
    cx.simulate_accessibility_activation();
    cx.update(|window, _| window.refresh());
    frame(cx);
    let tree = cx.update(|window, _| window.debug_a11y_tree_json());
    let tree = tree.unwrap();
    assert!(tree.contains("a: Ada, b: Same player, d: 1"), "{tree}");
}

/// Mil colunas ordenáveis de 50 px.
fn thousand(table: DataTable) -> DataTable {
    table.scroll_x(true).columns((0..1000).map(|n| {
        TableColumn::new(format!("c{n}."))
            .width(50.)
            .text_center()
            .sortable()
    }))
}

/// O título com o foco continua existindo longe da vista: a tecla é dele.
#[gpui::test]
fn a_focused_title_survives_the_scroll(cx: &mut TestAppContext) {
    let sorts = Rc::new(RefCell::new(Vec::new()));
    let (_, _, cx) = open_with(100, cx, {
        let sorts = sorts.clone();
        move |table| {
            let sorts = sorts.clone();
            thousand(table).on_sort(move |sort, _, _| sorts.borrow_mut().push(sort))
        }
    });
    click(cx, head(75.), 1, false);
    wheel(cx, ScrollDelta::Pixels(point(px(-20_000.), px(0.))));
    for _ in 0..40 {
        frame(cx);
    }
    press(cx, "enter");
    let columns: Vec<_> = (sorts.borrow().iter())
        .map(|sort| sort.map(|sort| (sort.column, sort.descending)))
        .collect();
    assert_eq!(columns, [Some((1, false)), Some((1, true))]);
}

/// O Tab anda por todos os títulos, e a tabela rola até cada um.
#[gpui::test]
fn tab_reaches_every_title_and_shows_it(cx: &mut TestAppContext) {
    let sorts = Rc::new(RefCell::new(Vec::new()));
    let (state, _, cx) = open_with(100, cx, {
        let sorts = sorts.clone();
        move |table| {
            let sorts = sorts.clone();
            thousand(table).on_sort(move |sort, _, _| {
                sorts.borrow_mut().push(sort.map(|sort| sort.column));
            })
        }
    });
    click(cx, head(25.), 1, false);
    for _ in 0..120 {
        // O que o Tab faz.
        cx.simulate_keystrokes("tab");
        cx.update(|window, cx| window.focus_next(cx));
        frame(cx);
        frame(cx);
    }
    press(cx, "enter");
    assert_eq!(*sorts.borrow(), [Some(0), Some(120)]);
    // À vista: um clique na borda direita da área cai nele.
    click(cx, head(600. - 14. - 25.), 1, false);
    assert_eq!(sorts.borrow().last(), Some(&Some(120)));
    let _ = state;
}

/// O que o leitor ouve de uma linha acompanha a ordem e os dados.
#[gpui::test]
fn the_spoken_row_follows_the_columns(cx: &mut TestAppContext) {
    let word = Rc::new(Cell::new("one"));
    let (state, _, cx) = open_with(1, cx, {
        let word = word.clone();
        move |table| {
            let word = word.clone();
            table
                .columns(["a", "b"].map(TableColumn::new))
                .rows(move |_, row, _| {
                    row.push(word.get());
                    row.push("two");
                })
        }
    });
    cx.simulate_accessibility_activation();
    let hears = |cx: &mut VisualTestContext, text: &str| {
        cx.update(|window, _| window.refresh());
        frame(cx);
        let tree = cx
            .update(|window, _| window.debug_a11y_tree_json())
            .unwrap();
        assert!(tree.contains(text), "{text}: {tree}");
    };
    hears(cx, "a: one, b: two");
    let layout = TableLayout {
        order: vec![1, 0],
        widths: Vec::new(),
    };
    state.update(cx, |state, cx| state.set_layout(layout, cx));
    hears(cx, "b: two, a: one");
    word.set("three");
    state.update(cx, |state, cx| state.reload(cx));
    hears(cx, "b: two, a: three");
}

/// As faixas em que o GPUI pinta os retângulos da cor `of`, em pixels do monitor:
/// (esquerda, direita, área somada, primeira na ordem de pintura).
fn covered(
    quads: &[gpui::Quad],
    y: std::ops::Range<f32>,
    of: coss_gpui::kit::Hsla,
) -> Option<(f32, f32, f32, usize)> {
    let mut seen: Option<(f32, f32, f32, usize)> = None;
    for (ix, quad) in quads.iter().enumerate() {
        if quad.background.as_solid() != Some(of) || !y.contains(&quad.bounds.origin.y.as_f32()) {
            continue;
        }
        let strip = quad.bounds.intersect(&quad.content_mask.bounds);
        let (wide, tall) = (strip.size.width.as_f32(), strip.size.height.as_f32());
        let from = strip.origin.x.as_f32();
        let now = seen.unwrap_or((f32::MAX, 0., 0., ix));
        seen = Some((
            now.0.min(from),
            now.1.max(from + wide),
            now.2 + wide * tall,
            now.3,
        ));
    }
    seen
}

/// Cada parte ocupa a proporção dela, sem vão, sobra nem sobreposição, em
/// qualquer escala, e por cima do fundo da linha.
#[gpui::test]
fn a_bar_is_split_in_proportion(cx: &mut TestAppContext) {
    use coss_gpui::kit::{Hsla, rgb};
    let colors: [Hsla; 3] = [0xff0000, 0x00ff00, 0x0000ff].map(|c| rgb(c).into());
    const LINES: usize = 7;
    let values = |ix: usize| match ix {
        0 => [50., 30., 20.],
        // Quantidades, e o que não é número.
        1 => [f32::NAN, 3., 1.],
        2 => [0., 0., 0.],
        3 => [-5., f32::INFINITY, 0.],
        // A soma não cabe num `f32`.
        4 => [f32::MAX, f32::MAX, 0.],
        5 => [33., 67., 0.],
        _ => [55., 45., 0.],
    };
    let (_, _, cx) = open_with(LINES, cx, move |table| {
        table
            .column(TableColumn::new("Bar").width(120.))
            .rows(move |ix, row, _| {
                let parts = values(ix).into_iter().zip(colors);
                row.push_split(
                    "bar",
                    parts.map(|(value, color)| BarPart::new(value, color)),
                );
            })
    });
    for scale in [1_f32, 1.25, 1.5, 1.75, 2., 2.25] {
        cx.simulate_scale_factor_change(scale);
        cx.simulate_mouse_move(row(0), None, Modifiers::default());
        frame(cx);
        let theme = cx.update(|_, cx| *cx.theme());
        let quads = cx.update(|window, _| window.painted_quads());
        let hover = coss_gpui::table::row_tint(&theme, theme.background, true, false).unwrap();
        let (left, right) = ((10. * scale).round(), (110. * scale).round());
        for line in 0..LINES {
            let top = 40. + 35. * line as f32;
            let y = top * scale..(top + 34.) * scale;
            let values = values(line).map(|v| if v.is_finite() { v.max(0.) as f64 } else { 0. });
            let total: f64 = values.iter().sum();
            let mut from = left;
            let mut sum = 0.;
            for (value, color) in values.into_iter().zip(colors) {
                let found = covered(&quads, y.clone(), color);
                if value == 0. {
                    assert_eq!(found, None, "{scale}, linha {line}");
                    continue;
                }
                sum += value;
                let to = left + ((right - left) as f64 * sum / total).round() as f32;
                let (a, b, area, first) = found.expect("a parte");
                assert_eq!((a, b), (from, to), "{scale}, linha {line}");
                let tall = (20. * scale).round();
                assert!(
                    (area - (to - from) * tall).abs() < 0.5,
                    "{scale}, {line}: {area}"
                );
                if line == 0 {
                    let under = covered(&quads, y.clone(), hover).expect("o hover").3;
                    assert!(under < first, "a barra fica por cima do fundo");
                }
                from = to;
            }
            assert_eq!(from, if total > 0. { right } else { left });
        }
    }
}

/// A barra de proporção enche até onde a parte diz, e só fica cheia em 1.
#[gpui::test]
fn a_share_fills_its_track(cx: &mut TestAppContext) {
    let shares = [0.25, 0., 1., 7., -1., f32::NAN, 0.995, 0.001];
    let (_, _, cx) = open_with(shares.len(), cx, move |table| {
        table
            .column(TableColumn::new("Share").width(120.).text_right())
            .rows(move |ix, row, _| row.push_share("12", shares[ix]))
    });
    for scale in [1_f32, 1.25, 1.5, 2.] {
        cx.simulate_scale_factor_change(scale);
        cx.update(|window, _| window.refresh());
        frame(cx);
        let theme = cx.update(|_, cx| *cx.theme());
        let quads = cx.update(|window, _| window.painted_quads());
        let left = (10. * scale).round();
        let wide = (110. * scale).round() - left;
        for (line, share) in shares.into_iter().enumerate() {
            let top = 40. + 35. * line as f32 + 1.;
            let y = top * scale..(top + 32.) * scale;
            let track = covered(&quads, y.clone(), theme.input);
            assert_eq!(track.is_some(), !share.is_nan(), "linha {line}");
            let full = covered(&quads, y, theme.primary);
            let expected = match share {
                share if share.is_nan() || share <= 0. => None,
                share if share >= 1. => Some(wide),
                share => Some((wide * share).round().clamp(1., wide - 1.)),
            };
            let found = full.map(|(from, to, area, _)| {
                assert_eq!(from, left);
                let tall = (4. * scale).round();
                assert!(
                    (area - (to - from) * tall).abs() < 0.5,
                    "{scale}, {line}: {area}"
                );
                to - from
            });
            assert_eq!(found, expected, "{scale}, linha {line}");
        }
    }
}

/// Numa linha baixa, o que não cabe some em vez de invadir a de cima.
#[gpui::test]
fn low_rows_keep_their_drawings_inside(cx: &mut TestAppContext) {
    use coss_gpui::kit::{Hsla, rgb};
    let red: Hsla = rgb(0xff0000).into();
    for height in [3., 6., 20., 21., 28.] {
        let (_, _, cx) = open_with(5, cx, move |table| {
            table
                .header(false)
                .row_height(height)
                .columns(["a", "b"].map(|name| TableColumn::new(name).width(120.)))
                .rows(move |_, row, _| {
                    row.push_split("bar", [BarPart::new(1., red).text("100%")]);
                    row.push_share("1", 0.5);
                })
        });
        let scale = cx.update(|window, _| window.scale_factor());
        let theme = cx.update(|_, cx| *cx.theme());
        let quads = cx.update(|window, _| window.painted_quads());
        let mut found = [0; 2];
        for quad in &quads {
            let color = quad.background.as_solid();
            let of = [red, theme.input].iter().position(|of| Some(*of) == color);
            let Some(of) = of else { continue };
            found[of] += 1;
            let top = quad.bounds.origin.y.as_f32() / scale;
            let bottom = top + quad.bounds.size.height.as_f32() / scale;
            let line = (top / height).floor() * height;
            assert!(bottom <= line + height, "{height}: {top}..{bottom}");
        }
        assert_eq!(found[0] > 0, height > 3., "{height}");
        assert_eq!(found[1] > 0, height >= 21., "{height}");
    }
}

/// Outra cor no tema pede as linhas de novo: as barras usam qualquer uma.
#[gpui::test]
fn another_theme_color_repaints_the_bars(cx: &mut TestAppContext) {
    let (_, _, cx) = open_with(3, cx, |table| {
        table
            .column(TableColumn::new("Bar").width(120.))
            .rows(|_, row, cx| row.push_split("bar", [BarPart::new(1., cx.theme().success)]))
    });
    let color = coss_gpui::kit::hsla(0.8, 1., 0.5, 1.);
    cx.update(|window, cx| {
        let mut theme = *cx.theme();
        theme.success = color;
        cx.set_global(theme);
        window.refresh();
    });
    frame(cx);
    let quads = cx.update(|window, _| window.painted_quads());
    for line in 0..3 {
        let y = (40. + 35. * line as f32) * 2.;
        let near = |of: coss_gpui::kit::Hsla| (of.h - color.h).abs() < 0.01;
        assert!(quads.iter().any(|quad| {
            (y..y + 68.).contains(&quad.bounds.origin.y.as_f32())
                && quad.background.as_solid().is_some_and(near)
        }));
    }
}

/// O leitor de tela ouve o que as barras dizem, na ordem das colunas.
#[gpui::test]
fn a_screen_reader_hears_the_bars(cx: &mut TestAppContext) {
    let (_, _, cx) = open_with(1, cx, |table| {
        table
            .columns(["a", "b", "c", "d", "e", "f"].map(TableColumn::new))
            .rows(|_, row, cx| {
                let color = cx.theme().success;
                let part = |text: &'static str| BarPart::new(1., color).text(text);
                row.push_share("1,234", 0.372);
                row.push_share("37%", 0.372);
                row.push_split("won 60%, lost 40%", [part("60%"), part("40%")]);
                row.push_split("", [part("60%"), part(""), part("40%")]);
                row.push_share("9", f32::NAN);
                row.push_share("10% off", 0.75);
                // Além das colunas: não existe.
                row.push_split("ghost", [part("1")]);
            })
    });
    cx.simulate_accessibility_activation();
    cx.update(|window, _| window.refresh());
    frame(cx);
    let tree = cx.update(|window, _| window.debug_a11y_tree_json());
    let tree = tree.unwrap();
    let said = "a: 1,234, 37%, b: 37%, c: won 60%, lost 40%, d: 60%, 40%, e: 9, f: 10% off, 75%";
    assert!(tree.contains(said) && !tree.contains("ghost"), "{tree}");
}

type Picked = Rc<RefCell<Vec<usize>>>;

/// Um menu com um item, que guarda a linha para a qual abriu.
fn picks(table: DataTable, picked: &Picked) -> DataTable {
    let picked = picked.clone();
    table.row_menu(move |row, menu| {
        let picked = picked.clone();
        menu.item(MenuItem::new("Pick").on_click(move |_, _| picked.borrow_mut().push(row)))
    })
}

fn right_click(cx: &mut VisualTestContext, at: Point<Pixels>) {
    cx.simulate_mouse_move(at, None, Modifiers::default());
    cx.simulate_mouse_down(at, MouseButton::Right, Modifiers::default());
    cx.simulate_mouse_up(at, MouseButton::Right, Modifiers::default());
    frame(cx);
    frame(cx);
}

/// Escolhe o item do menu, se ele está aberto, e fecha.
fn pick(cx: &mut VisualTestContext, picked: &Picked) -> Vec<usize> {
    cx.simulate_keystrokes("down enter");
    frame(cx);
    frame(cx);
    picked.take()
}

fn checked(state: &Entity<DataTableState>, cx: &VisualTestContext) -> Vec<usize> {
    state.read_with(cx, |state, _| {
        (0..state.len())
            .filter(|ix| state.checked().contains(*ix))
            .collect()
    })
}

#[gpui::test]
fn the_row_menu_selects_the_row_first(cx: &mut TestAppContext) {
    let picked = Picked::default();
    let log = picked.clone();
    let (state, seen, cx) = open_with(50, cx, move |table| {
        let table = table
            .selectable(true)
            .multi_select(true)
            .column(TableColumn::new("Row").width(100.));
        picks(table, &log)
    });
    right_click(cx, row(3));
    assert_eq!(checked(&state, cx), [3]);
    assert_eq!(*seen.active.borrow(), [3]);
    assert_eq!(pick(cx, &picked), [3]);
    // Entre as selecionadas, todas continuam, também pela caixa.
    click(cx, row(5), 1, true);
    assert_eq!(checked(&state, cx), [3, 4, 5]);
    let on_box = |n| point(px(18.), row(n).y);
    for at in [row(4), on_box(4)] {
        right_click(cx, at);
        assert_eq!(checked(&state, cx), [3, 4, 5]);
        assert_eq!(pick(cx, &picked), [4]);
    }
    right_click(cx, on_box(7));
    assert_eq!(checked(&state, cx), [7], "a caixa seleciona, não alterna");
    assert_eq!(pick(cx, &picked), [7]);
    // O foco volta à tabela, e as setas seguem dali.
    cx.simulate_keystrokes("down");
    frame(cx);
    assert_eq!(checked(&state, cx), [8]);
    // No cabeçalho e no espaço da barra, nada.
    for at in [point(px(60.), px(20.)), point(px(597.), row(2).y)] {
        right_click(cx, at);
        assert_eq!(checked(&state, cx), [8]);
        cx.simulate_keystrokes("enter");
        frame(cx);
        assert!(picked.take().is_empty());
    }
    assert_eq!(
        *seen.opened.borrow(),
        [8, 8],
        "os Enter foram para a tabela"
    );
}

#[gpui::test]
fn the_menu_key_opens_on_the_active_row(cx: &mut TestAppContext) {
    let picked = Picked::default();
    let log = picked.clone();
    let (state, _, cx) = open_with(MILLIONS, cx, move |table| {
        let table = table.multi_select(true).column(TableColumn::new("Row"));
        picks(table, &log)
    });
    cx.update(|window, cx| window.focus_next(cx));
    frame(cx);
    cx.simulate_keystrokes("shift-f10 enter");
    frame(cx);
    assert!(picked.take().is_empty(), "sem linha ativa");
    click(cx, row(2), 1, false);
    // Fora da vista, a linha volta a ela antes de o menu abrir.
    state.update(cx, |state, cx| state.scroll_to_row(MILLIONS - 1, cx));
    frame(cx);
    for key in ["menu", "shift-f10"] {
        cx.simulate_keystrokes(key);
        frame(cx);
        frame(cx);
        assert_eq!(visible(&state, cx).0, 2, "{key}");
        cx.simulate_keystrokes("enter");
        frame(cx);
        assert_eq!(picked.take(), [2], "{key}");
    }
}

/// Só com as caixas, as marcas são da pessoa: o menu não mexe nelas.
#[gpui::test]
fn without_multi_select_the_menu_keeps_the_checks(cx: &mut TestAppContext) {
    let picked = Picked::default();
    let log = picked.clone();
    let (state, _, cx) = open_with(50, cx, move |table| {
        picks(table.selectable(true).column(TableColumn::new("Row")), &log)
    });
    click(cx, point(px(18.), row(1).y), 1, false);
    right_click(cx, row(4));
    assert_eq!(checked(&state, cx), [1]);
    assert_eq!(state.read_with(cx, |s, _| s.active()), Some(4));
    assert_eq!(pick(cx, &picked), [4]);
}

/// Os dados mudam com o menu aberto: ele fecha, para não agir noutra linha. Os
/// que só chegam não o fecham.
#[gpui::test]
fn the_menu_closes_when_the_data_changes(cx: &mut TestAppContext) {
    let picked = Picked::default();
    let log = picked.clone();
    let (state, _, cx) = open_with(50, cx, move |table| {
        let table = table.column(TableColumn::new("Row"));
        let limit = log.clone();
        picks(table, &limit)
    });
    type Change = fn(&mut DataTableState, &mut Context<DataTableState>);
    let changes: [(Change, &[usize]); 4] = [
        (|state, cx| state.reload_rows(0..9, cx), &[6]),
        (|state, cx| state.reload(cx), &[]),
        (|state, cx| state.set_len(49, cx), &[]),
        (|state, cx| state.set_len(3, cx), &[]),
    ];
    for (ix, (change, found)) in changes.into_iter().enumerate() {
        right_click(cx, row(6));
        state.update(cx, change);
        frame(cx);
        frame(cx);
        assert_eq!(pick(cx, &picked), found, "{ix}");
    }
    right_click(cx, row(1));
    assert_eq!(pick(cx, &picked), [1]);
}

/// Dentro de outro menu de contexto, a linha abre o dela, e o título, o de fora.
#[gpui::test]
fn the_row_menu_wins_over_the_one_around(cx: &mut TestAppContext) {
    let (inner, outer) = (Picked::default(), Picked::default());
    cx.update(coss_gpui::init);
    let state = cx.new(|cx| DataTableState::new(50, cx));
    let (_, cx) = cx.add_window_view({
        let (inner, outer) = (inner.clone(), outer.clone());
        move |_, _| Around {
            state,
            inner,
            outer,
        }
    });
    cx.simulate_resize(size(px(600.), px(390.)));
    frame(cx);
    right_click(cx, row(2));
    assert_eq!(pick(cx, &inner), [2]);
    assert!(outer.take().is_empty());
    right_click(cx, point(px(60.), px(20.)));
    assert_eq!(pick(cx, &outer), [99]);
    assert!(inner.take().is_empty());
}

struct Around {
    state: Entity<DataTableState>,
    inner: Picked,
    outer: Picked,
}

impl Render for Around {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let table = DataTable::new("table", &self.state)
            .column(TableColumn::new("Row"))
            .rows(|ix, row, _| row.push(ix.to_string()));
        let outer = self.outer.clone();
        let content = div().h(px(390.)).child(picks(table, &self.inner));
        div().size_full().child(
            ContextMenu::new("around", content)
                .item(MenuItem::new("Out").on_click(move |_, _| outer.borrow_mut().push(99))),
        )
    }
}

/// Quem ouve a seleção muda a ordem: o menu já seria o de outra linha.
#[gpui::test]
fn a_change_while_selecting_opens_no_menu(cx: &mut TestAppContext) {
    let picked = Picked::default();
    let log = picked.clone();
    let shared: Rc<RefCell<Option<Entity<DataTableState>>>> = Rc::default();
    let table = shared.clone();
    let (state, _, cx) = open_with(50, cx, move |view| {
        let table = table.clone();
        let view = view
            .multi_select(true)
            .column(TableColumn::new("Row"))
            .on_check(move |_, _, cx| {
                if let Some(state) = &*table.borrow() {
                    state.update(cx, |state, cx| state.reload(cx));
                }
            });
        picks(view, &log)
    });
    shared.replace(Some(state));
    right_click(cx, row(4));
    assert!(pick(cx, &picked).is_empty());
    // Sem menu, a seta foi da tabela. Já selecionada, nada muda, e ele abre.
    right_click(cx, row(5));
    assert_eq!(pick(cx, &picked), [5]);
}
