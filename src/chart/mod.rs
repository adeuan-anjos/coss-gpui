//! Chart — **Não existe no coss ui** (extensão do coss-gpui): gráficos de
//! linha ([`LineChart`]), de barras ([`BarChart`]) e de pizza ([`PieChart`]), e
//! o calendário de atividade ([`ActivityCalendar`]).
//!
//! O coss só tem as cinco cores `--chart-N` no tema, sem componente nenhum.
//! Duas delas são quase a mesma no tema claro, e cada uma muda de matiz do
//! claro para o escuro; as séries usam [`crate::Theme::series`]. A anatomia
//! (grade só na horizontal, eixos sem linha, legenda embaixo no centro, dica
//! com quadradinhos) segue a dos gráficos do shadcn/ui.
//!
//! | Parte | Componente portado |
//! |---|---|
//! | dica | o balão do [`crate::Tooltip`] |
//! | item da legenda | [`Button`] `Ghost`, `Xs` |
//! | grade | a divisória da [`crate::Table`] |
//! | faixa da barra apontada | `bg-accent`, o hover das linhas |
//! | anel de foco | [`crate::style::focus_visible_ring`] |
//!
//! O que é comum fica aqui: eixos, grade, legenda, dica, ponteiro, teclado,
//! leitor de tela e entrada. Cada gráfico é um [`Plot`]: diz as marcas, onde
//! elas ficam e o que a dica mostra.
//!
//! Quanto custa: as contas (ordenar, achar a faixa, juntar as datas) só se
//! refazem quando os dados mudam, e as medidas, quando muda o tamanho. O
//! ponteiro só repinta. Uma linha com mais pontos que pixels é reduzida ao que
//! aparece (o primeiro, o menor, o maior e o último de cada coluna de pixels).
//! O traço pronto fica guardado ([`Layer`]): o ponteiro só pinta o destaque, que
//! desliza até o ponto ([`Glide`]). Parado, nenhum quadro é pedido.

use std::cell::RefCell;
use std::rc::Rc;
use std::time::{Duration, Instant};

mod activity;
mod bar;
mod line;
mod pie;
mod scale;

pub use activity::ActivityCalendar;
pub use bar::{BarChart, BarClick, BarSeries};
pub use line::{ChartCurve, ChartPoint, ChartSeries, LineChart};
pub use pie::{PieChart, PieSlice};
pub use scale::{ChartDate, DateUnit};

use crate::button::{Button, ButtonSize, ButtonVariant};
#[allow(unused_imports)] // só sem o recurso `gpui-anjos`
use crate::engine::prelude::*;
use crate::kit::{
    AnyElement, App, AppContext as _, Bounds, Context, CursorStyle, ElementId, Entity, FocusHandle,
    FontWeight, HitboxBehavior, Hsla, InteractiveElement as _, IntoElement, KeyBinding,
    ParentElement as _, Pixels, Point, Render, Role, ShapedLine, SharedString, Size,
    StatefulInteractiveElement as _, StyleRefinement, Styled as _, TextAlign, TextStyle, Window,
    canvas, div, point, prelude::FluentBuilder as _, px, size,
};
use crate::style::{TRANSITION, Transition, ease, focus_visible_ring, tabular_nums};
use crate::table::paint_divider;
use crate::theme::{ActiveTheme as _, Theme, radius, with_alpha};
use scale::ValueAxis;

const CONTEXT: &str = "CossChart";

crate::kit::actions!(
    coss_chart,
    [
        /// O ponto seguinte.
        Next,
        /// O ponto anterior.
        Previous,
        /// Para baixo: o seguinte, nas barras deitadas.
        Down,
        /// Para cima: o anterior, nas barras deitadas.
        Up,
        /// Um décimo do gráfico para a frente.
        PageNext,
        /// Um décimo do gráfico para trás.
        PagePrevious,
        /// O primeiro ponto.
        First,
        /// O último ponto.
        Last,
        /// O clique no ponto atual.
        Activate,
        /// Some com a dica.
        Dismiss
    ]
);

/// Atalhos dos gráficos. Chamado por [`crate::init`].
pub(crate) fn init(cx: &mut App) {
    cx.bind_keys([
        KeyBinding::new("right", Next, Some(CONTEXT)),
        KeyBinding::new("left", Previous, Some(CONTEXT)),
        KeyBinding::new("down", Down, Some(CONTEXT)),
        KeyBinding::new("up", Up, Some(CONTEXT)),
        KeyBinding::new("pagedown", PageNext, Some(CONTEXT)),
        KeyBinding::new("pageup", PagePrevious, Some(CONTEXT)),
        KeyBinding::new("home", First, Some(CONTEXT)),
        KeyBinding::new("end", Last, Some(CONTEXT)),
        KeyBinding::new("enter", Activate, Some(CONTEXT)),
        KeyBinding::new("space", Activate, Some(CONTEXT)),
        KeyBinding::new("escape", Dismiss, Some(CONTEXT)),
    ]);
}

/// Altura padrão, com a legenda.
const HEIGHT: f32 = 256.;
/// `text-xs` dos eixos.
const TEXT: f32 = 12.;
const LINE_HEIGHT: f32 = 16.;
/// Do texto do eixo ao gráfico (`tickMargin={8}`).
const TICK_MARGIN: f32 = 8.;
/// Folga em cima e à direita: meia linha de texto, e o ponto da borda inteiro.
const EDGE: f32 = 8.;
/// O menor vão entre dois textos do eixo X. O `minTickGap={32}` da referência
/// deixava só dois numa largura de 430 px.
const TICK_GAP: f32 = 12.;
/// Da linha apontada à dica.
const TIP_GAP: f32 = 12.;
/// A entrada: a linha se revela, as barras crescem.
const INTRO: Duration = Duration::from_millis(400);

// ------------------------------------------------------------------ dados

type ValueFormat = Rc<dyn Fn(f64) -> SharedString>;

/// O número como ele é, com ponto e sem milhar.
fn plain(value: f64) -> SharedString {
    format!("{}", scale::clean(value)).into()
}

/// A cor da série `ix`, a dela ou a do tema.
fn series_color(theme: &Theme, ix: usize, own: Option<Hsla>) -> Hsla {
    own.unwrap_or(theme.series[ix % theme.series.len()])
}

