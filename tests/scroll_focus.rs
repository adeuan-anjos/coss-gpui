//! A `ScrollArea` anda até o controle que o Tab alcança, em qualquer forma dela, e fica
//! parada quando o foco vem do clique ou o controle já está à vista.

use std::time::Duration;

use coss_gpui::kit::{
    Context, IntoElement, ListAlignment, ListState, ParentElement as _, Render, ScrollHandle,
    Styled as _, Window, base::Root, div, px, size,
};
use coss_gpui::{Button, ScrollArea};
use gpui::{TestAppContext, VisualTestContext};

const ROWS: usize = 30;

struct View {
    handle: ScrollHandle,
    list: Option<ListState>,
}

fn row(ix: usize) -> impl IntoElement {
    let button = Button::new(("row", ix)).label(format!("Row {ix}"));
    div()
        .h(px(38.))
        .flex()
        .items_center()
        .child(coss_gpui::probe::wrap(
            button,
            move || format!("row-{ix}"),
            "row",
            None,
            true,
        ))
}

impl Render for View {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let area = ScrollArea::new("area");
        match &self.list {
            Some(list) => area.variable_list(list, |ix, _, _| row(ix).into_any_element()),
            None => area
                .track_scroll(&self.handle)
                .vertical(true)
                .children((0..ROWS).map(row)),
        }
    }
}

fn frame(cx: &mut VisualTestContext) {
    cx.executor().advance_clock(Duration::from_millis(16));
    coss_gpui::probe::clear();
    cx.update(|window, cx| {
        window.refresh();
        window.draw(cx).clear(cx)
    });
    cx.run_until_parked();
}

fn open(cx: &mut TestAppContext, list: bool) -> (ScrollHandle, &mut VisualTestContext) {
    cx.update(coss_gpui::init);
    let executor = cx.executor();
    coss_gpui::clock::set_source(Some(Box::new(move || executor.now())));
    coss_gpui::probe::enable();
    let handle = ScrollHandle::new();
    let kept = handle.clone();
    let list = list.then(|| ListState::new(ROWS, ListAlignment::Top, px(200.)));
    let (view, cx) = cx.add_window_view(move |_, _| View { handle: kept, list });
    cx.update(|window, cx| window.replace_root(cx, |window, cx| Root::new(view, window, cx)));
    cx.simulate_resize(size(px(300.), px(300.)));
    for _ in 0..3 {
        frame(cx);
    }
    (handle, cx)
}

/// As linhas inteiras à vista, com o anel de foco.
fn in_view(ix: usize) -> bool {
    coss_gpui::probe::parts()
        .into_iter()
        .find(|part| part.key == format!("row-{ix}"))
        .is_some_and(|part| part.bounds.top() >= px(3.) && part.bounds.bottom() <= px(297.))
}

fn walk(cx: &mut VisualTestContext) {
    // A área é a primeira parada.
    cx.simulate_keystrokes("tab");
    frame(cx);
    for ix in 0..ROWS {
        cx.simulate_keystrokes("tab");
        frame(cx);
        frame(cx);
        assert!(in_view(ix), "tab até {ix}");
    }
    for ix in (0..ROWS - 1).rev() {
        cx.simulate_keystrokes("shift-tab");
        frame(cx);
        frame(cx);
        assert!(in_view(ix), "shift-tab até {ix}");
    }
}

#[gpui::test]
fn the_area_follows_the_tab(cx: &mut TestAppContext) {
    let (handle, cx) = open(cx, false);
    let start = handle.offset();
    cx.simulate_keystrokes("tab");
    frame(cx);
    cx.simulate_keystrokes("tab");
    frame(cx);
    assert_eq!(handle.offset(), start, "a primeira já estava à vista");
    cx.update(|window, cx| window.blur(cx));
    walk(cx);
}

/// Só as linhas à vista existem: a de um pedaço na borda vem inteira, e traz a ponta da
/// seguinte.
#[gpui::test]
fn so_does_the_virtual_list(cx: &mut TestAppContext) {
    let (_, cx) = open(cx, true);
    walk(cx);
}
