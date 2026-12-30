//! O calendário de atividade com o mouse e o teclado de verdade, numa janela de
//! teste.

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::Duration;

use coss_gpui::kit::{
    AnyElement, App, Context, Hsla, InteractiveElement as _, IntoElement, Modifiers, MouseButton,
    ParentElement as _, Render, Styled as _, Window, div, point, px, rgb, size,
};
use coss_gpui::{ActivityCalendar, ChartDate, probe};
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
    part("year/plot").value.unwrap()
}

fn part(key: &str) -> probe::Part {
    let found = probe::parts().into_iter().find(|part| part.key == key);
    found.unwrap_or_else(|| panic!("sem a parte {key}"))
}

const MONTHS: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];
const WEEKDAYS: [&str; 7] = ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"];
/// A linha dos meses.
const TOP: f32 = 20.;

fn on(month: u32, day: u32, count: u32) -> (ChartDate, u32) {
    (ChartDate::new(2026, month, day), count)
}

type Clicks = Rc<RefCell<Vec<(u32, u32, u32)>>>;

fn logged(calendar: ActivityCalendar, clicks: &Clicks) -> ActivityCalendar {
    let log = clicks.clone();
    calendar.on_click(move |date, count, _, _| {
        log.borrow_mut().push((date.month, date.day, count));
    })
}

/// O meio do dia na coluna e na linha, numa área de `columns` colunas.
fn middle(columns: f32, column: f32, row: f32) -> (f32, f32) {
    let area = part("year/plot").bounds;
    let step = (f32::from(area.size.width) + 3.) / columns;
    (
        f32::from(area.left()) + step * column + step / 2. - 1.5,
        f32::from(area.top()) + TOP + step * row + step / 2. - 1.5,
    )
}

/// 2026 começa numa quinta e acaba noutra: os cantos fora do ano não são nada.
#[gpui::test]
fn a_click_reports_the_day_under_it(cx: &mut TestAppContext) {
    let clicks = Clicks::default();
    let log = clicks.clone();
    let monday = Rc::new(Cell::new(false));
    let first = monday.clone();
    let (cx, _) = open(cx, move |_, _| {
        // Fora de ordem, repetido, de outro ano e de um dia que não existe.
        let days = vec![
            on(12, 31, 7),
            on(1, 1, 2),
            on(1, 1, 3),
            on(2, 31, 50),
            on(13, 1, 50),
            on(0, 0, 50),
            (ChartDate::new(2025, 1, 1), 50),
            (ChartDate::new(2026, 3, 1).at(23, 59, 59), 4),
        ];
        let calendar = ActivityCalendar::new("year", 2026, days)
            .months(MONTHS)
            .weekdays(WEEKDAYS)
            .monday_first(first.get());
        logged(calendar, &log).into_any_element()
    });
    cx.simulate_resize(size(px(900.), px(400.)));
    settle(cx);
    let take = || std::mem::take(&mut *clicks.borrow_mut());
    let mut at = |column, row| {
        let (x, y) = middle(53., column, row);
        click(cx, x, y);
        take()
    };
    assert_eq!(at(0., 3.), [], "31 de dezembro de 2025");
    assert_eq!(at(0., 4.), [(1, 1, 5)]);
    assert_eq!(at(1., 0.), [(1, 4, 0)], "um dia vazio também conta");
    assert_eq!(at(9., 0.), [(3, 1, 4)]);
    assert_eq!(at(52., 4.), [(12, 31, 7)]);
    assert_eq!(at(52., 5.), [], "2027");
    monday.set(true);
    settle(cx);
    let mut at = |column, row| {
        let (x, y) = middle(53., column, row);
        click(cx, x, y);
        take()
    };
    assert_eq!(at(0., 3.), [(1, 1, 5)]);
    assert_eq!(at(8., 6.), [(3, 1, 4)]);
}

