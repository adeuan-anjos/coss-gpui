//! Progress — `apps/ui/registry/default/ui/progress.tsx` do coss ui, sobre o
//! comportamento do `Progress` do Base UI.
//!
//! Registro de conversão (classe → código):
//!
//! - `Progress` (`Progress.Root`): `flex w-full flex-col gap-2`, papel
//!   `progressbar` com mínimo, máximo e valor. Sem filhos, desenha
//!   `<ProgressTrack><ProgressIndicator /></ProgressTrack>`, como o original.
//! - `ProgressLabel`: `font-medium text-sm` (linha de 20 px).
//! - `ProgressTrack`: `block h-1.5 w-full overflow-hidden rounded-full
//!   bg-input`. O `overflow-hidden` com `rounded-full` recorta o indicador
//!   pelas pontas redondas do trilho; o GPUI só recorta em retângulo, então o
//!   indicador é pintado já com o recorte ([`indicator_corners`]).
//! - `ProgressIndicator`: `bg-primary transition-all duration-500`, com o
//!   estilo do Base UI `inset-inline-start: 0; height: inherit; width: N%`
//!   (N = a porcentagem). Indeterminado (`value` `None`), o Base UI não dá
//!   estilo nenhum e o `div` vazio fica com 0 px de altura: só o trilho
//!   aparece. O `transition-all` anima a largura em 500 ms com a curva do
//!   Tailwind, desde que o `Progress` tenha [`Progress::id`] (o estado da
//!   transição mora no id); vindo de indeterminado, a largura não anima
//!   (`auto` não interpola no CSS).
//! - `ProgressValue`: `text-sm tabular-nums`. Mostra a porcentagem como o
//!   `Intl.NumberFormat` `style: "percent"` do Base UI (inteira, arredondada
//!   para cima no meio), nada quando indeterminado, ou o texto de
//!   [`ProgressValue::format`] (o `children` em função do original).
//!
//! Extensão ([`Progress::indeterminate_motion`]): sem valor, um trecho de um
//! terço da largura, `muted-foreground`, desliza pelo trilho sem parar. O
//! padrão é o do original, só o trilho.
//!
//! As partes leem o valor do `Progress` em volta ([`crate::context`]), como o
//! contexto do Base UI; fora de um `Progress` não desenham nada.
//!
//! ```ignore
//! Progress::new(Some(40.)).id("download")
//! Progress::new(Some(60.))
//!     .child(div().flex().items_center().justify_between().gap(px(8.))
//!         .child(ProgressLabel::new("Export data"))
//!         .child(ProgressValue::new()))
//!     .child(ProgressTrack::new().child(ProgressIndicator::new()))
//! ```

use std::cell::RefCell;
use std::rc::Rc;
use std::time::{Duration, Instant};

use crate::kit::{
    AnyElement, App, Bounds, Corners, ElementId, FontWeight, InteractiveElement as _, IntoElement,
    ParentElement, Pixels, RenderOnce, Role, SharedString, StatefulInteractiveElement as _,
    StyleRefinement, Styled, Window, base::StyledExt as _, canvas, div, fill,
    prelude::FluentBuilder as _, px,
};
use crate::style::{Transition, clip_columns, cubic_bezier, ease, on_pixels, tabular_nums};
use crate::theme::{ActiveTheme, lerp_color, with_alpha};

/// `duration-500` do `transition-all` do indicador.
const INDICATOR_TRANSITION: Duration = Duration::from_millis(500);

/// Uma passada do trecho que desliza (`indeterminate_motion`).
const SLIDE: Duration = Duration::from_millis(1150);
/// A largura dele, em relação ao trilho.
const SLIDE_WIDTH: f32 = 1. / 3.;
/// O trilho inteiro, parado, com movimento reduzido.
const STILL_OPACITY: f32 = 0.4;

