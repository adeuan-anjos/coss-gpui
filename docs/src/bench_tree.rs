//! `COSS_DOCS_BENCH_TREE=N`: mede a [`TreeGrid`](coss_gpui::TreeGrid) com `N` folhas em
//! três ramos (`tools/dev.ps1 bench-tree`; a janela nunca aparece). Cada quadro é
//! desenhado na hora: o tempo é o do gesto mais montar, medir e pintar.

use std::time::Instant;

use coss_gpui::kit::{
    App, AppContext as _, Context, Entity, IntoElement, KeyDownEvent, Keystroke,
    ParentElement as _, PlatformInput, Render, ScrollDelta, ScrollEvent, Styled as _, Window,
    WindowOptions, div, point, px,
};
use coss_gpui::{ActiveTheme as _, IconName, TreeColumn, TreeGrid, TreeGridState, TreeRow};

use crate::bench_sort::stats;

pub fn rows() -> Option<usize> {
    std::env::var("COSS_DOCS_BENCH_TREE").ok()?.parse().ok()
}

struct Bench {
    state: Entity<TreeGridState>,
}

impl Render for Bench {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .bg(cx.theme().background)
            .text_color(cx.theme().foreground)
            .font_family(coss_gpui::FONT_SANS)
            .child(
                TreeGrid::new("bench")
                    .state(&self.state)
                    .row_height(36.)
                    .branch_bands(true)
                    .sticky_branches(true)
                    .info_selection(true)
                    .column(TreeColumn::new("Name"))
                    .column(TreeColumn::new("Games").text_right())
                    .column(TreeColumn::new("Size").width(80.).text_right()),
            )
    }
}

fn tree(leaves: usize) -> Vec<TreeRow> {
    (0..3)
        .map(|disk| {
            TreeRow::new(format!("disk-{disk}"), format!("Disk {disk}"))
                .icon(IconName::HardDrive)
                .badge("Default")
                .detail("412 GB free")
                .cell("")
                .cell("13.5 GB")
                .menu(Vec::new)
                .children((0..leaves / 3).map(|ix| {
                    TreeRow::new(format!("{disk}-{ix}"), format!("Database {ix}"))
                        .icon(IconName::Database)
                        .cell(format!("{}", ix * 37))
                        .cell("11.2 GB")
                }))
        })
        .collect()
}

pub fn open(leaves: usize, options: WindowOptions, title: Option<String>, cx: &mut App) {
    let window = coss_gpui::kit::open_window(options, cx, move |window, cx| {
        let state = cx.new(TreeGridState::new);
        state.update(cx, |state, cx| {
            state.set_rows(tree(leaves), cx);
            state.set_expanded(["disk-0", "disk-1", "disk-2"], window, cx);
        });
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
                window.defer(cx, move |window, cx| {
                    let text = run(leaves, &state, window, cx);
                    if let Some(path) = std::env::var_os("COSS_DOCS_BENCH_OUT") {
                        std::fs::write(path, text).ok();
                    }
                    cx.quit();
                });
            })
            .ok();
    })
    .detach();
}

type Act<'a> = &'a mut dyn FnMut(usize, &mut Window, &mut App);

fn run(leaves: usize, state: &Entity<TreeGridState>, window: &mut Window, cx: &mut App) -> String {
    let mut measure = |name: &str, frames: usize, act: Act| {
        let times = (0..frames)
            .map(|i| {
                let start = Instant::now();
                act(i, window, cx);
                window.draw(cx).clear(cx);
                start.elapsed().as_secs_f64() * 1000.
            })
            .collect();
        stats(name, times)
    };
    let press = |key: &'static str, window: &mut Window, cx: &mut App| {
        let event = KeyDownEvent {
            keystroke: Keystroke::parse(key).expect("a tecla existe"),
            is_held: false,
            prefer_character_input: false,
        };
        window.dispatch_event(PlatformInput::KeyDown(event), cx);
    };
    measure("aquecimento", 500, &mut |_, window, _| window.refresh());
    let mut text = measure("parada, redesenhada", 1500, &mut |_, window, _| {
        window.refresh()
    });
    text += &measure("ponteiro passando", 1500, &mut |i, window, cx| {
        let event = coss_gpui::kit::MouseMoveEvent {
            position: point(px(300.), px(60. + (i * 7 % 800) as f32)),
            ..Default::default()
        };
        window.dispatch_event(PlatformInput::MouseMove(event), cx);
    });
    text += &measure("rolando 40 px por quadro", 1500, &mut |_, window, cx| {
        let event = ScrollEvent {
            position: point(px(300.), px(400.)),
            delta: ScrollDelta::Pixels(point(px(0.), px(-40.))),
            ..Default::default()
        };
        window.dispatch_event(PlatformInput::Scroll(event), cx);
    });
    measure("foco", 1, &mut |_, window, cx| {
        let focus = state.read(cx).focus_handle(cx);
        window.focus(&focus, cx);
    });
    text += &measure("seta para baixo", 1500, &mut |_, window, cx| {
        press("down", window, cx)
    });
    text += &measure("marcando uma folha", 1500, &mut |_, window, cx| {
        press("space", window, cx)
    });
    text += &measure("estendendo com Shift", 1500, &mut |_, window, cx| {
        press("shift-down", window, cx)
    });
    measure("um terço", 1, &mut |_, _, cx| {
        state.update(cx, |state, cx| {
            state.set_selected((0..leaves / 3).map(|ix| format!("1-{ix}")), cx)
        });
    });
    text += &measure("um terço marcado", 1500, &mut |_, window, _| {
        window.refresh()
    });
    text += &measure("marcando tudo e nada", 100, &mut |_, window, cx| {
        press("ctrl-a", window, cx);
        state.update(cx, |state, cx| state.set_selected(Vec::<String>::new(), cx));
    });
    press("home", window, cx);
    // O quadro que abre ou fecha, e os da animação.
    let mut turns = Vec::new();
    let mut between = Vec::new();
    for i in 0..1500 {
        let turn = i % 30 == 0;
        let start = Instant::now();
        if turn {
            press(if i % 60 == 0 { "left" } else { "right" }, window, cx);
        }
        window.refresh();
        window.draw(cx).clear(cx);
        let took = start.elapsed().as_secs_f64() * 1000.;
        if turn { &mut turns } else { &mut between }.push(took);
    }
    text += &stats("abrindo e fechando: o quadro da tecla", turns);
    text += &stats("abrindo e fechando: os quadros seguintes", between);
    let loads = (0..10)
        .map(|i| {
            let rows = tree(leaves - 3 * i);
            let start = Instant::now();
            state.update(cx, |state, cx| state.set_rows(rows, cx));
            window.draw(cx).clear(cx);
            start.elapsed().as_secs_f64() * 1000.
        })
        .collect();
    text += &stats("trocando todas as linhas", loads);
    text + &format!(
        "{leaves} folhas; janela de {:?} a {}x\n",
        window.viewport_size(),
        window.scale_factor()
    )
}