#[gpui::test]
fn the_keys_walk_days_weeks_and_months(cx: &mut TestAppContext) {
    let clicks = Clicks::default();
    let log = clicks.clone();
    let (cx, _) = open(cx, move |_, _| {
        logged(
            ActivityCalendar::new("year", 2026, vec![on(1, 31, 6)]),
            &log,
        )
        .into_any_element()
    });
    cx.simulate_resize(size(px(900.), px(400.)));
    focus(cx);
    assert_eq!(active(), -1.);
    let mut go = |keys: &str| {
        press(cx, keys);
        active()
    };
    assert_eq!(go("right"), 0.);
    assert_eq!(go("left"), 0., "não há semana antes");
    assert_eq!(go("up"), 0.);
    assert_eq!(go("right"), 7.);
    assert_eq!(go("down down"), 9.);
    assert_eq!(go("end"), 364.);
    assert_eq!(go("right"), 364.);
    assert_eq!(go("down"), 364.);
    assert_eq!(go("pagedown"), 364.);
    assert_eq!(go("pageup"), 333., "30 de novembro");
    assert_eq!(go("home"), 0.);
    assert_eq!(go("down ".repeat(30).trim()), 30., "31 de janeiro");
    assert_eq!(go("enter"), 30.);
    assert_eq!(std::mem::take(&mut *clicks.borrow_mut()), [(1, 31, 6)]);
    assert_eq!(go("pagedown"), 58., "28 de fevereiro");
    assert_eq!(go("escape"), -1.);
}

/// Os quadradinhos do ano, em pixels do monitor: esquerda, alto, largura,
/// altura e cor.
fn cells(cx: &mut VisualTestContext) -> Vec<([f32; 4], Hsla)> {
    let quads = cx.update(|window, _| window.painted_quads());
    let of = |quad: &gpui::Quad| {
        let bounds = quad.bounds;
        let cell = [
            bounds.origin.x.as_f32(),
            bounds.origin.y.as_f32(),
            bounds.size.width.as_f32(),
            bounds.size.height.as_f32(),
        ];
        quad.background.as_solid().map(|color| (cell, color))
    };
    // O GPUI pinta o meio e as bordas de um canto redondo em separado, cada um
    // com a caixa inteira.
    let mut cells: Vec<_> = quads.iter().filter_map(of).collect();
    cells.dedup();
    cells
}

/// Um quadradinho por dia, em pixels inteiros, com o mesmo vão entre todos, da
/// borda esquerda à direita.
#[gpui::test]
fn the_year_fills_the_width(cx: &mut TestAppContext) {
    let year = Rc::new(Cell::new(2026));
    let shown = year.clone();
    let (cx, _) = open(cx, move |_, _| {
        ActivityCalendar::new("year", shown.get(), Vec::new()).into_any_element()
    });
    let scale = cx.update(|window, _| window.scale_factor());
    // 2028 é bissexto e começa num sábado: 54 semanas.
    for (of, days) in [(2026, 365), (2028, 366), (2000, 366), (-4, 366)] {
        year.set(of);
        for wide in [720., 733.5, 901., 1400.] {
            cx.simulate_resize(size(px(wide), px(500.)));
            settle(cx);
            let cells = cells(cx);
            assert_eq!(cells.len(), days, "{of} em {wide}");
            let gap = (3. * scale).round();
            for ([x, y, w, h], _) in &cells {
                assert!([x, y, w, h].iter().all(|v| v.fract() == 0.), "{of} {wide}");
                assert!((w - h).abs() <= 1., "{w} x {h}");
            }
            let mut columns: Vec<_> = cells.iter().map(|(cell, _)| (cell[0], cell[2])).collect();
            columns.dedup();
            for pair in columns.windows(2) {
                assert_eq!(pair[1].0 - pair[0].0 - pair[0].1, gap, "{of} {wide}");
            }
            let last = columns.last().unwrap();
            assert_eq!(columns[0].0, 0.);
            assert_eq!(last.0 + last.1, (wide * scale).floor(), "{of} {wide}");
        }
    }
}

