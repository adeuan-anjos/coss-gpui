//! O aviso numa janela de teste: o que o leitor de tela ouve, o foco, a quebra
//! de linha e o lugar dos botões.

use std::cell::Cell;
use std::rc::Rc;

use coss_gpui::kit::{
    Bounds, Context, IntoElement, ParentElement as _, Render, Styled as _, Window, div, px, size,
};
use coss_gpui::{Alert, AlertDescription, AlertVariant, Button, ButtonSize, IconName};
use gpui::{TestAppContext, VisualTestContext};

const TEXT: &str = "The browser window was closed before you finished signing in. \
                    Open it again to continue where you stopped.";

#[derive(Clone, Default)]
struct Show {
    alert: Rc<Cell<bool>>,
    icon_label: Rc<Cell<bool>>,
}

struct View(Show);

impl Render for View {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let alert = || {
            let alert = Alert::new("alert")
                .variant(AlertVariant::Error)
                .icon(IconName::CircleAlert)
                .title("Sign-in canceled")
                .description(
                    AlertDescription::new(TEXT)
                        .child(Button::new("help").size(ButtonSize::Xs).label("Help")),
                )
                .action(Button::new("retry").size(ButtonSize::Xs).label("Retry"))
                .w(px(336.));
            if self.0.icon_label.get() {
                alert.icon_label("Error")
            } else {
                alert
            }
        };
        div()
            .size_full()
            .child(Button::new("outside").label("Outside"))
            .children(self.0.alert.get().then(alert))
    }
}

fn open(cx: &mut TestAppContext, width: f32) -> (Show, &mut VisualTestContext) {
    cx.update(coss_gpui::init);
    let show = Show::default();
    let view = View(show.clone());
    let (_, cx) = cx.add_window_view(move |_, _| view);
    cx.simulate_resize(size(px(width), px(600.)));
    cx.update(|window, _| window.activate_window());
    cx.simulate_accessibility_activation();
    (show, cx)
}

fn tree(cx: &mut VisualTestContext) -> String {
    for _ in 0..2 {
        cx.update(|window, cx| {
            window.refresh();
            window.draw(cx).clear(cx);
        });
        cx.run_until_parked();
    }
    cx.update(|window, _| window.debug_a11y_tree_json())
        .expect("sem árvore")
}

/// O pedaço da árvore do nó com este `element_id`.
fn node<'a>(tree: &'a str, id: &str) -> &'a str {
    let at = tree.find(&format!("Name(\\\"{id}\\\")")).expect(id);
    let start = tree[..at].rfind("\"accesskit_id\"").unwrap();
    let end = tree[at..].find("\"accesskit_id\"");
    &tree[start..end.map_or(tree.len(), |end| at + end)]
}

#[gpui::test]
fn it_is_read_as_one_text_and_keeps_the_focus(cx: &mut TestAppContext) {
    let (show, cx) = open(cx, 800.);
    cx.update(|window, cx| window.focus_next(cx));
    let before = tree(cx);
    assert!(!before.contains("Alert"), "{before}");
    let focus = |tree: &str| {
        let line = tree.lines().find(|line| line.contains("gpui_focus"));
        let key = line
            .unwrap()
            .split('"')
            .nth(3)
            .expect("sem foco")
            .to_string();
        let at = tree.find(&format!("\"{key}\": {{")).unwrap();
        tree[at..]
            .split("element_id")
            .nth(1)
            .unwrap()
            .contains("outside")
    };
    assert!(focus(&before));

    show.alert.set(true);
    let after = tree(cx);
    let alert = node(&after, "alert");
    assert!(alert.contains("\"role\": \"Alert\""), "{alert}");
    let heard = format!("\"label\": \"Sign-in canceled. {TEXT}\"");
    assert!(alert.contains(&heard), "{alert}");
    // O nome do botão é o texto dele.
    let retry = node(&after, "retry");
    assert!(retry.contains("\"label\": \"Retry\""), "{retry}");
    // Sem ação nem foco próprio.
    assert!(!alert.contains("on_action"), "{alert}");
    let first = after.split("element_id").nth(1).unwrap();
    assert!(first.contains("outside"));
    assert!(focus(&after), "{after}");

    show.icon_label.set(true);
    let named = tree(cx);
    assert!(
        named.contains("\"label\": \"Error. Sign-in canceled. "),
        "{named}"
    );
}

#[gpui::test]
fn tab_reaches_only_the_controls_inside(cx: &mut TestAppContext) {
    let (show, cx) = open(cx, 800.);
    show.alert.set(true);
    let tree = tree(cx);
    assert!(tree.contains("\"tab_stop_count\": 3"), "{tree}");
}

/// As caixas do aviso e do botão, pelos retângulos pintados.
fn boxes(cx: &mut VisualTestContext) -> (Bounds<f32>, Bounds<f32>) {
    tree(cx);
    let (scale, quads) = cx.update(|window, _| (window.scale_factor(), window.painted_quads()));
    let boxes: Vec<_> = (quads.iter())
        .map(|quad| quad.bounds.map(|value| value.as_f32() / scale))
        .collect();
    let alert = *(boxes.iter())
        .find(|bounds| bounds.size.width == 336.)
        .expect("sem a caixa do aviso");
    // `Retry` é o último botão de 24 px pintado dentro do aviso.
    let retry = *(boxes.iter())
        .rfind(|bounds| bounds.size.height == 24. && bounds.origin.y > alert.origin.y)
        .expect("sem o botão");
    (alert, retry)
}

#[gpui::test]
fn the_text_wraps_and_the_button_follows_the_window(cx: &mut TestAppContext) {
    let (show, cx) = open(cx, 800.);
    show.alert.set(true);
    // `sm:`: à direita, no meio da altura.
    let (alert, retry) = boxes(cx);
    let right = |bounds: &Bounds<f32>| bounds.origin.x + bounds.size.width;
    let middle = |bounds: &Bounds<f32>| bounds.origin.y + bounds.size.height / 2.;
    // Borda, `py-3`, título, 2, o texto em mais de uma linha, 10, `Help`.
    let lines = (alert.size.height - 2. - 24. - 20. - 2. - 10. - 24.) / 20.;
    assert!(lines >= 3. && lines.fract() == 0., "{alert:?}");
    assert_eq!(right(&alert) - right(&retry), 15.);
    assert!(
        (middle(&alert) - middle(&retry)).abs() <= 0.5,
        "{alert:?} {retry:?}"
    );

    // `max-sm:`: embaixo do texto, na coluna dele.
    cx.simulate_resize(size(px(500.), px(600.)));
    let (alert, retry) = boxes(cx);
    assert_eq!(retry.origin.x - alert.origin.x, 1. + 14. + 16. + 8.);
    let bottom = |bounds: &Bounds<f32>| bounds.origin.y + bounds.size.height;
    assert_eq!(bottom(&alert) - bottom(&retry), 13.);
}
