//! O foco dentro de um modal: um clique no vazio do popup não o perde, e o
//! Esc continua a fechar.

use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

use coss_gpui::kit::{
    AnyElement, App, Context, IntoElement, Modifiers, ParentElement as _, Render, Styled as _,
    Window, div, point, px, size,
};
use coss_gpui::{
    AlertDialogPopup, Button, Dialog, DialogHandle, DialogHeader, DialogNavigation, DialogPage,
    DialogPanel, DialogPopup, DialogTitle, Drawer, DrawerHandle, DrawerPopup, Input, InputState,
};
use gpui::{TestAppContext, VisualTestContext};

type Build = Rc<dyn Fn(&mut Window, &mut App) -> AnyElement>;
type Slot = Rc<RefCell<Option<DialogHandle>>>;

struct View(Build);

impl Render for View {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div().size_full().child((self.0)(window, cx))
    }
}

fn settle(cx: &mut VisualTestContext) {
    for _ in 0..40 {
        cx.executor().advance_clock(Duration::from_millis(16));
        cx.update(|window, cx| {
            window.refresh();
            window.draw(cx).clear(cx)
        });
        cx.run_until_parked();
    }
}

/// Abre o modal, clica em `at` (vazio do popup) e aperta Esc.
fn click_then_escape(
    cx: &mut TestAppContext,
    at: (f32, f32),
    build: impl Fn(&DialogHandle) -> AnyElement + 'static,
) {
    cx.update(coss_gpui::init);
    let executor = cx.executor();
    coss_gpui::clock::set_source(Some(Box::new(move || executor.now())));
    let slot: Slot = Rc::default();
    let (_, cx) = cx.add_window_view({
        let slot = slot.clone();
        move |_, _| {
            View(Rc::new(move |window, cx| {
                let handle = DialogHandle::new("modal", window, cx);
                *slot.borrow_mut() = Some(handle.clone());
                build(&handle)
            }))
        }
    });
    cx.simulate_resize(size(px(800.), px(600.)));
    settle(cx);
    let handle = slot.borrow().clone().unwrap();
    cx.update(|window, cx| handle.open(window, cx));
    settle(cx);
    assert!(
        cx.update(|window, cx| window.focused(cx).is_some()),
        "ao abrir, o foco está no modal"
    );
    cx.simulate_click(point(px(at.0), px(at.1)), Modifiers::default());
    settle(cx);
    assert!(
        cx.update(|_, cx| handle.is_open(cx)),
        "o clique caiu dentro do popup"
    );
    assert!(
        cx.update(|window, cx| window.focused(cx).is_some()),
        "o clique no vazio não tira o foco do modal"
    );
    cx.simulate_keystrokes("escape");
    settle(cx);
    assert!(!cx.update(|_, cx| handle.is_open(cx)), "o Esc fecha");
}

fn header() -> DialogHeader {
    DialogHeader::new().child(DialogTitle::new("Title"))
}

#[gpui::test]
fn a_click_on_an_empty_part_of_a_dialog_keeps_the_focus(cx: &mut TestAppContext) {
    click_then_escape(cx, (400., 200.), |handle| {
        Dialog::new(handle)
            .popup(|_, _, _| {
                DialogPopup::new()
                    .header(header())
                    .child(div().h(px(200.)).child(Button::new("in").label("In")))
            })
            .into_any_element()
    });
}

#[gpui::test]
fn a_click_outside_a_field_keeps_the_focus_in_the_dialog(cx: &mut TestAppContext) {
    click_then_escape(cx, (400., 260.), |handle| {
        Dialog::new(handle)
            .popup(|_, window, cx| {
                let field = window.use_keyed_state("field", cx, InputState::new);
                DialogPopup::new()
                    .header(header())
                    .child(div().h(px(200.)).child(Input::new(&field)))
            })
            .into_any_element()
    });
}

#[gpui::test]
fn a_click_on_an_alert_dialog_without_controls_keeps_the_focus(cx: &mut TestAppContext) {
    click_then_escape(cx, (400., 200.), |handle| {
        Dialog::new(handle)
            .popup(|_, _, _| {
                AlertDialogPopup::new()
                    .header(header())
                    .child(div().h(px(200.)))
            })
            .into_any_element()
    });
}

#[gpui::test]
fn a_click_on_an_empty_part_of_a_drawer_keeps_the_focus(cx: &mut TestAppContext) {
    click_then_escape(cx, (400., 560.), |handle: &DrawerHandle| {
        Drawer::new(handle)
            .popup(|_, _, _| DrawerPopup::new().child(div().h(px(200.))))
            .into_any_element()
    });
}

/// O modal de configurações: barra lateral, páginas e painel com rolagem.
fn settings(handle: &DialogHandle, content: f32) -> AnyElement {
    Dialog::new(handle)
        .popup(move |dialog, window, cx| {
            let pages = DialogNavigation::new("pages", dialog, window, cx);
            pages
                .popup(
                    DialogPage::new("General").panel(
                        DialogPanel::new("panel")
                            .child(div().h(px(content)).child(Button::new("in").label("In"))),
                    ),
                    cx,
                )
                .h(px(400.))
                .sidebar(
                    div()
                        .size_full()
                        .child(Button::new("section").label("Section")),
                )
                .sidebar_width(150.)
        })
        .into_any_element()
}

