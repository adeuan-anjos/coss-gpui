//! Página Activity Calendar (extensão: o coss ui não tem gráficos).

use std::sync::{Arc, LazyLock};

use coss_gpui::kit::{
    AnyElement, App, IntoElement, ParentElement as _, Styled as _, Window, div, px,
};
use coss_gpui::{ActiveTheme as _, ActivityCalendar, ChartDate, Frame, FrameHeader, FramePanel};

use crate::page::{Block, Preview};

type Days = Arc<[(ChartDate, u32)]>;

/// Um ano que parece de alguém: pausas, semanas cheias, mais no fim de semana.
static YEAR: LazyLock<Days> = LazyLock::new(|| {
    let first = ChartDate::new(2026, 1, 1).timestamp();
    let mut seed = 11_u64;
    let mut next = move || {
        seed = seed
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        (seed >> 33) as f64 / (1u64 << 31) as f64
    };
    (0..365)
        .filter_map(|day| {
            let season = 0.5 + 0.5 * (day as f64 / 29.).sin();
            let weekend = if matches!((day + 4) % 7, 0 | 6) {
                1.6
            } else {
                1.
            };
            let (played, amount) = (next() < 0.35 + 0.5 * season, next());
            let count = (amount * amount * 14. * (0.4 + season) * weekend).ceil() as u32;
            let date = ChartDate::from_timestamp(first + day as f64 * 86_400.);
            played.then_some((date, count))
        })
        .collect()
});

const MONTHS: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];
const WEEKDAYS: [&str; 7] = ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"];

fn told(date: ChartDate, count: u32) -> String {
    let games = match count {
        0 => "No games".into(),
        1 => "1 game".into(),
        count => format!("{count} games"),
    };
    format!(
        "{games} on {} {}",
        MONTHS[date.month as usize - 1],
        date.day
    )
}

fn calendar(id: &'static str) -> ActivityCalendar {
    ActivityCalendar::new(id, 2026, YEAR.clone())
        .accessibility_label("Games in 2026")
        .months(MONTHS)
        .weekdays(WEEKDAYS)
        .legend("Less", "More")
        .tooltip(told)
}

fn hero(window: &mut Window, cx: &mut App) -> AnyElement {
    let picked = window.use_keyed_state("activity-picked", cx, |_, _| None::<(ChartDate, u32)>);
    let (text, value) = match *picked.read(cx) {
        Some((date, count)) => (told(date, count), date.month * 100 + date.day),
        None => ("Click a day to see its games.".into(), 0),
    };
    let calendar = calendar("activity").on_click(move |date, count, _, cx| {
        picked.update(cx, |picked, cx| {
            *picked = Some((date, count));
            cx.notify();
        })
    });
    let line = div()
        .relative()
        .text_size(px(14.))
        .line_height(px(20.))
        .text_color(cx.theme().muted_foreground)
        .child(text)
        .children(coss_gpui::probe::here(
            || "activity/picked".into(),
            "activity-picked",
            coss_gpui::probe::square(),
            Some(value as f32),
        ));
    let panel = div()
        .flex()
        .flex_col()
        .gap(px(12.))
        .child(calendar)
        .child(line);
    div()
        .w_full()
        .child(
            Frame::new()
                .header(
                    FrameHeader::new()
                        .title("Games in 2026")
                        .description("Every day of the year, darker with more games."),
                )
                .panel(FramePanel::new().child(panel)),
        )
        .into_any_element()
}

/// Para a bancada: os dias na altura em que o ponteiro dela passa.
pub fn bench() -> AnyElement {
    let calendar = calendar("activity-bench").on_click(|_, _, _, _| {});
    div().pt(px(60.)).child(calendar).into_any_element()
}

fn own_scale(cx: &App) -> AnyElement {
    calendar("activity-cuts")
        .color(cx.theme().success)
        .cuts([1, 3, 6, 10])
        .into_any_element()
}

fn translated() -> AnyElement {
    ActivityCalendar::new("activity-text", 2026, YEAR.clone())
        .accessibility_label("Partidas em 2026")
        .months([
            "jan", "fev", "mar", "abr", "mai", "jun", "jul", "ago", "set", "out", "nov", "dez",
        ])
        .weekdays(["dom", "seg", "ter", "qua", "qui", "sex", "sáb"])
        .monday_first(true)
        .legend("Menos", "Mais")
        .tooltip(|date, count| {
            let games = if count == 1 { "partida" } else { "partidas" };
            format!("{count} {games} em {:02}/{:02}", date.day, date.month)
        })
        .into_any_element()
}

const WIDE: Option<f32> = Some(860.);

