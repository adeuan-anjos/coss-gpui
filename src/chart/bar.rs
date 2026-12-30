//! O gráfico de barras.

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;

use super::scale::{ValueAxis, ValueRange, usable};
use super::{
    Axes, ChartState, Common, EDGE, Key, LINE_HEIGHT, Label, Look, Plot, Readout, ReadoutRow,
    Scene, Shell, Spot, TICK_GAP, TICK_MARGIN, TIP_GAP, Tick, ValueFormat, common_options,
    empty_axes, extent, labels_below, plot_area, same_values, series_color, stored,
    value_axis_left,
};
use crate::kit::{
    App, Bounds, Corners, ElementId, Hsla, IntoElement, Pixels, Point, RenderOnce, SharedString,
    Window, fill, point, px, size,
};

/// A barra mais grossa.
const MAX_BAR: f32 = 40.;
/// Quanto da faixa da categoria as barras ocupam.
const FILL: f32 = 0.7;
/// O vão entre duas barras que se encostariam.
const GAP: f32 = 2.;
/// O canto da ponta da barra; no pé ela é reta.
const RADIUS: f32 = 4.;

/// Uma série de barras: um valor por categoria, na ordem delas.
#[derive(Clone, Debug)]
pub struct BarSeries {
    name: SharedString,
    values: Arc<[f64]>,
    color: Option<Hsla>,
}

impl BarSeries {
    /// O nome é a identidade da série: não o repita no mesmo gráfico.
    /// Um valor que falta no fim, ou `f64::NAN`, não desenha barra.
    pub fn new(name: impl Into<SharedString>, values: impl Into<Arc<[f64]>>) -> Self {
        Self {
            name: name.into(),
            values: values.into(),
            color: None,
        }
    }

    /// A cor das barras, no lugar da do tema ([`crate::Theme::series`]).
    pub fn color(mut self, color: Hsla) -> Self {
        self.color = Some(color);
        self
    }

    fn same(&self, other: &Self) -> bool {
        self.name == other.name
            && self.color == other.color
            && (Arc::ptr_eq(&self.values, &other.values)
                || same_values(self.values.iter(), other.values.iter()))
    }
}

/// A barra em que a pessoa clicou.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BarClick {
    /// O número da categoria.
    pub category: usize,
    /// A série da parte clicada; `None` pelo teclado, ou na faixa da categoria
    /// fora das barras.
    pub series: Option<usize>,
}

type ClickHandler = Rc<dyn Fn(BarClick, &mut Window, &mut App)>;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Options {
    fixed: (Option<f64>, Option<f64>),
    stacked: bool,
    horizontal: bool,
}

struct Format {
    value: ValueFormat,
    total: SharedString,
}

/// Gráfico de barras, com o eixo dos valores a partir do zero.
///
/// ```ignore
/// BarChart::new("orders")
///     .accessibility_label("Orders by year")
///     .categories(["2024", "2025", "2026"])
///     .series(BarSeries::new("Online", [120., 180., 240.]))
///     .series(BarSeries::new("Store", [90., 70., 65.]))
///     .stacked(true)
///     .on_click(|bar, _, _| println!("{}", bar.category));
/// ```
#[derive(IntoElement)]
pub struct BarChart {
    common: Common,
    categories: Vec<SharedString>,
    series: Vec<BarSeries>,
    options: Options,
    total: SharedString,
    on_click: Option<ClickHandler>,
}

