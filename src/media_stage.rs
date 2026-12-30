//! Palco da mídia — **Não existe no coss ui** (extensão do coss-gpui).
//!
//! A área que mostra a foto, o vídeo, a página ou o cartão de um arquivo,
//! com as setas de anexo anterior e próximo nas bordas, sempre na metade da
//! altura do palco (o palco tem o mesmo tamanho para qualquer tipo, então as
//! setas não andam ao trocar de anexo). [`pan_zoom`] encaixa uma imagem no
//! palco, ampliada pelo zoom e arrastável até cada borda; [`pan_zoom_wheel`]
//! amplia também pela roda e pela pinça, ancorado no cursor;
//! [`pan_zoom_natural`] faz o mesmo sem ampliar uma imagem pequena no zoom 1.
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
/// Linhas de um entalhe da roda no padrão do Windows (a reserva de
/// [`wheel_lines_per_notch`]): um entalhe, um degrau.
pub const WHEEL_LINES_PER_STEP: f32 = 3.;
/// Altura de uma linha da roda no deslocamento da imagem.
const WHEEL_LINE: f32 = 20.;

/// O zoom `steps` degraus de [`ZOOM_STEP`] acima (ou abaixo, negativo) de
/// `zoom`, limitado a [`ZOOM_MIN`]..[`ZOOM_MAX`]. Degrau inteiro dá o mesmo
/// valor que [`crate::zoom_controls::step_zoom`] (e volta exatamente a 1
/// perto dele); fração de degrau (trackpad, pinça) amplia na mesma
/// proporção e se acumula: só a descida volta exatamente a 1 perto dele (a
/// subida fina não é arredondada para 1, senão gestos pequenos se perdiam).
pub fn zoom_by(zoom: f32, steps: f32) -> f32 {
    // Degraus inteiros pelo próprio `step_zoom`: o mesmo valor, bit a bit.
    if steps != 0. && steps.fract() == 0. && steps.abs() <= 64. {
        return (0..steps.abs() as u32).fold(zoom, |zoom, _| step_zoom(zoom, steps > 0.));
    }
    let next = zoom * ZOOM_STEP.powf(steps);
    let next = if steps < 0. && (next - 1.).abs() < 0.01 {
        1.
    } else {
        next
    };
    next.clamp(ZOOM_MIN, ZOOM_MAX)
}