/// O trilho e o indicador pintados direto, sem elemento nem transição: a barra
/// fina de uma célula da [`crate::DataTable`]. O indicador é o trilho inteiro
/// recortado, como o `overflow-hidden` faz no navegador.
pub(crate) fn paint_progress(
    window: &mut Window,
    track: Bounds<Pixels>,
    theme: &crate::Theme,
    share: f32,
) {
    let scale = window.scale_factor();
    let track = on_pixels(track, scale);
    let round = |color| fill(track, color).corner_radii(track.size.height / 2.);
    window.paint_quad(round(theme.input));
    // Vazia só em 0, cheia só em 1: 99% ainda mostra um resto.
    let wide = (f32::from(track.size.width) * scale).round();
    let done = match (wide * share).round() {
        _ if share <= 0. => 0.,
        _ if share >= 1. => wide,
        done => done.min(wide - 1.).max(1.),
    };
    if done > 0. {
        clip_columns(window, track, (0., done), |window| {
            window.paint_quad(round(theme.primary));
        });
    }
}

/// O estado do `Progress.Root` que as partes leem.
#[derive(Clone, Debug, PartialEq)]
struct ProgressContext {
    id: Option<ElementId>,
    /// O `value` dado (o segundo argumento do `children` do `ProgressValue`).
    value: Option<f32>,
    /// `percentageValue`: 0 a 100, `None` indeterminado.
    percentage: Option<f32>,
    /// `Progress::indeterminate_motion`.
    motion: bool,
}

/// A porcentagem do Base UI: `(value − min) × 100 / (max − min)`, limitada a
/// 0..100 (`NaN` vira 0); `None` para um valor que não é finito
/// (indeterminado).
pub fn percentage(value: Option<f32>, min: f32, max: f32) -> Option<f32> {
    let value = value.filter(|value| value.is_finite())?;
    let raw = (value - min) * 100. / (max - min);
    Some(if raw.is_nan() {
        0.
    } else {
        raw.clamp(0., 100.)
    })
}

/// O texto padrão do `ProgressValue`: a porcentagem como o
/// `Intl.NumberFormat` `style: "percent"` (sem casas, metade para cima).
pub fn format_percentage(percentage: f32) -> SharedString {
    format!("{}%", (percentage as f64 + 0.5).floor() as i64).into()
}

/// Barra de progresso do coss ui.
#[derive(IntoElement)]
pub struct Progress {
    id: Option<ElementId>,
    value: Option<f32>,
    min: f32,
    max: f32,
    accessibility_label: Option<SharedString>,
    value_text: Option<SharedString>,
    indeterminate_text: SharedString,
    motion: bool,
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

impl Progress {
    /// `value` `None` é o estado indeterminado do Base UI (`value={null}`).
    pub fn new(value: Option<f32>) -> Self {
        Self {
            id: None,
            value,
            min: 0.,
            max: 100.,
            accessibility_label: None,
            value_text: None,
            indeterminate_text: "indeterminate progress".into(),
            motion: false,
            style: StyleRefinement::default(),
            children: Vec::new(),
        }
    }

    /// Id estável: guarda a transição da largura do indicador
    /// (`transition-all duration-500`). Sem id a largura muda de uma vez.
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// `max` (padrão 100).
    pub fn max(mut self, max: f32) -> Self {
        self.max = max;
        self
    }

    /// `min` (padrão 0).
    pub fn min(mut self, min: f32) -> Self {
        self.min = min;
        self
    }

    /// `aria-label` (o `aria-label="Loading progress"` do exemplo).
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    /// Sem valor, um trecho desliza pelo trilho, em vez de só o trilho (fora do
    /// coss ui). Ao ganhar valor, ele vira a barra. Com movimento reduzido, o
    /// trilho fica cheio, mais claro e parado. Sem [`Self::id`], a passagem para
    /// a barra é de uma vez.
    pub fn indeterminate_motion(mut self, motion: bool) -> Self {
        self.motion = motion;
        self
    }

    /// `getAriaValueText`: o que o leitor de tela ouve no lugar da porcentagem
    /// quando há valor ("45%, faltam 2 min"). O padrão arredonda como o Base UI: 99,5
    /// já é "100%".
    pub fn value_text(mut self, text: impl Into<SharedString>) -> Self {
        self.value_text = Some(text.into());
        self
    }

