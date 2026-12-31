//! O botão desabilitado na cor do navegador, onde quer que ele esteja.

use coss_gpui::kit::{
    Context, Hsla, InteractiveElement as _, IntoElement, ParentElement as _, Render, Styled as _,
    Window, div, px, rgb,
};
use coss_gpui::theme::{group_opacity, over};
use coss_gpui::{
    ActiveTheme as _, Button, ButtonSize, ButtonVariant, Input, InputGroup, InputGroupAddon,
    InputState, Theme,
};
use gpui::{Rgba, TestAppContext, VisualTestContext, point};

const VARIANTS: [ButtonVariant; 4] = [
    ButtonVariant::Default,
    ButtonVariant::Secondary,
    ButtonVariant::Outline,
    ButtonVariant::Destructive,
];

struct View {
    behind: u32,
    /// Num campo, em vez de solto.
    group: bool,
}

/// Um botão por variante, de 40 em 40 px, com o desabilitado ao lado do habilitado.
impl Render for View {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let fields: Vec<_> = (0..VARIANTS.len())
            .map(|ix| window.use_keyed_state(("field", ix), cx, InputState::new))
            .collect();
        let row = |(ix, variant): (usize, ButtonVariant)| {
            let button = |disabled: bool| {
                Button::new(("button", ix * 2 + usize::from(disabled)))
                    .variant(variant)
                    .size(ButtonSize::Xs)
                    .label("Disabled")
                    .disabled(disabled)
            };
            let row = div().id(("row", ix)).h(px(40.)).w(px(300.));
            match self.group {
                true => row.child(
                    InputGroup::new(("group", ix))
                        .input(Input::new(&fields[ix]))
                        .addon(InputGroupAddon::inline_end().button(button(true))),
                ),
                false => row.flex().child(button(true)),
            }
        };
        div()
            .size_full()
            .bg(rgb(self.behind))
            .children(VARIANTS.into_iter().enumerate().map(row))
    }
}

fn open(cx: &mut TestAppContext, behind: u32, group: bool, dark: bool) -> &mut VisualTestContext {
    cx.update(|cx| {
        coss_gpui::init(cx);
        cx.set_global(if dark { Theme::dark() } else { Theme::light() });
    });
    let (_, cx) = cx.add_window_view(move |_, _| View { behind, group });
    for _ in 0..3 {
        cx.update(|window, cx| {
            window.refresh();
            window.draw(cx).clear(cx);
        });
    }
    cx
}

/// As cores pintadas embaixo do ponto do meio de cada botão: tudo o que está atrás dele,
/// e com ele.
fn painted(cx: &mut VisualTestContext, row: usize) -> (Hsla, Hsla) {
    cx.update(|window, _| {
        let scale = window.scale_factor();
        let quads = window.painted_quads();
        // O fundo do botão é a primeira caixa de 24 px da linha; a borda vem depois.
        let button = quads
            .iter()
            .position(|quad| {
                let b = quad.bounds.map(|value| value.as_f32() / scale);
                let inside = (row as f32 * 40.0..(row + 1) as f32 * 40.).contains(&b.origin.y);
                inside && b.size.width > 30. && (b.size.height - 24.).abs() < 0.6
            })
            .unwrap_or_else(|| {
                let boxes = quads
                    .iter()
                    .map(|quad| quad.bounds.map(|v| v.as_f32() / scale));
                panic!("linha {row}: {:?}", boxes.collect::<Vec<_>>())
            });
        let at = quads[button].bounds.center();
        let behind = quads[..button]
            .iter()
            .filter(|quad| quad.bounds.contains(&point(at.x, at.y)))
            .filter_map(|quad| quad.background.as_solid())
            .fold(rgb(0).into(), |under, color| over(color, under));
        let own = quads[button].background.as_solid().unwrap();
        (behind, over(own, behind))
    })
}

fn levels(color: Hsla) -> [f32; 3] {
    let color: Rgba = color.into();
    [color.r, color.g, color.b].map(|channel| channel * 255.)
}

#[gpui::test]
fn the_disabled_color_follows_what_is_behind(cx: &mut TestAppContext) {
    for dark in [false, true] {
        for behind in [0xffffff, 0x1d1d1d, 0x3b82f6] {
            for group in [false, true] {
                let mut cx = cx.new_app();
                let cx = open(&mut cx, behind, group, dark);
                let theme = cx.update(|_, cx| *cx.theme());
                for (row, variant) in VARIANTS.into_iter().enumerate() {
                    let (under, got) = painted(cx, row);
                    let bg = match variant {
                        ButtonVariant::Default => theme.primary,
                        ButtonVariant::Secondary => theme.secondary,
                        ButtonVariant::Destructive => theme.destructive,
                        _ => continue,
                    };
                    let want = levels(group_opacity(bg, 0.64, under));
                    let got = levels(got);
                    let far = got.iter().zip(want).map(|(a, b)| (a - b).abs());
                    assert!(
                        far.fold(0., f32::max) <= 1.,
                        "{variant:?} dark {dark} group {group} sobre {behind:x}: {got:?}, no navegador {want:?}"
                    );
                }
            }
        }
    }
}
