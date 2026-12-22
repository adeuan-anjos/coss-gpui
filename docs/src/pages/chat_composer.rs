//! Chat Composer — extensão do coss-gpui (o `ChatDemoComposer` da
//! demonstração de chat do coss).
use std::cell::{Cell, RefCell};
use std::ops::Range;

use crate::app::DocsApp;
use crate::page::{Block, Preview};
use crate::pages::util::col;
use coss_gpui::chat_composer::ChatComposer;
use coss_gpui::kit::prelude::FluentBuilder as _;
use coss_gpui::kit::{AnyElement, Context, IntoElement, Window};
use coss_gpui::kit::{ParentElement, SharedString, Styled as _, div};
use coss_gpui::{
    ActiveTheme as _, Avatar, ChatAttachment, ChatAttachmentTray, ChatMessageText, ComposerItem,
    ComposerItemValue, ComposerList, ComposerPart, ComposerPopup, ComposerState, ComposerTrigger,
    MenuItem, composer_text, icon::IconName,
};

/// O primeiro exemplo: Enter envia o rascunho, e o texto aparece embaixo.
fn default(_: &DocsApp, window: &mut Window, cx: &mut Context<DocsApp>) -> AnyElement {
    let draft = window.use_keyed_state("draft-demo", cx, ComposerState::new);
    let sent = window.use_keyed_state("sent-demo", cx, |_, _| SharedString::default());
    let target = sent.clone();
    let clear = draft.clone();
    let focused = draft.read(cx).focus_handle(cx).is_focused(window);
    let submitted = sent.read(cx).as_ref() == "Hello";
    let surface = cx.theme().background;
    div()
        .child(
            ChatComposer::new("demo-chat")
                .placeholder("Message")
                .render(&draft, surface, window, cx, move |value, window, cx| {
                    target.update(cx, |last, cx| {
                        *last = composer_text(value).into();
                        cx.notify();
                    });
                    clear.update(cx, |state, cx| state.clear(window, cx));
                }),
        )
        .children(coss_gpui::probe::here(
            || "composer-submitted".into(),
            "demo-submit",
            coss_gpui::probe::square(),
            Some(if submitted { 1. } else { 0. }),
        ))
        .children(coss_gpui::probe::here(
            || "composer-focus".into(),
            "demo-focus",
            coss_gpui::probe::square(),
            Some(if focused { 1. } else { 0. }),
        ))
        .child(sent.read(cx).clone())
        .into_any_element()
}

thread_local! {
    /// Os arquivos do exemplo "With attachments" (o botão de anexar põe os
    /// quatro de volta).
    static FILES: RefCell<Vec<ChatAttachment>> = RefCell::new(sample_files());
}

fn sample_files() -> Vec<ChatAttachment> {
    vec![
        ChatAttachment::new("q3", "Quarterly report.pdf", "2.4 MB"),
        ChatAttachment::new(
            "minutes",
            "Board meeting minutes, final version reviewed by legal and finance.docx",
            "98 KB",
        ),
        ChatAttachment::new("budget", "Budget.xlsx", "312 KB"),
        ChatAttachment::new("notes", "NOTES", "4 KB"),
    ]
}

/// O anexo no começo, a bandeja acima e o aviso embaixo: anexar devolve os
/// arquivos, tirar e desistir mexem na lista, enviar a esvazia.
fn with_attachments(_: &DocsApp, window: &mut Window, cx: &mut Context<DocsApp>) -> AnyElement {
    let draft = window.use_keyed_state("draft-files", cx, ComposerState::new);
    let files = FILES.with(|files| files.borrow().clone());
    let count = files.len();
    let tray = (count > 0).then(|| {
        ChatAttachmentTray::new(
            "demo-files-tray",
            if count == 1 {
                SharedString::from("1 file")
            } else {
                format!("{count} files").into()
            },
        )
        .description("Enter sends them")
        .items(files)
        .on_remove(|key, window, _| {
            FILES.with(|files| {
                files.borrow_mut().retain(|file| &file.key != key);
            });
            window.refresh();
        })
        .on_cancel(|window, _| {
            FILES.with(|files| files.borrow_mut().clear());
            window.refresh();
        })
    });
    let clear = draft.clone();
    let surface = cx.theme().background;
    ChatComposer::new("demo-files")
        .placeholder("Add a message")
        .attach("Attach a document", |window, _| {
            FILES.with(|files| *files.borrow_mut() = sample_files());
            window.refresh();
        })
        .when_some(tray, |this, tray| this.above(tray))
        .allow_empty(count > 0)
        .notice((count == 0).then(|| SharedString::from("Nothing to send yet.")))
        .render(&draft, surface, window, cx, move |_, window, cx| {
            FILES.with(|files| files.borrow_mut().clear());
            clear.update(cx, |state, cx| state.clear(window, cx));
        })
}

