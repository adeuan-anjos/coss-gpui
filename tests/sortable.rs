//! Arrastar e soltar (`dnd`) e a lista que se reordena (`SortableList`), com o
//! ponteiro e o teclado de verdade numa janela de teste.

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::Duration;

use coss_gpui::dnd::{CollisionPriority, Modifier, SortableGroups};
use coss_gpui::kit::{
    AnyElement, AppContext as _, Bounds, Context, Entity, InteractiveElement as _, IntoElement,
    Modifiers, MouseButton, ParentElement as _, Pixels, Point, Render, ScrollHandle,
    StatefulInteractiveElement as _, Styled as _, Window, div, point, px, size,
};
use coss_gpui::{
    Dnd, DndArea, DndId, MenuItem, SortableChange, SortableGroup, SortableList, SortableListState,
};
use gpui::{TestAppContext, VisualTestContext};

type Content = Box<dyn Fn(&mut Window, &mut Context<View>) -> AnyElement>;

struct View(Content);

impl Render for View {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div().size_full().child((self.0)(window, cx))
    }
}

fn open(
    cx: &mut TestAppContext,
    content: impl Fn(&mut Window, &mut Context<View>) -> AnyElement + 'static,
) -> &mut VisualTestContext {
    cx.update(coss_gpui::init);
    let executor = cx.executor();
    coss_gpui::clock::set_source(Some(Box::new(move || executor.now())));
    let (_, cx) = cx.add_window_view(move |_, _| View(Box::new(content)));
    cx.simulate_resize(size(px(400.), px(400.)));
    settle(cx);
    cx
}

fn frame(cx: &mut VisualTestContext) {
    cx.executor().advance_clock(Duration::from_millis(16));
    // Sem `refresh`: só o que pediu para ser desenhado de novo é.
    cx.update(|window, cx| window.draw(cx).clear(cx));
    cx.run_until_parked();
}

/// Mais que as animações de 250 ms.
fn settle(cx: &mut VisualTestContext) {
    for _ in 0..20 {
        frame(cx);
    }
}

fn press(cx: &mut VisualTestContext, at: Point<Pixels>) {
    cx.simulate_mouse_move(at, None, Modifiers::default());
    cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::default());
    frame(cx);
}

/// Anda até `to` em passos de 4 px, um por quadro.
fn go(cx: &mut VisualTestContext, from: Point<Pixels>, to: Point<Pixels>) {
    let by = to - from;
    let steps = (by.magnitude() / 4.).ceil().max(1.) as usize;
    for i in 1..=steps {
        let at = from + by * (i as f32 / steps as f32);
        cx.simulate_mouse_move(at, Some(MouseButton::Left), Modifiers::default());
        frame(cx);
    }
}

fn release(cx: &mut VisualTestContext, at: Point<Pixels>) {
    cx.simulate_mouse_up(at, MouseButton::Left, Modifiers::default());
    settle(cx);
}

/// Pega o item pela alça e leva o ponteiro ao centro de `to`.
fn drag(cx: &mut VisualTestContext, from: Point<Pixels>, to: Point<Pixels>) {
    press(cx, from);
    go(cx, from, to);
    release(cx, to);
}

struct List {
    state: Entity<SortableListState>,
    changes: Rc<RefCell<Vec<SortableChange>>>,
}

/// Uma lista em que cada linha tem a alça à esquerda e a altura pedida.
fn list(
    cx: &mut TestAppContext,
    state: SortableListState,
    height: impl Fn(&DndId) -> f32 + 'static,
) -> (List, &mut VisualTestContext) {
    let state = cx.new(|_| state);
    let changes = Rc::new(RefCell::new(Vec::new()));
    let height = Rc::new(height);
    let cx = open(cx, {
        let (state, changes) = (state.clone(), changes.clone());
        move |_, _| {
            let (changes, height) = (changes.clone(), height.clone());
            SortableList::new("list", &state, move |row, _, _| {
                div().w_full().h(px(height(row.id()))).child(row.handle())
            })
            .on_reorder(move |change, _, _| changes.borrow_mut().push(change.clone()))
            .into_any_element()
        }
    });
    (List { state, changes }, cx)
}

impl List {
    fn order(&self, cx: &VisualTestContext) -> Vec<(String, Vec<String>)> {
        self.state.read_with(cx, |state, _| {
            let name = |id: &DndId| id.to_string();
            state
                .groups()
                .iter()
                .map(|g| (name(g.id()), g.order().iter().map(name).collect()))
                .collect()
        })
    }

    fn group(&self, group: usize, cx: &VisualTestContext) -> String {
        self.order(cx)[group].1.join(" ")
    }

    fn row(&self, row: usize, cx: &VisualTestContext) -> Bounds<Pixels> {
        self.state.read_with(cx, |state, _| {
            state.list_state().bounds_for_item(row).expect("à vista")
        })
    }

