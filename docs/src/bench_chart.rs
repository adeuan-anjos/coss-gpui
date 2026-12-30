//! `COSS_DOCS_BENCH_CHART=1`: mede os gráficos com o ponteiro passando, sem
//! mouse (`tools/parity/sort-bench.ps1 -Chart` prepara tudo; a janela nunca
//! aparece).
//!
//! Como nas outras bancadas, cada quadro é desenhado na hora: o tempo é o que a
//! CPU gasta com o gesto mais montar, medir e pintar. "Janela vazia" é o custo
//! do próprio GPUI, que está dentro de todas as outras linhas; "a página
//! inteira", o do app em volta.

use std::time::Instant;

use coss_gpui::ActiveTheme as _;
use coss_gpui::kit::{
    App, AppContext as _, Context, Entity, IntoElement, MouseMoveEvent, ParentElement as _,
    PlatformInput, Render, Styled as _, Window, WindowOptions, div, point,
    prelude::FluentBuilder as _, px,
};

use crate::app::DocsApp;
use crate::bench_sort::stats;

pub fn on() -> bool {
    std::env::var_os("COSS_DOCS_BENCH_CHART").is_some()
}

/// Onde o gráfico fica na janela.
const LEFT: f32 = 40.;
const WIDTH: f32 = 720.;

enum Shown {
    Nothing,
    One(&'static str),
    Page(Entity<DocsApp>),
}

/// O que está na janela, e quanto a página rolou.
struct Bench(Shown, f32);

impl Render for Bench {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let root = div()
            .size_full()
            .bg(cx.theme().background)
            .text_color(cx.theme().foreground)
            .font_family(coss_gpui::FONT_SANS);
        match &self.0 {
            Shown::Nothing => root,
            Shown::One(name) => root.p(px(LEFT)).pt(px(LEFT + self.1)).child(
                div()
                    .w(px(WIDTH))
                    .children(crate::pages::chart::example(name, window, cx)),
            ),
            Shown::Page(page) => root.when(true, |root| root.child(page.clone())),
        }
    }
}

pub fn open(options: WindowOptions, title: Option<String>, cx: &mut App) {
    let window =
        coss_gpui::kit::open_window(options, cx, |_, cx| cx.new(|_| Bench(Shown::Nothing, 0.)));
    cx.spawn(async move |cx| {
        let (window, bench) = window.await.expect("não foi possível abrir a janela");
        if let Some(title) = &title {
            crate::offscreen::park(title, 1440., 900.);
        }
        let wait = std::time::Duration::from_millis(500);
        cx.background_executor().timer(wait).await;
        window
            .update(cx, |_, window, cx| {
                window.defer(cx, move |window, cx| {
                    let text = run(&bench, window, cx);
                    live(bench, text, 0, window, cx);
                });
            })
            .ok();
    })
    .detach();
}

fn run(bench: &Entity<Bench>, window: &mut Window, cx: &mut App) -> String {
    let mut text = format!(
        "janela de {:?} a {}x\n",
        window.viewport_size(),
        window.scale_factor()
    );
    let frames = |from: (f32, f32), window: &mut Window, cx: &mut App| -> Vec<f64> {
        // A entrada do gráfico (400 ms) fica fora da conta.
        let start = Instant::now();
        while start.elapsed().as_millis() < 500 {
            window.refresh();
            window.draw(cx).clear(cx);
        }
        (0..1500)
            .map(|i| {
                // Vai e volta, 3 px por quadro: um ponteiro rápido a 240 Hz.
                let at = (i * 3) as f32 % 1000.;
                let x = if at < 500. { at } else { 1000. - at };
                let event = MouseMoveEvent {
                    position: point(px(from.0 + x), px(from.1)),
                    ..Default::default()
                };
                let start = Instant::now();
                window.dispatch_event(PlatformInput::MouseMove(event), cx);
                window.draw(cx).clear(cx);
                start.elapsed().as_secs_f64() * 1000.
            })
            .collect()
    };
    let show = |shown: Shown, cx: &mut App| {
        bench.update(cx, |bench, cx| {
            bench.0 = shown;
            cx.notify();
        })
    };
    text += &stats("janela vazia", frames((LEFT + 60., 150.), window, cx));
    for name in [
        "single", "lines", "area", "stacked", "dense", "donut", "calendar",
    ] {
        show(Shown::One(name), cx);
        text += &stats(name, frames((LEFT + 60., 150.), window, cx));
    }
    // O mesmo gráfico sem o ponteiro nele: o que ele pesa quando outra parte do
    // app muda.
    for name in ["single", "lines", "stacked", "dense", "calendar"] {
        show(Shown::One(name), cx);
        text += &stats(&format!("{name}, parado"), frames((LEFT, 800.), window, cx));
    }
    // O pior caso: o GPUI não repete nada (o app em volta também se guarda, ou
    // o gráfico muda de lugar a cada quadro).
    for name in ["lines", "area", "dense", "calendar"] {
        show(Shown::One(name), cx);
        frames((LEFT + 60., 150.), window, cx);
        let times = (0..1000)
            .map(|_| {
                let start = Instant::now();
                window.refresh();
                window.draw(cx).clear(cx);
                start.elapsed().as_secs_f64() * 1000.
            })
            .collect();
        text += &stats(&format!("{name}, sem nada guardado"), times);
        let times = (0..1000)
            .map(|i| {
                let start = Instant::now();
                bench.update(cx, |bench, cx| {
                    bench.1 = (i % 60) as f32;
                    cx.notify();
                });
                window.draw(cx).clear(cx);
                start.elapsed().as_secs_f64() * 1000.
            })
            .collect();
        text += &stats(&format!("{name}, rolando"), times);
    }
    let page = cx.new(|cx| DocsApp::new(window, cx));
    show(Shown::Page(page), cx);
    text += &stats("a página inteira", frames((430., 450.), window, cx));
    text
}