thread_local! {
    /// A última escolha do menu de anexar (0 nenhuma, 1 documento, 2 fotos
    /// e vídeos).
    static PICKED: Cell<u8> = const { Cell::new(0) };
}

/// O clipe abrindo um menu com o que anexar.
fn attach_menu(_: &DocsApp, window: &mut Window, cx: &mut Context<DocsApp>) -> AnyElement {
    let draft = window.use_keyed_state("draft-attach-menu", cx, ComposerState::new);
    let surface = cx.theme().background;
    let pick = |value: u8| {
        move |window: &mut Window, _: &mut coss_gpui::kit::App| {
            PICKED.with(|p| p.set(value));
            window.refresh();
        }
    };
    let picked = PICKED.with(Cell::get);
    div()
        .child(
            ChatComposer::new("demo-attach-menu")
                .placeholder("Message")
                .attach_menu(
                    "Attach",
                    vec![
                        MenuItem::new("Document")
                            .icon(IconName::FileText)
                            .on_click(pick(1)),
                        MenuItem::new("Photos and videos")
                            .icon(IconName::Images)
                            .on_click(pick(2)),
                    ],
                )
                .render(&draft, surface, window, cx, |_, _, _| {
                    coss_gpui::probe::note("attach-menu-submit")
                }),
        )
        .children(coss_gpui::probe::here(
            || "composer-picked".into(),
            "demo-picked",
            coss_gpui::probe::square(),
            Some(picked as f32),
        ))
        .into_any_element()
}

/// As pessoas do exemplo "Mentions" (id e nome): nomes com espaço e acento,
/// e mais do que cabem na lista sem rolar.
const PEOPLE: &[(&str, &str)] = &[
    ("ana", "Ana Souza"),
    ("anderson", "Anderson Lima"),
    ("bruno", "Bruno Teixeira"),
    ("camila", "Camila Rocha"),
    ("carlos", "Carlos Eduardo Prado"),
    ("daniela", "Daniela Nunes"),
    ("fabio", "Fábio Andrade"),
    ("helena", "Helena Castro"),
    ("joao", "João Pedro Alves"),
    ("juliana", "Juliana Martins"),
    ("marcia", "Márcia Oliveira"),
    ("otavio", "Otávio Ramos"),
];

/// O texto do rascunho e onde ficam as menções nele (bytes).
fn mention_text(value: &[ComposerPart]) -> (SharedString, Vec<Range<usize>>) {
    let mut text = String::new();
    let mut ranges = Vec::new();
    for part in value {
        match part {
            ComposerPart::Text(chunk) => text.push_str(chunk),
            ComposerPart::Token(token) => {
                let start = text.len();
                text.push_str(&token.plain_text());
                ranges.push(start..text.len());
            }
        }
    }
    (text.into(), ranges)
}