/// Degraus de [`ZOOM_STEP`] de uma pinça de `delta` (o zoom vezes `1 + delta`).
pub fn pinch_steps(delta: f32) -> f32 {
    (1. + delta).max(f32::EPSILON).ln() / ZOOM_STEP.ln()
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

/// A caixa da mídia no palco `size`: o palco menos [`INSET`] de cada lado,
/// encaixado na proporção `aspect` (largura ÷ altura, como o
/// `ObjectFit::Contain` desenha) quando ela é conhecida, vezes `zoom`.
pub fn media_box(size: Size<Pixels>, zoom: f32, aspect: Option<f32>) -> Size<Pixels> {
    let inset = px(INSET);
    let mut width = (size.width - inset * 2.).max(px(0.));
    let mut height = (size.height - inset * 2.).max(px(0.));
    if let Some(aspect) = aspect.filter(|a| a.is_finite() && *a > 0.) {
        if width > height * aspect {
            width = height * aspect;
        } else {
            height = width / aspect;
        }
    }
    Size::new(width * zoom, height * zoom)
}

/// A parte do encaixe no palco ([`media_box`] no zoom 1) que a mídia ocupa:
/// inteira (1), ou menos quando o tamanho dela (`natural`) é menor que o
/// encaixe (ampliar uma imagem pequena só a borra). O zoom da geometria é o
/// do aplicativo vezes este número.
pub fn natural_scale(size: Size<Pixels>, natural: Option<Size<Pixels>>) -> f32 {
    let Some((width, height)) = natural
        .map(|n| (f32::from(n.width), f32::from(n.height)))
        .filter(|(w, h)| *w > 0. && *h > 0.)
    else {
        return 1.;
    };
    let fitted = f32::from(media_box(size, 1., Some(width / height)).width);
    if fitted > 0. {
        (width / fitted).min(1.)
    } else {
        1.
    }
}

/// O quanto a mídia anda para cada lado: até a borda dela chegar a
/// [`INSET`] da borda do palco (zero no lado em que ela cabe).
pub fn pan_limit(size: Size<Pixels>, zoom: f32, aspect: Option<f32>) -> Point<Pixels> {
    let inset = px(INSET);
    let media = media_box(size, zoom, aspect);
    Point::new(
        ((media.width - size.width) / 2. + inset).max(px(0.)),
        ((media.height - size.height) / 2. + inset).max(px(0.)),
    )
}

/// O deslocamento novo ao passar o zoom de `from` a `to` com o ponto sob
/// `cursor` (a partir do centro do palco) parado, limitado ao palco. O
/// deslocamento guardado é limitado antes ao zoom de agora: depois de o
/// palco encolher, o desenho já o limitava, e a âncora parte do desenhado.
pub fn anchored_pan(
    size: Size<Pixels>,
    aspect: Option<f32>,
    cursor: Point<Pixels>,
    offset: Point<Pixels>,
    from: f32,
    to: f32,
) -> Point<Pixels> {
    let drawn = clamp_to(offset, pan_limit(size, from, aspect));
    clamp_to(
        anchored_offset(cursor, drawn, from, to),
        pan_limit(size, to, aspect),
    )
}

/// Linhas que o Windows manda por entalhe da roda (`SPI_GETWHEELSCROLLLINES`,
/// lido a cada vez: muda nas configurações do mouse); 3 fora do Windows ou
/// sem a configuração. O GPUI multiplica o
/// entalhe por este número; o zoom divide por ele: um entalhe, um degrau.
pub fn wheel_lines_per_notch() -> f32 {
    #[cfg(windows)]
    {
        #[link(name = "user32")]
        unsafe extern "system" {
            fn SystemParametersInfoW(action: u32, param: u32, value: *mut u32, ini: u32) -> i32;
        }
        const SPI_GETWHEELSCROLLLINES: u32 = 0x0068;
        let mut lines = 0u32;
        // SAFETY: a ação escreve um `UINT` no ponteiro dado.
        let ok = unsafe { SystemParametersInfoW(SPI_GETWHEELSCROLLLINES, 0, &mut lines, 0) };
        // `WHEEL_PAGESCROLL` (u32::MAX) entra igual: o GPUI multiplica o
        // entalhe pelo mesmo número.
        if ok != 0 && lines > 0 {
            return lines as f32;
        }
    }
    WHEEL_LINES_PER_STEP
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
    pan_zoom_inner(id, zoom, (None, None), None, picture)
}

/// Como [`pan_zoom`], com a proporção da mídia (`aspect`, largura ÷ altura)
/// conhecida: a caixa é a da mídia encaixada ([`media_box`]), e o arraste
/// para quando a borda da mídia (não a da caixa do palco) chega a
/// [`INSET`] da borda do palco. `None`: como [`pan_zoom`].
pub fn pan_zoom_fit(
    id: &ElementId,
    zoom: f32,
    aspect: Option<f32>,
    picture: impl FnOnce(Pixels, Pixels) -> AnyElement + 'static,
) -> AnyElement {
    pan_zoom_inner(id, zoom, (aspect, None), None, picture)
}

/// Como [`pan_zoom_fit`], com o zoom pela roda **ancorado no cursor** (o
/// ponto da imagem sob o cursor fica parado). `on_zoom` recebe o zoom novo,
/// já limitado; o aplicativo o guarda e redesenha com ele.
///
/// | Gesto | Efeito |
/// |---|---|
/// | roda do mouse (com ou sem Ctrl) | um degrau de [`ZOOM_STEP`] por entalhe (as linhas do sistema, [`wheel_lines_per_notch`]) |
/// | Ctrl + rolagem precisa (trackpad) | um degrau a cada [`WHEEL_PIXELS_PER_STEP`] px, em fração que se acumula |
/// | pinça do trackpad | o zoom vezes `1 + delta`, acumulado |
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
    aspect: Option<f32>,
    on_zoom: impl Fn(f32, &mut Window, &mut App) + 'static,
    picture: impl FnOnce(Pixels, Pixels) -> AnyElement + 'static,
) -> AnyElement {
    pan_zoom_inner(id, zoom, (aspect, None), Some(Rc::new(on_zoom)), picture)
}

