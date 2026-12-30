//! O gráfico de linha.

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;

use super::scale::{ValueAxis, ValueRange, date_steps, date_ticks, round_ticks, usable};
use super::{
    Axes, ChartDate, ChartState, Common, DateUnit, Key, Look, Plot, Readout, ReadoutRow, Scene,
    Shell, Spot, TICK_GAP, TIP_GAP, Tick, ValueFormat, common_options, empty_axes, extent,
    labels_below, plain, same_values, series_color, stored, value_axis_left,
};
use crate::kit::{
    App, Bounds, ContentMask, ElementId, Hsla, IntoElement, LineCap, LineJoin, Path, PathBuilder,
    PathStyle, Pixels, Point, RenderOnce, SharedString, StrokeOptions, Window, fill,
    linear_color_stop, linear_gradient, point, px, size,
};
use crate::theme::{Theme, with_alpha};

const STROKE: f32 = 2.;
/// Raio do ponto apontado, sem o anel na cor do fundo.
const DOT: f32 = 4.;
const RING: f32 = 2.;
/// Quanto a linha pode passar da área do gráfico.
const SPILL: f32 = DOT + RING;
/// Acima disto, uma curva não se distingue da linha reta.
const MAX_CURVED: usize = 600;

/// Um ponto de uma linha.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ChartPoint {
    /// Segundos desde 1970 ([`ChartDate`]), ou o número do eixo X
    /// ([`LineChart::numeric_x`]).
    pub x: f64,
    /// `f64::NAN` interrompe a linha, como tudo o que não é um número comum.
    pub y: f64,
}

impl ChartPoint {
    /// `x`: um [`ChartDate`] ou um número.
    pub fn new(x: impl Into<f64>, y: f64) -> Self {
        Self { x: x.into(), y }
    }
}

/// Uma linha: um nome e os pontos dela, em qualquer ordem.
#[derive(Clone, Debug)]
pub struct ChartSeries {
    name: SharedString,
    points: Arc<[ChartPoint]>,
    color: Option<Hsla>,
}

impl ChartSeries {
    /// O nome é a identidade da série: não o repita no mesmo gráfico.
    /// `points`: um `Vec`, ou um `Arc<[ChartPoint]>` para não copiar uma lista
    /// comprida a cada quadro.
    pub fn new(name: impl Into<SharedString>, points: impl Into<Arc<[ChartPoint]>>) -> Self {
        Self {
            name: name.into(),
            points: points.into(),
            color: None,
        }
    }

    /// A cor da linha, no lugar da do tema ([`crate::Theme::series`]).
    pub fn color(mut self, color: Hsla) -> Self {
        self.color = Some(color);
        self
    }

    fn same(&self, other: &Self) -> bool {
        self.name == other.name
            && self.color == other.color
            && (Arc::ptr_eq(&self.points, &other.points)
                || (same_values(
                    self.points.iter().map(|p| &p.x),
                    other.points.iter().map(|p| &p.x),
                ) && same_values(
                    self.points.iter().map(|p| &p.y),
                    other.points.iter().map(|p| &p.y),
                )))
    }
}

/// Como a linha vai de um ponto ao outro.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ChartCurve {
    /// Reta.
    #[default]
    Linear,
    /// Curva que passa por todos os pontos sem inventar altos nem baixos entre
    /// eles.
    Smooth,
    /// Degraus: o valor vale até o ponto seguinte.
    Step,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Options {
    fixed: (Option<f64>, Option<f64>),
    curve: ChartCurve,
    area: bool,
    dots: bool,
    numeric: bool,
}

type DateFormat = Rc<dyn Fn(ChartDate, DateUnit) -> SharedString>;
type PointFormat = Rc<dyn Fn(f64) -> SharedString>;

#[derive(Clone)]
struct Format {
    value: ValueFormat,
    date: DateFormat,
    number: PointFormat,
    point: Option<PointFormat>,
}

/// Só números, na ordem da ISO 8601.
fn iso(date: ChartDate, unit: DateUnit) -> SharedString {
    let ChartDate {
        year,
        month,
        day,
        hour,
        minute,
        second,
    } = date;
    match unit {
        DateUnit::Year => format!("{year}"),
        DateUnit::Month => format!("{year}-{month:02}"),
        DateUnit::Day => format!("{year}-{month:02}-{day:02}"),
        DateUnit::Hour | DateUnit::Minute => format!("{hour:02}:{minute:02}"),
        DateUnit::Second => format!("{hour:02}:{minute:02}:{second:02}"),
    }
    .into()
}

