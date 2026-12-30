//! `COSS_DOCS_BENCH_SORT=N`: mede o arraste na [`SortableList`] com `N` linhas,
//! sem mouse (`tools/parity/sort-bench.ps1` prepara tudo; a janela nunca
//! aparece).
//!
//! Cada quadro entrega um movimento do ponteiro e desenha a janela na hora, sem
//! esperar o monitor: o tempo é o que a CPU gasta com o movimento (achar o
//! alvo, trocar a ordem) mais montar, medir e pintar o quadro. A placa de
//! vídeo não entra na conta.

use std::time::Instant;

use coss_gpui::kit::{
    App, AppContext as _, Context, Entity, IntoElement, Modifiers, MouseButton, MouseDownEvent,
    MouseMoveEvent, MouseUpEvent, ParentElement as _, Pixels, PlatformInput, Point, Render,
    Styled as _, Window, WindowOptions, div, point, px,
};
use coss_gpui::{ActiveTheme as _, IconName, SortableList, SortableListState};

pub fn rows() -> Option<u64> {
    std::env::var("COSS_DOCS_BENCH_SORT").ok()?.parse().ok()
}

struct Bench {
    state: Entity<SortableListState>,
}

impl Render for Bench {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .bg(cx.theme().background)
            .text_color(cx.theme().foreground)
            .font_family(coss_gpui::FONT_SANS)
            .child(SortableList::new("bench", &self.state, |row, _, cx| {
                crate::pages::sortable_list::card(
                    row,
                    format!("Row {}", row.id()),
                    "3,893 records · 2 MB",
                    IconName::Archive,
                    cx,
                )
            }))
    }
}

pub fn open(rows: u64, options: WindowOptions, title: Option<String>, cx: &mut App) {
    let window = coss_gpui::kit::open_window(options, cx, move |_, cx| {
        let state = cx.new(|_| SortableListState::flat(0..rows));
        cx.new(|_| Bench { state })
    });
    cx.spawn(async move |cx| {
        let (window, bench) = window.await.expect("não foi possível abrir a janela");
        if let Some(title) = &title {
            crate::offscreen::park(title, 720., 900.);
        }
        let wait = std::time::Duration::from_millis(500);
        cx.background_executor().timer(wait).await;
        window
            .update(cx, |_, window, cx| {
                let state = bench.read(cx).state.clone();
                // Fora do `update` da view: desenhar precisa dela livre.
                window.defer(cx, move |window, cx| {
                    let text = run(&state, rows, window, cx);
                    match std::env::var_os("COSS_DOCS_BENCH_OUT") {
                        Some(path) => {
                            std::fs::write(path, text).ok();
                        }
                        None => print!("{text}"),
                    }
                    cx.quit();
                });
            })
            .ok();
    })
    .detach();
}

fn draw(window: &mut Window, cx: &mut App) {
    window.draw(cx).clear(cx);
}

fn step(at: Point<Pixels>, window: &mut Window, cx: &mut App) {
    let event = MouseMoveEvent {
        position: at,
        pressed_button: Some(MouseButton::Left),
        modifiers: Modifiers::default(),
    };
    window.dispatch_event(PlatformInput::MouseMove(event), cx);
}

pub fn stats(name: &str, mut values: Vec<f64>) -> String {
    values.sort_by(f64::total_cmp);
    let at = |p: f64| values[((values.len() - 1) as f64 * p) as usize];
    let mean = values.iter().sum::<f64>() / values.len() as f64;
    let within =
        |ms: f64| values.iter().filter(|v| **v <= ms).count() as f64 * 100. / values.len() as f64;
    format!(
        "{name}: média {mean:.3} ms ({:.0} quadros/s), p50 {:.3}, p95 {:.3}, p99 {:.3}, máx {:.3}; {:.1}% em até 1 ms, {:.1}% em até 2 ms\n",
        1000. / mean,
        at(0.5),
        at(0.95),
        at(0.99),
        at(1.),
        within(1.),
        within(2.),
    )
}

fn run(state: &Entity<SortableListState>, rows: u64, window: &mut Window, cx: &mut App) -> String {
    const FRAMES: usize = 3000;
    for _ in 0..30 {
        window.refresh();
        draw(window, cx);
    }
    let mut text = format!(
        "{rows} linhas, janela de {:?} a {}x\n",
        window.viewport_size(),
        window.scale_factor()
    );
    // Parada: o custo de desenhar a mesma janela, sem arraste.
    let idle = (0..FRAMES)
        .map(|_| {
            window.refresh();
            let start = Instant::now();
            draw(window, cx);
            start.elapsed().as_secs_f64() * 1000.
        })
        .collect();
    text += &stats("janela parada, redesenhada", idle);

    let first = state
        .read(cx)
        .list_state()
        .bounds_for_item(1)
        .expect("a linha 1");
    let from = first.origin + point(px(14. + 13. + 12.), first.size.height / 2.);
    window.dispatch_event(
        PlatformInput::MouseMove(MouseMoveEvent {
            position: from,
            ..Default::default()
        }),
        cx,
    );
    draw(window, cx);
    window.dispatch_event(
        PlatformInput::MouseDown(MouseDownEvent {
            button: MouseButton::Left,
            position: from,
            click_count: 1,
            ..Default::default()
        }),
        cx,
    );
    draw(window, cx);
    let dnd = state.read(cx).dnd().clone();
    if !dnd.is_dragging() {
        return text + "FALHA: o arraste não começou\n";
    }
    // Sobe e desce pelo meio da janela, trocando de lugar com as vizinhas.
    let (mut total, mut moves) = (Vec::new(), Vec::new());
    let place = |cx: &App| {
        let items = state.read(cx).items();
        items.iter().take(200).position(|id| *id == 1u64.into())
    };
    let (mut last, mut swaps) = (place(cx), 0);
    for i in 0..FRAMES {
        let turn = (i as f32 / 200.).sin().abs();
        let at = point(from.x + px((i % 7) as f32), from.y + px(520. * turn));
        let start = Instant::now();
        step(at, window, cx);
        moves.push(start.elapsed().as_secs_f64() * 1000.);
        draw(window, cx);
        total.push(start.elapsed().as_secs_f64() * 1000.);
        let now = place(cx);
        swaps += usize::from(now != last);
        last = now;
    }
    text += &stats("arrastando", total);
    text += &stats("  só o movimento", moves);
    text += &format!("  {swaps} trocas de lugar\n");
    // Parado na borda: a lista rola sozinha.
    let edge = point(from.x, window.viewport_size().height - px(4.));
    step(edge, window, cx);
    let top = |cx: &App| state.read(cx).list_state().logical_scroll_top().item_ix;
    let before = top(cx);
    let scrolling = (0..FRAMES)
        .map(|_| {
            let start = Instant::now();
            draw(window, cx);
            start.elapsed().as_secs_f64() * 1000.
        })
        .collect();
    text += &stats("rolando na borda", scrolling);
    text += &format!("  andou {} linhas\n", top(cx) - before);
    window.dispatch_event(
        PlatformInput::MouseUp(MouseUpEvent {
            button: MouseButton::Left,
            position: edge,
            click_count: 1,
            ..Default::default()
        }),
        cx,
    );
    text
}
