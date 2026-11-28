//! Página Badge — mesmo roteiro de coss.com/ui/docs/components/badge.

use coss_gpui::kit::IntoElement;
use coss_gpui::{Badge, BadgeSize, BadgeVariant, IconName};

use crate::page::{Block, Preview};

fn variant(id: &'static str, variant: BadgeVariant) -> coss_gpui::kit::AnyElement {
    Badge::new(id)
        .variant(variant)
        .label("Badge")
        .into_any_element()
}

pub const BLOCKS: &[Block] = &[
    Block::Title {
        title: "Badge",
        description: "A badge or a component that looks like a badge.",
    },
    Block::Preview(Preview {
        id: "badge-hero",
        width: None,
        code: r#"Badge::new("badge").label("Badge")"#,
        render: |_, _, _| variant("badge-hero-badge", BadgeVariant::Default),
    }),
    Block::H2("Installation"),
    Block::Text("Part of `coss-gpui`; see the Button page for the dependency."),
    Block::H2("Usage"),
    Block::Code("use coss_gpui::Badge;"),
    Block::Code(r#"Badge::new("badge").label("Badge")"#),
    Block::H2("Link"),
    Block::Text(
        "Use `href` to make a badge a link: it gets a pointer cursor, a focus ring and the link role. `on_click` alone makes it a button. The Default, Destructive, Outline and Secondary variants also darken on hover; the status variants (Error, Info, Success, Warning) keep their background, as in the original.",
    ),
    Block::Code(r#"Badge::new("badge").href("https://coss.com").label("Badge")"#),
    Block::H2("API Reference"),
    Block::H3("Badge"),
    Block::Table {
        head: &["Method", "Type", "Default", "Description"],
        rows: &[
            &[
                "variant",
                "BadgeVariant",
                "Default",
                "Default, Destructive, Error, Info, Outline, Secondary, Success, Warning",
            ],
            &[
                "size",
                "BadgeSize",
                "Default",
                "Sm (16 px), Default (18 px) or Lg (22 px)",
            ],
            &["label", "SharedString", "-", "Text"],
            &["icon", "IconName", "-", "12 px Lucide icon at 80% opacity"],
            &["href / on_click", "-", "-", "Makes the badge interactive"],
            &[
                "radius",
                "f32",
                "6 (4 in Sm)",
                "Corner radius; f32::INFINITY for a pill",
            ],
        ],
    },
    Block::H2("Examples"),
    Block::H3("Outline"),
    Block::Preview(Preview {
        id: "badge-outline",
        width: None,
        code: r#"Badge::new("badge").variant(BadgeVariant::Outline).label("Badge")"#,
        render: |_, _, _| variant("badge-outline-badge", BadgeVariant::Outline),
    }),
    Block::H3("Secondary"),
    Block::Preview(Preview {
        id: "badge-secondary",
        width: None,
        code: r#"Badge::new("badge").variant(BadgeVariant::Secondary).label("Badge")"#,
        render: |_, _, _| variant("badge-secondary-badge", BadgeVariant::Secondary),
    }),
    Block::H3("Destructive"),
    Block::Preview(Preview {
        id: "badge-destructive",
        width: None,
        code: r#"Badge::new("badge").variant(BadgeVariant::Destructive).label("Badge")"#,
        render: |_, _, _| variant("badge-destructive-badge", BadgeVariant::Destructive),
    }),
    Block::H3("Info"),
    Block::Preview(Preview {
        id: "badge-info",
        width: None,
        code: r#"Badge::new("badge").variant(BadgeVariant::Info).label("Badge")"#,
        render: |_, _, _| variant("badge-info-badge", BadgeVariant::Info),
    }),
    Block::H3("Success"),
    Block::Preview(Preview {
        id: "badge-success",
        width: None,
        code: r#"Badge::new("badge").variant(BadgeVariant::Success).label("Badge")"#,
        render: |_, _, _| variant("badge-success-badge", BadgeVariant::Success),
    }),
    Block::H3("Warning"),
    Block::Preview(Preview {
        id: "badge-warning",
        width: None,
        code: r#"Badge::new("badge").variant(BadgeVariant::Warning).label("Badge")"#,
        render: |_, _, _| variant("badge-warning-badge", BadgeVariant::Warning),
    }),
    Block::H3("Error"),
    Block::Preview(Preview {
        id: "badge-error",
        width: None,
        code: r#"Badge::new("badge").variant(BadgeVariant::Error).label("Badge")"#,
        render: |_, _, _| variant("badge-error-badge", BadgeVariant::Error),
    }),
    Block::H3("Small"),
    Block::Preview(Preview {
        id: "badge-sm",
        width: None,
        code: r#"Badge::new("badge").size(BadgeSize::Sm).label("Badge")"#,
        render: |_, _, _| {
            Badge::new("badge-sm-badge")
                .size(BadgeSize::Sm)
                .label("Badge")
                .into_any_element()
        },
    }),
    Block::H3("Large"),
    Block::Preview(Preview {
        id: "badge-lg",
        width: None,
        code: r#"Badge::new("badge").size(BadgeSize::Lg).label("Badge")"#,
        render: |_, _, _| {
            Badge::new("badge-lg-badge")
                .size(BadgeSize::Lg)
                .label("Badge")
                .into_any_element()
        },
    }),
    Block::H3("With Icon"),
    Block::Preview(Preview {
        id: "badge-icon",
        width: None,
        code: r#"Badge::new("verified")
    .variant(BadgeVariant::Outline)
    .icon(IconName::Check)
    .label("Verified")"#,
        render: |_, _, _| {
            Badge::new("badge-icon-badge")
                .variant(BadgeVariant::Outline)
                .icon(IconName::Check)
                .label("Verified")
                .into_any_element()
        },
    }),
    Block::H3("With Link"),
    Block::Preview(Preview {
        id: "badge-link",
        width: None,
        code: r#"Badge::new("badge").href("https://coss.com/ui").label("Badge")"#,
        render: |_, _, _| {
            Badge::new("badge-link-badge")
                .href("https://coss.com/ui")
                .label("Badge")
                .into_any_element()
        },
    }),
    Block::H3("With Count"),
    Block::Preview(Preview {
        id: "badge-count",
        width: None,
        code: r#"Badge::new("count").radius(f32::INFINITY).label("7")"#,
        render: |_, _, _| {
            Badge::new("badge-count-badge")
                .radius(f32::INFINITY)
                .label("7")
                .into_any_element()
        },
    }),
    Block::H2("Not ported"),
    Block::Bullets(&[
        "`disabled` (`disabled:pointer-events-none disabled:opacity-64`): an interactive badge cannot be disabled.",
        "`transition-shadow`: the focus ring appears at once instead of fading in over 150 ms.",
        "`render` with any element: only a link (`href`) or a button (`on_click`) is available.",
        "The touch target of `pointer-coarse` (`after:min-h-11 after:min-w-11`): GPUI does not tell coarse pointers apart.",
        "The mobile sizes (`h-5.5`, `text-sm`, 14 px icons below `sm`): only the desktop sizes are ported.",
    ]),
];