/// Gráfico de linha. O eixo X é de datas, com o espaço proporcional ao tempo;
/// o Y tem marcas redondas e não começa em zero.
///
/// ```ignore
/// LineChart::new("visits")
///     .accessibility_label("Visits")
///     .series(ChartSeries::new("Direct", vec![
///         ChartPoint::new(ChartDate::new(2026, 1, 4), 1240.),
///         ChartPoint::new(ChartDate::new(2026, 2, 19), 1322.),
///     ]))
///     .format_date(|date, _| format!("{:02}/{}", date.month, date.year));
/// ```
#[derive(IntoElement)]
pub struct LineChart {
    common: Common,
    series: Vec<ChartSeries>,
    options: Options,
    date: DateFormat,
    number: PointFormat,
    point: Option<PointFormat>,
}

impl LineChart {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            common: Common::new(id.into()),
            series: Vec::new(),
            options: Options::default(),
            date: Rc::new(iso),
            number: Rc::new(plain),
            point: None,
        }
    }

    common_options!();

    pub fn series(mut self, series: ChartSeries) -> Self {
        self.series.push(series);
        self
    }

    /// Fixa o começo do eixo Y.
    pub fn y_min(mut self, min: f64) -> Self {
        self.options.fixed.0 = usable(min).then_some(min);
        self
    }

    /// Fixa o fim do eixo Y.
    pub fn y_max(mut self, max: f64) -> Self {
        self.options.fixed.1 = usable(max).then_some(max);
        self
    }

    pub fn curve(mut self, curve: ChartCurve) -> Self {
        self.options.curve = curve;
        self
    }

    /// Preenche embaixo das linhas.
    pub fn area(mut self, area: bool) -> Self {
        self.options.area = area;
        self
    }

    /// Um ponto em cada dado, enquanto eles não se encostam.
    pub fn dots(mut self, dots: bool) -> Self {
        self.options.dots = dots;
        self
    }

    /// O eixo X é de números, não de datas.
    pub fn numeric_x(mut self) -> Self {
        self.options.numeric = true;
        self
    }

    /// O texto das datas no eixo; a unidade diz de quanto em quanto são as
    /// marcas. Duas marcas seguidas nunca repetem o texto: com mês e ano, o
    /// eixo não desce a dias. A dica usa o mesmo texto, com
    /// [`DateUnit::Day`], se todos os pontos caem à meia-noite.
    pub fn format_date<T: Into<SharedString>>(
        mut self,
        format: impl Fn(ChartDate, DateUnit) -> T + 'static,
    ) -> Self {
        self.date = Rc::new(move |date, unit| format(date, unit).into());
        self
    }

    /// O texto dos números do eixo X ([`Self::numeric_x`]).
    pub fn format_x<T: Into<SharedString>>(mut self, format: impl Fn(f64) -> T + 'static) -> Self {
        self.number = Rc::new(move |x| format(x).into());
        self
    }

    /// O título da dica, a partir do `x` do ponto
    /// ([`ChartDate::from_timestamp`]).
    pub fn format_point<T: Into<SharedString>>(
        mut self,
        format: impl Fn(f64) -> T + 'static,
    ) -> Self {
        self.point = Some(Rc::new(move |x| format(x).into()));
        self
    }
}

impl RenderOnce for LineChart {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = ChartState::of(&self.common.id, window, cx);
        let hidden: Vec<bool> = {
            let off = &state.read(cx).hidden;
            self.series.iter().map(|s| off.contains(&s.name)).collect()
        };
        let keys = self
            .series
            .iter()
            .map(|series| Key {
                name: series.name.clone(),
                color: series.color,
            })
            .collect();
        let format = Format {
            value: self.common.format_value.clone(),
            date: self.date,
            number: self.number,
            point: self.point,
        };
        let (series, options) = (self.series, self.options);
        let (store, plot) = stored(
            &self.common.id,
            |plot: &LinePlot| {
                plot.options == options
                    && plot.hidden == hidden
                    && plot.input.len() == series.len()
                    && plot.input.iter().zip(&series).all(|(a, b)| a.same(b))
            },
            || LinePlot::new(series.clone(), hidden.clone(), options, format.clone()),
            window,
            cx,
        );
        *plot.format.borrow_mut() = format;
        Shell {
            common: self.common,
            state,
            store,
            plot,
            keys,
            on_click: None,
            center: None,
        }
        .render(window, cx)
    }
}

// ------------------------------------------------------------------ contas

