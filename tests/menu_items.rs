//! Ícone e descrição nos itens de menu.

use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

use coss_gpui::kit::{Context, IntoElement, ParentElement as _, Render, Styled as _, Window, div};
use coss_gpui::{
    Button, IconName, Menu, MenuCheckboxItem, MenuItem, MenuRadioGroup, MenuRadioItem,
};
use gpui::{TestAppContext, VisualTestContext};

struct View(Rc<RefCell<Vec<String>>>);

impl Render for View {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let log = self.0.clone();
        div().size_full().child(
            Menu::new("menu", Button::new("open").label("Open"))
                .default_open(true)
                .radio_group(
                    MenuRadioGroup::new()
                        .default_value("ask")
                        .on_change(move |value, _, _| log.borrow_mut().push(value.to_string()))
                        .item(
                            MenuRadioItem::new("ask", "Supervisionado")
                                .icon(IconName::Lock)
                                .description("Pergunta antes de agir"),
                        )
                        .item(MenuRadioItem::new("all", "Acesso total").icon(IconName::Zap)),
                )
                .checkbox(MenuCheckboxItem::new("Lembrar").description("Nas próximas"))
                .item(
                    MenuItem::new("Regras")
                        .icon(IconName::Settings)
                        .detail("3")
                        .description("O que nunca fazer"),
                ),
        )
    }
}

fn settle(cx: &mut VisualTestContext) {
    for _ in 0..6 {
        cx.executor().advance_clock(Duration::from_millis(60));
        cx.update(|window, cx| {
            window.refresh();
            window.draw(cx).clear(cx);
        });
        cx.run_until_parked();
    }
}

#[gpui::test]
fn the_description_is_read_and_the_items_still_work(cx: &mut TestAppContext) {
    cx.update(|cx| {
        coss_gpui::kit::init(cx);
        coss_gpui::init(cx);
    });
    let log: Rc<RefCell<Vec<String>>> = Rc::default();
    let view = View(log.clone());
    let (_, cx) = cx.add_window_view(move |_, _| view);
    cx.update(|window, _| window.activate_window());
    cx.simulate_accessibility_activation();
    settle(cx);
    let tree = cx
        .update(|window, _| window.debug_a11y_tree_json())
        .unwrap();
    for name in [
        "Supervisionado, Pergunta antes de agir",
        "Acesso total",
        "Lembrar, Nas próximas",
        "Regras, 3, O que nunca fazer",
    ] {
        assert!(
            tree.contains(&format!("\"label\": \"{name}\"")),
            "{name}: {tree}"
        );
    }
    cx.simulate_keystrokes("down");
    cx.simulate_keystrokes("down");
    settle(cx);
    cx.simulate_keystrokes("enter");
    settle(cx);
    assert_eq!(*log.borrow(), ["all"]);
}