    /// O meio da alça da linha (24 px, no canto do conteúdo).
    fn handle(&self, row: usize, cx: &VisualTestContext) -> Point<Pixels> {
        self.row(row, cx).origin + point(px(14. + 6.), px(3. + 12.))
    }
}

fn letters(ids: &str) -> Vec<DndId> {
    ids.split(' ')
        .map(|id| DndId::from(id.to_string()))
        .collect()
}

fn groups() -> SortableListState {
    SortableListState::new([
        SortableGroup::new("system", "System").items(letters("a b c d")),
        SortableGroup::new("mine", "Mine"),
    ])
}

fn item(id: &str, from: (&str, usize), to: (&str, usize)) -> SortableChange {
    let id_of = |id: &str| DndId::from(id.to_string());
    SortableChange::Item {
        id: id_of(id),
        from: (id_of(from.0), from.1),
        to: (id_of(to.0), to.1),
    }
}

#[gpui::test]
fn the_handle_reorders_a_list(cx: &mut TestAppContext) {
    let (list, cx) = list(cx, SortableListState::flat(letters("a b c d")), |_| 50.);
    let (from, to) = (list.handle(0, cx), list.handle(2, cx));
    drag(cx, from, to);
    assert_eq!(list.group(0, cx), "b c a d");
    let (from, to) = (list.handle(3, cx), list.handle(0, cx));
    drag(cx, from, to);
    assert_eq!(list.group(0, cx), "d b c a");
    assert_eq!(
        *list.changes.borrow(),
        [
            item("a", ("items", 0), ("items", 2)),
            item("d", ("items", 3), ("items", 0)),
        ]
    );
    let idle = list.state.read_with(cx, |s, _| s.dnd().is_dragging());
    assert!(!idle);
}

#[gpui::test]
fn the_body_does_not_drag_a_row_with_a_handle(cx: &mut TestAppContext) {
    let (list, cx) = list(cx, SortableListState::flat(letters("a b c")), |_| 50.);
    let from = list.row(0, cx).center();
    drag(cx, from, from + point(px(0.), px(120.)));
    assert_eq!(list.group(0, cx), "a b c");
}

#[gpui::test]
fn an_item_moves_into_an_empty_group_and_back(cx: &mut TestAppContext) {
    let (list, cx) = list(cx, groups(), |_| 40.);
    // 0 System, 1–4 itens, 5 Mine, 6 vazio.
    let (from, to) = (list.handle(2, cx), list.row(6, cx).center());
    drag(cx, from, to);
    assert_eq!(
        (list.group(0, cx), list.group(1, cx)),
        ("a c d".into(), "b".into())
    );
    // 0 System, 1–3, 4 Mine, 5 b.
    let (from, to) = (list.handle(5, cx), list.row(1, cx).center());
    drag(cx, from, to);
    assert_eq!(list.group(1, cx), "");
    assert_eq!(list.group(0, cx), "b a c d");
    assert_eq!(
        *list.changes.borrow(),
        [
            item("b", ("system", 1), ("mine", 0)),
            item("b", ("mine", 0), ("system", 0)),
        ]
    );
}

#[gpui::test]
fn a_group_moves_by_its_title(cx: &mut TestAppContext) {
    let (list, cx) = list(cx, groups(), |_| 40.);
    let from = list.row(5, cx).center();
    drag(cx, from, list_top(&list, cx));
    let order = list.order(cx);
    assert_eq!(order[0].0, "mine");
    assert_eq!(order[1].1.join(" "), "a b c d");
    assert_eq!(
        *list.changes.borrow(),
        [SortableChange::Group {
            id: "mine".into(),
            from: 1,
            to: 0
        }]
    );
}

fn list_top(list: &List, cx: &VisualTestContext) -> Point<Pixels> {
    let row = list.row(0, cx);
    point(row.center().x, row.top() + px(6.))
}

#[gpui::test]
fn a_click_on_the_title_still_toggles(cx: &mut TestAppContext) {
    let (list, cx) = list(cx, groups(), |_| 40.);
    let at = list.row(0, cx).origin + point(px(60.), px(16.));
    let closed = |list: &List, cx: &VisualTestContext| {
        list.state
            .read_with(cx, |s, _| s.groups()[0].is_collapsed())
    };
    cx.simulate_click(at, Modifiers::default());
    settle(cx);
    assert!(closed(&list, cx));
    cx.simulate_click(at, Modifiers::default());
    settle(cx);
    assert!(!closed(&list, cx));
    // Arrastar o título e soltar não conta como clique.
    let from = list.row(5, cx).center();
    press(cx, from);
    go(cx, from, from + point(px(0.), px(-20.)));
    release(cx, from);
    let open = list
        .state
        .read_with(cx, |s, _| s.groups()[1].is_collapsed());
    assert!(!open);
}

