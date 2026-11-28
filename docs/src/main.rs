//! Documentação do coss-gpui: os componentes ao vivo, no formato das páginas
//! de coss.com/ui/docs.

mod app;
mod page;
mod pages;

use coss_gpui::kit::{
    App, AppContext, Bounds, TitlebarOptions, WindowBounds, WindowOptions, px, size,
};

fn main() {
    coss_gpui::kit::application().run(|cx: &mut App| {
        coss_gpui::kit::init(cx);
        coss_gpui::init(cx);

        cx.on_window_closed(|cx, _| {
            if cx.windows().is_empty() {
                cx.quit();
            }
        })
        .detach();

        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(Bounds::centered(
                None,
                size(px(1440.), px(900.)),
                cx,
            ))),
            titlebar: Some(TitlebarOptions {
                title: Some("coss-gpui".into()),
                appears_transparent: false,
                traffic_light_position: None,
            }),
            window_min_size: Some(size(px(1024.), px(640.))),
            app_id: Some("coss-gpui-docs".into()),
            ..Default::default()
        };
        coss_gpui::kit::open_window(options, cx, |window, cx| {
            cx.new(|cx| app::DocsApp::new(window, cx))
        })
        .expect("não foi possível abrir a janela");
        cx.activate(true);
    });
}
