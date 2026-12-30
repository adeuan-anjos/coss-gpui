//! `COSS_DOCS_BENCH_TABLE=N`: mede a [`DataTable`](coss_gpui::DataTable) com
//! `N` linhas, sem mouse (`tools/parity/table-bench.ps1` prepara tudo; a janela
//! nunca aparece).
//!
//! Cada quadro é desenhado na hora, sem esperar o monitor: o tempo é o que a
//! CPU gasta com o gesto mais montar, medir e pintar. A placa de vídeo não
//! entra na conta.

use std::time::Instant;

use coss_gpui::kit::{
    App, AppContext as _, Context, Entity, IntoElement, ParentElement as _, PlatformInput, Render,
    ScrollDelta, ScrollEvent, Styled as _, Window, WindowOptions, div, point, px,
};
use coss_gpui::{ActiveTheme as _, DataTableState};

use crate::bench_sort::stats;

pub fn rows() -> Option<usize> {
    std::env::var("COSS_DOCS_BENCH_TABLE").ok()?.parse().ok()
}

struct Bench {
    state: Entity<DataTableState>,
    /// Com todas as opções das colunas ligadas.
    full: bool,
    /// Uma tabela cruzada com tantos jogadores, no lugar das partidas.
    players: Option<usize>,
    /// Tantas colunas de barras, e se as barras aparecem ou só os textos.
    bars: Option<(usize, bool)>,
}

impl Render for Bench {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .bg(cx.theme().background)
            .text_color(cx.theme().foreground)
            .font_family(coss_gpui::FONT_SANS)
            .child(
                match self.players {
                    _ if self.bars.is_some() => {
                        let (columns, drawn) = self.bars.unwrap_or_default();
                        crate::pages::data_table::records(
                            "bench",
                            &self.state,
                            columns,
                            drawn,
                            |ix, _| ix,
                        )
                    }
                    // Um título com gesto faz o cabeçalho ser de elementos.
                    Some(players) => {
                        crate::pages::data_table::crosstable("bench", players, &self.state)
                            .column(coss_gpui::TableColumn::new("Points").width(80.).sortable())
                    }
                    None => crate::pages::data_table::games("bench", &self.state),
                }
                .resizable(self.full)
                .reorderable(self.full)
                .scroll_x(self.full)
                .scroll_fade(self.full)
                .scroll_fade_x(self.full)
                .column_lines(self.full),
            )
    }
}

pub fn open(rows: usize, options: WindowOptions, title: Option<String>, cx: &mut App) {
    let window = coss_gpui::kit::open_window(options, cx, move |_, cx| {
        let state = cx.new(|cx| DataTableState::new(rows, cx));
        let full = std::env::var_os("COSS_DOCS_BENCH_FULL").is_some();
        let players = std::env::var("COSS_DOCS_BENCH_COLUMNS").ok();
        let players = players.and_then(|n| n.parse().ok());
        cx.new(|_| Bench {
            state,
            full,
            players,
            bars: std::env::var("COSS_DOCS_BENCH_BARS")
                .ok()
                .map(|kind| (players.unwrap_or(1), kind == "bars")),
        })
    });
    cx.spawn(async move |cx| {
        let (window, bench) = window.await.expect("não foi possível abrir a janela");
        if let Some(title) = &title {
            crate::offscreen::park(title, 1200., 900.);
        }
        let wait = std::time::Duration::from_millis(500);
        cx.background_executor().timer(wait).await;
        window
            .update(cx, |_, window, cx| {
                let state = bench.read(cx).state.clone();
                window.defer(cx, move |window, cx| {
                    let text = run(&state, window, cx);
                    if let Some(path) = std::env::var_os("COSS_DOCS_BENCH_OUT") {
                        std::fs::write(path, text).ok();
                    }
                });
            })
            .ok();
        // Parada, para o script ler a memória.
        cx.background_executor()
            .timer(std::time::Duration::from_secs(4))
            .await;
        cx.update(|cx| cx.quit());
    })
    .detach();
}

fn run(state: &Entity<DataTableState>, window: &mut Window, cx: &mut App) -> String {
    const FRAMES: usize = 3000;
    let mut measure = |name: &str, act: &mut dyn FnMut(usize, &mut Window, &mut App)| {
        let times = (0..FRAMES)
            .map(|i| {
                let start = Instant::now();
                act(i, window, cx);
                window.draw(cx).clear(cx);
                start.elapsed().as_secs_f64() * 1000.
            })
            .collect();
        stats(name, times)
    };
    measure("aquecimento", &mut |_, window, _| window.refresh());
    let mut text = measure("parada, redesenhada", &mut |_, window, _| window.refresh());
    text += &measure("ponteiro passando pelas linhas", &mut |i, window, cx| {
        let event = coss_gpui::kit::MouseMoveEvent {
            position: point(px(300.), px(60. + (i * 7 % 800) as f32)),
            ..Default::default()
        };
        window.dispatch_event(PlatformInput::MouseMove(event), cx);
    });
    text += &measure("rolando 40 px por quadro", &mut |_, window, cx| {
        let event = ScrollEvent {
            position: point(px(300.), px(400.)),
            delta: ScrollDelta::Pixels(point(px(0.), px(-40.))),
            ..Default::default()
        };
        window.dispatch_event(PlatformInput::Scroll(event), cx);
    });
    if std::env::var_os("COSS_DOCS_BENCH_FULL").is_some() {
        text += &measure(
            "rolando 90 px para o lado por quadro",
            &mut |_, window, cx| {
                let event = ScrollEvent {
                    position: point(px(300.), px(400.)),
                    delta: ScrollDelta::Pixels(point(px(-90.), px(0.))),
                    ..Default::default()
                };
                window.dispatch_event(PlatformInput::Scroll(event), cx);
            },
        );
    }
    let len = state.read(cx).len();
    text += &measure_jumps(state, len, window, cx);
    let state = state.read(cx);
    text += &format!("{len} linhas; à vista no fim: {:?}\n", state.visible_rows());
    text + &format!(
        "janela de {:?} a {}x\n",
        window.viewport_size(),
        window.scale_factor()
    )
}

/// Arrastar a barra: a cada quadro, todas as linhas à vista são novas.
fn measure_jumps(
    state: &Entity<DataTableState>,
    len: usize,
    window: &mut Window,
    cx: &mut App,
) -> String {
    let times = (0..3000usize)
        .map(|i| {
            let ix = i.wrapping_mul(7_919_317) % len;
            let start = Instant::now();
            state.update(cx, |state, cx| state.scroll_to_row(ix, cx));
            window.draw(cx).clear(cx);
            start.elapsed().as_secs_f64() * 1000.
        })
        .collect();
    state.update(cx, |state, cx| state.scroll_to_row(len - 1, cx));
    window.draw(cx).clear(cx);
    stats("saltando, todas as linhas novas", times)
}