#[gpui::test]
fn hovering_a_closed_group_opens_it(cx: &mut TestAppContext) {
    let state = SortableListState::new([
        SortableGroup::new("system", "System").items(letters("a b")),
        SortableGroup::new("mine", "Mine")
            .items(letters("c"))
            .collapsed(true),
    ]);
    let (list, cx) = list(cx, state, |_| 40.);
    let (from, to) = (list.handle(1, cx), list.row(3, cx).center());
    press(cx, from);
    go(cx, from, to);
    assert_eq!(list.group(0, cx), "b a");
    for _ in 0..40 {
        frame(cx);
    }
    go(cx, to, to + point(px(0.), px(4.)));
    release(cx, to + point(px(0.), px(4.)));
    assert_eq!(
        (list.group(0, cx), list.group(1, cx)),
        ("b".into(), "a c".into())
    );
}

#[gpui::test]
fn escape_puts_everything_back(cx: &mut TestAppContext) {
    let (list, cx) = list(cx, groups(), |_| 40.);
    let before = list.order(cx);
    let (from, to) = (list.handle(1, cx), list.row(6, cx).center());
    press(cx, from);
    go(cx, from, to);
    assert_ne!(list.order(cx), before);
    cx.simulate_keystrokes("escape");
    settle(cx);
    assert_eq!(list.order(cx), before);
    release(cx, to);
    assert_eq!(list.order(cx), before);
    assert!(list.changes.borrow().is_empty());
}

#[gpui::test]
fn the_keyboard_picks_up_moves_and_drops(cx: &mut TestAppContext) {
    let (list, cx) = list(cx, groups(), |_| 40.);
    let focus = |cx: &mut VisualTestContext, at: Point<Pixels>| {
        cx.simulate_click(at, Modifiers::default());
        settle(cx);
    };
    let at = list.handle(1, cx);
    focus(cx, at);
    cx.simulate_keystrokes("space");
    frame(cx);
    // Duas setas antes de um quadro: as duas valem.
    cx.simulate_keystrokes("down down");
    settle(cx);
    assert_eq!(list.group(0, cx), "b c a d");
    cx.simulate_keystrokes("space");
    settle(cx);
    assert_eq!(
        *list.changes.borrow(),
        [item("a", ("system", 0), ("system", 2))]
    );

    // O foco segue o item: daí até o grupo vazio, e Esc desfaz.
    cx.simulate_keystrokes("enter");
    frame(cx);
    cx.simulate_keystrokes("down down");
    settle(cx);
    assert_eq!(
        (list.group(0, cx), list.group(1, cx)),
        ("b c d".into(), "a".into())
    );
    cx.simulate_keystrokes("up");
    settle(cx);
    assert_eq!(list.group(0, cx), "b c d a");
    cx.simulate_keystrokes("escape");
    settle(cx);
    assert_eq!(list.group(0, cx), "b c a d");
    assert_eq!(list.changes.borrow().len(), 1);
}

/// Alturas muito diferentes: atravessar a lista troca cada par uma vez só.
#[gpui::test]
fn neighbours_of_other_heights_do_not_flicker(cx: &mut TestAppContext) {
    let height = |id: &DndId| if id.to_string() == "b" { 180. } else { 36. };
    let (list, cx) = list(cx, SortableListState::flat(letters("a b c d")), height);
    let from = list.handle(0, cx);
    press(cx, from);
    let mut seen = vec![list.group(0, cx)];
    for y in 0..290 {
        let at = from + point(px(0.), px(y as f32));
        cx.simulate_mouse_move(at, Some(MouseButton::Left), Modifiers::default());
        frame(cx);
        let order = list.group(0, cx);
        if seen.last() != Some(&order) {
            seen.push(order);
        }
    }
    assert_eq!(seen, ["a b c d", "b a c d", "b c a d", "b c d a"]);
    for y in (0..290).rev() {
        let at = from + point(px(0.), px(y as f32));
        cx.simulate_mouse_move(at, Some(MouseButton::Left), Modifiers::default());
        frame(cx);
        let order = list.group(0, cx);
        if seen.last() != Some(&order) {
            seen.push(order);
        }
    }
    assert_eq!(seen[4..], ["b c a d", "b a c d", "a b c d"]);
}

#[gpui::test]
fn the_edge_scrolls_a_long_list(cx: &mut TestAppContext) {
    let ids = (0..10_000u64).map(DndId::from);
    let (list, cx) = list(cx, SortableListState::flat(ids), |_| 40.);
    let top = |list: &List, cx: &VisualTestContext| {
        list.state
            .read_with(cx, |s, _| s.list_state().logical_scroll_top().item_ix)
    };
    let from = list.handle(1, cx);
    let edge = point(from.x, px(392.));
    press(cx, from);
    go(cx, from, edge);
    for _ in 0..60 {
        frame(cx);
    }
    // Um segundo perto da borda, a até 1500 px por segundo.
    let reached = top(&list, cx);
    assert!((15..45).contains(&reached), "{reached}");
    release(cx, edge);
    let place = list.state.read_with(cx, |s, _| {
        s.items().iter().position(|id| *id == DndId::from(1u64))
    });
    assert!(place.is_some_and(|at| at > reached), "{place:?}");
    let stopped = top(&list, cx);
    settle(cx);
    assert_eq!(top(&list, cx), stopped);
}

