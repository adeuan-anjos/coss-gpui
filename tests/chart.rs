//! Os gráficos com o mouse e o teclado de verdade, numa janela de teste.

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::Arc;
use std::time::{Duration, Instant};

use coss_gpui::kit::{
    AnyElement, App, Context, InteractiveElement as _, IntoElement, Modifiers, MouseButton,
    ParentElement as _, Render, Styled as _, Window, div, point, px, size,
};
use coss_gpui::{
    BarChart, BarClick, BarSeries, ChartDate, ChartPoint, ChartSeries, LineChart, PieChart,
    PieSlice, probe,
};
use gpui::{TestAppContext, VisualTestContext};

type Build = Rc<dyn Fn(&mut Window, &mut App) -> AnyElement>;

struct View {
    build: Build,
    drawn: Rc<Cell<usize>>,
}

impl Render for View {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.drawn.set(self.drawn.get() + 1);
        div().size_full().id("root").child((self.build)(window, cx))
    }
}

const WIDTH: f32 = 600.;

fn open(
    cx: &mut TestAppContext,
    build: impl Fn(&mut Window, &mut App) -> AnyElement + 'static,
) -> (&mut VisualTestContext, Rc<Cell<usize>>) {
    cx.update(coss_gpui::init);
    let executor = cx.executor();
    coss_gpui::clock::set_source(Some(Box::new(move || executor.now())));
    probe::enable();
    probe::clear();
    let drawn = Rc::new(Cell::new(0));
    let view = View {
        build: Rc::new(build),
        drawn: drawn.clone(),
    };
    let (_, cx) = cx.add_window_view(move |_, _| view);
    cx.simulate_resize(size(px(WIDTH), px(400.)));
    settle(cx);
    (cx, drawn)
}

/// Meio segundo: a entrada e a dica terminam.
fn settle(cx: &mut VisualTestContext) {
    for _ in 0..32 {
        cx.executor().advance_clock(Duration::from_millis(16));
        cx.update(|window, cx| {
            window.refresh();
            window.draw(cx).clear(cx)
        });
        cx.run_until_parked();
    }
}

fn hover(cx: &mut VisualTestContext, x: f32, y: f32) {
    cx.simulate_mouse_move(point(px(x), px(y)), None, Modifiers::none());
    settle(cx);
}

fn click(cx: &mut VisualTestContext, x: f32, y: f32) {
    hover(cx, x, y);
    let at = point(px(x), px(y));
    cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::none());
    cx.simulate_mouse_up(at, MouseButton::Left, Modifiers::none());
    settle(cx);
}

fn press(cx: &mut VisualTestContext, keys: &str) {
    cx.simulate_keystrokes(keys);
    settle(cx);
}

/// O foco no gráfico, como o do Tab.
fn focus(cx: &mut VisualTestContext) {
    cx.update(|window, cx| window.focus_next(cx));
    settle(cx);
}

/// O ponto atual; -1 sem nenhum.
fn active() -> f32 {
    part("chart/plot").value.unwrap()
}

fn part(key: &str) -> probe::Part {
    let found = probe::parts().into_iter().find(|part| part.key == key);
    found.unwrap_or_else(|| panic!("sem a parte {key}"))
}

fn on(month: u32, day: u32, value: f64) -> ChartPoint {
    ChartPoint::new(ChartDate::new(2026, month, day), value)
}

/// Janeiro, fevereiro e dezembro: o meio do gráfico é junho.
fn uneven() -> ChartSeries {
    ChartSeries::new("a", vec![on(1, 1, 10.), on(2, 1, 30.), on(12, 31, 20.)])
}

#[gpui::test]
fn the_pointer_finds_the_nearest_date(cx: &mut TestAppContext) {
    let (cx, _) = open(cx, |_, _| {
        LineChart::new("chart").series(uneven()).into_any_element()
    });
    assert_eq!(active(), -1.);
    // Com o espaço igual ao tempo, 15% do ano ainda é fevereiro.
    hover(cx, WIDTH * 0.15, 100.);
    assert_eq!(active(), 1.);
    hover(cx, WIDTH * 0.4, 100.);
    assert_eq!(active(), 1.);
    hover(cx, WIDTH * 0.8, 100.);
    assert_eq!(active(), 2.);
    hover(cx, WIDTH * 0.8, 390.);
    assert_eq!(active(), -1., "fora do gráfico, sem dica");
}

