//! Página Empty — mesmo roteiro de coss.com/ui/docs/components/empty.

use coss_gpui::kit::{IntoElement, ParentElement as _};
use coss_gpui::{
    Button, ButtonSize, ButtonVariant, Empty, EmptyContent, EmptyHeader, EmptyMedia, IconName,
};

use crate::page::{Block, Preview};
use crate::pages::util::row;

// O exemplo principal: porte de `p-empty-1` (o particle do `.mdx`).
const HERO_CODE: &str = r#"Empty::new()
    .header(
        EmptyHeader::new()
            .media(EmptyMedia::icon(IconName::Route))
            .title("No upcoming meetings")
            .description("Create a meeting to get started."),
    )
    .content(
        EmptyContent::new().child(
            div()
                .flex()
                .gap(px(8.))
                .child(Button::new("create").size(ButtonSize::Sm).label("Create meeting"))
                .child(
                    Button::new("docs")
                        .size(ButtonSize::Sm)
                        .variant(ButtonVariant::Outline)
                        .icon(IconName::Book)
                        .label("View docs"),
                ),
        ),
    )"#;

pub const BLOCKS: &[Block] = &[
    Block::Title {
        title: "Empty",
        description: "A container for displaying empty state information.",
    },
    Block::Preview(Preview {
        id: "empty-hero",
        width: None,
        code: HERO_CODE,
        render: |_, _, _| {
            Empty::new()
                .header(
                    EmptyHeader::new()
                        .media(EmptyMedia::icon(IconName::Route))
                        .title("No upcoming meetings")
                        .description("Create a meeting to get started."),
                )
                .content(
                    EmptyContent::new().child(
                        row(8.)
                            .child(
                                Button::new("empty-hero-create")
                                    .size(ButtonSize::Sm)
                                    .label("Create meeting"),
                            )
                            .child(
                                Button::new("empty-hero-docs")
                                    .size(ButtonSize::Sm)
                                    .variant(ButtonVariant::Outline)
                                    .icon(IconName::Book)
                                    .label("View docs"),
                            ),
                    ),
                )
                .into_any_element()
        },
    }),
    Block::H2("Installation"),
    Block::Text("Part of `coss-gpui`; see the Button page for the dependency."),
    Block::H2("Usage"),
    Block::Code(
        "use coss_gpui::{Empty, EmptyContent, EmptyHeader, EmptyMedia, EmptyMediaVariant};",
    ),
    Block::Code(
        r#"Empty::new()
    .header(
        EmptyHeader::new()
            .media(EmptyMedia::icon(IconName::Inbox))
            .title("No data")
            .description("No data found"),
    )
    .content(EmptyContent::new().child(Button::new("add").label("Add data")))"#,
    ),
    Block::H2("API Reference"),
    Block::H3("Empty"),
    Block::Text(
        "The main component of the empty state. Takes the `EmptyHeader` and the `EmptyContent`; style methods work like `className`.",
    ),
    Block::H3("EmptyHeader"),
    Block::Text("Wraps the empty media, title, and description."),
    Block::Table {
        head: &["Method", "Type", "Default", "Description"],
        rows: &[
            &["media", "EmptyMedia", "-", "Icon or other media"],
            &["title", "impl IntoElement", "-", "`EmptyTitle`"],
            &[
                "description",
                "impl IntoElement",
                "-",
                "`EmptyDescription`, 4 px below the title",
            ],
        ],
    },
    Block::H3("EmptyMedia"),
    Block::Text(
        "Displays the media of the empty state, such as an icon or an image. It can also hold other components, such as an avatar.",
    ),
    Block::Table {
        head: &["Method", "Type", "Default", "Description"],
        rows: &[
            &[
                "icon",
                "IconName",
                "-",
                "`variant=\"icon\"` with an 18 px icon",
            ],
            &[
                "variant",
                "EmptyMediaVariant",
                "Default",
                "`Default` or `Icon`",
            ],
            &["surface", "Hsla", "--card", "The card's background"],
            &[
                "margin_bottom",
                "f32",
                "24",
                "An `mb-*` class: as in coss, it also raises the tilted cards",
            ],
        ],
    },
    Block::H3("EmptyTitle"),
    Block::Text("The title of the empty state: `EmptyHeader::title`."),
    Block::H3("EmptyDescription"),
    Block::Text("The description of the empty state: `EmptyHeader::description`."),
    Block::H3("EmptyContent"),
    Block::Text("The content of the empty state, such as a button, input or a link."),
    Block::H2("Not ported"),
    Block::Bullets(&[
        "`text-balance`: GPUI wraps lines greedily, so the last line can be shorter than in the browser.",
        "Link styles inside the description (`[&>a]:underline`): there are no inline links in GPUI text.",
        "`md:py-20` only: the docs window is always wider than `md`, so the smaller `py-12` is not used.",
    ]),
];
