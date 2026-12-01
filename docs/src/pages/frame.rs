//! Página Frame — mesmo roteiro de coss.com/ui/docs/components/frame.

use coss_gpui::kit::{App, FontWeight, IntoElement, ParentElement, Styled, div, px};
use coss_gpui::{
    ActiveTheme as _, Frame, FrameDescription, FrameFooter, FrameHeader, FramePanel, Separator,
};

use crate::page::{Block, Preview};

/// `<h2 className="font-semibold text-sm">` + `<p className="text-muted-foreground text-sm">`.
fn section(title: &'static str, cx: &App) -> impl IntoElement {
    div()
        .child(
            div()
                .text_size(px(14.))
                .line_height(px(20.))
                .font_weight(FontWeight::SEMIBOLD)
                .child(title),
        )
        .child(
            div()
                .text_size(px(14.))
                .line_height(px(20.))
                .text_color(cx.theme().muted_foreground)
                .child("Section description"),
        )
}

fn header() -> FrameHeader {
    FrameHeader::new()
        .title("Section header")
        .description("Brief description about the section")
}

pub const BLOCKS: &[Block] = &[
    Block::Title {
        title: "Frame",
        description: "A framed container for grouping related information.",
    },
    // p-frame-1
    Block::Preview(Preview {
        id: "frame-hero",
        // `**:data-[slot=preview]:w-full` do registro: a largura do conteúdo
        // do preview (686 px), não a do Frame encolhido (achado da comparação
        // numérica: o exemplo tinha 276 px).
        width: Some(768.),
        code: r#"Frame::new()
    .header(FrameHeader::new().title("Section header").description("Brief description about the section"))
    .panel(FramePanel::new().child(/* Section title + description */))
    .footer(FrameFooter::new().child(FrameDescription::new("Footer")))"#,
        render: |_, _, cx| {
            Frame::new()
                .header(header())
                .panel(FramePanel::new().child(section("Section title", cx)))
                .footer(FrameFooter::new().child(FrameDescription::new("Footer")))
                .into_any_element()
        },
    }),
    Block::H2("Installation"),
    Block::Text("Part of `coss-gpui`; see the Button page for the dependency."),
    Block::H2("Usage"),
    Block::Code(
        "use coss_gpui::{Frame, FrameDescription, FrameFooter, FrameHeader, FramePanel, FrameTitle};",
    ),
    Block::Code(
        r#"Frame::new()
    .header(FrameHeader::new().title("Title").description("Description"))
    .panel(FramePanel::new().child("Content"))
    .footer(FrameFooter::new().child("Footer"))"#,
    ),
    Block::H2("API Reference"),
    Block::H3("Frame"),
    Block::Text(
        "The main container component for grouping related information. Two panels in a row get 4 px between them.",
    ),
    Block::H3("FramePanel"),
    Block::Text(
        "A panel container for frame content. `padding(f32)` replaces the 20 px padding (`className=\"p-0\"`).",
    ),
    Block::H3("FrameHeader"),
    Block::Text(
        "Header section for the frame; `title` and `description` add a FrameTitle and a FrameDescription.",
    ),
    Block::H3("FrameTitle"),
    Block::Text("Title text for the frame header."),
    Block::H3("FrameDescription"),
    Block::Text("Description text for the frame header."),
    Block::H3("FrameFooter"),
    Block::Text("Footer section for the frame."),
    Block::H2("Examples"),
    Block::H3("Separated Panels"),
    Block::Text("By default, multiple panels are separated with spacing between them."),
    // p-frame-3
    Block::Preview(Preview {
        id: "frame-separated",
        width: Some(768.),
        code: r#"Frame::new()
    .header(/* … */)
    .panel(FramePanel::new().child(/* Separated panel */))
    .panel(FramePanel::new().child(/* Separated panel */))"#,
        render: |_, _, cx| {
            Frame::new()
                .header(header())
                .panel(FramePanel::new().child(section("Separated panel", cx)))
                .panel(FramePanel::new().child(section("Separated panel", cx)))
                .into_any_element()
        },
    }),
    Block::H3("Stacked Panels"),
    // p-frame-4
    Block::Preview(Preview {
        id: "frame-stacked",
        width: None,
        code: r#"Frame::new()
    .header(/* … */)
    .panel(FramePanel::new().padding(0.)
        .child(div().p(px(20.)).child(/* Stacked panel */))
        .child(Separator::horizontal())
        .child(div().p(px(20.)).child(/* Stacked panel */)))"#,
        render: |_, _, cx| {
            Frame::new()
                .header(header())
                .panel(
                    FramePanel::new()
                        .padding(0.)
                        .child(div().p(px(20.)).child(section("Stacked panel", cx)))
                        .child(Separator::horizontal())
                        .child(div().p(px(20.)).child(section("Stacked panel", cx))),
                )
                .into_any_element()
        },
    }),
    Block::H2("Not ported"),
    Block::Bullets(&[
        "Collapsible frame (p-frame-2): Collapsible is not ported yet.",
        "`bg-clip-padding`: GPUI paints the panel fill under its border, so the translucent border shows the panel color instead of the frame color.",
        "The 4 px gap between consecutive panels applies to panels added with `panel()`; panels passed through `child()` are not recognized.",
    ]),
];
