//! Página Chat Text — seleção do texto da mensagem (o comportamento do
//! navegador sobre o `<p>` do `chat-message-text.tsx`), links, menu de
//! contexto e prévia de link (extensões do coss-gpui).

use std::cell::{Cell, RefCell};

use coss_gpui::kit::{
    AnyElement, ClipboardItem, Context, IntoElement, ParentElement as _, SharedString, Styled as _,
    Window, div,
};
use coss_gpui::{
    ChatLinkPreview, ChatMessage, ChatMessageText, ChatSide, ChatTextTarget, ContextMenu, IconName,
    MenuItem,
};

use crate::app::DocsApp;
use crate::page::{Block, Preview};
use crate::pages::util::{col, opened, photo};

const UNICODE: &str = "Olá, ação às 15h! A família 👩‍👩‍👧 chega às 16h 🎉 — café ☕ depois?\nSegunda linha: naïve façade, Ελληνικά, 日本語.";
const LINKS: &str = "The docs are at https://coss.com/ui/docs and the particles at https://coss.com/ui/particles (both public).";

thread_local! {
    /// Quantos links a página abriu (os roteiros conferem que o clique sem
    /// arraste abre e que o arraste não).
    static OPENED: Cell<u32> = const { Cell::new(0) };
}

/// O link aberto pela página.
fn open(url: &SharedString, window: &mut Window, cx: &mut coss_gpui::kit::App) {
    OPENED.with(|n| n.set(n.get() + 1));
    coss_gpui::probe::note(&format!("chat-text-open {url}"));
    if !coss_gpui::probe::enabled() {
        cx.open_url(url);
    }
    window.refresh();
}

fn selection(_: &DocsApp, _: &mut Window, _: &mut Context<DocsApp>) -> AnyElement {
    ChatMessage::new("chat-text-select", ChatSide::Incoming)
        .child(
            ChatMessageText::new(UNICODE)
                .id("chat-text-select-text")
                .selectable(true),
        )
        .into_any_element()
}

fn links(_: &DocsApp, _: &mut Window, _: &mut Context<DocsApp>) -> AnyElement {
    let opened = OPENED.with(Cell::get);
    div()
        .relative()
        .child(
            col(8.)
                .child(
                    ChatMessage::new("chat-text-links", ChatSide::Outgoing).child(
                        ChatMessageText::new(LINKS)
                            .id("chat-text-links-text")
                            .selectable(true)
                            .on_link_click(open),
                    ),
                )
                // Links sem seleção: o arraste também não abre.
                .child(
                    ChatMessage::new("chat-text-links-plain", ChatSide::Incoming).child(
                        ChatMessageText::new(
                            "Not selectable: https://coss.com/ui/docs/components/menu",
                        )
                        .id("chat-text-links-plain-text")
                        .on_link_click(open),
                    ),
                ),
        )
        .children(coss_gpui::probe::here(
            || "chat-text-opened/opened".into(),
            "opened",
            coss_gpui::probe::square(),
            Some(opened as f32),
        ))
        .into_any_element()
}

thread_local! {
    /// O que estava sob o ponteiro no último clique direito.
    static TARGET: RefCell<ChatTextTarget> = RefCell::new(ChatTextTarget::default());
}

const MENU_TEXT: &str = "Right click a link, or select a few words and right click them: https://coss.com/ui/docs/components/context-menu";

/// Menções localizadas pelo aplicativo, com nomes de mais de uma palavra.
fn mention_ranges(_: &DocsApp, _: &mut Window, _: &mut Context<DocsApp>) -> AnyElement {
    const TEXT: &str = "@Márcia Oliveira and @João Pedro Alves, can you check this?";
    ChatMessage::new("chat-text-mentions", ChatSide::Incoming)
        .child(
            ChatMessageText::new(TEXT)
                .id("chat-text-mentions-text")
                .selectable(true)
                .mention_ranges(["@Márcia Oliveira", "@João Pedro Alves"].map(|name| {
                    let start = TEXT.find(name).unwrap_or(0);
                    start..start + name.len()
                })),
        )
        .into_any_element()
}

