//! Split Bar — **Não existe no coss ui** (extensão do coss-gpui): uma barra
//! dividida em partes na proporção dos valores, cada uma com a cor dela e um
//! texto que some quando não cabe. É a mesma da
//! [`crate::RowCells::push_split`], num elemento para usar num cartão.
//!
//! | Parte | Componente portado |
//! |---|---|
//! | barra, cantos e contorno | [`crate::table`], com a borda do tema |
//! | altura padrão | a da [`crate::Badge`] (`h-5`) |
//!
//! ```ignore
//! SplitBar::new("score", [
//!     BarPart::new(42., green).text("42%"),
//!     BarPart::new(30., gray).text("30%"),
//!     BarPart::new(28., red).text("28%"),
//! ])
//! .accessibility_label("Won 42%, drew 30%, lost 28%")
//! ```

use crate::kit::{
    App, ElementId, FontWeight, Hsla, InteractiveElement as _, IntoElement, ParentElement as _,
    RenderOnce, Role, ShapedLine, SharedString, StatefulInteractiveElement as _, Styled as _,
    TextAlign, TextStyle, Window, canvas, div, point, px,
};
use crate::style::tabular_nums;
use crate::table::{SPLIT_HEIGHT, paint_split};
use crate::theme::{ActiveTheme as _, text_on, with_alpha};

/// O texto de uma parte (`text-xs`), a linha dele e a folga até as divisas.
const PART_TEXT: f32 = 12.;
const PART_LINE: f32 = 16.;
const PART_PADDING: f32 = 4.;

/// Uma parte de uma [`SplitBar`] ou da barra de
/// [`RowCells::push_split`](crate::RowCells::push_split).
#[derive(Clone, Debug, PartialEq)]
pub struct BarPart {
    value: f32,
    color: Hsla,
    text: SharedString,
}

impl BarPart {
    /// `value` conta em relação à soma das partes: porcentagens ou quantidades
    /// dão no mesmo. Negativo, infinito ou `NaN` vale zero.
    pub fn new(value: f32, color: impl Into<Hsla>) -> Self {
        let value = if value.is_finite() { value.max(0.) } else { 0. };
        Self {
            value,
            color: color.into(),
            text: SharedString::default(),
        }
    }

    /// O texto dentro da parte, claro ou escuro conforme a cor dela. Some
    /// quando não cabe.
    pub fn text(mut self, text: impl Into<SharedString>) -> Self {
        self.text = text.into();
        self
    }
}

/// Uma [`BarPart`] já no lugar dela.
#[derive(Clone, Debug)]
pub(crate) struct Slice {
    /// Onde ela acaba, de 0 a 1; começa onde a anterior acabou.
    pub to: f32,
    pub color: Hsla,
    pub text: SharedString,
}

/// A soma é em `f64`: valores enormes não a estouram. Sem nada a mostrar, todas
/// acabam em zero.
pub(crate) fn slices(parts: impl IntoIterator<Item = BarPart>) -> Box<[Slice]> {
    let mut before = 0_f64;
    let mut ends = Vec::new();
    let mut slices: Box<[Slice]> = parts
        .into_iter()
        .map(|part| {
            before += f64::from(part.value);
            ends.push(before);
            Slice {
                to: 0.,
                color: part.color,
                text: part.text,
            }
        })
        .collect();
    if before > 0. {
        for (slice, end) in slices.iter_mut().zip(ends) {
            slice.to = (end / before) as f32;
        }
    }
    slices
}

