//! Página Chat Reply — extensão do coss-gpui (não existe no coss ui): o
//! estado da resposta da demonstração do chat do coss numa peça só, para a
//! documentação e os aplicativos ligarem responder do mesmo jeito.

use std::time::Duration;

use coss_gpui::kit::{AnyElement, App, IntoElement, ParentElement, Styled, Window, div, px};

use crate::mock_chat;
use crate::page::{Block, Preview};

const USAGE: &str = r#"let reply = cx.new(|_| ChatReplyState::<u64>::new());

// Each row: the bubble box, lifted while replying, and the reply button.
ChatMessage::new(id, side)
    .bubble_reference(reply.read(cx).bubble(&key))
    .lifted(reply.read(cx).is_lifted(&key))
    .actions(ChatMessageActionToolbar::new(toolbar_id, "Message actions").reply(
        "Reply to Maya", "Reply",
        move |window, cx| {
            if reply.update(cx, |r, cx| r.start(key, first_in_group, cx)) {
                composer_input.update(cx, |input, cx| input.focus(window, cx));
            }
        },
    ))

// The conversation: the lifted message above the composer.
let focused = reply.read(cx).is_focused();
// The whole message body: quote, text and the attachment (or the bare
// sticker); the avatar only where the conversation draws avatars.
let preview = ChatReplyState::preview(&reply, "chat", side, author, "Reply to Maya",
    "Cancel reply", avatar, body_above, cx)
    .map(|preview| preview.attachment(photo).children(caption));
ChatHistory::conversation(&history, "chat", "Conversation", "Jump to latest", render_row)
    .inactive(focused)
    .paused(focused)
    .overlay(preview)

// Sending: the quoted message for the new one; Escape: cancel.
let quoted = reply.update(cx, |r, cx| r.sent(cx));
reply.update(cx, |r, cx| r.cancel(cx));
// Deleted while lifted: there is no bubble to go back to.
reply.update(cx, |r, cx| r.removed(&key, cx));"#;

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
        description: "Reply to a message: it lifts out of its bubble above the composer, the composer takes the focus, and sending quotes it.",
    },
    Block::Showcase(Preview {
        id: "chat-reply-hero",
        width: None,
        code: USAGE,
        render: |_, window, cx| demo(window, cx),
    }),
    Block::Text(
        "Not part of coss ui: a coss-gpui extension. The coss chat demo keeps the reply state in its app code (`replyTo`, `replyFocus`, the dismissal and the bubble boxes). ChatReplyState holds that state for a ChatHistory, so every app wires replying the same way, and is built from the ported ChatReplyPreview, ChatReplyTarget and ChatReplyDismissal.",
    ),
    Block::H2("Usage"),
    Block::Code(USAGE),
    Block::H2("Behavior"),
    Block::Bullets(&[
        "Hover a message and press the reply button: the message leaves its bubble (350 ms, as in coss) and stays above the composer with \"Reply to …\" and a cancel button; the conversation behind is blurred, inactive and does not follow new messages.",
        "Enter sends: the new message quotes the lifted one, which slides down and fades. Escape, the cancel button or a click on the blurred conversation puts it back in its bubble, measured again on the way out (as coss does) so it lands exactly where the bubble is.",
        "The lifted message is the same message: quote, text and attachment (photo, video, voice, document, location; a sticker without a bubble), the same width and height as in its place.",
        "Fixes of the original, in its own design: the avatar column is reserved only when an avatar is given, as ChatMessageLayout does (in a conversation without avatars the lifted message moved 36 px to the side); the attachment goes up with the message (only the text did).",
        "The overlay takes the surface the conversation sits on (`ChatReplyPreview::surface`, an extension); coss uses `popover`, the color of its chat window.",
        "Run by the reference behavior suite (`reply` and `reply-content` in `coss_gpui::script::CONVERSATION_SUITE`) on this page, on Chat History and in apps: for each message type, the lifted message must have the box and the parts of the one in place, no message may move while it is open, and cancelling must land it on its bubble.",
    ]),
    Block::H2("API Reference"),
    Block::Table {
        head: &["Item", "Description"],
        rows: &[
            &[
                "ChatReplyState::bubble(&key)",
                "The bubble box of a row, for ChatMessage::bubble_reference.",
            ],
            &[
                "start(key, first_in_group, cx)",
                "Lifts the message (false if its bubble was not drawn yet).",
            ],
            &[
                "cancel(cx) / sent(cx)",
                "Puts it back, or sends: returns the replied key for the new message's quote.",
            ],
            &[
                "replying() / focused() / is_focused() / is_lifted(&key)",
                "The replied message, the lifted one (until its exit ends), and per row.",
            ],
            &[
                "removed(&key, cx)",
                "The message was deleted: if it was lifted, the reply ends and it slides down and fades.",
            ],
            &[
                "ChatReplyState::preview(&entity, id, side, author, label, cancel_label, avatar, body, cx)",
                "The ChatReplyPreview for ChatHistoryView::overlay, with cancel, the exit and the source box wired.",
            ],
            &[
                "ChatReplyPreview::attachment(element) / bare(true)",
                "The attachment of the lifted message, as ChatMessage::attachment (children before it above, after it below), or its bare content.",
            ],
        ],
    },
];