/// Se dois conjuntos de números são o mesmo (`NaN` incluído).
fn same_values<'a>(
    a: impl ExactSizeIterator<Item = &'a f64>,
    b: impl ExactSizeIterator<Item = &'a f64>,
) -> bool {
    a.len() == b.len() && a.zip(b).all(|(a, b)| a.to_bits() == b.to_bits())
}

/// O menor e o maior valor e se todos são inteiros.
fn extent(values: impl Iterator<Item = f64>) -> (Option<(f64, f64)>, bool) {
    let mut whole = true;
    let range = values.filter(|v| scale::usable(*v)).fold(None, |range, v| {
        whole &= v.fract() == 0.;
        let (min, max) = range.unwrap_or((v, v));
        Some((v.min(min), v.max(max)))
    });
    (range, whole)
}

/// O que a dica mostra de um ponto.
struct Readout {
    title: Option<SharedString>,
    rows: Vec<ReadoutRow>,
    /// O nome e o valor do total.
    total: Option<(SharedString, SharedString)>,
}

struct ReadoutRow {
    series: usize,
    color: Option<Hsla>,
    name: SharedString,
    value: SharedString,
    /// O valor é o de um ponto anterior: a série não tem um nesta data.
    held: bool,
}

impl Readout {
    /// O que o leitor de tela ouve.
    fn spoken(&self) -> SharedString {
        let rows = self
            .rows
            .iter()
            .filter(|row| !row.held)
            .map(|row| format!("{} {}", row.name, row.value));
        // Os valores que vêm de antes desta data, depois e entre parênteses.
        let held = self
            .rows
            .iter()
            .filter(|row| row.held)
            .map(|row| format!("({} {})", row.name, row.value));
        let total = self
            .total
            .iter()
            .map(|(name, value)| format!("{name} {value}"));
        self.title
            .iter()
            .map(|title| title.to_string())
            .chain(rows)
            .chain(held)
            .chain(total)
            .collect::<Vec<_>>()
            .join(", ")
            .into()
    }
}

// ------------------------------------------------------------------ eixos

/// Uma marca de eixo, para refazer o texto dela.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Tick {
    Value(f64),
    Number(f64),
    Date(f64, DateUnit),
    Category(usize),
}

struct Label {
    text: SharedString,
    line: ShapedLine,
    /// A partir do canto do gráfico.
    at: Point<Pixels>,
}

/// O lugar de tudo, a partir do canto do gráfico.
struct Axes {
    plot: Bounds<Pixels>,
    labels: Vec<Label>,
    /// As linhas da grade: a altura de cada uma, ou o lado, nas barras
    /// deitadas.
    grid: Vec<Pixels>,
    vertical_grid: bool,
}

/// Com que medidas e cores um gráfico é montado.
struct Look {
    size: Size<Pixels>,
    scale: f32,
    theme: Theme,
    text: TextStyle,
    /// Todo texto pedido ao app para medir, também o das marcas que não
    /// couberam: se algum muda, a medida é outra.
    asked: RefCell<Vec<(Tick, SharedString)>>,
}

impl PartialEq for Look {
    fn eq(&self, other: &Self) -> bool {
        self.size == other.size
            && self.scale == other.scale
            && self.theme == other.theme
            && self.text.font() == other.text.font()
    }
}

impl Look {
    fn new(size: Size<Pixels>, theme: Theme, window: &Window) -> Self {
        let mut text = window.text_style();
        text.color = theme.muted_foreground;
        text.font_features = tabular_nums();
        text.font_weight = FontWeight::NORMAL;
        Self {
            size,
            scale: window.scale_factor(),
            theme,
            text,
            asked: RefCell::default(),
        }
    }

    /// O texto de uma marca, guardado para saber quando ele muda.
    fn ask(&self, tick: Tick, format: impl Fn(Tick) -> SharedString) -> SharedString {
        let text = format(tick);
        // Os nomes das categorias já contam como dados.
        if !matches!(tick, Tick::Category(_)) {
            self.asked.borrow_mut().push((tick, text.clone()));
        }
        text
    }

    fn shape(&self, text: &SharedString, window: &Window) -> ShapedLine {
        // Um texto de eixo é uma linha só.
        let text = if text.contains(['\n', '\r']) {
            SharedString::from(text.replace(['\n', '\r'], " "))
        } else {
            text.clone()
        };
        let run = self.text.to_run(text.len());
        window
            .text_system()
            .shape_line(text, px(TEXT), &[run], None)
    }

    /// O texto cortado com reticências em `room`.
    fn shape_in(&self, text: &SharedString, room: f32, window: &Window) -> ShapedLine {
        let line = self.shape(text, window);
        if f32::from(line.width()) <= room {
            return line;
        }
        let dots = self.shape(&SharedString::new_static("…"), window);
        let end = line
            .index_for_x(px((room - f32::from(dots.width())).max(0.)))
            .unwrap_or(0);
        let cut = format!("{}…", line.text[..end].trim_end());
        self.shape(&cut.into(), window)
    }

    /// Na borda de um pixel do monitor.
    fn snap(&self, at: f32) -> f32 {
        (at * self.scale).round() / self.scale
    }
}

/// Os textos do eixo dos valores, à esquerda do gráfico, e o que sobra para
/// ele. `band`: a altura livre para o eixo de baixo.
fn value_axis_left(
    axis: &ValueAxis,
    format: impl Fn(Tick) -> SharedString,
    look: &Look,
    window: &Window,
) -> Axes {
    let lines: Vec<_> = axis
        .ticks
        .iter()
        .map(|value| {
            let tick = Tick::Value(*value);
            let text = look.ask(tick, &format);
            let line = look.shape(&text, window);
            (tick, text, line)
        })
        .collect();
    let wide = lines
        .iter()
        .map(|(_, _, line)| f32::from(line.width()))
        .fold(0., f32::max)
        .ceil();
    let left = if lines.is_empty() {
        0.
    } else {
        wide + TICK_MARGIN
    };
    let plot = plot_area(left, EDGE, look);
    let grid = axis
        .ticks
        .iter()
        .map(|value| plot.bottom() - plot.size.height * axis.at(*value))
        .collect::<Vec<_>>();
    let mut labels: Vec<Label> = Vec::new();
    for ((_, text, line), y) in lines.into_iter().zip(&grid) {
        // Um formato que arredonda não repete o mesmo texto em duas linhas.
        if labels.last().is_some_and(|last| last.text == text) {
            continue;
        }
        let at = point(px(wide) - line.width(), *y - px(LINE_HEIGHT / 2.));
        labels.push(Label { text, line, at });
    }
    Axes {
        plot,
        labels,
        grid,
        vertical_grid: false,
    }
}

