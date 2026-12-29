//! `COSS_DOCS_BENCH_TABS=N`: mede a [`FolderTabs`] com `N` abas, sem mouse
//! (`tools/parity/sort-bench.ps1 -Tabs` prepara tudo; a janela nunca aparece).
//!
//! Como na bancada da tabela, cada quadro é desenhado na hora: o tempo é o que
//! a CPU gasta com o gesto mais montar, medir e pintar. "Janela vazia" é o
//! custo do próprio GPUI, que está dentro de todas as outras linhas.

use std::time::Instant;

use coss_gpui::kit::{
    App, AppContext as _, Context, IntoElement, Modifiers, MouseButton, MouseDownEvent,
    MouseMoveEvent, MouseUpEvent, ParentElement as _, PlatformInput, Render, ScrollDelta,
    ScrollEvent, Styled as _, Window, WindowOptions, div, point, prelude::FluentBuilder as _, px,
};
use coss_gpui::{ActiveTheme as _, FolderTabs, PageTab, PageTabs, TabsPanel, TabsTab};

use crate::bench_sort::stats;

pub fn tabs() -> Option<usize> {
    std::env::var("COSS_DOCS_BENCH_TABS").ok()?.parse().ok()
}

const LEFT: f32 = 40.;
const WIDTH: f32 = 448.;

#[derive(Clone, Copy, PartialEq)]
enum Shown {
    Nothing,
    Folder,
    Pages,
}

struct Bench {
    tabs: usize,
    shown: Shown,
}

impl Render for Bench {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .p(px(LEFT))
            .bg(cx.theme().background)
            .text_color(cx.theme().foreground)
            .font_family(coss_gpui::FONT_SANS)
            .when(self.shown == Shown::Pages, |this| {
                let tabs = (0..self.tabs)
                    .map(|ix| PageTab::new(format!("{ix}")).label(format!("Section {ix}")));
                let strip = PageTabs::new("bench-pages")
                    .tabs(tabs)
                    .on_close(|_, _, _| {})
                    .on_add(|_, _| {})
                    .on_reorder(|_, _, _, _| {});
                this.child(div().w(px(WIDTH)).child(strip))
            })
            .when(self.shown == Shown::Folder, |this| {
                let tabs = (0..self.tabs).fold(FolderTabs::new("bench"), |tabs, ix| {
                    let name = format!("Section {ix}");
                    tabs.tab(TabsTab::new(name.clone()).label(name.clone()))
                        .panel(TabsPanel::new(name.clone()).child(name))
                });
                this.child(div().w(px(WIDTH)).child(tabs))
            })
    }
}

pub fn open(tabs: usize, options: WindowOptions, title: Option<String>, cx: &mut App) {
    let window = coss_gpui::kit::open_window(options, cx, move |_, cx| {
        cx.new(|_| Bench {
            tabs,
            shown: Shown::Nothing,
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
                window.defer(cx, move |window, cx| {
                    let mut text = measure("janela vazia", window, cx, &mut |_, window, _| {
                        window.refresh()
                    });
                    bench.update(cx, |bench, _| bench.shown = Shown::Folder);
                    text += &run(20., window, cx);
                    bench.update(cx, |bench, _| bench.shown = Shown::Pages);
                    text += "PageTabs\n";
                    text += &run(60., window, cx);
                    text += &drag(window, cx);
                    if let Some(path) = std::env::var_os("COSS_DOCS_BENCH_OUT") {
                        std::fs::write(path, text).ok();
                    }
                });
            })
            .ok();
        cx.update(|cx| cx.quit());
    })
    .detach();
}

fn measure(
    name: &str,
    window: &mut Window,
    cx: &mut App,
    act: &mut dyn FnMut(usize, &mut Window, &mut App),
) -> String {
    let times = (0..3000)
        .map(|i| {
            let start = Instant::now();
            act(i, window, cx);
            window.draw(cx).clear(cx);
            start.elapsed().as_secs_f64() * 1000.
        })
        .collect();
    stats(name, times)
}

fn wheel(dx: f32, window: &mut Window, cx: &mut App) {
    let event = ScrollEvent {
        position: point(px(LEFT + WIDTH / 2.), px(LEFT + 20.)),
        delta: ScrollDelta::Pixels(point(px(dx), px(0.))),
        ..Default::default()
    };
    window.dispatch_event(PlatformInput::Scroll(event), cx);
}

fn click(x: f32, window: &mut Window, cx: &mut App) {
    let position = point(px(x), px(LEFT + 20.));
    let button = MouseButton::Left;
    let modifiers = Modifiers::default();
    for event in [
        PlatformInput::MouseMove(MouseMoveEvent {
            position,
            ..Default::default()
        }),
        PlatformInput::MouseDown(MouseDownEvent {
            button,
            position,
            modifiers,
            click_count: 1,
            ..Default::default()
        }),
        PlatformInput::MouseUp(MouseUpEvent {
            button,
            position,
            modifiers,
            click_count: 1,
        }),
    ] {
        window.dispatch_event(event, cx);
    }
}

/// Uma aba arrastada de um lado para o outro.
fn drag(window: &mut Window, cx: &mut App) -> String {
    let at = |x: f32| point(px(LEFT + x), px(LEFT + 18.));
    let button = MouseButton::Left;
    let down = MouseDownEvent {
        button,
        position: at(220.),
        click_count: 1,
        ..Default::default()
    };
    window.dispatch_event(PlatformInput::MouseDown(down), cx);
    let text = measure("arrastando uma aba", window, cx, &mut |i, window, cx| {
        let event = MouseMoveEvent {
            position: at(220. + (i as f32 / 60.).sin() * 120.),
            pressed_button: Some(button),
            ..Default::default()
        };
        window.dispatch_event(PlatformInput::MouseMove(event), cx);
    });
    let up = MouseUpEvent {
        button,
        position: at(220.),
        click_count: 1,
        ..Default::default()
    };
    window.dispatch_event(PlatformInput::MouseUp(up), cx);
    text
}

/// `end`: do fim da faixa ao meio da seta da direita.
fn run(end: f32, window: &mut Window, cx: &mut App) -> String {
    let mut refresh = |_: usize, window: &mut Window, _: &mut App| window.refresh();
    measure("aquecimento", window, cx, &mut refresh);
    let mut text = measure("parada no começo (um desbotado)", window, cx, &mut refresh);
    for _ in 0..10 {
        wheel(-10., window, cx);
        window.draw(cx).clear(cx);
    }
    std::thread::sleep(std::time::Duration::from_millis(300));
    text += &measure("parada no meio (dois desbotados)", window, cx, &mut refresh);
    text += &measure(
        "ponteiro passando pelas abas",
        window,
        cx,
        &mut |i, window, cx| {
            let event = MouseMoveEvent {
                position: point(px(LEFT + (i * 7 % 448) as f32), px(LEFT + 20.)),
                ..Default::default()
            };
            window.dispatch_event(PlatformInput::MouseMove(event), cx);
        },
    );
    text += &measure("rolando pelo trackpad", window, cx, &mut |i, window, cx| {
        wheel(if i / 40 % 2 == 0 { -8. } else { 8. }, window, cx)
    });
    text += &measure("animação da seta", window, cx, &mut |i, window, cx| {
        if i % 600 == 0 {
            let next = i / 600 % 2 == 0;
            click(LEFT + if next { WIDTH - end } else { 20. }, window, cx);
        }
        window.refresh();
    });
    text + &format!(
        "janela de {:?} a {}x\n",
        window.viewport_size(),
        window.scale_factor()
    )
}
