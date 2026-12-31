//! O que encosta nas bordas: a linha do `Item::flush` num painel, o texto de apoio do
//! `MenuItem` e o desbotado da `ScrollArea` num canto redondo.

use std::sync::Arc;

use coss_gpui::ai::{CodeBlock, Terminal};
use coss_gpui::kit::{
    AnyElement, App, AppContext as _, Bounds, Context, Hsla, InteractiveElement as _, IntoElement,
    Keystroke, ParentElement as _, Render, Rgba, ScrollHandle, Styled as _, Window, div, point, px,
    size,
};
use coss_gpui::painted::{Prim, Recorder};
use coss_gpui::{
    ActiveTheme as _, FramePanel, Item, ItemContent, Menu, MenuItem, ScrollArea, painted,
};
use gpui::{HeadlessAppContext, PlatformHeadlessRenderer, TestAppContext};

type Build = Box<dyn Fn(&mut Window, &mut App) -> AnyElement>;

struct View(Build);

impl Render for View {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let child = (self.0)(window, cx);
        div().size_full().child(child)
    }
}

fn scene(
    build: impl Fn(&mut Window, &mut App) -> AnyElement + 'static,
    act: impl FnOnce(&mut Window, &mut App),
) -> (Vec<Prim>, coss_gpui::Theme) {
    let text = Arc::new(gpui::NoopTextSystem::new());
    let mut cx = HeadlessAppContext::with_platform(text, Arc::new(()), || {
        Ok(Some(
            Box::new(Recorder::new()) as Box<dyn PlatformHeadlessRenderer>
        ))
    });
    cx.update(coss_gpui::init);
    let window = cx
        .open_window(size(px(300.), px(300.)), |_, cx| {
            cx.new(|_| View(Box::new(build)))
        })
        .unwrap();
    cx.run_until_parked();
    let frame = cx
        .update_window(window.into(), |_, window, cx| {
            act(window, cx);
            for _ in 0..3 {
                window.refresh();
                window.draw(cx).clear(cx);
            }
            painted::capture(window)
        })
        .unwrap()
        .expect("a cena");
    let theme = cx.update(|cx| *cx.theme());
    (frame.prims, theme)
}

/// Um quad com cantos é desenhado em pedaços com a mesma caixa, e os retos não têm raio:
/// junta os de cada caixa.
fn whole(pieces: Vec<(Bounds<f32>, [f32; 4])>) -> Vec<(Bounds<f32>, [f32; 4])> {
    let mut all: Vec<(Bounds<f32>, [f32; 4])> = Vec::new();
    for (bounds, radii) in pieces {
        match all.iter_mut().find(|(own, _)| *own == bounds) {
            Some((_, own)) => (0..4).for_each(|ix| own[ix] = own[ix].max(radii[ix])),
            None => all.push((bounds, radii)),
        }
    }
    all.sort_by(|a, b| a.0.top().total_cmp(&b.0.top()));
    all
}

fn is(color: [f32; 4], wanted: Hsla) -> bool {
    let wanted = Rgba::from(wanted);
    let wanted = [wanted.r * 255., wanted.g * 255., wanted.b * 255., wanted.a];
    let near = color.iter().zip(wanted).zip([1., 1., 1., 0.01]);
    near.into_iter().all(|((a, b), room)| (a - b).abs() < room)
}

#[test]
fn a_flush_row_rounds_only_at_the_ends_of_the_panel() {
    let build = |_: &mut Window, _: &mut App| {
        let row = |ix: usize| {
            Item::new(("row", ix))
                .flush(ix == 0, ix == 2)
                .selected(true)
                .content(ItemContent::new().title("Row"))
                .on_click(|_, _, _| {})
        };
        let rows = (0..3).map(row);
        let list = div().flex().flex_col().children(rows);
        div()
            .w(px(200.))
            .child(FramePanel::new().padding(0.).child(list))
            .into_any_element()
    };
    let (prims, theme) = scene(build, |window, cx| {
        // O anel só aparece para quem usa o teclado.
        let key = Keystroke::parse("tab").unwrap();
        window.dispatch_keystroke(key, cx);
        window.focus_next(cx);
    });
    let mut rows = Vec::new();
    let mut rings = Vec::new();
    for prim in prims {
        match prim {
            Prim::Quad {
                bounds,
                background: Some(color),
                radii,
                ..
            } if is(color, theme.accent) => rows.push((bounds, radii)),
            Prim::Shadow {
                element,
                color,
                inset: true,
                ..
            } if is(color, theme.ring) => rings.push(element),
            _ => {}
        }
    }
    let rows = whole(rows);
    rings.dedup();
    let radii: Vec<_> = rows.iter().map(|(_, radii)| *radii).collect();
    let round = coss_gpui::frame::PANEL_RADIUS - 1.;
    // Em cima (esquerda, direita), embaixo.
    assert_eq!(
        radii,
        [[round, round, 0., 0.], [0.; 4], [0., 0., round, round],]
    );
    for (bounds, _) in &rows {
        // Por dentro da borda de 1 px do painel.
        assert_eq!((bounds.left(), bounds.right()), (1., 199.));
    }
    assert_eq!(rings, [rows[0].0], "o anel tem a forma da linha");
}

