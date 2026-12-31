//! Página de introdução.

use crate::page::Block;

pub const BLOCKS: &[Block] = &[
    Block::Title {
        title: "Introduction",
        description: "An unofficial port of coss ui to GPUI.",
    },
    Block::Text(
        "coss-gpui recreates the components of coss ui (coss.com/ui) in Rust for GPUI, on top of GPUI Kit. It follows the original source: the same names, variants and predefined sizes, so the same component always has the same measurements on every screen.",
    ),
    Block::Text(
        "Behavior such as focus, keyboard activation and accessibility comes from the unstyled primitives in `gpui-base`, the GPUI counterpart of Base UI. coss-gpui adds the coss look on top.",
    ),
    Block::H2("Get Started"),
    Block::Code(
        r#"[dependencies]
coss-gpui = { git = "https://github.com/adeuan-anjos/coss-gpui", tag = "v0.15.19" }"#,
    ),
    Block::Code(
        r#"use coss_gpui::kit::*;
use coss_gpui::Button;

fn main() {
    coss_gpui::kit::application().run(|cx: &mut App| {
        coss_gpui::kit::init(cx);
        coss_gpui::init(cx);
        // open a window and render Button::new("ok").label("OK")
    });
}"#,
    ),
    Block::H2("Credits"),
    Block::Text(
        "Based on coss ui by coss.com and Origin UI (MIT). Icons from Lucide (ISC). Not affiliated with Cal.com or coss.com.",
    ),
];
