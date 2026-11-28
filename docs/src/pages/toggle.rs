//! Página Toggle — mesmo roteiro de coss.com/ui/docs/components/toggle.

use coss_gpui::kit::{IntoElement, ParentElement as _};
use coss_gpui::{IconName, Toggle, ToggleSize, ToggleVariant};

use crate::page::{Block, Preview};
use crate::pages::util::row;

fn outline(id: &'static str) -> Toggle {
    Toggle::new(id).variant(ToggleVariant::Outline)
}

pub const BLOCKS: &[Block] = &[
    Block::Title {
        title: "Toggle",
        description: "A two-state button that can be on or off.",
    },
    Block::Preview(Preview {
        id: "toggle-hero",
        width: None,
        code: r#"Toggle::new("toggle").label("Toggle")"#,
        render: |_, _, _| {
            Toggle::new("toggle-hero-toggle")
                .label("Toggle")
                .into_any_element()
        },
    }),
    Block::H2("Installation"),
    Block::Text("Part of `coss-gpui`; see the Button page for the dependency."),
    Block::H2("Usage"),
    Block::Code("use coss_gpui::Toggle;"),
    Block::Code(r#"Toggle::new("toggle").label("Toggle")"#),
    Block::H2("API Reference"),
    Block::H3("Toggle"),
    Block::Table {
        head: &["Method", "Type", "Default", "Description"],
        rows: &[
            &[
                "variant",
                "ToggleVariant",
                "Default",
                "Default (no border) or Outline",
            ],
            &[
                "size",
                "ToggleSize",
                "Default",
                "Sm (28 px), Default (32 px) or Lg (36 px)",
            ],
            &[
                "icon / label",
                "IconName / SharedString",
                "-",
                "Content; icons are 16 px at 80%",
            ],
            &["pressed", "bool", "-", "Controlled state"],
            &[
                "default_pressed",
                "bool",
                "false",
                "Initial state when the toggle keeps its own",
            ],
            &[
                "on_change",
                "Fn(bool, &mut Window, &mut App)",
                "-",
                "Receives the new state",
            ],
            &["disabled", "bool", "false", "64% opacity, no interaction"],
            &[
                "accessibility_label",
                "SharedString",
                "-",
                "Required for icon-only toggles",
            ],
        ],
    },
    Block::H2("Examples"),
    Block::H3("Outline"),
    Block::Preview(Preview {
        id: "toggle-outline",
        width: None,
        code: r#"Toggle::new("toggle").variant(ToggleVariant::Outline).label("Outline Toggle")"#,
        render: |_, _, _| {
            outline("toggle-outline-toggle")
                .label("Outline Toggle")
                .into_any_element()
        },
    }),
    Block::H3("With Icon"),
    Block::Preview(Preview {
        id: "toggle-icon",
        width: None,
        code: r#"Toggle::new("bold")
    .variant(ToggleVariant::Outline)
    .icon(IconName::Bold)
    .accessibility_label("Toggle bold")"#,
        render: |_, _, _| {
            outline("toggle-icon-bold")
                .icon(IconName::Bold)
                .accessibility_label("Toggle bold")
                .into_any_element()
        },
    }),
    Block::H3("Small Size"),
    Block::Preview(Preview {
        id: "toggle-sm",
        width: None,
        code: r#"Toggle::new("small").variant(ToggleVariant::Outline).size(ToggleSize::Sm).label("Small")"#,
        render: |_, _, _| {
            outline("toggle-sm-toggle")
                .size(ToggleSize::Sm)
                .label("Small")
                .into_any_element()
        },
    }),
    Block::H3("Large Size"),
    Block::Preview(Preview {
        id: "toggle-lg",
        width: None,
        code: r#"Toggle::new("large").variant(ToggleVariant::Outline).size(ToggleSize::Lg).label("Large")"#,
        render: |_, _, _| {
            outline("toggle-lg-toggle")
                .size(ToggleSize::Lg)
                .label("Large")
                .into_any_element()
        },
    }),
    Block::H3("Disabled"),
    Block::Preview(Preview {
        id: "toggle-disabled",
        width: None,
        code: r#"Toggle::new("disabled").variant(ToggleVariant::Outline).disabled(true).label("Disabled")"#,
        render: |_, _, _| {
            outline("toggle-disabled-toggle")
                .disabled(true)
                .label("Disabled")
                .into_any_element()
        },
    }),
    Block::H3("Icon Group"),
    Block::Preview(Preview {
        id: "toggle-icon-group",
        width: None,
        code: r#"div()
    .flex()
    .items_center()
    .gap(px(4.))
    .child(Toggle::new("bold").variant(ToggleVariant::Outline).icon(IconName::Bold))
    .child(Toggle::new("italic").variant(ToggleVariant::Outline).icon(IconName::Italic))
    .child(Toggle::new("underline").variant(ToggleVariant::Outline).icon(IconName::Underline))"#,
        render: |_, _, _| {
            row(4.)
                .child(
                    outline("toggle-icon-group-bold")
                        .icon(IconName::Bold)
                        .accessibility_label("Toggle bold"),
                )
                .child(
                    outline("toggle-icon-group-italic")
                        .icon(IconName::Italic)
                        .accessibility_label("Toggle italic"),
                )
                .child(
                    outline("toggle-icon-group-underline")
                        .icon(IconName::Underline)
                        .accessibility_label("Toggle underline"),
                )
                .into_any_element()
        },
    }),
    Block::H2("Not ported"),
    Block::Bullets(&[
        "The Outline variant's `:active` state: while the mouse button is held, the original drops the shadow and the top highlight (dims it to 2% in dark mode); here both stay until the toggle becomes pressed.",
        "The touch target of `pointer-coarse` (`after:min-h-11 after:min-w-11`): GPUI does not tell coarse pointers apart.",
        "The mobile sizes (`h-9`, `text-base`, 18 px icons below `sm`): only the desktop sizes are ported.",
    ]),
];
