//! Palco da mídia — **Não existe no coss ui** (extensão do coss-gpui).
//!
//! A área que mostra a foto, o vídeo, a página ou o cartão de um arquivo,
//! com as setas de anexo anterior e próximo nas bordas, sempre na metade da
//! altura do palco (o palco tem o mesmo tamanho para qualquer tipo, então as
//! setas não andam ao trocar de anexo). [`pan_zoom`] encaixa uma imagem no
//! palco, ampliada pelo zoom e arrastável até cada borda.
//!
//! | Parte | Componente portado |
//! |---|---|
//! | anterior e próximo | [`crate::Button`] `outline` `icon` com [`crate::Tooltip`], ícones `chevron-left` e `chevron-right` |
//! | conteúdo | o elemento do aplicativo, centrado (`flex items-center justify-center`) |
//!
//! **Medidas.** As setas a 16 px das bordas, centradas na altura; a imagem
//! com 16 px de folga em volta, vezes o zoom.

use std::rc::Rc;

use crate::button::ButtonVariant;
use crate::icon::IconName;
use crate::kit::{
    AnyElement, App, CursorStyle, ElementId, InteractiveElement as _, IntoElement, MouseButton,
    ParentElement as _, Pixels, Point, RenderOnce, SharedString, Styled as _, Window,
    container_query, div, prelude::FluentBuilder as _, px, relative,
};
use crate::media_controls::icon_action;

/// Distância das setas às bordas.
pub const ARROW_INSET: f32 = 16.;
/// Folga da imagem em volta (no zoom 1).
pub const INSET: f32 = 16.;

/// Os textos das setas.
#[derive(Clone)]
pub struct StageLabels {
    pub previous: SharedString,
    pub next: SharedString,
}

impl Default for StageLabels {
    fn default() -> Self {
        Self {
            previous: "Previous".into(),
            next: "Next".into(),
        }
    }
}

type Handler = Rc<dyn Fn(&mut Window, &mut App)>;

/// O palco.
#[derive(IntoElement)]
pub struct MediaStage {
    id: ElementId,
    content: AnyElement,
    value: Option<f32>,
    arrows: bool,
    previous: Option<Handler>,
    next: Option<Handler>,
    labels: StageLabels,
}

impl MediaStage {
    /// `id` prefixa as partes medidas (`id/stage`, com `value`;
    /// `id/previous`, `id/next`).
    pub fn new(id: impl Into<ElementId>, content: impl IntoElement) -> Self {
        Self {
            id: id.into(),
            content: content.into_any_element(),
            value: None,
            arrows: false,
            previous: None,
            next: None,
            labels: StageLabels::default(),
        }
    }

    /// O valor da sonda do palco (o item e o tipo, nos roteiros).
    pub fn value(mut self, value: f32) -> Self {
        self.value = Some(value);
        self
    }

    /// Mostra as setas (numa galeria com mais de um item). Sem
    /// [`MediaStage::on_previous`] ou [`MediaStage::on_next`], a seta fica
    /// desabilitada no lugar dela.
    pub fn arrows(mut self, arrows: bool) -> Self {
        self.arrows = arrows;
        self
    }

    pub fn on_previous(
        mut self,
        handler: Option<impl Fn(&mut Window, &mut App) + 'static>,
    ) -> Self {
        self.previous = handler.map(|h| Rc::new(h) as Handler);
        self
    }

    pub fn on_next(mut self, handler: Option<impl Fn(&mut Window, &mut App) + 'static>) -> Self {
        self.next = handler.map(|h| Rc::new(h) as Handler);
        self
    }

    pub fn labels(mut self, labels: StageLabels) -> Self {
        self.labels = labels;
        self
    }
}

impl RenderOnce for MediaStage {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            id,
            content,
            value,
            arrows,
            previous,
            next,
            labels,
        } = self;
        let side = |part: &'static str, icon, label: SharedString, handler: Option<Handler>| {
            let enabled = handler.is_some();
            icon_action(
                &id,
                part,
                icon,
                label,
                ButtonVariant::Outline,
                None,
                !enabled,
                move |window, cx| {
                    if let Some(handler) = &handler {
                        handler(window, cx);
                    }
                },
            )
        };
        let mut stage = div()
            .id((id.clone(), "stage"))
            .relative()
            .flex()
            .flex_1()
            .min_h_0()
            .w_full()
            .overflow_hidden()
            .items_center()
            .justify_center()
            .child(content)
            .children(crate::probe::here(
                || crate::probe::key(&id, "stage"),
                "viewer-stage",
                crate::probe::square(),
                value,
            ));
        if arrows {
            stage = stage
                .child(
                    div()
                        .absolute()
                        .left(px(ARROW_INSET))
                        .top(relative(0.5))
                        .mt(px(-18.))
                        .child(side(
                            "previous",
                            IconName::ChevronLeft,
                            labels.previous.clone(),
                            previous,
                        )),
                )
                .child(
                    div()
                        .absolute()
                        .right(px(ARROW_INSET))
                        .top(relative(0.5))
                        .mt(px(-18.))
                        .child(side(
                            "next",
                            IconName::ChevronRight,
                            labels.next.clone(),
                            next,
                        )),
                );
        }
        stage
    }
}

