//! Página Chat UI — mesmo roteiro de `content/docs/(root)/chat.mdx` do coss
//! ui, com os exemplos da vitrine coss.com/ui/chat (`apps/ui/app/chat/*`).

use crate::page::{Block, Preview};
use crate::pages::chat_demo;

const HERO_CODE: &str = r#"// chat_preview(): header, ChatConversation and the composer, in
// `flex h-144 flex-col rounded-2xl border bg-popover shadow-lg/5`.
let scroll = ChatScroll::new("preview-scroll", window, cx);
ChatConversation::new("preview", &scroll, "Preview messages", "Jump to latest").child(
    div().flex().flex_col().pt(px(16.)).children(messages.iter().map(|message| {
        ChatMessage::new(("message", message.id), side)
            .grouped(grouped)
            .author(message.author.name())
            .avatar(member_avatar(message.author))
            .actions(
                ChatMessageActionToolbar::new(("actions", message.id), "Message actions")
                    .reaction_picker(move |toolbar| {
                        ChatReactionPicker::new(("picker", message.id), chat_emoji())
                            .labels("React to message", "React", "Choose a reaction")
                            .popup_anchor(toolbar)
                            .on_select(toggle_reaction)
                    }),
            )
            .child(
                ChatCollapsibleMessage::new(("text", message.id), message.text, side, "Show more", "Show less")
                    .render_text(|text| ChatMessageText::new(text).mentions(handles.clone())),
            )
            .reactions(chips)
            .footer([div().child("10:42").into_any_element(), delivery])
    }))
    .child(ChatTypingIndicator::new("typing", "Maya is typing").visible(typing).pt(px(16.))),
)"#;

const MINIMAL_CODE: &str = r#"let scroll = ChatScroll::new("inline-scroll", window, cx);
div()
    .flex()
    .h(px(384.))
    .flex_col()
    .rounded(px(14.))
    .border_1()
    .border_color(theme.border)
    .bg(theme.popover)
    .child(
        ChatConversation::new("inline", &scroll, "Inline conversation", "Jump to latest").child(
            div().flex().flex_col().gap(px(16.)).pt(px(16.)).children(messages.iter().map(|m| {
                ChatMessage::new(("inline", m.id), m.side)
                    .author("Casey")
                    .avatar(Avatar::new().size(28.).text_size(12.).fallback("C"))
                    .text(m.text.clone())
            })),
        ),
    )
    .child(
        Composer::new(&draft)
            .submit_on_enter(SubmitOnEnter::Desktop)
            .on_submit(move |value, window, cx| {
                let text = composer_text(value).trim().to_string();
                if text.is_empty() {
                    return;
                }
                scroll.set_at_bottom(true);
                messages.update(cx, |messages, cx| {
                    messages.push(Message::outgoing(text));
                    cx.notify();
                });
                draft.update(cx, |draft, cx| draft.clear(window, cx));
            })
            .input(ComposerInput::new().accessibility_label("Inline message").placeholder("Write a message…").plain_text(true))
            .actions(ComposerActions::new().group(
                ComposerActionGroup::new().align(ActionAlign::End).child(ComposerSubmit::new(
                    &draft,
                    Button::new("send").size(ButtonSize::Icon).icon(IconName::ArrowUp)
                        .accessibility_label("Send message"),
                )),
            )),
    )"#;

