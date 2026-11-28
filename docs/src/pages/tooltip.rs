//! Página Tooltip — mesmo roteiro de coss.com/ui/docs/components/tooltip.

use coss_gpui::kit::IntoElement;
use coss_gpui::{Button, ButtonVariant, IconName, ToggleGroup, ToggleGroupItem, Tooltip};

use crate::page::{Block, Preview};
use crate::pages::util::opened;

pub const BLOCKS: &[Block] = &[
    Block::Title {
        title: "Tooltip",
        description: "A popup that appears when an element is hovered or focused, showing a hint for sighted users.",
    },
    Block::Preview(Preview {
        id: "tooltip-hero",
        width: None,
        code: r#"Tooltip::new("hint", Button::new("hover").variant(ButtonVariant::Outline).label("Hover me"))
    .content("Helpful hint")"#,
        render: |_, _, _| {
            Tooltip::new(
                "tooltip-hero-tip",
                Button::new("tooltip-hero-button")
                    .variant(ButtonVariant::Outline)
                    .label("Hover me"),
            )
            .content("Helpful hint")
            .default_open(opened("tooltip-hero-tip"))
            .into_any_element()
        },
    }),
    Block::H2("Installation"),
    Block::Text("Part of `coss-gpui`; see the Button page for the dependency."),
    Block::H2("Usage"),
    Block::Code("use coss_gpui::Tooltip;"),
    Block::Code(r#"Tooltip::new("hint", trigger).content("Helpful hint")"#),
    Block::Text(
        "The tooltip opens after the pointer rests on the trigger for 600 ms (Base UI's default `delay`) and closes as soon as it leaves, or when the trigger is pressed. It never takes focus.",
    ),
    Block::H2("API Reference"),
    Block::H3("Tooltip"),
    Block::Table {
        head: &["Method", "Type", "Default", "Description"],
        rows: &[
            &[
                "new",
                "id, impl IntoElement",
                "-",
                "The trigger (TooltipTrigger)",
            ],
            &[
                "content / content_element",
                "SharedString / impl IntoElement",
                "-",
                "The popup content (TooltipPopup)",
            ],
            &["side", "Side", "Top", "Top, Bottom, Left or Right"],
            &["align", "Align", "Center", "Start, Center or End"],
            &["side_offset", "f32", "4.", "Distance from the trigger"],
            &["delay", "Duration", "600 ms", "Rest time before opening"],
            &["max_width", "f32", "-", "Maximum popup width"],
            &["disabled", "bool", "false", "Turns the tooltip off"],
        ],
    },
    Block::H2("Examples"),
    Block::H3("Grouped Tooltips"),
    Block::Preview(Preview {
        id: "tooltip-grouped",
        width: None,
        code: r#"ToggleGroup::new("format")
    .default_value(["bold"])
    .multiple(true)
    .item(ToggleGroupItem::new("bold").icon(IconName::Bold).accessibility_label("Toggle bold").tooltip("Bold"))
    .item(ToggleGroupItem::new("italic").icon(IconName::Italic).accessibility_label("Toggle italic").tooltip("Italic"))
    .item(ToggleGroupItem::new("underline").icon(IconName::Underline).accessibility_label("Toggle underline").tooltip("Underline"))"#,
        render: |_, _, _| {
            ToggleGroup::new("tooltip-grouped-group")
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
        "`TooltipProvider` (instant switching between neighbouring tooltips) and `TooltipCreateHandle` (one popup shared by several triggers, the \"Animated Tooltips\" example).",
        "The entry animation fades opacity only; GPUI cannot scale elements, so the original's 98% → 100% scale is skipped.",
        "Opening on keyboard focus: the tooltip follows the pointer only. Base UI also opens it when the trigger receives focus from the keyboard.",
        "After leaving the trigger, the tooltip stays 100 ms so the pointer can reach it; Base UI uses a safe polygon between trigger and popup.",
        "Closing with Escape: the tooltip closes when the pointer leaves. Base UI also closes it on Escape.",
    ]),
];