    /// O que o leitor de tela ouve no lugar da porcentagem quando não há valor
    /// (padrão `"indeterminate progress"`, o do Base UI).
    pub fn indeterminate_text(mut self, text: impl Into<SharedString>) -> Self {
        self.indeterminate_text = text.into();
        self
    }
}

impl Styled for Progress {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl ParentElement for Progress {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Progress {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let percentage = percentage(self.value, self.min, self.max);
        let clamped = self
            .value
            .filter(|value| value.is_finite())
            .map(|value| value.clamp(self.min, self.max));
        let text = match percentage {
            Some(percentage) => (self.value_text).unwrap_or_else(|| format_percentage(percentage)),
            None => self.indeterminate_text,
        };
        let children = if self.children.is_empty() {
            vec![
                ProgressTrack::new()
                    .child(ProgressIndicator::new())
                    .into_any_element(),
            ]
        } else {
            self.children
        };
        // O papel acessível só vale com id; sem `Progress::id`, um nome fixo.
        let id = self
            .id
            .clone()
            .unwrap_or_else(|| ElementId::Name("coss-progress".into()));
        let root = div()
            .id(id)
            .flex()
            .w_full()
            .flex_col()
            .gap(px(8.))
            .refine_style(&self.style)
            .children(children)
            .role(Role::ProgressIndicator)
            .aria_min_numeric_value(self.min as f64)
            .aria_max_numeric_value(self.max as f64)
            .when_some(clamped, |this, value| this.aria_numeric_value(value as f64))
            .aria_value(text)
            .when_some(self.accessibility_label, |this, label| {
                this.aria_label(label)
            });
        crate::context::Provider::new(
            ProgressContext {
                id: self.id,
                value: self.value,
                percentage,
                motion: self.motion,
            },
            root.into_any_element(),
        )
    }
}

/// `ProgressLabel`: o rótulo, `font-medium text-sm`.
#[derive(IntoElement)]
pub struct ProgressLabel {
    text: SharedString,
    style: StyleRefinement,
}

impl ProgressLabel {
    pub fn new(text: impl Into<SharedString>) -> Self {
        Self {
            text: text.into(),
            style: StyleRefinement::default(),
        }
    }
}

impl Styled for ProgressLabel {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for ProgressLabel {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .font_weight(FontWeight::MEDIUM)
            .text_size(px(14.))
            .line_height(px(20.)) // text-sm
            .refine_style(&self.style)
            .child(self.text)
    }
}

/// `ProgressTrack`: o trilho, `block h-1.5 w-full overflow-hidden
/// rounded-full bg-input`.
#[derive(IntoElement)]
pub struct ProgressTrack {
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

impl ProgressTrack {
    pub fn new() -> Self {
        Self {
            style: StyleRefinement::default(),
            children: Vec::new(),
        }
    }
}

impl Default for ProgressTrack {
    fn default() -> Self {
        Self::new()
    }
}

impl Styled for ProgressTrack {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl ParentElement for ProgressTrack {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for ProgressTrack {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        div()
            .relative()
            .h(px(6.))
            .w_full()
            .overflow_hidden()
            .rounded_full()
            .bg(cx.theme().input)
            .refine_style(&self.style)
            .children(self.children)
    }
}

/// Os cantos do indicador de largura `width` dentro do trilho de
/// `track_width` × `height` com `rounded-full`: o raio do trilho (metade da
/// altura) na ponta esquerda e, à direita, só o tanto que o indicador entra
/// na curva da ponta direita do trilho. É o recorte do `overflow-hidden`,
/// aproximado por cantos (exato nas duas pontas).
pub fn indicator_corners(width: f32, track_width: f32, height: f32) -> (f32, f32) {
    let radius = (height / 2.).min(track_width / 2.).max(0.);
    let left = radius.min(width / 2.);
    let right = (width - (track_width - radius))
        .clamp(0., radius)
        .min(width / 2.);
    (left, right)
}

/// A transição da largura do indicador e se o último quadro tinha valor.
struct IndicatorMotion {
    width: Transition,
    determinate: bool,
}

/// A largura do indicador (0 a 1) neste quadro: `fraction`, com o
/// `transition-all duration-500` guardado em `key`. Vindo de indeterminado
/// (`None`), a largura começa parada no valor.
fn indicator_fraction(
    key: ElementId,
    fraction: Option<f32>,
    window: &mut Window,
    cx: &mut App,
) -> Option<f32> {
    let motion = window
        .use_keyed_state(key, cx, |_, _| {
            Rc::new(RefCell::new(IndicatorMotion {
                width: Transition::at(0., INDICATOR_TRANSITION, Duration::ZERO, ease),
                determinate: false,
            }))
        })
        .read(cx)
        .clone();
    let mut motion = motion.borrow_mut();
    let Some(fraction) = fraction else {
        motion.determinate = false;
        return None;
    };
    let now = crate::clock::instant();
    if !motion.determinate {
        motion.width = Transition::at(fraction, INDICATOR_TRANSITION, Duration::ZERO, ease);
        motion.determinate = true;
    }
    // `motion-reduce`: a barra vai direto ao valor.
    motion.width.set_motion(fraction, now, cx.reduce_motion());
    if motion.width.running(now) {
        window.request_animation_frame();
    }
    Some(motion.width.value(now))
}

/// O trecho que desliza, como frações do trilho: de -100% a 300% da própria
/// largura, `ease-in-out`.
fn slide(elapsed: Duration) -> (f32, f32) {
    let turn = (elapsed.as_secs_f64() / SLIDE.as_secs_f64()).fract() as f32;
    let start = SLIDE_WIDTH * (4. * cubic_bezier(0.42, 0., 0.58, 1., turn) - 1.);
    (start, start + SLIDE_WIDTH)
}

/// O trecho sem `Progress::id`: sem onde guardar o começo, todos andam juntos.
fn slide_span_without_id(fraction: Option<f32>, cx: &App) -> Option<(f32, f32, f32)> {
    thread_local! {
        static SINCE: Instant = crate::clock::instant();
    }
    if fraction.is_some() {
        return None;
    }
    if cx.reduce_motion() {
        return Some((0., 1., 0.));
    }
    let since = SINCE.with(|since| *since);
    let (start, end) = slide(crate::clock::instant().saturating_duration_since(since));
    Some((start, end, 0.))
}

/// O movimento sem valor e a passagem para a barra.
struct SlideMotion {
    since: Instant,
    /// Quando o valor chegou e onde o trecho estava.
    arrived: Option<(Instant, (f32, f32))>,
    /// O quadro anterior não tinha valor.
    sliding: bool,
}

/// O que o indicador pinta com `indeterminate_motion`: o começo e o fim, como
/// frações do trilho, e quanto da cor já é a da barra (0 a 1). `None`: a barra
/// normal. `fraction` é a largura da barra neste quadro, já com a transição dela:
/// as duas acabam no mesmo lugar, mesmo que o valor mude no caminho.
fn slide_span(
    key: ElementId,
    fraction: Option<f32>,
    window: &mut Window,
    cx: &mut App,
) -> Option<(f32, f32, f32)> {
    let now = crate::clock::instant();
    let motion = window
        .use_keyed_state(key, cx, |_, _| {
            Rc::new(RefCell::new(SlideMotion {
                since: now,
                arrived: None,
                sliding: false,
            }))
        })
        .read(cx)
        .clone();
    let mut motion = motion.borrow_mut();
    let still = cx.reduce_motion();
    let Some(fraction) = fraction else {
        if !motion.sliding {
            motion.since = now;
        }
        motion.sliding = true;
        motion.arrived = None;
        if still {
            return Some((0., 1., 0.));
        }
        let (start, end) = slide(now.saturating_duration_since(motion.since));
        return Some((start, end, 0.));
    };
    if std::mem::take(&mut motion.sliding) && !still {
        let (start, end) = slide(now.saturating_duration_since(motion.since));
        // Fora do trilho, a barra cresce do começo.
        let seen = if end <= 0. || start >= 1. {
            (0., 0.)
        } else {
            (start.max(0.), end.min(1.))
        };
        motion.arrived = Some((now, seen));
    }
    let (at, (start, end)) = motion.arrived?;
    let t = now.saturating_duration_since(at).as_secs_f32() / INDICATOR_TRANSITION.as_secs_f32();
    if t >= 1. || still {
        motion.arrived = None;
        return None;
    }
    let t = ease(t);
    Some((start * (1. - t), end + (fraction - end) * t, t))
}

/// O trecho de `start` a `end` (frações) recortado pelas pontas redondas do
/// trilho, que têm o mesmo raio que as dele.
fn paint_span(
    window: &mut Window,
    track: Bounds<Pixels>,
    (start, end): (f32, f32),
    color: crate::kit::Hsla,
) {
    let (width, height) = (track.size.width.as_f32(), track.size.height.as_f32());
    let (left, right) = (start.max(0.) * width, end.min(1.) * width);
    let seen = right - left;
    if seen <= 0. {
        return;
    }
    // Mais estreito que as duas pontas, sobra a lente em que as curvas se
    // cruzam, mais baixa que o trilho.
    let radius = height / 2.;
    let inset = (radius - seen / 2.).max(0.);
    let tall = 2. * (radius * radius - inset * inset).max(0.).sqrt();
    let mut bounds = track;
    bounds.origin.x += px(left);
    bounds.origin.y += px((height - tall) / 2.);
    bounds.size.width = px(seen);
    bounds.size.height = px(tall);
    window.paint_quad(fill(bounds, color).corner_radii(px(seen.min(tall) / 2.)));
}

/// `ProgressIndicator`: a parte cheia, `bg-primary transition-all
/// duration-500`, da largura da porcentagem do `Progress` em volta.
#[derive(IntoElement)]
pub struct ProgressIndicator {}

impl ProgressIndicator {
    pub fn new() -> Self {
        Self {}
    }
}

impl Default for ProgressIndicator {
    fn default() -> Self {
        Self::new()
    }
}

impl RenderOnce for ProgressIndicator {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let context = crate::context::current::<ProgressContext>();
        let target = context
            .as_ref()
            .and_then(|context| context.percentage)
            .map(|percentage| percentage / 100.);
        let motion = context.as_ref().is_some_and(|context| context.motion);
        let id = context.and_then(|context| context.id.clone());
        let fraction = match id.clone() {
            Some(id) => indicator_fraction((id, "indicator").into(), target, window, cx),
            None => target,
        };
        let span = match id.filter(|_| motion) {
            Some(id) => slide_span((id, "slide").into(), fraction, window, cx),
            None if motion => slide_span_without_id(fraction, cx),
            None => None,
        };
        let (color, muted) = (cx.theme().primary, cx.theme().muted_foreground);
        let still = cx.reduce_motion();
        // `height: inherit` (a altura do trilho) e `width: N%`, pintados com o
        // recorte das pontas do trilho (ver `indicator_corners`).
        canvas(
            |_, _, _| {},
            move |bounds: Bounds<Pixels>, _, window, _| {
                if let Some((start, end, arrived)) = span {
                    let color = if still {
                        with_alpha(muted, STILL_OPACITY)
                    } else {
                        // Fora da vista, não pede quadros.
                        if window.content_mask().bounds.intersects(&bounds) {
                            window.request_animation_frame();
                        }
                        lerp_color(muted, color, arrived)
                    };
                    paint_span(window, bounds, (start, end), color);
                    return;
                }
                let Some(fraction) = fraction else {
                    return;
                };
                let track = f32::from(bounds.size.width);
                let height = f32::from(bounds.size.height);
                let width = track * fraction;
                if width <= 0. {
                    return;
                }
                let (left, right) = indicator_corners(width, track, height);
                let mut quad_bounds = bounds;
                quad_bounds.size.width = px(width);
                window.paint_quad(fill(quad_bounds, color).corner_radii(Corners {
                    top_left: px(left),
                    bottom_left: px(left),
                    top_right: px(right),
                    bottom_right: px(right),
                }));
            },
        )
        .absolute()
        .size_full()
    }
}

/// `ProgressValue`: o valor em texto, `text-sm tabular-nums`.
#[derive(IntoElement)]
pub struct ProgressValue {
    format: Option<ValueFormat>,
    style: StyleRefinement,
}

type ValueFormat = Box<dyn FnOnce(&str, Option<f32>) -> SharedString>;

impl ProgressValue {
    pub fn new() -> Self {
        Self {
            format: None,
            style: StyleRefinement::default(),
        }
    }

