//! `COSS_DOCS_BENCH_LIST=N`: mede a lista de alturas variáveis do
//! [`ItemList`](coss_gpui::ItemList) com `N` linhas de texto
//! (`tools/dev.ps1 bench-list`; a janela nunca aparece): quantos quadros o app
//! parado desenha, uma resposta chegando e a largura mudando.

use std::cell::Cell;
use std::rc::Rc;
use std::time::{Duration, Instant};

use coss_gpui::kit::{
    App, AppContext as _, Context, Entity, IntoElement, ListAlignment, ListState,
    ParentElement as _, Render, Styled as _, Window, WindowOptions, div, px,
};
use coss_gpui::{ActiveTheme as _, ItemList};

use crate::bench_sort::stats;

pub fn rows() -> Option<usize> {
    std::env::var("COSS_DOCS_BENCH_LIST").ok()?.parse().ok()
}

struct Bench {
    list: ListState,
    width: f32,
    /// Quantos pedaços da resposta já chegaram à última linha.
    streamed: usize,
    frames: Rc<Cell<usize>>,
}

impl Render for Bench {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.frames.set(self.frames.get() + 1);
        let (last, streamed) = (self.list.item_count() - 1, self.streamed);
        div()
            .size_full()
            .bg(cx.theme().background)
            .text_color(cx.theme().foreground)
            .font_family(coss_gpui::FONT_SANS)
            .text_size(px(14.))
            .line_height(px(20.))
            .child(div().h_full().w(px(self.width)).child(ItemList::variable(
                "bench",
                &self.list,
                move |ix, _, _| {
                    let words = if ix == last {
                        streamed % 200
                    } else {
                        8 + ix * 7919 % 90
                    };
                    div()
                        .w_full()
                        .px(px(16.))
                        .py(px(8.))
                        .child("palavra ".repeat(words))
                        .into_any_element()
                },
            )))
    }
}

pub fn open(rows: usize, options: WindowOptions, title: Option<String>, cx: &mut App) {
    let frames = Rc::new(Cell::new(0));
    let count = frames.clone();
    let window = coss_gpui::kit::open_window(options, cx, move |_, cx| {
        cx.new(|_| Bench {
            list: ListState::new(rows, ListAlignment::Top, px(200.)),
            width: 640.,
            streamed: 0,
            frames: count,
        })
    });
    cx.spawn(async move |cx| {
        let (window, bench) = window.await.expect("não foi possível abrir a janela");
        if let Some(title) = &title {
            crate::offscreen::park(title, 720., 900.);
        }
        // Uma resposta chegando logo depois de abrir, com a medição em curso.
        cx.background_executor()
            .timer(Duration::from_millis(300))
            .await;
        let mut text = window
            .update(cx, |_, window, cx| streaming(&bench, window, cx))
            .unwrap_or_default();
        // O app parado.
        for _ in 0..5 {
            let before = frames.get();
            cx.background_executor().timer(Duration::from_secs(1)).await;
            text += &format!("parado por 1 s: {} quadros\n", frames.get() - before);
        }
        text += &window
            .update(cx, |_, window, cx| resizing(&bench, window, cx))
            .unwrap_or_default();
        if let Some(path) = std::env::var_os("COSS_DOCS_BENCH_OUT") {
            std::fs::write(path, text + &format!("{rows} linhas\n")).ok();
        }
        cx.update(|cx| cx.quit());
    })
    .detach();
}

fn frames(
    count: usize,
    window: &mut Window,
    cx: &mut App,
    mut act: impl FnMut(usize, &mut App),
) -> Vec<f64> {
    (0..count)
        .map(|ix| {
            let start = Instant::now();
            act(ix, cx);
            window.refresh();
            window.draw(cx).clear(cx);
            start.elapsed().as_secs_f64() * 1000.
        })
        .collect()
}

fn streaming(bench: &Entity<Bench>, window: &mut Window, cx: &mut App) -> String {
    let times = frames(1500, window, cx, |_, cx| {
        bench.update(cx, |bench, _| {
            bench.streamed += 1;
            let last = bench.list.item_count() - 1;
            bench.list.remeasure_items(last..last + 1);
        })
    });
    stats("resposta chegando, a lista ainda sem medida", times)
}

fn resizing(bench: &Entity<Bench>, window: &mut Window, cx: &mut App) -> String {
    let width = |ix: usize, cx: &mut App| {
        bench.update(cx, |bench, _| bench.width = 640. - (ix % 100) as f32)
    };
    let first = frames(1, window, cx, |_, cx| width(50, cx));
    let text = stats("a primeira largura nova", first);
    text + &stats("mudando a largura", frames(500, window, cx, width))
}
