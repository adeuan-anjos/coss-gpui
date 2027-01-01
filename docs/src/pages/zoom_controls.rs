//! Página Zoom Controls — extensão do coss-gpui (não existe no coss ui).

use std::cell::Cell;

use coss_gpui::ZoomControls;
use coss_gpui::kit::{AnyElement, Context, IntoElement, Window};

use crate::app::DocsApp;
use crate::page::{Block, Preview};

thread_local! {
    static ZOOM: Cell<f32> = const { Cell::new(1.) };
}

fn interactive(_: &DocsApp, _: &mut Window, _: &mut Context<DocsApp>) -> AnyElement {
    ZoomControls::new("zoom-controls-demo", ZOOM.with(Cell::get))
        .on_change(|zoom, window, _| {
            ZOOM.with(|z| z.set(zoom));
            window.refresh();
        })
        .into_any_element()
}

fn at_max(_: &DocsApp, _: &mut Window, _: &mut Context<DocsApp>) -> AnyElement {
    ZoomControls::new("zoom-controls-max", coss_gpui::zoom_controls::ZOOM_MAX)
        .on_change(|_, _, _| coss_gpui::probe::note("zoom-max"))
        .into_any_element()
}

fn disabled(_: &DocsApp, _: &mut Window, _: &mut Context<DocsApp>) -> AnyElement {
    ZoomControls::new("zoom-controls-disabled", 1.)
        .disabled(true)
        .on_change(|_, _, _| coss_gpui::probe::note("zoom-disabled"))
        .into_any_element()
}

pub const BLOCKS: &[Block] = &[
    Block::Title {
        title: "Zoom Controls",
        description: "Not part of coss ui. Zoom out, the current percentage and zoom in, for a photo or a page.",
    },
    Block::Text(
        "A coss-gpui extension made of ported components: ghost icon Buttons with Tooltips for zoom out and zoom in, and a small ghost Button with the percentage that fits the content again (disabled at 100%). The zoom goes from 1 (fits) to 8 in steps of 25% (`step_zoom`) and snaps back to exactly 1. The percentage sits in a fixed 64 px box, so the buttons around it never move.",
    ),
    Block::H2("Usage"),
    Block::Code("use coss_gpui::ZoomControls;"),
    Block::Code("ZoomControls::new(\"zoom\", zoom).on_change(|zoom, window, cx| set_zoom(zoom))"),
    Block::H2("Examples"),
    Block::H3("Default"),
    Block::Preview(Preview {
        id: "zoom-controls-demo",
        width: None,
        code: "ZoomControls::new(\"zoom\", zoom).on_change(set_zoom)",
        render: interactive,
    }),
    Block::H3("At the maximum"),
    Block::Preview(Preview {
        id: "zoom-controls-max",
        width: None,
        code: "ZoomControls::new(\"zoom\", ZOOM_MAX)",
        render: at_max,
    }),
    Block::H3("Disabled"),
    Block::Preview(Preview {
        id: "zoom-controls-disabled",
        width: None,
        code: "ZoomControls::new(\"zoom\", 1.).disabled(true)",
        render: disabled,
    }),
    Block::H2("API Reference"),
    Block::Table {
        head: &["Method", "Type", "Default", "Description"],
        rows: &[
            &[
                "new",
                "impl Into<ElementId>, f32",
                "-",
                "The current zoom, clamped to 1..8",
            ],
            &[
                "disabled",
                "bool",
                "false",
                "Every button disabled (nothing to zoom yet)",
            ],
            &[
                "fit_label",
                "impl Into<SharedString>",
                "100%",
                "What the size that fits is called",
            ],
            &[
                "labels",
                "ZoomLabels",
                "English",
                "Zoom in, zoom out and fit texts",
            ],
            &[
                "on_change",
                "Fn(f32, &mut Window, &mut App)",
                "-",
                "The next zoom, already clamped",
            ],
        ],
    },
];
