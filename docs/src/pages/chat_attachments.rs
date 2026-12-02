//! Página Chat Attachments — extensão do coss-gpui (não existe no coss ui).

use std::cell::RefCell;

use coss_gpui::kit::{AnyElement, Context, IntoElement, SharedString, Window};
use coss_gpui::{ChatAttachment, ChatAttachmentLabels, ChatAttachmentTray};

use crate::app::DocsApp;
use crate::page::{Block, Preview};

fn files() -> Vec<ChatAttachment> {
    vec![
        ChatAttachment::new("report", "Quarterly report.pdf", "2.4 MB"),
        ChatAttachment::new("budget", "Budget 2026.xlsx", "312 KB"),
    ]
}

thread_local! {
    /// O exemplo interativo: tirar e desistir mexem nesta lista; vazia, o
    /// exemplo a enche de novo no próximo quadro.
    static DEMO: RefCell<Vec<ChatAttachment>> = RefCell::new(files());
}

fn title(count: usize) -> SharedString {
    if count == 1 {
        "1 file".into()
    } else {
        format!("{count} files").into()
    }
}

fn interactive(_: &DocsApp, _: &mut Window, _: &mut Context<DocsApp>) -> AnyElement {
    let items = DEMO.with(|demo| {
        let mut demo = demo.borrow_mut();
        if demo.is_empty() {
            *demo = files();
        }
        demo.clone()
    });
    ChatAttachmentTray::new("attachments-demo", title(items.len()))
        .description("Remove one, or cancel them all")
        .items(items)
        .on_remove(|key, window, _| {
            DEMO.with(|demo| {
                demo.borrow_mut().retain(|file| &file.key != key);
            });
            window.refresh();
        })
        .on_cancel(|window, _| {
            DEMO.with(|demo| demo.borrow_mut().clear());
            window.refresh();
        })
        .into_any_element()
}

/// Seis arquivos: a lista mostra três e meio e rola.
fn many(_: &DocsApp, _: &mut Window, _: &mut Context<DocsApp>) -> AnyElement {
    let names = [
        ("Contract.pdf", "1.1 MB"),
        ("Invoice March.pdf", "84 KB"),
        ("Slides final v3.pptx", "14.2 MB"),
        ("Photos.zip", "212 MB"),
        ("Track.mp3", "4.8 MB"),
        ("Notes.txt", "2 KB"),
    ];
    ChatAttachmentTray::new("attachments-many", title(names.len()))
        .description("232.2 MB in total")
        .items(
            names
                .iter()
                .map(|(name, size)| ChatAttachment::new(*name, *name, *size)),
        )
        .on_remove(|_, _, _| coss_gpui::probe::note("attachments-many-remove"))
        .on_cancel(|_, _| coss_gpui::probe::note("attachments-many-cancel"))
        .into_any_element()
}

/// Um nome que não cabe e um arquivo sem extensão (o quadrado mostra "FILE").
fn long_names(_: &DocsApp, _: &mut Window, _: &mut Context<DocsApp>) -> AnyElement {
    ChatAttachmentTray::new("attachments-long", "2 files")
        .description("Translated labels")
        .item(ChatAttachment::new(
            "minutes",
            "Board meeting minutes, final version reviewed by legal and finance before the vote.docx",
            "98 KB",
        ))
        .item(ChatAttachment::new("readme", "README", "4 KB"))
        .labels(ChatAttachmentLabels {
            cancel: "Cancelar".into(),
            remove: "Remover {}".into(),
        })
        .on_remove(|_, _, _| coss_gpui::probe::note("attachments-long-remove"))
        .on_cancel(|_, _| coss_gpui::probe::note("attachments-long-cancel"))
        .into_any_element()
}

pub const BLOCKS: &[Block] = &[
    Block::Title {
        title: "Chat Attachments",
        description: "Not part of coss ui. The files picked to send, above the chat composer: how many, the total, each file with its type, name and size, a button to remove each one and one to cancel them all.",
    },
    Block::Text(
        "A coss-gpui extension made of ported components: a Frame with the row header of the collapsible frame example (FrameTitle and FrameDescription at the start, a ghost icon Button with a Tooltip at the end), a FramePanel without padding holding a ScrollArea, and an ItemGroup of Items whose media is the colored type square of the ChatDocument.",
    ),
    Block::H2("Layout rules"),
    Block::Text(
        "Each row is 60 px (an Item with 40 px media). Up to three and a half rows are visible, then the list scrolls: the half row shows there is more. A long name is cut at the end; the size and the type stay on the second line. Nothing moves when the pointer hovers a row or a button.",
    ),
    Block::H2("Usage"),
    Block::Code("use coss_gpui::{ChatAttachment, ChatAttachmentTray};"),
    Block::Code(
        "ChatAttachmentTray::new(\"files\", \"2 files\")\n    .description(\"2.7 MB in total\")\n    .items(files)\n    .on_remove(|key, window, cx| remove(key))\n    .on_cancel(|window, cx| clear())",
    ),
    Block::H2("Examples"),
    Block::H3("Default"),
    Block::Preview(Preview {
        id: "attachments-demo",
        width: Some(480.),
        code: "ChatAttachmentTray::new(\"files\", \"2 files\").items(files).on_remove(remove).on_cancel(clear)",
        render: interactive,
    }),
    Block::H3("Many files"),
    Block::Preview(Preview {
        id: "attachments-many",
        width: Some(480.),
        code: "ChatAttachmentTray::new(\"files\", \"6 files\").items(six_files)",
        render: many,
    }),
    Block::H3("Long names and translated labels"),
    Block::Preview(Preview {
        id: "attachments-long",
        width: Some(480.),
        code: "ChatAttachmentTray::new(\"files\", \"2 files\")\n    .labels(ChatAttachmentLabels { cancel: \"Cancelar\".into(), remove: \"Remover {}\".into() })",
        render: long_names,
    }),
    Block::H2("API Reference"),
    Block::Table {
        head: &["Method", "Type", "Default", "Description"],
        rows: &[
            &[
                "new",
                "impl Into<ElementId>, impl Into<SharedString>",
                "-",
                "The id and the title (how many files)",
            ],
            &[
                "description",
                "impl Into<SharedString>",
                "-",
                "The second header line (the total, a warning)",
            ],
            &[
                "item / items",
                "ChatAttachment",
                "-",
                "Key, name, size and type (the extension by default)",
            ],
            &[
                "labels",
                "ChatAttachmentLabels",
                "English",
                "Cancel and \"Remove {}\" texts",
            ],
            &[
                "on_remove",
                "Fn(&SharedString, &mut Window, &mut App)",
                "-",
                "Remove the file with that key (not a position: the list may change between frame and click)",
            ],
            &[
                "on_cancel",
                "Fn(&mut Window, &mut App)",
                "-",
                "Remove them all",
            ],
        ],
    },
];
