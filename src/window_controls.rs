//! **Não existe no coss ui**. Controles nativos da barra de título do Windows.
//! Glifos → Segoe Fluent Icons; hit testing → WindowControlArea do GPUI.
//! Minimizar, maximizar/restaurar e fechar, à direita da barra de título.
//!
//! As áreas são entregues ao Windows (`WindowControlArea`), que cuida do
//! clique e do Snap Layouts do maximizar. Os glifos são os do próprio Windows
//! (Segoe Fluent Icons), como nos botões nativos.
//!
//! Cada botão tampa (`occlude`) o que está atrás dele: numa barra de título
//! que arrasta a janela (`WindowControlArea::Drag`), o GPUI responde ao
//! Windows com a primeira área sob o ponteiro, e a da barra entra antes. Sem
//! isso, o clique no botão vira arraste.

use crate::Theme;
use crate::kit::{
    Div, Hsla, InteractiveElement, ParentElement, Styled, Window, WindowControlArea, div, px,
};

use crate::theme::{palette, solid};

/// Largura de cada botão; a altura é a da barra de título.
const WIDTH: f32 = 46.;
/// Espaço total dos três botões (reservado para o título não passar por baixo).
pub const TOTAL_WIDTH: f32 = WIDTH * 3.;
const GLYPH_SIZE: f32 = 10.;
const GLYPH_FONT: &str = "Segoe Fluent Icons";

const MINIMIZE: &str = "\u{E921}";
const MAXIMIZE: &str = "\u{E922}";
const RESTORE: &str = "\u{E923}";
const CLOSE: &str = "\u{E8BB}";

pub fn window_controls(window: &Window, theme: &Theme, height: f32) -> Div {
    let buttons = areas(window.is_maximized());
    div()
        .flex()
        .flex_row()
        .h(px(height))
        .children(buttons.into_iter().map(|(id, glyph, area)| {
            let (hover_bg, hover_fg): (Hsla, Hsla) = if area == WindowControlArea::Close {
                (solid(palette::WINDOW_CLOSE_HOVER), solid(palette::WHITE))
            } else {
                (theme.accent, theme.foreground)
            };
            div()
                .id(id)
                .w(px(WIDTH))
                .h_full()
                .flex()
                .items_center()
                .justify_center()
                .font_family(GLYPH_FONT)
                .text_size(px(GLYPH_SIZE))
                .text_color(theme.foreground)
                .window_control_area(area)
                .occlude()
                .hover(move |style| style.bg(hover_bg).text_color(hover_fg))
                .child(glyph)
                .children(crate::probe::here(
                    || id.to_owned(),
                    "window-control",
                    crate::probe::square(),
                    Some(height),
                ))
        }))
}

fn areas(maximized: bool) -> [(&'static str, &'static str, WindowControlArea); 3] {
    [
        ("window-minimize", MINIMIZE, WindowControlArea::Min),
        (
            "window-maximize",
            if maximized { RESTORE } else { MAXIMIZE },
            WindowControlArea::Max,
        ),
        ("window-close", CLOSE, WindowControlArea::Close),
    ]
}

#[cfg(test)]
mod tests {
    use super::{MAXIMIZE, RESTORE, TOTAL_WIDTH, areas};
    use crate::kit::WindowControlArea;
    #[test]
    fn native_hit_targets_and_restore_glyph() {
        assert_eq!(TOTAL_WIDTH, 138.);
        for (maximized, glyph) in [(false, MAXIMIZE), (true, RESTORE)] {
            let buttons = areas(maximized);
            assert_eq!(
                buttons.map(|b| b.2),
                [
                    WindowControlArea::Min,
                    WindowControlArea::Max,
                    WindowControlArea::Close
                ]
            );
            assert_eq!(buttons[1].1, glyph);
        }
    }

    /// Uma barra de título que arrasta a janela, com os botões dentro, e
    /// quantas vezes ela viu o ponteiro.
    #[cfg(feature = "headless")]
    struct TitleBar(std::rc::Rc<std::cell::Cell<usize>>);

    #[cfg(feature = "headless")]
    impl crate::kit::Render for TitleBar {
        fn render(
            &mut self,
            window: &mut crate::kit::Window,
            _: &mut crate::kit::Context<Self>,
        ) -> impl crate::kit::IntoElement {
            use crate::kit::{InteractiveElement as _, ParentElement as _, Styled as _, div, px};
            let seen = self.0.clone();
            div()
                .id("title-bar")
                .relative()
                .w(px(400.))
                .h(px(40.))
                .window_control_area(WindowControlArea::Drag)
                .on_mouse_move(move |_, _, _| seen.set(seen.get() + 1))
                .child(
                    div()
                        .absolute()
                        .top_0()
                        .right_0()
                        .child(super::window_controls(window, &crate::Theme::dark(), 40.)),
                )
        }
    }

    /// Sob cada botão, a barra que arrasta sai do teste de ponteiro do GPUI (o
    /// mesmo que responde ao Windows): sobra a área do botão.
    #[cfg(feature = "headless")]
    #[gpui::test]
    fn buttons_win_over_the_drag_area_behind_them(cx: &mut gpui::TestAppContext) {
        use crate::kit::{Modifiers, point, px};
        let seen = std::rc::Rc::new(std::cell::Cell::new(0));
        let (_, cx) = cx.add_window_view({
            let seen = seen.clone();
            move |_, _| TitleBar(seen)
        });
        cx.update(|window, cx| window.draw(cx).clear(cx));
        for button in 0..3 {
            let x = 400. - TOTAL_WIDTH + super::WIDTH * (button as f32 + 0.5);
            cx.simulate_mouse_move(point(px(x), px(20.)), None, Modifiers::default());
            assert_eq!(seen.get(), 0, "a barra responde sob o botão {button}");
        }
        // Fora dos botões ela responde (o ouvinte está vivo).
        cx.simulate_mouse_move(point(px(100.), px(20.)), None, Modifiers::default());
        assert_eq!(seen.get(), 1);
    }
}