/// Como [`pan_zoom_wheel`], com o tamanho da mídia (`natural`, em pixels
/// lógicos): menor que o palco, no zoom 1 ela aparece no tamanho dela,
/// centrada, em vez de ampliada ([`natural_scale`]); o zoom parte daí. Os
/// gestos, a âncora e os limites são os mesmos.
pub fn pan_zoom_natural(
    id: &ElementId,
    zoom: f32,
    natural: Size<Pixels>,
    on_zoom: impl Fn(f32, &mut Window, &mut App) + 'static,
    picture: impl FnOnce(Pixels, Pixels) -> AnyElement + 'static,
) -> AnyElement {
    let (width, height) = (f32::from(natural.width), f32::from(natural.height));
    let aspect = (width > 0. && height > 0.).then(|| width / height);
    pan_zoom_inner(
        id,
        zoom,
        (aspect, Some(natural)),
        Some(Rc::new(on_zoom)),
        picture,
    )
}

/// `(aspect, natural)`: a proporção da mídia e o tamanho dela, se conhecidos.
fn pan_zoom_inner(
    id: &ElementId,
    zoom: f32,
    (aspect, natural): (Option<f32>, Option<Size<Pixels>>),
    on_zoom: Option<ZoomHandler>,
    picture: impl FnOnce(Pixels, Pixels) -> AnyElement + 'static,
) -> AnyElement {
    let id = id.clone();
    let picture = std::cell::Cell::new(Some(picture));
    div()
        .absolute()
        .inset_0()
        .child(container_query(move |size, window, cx| {
            let scale = natural_scale(size, natural);
            let Size { width, height } = media_box(size, zoom * scale, aspect);
            let limit = pan_limit(size, zoom * scale, aspect);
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
                .child(measured_picture(&id, zoom, drawn))
                .children(crate::probe::here(
                    || crate::probe::key(&id, "pan"),
                    "viewer-pan",
                    crate::probe::square(),
                    Some(f32::from(offset.x.abs() + offset.y.abs())),
                ))
                .when(pannable && on_zoom.is_none(), |this| {
                    this.on_scroll(move |event, _, cx| {
                        let delta = event.delta.pixel_delta(px(WHEEL_LINE));
                        wheel.update(cx, |pan, cx| {
                            pan.offset = clamp(pan.offset + delta);
                            cx.notify();
                        });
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
                        .on_mouse_move(move |event, _, cx| {
                            let Some((start, origin)) = moved.read(cx).drag else {
                                return;
                            };
                            if event.pressed_button != Some(MouseButton::Left) {
                                moved.update(cx, |pan, _| pan.drag = None);
                                return;
                            }
                            let to = clamp(origin + (event.position - start));
                            moved.update(cx, |pan, cx| {
                                pan.offset = to;
                                cx.notify();
                            });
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
                            Some(lines.y / wheel_lines_per_notch())
                        }
                        ScrollDelta::Pixels(pixels) if event.modifiers.control => {
                            Some(f32::from(pixels.y) / WHEEL_PIXELS_PER_STEP)
                        }
                        _ => None,
                    };
                    let Some(steps) = steps else {
                        // Sem zoom no gesto: anda com a imagem ampliada.
                        let limit = pan_limit(size, current.zoom * scale, aspect);
                        let delta = event.delta.pixel_delta(px(WHEEL_LINE));
                        wheel.update(cx, |pan, cx| {
                            pan.offset = clamp_to(pan.offset + delta, limit);
                            cx.notify();
                        });
                        return;
                    };
                    let to = zoom_by(current.zoom, steps);
                    zoom_at(
                        &wheel,
                        &on_wheel_zoom,
                        from_center(wheel_center.get(), event.position),
                        (size, aspect, scale),
                        to,
                        window,
                        cx,
                    );
                })
                .on_pinch(move |event, window, cx| {
                    cx.stop_propagation();
                    let to = zoom_by(pinch.read(cx).zoom, pinch_steps(event.delta));
                    zoom_at(
                        &pinch,
                        &on_pinch_zoom,
                        from_center(pinch_center.get(), event.position),
                        (size, aspect, scale),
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

/// O que o aplicativo desenhou na caixa da mídia, medido com as medidas
/// ligadas (`id/picture`, com o zoom). O invólucro é um bloco: ele fica com
/// a altura que o elemento ocupou de fato, e a regra 11 dos contratos a
/// compara com a da caixa (`id/pan`). Um `img` sem `aspect_ratio` cresce
/// pela proporção da imagem e sai cortado.
fn measured_picture(id: &ElementId, zoom: f32, picture: AnyElement) -> AnyElement {
    if !crate::probe::enabled() {
        return picture;
    }
    div()
        .relative()
        .child(picture)
        .children(crate::probe::here(
            || crate::probe::key(id, "picture"),
            "viewer-picture",
            crate::probe::square(),
            Some(zoom),
        ))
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
    (size, aspect, scale): (Size<Pixels>, Option<f32>, f32),
    to: f32,
    window: &mut Window,
    cx: &mut App,
) {
    let current = *pan.read(cx);
    if to == current.zoom {
        return;
    }
    let offset = anchored_pan(
        size,
        aspect,
        cursor,
        current.offset,
        current.zoom * scale,
        to * scale,
    );
    pan.update(cx, |pan, cx| {
        *pan = Pan {
            zoom: to,
            offset,
            drag: None,
        };
        cx.notify();
    });
    on_zoom(to, window, cx);
}

#[cfg(test)]
mod tests {
    use super::{
        INSET, anchored_offset, anchored_pan, media_box, natural_scale, pan_limit, pinch_steps,
        zoom_by,
    };
    use crate::kit::{point, px, size};

    #[test]
    fn a_tall_photo_stops_at_its_own_edge() {
        // Palco 1000×500, foto 1:4 a 3×: a mídia mede 351×1404, cabe na
        // largura (não anda para o lado) e anda na altura até a borda dela
        // ficar a 16 px da do palco.
        let stage = size(px(1000.), px(500.));
        let media = media_box(stage, 3., Some(0.25));
        assert!((f32::from(media.width) - 351.).abs() < 0.01, "{media:?}");
        let limit = pan_limit(stage, 3., Some(0.25));
        assert_eq!(limit.x, px(0.));
        let edge = (f32::from(media.height) - 500.) / 2. + INSET;
        assert!((f32::from(limit.y) - edge).abs() < 0.01);
    }

    #[test]
    fn a_small_photo_is_not_enlarged() {
        // Palco 1000×500, foto 120×90: encaixada teria 624×468; aparece no
        // tamanho dela.
        let stage = size(px(1000.), px(500.));
        let scale = natural_scale(stage, Some(size(px(120.), px(90.))));
        let media = media_box(stage, scale, Some(120. / 90.));
        assert!((f32::from(media.width) - 120.).abs() < 0.01, "{media:?}");
        assert!((f32::from(media.height) - 90.).abs() < 0.01, "{media:?}");
        // A 8× (960×720): cabe na largura e anda na altura só até a borda
        // dela.
        let limit = pan_limit(stage, 8. * scale, Some(120. / 90.));
        assert_eq!(limit.x, px(0.));
        let edge = (720. - 500.) / 2. + INSET;
        assert!((f32::from(limit.y) - edge).abs() < 0.01, "{limit:?}");
        // Maior que o palco, ou sem tamanho conhecido: o encaixe de sempre.
        for natural in [
            None,
            Some(size(px(4000.), px(3000.))),
            Some(size(px(0.), px(90.))),
        ] {
            assert_eq!(natural_scale(stage, natural), 1.);
        }
    }

    #[test]
    fn the_anchor_starts_from_the_drawn_offset_after_a_resize() {
        // Deslocamento guardado num palco maior (300 px), que o palco menor
        // limita ao desenhar: a âncora parte do desenhado.
        let stage = size(px(600.), px(400.));
        let drawn_limit = pan_limit(stage, 2., None);
        let stale = point(px(300.), px(0.));
        let cursor = point(px(100.), px(20.));
        let moved = anchored_pan(stage, None, cursor, stale, 2., 2.5);
        let drawn = point(drawn_limit.x, px(0.));
        let before = (cursor - drawn) / 2.;
        let after = (cursor - moved) / 2.5;
        assert!(
            (f32::from(before.x) - f32::from(after.x)).abs() < 1e-3,
            "{before:?} {after:?}"
        );
    }

    #[test]
    fn a_pinch_accumulates_like_its_product() {
        let zoom = (0..20).fold(1., |zoom, _| zoom_by(zoom, pinch_steps(0.005)));
        assert!((zoom - 1.005f32.powi(20)).abs() < 1e-3, "{zoom}");
    }
    use crate::zoom_controls::{ZOOM_MAX, ZOOM_MIN, step_zoom};

    #[test]
    fn fine_gestures_add_up() {
        // 30 eventos de 2 px de Ctrl+rolagem precisa = um degrau (60 px).
        let zoom = (0..30).fold(1., |zoom, _| zoom_by(zoom, 2. / 60.));
        assert!((zoom - 1.25).abs() < 1e-3, "{zoom}");
        // E de volta, sem ficar preso perto de 1.
        let back = (0..30).fold(zoom, |zoom, _| zoom_by(zoom, -2. / 60.));
        assert_eq!(back, 1.);
    }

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
