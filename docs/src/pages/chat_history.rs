//! Página Chat History — extensão do coss-gpui (não existe no coss ui): a
//! conversa em lista virtual com páginas, citações e mídia. Exemplos
//! próprios, montados só com componentes do coss-gpui.

use std::time::Duration;

use coss_gpui::kit::{AnyElement, App, IntoElement, ParentElement, Styled, Window, div, px};
use coss_gpui::{Button, ButtonSize, ButtonVariant, ChatHistory};

use crate::mock_chat;
use crate::page::{Block, Preview};

const USAGE: &str = r#"struct Messages { /* the app's database */ }

impl ChatHistorySource for Messages {
    type Message = Rc<Message>;
    type Key = u64;

    fn key(message: &Rc<Message>) -> u64 { message.id }
    fn latest(&self, limit: usize, cx: &mut App) -> Task<ChatSlice<Rc<Message>>> { … }
    fn older(&self, before: &u64, limit: usize, cx: &mut App) -> Task<ChatSlice<Rc<Message>>> { … }
    fn newer(&self, after: &u64, limit: usize, cx: &mut App) -> Task<ChatSlice<Rc<Message>>> { … }
    fn around(&self, target: &u64, before: usize, after: usize, cx: &mut App)
        -> Task<Option<ChatSlice<Rc<Message>>>> { … }
}

let history = cx.new(|cx| ChatHistory::new(Messages::open(chat_id), cx));

// In render:
ChatHistory::conversation(&history, "chat", "Conversation with Maya", "Jump to latest",
    move |row, window, cx| render_message(row, window, cx))

// A new message, an edit, a jump to a quote:
history.update(cx, |h, cx| h.push(message, cx));
history.update(cx, |h, cx| h.update(&id, |m| m.reactions.push(r), cx));
history.update(cx, |h, cx| h.jump_to(quoted_id, cx));   // smooth glide, then highlight

// Jump to a message without the trip (a search result, a starred message):
history.update(cx, |h, cx| h.reveal(message_id, cx));    // centered and highlighted at once
let history = cx.new(|cx| ChatHistory::new_at(Messages::open(chat_id), message_id, cx)); // open there"#;

/// Bloco "Long conversation" da página Chat (extensão): a mesma conversa
/// de teste, mais baixa, com o salto para uma citação antiga.
pub fn history_tile(window: &mut Window, cx: &mut App) -> AnyElement {
    let history = mock_chat::history(
        "chat-feature-history-model",
        100_000,
        Duration::from_millis(150),
        window,
        cx,
    );
    let rows = history.clone();
    let jump = history.clone();
    let status = mock_chat::status("chat-feature-history-status", &history, window, cx);
    div()
        .flex()
        .flex_col()
        .w_full()
        .gap(px(12.))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(8.))
                .child(
                    Button::new("chat-feature-history-jump")
                        .variant(ButtonVariant::Outline)
                        .size(ButtonSize::Xs)
                        .label("Jump to #25,000")
                        .on_click(move |_, _, cx| {
                            jump.update(cx, |h, cx| {
                                h.jump_to(25_000, cx);
                            })
                        }),
                )
                .child(status),
        )
        .child(
            div()
                .h(px(360.))
                .w_full()
                .flex()
                .flex_col()
                .child(ChatHistory::conversation(
                    &history,
                    "chat-feature-history",
                    "Long conversation",
                    "Jump to latest",
                    move |row, window, cx| mock_chat::render_row(&rows, None, row, window, cx),
                )),
        )
        .into_any_element()
}

