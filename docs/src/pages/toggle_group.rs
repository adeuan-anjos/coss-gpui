//! Página Toggle Group — mesmo roteiro de coss.com/ui/docs/components/toggle-group.

use coss_gpui::kit::IntoElement;
use coss_gpui::{IconName, ToggleGroup, ToggleGroupItem, ToggleSize, ToggleVariant};

use crate::page::{Block, Preview};

/// Negrito, itálico e sublinhado, com o negrito pressionado
/// (`defaultValue={["bold"]}`), como nos particles.
fn format(id: &'static str) -> ToggleGroup {
    ToggleGroup::new(id)
        .default_value(["bold"])
        .item(
            ToggleGroupItem::new("bold")
                .icon(IconName::Bold)
                .accessibility_label("Toggle bold"),
        )
        .item(
            ToggleGroupItem::new("italic")
                .icon(IconName::Italic)
                .accessibility_label("Toggle italic"),
        )
        .item(
            ToggleGroupItem::new("underline")
                .icon(IconName::Underline)
                .accessibility_label("Toggle underline"),
        )
}

const FORMAT_CODE: &str = r#"ToggleGroup::new("format")
    .default_value(["bold"])
    .item(ToggleGroupItem::new("bold").icon(IconName::Bold).accessibility_label("Toggle bold"))
    .item(ToggleGroupItem::new("italic").icon(IconName::Italic).accessibility_label("Toggle italic"))
    .item(ToggleGroupItem::new("underline").icon(IconName::Underline).accessibility_label("Toggle underline"))"#;

/// Com separadores entre os itens (p-toggle-group-4 e 5).
fn separated(id: &'static str) -> ToggleGroup {
    ToggleGroup::new(id)
        .default_value(["bold"])
        .variant(ToggleVariant::Outline)
        .item(
            ToggleGroupItem::new("bold")
                .icon(IconName::Bold)
                .accessibility_label("Toggle bold"),
        )
        .separator()
        .item(
            ToggleGroupItem::new("italic")
                .icon(IconName::Italic)
                .accessibility_label("Toggle italic"),
        )
        .separator()
        .item(
            ToggleGroupItem::new("underline")
                .icon(IconName::Underline)
                .accessibility_label("Toggle underline"),
        )
}