pub const BLOCKS: &[Block] = &[
    Block::Title {
        title: "Activity Calendar",
        description: "A year at a glance: one square per day, darker where more happened.",
    },
    Block::Preview(Preview {
        id: "activity-hero",
        width: WIDE,
        code: r#"ActivityCalendar::new("games", 2026, days)
    .accessibility_label("Games in 2026")
    .months(["Jan", "Feb", "Mar", "Apr", "May", "Jun",
             "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"])
    .weekdays(["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"])
    .legend("Less", "More")
    .tooltip(|date, count| format!("{count} games on {}/{}", date.month, date.day))
    .on_click(move |date, count, _, cx| select(date, count, cx))"#,
        render: |_, window, cx| hero(window, cx),
    }),
    Block::Text(
        "Not part of coss ui: a coss-gpui extension, one more of the charts, with their tooltip, keyboard and focus ring. An empty day has the color of the track of Progress.",
    ),
    Block::H2("Installation"),
    Block::Text("Part of `coss-gpui`; see the Button page for the dependency."),
    Block::H2("Usage"),
    Block::Code("use coss_gpui::{ActivityCalendar, ChartDate};"),
    Block::Code(
        r#"ActivityCalendar::new("games", 2026, vec![
    (ChartDate::new(2026, 3, 5), 4),
    (ChartDate::new(2026, 3, 6), 1),
])"#,
    ),
    Block::Bullets(&[
        "Pass only the days that have something, in any order. The same day twice adds up, and a day of another year is left out.",
        "Every text comes from the app: without `months`, `weekdays` or `legend`, that part is not there. The names of the week always start on Sunday, also with `monday_first`.",
        "`tooltip` writes the text of a day, which is also what a screen reader hears. Without it, the date and the number: `2026-03-05: 4`.",
        "Each of the four levels of color is a quarter of the busiest day. `cuts` sets where each one starts, so that two calendars can be compared.",
        "`on_click` reports the date and the number, also for an empty day.",
        "The list is best passed as an `Arc<[(ChartDate, u32)]>`, which is not copied on every render.",
    ]),
    Block::H2("Keyboard"),
    Block::Bullets(&[
        "The calendar is one stop of Tab. When it scrolls, the scroll area is another.",
        "Up and Down go from day to day, Left and Right from week to week, Page Up and Page Down from month to month, Home and End to the ends of the year. A day out of view scrolls into it.",
        "Enter is the same as a click, and Esc hides the tooltip.",
    ]),
    Block::H2("Layout rules"),
    Block::Bullets(&[
        "It takes the width of its parent, and the height follows from it: seven rows of squares, 3 px apart.",
        "A square is never smaller than 8 px. With less room than that, the year scrolls sideways, faded at the end that has more (into `surface`), and the names of the weekdays stay in place.",
        "The gaps are all equal in pixels of the monitor. What is left of the width goes to the squares, some of them one pixel wider.",
        "The name of a month is over the week of its first day, and is left out when it would touch the previous one.",
        "The tooltip stays 6 px above the day, or below it when there is no room.",
        "The whole year is one element, painted again only when the data, the size or the place changes.",
    ]),
    Block::H2("Examples"),
    Block::H3("Color and levels"),
    Block::Text("One color, and the number each level starts at."),
    Block::Preview(Preview {
        id: "activity-cuts",
        width: WIDE,
        code: r#"ActivityCalendar::new("games", 2026, days)
    .color(cx.theme().success)
    .cuts([1, 3, 6, 10])"#,
        render: |_, _, cx| own_scale(cx),
    }),
    Block::H3("Little room"),
    Block::Text("Narrower than 8 px a day: it scrolls sideways."),
    Block::Preview(Preview {
        id: "activity-narrow",
        width: Some(420.),
        code: r#"div().w(px(420.)).child(ActivityCalendar::new("games", 2026, days))"#,
        render: |_, _, _| calendar("activity-narrow").into_any_element(),
    }),
    Block::H3("Another language"),
    Block::Text("With the week starting on Monday."),
    Block::Preview(Preview {
        id: "activity-text",
        width: WIDE,
        code: r#"ActivityCalendar::new("partidas", 2026, dias)
    .months(["jan", "fev", /* … */ "dez"])
    .weekdays(["dom", "seg", "ter", "qua", "qui", "sex", "sáb"])
    .monday_first(true)
    .legend("Menos", "Mais")
    .tooltip(|date, count| format!("{count} partidas em {:02}/{:02}", date.day, date.month))"#,
        render: |_, _, _| translated(),
    }),
    Block::H3("No data"),
    Block::Preview(Preview {
        id: "activity-empty",
        width: WIDE,
        code: r#"ActivityCalendar::new("games", 2028, Vec::new())
    .months(months)
    .weekdays(weekdays)"#,
        render: |_, _, _| {
            ActivityCalendar::new("activity-empty", 2028, Vec::new())
                .accessibility_label("Games in 2028")
                .months(MONTHS)
                .weekdays(WEEKDAYS)
                .into_any_element()
        },
    }),
];