struct LinePlot {
    input: Vec<ChartSeries>,
    hidden: Vec<bool>,
    options: Options,
    format: RefCell<Format>,
    /// Os pontos de cada série em ordem.
    lines: Vec<Arc<[ChartPoint]>>,
    /// As datas das séries ligadas, sem repetir.
    stops: Vec<f64>,
    values: ValueRange,
    /// O que é preciso para dizer uma data: o dia, a hora ou os segundos.
    detail: DateUnit,
}

/// Em ordem, sem os pontos fora do eixo (um número, ou uma data que existe).
fn in_order(points: &Arc<[ChartPoint]>, numeric: bool) -> Arc<[ChartPoint]> {
    let on_axis = |x: f64| usable(x) && (numeric || x.abs() <= 6e12);
    let ready = points.iter().all(|p| on_axis(p.x)) && points.is_sorted_by(|a, b| a.x <= b.x);
    if ready {
        return points.clone();
    }
    let mut points: Vec<_> = points.iter().copied().filter(|p| on_axis(p.x)).collect();
    points.sort_by(|a, b| a.x.total_cmp(&b.x));
    points.into()
}

impl LinePlot {
    fn new(input: Vec<ChartSeries>, hidden: Vec<bool>, options: Options, format: Format) -> Self {
        let lines: Vec<_> = input
            .iter()
            .map(|series| in_order(&series.points, options.numeric))
            .collect();
        let shown = || {
            lines
                .iter()
                .zip(&hidden)
                .filter(|(_, hidden)| !**hidden)
                .flat_map(|(line, _)| line.iter())
                .filter(|point| usable(point.y))
        };
        let mut stops: Vec<f64> = shown().map(|point| point.x).collect();
        stops.sort_by(f64::total_cmp);
        stops.dedup();
        let (data, whole) = extent(shown().map(|point| point.y));
        let values = ValueRange {
            data,
            fixed: options.fixed,
            zero: false,
            whole,
        };
        let every = |size: f64| stops.iter().all(|x| x.rem_euclid(size) == 0.);
        let detail = if every(86_400.) {
            DateUnit::Day
        } else if every(60.) {
            DateUnit::Minute
        } else {
            DateUnit::Second
        };
        Self {
            input,
            hidden,
            options,
            format: RefCell::new(format),
            lines,
            stops,
            values,
            detail,
        }
    }

    /// O começo e o fim do eixo X; um ponto só fica no meio.
    fn span(&self) -> (f64, f64) {
        match (self.stops.first(), self.stops.last()) {
            (Some(first), Some(last)) if last > first => (*first, *last),
            (Some(only), _) => {
                let room = (only.abs() * 1e-3).max(1.);
                (only - room, only + room)
            }
            _ => (0., 1.),
        }
    }

    /// O último ponto da série até `x`, e se é bem em `x`.
    fn value_at(&self, series: usize, x: f64) -> Option<(f64, bool)> {
        let line = &self.lines[series];
        let end = line.partition_point(|point| point.x <= x);
        let last = line.get(end.checked_sub(1)?)?.x;
        // Dois pontos na mesma data: vale o último que tem valor.
        line[..end]
            .iter()
            .rev()
            .take_while(|point| point.x == last)
            .find(|point| usable(point.y))
            .map(|point| (point.y, point.x == x))
    }

    fn visible(&self) -> impl Iterator<Item = usize> {
        (0..self.input.len()).filter(|ix| !self.hidden[*ix])
    }

    /// As marcas do eixo X que cabem, das mais finas às mais largas.
    fn below(&self, plot: Bounds<Pixels>, look: &Look, window: &Window) -> Vec<super::Label> {
        let span = self.span();
        let width = f32::from(plot.size.width);
        let place = |x: f64| ((x - span.0) / (span.1 - span.0)) as f32 * width;
        let try_these = |ticks: Vec<Tick>| {
            let places: Vec<_> = ticks
                .into_iter()
                .map(|tick| match tick {
                    Tick::Number(x) | Tick::Date(x, _) => (tick, place(x)),
                    _ => (tick, 0.),
                })
                .collect();
            if places.is_empty() {
                return None;
            }
            labels_below(
                &places,
                TICK_GAP,
                plot,
                |tick| self.text(tick),
                look,
                window,
            )
        };
        let whole = |x: f64| {
            if self.options.numeric {
                Tick::Number(x)
            } else {
                Tick::Date(x, self.detail)
            }
        };
        if self.stops.len() == 1 {
            return try_these(vec![whole(self.stops[0])]).unwrap_or_default();
        }
        // Nenhum texto tem menos de uns 8 px: o que passa disto não cabe.
        let limit = (width / (TICK_GAP + 8.)).max(1.) as usize + 1;
        let found = if self.options.numeric {
            (1..=limit.min(12))
                .rev()
                .find_map(|n| try_these(numbers(span, n)))
        } else {
            date_steps().find_map(|step| {
                let ticks = date_ticks(span, step, limit)?;
                try_these(ticks.into_iter().map(|x| Tick::Date(x, step.0)).collect())
            })
        };
        // Um período curto demais para ter uma data redonda.
        found
            .or_else(|| try_these(vec![whole(span.0), whole(span.1)]))
            .or_else(|| try_these(vec![whole(span.0)]))
            .unwrap_or_default()
    }
}

