//! A conversa que segue o fim, e a linha aberta que volta à tela.

use std::cell::Cell;
use std::rc::Rc;
use std::time::Duration;

use coss_gpui::kit::{
    Context, IntoElement, ListOffset, ParentElement as _, Pixels, Render, ScrollDelta, ScrollEvent,
    Styled as _, Window, div, point, px, size,
};
use coss_gpui::{ChatConversation, ChatScroll, Collapsible, TraceCollapsible, TraceLine};
use gpui::{TestAppContext, VisualTestContext};

struct View {
    scroll: Option<ChatScroll>,
    virtualized: bool,
    release: bool,
    /// A altura da última linha, que é a que cresce.
    last: Rc<Cell<f32>>,
    /// As linhas da lista têm algo aberto.
    open: bool,
}

const ROWS: usize = 40;

impl Render for View {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let scroll = if self.virtualized {
            let scroll = ChatScroll::virtualized("scroll", window, cx);
            if let Some(list) = scroll.list_state().filter(|list| list.item_count() == 0) {
                list.splice(0..0, ROWS);
            }
            scroll
        } else {
            ChatScroll::new("scroll", window, cx)
        }
        .release_on_scroll_up(self.release);
        self.scroll = Some(scroll.clone());
        let last = self.last.get();
        let open = self.open;
        let row = move |ix: usize| {
            let tall = if ix + 1 == ROWS { last } else { 40. };
            if !open {
                return div().h(px(tall)).into_any_element();
            }
            div()
                .child(
                    TraceCollapsible::new(("trace", ix), TraceLine::new(("line", ix), "Ran"))
                        .default_open(true)
                        .lazy(|_, _| div().h(px(300.))),
                )
                .child(
                    Collapsible::new(("plain", ix))
                        .default_open(true)
                        .content(|state, _, _| state.panel().child(div().h(px(100.)))),
                )
                .into_any_element()
        };
        let conversation = ChatConversation::new("chat", &scroll, "Chat", "Latest");
        div()
            .size_full()
            .flex()
            .flex_col()
            .child(if self.virtualized {
                conversation.rows(move |ix, _, _| row(ix))
            } else {
                conversation.children((0..ROWS).map(row))
            })
    }
}

fn open(
    cx: &mut TestAppContext,
    virtualized: bool,
    release: bool,
    opened: bool,
) -> (gpui::Entity<View>, Rc<Cell<f32>>, &mut VisualTestContext) {
    cx.update(coss_gpui::init);
    let executor = cx.executor();
    coss_gpui::clock::set_source(Some(Box::new(move || executor.now())));
    let last = Rc::new(Cell::new(40.));
    let own = last.clone();
    let (view, cx) = cx.add_window_view(move |_, _| View {
        scroll: None,
        virtualized,
        release,
        last: own,
        open: opened,
    });
    cx.simulate_resize(size(px(500.), px(400.)));
    frames(cx, 6);
    (view, last, cx)
}

fn frames(cx: &mut VisualTestContext, count: usize) {
    for _ in 0..count {
        cx.executor().advance_clock(Duration::from_millis(16));
        cx.update(|window, cx| {
            window.simulate_next_frame(cx);
            window.refresh();
            window.draw(cx).clear(cx);
        });
        cx.run_until_parked();
    }
}

fn wheel(cx: &mut VisualTestContext, by: f32) {
    cx.simulate_event(ScrollEvent {
        position: point(px(200.), px(200.)),
        delta: ScrollDelta::Pixels(point(px(0.), px(by))),
        ..Default::default()
    });
    frames(cx, 2);
}

/// Quanto falta até o fim.
fn left(view: &gpui::Entity<View>, cx: &mut VisualTestContext) -> Pixels {
    view.read_with(cx, |view, _| {
        let scroll = view.scroll.as_ref().unwrap();
        match scroll.list_state() {
            Some(list) => {
                list.max_offset_for_scrollbar().y + list.scroll_px_offset_for_scrollbar().y
            }
            None => scroll.handle().max_offset().y + scroll.handle().offset().y,
        }
    })
}

fn follows(view: &gpui::Entity<View>, cx: &mut VisualTestContext) -> bool {
    view.read_with(cx, |view, _| view.scroll.as_ref().unwrap().at_bottom())
}

/// O agente escreve: a última linha cresce, de quadro em quadro.
fn grow(last: &Cell<f32>, cx: &mut VisualTestContext) {
    for _ in 0..4 {
        last.set(last.get() + 10.);
        frames(cx, 2);
    }
}

fn near_the_end(cx: &mut TestAppContext, virtualized: bool) {
    let (view, last, cx) = open(cx, virtualized, true, false);
    assert_eq!(left(&view, cx), px(0.));
    grow(&last, cx);
    assert_eq!(left(&view, cx), px(0.), "segue o fim");
    // Um passo para cima, bem dentro dos 64 px: o que chega não puxa de volta.
    wheel(cx, 6.);
    assert!(!follows(&view, cx));
    let before = left(&view, cx);
    assert_eq!(before, px(6.));
    grow(&last, cx);
    assert_eq!(left(&view, cx), before + px(40.), "ficou onde estava");
    // Descer até perto do fim volta a seguir.
    wheel(cx, -30.);
    assert!(follows(&view, cx));
    grow(&last, cx);
    assert_eq!(left(&view, cx), px(0.));
    // O texto que encolhe não é o leitor subindo.
    last.set(last.get() - 30.);
    frames(cx, 2);
    assert!(follows(&view, cx));
    grow(&last, cx);
    assert_eq!(left(&view, cx), px(0.));
}

#[gpui::test]
fn going_up_a_little_lets_go_of_the_end(cx: &mut TestAppContext) {
    near_the_end(cx, true);
}

#[gpui::test]
fn going_up_a_little_lets_go_of_the_end_without_a_list(cx: &mut TestAppContext) {
    near_the_end(cx, false);
}

/// Sem a opção vale a regra do coss: a menos de 64 px, o texto que chega traz de volta.
#[gpui::test]
fn by_default_the_end_pulls_within_64_px(cx: &mut TestAppContext) {
    let (view, last, cx) = open(cx, false, false, false);
    wheel(cx, 6.);
    assert!(follows(&view, cx));
    grow(&last, cx);
    assert_eq!(left(&view, cx), px(0.));
}

/// Uma linha aberta que volta à tela já tem a altura dela no primeiro quadro: nada pula.
#[gpui::test]
fn an_open_row_comes_back_at_its_height(cx: &mut TestAppContext) {
    let (view, _, cx) = open(cx, true, false, true);
    let list = view.read_with(cx, |view, _| {
        view.scroll.as_ref().unwrap().list_state().unwrap()
    });
    // Longe, para as de perto do fim saírem da tela e perderem o estado.
    list.scroll_to(ListOffset::default());
    frames(cx, 4);
    let height = list.item_top(1).unwrap();
    assert!(height > px(400.), "a linha está fechada: {height}");
    for ix in [20, 21, 30, 12] {
        list.scroll_to(ListOffset {
            item_ix: ix,
            offset_in_item: px(0.),
        });
        // Um quadro só.
        frames(cx, 1);
        let tall = list.item_top(ix + 1).unwrap() - list.item_top(ix).unwrap();
        assert_eq!(tall, height, "linha {ix}");
    }
}