#[gpui::test]
fn the_arrows_walk_the_points(cx: &mut TestAppContext) {
    let (cx, _) = open(cx, |_, _| {
        LineChart::new("chart").series(uneven()).into_any_element()
    });
    focus(cx);
    assert_eq!(active(), -1., "o foco sozinho não abre a dica");
    press(cx, "right");
    assert_eq!(active(), 0.);
    press(cx, "right right right");
    assert_eq!(active(), 2., "para no fim");
    press(cx, "left");
    assert_eq!(active(), 1.);
    press(cx, "home");
    assert_eq!(active(), 0.);
    press(cx, "end");
    assert_eq!(active(), 2.);
    press(cx, "escape");
    assert_eq!(active(), -1.);
    press(cx, "left");
    assert_eq!(active(), 2., "da direita, começa pelo último");
}

#[gpui::test]
fn the_legend_turns_a_series_off(cx: &mut TestAppContext) {
    let (cx, _) = open(cx, |_, _| {
        LineChart::new("chart")
            .series(uneven())
            .series(ChartSeries::new("b", vec![on(6, 1, 5.)]))
            .into_any_element()
    });
    focus(cx);
    press(cx, "end");
    assert_eq!(active(), 3., "as datas das duas séries");
    let legend = part("chart/legend-0").bounds.center();
    click(cx, legend.x.into(), legend.y.into());
    assert_eq!(part("chart/legend-0").value, Some(0.));
    hover(cx, 300., 100.);
    assert_eq!(active(), 0., "só a data da outra série");
    click(cx, legend.x.into(), legend.y.into());
    assert_eq!(part("chart/legend-0").value, Some(1.));
    hover(cx, WIDTH * 0.95, 100.);
    assert_eq!(active(), 3.);
}

#[gpui::test]
fn a_bar_tells_the_app_which_part_was_clicked(cx: &mut TestAppContext) {
    let clicks = Rc::new(RefCell::new(Vec::new()));
    let log = clicks.clone();
    let (cx, _) = open(cx, move |_, _| {
        let log = log.clone();
        BarChart::new("chart")
            .categories(["x", "y"])
            .series(BarSeries::new("a", [10., 10.]))
            .series(BarSeries::new("b", [10., 10.]))
            .stacked(true)
            .on_click(move |bar, _, _| log.borrow_mut().push(bar))
            .into_any_element()
    });
    let take = || std::mem::take(&mut *clicks.borrow_mut());
    let area = part("chart/plot").bounds;
    // O meio da segunda faixa; os 24 px de baixo são do eixo.
    let x = f32::from(area.left()) + f32::from(area.size.width) * 0.75;
    let bottom = f32::from(area.bottom()) - 24.;
    let click_at = |category, series| BarClick { category, series };
    click(cx, x, bottom - 20.);
    assert_eq!(take(), [click_at(1, Some(0))]);
    click(cx, x, f32::from(area.top()) + 30.);
    assert_eq!(take(), [click_at(1, Some(1))]);
    click(cx, x + 100., bottom - 20.);
    assert_eq!(take(), [click_at(1, None)], "a faixa inteira conta");
    press(cx, "home enter");
    assert_eq!(take(), [click_at(0, None)]);
}