fn context(_: &DocsApp, _: &mut Window, _: &mut Context<DocsApp>) -> AnyElement {
    let target = TARGET.with(|t| t.borrow().clone());
    let copy_text: SharedString = target.selection.clone().unwrap_or_else(|| MENU_TEXT.into());
    let mut menu = ContextMenu::new(
        "chat-text-menu",
        ChatMessage::new("chat-text-menu-message", ChatSide::Incoming).child(
            ChatMessageText::new(MENU_TEXT)
                .id("chat-text-menu-text")
                .selectable(true)
                .on_link_click(open)
                .on_context_menu(|target, window, _| {
                    TARGET.with(|t| *t.borrow_mut() = target.clone());
                    window.refresh();
                }),
        ),
    )
    .default_open(opened("chat-text-menu"));
    if let Some(link) = target.link.clone() {
        menu = menu
            .item(
                MenuItem::new("Open link")
                    .icon(IconName::ExternalLink)
                    .on_click({
                        let link = link.clone();
                        move |window, cx| open(&link, window, cx)
                    }),
            )
            .item(
                MenuItem::new("Copy link")
                    .icon(IconName::Link)
                    .on_click(move |_, cx| {
                        coss_gpui::probe::note("chat-text-copy-link");
                        cx.write_to_clipboard(ClipboardItem::new_string(link.to_string()));
                    }),
            )
            .separator();
    }
    menu.item(
        MenuItem::new(if target.selection.is_some() {
            "Copy"
        } else {
            "Copy message"
        })
        .icon(IconName::Copy)
        .on_click(move |_, cx| {
            coss_gpui::probe::note("chat-text-copy");
            cx.write_to_clipboard(ClipboardItem::new_string(copy_text.to_string()));
        }),
    )
    .item(
        MenuItem::new("Reply")
            .icon(IconName::Reply)
            .on_click(|_, _| coss_gpui::probe::note("chat-text-reply")),
    )
    .into_any_element()
}

fn preview(_: &DocsApp, _: &mut Window, _: &mut Context<DocsApp>) -> AnyElement {
    col(16.)
        .child(
            ChatMessage::new("chat-text-preview", ChatSide::Incoming)
                .attachment(
                    ChatLinkPreview::new("chat-text-preview-card", "https://coss.com/ui")
                        .title("coss ui")
                        .description(
                            "A component library of accessible, composable building blocks for the web.",
                        )
                        .thumbnail(photo(1))
                        .on_click(open),
                )
                .child(
                    ChatMessageText::new("Look at this: https://coss.com/ui")
                        .id("chat-text-preview-text")
                        .selectable(true)
                        .on_link_click(open),
                ),
        )
        .child(
            ChatMessage::new("chat-text-preview-plain", ChatSide::Outgoing)
                .attachment(
                    ChatLinkPreview::new(
                        "chat-text-preview-plain-card",
                        "https://www.coss.com/ui/docs/components/menu",
                    )
                    .title("Menu")
                    .description("A list of actions in a dropdown, enhanced with keyboard navigation.")
                    .on_click(open),
                )
                .child(
                    ChatMessageText::new("https://www.coss.com/ui/docs/components/menu")
                        .id("chat-text-preview-plain-text")
                        .selectable(true)
                        .on_link_click(open),
                ),
        )
        .into_any_element()
}

