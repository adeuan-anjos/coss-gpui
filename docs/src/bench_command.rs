//! `COSS_DOCS_BENCH_COMMAND=N`: mede o [`Command`](coss_gpui::Command) com `N`
//! itens em dois grupos (`tools/dev.ps1 bench-command`; a janela nunca aparece).
//! Cada quadro é desenhado na hora: o tempo é o do gesto mais montar, medir e
//! pintar.

use std::time::{Duration, Instant};

use coss_gpui::kit::{
    App, AppContext as _, Context, Entity, IntoElement, KeyDownEvent, Keystroke,
    ParentElement as _, PlatformInput, Render, ScrollDelta, ScrollEvent, Styled as _, Window,
    WindowOptions, div, point, px,
};
use coss_gpui::{ActiveTheme as _, Command, CommandGroup, CommandItem, CommandState};

use crate::bench_sort::stats;

pub fn rows() -> Option<usize> {
    std::env::var("COSS_DOCS_BENCH_COMMAND").ok()?.parse().ok()
}

struct Bench {
    state: Entity<CommandState>,
    items: Vec<CommandItem>,
}

impl Render for Bench {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let half = self.items.len() / 2;
        let group = |name: &'static str, items: &[CommandItem]| {
            CommandGroup::new(name, items.iter().cloned()).separator(true)
        };
        div()
            .size_full()
            .bg(cx.theme().background)
            .text_color(cx.theme().foreground)
            .font_family(coss_gpui::FONT_SANS)
            .child(
                Command::new("bench", &self.state)
                    .groups([
                        group("Projetos", &self.items[..half]),
                        group("Arquivos", &self.items[half..]),
                    ])
                    .empty("Nada"),
            )
    }
}

pub fn open(rows: usize, options: WindowOptions, title: Option<String>, cx: &mut App) {
    let window = coss_gpui::kit::open_window(options, cx, move |window, cx| {
        let state = cx.new(|cx| CommandState::new(window, cx, |input| input));
        cx.new(|_| Bench {
            state,
            items: (0..rows)
                .map(|ix| {
                    CommandItem::new(format!("item-{ix}"), format!("Item número {ix}")).detail("⌘K")
                })
                .collect(),
        })
    });
    cx.spawn(async move |cx| {
        let (window, bench) = window.await.expect("não foi possível abrir a janela");
        if let Some(title) = &title {
            crate::offscreen::park(title, 720., 900.);
        }
        cx.background_executor()
            .timer(Duration::from_millis(500))
            .await;
        window
            .update(cx, |_, window, cx| {
                let state = bench.read(cx).state.clone();
                window.defer(cx, move |window, cx| {
                    let text = run(&state, window, cx) + &format!("{rows} itens\n");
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

fn run(state: &Entity<CommandState>, window: &mut Window, cx: &mut App) -> String {
    state
        .read(cx)
        .input()
        .clone()
        .update(cx, |input, cx| input.focus(window, cx));
    let mut measure = |name: &str, act: &mut dyn FnMut(usize, &mut Window, &mut App)| {
        let times = (0..500)
            .map(|ix| {
                let start = Instant::now();
                act(ix, window, cx);
                window.refresh();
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
    measure("aquecimento", &mut |_, _, _| {});
    let mut text = measure("seta para baixo", &mut |_, window, cx| {
        press("down", window, cx)
    });
    text += &measure("rolando 40 px por quadro", &mut |ix, window, cx| {
        let step = if ix % 100 < 50 { -40. } else { 40. };
        let event = ScrollEvent {
            position: point(px(300.), px(200.)),
            delta: ScrollDelta::Pixels(point(px(0.), px(step))),
            ..Default::default()
        };
        window.dispatch_event(PlatformInput::Scroll(event), cx);
    });
    text += &measure("mudando a busca", &mut |ix, window, cx| {
        state.update(cx, |state, cx| {
            state.set_value(["", "1", "12", "1"][ix % 4], window, cx)
        });
    });
    text
}
