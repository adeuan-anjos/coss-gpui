//! Faixa de miniaturas — **Não existe no coss ui** (extensão do
//! coss-gpui).
//!
//! As miniaturas de uma galeria numa linha, a selecionada inteira e em
//! destaque. Cabendo todas, a fileira fica centrada; não cabendo, ela começa
//! e termina rente à margem de 16 px e rola sozinha, com animação, até a
//! selecionada ficar inteira e o mais perto possível do meio (a roda do mouse
//! também rola, limitada às duas pontas).
//!
//! | Parte | Componente portado |
//! |---|---|
//! | miniatura | `img` `object-cover` `size-14 rounded-lg` (a imagem do [`crate::Avatar`]), sempre o centro da imagem |
//! | sem imagem | `bg-secondary text-secondary-foreground` com o [`crate::Icon`] do tipo |
//! | não selecionada | `opacity-50`, `hover:opacity-80` |
//! | tirar a selecionada ([`ThumbnailStrip::on_remove`]) | [`crate::Button`] `secondary` `icon-xs` redondo com [`crate::Tooltip`], ícone `x`, a 4 px do canto |
//! | acrescentar ([`ThumbnailStrip::on_add`]) | [`crate::Button`] `outline` `icon-lg` com [`crate::Tooltip`], ícone `plus`, no lugar de mais uma miniatura |
//!
//! **Medidas.** Faixa de [`STRIP_HEIGHT`] px, miniaturas de [`THUMB`] px com
//! [`GAP`] px entre elas e [`PAD`] px de margem nas pontas. A rolagem anda
//! em 200 ms pela curva `ease` do CSS, pelo relógio do coss-gpui.

use std::rc::Rc;
use std::time::Duration;

use crate::button::{Button, ButtonSize, ButtonVariant};
use crate::icon::{Icon, IconName};
use crate::kit::{
    App, ElementId, ImageSource, InteractiveElement as _, IntoElement, ObjectFit,
    ParentElement as _, RenderOnce, SharedString, StatefulInteractiveElement as _, Styled as _,
    StyledImage as _, Window, container_query, div, img, prelude::FluentBuilder as _, px,
};
use crate::style::{Transition, css_ease};
use crate::theme::ActiveTheme as _;
use crate::tooltip::Tooltip;

pub const STRIP_HEIGHT: f32 = 80.;
pub const THUMB: f32 = 56.;
pub const GAP: f32 = 8.;
pub const PAD: f32 = 16.;
/// Duração da rolagem até a selecionada.
pub const SCROLL: Duration = Duration::from_millis(200);

/// Uma miniatura.
#[derive(Clone)]
pub struct ThumbnailItem {
    /// O ícone quando não há imagem.
    pub icon: IconName,
    /// Nome para leitores de tela.
    pub name: SharedString,
    pub thumbnail: Option<ImageSource>,
}

type Handler = Rc<dyn Fn(usize, &mut Window, &mut App)>;
type AddHandler = Rc<dyn Fn(&mut Window, &mut App)>;

/// A faixa.
#[derive(IntoElement)]
pub struct ThumbnailStrip {
    id: ElementId,
    items: Vec<ThumbnailItem>,
    selected: usize,
    on_select: Option<Handler>,
    on_remove: Option<(SharedString, Handler)>,
    on_add: Option<(SharedString, AddHandler)>,
}

impl ThumbnailStrip {
    /// `id` prefixa as partes medidas (`id/strip`, `id/thumb-N`, com 1 na
    /// selecionada).
    pub fn new(id: impl Into<ElementId>, items: Vec<ThumbnailItem>, selected: usize) -> Self {
        Self {
            id: id.into(),
            selected: selected.min(items.len().saturating_sub(1)),
            items,
            on_select: None,
            on_remove: None,
            on_add: None,
        }
    }