fn numbers(span: (f64, f64), intervals: usize) -> Vec<Tick> {
    round_ticks(span, intervals, false)
        .into_iter()
        .map(Tick::Number)
        .collect()
}

// ------------------------------------------------------------------ desenho

/// Um trecho sem interrupção, em pixels a partir do canto do gráfico.
type Run = Vec<(f32, f32)>;

struct LineMarks {
    axis: ValueAxis,
    /// Por série; vazio nas desligadas.
    runs: Vec<Vec<Run>>,
    /// Os pontos à mostra.
    dots: Vec<Vec<(f32, f32)>>,
    /// No lugar em que o gráfico está.
    strokes: Vec<Vec<Path>>,
    areas: Vec<Vec<Path>>,
}

/// O que aparece de uma linha com mais pontos que pixels: o primeiro, o menor,
/// o maior e o último de cada coluna de pixels.
fn reduce(run: Run, scale: f32) -> Run {
    let mut out: Run = Vec::new();
    let mut at = 0;
    while at < run.len() {
        let column = (run[at].0 * scale).floor();
        let end = at
            + run[at..]
                .iter()
                .take_while(|p| (p.0 * scale).floor() == column)
                .count();
        if end - at <= 4 {
            out.extend(&run[at..end]);
        } else {
            let pick = |better: fn(f32, f32) -> bool| {
                (at..end).fold(at, |best, ix| {
                    if better(run[ix].1, run[best].1) {
                        ix
                    } else {
                        best
                    }
                })
            };
            let mut keep = [at, pick(|a, b| a < b), pick(|a, b| a > b), end - 1];
            keep.sort_unstable();
            for (n, ix) in keep.into_iter().enumerate() {
                if n == 0 || keep[n - 1] != ix {
                    out.push(run[ix]);
                }
            }
        }
        at = end;
    }
    out
}

/// Com mais pontos que isto por pixel, o traço vira uma faixa ([`band`]).
const CROWDED: f32 = 1.5;

fn crowded(run: &Run) -> bool {
    let wide = run[run.len() - 1].0 - run[0].0;
    run.len() as f32 > 16. + CROWDED * wide
}

/// Uma linha que vai e volta várias vezes no mesmo pixel, em colunas de 1 px: o
/// alto, o pé e o último ponto de cada uma, já com a emenda das vizinhas. O
/// traço dela é uma faixa cheia; desenhá-la por fora dá o mesmo desenho com uma
/// fração das curvas.
fn columns(run: &Run) -> Vec<(f32, f32, f32, f32)> {
    let mut out: Vec<(f32, f32, f32, f32)> = Vec::new();
    let mut at = 0;
    while at < run.len() {
        let column = run[at].0.floor();
        let more = run[at..].iter().take_while(|p| p.0.floor() == column);
        let end = at + more.count().max(1);
        let near = &run[at.saturating_sub(1)..(end + 1).min(run.len())];
        let low = near.iter().map(|p| p.1).fold(f32::INFINITY, f32::min);
        let high = near.iter().map(|p| p.1).fold(f32::NEG_INFINITY, f32::max);
        let x = if at == 0 {
            run[0].0
        } else if end == run.len() {
            run[end - 1].0
        } else {
            column + 0.5
        };
        out.push((x, low, high, run[end - 1].1));
        at = end;
    }
    out
}

/// O contorno da faixa.
fn band(path: &mut PathBuilder, run: &Run, origin: Point<Pixels>) {
    let columns = columns(run);
    let at = |x: f32, y: f32| origin + point(px(x), px(y));
    let half = STROKE / 2.;
    path.move_to(at(columns[0].0, columns[0].1 - half));
    for (x, low, _, _) in &columns[1..] {
        path.line_to(at(*x, low - half));
    }
    for (x, _, high, _) in columns.iter().rev() {
        path.line_to(at(*x, high + half));
    }
    path.close();
}

