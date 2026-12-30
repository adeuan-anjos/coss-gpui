//! O calendário de atividade: um ano, uma coluna por semana e uma linha por dia
//! da semana, com a cor mais cheia nos dias de mais movimento.

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;

use super::{
    Axes, ChartDate, ChartState, Common, LINE_HEIGHT, Label, Look, Plot, Readout, Scene, Shell,
    Spot, Step, Tick, stored,
};
use crate::kit::{
    AnyElement, App, AvailableSpace, BorderStyle, Bounds, Element, ElementId, GlobalElementId,
    Hsla, InspectorElementId, IntoElement, LayoutId, ParentElement as _, Pixels, Point, RenderOnce,
    ScrollHandle, ShapedLine, SharedString, Size, Style, Styled as _, TextAlign, Window, canvas,
    div, fill, outline, point, prelude::FluentBuilder as _, px, relative, size,
};
use crate::scroll_area::{GUTTER, ScrollArea};
use crate::style::on_pixels;
use crate::theme::{ActiveTheme as _, Theme, with_alpha};

/// O menor quadradinho: daí para baixo, o calendário rola.
const MIN_CELL: f32 = 8.;
/// O da legenda.
const KEY: f32 = 10.;
const GAP: f32 = 3.;
/// A linha dos meses, com a folga até os dias.
const MONTHS: f32 = LINE_HEIGHT + 4.;
/// Um nome de dia maior que isto é cortado, para sobrar lugar para o ano.
const DAY_NAME: f32 = 80.;
/// Dos nomes dos dias aos quadradinhos.
const DAYS_GAP: f32 = 8.;
/// O menor vão entre dois nomes de meses.
const NAME_GAP: f32 = 6.;
/// Do dia à dica.
const TIP_GAP: f32 = 6.;
/// O anel do foco passa isto da borda: a área que rola não pode cortá-lo.
const RING: f32 = 3.;
/// Quanto da cor cada nível tem, do segundo ao último.
const LEVELS: [f32; 4] = [0.3, 0.52, 0.76, 1.];

type TipText = Rc<dyn Fn(ChartDate, u32) -> SharedString>;
type DayHandler = Rc<dyn Fn(ChartDate, u32, &mut Window, &mut App)>;

/// Um ano de atividade, um quadradinho por dia.
///
/// Ele enche a largura do pai e escolhe a altura; onde os dias ficariam menores
/// que 8 px, rola para os lados. Todos os textos vêm do app.
///
/// ```ignore
/// ActivityCalendar::new("games", 2026, days) // Arc<[(ChartDate, u32)]>
///     .months(["Jan", "Feb", /* … */ "Dec"])
///     .weekdays(["Sun", "Mon", /* … */ "Sat"])
///     .legend("Less", "More")
///     .tooltip(|date, count| format!("{count} games on {}/{}", date.month, date.day))
///     .on_click(|date, count, window, cx| open_day(date, cx))
/// ```
#[derive(IntoElement)]
pub struct ActivityCalendar {
    common: Common,
    year: i32,
    days: Arc<[(ChartDate, u32)]>,
    months: Vec<SharedString>,
    weekdays: Vec<SharedString>,
    monday_first: bool,
    legend: Option<(SharedString, SharedString)>,
    color: Option<Hsla>,
    cuts: Option<[u32; 4]>,
    tip: Option<TipText>,
    on_click: Option<DayHandler>,
}

impl ActivityCalendar {
    /// O ano e a quantidade de cada dia, em qualquer ordem. O mesmo dia duas
    /// vezes soma; um dia de outro ano, ou que não existe, não conta. A hora da
    /// data não importa.
    pub fn new(
        id: impl Into<ElementId>,
        year: i32,
        days: impl Into<Arc<[(ChartDate, u32)]>>,
    ) -> Self {
        Self {
            common: Common::new(id.into()),
            // Longe do que as contas de data aguentam.
            year: year.clamp(-100_000, 100_000),
            days: days.into(),
            months: Vec::new(),
            weekdays: Vec::new(),
            monday_first: false,
            legend: None,
            color: None,
            cuts: None,
            tip: None,
            on_click: None,
        }
    }