    /// O botão de tirar na miniatura selecionada (`id/remove`), com o rótulo
    /// e a dica; recebe a posição dela.
    pub fn on_remove(
        mut self,
        label: impl Into<SharedString>,
        handler: impl Fn(usize, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_remove = Some((label.into(), Rc::new(handler)));
        self
    }

    /// O botão de acrescentar depois da última miniatura (`id/add`).
    pub fn on_add(
        mut self,
        label: impl Into<SharedString>,
        handler: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_add = Some((label.into(), Rc::new(handler)));
        self
    }

    pub fn on_select(mut self, handler: impl Fn(usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_select = Some(Rc::new(handler));
        self
    }
}

/// O deslocamento da fileira, em px a partir do começo dela.
struct Scroll {
    offset: Transition,
    /// A selecionada para a qual a faixa rolou (outra: rola de novo).
    shown: Option<usize>,
    /// A roda mexeu depois da última seleção: a faixa fica onde ela deixou.
    manual: bool,
}

/// O lugar da fileira numa faixa de `width` px: a margem esquerda e o
/// limite da rolagem (0 quando cabe tudo).
pub fn layout(count: usize, width: f32) -> (f32, f32) {
    let content = content_width(count);
    if content <= width {
        ((width - content) / 2., 0.)
    } else {
        (0., content - width)
    }
}

/// Largura da fileira com as margens.
pub fn content_width(count: usize) -> f32 {
    if count == 0 {
        return 0.;
    }
    PAD * 2. + THUMB * count as f32 + GAP * (count - 1) as f32
}

/// A rolagem que deixa a miniatura `index` inteira e o mais perto do meio.
pub fn scroll_to(index: usize, count: usize, width: f32) -> f32 {
    let (_, max) = layout(count, width);
    let center = PAD + (THUMB + GAP) * index as f32 + THUMB / 2.;
    (center - width / 2.).clamp(0., max)
}

impl RenderOnce for ThumbnailStrip {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let Self {
            id,
            items,
            selected,
            on_select,
            on_remove,
            on_add,
        } = self;
        // O botão de acrescentar ocupa o lugar de mais uma miniatura.
        let count = items.len() + on_add.is_some() as usize;
        let state = window
            .use_keyed_state((id.clone(), "strip-scroll"), cx, |_, _| Scroll {
                offset: Transition::at(0., SCROLL, Duration::ZERO, css_ease),
                shown: None,
                manual: false,
            })
            .clone();
        let strip_id = id.clone();
        let body = container_query(move |size, window, cx| {
            let width = f32::from(size.width);
            let (left, max) = layout(count, width);
            let now = crate::clock::instant();
            let reduce = cx.reduce_motion();
            state.update(cx, |scroll, _| {
                let target = scroll_to(selected, count, width);
                if scroll.shown != Some(selected) {
                    let far = (scroll.offset.value(now) - target).abs() > width;
                    if scroll.shown.is_none() || far {
                        // A primeira vez, ou um salto maior que a faixa (a
                        // animação passaria com a selecionada fora da vista),
                        // já no lugar, sem animar.
                        scroll.offset = Transition::at(target, SCROLL, Duration::ZERO, css_ease);
                    } else {
                        scroll.offset.set_motion(target, now, reduce);
                    }
                    scroll.shown = Some(selected);
                    scroll.manual = false;
                } else if !scroll.manual {
                    // A largura mudou: o alvo acompanha, sem animar.
                    if (scroll.offset.value(now) - target).abs() > 0.5
                        && !scroll.offset.running(now)
                    {
                        scroll.offset = Transition::at(target, SCROLL, Duration::ZERO, css_ease);
                    } else {
                        scroll.offset.set(target, now);
                    }
                }
            });
            let (offset, running) = {
                let scroll = state.read(cx);
                (
                    scroll.offset.value(now).clamp(0., max),
                    scroll.offset.running(now),
                )
            };
            if running {
                window.request_animation_frame();
            }
            let wheel = state.clone();
            let row = div()
                .absolute()
                .top_0()
                .bottom_0()
                .left(px(left - offset))
                .flex()
                .items_center()
                .gap(px(GAP))
                .px(px(PAD))
                .children(items.iter().enumerate().map(|(i, item)| {
                    let handler = on_select.clone();
                    let picture = match &item.thumbnail {
                        // `aspect_ratio`: sem ele o `img` do GPUI cresce pela
                        // proporção da imagem e uma foto em pé mostrava o
                        // alto, não o centro.
                        Some(source) => img(source.clone())
                            .size_full()
                            .aspect_ratio(1.)
                            .object_fit(ObjectFit::Cover)
                            .into_any_element(),
                        None => div()
                            .size_full()
                            .flex()
                            .items_center()
                            .justify_center()
                            .bg(theme.secondary)
                            .text_color(theme.secondary_foreground)
                            .child(Icon::new(item.icon))
                            .into_any_element(),
                    };
                    let current = i == selected;
                    let remove = on_remove
                        .clone()
                        .filter(|_| current)
                        .map(|(label, handler)| {
                            div().absolute().top(px(4.)).right(px(4.)).child(
                                Tooltip::new(
                                    (strip_id.clone(), "remove-tooltip"),
                                    crate::probe::wrap(
                                        Button::new((strip_id.clone(), "remove"))
                                            .variant(ButtonVariant::Secondary)
                                            .size(ButtonSize::IconXs)
                                            .radius(f32::INFINITY)
                                            .icon(IconName::X)
                                            .accessibility_label(label.clone())
                                            .on_click(move |_, window, cx| {
                                                cx.stop_propagation();
                                                handler(i, window, cx);
                                            }),
                                        || crate::probe::key(&strip_id, "remove"),
                                        "strip-remove",
                                        None,
                                        true,
                                    ),
                                )
                                .content(label),
                            )
                        });
                    div()
                        .id((strip_id.clone(), SharedString::from(format!("thumb-{i}"))))
                        .relative()
                        .flex_none()
                        .size(px(THUMB))
                        .rounded(px(8.))
                        .overflow_hidden()
                        .cursor_pointer()
                        .aria_label(item.name.clone())
                        .when(!current, |this| {
                            this.opacity(0.5).hover(|style| style.opacity(0.8))
                        })
                        .child(picture)
                        .on_click(move |_, window, cx| {
                            if let Some(handler) = &handler {
                                handler(i, window, cx);
                            }
                        })
                        .children(crate::probe::here_interactive(
                            || crate::probe::key(&strip_id, &format!("thumb-{i}")),
                            "viewer-thumb",
                            crate::kit::Corners::all(px(8.)),
                            Some(current as u8 as f32),
                        ))
                        .children(remove)
                }))
                .children(on_add.clone().map(|(label, handler)| {
                    div()
                        .flex_none()
                        .size(px(THUMB))
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(
                            Tooltip::new(
                                (strip_id.clone(), "add-tooltip"),
                                crate::probe::wrap(
                                    Button::new((strip_id.clone(), "add"))
                                        .variant(ButtonVariant::Outline)
                                        .size(ButtonSize::IconLg)
                                        .icon(IconName::Plus)
                                        .accessibility_label(label.clone())
                                        .on_click(move |_, window, cx| handler(window, cx)),
                                    || crate::probe::key(&strip_id, "add"),
                                    "strip-add",
                                    None,
                                    true,
                                ),
                            )
                            .content(label),
                        )
                }));
            div()
                .id((strip_id.clone(), "strip-body"))
                .relative()
                .size_full()
                .overflow_hidden()
                .when(max > 0., |this| {
                    this.on_scroll(move |event, window, cx| {
                        let delta = event.delta.pixel_delta(px(20.));
                        // Roda vertical ou horizontal: as duas andam na fileira.
                        let step = f32::from(delta.x) + f32::from(delta.y);
                        let now = crate::clock::instant();
                        wheel.update(cx, |scroll, _| {
                            let to = (scroll.offset.value(now) - step).clamp(0., max);
                            scroll.offset = Transition::at(to, SCROLL, Duration::ZERO, css_ease);
                            scroll.manual = true;
                        });
                        window.refresh();
                        cx.stop_propagation();
                    })
                })
                .child(row)
        });
        div()
            .relative()
            .flex_none()
            .w_full()
            .h(px(STRIP_HEIGHT))
            .child(body)
            .children(crate::probe::here(
                || crate::probe::key(&id, "strip"),
                "viewer-strip",
                crate::probe::square(),
                Some(selected as f32),
            ))
    }
}

#[cfg(test)]
mod tests {
    use super::{GAP, PAD, THUMB, content_width, layout, scroll_to};

    #[test]
    fn short_rows_are_centered_and_long_rows_start_at_the_margin() {
        let (left, max) = layout(3, 1000.);
        assert_eq!(max, 0.);
        assert_eq!(left * 2. + content_width(3), 1000.);
        let (left, max) = layout(40, 600.);
        assert_eq!(left, 0.);
        assert_eq!(max, content_width(40) - 600.);
    }

    #[test]
    fn the_selected_thumbnail_is_always_whole() {
        let width = 600.;
        for count in [2, 9, 40] {
            let (left, _) = layout(count, width);
            for index in 0..count {
                let offset = scroll_to(index, count, width);
                let x = left + PAD + (THUMB + GAP) * index as f32 - offset;
                assert!(
                    x >= PAD - 0.01 || left > 0.,
                    "{count}/{index}: começa em {x}"
                );
                assert!(
                    x + THUMB <= width - PAD + 0.01,
                    "{count}/{index}: termina em {}",
                    x + THUMB
                );
            }
        }
        // A primeira e a última encostam na margem.
        assert_eq!(scroll_to(0, 40, width), 0.);
        let (_, max) = layout(40, width);
        assert_eq!(scroll_to(39, 40, width), max);
    }
}
