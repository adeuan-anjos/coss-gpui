//! O nome do botão para o leitor de tela.

use coss_gpui::kit::{
    Context, IntoElement, ParentElement as _, Render, Styled as _, Text, Window, div,
};
use coss_gpui::{Button, IconName};
use gpui::TestAppContext;

struct View;

impl Render for View {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let who = |id: &'static str, name: &'static str| {
            Button::new(id)
                .label("Excluir")
                .child(Text::new(id.into(), name.into()))
        };
        div()
            .size_full()
            .child(Button::new("plain").icon(IconName::Info).label("Entrar"))
            .child(
                Button::new("given")
                    .label("Ok")
                    .accessibility_label("Aceitar"),
            )
            .child(who("maria", "Maria"))
            .child(who("joao", "João"))
    }
}

/// O pedaço da árvore do botão, até o próximo nó fora dele.
fn button<'a>(tree: &'a str, id: &str) -> &'a str {
    tree.split("\"accesskit_id\"")
        .find(|node| node.contains(&format!("Name(\\\"{id}\\\")")) && node.contains("\"Button\""))
        .expect(id)
}

#[gpui::test]
fn the_text_names_the_button_without_hiding_what_is_inside(cx: &mut TestAppContext) {
    cx.update(coss_gpui::init);
    let (_, cx) = cx.add_window_view(|_, _| View);
    cx.simulate_accessibility_activation();
    cx.update(|window, cx| {
        window.refresh();
        window.draw(cx).clear(cx);
    });
    let tree = cx
        .update(|window, _| window.debug_a11y_tree_json())
        .unwrap();
    assert!(
        button(&tree, "plain").contains("\"label\": \"Entrar\""),
        "{tree}"
    );
    assert!(
        button(&tree, "given").contains("\"label\": \"Aceitar\""),
        "{tree}"
    );
    // O AccessKit junta os textos de dentro quando o botão não tem nome próprio.
    for id in ["maria", "joao"] {
        let node = button(&tree, id);
        assert!(!node.contains("\"label\""), "{node}");
        assert_eq!(node.split("\"children\"").count(), 2, "{node}");
    }
    let texts = tree.matches("\"role\": \"Label\"").count();
    assert_eq!(texts, 4, "{tree}");
    assert_eq!(tree.matches("Excluir").count(), 2, "{tree}");
    assert!(tree.contains("Maria") && tree.contains("João"));
}
