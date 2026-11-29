//! Página Segmented Control — mesmo roteiro de
//! coss.com/ui/docs/components/segmented-control.

use coss_gpui::kit::IntoElement;
use coss_gpui::{SegmentedBehavior, SegmentedControl, SegmentedControlItem, SegmentedControlSize};

use crate::page::{Block, Preview};

/// p-radio-group-7, 8 e 9: Monthly e Yearly, com Monthly marcado.
fn billing(id: &'static str, size: SegmentedControlSize) -> SegmentedControl {
    SegmentedControl::new(id)
        .behavior(SegmentedBehavior::RadioGroup)
        .accessibility_label("Billing period")
        .size(size)
        .default_value("monthly")
        .item(SegmentedControlItem::new("monthly").label("Monthly").grow())
        .item(SegmentedControlItem::new("yearly").label("Yearly").grow())
}

/// p-navigation-1, 2 e 3: três seções com Overview atual.
fn sections(id: &'static str, size: SegmentedControlSize) -> SegmentedControl {
    SegmentedControl::new(id)
        .behavior(SegmentedBehavior::Navigation)
        .accessibility_label("Project sections")
        .size(size)
        .default_value("#overview")
        .item(SegmentedControlItem::new("#overview").label("Overview"))
        .item(SegmentedControlItem::new("#activity").label("Activity"))
        .item(SegmentedControlItem::new("#settings").label("Settings"))
}

const BILLING_CODE: &str = r#"SegmentedControl::new("billing")
    .behavior(SegmentedBehavior::RadioGroup)
    .default_value("monthly")
    .item(SegmentedControlItem::new("monthly").label("Monthly").grow())
    .item(SegmentedControlItem::new("yearly").label("Yearly").grow())"#;

const SECTIONS_CODE: &str = r##"SegmentedControl::new("sections")
    .behavior(SegmentedBehavior::Navigation)
    .default_value("#overview")
    .item(SegmentedControlItem::new("#overview").label("Overview"))
    .item(SegmentedControlItem::new("#activity").label("Activity"))
    .item(SegmentedControlItem::new("#settings").label("Settings"))"##;

