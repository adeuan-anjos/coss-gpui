//! Página Dialog Navigation — extensão do coss-gpui: páginas dentro de um
//! [`coss_gpui::Dialog`], com voltar.

use coss_gpui::kit::{
    AnyElement, App, IntoElement, ParentElement as _, Styled as _, Window, div, px,
};
use coss_gpui::{
    Dialog, DialogHandle, DialogNavigation, DialogPage, DialogPanel, DialogTrigger, Input,
    InputState,
};

use crate::page::{Block, Preview};
use crate::pages::dialog::{open_on_start, outline, terms};

const CODE: &str = r#"let dialog = DialogHandle::new("settings", window, cx);
let nav = DialogNavigation::new("settings", &dialog, window, cx);
Dialog::new(&dialog)
    .child(DialogTrigger::new(&dialog, Button::new("open").variant(ButtonVariant::Outline).label("Open settings")))
    .popup(move |_, _, cx| {
        let page = match nav.page(cx).as_deref() {
            Some("terms") => DialogPage::new("Terms & Conditions")
                .panel(DialogPanel::new("terms").child(terms(cx))),
            _ => DialogPage::new("Settings")
                .description("Pick a section.")
                .panel(DialogPanel::new("root").child(Button::new("go").label("Terms & Conditions").on_click({
                    let nav = nav.clone();
                    move |_, window, cx| nav.push("terms", window, cx)
                }))),
        };
        nav.popup(page, cx)
    })"#;

/// Uma página com um campo de busca à direita do título.
fn action_demo(window: &mut Window, cx: &mut App) -> AnyElement {
    let dialog = DialogHandle::new("dialog-navigation-action-dialog", window, cx);
    let nav = DialogNavigation::new("dialog-navigation-action", &dialog, window, cx);
    let search = window.use_keyed_state("dialog-navigation-action-search", cx, |window, cx| {
        InputState::new(window, cx).placeholder("Search")
    });
    Dialog::new(&dialog)
        .child(coss_gpui::probe::wrap(
            DialogTrigger::new(
                &dialog,
                outline("dialog-navigation-action-trigger", "Open storage"),
            ),
            || "dialog-navigation-action-open".into(),
            "dialog-trigger",
            None,
            true,
        ))
        .popup(move |_, _, cx| {
            let page = DialogPage::new("Storage")
                .action(div().w(px(192.)).child(Input::new(&search)))
                .panel(DialogPanel::new("dialog-navigation-action-panel").child(terms(cx)));
            nav.popup(page, cx)
        })
        .into_any_element()
}

pub const BLOCKS: &[Block] = &[
    Block::Title {
        title: "Dialog Navigation",
        description: "Not part of coss ui. Pages inside one Dialog, with a back button in the header: Escape goes back one page and closes the dialog on the first page.",
    },
    Block::Text(
        "`DialogNavigation` is a coss-gpui extension (coss ui has no pages inside one dialog): `push` opens a page on top, the header shows a back button, Escape goes back one page and closes the dialog on the first page, a click outside closes it from any page, and each page keeps its own scroll. Closing the dialog returns to the first page.",
    ),
    Block::Preview(Preview {
        id: "dialog-navigation-hero",
        width: None,
        code: CODE,
        render: |_, window, cx| {
            let dialog = DialogHandle::new("dialog-navigation-dialog", window, cx);
            open_on_start("dialog-navigation-dialog", &dialog, window, cx);
            let nav = DialogNavigation::new("dialog-navigation", &dialog, window, cx);
            Dialog::new(&dialog)
                .child(DialogTrigger::new(
                    &dialog,
                    outline("dialog-navigation-trigger", "Open settings"),
                ))
                .popup(move |_, _, cx| {
                    let page = match nav.page(cx).as_deref() {
                        Some("terms") => DialogPage::new("Terms & Conditions").panel(
                            DialogPanel::new("dialog-navigation-terms")
                                // gpui: o texto do corpo do site do coss (`text-base`, 16 px, linha 24).
                                .text_size(px(16.))
                                // gpui: o texto do corpo do site do coss (`text-base`, 16 px, linha 24).
                                .line_height(px(24.))
                                .child(terms(cx)),
                        ),
                        _ => {
                            let go = nav.clone();
                            DialogPage::new("Settings")
                                .description("Pick a section.")
                                .panel(DialogPanel::new("dialog-navigation-root").child(
                                    outline("dialog-navigation-go", "Terms & Conditions").on_click(
                                        move |_, window, cx| go.push("terms", window, cx),
                                    ),
                                ))
                        }
                    };
                    nav.popup(page, cx)
                })
                .into_any_element()
        },
    }),
    Block::H3("Header action"),
    Block::Text(
        "`DialogPage::action` puts a piece on the right of the title, in the same header and before the close button: a search field or a button.",
    ),
    Block::Preview(Preview {
        id: "dialog-navigation-action",
        width: None,
        code: r#"DialogPage::new("Storage")
    .action(div().w(px(192.)).child(Input::new(&search)))
    .panel(DialogPanel::new("storage"))"#,
        render: |_, window, cx| action_demo(window, cx),
    }),
    Block::H2("Installation"),
    Block::Text("Part of `coss-gpui`; see the Button page for the dependency."),
    Block::H2("Usage"),
    Block::Code(
        "use coss_gpui::{Dialog, DialogHandle, DialogNavigation, DialogPage, DialogPanel};",
    ),
    Block::Text(
        "`DialogNavigation::new(id, &dialog, window, cx)` keeps the page stack; `page(cx)` says which page is in front (`None` on the first page), `push` and `back` change it, and `popup(page, cx)` builds the `DialogPopup` for a `DialogPage` (title, description, a `DialogPanel` or any other body, footer). Give each page's panel its own id to keep its scroll.",
    ),
];
