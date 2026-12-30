//! A barra dividida fora da tabela, numa janela de teste.

use std::cell::Cell;
use std::rc::Rc;

use coss_gpui::kit::{
    Context, Hsla, IntoElement, ParentElement as _, Render, Styled as _, Window, div, px, rgb, size,
};
use coss_gpui::{BarPart, SplitBar};
use gpui::TestAppContext;

struct View {
    height: Rc<Cell<f32>>,
    named: Rc<Cell<bool>>,
}

const COLORS: [u32; 3] = [0xff0000, 0x00ff00, 0x0000ff];

impl Render for View {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let parts = [(2., 0, "50%"), (1., 1, "25%"), (1., 2, "")]
            .map(|(value, ix, text)| BarPart::new(value, rgb(COLORS[ix])).text(text));
        let bar = SplitBar::new("bar", parts).height(self.height.get());
        div().size_full().child(if self.named.get() {
            bar.accessibility_label("Won half")
        } else {
            bar
        })
    }
}

#[gpui::test]
fn the_bar_fills_its_width_at_any_height(cx: &mut TestAppContext) {
    cx.update(coss_gpui::init);
    let (height, named) = (Rc::new(Cell::new(20.)), Rc::new(Cell::new(false)));
    let view = View {
        height: height.clone(),
        named: named.clone(),
    };
    let (_, cx) = cx.add_window_view(move |_, _| view);
    cx.simulate_resize(size(px(400.), px(200.)));
    for tall in [20., 8., 40.] {
        height.set(tall);
        let (scale, quads) = cx.update(|window, cx| {
            window.refresh();
            window.draw(cx).clear(cx);
            (window.scale_factor(), window.painted_quads())
        });
        let mut at = 0.;
        for (color, share) in COLORS.into_iter().zip([0.5, 0.25, 0.25]) {
            let color: Hsla = rgb(color).into();
            let seen = quads
                .iter()
                .filter(|quad| quad.background.as_solid() == Some(color))
                .map(|quad| quad.bounds.intersect(&quad.content_mask.bounds))
                .reduce(|a, b| a.union(&b))
                .expect("uma parte de cada cor");
            assert_eq!(seen.origin.x.as_f32(), at);
            assert_eq!(seen.size.width.as_f32(), 400. * scale * share);
            assert_eq!(seen.size.height.as_f32(), tall * scale);
            at += 400. * scale * share;
        }
    }
}

#[gpui::test]
fn a_screen_reader_hears_the_label_or_the_texts(cx: &mut TestAppContext) {
    cx.update(coss_gpui::init);
    let named = Rc::new(Cell::new(false));
    let view = View {
        height: Rc::new(Cell::new(20.)),
        named: named.clone(),
    };
    let (_, cx) = cx.add_window_view(move |_, _| view);
    cx.simulate_accessibility_activation();
    let mut hears = |text: &str| {
        cx.update(|window, cx| {
            window.refresh();
            window.draw(cx).clear(cx);
        });
        let tree = cx
            .update(|window, _| window.debug_a11y_tree_json())
            .unwrap();
        assert!(tree.contains(text), "{text}: {tree}");
    };
    hears("50%, 25%");
    named.set(true);
    hears("Won half");
}