#[gpui::test]
fn odd_data_does_not_break(cx: &mut TestAppContext) {
    let case = Rc::new(Cell::new(0));
    let current = case.clone();
    let (cx, _) = open(cx, move |_, _| {
        let line = |points: Vec<ChartPoint>| {
            LineChart::new("chart")
                .series(ChartSeries::new("a", points))
                .into_any_element()
        };
        let bars = |values: Vec<f64>| {
            BarChart::new("chart")
                .categories(["x", "y"])
                .series(BarSeries::new("a", values))
                .into_any_element()
        };
        match current.get() {
            0 => LineChart::new("chart").into_any_element(),
            1 => line(vec![]),
            2 => line(vec![on(1, 1, 5.)]),
            3 => line(vec![on(1, 1, 5.), on(2, 1, 5.)]),
            4 => line(vec![on(1, 1, f64::NAN), on(2, 1, f64::INFINITY)]),
            5 => line(vec![ChartPoint::new(f64::NAN, 1.), on(1, 1, 5.)]),
            6 => line(vec![on(1, 1, 5.), on(1, 1, 9.)]),
            7 => line(vec![on(1, 1, 1e300), on(2, 1, -1e300)]),
            8 => line(vec![on(1, 1, 0.), ChartPoint::new(1e300, 1.)]),
            9 => LineChart::new("chart")
                .series(uneven())
                .y_min(100.)
                .y_max(-100.)
                .into_any_element(),
            10 => LineChart::new("chart")
                .numeric_x()
                .series(ChartSeries::new(
                    "a",
                    vec![ChartPoint::new(0.1, 1.), ChartPoint::new(0.30001, 2.)],
                ))
                .into_any_element(),
            11 => BarChart::new("chart").into_any_element(),
            12 => bars(vec![]),
            13 => bars(vec![0., 0.]),
            14 => bars(vec![-3.]),
            15 => BarChart::new("chart")
                .categories((0..5000).map(|ix| ix.to_string()))
                .series(BarSeries::new("a", vec![3.; 5000]))
                .into_any_element(),
            16 => BarChart::new("chart")
                .horizontal(true)
                .categories((0..500).map(|ix| ix.to_string().repeat(40)))
                .series(BarSeries::new("a", vec![1e9; 500]))
                .into_any_element(),
            17 => PieChart::new("chart").into_any_element(),
            18 => PieChart::new("chart")
                .slice(PieSlice::new("a", -1.))
                .slice(PieSlice::new("b", f64::NAN))
                .slice(PieSlice::new("c", 0.))
                .into_any_element(),
            19 => line(vec![ChartPoint::new(1e20, 1.)]),
            20 => line(vec![
                ChartPoint::new(1e20, 1.),
                ChartPoint::new(1e20 + 3e7, 2.),
            ]),
            21 => line(vec![on(1, 1, -1e308), on(2, 1, 1e308)]),
            22 => LineChart::new("chart")
                .numeric_x()
                .series(ChartSeries::new("a", vec![ChartPoint::new(1e20, 1.)]))
                .y_min(f64::NAN)
                .into_any_element(),
            23 => BarChart::new("chart")
                .categories(["x"])
                .stacked(true)
                .series(BarSeries::new("a", [1e308]))
                .series(BarSeries::new("b", [1e308]))
                .into_any_element(),
            24 => PieChart::new("chart")
                .slice(PieSlice::new("a", 1e308))
                .slice(PieSlice::new("b", 1e308))
                .into_any_element(),
            _ => PieChart::new("chart")
                .slice(PieSlice::new("a", 1.))
                .into_any_element(),
        }
    });
    focus(cx);
    for ix in 0..=25 {
        case.set(ix);
        // Grande, estreito e sem espaço nenhum.
        for (width, height) in [(WIDTH, 400.), (90., 400.), (8., 20.)] {
            cx.simulate_resize(size(px(width), px(height)));
            hover(cx, width / 2., 100.);
            hover(cx, width / 2. + 1., 60.);
            press(cx, "home right end pageup escape");
        }
    }
}

/// Uma data nova entra antes da apontada: a dica segue o ponteiro, não o número.
#[gpui::test]
fn new_data_keeps_the_date_under_the_pointer(cx: &mut TestAppContext) {
    let more = Rc::new(Cell::new(false));
    let grown = more.clone();
    let (cx, _) = open(cx, move |_, _| {
        let xs: &[f64] = if grown.get() {
            &[0., 5., 10., 20.]
        } else {
            &[0., 10., 20.]
        };
        let points: Vec<_> = xs.iter().map(|x| ChartPoint::new(*x, 1.)).collect();
        LineChart::new("chart")
            .numeric_x()
            .series(ChartSeries::new("a", points))
            .into_any_element()
    });
    hover(cx, WIDTH * 0.52, 100.);
    assert_eq!(active(), 1.);
    more.set(true);
    settle(cx);
    assert_eq!(active(), 2.);
}

