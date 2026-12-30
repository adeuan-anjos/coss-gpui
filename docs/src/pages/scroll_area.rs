//! Página Scroll Area — mesmo roteiro de coss.com/ui/docs/components/scroll-area.

use coss_gpui::kit::{
    AnyElement, App, FontWeight, IntoElement, ParentElement as _, SharedString, Styled as _, div,
    prelude::FluentBuilder as _, px,
};
use coss_gpui::{ScrollArea, theme::ActiveTheme as _, theme::radius};

use crate::page::{Block, Preview};

const TAGS_CODE: &str = r#"ScrollArea::new("tags")
    .h(px(256.))
    .rounded(px(10.))
    .border_1()
    .border_color(theme.border)
    .child(div().px(px(16.)).py(px(8.))
        .child(div().mb(px(8.)).font_weight(FontWeight::MEDIUM).child("Tags"))
        .child(div().flex().flex_col().gap(px(4.))
            .children((0..50).map(|i| div().child(format!("v1.0.0-alpha.{i}"))))))"#;

/// `h-64 rounded-lg border` com a lista de 50 versões.
fn tags(id: &'static str, fade: bool, cx: &App) -> AnyElement {
    let border = cx.theme().border;
    ScrollArea::new(id)
        .h(px(256.))
        .rounded(px(radius::LG))
        .border_1()
        .border_color(border)
        .scroll_fade(fade)
        // Rastro de depuração (`COSS_DOCS_TRACE_SCROLL`) da primeira área.
        .when_some(
            crate::script::trace_area().filter(|_| id == "scroll-hero-area"),
            |this, handle| this.track_scroll(&handle),
        )
        .child(
            div()
                .px(px(16.))
                .py(px(8.))
                .child(
                    div()
                        .mb(px(8.))
                        .font_weight(FontWeight::MEDIUM)
                        .text_size(px(14.))
                        .line_height(px(20.))
                        .child("Tags"),
                )
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(4.))
                        .text_size(px(14.))
                        .line_height(px(20.))
                        .children(
                            (0..50).map(|i| {
                                div().child(SharedString::from(format!("v1.0.0-alpha.{i}")))
                            }),
                        ),
                ),
        )
        .into_any_element()
}

/// `max-w-96 rounded-lg border` com 20 cartões de `w-32 h-20`.
fn cards(id: &'static str, gutter: bool, cx: &App) -> AnyElement {
    let theme = cx.theme();
    ScrollArea::new(id)
        .max_w(px(384.))
        .h_auto()
        .rounded(px(radius::LG))
        .border_1()
        .border_color(theme.border)
        .scrollbar_gutter(gutter)
        .child(
            div()
                .flex()
                .gap(px(16.))
                .p(px(16.))
                .children((0..20).map(|i| {
                    div()
                        .flex()
                        .flex_shrink_0()
                        .items_center()
                        .justify_center()
                        .h(px(80.))
                        .w(px(128.))
                        .rounded(px(radius::MD))
                        .bg(theme.muted)
                        .child(
                            div()
                                .font_weight(FontWeight::MEDIUM)
                                .text_size(px(14.))
                                .line_height(px(20.))
                                .child(SharedString::from(format!("Item {}", i + 1))),
                        )
                })),
        )
        .into_any_element()
}

/// Linhas da lista virtual (`h-7`, 28 px cada).
const ROWS: usize = 10_000;

const VIRTUAL_CODE: &str = r#"ScrollArea::new("versions")
    .h(px(256.))
    .rounded(px(10.))
    .border_1()
    .border_color(theme.border)
    .content_padding(4.)
    .virtualized(10_000, |range, _, _| {
        range.map(|i| {
            div().h(px(28.)).px(px(12.)).flex().items_center()
                .child(format!("v1.0.0-alpha.{i}"))
        }).collect()
    })"#;

/// A lista de 10 000 versões: só as linhas visíveis são montadas.
fn versions(cx: &App) -> AnyElement {
    let border = cx.theme().border;
    ScrollArea::new("scroll-virtual-area")
        .h(px(256.))
        .rounded(px(radius::LG))
        .border_1()
        .border_color(border)
        .content_padding(4.)
        .virtualized(ROWS, |range, _, _| {
            range
                .map(|i| {
                    div()
                        .h(px(28.))
                        .px(px(12.))
                        .flex()
                        .items_center()
                        .text_size(px(14.))
                        .line_height(px(20.))
                        .child(SharedString::from(format!("v1.0.0-alpha.{i}")))
                })
                .collect()
        })
        .into_any_element()
}

