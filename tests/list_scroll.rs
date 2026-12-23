//! A rolagem suave da lista de alturas variáveis (correções 44 e 45 do
//! `gpui-anjos`, cujos testes internos não rodam a partir do pacote).

use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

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