#[gpui::test]
fn a_click_beside_the_title_of_a_page_keeps_the_focus(cx: &mut TestAppContext) {
    click_then_escape(cx, (450., 90.), |handle| settings(handle, 100.));
}

#[gpui::test]
fn a_click_on_a_short_panel_keeps_the_focus(cx: &mut TestAppContext) {
    click_then_escape(cx, (450., 300.), |handle| settings(handle, 100.));
}

#[gpui::test]
fn a_click_on_a_scrolling_panel_keeps_the_focus(cx: &mut TestAppContext) {
    click_then_escape(cx, (450., 300.), |handle| settings(handle, 900.));
}

#[gpui::test]
fn a_click_on_the_sidebar_column_keeps_the_focus(cx: &mut TestAppContext) {
    click_then_escape(cx, (200., 300.), |handle| settings(handle, 100.));
}

/// O nome do X é do app: é o que o leitor de tela ouve.
#[gpui::test]
fn the_close_button_name_is_translatable(cx: &mut TestAppContext) {
    cx.update(coss_gpui::init);
    let (_, cx) = cx.add_window_view(|_, _| {
        View(Rc::new(|window, cx| {
            let dialog = DialogHandle::new("dialog", window, cx);
            let drawer = DrawerHandle::new("drawer", window, cx);
            let page = DialogHandle::new("page", window, cx);
            div()
                .child(
                    Dialog::new(&dialog)
                        .open(true)
                        .popup(|_, _, _| DialogPopup::new().close_label("Fechar aviso")),
                )
                .child(Drawer::new(&drawer).open(true).popup(|_, _, _| {
                    DrawerPopup::new()
                        .show_close_button(true)
                        .close_label("Fechar gaveta")
                }))
                .child(Dialog::new(&page).open(true).popup(|dialog, window, cx| {
                    DialogNavigation::new("pages", dialog, window, cx)
                        .popup(DialogPage::new("Geral").close_label("Fechar ajustes"), cx)
                }))
                .into_any_element()
        }))
    });
    cx.simulate_accessibility_activation();
    settle(cx);
    let tree = cx
        .update(|window, _| window.debug_a11y_tree_json())
        .unwrap_or_default();
    for name in ["Fechar aviso", "Fechar gaveta", "Fechar ajustes"] {
        assert!(tree.contains(name), "falta {name:?} em {tree}");
    }
    assert!(!tree.contains("\"Close\""), "nenhum nome fixo");
}

/// Um Dialog com a página "two" aberta por cima da raiz.
fn second_page(cx: &mut TestAppContext, click: bool) -> (bool, bool) {
    cx.update(coss_gpui::init);
    let executor = cx.executor();
    coss_gpui::clock::set_source(Some(Box::new(move || executor.now())));
    let slot: Slot = Rc::default();
    let navigation: Rc<RefCell<Option<DialogNavigation>>> = Rc::default();
    let (_, cx) = cx.add_window_view({
        let (slot, navigation) = (slot.clone(), navigation.clone());
        move |_, _| {
            View(Rc::new(move |window, cx| {
                let handle = DialogHandle::new("modal", window, cx);
                *slot.borrow_mut() = Some(handle.clone());
                let navigation = navigation.clone();
                Dialog::new(&handle)
                    .popup(move |dialog, window, cx| {
                        let pages = DialogNavigation::new("pages", dialog, window, cx);
                        *navigation.borrow_mut() = Some(pages.clone());
                        let body = div().h(px(100.)).child(Button::new("in").label("In"));
                        let panel = DialogPanel::new("panel").child(body);
                        pages
                            .popup(DialogPage::new("Page").panel(panel), cx)
                            .h(px(400.))
                    })
                    .into_any_element()
            }))
        }
    });
    cx.simulate_resize(size(px(800.), px(600.)));
    settle(cx);
    let handle = slot.borrow().clone().unwrap();
    cx.update(|window, cx| handle.open(window, cx));
    settle(cx);
    let pages = navigation.borrow().clone().unwrap();
    cx.update(|window, cx| pages.push("two", window, cx));
    settle(cx);
    if click {
        cx.simulate_click(point(px(400.), px(300.)), Modifiers::default());
        settle(cx);
    }
    cx.simulate_keystrokes("escape");
    settle(cx);
    let first = cx.update(|_, cx| handle.is_open(cx));
    cx.simulate_keystrokes("escape");
    settle(cx);
    (first, cx.update(|_, cx| handle.is_open(cx)))
}

#[gpui::test]
fn escape_goes_back_a_page_and_then_closes(cx: &mut TestAppContext) {
    assert_eq!(second_page(cx, false), (true, false));
}

#[gpui::test]
fn escape_goes_back_a_page_after_a_click_on_an_empty_part(cx: &mut TestAppContext) {
    assert_eq!(second_page(cx, true), (true, false));
}
