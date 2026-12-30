//! O ícone do [`Avatar`] na cena pintada: o tamanho, o lugar e a cor.

use std::sync::Arc;

use coss_gpui::kit::{
    AppContext as _, Context, IntoElement, ParentElement as _, Render, Styled as _, Window, div,
    hsla, px, size,
};
use coss_gpui::painted::{Prim, Recorder, SpriteKind};
use coss_gpui::{Avatar, IconName, painted};
use gpui::{HeadlessAppContext, PlatformHeadlessRenderer};

/// A caixa (x, y, largura e altura) e a cor.
type Sprite = ([f32; 4], [f32; 4]);

struct View(fn() -> Avatar);

impl Render for View {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().size_full().flex().items_start().child((self.0)())
    }
}

/// Letras de verdade, para contá-las; o texto de teste do GPUI não pinta nada.
#[cfg(windows)]
fn text_system() -> Arc<dyn gpui::PlatformTextSystem> {
    use gpui::Platform as _;
    gpui_platform_windows::WindowsPlatform::new(false)
        .expect("DirectWrite")
        .text_system()
}

#[cfg(not(windows))]
fn text_system() -> Arc<dyn gpui::PlatformTextSystem> {
    Arc::new(gpui::NoopTextSystem::new())
}

/// Os ícones, com a caixa e a cor de cada um, e quantas letras há.
fn drawn(avatar: fn() -> Avatar) -> (Vec<Sprite>, usize) {
    let text = text_system();
    let mut cx = HeadlessAppContext::with_platform(text, Arc::new(()), || {
        Ok(Some(
            Box::new(Recorder::new()) as Box<dyn PlatformHeadlessRenderer>
        ))
    });
    cx.update(coss_gpui::init);
    let window = cx
        .open_window(size(px(200.), px(100.)), |_, cx| cx.new(|_| View(avatar)))
        .unwrap();
    cx.run_until_parked();
    let frame = cx
        .update_window(window.into(), |_, window, _| painted::capture(window))
        .unwrap()
        .expect("a cena");
    let mut icons = Vec::new();
    let mut letters = 0;
    for prim in frame.prims {
        if let Prim::Sprite {
            bounds,
            color,
            kind,
            ..
        } = prim
        {
            match kind {
                SpriteKind::Svg { .. } => icons.push((
                    [
                        bounds.origin.x,
                        bounds.origin.y,
                        bounds.size.width,
                        bounds.size.height,
                    ],
                    color.unwrap(),
                )),
                SpriteKind::Glyph { .. } => letters += 1,
                _ => {}
            }
        }
    }
    (icons, letters)
}

#[test]
fn the_icon_is_half_the_avatar_and_centered() {
    for (avatar, place) in [
        (
            (|| Avatar::new().icon(IconName::Database)) as fn() -> Avatar,
            [8., 8., 16., 16.],
        ),
        (
            || Avatar::new().size(40.).radius(10.).icon(IconName::Database),
            [10., 10., 20., 20.],
        ),
    ] {
        let (icons, _) = drawn(avatar);
        assert_eq!(icons.len(), 1);
        assert_eq!(icons[0].0, place);
    }
}

#[test]
fn the_icon_takes_the_color_and_the_place_of_the_text() {
    let (icons, letters) = drawn(|| {
        Avatar::new()
            .fallback("AB")
            .fallback_color(hsla(0., 1., 0.5, 1.))
            .icon(IconName::Database)
    });
    assert_eq!(letters, 0);
    assert_eq!(icons.len(), 1);
    let [red, green, blue, alpha] = icons[0].1;
    assert!(red > 0.99 && green < 0.01 && blue < 0.01 && alpha > 0.99);
}

#[test]
fn without_an_icon_nothing_changes() {
    let (icons, letters) = drawn(|| Avatar::new().fallback("AB"));
    assert!(icons.is_empty());
    assert_eq!(letters, if cfg!(windows) { 2 } else { 0 });
}
