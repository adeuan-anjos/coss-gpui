//! Página Dialog — mesmo roteiro de coss.com/ui/docs/components/dialog
//! (`apps/ui/content/docs/components/dialog.mdx`), com os exemplos portados
//! dos particles `p-dialog-1` a `p-dialog-6`. A navegação interna é a
//! página "Dialog Navigation".
//!
//! Classes dos particles e onde estão:
//!
//! | Classe | Aqui |
//! |---|---|
//! | `sm:max-w-sm` (`p-dialog-1`, `p-dialog-6`) | `DialogPopup::max_w(384)` |
//! | `grid gap-4` (painéis com campos) | `flex flex-col gap(16)` |
//! | `grid gap-1`, `text-muted-foreground text-sm`, `font-medium text-sm` (`p-dialog-3`) | `detail` |
//! | `<Form className="contents">` | sem elemento: o formulário não desenha nada |
//! | `align="start"` (`p-dialog-2`) | `Menu::align(Align::Start)` |
//! | `sm:max-w-md` (`p-dialog-5`) | `DialogPopup::max_w(448)` |
//! | `flex flex-col gap-4 [&_strong]:font-semibold [&_strong]:text-foreground`, `flex flex-col gap-1`, `list-disc pl-6` (`p-dialog-5`) | `terms`, `section`, `bullets` |

use coss_gpui::kit::{
    App, Div, Entity, FontWeight, IntoElement, ParentElement as _, SharedString, Styled as _,
    Window, div, px,
};
use coss_gpui::{
    ActiveTheme as _, AlertDialog, AlertDialogClose, AlertDialogDescription, AlertDialogFooter,
    AlertDialogHeader, AlertDialogPopup, AlertDialogTitle, Align, Button, ButtonVariant, Dialog,
    DialogClose, DialogDescription, DialogFooter, DialogFooterVariant, DialogHandle, DialogHeader,
    DialogPanel, DialogPopup, DialogTitle, DialogTrigger, Field, FieldLabel, Input, InputState,
    Menu, MenuItem, Textarea, TextareaState,
};

use crate::page::{Block, Preview};

/// Campo de uma linha com valor inicial, guardado com `id` (também de
/// dentro do popup, onde só há `App`).
fn value(
    id: &'static str,
    value: &'static str,
    window: &mut Window,
    cx: &mut App,
) -> Entity<InputState> {
    window.use_keyed_state(id, cx, move |window, cx| {
        InputState::new(window, cx).default_value(value)
    })
}

/// `<Field><FieldLabel>…</FieldLabel><Input /></Field>`.
fn field(label: &'static str, state: &Entity<InputState>) -> Field {
    Field::new()
        .child(FieldLabel::new(label))
        .child(Input::new(state))
}

/// O popup "Edit profile" de `p-dialog-1` e `p-dialog-6`.
fn profile(
    dialog: &DialogHandle,
    prefix: &'static str,
    footer: DialogFooterVariant,
    window: &mut Window,
    cx: &mut App,
) -> DialogPopup {
    let name = value(
        if footer == DialogFooterVariant::Bare {
            "dialog-bare-name"
        } else {
            "dialog-hero-name"
        },
        "Margaret Welsh",
        window,
        cx,
    );
    let username = value(
        if footer == DialogFooterVariant::Bare {
            "dialog-bare-username"
        } else {
            "dialog-hero-username"
        },
        "@maggie.welsh",
        window,
        cx,
    );
    DialogPopup::new()
        .max_w(px(384.)) // sm:max-w-sm
        .header(
            DialogHeader::new()
                .child(DialogTitle::new("Edit profile"))
                .child(DialogDescription::new(
                    "Make changes to your profile here. Click save when you're done.",
                )),
        )
        .panel(
            DialogPanel::new(SharedString::from(format!("{prefix}-panel")))
                .flex()
                .flex_col()
                .gap(px(16.)) // grid gap-4
                .child(field("Name", &name))
                .child(field("Username", &username)),
        )
        .footer(
            DialogFooter::new()
                .variant(footer)
                .child(DialogClose::new(
                    dialog,
                    ghost(format!("{prefix}-cancel"), "Cancel"),
                ))
                .child(
                    Button::new(coss_gpui::kit::ElementId::Name(
                        format!("{prefix}-save").into(),
                    ))
                    .label("Save"),
                ),
        )
}