/// Pegar um item já perto da borda não faz a lista sair andando.
#[gpui::test]
fn picking_up_at_the_edge_does_not_scroll(cx: &mut TestAppContext) {
    let ids = (0..100u64).map(DndId::from);
    let (list, cx) = list(cx, SortableListState::flat(ids), |_| 40.);
    let from = list.handle(7, cx);
    press(cx, from);
    go(cx, from, from + point(px(0.), px(-8.)));
    settle(cx);
    let top = list
        .state
        .read_with(cx, |s, _| s.list_state().logical_scroll_top());
    assert_eq!((top.item_ix, top.offset_in_item), (0, px(0.)));
}

/// Colunas com `Dnd::sortable` e contêineres, sem a lista pronta.
#[gpui::test]
fn a_board_moves_cards_between_columns(cx: &mut TestAppContext) {
    let dnd = Dnd::new();
    let groups = Rc::new(RefCell::new(SortableGroups::new([
        ("todo", letters("a b")),
        ("done", vec![]),
    ])));
    let clicks = Rc::new(RefCell::new(0));
    let cx = open(cx, {
        let (dnd, groups, clicks) = (dnd.clone(), groups.clone(), clicks.clone());
        move |_, cx| {
            let view = cx.entity();
            let (over, end) = (groups.clone(), groups.clone());
            let columns = groups.borrow().groups().to_vec();
            DndArea::new("board", &dnd)
                .on_over(move |event, _, cx| {
                    if over.borrow_mut().drag_over(event) {
                        view.update(cx, |_, cx| cx.notify());
                    }
                })
                .on_end(move |event, _, _| {
                    if event.canceled {
                        end.borrow_mut().cancel(event);
                    }
                })
                .child(div().flex().size_full().children(columns.into_iter().map(
                    |(column, cards)| {
                        dnd.droppable(column.clone())
                            .priority(CollisionPriority::Low)
                            .w(px(200.))
                            .h_full()
                            .children(cards.into_iter().enumerate().map(|(i, id)| {
                                let clicks = clicks.clone();
                                dnd.sortable(id, column.clone(), i).h(px(50.)).child(
                                    div()
                                        .id("card")
                                        .size_full()
                                        .on_click(move |_, _, _| *clicks.borrow_mut() += 1),
                                )
                            }))
                    },
                )))
                .into_any_element()
        }
    });
    let show = |groups: &Rc<RefCell<SortableGroups>>| {
        let names = |ids: &[DndId]| {
            let names: Vec<_> = ids.iter().map(ToString::to_string).collect();
            names.join(" ")
        };
        let groups = groups.borrow();
        (
            names(groups.items(&"todo".into())),
            names(groups.items(&"done".into())),
        )
    };
    let at = |x: f32, y: f32| point(px(x), px(y));
    drag(cx, at(100., 25.), at(300., 200.));
    assert_eq!(show(&groups), ("b".into(), "a".into()));
    drag(cx, at(100., 25.), at(300., 10.));
    assert_eq!(show(&groups).0, "");
    assert_eq!(*clicks.borrow(), 0);
    cx.simulate_click(at(300., 25.), Modifiers::default());
    assert_eq!(*clicks.borrow(), 1);

    // Menos de 5 px e solto depressa: um clique, não um arraste.
    press(cx, at(300., 25.));
    cx.simulate_mouse_move(at(303., 25.), Some(MouseButton::Left), Modifiers::default());
    assert!(!dnd.is_dragging());
    // Segurado por 200 ms, sai do lugar.
    for _ in 0..14 {
        frame(cx);
    }
    assert!(dnd.is_dragging());
    release(cx, at(303., 25.));
    assert!(!dnd.is_dragging());
}

/// Trocar os dados com o arraste em curso: ele continua, contado a partir do
/// lugar novo.
#[gpui::test]
fn new_data_during_a_drag_keeps_it(cx: &mut TestAppContext) {
    let (list, cx) = list(cx, SortableListState::flat(letters("a b c d")), |_| 50.);
    let (from, to) = (list.handle(0, cx), list.handle(2, cx));
    press(cx, from);
    go(cx, from, from + point(px(0.), px(10.)));
    let state = list.state.clone();
    state.update(cx, |s, cx| s.set_items(letters("x a b c d"), cx));
    settle(cx);
    go(cx, from, to);
    release(cx, to);
    let place = list.group(0, cx).find('a').unwrap() / 2;
    let changes = list.changes.borrow().clone();
    assert_eq!(changes, [item("a", ("items", 1), ("items", place))]);
}

