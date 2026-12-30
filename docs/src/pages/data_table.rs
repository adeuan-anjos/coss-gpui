//! Data Table — extensão do coss-gpui: a Table para milhões de linhas.

use coss_gpui::kit::{
    AnyElement, App, AppContext as _, Entity, Hsla, IntoElement, ParentElement as _, SharedString,
    Styled as _, Window, div, px,
};
use coss_gpui::{
    ActiveTheme as _, BarPart, CellTone, DataTable, DataTableState, IconName, MenuItem, RowCells,
    RowSet, Switch, TableColumn, TableSort,
};

use crate::page::{Block, Preview};
use crate::pages::util::MONO;

const FAMILY: &[&str] = &[
    "Almeida", "Bauer", "Castro", "Dvorak", "Eriksen", "Farias", "Galli", "Horvat", "Ibarra",
    "Jansen", "Klein", "Lopes", "Moreau", "Nunes", "Olsen", "Prado", "Quintana", "Ricci", "Sousa",
    "Toth",
];
const GIVEN: &[&str] = &[
    "Ada", "Bruno", "Clara", "Davi", "Elisa", "Felix", "Greta", "Hugo", "Ivo", "Júlia", "Karl",
    "Lia", "Marta", "Nils", "Olga", "Paulo",
];
const EVENTS: &[&str] = &[
    "Winter Open",
    "City Team League",
    "Riverside Masters",
    "Club Championship",
    "Rapid Weekend, group B",
];
const RESULTS: &[&str] = &["1-0", "½-½", "0-1"];