/// `grid gap-1`: rótulo `text-muted-foreground text-sm` e valor `font-medium text-sm`.
fn detail(label: &'static str, text: &'static str, cx: &App) -> Div {
    div()
        .flex()
        .flex_col()
        .gap(px(4.))
        .text_size(px(14.))
        .line_height(px(20.))
        .child(div().text_color(cx.theme().muted_foreground).child(label))
        .child(div().font_weight(FontWeight::MEDIUM).child(text))
}

/// O estado de `p-dialog-4`: os dois `useState` de aberto.
#[derive(Default)]
struct Confirm {
    dialog: bool,
    confirm: bool,
}

pub(crate) fn outline(id: impl Into<SharedString>, label: &'static str) -> Button {
    let id: SharedString = id.into();
    Button::new(coss_gpui::kit::ElementId::Name(id))
        .variant(ButtonVariant::Outline)
        .label(label)
}

fn ghost(id: impl Into<SharedString>, label: &'static str) -> Button {
    let id: SharedString = id.into();
    Button::new(coss_gpui::kit::ElementId::Name(id))
        .variant(ButtonVariant::Ghost)
        .label(label)
}

/// Abre já de início com `COSS_DOCS_OPEN=<id>` (capturas e roteiros).
pub(crate) fn open_on_start(id: &str, handle: &DialogHandle, window: &mut Window, cx: &mut App) {
    if crate::pages::util::opened(id) && !handle.is_open(cx) {
        let open = handle.clone();
        window.defer(cx, move |window, cx| open.open(window, cx));
    }
}

/// `flex flex-col gap-1`: o título em `strong` e o texto.
fn section(title: &'static str, body: Div, cx: &App) -> Div {
    div()
        .flex()
        .flex_col()
        .gap(px(4.))
        .child(
            div()
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(cx.theme().foreground)
                .child(title),
        )
        .child(body)
}