/// O gráfico, sem o eixo de baixo, `left` à esquerda e `right` à direita.
fn plot_area(left: f32, right: f32, look: &Look) -> Bounds<Pixels> {
    let (width, height) = (f32::from(look.size.width), f32::from(look.size.height));
    Bounds::new(
        point(px(left), px(EDGE)),
        size(
            px((width - left - right).max(1.)),
            px((height - EDGE - TICK_MARGIN - LINE_HEIGHT).max(1.)),
        ),
    )
}

/// Textos embaixo do gráfico, centrados cada um no seu lugar (a partir da
/// esquerda do gráfico); `None` se não cabem lado a lado, ou se dois seguidos
/// são iguais.
fn labels_below(
    ticks: &[(Tick, f32)],
    gap: f32,
    plot: Bounds<Pixels>,
    format: impl Fn(Tick) -> SharedString,
    look: &Look,
    window: &Window,
) -> Option<Vec<Label>> {
    let mut lines: Vec<(Tick, SharedString, ShapedLine)> = Vec::with_capacity(ticks.len());
    let mut places = Vec::with_capacity(ticks.len());
    for (tick, at) in ticks {
        let text = look.ask(*tick, &format);
        let category = matches!(tick, Tick::Category(_));
        if !category && lines.last().is_some_and(|(_, last, _)| *last == text) {
            return None;
        }
        let line = look.shape_in(&text, f32::from(look.size.width), window);
        places.push((f32::from(plot.left()) + at, f32::from(line.width())));
        lines.push((*tick, text, line));
    }
    let starts = scale::fit(&places, f32::from(look.size.width), gap)?;
    let y = plot.bottom() + px(TICK_MARGIN);
    Some(
        lines
            .into_iter()
            .zip(starts)
            .map(|((_, text, line), x)| Label {
                text,
                line,
                at: point(px(x), y),
            })
            .collect(),
    )
}

/// Um gráfico sem dado nenhum: só a grade, sem inventar números.
fn empty_axes(look: &Look) -> Axes {
    let plot = plot_area(0., 0., look);
    Axes {
        plot,
        labels: Vec::new(),
        grid: (0..=4)
            .map(|ix| plot.top() + plot.size.height * (ix as f32 / 4.))
            .collect(),
        vertical_grid: false,
    }
}

impl Axes {
    fn paint_grid(&self, origin: Point<Pixels>, theme: &Theme, window: &mut Window) {
        let plot = self.plot + origin;
        for at in &self.grid {
            if self.vertical_grid {
                crate::table::paint_column_line(
                    window,
                    origin.x + *at,
                    plot.top()..plot.bottom(),
                    theme,
                );
            } else {
                let line = Bounds::new(
                    point(plot.left(), origin.y + *at),
                    size(plot.size.width, px(1.)),
                );
                paint_divider(window, line, theme);
            }
        }
    }

    fn paint_labels(&self, origin: Point<Pixels>, window: &mut Window, cx: &mut App) {
        for label in &self.labels {
            let at = origin + label.at;
            // Sem a fonte não há o que pintar.
            let _ = label
                .line
                .paint(at, px(LINE_HEIGHT), TextAlign::Left, None, window, cx);
        }
    }
}

// ------------------------------------------------------------------ marcas

/// O que cada gráfico tem de seu.
trait Plot: Sized + 'static {
    /// As marcas medidas.
    type Marks: 'static;

    /// Quantos pontos o ponteiro e as setas alcançam.
    fn len(&self) -> usize;
    /// As contas que dependem do tamanho, a partir do canto do gráfico.
    fn measure(&self, look: &Look, window: &Window) -> (Axes, Self::Marks);
    /// O gráfico passou a ser pintado em `origin`.
    fn place(&self, _: &Axes, _: &mut Self::Marks, _origin: Point<Pixels>, _: &Look) {}
    /// O texto de uma marca de eixo.
    fn text(&self, tick: Tick) -> SharedString;
    /// O ponto em `at`, a partir do canto do gráfico.
    fn locate(&self, scene: &Scene<Self::Marks>, at: Point<Pixels>) -> Option<usize>;
    fn readout(&self, ix: usize) -> Readout;
    /// Onde a dica aponta, e a distância dela para os lados: negativa, à
    /// esquerda se couber.
    fn anchor(&self, scene: &Scene<Self::Marks>, ix: usize) -> (Point<Pixels>, f32);
    /// Onde fica o ponto `ix` no eixo por onde o destaque desliza.
    fn along(&self, _: &Scene<Self::Marks>, _ix: usize) -> f32 {
        0.
    }
    /// Quantas partes crescem quando apontadas.
    fn growing(&self) -> usize {
        0
    }
    /// O destaque por baixo das marcas.
    fn paint_under(&self, _: &Scene<Self::Marks>, _: &Spot, _: &mut Window) {}
    /// As marcas; `intro` de 0 a 1. O que sai daqui fica guardado: não depende
    /// do ponteiro.
    fn paint(&self, scene: &Scene<Self::Marks>, intro: f32, window: &mut Window);
    /// O destaque por cima das marcas; `grown`: quanto cresceu cada parte, de 0
    /// a 1.
    fn paint_over(&self, _: &Scene<Self::Marks>, _: Option<&Spot>, _grown: &[f32], _: &mut Window) {
    }
    /// A dica pode passar dos lados do gráfico: o círculo da pizza deixa o
    /// resto vazio, e ela fica por fora dele.
    fn tip_outside(&self) -> bool {
        false
    }
    /// A dica fica em cima do ponto, no meio dele, e não ao lado; o número é a
    /// altura do ponto, para ela ir para baixo quando não cabe em cima.
    fn tip_above(&self, _: &Scene<Self::Marks>) -> Option<f32> {
        None
    }
    /// As setas para cima e para baixo também andam.
    fn sideways(&self) -> bool {
        false
    }
    /// Para onde uma tecla leva; `None` deixa a tecla para quem está em volta (a
    /// rolagem).
    fn go(&self, at: Option<usize>, step: Step) -> Option<usize> {
        let last = self.len().checked_sub(1)?;
        let page = (self.len() / 10).max(1);
        let forward = |by: usize| at.map_or(0, |at| at.saturating_add(by));
        let back = |by: usize| at.map_or(last, |at| at.saturating_sub(by));
        let to = match step {
            Step::Next => forward(1),
            Step::Previous => back(1),
            Step::Down if self.sideways() => forward(1),
            Step::Up if self.sideways() => back(1),
            Step::Down | Step::Up => return None,
            Step::PageNext => forward(page),
            Step::PagePrevious => back(page),
            Step::First => 0,
            Step::Last => last,
        };
        Some(to.min(last))
    }
    /// O teclado chegou ao ponto `ix`: ele pode estar fora da área que rola.
    fn reveal(&self, _: &Scene<Self::Marks>, _ix: usize) {}
}

