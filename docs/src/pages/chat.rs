//! Página Chat — as peças de coss.com/ui/chat (`registry/default/chat`).

use coss_gpui::kit::{AnyElement, IntoElement, ParentElement as _, SharedString, Styled as _, div};
use coss_gpui::{
    Avatar, ChatAlign, ChatBubble, ChatDatePill, ChatDeliveryIndicator, ChatJumpToLatestButton,
    ChatMessage, ChatMessageText, ChatTypingIndicator, ChatUnreadDivider, DeliveryStatus,
};

use crate::page::{Block, Preview};
use crate::pages::util::{col, photo, row};

fn time(text: &'static str) -> AnyElement {
    div().child(SharedString::from(text)).into_any_element()
}

fn incoming(text: &'static str, first: bool) -> ChatMessage {
    let message = ChatMessage::new(ChatAlign::Start)
        .bubble(ChatBubble::message(false, first).child(ChatMessageText::new(text)));
    if first {
        message
            .avatar(Avatar::new().size(28.).image(photo(1)).fallback("NE"))
            .header("Nadia")
    } else {
        message.avatar(div())
    }
}

fn status_label(status: DeliveryStatus) -> &'static str {
    match status {
        DeliveryStatus::Sending => "Sending",
        DeliveryStatus::Sent => "Sent",
        DeliveryStatus::Delivered => "Delivered",
        DeliveryStatus::Read => "Read",
        DeliveryStatus::Failed => "Failed to send",
    }
}

fn outgoing(text: &'static str, first: bool, status: DeliveryStatus) -> ChatMessage {
    ChatMessage::new(ChatAlign::End)
        .bubble(ChatBubble::message(true, first).child(ChatMessageText::new(text)))
        .footer([
            time("10:42"),
            ChatDeliveryIndicator::new(text, status, status_label(status)).into_any_element(),
        ])
}

