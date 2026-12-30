//! Página Chart (extensão: o coss ui não tem gráficos).

use std::sync::{Arc, LazyLock};

use coss_gpui::kit::{
    AnyElement, App, FontWeight, IntoElement, ParentElement as _, SharedString, Styled as _,
    Window, div, px,
};
use coss_gpui::{
    ActiveTheme as _, BarChart, BarSeries, ChartCurve, ChartDate, ChartPoint, ChartSeries, Empty,
    EmptyHeader, Frame, FrameHeader, FramePanel, LineChart, PieChart, PieSlice,
};

use crate::page::{Block, Preview};

/// Números que parecem dados, sempre os mesmos.
struct Noise(u64);

impl Noise {
    /// De 0 a 1.
    fn next(&mut self) -> f64 {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        (self.0 >> 33) as f64 / (1u64 << 31) as f64
    }
}

/// `count` pontos a partir de `from`, a intervalos desiguais de até `days`.
fn walk(
    seed: u64,
    from: ChartDate,
    count: usize,
    days: f64,
    (start, drift, swing): (f64, f64, f64),
) -> Arc<[ChartPoint]> {
    let mut noise = Noise(seed);
    let (mut x, mut y) = (from.timestamp(), start);
    (0..count)
        .map(|_| {
            let point = ChartPoint::new(x, y.round());
            x += (1. + noise.next() * (days - 1.)).round() * 86_400.;
            y += drift + (noise.next() - 0.5) * swing;
            point
        })
        .collect()
}