/// O que cada tecla pede.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Step {
    Next,
    Previous,
    Down,
    Up,
    PageNext,
    PagePrevious,
    First,
    Last,
}

/// O ponto em destaque.
struct Spot {
    ix: usize,
    opacity: f32,
    /// Onde o destaque está, a caminho do ponto.
    along: f32,
    /// Já chegou.
    arrived: bool,
}

/// Um gráfico medido.
struct Scene<M> {
    look: Look,
    axes: Axes,
    marks: M,
    origin: Point<Pixels>,
}

/// As contas de um gráfico, de um quadro para o outro.
struct Store<P: Plot> {
    plot: Option<Rc<P>>,
    scene: Option<Scene<P::Marks>>,
    /// Medido ou mudado de lugar neste quadro: outro ponto pode estar sob o
    /// ponteiro parado.
    fresh: bool,
    /// O tamanho da última medida, e se ele mudou neste quadro.
    size: Size<Pixels>,
    resized: bool,
}

impl<P: Plot> Store<P> {
    /// Mede, se falta medir, e põe no lugar.
    fn prepare(&mut self, plot: &P, look: Look, origin: Point<Pixels>, window: &Window) {
        if self.scene.as_ref().is_none_or(|scene| scene.look != look) {
            let (axes, marks) = plot.measure(&look, window);
            self.resized = look.size != self.size;
            self.size = look.size;
            self.scene = Some(Scene {
                look,
                axes,
                marks,
                origin: point(Pixels::MAX, Pixels::MAX),
            });
        }
        let scene = self.scene.as_mut().expect("medida acima");
        if scene.origin != origin {
            scene.origin = origin;
            self.fresh = true;
            plot.place(&scene.axes, &mut scene.marks, origin, &scene.look);
        }
    }

    /// A medida guardada ainda serve para este tema e estes textos (o app pode
    /// trocar de língua).
    fn serves(&self, plot: &P, theme: &Theme, scale: f32) -> bool {
        self.scene.as_ref().is_some_and(|scene| {
            let look = &scene.look;
            look.theme == *theme
                && look.scale == scale
                && look
                    .asked
                    .borrow()
                    .iter()
                    .all(|(tick, text)| plot.text(*tick) == *text)
        })
    }
}

type Shared<P> = Rc<RefCell<Store<P>>>;

/// O gráfico guardado, ou outro se o que o app passou mudou.
fn stored<P: Plot>(
    id: &ElementId,
    same: impl FnOnce(&P) -> bool,
    make: impl FnOnce() -> P,
    window: &mut Window,
    cx: &mut App,
) -> (Shared<P>, Rc<P>) {
    let store: Shared<P> = window
        .use_keyed_state((id.clone(), "chart-store"), cx, |_, _| {
            Rc::new(RefCell::new(Store::<P> {
                plot: None,
                scene: None,
                fresh: false,
                size: Size::default(),
                resized: false,
            }))
        })
        .read(cx)
        .clone();
    let kept = store.borrow().plot.clone().filter(|plot| same(plot));
    let plot = kept.unwrap_or_else(|| {
        let plot = Rc::new(make());
        let mut store = store.borrow_mut();
        store.plot = Some(plot.clone());
        store.scene = None;
        plot
    });
    (store, plot)
}

// ------------------------------------------------------------------ estado

type Draw = Rc<dyn Fn(Bounds<Pixels>, &mut Window, &mut App)>;

/// As marcas, os eixos e os textos numa vista à parte: o GPUI repete o que ela
/// pintou, sem refazer nada, enquanto o lugar e a versão são os mesmos. O
/// ponteiro só redesenha o destaque em volta.
#[derive(Default)]
struct Layer {
    prepare: Option<Draw>,
    paint: Option<Draw>,
}

impl Render for Layer {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let (prepare, paint) = (self.prepare.clone(), self.paint.clone());
        canvas(
            move |bounds, window, cx| {
                if let Some(prepare) = prepare {
                    prepare(bounds, window, cx);
                }
            },
            move |bounds, _, window, cx| {
                if let Some(paint) = paint {
                    paint(bounds, window, cx);
                }
            },
        )
        .size_full()
    }
}

/// O destaque a caminho do ponto: a linha, os pontos e a dica deslizam em vez
/// de saltar de um dado ao outro. A cada quadro anda uma parte do que falta, no
/// tempo do monitor: mudar de alvo no meio do caminho não dá tranco, e a
/// velocidade é a mesma em 60 e em 240 Hz.
#[derive(Default)]
struct Glide {
    along: f32,
    tip: Point<Pixels>,
    grown: Vec<f32>,
    /// Quando andou pela última vez; `None` parado.
    at: Option<Instant>,
    /// A dica está à direita do ponto.
    right: bool,
    /// O destaque está à vista: aparecendo agora, ele nasce no lugar.
    visible: bool,
    /// A parte do que falta que anda neste quadro.
    part: f32,
    moving: bool,
}

/// Em quanto tempo o destaque anda 63% do que falta.
const GLIDE: f32 = 0.035;
/// O primeiro passo depois do repouso, sem quadro anterior para contar: o de um
/// monitor rápido. Um maior sairia com um tranco.
const FIRST: f32 = 1. / 240.;
/// Quanto espaço precisa sobrar para a dica voltar ao lado de costume: sem
/// folga, dicas de larguras diferentes a jogariam de um lado para o outro.
const SIDE_ROOM: f32 = 48.;