    /// O nome do calendário para o leitor de tela.
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.common.label = Some(label.into());
        self
    }

    /// Os nomes dos meses, a partir de janeiro. Um que encostaria no anterior não
    /// aparece. Sem eles, a linha dos meses some.
    pub fn months<T: Into<SharedString>>(mut self, names: impl IntoIterator<Item = T>) -> Self {
        self.months = names.into_iter().take(12).map(Into::into).collect();
        self
    }

    /// Os nomes dos dias da semana, **a partir de domingo**, também com
    /// [`Self::monday_first`]. Aparecem os da segunda, da quarta e da sexta
    /// linha. Sem eles, a coluna some.
    pub fn weekdays<T: Into<SharedString>>(mut self, names: impl IntoIterator<Item = T>) -> Self {
        self.weekdays = names.into_iter().take(7).map(Into::into).collect();
        self
    }

    /// A semana começa na segunda, e não no domingo.
    pub fn monday_first(mut self, monday_first: bool) -> Self {
        self.monday_first = monday_first;
        self
    }

    /// A legenda embaixo, com o texto de cada ponta ("Less", "More"). Sem isto,
    /// não há legenda.
    pub fn legend(mut self, less: impl Into<SharedString>, more: impl Into<SharedString>) -> Self {
        self.legend = Some((less.into(), more.into()));
        self
    }

    /// A cor do nível mais cheio (padrão, a primeira das séries do tema); os
    /// outros são ela mais clara.
    pub fn color(mut self, color: impl Into<Hsla>) -> Self {
        self.color = Some(color.into());
        self
    }

    /// A partir de quanto começa cada um dos quatro níveis com cor. Abaixo do
    /// primeiro corte, e em zero, o dia fica vazio. Sem isto, cada nível é um
    /// quarto do maior dia do ano.
    pub fn cuts(mut self, cuts: [u32; 4]) -> Self {
        self.cuts = Some(cuts);
        self
    }

    /// A dica de um dia, que é também o que o leitor de tela ouve. Sem isto, a
    /// data e o número ("2026-03-05: 4").
    pub fn tooltip<T: Into<SharedString>>(
        mut self,
        text: impl Fn(ChartDate, u32) -> T + 'static,
    ) -> Self {
        self.tip = Some(Rc::new(move |date, count| text(date, count).into()));
        self
    }

    /// Um clique num dia, ou Enter no dia atual. Os dias sem nada também contam.
    pub fn on_click(
        mut self,
        handler: impl Fn(ChartDate, u32, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }

    /// O fundo onde o calendário está (padrão `--background`).
    pub fn surface(mut self, surface: Hsla) -> Self {
        self.common.surface = Some(surface);
        self
    }
}

impl RenderOnce for ActivityCalendar {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let id = self.common.id.clone();
        let state = ChartState::of(&id, window, cx);
        let scroll = window
            .use_keyed_state((id.clone(), "activity-scroll"), cx, |_, _| {
                ScrollHandle::new()
            })
            .read(cx)
            .clone();
        let color = self.color.unwrap_or(theme.series[0]);
        let options = Options {
            year: self.year,
            monday_first: self.monday_first,
            color,
            cuts: self.cuts,
        };
        let (store, plot) = stored(
            &id,
            |plot: &ActivityPlot| {
                plot.options == options
                    && plot.months == self.months
                    && (Arc::ptr_eq(&plot.days, &self.days) || plot.days == self.days)
            },
            || {
                ActivityPlot::new(
                    options,
                    self.days.clone(),
                    self.months.clone(),
                    scroll.clone(),
                )
            },
            window,
            cx,
        );
        *plot.tip.borrow_mut() = self.tip.take();
        let on_click = self.on_click.take().map(|on_click| {
            let plot = plot.clone();
            Rc::new(
                move |ix, _: Option<Point<Pixels>>, window: &mut Window, cx: &mut App| {
                    on_click(plot.date(ix), plot.counts[ix], window, cx);
                },
            ) as super::StopHandler
        });