pub const BLOCKS: &[Block] = &[
    Block::Title {
        title: "Segmented Control",
        description: "A visual pattern for presenting related choices, navigation destinations, filters, or content views.",
    },
    Block::Preview(Preview {
        id: "segmented-hero",
        width: None,
        code: BILLING_CODE,
        render: |_, _, _| {
            billing("segmented-hero-control", SegmentedControlSize::Default).into_any_element()
        },
    }),
    Block::H2("About"),
    Block::Text(
        "A segmented control is a visual pattern, not a standalone behavior. In coss ui the element passed to `render` provides the semantics, keyboard interactions and state; in coss-gpui `behavior` picks one of the same three primitives, and the control keeps the presentation and the sliding indicator.",
    ),
    Block::H2("Choose the right primitive"),
    Block::Table {
        head: &["Intent", "Use", "Why"],
        rows: &[
            &[
                "Choose one value in a form",
                "SegmentedBehavior::RadioGroup",
                "A mutually exclusive value; the arrow keys move and select, the checked item is the Tab stop.",
            ],
            &[
                "Navigate to another route",
                "SegmentedBehavior::Navigation",
                "Links: every item is a Tab stop, no arrow keys.",
            ],
            &[
                "Apply an exclusive filter or mode",
                "SegmentedBehavior::ToggleGroup",
                "The pressed state of an action that may be cleared: pressing the active item releases it.",
            ],
            &[
                "Switch between related panels",
                "Tabs",
                "Tabs keep their own indicator and add orientation and panel semantics, with the same sizes and surface.",
            ],
        ],
    },
    Block::Text(
        "Choose the primitive from the interaction first. Visual similarity alone is not a reason to pick one.",
    ),
    Block::H2("Installation"),
    Block::Text("Part of `coss-gpui`; see the Button page for the dependency."),
    Block::H2("Usage"),
    Block::Code("use coss_gpui::{SegmentedBehavior, SegmentedControl, SegmentedControlItem};"),
    Block::Code(BILLING_CODE),
    Block::Text("The same control with links, and with an exclusive filter that may be cleared:"),
    Block::Code(SECTIONS_CODE),
    Block::Code(
        r#"SegmentedControl::new("status")
    .item(SegmentedControlItem::new("open").label("Open"))
    .item(SegmentedControlItem::new("closed").label("Closed"))
    .on_change(|value, _, _| { /* None when cleared */ })"#,
    ),
    Block::H2("API Reference"),
    Block::H3("SegmentedControl"),
    Block::Text(
        "The segmented surface (`bg-muted`, 2 px inset, 2 px gap). The indicator slides to the active item over 200 ms with the Tailwind ease-in-out curve and is hidden when no item is active. Before the items are measured (the first frame), the active item paints its own static pill, like coss ui before hydration. Accepts style methods, like `className`.",
    ),
    Block::Table {
        head: &["Method", "Type", "Default", "Description"],
        rows: &[
            &[
                "size",
                "SegmentedControlSize",
                "Default",
                "Item height: Sm (26 px), Default (30 px) or Lg (34 px)",
            ],
            &[
                "behavior",
                "SegmentedBehavior",
                "ToggleGroup",
                "RadioGroup, Navigation or ToggleGroup",
            ],
            &["value", "Option<SharedString>", "-", "Controlled value"],
            &[
                "default_value",
                "SharedString",
                "-",
                "Initial value when the control keeps its own",
            ],
            &[
                "on_change",
                "Fn(Option<SharedString>, &mut Window, &mut App)",
                "-",
                "Receives the new value (None when a Toggle Group is cleared)",
            ],
            &["disabled", "bool", "false", "Disables every item"],
        ],
    },
    Block::H3("SegmentedControlItem"),
    Block::Text(
        "A single segment, identified by its value. Inactive text is `muted-foreground` at 72%, full on hover, `foreground` when active, with a 150 ms color transition; keyboard focus draws a 2 px `ring` outline.",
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
                "grow",
                "-",
                "-",
                "Shares the control's width (`className=\"grow\"`)",
            ],
            &["disabled", "bool", "false", "64% opacity"],
            &[
                "accessibility_label",
                "SharedString",
                "-",
                "Required for icon-only items",
            ],
        ],
    },
    Block::H2("Examples"),
    Block::H3("Small Radio Group"),
    Block::Preview(Preview {
        id: "segmented-radio-sm",
        width: None,
        code: r#"SegmentedControl::new("billing").size(SegmentedControlSize::Sm) /* … */"#,
        render: |_, _, _| {
            billing("segmented-radio-sm-control", SegmentedControlSize::Sm).into_any_element()
        },
    }),
    Block::H3("Default Radio Group"),
    Block::Preview(Preview {
        id: "segmented-radio-default",
        width: None,
        code: BILLING_CODE,
        render: |_, _, _| {
            billing(
                "segmented-radio-default-control",
                SegmentedControlSize::Default,
            )
            .into_any_element()
        },
    }),
    Block::H3("Large Radio Group"),
    Block::Preview(Preview {
        id: "segmented-radio-lg",
        width: None,
        code: r#"SegmentedControl::new("billing").size(SegmentedControlSize::Lg) /* … */"#,
        render: |_, _, _| {
            billing("segmented-radio-lg-control", SegmentedControlSize::Lg).into_any_element()
        },
    }),
    Block::H3("Small Navigation"),
    Block::Preview(Preview {
        id: "segmented-nav-sm",
        width: None,
        code: r#"SegmentedControl::new("sections").size(SegmentedControlSize::Sm) /* … */"#,
        render: |_, _, _| {
            sections("segmented-nav-sm-control", SegmentedControlSize::Sm).into_any_element()
        },
    }),
    Block::H3("Default Navigation"),
    Block::Preview(Preview {
        id: "segmented-nav-default",
        width: None,
        code: SECTIONS_CODE,
        render: |_, _, _| {
            sections(
                "segmented-nav-default-control",
                SegmentedControlSize::Default,
            )
            .into_any_element()
        },
    }),
    Block::H3("Large Navigation"),
    Block::Preview(Preview {
        id: "segmented-nav-lg",
        width: None,
        code: r#"SegmentedControl::new("sections").size(SegmentedControlSize::Lg) /* … */"#,
        render: |_, _, _| {
            sections("segmented-nav-lg-control", SegmentedControlSize::Lg).into_any_element()
        },
    }),
    Block::H2("Not ported"),
    Block::Bullets(&[
        "The `render` prop: behavior is picked with `SegmentedBehavior` instead of passing a Base UI primitive.",
        "Links: Navigation items call `on_change` on click; there is no URL or browser history in GPUI.",
    ]),
];