impl Glide {
    fn start(&mut self, now: Instant, visible: bool, reduce: bool) {
        let passed = self.at.map_or(FIRST, |at| {
            now.saturating_duration_since(at).as_secs_f32().min(0.05)
        });
        self.part = if reduce {
            1.
        } else {
            1. - (-passed / GLIDE).exp()
        };
        self.at = Some(now);
        self.moving = false;
        if !visible {
            self.visible = false;
        }
    }

    /// `from` um passo mais perto de `to`; perto o bastante, chega.
    fn step(&mut self, from: f32, to: f32, near: f32) -> f32 {
        let next = from + (to - from) * self.part;
        if (to - next).abs() <= near {
            return to;
        }
        self.moving = true;
        next
    }

    fn end(&mut self) -> bool {
        if !self.moving {
            self.at = None;
        }
        self.moving
    }
}

struct ChartState {
    focus: FocusHandle,
    /// Os nomes das séries desligadas na legenda.
    hidden: Vec<SharedString>,
    active: Option<usize>,
    /// O ponto atual veio das setas.
    by_keyboard: bool,
    /// O último ponto que a dica mostrou, enquanto ela some.
    shown: Option<usize>,
    fade: Transition,
    /// Quando apareceu o primeiro dado.
    intro: Option<Instant>,
    layer: Entity<Layer>,
    /// Muda quando a [`Layer`] precisa ser pintada de novo.
    version: usize,
    /// A entrada como foi pintada.
    painted_intro: f32,
    glide: Rc<RefCell<Glide>>,
}

impl ChartState {
    fn of(id: &ElementId, window: &mut Window, cx: &mut App) -> Entity<Self> {
        window.use_keyed_state((id.clone(), "chart"), cx, |_, cx| Self {
            focus: cx.focus_handle().tab_stop(true),
            hidden: Vec::new(),
            active: None,
            by_keyboard: false,
            shown: None,
            fade: Transition::at(0., TRANSITION, Duration::ZERO, ease),
            intro: None,
            layer: cx.new(|_| Layer::default()),
            version: 0,
            painted_intro: 0.,
            glide: Rc::default(),
        })
    }

    fn point_at(&mut self, active: Option<usize>, by_keyboard: bool, cx: &mut Context<Self>) {
        if self.active != active || self.by_keyboard != by_keyboard {
            self.active = active;
            self.by_keyboard = by_keyboard;
            cx.notify();
        }
    }

    fn toggle(&mut self, name: &SharedString, cx: &mut Context<Self>) {
        match self.hidden.iter().position(|hidden| hidden == name) {
            Some(ix) => {
                self.hidden.remove(ix);
            }
            None => self.hidden.push(name.clone()),
        }
        self.active = None;
        self.shown = None;
        cx.notify();
    }
}

/// O que todo gráfico aceita.
struct Common {
    id: ElementId,
    label: Option<SharedString>,
    /// `None`: a altura do pai.
    height: Option<f32>,
    /// `None`: só com mais de uma série.
    legend: Option<bool>,
    surface: Option<Hsla>,
    empty: Option<AnyElement>,
    format_value: ValueFormat,
}

impl Common {
    fn new(id: ElementId) -> Self {
        Self {
            id,
            label: None,
            height: Some(HEIGHT),
            legend: None,
            surface: None,
            empty: None,
            format_value: Rc::new(plain),
        }
    }
}

/// As opções comuns, com a mesma documentação em cada gráfico.
macro_rules! common_options {
    () => {
        /// O nome do gráfico para o leitor de tela.
        pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
            self.common.label = Some(label.into());
            self
        }

        /// A altura, com a legenda (padrão 256 px).
        pub fn height(mut self, height: f32) -> Self {
            self.common.height = Some(height);
            self
        }

        /// A altura do pai, que precisa ter uma.
        pub fn full_height(mut self) -> Self {
            self.common.height = None;
            self
        }

        /// A legenda, que liga e desliga cada parte. Sem dizer, aparece com mais
        /// de uma.
        pub fn legend(mut self, legend: bool) -> Self {
            self.common.legend = Some(legend);
            self
        }

        /// O que aparece no meio quando não há dado nenhum (um texto, um
        /// [`crate::Empty`]).
        pub fn empty(mut self, empty: impl IntoElement) -> Self {
            self.common.empty = Some(empty.into_any_element());
            self
        }

        /// O fundo onde o gráfico está (padrão `--background`), a cor do vão
        /// entre as marcas.
        pub fn surface(mut self, surface: Hsla) -> Self {
            self.common.surface = Some(surface);
            self
        }

        /// O texto dos valores, nos eixos e na dica. Sem ele, o número com ponto
        /// e sem separador de milhar.
        pub fn format_value<T: Into<SharedString>>(
            mut self,
            format: impl Fn(f64) -> T + 'static,
        ) -> Self {
            self.common.format_value = std::rc::Rc::new(move |value| format(value).into());
            self
        }
    };
}
use common_options;

// ------------------------------------------------------------------ montagem

/// Um nome da legenda e a cor própria dele.
struct Key {
    name: SharedString,
    color: Option<Hsla>,
}

type StopHandler = Rc<dyn Fn(usize, Option<Point<Pixels>>, &mut Window, &mut App)>;

struct Shell<P: Plot> {
    common: Common,
    state: Entity<ChartState>,
    store: Shared<P>,
    plot: Rc<P>,
    keys: Vec<Key>,
    /// Um clique num ponto, com o lugar dele, ou o Enter.
    on_click: Option<StopHandler>,
    /// Por cima do gráfico, no meio.
    center: Option<AnyElement>,
}

/// O quadradinho da cor, na legenda e na dica.
fn swatch(color: Hsla) -> crate::kit::Div {
    div().flex_shrink_0().size(px(8.)).rounded(px(2.)).bg(color)
}

