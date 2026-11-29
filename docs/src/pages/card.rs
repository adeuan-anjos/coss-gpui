//! Página Card — mesmo roteiro de coss.com/ui/docs/components/card.
//!
//! O preview do original (p-card-1) e os demais particles usam Field, Form,
//! Select ou Empty, ainda não portados (seção "Not ported"). Os exemplos
//! ao vivo são os dois trechos de código do próprio `.mdx` (Usage e "CardFrame
//! with header action"), com a largura do p-card-1 (`max-w-xs`) no primeiro.

use coss_gpui::kit::{FontWeight, IntoElement, ParentElement, Styled, div, px};
use coss_gpui::theme::{radius, with_alpha};
use coss_gpui::{
    ActiveTheme as _, Button, ButtonVariant, Card, CardFooter, CardFrame, CardFrameAction,
    CardFrameFooter, CardFrameHeader, CardHeader, CardPanel, IconName,
};

use crate::page::{Block, Preview};

pub const BLOCKS: &[Block] = &[
    Block::Title {
        title: "Card",
        description: "A content container for grouping related information.",
    },
    // Trecho "Usage" do `.mdx` (o p-card-1 precisa de Field e Select).
    Block::Preview(Preview {
        id: "card-hero",
        width: Some(320.),
        code: r#"Card::new()
    .header(CardHeader::new().title("Title").description("Description"))
    .panel(CardPanel::new().child("Content"))
    .footer(CardFooter::new().child("Footer"))"#,
        render: |_, _, _| {
            Card::new()
                .header(CardHeader::new().title("Title").description("Description"))
                .panel(CardPanel::new().child("Content"))
                .footer(CardFooter::new().child("Footer"))
                .into_any_element()
        },
    }),
    Block::H2("Installation"),
    Block::Text("Part of `coss-gpui`; see the Button page for the dependency."),
    Block::H2("Usage"),
    Block::Code(
        "use coss_gpui::{Card, CardDescription, CardFooter, CardHeader, CardPanel, CardTitle};",
    ),
    Block::Code(
        r#"Card::new()
    .header(CardHeader::new().title("Title").description("Description"))
    .panel(CardPanel::new().child("Content"))
    .footer(CardFooter::new().child("Footer"))"#,
    ),
    Block::H3("CardFrame with header action"),
    Block::Text(
        "Use `CardFrame` when you need a framed layout with an action button in the header (e.g. \"Add\", \"Connect\"):",
    ),
    Block::Preview(Preview {
        id: "card-frame-action",
        width: None,
        code: r#"CardFrame::new()
    .header(
        CardFrameHeader::new()
            .title("Project")
            .description("Manage your project settings and configuration")
            .action(CardFrameAction::new().child(
                Button::new("add").variant(ButtonVariant::Outline).icon(IconName::Plus).label("Add"),
            )),
    )
    .card(Card::new().panel(CardPanel::new().child("Content")))"#,
        render: |_, _, _| {
            CardFrame::new()
                .header(
                    CardFrameHeader::new()
                        .title("Project")
                        .description("Manage your project settings and configuration")
                        .action(
                            CardFrameAction::new().child(
                                Button::new("card-frame-action-add")
                                    .variant(ButtonVariant::Outline)
                                    .icon(IconName::Plus)
                                    .label("Add"),
                            ),
                        ),
                )
                .card(Card::new().panel(CardPanel::new().child("Content")))
                .into_any_element()
        },
    }),
    Block::H3("CardFrame with a table"),
    Block::Text(
        "For lists or data grids, the original renders a Table with `variant=\"card\"` inside `CardFrame`. Table is not ported yet.",
    ),
    Block::H2("API Reference"),
    Block::Text(
        "Builders take the parts in order (`header`, `panel`, `footer`, `child`). Style methods (`Styled`) play the role of `className`: they replace the defaults, and the context rules of the original (`pt-0` after a header, `pb-4`/`pt-4` next to a panel) are applied after them, as Tailwind does with `in-*` variants.",
    ),
    Block::H3("Card"),
    Block::Text("Root container for the card."),
    Block::H3("CardHeader"),
    Block::Text(
        "Header section container. `title`, `description` and `action` add a CardTitle, a CardDescription and a CardAction; `border_bottom()` is `className=\"border-b\"`.",
    ),
    Block::H3("CardTitle"),
    Block::Text("Title text for the card."),
    Block::H3("CardDescription"),
    Block::Text("Description text for the card."),
    Block::H3("CardAction"),
    Block::Text(
        "Container for action buttons in the header. Automatically positions to the right.",
    ),
    Block::H3("CardPanel"),
    Block::Text("Main content area of the card (`CardContent` in the original)."),
    Block::H3("CardFooter"),
    Block::Text("Footer section for the card. `border_top()` is `className=\"border-t\"`."),
    Block::H2("CardFrame API Reference"),
    Block::Text(
        "`CardFrame` is an alternative layout for cards that groups a header, content, and footer with consistent styling and clipping. Use it when you need a framed card with optional header actions.",
    ),
    Block::H3("CardFrame"),
    Block::Text(
        "Root container for the framed card layout. Cards added with `card()` cover the frame border, lose their shadow and get `rounded-xl` corners where they touch another part.",
    ),
    Block::H3("CardFrameHeader"),
    Block::Text(
        "Header section for the frame. Contains title, description, and optionally `CardFrameAction`.",
    ),
    Block::H3("CardFrameTitle"),
    Block::Text("Title text for the frame."),
    Block::H3("CardFrameDescription"),
    Block::Text("Description text for the frame."),
    Block::H3("CardFrameAction"),
    Block::Text(
        "Container for action buttons (e.g. \"Add\", \"Edit\") in the header, set with `CardFrameHeader::action`. It sits on the right, vertically centered (`col-start-2`, `row-span-2`, `self-center`, `justify-self-end`). Use it for primary actions that apply to the entire frame.",
    ),
    Block::H3("CardFrameFooter"),
    Block::Text("Footer section for the frame."),
    Block::H3("Outline"),
    Block::Text(
        "Extension: coss ui has no prop for it. `outline(offset, radius, color)` converts an `after:` outline passed as `className`, like the feature tiles of the coss Chat UI page (`after:-inset-[5px] after:rounded-[calc(var(--radius-xl)+4px)] after:border after:border-border/64`). The tile also shows `flex-1`, `min-h-72 flex flex-col justify-center p-5` and `px-5` given through style methods.",
    ),
    Block::Preview(Preview {
        id: "card-frame-outline",
        width: Some(320.),
        code: r#"CardFrame::new()
    .outline(5., radius::XL + 4., with_alpha(theme.border, 0.64))
    .card(Card::new().flex_1().panel(
        CardPanel::new().flex().flex_col().justify_center().min_h(px(288.)).p(px(20.))
            .child("Content"),
    ))
    .footer(CardFrameFooter::new().px(px(20.))
        .child(/* h3 font-medium text-sm */ "Delivery states")
        .child(/* p mt-1 text-muted-foreground text-sm */
            "Sending, delivered, read, and a retry when it fails."))"#,
        render: |_, _, cx| {
            let theme = *cx.theme();
            CardFrame::new()
                .outline(5., radius::XL + 4., with_alpha(theme.border, 0.64))
                .card(
                    Card::new().flex_1().panel(
                        CardPanel::new()
                            .flex()
                            .flex_col()
                            .justify_center()
                            .min_h(px(288.))
                            .p(px(20.))
                            .child("Content"),
                    ),
                )
                .footer(
                    CardFrameFooter::new()
                        .px(px(20.))
                        .child(
                            div()
                                .text_size(px(14.))
                                .line_height(px(20.))
                                .font_weight(FontWeight::MEDIUM)
                                .child("Delivery states"),
                        )
                        .child(
                            div()
                                .mt(px(4.))
                                .text_size(px(14.))
                                .line_height(px(20.))
                                .text_color(theme.muted_foreground)
                                .child("Sending, delivered, read, and a retry when it fails."),
                        ),
                )
                .into_any_element()
        },
    }),
    Block::H2("Not ported"),
    Block::Bullets(&[
        "The original preview and examples (p-card-1 to p-card-10) are forms built with Field, Form and Select; p-card-11 uses Empty. None of these is ported yet.",
        "CardFrame with a table (`has-data-[slot=table-container]` rules): Table is not ported yet.",
        "`render` prop: GPUI has no HTML elements to render as (`<article>` in the Chat UI tiles).",
        "`not-dark:bg-clip-padding` of Card and CardFrame: GPUI paints the fill under the border, so in the light theme the translucent border shows the card color instead of what is behind it (no difference on a white page). Cards inside a CardFrame have no shadow and do clip their fill to the padding box.",
        "CardHeader and CardFrameHeader grids are laid out as a column plus the action on the right: when the action is taller than the text, the browser spreads the extra height over the two rows; here the text stays at the top (CardHeader) or centered as a block (CardFrameHeader).",
        "Card rules from the frame apply before style methods, so a style method on a framed Card wins over them (in the original, only `!` classes do, as in p-card-7).",
    ]),
];