const ALICE: &str = "Just as suddenly as it had begun, the sensation stopped, leaving Alice feeling slightly disoriented. She looked around and realized that the room hadn't changed at all - it was she who had grown smaller, shrinking down to a fraction of her previous size. Alice felt herself growing larger and larger, filling up the entire room until she feared she might burst. The sensation was both thrilling and terrifying, as if she were expanding beyond the confines of her own body. She wondered if this was what it felt like to be a balloon, swelling with air until it could hold no more. Alice peered into the mirror, her reflection staring back at her with an air of mischief. She wondered what it would be like to step through the glass and into the world beyond, where everything seemed to be topsy-turvy and nothing was quite as it seemed. It's no use going back to yesterday, because I was a different person then, reflected Alice.";

pub const BLOCKS: &[Block] = &[
    Block::Title {
        title: "Scroll Area",
        description: "A native scroll container with custom scrollbars.",
    },
    Block::Preview(Preview {
        id: "scroll-hero",
        width: Some(256.),
        code: TAGS_CODE,
        render: |_, _, cx| tags("scroll-hero-area", false, cx),
    }),
    Block::H2("Installation"),
    Block::Text("Part of `coss-gpui`; see the Button page for the dependency."),
    Block::H2("Usage"),
    Block::Code("use coss_gpui::ScrollArea;"),
    Block::Code(
        r#"ScrollArea::new("area")
    .h(px(200.))
    .child(content)"#,
    ),
    Block::Text(
        "The mouse wheel scrolls smoothly, like Chrome: each notch moves 100 px along an ease-in-out curve of 100–200 ms, and notches in quick succession continue the running animation at its current speed (a port of Chromium's scroll animation in our GPUI fork). Touchpad gestures follow the fingers without animation, as in the browser. The scrollbars follow Base UI: a 6 px track 4 px from the edge, a thumb sized to the visible fraction (16 px minimum), shown while the pointer is inside or the content is scrolling, and hidden 300 ms later. Drag the thumb or click the track to jump.",
    ),
    Block::H2("API Reference"),
    Block::H3("ScrollArea"),
    Block::Table {
        head: &["Method", "Type", "Default", "Description"],
        rows: &[
            &[
                "scroll_fade",
                "bool",
                "false",
                "Fades the edges where more content is available (24 px)",
            ],
            &[
                "scrollbar_gutter",
                "bool",
                "false",
                "Reserves 10 px for the scrollbar when content overflows",
            ],
            &[
                "fill",
                "bool",
                "false",
                "Content fills at least the whole area, for flex layouts",
            ],
            &[
                "clamp_content_min_width",
                "bool",
                "true",
                "Content width follows the area (wide children still scroll)",
            ],
            &[
                "track_scroll",
                "&ScrollHandle",
                "-",
                "Reads or sets the scroll position (ignored by virtualized, which uses track_list_scroll)",
            ],
            &[
                "surface",
                "Hsla",
                "--background",
                "Color behind the area, used by scroll_fade",
            ],
            &[
                "max_height",
                "f32",
                "-",
                "Follows the content height up to this value, then scrolls (max-h-* with overflow-y-auto)",
            ],
            &[
                "list",
                "bool",
                "false",
                "Children sit directly in the scrolling element, one per row, so ScrollHandle::scroll_to_item finds them; vertical only",
            ],
            &[
                "virtualized",
                "usize, Fn(Range<usize>, &mut Window, &mut App) -> Vec<impl IntoElement>",
                "-",
                "coss-gpui extension: a virtual list of rows of the same height; only the visible ones are built",
            ],
            &[
                "track_list_scroll",
                "&UniformListScrollHandle",
                "-",
                "With virtualized: reads the position or brings a row into view (scroll_to_item)",
            ],
            &[
                "content_padding",
                "f32",
                "0.",
                "Padding inside the scrolled content; the scrollbar stays at the edge",
            ],
            &[
                "Styled",
                "-",
                "-",
                "Size, border and radius of the root, like className",
            ],
        ],
    },
    Block::H3("ScrollAreaViewport"),
    Block::Text("The scrolling viewport, created by ScrollArea."),
    Block::H3("ScrollAreaScrollbar"),
    Block::Text("Vertical and horizontal scrollbars, painted on top of the content."),
    Block::H3("ScrollAreaThumb"),
    Block::Text("`rounded-full bg-foreground/20`."),
    Block::H3("ScrollAreaCorner"),
    Block::Text("With both scrollbars, each track stops 6 px before the corner."),
    Block::H2("Examples"),
    Block::H3("Scroll Fade"),
    Block::Preview(Preview {
        id: "scroll-fade",
        width: Some(256.),
        code: r#"ScrollArea::new("tags").scroll_fade(true) /* … */"#,
        render: |_, _, cx| tags("scroll-fade-area", true, cx),
    }),
    Block::H3("Horizontal Scroll"),
    Block::Preview(Preview {
        id: "scroll-horizontal",
        width: None,
        code: r#"ScrollArea::new("cards")
    .max_w(px(384.))
    .rounded(px(10.))
    .border_1()
    .border_color(theme.border)
    .child(div().flex().gap(px(16.)).p(px(16.)).children((0..20).map(|i| {
        div().flex_shrink_0().w(px(128.)).h(px(80.)).rounded(px(8.)).bg(theme.muted)
            .flex().items_center().justify_center()
            .child(format!("Item {}", i + 1))
    })))"#,
        render: |_, _, cx| cards("scroll-horizontal-area", false, cx),
    }),
    Block::H3("Scrollbar Gutter"),
    Block::Preview(Preview {
        id: "scroll-gutter",
        width: None,
        code: r#"ScrollArea::new("cards").scrollbar_gutter(true) /* … */"#,
        render: |_, _, cx| cards("scroll-gutter-area", true, cx),
    }),
    Block::H3("Both Scrollbars"),
    Block::Preview(Preview {
        id: "scroll-both",
        width: None,
        code: r#"ScrollArea::new("text")
    .h(px(320.))
    .w(px(320.))
    .rounded(px(10.))
    .border_1()
    .border_color(theme.border)
    .child(div().min_w(px(400.)).p(px(16.)).child(ALICE))"#,
        render: |_, _, cx| {
            let border = cx.theme().border;
            ScrollArea::new("scroll-both-area")
                .h(px(320.))
                .w(px(320.))
                .rounded(px(radius::LG))
                .border_1()
                .border_color(border)
                .child(
                    div()
                        .min_w(px(400.))
                        .p(px(16.))
                        // `<p>` sem classe de texto: o corpo da página
                        // (`text-base`, 16 px em linha de 24).
                        .text_size(px(16.))
                        .line_height(px(24.))
                        .child(ALICE),
                )
                .into_any_element()
        },
    }),
    Block::H3("Virtualized list"),
    Block::Text(
        "Not part of coss ui: a coss-gpui extension. In the browser, a long list in an `overflow-y-auto` is cheap; in GPUI every child is built and laid out on each frame. `virtualized(count, render)` turns the viewport into GPUI's `uniform_list`: `render` only gets the range of rows on screen (plus the first row, built to measure the height), so 10 or 10,000 rows cost the same per frame. Every row must have the same height, above zero; give rows a fixed height (`h(px(28.))`), since the first row is measured at its natural width and wrapped text would change the height. The scrollbars, the wheel and the keyboard are the same as in a plain area; it scrolls vertically only.",
    ),
    Block::Preview(Preview {
        id: "scroll-virtual",
        width: Some(256.),
        code: VIRTUAL_CODE,
        render: |_, _, cx| versions(cx),
    }),
    Block::H3("Fill viewport (flex layouts)"),
    Block::Text(
        "Use `fill(true)` when the content must take the whole height of the area, for example a flex column with a footer pinned to the bottom.",
    ),
    Block::H3("Overscroll contain"),
    Block::Text(
        "The wheel scrolls the innermost area that can still move; at its end, the page around it continues, like the browser's scroll chaining (a fix in our GPUI fork). `overscrollContain`, which stops that chaining, has no equivalent yet.",
    ),
    Block::H3("Keyboard"),
    Block::Text(
        "An area with overflow joins the Tab order (`tabIndex=0` in Base UI) and shows the focus ring. Arrows scroll 40 px, Page Up/Down and Space scroll 87.5% of the height, Home and End go to the edges, as in Chrome, and each key glides there in 150 ms with the same ease-in-out curve as the wheel; keys pressed in quick succession add to the running animation. At an edge the key goes on to the scroll area around it. Space scrolls only while the area itself has focus; on a button or field inside it, Space belongs to them.",
    ),
    Block::H3("Content min-width"),
    Block::Text(
        "By default the content is as wide as the area and wider children scroll horizontally. `clamp_content_min_width(false)` lets the content grow to its natural width instead.",
    ),
    Block::H3("Keyboard"),
    Block::Text(
        "The area is a Tab stop: the arrows, Page Up, Page Down, Space, Home and End scroll it. With the focus on something inside, the key belongs to that control first (the arrows of a Toolbar move between its buttons), and only the keys it leaves scroll the area. At the edge, the area around it scrolls.",
    ),
    Block::H2("Not ported"),
    Block::Bullets(&[
        "`overscrollContain`: the wheel always chains to the scroll area around it once this one reaches its edge.",
        "`transition-shadow`: the viewport's focus ring appears at once instead of fading in over 150 ms.",
        "`scrollFade`'s `mask-image`: the fade is a gradient in the `surface` color over the content, so it only matches the original on a plain surface.",
        "`rounded-[inherit]` clipping: the content is clipped to a rectangle, not to the rounded corners.",
        "`ScrollAreaViewport`, `ScrollAreaScrollbar`, `ScrollAreaThumb` and `ScrollAreaCorner` as separate parts: ScrollArea builds them itself and they cannot be restyled one by one.",
    ]),
];