/// A altura da linha em `x`, entre dois pontos.
fn height_at(run: &Run, x: f32, curve: ChartCurve) -> Option<f32> {
    let next = run.partition_point(|p| p.0 <= x);
    let (from, to) = (*run.get(next.checked_sub(1)?)?, *run.get(next)?);
    let t = (x - from.0) / (to.0 - from.0).max(1e-3);
    Some(match curve {
        ChartCurve::Step => from.1,
        ChartCurve::Smooth if run.len() <= MAX_CURVED => {
            let first = next.saturating_sub(2);
            let near = &run[first..(next + 2).min(run.len())];
            let slopes = slopes(near);
            let ix = next - 1 - first;
            let third = (to.0 - from.0) / 3.;
            let (a, b) = (from.1 + slopes[ix] * third, to.1 - slopes[ix + 1] * third);
            let u = 1. - t;
            u * u * u * from.1 + 3. * u * u * t * a + 3. * u * t * t * b + t * t * t * to.1
        }
        _ => from.1 + (to.1 - from.1) * t,
    })
}

/// A inclinação em cada ponto, sem passar dos vizinhos (Fritsch e Carlson).
fn slopes(run: &[(f32, f32)]) -> Vec<f32> {
    let secant: Vec<f32> = run
        .windows(2)
        .map(|w| (w[1].1 - w[0].1) / (w[1].0 - w[0].0).max(1e-3))
        .collect();
    (0..run.len())
        .map(|ix| {
            let before = ix.checked_sub(1).map(|ix| secant[ix]);
            match (before, secant.get(ix)) {
                (Some(a), Some(b)) if a * b <= 0. => 0.,
                (Some(a), Some(b)) => 2. * a * b / (a + b),
                (Some(only), None) => only,
                (None, Some(only)) => *only,
                (None, None) => 0.,
            }
        })
        .collect()
}

fn trace(path: &mut PathBuilder, run: &[(f32, f32)], curve: ChartCurve, origin: Point<Pixels>) {
    let at = |x: f32, y: f32| origin + point(px(x), px(y));
    let curve = if curve == ChartCurve::Smooth && run.len() > MAX_CURVED {
        ChartCurve::Linear
    } else {
        curve
    };
    let slopes = match curve {
        ChartCurve::Smooth => slopes(run),
        _ => Vec::new(),
    };
    for (ix, pair) in run.windows(2).enumerate() {
        let ((x0, y0), (x1, y1)) = (pair[0], pair[1]);
        match curve {
            ChartCurve::Linear => path.line_to(at(x1, y1)),
            ChartCurve::Step => {
                path.line_to(at(x1, y0));
                path.line_to(at(x1, y1));
            }
            ChartCurve::Smooth => {
                let third = (x1 - x0) / 3.;
                path.cubic_bezier_to(
                    at(x1, y1),
                    at(x0 + third, y0 + slopes[ix] * third),
                    at(x1 - third, y1 - slopes[ix + 1] * third),
                );
            }
        }
    }
}

/// Um ponto com o anel na cor do fundo.
fn paint_dot(window: &mut Window, center: Point<Pixels>, color: Hsla, ring: Option<Hsla>) {
    let circle = |radius: f32, color: Hsla| {
        let corner = point(px(radius), px(radius));
        fill(
            Bounds::new(center - corner, size(px(2. * radius), px(2. * radius))),
            color,
        )
        .corner_radii(px(radius))
    };
    if let Some(ring) = ring {
        window.paint_quad(circle(DOT + RING, ring));
    }
    window.paint_quad(circle(DOT, color));
}

impl LinePlot {
    fn point(&self, axes: &Axes, axis: &ValueAxis, x: f64, y: f64) -> (f32, f32) {
        let span = self.span();
        let plot = axes.plot;
        let part = ((x - span.0) / (span.1 - span.0)) as f32;
        (
            f32::from(plot.left() + plot.size.width * part),
            f32::from(plot.bottom() - plot.size.height * axis.at(y)),
        )
    }

    fn color(&self, series: usize, theme: &Theme) -> Hsla {
        series_color(theme, series, self.input[series].color)
    }
}

impl Plot for LinePlot {
    type Marks = LineMarks;

    fn len(&self) -> usize {
        self.stops.len()
    }

