//! `rows_at` e `rewrap` do campo de texto (correção 46 do `gpui-anjos`), de
//! que o `Composer` depende para mudar de forma sem quadro fora do lugar.

use coss_gpui::TextareaState;
use coss_gpui::kit::base::input::Textarea;
use coss_gpui::kit::{
    AppContext as _, Context, Entity, IntoElement, ParentElement as _, Render, Styled as _, Window,
    div, px, size,
};

struct View(Entity<TextareaState>);

impl Render for View {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().size_full().child(Textarea::new(&self.0))
    }
}

#[gpui::test]
fn the_field_wraps_at_the_width_to_come(cx: &mut gpui::TestAppContext) {
    cx.update(coss_gpui::init);
    let (view, cx) = cx.add_window_view(|window, cx| {
        View(cx.new(|cx| {
            TextareaState::new(window, cx)
                .auto_grow(1, 8)
                .default_value("um texto que cabe numa linha larga e quebra numa estreita")
        }))
    });
    cx.simulate_resize(size(px(800.), px(200.)));
    let draw = |cx: &mut gpui::VisualTestContext| {
        cx.update(|window, cx| {
            window.refresh();
            window.draw(cx).clear(cx);
        });
        cx.run_until_parked();
    };
    draw(cx);
    let input = view.read_with(cx, |view, _| view.0.clone());
    let rows = |cx: &mut gpui::VisualTestContext| {
        input.read_with(cx, |state, _| state.display_map().wrap_row_count())
    };
    assert_eq!(rows(cx), 1);
    let narrow = input.update(cx, |state, cx| state.rows_at(px(160.), cx));
    assert!(narrow > 1);
    // Perguntar não muda nada; a largura de agora dá as linhas de agora.
    assert_eq!(rows(cx), 1);
    assert_eq!(input.update(cx, |state, cx| state.rows_at(px(800.), cx)), 1);

    input.update(cx, |state, cx| state.rewrap(px(160.), cx));
    assert_eq!(rows(cx), narrow);
    // O layout na largura prometida confirma as mesmas linhas.
    cx.simulate_resize(size(px(160.), px(400.)));
    draw(cx);
    assert_eq!(rows(cx), narrow);
}