        let surface = self.common.surface.unwrap_or(theme.background);
        let look = Look::new(Size::default(), theme, window);
        let names = day_names(&self.weekdays, self.monday_first, &look, window);
        let side = names
            .iter()
            .map(|(_, line)| f32::from(line.width()).ceil() + DAYS_GAP)
            .fold(0., f32::max);
        let (columns, top) = (plot.columns(), plot.top());
        let common = self.common;
        let fit = Fit {
            natural: side + (MIN_CELL + GAP) * columns as f32 - GAP,
            height: Rc::new(move |width, scale| {
                let (grid, scrolls) = Grid::fitting(width - side, columns, scale);
                top + grid.height() + if scrolls { GUTTER } else { 0. }
            }),
            build: Some(Box::new(move |width, window, cx| {
                let (grid, scrolls) = Grid::fitting(width - side, columns, window.scale_factor());
                let height = top + grid.height();
                let content = Shell {
                    common: Common {
                        height: Some(height),
                        ..common
                    },
                    state,
                    store,
                    plot,
                    keys: Vec::new(),
                    on_click,
                    center: None,
                }
                .render(window, cx);
                let content = div().w(px(grid.width())).flex_shrink_0().child(content);
                div()
                    .relative()
                    .size_full()
                    .flex()
                    // Os nomes dos dias ficam parados, fora da área que rola.
                    .child(day_column(names, side, top, grid))
                    .map(|this| match scrolls {
                        false => this.child(content),
                        true => this.child(
                            ScrollArea::new((id, "scroll"))
                                .track_scroll(&scroll)
                                .surface(surface)
                                .scroll_fade(true)
                                .content_padding(RING)
                                .absolute()
                                .top(px(-RING))
                                .left(px(side - RING))
                                .w(px(width - side + RING * 2.))
                                .h(px(height + GUTTER + RING * 2.))
                                .child(content),
                        ),
                    })
                    .into_any_element()
            })),
        };
        div()
            .flex()
            .flex_col()
            .w_full()
            .gap(px(8.))
            .child(fit)
            .children(
                self.legend
                    .map(|ends| legend(ends, options.levels(surface, &theme), &theme)),
            )
    }
}

/// Os nomes da segunda, da quarta e da sexta linha.
fn day_names(
    names: &[SharedString],
    monday_first: bool,
    look: &Look,
    window: &Window,
) -> Vec<(usize, ShapedLine)> {
    [1, 3, 5]
        .into_iter()
        .filter_map(|row| {
            let name = names.get((row + usize::from(monday_first)) % 7)?;
            (!name.is_empty()).then(|| (row, look.shape_in(name, DAY_NAME, window)))
        })
        .collect()
}

/// A coluna dos nomes dos dias, cada um no meio da linha dele.
fn day_column(
    names: Vec<(usize, ShapedLine)>,
    width: f32,
    top: f32,
    grid: Grid,
) -> impl IntoElement {
    canvas(
        |_, _, _| {},
        move |bounds, _, window, cx| {
            for (row, line) in &names {
                let middle = top + grid.row(*row) + grid.cell() / 2.;
                let at = bounds.origin + point(px(0.), px(middle - LINE_HEIGHT / 2.));
                // Sem a fonte não há o que pintar.
                let _ = line.paint(at, px(LINE_HEIGHT), TextAlign::Left, None, window, cx);
            }
        },
    )
    .h_full()
    .w(px(width))
    .flex_shrink_0()
}