/// Os textos das partes numa barra de `width` por `height`, cada um no meio da
/// sua, com a distância até o começo da barra. O que não cabe inteiro não
/// aparece: "4…" no lugar de "42%" enganaria. `behind`: o fundo, para as cores
/// translúcidas.
pub(crate) fn part_lines(
    parts: &[Slice],
    (width, height): (f32, f32),
    text: &TextStyle,
    behind: Hsla,
    opacity: f32,
    window: &Window,
) -> Vec<(f32, ShapedLine)> {
    if height < PART_TEXT {
        return Vec::new();
    }
    let mut style = text.clone();
    style.font_weight = FontWeight::MEDIUM;
    let mut before = 0.;
    let mut lines = Vec::new();
    for part in parts {
        let from = std::mem::replace(&mut before, part.to);
        let space = width * (part.to - from);
        // Nenhuma letra tem menos de 1 px: um texto enorme não chega a ser
        // composto.
        let most = space - PART_PADDING * 2.;
        if most <= 0. || part.text.is_empty() || part.text.len() as f32 > most * 4. {
            continue;
        }
        style.color = with_alpha(text_on(behind.blend(part.color)), opacity);
        let text = if part.text.contains(['\n', '\r']) {
            SharedString::from(part.text.replace(['\n', '\r'], " "))
        } else {
            part.text.clone()
        };
        let run = style.to_run(text.len());
        let line = window
            .text_system()
            .shape_line(text, px(PART_TEXT), &[run], None);
        let long = f32::from(line.width());
        if long <= most {
            lines.push((width * from + (space - long) / 2., line));
        }
    }
    lines
}

/// Uma barra dividida em partes, na largura do pai.
#[derive(IntoElement)]
pub struct SplitBar {
    id: ElementId,
    label: Option<SharedString>,
    parts: Vec<BarPart>,
    height: f32,
    surface: Option<Hsla>,
}

impl SplitBar {
    /// As partes, da esquerda para a direita. Sem nenhum valor acima de zero, a
    /// barra aparece vazia.
    pub fn new(id: impl Into<ElementId>, parts: impl IntoIterator<Item = BarPart>) -> Self {
        Self {
            id: id.into(),
            label: None,
            parts: parts.into_iter().collect(),
            height: SPLIT_HEIGHT,
            surface: None,
        }
    }

    /// O que o leitor de tela ouve. Diga o que cada parte é ("White 42%, draws
    /// 30%, Black 28%"); sem isso, ele ouve só os textos das partes.
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// A altura (padrão 20 px). Abaixo de 12 px os textos não aparecem.
    pub fn height(mut self, height: f32) -> Self {
        self.height = if height.is_finite() {
            height.max(1.)
        } else {
            SPLIT_HEIGHT
        };
        self
    }

    /// O fundo onde a barra está (padrão `--background`), que aparece por baixo
    /// de uma cor translúcida.
    pub fn surface(mut self, surface: Hsla) -> Self {
        self.surface = Some(surface);
        self
    }
}

impl RenderOnce for SplitBar {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let behind = self.surface.unwrap_or(theme.background);
        let label = self.label.unwrap_or_else(|| {
            self.parts
                .iter()
                .map(|part| part.text.as_ref())
                .filter(|text| !text.is_empty())
                .collect::<Vec<_>>()
                .join(", ")
                .into()
        });
        let parts = slices(self.parts);
        div()
            .id(self.id)
            .role(Role::Image)
            .aria_label(label)
            .w_full()
            .min_w_0()
            // A altura não cede numa coluna apertada; a largura cede numa linha.
            .h(px(self.height))
            .min_h(px(self.height))
            .child(
                canvas(
                    |_, _, _| {},
                    move |bounds, _, window, cx| {
                        let ends = parts.iter().map(|part| (part.to, behind.blend(part.color)));
                        paint_split(window, bounds, &theme, ends);
                        let mut text = window.text_style();
                        text.font_features = tabular_nums();
                        let (width, height) = (bounds.size.width, bounds.size.height);
                        let room = (f32::from(width), f32::from(height));
                        for (x, line) in part_lines(&parts, room, &text, behind, 1., window) {
                            let at = bounds.origin + point(px(x), (height - px(PART_LINE)) / 2.);
                            // Sem a fonte não há o que pintar.
                            let _ =
                                line.paint(at, px(PART_LINE), TextAlign::Left, None, window, cx);
                        }
                    },
                )
                .size_full(),
            )
    }
}