#[gpui::test]
fn emptying_the_list_during_a_drag_ends_it(cx: &mut TestAppContext) {
    let (list, cx) = list(cx, SortableListState::flat(letters("a b c d")), |_| 50.);
    let (from, to) = (list.handle(0, cx), list.handle(2, cx));
    press(cx, from);
    let state = list.state.clone();
    // Sem deixar um quadro passar entre a troca e o movimento.
    cx.update(|_, cx| state.update(cx, |s, cx| s.set_items(letters("z"), cx)));
    go(cx, from, to);
    release(cx, to);
    assert_eq!(list.group(0, cx), "z");
    assert!(!list.state.read_with(cx, |s, _| s.dnd().is_dragging()));
    assert!(list.changes.borrow().is_empty());
}

#[gpui::test]
fn removing_a_closed_group_before_it_opens(cx: &mut TestAppContext) {
    let state = SortableListState::new([
        SortableGroup::new("system", "System").items(letters("a b")),
        SortableGroup::new("mine", "Mine")
            .items(letters("c"))
            .collapsed(true),
    ]);
    let (list, cx) = list(cx, state, |_| 40.);
    let (from, to) = (list.handle(1, cx), list.row(3, cx).center());
    press(cx, from);
    go(cx, from, to);
    let state = list.state.clone();
    state.update(cx, |s, cx| {
        s.set_groups(
            [SortableGroup::new("system", "System").items(letters("a b"))],
            cx,
        );
    });
    for _ in 0..40 {
        frame(cx);
    }
    release(cx, to);
    assert_eq!(list.order(cx).len(), 1);
}

/// O app desiste do arraste de dentro da atualização da própria lista.
#[gpui::test]
fn the_app_cancels_inside_an_update(cx: &mut TestAppContext) {
    let (list, cx) = list(cx, SortableListState::flat(letters("a b c d")), |_| 50.);
    let (from, to) = (list.handle(0, cx), list.handle(2, cx));
    press(cx, from);
    go(cx, from, to);
    assert_eq!(list.group(0, cx), "b c a d");
    let state = list.state.clone();
    cx.update(|window, cx| state.update(cx, |s, cx| s.dnd().clone().cancel(window, cx)));
    settle(cx);
    assert_eq!(list.group(0, cx), "a b c d");
    release(cx, to);
    assert!(list.changes.borrow().is_empty());
}

/// A roda leva o item para fora da tela, e ele ainda entra onde se solta.
#[gpui::test]
fn the_wheel_scrolls_during_a_drag(cx: &mut TestAppContext) {
    let ids = (0..1_000u64).map(DndId::from);
    let (list, cx) = list(cx, SortableListState::flat(ids), |_| 40.);
    let from = list.handle(2, cx);
    let at = from + point(px(0.), px(40.));
    press(cx, from);
    go(cx, from, at);
    for _ in 0..10 {
        cx.simulate_event(gpui::ScrollEvent {
            position: at,
            delta: gpui::ScrollDelta::Pixels(point(px(0.), px(-900.))),
            ..Default::default()
        });
        frame(cx);
    }
    settle(cx);
    let top = list
        .state
        .read_with(cx, |s, _| s.list_state().logical_scroll_top().item_ix);
    // Cabem umas 8 linhas: o item saiu da tela faz tempo.
    assert!(top > 20, "{top}");
    release(cx, at);
    let place = list.state.read_with(cx, |s, _| {
        s.items().iter().position(|id| *id == DndId::from(2u64))
    });
    let near = place.is_some_and(|place| (top..top + 6).contains(&place));
    assert!(near, "{place:?}, topo {top}");
}

/// O vizinho de baixo ainda não foi montado: a seta rola até ele.
#[gpui::test]
fn the_keyboard_goes_past_the_edge(cx: &mut TestAppContext) {
    let ids = (0..100u64).map(DndId::from);
    let (list, cx) = list(cx, SortableListState::flat(ids), |_| 40.);
    let at = list.handle(6, cx);
    cx.simulate_click(at, Modifiers::default());
    settle(cx);
    cx.simulate_keystrokes("space");
    frame(cx);
    // Soltar logo depois das setas espera por elas.
    cx.simulate_keystrokes(&["down"; 12].join(" "));
    cx.simulate_keystrokes("space");
    for _ in 0..6 {
        settle(cx);
    }
    let id = |n: u64| DndId::from(n);
    assert_eq!(
        *list.changes.borrow(),
        [SortableChange::Item {
            id: id(6),
            from: ("items".into(), 6),
            to: ("items".into(), 18),
        }]
    );
}

/// Dois alvos lado a lado, o arrastável à esquerda, e o que foi avisado.
struct Pad {
    dnd: Dnd,
    shown: Rc<Cell<bool>>,
    enabled: Rc<Cell<bool>>,
    log: Rc<RefCell<Vec<String>>>,
}

