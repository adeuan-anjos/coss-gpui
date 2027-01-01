//! A rolagem suave da lista de alturas variáveis (correções 44 e 45 do
//! `gpui-anjos`, cujos testes internos não rodam a partir do pacote).

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::Duration;

use coss_gpui::ScrollArea;
use coss_gpui::kit::{
    Context, IntoElement, ListAlignment, ListOffset, ListState, ParentElement as _, Pixels, Render,
    ScrollDelta, ScrollEvent, Styled as _, Window, div, list, point, px, size,
};

struct View {
    list: ListState,
    heights: Rc<RefCell<Vec<f32>>>,
}

impl Render for View {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let heights = self.heights.clone();
        div().size_full().child(
            list(self.list.clone(), move |ix, _, _| {
                div()
                    .w_full()
                    .h(px(heights.borrow()[ix]))
                    .into_any_element()
            })
            .smooth_wheel_scroll()
            .size_full(),
        )
    }
}

fn frame(cx: &mut gpui::VisualTestContext) {
    cx.executor().advance_clock(Duration::from_millis(16));
    cx.update(|window, cx| {
        window.simulate_next_frame(cx);
        window.refresh();
        window.draw(cx).clear(cx);
    });
    cx.run_until_parked();
}

/// Quanto falta até o fim: não muda com linhas entrando acima.
fn to_end(list: &ListState) -> Pixels {
    list.max_offset_for_scrollbar().y + list.scroll_px_offset_for_scrollbar().y
}

/// Uma página antiga que entra no meio da animação não a interrompe: o giro
/// da roda anda os 100 px inteiros.
#[gpui::test]
fn rows_entering_above_do_not_stop_the_wheel(cx: &mut gpui::TestAppContext) {
    cx.update(coss_gpui::init);
    let list = ListState::new(60, ListAlignment::Bottom, px(100.));
    let heights = Rc::new(RefCell::new(vec![50.; 60]));
    let (_, cx) = cx.add_window_view({
        let (list, heights) = (list.clone(), heights.clone());
        move |_, _| View { list, heights }
    });
    cx.simulate_resize(size(px(400.), px(400.)));
    frame(cx);
    assert_eq!(to_end(&list), px(0.));

    cx.simulate_event(ScrollEvent {
        position: point(px(200.), px(200.)),
        delta: ScrollDelta::Lines(point(0., 3.)),
        ..Default::default()
    });
    for n in 0..60 {
        // Antes do primeiro quadro, no meio e perto do fim da animação.
        if [0, 4, 9].contains(&n) {
            let before = to_end(&list);
            heights.borrow_mut().splice(0..0, [50.; 30]);
            list.splice(0..0, 30);
            assert!((to_end(&list) - before).abs() < px(0.5));
        }
        frame(cx);
    }
    assert!(
        (to_end(&list) - px(100.)).abs() < px(0.5),
        "{:?}",
        to_end(&list)
    );
}

/// A linha cortada pelo alto cresce e encolhe para fora da tela, e a rolagem
/// em curso segue dali; sem o ajuste, ela empurra as de baixo.
#[gpui::test]
fn the_row_cut_by_the_top_edge_keeps_its_end(cx: &mut gpui::TestAppContext) {
    cx.update(coss_gpui::init);
    for anchored in [true, false] {
        let mut list = ListState::new(40, ListAlignment::Bottom, px(100.));
        if anchored {
            list = list.anchor_cut_item_end();
        }
        let heights = Rc::new(RefCell::new(vec![50.; 40]));
        let (_, cx) = cx.add_window_view({
            let (list, heights) = (list.clone(), heights.clone());
            move |_, _| View { list, heights }
        });
        cx.simulate_resize(size(px(400.), px(400.)));
        frame(cx);
        list.scroll_to(ListOffset {
            item_ix: 20,
            offset_in_item: px(30.),
        });
        frame(cx);
        let below = |list: &ListState| list.bounds_for_item(21).expect("linha à vista").top();
        assert_eq!(below(&list), px(20.));
        for (height, pushed) in [(214., 184.), (40., 10.)] {
            heights.borrow_mut()[20] = height;
            list.remeasure_items(20..21);
            frame(cx);
            let expected = if anchored { px(20.) } else { px(pushed) };
            assert_eq!(
                below(&list),
                expected,
                "altura {height}, guardando o fim: {anchored}"
            );
        }
    }
}

/// Uma lista com a janela, os quadros desenhados e as linhas montadas.
struct Counted {
    list: ListState,
    frames: Rc<Cell<usize>>,
    width: Rc<Cell<f32>>,
}