fn balloon(readout: Readout, theme: &Theme) -> AnyElement {
    let line = |name: SharedString, value: SharedString, color: Option<Hsla>, held: bool| {
        div()
            .flex()
            .items_center()
            .gap(px(8.))
            .children(color.map(swatch))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .text_color(theme.muted_foreground)
                    .child(name),
            )
            .child(
                div()
                    .flex_shrink_0()
                    .pl(px(8.))
                    .font_weight(FontWeight::MEDIUM)
                    .font_features(tabular_nums())
                    .when(held, |this| this.text_color(theme.muted_foreground))
                    .child(value),
            )
    };
    let alone = readout.rows.is_empty() && readout.total.is_none();
    div()
        .flex()
        .flex_col()
        .when(!alone, |this| this.min_w(px(112.)))
        .max_w(px(304.))
        .py(px(2.))
        .gap(px(4.))
        .children(readout.title.map(|title| {
            // Sozinho, ele é a frase inteira do app.
            div()
                .when(!alone, |this| {
                    this.truncate().font_weight(FontWeight::MEDIUM)
                })
                .child(title)
        }))
        .children(readout.rows.into_iter().map(|row| {
            let color = series_color(theme, row.series, row.color);
            line(row.name, row.value, Some(color), row.held)
        }))
        .children(readout.total.map(|(name, value)| {
            div()
                .flex()
                .flex_col()
                .gap(px(4.))
                .child(crate::Separator::horizontal())
                .child(line(name, value, None, false))
        }))
        .into_any_element()
}