/// O texto da linha `ix`, inventado a partir do número dela: nada fica
/// guardado, como num banco de dados em disco.
pub fn game(ix: usize, row: &mut RowCells, _: &mut App) {
    let mut seed = ix as u64 ^ 0x9e37_79b9_7f4a_7c15;
    let mut next = |count: usize| {
        seed = (seed ^ (seed >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        seed ^= seed >> 27;
        (seed >> 8) as usize % count
    };
    row.push((ix + 1).to_string());
    for _ in 0..2 {
        let (family, given) = (FAMILY[next(FAMILY.len())], GIVEN[next(GIVEN.len())]);
        row.push(format!("{family}, {given}"));
        row.push((1900 + next(800)).to_string());
    }
    row.push(RESULTS[next(RESULTS.len())]);
    row.push(format!(
        "{}{:02}",
        (b'A' + next(5) as u8) as char,
        next(100)
    ));
    row.push(EVENTS[next(EVENTS.len())]);
}

/// As colunas do exemplo, também na bancada (`bench_table.rs`).
pub fn games(id: &'static str, state: &Entity<DataTableState>) -> DataTable {
    columns(0.).into_iter().fold(
        DataTable::new(id, state)
            .accessibility_label("Games")
            .selectable(true)
            .rows(game),
        DataTable::column,
    )
}

/// `room`: a mais nas estreitas, para o chevron da ordem ao lado do título.
fn columns(room: f32) -> [TableColumn; 8] {
    let number = |title, width| {
        TableColumn::new(title)
            .width(width)
            .muted()
            .font_family(MONO)
    };
    [
        number("#", 90.).text_right().opacity(0.72),
        TableColumn::new("White").min_width(120.),
        number("Elo", 56. + room).text_right(),
        TableColumn::new("Black").min_width(120.),
        number("Elo", 56. + room).text_right(),
        number("Result", 64. + room),
        number("ECO", 52. + room),
        TableColumn::new("Event").flex(1.2).min_width(180.),
    ]
}

fn state(
    id: &'static str,
    rows: usize,
    window: &mut Window,
    cx: &mut App,
) -> Entity<DataTableState> {
    window
        .use_keyed_state(id, cx, |_, cx| cx.new(|cx| DataTableState::new(rows, cx)))
        .read(cx)
        .clone()
}

/// O fundo de uma vitrine da documentação, atrás da tabela.
fn behind(cx: &App) -> Hsla {
    let theme = cx.theme();
    if theme.is_dark {
        theme.background
    } else {
        theme.sidebar
    }
}

fn hero(window: &mut Window, cx: &mut App) -> AnyElement {
    let table = state("data-table-games", 10_000_000, window, cx);
    let opened = window.use_keyed_state("data-table-opened", cx, |_, _| None::<usize>);
    let muted = cx.theme().muted_foreground;
    let checked = table.read(cx).checked().len();
    let status: SharedString = match *opened.read(cx) {
        Some(ix) => format!("Opened game {}. {checked} selected.", ix + 1).into(),
        None => format!("Double-click or press Enter to open a game. {checked} selected.").into(),
    };
    div()
        .w_full()
        .flex()
        .flex_col()
        .gap(px(12.))
        .child(
            div().h(px(460.)).child(
                games("data-table", &table)
                    .resizable(true)
                    .reorderable(true)
                    .multi_select(true)
                    .scroll_x(true)
                    .scroll_fade(true)
                    .surface(behind(cx))
                    .on_open(move |ix, _, cx| {
                        opened.update(cx, |opened, cx| {
                            *opened = Some(ix);
                            cx.notify();
                        })
                    }),
            ),
        )
        .child(
            div()
                .text_size(px(12.))
                .line_height(px(16.))
                .text_color(muted)
                .child(status),
        )
        .into_any_element()
}

/// O que o menu fez por último, e com quantas partidas.
fn row_menu(window: &mut Window, cx: &mut App) -> AnyElement {
    let table = state("data-table-menu-state", SOME, window, cx);
    let done = window.use_keyed_state("data-table-menu-done", cx, |_, _| None::<(&str, usize)>);
    let text: SharedString = match *done.read(cx) {
        Some((what, 1)) => format!("{what}: 1 game.").into(),
        Some((what, count)) => format!("{what}: {count} games.").into(),
        None => "Right-click a row.".into(),
    };
    let probe = coss_gpui::probe::here(
        || "data-table-menu/done".into(),
        "data-table-done",
        coss_gpui::probe::square(),
        Some(done.read(cx).map_or(0., |(_, count)| count as f32)),
    );
    let rows = table.clone();
    div()
        .w_full()
        .flex()
        .flex_col()
        .gap(px(12.))
        .child(
            div().h(px(320.)).child(
                games("data-table-menu", &table)
                    .multi_select(true)
                    .surface(behind(cx))
                    .row_menu(move |row, menu| {
                        let item = |name: &'static str| {
                            let (rows, done) = (rows.clone(), done.clone());
                            MenuItem::new(name).on_click(move |_, cx| {
                                let count = rows.read(cx).checked().len();
                                done.update(cx, |done, cx| {
                                    *done = Some((name, count));
                                    cx.notify();
                                })
                            })
                        };
                        menu.label(format!("Game {}", row + 1))
                            .item(item("Copy").icon(IconName::Copy))
                            .item(item("Export").icon(IconName::FileDown))
                            .separator()
                            .item(item("Delete").icon(IconName::Trash2).destructive())
                    }),
            ),
        )
        .child(
            div()
                .relative()
                .text_size(px(12.))
                .line_height(px(16.))
                .text_color(cx.theme().muted_foreground)
                .child(text)
                .children(probe),
        )
        .into_any_element()
}

/// Dez mil partidas com cada opção num interruptor. A ordem é da página: uma
/// lista com a partida de cada linha.
const SOME: usize = 10_000;

const OPTIONS: [(&str, &str); 7] = [
    ("sort", "Sort"),
    ("resize", "Resize"),
    ("reorder", "Reorder"),
    ("scroll", "Side scroll"),
    ("lines", "Lines"),
    ("fade", "Fade"),
    ("fade-x", "Side fade"),
];

fn sorted(sort: Option<TableSort>, cx: &mut App) -> Vec<u32> {
    let mut order: Vec<u32> = (0..SOME as u32).collect();
    let Some(TableSort { column, descending }) = sort else {
        return order;
    };
    let mut row = RowCells::default();
    let texts: Vec<SharedString> = (0..SOME)
        .map(|ix| {
            row.clear();
            game(ix, &mut row, cx);
            row.texts()[column].clone()
        })
        .collect();
    let number = |ix: &u32| texts[*ix as usize].parse::<u32>().ok();
    order.sort_by(|a, b| {
        let by = number(a)
            .cmp(&number(b))
            .then_with(|| texts[*a as usize].cmp(&texts[*b as usize]));
        if descending { by.reverse() } else { by }
    });
    order
}

fn options(window: &mut Window, cx: &mut App) -> AnyElement {
    let table = state("data-table-options-state", SOME, window, cx);
    let on = window.use_keyed_state("data-table-options-on", cx, |_, _| {
        OPTIONS.map(|(id, _)| id != "fade-x")
    });
    let order = window.use_keyed_state("data-table-options-order", cx, |_, cx| sorted(None, cx));
    let [sort, resize, reorder, scroll, lines, fade, fade_x] = *on.read(cx);
    let switches = OPTIONS.iter().enumerate().map(|(ix, (id, label))| {
        let on = on.clone();
        Switch::new(format!("data-table-option-{id}"))
            .label(*label)
            .checked(on.read(cx)[ix])
            .on_change(move |value, _, cx| {
                on.update(cx, |on, cx| {
                    on[ix] = value;
                    cx.notify();
                })
            })
    });
    let switches: Vec<_> = switches.collect();
    let rows = order.clone();
    let grid = columns(if sort { 24. } else { 0. })
        .into_iter()
        .map(|column| if sort { column.sortable() } else { column })
        .fold(
            DataTable::new("data-table-options", &table)
                .accessibility_label("Games")
                .selectable(true)
                .multi_select(true)
                .resizable(resize)
                .reorderable(reorder)
                .scroll_x(scroll)
                .column_lines(lines)
                .scroll_fade(fade)
                .scroll_fade_x(fade_x)
                .surface(behind(cx))
                .rows(move |ix, row, cx| {
                    let ix = rows.read(cx)[ix] as usize;
                    game(ix, row, cx)
                }),
            DataTable::column,
        )
        .on_sort({
            let table = table.clone();
            move |sort, _, cx| {
                let next = sorted(sort, cx);
                order.update(cx, |order, _| *order = next);
                // As marcas são números de linha, e as linhas mudaram.
                table.update(cx, |table, cx| {
                    table.set_checked(RowSet::new(), cx);
                    table.set_active(None, cx);
                    table.reload(cx)
                });
            }
        });
    div()
        .w_full()
        .flex()
        .flex_col()
        .gap(px(16.))
        .child(div().flex().flex_wrap().gap(px(12.)).children(switches))
        .child(div().h(px(390.)).child(grid))
        .into_any_element()
}

/// Quantos jogam o torneio do exemplo: uma coluna para cada um.
const PLAYERS: usize = 2_000;

/// A tabela cruzada de `players` jogadores, todos contra todos, também na
/// bancada (`bench_table.rs`). Quem ganha de quem sai dos dois números: nada
/// fica guardado.
pub fn crosstable(id: &'static str, players: usize, state: &Entity<DataTableState>) -> DataTable {
    let opponents = (1..=players).map(|n| {
        TableColumn::new(n.to_string())
            .width(48.)
            .text_center()
            .font_family(MONO)
    });
    DataTable::new(id, state)
        .accessibility_label("Crosstable")
        .scroll_x(true)
        .column_lines(true)
        .column(TableColumn::new("#").width(64.).text_right().muted())
        .column(TableColumn::new("Player").width(180.).medium())
        .rows(move |ix, row, _| {
            row.push((ix + 1).to_string());
            let family = FAMILY[ix * 7 % FAMILY.len()];
            row.push(format!("{family}, {}", GIVEN[ix * 5 % GIVEN.len()]));
            for other in 0..players {
                if other == ix {
                    row.push_toned("Same player", CellTone::Void);
                    continue;
                }
                let (low, high) = (ix.min(other) as u64, ix.max(other) as u64);
                let mixed = (low << 32 | high).wrapping_mul(0x9e37_79b9_7f4a_7c15);
                match ((mixed ^ mixed >> 29) >> 7) % 5 {
                    0 => row.push_toned("½", CellTone::Neutral),
                    // Quem tem o número menor ganha mais.
                    1..=3 if ix < other => row.push_toned("1", CellTone::Success),
                    4 if ix > other => row.push_toned("1", CellTone::Success),
                    _ => row.push_toned("0", CellTone::Destructive),
                }
            }
        })
        .columns(opponents)
}

fn tones(window: &mut Window, cx: &mut App) -> AnyElement {
    let table = state("data-table-tones-state", PLAYERS, window, cx);
    div()
        .w_full()
        .h(px(390.))
        .child(
            crosstable("data-table-tones", PLAYERS, &table)
                .multi_select(true)
                .scroll_fade(true)
                .scroll_fade_x(true)
                .surface(behind(cx)),
        )
        .into_any_element()
}

/// Quantos jogadores há no exemplo das barras.
const RECORDS: usize = 100_000;

/// Vitórias, empates e derrotas do jogador `ix`, inventados do número dele.
fn record(ix: usize) -> [u32; 3] {
    let mut seed = (ix as u64 + 1).wrapping_mul(0x9e37_79b9_7f4a_7c15);
    let mut next = |count: u64| {
        seed = (seed ^ (seed >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        seed ^= seed >> 27;
        ((seed >> 8) % count) as u32
    };
    let games = 20 + next(480);
    let wins = games * (15 + next(55)) / 100;
    let draws = (games - wins) * (5 + next(60)) / 100;
    [wins, draws, games - wins - draws]
}

/// O mais que alguém jogou: a barra cheia.
const MOST: f32 = 499.;

fn percents(record: [u32; 3]) -> [f32; 3] {
    let games: u32 = record.iter().sum();
    let [wins, draws, _] = record.map(|part| (part as f32 * 100. / games as f32).round());
    // O resto: as três somam 100.
    [wins, draws, 100. - wins - draws]
}

/// A tabela do exemplo das barras, também na bancada (`bench_table.rs`).
/// `bars`: quantas colunas de resultados; `drawn`: com barras, ou com os mesmos
/// textos sem elas; `order`: o jogador de cada linha.
pub fn records(
    id: &'static str,
    state: &Entity<DataTableState>,
    bars: usize,
    drawn: bool,
    order: impl Fn(usize, &App) -> usize + 'static,
) -> DataTable {
    DataTable::new(id, state)
        .accessibility_label("Players")
        .column(TableColumn::new("Player").min_width(140.).sortable())
        .column(
            TableColumn::new("Games")
                .width(120.)
                .text_right()
                .sortable(),
        )
        .column(
            TableColumn::new("Results")
                .flex(2.)
                .min_width(200.)
                .sortable(),
        )
        .rows(move |row_ix, row, cx| {
            let ix = order(row_ix, cx);
            let theme = cx.theme();
            let colors = [theme.success, theme.muted_foreground, theme.destructive]
                .map(|color| color.opacity(0.64));
            let record = record(ix);
            let games: u32 = record.iter().sum();
            let [wins, draws, losses] = percents(record);
            row.push(player(ix));
            if !drawn {
                row.push(games.to_string());
                for _ in 0..bars {
                    row.push(format!("{wins}% {draws}% {losses}%"));
                }
                return;
            }
            row.push_share(games.to_string(), games as f32 / MOST);
            for _ in 0..bars {
                row.push_split(
                    format!("won {wins}%, drew {draws}%, lost {losses}%"),
                    [wins, draws, losses]
                        .into_iter()
                        .zip(colors)
                        .map(|(part, color)| BarPart::new(part, color).text(format!("{part}%"))),
                );
            }
        })
}

fn player(ix: usize) -> String {
    let family = FAMILY[ix * 7 % FAMILY.len()];
    format!("{family}, {} {}", GIVEN[ix * 5 % GIVEN.len()], ix + 1)
}

/// A tabela só diz por qual coluna; quem ordena é a página, pelos números, e
/// não pelos textos: a dos resultados, por quem ganha mais.
fn ranked(sort: Option<TableSort>) -> Vec<u32> {
    let mut order: Vec<u32> = (0..RECORDS as u32).collect();
    let Some(TableSort { column, descending }) = sort else {
        return order;
    };
    match column {
        0 => order.sort_by_cached_key(|ix| player(*ix as usize)),
        1 => order.sort_by_cached_key(|ix| record(*ix as usize).iter().sum::<u32>()),
        _ => {
            let rate = |ix: &u32| {
                let record = record(*ix as usize);
                f64::from(record[0]) / f64::from(record.iter().sum::<u32>())
            };
            let rates: Vec<f64> = order.iter().map(rate).collect();
            order.sort_by(|a, b| rates[*a as usize].total_cmp(&rates[*b as usize]));
        }
    }
    if descending {
        order.reverse();
    }
    order
}

fn bars(window: &mut Window, cx: &mut App) -> AnyElement {
    let table = state("data-table-bars-state", RECORDS, window, cx);
    let order = window.use_keyed_state("data-table-bars-order", cx, |_, _| ranked(None));
    let rows = order.clone();
    let grid = records("data-table-bars", &table, 1, true, move |ix, cx| {
        rows.read(cx)[ix] as usize
    })
    .resizable(true)
    .scroll_fade(true)
    .surface(behind(cx))
    .on_sort({
        let table = table.clone();
        move |sort, _, cx| {
            order.update(cx, |order, _| *order = ranked(sort));
            table.update(cx, |table, cx| {
                table.set_active(None, cx);
                table.reload(cx)
            });
        }
    });
    div().w_full().h(px(390.)).child(grid).into_any_element()
}

fn plain(window: &mut Window, cx: &mut App) -> AnyElement {
    let table = state("data-table-plain-state", 40, window, cx);
    div()
        .w_full()
        .h(px(240.))
        .child(
            DataTable::new("data-table-plain", &table)
                .accessibility_label("Log")
                .header(false)
                .row_height(28.)
                .column(
                    TableColumn::new("Time")
                        .width(96.)
                        .muted()
                        .font_family(MONO),
                )
                .column(TableColumn::new("Message"))
                .rows(|ix, row, _| {
                    row.push(format!("12:{:02}:{:02}", ix / 60, ix % 60));
                    row.push(format!("Step {} finished without errors", ix + 1));
                }),
        )
        .into_any_element()
}

const HERO_CODE: &str = r##"let table = cx.new(|cx| DataTableState::new(10_000_000, cx));

DataTable::new("games", &table)
    .selectable(true)
    .multi_select(true)
    .scroll_fade(true)
    .column(TableColumn::new("#").width(90.).text_right().muted())
    .column(TableColumn::new("White"))
    .column(TableColumn::new("Elo").width(56.).text_right().muted().font_family(MONO))
    // …
    .rows(move |ix, row, _| {
        // Called once, when the row comes into view.
        row.push((ix + 1).to_string());
        row.push(games.white(ix));
        row.push(games.white_elo(ix));
    })
    .on_open(|ix, window, cx| open_game(ix, window, cx))"##;

const OPTIONS_CODE: &str = r##"DataTable::new("games", &table)
    .resizable(true)
    .reorderable(true)
    .scroll_x(true)
    .column_lines(true)
    .scroll_fade(true)
    .column(TableColumn::new("White").min_width(120.).sortable())
    .column(TableColumn::new("Elo").width(56.).text_right().sortable())
    // …
    .rows(move |ix, row, cx| write_game(order.read(cx)[ix], row))
    .on_sort(move |sort, _, cx| {
        // The table has no data to sort: put yours in the new order.
        order.update(cx, |order, _| *order = sorted(sort));
        table.update(cx, |table, cx| table.reload(cx));
    })
    .on_layout(|layout, _, cx| save(layout, cx))"##;

const TONES_CODE: &str = r##"DataTable::new("crosstable", &table)
    .scroll_x(true)
    .column_lines(true)
    .column(TableColumn::new("Player").width(180.).medium())
    // One per opponent:
    .column(TableColumn::new("1").width(48.).text_center())
    // …
    .rows(move |ix, row, _| {
        row.push(player(ix));
        for other in 0..players {
            match result(ix, other) {
                Some(Win) => row.push_toned("1", CellTone::Success),
                Some(Draw) => row.push_toned("½", CellTone::Neutral),
                Some(Loss) => row.push_toned("0", CellTone::Destructive),
                // Not shown: the name for a screen reader.
                None => row.push_toned("Same player", CellTone::Void),
            }
        }
    })"##;

const PENDING_CODE: &str = r#"DataTable::new("games", &table)
    .rows(move |ix, row, _| match cache.get(ix) {
        Some(game) => row.push(game.white.clone()),
        None => row.pending(),
    })
    .on_visible(move |rows, _, cx| fetch(rows, cx))

// When the data arrives:
table.update(cx, |table, cx| table.reload_rows(rows, cx));"#;

const BARS_CODE: &str = r#"DataTable::new("players", &table)
    .column(TableColumn::new("Player").sortable())
    .column(TableColumn::new("Games").width(120.).text_right().sortable())
    .column(TableColumn::new("Results").flex(2.).sortable())
    .rows(move |ix, row, cx| {
        let player = &players[order[ix]];
        row.push(&player.name);
        // The number, and how much of the bar under it is full.
        row.push_share(player.games.to_string(), player.games / most);
        // What a screen reader hears, and the parts.
        row.push_split(
            format!("won {}%, drew {}%, lost {}%", player.won, player.drew, player.lost),
            [
                BarPart::new(player.won, green).text(format!("{}%", player.won)),
                BarPart::new(player.drew, gray).text(format!("{}%", player.drew)),
                BarPart::new(player.lost, red).text(format!("{}%", player.lost)),
            ],
        );
    })
    // The app sorts by its own numbers.
    .on_sort(move |sort, _, cx| { /* … */ })"#;

pub const BLOCKS: &[Block] = &[
    Block::Title {
        title: "Data Table",
        description: "Not part of coss ui. The Table for lists of millions of rows: it only ever handles the ones in view.",
    },
    Block::Showcase(Preview {
        id: "data_table-hero",
        width: Some(960.),
        code: HERO_CODE,
        render: |_, window, cx| hero(window, cx),
    }),
    Block::H2("Usage"),
    Block::Code("use coss_gpui::{DataTable, DataTableState, TableColumn};"),
    Block::Text(
        "The table knows how many rows there are, and nothing about what they stand for. It asks for the text of a row when the row comes into view and forgets it when it leaves. Clicks, keys and checks report the row number; load the rest at that moment.",
    ),
    Block::H2("Behavior"),
    Block::Bullets(&[
        "A click or the arrow keys make a row active. Page Up, Page Down, Home and End move it further.",
        "A double click or Enter opens the active row (`on_open`).",
        "A click on the title of a sortable column asks for ascending, descending and no order. The table reports it (`on_sort`), and the app reorders the data.",
        "The edge of a title changes the width of the column, down to its minimum. A double click on the edge restores it, and Shift with the left and right arrows changes it from a focused title. Escape during the drag gives up.",
        "A title can be dragged to another place. Space picks it up from the keyboard, the arrows move it, and Escape puts it back.",
        "The wheel with Shift, a touchpad, the bar and the left and right arrows scroll sideways.",
        "A screen reader gets the rows in view, each with its texts, its number and its check, and follows the active one.",
        "With `multi_select`, rows are selected as in a file manager: a click or an arrow key selects one, Ctrl (Cmd on macOS) and a click adds or removes one, and Shift extends from the last one, with a click or the keys. The checkboxes show the same selection.",
        "Checks are row numbers. When the order changes, clear them or set them again (`set_checked`).",
        "Space checks the active row, Shift extends the checks from the last one, and Ctrl+A checks everything.",
        "Checks are kept as ranges: checking ten million rows takes one.",
        "A text that does not fit its column ends in an ellipsis.",
    ]),
    Block::H2("Layout rules"),
    Block::Text(
        "The measures of Table: a 40 px header, 35 px rows with the 1 px divider, 14 px text and 10 px on each side of a cell. A split bar is 20 px tall, or the row minus 3 px in a low one, where its texts disappear. A share bar is 4 px and needs a row of 21 px. The scrollbar has 4 px on each side, so 14 px stay free at the right, and at the bottom when the table scrolls sideways. Columns with a width keep it, and the others share what is left.",
    ),
    Block::Text(
        "Follow the W3C table guide: text on the left and numbers on the right (`text_right`). The title takes the alignment of its column.",
    ),
    Block::H2("Examples"),
    Block::H3("Row menu"),
    Block::Text(
        "`row_menu` receives the number of the row and an empty ContextMenu, and gives it back filled. It opens with the right button, and with the Menu key or Shift+F10 on the active row. The row is selected first; when it already was, all the selected ones stay. The titles have no menu. When the data changes (`reload`, `set_len`), an open menu closes: the number could be another row's by then.",
    ),
    Block::Showcase(Preview {
        id: "data_table-menu",
        width: Some(960.),
        code: r#"DataTable::new("games", &table)
    .multi_select(true)
    .row_menu(move |row, menu| {
        menu.label(format!("Game {}", row + 1))
            .item(MenuItem::new("Copy").on_click(move |_, cx| copy_checked(cx)))
            .separator()
            .item(MenuItem::new("Delete").destructive())
    })"#,
        render: |_, window, cx| row_menu(window, cx),
    }),
    Block::H3("Sorting and arranging columns"),
    Block::Text(
        "Everything about the columns is an option, off until you ask for it. Click a title to sort, drag it to move the column, and drag its edge to change the width. `scroll_fade` fades the top and the bottom where there are more rows, and `scroll_fade_x` the sides; give them the color behind the table (`surface`) when that is not the background.",
    ),
    Block::Showcase(Preview {
        id: "data_table-options",
        width: Some(960.),
        code: OPTIONS_CODE,
        render: |_, window, cx| options(window, cx),
    }),
    Block::H3("Cell tones"),
    Block::Text(
        "`push_toned` paints a whole cell: `Success` and `Destructive` with the colors of the Badge, `Neutral` with `muted`, and `Void` with a hatch and no text, for a cell that does not apply. The hover, the selection, the active row and the lines stay visible over them. A tone says nothing to someone who cannot see it, so the text has to be enough on its own; the text of a `Void` cell is only its name for a screen reader. Here, 2,000 players against each other: only the cells in view are drawn.",
    ),
    Block::Showcase(Preview {
        id: "data_table-tones",
        width: Some(960.),
        code: TONES_CODE,
        render: |_, window, cx| tones(window, cx),
    }),
    Block::H3("Cell bars"),
    Block::Text(
        "`push_split` fills the cell with a bar divided into parts, each with a value, a color and a text. The text turns dark or light with the color under it, and disappears when it does not fit. `push_share` puts a thin bar under a number, full up to a share from 0 to 1. Both are painted like the text, only for the rows in view.",
    ),
    Block::Text(
        "The first argument of `push_split` is what a screen reader hears: say what each part is. In `push_share`, it hears the text and the percentage, unless the text is already one. Sorting works as in any column: the table reports it, and the app orders by its own numbers, here by the share of wins.",
    ),
    Block::Showcase(Preview {
        id: "data_table-bars",
        width: Some(960.),
        code: BARS_CODE,
        render: |_, window, cx| bars(window, cx),
    }),
    Block::H3("Without a header"),
    Block::Preview(Preview {
        id: "data_table-plain",
        width: Some(480.),
        code: r#"DataTable::new("log", &table)
    .header(false)
    .row_height(28.)
    .column(TableColumn::new("Time").width(96.).muted())
    .column(TableColumn::new("Message"))
    .rows(|ix, row, _| { /* … */ })"#,
        render: |_, window, cx| plain(window, cx),
    }),
    Block::H3("Data that takes time"),
    Block::Text(
        "The frame waits for `rows`. If the data comes from a disk or a server, answer `pending`: the row stays empty until `reload_rows`.",
    ),
    Block::Code(PENDING_CODE),
    Block::H2("API Reference"),
    Block::H3("DataTable"),
    Block::Table {
        head: &["Method", "Type", "Default", "Description"],
        rows: &[
            &[
                "new",
                "ElementId, &Entity<DataTableState>",
                "-",
                "The table; it fills its parent",
            ],
            &["column", "TableColumn", "-", "Adds a column"],
            &[
                "columns",
                "impl IntoIterator<Item = TableColumn>",
                "-",
                "Adds many columns",
            ],
            &[
                "rows",
                "Fn(usize, &mut RowCells, &mut App)",
                "-",
                "Pushes one text per column",
            ],
            &[
                "row_height",
                "f32",
                "35",
                "Height of a row, divider included",
            ],
            &[
                "selectable",
                "bool",
                "false",
                "A checkbox per row and one for all",
            ],
            &[
                "multi_select",
                "bool",
                "false",
                "Clicks and keys select rows, with Ctrl and Shift for more than one",
            ],
            &["header", "bool", "true", "Shows the column titles"],
            &[
                "resizable",
                "bool",
                "false",
                "The edge of a title changes the width of the column",
            ],
            &[
                "reorderable",
                "bool",
                "false",
                "Dragging a title moves the column",
            ],
            &[
                "scroll_x",
                "bool",
                "false",
                "Columns that do not fit scroll instead of being cut",
            ],
            &[
                "column_lines",
                "bool",
                "false",
                "A line between the columns",
            ],
            &[
                "scroll_fade",
                "bool",
                "false",
                "Fades the top and the bottom while there are rows to scroll to",
            ],
            &[
                "scroll_fade_x",
                "bool",
                "false",
                "Fades the sides too, titles included, while there are columns to scroll to",
            ],
            &[
                "surface",
                "Hsla",
                "background",
                "Color behind the table, for the fades, the hover and the selection",
            ],
            &[
                "on_sort",
                "Fn(Option<TableSort>, ..)",
                "-",
                "A title asked for another order",
            ],
            &[
                "on_layout",
                "Fn(&TableLayout, ..)",
                "-",
                "The widths or the order of the columns changed: time to save them",
            ],
            &[
                "on_active",
                "Fn(usize, ..)",
                "-",
                "Another row became active",
            ],
            &["on_open", "Fn(usize, ..)", "-", "Double click or Enter"],
            &["on_check", "Fn(&RowSet, ..)", "-", "The checks changed"],
            &[
                "row_menu",
                "Fn(usize, ContextMenu) -> ContextMenu",
                "-",
                "The menu of the right button on a row, asked for while it is open",
            ],
            &[
                "on_visible",
                "Fn(Range<usize>, ..)",
                "-",
                "Other rows are in view: time to fetch ahead",
            ],
        ],
    },
    Block::H3("TableColumn"),
    Block::Table {
        head: &["Method", "Description"],
        rows: &[
            &[
                "width, flex",
                "A fixed width, or a share of what is left (1 by default)",
            ],
            &[
                "min_width",
                "The narrowest it gets when resized, or when the table scrolls sideways (48 by default)",
            ],
            &["sortable", "A click on the title asks for an order"],
            &[
                "text_right, text_center",
                "Where the text and the title go; on the left without them",
            ],
            &["muted, medium, opacity", "How the text looks"],
            &[
                "font_family",
                "Another font, such as a monospaced one for numbers",
            ],
        ],
    },
    Block::H3("RowCells"),
    Block::Table {
        head: &["Method", "Description"],
        rows: &[
            &["push", "The text of the next column"],
            &[
                "push_toned",
                "The same with a CellTone: Success, Neutral, Destructive or Void",
            ],
            &[
                "push_split",
                "A bar divided into BarPart, with the text for a screen reader",
            ],
            &[
                "push_share",
                "A text with a thin bar under it, full up to a share from 0 to 1",
            ],
            &["pending", "The data of this row has not arrived yet"],
        ],
    },
    Block::H3("BarPart"),
    Block::Table {
        head: &["Method", "Description"],
        rows: &[
            &[
                "new",
                "A value, counted against the sum of the parts, and a color",
            ],
            &["text", "The text inside the part, when it fits"],
        ],
    },
    Block::H3("DataTableState"),
    Block::Table {
        head: &["Method", "Description"],
        rows: &[
            &[
                "set_len",
                "Another number of rows, after a filter or more data",
            ],
            &[
                "reload, reload_rows",
                "The data changed: asks for the text in view again",
            ],
            &["active, set_active", "The active row"],
            &["checked, set_checked", "The checked rows, a RowSet"],
            &["scroll_to_row, visible_rows", "The scroll position"],
            &["sort, set_sort", "The order shown in the titles"],
            &[
                "layout, set_layout",
                "The order and widths of the columns, to save and restore",
            ],
        ],
    },
    Block::H2("Not ported"),
    Block::Bullets(&[
        "Columns that stay in place while the others scroll.",
        "Hiding columns, sorting by more than one, and fitting a width to the content.",
    ]),
];
