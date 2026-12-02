//! **Não existe no coss ui**. Controles nativos da barra de título do Windows.
//! Glifos → Segoe Fluent Icons; hit testing → WindowControlArea do GPUI.
//! Minimizar, maximizar/restaurar e fechar, à direita da barra de título.
//!
//! As áreas são entregues ao Windows (`WindowControlArea`), que cuida do
//! clique e do Snap Layouts do maximizar. Os glifos são os do próprio Windows
//! (Segoe Fluent Icons), como nos botões nativos.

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
}