pub const BLOCKS: &[Block] = &[
    Block::Title {
        title: "Toggle Group",
        description: "Provides a shared state to a series of toggle buttons.",
    },
    Block::Preview(Preview {
        id: "toggle-group-hero",
        width: None,
        code: FORMAT_CODE,
        render: |_, _, _| format("toggle-group-hero-group").into_any_element(),
    }),
    Block::H2("Installation"),
    Block::Text("Part of `coss-gpui`; see the Button page for the dependency."),
    Block::H2("Usage"),
    Block::Code("use coss_gpui::{ToggleGroup, ToggleGroupItem};"),
    Block::Code(
        r#"ToggleGroup::new("group")
    .item(ToggleGroupItem::new("bold").label("Bold"))
    .item(ToggleGroupItem::new("italic").label("Italic"))
    .item(ToggleGroupItem::new("underline").label("Underline"))"#,
    ),
    Block::H2("API Reference"),
    Block::H3("ToggleGroup"),
    Block::Text(
        "Root component, with the state and keyboard of Base UI's `ToggleGroup`: one item in the Tab order (the first enabled one, then the last focused), arrow keys of the orientation move focus and wrap around, Home and End go to the ends, Enter or Space press. Without `multiple`, pressing an item releases the others and pressing the pressed one empties the group.",
    ),
    Block::Table {
        head: &["Method", "Type", "Default", "Description"],
        rows: &[
            &[
                "variant",
                "ToggleVariant",
                "Default",
                "Controls the styling of all child toggles",
            ],
            &[
                "size",
                "ToggleSize",
                "Default",
                "Controls the size of all child toggles",
            ],
            &[
                "orientation / vertical",
                "Orientation",
                "Horizontal",
                "Layout and arrow keys",
            ],
            &["multiple", "bool", "false", "Several items pressed at once"],
            &["value", "[SharedString]", "-", "Controlled value"],
            &[
                "default_value",
                "[SharedString]",
                "[]",
                "Initial value when the group keeps its own",
            ],
            &[
                "on_change",
                "Fn(&[SharedString], &mut Window, &mut App)",
                "-",
                "Receives the new value",
            ],
            &["loop_focus", "bool", "true", "Arrow keys wrap around"],
            &["disabled", "bool", "false", "Disables every item"],
        ],
    },
    Block::H3("ToggleGroupItem"),
    Block::Text(
        "Individual toggle button within the group, identified by its value. Inherits variant and size from the group.",
    ),
    Block::Table {
        head: &["Method", "Type", "Default", "Description"],
        rows: &[
            &[
                "icon / label",
                "IconName / SharedString",
                "-",
                "Content; icons are 16 px at 80%",
            ],
            &[
                "disabled",
                "bool",
                "false",
                "64% opacity, skipped by the arrow keys",
            ],
            &[
                "accessibility_label",
                "SharedString",
                "-",
                "Required for icon-only items",
            ],
            &["tooltip", "SharedString", "-", "Shows a Tooltip on hover"],
        ],
    },
    Block::H3("ToggleGroupSeparator"),
    Block::Text("Visual separator between toggle buttons: `ToggleGroup::separator()`."),
    Block::H2("Examples"),
    Block::H3("Small Toggles"),
    Block::Preview(Preview {
        id: "toggle-group-sm",
        width: None,
        code: r#"ToggleGroup::new("format").size(ToggleSize::Sm) /* … */"#,
        render: |_, _, _| {
            format("toggle-group-sm-group")
                .size(ToggleSize::Sm)
                .into_any_element()
        },
    }),
    Block::H3("Large Toggles"),
    Block::Preview(Preview {
        id: "toggle-group-lg",
        width: None,
        code: r#"ToggleGroup::new("format").size(ToggleSize::Lg) /* … */"#,
        render: |_, _, _| {
            format("toggle-group-lg-group")
                .size(ToggleSize::Lg)
                .into_any_element()
        },
    }),
    Block::H3("With Outline Toggles"),
    Block::Preview(Preview {
        id: "toggle-group-outline",
        width: None,
        code: r#"ToggleGroup::new("format")
    .default_value(["bold"])
    .variant(ToggleVariant::Outline)
    .item(ToggleGroupItem::new("bold").icon(IconName::Bold))
    .separator()
    .item(ToggleGroupItem::new("italic").icon(IconName::Italic))
    .separator()
    .item(ToggleGroupItem::new("underline").icon(IconName::Underline))"#,
        render: |_, _, _| separated("toggle-group-outline-group").into_any_element(),
    }),
    Block::H3("Vertical"),
    Block::Preview(Preview {
        id: "toggle-group-vertical",
        width: None,
        code: r#"ToggleGroup::new("format").vertical().variant(ToggleVariant::Outline) /* … */"#,
        render: |_, _, _| {
            separated("toggle-group-vertical-group")
                .vertical()
                .into_any_element()
        },
    }),
    Block::H3("Disabled"),
    Block::Preview(Preview {
        id: "toggle-group-disabled",
        width: None,
        code: r#"ToggleGroup::new("format").disabled(true) /* … */"#,
        render: |_, _, _| {
            format("toggle-group-disabled-group")
                .disabled(true)
                .into_any_element()
        },
    }),
    Block::H3("With Disabled Toggle"),
    Block::Preview(Preview {
        id: "toggle-group-disabled-item",
        width: None,
        code: r#"ToggleGroup::new("format")
    .default_value(["bold"])
    .item(ToggleGroupItem::new("bold").icon(IconName::Bold))
    .item(ToggleGroupItem::new("italic").icon(IconName::Italic).disabled(true))
    .item(ToggleGroupItem::new("underline").icon(IconName::Underline))"#,
        render: |_, _, _| {
            ToggleGroup::new("toggle-group-disabled-item-group")
                .default_value(["bold"])
                .item(
                    ToggleGroupItem::new("bold")
                        .icon(IconName::Bold)
                        .accessibility_label("Toggle bold"),
                )
                .item(
                    ToggleGroupItem::new("italic")
                        .icon(IconName::Italic)
                        .accessibility_label("Toggle italic")
                        .disabled(true),
                )
                .item(
                    ToggleGroupItem::new("underline")
                        .icon(IconName::Underline)
                        .accessibility_label("Toggle underline"),
                )
                .into_any_element()
        },
    }),
    Block::H3("Multiple selection"),
    Block::Preview(Preview {
        id: "toggle-group-multiple",
        width: None,
        code: r#"ToggleGroup::new("format").multiple(true) /* … */"#,
        render: |_, _, _| {
            format("toggle-group-multiple-group")
                .multiple(true)
                .into_any_element()
        },
    }),
    Block::H3("With Tooltips"),
    Block::Preview(Preview {
        id: "toggle-group-tooltips",
        width: None,
        code: r#"ToggleGroup::new("format")
    .default_value(["bold"])
    .multiple(true)
    .item(ToggleGroupItem::new("bold").icon(IconName::Bold).tooltip("Bold"))
    .item(ToggleGroupItem::new("italic").icon(IconName::Italic).tooltip("Italic"))
    .item(ToggleGroupItem::new("underline").icon(IconName::Underline).tooltip("Underline"))"#,
        render: |_, _, _| {
            ToggleGroup::new("toggle-group-tooltips-group")
                .default_value(["bold"])
                .multiple(true)
                .item(
                    ToggleGroupItem::new("bold")
                        .icon(IconName::Bold)
                        .accessibility_label("Toggle bold")
                        .tooltip("Bold"),
                )
                .item(
                    ToggleGroupItem::new("italic")
                        .icon(IconName::Italic)
                        .accessibility_label("Toggle italic")
                        .tooltip("Italic"),
                )
                .item(
                    ToggleGroupItem::new("underline")
                        .icon(IconName::Underline)
                        .accessibility_label("Toggle underline")
                        .tooltip("Underline"),
                )
                .into_any_element()
        },
    }),
    Block::H2("Not ported"),
    Block::Bullets(&[
        "Right-to-left layouts: the arrow keys always follow left-to-right order.",
        "Rendering a Toggle Group inside a Toolbar (Base UI's shared toolbar focus): Toolbar is not ported yet.",
        "Touch targets (`pointer-coarse:after:min-h-11`): GPUI has no coarse-pointer media query.",
    ]),
];