type Lines = Vec<(&'static str, Arc<[ChartPoint]>)>;

static CHANNELS: LazyLock<Lines> = LazyLock::new(|| {
    let on = ChartDate::new;
    vec![
        ("Search", walk(7, on(2023, 2, 6), 46, 40., (2410., 7., 60.))),
        (
            "Direct",
            walk(21, on(2023, 5, 2), 34, 48., (2350., 4., 52.)),
        ),
        (
            "Social",
            walk(5, on(2023, 2, 20), 52, 34., (2520., -2., 64.)),
        ),
        (
            "Email",
            walk(11, on(2024, 1, 15), 26, 44., (2260., 6., 48.)),
        ),
    ]
});

static STORAGE: LazyLock<Lines> = LazyLock::new(|| {
    let on = ChartDate::new;
    vec![
        ("Photos", walk(3, on(2026, 1, 1), 24, 14., (420., 9., 60.))),
        (
            "Documents",
            walk(9, on(2026, 1, 1), 24, 14., (180., 5., 40.)),
        ),
    ]
});

static DENSE: LazyLock<Lines> = LazyLock::new(|| {
    let on = ChartDate::new;
    [("North", 1), ("South", 2), ("East", 3), ("West", 4)]
        .map(|(name, seed)| {
            let base = 400. + seed as f64 * 260.;
            (
                name,
                walk(seed * 31, on(2012, 1, 1), 5000, 1., (base, 0.04, 22.)),
            )
        })
        .into()
});

fn lines(chart: LineChart, series: &Lines) -> LineChart {
    series.iter().fold(chart, |chart, (name, points)| {
        chart.series(ChartSeries::new(*name, points.clone()))
    })
}

/// O gráfico num painel com título, como ele aparece num app.
fn panel(title: &'static str, about: &'static str, chart: impl IntoElement) -> AnyElement {
    div()
        .w_full()
        .child(
            Frame::new()
                .header(FrameHeader::new().title(title).description(about))
                .panel(FramePanel::new().child(chart)),
        )
        .into_any_element()
}

fn channels() -> AnyElement {
    let chart = LineChart::new("chart-lines").accessibility_label("Visits by channel");
    panel(
        "Visits by channel",
        "Each channel is measured on its own dates.",
        lines(chart, &CHANNELS).height(300.),
    )
}

fn single() -> AnyElement {
    let (name, points) = &CHANNELS[0];
    LineChart::new("chart-single")
        .accessibility_label("Visits from search")
        .series(ChartSeries::new(*name, points.clone()))
        .into_any_element()
}

fn area() -> AnyElement {
    lines(LineChart::new("chart-area"), &STORAGE)
        .accessibility_label("Storage used")
        .area(true)
        .curve(ChartCurve::Smooth)
        .y_min(0.)
        .format_value(|value| format!("{value} GB"))
        .into_any_element()
}

fn steps() -> AnyElement {
    let on = |month, day, price| ChartPoint::new(ChartDate::new(2026, month, day), price);
    LineChart::new("chart-steps")
        .accessibility_label("Price")
        .series(ChartSeries::new(
            "Price",
            vec![
                on(1, 8, 24.),
                on(3, 2, 29.),
                on(4, 20, 27.),
                on(8, 5, 35.),
                on(9, 14, 32.),
                on(12, 1, 32.),
            ],
        ))
        .curve(ChartCurve::Step)
        .dots(true)
        .format_value(|value| format!("${value}"))
        .into_any_element()
}

const YEARS: [&str; 8] = [
    "2019", "2020", "2021", "2022", "2023", "2024", "2025", "2026",
];

fn orders(id: &'static str) -> BarChart {
    BarChart::new(id)
        .categories(YEARS)
        .series(BarSeries::new(
            "Delivered",
            [310., 268., 402., 455., 521., 498., 610., 574.],
        ))
        .series(BarSeries::new(
            "Exchanged",
            [64., 51., 88., 73., 96., 110., 92., 105.],
        ))
        .series(BarSeries::new(
            "Returned",
            [120., 98., 141., 132., 158., 149., 171., 160.],
        ))
}

fn stacked(window: &mut Window, cx: &mut App) -> AnyElement {
    let picked = window.use_keyed_state("chart-stacked-picked", cx, |_, _| None::<usize>);
    let text = match *picked.read(cx) {
        Some(ix) => format!("Selected: {}", YEARS[ix]),
        None => "Click a bar to select its year.".into(),
    };
    let value = picked.read(cx).map_or(-1., |ix| ix as f32);
    let chart = orders("chart-stacked")
        .accessibility_label("Orders by year")
        .stacked(true)
        .on_click(move |bar, _, cx| {
            picked.update(cx, |picked, cx| {
                *picked = Some(bar.category);
                cx.notify();
            })
        });
    div()
        .flex()
        .flex_col()
        .gap(px(12.))
        .w_full()
        .child(chart)
        .child(
            div()
                .relative()
                .text_size(px(14.))
                .line_height(px(20.))
                .text_center()
                .text_color(cx.theme().muted_foreground)
                .child(text)
                .children(coss_gpui::probe::here(
                    || "chart-stacked/picked".into(),
                    "chart-picked",
                    coss_gpui::probe::square(),
                    Some(value),
                )),
        )
        .into_any_element()
}

fn horizontal() -> AnyElement {
    BarChart::new("chart-horizontal")
        .accessibility_label("Requests by region")
        .horizontal(true)
        .categories([
            "South America",
            "North America",
            "Western Europe",
            "Eastern Europe",
            "Southeast Asia and Oceania",
        ])
        .series(BarSeries::new("Requests", [482., 391., 356., 187., 94.]))
        .into_any_element()
}

fn balance() -> AnyElement {
    BarChart::new("chart-negative")
        .accessibility_label("Balance by month")
        .categories(["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug"])
        .series(BarSeries::new(
            "Balance",
            [42., 18., -12., -31., 6., 27., -8., 35.],
        ))
        .into_any_element()
}

const FILES: [(&str, f64); 5] = [
    ("Photos", 482.),
    ("Videos", 310.),
    ("Documents", 164.),
    ("Music", 92.),
    ("Other", 41.),
];

fn files(id: &'static str) -> PieChart {
    FILES.iter().fold(
        PieChart::new(id).accessibility_label("Storage by type"),
        |chart, (name, value)| chart.slice(PieSlice::new(*name, *value)),
    )
}

fn donut(cx: &App) -> AnyElement {
    let total: f64 = FILES.iter().map(|(_, value)| value).sum();
    let center = div()
        .flex()
        .flex_col()
        .items_center()
        .child(
            div()
                .text_size(px(24.))
                .line_height(px(32.))
                .font_weight(FontWeight::SEMIBOLD)
                .child(format!("{total}")),
        )
        .child(
            div()
                .text_size(px(12.))
                .line_height(px(16.))
                .text_color(cx.theme().muted_foreground)
                .child("GB used"),
        );
    files("chart-donut")
        .donut(true)
        .center(center)
        .into_any_element()
}

/// 1.284, com o ponto de milhar do português.
fn thousands(value: f64) -> String {
    let digits = format!("{:.0}", value.abs());
    let mut out = String::from(if value < 0. { "-" } else { "" });
    for (ix, digit) in digits.chars().enumerate() {
        if ix > 0 && (digits.len() - ix).is_multiple_of(3) {
            out.push('.');
        }
        out.push(digit);
    }
    out
}

fn translated() -> AnyElement {
    let names = ["Busca", "Direto"];
    CHANNELS
        .iter()
        .zip(names)
        .fold(
            LineChart::new("chart-text").accessibility_label("Visitas por canal"),
            |chart, ((_, points), name)| chart.series(ChartSeries::new(name, points.clone())),
        )
        .format_value(thousands)
        .format_date(|date, _| format!("{:02}/{}", date.month, date.year))
        .into_any_element()
}

fn dense() -> AnyElement {
    lines(LineChart::new("chart-dense"), &DENSE)
        .accessibility_label("Load by region")
        .into_any_element()
}

fn nothing() -> AnyElement {
    LineChart::new("chart-empty")
        .accessibility_label("Visits")
        .series(ChartSeries::new("Search", Vec::new()))
        .empty(
            Empty::new().header(
                EmptyHeader::new()
                    .title("No visits yet")
                    .description("The chart starts with the first one."),
            ),
        )
        .into_any_element()
}

fn one_point() -> AnyElement {
    LineChart::new("chart-one")
        .accessibility_label("Visits")
        .series(ChartSeries::new(
            "Search",
            vec![ChartPoint::new(ChartDate::new(2026, 5, 12), 2400.)],
        ))
        .into_any_element()
}

fn equal() -> AnyElement {
    let points = (1..=6)
        .map(|month| ChartPoint::new(ChartDate::new(2026, month, 1), 2400.))
        .collect::<Vec<_>>();
    LineChart::new("chart-equal")
        .accessibility_label("Visits")
        .series(ChartSeries::new(SharedString::from("Search"), points))
        // Uma série sem dado nenhum continua na legenda.
        .series(ChartSeries::new("Direct", Vec::new()))
        .into_any_element()
}

/// Um exemplo sozinho, para a bancada (`bench_chart`).
pub fn example(name: &str, window: &mut Window, cx: &mut App) -> Option<AnyElement> {
    Some(match name {
        "single" => single(),
        "lines" => channels(),
        "area" => area(),
        "stacked" => stacked(window, cx),
        "dense" => dense(),
        "donut" => donut(cx),
        "calendar" => crate::pages::activity_calendar::bench(),
        _ => return None,
    })
}

const WIDE: Option<f32> = Some(720.);

pub const BLOCKS: &[Block] = &[
    Block::Title {
        title: "Chart",
        description: "Lines, bars and pies, with the same axes, legend, tooltip and keyboard.",
    },
    Block::Preview(Preview {
        id: "chart-lines",
        width: WIDE,
        code: r#"LineChart::new("visits")
    .accessibility_label("Visits by channel")
    .series(ChartSeries::new("Search", search))
    .series(ChartSeries::new("Direct", direct))
    .series(ChartSeries::new("Social", social))
    .series(ChartSeries::new("Email", email))
    .height(300.)"#,
        render: |_, _, _| channels(),
    }),
    Block::Text(
        "Not part of coss ui: a coss-gpui extension, made of the ported Tooltip, Button, Table lines and focus ring. The series colors are new in the theme (`Theme::series`): the five `--chart` variables of coss are not told apart well enough, and change hue between light and dark.",
    ),
    Block::H2("Installation"),
    Block::Text("Part of `coss-gpui`; see the Button page for the dependency."),
    Block::H2("Usage"),
    Block::Code(
        "use coss_gpui::{BarChart, BarSeries, ChartDate, ChartPoint, ChartSeries, LineChart, PieChart, PieSlice};",
    ),
    Block::Code(
        r#"LineChart::new("visits")
    .accessibility_label("Visits")
    .series(ChartSeries::new("Search", vec![
        ChartPoint::new(ChartDate::new(2026, 1, 4), 1240.),
        ChartPoint::new(ChartDate::new(2026, 2, 19), 1322.),
    ]))"#,
    ),
    Block::Bullets(&[
        "A chart takes the width of its parent and is 256 px high, legend included; `height` sets another height and `full_height` takes the parent's.",
        "The x axis of a line is time, and the distance between two points is the time between them. `ChartDate` has no time zone: what you pass is what is shown. `numeric_x` makes it an axis of numbers.",
        "The legend appears with two or more series, and turns each one on and off. The others keep their colors.",
        "With the pointer over a line chart, the nearest date is marked and the tooltip shows every series. One without a point on that exact date shows its last value, in gray and without a dot.",
        "The tooltip of a stacked bar ends with the total; `total_label` names it.",
        "The name of a series is its identity in the legend: do not repeat it in the same chart.",
        "`NaN` breaks a line, and leaves a bar out.",
        "A long list of points is best passed as an `Arc<[ChartPoint]>`, which is not copied on every render.",
    ]),
    Block::H2("Keyboard"),
    Block::Bullets(&[
        "The chart is one stop of Tab, and each legend item is another.",
        "Left and Right go from point to point with the tooltip (Up and Down too, in horizontal bars), Page Up and Page Down go a tenth of the chart, Home and End go to the ends, Esc hides the tooltip.",
        "Enter on a bar is the same as a click.",
        "A screen reader hears the name of the chart and then each point: the date or category and the value of each series. Values held from an earlier date come last, in parentheses.",
    ]),
    Block::H2("Layout rules"),
    Block::Bullets(&[
        "The marks of the value axis are round (1, 2 or 5 times a power of ten). A line does not start at zero, bars always do; `y_min` and `y_max` fix an end.",
        "The labels below never touch: with less room there are fewer of them, 12 px apart, and two in a row never say the same.",
        "Lines are 2 px. Bars take 70% of their slot, up to 40 px, with 2 px between the ones that would touch; only the outer end is rounded.",
        "The tooltip stays 12 px to the right of the point, or to the left when there is no room.",
        "The marked line, its dots and the tooltip glide from point to point, at the same speed on any monitor.",
        "The entrance takes 400 ms and is skipped with reduced motion. A chart at rest asks for no frames.",
    ]),
    Block::H2("Examples"),
    Block::H3("One series"),
    Block::Preview(Preview {
        id: "chart-single",
        width: WIDE,
        code: r#"LineChart::new("visits")
    .accessibility_label("Visits from search")
    .series(ChartSeries::new("Search", points))"#,
        render: |_, _, _| single(),
    }),
    Block::H3("Area"),
    Block::Preview(Preview {
        id: "chart-area",
        width: WIDE,
        code: r#"LineChart::new("storage")
    .series(ChartSeries::new("Photos", photos))
    .series(ChartSeries::new("Documents", documents))
    .area(true)
    .curve(ChartCurve::Smooth)
    .y_min(0.)
    .format_value(|value| format!("{value} GB"))"#,
        render: |_, _, _| area(),
    }),
    Block::H3("Steps"),
    Block::Text("For a value that holds until the next change, with a dot on each one."),
    Block::Preview(Preview {
        id: "chart-steps",
        width: WIDE,
        code: r#"LineChart::new("price")
    .series(ChartSeries::new("Price", changes))
    .curve(ChartCurve::Step)
    .dots(true)
    .format_value(|value| format!("${value}"))"#,
        render: |_, _, _| steps(),
    }),
    Block::H3("Stacked bars"),
    Block::Preview(Preview {
        id: "chart-stacked",
        width: WIDE,
        code: r#"BarChart::new("orders")
    .categories(["2019", "2020", "2021", "2022", "2023", "2024", "2025", "2026"])
    .series(BarSeries::new("Delivered", delivered))
    .series(BarSeries::new("Exchanged", exchanged))
    .series(BarSeries::new("Returned", returned))
    .stacked(true)
    .on_click(move |bar, _, cx| select(bar.category, cx))"#,
        render: |_, window, cx| stacked(window, cx),
    }),
    Block::H3("Grouped bars"),
    Block::Preview(Preview {
        id: "chart-grouped",
        width: WIDE,
        code: r#"BarChart::new("orders")
    .categories(years)
    .series(BarSeries::new("Delivered", delivered))
    .series(BarSeries::new("Exchanged", exchanged))
    .series(BarSeries::new("Returned", returned))"#,
        render: |_, _, _| {
            orders("chart-grouped")
                .accessibility_label("Orders by year")
                .into_any_element()
        },
    }),
    Block::H3("Horizontal bars"),
    Block::Text("For long names, which are cut at 40% of the width."),
    Block::Preview(Preview {
        id: "chart-horizontal",
        width: WIDE,
        code: r#"BarChart::new("requests")
    .horizontal(true)
    .categories(regions)
    .series(BarSeries::new("Requests", [482., 391., 356., 187., 94.]))"#,
        render: |_, _, _| horizontal(),
    }),
    Block::H3("Negative values"),
    Block::Preview(Preview {
        id: "chart-negative",
        width: WIDE,
        code: r#"BarChart::new("balance")
    .categories(months)
    .series(BarSeries::new("Balance", [42., 18., -12., -31., 6., 27., -8., 35.]))"#,
        render: |_, _, _| balance(),
    }),
    Block::H3("Donut"),
    Block::Preview(Preview {
        id: "chart-donut",
        width: Some(420.),
        code: r#"PieChart::new("storage")
    .slice(PieSlice::new("Photos", 482.))
    .slice(PieSlice::new("Videos", 310.))
    .slice(PieSlice::new("Documents", 164.))
    .slice(PieSlice::new("Music", 92.))
    .slice(PieSlice::new("Other", 41.))
    .donut(true)
    .center(total)"#,
        render: |_, _, cx| donut(cx),
    }),
    Block::H3("Pie"),
    Block::Text("To compare close values, a bar chart says more."),
    Block::Preview(Preview {
        id: "chart-pie",
        width: Some(420.),
        code: r#"PieChart::new("storage")
    .slice(PieSlice::new("Photos", 482.))
    .slice(PieSlice::new("Videos", 310.))"#,
        render: |_, _, _| files("chart-pie").into_any_element(),
    }),
    Block::H3("Another language"),
    Block::Text("The app writes every number and date. The default is `2026-05` and `1284`."),
    Block::Preview(Preview {
        id: "chart-text",
        width: WIDE,
        code: r#"LineChart::new("visitas")
    .series(ChartSeries::new("Busca", busca))
    .series(ChartSeries::new("Direto", direto))
    .format_value(thousands) // 1.284
    .format_date(|date, _| format!("{:02}/{}", date.month, date.year))"#,
        render: |_, _, _| translated(),
    }),
    Block::H3("20,000 points"),
    Block::Text(
        "Four lines of 5,000 points. Only what the screen can show is drawn: the first, lowest, highest and last point of each column of pixels.",
    ),
    Block::Preview(Preview {
        id: "chart-dense",
        width: WIDE,
        code: r#"LineChart::new("load")
    .series(ChartSeries::new("North", north)) // Arc<[ChartPoint]>
    .series(ChartSeries::new("South", south))
    .series(ChartSeries::new("East", east))
    .series(ChartSeries::new("West", west))"#,
        render: |_, _, _| dense(),
    }),
    Block::H3("No data"),
    Block::Preview(Preview {
        id: "chart-empty",
        width: WIDE,
        code: r#"LineChart::new("visits")
    .series(ChartSeries::new("Search", Vec::new()))
    .empty(Empty::new().header(EmptyHeader::new().title("No visits yet")))"#,
        render: |_, _, _| nothing(),
    }),
    Block::H3("One point"),
    Block::Preview(Preview {
        id: "chart-one",
        width: WIDE,
        code: r#"LineChart::new("visits")
    .series(ChartSeries::new("Search", vec![
        ChartPoint::new(ChartDate::new(2026, 5, 12), 2400.),
    ]))"#,
        render: |_, _, _| one_point(),
    }),
    Block::H3("Equal values"),
    Block::Text("The line stays in the middle. The second series has no points."),
    Block::Preview(Preview {
        id: "chart-equal",
        width: WIDE,
        code: r#"LineChart::new("visits")
    .series(ChartSeries::new("Search", equal))
    .series(ChartSeries::new("Direct", Vec::new()))"#,
        render: |_, _, _| equal(),
    }),
];
