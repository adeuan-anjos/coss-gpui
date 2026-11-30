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
let preview = ChatReplyState::preview(&reply, "chat", side, author, "Reply to Maya",
    "Cancel reply", avatar, body, cx);
ChatHistory::conversation(&history, "chat", "Conversation", "Jump to latest", render_row)
    .inactive(focused)
    .paused(focused)
    .overlay(preview)

// Sending: the quoted message for the new one; Escape: cancel.
let quoted = reply.update(cx, |r, cx| r.sent(cx));
reply.update(cx, |r, cx| r.cancel(cx));"#;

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
        "Enter sends: the new message quotes the lifted one, which slides down and fades. Escape, the cancel button or a click on the blurred conversation puts it back in its bubble.",
        "The overlay takes the surface the conversation sits on (`ChatReplyPreview::surface`, an extension); coss uses `popover`, the color of its chat window.",
        "Run by the reference behavior suite (`reply` in `coss_gpui::script::CONVERSATION_SUITE`) on this page, on Chat History and in apps.",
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
                "ChatReplyState::preview(&entity, id, side, author, label, cancel_label, avatar, body, cx)",
                "The ChatReplyPreview for ChatHistoryView::overlay, with cancel and the exit wired.",
            ],
        ],
    },
];
