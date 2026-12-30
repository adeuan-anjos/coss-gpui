//! O gráfico de pizza, ou de rosca.

use std::cell::RefCell;
use std::f32::consts::TAU;

use super::scale::usable;
use super::{
    Axes, ChartState, Common, Key, Look, Plot, Readout, ReadoutRow, Scene, Shell, Spot, Tick,
    ValueFormat, common_options, series_color, stored,
};
use crate::kit::{
    AnyElement, App, Bounds, ElementId, Hsla, IntoElement, PathBuilder, Pixels, Point, RenderOnce,
    SharedString, Window, point, px,
};

/// Quanto a fatia apontada cresce.
const GROW: f32 = 4.;
/// O vão entre duas fatias.
const GAP: f32 = 2.;
/// O furo da rosca, em partes do raio.
const HOLE: f32 = 0.62;

/// Uma fatia: um nome e um valor.
#[derive(Clone, Debug)]
pub struct PieSlice {
    name: SharedString,
    value: f64,
    color: Option<Hsla>,
}

impl PieSlice {
    /// O nome é a identidade da fatia: não o repita no mesmo gráfico.
    /// Só um valor maior que zero tem fatia.
    pub fn new(name: impl Into<SharedString>, value: f64) -> Self {
        Self {
            name: name.into(),
            value,
            color: None,
        }
    }

    /// A cor da fatia, no lugar da do tema ([`crate::Theme::series`]).
    pub fn color(mut self, color: Hsla) -> Self {
        self.color = Some(color);
        self
    }

    fn same(&self, other: &Self) -> bool {
        self.name == other.name
            && self.color == other.color
            && self.value.to_bits() == other.value.to_bits()
    }
}

/// Gráfico de pizza: as partes de um todo, no sentido do relógio a partir do
/// alto. Para comparar valores próximos, um [`crate::BarChart`] diz mais.
///
/// ```ignore
/// PieChart::new("storage")
///     .accessibility_label("Storage")
///     .slice(PieSlice::new("Photos", 48.))
///     .slice(PieSlice::new("Documents", 22.))
///     .donut(true);
/// ```
#[derive(IntoElement)]
pub struct PieChart {
    common: Common,
    slices: Vec<PieSlice>,
    donut: bool,
    center: Option<AnyElement>,
}

impl PieChart {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            common: Common::new(id.into()),
            slices: Vec::new(),
            donut: false,
            center: None,
        }
    }

    common_options!();

    pub fn slice(mut self, slice: PieSlice) -> Self {
        self.slices.push(slice);
        self
    }

    /// Com um furo no meio.
    pub fn donut(mut self, donut: bool) -> Self {
        self.donut = donut;
        self
    }

    /// O que vai no furo da rosca, como o total.
    pub fn center(mut self, center: impl IntoElement) -> Self {
        self.center = Some(center.into_any_element());
        self
    }
}

impl RenderOnce for PieChart {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = ChartState::of(&self.common.id, window, cx);
        let hidden: Vec<bool> = {
            let off = &state.read(cx).hidden;
            self.slices.iter().map(|s| off.contains(&s.name)).collect()
        };
        let keys = self
            .slices
            .iter()
            .map(|slice| Key {
                name: slice.name.clone(),
                color: slice.color,
            })
            .collect();
        let format = self.common.format_value.clone();
        let (slices, donut) = (self.slices, self.donut);
        let (store, plot) = stored(
            &self.common.id,
            |plot: &PiePlot| {
                plot.donut == donut
                    && plot.hidden == hidden
                    && plot.slices.len() == slices.len()
                    && plot.slices.iter().zip(&slices).all(|(a, b)| a.same(b))
            },
            || PiePlot::new(slices.clone(), hidden.clone(), donut, format.clone()),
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
            center: self.center.filter(|_| donut),
        }
        .render(window, cx)
    }
}

struct PiePlot {
    slices: Vec<PieSlice>,
    hidden: Vec<bool>,
    donut: bool,
    format: RefCell<ValueFormat>,
    /// A fatia e a parte da volta em que ela começa e acaba.
    parts: Vec<(usize, f32, f32)>,
    total: f64,
}

impl PiePlot {
    fn new(slices: Vec<PieSlice>, hidden: Vec<bool>, donut: bool, format: ValueFormat) -> Self {
        let shown = || {
            slices
                .iter()
                .enumerate()
                .filter(|(ix, slice)| !hidden[*ix] && usable(slice.value) && slice.value > 0.)
                .map(|(ix, slice)| (ix, slice.value))
        };
        let total: f64 = shown().map(|(_, value)| value).sum();
        let mut passed = 0.;
        let parts = shown()
            .map(|(ix, value)| {
                let from = passed / total;
                passed += value;
                (ix, from as f32, (passed / total) as f32)
            })
            .collect();
        Self {
            slices,
            hidden,
            donut,
            format: RefCell::new(format),
            parts,
            total,
        }
    }
}

/// O círculo, a partir do canto do gráfico.
struct Circle {
    center: Point<Pixels>,
    outer: f32,
    inner: f32,
}

impl Circle {
    /// `turn`: em partes da volta, a partir do alto.
    fn at(&self, turn: f32, radius: f32) -> Point<Pixels> {
        let (sin, cos) = (turn * TAU).sin_cos();
        self.center + point(px(sin * radius), px(-cos * radius))
    }
}

impl Plot for PiePlot {
    type Marks = Circle;

    fn len(&self) -> usize {
        self.parts.len()
    }