/// O desbotado acaba na curva do canto em toda a rolagem, também quando falta menos que
/// o raio.
#[test]
fn the_fade_stays_inside_a_round_corner() {
    for left in [1., 2., 8., 12., 16., 24., 200.] {
        let handle = ScrollHandle::new();
        let own = handle.clone();
        let build = move |_: &mut Window, _: &mut App| {
            div()
                .size(px(200.))
                .child(
                    ScrollArea::new("area")
                        .track_scroll(&own)
                        .vertical(true)
                        .scroll_fade(true)
                        .rounded_br(px(15.))
                        .size_full()
                        .child(div().id("tall").h(px(1000.)).flex_shrink_0()),
                )
                .into_any_element()
        };
        let (prims, _) = scene(build, move |_, _| {
            handle.set_offset(point(px(0.), px(-(800. - left))))
        });
        let fades = prims
            .iter()
            .filter_map(|prim| match prim {
                Prim::Quad {
                    bounds,
                    background: None,
                    radii,
                    ..
                } if bounds.bottom() == 200. => Some((*bounds, *radii)),
                _ => None,
            })
            .collect();
        let fades = whole(fades);
        assert_eq!(fades.len(), 1, "faltando {left}: {fades:?}");
        let (bounds, radii) = fades[0];
        assert_eq!(radii, [0., 0., 15., 0.], "faltando {left}");
        // Um raio maior que o retângulo seria cortado, e o canto ficaria reto.
        assert!(bounds.size.height >= 15., "{bounds:?} faltando {left}");
    }
}

struct Disks;

impl Render for Disks {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().child(
            Menu::new("menu", coss_gpui::Button::new("open").label("Move to"))
                .default_open(true)
                .item(MenuItem::new("Archive").detail("175.8 GB free"))
                .item(MenuItem::new("Backup").detail("Read only").disabled(true)),
        )
    }
}

#[gpui::test]
fn the_detail_of_a_menu_item_is_heard(cx: &mut TestAppContext) {
    cx.update(coss_gpui::init);
    let (_, cx) = cx.add_window_view(|_, _| Disks);
    cx.simulate_accessibility_activation();
    for _ in 0..5 {
        cx.update(|window, cx| {
            window.refresh();
            window.draw(cx).clear(cx)
        });
        cx.run_until_parked();
    }
    let tree = cx
        .update(|window, _| window.debug_a11y_tree_json())
        .expect("sem árvore");
    for name in ["\"Archive, 175.8 GB free\"", "\"Backup, Read only\""] {
        assert!(tree.contains(name), "{tree}");
    }
}

/// O código que passa dos lados aparece até a borda: só o alto e o pé desbotam.
#[test]
fn code_fades_only_at_the_top_and_bottom() {
    let text = format!("{}\n", "palavra ".repeat(60)).repeat(80);
    for terminal in [false, true] {
        let text = text.clone();
        let build = move |_: &mut Window, _: &mut App| {
            let block = match terminal {
                true => Terminal::new("block", "ls")
                    .output(text.clone())
                    .max_height(150.)
                    .into_any_element(),
                false => CodeBlock::new("block", text.clone())
                    .max_height(150.)
                    .into_any_element(),
            };
            div().w(px(200.)).child(block).into_any_element()
        };
        let (prims, _) = scene(build, |_, _| {});
        let fades: Vec<_> = prims
            .iter()
            .filter_map(|prim| match prim {
                Prim::Quad {
                    bounds,
                    background: None,
                    ..
                } if bounds.size.width >= 20. && bounds.size.height >= 20. => Some(*bounds),
                _ => None,
            })
            .collect();
        assert!(!fades.is_empty(), "o pé desbota");
        for fade in fades {
            assert!(
                fade.size.width > fade.size.height,
                "desbotado do lado: {fade:?}"
            );
        }
    }
}
