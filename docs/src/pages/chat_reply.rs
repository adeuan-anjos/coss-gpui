//! Página Chat Reply — extensão do coss-gpui (não existe no coss ui): o
//! estado da resposta da demonstração do chat do coss numa peça só, para a
//! documentação e os aplicativos ligarem responder do mesmo jeito.

use std::time::Duration;

use coss_gpui::kit::{AnyElement, App, IntoElement, ParentElement, Styled, Window, div, px};

use crate::mock_chat;
use crate::page::{Block, Preview};

const USAGE: &str = r#"let reply = cx.new(|_| ChatReplyState::<u64>::new());

// Each row: the reply button of the action toolbar. The message stays put.
ChatMessage::new(id, side).actions(
    ChatMessageActionToolbar::new(toolbar_id, "Message actions").reply(
        "Reply to Maya", "Reply",
        move |window, cx| {
            reply.update(cx, |r, cx| r.start(key, cx));
            composer_input.update(cx, |input, cx| input.focus(window, cx));
        },
    ),
)

// What a quote shows: text, the attachment-type icon and the thumbnail.
let quote = ChatQuote::new("Maya", "Photo").icon(IconName::Image).thumbnail(photo);

// Above the composer (gap-2.5): the reply bar, with cancel wired.
let bar = ChatReplyState::bar(&reply, "reply-bar", "Reply to Maya", quote, "Cancel reply", cx);
ChatHistory::conversation(&history, "chat", "Conversation", "Jump to latest", render_row)
    .paused(reply.read(cx).replying().is_some());

// The sent message quotes the same content.
let quoted = reply.update(cx, |r, cx| r.sent(cx));
ChatReplyReference::quote("quote", &quote);
// Escape: reply.update(cx, |r, cx| r.cancel(cx));"#;

/// A conversa com resposta: a mesma da página Chat History, menor.
fn demo(window: &mut Window, cx: &mut App) -> AnyElement {
    let history = mock_chat::history(
        "chat-reply-demo-history",
        2_000,
        Duration::from_millis(150),
        window,
        cx,
    );
    div()
        .h(px(520.))
        .w_full()
        .flex()
        .flex_col()
        .child(mock_chat::conversation_with_reply(
            "chat-reply-demo",
            &history,
            "Conversation with Maya, Jordan and Alex",
            window,
            cx,
        ))
        .into_any_element()
}

pub const BLOCKS: &[Block] = &[
    Block::Title {
        title: "Chat Reply",
        description: "Reply to a message: a bar above the composer shows who sent it and what it says, with the thumbnail or the attachment type; the message stays in place, and sending quotes it.",
    },
    Block::Showcase(Preview {
        id: "chat-reply-hero",
        width: None,
        code: USAGE,
        render: |_, window, cx| demo(window, cx),
    }),
    Block::Text(
        "Not part of coss ui: a coss-gpui extension. The coss chat demo lifts the message out of its bubble (ChatReplyPreview, ported, on the Chat Demo page); conversations in apps use this bar instead, so the message never moves and attachments show in the preview. Built from the ported Item (outline, sm), ItemMedia, Button (outline, icon-xs) with Tooltip, and ChatReplyReference.",
    ),
    Block::H2("Usage"),
    Block::Code(USAGE),
    Block::H2("Behavior"),
    Block::Bullets(&[
        "Hover a message and press the reply button: a bar appears above the composer with \"Reply to …\", the quoted text and, for an attachment, its thumbnail (photo, video, sticker, map, document page) or its type icon (voice, document); the composer takes the focus. The message stays where it is.",
        "Enter sends: the new message quotes the same content (ChatReplyReference::quote). Escape or the cancel button removes the bar.",
        "While replying the conversation is paused (`paused`): it holds the row at the top, so no message moves when the bar takes room, even resting at the end; the jump-to-latest button still follows the reader. Cancelling at the end goes back to following it.",
        "Run by the reference behavior suite (`reply` and `reply-content` in `coss_gpui::script::CONVERSATION_SUITE`) on this page, on Chat History and in apps: replying to each message type checks the bar shows its content, and opening and cancelling must not move or resize any message.",
    ]),
    Block::H2("API Reference"),
    Block::Table {
        head: &["Item", "Description"],
        rows: &[
            &[
                "start(key, cx)",
                "Starts replying to the message (the bar appears).",
            ],
            &[
                "cancel(cx) / sent(cx)",
                "Removes the bar, or sends: returns the replied key for the new message's quote.",
            ],
            &["replying()", "The replied message."],
            &[
                "ChatReplyState::bar(&entity, id, label, quote, cancel_label, cx)",
                "The ChatReplyBar for above the composer, with cancel wired (None without a reply).",
            ],
            &[
                "ChatQuote::new(author, text).icon(..).thumbnail(..)",
                "What a quote shows; the same in the bar and in ChatReplyReference::quote.",
            ],
        ],
    },
];