pub const BLOCKS: &[Block] = &[
    Block::Title {
        title: "Chat Text",
        description: "Selecting and copying the text of a message, links, the context menu of a message and link previews.",
    },
    Block::Text(
        "Selection is the browser's own behavior on the `<p>` of ChatMessageText (coss ui writes no code for it), here turned on by the application. Links and the link preview are not part of coss ui: links take the inline link style of coss ui (underline, `text-primary` on hover, the pointing hand), and the preview is made of ported pieces (the media frame and the text block of the location card). The context menu is the ported ContextMenu.",
    ),
    Block::H2("Layout rules"),
    Block::Text(
        "Selecting changes nothing in size or place: the selection is painted behind the letters of each wrapped line, in the text field selection color. Every selection edge falls on a grapheme boundary (an emoji sequence is never cut). The link preview is 280 px wide (narrower in a narrow bubble): a 280 × 140 thumbnail flush with the bubble, then the title (14 px, medium, up to 2 lines), the description (12 px, muted, up to 2 lines) and the domain (12 px, muted, 1 line) with the 14 px inset of the text. Without a thumbnail the text starts 10 px from the top of the bubble, as in a text bubble.",
    ),
    Block::H2("Usage"),
    Block::Code("use coss_gpui::{ChatLinkPreview, ChatMessageText, ChatTextTarget, ContextMenu};"),
    Block::Code(
        "ContextMenu::new(\"menu\", ChatMessage::new(id, side).child(\n    ChatMessageText::new(text)\n        .id(\"text\")\n        .selectable(true)\n        .on_link_click(|url, _, cx| cx.open_url(url))\n        .on_context_menu(|target, _, _| remember(target)),\n))\n.item(MenuItem::new(\"Copy\").on_click(copy_selection))",
    ),
    Block::H2("Examples"),
    Block::H3("Selection"),
    Block::Preview(Preview {
        id: "chat-text-select",
        width: Some(480.),
        code: "ChatMessageText::new(text).id(\"text\").selectable(true)",
        render: selection,
    }),
    Block::H3("Links"),
    Block::Preview(Preview {
        id: "chat-text-links",
        width: Some(480.),
        code: "ChatMessageText::new(text)\n    .id(\"text\")\n    .selectable(true)\n    .on_link_click(|url, _, cx| cx.open_url(url))\n\n// Links without selection\nChatMessageText::new(text).id(\"plain\").on_link_click(open)",
        render: links,
    }),
    Block::H3("Mention ranges"),
    Block::Preview(Preview {
        id: "chat-text-mentions-example",
        width: Some(480.),
        code: "ChatMessageText::new(\"@Ana Souza, can you check this?\")\n    .mention_ranges([0..10])",
        render: mention_ranges,
    }),
    Block::Text(
        "`mentions` is the coss ui option: known handles without spaces, found in the text. `mention_ranges` is not part of coss ui: the application says where each mention is, for full names. Both use the medium weight.",
    ),
    Block::H3("Context menu"),
    Block::Preview(Preview {
        id: "chat-text-menu-example",
        width: Some(480.),
        code: "ContextMenu::new(\"menu\", message_with(\n    ChatMessageText::new(text).id(\"text\").selectable(true)\n        .on_context_menu(|target, _, _| remember(target)),\n))\n.item(MenuItem::new(\"Copy link\"))   // when target.link is Some\n.item(MenuItem::new(\"Copy\"))        // target.selection, or the whole message",
        render: context,
    }),
    Block::H3("Link preview"),
    Block::Preview(Preview {
        id: "chat-text-preview-example",
        width: Some(480.),
        code: "ChatMessage::new(id, side)\n    .attachment(ChatLinkPreview::new(\"card\", url)\n        .title(title)\n        .description(description)\n        .thumbnail(image)\n        .on_click(|url, _, cx| cx.open_url(url)))\n    .child(ChatMessageText::new(text))",
        render: preview,
    }),
    Block::H2("API Reference"),
    Block::H3("ChatMessageText"),
    Block::Table {
        head: &["Method", "Type", "Default", "Description"],
        rows: &[
            &[
                "id",
                "impl Into<ElementId>",
                "-",
                "Keeps the selection and the hovered link between frames (needed with the options below)",
            ],
            &[
                "mentions",
                "impl IntoIterator<Item = impl Into<SharedString>>",
                "[]",
                "Known handles, without the `@` and without spaces",
            ],
            &[
                "mention_ranges",
                "impl IntoIterator<Item = Range<usize>>",
                "[]",
                "Mentions already located by the application, in bytes of the text, with the `@`",
            ],
            &[
                "selectable",
                "bool",
                "false",
                "Drag to select, double click a word, triple click a paragraph, Shift+click to extend, Ctrl+C (Cmd+C) to copy",
            ],
            &[
                "on_link_click",
                "Fn(&SharedString, &mut Window, &mut App)",
                "-",
                "Turns http(s) URLs into links; a click without dragging calls it with the URL",
            ],
            &[
                "matches",
                "ranges, Option<usize>",
                "-",
                "Marks what a search found, and which one is current",
            ],
            &[
                "on_context_menu",
                "Fn(&ChatTextTarget, &mut Window, &mut App)",
                "-",
                "On right press: the link under the pointer and the selected text, before the context menu opens",
            ],
        ],
    },
    Block::H3("ChatLinkPreview"),
    Block::Table {
        head: &["Method", "Type", "Default", "Description"],
        rows: &[
            &[
                "new",
                "impl Into<ElementId>, impl Into<SharedString>",
                "-",
                "The id and the URL",
            ],
            &["title", "impl Into<SharedString>", "-", "Page title"],
            &[
                "description",
                "impl Into<SharedString>",
                "-",
                "Page description",
            ],
            &[
                "domain",
                "impl Into<SharedString>",
                "the URL's host",
                "Shown under the description",
            ],
            &[
                "thumbnail",
                "impl Into<ImageSource>",
                "-",
                "Cut to 280 × 140",
            ],
            &[
                "on_click",
                "Fn(&SharedString, &mut Window, &mut App)",
                "-",
                "Open the URL (the whole card)",
            ],
        ],
    },
    Block::H2("Not ported"),
    Block::Bullets(&[
        "Selecting across messages: each message selects on its own (the browser selects across the whole page).",
        "`underline-offset-4`: GPUI has no underline offset; the underline sits where GPUI puts it.",
        "Ctrl+A selecting the whole page.",
    ]),
];