impl Render for Counted {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        self.frames.set(self.frames.get() + 1);
        div().size_full().child(
            div().w(px(self.width.get())).h(px(400.)).child(
                ScrollArea::new("counted")
                    .size_full()
                    .variable_list(&self.list, |ix, _, _| {
                        div().h(px(20. + (ix % 3) as f32 * 10.)).into_any_element()
                    }),
            ),
        )
    }
}

type Open<'a> = (
    ListState,
    Rc<Cell<usize>>,
    Rc<Cell<f32>>,
    gpui::Entity<Counted>,
    &'a mut gpui::VisualTestContext,
);

fn counted(rows: usize, cx: &mut gpui::TestAppContext) -> Open<'_> {
    cx.update(coss_gpui::init);
    let executor = cx.executor();
    coss_gpui::clock::set_source(Some(Box::new(move || executor.now())));
    let list = ListState::new(rows, ListAlignment::Top, px(0.));
    let (frames, width) = (Rc::new(Cell::new(0)), Rc::new(Cell::new(300.)));
    let view = Counted {
        list: list.clone(),
        frames: frames.clone(),
        width: width.clone(),
    };
    let (view, cx) = cx.add_window_view(move |_, _| view);
    (list, frames, width, view, cx)
}

/// O tempo passa, com os quadros que a própria lista pedir.
fn rest(cx: &mut gpui::VisualTestContext, ms: u64) {
    for _ in 0..ms {
        cx.executor()
            .advance_clock(std::time::Duration::from_millis(1));
        cx.run_until_parked();
    }
}

/// Um quadro a cada 4 ms: os do `request_animation_frame`, que a janela de teste
/// não desenha sozinha, ou os de outra coisa.
fn redraw(cx: &mut gpui::VisualTestContext, frames: usize) {
    for _ in 0..frames {
        rest(cx, 4);
        cx.update(|window, cx| {
            window.refresh();
            window.draw(cx).clear(cx);
        });
    }
}

#[gpui::test]
fn a_still_window_measures_every_row_and_stops(cx: &mut gpui::TestAppContext) {
    let (list, frames, _, _, cx) = counted(900, cx);
    rest(cx, 1500);
    redraw(cx, 60);
    assert_eq!(list.unmeasured_count(), 0);
    assert_eq!(list.max_offset_for_scrollbar().y, px(900. * 30. - 400.));
    let settled = frames.get();
    rest(cx, 500);
    assert_eq!(frames.get(), settled);
}

#[gpui::test]
fn a_long_list_estimates_and_rests(cx: &mut gpui::TestAppContext) {
    let (list, frames, width, view, cx) = counted(100_000, cx);
    rest(cx, 300);
    assert_eq!(list.unknown_height_count(), 0);
    assert!(list.unmeasured_count() > 99_000);
    let total = list.max_offset_for_scrollbar().y.as_f32() + 400.;
    assert!((total / (100_000. * 30.) - 1.).abs() < 0.05, "{total}");
    assert!(frames.get() < 60, "{}", frames.get());
    // Outra largura não recomeça nada: um quadro por mudança.
    for step in 0..20 {
        let before = frames.get();
        width.set(300. - step as f32);
        cx.update(|_, cx| cx.notify(view.entity_id()));
        rest(cx, 150);
        assert!(frames.get() <= before + 2, "{}", frames.get() - before);
    }
}

#[gpui::test]
fn measuring_yields_to_the_frames_of_others(cx: &mut gpui::TestAppContext) {
    let (list, _, _, view, cx) = counted(1_900, cx);
    let start = list.unmeasured_count();
    // Outra coisa redesenha a cada 4 ms, por 1 s: só as caronas, 8 linhas a
    // cada 100 ms, fora o lote do começo.
    for _ in 0..250 {
        cx.update(|_, cx| cx.notify(view.entity_id()));
        rest(cx, 4);
    }
    let measured = start - list.unmeasured_count();
    assert!((40..=250).contains(&measured), "{measured}");
    // Parou: termina sozinha.
    rest(cx, 2000);
    redraw(cx, 60);
    assert_eq!(list.unmeasured_count(), 0);
}

#[gpui::test]
fn a_short_page_does_not_wait(cx: &mut gpui::TestAppContext) {
    let (list, _, _, _, cx) = counted(120, cx);
    // Com o ponteiro passando a cada 4 ms, acaba em 1/4 de segundo.
    redraw(cx, 60);
    assert_eq!(list.unmeasured_count(), 0);
}