/// `@` abre a lista das pessoas; a escolhida vira um token no rascunho. O
/// texto enviado aparece embaixo, com as menções destacadas.
fn mentions(_: &DocsApp, window: &mut Window, cx: &mut Context<DocsApp>) -> AnyElement {
    let draft = window.use_keyed_state("draft-mentions", cx, ComposerState::new);
    let sent = window.use_keyed_state("sent-mentions", cx, |_, _| {
        (SharedString::default(), Vec::<Range<usize>>::new())
    });
    let query = window.use_keyed_state("query-mentions", cx, |_, _| None::<SharedString>);
    let surface = cx.theme().background;
    let people = PEOPLE
        .iter()
        .map(|(id, name)| ComposerItemValue::new(*id, *name))
        .collect();
    let target = sent.clone();
    let clear = draft.clone();
    let watch = query.clone();
    let composer = ChatComposer::new("demo-mentions")
        .placeholder("Type @ to mention someone")
        .triggers(vec![ComposerTrigger::new("@", people)])
        .popup(
            ComposerPopup::new().list(ComposerList::new(|item, _, _, _| {
                ComposerItem::new(item)
                    // size-4 text-[0.5rem], como na demonstração de chat.
                    .child(
                        Avatar::new()
                            .size(16.)
                            .text_size(8.)
                            .fallback(Avatar::initials(&item.label)),
                    )
                    .child(div().min_w_0().truncate().child(item.label.clone()))
            })),
        )
        .on_query_change(move |query, _, cx| {
            let text = query.map(|query| query.text.clone());
            watch.update(cx, |last, cx| {
                *last = text;
                cx.notify();
            });
        })
        .render(&draft, surface, window, cx, move |value, window, cx| {
            target.update(cx, |last, cx| {
                *last = mention_text(value);
                cx.notify();
            });
            clear.update(cx, |state, cx| state.clear(window, cx));
        });
    let (text, ranges) = sent.read(cx).clone();
    let count = ranges.len();
    // Quantas letras a busca tem (-1 sem busca).
    let searching = query
        .read(cx)
        .as_ref()
        .map_or(-1., |text| text.chars().count() as f32);
    col(8.)
        .relative()
        .child(composer)
        .children(coss_gpui::probe::here(
            || "composer-mentions".into(),
            "demo-mentions",
            coss_gpui::probe::square(),
            Some(count as f32),
        ))
        .children(coss_gpui::probe::here(
            || "composer-query".into(),
            "demo-query",
            coss_gpui::probe::square(),
            Some(searching),
        ))
        .children((!text.is_empty()).then(|| {
            ChatMessageText::new(text)
                .id("demo-mentions-text")
                .selectable(true)
                .mention_ranges(ranges)
        }))
        .into_any_element()
}

fn disabled(_: &DocsApp, window: &mut Window, cx: &mut Context<DocsApp>) -> AnyElement {
    let draft = window.use_keyed_state("draft-disabled", cx, ComposerState::new);
    let surface = cx.theme().background;
    ChatComposer::new("demo-disabled")
        .placeholder("You can't send messages to this group")
        .attach("Attach a document", |_, _| {
            coss_gpui::probe::note("disabled-attach")
        })
        .disabled(true)
        .notice(Some("Only admins can send messages.".into()))
        .render(&draft, surface, window, cx, |_, _, _| {
            coss_gpui::probe::note("disabled-submit")
        })
}