/// "Menos", os cinco níveis, "Mais".
fn legend(
    (less, more): (SharedString, SharedString),
    levels: [Hsla; 5],
    theme: &Theme,
) -> impl IntoElement {
    let step = KEY + GAP;
    div()
        .flex()
        .items_center()
        .justify_end()
        .gap(px(6.))
        .text_size(px(super::TEXT))
        .line_height(px(LINE_HEIGHT))
        .text_color(theme.muted_foreground)
        .child(less)
        .child(
            canvas(
                |_, _, _| {},
                move |bounds, _, window, _| {
                    let scale = window.scale_factor();
                    for (ix, color) in levels.into_iter().enumerate() {
                        let at = bounds.origin + point(px(step * ix as f32), px(0.));
                        let cell = Bounds::new(at, size(px(KEY), px(KEY)));
                        paint_cell(window, on_pixels(cell, scale), color);
                    }
                },
            )
            .flex_shrink_0()
            .w(px(step * 5. - GAP))
            .h(px(KEY)),
        )
        .child(more)
}

/// Um dia, com os cantos na proporção do tamanho.
fn paint_cell(window: &mut Window, cell: Bounds<Pixels>, color: Hsla) {
    window.paint_quad(fill(cell, color).corner_radii(corner(cell)));
}

fn corner(cell: Bounds<Pixels>) -> Pixels {
    (cell.size.height * 0.2).clamp(px(2.), px(4.))
}

// ------------------------------------------------------------------ medidas

/// Onde fica cada coluna e cada linha, em pixels do monitor. O vão é sempre o
/// mesmo; o que sobra da divisão da largura vai para os quadradinhos, um pixel
/// em alguns: num vão de 3 px ele se notaria.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Grid {
    scale: f32,
    columns: usize,
    wide: f32,
    gap: f32,
}

impl Grid {
    fn new(width: f32, columns: usize, scale: f32) -> Self {
        Self {
            scale,
            columns,
            // A folga é o erro de ir e voltar da escala.
            wide: (width * scale + 0.01).floor(),
            gap: (GAP * scale).round(),
        }
    }

    /// O calendário em `width`, e se ele é maior que isso e rola.
    fn fitting(width: f32, columns: usize, scale: f32) -> (Self, bool) {
        let cell = (MIN_CELL * scale).round();
        let gap = (GAP * scale).round();
        let least = ((cell + gap) * columns as f32 - gap) / scale;
        if width < least {
            (Self::new(least, columns, scale), true)
        } else {
            (Self::new(width, columns, scale), false)
        }
    }

    fn width(&self) -> f32 {
        self.wide / self.scale
    }

    /// De uma coluna à outra, em média.
    fn pitch(&self) -> f32 {
        (self.wide + self.gap) / self.columns as f32
    }

    /// Onde a coluna começa e acaba.
    fn column(&self, ix: usize) -> (f32, f32) {
        let edge = |ix: usize| (self.pitch() * ix as f32).round();
        (
            edge(ix) / self.scale,
            (edge(ix + 1) - self.gap) / self.scale,
        )
    }

    /// A altura de um dia.
    fn cell(&self) -> f32 {
        (self.pitch().round() - self.gap) / self.scale
    }

    fn row(&self, ix: usize) -> f32 {
        self.pitch().round() * ix as f32 / self.scale
    }

    fn height(&self) -> f32 {
        self.row(6) + self.cell()
    }

    /// A coluna e a linha em `at`; metade do vão conta para cada lado, para o
    /// destaque não piscar entre dois dias.
    fn at(&self, x: f32, y: f32) -> Option<(usize, usize)> {
        let half = self.gap / 2.;
        let column = ((x * self.scale + half) / self.pitch()).floor();
        let row = ((y * self.scale + half) / self.pitch().round()).floor();
        let inside = column >= 0. && row >= 0. && column < self.columns as f32 && row < 7.;
        inside.then_some((column as usize, row as usize))
    }
}