impl<P: Plot> Shell<P> {
    fn render(self, window: &mut Window, cx: &mut App) -> AnyElement {
        let Self {
            common,
            state,
            store,
            plot,
            keys,
            on_click,
            center,
        } = self;
        let theme = *cx.theme();
        let id = common.id;
        let count = plot.len();
        let now = crate::clock::instant();
        let reduce = cx.reduce_motion();
        let focus = state.read(cx).focus.clone();
        let focused = focus.is_focused(window);

        let (active, shown, opacity, intro, moving) = state.update(cx, |state, _| {
            // Os dados mudaram, ou o foco saiu.
            if state.active.is_some_and(|ix| ix >= count) || (state.by_keyboard && !focused) {
                state.active = None;
                state.by_keyboard = false;
            }
            if state.active.is_some() {
                state.shown = state.active;
            }
            state.shown = state.shown.filter(|ix| *ix < count);
            state
                .fade
                .set_motion(if state.active.is_some() { 1. } else { 0. }, now, reduce);
            if state.intro.is_none() && count > 0 {
                state.intro = Some(now);
            }
            let intro = match state.intro {
                Some(start) if !reduce => {
                    let passed = now.saturating_duration_since(start).as_secs_f32();
                    (passed / INTRO.as_secs_f32()).min(1.)
                }
                _ => 1.,
            };
            let moving = state.fade.running(now) || intro < 1.;
            (
                state.active,
                state.shown,
                state.fade.value(now),
                ease(intro),
                moving,
            )
        });
        if moving {
            window.request_animation_frame();
        }
        let by_keyboard = state.read(cx).by_keyboard;
        let highlight = shown.filter(|_| opacity > 0.).map(|ix| (ix, opacity));
        let tip = highlight.map(|(ix, _)| balloon(plot.readout(ix), &theme));
        // O que o leitor de tela ouve quando as setas andam.
        let spoken = active
            .filter(|_| by_keyboard)
            .map(|ix| (ix, plot.readout(ix).spoken()));

        let look_theme = Theme {
            background: common.surface.unwrap_or(theme.background),
            ..theme
        };
        let serves = store
            .borrow()
            .serves(&plot, &look_theme, window.scale_factor());
        if !serves {
            store.borrow_mut().scene = None;
        }
        let (layer, version, glide) = state.update(cx, |state, _| {
            if !serves || state.painted_intro != intro {
                state.version += 1;
                state.painted_intro = intro;
            }
            (state.layer.clone(), state.version, state.glide.clone())
        });
        layer.update(cx, |layer, _| {
            let (measured, measuring) = (store.clone(), plot.clone());
            layer.prepare = Some(Rc::new(move |bounds, window, _| {
                let look = Look::new(bounds.size, look_theme, window);
                let mut store = measured.borrow_mut();
                store.prepare(&measuring, look, bounds.origin, window);
            }));
            let (measured, painting) = (store.clone(), plot.clone());
            layer.paint = Some(Rc::new(move |bounds, window, cx| {
                if let Some(scene) = &measured.borrow().scene {
                    painting.paint(scene, intro, window);
                    scene.axes.paint_labels(bounds.origin, window, cx);
                }
            }));
        });
        let layer = div()
            .id(("chart-layer", version))
            .absolute()
            .inset_0()
            .child(layer.cached(StyleRefinement::default().size_full()));

        let spot = move |glide: &Glide, target: f32| {
            highlight.map(|(ix, opacity)| Spot {
                ix,
                opacity,
                along: glide.along,
                arrived: glide.along == target,
            })
        };
        let under = {
            let (store, plot, glide) = (store.clone(), plot.clone(), glide.clone());
            canvas(
                |_, _, _| {},
                move |_, _, window, _| {
                    let store = store.borrow();
                    let Some(scene) = &store.scene else { return };
                    let target = highlight.map_or(0., |(ix, _)| plot.along(scene, ix));
                    if let Some(spot) = spot(&glide.borrow(), target) {
                        plot.paint_under(scene, &spot, window);
                    }
                },
            )
            .absolute()
            .inset_0()
        };
        let over = {
            let (store, plot) = (store.clone(), plot.clone());
            let (paint_store, paint_plot) = (store.clone(), plot.clone());
            let paint_glide = glide.clone();
            let tip_state = state.clone();
            let clickable = on_click.is_some() && active.is_some();
            canvas(
                move |bounds, window, cx| {
                    let mut store = store.borrow_mut();
                    let fresh = std::mem::take(&mut store.fresh);
                    let resized = std::mem::take(&mut store.resized);
                    let scene = store.scene.as_ref()?;
                    if fresh && active.is_some() && !by_keyboard {
                        // Outros dados sob o ponteiro parado.
                        let at = window.mouse_position();
                        let found = bounds
                            .contains(&at)
                            .then(|| plot.locate(scene, at - bounds.origin))
                            .flatten();
                        if found != active {
                            let state = tip_state.clone();
                            window.defer(cx, move |_, cx| {
                                state.update(cx, |state, cx| state.point_at(found, false, cx));
                            });
                        }
                    }
                    let glide = &mut *glide.borrow_mut();
                    glide.start(window.frame_time(cx), highlight.is_some(), reduce);
                    let appearing = !glide.visible;
                    glide.grown.resize(plot.growing(), 0.);
                    for ix in 0..glide.grown.len() {
                        let to = if active == Some(ix) { 1. } else { 0. };
                        glide.grown[ix] = glide.step(glide.grown[ix], to, 0.02);
                    }
                    if let Some((ix, _)) = highlight {
                        let to = plot.along(scene, ix);
                        // Outra medida (a janela mudou de tamanho): sem deslizar.
                        glide.along = if appearing || resized {
                            to
                        } else {
                            glide.step(glide.along, to, 0.25)
                        };
                    }
                    let in_view = window.content_mask().bounds;
                    let place = highlight
                        .map(|(ix, opacity)| (plot.anchor(scene, ix), opacity))
                        // O ponto saiu da área que rola: a dica some com ele.
                        .filter(|((at, _), _)| {
                            let at = bounds.origin + *at;
                            let edge = px(1.);
                            at.y >= in_view.top() - edge
                                && at.y <= in_view.bottom() + edge
                                && at.x >= in_view.left() - edge
                                && at.x <= in_view.right() + edge
                        });
                    if let (Some(tip), Some(((at, gap), opacity))) = (tip, place) {
                        let area = scene.axes.plot;
                        let above = plot.tip_above(scene);
                        let edge = if plot.tip_outside() {
                            window.viewport_size().width - bounds.left()
                        } else {
                            bounds.size.width
                        };
                        crate::tooltip::defer_balloon(
                            &theme,
                            tip,
                            opacity,
                            |tip| {
                                let to = if let Some(under) = above {
                                    let over = at.y - px(gap) - tip.height;
                                    let edge = px(crate::popup::COLLISION_PADDING);
                                    let y = if bounds.top() + over < edge {
                                        at.y + px(under + gap)
                                    } else {
                                        over
                                    };
                                    point(at.x - tip.width / 2., y)
                                } else {
                                    let right = at.x + px(gap.abs());
                                    let left = at.x - px(gap.abs()) - tip.width;
                                    let fits_left = bounds.left() + left >= px(0.);
                                    let room = |spare: f32| right + tip.width + px(spare) <= edge;
                                    // Do lado pedido, ou do outro se não cabe; uma
                                    // vez do outro, só volta com folga.
                                    let to_right = if gap < 0. {
                                        !fits_left
                                    } else if appearing || glide.right {
                                        room(0.) || !fits_left
                                    } else {
                                        room(SIDE_ROOM) || !fits_left
                                    };
                                    glide.right = to_right;
                                    let top = (at.y - tip.height / 2.)
                                        .min(area.bottom() - tip.height)
                                        .max(area.top());
                                    point(if to_right { right } else { left }, top)
                                };
                                // A partir do canto do gráfico: rolando a página,
                                // a dica vai junto.
                                glide.tip = if appearing || resized {
                                    to
                                } else {
                                    let from = glide.tip;
                                    point(
                                        px(glide.step(from.x.into(), to.x.into(), 0.25)),
                                        px(glide.step(from.y.into(), to.y.into(), 0.25)),
                                    )
                                };
                                bounds.origin + glide.tip
                            },
                            window,
                            cx,
                        );
                    }
                    glide.visible = highlight.is_some();
                    if glide.end() {
                        window.request_animation_frame();
                    }
                    clickable.then(|| window.insert_hitbox(bounds, HitboxBehavior::Normal))
                },
                move |_, hitbox: Option<crate::kit::Hitbox>, window, _| {
                    if let Some(hitbox) = &hitbox {
                        window.set_cursor_style(CursorStyle::PointingHand, hitbox);
                    }
                    let store = paint_store.borrow();
                    let Some(scene) = &store.scene else { return };
                    let glide = paint_glide.borrow();
                    let target = highlight.map_or(0., |(ix, _)| paint_plot.along(scene, ix));
                    let spot = spot(&glide, target);
                    paint_plot.paint_over(scene, spot.as_ref(), &glide.grown, window);
                },
            )
            .absolute()
            .inset_0()
        };

        let step = {
            let (state, store, plot) = (state.clone(), store.clone(), plot.clone());
            move |step: Step, cx: &mut App| {
                let Some(next) = plot.go(state.read(cx).active, step) else {
                    return cx.propagate();
                };
                state.update(cx, |state, cx| state.point_at(Some(next), true, cx));
                if let Some(scene) = &store.borrow().scene {
                    plot.reveal(scene, next);
                }
            }
        };

        let find = {
            let (store, plot) = (store, plot);
            move |at: Point<Pixels>| {
                let store = store.borrow();
                let scene = store.scene.as_ref()?;
                let same = store
                    .plot
                    .as_ref()
                    .is_some_and(|kept| Rc::ptr_eq(kept, &plot));
                same.then(|| plot.locate(scene, at - scene.origin))?
            }
        };
        let name = common.label.clone().unwrap_or_default();
        let probe = crate::probe::here_interactive(
            || format!("{id}/plot"),
            "chart-plot",
            crate::probe::square(),
            Some(active.map_or(-1., |ix| ix as f32)),
        );
        let area = div()
            .id(id.clone())
            .key_context(CONTEXT)
            .track_focus(&focus)
            .role(Role::Figure)
            .aria_label(name)
            .relative()
            .flex_1()
            .min_h_0()
            .w_full()
            .rounded(px(radius::SM));
        let area = focus_visible_ring(area, &theme)
            .on_mouse_move({
                let (state, find) = (state.clone(), find.clone());
                move |event, _, cx| {
                    let at = find(event.position);
                    state.update(cx, |state, cx| {
                        // O ponteiro parado fora das marcas não apaga o ponto das setas.
                        if at.is_some() || !state.by_keyboard {
                            state.point_at(at, false, cx);
                        }
                    });
                }
            })
            .on_hover({
                let state = state.clone();
                move |hovered, _, cx| {
                    state.update(cx, |state, cx| {
                        if !hovered && !state.by_keyboard {
                            state.point_at(None, false, cx);
                        }
                    });
                }
            })
            .on_action({
                let step = step.clone();
                move |_: &Next, _, cx| step(Step::Next, cx)
            })
            .on_action({
                let step = step.clone();
                move |_: &Previous, _, cx| step(Step::Previous, cx)
            })
            .on_action({
                let step = step.clone();
                move |_: &Down, _, cx| step(Step::Down, cx)
            })
            .on_action({
                let step = step.clone();
                move |_: &Up, _, cx| step(Step::Up, cx)
            })
            .on_action({
                let step = step.clone();
                move |_: &PageNext, _, cx| step(Step::PageNext, cx)
            })
            .on_action({
                let step = step.clone();
                move |_: &PagePrevious, _, cx| step(Step::PagePrevious, cx)
            })
            .on_action({
                let step = step.clone();
                move |_: &First, _, cx| step(Step::First, cx)
            })
            .on_action(move |_: &Last, _, cx| step(Step::Last, cx))
            .on_action({
                let state = state.clone();
                move |_: &Dismiss, _, cx| {
                    if state.read(cx).active.is_some() {
                        state.update(cx, |state, cx| state.point_at(None, false, cx));
                    } else {
                        cx.propagate();
                    }
                }
            })
            .on_action({
                let (state, on_click) = (state.clone(), on_click.clone());
                move |_: &Activate, window, cx| match (state.read(cx).active, &on_click) {
                    (Some(ix), Some(on_click)) => on_click(ix, None, window, cx),
                    _ => cx.propagate(),
                }
            })
            .when_some(on_click, |this, on_click| {
                this.on_click(move |event, window, cx| {
                    // O Enter chega pela ação.
                    let crate::kit::ClickEvent::Mouse(click) = event else {
                        return;
                    };
                    let (down, up) = (click.down.position, click.up.position);
                    if let Some(ix) = find(up).filter(|ix| find(down) == Some(*ix)) {
                        on_click(ix, Some(up), window, cx);
                    }
                })
            })
            .child(under)
            .child(layer)
            .child(over)
            .children(spoken.map(|(ix, text)| {
                div()
                    .id(("chart-point", ix))
                    .role(Role::GraphicsSymbol)
                    .aria_label(text)
                    .aria_active_descendant()
                    .absolute()
                    .inset_0()
            }))
            .children(
                common
                    .empty
                    .filter(|_| count == 0 && keys_visible(&keys, &state, cx))
                    .or(center.filter(|_| count > 0))
                    .map(|content| {
                        div()
                            .absolute()
                            .inset_0()
                            .flex()
                            .flex_col()
                            .items_center()
                            .justify_center()
                            .child(content)
                    }),
            )
            .children(probe);

        let legend = common.legend.unwrap_or_else(|| {
            // Uma série só, mas desligada, precisa de como voltar.
            let hidden = &state.read(cx).hidden;
            keys.len() > 1 || keys.iter().any(|key| hidden.contains(&key.name))
        }) && !keys.is_empty();
        div()
            .flex()
            .flex_col()
            .w_full()
            .map(|this| match common.height {
                Some(height) => this.h(px(height)),
                None => this.h_full(),
            })
            .gap(px(8.))
            .child(area)
            .when(legend, |this| {
                this.child(legend_row(&id, keys, &state, &theme, cx))
            })
            .into_any_element()
    }
}