fn pad(cx: &mut TestAppContext) -> (Pad, &mut VisualTestContext) {
    let pad = Pad {
        dnd: Dnd::new(),
        shown: Rc::new(Cell::new(true)),
        enabled: Rc::new(Cell::new(true)),
        log: Rc::default(),
    };
    let cx = open(cx, {
        let (dnd, shown) = (pad.dnd.clone(), pad.shown.clone());
        let (enabled, log) = (pad.enabled.clone(), pad.log.clone());
        move |_, _| {
            if !shown.get() {
                return div().into_any_element();
            }
            let (log, seen, accepts) = (log.clone(), dnd.clone(), dnd.clone());
            DndArea::new("pad", &dnd)
                // Quem usa pode consultar o arraste de dentro dos limites.
                .modifiers([Modifier::custom(move |input| {
                    assert!(seen.source().is_some());
                    input.transform
                })])
                .on_end(move |event, _, _| {
                    let target = event.target.as_ref().map(|t| t.id.to_string());
                    let end = if event.canceled { "desistiu" } else { "soltou" };
                    log.borrow_mut()
                        .push(format!("{end} {}", target.unwrap_or_default()));
                })
                .child(
                    div()
                        .flex()
                        .size_full()
                        .child(
                            dnd.draggable("card")
                                .drag_disabled(!enabled.get())
                                .activation([])
                                .size(px(50.)),
                        )
                        .child(dnd.droppable("one").w(px(100.)).h_full())
                        .child(
                            dnd.droppable("two")
                                .accept_with(move |_| accepts.is_dragging())
                                .w(px(100.))
                                .h_full(),
                        ),
                )
                .into_any_element()
        }
    });
    (pad, cx)
}

fn hold(cx: &mut VisualTestContext, to: Point<Pixels>) {
    cx.simulate_mouse_move(to, Some(MouseButton::Left), Modifiers::default());
}

/// O cursor que a janela pede.
fn cursor(cx: &mut VisualTestContext) -> String {
    let state = cx.cx.update(|cx| cx.debug_state());
    state["windows"][0]["cursor_style"]
        .as_str()
        .unwrap_or("Arrow")
        .to_owned()
}

/// A mão aberta em cima do que se pega, a fechada em todo o arraste e a seta no
/// resto. Sem o fork, no Windows, a de link no lugar das duas.
#[gpui::test]
fn the_hand_shows_what_can_be_grabbed(cx: &mut TestAppContext) {
    // O arquivo também roda no crate do portão sem o fork.
    let (open, closed) = if cfg!(windows) && env!("CARGO_PKG_NAME") != "coss-gpui" {
        ("PointingHand", "PointingHand")
    } else {
        ("OpenHand", "ClosedHand")
    };
    let (pad, cx) = pad(cx);
    let (card, away) = (point(px(25.), px(25.)), point(px(200.), px(25.)));
    let point_at = |cx: &mut VisualTestContext, at| {
        cx.simulate_mouse_move(at, None, Modifiers::default());
        frame(cx);
        cursor(cx)
    };
    assert_eq!(point_at(cx, away), "Arrow");
    assert_eq!(point_at(cx, card), open);
    press(cx, card);
    hold(cx, away);
    frame(cx);
    assert_eq!(cursor(cx), closed);
    release(cx, away);
    assert_eq!(cursor(cx), "Arrow");
    pad.enabled.set(false);
    cx.update(|window, _| window.refresh());
    settle(cx);
    assert_eq!(point_at(cx, card), "Arrow");
}

/// Entrar em um alvo, passar ao outro e soltar, tudo entre dois quadros.
#[gpui::test]
fn a_quick_drop_lands_on_the_last_target(cx: &mut TestAppContext) {
    let (pad, cx) = pad(cx);
    let at = |x: f32| point(px(x), px(25.));
    press(cx, at(25.));
    cx.update(|window, cx| {
        for x in [100., 200.] {
            let event = gpui::MouseMoveEvent {
                position: at(x),
                pressed_button: Some(MouseButton::Left),
                modifiers: Modifiers::default(),
            };
            window.dispatch_event(gpui::PlatformInput::MouseMove(event), cx);
        }
        let event = gpui::MouseUpEvent {
            button: MouseButton::Left,
            position: at(200.),
            modifiers: Modifiers::default(),
            click_count: 1,
        };
        window.dispatch_event(gpui::PlatformInput::MouseUp(event), cx);
    });
    settle(cx);
    assert_eq!(*pad.log.borrow(), ["soltou two"]);
    assert!(!pad.dnd.is_dragging());
}

/// A área some no meio do arraste: ele acaba, e quem ouve fica sabendo.
#[gpui::test]
fn hiding_the_area_ends_the_drag(cx: &mut TestAppContext) {
    let (pad, cx) = pad(cx);
    let at = |x: f32| point(px(x), px(25.));
    press(cx, at(25.));
    hold(cx, at(100.));
    frame(cx);
    pad.shown.set(false);
    cx.update(|window, _| window.refresh());
    settle(cx);
    assert!(!pad.dnd.is_dragging());
    assert_eq!(pad.log.borrow().len(), 1);
    assert!(pad.log.borrow()[0].starts_with("desistiu"));
    // De volta à tela, tudo funciona de novo.
    pad.shown.set(true);
    cx.update(|window, _| window.refresh());
    settle(cx);
    drag(cx, at(25.), at(100.));
    assert_eq!(pad.log.borrow().last().unwrap(), "soltou one");
}