pub const BLOCKS: &[Block] = &[
    Block::Title {
        title: "Chat UI",
        description: "Install and compose Chat UI, with source references and integration guidance for engineers and agents.",
    },
    Block::Showcase(Preview {
        id: "chat-hero",
        width: Some(448.),
        code: HERO_CODE,
        render: |_, window, cx| chat_demo::hero(window, cx),
    }),
    Block::Text(
        "Chat UI is a family of components for conversations in a drawer, a panel, or a page. The components handle presentation and local interaction; your application owns messages, membership, persistence, and authorization.",
    ),
    Block::Text(
        "Switch between a direct message and a group chat above. All examples use synthetic conversation data.",
    ),
    Block::H2("Start here"),
    Block::Bullets(&[
        "Build a conversation: use `ChatConversation`, `ChatMessage` and the shared `Composer`, then follow the minimal example.",
        "Adapt the examples: the previews on this page are in `docs/src/pages/chat_demo.rs`; read the component map and the application responsibilities.",
        "Working as an agent: every component is one module under `src/chat/`, named after its coss file; the exported Rust API is the contract.",
    ]),
    Block::H2("Install"),
    Block::Text(
        "Part of `coss-gpui`; see the Button page for the dependency. The family uses Avatar, Button, Collapsible, Composer, Empty, Menu, Popover, ScrollArea, Skeleton, Toggle, Toolbar and Tooltip from the same crate.",
    ),
    Block::Code(
        "use coss_gpui::{ChatConversation, ChatMessage, ChatScroll, ChatSide, ChatMessageText};",
    ),
    Block::H2("Minimal conversation"),
    Block::Text(
        "A conversation needs a bounded height, a scroll controller, messages, and a controlled draft. Use the previews for mentions, grouped messages, reactions, and replies.",
    ),
    Block::Code(MINIMAL_CODE),
    Block::Text(
        "In a real application, `on_submit` starts your mutation. Clear the draft after accepting the message into your local send queue. Give each message a stable ID so replacing a pending message with the server response keeps its state.",
    ),
    Block::H2("Component map"),
    Block::Text("Import components from the crate root. There is no global chat provider."),
    Block::Table {
        head: &["Area", "Components", "Responsibility"],
        rows: &[
            &[
                "Conversation",
                "ChatConversation, ChatScroll",
                "Scroll viewport, end following, jump to latest, overlay slot",
            ],
            &[
                "Message",
                "ChatMessage",
                "Incoming/outgoing row, avatar, author, grouping, actions, reactions, footer",
            ],
            &[
                "Surfaces",
                "ChatMessageBubble, ChatBubble, ChatMessageLayout",
                "Standalone previews and custom row compositions",
            ],
            &[
                "Content",
                "ChatMessageText, ChatCollapsibleMessage, ChatReplyReference, ChatForwardedLabel",
                "Mention emphasis, long text, quoted message navigation, forwarded label",
            ],
            &[
                "Composer",
                "Composer",
                "Shared coss Composer: draft, send, adaptive layout",
            ],
            &[
                "Actions",
                "ChatMessageActionToolbar, ChatReactionPicker, ChatReactionChip",
                "Reply/menu controls, emoji selection, reactor list",
            ],
            &[
                "Timeline",
                "ChatDatePill, ChatUnreadDivider, ChatJumpToLatestButton, ChatPinnedMessage",
                "Date markers, unread boundary, latest navigation, pinned message",
            ],
            &[
                "Activity",
                "ChatTypingIndicator, ChatDeliveryIndicator",
                "Typing and delivery presentation",
            ],
            &[
                "People",
                "ChatMemberList, ChatMemberSection, ChatMessageInfo",
                "Member rows and receipt groups with supplied actions",
            ],
            &[
                "States",
                "ChatEmptyState, ChatLoadingState, ChatStatusBar",
                "Joining, unavailable history, loading, connection feedback",
            ],
        ],
    },
    Block::H2("Messages and actions"),
    Block::Text(
        "`ChatMessage` takes a stable id and a `ChatSide`. It accepts `author` and `avatar`, plus `actions`, `reactions`, and `footer`. Set `grouped` for consecutive messages from the same sender; it hides repeated incoming authors and avatars while keeping the avatar column. The first bubble uses a smaller upper corner on its sender's side; grouped bubbles use equal corners.",
    ),
    Block::Text(
        "Grouping and vertical spacing belong to the composition. The previews use 20 px between senders, 4 px within a group, and 12 px after a grouped message with delivery metadata. Show incoming timestamps at the end of a group; outgoing delivery feedback stays per message. `ChatDeliveryIndicator` is a labelled image rather than a live region.",
    ),
    Block::Text(
        "`ChatMessage::text` renders through `ChatMessageText`. For mention emphasis, build `ChatMessageText` with `mentions` containing known handles. Other content passes through unchanged.",
    ),
    Block::Text(
        "`ChatCollapsibleMessage` takes the text, the side, and the show more/less labels. Its default `max_preview_length` is 500; shorter text has no expansion control. Use `render_text` to keep mention formatting in both views. Choose uncontrolled `default_open` or controlled `open`/`on_open_change`, and keep that choice stable.",
    ),
    Block::Text(
        "Use `bubble(false)` for a deleted-message placeholder. The toolbar sits beside the bubble and appears on hover, keyboard focus inside it, or while one of its popups is open.",
    ),
    Block::H3("Reactions"),
    Block::Text(
        "`ChatReactionPicker` takes the options, the selected emojis, `on_select`, and the accessible strings (`labels`). The reactor popup of `ChatReactionChip` opens after a 300 ms hover.",
    ),
    Block::Table {
        head: &["Surface", "Incoming message", "Outgoing message"],
        rows: &[
            &[
                "Picker",
                "popup_align(Align::End)",
                "popup_align(Align::Start)",
            ],
            &[
                "Reactor popup anchored to its chip",
                "popup_align(Align::Start)",
                "popup_align(Align::End)",
            ],
        ],
    },
    Block::Text(
        "`ChatReactionChip` is controlled through `selected`, `count`, and `on_click`; it does not update your reaction data. Supply the emoji and an accessible `label` describing the action and count. Set `animate_entrance` only for newly added chips.",
    ),
    Block::H2("Composer and mentions"),
    Block::Text(
        "Use the shared Composer with a controlled value and `on_submit`. Trim the text, ignore empty drafts, and clear the draft after sending. The previews use the adaptive layout, a round send button, and Enter to send (Shift+Enter for a new line).",
    ),
    Block::H2("Scrolling and replies"),
    Block::Text(
        "Pass the same `ChatScroll` to `ChatConversation`. It follows the end only while the reader is within 64 px of it; new messages, the typing row and expanding text keep the end in view. Call `set_at_bottom(true)` before appending a locally sent message. Incoming messages keep a reader's position when they are reviewing history. Use `reset` when changing rooms, not on every update. With `release_on_scroll_up(true)` (not part of coss ui), going up by any amount lets go of the end, for text that arrives all the time. `on_reach_end` reports scrolling near the bottom, not proof that a recipient read each message.",
    ),
    Block::Text(
        "`ChatReplyReference::on_click` delegates quote navigation to the caller: locate the source, bring it into view, focus it, then set `highlighted` on its message for 420 ms.",
    ),
    Block::H3("Pinned and forwarded messages"),
    Block::Text(
        "Two pieces come from the coss chat demo (`registry/default/chat-demo/`). `ChatPinnedMessage` is the bar between the drawer header and the conversation: a full-width ghost Button with the pin, the label, the truncated text and a chevron. Its `on_click` navigates like a quote. `ChatForwardedLabel` goes first in the bubble content, above the quote. Open the Pinned scenario of the drawer demo under States to see both.",
    ),
    Block::Code(
        r#"ChatPinnedMessage::new("pinned", pinned.text.clone())
    .label("Pinned message")
    .accessibility_label("Jump to pinned message")
    .on_click(move |window, cx| jump(pinned_id, window, cx))

ChatMessage::new(("message", id), side)
    .child(ChatForwardedLabel::new("Forwarded"))
    .child(ChatReplyReference::new(("quote", id), author, preview))"#,
    ),
    Block::H2("State and moderation examples"),
    Block::Table {
        head: &["State", "Timeline and composer", "Recovery"],
        rows: &[
            &[
                "Not joined",
                "Join introduction; no history or composer",
                "Join after eligibility succeeds",
            ],
            &[
                "Joined, empty",
                "Empty conversation with composer",
                "Send the first message",
            ],
            &[
                "Loading",
                "Skeleton and disabled composer",
                "Wait for history",
            ],
            &[
                "Disconnected",
                "Cached history and disabled composer",
                "Reconnect with pending feedback",
            ],
            &["History error", "Empty state; no composer", "Retry history"],
            &[
                "Removed",
                "Empty state; no history or composer",
                "Eligible explicit rejoin",
            ],
        ],
    },
    Block::Text(
        "These are isolated previews, not a state-precedence resolver. In your integration, access denial takes precedence over cached history, a ban over rejoin, and mute over enabling send after reconnect.",
    ),
    Block::H2("Animation"),
    Block::Text(
        "Message highlights draw a ring around the bubble that fades in and out over 420 ms. The typing row grows and fades in over 200 ms, and its dots bounce in a 1.4 s loop. Reaction chips fade in when `animate_entrance` is set; enable it for new arrivals rather than loaded history. Animations respect reduced motion.",
    ),
    Block::H2("Connect your application"),
    Block::Bullets(&[
        "Map data: stable message IDs, sender IDs, display names, timestamps, grouping, and attachment content.",
        "Own delivery: track sending, sent, delivered, read, and failed states from your transport and pass the derived state to `ChatDeliveryIndicator`.",
        "Own mutations: wire send, retry, react, reply, pin, delete, and membership actions to your server. Preserve drafts on failures.",
        "Authorize on the server: hide unavailable actions and recheck every mutation server-side.",
        "Handle subscriptions: drop listeners and pending operations when the room changes.",
        "Supply copy: localize labels, descriptions, timestamps, and empty-state content in your application.",
    ]),
    Block::H2("Before shipping"),
    Block::Text(
        "Check keyboard-only operation, IME input, reduced motion, long drafts, and narrow layouts. Test send and retry failures, removed reply targets, duplicate delivery events, reconnect, and history pagination with your own backend. The previews use local state and timers; they do not persist or transmit messages.",
    ),
    Block::H2("Examples"),
    Block::H3("Replies"),
    Block::Showcase(Preview {
        id: "chat-feature-replies",
        width: Some(434.),
        code: "// Quote a message and jump back to it in one click.\nChatReplyReference::new(\"quote\", \"Maya Chen\", text).on_click(|window, cx| highlight(window, cx))",
        render: |_, window, cx| {
            let content = chat_demo::replies_demo(window, cx);
            chat_demo::feature_tile(
                "Replies",
                "Quote a message and jump back to it in one click.",
                content,
                cx,
            )
        },
    }),
    Block::H3("Reactions"),
    Block::Showcase(Preview {
        id: "chat-feature-reactions",
        width: Some(434.),
        code: "// Hover to react. Hover a chip to see who reacted.\nChatMessage::new(\"m\", ChatSide::Incoming).actions(toolbar).reactions(chips)",
        render: |_, window, cx| {
            let content = chat_demo::reactions_demo(window, cx);
            chat_demo::feature_tile(
                "Reactions",
                "Hover to react. Hover a chip to see who reacted.",
                content,
                cx,
            )
        },
    }),
    Block::H3("Mentions"),
    Block::Showcase(Preview {
        id: "chat-feature-mentions",
        width: Some(434.),
        code: "// Type @ for suggestions, with full keyboard support.
Composer::new(&draft).triggers(vec![ComposerTrigger::new(\"@\", members)])",
        render: |_, window, cx| {
            let content = chat_demo::mentions_demo(window, cx);
            chat_demo::feature_tile(
                "Mentions",
                "Type @ for suggestions, with full keyboard support.",
                content,
                cx,
            )
        },
    }),
    Block::H3("Delivery states"),
    Block::Showcase(Preview {
        id: "chat-feature-delivery",
        width: Some(434.),
        code: "ChatMessage::new(\"m\", ChatSide::Outgoing)\n    .footer([ChatDeliveryIndicator::new(DeliveryStatus::Failed, \"Not sent\").into_any_element()])",
        render: |_, window, cx| {
            let content = chat_demo::delivery_demo(window, cx);
            chat_demo::feature_tile(
                "Delivery states",
                "Sending, delivered, read, and a retry when it fails.",
                content,
                cx,
            )
        },
    }),
    Block::H3("Long messages"),
    Block::Showcase(Preview {
        id: "chat-feature-long",
        width: Some(434.),
        code: "ChatCollapsibleMessage::new(\"long\", text, ChatSide::Incoming, \"Show more\", \"Show less\")",
        render: |_, window, cx| {
            let content = chat_demo::long_message_demo(window, cx);
            chat_demo::feature_tile(
                "Long messages",
                "Long text collapses, keeping its paragraphs and mentions.",
                content,
                cx,
            )
        },
    }),
    Block::H3("Timeline"),
    Block::Showcase(Preview {
        id: "chat-feature-timeline",
        width: Some(434.),
        code: "ChatDatePill::new(\"Today\");\nChatUnreadDivider::new(\"2 new messages\").my(px(0.))",
        render: |_, window, cx| {
            let content = chat_demo::timeline_demo(window, cx);
            chat_demo::feature_tile(
                "Timeline",
                "Dates and an unread marker. Scroll up to jump back.",
                content,
                cx,
            )
        },
    }),
    // Extensões do coss-gpui (não existem no coss): mídia e conversa longa,
    // no mesmo formato de bloco dos recursos do coss.
    Block::H3("Photos and video"),
    Block::Showcase(Preview {
        id: "chat-feature-media",
        width: Some(434.),
        code: "ChatMessage::new(id, side)
    .attachment(ChatImage::new(\"photo\", photo, 1280, 720).on_click(open_viewer))
    .child(ChatMessageText::new(\"The view from the top\"))",
        render: |_, window, cx| {
            let content = crate::pages::chat_media::photos_tile(window, cx);
            chat_demo::feature_tile(
                "Photos and video",
                "Not part of coss ui: photos, videos and stickers keep their size before they load.",
                content,
                cx,
            )
        },
    }),
    Block::H3("Voice and files"),
    Block::Showcase(Preview {
        id: "chat-feature-files",
        width: Some(434.),
        code: "ChatMessage::new(id, side).attachment(
    ChatVoice::new(\"voice\", Duration::from_secs(42)).waveform(samples).on_toggle(play),
);
ChatMessage::new(id, side).attachment(
    ChatDocument::new(\"doc\", \"Quarterly report.pdf\").pages(Some(12)).size(\"2.5 MB\"),
);",
        render: |_, window, cx| {
            let content = crate::pages::chat_media::files_tile(window, cx);
            chat_demo::feature_tile(
                "Voice and files",
                "Not part of coss ui: voice messages, documents and locations.",
                content,
                cx,
            )
        },
    }),
    Block::H3("Long conversation"),
    Block::Showcase(Preview {
        id: "chat-feature-history",
        width: Some(434.),
        code: "ChatHistory::conversation(&history, \"chat\", \"Conversation\", \"Jump to latest\", render_row)",
        render: |_, window, cx| {
            let content = crate::pages::chat_history::history_tile(window, cx);
            chat_demo::feature_tile(
                "Long conversation",
                "Not part of coss ui: 100,000 messages, older pages load as you scroll up.",
                content,
                cx,
            )
        },
    }),
    Block::H3("States"),
    Block::Showcase(Preview {
        // O trecho medido `chat-states` (abas e moldura) fica dentro; abaixo
        // dele, os gatilhos da gaveta do demo.
        id: "chat-states-section",
        width: Some(448.),
        code: "// Loading, empty, offline, errors, and lost access.\nChatLoadingState::new(\"Loading conversation\");\nChatStatusBar::new(\"You’re offline\", \"Your draft is saved here.\");\nChatEmptyState::new(IconName::CircleAlert, \"Couldn’t load the conversation\", \"…\")",
        render: |_, window, cx| chat_demo::states_section(window, cx),
    }),
    Block::Text(
        "The buttons below the states open the complete demo in a drawer, in that scenario: replies, reactions, receipts, message info and group members in nested drawers.",
    ),
    Block::H3("Layouts"),
    Block::Showcase(Preview {
        id: "chat-layouts",
        width: None,
        code: "// The same components in a drawer, a side panel, or a full page.
let drawer = DrawerHandle::create(cx);
DrawerTrigger::new(&drawer, Button::new(\"open\").variant(ButtonVariant::Outline).label(\"Open a real drawer\").icon(IconName::ArrowUpRight))",
        render: |_, window, cx| crate::pages::chat_drawer::layouts(window, cx),
    }),
    Block::H2("Not ported"),
    Block::Bullets(&[
        "In the drawer demo: the confirmations (delete message, remove, ban, leave chat) and the member moderation menu need AlertDialog and the `mic-off` icon, which are not ported yet; the message entrance animation; scrolling to a quoted message.",
        "`:emoji:` suggestions in the composer (`chat-demo-emoji.ts`): only `@` mentions are wired.",
        "The scripted playback of the hero (the typing demo that runs while the preview is in view).",
        "The section headings and the landing layout around the showcase tiles; the layouts frame is as wide as this column (the site uses the full container).",
        "Scale animations: the bubble entrance spring, the attention pulse, the emoji pop of a chip and `active:scale-95` (GPUI does not scale elements).",
        "Quote navigation scrolls nothing into view and does not move focus: the previews only highlight the quoted message.",
        "Popup dismissal on scroll input (`useChatPopupDismissal`): an open picker or menu stays open while the conversation scrolls.",
        "Opening the reaction picker with the mouse moves focus into it (Base UI keeps focus for mouse opens).",
        "A reaction chip does not open its reactor list on keyboard focus, and the reactor popup closes 100 ms after the pointer leaves (150 ms in coss).",
        "Accessible names of the reaction popups and `aria-pressed` on the picker options (the ported Button has no pressed-state API yet); list and heading semantics of `ChatMemberList` and `ChatMemberSection` (GPUI exposes them as groups).",
        "Horizontal scrolling inside a conversation (only the vertical scrollbar is ported).",
        "`ChatCollapsibleMessage` splits the preview at a character, not at a grapheme cluster (`Intl.Segmenter`).",
        "Collapsible `disabled` and `aria-controls` on the trigger.",
        "Toolbar: a `ToggleGroup` inside it keeps its own arrow-key loop, Tab stops on each toolbar item, and `disabled` only stops the arrow keys.",
        "Touch behavior (coarse pointers, long press on a chip).",
        "`ChatMessageActionToolbar` used on its own (outside `ChatMessage`) has no hover group of its own: pass `group` from the row that should reveal it.",
    ]),
];