    fn text(&self, tick: Tick) -> SharedString {
        let format = self.format.borrow();
        match tick {
            Tick::Value(value) => (format.value)(value),
            Tick::Date(x, unit) => (format.date)(ChartDate::from_timestamp(x), unit),
            Tick::Number(x) => (format.number)(x),
            Tick::Category(_) => SharedString::default(),
        }
    }

    fn measure(&self, look: &Look, window: &Window) -> (Axes, LineMarks) {
        let height = f32::from(super::plot_area(0., 0., look).size.height);
        let axis = self.values.axis(height);
        let axes = if self.stops.is_empty() {
            empty_axes(look)
        } else {
            let mut axes = value_axis_left(&axis, |tick| self.text(tick), look, window);
            let below = self.below(axes.plot, look, window);
            axes.labels.extend(below);
            axes
        };
        let mut runs = Vec::new();
        let mut dots = Vec::new();
        for (series, line) in self.lines.iter().enumerate() {
            let mut own: Vec<Run> = vec![Vec::new()];
            if !self.hidden[series] {
                for p in line.iter() {
                    if usable(p.y) {
                        let at = self.point(&axes, &axis, p.x, p.y);
                        own.last_mut().expect("nunca vazia").push(at);
                    } else {
                        own.push(Vec::new());
                    }
                }
            }
            own.retain(|run| !run.is_empty());
            let count: usize = own.iter().map(Vec::len).sum();
            let room = f32::from(axes.plot.size.width) / (3. * DOT);
            dots.push(if self.options.dots && count as f32 <= room {
                own.iter().flatten().copied().collect()
            } else {
                // Sozinho entre duas interrupções, um ponto não tem linha.
                let mut alone: Run = Vec::new();
                for run in own.iter().filter(|run| run.len() == 1) {
                    // Dois no mesmo pixel são um só na tela.
                    let far = |last: &(f32, f32)| {
                        (run[0].0 - last.0).abs() >= 1. || (run[0].1 - last.1).abs() >= 1.
                    };
                    if alone.last().is_none_or(far) {
                        alone.push(run[0]);
                    }
                }
                alone
            });
            runs.push(own.into_iter().map(|run| reduce(run, look.scale)).collect());
        }
        let marks = LineMarks {
            axis,
            runs,
            dots,
            strokes: Vec::new(),
            areas: Vec::new(),
        };
        (axes, marks)
    }

    fn place(&self, axes: &Axes, marks: &mut LineMarks, origin: Point<Pixels>, _: &Look) {
        let floor = f32::from(axes.plot.bottom());
        let at = |x: f32, y: f32| origin + point(px(x), px(y));
        let curve = self.options.curve;
        let lines = |runs: &Vec<Run>| -> Vec<Path> {
            runs.iter()
                .filter(|run| run.len() > 1)
                .filter_map(|run| {
                    if curve != ChartCurve::Step && crowded(run) {
                        let mut path = PathBuilder::fill();
                        band(&mut path, run, origin);
                        return path.build().ok();
                    }
                    let mut path =
                        PathBuilder::default().with_style(PathStyle::Stroke(StrokeOptions {
                            line_width: STROKE,
                            line_cap: LineCap::Round,
                            line_join: LineJoin::Round,
                            ..Default::default()
                        }));
                    path.move_to(at(run[0].0, run[0].1));
                    trace(&mut path, run, curve, origin);
                    path.build().ok()
                })
                .collect()
        };
        let areas = |runs: &Vec<Run>| -> Vec<Path> {
            runs.iter()
                .filter(|run| run.len() > 1)
                .filter_map(|run| {
                    let thin: Run;
                    let run = if crowded(run) {
                        thin = columns(run).iter().map(|c| (c.0, c.3)).collect();
                        &thin
                    } else {
                        run
                    };
                    let mut path = PathBuilder::fill();
                    path.move_to(at(run[0].0, floor));
                    path.line_to(at(run[0].0, run[0].1));
                    trace(&mut path, run, curve, origin);
                    path.line_to(at(run[run.len() - 1].0, floor));
                    path.close();
                    path.build().ok()
                })
                .collect()
        };
        marks.strokes = marks.runs.iter().map(lines).collect();
        marks.areas = if self.options.area {
            marks.runs.iter().map(areas).collect()
        } else {
            Vec::new()
        };
    }