#[gpui::test]
fn disabling_the_item_ends_the_drag(cx: &mut TestAppContext) {
    let (pad, cx) = pad(cx);
    let at = |x: f32| point(px(x), px(25.));
    press(cx, at(25.));
    hold(cx, at(100.));
    frame(cx);
    pad.enabled.set(false);
    cx.update(|window, _| window.refresh());
    settle(cx);
    assert!(!pad.dnd.is_dragging());
    release(cx, at(100.));
    assert_eq!(*pad.log.borrow(), ["desistiu one"]);
}

/// Uma lista que saiu da tela é liberada: os ouvintes dela seguram o estado.
#[gpui::test]
fn a_closed_list_is_released(cx: &mut TestAppContext) {
    let state = cx.new(|_| SortableListState::flat(letters("a b c")));
    let weak = state.downgrade();
    let shown = Rc::new(RefCell::new(Some(state)));
    let cx = open(cx, {
        let shown = shown.clone();
        move |_, _| match &*shown.borrow() {
            Some(state) => {
                SortableList::new("list", state, |_, _, _| div().h(px(40.))).into_any_element()
            }
            None => div().into_any_element(),
        }
    });
    assert!(weak.upgrade().is_some());
    shown.take();
    cx.update(|window, _| window.refresh());
    settle(cx);
    assert!(weak.upgrade().is_none());
}

/// Uma grade presa à vertical não anda para o lado pelo teclado, e a rolagem
/// de outra área fica onde está.
#[gpui::test]
fn the_keyboard_respects_axis_and_other_areas(cx: &mut TestAppContext) {
    let dnd = Dnd::new();
    let other = ScrollHandle::new();
    let own = ScrollHandle::new();
    let overs = Rc::new(RefCell::new(Vec::new()));
    let cx = open(cx, {
        let (dnd, other, own, overs) = (dnd.clone(), other.clone(), own.clone(), overs.clone());
        move |_, _| {
            let overs = overs.clone();
            let cell = |i: usize| {
                dnd.sortable(("cell", i), "grid", i)
                    .activation([])
                    .size(px(100.))
            };
            DndArea::new("grid", &dnd)
                .modifiers([Modifier::VerticalAxis])
                .on_over(move |event, _, _| {
                    let target = event.target.as_ref().map(|t| t.id.to_string());
                    overs.borrow_mut().extend(target);
                })
                .child(
                    div()
                        .child(
                            dnd.scroll_area(
                                "own",
                                &own,
                                div()
                                    .id("own")
                                    .track_scroll(&own)
                                    .overflow_y_scroll()
                                    .w(px(200.))
                                    .h(px(200.))
                                    .flex()
                                    .flex_wrap()
                                    .children((0..4).map(cell)),
                            ),
                        )
                        .child(
                            dnd.scroll_area(
                                "other",
                                &other,
                                div()
                                    .id("other")
                                    .track_scroll(&other)
                                    .overflow_y_scroll()
                                    .w(px(200.))
                                    .h(px(100.))
                                    .child(div().h(px(500.))),
                            ),
                        ),
                )
                .into_any_element()
        }
    });
    let place = point(px(0.), px(-150.));
    other.set_offset(place);
    cx.update(|window, _| window.refresh());
    settle(cx);
    cx.simulate_click(point(px(50.), px(50.)), Modifiers::default());
    settle(cx);
    overs.borrow_mut().clear();
    cx.simulate_keystrokes("space");
    frame(cx);
    overs.borrow_mut().clear();
    cx.simulate_keystrokes("right");
    settle(cx);
    assert!(overs.borrow().is_empty(), "{:?}", overs.borrow());
    cx.simulate_keystrokes("down");
    settle(cx);
    assert_eq!(*overs.borrow(), ["cell-2"]);
    assert_eq!(other.offset(), place);
    cx.simulate_keystrokes("escape");
}

/// Um grupo e um item com o mesmo id (números de um banco de dados).
#[gpui::test]
fn a_group_and_an_item_share_an_id(cx: &mut TestAppContext) {
    let state = SortableListState::new([
        SortableGroup::new("a", "A").items(letters("a b c")),
        SortableGroup::new("b", "B"),
    ]);
    let (list, cx) = list(cx, state, |_| 40.);
    let (from, to) = (list.handle(1, cx), list.handle(3, cx));
    drag(cx, from, to);
    assert_eq!(list.group(0, cx), "b c a");
    let from = list.row(4, cx).center();
    drag(cx, from, list_top(&list, cx));
    assert_eq!(list.order(cx)[0].0, "b");
    let changes = list.changes.borrow();
    assert_eq!(changes[0], item("a", ("a", 0), ("a", 2)));
    let group = SortableChange::Group {
        id: "b".into(),
        from: 1,
        to: 0,
    };
    assert_eq!(changes[1], group);
}