/// A série que sobrou continua podendo ser religada.
#[gpui::test]
fn the_last_series_can_come_back(cx: &mut TestAppContext) {
    let alone = Rc::new(Cell::new(false));
    let only = alone.clone();
    let (cx, _) = open(cx, move |_, _| {
        let chart = LineChart::new("chart").series(uneven());
        if only.get() {
            return chart.into_any_element();
        }
        chart
            .series(ChartSeries::new("b", vec![on(6, 1, 5.)]))
            .into_any_element()
    });
    let toggle = |cx: &mut VisualTestContext| {
        let at = part("chart/legend-0").bounds.center();
        click(cx, at.x.into(), at.y.into());
    };
    toggle(cx);
    alone.set(true);
    probe::clear();
    settle(cx);
    assert_eq!(part("chart/legend-0").value, Some(0.));
    toggle(cx);
    hover(cx, 300., 100.);
    assert!(active() >= 0.);
}

#[gpui::test]
fn a_chart_at_rest_asks_for_no_frames(cx: &mut TestAppContext) {
    let (cx, drawn) = open(cx, |_, _| {
        LineChart::new("chart").series(uneven()).into_any_element()
    });
    let frames = |cx: &mut VisualTestContext| {
        let before = drawn.get();
        for _ in 0..30 {
            cx.executor().advance_clock(Duration::from_millis(16));
            cx.run_until_parked();
        }
        drawn.get() - before
    };
    assert_eq!(frames(cx), 0, "parado");
    hover(cx, 300., 100.);
    assert_eq!(frames(cx), 0, "com a dica aberta");
    // Dentro da mesma data, o ponteiro não muda nada.
    let before = drawn.get();
    cx.simulate_mouse_move(point(px(304.), px(120.)), None, Modifiers::none());
    assert_eq!(drawn.get(), before);
}

/// 4 linhas de 5.000 pontos. A folga é grande (o computador pode estar
/// ocupado): o que ela pega é uma conta refeita a cada quadro.
#[gpui::test]
fn the_pointer_does_not_redo_a_long_line(cx: &mut TestAppContext) {
    let series: Vec<_> = (0..4)
        .map(|line| {
            let points: Arc<[ChartPoint]> = (0..5000)
                .map(|ix| {
                    let y = ((ix * 37 + line * 911) % 1000) as f64;
                    ChartPoint::new(ix as f64 * 86_400., y)
                })
                .collect();
            ChartSeries::new(line.to_string(), points)
        })
        .collect();
    let values = Rc::new(Cell::new(0));
    let asked = values.clone();
    let top = Rc::new(Cell::new(0.));
    let offset = top.clone();
    let (cx, _) = open(cx, move |_, _| {
        let asked = asked.clone();
        let chart = series
            .iter()
            .fold(LineChart::new("chart"), |chart, series| {
                chart.series(series.clone())
            })
            .format_value(move |value| {
                asked.set(asked.get() + 1);
                value.to_string()
            });
        div().pt(px(offset.get())).child(chart).into_any_element()
    });
    hover(cx, 200., 100.);
    values.set(0);
    let start = Instant::now();
    for ix in 0..60 {
        cx.simulate_mouse_move(
            point(px(200. + ix as f32), px(100.)),
            None,
            Modifiers::none(),
        );
        cx.update(|window, cx| window.draw(cx).clear(cx));
    }
    let each = start.elapsed() / 60;
    println!("quadro com o ponteiro andando: {each:?}");
    assert!(each < Duration::from_millis(40), "{each:?}");
    // Os textos do eixo e os da dica, e mais nada.
    assert!(values.get() < 60 * 40, "{} textos", values.get());
    // Rolando a página, só o traço muda de lugar.
    let start = Instant::now();
    for ix in 0..30 {
        top.set(ix as f32);
        cx.update(|window, cx| {
            window.refresh();
            window.draw(cx).clear(cx)
        });
    }
    let each = start.elapsed() / 30;
    println!("quadro rolando: {each:?}");
    assert!(each < Duration::from_millis(80), "{each:?}");
}