/// Um elemento que enche a largura e só então sabe a altura e o que tem dentro.
struct Fit {
    /// A largura num pai que não tem uma.
    natural: f32,
    height: Rc<dyn Fn(f32, f32) -> f32>,
    #[allow(clippy::type_complexity)]
    build: Option<Box<dyn FnOnce(f32, &mut Window, &mut App) -> AnyElement>>,
}

impl Element for Fit {
    type RequestLayoutState = ();
    type PrepaintState = Option<AnyElement>;

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        _: &mut App,
    ) -> (LayoutId, ()) {
        let (height, natural) = (self.height.clone(), self.natural);
        let mut style = Style::default();
        style.size.width = relative(1.).into();
        style.flex_shrink = 0.;
        let layout = window.request_measured_layout(style, move |known, free, window, _| {
            let width = known.width.unwrap_or(match free.width {
                AvailableSpace::Definite(width) => width,
                AvailableSpace::MaxContent => px(natural),
                AvailableSpace::MinContent => px(0.),
            });
            let tall = height(width.into(), window.scale_factor());
            size(width, px(tall))
        });
        (layout, ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) -> Option<AnyElement> {
        let build = self.build.take()?;
        let mut child = build(bounds.size.width.into(), window, cx);
        let space = bounds.size.map(AvailableSpace::Definite);
        child.prepaint_as_root(bounds.origin, space, window, cx);
        Some(child)
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        child: &mut Option<AnyElement>,
        window: &mut Window,
        cx: &mut App,
    ) {
        if let Some(child) = child {
            child.paint(window, cx);
        }
    }
}

// ------------------------------------------------------------------ contas

/// O que muda o desenho, fora os dados e os nomes.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Options {
    year: i32,
    monday_first: bool,
    color: Hsla,
    cuts: Option<[u32; 4]>,
}

impl Options {
    /// As cinco cores, opacas, do vazio ao mais cheio.
    fn levels(&self, surface: Hsla, theme: &Theme) -> [Hsla; 5] {
        let empty = surface.blend(theme.input);
        let [a, b, c, d] = LEVELS.map(|part| surface.blend(with_alpha(self.color, part)));
        [empty, a, b, c, d]
    }
}

const SECONDS: f64 = 86_400.;

fn day_number(date: ChartDate) -> i64 {
    (date.timestamp() / SECONDS).floor() as i64
}

/// O número do dia e a data de volta; `None` para 31 de fevereiro.
fn real_day(date: ChartDate) -> Option<i64> {
    let day = ChartDate::new(date.year, date.month, date.day);
    // Um mês enorme estouraria as contas.
    if !(1..=12).contains(&date.month) || !(1..=31).contains(&date.day) {
        return None;
    }
    let number = day_number(day);
    (ChartDate::from_timestamp(day.timestamp()) == day).then_some(number)
}

/// O nível de `count`, de 0 a 4.
fn level(count: u32, cuts: &[u32; 4]) -> usize {
    if count == 0 {
        return 0;
    }
    cuts.iter().filter(|cut| **cut <= count).count()
}

/// Quatro partes iguais do maior dia.
fn quarters(most: u32) -> [u32; 4] {
    let most = u64::from(most);
    [0, 1, 2, 3].map(|ix| (most * ix / 4 + 1) as u32)
}

struct ActivityPlot {
    options: Options,
    days: Arc<[(ChartDate, u32)]>,
    months: Vec<SharedString>,
    /// Primeiro de janeiro, em dias desde 1970.
    first: i64,
    /// A linha dele.
    lead: usize,
    /// Um por dia do ano.
    counts: Vec<u32>,
    cuts: [u32; 4],
    tip: RefCell<Option<TipText>>,
    scroll: ScrollHandle,
}

