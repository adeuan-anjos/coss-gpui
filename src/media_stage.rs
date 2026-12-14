//! Palco da mídia — **Não existe no coss ui** (extensão do coss-gpui).
//!
//! A área que mostra a foto, o vídeo, a página ou o cartão de um arquivo,
//! com as setas de anexo anterior e próximo nas bordas, sempre na metade da
//! altura do palco (o palco tem o mesmo tamanho para qualquer tipo, então as
//! setas não andam ao trocar de anexo). [`pan_zoom`] encaixa uma imagem no
//! palco, ampliada pelo zoom e arrastável até cada borda; [`pan_zoom_wheel`]
//! amplia também pela roda e pela pinça, ancorado no cursor.
//!
//! | Parte | Componente portado |
//! |---|---|
//! | anterior e próximo | [`crate::Button`] `outline` `icon` com [`crate::Tooltip`], ícones `chevron-left` e `chevron-right` |
//! | conteúdo | o elemento do aplicativo, centrado (`flex items-center justify-center`) |
//!
//! **Medidas.** As setas a 16 px das bordas, centradas na altura; a imagem
//! com 16 px de folga em volta, vezes o zoom. Roda: um entalhe (3 linhas)
//! ou 60 px de rolagem precisa com Ctrl = um degrau de 1,25×, de 1× a 8×;
//! o ponto sob o cursor fica parado (±0,5 px) enquanto a imagem não chega
//! à borda.

use std::rc::Rc;

use crate::button::ButtonVariant;
use crate::icon::IconName;
use crate::kit::{
    AnyElement, App, CursorStyle, ElementId, InteractiveElement as _, IntoElement, MouseButton,
    ParentElement as _, Pixels, Point, RenderOnce, ScrollDelta, SharedString, Size, Styled as _,
    Window, canvas, container_query, div, prelude::FluentBuilder as _, px, relative,
};
use crate::media_controls::icon_action;
use crate::zoom_controls::{ZOOM_MAX, ZOOM_MIN, ZOOM_STEP, step_zoom};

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

/// Rolagem precisa (trackpad, roda de alta resolução em pixels) com Ctrl que
/// vale um degrau de [`ZOOM_STEP`]: o mesmo que um entalhe da roda (3 linhas
/// de 20 px), para a roda e o trackpad ampliarem no mesmo ritmo.
pub const WHEEL_PIXELS_PER_STEP: f32 = 60.;
/// Linhas de um entalhe da roda (o padrão do Windows): um entalhe, um degrau.
pub const WHEEL_LINES_PER_STEP: f32 = 3.;
/// Altura de uma linha da roda no deslocamento da imagem.
const WHEEL_LINE: f32 = 20.;

/// O zoom `steps` degraus de [`ZOOM_STEP`] acima (ou abaixo, negativo) de
/// `zoom`, limitado a [`ZOOM_MIN`]..[`ZOOM_MAX`]. Degrau inteiro dá o mesmo
/// valor que [`crate::zoom_controls::step_zoom`] (e volta exatamente a 1
/// perto dele); fração de degrau (trackpad) amplia na mesma proporção.
pub fn zoom_by(zoom: f32, steps: f32) -> f32 {
    // Degraus inteiros pelo próprio `step_zoom`: o mesmo valor, bit a bit.
    if steps != 0. && steps.fract() == 0. && steps.abs() <= 64. {
        return (0..steps.abs() as u32).fold(zoom, |zoom, _| step_zoom(zoom, steps > 0.));
    }
    let next = zoom * ZOOM_STEP.powf(steps);
    let next = if (next - 1.).abs() < 0.01 { 1. } else { next };
    next.clamp(ZOOM_MIN, ZOOM_MAX)
}

/// O deslocamento que deixa parado o ponto sob o cursor quando o zoom passa
/// de `from` a `to`. `cursor` e `offset` contam a partir do centro do palco
/// (o centro da imagem é `offset`); o ponto da imagem sob o cursor fica a
/// `(cursor − offset) / from` do centro dela, em tamanho de zoom 1.
pub fn anchored_offset(
    cursor: Point<Pixels>,
    offset: Point<Pixels>,
    from: f32,
    to: f32,
) -> Point<Pixels> {
    let ratio = to / from.max(f32::EPSILON);
    cursor - (cursor - offset) * ratio
}

