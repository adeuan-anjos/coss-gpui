//! Página Kbd — mesmo roteiro de coss.com/ui/docs/components/kbd.

use coss_gpui::kit::{IntoElement, ParentElement as _, Styled as _, div, px};
use coss_gpui::{Input, InputGroup, InputGroupAddon, Kbd, KbdGroup, theme::ActiveTheme as _};

use crate::page::{Block, Preview};
use crate::pages::util::{col, input, row};

pub const BLOCKS: &[Block] = &[
    Block::Title {
        title: "Kbd",
        description: "Displays a keyboard key or shortcut.",
    },
    Block::Preview(Preview {
        id: "kbd-hero",
        width: None,
        code: r#"// caption(text): 14 px `--muted-foreground` text with `mb(px(8.))`
div()
    .flex()
    .flex_col()
    .gap(px(16.))
    .child(
        div().child(caption("Single keys:")).child(
            div()
                .flex()
                .gap(px(8.))
                .child(Kbd::new("K"))
                .child(Kbd::new("⌘"))
                .child(Kbd::new("⌃"))
                .child(Kbd::new("⇧")),
        ),
    )
    .child(
        div().child(caption("Key combinations:")).child(
            div()
                .flex()
                .gap(px(8.))
                .child(KbdGroup::new().key(Kbd::new("⌘")).key(Kbd::new("K")))
                .child(KbdGroup::new().key(Kbd::new("⌘")).key(Kbd::new("Shift")).key(Kbd::new("P")))
                .child(KbdGroup::new().key(Kbd::new("Ctrl")).key(Kbd::new("Alt")).key(Kbd::new("Delete"))),
        ),
    )"#,
        render: |_, _, cx| {
            let muted = cx.theme().muted_foreground;
            let caption = |text: &'static str| {
                div()
                    .mb(px(8.))
                    .text_size(px(14.))
                    .line_height(px(20.))
                    .text_color(muted)
                    .child(text)
            };
            col(16.)
                .child(
                    div().child(caption("Single keys:")).child(
                        row(8.)
                            .child(Kbd::new("K"))
                            .child(Kbd::new("⌘"))
                            .child(Kbd::new("⌃"))
                            .child(Kbd::new("⇧")),
                    ),
                )
                .child(
                    div().child(caption("Key combinations:")).child(
                        row(8.)
                            .child(KbdGroup::new().key(Kbd::new("⌘")).key(Kbd::new("K")))
                            .child(
                                KbdGroup::new()
                                    .key(Kbd::new("⌘"))
                                    .key(Kbd::new("Shift"))
                                    .key(Kbd::new("P")),
                            )
                            .child(
                                KbdGroup::new()
                                    .key(Kbd::new("Ctrl"))
                                    .key(Kbd::new("Alt"))
                                    .key(Kbd::new("Delete")),
                            ),
                    ),
                )
                .into_any_element()
        },
    }),
    Block::H2("Installation"),
    Block::Text("Part of `coss-gpui`; see the Button page for the dependency."),
    Block::H2("Usage"),
    Block::Code("use coss_gpui::{Kbd, KbdGroup};"),
    Block::Text("Single key:"),
    Block::Code(r#"Kbd::new("K")"#),
    Block::Text("Multiple keys (key combination):"),
    Block::Code(r#"KbdGroup::new().key(Kbd::new("⌘")).key(Kbd::new("K"))"#),
    Block::H2("API Reference"),
    Block::H3("Kbd"),
    Block::Text("Displays a single keyboard key."),
    Block::Table {
        head: &["Method", "Type", "Default", "Description"],
        rows: &[
            &["new", "SharedString", "-", "Key text"],
            &[
                "icon",
                "IconName",
                "-",
                "Key with a 12 px icon instead of text",
            ],
            &[
                "text / with_icon",
                "-",
                "-",
                "Appends text or an icon (gap 4 px)",
            ],
        ],
    },
    Block::H3("KbdGroup"),
    Block::Text("Groups multiple keyboard keys for key combinations."),
    Block::Table {
        head: &["Method", "Type", "Default", "Description"],
        rows: &[
            &["key", "Kbd", "-", "Adds a key"],
            &[
                "text",
                "SharedString",
                "-",
                "Loose text between keys, such as \"+\"",
            ],
        ],
    },
    Block::H2("Examples"),
    Block::H3("Input Group"),
    Block::Preview(Preview {
        id: "kbd-input-group",
        width: Some(256.),
        code: r#"InputGroup::new("search")
    .input(Input::new(&query))
    .addon(InputGroupAddon::inline_end().kbd(Kbd::new("⌘K")))"#,
        render: |_, window, cx| {
            let state = input("kbd-input-group-state", "Search…", window, cx);
            InputGroup::new("kbd-input-group")
                .input(Input::new(&state))
                .addon(InputGroupAddon::inline_end().kbd(Kbd::new("⌘K")))
                .into_any_element()
        },
    }),
    Block::H2("Not ported"),
    Block::Bullets(&[
        "The `<kbd>` element's semantics: Kbd and KbdGroup are plain elements, so assistive technology does not announce them as keyboard input.",
        "`className` on Kbd and KbdGroup: neither takes style refinements, so sizes, colors and spacing cannot be overridden per use.",
        "`[&_svg:not([class*='size-'])]:size-3` as an override: icons in a key are always 12 px.",
    ]),
];