pub const BLOCKS: &[Block] = &[
    Block::Title {
        title: "Chat History",
        description: "A conversation of any length: only the messages near the screen are built, older pages load as you scroll up, quotes jump to the quoted message, and photos, videos, stickers and locations keep their size before they load.",
    },
    // O quadro de 450 px das páginas de componente cortaria a conversa: o
    // quadro da vitrine cresce com o exemplo.
    Block::Showcase(Preview {
        id: "chat-history-hero",
        width: None,
        code: r#"ChatHistory::conversation(&history, "chat-history", "Conversation", "Jump to latest",
    move |row, window, cx| render_row(&history, row, window, cx))"#,
        render: |_, window, cx| {
            let history = mock_chat::history(
                "chat-history-hero",
                100_000,
                Duration::from_millis(150),
                window,
                cx,
            );
            let rows = history.clone();
            let jump = history.clone();
            let deleted = history.clone();
            let status = mock_chat::status("chat-history-status", &history, window, cx);
            div()
                .flex()
                .flex_col()
                .w_full()
                .gap(px(12.))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(8.))
                        .child(
                            Button::new("chat-history-jump")
                                .variant(ButtonVariant::Outline)
                                .size(ButtonSize::Sm)
                                .label("Jump to message #25,000")
                                .on_click(move |_, _, cx| {
                                    jump.update(cx, |h, cx| {
                                        h.jump_to(25_000, cx);
                                    })
                                }),
                        )
                        // A citada foi apagada depois de citada: a janela em
                        // volta dela volta sem ela, e a conversa fica onde
                        // estava.
                        .child(coss_gpui::probe::wrap(
                            Button::new("chat-history-jump-deleted")
                                .variant(ButtonVariant::Outline)
                                .size(ButtonSize::Sm)
                                .label("Jump to a deleted message")
                                .on_click(move |_, _, cx| {
                                    coss_gpui::probe::note("jump to a deleted message");
                                    deleted.update(cx, |h, cx| {
                                        h.source().delete(40_000);
                                        h.jump_to(40_000, cx);
                                    })
                                }),
                            || "chat-history-jump-deleted".into(),
                            "jump-button",
                            None,
                            true,
                        ))
                        .child(status),
                )
                .child(div().h(px(640.)).w_full().flex().flex_col().child(
                    mock_chat::conversation_with_reply(
                        "chat-history-conversation",
                        &rows,
                        "Conversation with Maya, Jordan and Alex",
                        window,
                        cx,
                    ),
                ))
                .into_any_element()
        },
    }),
    Block::Text(
        "Not part of coss ui: a coss-gpui extension. coss ui builds every message of a conversation; a real conversation has tens of thousands and comes from a database page by page. ChatHistory keeps a window of loaded messages and draws it with the ported ChatConversation in a virtual list (the GPUI `list` that Zed uses for its conversations). The media pieces (Chat Media) go in ChatMessage::attachment and are built from the ported Avatar image, Skeleton, Button, Badge, Spinner, Slider (as a waveform) and Progress.",
    ),
    Block::H2("Usage"),
    Block::Code(USAGE),
    Block::H2("Behavior"),
    Block::Bullets(&[
        "Only the rows within 1000 px of the visible area are built and measured; the others keep their measured height.",
        "Scrolling to within 25 rows of the top of the window loads the previous page (50 messages). The page is inserted before the first visible row and the list keeps its anchor by index, so nothing on screen moves.",
        "`jump_to` scrolls smoothly to the quoted message and centers it, like the coss chat demo's `scrollIntoView({ block: \"center\", behavior: \"smooth\" })`, but slower so the reader can follow: 450 ms plus 150 ms per screen of distance, up to 900 ms. When it arrives the message is highlighted for 2 s (the ring fades in over 200 ms, stays and fades out over the last 500 ms; coss pulses it for 420 ms). With reduced motion it jumps and the ring stays still. From far away the list jumps next to it and animates the last stretch. The latest request wins: a page or quote fetch in flight is cancelled. A message that is not loaded is fetched with a window around it (`around`), so jumping 50,000 messages back costs one page, not a thousand. While that window does not reach the end of the conversation, new messages are counted instead of shown, the jump-to-latest button stays visible, scrolling down loads the next pages, and the button reloads the end.",
        "The window holds at most 1500 messages; past that, the ones on the far side of the screen are dropped and fetched again if the reader goes back. A message pushed while a new window is loading waits for it.",
        "Each row of the demo has the action toolbar (shown on hover: the reaction picker, reply and the More menu with Copy text and Delete for me) and the reaction chips, as in the coss chat demo. Replying shows a bar above the composer with the quoted content (Chat Reply page); the message stays in place, and sending appends the new one quoting it. Apps that use ChatHistory run the same reference behavior suite as this page (`coss_gpui::script::CONVERSATION_SUITE`): hover, react, quote, reply (with the content of every message type), menu, voice, files, dragging the scrollbar thumb to the top, the middle and the end, fast wheel scrolling, older pages, jump to latest, the pointer over every control changing nothing's size or position, and icons and text centered in the buttons.",
        "Rows not measured yet are measured a few per frame (up to 8 and 0.8 ms), nearest to the screen first, right after each page enters (GPUI fork fix 31), so the scrollbar reaches its final size on its own: hovering or grabbing it never changes it. Dragging the thumb keeps it under the pointer, and while the thumb is held no page enters or leaves the window (it would change the list height under the pointer). Releasing at the top loads the previous page without moving the screen.",
        "The edges fade where content is hidden (the ScrollArea `scrollFade`, 24 px growing with the hidden distance) in the color of the surface the conversation sits on (`surface`, default `popover` as in the coss chat window).",
        "Each page comes with one more message on each side that is not drawn, so the first and last rows know whether their neighbor is from the same day and sender: a row never changes when the neighboring page arrives.",
        "While the conversation scrolls, the date of the first visible message floats at the top (`sticky_date`), as in WhatsApp, and fades away 1.2 s after scrolling stops.",
        "Photos, video posters, stickers and maps get their final size from the width and height sent with the message before they load (`media_size`), so a row never changes height when its image arrives. A row whose content changes (an edit, a reaction) goes through `update`, which measures only that row again.",
        "Downloaded photos are decoded off the UI thread, two at a time, at the size of the box they are shown in (at the screen scale, with up to 25% to spare) instead of their full size: a 4000 × 3000 phone photo takes 1 MB instead of 48. They live in a MediaImageCache with a memory budget (64 MB by default): images not drawn for a while leave memory and the GPU atlas. GPUI's default cache keeps every image, at full size, forever.",
    ]),
    Block::H2("API Reference"),
    Block::Table {
        head: &["Item", "Description"],
        rows: &[
            &[
                "ChatHistorySource",
                "latest, older, newer, around: async pages from the app, oldest first, with at_start / at_end.",
            ],
            &[
                "ChatHistory::new(source, cx)",
                "Starts at the end of the conversation.",
            ],
            &[
                "ChatHistory::conversation(&entity, id, label, jump_label, render)",
                "The conversation element. render gets a ChatRow (the message, the previous and next loaded ones, highlighted, first_in_conversation).",
            ],
            &[
                "push / update / remove",
                "A new message at the end, a changed message (re-measured), a removed message.",
            ],
            &[
                "jump_to(key) / scroll_to_latest()",
                "Scroll to a quote (loading around it) or to the end (reloading it when needed).",
            ],
            &[
                "ChatImage, ChatVideo, ChatSticker, ChatLocation, ChatVoice, ChatDocument",
                "Media for a ChatMessage, given to ChatMessage::attachment: it fills the bubble with 4 px around and the caption keeps the text padding. MediaDownload shows the download button or the Spinner. See the Chat Media page.",
            ],
            &[
                "ChatHistoryView: overlay, inactive, paused, empty, sticky_date, surface",
                "A layer over the conversation, the conversation behind it, pausing the follow-the-end, the empty state, the floating date, and the surface the conversation sits on (the edge fade and the jump button use it).",
            ],
            &[
                "ChatHistory::source()",
                "The app's source, where a sent message is added before push.",
            ],
            &[
                "ChatConversation::rows, ChatScroll::virtualized",
                "The virtual conversation on its own, without the paging model.",
            ],
            &[
                "ScrollArea::variable_list",
                "The coss scroll area around a GPUI list of rows of different heights.",
            ],
        ],
    },
    Block::H2("Not ported"),
    Block::Bullets(&[
        "The coss `sticky top-4` date pill needs the day's group as one element; in the list each message is its own row. The pill is drawn inline at the start of each day, and `sticky_date` floats the current day while scrolling instead.",
        "The scrollbar thumb covers the loaded window, not the whole conversation (as in WhatsApp and Telegram): reaching the top loads the previous page.",
        "Home and End reach the ends of the loaded window, not of the conversation.",
        "Scrolling does not close an open menu or reaction picker (`use-chat-popup-dismissal.ts` is not ported).",
        "Keyboard scrolling in the virtual list moves without the 150 ms keyboard animation.",
        "The `before:`/`after:` gradients of `chat-conversation.tsx` (ported in ChatConversation, used by the coss demos): this conversation uses the ScrollArea scroll fade instead (`ChatConversation::scroll_fade`), which grows with the hidden distance.",
    ]),
];