    fn locate(&self, scene: &Scene<LineMarks>, at: Point<Pixels>) -> Option<usize> {
        let plot = scene.axes.plot;
        let span = self.span();
        // Os números do eixo, à esquerda, não são o gráfico.
        if at.x < plot.left() - px(SPILL) || self.stops.is_empty() {
            return None;
        }
        let part = f64::from((at.x - plot.left()) / plot.size.width);
        let x = span.0 + part * (span.1 - span.0);
        let next = self.stops.partition_point(|stop| *stop < x);
        [next.checked_sub(1), Some(next)]
            .into_iter()
            .flatten()
            .filter(|ix| *ix < self.stops.len())
            .min_by(|a, b| {
                (self.stops[*a] - x)
                    .abs()
                    .total_cmp(&(self.stops[*b] - x).abs())
            })
    }

    fn readout(&self, ix: usize) -> Readout {
        let format = self.format.borrow();
        let x = self.stops[ix];
        let date = ChartDate::from_timestamp(x);
        let title = match &format.point {
            Some(point) => point(x),
            None if self.options.numeric => (format.number)(x),
            None if self.detail == DateUnit::Day => (format.date)(date, DateUnit::Day),
            None => format!("{} {}", iso(date, DateUnit::Day), iso(date, self.detail)).into(),
        };
        let rows = self
            .visible()
            .filter_map(|series| {
                let (value, exact) = self.value_at(series, x)?;
                Some(ReadoutRow {
                    series,
                    color: self.input[series].color,
                    name: self.input[series].name.clone(),
                    value: (format.value)(value),
                    held: !exact,
                })
            })
            .collect();
        Readout {
            title: Some(title),
            rows,
            total: None,
        }
    }

    fn anchor(&self, scene: &Scene<LineMarks>, ix: usize) -> (Point<Pixels>, f32) {
        let x = self.stops[ix];
        let ys: Vec<f32> = self
            .visible()
            .filter_map(|series| self.value_at(series, x))
            .map(|(value, _)| self.point(&scene.axes, &scene.marks.axis, x, value).1)
            .collect();
        let y = ys.iter().sum::<f32>() / ys.len().max(1) as f32;
        let (x, _) = self.point(&scene.axes, &scene.marks.axis, x, scene.marks.axis.min);
        (point(px(x), px(y)), TIP_GAP)
    }

    fn along(&self, scene: &Scene<LineMarks>, ix: usize) -> f32 {
        let axis = &scene.marks.axis;
        self.point(&scene.axes, axis, self.stops[ix], axis.min).0
    }

    fn paint_under(&self, scene: &Scene<LineMarks>, spot: &Spot, window: &mut Window) {
        let plot = scene.axes.plot + scene.origin;
        // Sempre em pixels inteiros do monitor: a 125%, uma linha de 1 px entre
        // dois pixels teria ora um, ora dois.
        let scale = scene.look.scale;
        let wide = scale.floor().max(1.) / scale;
        let x = scene
            .look
            .snap(f32::from(scene.origin.x) + spot.along - wide / 2.);
        let line = Bounds::new(point(px(x), plot.top()), size(px(wide), plot.size.height));
        let color = scene.look.theme.muted_foreground;
        window.paint_quad(fill(line, with_alpha(color, 0.4 * spot.opacity)));
    }

    fn paint(&self, scene: &Scene<LineMarks>, intro: f32, window: &mut Window) {
        let Scene {
            look,
            axes,
            marks,
            origin,
        } = scene;
        let theme = &look.theme;
        axes.paint_grid(*origin, theme, window);
        let mut mask = clip(scene);
        mask.size.width *= intro;
        window.with_content_mask(Some(ContentMask { bounds: mask }), |window| {
            for (series, areas) in marks.areas.iter().enumerate() {
                let color = self.color(series, theme);
                // O degradê vai do alto de cada área ao pé dela.
                let wash = linear_gradient(
                    180.,
                    linear_color_stop(with_alpha(color, 0.24), 0.),
                    linear_color_stop(with_alpha(color, 0.02), 1.),
                );
                for area in areas {
                    window.paint_path(area.clone(), wash);
                }
            }
            for (series, strokes) in marks.strokes.iter().enumerate() {
                for stroke in strokes {
                    window.paint_path(stroke.clone(), self.color(series, theme));
                }
            }
            for (series, dots) in marks.dots.iter().enumerate() {
                for dot in dots {
                    let at = *origin + point(px(dot.0), px(dot.1));
                    paint_dot(
                        window,
                        at,
                        self.color(series, theme),
                        Some(theme.background),
                    );
                }
            }
        });
    }