/// O quanto a imagem anda para cada lado (zero se cabe no palco).
fn pan_limit(size: Size<Pixels>, zoom: f32) -> Point<Pixels> {
    let inset = px(INSET);
    let width = (size.width - inset * 2.).max(px(0.)) * zoom;
    let height = (size.height - inset * 2.).max(px(0.)) * zoom;
    Point::new(
        ((width - size.width) / 2. + inset).max(px(0.)),
        ((height - size.height) / 2. + inset).max(px(0.)),
    )
}

fn clamp_to(offset: Point<Pixels>, limit: Point<Pixels>) -> Point<Pixels> {
    Point::new(
        offset.x.clamp(-limit.x, limit.x),
        offset.y.clamp(-limit.y, limit.y),
    )
}

type ZoomHandler = Rc<dyn Fn(f32, &mut Window, &mut App)>;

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
    pan_zoom_inner(id, zoom, None, picture)
}

/// Como [`pan_zoom`], com o zoom pela roda **ancorado no cursor** (o ponto
/// da imagem sob o cursor fica parado). `on_zoom` recebe o zoom novo, já
/// limitado; o aplicativo o guarda e redesenha com ele.
///
/// | Gesto | Efeito |
/// |---|---|
/// | roda do mouse (com ou sem Ctrl) | um degrau de [`ZOOM_STEP`] por entalhe ([`WHEEL_LINES_PER_STEP`] linhas) |
/// | Ctrl + rolagem precisa (trackpad) | um degrau a cada [`WHEEL_PIXELS_PER_STEP`] px, em fração |
/// | pinça do trackpad | o zoom vezes `1 + delta` |
/// | rolagem precisa sem Ctrl, Shift + roda | anda com a imagem ampliada (como em [`pan_zoom`]) |
/// | arraste com a imagem ampliada | anda com a imagem até cada borda |
///
/// Os limites e o degrau são os do [`crate::ZoomControls`]
/// ([`ZOOM_MIN`]..[`ZOOM_MAX`]). Um zoom vindo de fora (os botões, o
/// teclado) recentra a imagem, como em [`pan_zoom`]. A sonda
/// `id/zoom-area` (interativa) cobre o palco e mede o zoom.
pub fn pan_zoom_wheel(
    id: &ElementId,
    zoom: f32,
    on_zoom: impl Fn(f32, &mut Window, &mut App) + 'static,
    picture: impl FnOnce(Pixels, Pixels) -> AnyElement + 'static,
) -> AnyElement {
    pan_zoom_inner(id, zoom, Some(Rc::new(on_zoom)), picture)
}

fn pan_zoom_inner(
    id: &ElementId,
    zoom: f32,
    on_zoom: Option<ZoomHandler>,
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
            let limit = pan_limit(size, zoom);
            let clamp = move |offset: Point<Pixels>| clamp_to(offset, limit);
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
            let (wheel, down, moved, up) = (pan.clone(), pan.clone(), pan.clone(), pan.clone());
            let drawn = match picture.take() {
                Some(picture) => picture(width, height),
                None => div().into_any_element(),
            };
            let boxed = div()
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
                .when(pannable && on_zoom.is_none(), |this| {
                    this.on_scroll(move |event, window, cx| {
                        let delta = event.delta.pixel_delta(px(WHEEL_LINE));
                        wheel.update(cx, |pan, _| pan.offset = clamp(pan.offset + delta));
                        window.refresh();
                        cx.stop_propagation();
                    })
                })
                .when(pannable, |this| {
                    this.cursor(CursorStyle::OpenHand)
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
                });
            let Some(on_zoom) = on_zoom.clone() else {
                return boxed.into_any_element();
            };
            // O palco inteiro recebe a roda e a pinça: o centro dele, medido
            // a cada quadro, é a origem do cursor na âncora.
            let center = Rc::new(std::cell::Cell::new(None::<Point<Pixels>>));
            let measured = center.clone();
            let (wheel, pinch) = (pan.clone(), pan);
            let (on_wheel_zoom, on_pinch_zoom) = (on_zoom.clone(), on_zoom);
            let (wheel_center, pinch_center) = (center.clone(), center);
            div()
                .id((id.clone(), "zoom-area"))
                .absolute()
                .inset_0()
                .child(
                    canvas(
                        move |bounds, _, _| measured.set(Some(bounds.center())),
                        |_, _, _, _| {},
                    )
                    .absolute()
                    .inset_0(),
                )
                .child(boxed)
                .on_scroll(move |event, window, cx| {
                    cx.stop_propagation();
                    let current = *wheel.read(cx);
                    let steps = match event.delta {
                        ScrollDelta::Lines(lines) if lines.y != 0. => {
                            Some(lines.y / WHEEL_LINES_PER_STEP)
                        }
                        ScrollDelta::Pixels(pixels) if event.modifiers.control => {
                            Some(f32::from(pixels.y) / WHEEL_PIXELS_PER_STEP)
                        }
                        _ => None,
                    };
                    let Some(steps) = steps else {
                        // Sem zoom no gesto: anda com a imagem ampliada.
                        let limit = pan_limit(size, current.zoom);
                        let delta = event.delta.pixel_delta(px(WHEEL_LINE));
                        wheel.update(cx, |pan, _| {
                            pan.offset = clamp_to(pan.offset + delta, limit)
                        });
                        window.refresh();
                        return;
                    };
                    let to = zoom_by(current.zoom, steps);
                    zoom_at(
                        &wheel,
                        &on_wheel_zoom,
                        from_center(wheel_center.get(), event.position),
                        size,
                        to,
                        window,
                        cx,
                    );
                })
                .on_pinch(move |event, window, cx| {
                    cx.stop_propagation();
                    // Zero degraus: só o limite e a volta exata a 1.
                    let to = zoom_by(pinch.read(cx).zoom * (1. + event.delta), 0.);
                    zoom_at(
                        &pinch,
                        &on_pinch_zoom,
                        from_center(pinch_center.get(), event.position),
                        size,
                        to,
                        window,
                        cx,
                    );
                })
                .children(crate::probe::here_interactive(
                    || crate::probe::key(&id, "zoom-area"),
                    "viewer-zoom-area",
                    crate::probe::square(),
                    Some(zoom),
                ))
                .into_any_element()
        }))
        .into_any_element()
}