impl ActivityPlot {
    fn new(
        options: Options,
        days: Arc<[(ChartDate, u32)]>,
        months: Vec<SharedString>,
        scroll: ScrollHandle,
    ) -> Self {
        let first = day_number(ChartDate::new(options.year, 1, 1));
        let len = day_number(ChartDate::new(options.year + 1, 1, 1)) - first;
        let mut counts = vec![0u32; len as usize];
        for (date, count) in days.iter() {
            if date.year == options.year
                && let Some(day) = real_day(*date)
            {
                let total = &mut counts[(day - first) as usize];
                *total = total.saturating_add(*count);
            }
        }
        // 1970 começou numa quinta.
        let weekday = (first + 4).rem_euclid(7);
        let lead = (weekday - i64::from(options.monday_first)).rem_euclid(7);
        let most = counts.iter().copied().max().unwrap_or(0);
        Self {
            cuts: options.cuts.unwrap_or_else(|| quarters(most)),
            options,
            days,
            months,
            first,
            lead: lead as usize,
            counts,
            tip: RefCell::default(),
            scroll,
        }
    }

    fn columns(&self) -> usize {
        (self.lead + self.counts.len()).div_ceil(7)
    }

    /// Onde começam os dias.
    fn top(&self) -> f32 {
        if self.months.is_empty() { 0. } else { MONTHS }
    }

    fn date(&self, ix: usize) -> ChartDate {
        ChartDate::from_timestamp((self.first + ix as i64) as f64 * SECONDS)
    }

    /// O dia do ano em que o mês (de 1 a 12) começa.
    fn month_start(&self, month: u32) -> usize {
        (day_number(ChartDate::new(self.options.year, month, 1)) - self.first) as usize
    }

    /// O mesmo dia do mês ao lado, ou o último dele.
    fn month_away(&self, ix: usize, next: bool) -> usize {
        let date = self.date(ix);
        let month = match next {
            true if date.month == 12 => return self.counts.len() - 1,
            false if date.month == 1 => return 0,
            true => date.month + 1,
            false => date.month - 1,
        };
        let end = match month {
            12 => self.counts.len(),
            _ => self.month_start(month + 1),
        };
        (self.month_start(month) + date.day as usize - 1).min(end - 1)
    }

    /// O dia `ix`, a partir do canto do calendário.
    fn cell(&self, grid: &Grid, ix: usize) -> Bounds<Pixels> {
        let slot = self.lead + ix;
        let (left, right) = grid.column(slot / 7);
        Bounds::new(
            point(px(left), px(self.top() + grid.row(slot % 7))),
            size(px(right - left), px(grid.cell())),
        )
    }

    /// Cada mês na coluna do primeiro dia dele, se não encosta no anterior.
    fn month_names(&self, grid: &Grid, look: &Look, window: &Window) -> Vec<Label> {
        let mut labels = Vec::new();
        let mut free = 0.;
        for (month, name) in (1..).zip(&self.months) {
            if name.is_empty() {
                continue;
            }
            let line = look.shape_in(name, grid.width(), window);
            let wide = f32::from(line.width());
            let (left, _) = grid.column((self.lead + self.month_start(month)) / 7);
            let left = left.min(grid.width() - wide);
            if left < free {
                continue;
            }
            free = left + wide + NAME_GAP;
            labels.push(Label {
                text: name.clone(),
                line,
                at: point(px(left), px(0.)),
            });
        }
        labels
    }
}

impl Plot for ActivityPlot {
    type Marks = Grid;

    fn len(&self) -> usize {
        self.counts.len()
    }

    fn measure(&self, look: &Look, window: &Window) -> (Axes, Grid) {
        let grid = Grid::new(look.size.width.into(), self.columns(), look.scale);
        let axes = Axes {
            plot: Bounds::new(
                point(px(0.), px(self.top())),
                size(px(grid.width()), px(grid.height())),
            ),
            labels: self.month_names(&grid, look, window),
            grid: Vec::new(),
            vertical_grid: false,
        };
        (axes, grid)
    }

    fn text(&self, _: Tick) -> SharedString {
        SharedString::default()
    }