    /// O `children` em função do original: recebe o texto formatado
    /// (`"indeterminate"` sem valor) e o valor dado ao `Progress`
    /// (`{(_formatted, value) => \`${value} / 512\`}`).
    pub fn format(
        mut self,
        format: impl FnOnce(&str, Option<f32>) -> SharedString + 'static,
    ) -> Self {
        self.format = Some(Box::new(format));
        self
    }
}

impl Default for ProgressValue {
    fn default() -> Self {
        Self::new()
    }
}

impl Styled for ProgressValue {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for ProgressValue {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let context = crate::context::current::<ProgressContext>();
        let percentage = context.as_ref().and_then(|context| context.percentage);
        let value = context.as_ref().and_then(|context| context.value);
        let text: Option<SharedString> = match self.format {
            Some(format) => {
                let formatted = percentage
                    .map(format_percentage)
                    .unwrap_or_else(|| "indeterminate".into());
                Some(format(&formatted, value))
            }
            None => percentage.map(format_percentage),
        };
        div()
            .text_size(px(14.))
            .line_height(px(20.)) // text-sm
            .font_features(tabular_nums())
            .refine_style(&self.style)
            .when_some(text, |this, text| this.child(text))
    }
}

#[cfg(test)]
mod tests {
    use super::{Duration, SLIDE, format_percentage, indicator_corners, percentage, slide};

