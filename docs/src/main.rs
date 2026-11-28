//! Documentação do coss-gpui: os componentes ao vivo, no formato das páginas
//! de coss.com/ui/docs.

// Programa de janela: sem um terminal aberto junto no Windows. Os textos de
// diagnóstico (`COSS_DOCS_MEASURE`, roteiros) saem pelo terminal de quem o
// iniciou (`attach_parent_console`) ou pelos arquivos para onde a saída for
// redirecionada.
#![windows_subsystem = "windows"]

mod app;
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
    attach_parent_console();
    coss_gpui::kit::application().run(|cx: &mut App| {
        coss_gpui::kit::init(cx);
        coss_gpui::init(cx);

        cx.on_window_closed(|cx, _| {
            if cx.windows().is_empty() {
                cx.quit();
            }
        })
        .detach();

        // Roteiros de teste: janela fora da tela, sem foco (ver `offscreen`).
        let test_title = offscreen::title();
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
            // O GPUI só começa a desenhar uma janela que ele mesmo mostrou.
            focus: test_title.is_none(),
            ..Default::default()
        };
        coss_gpui::kit::open_window(options, cx, |window, cx| {
            script::start(window, cx);
            cx.new(|cx| app::DocsApp::new(window, cx))
        })
        .expect("não foi possível abrir a janela");
        match &test_title {
            Some(title) => offscreen::park(title),
            None => cx.activate(true),
        }
    });
}