    fn locate(&self, scene: &Scene<Grid>, at: Point<Pixels>) -> Option<usize> {
        let (column, row) = scene.marks.at(at.x.into(), f32::from(at.y) - self.top())?;
        let ix = (column * 7 + row).checked_sub(self.lead)?;
        (ix < self.counts.len()).then_some(ix)
    }

    fn readout(&self, ix: usize) -> Readout {
        let (date, count) = (self.date(ix), self.counts[ix]);
        let text = match &*self.tip.borrow() {
            Some(tip) => tip(date, count),
            None => {
                let (year, month, day) = (date.year, date.month, date.day);
                format!("{year}-{month:02}-{day:02}: {count}").into()
            }
        };
        Readout {
            title: Some(text),
            rows: Vec::new(),
            total: None,
        }
    }

    fn anchor(&self, scene: &Scene<Grid>, ix: usize) -> (Point<Pixels>, f32) {
        let cell = self.cell(&scene.marks, ix);
        (point(cell.center().x, cell.top()), TIP_GAP)
    }

    fn tip_above(&self, scene: &Scene<Grid>) -> Option<f32> {
        Some(scene.marks.cell())
    }

    fn paint(&self, scene: &Scene<Grid>, intro: f32, window: &mut Window) {
        let theme = &scene.look.theme;
        let levels = self.options.levels(theme.background, theme);
        // Os dias cheios aparecem por cima dos vazios.
        let levels = levels.map(|color| levels[0].blend(with_alpha(color, intro)));
        let origin = scene.origin.map(|at| px(scene.look.snap(at.into())));
        for (ix, count) in self.counts.iter().enumerate() {
            let cell = self.cell(&scene.marks, ix) + origin;
            paint_cell(window, cell, levels[level(*count, &self.cuts)]);
        }
    }

    fn paint_over(&self, scene: &Scene<Grid>, spot: Option<&Spot>, _: &[f32], window: &mut Window) {
        let Some(spot) = spot else { return };
        let origin = scene.origin.map(|at| px(scene.look.snap(at.into())));
        let cell = self.cell(&scene.marks, spot.ix) + origin;
        let line = scene.look.snap(1.);
        let color = with_alpha(scene.look.theme.foreground, spot.opacity);
        window.paint_quad(
            outline(cell, color, BorderStyle::Solid)
                .corner_radii(corner(cell))
                .border_widths(px(line)),
        );
    }

    /// Para os lados, uma semana; para cima e para baixo, um dia; com a página,
    /// um mês. No fim do ano, fica onde está.
    fn go(&self, at: Option<usize>, step: Step) -> Option<usize> {
        let last = self.counts.len() - 1;
        let Some(at) = at else {
            let back = matches!(
                step,
                Step::Previous | Step::Up | Step::PagePrevious | Step::Last
            );
            return Some(if back { last } else { 0 });
        };
        Some(match step {
            Step::Next => Some(at + 7).filter(|to| *to <= last).unwrap_or(at),
            Step::Previous => at.checked_sub(7).unwrap_or(at),
            Step::Down => (at + 1).min(last),
            Step::Up => at.saturating_sub(1),
            Step::PageNext => self.month_away(at, true),
            Step::PagePrevious => self.month_away(at, false),
            Step::First => 0,
            Step::Last => last,
        })
    }

    fn reveal(&self, scene: &Scene<Grid>, ix: usize) {
        // Sem nada para rolar, a área nem existe.
        if self.scroll.max_offset().x <= px(0.) {
            return;
        }
        let cell = self.cell(&scene.marks, ix);
        let view = self.scroll.bounds().size.width;
        let mut offset = self.scroll.offset();
        // O conteúdo começa depois da folga do anel, dos dois lados.
        offset.x = offset
            .x
            .max(-cell.left())
            .min(view - px(RING * 2.) - cell.right());
        let offset_x = offset.x.max(-self.scroll.max_offset().x).min(px(0.));
        offset.x = offset_x;
        self.scroll.set_offset(offset);
    }
}