pub const BLOCKS: &[Block] = &[
    Block::Title {
        title: "Chat",
        description: "Building blocks for conversations: bubbles, date pill, unread divider, delivery indicator, typing indicator and message layout.",
    },
    Block::Preview(Preview {
        id: "chat-hero",
        width: Some(420.),
        code: r#"col(4.)
    .child(ChatDatePill::new("Today"))
    .child(ChatMessage::new(ChatAlign::Start)
        .avatar(Avatar::new().size(28.).image(nadia).fallback("NE"))
        .header("Nadia")
        .bubble(ChatBubble::message(false, true)
            .child(ChatMessageText::new("Did you see the new composer?"))))
    .child(ChatMessage::new(ChatAlign::End)
        .bubble(ChatBubble::message(true, true)
            .child(ChatMessageText::new("Yes! Shipping it today.")))
        .footer([time("10:42"), ChatDeliveryIndicator::new("hero-read", DeliveryStatus::Read, "Read").into_any_element()]))
    .child(ChatUnreadDivider::new("2 unread messages"))
    .child(ChatTypingIndicator::new("typing", "Nadia is typing…"))"#,
        render: |_, _, _| {
            col(4.)
                .w_full()
                .child(ChatDatePill::new("Today"))
                .child(incoming("Did you see the new composer?", true))
                .child(incoming("It feels so much faster.", false))
                .child(outgoing(
                    "Yes! Shipping it today.",
                    true,
                    DeliveryStatus::Read,
                ))
                .child(ChatUnreadDivider::new("2 unread messages"))
                .child(incoming("Nice, @you did great work.", true))
                .child(ChatTypingIndicator::new(
                    "chat-hero-typing",
                    "Nadia is typing…",
                ))
                .into_any_element()
        },
    }),
    Block::H2("Installation"),
    Block::Text(
        "Part of `coss-gpui`. These are the pieces from coss ui's chat registry; the message list, scrolling and composer are up to the app (for example `ScrollArea` and `InputGroup` with a `Textarea`).",
    ),
    Block::H2("Usage"),
    Block::Code("use coss_gpui::{ChatAlign, ChatBubble, ChatMessage, ChatMessageText};"),
    Block::Code(
        r#"ChatMessage::new(ChatAlign::End)
    .bubble(ChatBubble::message(true, true).child(ChatMessageText::new("Hello")))"#,
    ),
    Block::H2("API Reference"),
    Block::H3("ChatBubble"),
    Block::Table {
        head: &["Method", "Type", "Default", "Description"],
        rows: &[
            &[
                "align",
                "ChatAlign",
                "Start",
                "Side of the message; sets which top corner is small",
            ],
            &[
                "variant",
                "ChatBubbleVariant",
                "Default",
                "Default (foreground/12, sent) or Muted (foreground/4, received)",
            ],
            &[
                "grouped",
                "bool",
                "false",
                "A follow-up in a group: all corners round",
            ],
            &[
                "message",
                "(outgoing, first_in_group)",
                "-",
                "ChatMessageBubble: align, variant and grouping in one call",
            ],
        ],
    },
    Block::H3("ChatMessage"),
    Block::Table {
        head: &["Method", "Type", "Default", "Description"],
        rows: &[
            &["new", "ChatAlign", "-", "Start (received) or End (sent)"],
            &[
                "avatar",
                "impl IntoElement",
                "-",
                "ChatMessageAvatar, a 28 px column",
            ],
            &[
                "header",
                "SharedString",
                "-",
                "ChatMessageHeader: sender name",
            ],
            &[
                "content",
                "impl IntoElement",
                "-",
                "ChatMessageContent: bubbles, 4 px apart",
            ],
            &[
                "footer",
                "elements",
                "-",
                "ChatMessageFooter: time, delivery status",
            ],
        ],
    },
    Block::H3("ChatMessageText"),
    Block::Text("`text-sm leading-[1.55]`; `mentions([...])` makes `@name` medium weight."),
    Block::H2("Examples"),
    Block::H3("Bubbles"),
    Block::Preview(Preview {
        id: "chat-bubbles",
        width: Some(360.),
        code: r#"ChatBubble::message(false, true).child(ChatMessageText::new("First received"))
ChatBubble::message(false, false).child(ChatMessageText::new("Grouped received"))
ChatBubble::message(true, true).child(ChatMessageText::new("First sent"))"#,
        render: |_, _, _| {
            col(8.)
                .w_full()
                .child(row(0.).child(
                    ChatBubble::message(false, true).child(ChatMessageText::new("First received")),
                ))
                .child(
                    row(0.).child(
                        ChatBubble::message(false, false)
                            .child(ChatMessageText::new("Grouped received")),
                    ),
                )
                .child(row(0.).justify_end().child(
                    ChatBubble::message(true, true).child(ChatMessageText::new("First sent")),
                ))
                .into_any_element()
        },
    }),
    Block::H3("Delivery Indicator"),
    Block::Preview(Preview {
        id: "chat-delivery",
        width: None,
        code: r#"ChatDeliveryIndicator::new("sending", DeliveryStatus::Sending, "Sending")
ChatDeliveryIndicator::new("sent", DeliveryStatus::Sent, "Sent")
ChatDeliveryIndicator::new("delivered", DeliveryStatus::Delivered, "Delivered")
ChatDeliveryIndicator::new("read", DeliveryStatus::Read, "Read")
ChatDeliveryIndicator::new("failed", DeliveryStatus::Failed, "Failed to send")"#,
        render: |_, _, _| {
            row(12.)
                .children(
                    [
                        DeliveryStatus::Sending,
                        DeliveryStatus::Sent,
                        DeliveryStatus::Delivered,
                        DeliveryStatus::Read,
                        DeliveryStatus::Failed,
                    ]
                    .map(|status| {
                        ChatDeliveryIndicator::new(
                            status_label(status),
                            status,
                            status_label(status),
                        )
                    }),
                )
                .into_any_element()
        },
    }),
    Block::H3("Jump to Latest"),
    Block::Preview(Preview {
        id: "chat-jump",
        width: None,
        code: r#"ChatJumpToLatestButton::new("jump", "New messages")"#,
        render: |_, _, _| {
            ChatJumpToLatestButton::new("chat-jump-button", "New messages").into_any_element()
        },
    }),
    Block::H3("Typing Indicator"),
    Block::Preview(Preview {
        id: "chat-typing",
        width: None,
        code: r#"ChatTypingIndicator::new("typing", "Nadia is typing…")"#,
        render: |_, _, _| {
            ChatTypingIndicator::new("chat-typing-indicator", "Nadia is typing…").into_any_element()
        },
    }),
    Block::H3("Mentions"),
    Block::Preview(Preview {
        id: "chat-mentions",
        width: Some(320.),
        code: r#"ChatMessageText::new("Thanks @ana and @bruno.s!").mentions(["ana", "bruno.s"])"#,
        render: |_, _, _| {
            ChatBubble::message(false, true)
                .child(
                    ChatMessageText::new("Thanks @ana and @bruno.s, see you tomorrow.")
                        .mentions(["ana", "bruno.s"]),
                )
                .into_any_element()
        },
    }),
    Block::H2("Not ported"),
    Block::Bullets(&[
        "`ChatDatePill` blurs what scrolls behind it (`backdrop-blur-xs`); GPUI has no backdrop blur, so the pill is 90% opaque without blur.",
        "Bubble entrance and attention animations scale the bubble; GPUI cannot scale elements.",
        "`ChatDatePill`'s `sticky top-4`: the pill scrolls away with the messages instead of staying 16 px from the top of the conversation.",
        "`ChatTypingIndicator`'s `role=\"status\"`: assistive technology does not announce the typing notice.",
        "`ChatTypingIndicator`'s `visible` and its enter/exit transition (height and opacity over 200 ms, bubble scale from 92%): the indicator appears and disappears at once, wherever it is placed.",
        "`ChatTypingIndicator` under reduced motion: the original stops the dots; here they keep bouncing.",
        "Reaction chip and picker, reply preview, message actions and the composer editor (`ui/composer.tsx`) are not ported yet.",
    ]),
];