    #[test]
    fn the_slide_crosses_the_track_and_starts_over() {
        let near = |(start, end): (f32, f32), at: f32| {
            assert!((start - at).abs() < 1e-3, "{start} {at}");
            assert!((end - at - 1. / 3.).abs() < 1e-3);
        };
        near(slide(Duration::ZERO), -1. / 3.);
        near(slide(SLIDE / 2), 1. / 3.);
        near(slide(SLIDE - SLIDE / 100_000), 1.);
        near(slide(SLIDE * 3), -1. / 3.);
    }

    #[test]
    fn value_becomes_a_clamped_percentage() {
        assert_eq!(percentage(Some(60.), 0., 100.), Some(60.));
        assert_eq!(percentage(Some(256.), 0., 512.), Some(50.));
        assert_eq!(percentage(Some(15.), 10., 20.), Some(50.));
        assert_eq!(percentage(Some(-5.), 0., 100.), Some(0.));
        assert_eq!(percentage(Some(120.), 0., 100.), Some(100.));
        // `null` e valores que não são finitos: indeterminado.
        assert_eq!(percentage(None, 0., 100.), None);
        assert_eq!(percentage(Some(f32::NAN), 0., 100.), None);
        assert_eq!(percentage(Some(f32::INFINITY), 0., 100.), None);
        // `min == max`: 0/0 é NaN, que o Base UI troca por 0.
        assert_eq!(percentage(Some(5.), 5., 5.), Some(0.));
    }

    #[test]
    fn percentage_text_matches_intl_percent() {
        assert_eq!(format_percentage(60.), "60%");
        // 502 / 512 = 98,05%.
        assert_eq!(format_percentage(98.046875), "98%");
        assert_eq!(format_percentage(42.5), "43%");
        assert_eq!(format_percentage(0.), "0%");
    }

    #[test]
    fn indicator_corners_follow_the_track_ends() {
        // Trilho de 256 × 6: raio 3 na esquerda; reto à direita até entrar na
        // curva da ponta direita (os últimos 3 px).
        assert_eq!(indicator_corners(128., 256., 6.), (3., 0.));
        assert_eq!(indicator_corners(253., 256., 6.), (3., 0.));
        assert_eq!(indicator_corners(254.5, 256., 6.), (3., 1.5));
        assert_eq!(indicator_corners(256., 256., 6.), (3., 3.));
        // Mais estreito que o raio: os cantos não passam da metade.
        assert_eq!(indicator_corners(2., 256., 6.), (1., 0.));
    }
}
