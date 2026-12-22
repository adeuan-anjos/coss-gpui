//! Window Controls — extensão do coss-gpui.
use crate::page::{Block, Preview};
use coss_gpui::kit::IntoElement;
use coss_gpui::{ActiveTheme as _, window_controls::window_controls};
pub const BLOCKS: &[Block] = &[
    Block::Title {
        title: "Window Controls",
        description: "Not part of coss ui. Three native Windows hit targets use Segoe Fluent Icons.",
    },
    Block::H2("Layout rules"),
    Block::Text(
        "Each target is 46 px wide. The caller supplies the title bar height. Maximize becomes Restore when the window is maximized. Each target covers what is behind it (`occlude`), so it keeps its click inside a title bar marked as `WindowControlArea::Drag`.",
    ),
    Block::Preview(Preview {
        id: "window_controls-example",
        width: Some(360.),
        code: "window_controls(window, cx.theme(), 40.)",
        render: |_, window, cx| window_controls(window, cx.theme(), 40.).into_any_element(),
    }),
];