/// Alguma parte ligada: com todas desligadas pela pessoa, o gráfico vazio não
/// quer dizer que faltam dados.
fn keys_visible(keys: &[Key], state: &Entity<ChartState>, cx: &App) -> bool {
    let hidden = &state.read(cx).hidden;
    keys.is_empty() || keys.iter().any(|key| !hidden.contains(&key.name))
}

fn legend_row(
    id: &ElementId,
    keys: Vec<Key>,
    state: &Entity<ChartState>,
    theme: &Theme,
    cx: &App,
) -> AnyElement {
    let hidden = &state.read(cx).hidden;
    div()
        .flex()
        .flex_wrap()
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .gap(px(4.))
        .children(keys.into_iter().enumerate().map(|(ix, key)| {
            let on = !hidden.contains(&key.name);
            let color = series_color(theme, ix, key.color);
            let state = state.clone();
            let name = key.name.clone();
            let button = Button::new((id.clone(), format!("legend-{ix}")))
                .variant(ButtonVariant::Ghost)
                .size(ButtonSize::Xs)
                .gap(6.)
                .toggled(on)
                .accessibility_label(key.name.clone())
                .child(swatch(if on {
                    color
                } else {
                    with_alpha(theme.muted_foreground, 0.4)
                }))
                .child(
                    div()
                        .font_weight(FontWeight::NORMAL)
                        .when(!on, |this| {
                            this.text_color(theme.muted_foreground).line_through()
                        })
                        .child(key.name),
                )
                .on_click(move |_, _, cx| state.update(cx, |state, cx| state.toggle(&name, cx)));
            div()
                .relative()
                .child(button)
                .children(crate::probe::here_interactive(
                    || format!("{id}/legend-{ix}"),
                    "chart-legend",
                    crate::probe::square(),
                    Some(if on { 1. } else { 0. }),
                ))
        }))
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Quantos milissegundos até chegar, e o maior passo, a `hz` quadros.
    fn travel(hz: f32) -> (f32, f32) {
        let mut glide = Glide::default();
        let start = Instant::now();
        let (mut at, mut largest, mut frames) = (0f32, 0f32, 0u32);
        while at != 100. {
            let now = start + Duration::from_secs_f32(frames as f32 / hz);
            glide.start(now, true, false);
            let next = glide.step(at, 100., 0.25);
            assert!(next >= at && next <= 100., "sem recuar nem passar");
            largest = largest.max(next - at);
            at = next;
            frames += 1;
            assert_eq!(glide.end(), at != 100.);
            assert!(frames < 1000);
        }
        (frames as f32 * 1000. / hz, largest)
    }

    #[test]
    fn the_highlight_glides_the_same_at_any_rate() {
        let (slow, _) = travel(60.);
        let (fast, step) = travel(240.);
        assert!((slow - fast).abs() < 40., "{slow} e {fast} ms");
        assert!(fast < 260., "{fast} ms");
        assert!(step < 25., "um salto de {step}% do caminho");
    }

    #[test]
    fn reduced_motion_does_not_glide() {
        let mut glide = Glide::default();
        glide.start(Instant::now(), true, true);
        assert_eq!(glide.step(0., 100., 0.25), 100.);
        assert!(!glide.end());
    }
}