    fn tip_outside(&self) -> bool {
        true
    }

    fn text(&self, _: Tick) -> SharedString {
        SharedString::default()
    }

    fn measure(&self, look: &Look, _: &Window) -> (Axes, Circle) {
        let plot = Bounds::new(Point::default(), look.size);
        let side = f32::from(look.size.width.min(look.size.height));
        let outer = (side / 2. - GROW).max(1.);
        let circle = Circle {
            center: plot.center(),
            outer,
            inner: if self.donut { outer * HOLE } else { 0. },
        };
        let axes = Axes {
            plot,
            labels: Vec::new(),
            grid: Vec::new(),
            vertical_grid: false,
        };
        (axes, circle)
    }

    fn locate(&self, scene: &Scene<Circle>, at: Point<Pixels>) -> Option<usize> {
        let circle = &scene.marks;
        let offset = at - circle.center;
        let (x, y) = (f32::from(offset.x), f32::from(offset.y));
        let distance = x.hypot(y);
        if distance > circle.outer + GROW || distance < circle.inner {
            return None;
        }
        let turn = x.atan2(-y).rem_euclid(TAU) / TAU;
        self.parts
            .iter()
            .position(|(_, _, to)| turn < *to)
            // Colado no alto, pela esquerda, a conta arredonda para uma volta.
            .or(self.parts.len().checked_sub(1))
    }

    fn readout(&self, ix: usize) -> Readout {
        let (slice, _, _) = self.parts[ix];
        let slice_ix = slice;
        let slice = &self.slices[slice];
        let share = slice.value / self.total * 100.;
        let share = if share < 1. {
            "<1%".to_string()
        } else {
            format!("{share:.0}%")
        };
        Readout {
            title: None,
            rows: vec![ReadoutRow {
                series: slice_ix,
                color: slice.color,
                name: slice.name.clone(),
                value: format!("{} ({share})", (self.format.borrow())(slice.value)).into(),
                held: false,
            }],
            total: None,
        }
    }

    fn anchor(&self, scene: &Scene<Circle>, ix: usize) -> (Point<Pixels>, f32) {
        let (_, from, to) = self.parts[ix];
        let circle = &scene.marks;
        // Por fora do círculo, do lado da fatia: a dica não cobre o meio.
        let middle = (from + to) / 2.;
        let gap = super::TIP_GAP;
        let side = if middle <= 0.5 { gap } else { -gap };
        (circle.at(middle, circle.outer), side)
    }

    fn growing(&self) -> usize {
        self.parts.len()
    }

    fn paint(&self, scene: &Scene<Circle>, intro: f32, window: &mut Window) {
        let theme = &scene.look.theme;
        let circle = scene.marks.placed(scene.origin);
        if self.parts.is_empty() {
            // Sem dado, o lugar do círculo.
            circle.paint_slice(0., 1., 0., theme.accent, window);
            return;
        }
        for (slice, from, to) in &self.parts {
            let color = series_color(theme, *slice, self.slices[*slice].color);
            circle.paint_slice(from * intro, to * intro, 0., color, window);
        }
        if self.parts.len() > 1 {
            for (_, from, _) in &self.parts {
                circle.paint_gap(from * intro, theme.background, window);
            }
        }
    }

    fn paint_over(
        &self,
        scene: &Scene<Circle>,
        _: Option<&Spot>,
        grown: &[f32],
        window: &mut Window,
    ) {
        let theme = &scene.look.theme;
        let circle = scene.marks.placed(scene.origin);
        for ((slice, from, to), grown) in self.parts.iter().zip(grown) {
            if *grown <= 0. {
                continue;
            }
            let color = series_color(theme, *slice, self.slices[*slice].color);
            circle.paint_slice(*from, *to, GROW * grown, color, window);
            if self.parts.len() > 1 {
                for turn in [*from, *to] {
                    circle.paint_gap(turn, theme.background, window);
                }
            }
        }
    }
}

impl Circle {
    fn placed(&self, origin: Point<Pixels>) -> Self {
        Self {
            center: origin + self.center,
            ..*self
        }
    }

    /// `grow`: quanto a fatia passa do círculo.
    fn paint_slice(&self, from: f32, to: f32, grow: f32, color: Hsla, window: &mut Window) {
        let outer = self.outer + grow;
        // Um arco de volta inteira começa e acaba no mesmo ponto: em dois.
        let middle = (from + to) / 2.;
        let arc = |path: &mut PathBuilder, radius: f32, turns: [f32; 2], sweep| {
            for turn in turns {
                let radii = point(px(radius), px(radius));
                path.arc_to(radii, px(0.), false, sweep, self.at(turn, radius));
            }
        };
        let mut path = PathBuilder::fill();
        path.move_to(self.at(from, outer));
        arc(&mut path, outer, [middle, to], true);
        if self.inner > 0. {
            path.line_to(self.at(to, self.inner));
            arc(&mut path, self.inner, [middle, from], false);
        } else {
            path.line_to(self.center);
        }
        path.close();
        if let Ok(path) = path.build() {
            window.paint_path(path, color);
        }
    }

    /// O vão entre duas fatias.
    fn paint_gap(&self, turn: f32, color: Hsla, window: &mut Window) {
        let mut path = PathBuilder::stroke(px(GAP));
        path.move_to(self.at(turn, (self.inner - 1.).max(0.)));
        path.line_to(self.at(turn, self.outer + GROW + 1.));
        if let Ok(path) = path.build() {
            window.paint_path(path, color);
        }
    }
}