#[gpui::test]
fn the_levels_follow_the_cuts(cx: &mut TestAppContext) {
    let cuts = Rc::new(Cell::new(None));
    let given = cuts.clone();
    let color: Hsla = rgb(0x112233).into();
    let (cx, _) = open(cx, move |_, _| {
        let days = (1..=20).map(|day| on(1, day, day - 1)).collect::<Vec<_>>();
        let calendar = ActivityCalendar::new("year", 2026, days).color(color);
        match given.get() {
            Some(cuts) => calendar.cuts(cuts).into_any_element(),
            None => calendar.into_any_element(),
        }
    });
    cx.simulate_resize(size(px(900.), px(400.)));
    settle(cx);
    // Quantos dias seguidos em cada cor, de janeiro em diante.
    let runs = |cx: &mut VisualTestContext| {
        let cells = cells(cx);
        let mut runs: Vec<(Hsla, usize)> = Vec::new();
        for (_, of) in &cells[..20] {
            match runs.last_mut() {
                Some((last, count)) if last == of => *count += 1,
                _ => runs.push((*of, 1)),
            }
        }
        assert_eq!(cells[0].1, cells[300].1, "zero é um dia vazio");
        runs
    };
    let count = |runs: &[(Hsla, usize)]| runs.iter().map(|run| run.1).collect::<Vec<_>>();
    // O maior é 19: até 4, até 9, até 14 e o resto.
    let quarters = runs(cx);
    assert_eq!(count(&quarters), [1, 4, 5, 5, 5]);
    let full = quarters[4].0;
    assert!(
        (full.l - color.l).abs() < 0.01,
        "o mais cheio é a própria cor"
    );
    cuts.set(Some([2, 3, 4, 10]));
    settle(cx);
    assert_eq!(count(&runs(cx)), [2, 1, 1, 6, 10]);
}

/// Estreito, o calendário rola, e o dia das setas entra na área.
#[gpui::test]
fn a_narrow_year_scrolls_to_the_day(cx: &mut TestAppContext) {
    let (cx, _) = open(cx, |_, _| {
        div()
            .w(px(300.))
            .child(
                ActivityCalendar::new("year", 2026, vec![on(1, 1, 1)])
                    .months(MONTHS)
                    .weekdays(WEEKDAYS),
            )
            .into_any_element()
    });
    let plot = || part("year/plot").bounds;
    let (left, wide) = (plot().left(), plot().size.width);
    assert!(wide >= px(570.), "{wide:?}");
    // A área que rola é a primeira parada do Tab.
    focus(cx);
    focus(cx);
    press(cx, "end");
    assert_eq!(active(), 364.);
    assert!((plot().right() - px(300.)).abs() < px(1.), "{:?}", plot());
    press(cx, "home");
    assert_eq!(active(), 0.);
    assert!((plot().left() - left).abs() < px(1.), "{:?}", plot());
}

#[gpui::test]
fn a_screen_reader_hears_the_day(cx: &mut TestAppContext) {
    let own = Rc::new(Cell::new(false));
    let told = own.clone();
    let (cx, _) = open(cx, move |_, _| {
        let calendar = ActivityCalendar::new("year", 2026, vec![on(1, 1, 4)])
            .accessibility_label("Games in 2026");
        if told.get() {
            calendar
                .tooltip(|date, count| format!("{count} games, {}/{}", date.month, date.day))
                .into_any_element()
        } else {
            calendar.into_any_element()
        }
    });
    // Largo o bastante para não rolar.
    cx.simulate_resize(size(px(900.), px(400.)));
    cx.simulate_accessibility_activation();
    focus(cx);
    press(cx, "home");
    let hears = |cx: &mut VisualTestContext, text: &str| {
        settle(cx);
        let tree = cx
            .update(|window, _| window.debug_a11y_tree_json())
            .unwrap();
        assert!(tree.contains(text), "{text}: {tree}");
    };
    hears(cx, "Games in 2026");
    hears(cx, "2026-01-01: 4");
    own.set(true);
    hears(cx, "4 games, 1/1");
}

#[gpui::test]
fn odd_data_does_not_break(cx: &mut TestAppContext) {
    let year = Rc::new(Cell::new(0));
    let shown = year.clone();
    let (cx, _) = open(cx, move |_, _| {
        let year = shown.get();
        ActivityCalendar::new(
            "year",
            year,
            vec![
                (ChartDate::new(year, 6, 1), u32::MAX),
                (ChartDate::new(year, 6, 1), u32::MAX),
                (ChartDate::new(year, u32::MAX, u32::MAX), 1),
            ],
        )
        .months(MONTHS.map(|name| name.repeat(30)))
        .weekdays(["a\nb"])
        .cuts([9, 0, 3, u32::MAX])
        .legend("", "")
        .into_any_element()
    });
    focus(cx);
    for of in [0, 1, i32::MAX, i32::MIN, 1970, 1582] {
        year.set(of);
        for (width, height) in [(900., 400.), (90., 400.), (8., 20.), (1., 1.)] {
            cx.simulate_resize(size(px(width), px(height)));
            hover(cx, width / 2., 60.);
            press(cx, "home right end pageup down escape");
        }
    }
}