/// O deslocamento da imagem ampliada (por palco) e o arraste em curso.
#[derive(Clone, Copy, Default)]
struct Pan {
    zoom: f32,
    offset: Point<Pixels>,
    drag: Option<(Point<Pixels>, Point<Pixels>)>,
}

/// A imagem que `picture(largura, altura)` desenha, no palco menos
/// [`INSET`], vezes `zoom`, centrada. O `img` impõe a proporção da imagem à
/// própria caixa e ignora tamanhos relativos: o palco é medido e a caixa
/// recebe tamanho fixo; o `object_fit` encaixa a imagem dentro dela.
///
/// Maior que o palco, a imagem anda pela roda do mouse e pelo arraste até
/// cada borda (o deslocamento volta a zero quando o zoom muda). A sonda
/// `id/pan` mede o deslocamento.
pub fn pan_zoom(
    id: &ElementId,
    zoom: f32,
    picture: impl FnOnce(Pixels, Pixels) -> AnyElement + 'static,
) -> AnyElement {
    let id = id.clone();
    let picture = std::cell::Cell::new(Some(picture));
    div()
        .absolute()
        .inset_0()
        .child(container_query(move |size, window, cx| {
            let inset = px(INSET);
            let width = (size.width - inset * 2.).max(px(0.)) * zoom;
            let height = (size.height - inset * 2.).max(px(0.)) * zoom;
            let limit = Point::new(
                ((width - size.width) / 2. + inset).max(px(0.)),
                ((height - size.height) / 2. + inset).max(px(0.)),
            );
            let clamp = move |offset: Point<Pixels>| {
                Point::new(
                    offset.x.clamp(-limit.x, limit.x),
                    offset.y.clamp(-limit.y, limit.y),
                )
            };
            let pan = window.use_keyed_state((id.clone(), "pan"), cx, |_, _| Pan {
                zoom,
                ..Pan::default()
            });
            if pan.read(cx).zoom != zoom {
                pan.update(cx, |pan, _| {
                    *pan = Pan {
                        zoom,
                        ..Pan::default()
                    }
                });
            }
            let offset = clamp(pan.read(cx).offset);
            let pannable = limit.x > px(0.) || limit.y > px(0.);
            let (wheel, down, moved, up) = (pan.clone(), pan.clone(), pan.clone(), pan);
            let drawn = match picture.take() {
                Some(picture) => picture(width, height),
                None => div().into_any_element(),
            };
            div()
                .id((id.clone(), "pan-box"))
                .absolute()
                .left((size.width - width) / 2. + offset.x)
                .top((size.height - height) / 2. + offset.y)
                .w(width)
                .h(height)
                .child(drawn)
                .children(crate::probe::here(
                    || crate::probe::key(&id, "pan"),
                    "viewer-pan",
                    crate::probe::square(),
                    Some(f32::from(offset.x.abs() + offset.y.abs())),
                ))
                .when(pannable, |this| {
                    this.cursor(CursorStyle::OpenHand)
                        .on_scroll(move |event, window, cx| {
                            let delta = event.delta.pixel_delta(px(20.));
                            wheel.update(cx, |pan, _| pan.offset = clamp(pan.offset + delta));
                            window.refresh();
                            cx.stop_propagation();
                        })
                        .on_mouse_down(MouseButton::Left, move |event, _, cx| {
                            down.update(cx, |pan, _| {
                                pan.drag = Some((event.position, clamp(pan.offset)))
                            });
                        })
                        .on_mouse_move(move |event, window, cx| {
                            let Some((start, origin)) = moved.read(cx).drag else {
                                return;
                            };
                            if event.pressed_button != Some(MouseButton::Left) {
                                moved.update(cx, |pan, _| pan.drag = None);
                                return;
                            }
                            let to = clamp(origin + (event.position - start));
                            moved.update(cx, |pan, _| pan.offset = to);
                            window.refresh();
                        })
                        .on_mouse_up(MouseButton::Left, move |_, _, cx| {
                            up.update(cx, |pan, _| pan.drag = None);
                        })
                })
        }))
        .into_any_element()
}