pub const BLOCKS: &[Block] = &[
    Block::Title {
        title: "Chat Composer",
        description: "Not part of coss ui. The chat demo composer of coss ui: an adaptive Composer with an optional attach button at the start, a round submit button at the end, a notice line and room above it for the files to send.",
    },
    Block::Text(
        "Made of ported components: Composer (adaptive layout, Enter sends on desktop, up to six rows and then it scrolls), a ghost icon Button with a Tooltip for the attach button (the paperclip of the composer example with a plain textarea), the round ComposerSubmit with a Tooltip below, and the start action group without its 8 px margin, as in the chat demo. Disabled, the composer fades to 50%.",
    ),
    Block::H2("Layout rules"),
    Block::Text(
        "The input grows from one to six rows. The bar reserves 16 px at each side and below the composer, and 10 px between the files above, the composer and the notice.",
    ),
    Block::H2("Examples"),
    Block::H3("Default"),
    Block::Preview(Preview {
        id: "chat_composer-example",
        width: Some(360.),
        code: "ChatComposer::new(\"chat\").placeholder(\"Message\").render(&draft, surface, window, cx, on_submit)",
        render: default,
    }),
    Block::H3("With attachments"),
    Block::Preview(Preview {
        id: "chat_composer-files",
        width: Some(480.),
        code: "ChatComposer::new(\"chat\")\n    .attach(\"Attach a document\", pick_files)\n    .above(ChatAttachmentTray::new(\"files\", \"4 files\").items(files))\n    .allow_empty(true)\n    .render(&draft, surface, window, cx, send)",
        render: with_attachments,
    }),
    Block::H3("Attach menu"),
    Block::Preview(Preview {
        id: "chat_composer-attach-menu",
        width: Some(480.),
        code: "ChatComposer::new(\"chat\")
    .attach_menu(\"Attach\", vec![
        MenuItem::new(\"Document\").icon(IconName::FileText).on_click(pick_documents),
        MenuItem::new(\"Photos and videos\").icon(IconName::Images).on_click(pick_media),
    ])
    .render(&draft, surface, window, cx, send)",
        render: attach_menu,
    }),
    Block::H3("Mentions"),
    Block::Preview(Preview {
        id: "chat_composer-mentions",
        width: Some(480.),
        code: "ChatComposer::new(\"chat\")
    .triggers(vec![ComposerTrigger::new(\"@\", people)])
    .popup(ComposerPopup::new().list(ComposerList::new(|item, _, _, _| {
        ComposerItem::new(item)
            .child(avatar(item))
            .child(div().min_w_0().truncate().child(item.label.clone()))
    })))
    .on_query_change(|query, window, cx| load_people(query, window, cx))
    .render(&draft, surface, window, cx, send)",
        render: mentions,
    }),
    Block::Text(
        "Typing `@` opens the list above the frame. Arrow keys move, Enter or a click inserts the name as a token, Escape closes the list and keeps the text. The submitted value has a `ComposerPart::Token` per mention, with the `id` of the item.",
    ),
    Block::H3("Disabled"),
    Block::Preview(Preview {
        id: "chat_composer-disabled",
        width: Some(480.),
        code: "ChatComposer::new(\"chat\").disabled(true).notice(Some(\"Only admins can send messages.\".into()))",
        render: disabled,
    }),
    Block::H2("API Reference"),
    Block::Table {
        head: &["Method", "Type", "Default", "Description"],
        rows: &[
            &[
                "new",
                "impl Into<SharedString>",
                "-",
                "Names the parts: -bar, -frame, -attach, -send",
            ],
            &[
                "input_label",
                "impl Into<SharedString>",
                "\"Message\"",
                "The input's accessible label",
            ],
            &[
                "placeholder",
                "impl Into<SharedString>",
                "\"Message the group…\"",
                "Shown while the draft is empty",
            ],
            &[
                "submit_label",
                "impl Into<SharedString>",
                "\"Send message\"",
                "Label and tooltip of the submit button",
            ],
            &[
                "attach",
                "label, Fn(&mut Window, &mut App)",
                "-",
                "The paperclip button at the start",
            ],
            &[
                "attach_menu",
                "label, Vec<MenuItem>",
                "-",
                "The same paperclip opening a Menu above it, aligned to its start (-attach-menu); instead of attach",
            ],
            &[
                "start_action",
                "impl IntoElement",
                "-",
                "Another start action, after the attach button",
            ],
            &[
                "above",
                "impl IntoElement",
                "-",
                "Placed above the composer (a ChatAttachmentTray)",
            ],
            &[
                "notice",
                "Option<SharedString>",
                "None",
                "The status line below; hidden when empty",
            ],
            &[
                "allow_empty",
                "bool",
                "false",
                "Submit without text (files are ready)",
            ],
            &[
                "triggers",
                "Vec<ComposerTrigger>",
                "[]",
                "Characters that open suggestions (`@`); they need a popup",
            ],
            &[
                "popup",
                "ComposerPopup",
                "-",
                "The suggestion list above the frame, with an optional ComposerStatus",
            ],
            &[
                "on_query_change",
                "Fn(Option<&ComposerQuery>, &mut Window, &mut App)",
                "-",
                "The search after the trigger started, changed or ended (None)",
            ],
            &[
                "submit_on_empty_suggestions",
                "bool",
                "false",
                "Enter submits while the open list has no items (loading)",
            ],
            &[
                "disabled",
                "bool",
                "false",
                "No editing, no submit, 50% opacity",
            ],
        ],
    },
    Block::H2("Not ported"),
    Block::Text(
        "The keyboard hint of the chat demo (\"Enter to send / Shift + Enter for a new line\") and the emoji suggestions.",
    ),
];