    fn paint_over(
        &self,
        scene: &Scene<LineMarks>,
        spot: Option<&Spot>,
        _: &[f32],
        window: &mut Window,
    ) {
        let Some(spot) = spot else { return };
        let (marks, theme) = (&scene.marks, &scene.look.theme);
        let x = self.stops[spot.ix];
        let mask = ContentMask {
            bounds: clip(scene),
        };
        window.with_content_mask(Some(mask), |window| {
            for series in self.visible() {
                // Só quem tem um dado bem nesta data ganha o ponto.
                let Some((value, true)) = self.value_at(series, x) else {
                    continue;
                };
                let mut at = self.point(&scene.axes, &marks.axis, x, value);
                if !spot.arrived {
                    // A caminho, o ponto anda por cima da linha.
                    let runs = &marks.runs[series];
                    let near = runs.partition_point(|run| run[run.len() - 1].0 <= spot.along);
                    let run = runs.get(near);
                    // Numa interrupção não há linha por onde andar.
                    let Some(height) =
                        run.and_then(|run| height_at(run, spot.along, self.options.curve))
                    else {
                        continue;
                    };
                    at = (spot.along, height);
                }
                let at = scene.origin + point(px(at.0), px(at.1));
                let color = with_alpha(self.color(series, theme), spot.opacity);
                let ring = with_alpha(theme.background, spot.opacity);
                paint_dot(window, at, color, Some(ring));
            }
        });
    }
}

/// Um eixo fixado pelo app corta o que passa dele.
fn clip(scene: &Scene<LineMarks>) -> Bounds<Pixels> {
    let plot = scene.axes.plot + scene.origin;
    let spill = px(SPILL);
    Bounds::new(
        plot.origin - point(spill, spill),
        plot.size + size(spill * 2., spill * 2.),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_long_line_keeps_its_peaks() {
        let run: Run = (0..5000)
            .map(|ix| {
                let y = if ix == 2345 { 999. } else { (ix % 7) as f32 };
                (ix as f32 * 0.1, y)
            })
            .collect();
        let short = reduce(run.clone(), 1.);
        assert!(short.len() <= 4 * 501, "{}", short.len());
        assert!(short.iter().any(|p| p.1 == 999.));
        assert!(short.is_sorted_by(|a, b| a.0 <= b.0));
        assert_eq!((short[0], short.last()), (run[0], run.last()));
    }

    #[test]
    fn a_crowded_line_becomes_one_band() {
        let run: Run = (0..4000)
            .map(|ix| (ix as f32 * 0.1, if ix % 2 == 0 { 10. } else { 30. }))
            .collect();
        assert!(crowded(&run) && !crowded(&run[..12].to_vec()));
        let columns = columns(&run);
        assert!(columns.len() <= 401);
        assert!(columns.iter().all(|c| (c.1, c.2) == (10., 30.)));
        assert_eq!((columns[0].0, columns.last().unwrap().0), (0., run[3999].0));
    }

    #[test]
    fn the_dot_rides_on_the_line() {
        let run: Run = vec![(0., 0.), (10., 10.), (20., 10.), (30., 0.)];
        let at = |x, curve| height_at(&run, x, curve).unwrap();
        assert_eq!(at(5., ChartCurve::Linear), 5.);
        assert_eq!(at(5., ChartCurve::Step), 0.);
        assert_eq!(at(15., ChartCurve::Smooth), 10.);
        assert!((0. ..10.).contains(&at(25., ChartCurve::Smooth)));
        assert_eq!(height_at(&run, 40., ChartCurve::Linear), None);
    }

    #[test]
    fn a_smooth_line_stays_between_its_points() {
        // Subida, platô e descida: nenhuma inclinação no alto nem no platô.
        let slopes = slopes(&[(0., 0.), (10., 10.), (20., 10.), (30., 0.)]);
        assert_eq!(slopes[1], 0.);
        assert_eq!(slopes[2], 0.);
    }

    #[test]
    fn values_hold_until_the_next_point_and_stop_at_a_gap() {
        let points = vec![
            ChartPoint::new(30., 3.),
            ChartPoint::new(10., 1.),
            ChartPoint::new(20., f64::NAN),
        ];
        let format = Format {
            value: Rc::new(plain),
            date: Rc::new(iso),
            number: Rc::new(plain),
            point: None,
        };
        let plot = LinePlot::new(
            vec![ChartSeries::new("a", points)],
            vec![false],
            Options::default(),
            format,
        );
        assert_eq!(plot.stops, [10., 30.]);
        assert_eq!(plot.value_at(0, 5.), None);
        assert_eq!(plot.value_at(0, 15.), Some((1., false)));
        assert_eq!(plot.value_at(0, 25.), None);
        assert_eq!(plot.value_at(0, 30.), Some((3., true)));
    }
}