/// O item sem cartão anda numa view que fica em cache.
#[gpui::test]
fn the_item_moves_inside_a_cached_view(cx: &mut TestAppContext) {
    struct Inner {
        dnd: Dnd,
        drawn: Rc<Cell<usize>>,
    }
    impl Render for Inner {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            self.drawn.set(self.drawn.get() + 1);
            div()
                .size_full()
                .child(self.dnd.draggable("card").activation([]).size(px(50.)))
        }
    }
    let (dnd, drawn) = (Dnd::new(), Rc::new(Cell::new(0)));
    let inner = cx.new(|_| Inner {
        dnd: dnd.clone(),
        drawn: drawn.clone(),
    });
    let cx = open(cx, move |_, _| {
        let style = gpui::StyleRefinement::default().size_full();
        DndArea::new("area", &dnd)
            .child(gpui::AnyView::from(inner.clone()).cached(style))
            .into_any_element()
    });
    let at = |x: f32| point(px(x), px(25.));
    press(cx, at(25.));
    let before = drawn.get();
    for x in [40., 60., 80.] {
        hold(cx, at(x));
        frame(cx);
    }
    assert!(drawn.get() >= before + 3, "{} {before}", drawn.get());
    release(cx, at(80.));
    // Parado, nada mais é desenhado.
    let before = drawn.get();
    settle(cx);
    assert_eq!(drawn.get(), before);
}

/// O menu do título: abre com o botão direito e pelo teclado, no grupo certo, e
/// deixa o clique e o arraste como estavam.
#[gpui::test]
fn a_group_title_has_its_menu(cx: &mut TestAppContext) {
    let state = cx.new(|_| groups());
    let picked = Rc::new(RefCell::new(Vec::new()));
    let changes = Rc::new(RefCell::new(Vec::new()));
    let cx = open(cx, {
        let (state, picked, changes) = (state.clone(), picked.clone(), changes.clone());
        move |_, _| {
            let (picked, changes) = (picked.clone(), changes.clone());
            SortableList::new("list", &state, |row, _, _| {
                div().w_full().h(px(40.)).child(row.handle())
            })
            .group_menu(move |group, menu| {
                let (picked, group) = (picked.clone(), group.to_string());
                menu.item(
                    MenuItem::new("Rename")
                        .on_click(move |_, _| picked.borrow_mut().push(group.clone())),
                )
            })
            .on_reorder(move |change: &SortableChange, _, _| {
                changes.borrow_mut().push(change.clone())
            })
            .into_any_element()
        }
    });
    let list = List { state, changes };
    let closed = |list: &List, cx: &VisualTestContext, group: usize| {
        list.state
            .read_with(cx, |s, _| s.groups()[group].is_collapsed())
    };
    // Com o botão direito; Enter escolhe o primeiro item.
    for (row, group) in [(0, "system"), (5, "mine")] {
        let at = list.row(row, cx).origin + point(px(60.), px(16.));
        cx.simulate_mouse_move(at, None, Modifiers::default());
        cx.simulate_mouse_down(at, MouseButton::Right, Modifiers::default());
        cx.simulate_mouse_up(at, MouseButton::Right, Modifiers::default());
        settle(cx);
        cx.simulate_keystrokes("down enter");
        settle(cx);
        assert_eq!(picked.take(), [group]);
    }
    assert!(!closed(&list, cx, 0) && !closed(&list, cx, 1));
    // O clique fecha e abre, e deixa o foco no título.
    let title = list.row(0, cx).origin + point(px(60.), px(16.));
    for shut in [true, false] {
        cx.simulate_click(title, Modifiers::default());
        settle(cx);
        assert_eq!(closed(&list, cx, 0), shut);
    }
    for key in ["menu", "shift-f10"] {
        cx.simulate_keystrokes(key);
        settle(cx);
        cx.simulate_keystrokes("enter");
        settle(cx);
        assert_eq!(picked.take(), ["system"], "{key}");
    }
    assert!(!closed(&list, cx, 0), "o Enter do menu não chega ao título");
    // Um item de lista não tem o menu do título.
    let row = list.row(2, cx).center();
    cx.simulate_mouse_down(row, MouseButton::Right, Modifiers::default());
    cx.simulate_mouse_up(row, MouseButton::Right, Modifiers::default());
    settle(cx);
    cx.simulate_keystrokes("down enter");
    settle(cx);
    assert!(picked.borrow().is_empty());
    cx.simulate_keystrokes("escape");
    settle(cx);
    let from = list.row(5, cx).center();
    drag(cx, from, list_top(&list, cx));
    assert_eq!(list.order(cx)[0].0, "mine");
}