/// O cursor contado a partir do centro do palco (sem medida ainda, o centro).
fn from_center(center: Option<Point<Pixels>>, cursor: Point<Pixels>) -> Point<Pixels> {
    center.map_or(Point::default(), |center| cursor - center)
}

/// Leva o zoom a `to` com o ponto sob `cursor` (a partir do centro do palco)
/// parado: guarda o zoom e o deslocamento novos no palco (o redesenho com o
/// mesmo zoom os mantém) e avisa o aplicativo.
fn zoom_at(
    pan: &crate::kit::Entity<Pan>,
    on_zoom: &ZoomHandler,
    cursor: Point<Pixels>,
    size: Size<Pixels>,
    to: f32,
    window: &mut Window,
    cx: &mut App,
) {
    let current = *pan.read(cx);
    if to == current.zoom {
        return;
    }
    let offset = clamp_to(
        anchored_offset(cursor, current.offset, current.zoom, to),
        pan_limit(size, to),
    );
    pan.update(cx, |pan, _| {
        *pan = Pan {
            zoom: to,
            offset,
            drag: None,
        }
    });
    on_zoom(to, window, cx);
    window.refresh();
}

#[cfg(test)]
mod tests {
    use super::{anchored_offset, zoom_by};
    use crate::kit::{point, px};
    use crate::zoom_controls::{ZOOM_MAX, ZOOM_MIN, step_zoom};

    #[test]
    fn a_wheel_notch_is_one_zoom_controls_step() {
        let mut zoom = 1.;
        for _ in 0..12 {
            assert_eq!(zoom_by(zoom, 1.), step_zoom(zoom, true));
            zoom = step_zoom(zoom, true);
        }
        assert_eq!(zoom, ZOOM_MAX);
        for _ in 0..12 {
            assert_eq!(zoom_by(zoom, -1.), step_zoom(zoom, false));
            zoom = step_zoom(zoom, false);
        }
        assert_eq!(zoom, ZOOM_MIN);
    }

    #[test]
    fn the_point_under_the_cursor_stays_put() {
        let cursor = point(px(-120.), px(40.));
        let offset = point(px(30.), px(-10.));
        let (from, to) = (1.5625, 1.953125);
        let moved = anchored_offset(cursor, offset, from, to);
        // O ponto da imagem sob o cursor, em tamanho de zoom 1, antes e depois.
        let before = (cursor - offset) / from;
        let after = (cursor - moved) / to;
        assert!((f32::from(before.x) - f32::from(after.x)).abs() < 1e-3);
        assert!((f32::from(before.y) - f32::from(after.y)).abs() < 1e-3);
    }
}