/// `list-disc pl-6`.
fn bullets(items: &[&'static str]) -> Div {
    div()
        .flex()
        .flex_col()
        .pl(px(24.))
        .children(items.iter().map(|item| {
            div()
                .flex()
                // gpui: o marcador do `list-disc`, fora da caixa do texto como no navegador.
                .gap(px(8.))
                // gpui: o marcador do `list-disc`, fora da caixa do texto como no navegador.
                .ml(px(-14.))
                .child("•")
                .child(*item)
        }))
}

const TERMS: &[(&str, &str)] = &[
    (
        "Acceptance of Terms",
        "By accessing and using this website, users agree to comply with and be bound by these Terms of Service. Users who do not agree with these terms should discontinue use of the website immediately.",
    ),
    (
        "User Account Responsibilities",
        "Users are responsible for maintaining the confidentiality of their account credentials. Any activities occurring under a user's account are the sole responsibility of the account holder. Users must notify the website administrators immediately of any unauthorized account access.",
    ),
    (
        "Content Usage and Restrictions",
        "The website and its original content are protected by intellectual property laws. Users may not reproduce, distribute, modify, create derivative works, or commercially exploit any content without explicit written permission from the website owners.",
    ),
    (
        "Limitation of Liability",
        "The website provides content \u{201c}as is\u{201d} without any warranties. The website owners shall not be liable for direct, indirect, incidental, consequential, or punitive damages arising from user interactions with the platform.",
    ),
];

const TERMS_AFTER: &[(&str, &str)] = &[
    (
        "Modifications to Terms",
        "The website reserves the right to modify these terms at any time. Continued use of the website after changes constitutes acceptance of the new terms.",
    ),
    (
        "Termination Clause",
        "The website may terminate or suspend user access without prior notice for violations of these terms or for any other reason deemed appropriate by the administration.",
    ),
    (
        "Governing Law",
        "These terms are governed by the laws of the jurisdiction where the website is primarily operated, without regard to conflict of law principles.",
    ),
];

/// O texto de `p-dialog-5` (`flex flex-col gap-4`).
pub(crate) fn terms(cx: &App) -> Div {
    let text = |t: &'static str| div().child(t);
    div()
        .flex()
        .flex_col()
        .gap(px(16.))
        .children(TERMS.iter().map(|(t, b)| section(t, text(b), cx)))
        .child(section(
            "User Conduct Guidelines",
            bullets(&[
                "Not upload harmful or malicious content",
                "Respect the rights of other users",
                "Avoid activities that could disrupt website functionality",
                "Comply with applicable local and international laws",
            ]),
            cx,
        ))
        .children(TERMS_AFTER.iter().map(|(t, b)| section(t, text(b), cx)))
}

const HERO_CODE: &str = r#"let dialog = DialogHandle::new("profile", window, cx);
Dialog::new(&dialog)
    .child(DialogTrigger::new(&dialog, Button::new("open").variant(ButtonVariant::Outline).label("Open Dialog")))
    .popup(|dialog, window, cx| {
        let name = window.use_keyed_state("name", cx, |window, cx| InputState::new(window, cx).default_value("Margaret Welsh"));
        let username = window.use_keyed_state("username", cx, |window, cx| InputState::new(window, cx).default_value("@maggie.welsh"));
        DialogPopup::new()
            .max_w(px(384.)) // sm:max-w-sm
            .header(DialogHeader::new()
                .child(DialogTitle::new("Edit profile"))
                .child(DialogDescription::new("Make changes to your profile here. Click save when you're done.")))
            .panel(DialogPanel::new("panel").flex().flex_col().gap(px(16.))
                .child(Field::new().child(FieldLabel::new("Name")).child(Input::new(&name)))
                .child(Field::new().child(FieldLabel::new("Username")).child(Input::new(&username))))
            .footer(DialogFooter::new()
                .child(DialogClose::new(dialog, Button::new("cancel").variant(ButtonVariant::Ghost).label("Cancel")))
                .child(Button::new("save").label("Save")))
    })"#;

const BARE_CODE: &str = r#"// The same popup as the first example, with a bare footer:
DialogFooter::new()
    .variant(DialogFooterVariant::Bare)
    .child(DialogClose::new(dialog, Button::new("cancel").variant(ButtonVariant::Ghost).label("Cancel")))
    .child(Button::new("save").label("Save"))"#;

const NESTED_CODE: &str = r#"Dialog::new(&parent)
    .child(DialogTrigger::new(&parent, Button::new("open").variant(ButtonVariant::Outline).label("Open parent")))
    .popup(|_, window, cx| {
        // Created inside the parent's popup: nested in it.
        let child = DialogHandle::new("child", window, cx);
        DialogPopup::new()
            .show_close_button(false)
            .header(DialogHeader::new()
                .child(DialogTitle::new("Manage team member"))
                .child(DialogDescription::new("View and manage a user in your team.")))
            .panel(DialogPanel::new("panel") /* Name, Email */)
            .footer(DialogFooter::new().child(Dialog::new(&child)
                .child(DialogTrigger::new(&child, Button::new("edit").variant(ButtonVariant::Outline).label("Edit details")))
                .popup(|child, _, _| DialogPopup::new()
                    .show_close_button(false)
                    .header(DialogHeader::new()
                        .child(DialogTitle::new("Edit details"))
                        .child(DialogDescription::new("Make changes to the member's information.")))
                    .panel(DialogPanel::new("fields") /* Name, Email fields */)
                    .footer(DialogFooter::new()
                        .child(DialogClose::new(child, Button::new("cancel").variant(ButtonVariant::Ghost).label("Cancel")))
                        .child(Button::new("save").label("Save changes"))))))
    })"#;

const CONFIRM_CODE: &str = r#"Dialog::new(&dialog)
    .open(state.dialog)
    .on_open_change(move |open, _, _, cx| {
        if !open && !message.read(cx).value().is_empty() {
            // ask first: state.confirm = true
        } else {
            // state.dialog = open
        }
    })
    .child(DialogTrigger::new(&dialog, Button::new("compose").variant(ButtonVariant::Outline).label("Compose")))
    .popup(|dialog, window, cx| {
        let confirm = DialogHandle::new("confirm", window, cx);
        DialogPopup::new()
            .show_close_button(false)
            .header(DialogHeader::new()
                .child(DialogTitle::new("New message"))
                .child(DialogDescription::new("Type something and try closing.")))
            .panel(DialogPanel::new("panel").child(Field::new().child(Textarea::new(&message).accessibility_label("Message"))))
            .footer(DialogFooter::new()
                .child(DialogClose::new(dialog, Button::new("cancel").variant(ButtonVariant::Ghost).label("Cancel")))
                .child(Button::new("send").label("Send") /* clears and closes */))
            .child(AlertDialog::new(&confirm)
                .open(state.confirm)
                .on_open_change(/* state.confirm = open */)
                .popup(|confirm, _, _| AlertDialogPopup::new()
                    .header(AlertDialogHeader::new()
                        .child(AlertDialogTitle::new("Discard changes?"))
                        .child(AlertDialogDescription::new("Your message will be lost.")))
                    .footer(AlertDialogFooter::new()
                        .child(AlertDialogClose::new(confirm, Button::new("back").variant(ButtonVariant::Ghost).label("Go back")))
                        .child(Button::new("discard").label("Discard") /* clears and closes both */))))
    })"#;

const MENU_CODE: &str = r#"let dialog = DialogHandle::new("settings", window, cx);
div()
    .child(Menu::new("menu", Button::new("open").variant(ButtonVariant::Outline).label("Open menu"))
        .align(Align::Start)
        .item(MenuItem::new("Open dialog").on_click({
            let dialog = dialog.clone();
            move |window, cx| dialog.open(window, cx)
        })))
    .child(Dialog::new(&dialog).popup(|dialog, _, _| DialogPopup::new()
        .header(DialogHeader::new()
            .child(DialogTitle::new("Settings"))
            .child(DialogDescription::new("Change your preferences")))
        .footer(DialogFooter::new()
            .child(DialogClose::new(dialog, Button::new("close").variant(ButtonVariant::Ghost).label("Close"))))))"#;

const SCROLL_CODE: &str = r#"Dialog::new(&dialog)
    .child(DialogTrigger::new(&dialog, Button::new("open").variant(ButtonVariant::Outline).label("Terms & Conditions")))
    .popup(|dialog, _, cx| DialogPopup::new()
        .show_close_button(false)
        .max_w(px(448.)) // sm:max-w-md
        .header(DialogHeader::new().child(DialogTitle::new("Terms & Conditions")))
        .panel(DialogPanel::new("terms").child(terms(cx)))
        .footer(DialogFooter::new()
            .child(DialogClose::new(dialog, Button::new("cancel").variant(ButtonVariant::Ghost).label("Cancel")))
            .child(Button::new("agree").label("I agree"))))"#;

pub const BLOCKS: &[Block] = &[
    Block::Title {
        title: "Dialog",
        description: "A popup that opens on top of the entire page.",
    },
    // p-dialog-1
    Block::Preview(Preview {
        id: "dialog-hero",
        width: None,
        code: HERO_CODE,
        render: |_, window, cx| {
            let dialog = DialogHandle::new("dialog-hero-dialog", window, cx);
            open_on_start("dialog-hero-dialog", &dialog, window, cx);
            Dialog::new(&dialog)
                .child(DialogTrigger::new(
                    &dialog,
                    outline("dialog-hero-trigger", "Open Dialog"),
                ))
                .popup(|dialog, window, cx| {
                    profile(
                        dialog,
                        "dialog-hero",
                        DialogFooterVariant::Default,
                        window,
                        cx,
                    )
                })
                .into_any_element()
        },
    }),
    Block::H2("Installation"),
    Block::Text("Part of `coss-gpui`; see the Button page for the dependency."),
    Block::H2("Usage"),
    Block::Code(
        "use coss_gpui::{Dialog, DialogClose, DialogDescription, DialogFooter, DialogHandle, DialogHeader, DialogPanel, DialogPopup, DialogTitle, DialogTrigger};",
    ),
    Block::Code(
        r#"let dialog = DialogHandle::new("dialog", window, cx);
Dialog::new(&dialog)
    .child(DialogTrigger::new(&dialog, Button::new("open").label("Open")))
    .popup(|dialog, _, _| DialogPopup::new()
        .header(DialogHeader::new()
            .child(DialogTitle::new("Are you absolutely sure?"))
            .child(DialogDescription::new("This action cannot be undone.")))
        .panel(DialogPanel::new("panel").child("Content"))
        .footer(DialogFooter::new()
            .child(DialogClose::new(dialog, Button::new("close").label("Close")))))"#,
    ),
    Block::Text(
        "The dialog is modal: the page below does not react, focus stays inside, and Escape or a click outside closes the front dialog. Focus moves into the dialog when it opens and returns to the trigger when it closes. It fades in and out in 200 ms (`ease-in-out`); with reduced motion it appears at once. `DialogHandle` is the drawer's handle: `open`, `close`, `request`, `on_open_change` with `cancel()` and controlled `open` work the same way.",
    ),
    Block::H2("Examples"),
    Block::H3("Open from a Menu"),
    // p-dialog-2
    Block::Preview(Preview {
        id: "dialog-open-from-a-menu",
        width: None,
        code: MENU_CODE,
        render: |_, window, cx| {
            let dialog = DialogHandle::new("dialog-open-from-a-menu-dialog", window, cx);
            open_on_start("dialog-open-from-a-menu-dialog", &dialog, window, cx);
            let open = dialog.clone();
            div()
                .child(
                    Menu::new(
                        "dialog-open-from-a-menu-menu",
                        outline("dialog-open-from-a-menu-trigger", "Open menu"),
                    )
                    .align(Align::Start)
                    .item(
                        MenuItem::new("Open dialog")
                            .on_click(move |window, cx| open.open(window, cx)),
                    ),
                )
                .child(Dialog::new(&dialog).popup(|dialog, _, _| {
                    DialogPopup::new()
                        .header(
                            DialogHeader::new()
                                .child(DialogTitle::new("Settings"))
                                .child(DialogDescription::new("Change your preferences")),
                        )
                        .footer(DialogFooter::new().child(DialogClose::new(
                            dialog,
                            ghost("dialog-open-from-a-menu-close", "Close"),
                        )))
                }))
                .into_any_element()
        },
    }),
    Block::H3("Dialog with Bare Footer"),
    // p-dialog-6
    Block::Preview(Preview {
        id: "dialog-dialog-with-bare-footer",
        width: None,
        code: BARE_CODE,
        render: |_, window, cx| {
            let dialog = DialogHandle::new("dialog-dialog-with-bare-footer-dialog", window, cx);
            open_on_start("dialog-dialog-with-bare-footer-dialog", &dialog, window, cx);
            Dialog::new(&dialog)
                .child(DialogTrigger::new(
                    &dialog,
                    outline("dialog-dialog-with-bare-footer-trigger", "Open Dialog"),
                ))
                .popup(|dialog, window, cx| {
                    profile(
                        dialog,
                        "dialog-dialog-with-bare-footer",
                        DialogFooterVariant::Bare,
                        window,
                        cx,
                    )
                })
                .into_any_element()
        },
    }),
    Block::H3("Dialog with scroll inside"),
    // p-dialog-5
    Block::Preview(Preview {
        id: "dialog-dialog-with-scroll-inside",
        width: None,
        code: SCROLL_CODE,
        render: |_, window, cx| {
            let dialog = DialogHandle::new("dialog-dialog-with-scroll-inside-dialog", window, cx);
            open_on_start(
                "dialog-dialog-with-scroll-inside-dialog",
                &dialog,
                window,
                cx,
            );
            Dialog::new(&dialog)
                .child(DialogTrigger::new(
                    &dialog,
                    outline(
                        "dialog-dialog-with-scroll-inside-trigger",
                        "Terms & Conditions",
                    ),
                ))
                .popup(|dialog, _, cx| {
                    DialogPopup::new()
                        .show_close_button(false)
                        .max_w(px(448.)) // sm:max-w-md
                        .header(DialogHeader::new().child(DialogTitle::new("Terms & Conditions")))
                        .panel(
                            DialogPanel::new("dialog-dialog-with-scroll-inside-panel")
                                // gpui: o texto do corpo do site do coss (`text-base`, 16 px, linha 24).
                                .text_size(px(16.))
                                // gpui: o texto do corpo do site do coss (`text-base`, 16 px, linha 24).
                                .line_height(px(24.))
                                .child(terms(cx)),
                        )
                        .footer(
                            DialogFooter::new()
                                .child(DialogClose::new(
                                    dialog,
                                    ghost("dialog-dialog-with-scroll-inside-cancel", "Cancel"),
                                ))
                                .child(
                                    Button::new("dialog-dialog-with-scroll-inside-agree")
                                        .label("I agree"),
                                ),
                        )
                })
                .into_any_element()
        },
    }),
    Block::H3("Nested Dialogs"),
    // p-dialog-3
    Block::Preview(Preview {
        id: "dialog-nested-dialogs",
        width: None,
        code: NESTED_CODE,
        render: |_, window, cx| {
            let dialog = DialogHandle::new("dialog-nested-dialogs-dialog", window, cx);
            open_on_start("dialog-nested-dialogs-dialog", &dialog, window, cx);
            Dialog::new(&dialog)
                .child(DialogTrigger::new(
                    &dialog,
                    outline("dialog-nested-dialogs-trigger", "Open parent"),
                ))
                .popup(|_, window, cx| {
                    let inner = DialogHandle::new("dialog-nested-dialogs-inner", window, cx);
                    let name = value("dialog-nested-dialogs-name", "Bora Baloglu", window, cx);
                    let email = value(
                        "dialog-nested-dialogs-email",
                        "bora@example.com",
                        window,
                        cx,
                    );
                    DialogPopup::new()
                        .show_close_button(false)
                        .header(
                            DialogHeader::new()
                                .child(DialogTitle::new("Manage team member"))
                                .child(DialogDescription::new(
                                    "View and manage a user in your team.",
                                )),
                        )
                        .panel(
                            DialogPanel::new("dialog-nested-dialogs-panel")
                                .flex()
                                .flex_col()
                                .gap(px(16.))
                                .child(detail("Name", "Bora Baloglu", cx))
                                .child(detail("Email", "bora@example.com", cx)),
                        )
                        .footer(
                            DialogFooter::new().child(
                                Dialog::new(&inner)
                                    .child(DialogTrigger::new(
                                        &inner,
                                        outline("dialog-nested-dialogs-edit", "Edit details"),
                                    ))
                                    .popup(move |inner, _, _| {
                                        DialogPopup::new()
                                            .show_close_button(false)
                                            .header(
                                                DialogHeader::new()
                                                    .child(DialogTitle::new("Edit details"))
                                                    .child(DialogDescription::new(
                                                        "Make changes to the member's information.",
                                                    )),
                                            )
                                            .panel(
                                                DialogPanel::new(
                                                    "dialog-nested-dialogs-inner-panel",
                                                )
                                                .flex()
                                                .flex_col()
                                                .gap(px(16.))
                                                .child(field("Name", &name))
                                                .child(field("Email", &email)),
                                            )
                                            .footer(
                                                DialogFooter::new()
                                                    .child(DialogClose::new(
                                                        inner,
                                                        ghost(
                                                            "dialog-nested-dialogs-cancel",
                                                            "Cancel",
                                                        ),
                                                    ))
                                                    .child(
                                                        Button::new("dialog-nested-dialogs-save")
                                                            .label("Save changes"),
                                                    ),
                                            )
                                    }),
                            ),
                        )
                })
                .into_any_element()
        },
    }),
    Block::H3("Close Confirmation"),
    // p-dialog-4
    Block::Preview(Preview {
        id: "dialog-close-confirmation",
        width: None,
        code: CONFIRM_CODE,
        render: |_, window, cx| {
            let dialog = DialogHandle::new("dialog-close-confirmation-dialog", window, cx);
            let state = window.use_keyed_state("dialog-close-confirmation-state", cx, |_, _| {
                Confirm::default()
            });
            if crate::pages::util::opened("dialog-close-confirmation-dialog")
                && !state.read(cx).dialog
            {
                state.update(cx, |s, _| s.dialog = true);
            }
            let message: Entity<TextareaState> =
                window.use_keyed_state("dialog-close-confirmation-message", cx, |window, cx| {
                    coss_gpui::textarea_state(window, cx)
                });
            let (open, ask) = {
                let s = state.read(cx);
                (s.dialog, s.confirm)
            };
            let change = state.clone();
            let typed = message.clone();
            Dialog::new(&dialog)
                .open(open)
                .on_open_change(move |o, _, _, cx| {
                    let dirty = !typed.read(cx).value().is_empty();
                    change.update(cx, |s, cx| {
                        if !o && dirty {
                            s.confirm = true;
                        } else {
                            s.dialog = o;
                        }
                        cx.notify();
                    });
                })
                .child(DialogTrigger::new(
                    &dialog,
                    outline("dialog-close-confirmation-trigger", "Compose"),
                ))
                .popup(move |dialog, window, cx| {
                    let confirm =
                        DialogHandle::new("dialog-close-confirmation-confirm", window, cx);
                    let send_state = state.clone();
                    let send_text = message.clone();
                    let answer = state.clone();
                    let discard_state = state.clone();
                    let discard_text = message.clone();
                    DialogPopup::new()
                        .show_close_button(false)
                        .header(
                            DialogHeader::new()
                                .child(DialogTitle::new("New message"))
                                .child(DialogDescription::new("Type something and try closing.")),
                        )
                        .panel(
                            DialogPanel::new("dialog-close-confirmation-panel").child(
                                Field::new()
                                    .child(Textarea::new(&message).accessibility_label("Message")),
                            ),
                        )
                        .footer(
                            DialogFooter::new()
                                .child(DialogClose::new(
                                    dialog,
                                    ghost("dialog-close-confirmation-cancel", "Cancel"),
                                ))
                                .child(
                                    Button::new("dialog-close-confirmation-send")
                                        .label("Send")
                                        .on_click(move |_, window, cx| {
                                            send_text
                                                .update(cx, |t, cx| t.set_value("", window, cx));
                                            send_state.update(cx, |s, cx| {
                                                s.dialog = false;
                                                cx.notify();
                                            });
                                        }),
                                ),
                        )
                        .child(
                            AlertDialog::new(&confirm)
                                .open(ask)
                                .on_open_change(move |o, _, _, cx| {
                                    answer.update(cx, |s, cx| {
                                        s.confirm = o;
                                        cx.notify();
                                    });
                                })
                                .popup(move |confirm, _, _| {
                                    let discard_state = discard_state.clone();
                                    let discard_text = discard_text.clone();
                                    AlertDialogPopup::new()
                                        .header(
                                            AlertDialogHeader::new()
                                                .child(AlertDialogTitle::new("Discard changes?"))
                                                .child(AlertDialogDescription::new(
                                                    "Your message will be lost.",
                                                )),
                                        )
                                        .footer(
                                            AlertDialogFooter::new()
                                                .child(AlertDialogClose::new(
                                                    confirm,
                                                    ghost(
                                                        "dialog-close-confirmation-back",
                                                        "Go back",
                                                    ),
                                                ))
                                                .child(
                                                    Button::new(
                                                        "dialog-close-confirmation-discard",
                                                    )
                                                    .label("Discard")
                                                    .on_click(move |_, window, cx| {
                                                        discard_text.update(cx, |t, cx| {
                                                            t.set_value("", window, cx)
                                                        });
                                                        discard_state.update(cx, |s, cx| {
                                                            s.confirm = false;
                                                            s.dialog = false;
                                                            cx.notify();
                                                        });
                                                    }),
                                                ),
                                        )
                                }),
                        )
                })
                .into_any_element()
        },
    }),
    Block::H2("Not ported"),
    Block::Bullets(&[
        "`Form` (`p-dialog-1`, `p-dialog-4`, `p-dialog-6`): it draws nothing (`className=\"contents\"`); Save does not submit anything.",
        "The scale animation (`scale-98`, nested dialogs at 90 %): only the opacity animates, as in Tooltip and Toast.",
        "`bottomStickOnMobile`: below `sm` only; these docs are desktop.",
    ]),
];
