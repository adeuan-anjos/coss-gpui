//! Página Chat Album — extensão do coss-gpui (não existe no coss ui).

use std::time::Duration;

use coss_gpui::kit::{
    AnyElement, Context, ImageSource, IntoElement, ParentElement as _, Styled as _, Window, div, px,
};
use coss_gpui::{ChatAlbum, ChatAlbumItem, ChatMessage, ChatMessageText, ChatSide};

use crate::app::DocsApp;
use crate::mock_chat;
use crate::page::{Block, Preview};

fn file(name: String) -> ImageSource {
    mock_chat::file_source(name)
}

/// `count` peças: fotos e, a cada terceira, um vídeo.
fn items(id: &'static str, count: usize) -> Vec<ChatAlbumItem> {
    (0..count)
        .map(|i| {
            let item = if i % 3 == 2 {
                ChatAlbumItem::video(
                    file(format!("poster-{}.png", i % 6)),
                    Duration::from_secs(14 + i as u64 * 31),
                )
                .label("Video")
            } else {
                ChatAlbumItem::photo(file(format!("photo-{}.png", (i * 5) % 12))).label("Photo")
            };
            item.on_click(move |_, _, _| coss_gpui::probe::note(&format!("{id}-open-{i}")))
        })
        .collect()
}

fn album(
    id: &'static str,
    count: usize,
    side: ChatSide,
    caption: Option<&'static str>,
) -> AnyElement {
    let mut message = ChatMessage::new(id, side)
        .attachment(ChatAlbum::new(format!("{id}-album")).items(items(id, count)));
    if let Some(caption) = caption {
        message = message.child(ChatMessageText::new(caption));
    }
    message.into_any_element()
}

fn two(_: &DocsApp, _: &mut Window, _: &mut Context<DocsApp>) -> AnyElement {
    album("album-two", 2, ChatSide::Outgoing, None)
}

fn three(_: &DocsApp, _: &mut Window, _: &mut Context<DocsApp>) -> AnyElement {
    album("album-three", 3, ChatSide::Incoming, None)
}

fn four(_: &DocsApp, _: &mut Window, _: &mut Context<DocsApp>) -> AnyElement {
    album("album-four", 4, ChatSide::Outgoing, Some("The whole trip"))
}

fn many(_: &DocsApp, _: &mut Window, _: &mut Context<DocsApp>) -> AnyElement {
    div()
        .flex()
        .flex_col()
        .w_full()
        .gap(px(16.))
        .child(album("album-many", 9, ChatSide::Outgoing, None))
        .into_any_element()
}

pub const BLOCKS: &[Block] = &[
    Block::Title {
        title: "Chat Album",
        description: "Not part of coss ui. Photos and videos sent together, in one grid inside a chat message.",
    },
    Block::Text(
        "A coss-gpui extension made of ported components: each piece is a ChatImage or a ChatVideo with a fixed frame, the \"+N\" veil is the Drawer backdrop with a large default Badge. Each piece opens its own media; the veil has no gesture, so a click on it opens the fourth piece.",
    ),
    Block::H2("Layout rules"),
    Block::Text(
        "The grid is as wide as a single photo (280 px) with 2 px between pieces. Two pieces: 139 × 186 each, side by side. Three: 280 × 139 on top and two 139 × 139 below. Four or more: a 2 × 2 grid of 139 × 139, the fourth covered by \"+N\" when there are more. Only the corners that touch the edge of the grid follow the bubble's corners; the inner ones are square.",
    ),
    Block::H2("Usage"),
    Block::Code("use coss_gpui::{ChatAlbum, ChatAlbumItem};"),
    Block::Code(
        "ChatMessage::new(id, side).attachment(\n    ChatAlbum::new(\"album\")\n        .item(ChatAlbumItem::photo(photo).on_click(open))\n        .item(ChatAlbumItem::video(poster, duration).on_click(play)),\n)",
    ),
    Block::H2("Examples"),
    Block::H3("Two"),
    Block::Preview(Preview {
        id: "album-two",
        width: Some(480.),
        code: "ChatAlbum::new(\"album\").items([photo, photo])",
        render: two,
    }),
    Block::H3("Three"),
    Block::Preview(Preview {
        id: "album-three",
        width: Some(480.),
        code: "ChatAlbum::new(\"album\").items([photo, photo, video])",
        render: three,
    }),
    Block::H3("Four, with a caption"),
    Block::Preview(Preview {
        id: "album-four",
        width: Some(480.),
        code: "ChatMessage::new(id, side)\n    .attachment(ChatAlbum::new(\"album\").items(four))\n    .child(ChatMessageText::new(\"The whole trip\"))",
        render: four,
    }),
    Block::H3("More than four"),
    Block::Preview(Preview {
        id: "album-many",
        width: Some(480.),
        code: "ChatAlbum::new(\"album\").items(nine)",
        render: many,
    }),
    Block::H2("API Reference"),
    Block::Table {
        head: &["Method", "Type", "Default", "Description"],
        rows: &[
            &[
                "new",
                "impl Into<SharedString>",
                "-",
                "Prefix of the measured parts",
            ],
            &[
                "item / items",
                "ChatAlbumItem",
                "-",
                "ChatAlbumItem::photo(image) or ChatAlbumItem::video(poster, duration), with label and on_click",
            ],
            &[
                "corners",
                "MediaCorners",
                "InBubble",
                "The outer corners (Bare when the album is the whole message)",
            ],
        ],
    },
];
