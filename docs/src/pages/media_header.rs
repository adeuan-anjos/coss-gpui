//! Página Media Viewer Header — extensão do coss-gpui (não existe no coss
//! ui).

use std::rc::Rc;

use coss_gpui::icon::IconName;
use coss_gpui::kit::{
    AnyElement, Context, IntoElement, ParentElement as _, Styled as _, Window, div,
};
use coss_gpui::{HeaderAction, MediaViewerHeader};

use crate::app::DocsApp;
use crate::page::{Block, Preview};

fn action(part: &'static str, icon: IconName, label: &'static str) -> HeaderAction {
    HeaderAction {
        part,
        icon,
        label: label.into(),
        on_click: Rc::new(move |_, _| coss_gpui::probe::note(part)),
    }
}

fn full(_: &DocsApp, _: &mut Window, _: &mut Context<DocsApp>) -> AnyElement {
    div()
        .w_full()
        .child(
            MediaViewerHeader::new("media-header-demo", "Maya")
                .subtitle("Today at 14:32")
                .position(Some("3 of 7".into()))
                .action(action("save", IconName::Download, "Save"))
                .action(action(
                    "open-external",
                    IconName::ExternalLink,
                    "Open in default app",
                ))
                .close(action("close", IconName::X, "Close")),
        )
        .into_any_element()
}

fn compact(_: &DocsApp, _: &mut Window, _: &mut Context<DocsApp>) -> AnyElement {
    div()
        .w_full()
        .child(
            MediaViewerHeader::new("media-header-compact", "Maya")
                .subtitle("Today at 14:32")
                .position(Some("3 of 7".into()))
                .height(40.)
                .close(action("close", IconName::X, "Close")),
        )
        .into_any_element()
}

pub const BLOCKS: &[Block] = &[
    Block::Title {
        title: "Media Viewer Header",
        description: "Not part of coss ui. Who sent the attachment, when, its position in the gallery, the actions and close.",
    },
    Block::Text(
        "A coss-gpui extension made of ported components: the Avatar, the name in `text-sm font-medium`, the date and the position in `text-xs text-muted-foreground` (the ChatMessageInfo texts), and ghost icon Buttons with Tooltips. The actions do not depend on the kind of attachment, so nothing in the header moves when the viewer goes from a photo to a video or a PDF. When the viewer covers the window, the header takes the title bar's place: `height` gives it the app's title bar height (under 48 px the avatar is height − 12 and the buttons are `icon-sm`, with the same gap above, below and at the right edge), and `drag_region` makes the free space drag the window.",
    ),
    Block::H2("Usage"),
    Block::Code("use coss_gpui::{HeaderAction, MediaViewerHeader};"),
    Block::Code(
        "MediaViewerHeader::new(\"header\", name).subtitle(date).position(Some(\"3 of 7\".into())).action(save).close(close).height(40.).drag_region(true)",
    ),
    Block::H2("Examples"),
    Block::H3("Default"),
    Block::Preview(Preview {
        id: "media-header-demo",
        width: None,
        code: "MediaViewerHeader::new(\"header\", \"Maya\").subtitle(\"Today at 14:32\").position(Some(\"3 of 7\".into())).action(save).action(open).close(close)",
        render: full,
    }),
    Block::H3("In a 40 px title bar"),
    Block::Preview(Preview {
        id: "media-header-compact",
        width: None,
        code: "MediaViewerHeader::new(\"header\", \"Maya\").height(40.).close(close)",
        render: compact,
    }),
    Block::H2("API Reference"),
    Block::Table {
        head: &["Method", "Type", "Default", "Description"],
        rows: &[
            &[
                "new",
                "impl Into<ElementId>, impl Into<SharedString>",
                "-",
                "The id and the sender's name",
            ],
            &[
                "avatar",
                "Option<ImageSource>",
                "initials",
                "The sender's picture",
            ],
            &[
                "subtitle",
                "impl Into<SharedString>",
                "-",
                "When it was sent",
            ],
            &[
                "position",
                "Option<SharedString>",
                "None",
                "The position in the gallery, after the date",
            ],
            &[
                "action",
                "HeaderAction",
                "-",
                "An action before close (part, icon, label, on_click)",
            ],
            &["close", "HeaderAction", "-", "Close, always last"],
            &[
                "height",
                "f32",
                "56.",
                "The app's title bar height when it covers it",
            ],
            &[
                "drag_region",
                "bool",
                "false",
                "The free space drags the window",
            ],
            &[
                "end",
                "Option<AnyElement>",
                "None",
                "An element after close (window controls)",
            ],
        ],
    },
];