/// Quadros de cada medida ao vivo.
const LIVE: usize = 480;

/// No ritmo do monitor: a cada quadro que a janela pede, o ponteiro anda. O
/// intervalo entre dois quadros inclui a placa de vídeo; o que passa de uma
/// vez e meia o comum é um engasgo.
fn live(bench: Entity<Bench>, text: String, step: usize, window: &mut Window, cx: &mut App) {
    let names = ["lines", "stacked", "dense", "calendar"];
    let (name, from) = match names.get(step) {
        Some(name) => {
            bench.update(cx, |bench, cx| {
                bench.0 = Shown::One(name);
                cx.notify();
            });
            (*name, (LEFT + 60., 150.))
        }
        None if step == names.len() => {
            let page = cx.new(|cx| DocsApp::new(window, cx));
            bench.update(cx, |bench, cx| {
                bench.0 = Shown::Page(page);
                cx.notify();
            });
            ("a página inteira", (430., 450.))
        }
        None => {
            if let Some(path) = std::env::var_os("COSS_DOCS_BENCH_OUT") {
                std::fs::write(path, text).ok();
            }
            cx.quit();
            return;
        }
    };
    let done: Done = Box::new(move |times, window, cx| {
        let mut gaps: Vec<f64> = times
            .windows(2)
            .skip(120)
            .map(|pair| (pair[1] - pair[0]).as_secs_f64() * 1000.)
            .collect();
        gaps.sort_by(f64::total_cmp);
        let at = |p: f64| gaps[((gaps.len() - 1) as f64 * p) as usize];
        let late = gaps.iter().filter(|gap| **gap > 1.5 * at(0.5)).count();
        let line = format!(
            "ao vivo, {name}: um quadro a cada {:.2} ms ({:.0} Hz), p95 {:.2}, p99 {:.2}, máx {:.2}; {late} engasgo(s) em {}\n",
            at(0.5),
            1000. / at(0.5),
            at(0.95),
            at(0.99),
            at(1.),
            gaps.len(),
        );
        live(bench, text + &line, step + 1, window, cx);
    });
    tick(Vec::with_capacity(LIVE), from, done, window);
}

type Done = Box<dyn FnOnce(Vec<Instant>, &mut Window, &mut App)>;

fn tick(mut times: Vec<Instant>, from: (f32, f32), done: Done, window: &mut Window) {
    window.on_next_frame(move |window, cx| {
        times.push(Instant::now());
        if times.len() == LIVE {
            return window.defer(cx, move |window, cx| done(times, window, cx));
        }
        let at = (times.len() * 3) as f32 % 1000.;
        let x = if at < 500. { at } else { 1000. - at };
        let event = MouseMoveEvent {
            position: point(px(from.0 + x), px(from.1)),
            ..Default::default()
        };
        window.defer(cx, move |window, cx| {
            window.dispatch_event(PlatformInput::MouseMove(event), cx);
            tick(times, from, done, window);
        });
    });
}