#[gpui::test]
fn another_width_in_the_first_frames_does_not_stop_the_measuring(cx: &mut gpui::TestAppContext) {
    let (list, _, width, _, cx) = counted(120, cx);
    width.set(290.);
    redraw(cx, 60);
    assert_eq!(list.unmeasured_count(), 0);
}

#[gpui::test]
fn rows_entering_during_a_batch_do_not_stop_the_measuring(cx: &mut gpui::TestAppContext) {
    let (list, _, _, _, cx) = counted(120, cx);
    for _ in 0..4 {
        list.splice(120..120, 8);
        redraw(cx, 1);
    }
    redraw(cx, 60);
    assert_eq!(list.unmeasured_count(), 0);
}

#[gpui::test]
fn dragging_to_the_end_of_a_long_list_shows_its_last_row(cx: &mut gpui::TestAppContext) {
    struct Uneven(ListState);
    impl Render for Uneven {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div().size_full().child(
                div().w(px(300.)).h(px(400.)).child(
                    ScrollArea::new("uneven")
                        .size_full()
                        .variable_list(&self.0, |ix, _, _| {
                            let height = if ix < 200 { 20. } else { 100. };
                            div().h(px(height)).into_any_element()
                        }),
                ),
            )
        }
    }
    use coss_gpui::kit::{Modifiers, MouseButton::Left};
    cx.update(coss_gpui::init);
    let executor = cx.executor();
    coss_gpui::clock::set_source(Some(Box::new(move || executor.now())));
    let list = ListState::new(3_000, ListAlignment::Top, px(0.));
    let state = list.clone();
    let (_, cx) = cx.add_window_view(move |_, _| Uneven(state));
    redraw(cx, 40);
    assert_eq!(list.unknown_height_count(), 0);
    let none = Modifiers::default();
    let at = |y: f32| point(px(293.), px(y));
    cx.simulate_mouse_move(at(8.), None, none);
    redraw(cx, 1);
    cx.simulate_mouse_down(at(8.), Left, none);
    let end = |list: &ListState| list.bounds_for_item(2_999).map(|last| last.bottom());
    for y in [100., 250., 398., 430.] {
        cx.simulate_mouse_move(at(y), Some(Left), none);
        redraw(cx, 1);
    }
    assert!(list.is_scrollbar_dragging());
    assert_eq!(end(&list), Some(px(400.)));
    cx.simulate_mouse_up(at(430.), Left, none);
    redraw(cx, 5);
    assert_eq!(end(&list), Some(px(400.)));
}

/// Um giro lento numa lista de 260 mil px: cada passo é menor do que um `f32` guarda
/// àquela distância do começo, e a animação parava achando que chegou à borda.
#[gpui::test]
fn a_slow_wheel_moves_a_very_tall_list(cx: &mut gpui::TestAppContext) {
    cx.update(coss_gpui::init);
    let list = ListState::new(2600, ListAlignment::Top, px(100.)).measure_all();
    let heights = Rc::new(RefCell::new(vec![100.; 2600]));
    let (_, cx) = cx.add_window_view({
        let (list, heights) = (list.clone(), heights.clone());
        move |_, _| View { list, heights }
    });
    cx.simulate_resize(size(px(400.), px(400.)));
    frame(cx);
    for up in [false, true] {
        let start = ListOffset {
            item_ix: 2550,
            offset_in_item: px(if up { 1. } else { 99. }),
        };
        list.scroll_to(start);
        frame(cx);
        let sign = if up { 1. } else { -1. };
        cx.simulate_event(ScrollEvent {
            position: point(px(200.), px(200.)),
            delta: ScrollDelta::Lines(point(0., 0.06 * sign)),
            ..Default::default()
        });
        for _ in 0..1000 {
            cx.executor().advance_clock(Duration::from_micros(300));
            cx.update(|window, cx| {
                window.simulate_next_frame(cx);
                window.refresh();
                window.draw(cx).clear(cx);
            });
        }
        // 2 px, passando de uma linha para a outra.
        let now = list.logical_scroll_top();
        let at = |place: ListOffset| {
            (place.item_ix as f32 - 2550.) * 100. + f32::from(place.offset_in_item)
        };
        let moved = at(now) - at(start);
        assert!((moved + 2. * sign).abs() < 0.05, "andou {moved} px");
    }
    // Na borda, para nela.
    list.scroll_to_end();
    frame(cx);
    cx.simulate_event(ScrollEvent {
        position: point(px(200.), px(200.)),
        delta: ScrollDelta::Lines(point(0., -3.)),
        ..Default::default()
    });
    for _ in 0..30 {
        frame(cx);
    }
    assert_eq!(to_end(&list), px(0.));
}
