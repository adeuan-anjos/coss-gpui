//! Documentação do coss-gpui: os componentes ao vivo, no formato das páginas
//! de coss.com/ui/docs.

// Programa de janela: sem um terminal aberto junto no Windows. Os textos de
// diagnóstico (`COSS_DOCS_MEASURE`, roteiros) saem pelo terminal de quem o
// iniciou (`attach_parent_console`) ou pelos arquivos para onde a saída for
// redirecionada.
#![windows_subsystem = "windows"]

mod app;
mod bench;
mod bench_ai;
mod bench_chart;
mod bench_command;
mod bench_list;
mod bench_sort;
mod bench_table;
mod bench_tabs;
mod bench_tree;
mod bench_wheel;
mod gate;
#[cfg(test)]
mod headless;
mod mock_chat;
mod offscreen;
mod page;
mod pages;
mod script;

use coss_gpui::kit::{
    App, AppContext, Bounds, TitlebarOptions, WindowBounds, WindowOptions, px, size,
};

/// Usa o terminal de quem iniciou o programa, se houver, para `println!`.
#[cfg(windows)]
fn attach_parent_console() {
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn AttachConsole(process: u32) -> i32;
    }
    const ATTACH_PARENT_PROCESS: u32 = u32::MAX;
    // SAFETY: sem ponteiros; falha (sem terminal pai) não muda nada.
    unsafe {
        AttachConsole(ATTACH_PARENT_PROCESS);
    }
}

#[cfg(not(windows))]
fn attach_parent_console() {}

fn main() {
    // O servidor de roteiros conversa pelos canais que recebeu
    // (`tools/parity/docs-server.mjs`); o terminal do pai não pode tomar o
    // lugar deles.
    if std::env::var_os("COSS_DOCS_SERVE").is_none() {
        attach_parent_console();
    }
    // `COSS_DOCS_LIST_SCENARIOS`: os roteiros do portão (`gate.rs`), para o
    // `tools/gate/gate.ps1`.
    if std::env::var_os("COSS_DOCS_LIST_SCENARIOS").is_some() {
        print!("{}", gate::listing());
        return;
    }
    coss_gpui::kit::application().run(|cx: &mut App| {
        coss_gpui::kit::init(cx);
        coss_gpui::init(cx);
        // Portão (`tools/gate/gate.ps1`): as
        // partes dos componentes medidas a cada quadro.
        if std::env::var_os("COSS_DOCS_PROBE").is_some() {
            coss_gpui::probe::enable();
        }
        // Comparação de pixels (`tools/parity/inkdiff.mjs`): o site roda com
        // `prefers-reduced-motion: reduce` para os quadros não dependerem do
        // tempo; aqui, o mesmo.
        if std::env::var_os("COSS_DOCS_REDUCE_MOTION").is_some() {
            coss_gpui::kit::base::set_reduce_motion_preference(
                coss_gpui::kit::base::ReduceMotionPreference::Reduce,
                cx,
            );
        }

        cx.on_window_closed(|cx, _| {
            if cx.windows().is_empty() {
                cx.quit();
            }
        })
        .detach();

        // Roteiros de teste: janela fora da tela, sem foco (ver `offscreen`).
        let test_title = offscreen::title();

        // Medida da conversa grande (`bench`): só a conversa, e fecha no fim.
        if bench::frames().is_some()
            || bench_sort::rows().is_some()
            || bench_table::rows().is_some()
            || bench_tabs::tabs().is_some()
            || bench_ai::frames().is_some()
            || bench_tree::rows().is_some()
            || bench_list::rows().is_some()
            || bench_command::rows().is_some()
            || bench_chart::on()
            || bench_wheel::on()
        {
            let options = WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(Bounds::centered(
                    None,
                    size(px(if bench_chart::on() { 1440. } else { 720. }), px(900.)),
                    cx,
                ))),
                titlebar: Some(TitlebarOptions {
                    title: Some(
                        test_title
                            .clone()
                            .unwrap_or_else(|| "coss-gpui bench".into())
                            .into(),
                    ),
                    appears_transparent: false,
                    traffic_light_position: None,
                }),
                focus: false,
                // A bancada camuflada não recebe foco. Use a mesma cadência
                // da rolagem com a janela ativa.
                inactive_frame_interval: None,
                ..Default::default()
            };
            if let Some(frames) = bench_ai::frames() {
                bench_ai::open(frames, options, test_title, cx);
                return;
            }
            if let Some(rows) = bench_command::rows() {
                bench_command::open(rows, options, test_title, cx);
                return;
            }
            if let Some(rows) = bench_list::rows() {
                bench_list::open(rows, options, test_title, cx);
                return;
            }
            if let Some(rows) = bench_tree::rows() {
                bench_tree::open(rows, options, test_title, cx);
                return;
            }
            if bench_wheel::on() {
                bench_wheel::open(options, test_title, cx);
                return;
            }
            if bench_chart::on() {
                bench_chart::open(options, test_title, cx);
                return;
            }
            if let Some(tabs) = bench_tabs::tabs() {
                bench_tabs::open(tabs, options, test_title, cx);
                return;
            }
            if let Some(rows) = bench_table::rows() {
                bench_table::open(rows, options, test_title, cx);
                return;
            }
            if let Some(rows) = bench_sort::rows() {
                bench_sort::open(rows, options, test_title, cx);
                return;
            }
            let frames = bench::frames().unwrap_or(300);
            let window = coss_gpui::kit::open_window(options, cx, move |_, cx| {
                cx.new(|cx| bench::Bench::new(frames, cx))
            });
            cx.spawn(async move |_| {
                window.await.expect("não foi possível abrir a janela");
                if let Some(title) = &test_title {
                    offscreen::park(title, 720., 900.);
                }
            })
            .detach();
            return;
        }
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(Bounds::centered(
                None,
                size(px(1440.), px(900.)),
                cx,
            ))),
            titlebar: Some(TitlebarOptions {
                title: Some(
                    test_title
                        .clone()
                        .unwrap_or_else(|| "coss-gpui".into())
                        .into(),
                ),
                appears_transparent: false,
                traffic_light_position: None,
            }),
            window_min_size: Some(size(px(1024.), px(640.))),
            app_id: Some("coss-gpui-docs".into()),
            // O GPUI só começa a desenhar uma janela que ele mesmo mostrou
            // (`show: false` e mostrada depois por `offscreen::park` fica branca);
            // por isso a janela de teste aparece por um instante antes de ser
            // movida. A comparação de pixels abre uma por trabalhador e a
            // reaproveita (`COSS_DOCS_SERVE`).
            focus: test_title.is_none(),
            // O Windows também envia a roda à janela sob o ponteiro sem foco.
            inactive_frame_interval: None,
            ..Default::default()
        };
        let window = coss_gpui::kit::open_window(options, cx, |window, cx| {
            script::start(
                window,
                cx,
                std::rc::Rc::new(|window, cx| cx.new(|cx| app::DocsApp::new(window, cx)).into()),
            );
            cx.new(|cx| app::DocsApp::new(window, cx))
        });
        cx.spawn(async move |cx| {
            window.await.expect("não foi possível abrir a janela");
            match &test_title {
                Some(title) => offscreen::park(title, 1440., 900.),
                None => cx.update(|cx| cx.activate(true)),
            }
        })
        .detach();
    });
}
