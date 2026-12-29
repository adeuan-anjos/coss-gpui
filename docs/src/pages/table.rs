//! Página Table — mesmo roteiro de coss.com/ui/docs/components/table.
//!
//! Exemplos: `p-table-1`, `p-table-5`, `p-table-7`, `p-table-2` e `p-table-6`.
//! `font-medium` é `TableCell::medium`; a bolinha (`size-1.5 rounded-full
//! bg-emerald-500 bg-amber-500 bg-red-500`) é `Badge::dot`; `w-full` é o padrão
//! da tabela e das molduras. `h-24 text-center` é da linha "No results.", que
//! não aparece com dados.

use coss_gpui::kit::{AnyElement, App, ElementId, Hsla, IntoElement, Window, rgb};
use coss_gpui::table::{TableCell, TableHead, TableRow, TableVariant};
use coss_gpui::theme::{palette, with_alpha};
use coss_gpui::{ActiveTheme as _, Badge, BadgeVariant, CardFrame, Checkbox, Frame, Table};

use crate::page::{Block, Preview};

/// Os projetos dos exemplos (`p-table-*`).
const PROJECTS: [(&str, &str, &str, &str); 6] = [
    ("Website Redesign", "Paid", "Frontend Team", "$12,500"),
    ("Mobile App", "Unpaid", "Mobile Team", "$8,750"),
    ("API Integration", "Pending", "Backend Team", "$5,200"),
    ("Database Migration", "Paid", "DevOps Team", "$3,800"),
    ("User Dashboard", "Paid", "UX Team", "$7,200"),
    ("Security Audit", "Failed", "Security Team", "$2,100"),
];

/// `bg-emerald-500`, `bg-muted-foreground/64`, `bg-amber-500` e `bg-red-500`.
fn dot(status: &str, cx: &App) -> Hsla {
    match status {
        "Paid" => rgb(palette::EMERALD_500).into(), // bg-emerald-500 size-1.5 rounded-full
        "Pending" => rgb(palette::AMBER_500).into(), // bg-amber-500 size-1.5 rounded-full
        "Failed" => rgb(palette::RED_500).into(),   // bg-red-500 size-1.5 rounded-full
        _ => with_alpha(cx.theme().muted_foreground, 0.64),
    }
}

fn head() -> TableRow {
    TableRow::new()
        .cell(TableHead::new("Project"))
        .cell(TableHead::new("Status"))
        .cell(TableHead::new("Team"))
        .cell(TableHead::new("Budget").text_right())
}

fn cells(row: TableRow, id: &'static str, ix: usize, cx: &App) -> TableRow {
    let (project, status, team, budget) = PROJECTS[ix];
    row.cell(TableCell::new(project).medium()) // font-medium
        .cell(TableCell::badge(
            Badge::new(ElementId::from((id, ix)))
                .variant(BadgeVariant::Outline)
                .dot(dot(status, cx))
                .label(status),
        ))
        .cell(TableCell::new(team))
        .cell(TableCell::new(budget).text_right())
}

fn total(columns: usize) -> TableRow {
    TableRow::new()
        .cell(TableCell::new("Total Budget").col_span(columns))
        .cell(TableCell::new("$39,550").text_right())
}

fn projects(id: &'static str, variant: TableVariant, cx: &App) -> Table {
    Table::new(id)
        .variant(variant)
        .header(head())
        .row(cells(TableRow::new(), id, 0, cx))
        .row(cells(TableRow::new(), id, 1, cx))
        .row(cells(TableRow::new(), id, 2, cx))
        .row(cells(TableRow::new(), id, 3, cx))
        .row(cells(TableRow::new(), id, 4, cx))
        .row(cells(TableRow::new(), id, 5, cx))
        .footer(total(3))
}

/// `p-table-6`: a seleção é da página; a tabela só mostra.
fn selectable(window: &mut Window, cx: &mut App) -> AnyElement {
    const ID: &str = "table-select";
    let state = window.use_keyed_state(ID, cx, |_, _| [false; PROJECTS.len()]);
    let picked = *state.read(cx);
    let all = picked.iter().all(|on| *on);
    let some = picked.iter().any(|on| *on);
    let mut header = TableRow::new().cell(TableHead::checkbox(
        Checkbox::new("table-select-all")
            .accessibility_label("Select all")
            .checked(all)
            .indeterminate(some && !all)
            .on_change({
                let state = state.clone();
                move |on, _, cx| {
                    state.update(cx, |picked, cx| {
                        *picked = [on; PROJECTS.len()];
                        cx.notify();
                    })
                }
            }),
    ));
    for title in ["Project", "Status", "Team"] {
        header = header.cell(TableHead::new(title));
    }
    header = header.cell(TableHead::new("Budget").text_right());
    let rows = (0..PROJECTS.len()).map(|ix| {
        let state = state.clone();
        let row = TableRow::new()
            .selected(picked[ix])
            .cell(TableCell::checkbox(
                Checkbox::new(("table-select-row", ix))
                    .accessibility_label("Select row")
                    .checked(picked[ix])
                    .on_change(move |on, _, cx| {
                        state.update(cx, |picked, cx| {
                            picked[ix] = on;
                            cx.notify();
                        })
                    }),
            ));
        cells(row, ID, ix, cx)
    });
    let table = Table::new("table-select-table")
        .variant(TableVariant::Card)
        .header(header)
        .rows(rows.collect::<Vec<_>>())
        .footer(total(4));
    CardFrame::new().table(table).into_any_element()
}