impl BarChart {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            common: Common::new(id.into()),
            categories: Vec::new(),
            series: Vec::new(),
            options: Options::default(),
            total: SharedString::new_static("Total"),
            on_click: None,
        }
    }

    common_options!();

    /// Os nomes das categorias, na ordem.
    pub fn categories<T: Into<SharedString>>(
        mut self,
        categories: impl IntoIterator<Item = T>,
    ) -> Self {
        self.categories = categories.into_iter().map(Into::into).collect();
        self
    }

    pub fn series(mut self, series: BarSeries) -> Self {
        self.series.push(series);
        self
    }

    /// As séries uma em cima da outra, com o total na dica, em vez de lado a
    /// lado.
    pub fn stacked(mut self, stacked: bool) -> Self {
        self.options.stacked = stacked;
        self
    }

    /// As barras deitadas, para nomes compridos.
    pub fn horizontal(mut self, horizontal: bool) -> Self {
        self.options.horizontal = horizontal;
        self
    }

    /// Fixa o começo do eixo dos valores, em zero ou abaixo: uma barra sai do
    /// zero.
    pub fn y_min(mut self, min: f64) -> Self {
        self.options.fixed.0 = usable(min).then_some(min.min(0.));
        self
    }

    /// Fixa o fim do eixo dos valores, em zero ou acima.
    pub fn y_max(mut self, max: f64) -> Self {
        self.options.fixed.1 = usable(max).then_some(max.max(0.));
        self
    }

    /// O nome do total na dica (padrão "Total").
    pub fn total_label(mut self, label: impl Into<SharedString>) -> Self {
        self.total = label.into();
        self
    }

    /// Um clique numa barra, ou Enter no ponto atual. A faixa inteira da
    /// categoria conta: uma barra baixa também se acerta.
    pub fn on_click(mut self, handler: impl Fn(BarClick, &mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for BarChart {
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
        let format = |common: &Common| Format {
            value: common.format_value.clone(),
            total: self.total.clone(),
        };
        let (series, categories, options) = (self.series, self.categories, self.options);
        let (store, plot) = stored(
            &self.common.id,
            |plot: &BarPlot| {
                plot.options == options
                    && plot.hidden == hidden
                    && plot.categories == categories
                    && plot.series.len() == series.len()
                    && plot.series.iter().zip(&series).all(|(a, b)| a.same(b))
            },
            || {
                BarPlot::new(
                    categories.clone(),
                    series.clone(),
                    hidden.clone(),
                    options,
                    format(&self.common),
                )
            },
            window,
            cx,
        );
        *plot.format.borrow_mut() = format(&self.common);
        let on_click = self.on_click.map(|on_click| {
            let store = store.clone();
            Rc::new(
                move |category, at: Option<Point<Pixels>>, window: &mut Window, cx: &mut App| {
                    let series = at.and_then(|at| {
                        let store = store.borrow();
                        let scene = store.scene.as_ref()?;
                        scene.marks.series_at(category, at - scene.origin)
                    });
                    on_click(BarClick { category, series }, window, cx);
                },
            ) as super::StopHandler
        });
        Shell {
            common: self.common,
            state,
            store,
            plot,
            keys,
            on_click,
            center: None,
        }
        .render(window, cx)
    }
}

// ------------------------------------------------------------------ contas

struct BarPlot {
    categories: Vec<SharedString>,
    series: Vec<BarSeries>,
    hidden: Vec<bool>,
    options: Options,
    format: RefCell<Format>,
    values: ValueRange,
    empty: bool,
}

impl BarPlot {
    fn new(
        categories: Vec<SharedString>,
        series: Vec<BarSeries>,
        hidden: Vec<bool>,
        options: Options,
        format: Format,
    ) -> Self {
        let mut plot = Self {
            categories,
            series,
            hidden,
            options,
            format: RefCell::new(format),
            values: ValueRange {
                data: None,
                fixed: options.fixed,
                zero: true,
                whole: true,
            },
            empty: true,
        };
        let count = plot.categories.len();
        let all = (0..count).flat_map(|ix| plot.values_of(ix).map(|(_, value)| value));
        let (range, whole) = extent(all);
        let data = if options.stacked {
            extent((0..count).flat_map(|ix| {
                let side = |up: bool| {
                    plot.values_of(ix)
                        .map(|(_, value)| value)
                        .filter(|value| (*value > 0.) == up)
                        .sum::<f64>()
                };
                [side(true), side(false)]
            }))
            .0
        } else {
            range
        };
        plot.empty = range.is_none();
        plot.values.data = data;
        plot.values.whole = whole;
        plot
    }

    /// As séries ligadas com um valor nesta categoria.
    fn values_of(&self, category: usize) -> impl Iterator<Item = (usize, f64)> {
        self.series
            .iter()
            .enumerate()
            .filter(|(ix, _)| !self.hidden[*ix])
            .filter_map(move |(ix, series)| {
                let value = *series.values.get(category)?;
                usable(value).then_some((ix, value))
            })
    }

    /// Os nomes embaixo: todos, ou de tantos em tantos.
    fn names_below(&self, plot: Bounds<Pixels>, look: &Look, window: &Window) -> Vec<Label> {
        let count = self.categories.len();
        let band = f32::from(plot.size.width) / count as f32;
        // Nenhum nome tem menos de uns 6 px.
        let first = ((TICK_GAP + 6.) / band).ceil().max(1.) as usize;
        let mut every = first;
        loop {
            let ticks: Vec<_> = (0..count)
                .step_by(every)
                .map(|ix| (Tick::Category(ix), (ix as f32 + 0.5) * band))
                .collect();
            let labels = labels_below(&ticks, TICK_GAP, plot, |tick| self.text(tick), look, window);
            if let Some(labels) = labels {
                return labels;
            }
            every += every.div_ceil(4);
        }
    }

    /// Os eixos das barras deitadas: os nomes à esquerda, os valores embaixo.
    fn sideways_axes(&self, look: &Look, window: &Window) -> (Axes, ValueAxis) {
        let room = f32::from(look.size.width) * 0.4;
        let count = self.categories.len();
        let height = f32::from(plot_area(0., 0., look).size.height);
        let band = height / count as f32;
        let every = (LINE_HEIGHT / band).ceil().max(1.) as usize;
        let names: Vec<_> = (0..count)
            .step_by(every)
            .map(|ix| {
                let text = self.categories[ix].clone();
                let line = look.shape_in(&text, room, window);
                (ix, text, line)
            })
            .collect();
        let wide = names
            .iter()
            .map(|(_, _, line)| f32::from(line.width()))
            .fold(0., f32::max)
            .ceil();
        let plot = plot_area(wide + TICK_MARGIN, EDGE, look);
        let mut labels: Vec<Label> = names
            .into_iter()
            .map(|(ix, text, line)| Label {
                at: point(
                    px(wide) - line.width(),
                    plot.top() + px((ix as f32 + 0.5) * band - LINE_HEIGHT / 2.),
                ),
                text,
                line,
            })
            .collect();
        // Os valores que cabem lado a lado.
        let width = f32::from(plot.size.width);
        let mut length = width / 1.5;
        let (axis, below) = loop {
            let axis = self.values.axis(length);
            let ticks: Vec<_> = axis
                .ticks
                .iter()
                .map(|value| (Tick::Value(*value), axis.at(*value) * width))
                .collect();
            let below = labels_below(&ticks, TICK_GAP, plot, |tick| self.text(tick), look, window);
            if below.is_some() || length < 44. {
                break (axis, below.unwrap_or_default());
            }
            length /= 1.5;
        };
        labels.extend(below);
        let grid = axis
            .ticks
            .iter()
            .map(|value| plot.left() + plot.size.width * axis.at(*value))
            .collect();
        let axes = Axes {
            plot,
            labels,
            grid,
            vertical_grid: true,
        };
        (axes, axis)
    }
}

// ------------------------------------------------------------------ desenho

struct Bar {
    category: usize,
    series: usize,
    /// A partir do canto do gráfico.
    bounds: Bounds<Pixels>,
    /// A ponta de fora da pilha, com os cantos redondos.
    end: bool,
    /// Do outro lado do zero.
    negative: bool,
}

struct BarMarks {
    /// Em ordem de categoria.
    bars: Vec<Bar>,
    /// Onde fica o zero.
    zero: Pixels,
}

impl BarMarks {
    fn of(&self, category: usize) -> &[Bar] {
        let from = self.bars.partition_point(|bar| bar.category < category);
        let to = self.bars.partition_point(|bar| bar.category <= category);
        &self.bars[from..to]
    }

    fn series_at(&self, category: usize, at: Point<Pixels>) -> Option<usize> {
        self.of(category)
            .iter()
            .find(|bar| bar.bounds.contains(&at))
            .map(|bar| bar.series)
    }
}

impl BarPlot {
    /// A faixa da categoria, a partir do canto do gráfico.
    fn band(&self, axes: &Axes, category: usize) -> Bounds<Pixels> {
        let plot = axes.plot;
        let count = self.categories.len() as f32;
        if self.options.horizontal {
            let band = plot.size.height / count;
            Bounds::new(
                point(plot.left(), plot.top() + band * category as f32),
                size(plot.size.width, band),
            )
        } else {
            let band = plot.size.width / count;
            Bounds::new(
                point(plot.left() + band * category as f32, plot.top()),
                size(band, plot.size.height),
            )
        }
    }

    fn bars(&self, axes: &Axes, axis: &ValueAxis, look: &Look) -> BarMarks {
        let plot = axes.plot;
        let horizontal = self.options.horizontal;
        // `along`: ao longo das categorias; `reach`: ao longo dos valores.
        let (start, length) = if horizontal {
            (f32::from(plot.left()), f32::from(plot.size.width))
        } else {
            (f32::from(plot.bottom()), -f32::from(plot.size.height))
        };
        let reach = |value: f64| look.snap(start + axis.at(value).clamp(0., 1.) * length);
        let rect = |along: f32, thick: f32, from: f32, to: f32| {
            let (low, high) = (from.min(to), from.max(to));
            if horizontal {
                Bounds::new(point(px(low), px(along)), size(px(high - low), px(thick)))
            } else {
                Bounds::new(point(px(along), px(low)), size(px(thick), px(high - low)))
            }
        };
        let shown: Vec<usize> = (0..self.series.len())
            .filter(|ix| !self.hidden[*ix])
            .collect();
        let lanes = if self.options.stacked {
            1
        } else {
            shown.len().max(1)
        };
        let mut bars = Vec::new();
        for category in 0..self.categories.len() {
            let band = self.band(axes, category);
            let (at, wide) = if horizontal {
                (f32::from(band.top()), f32::from(band.size.height))
            } else {
                (f32::from(band.left()), f32::from(band.size.width))
            };
            // Barras muito finas encostam: o vão comeria a barra.
            let gap = if wide * FILL / lanes as f32 > 2. * GAP {
                GAP
            } else {
                0.
            };
            let thick = ((wide * FILL - gap * (lanes - 1) as f32) / lanes as f32).min(MAX_BAR);
            let thick = look.snap(thick).max(1. / look.scale);
            let group = thick * lanes as f32 + gap * (lanes - 1) as f32;
            let first = look.snap(at + (wide - group) / 2.);
            // O fim de cada lado da pilha.
            let (mut above, mut below) = (0., 0.);
            let from_bar = bars.len();
            for (series, value) in self.values_of(category).filter(|(_, value)| *value != 0.) {
                let negative = value < 0.;
                let (from, to, lane) = if self.options.stacked {
                    let side: &mut f64 = if negative { &mut below } else { &mut above };
                    let from = *side;
                    *side += value;
                    (from, *side, 0)
                } else {
                    let lane = shown.iter().position(|ix| *ix == series).unwrap_or(0);
                    (0., value, lane)
                };
                bars.push(Bar {
                    category,
                    series,
                    bounds: rect(
                        first + (thick + gap) * lane as f32,
                        thick,
                        reach(from),
                        reach(to),
                    ),
                    end: true,
                    negative,
                });
            }
            if self.options.stacked {
                // Só a última de cada lado é a ponta; as outras deixam o vão.
                for negative in [false, true] {
                    let mut side: Vec<_> = bars[from_bar..]
                        .iter_mut()
                        .filter(|bar| bar.negative == negative)
                        // Fora do fim fixado, não aparece.
                        .filter(|bar| {
                            let size = bar.bounds.size;
                            let long = if horizontal { size.width } else { size.height };
                            long > px(0.)
                        })
                        .collect();
                    side.pop();
                    for bar in side {
                        bar.end = false;
                        cut_gap(&mut bar.bounds, horizontal, negative);
                    }
                }
            }
        }
        BarMarks {
            bars,
            zero: px(reach(0.)),
        }
    }
}

/// Tira o vão do lado de fora de uma parte da pilha.
fn cut_gap(bounds: &mut Bounds<Pixels>, horizontal: bool, negative: bool) {
    let gap = px(GAP);
    let length = if horizontal {
        &mut bounds.size.width
    } else {
        &mut bounds.size.height
    };
    // Uma parte menor que isto sumiria.
    if *length < px(2. * GAP) {
        return;
    }
    *length -= gap;
    if horizontal && negative {
        bounds.origin.x += gap;
    } else if !horizontal && !negative {
        bounds.origin.y += gap;
    }
}

impl Plot for BarPlot {
    type Marks = BarMarks;

    fn len(&self) -> usize {
        if self.empty { 0 } else { self.categories.len() }
    }

    fn sideways(&self) -> bool {
        self.options.horizontal
    }

    fn text(&self, tick: Tick) -> SharedString {
        match tick {
            Tick::Category(ix) => self.categories[ix].clone(),
            Tick::Value(value) | Tick::Number(value) | Tick::Date(value, _) => {
                (self.format.borrow().value)(value)
            }
        }
    }

    fn measure(&self, look: &Look, window: &Window) -> (Axes, BarMarks) {
        if self.empty {
            let marks = BarMarks {
                bars: Vec::new(),
                zero: px(0.),
            };
            return (empty_axes(look), marks);
        }
        let (axes, axis) = if self.options.horizontal {
            self.sideways_axes(look, window)
        } else {
            let height = f32::from(plot_area(0., 0., look).size.height);
            let axis = self.values.axis(height);
            let mut axes = value_axis_left(&axis, |tick| self.text(tick), look, window);
            let below = self.names_below(axes.plot, look, window);
            axes.labels.extend(below);
            (axes, axis)
        };
        let marks = self.bars(&axes, &axis, look);
        (axes, marks)
    }

    fn locate(&self, scene: &Scene<BarMarks>, at: Point<Pixels>) -> Option<usize> {
        let plot = scene.axes.plot;
        let part = if self.options.horizontal {
            (at.y - plot.top()) / plot.size.height
        } else {
            (at.x - plot.left()) / plot.size.width
        };
        let inside = !self.empty && (0. ..1.).contains(&part);
        inside.then(|| {
            let count = self.categories.len();
            ((part * count as f32) as usize).min(count - 1)
        })
    }

    fn readout(&self, ix: usize) -> Readout {
        let format = self.format.borrow();
        let rows: Vec<_> = self
            .values_of(ix)
            .map(|(series, value)| ReadoutRow {
                series,
                color: self.series[series].color,
                name: self.series[series].name.clone(),
                value: (format.value)(value),
                held: false,
            })
            .collect();
        let total = (self.options.stacked && rows.len() > 1).then(|| {
            let sum = self.values_of(ix).map(|(_, value)| value).sum();
            (format.total.clone(), (format.value)(sum))
        });
        Readout {
            title: Some(self.categories[ix].clone()),
            rows,
            total,
        }
    }

    fn anchor(&self, scene: &Scene<BarMarks>, ix: usize) -> (Point<Pixels>, f32) {
        let band = self.band(&scene.axes, ix);
        let ends = scene.marks.of(ix).iter().map(|bar| bar.bounds);
        if self.options.horizontal {
            // Depois da barra mais comprida.
            let x = ends
                .map(|bar| bar.right())
                .fold(scene.marks.zero, Pixels::max);
            (point(x, band.center().y), TIP_GAP)
        } else {
            let top = ends
                .map(|bar| bar.top())
                .fold(scene.marks.zero, Pixels::min);
            let half = (f32::from(band.size.width) / 2.).min(MAX_BAR);
            (point(band.center().x, top), half + TIP_GAP / 2.)
        }
    }

    fn along(&self, scene: &Scene<BarMarks>, ix: usize) -> f32 {
        let band = self.band(&scene.axes, ix).origin;
        f32::from(if self.options.horizontal {
            band.y
        } else {
            band.x
        })
    }

    fn paint_under(&self, scene: &Scene<BarMarks>, spot: &Spot, window: &mut Window) {
        let mut band = self.band(&scene.axes, spot.ix);
        if self.options.horizontal {
            band.origin.y = px(spot.along);
        } else {
            band.origin.x = px(spot.along);
        }
        let color = crate::theme::with_alpha(scene.look.theme.accent, spot.opacity);
        window.paint_quad(fill(band + scene.origin, color).corner_radii(px(RADIUS)));
    }

    fn paint(&self, scene: &Scene<BarMarks>, intro: f32, window: &mut Window) {
        let Scene {
            look,
            axes,
            marks,
            origin,
        } = scene;
        let theme = &look.theme;
        axes.paint_grid(*origin, theme, window);
        for bar in &marks.bars {
            let mut bounds = bar.bounds;
            if intro < 1. {
                // Tudo cresce a partir do zero.
                let grow = |at: Pixels| marks.zero + (at - marks.zero) * intro;
                if self.options.horizontal {
                    let (left, right) = (grow(bounds.left()), grow(bounds.right()));
                    bounds.origin.x = left;
                    bounds.size.width = right - left;
                } else {
                    let (top, bottom) = (grow(bounds.top()), grow(bounds.bottom()));
                    bounds.origin.y = top;
                    bounds.size.height = bottom - top;
                }
            }
            let (across, long) = if self.options.horizontal {
                (bounds.size.height, bounds.size.width)
            } else {
                (bounds.size.width, bounds.size.height)
            };
            let round = px(RADIUS).min(across / 2.).min(long);
            let mut corners = Corners::default();
            if bar.end {
                match (self.options.horizontal, bar.negative) {
                    (false, false) => (corners.top_left, corners.top_right) = (round, round),
                    (false, true) => (corners.bottom_left, corners.bottom_right) = (round, round),
                    (true, false) => (corners.top_right, corners.bottom_right) = (round, round),
                    (true, true) => (corners.top_left, corners.bottom_left) = (round, round),
                }
            }
            let color = series_color(theme, bar.series, self.series[bar.series].color);
            window.paint_quad(fill(bounds + *origin, color).corner_radii(corners));
        }
    }
}