pub const BLOCKS: &[Block] = &[
    Block::Title {
        title: "Table",
        description: "A simple table component for displaying tabular data.",
    },
    Block::Preview(Preview {
        id: "table-hero",
        width: Some(768.),
        code: r#"Table::new("projects")
    .caption("A list of current projects.")
    .header(
        TableRow::new()
            .cell(TableHead::new("Project"))
            .cell(TableHead::new("Status"))
            .cell(TableHead::new("Team"))
            .cell(TableHead::new("Budget").text_right()),
    )
    .rows(PROJECTS.map(|(project, status, dot, team, budget)| {
        TableRow::new()
            .cell(TableCell::new(project).medium())
            .cell(TableCell::badge(Badge::new(project).variant(BadgeVariant::Outline).dot(dot).label(status)))
            .cell(TableCell::new(team))
            .cell(TableCell::new(budget).text_right())
    }))
    .footer(
        TableRow::new()
            .cell(TableCell::new("Total Budget").col_span(3))
            .cell(TableCell::new("$39,550").text_right()),
    )"#,
        render: |_, _, cx| {
            projects("table-hero-table", TableVariant::Default, cx)
                .caption("A list of current projects.")
                .into_any_element()
        },
    }),
    Block::H2("Installation"),
    Block::Text("Part of `coss-gpui`; see the Button page for the dependency."),
    Block::H2("Usage"),
    Block::Code(
        "use coss_gpui::Table;\nuse coss_gpui::table::{TableCell, TableHead, TableRow, TableVariant};",
    ),
    Block::Text(
        "Column widths follow the browser: the space left over is shared in proportion to the widest content of each column. Every row is built on every frame, which suits tens of rows. For thousands or millions, use Data Table.",
    ),
    Block::H2("API Reference"),
    Block::H3("Table"),
    Block::Table {
        head: &["Method", "Type", "Description"],
        rows: &[
            &[
                "variant",
                "TableVariant",
                "Default, or Card: the body is a raised card",
            ],
            &["header, footer", "TableRow", "Rows outside the body"],
            &["row, rows", "TableRow", "Rows of the body"],
            &["caption", "impl Into<SharedString>", "Text under the table"],
        ],
    },
    Block::H3("TableCell"),
    Block::Table {
        head: &["Method", "Description"],
        rows: &[
            &["new, child", "Text, or any element"],
            &[
                "badge, checkbox",
                "The component, placed on the text baseline as in the browser",
            ],
            &["medium", "font-medium"],
            &["text_right", "text-right"],
            &["col_span", "colSpan"],
        ],
    },
    Block::H2("Examples"),
    Block::H3("Card-style table"),
    Block::Preview(Preview {
        id: "table-card-style-table",
        width: Some(768.),
        code: r#"Table::new("projects")
    .variant(TableVariant::Card)
    .header(
        TableRow::new()
            .cell(TableHead::new("Project"))
            .cell(TableHead::new("Status"))
            .cell(TableHead::new("Team"))
            .cell(TableHead::new("Budget").text_right()),
    )
    .rows(PROJECTS.map(|(project, status, dot, team, budget)| {
        TableRow::new()
            .cell(TableCell::new(project).medium())
            .cell(TableCell::badge(Badge::new(project).variant(BadgeVariant::Outline).dot(dot).label(status)))
            .cell(TableCell::new(team))
            .cell(TableCell::new(budget).text_right())
    }))
    .footer(
        TableRow::new()
            .cell(TableCell::new("Total Budget").col_span(3))
            .cell(TableCell::new("$39,550").text_right()),
    )"#,
        render: |_, _, cx| projects("table-card-table", TableVariant::Card, cx).into_any_element(),
    }),
    Block::H3("Table in CardFrame"),
    Block::Preview(Preview {
        id: "table-table-in-cardframe",
        width: Some(768.),
        code: r#"CardFrame::new().table(
    Table::new("projects").variant(TableVariant::Card), // header, rows, footer
)"#,
        render: |_, _, cx| {
            CardFrame::new()
                .table(projects("table-cardframe-table", TableVariant::Card, cx))
                .into_any_element()
        },
    }),
    Block::H3("Table in Frame"),
    Block::Preview(Preview {
        id: "table-table-in-frame",
        width: Some(768.),
        code: r#"Frame::new().child(
    Table::new("projects").variant(TableVariant::Card), // header, rows, footer
)"#,
        render: |_, _, cx| {
            Frame::new()
                .child(projects("table-frame-table", TableVariant::Card, cx))
                .into_any_element()
        },
    }),
    Block::H3("Data table with TanStack"),
    Block::Preview(Preview {
        id: "table-data-table-with-tanstack",
        width: Some(768.),
        code: r#"TableRow::new()
    .selected(picked[ix])
    .cell(TableCell::checkbox(
        Checkbox::new(("row", ix)).checked(picked[ix]).on_change(toggle),
    ))"#,
        render: |_, window, cx| selectable(window, cx),
    }),
    Block::H2("Not ported"),
    Block::Bullets(&[
        "`overflow-x-auto`: a table wider than its place is cut; put it in a Scroll Area.",
        "The empty row of the last example (`h-24 text-center`, \"No results.\"): the data is fixed.",
        "TanStack Table: the selection of the last example is kept by the page.",
    ]),
];
