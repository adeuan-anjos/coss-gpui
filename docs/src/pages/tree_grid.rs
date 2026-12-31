//! Página Tree Grid (extensão: o coss ui não tem árvore com colunas).

use coss_gpui::kit::{
    AnyElement, App, AppContext as _, IntoElement, ParentElement as _, Styled as _, Window, div, px,
};
use coss_gpui::{IconName, MenuItem, TreeColumn, TreeGrid, TreeGridState, TreeRow};

use crate::page::{Block, Preview};

fn file(key: &'static str, name: &'static str, games: &'static str, size: &'static str) -> TreeRow {
    TreeRow::new(key, name)
        .icon(IconName::Database)
        .cell(games)
        .cell(size)
}

fn disk(key: &'static str, name: &'static str, free: &'static str, size: &'static str) -> TreeRow {
    TreeRow::new(key, name)
        .icon(IconName::HardDrive)
        .detail(free)
        .cell("")
        .cell(size)
        .menu(|| vec![MenuItem::new("Make default"), MenuItem::new("Open folder")])
}

fn disks() -> AnyElement {
    // A árvore ocupa a altura de quem está em volta, e rola dentro dela.
    div()
        .w_full()
        .h(px(340.)) // gpui: a altura do exemplo
        .child(
            TreeGrid::new("tree-grid-disks")
                .accessibility_label("Storage")
                .column(TreeColumn::new("Name"))
                .column(TreeColumn::new("Games").width(96.).text_right())
                .column(TreeColumn::new("Size").width(88.).text_right())
                .default_expanded(["ssd", "backup"])
                .row(
                    disk("ssd", "NVMe", "412 GB free", "13.5 GB")
                        .badge("Default")
                        .child(file("mega", "Mega Database", "9,741,382", "11.2 GB"))
                        .child(file("mine", "My games", "1,284", "3.1 MB"))
                        .child(file("lichess", "Lichess Elite", "1,902,117", "2.3 GB")),
                )
                .row(
                    disk("hdd", "Archive", "1.8 TB free", "6.4 GB")
                        .child(file("corr", "Correspondence", "2,310,554", "4.9 GB"))
                        .child(file("old", "Old tournaments", "801,003", "1.5 GB")),
                )
                .row(disk("backup", "Backup", "931 GB free", "").branch()),
        )
        .into_any_element()
}

/// Quantos arquivos há no primeiro disco do exemplo grande.
const MANY: usize = 100_000;

fn many() -> Vec<TreeRow> {
    let files = |disk: &'static str, count: usize| {
        (0..count).map(move |ix| {
            TreeRow::new(format!("{disk}-{ix}"), format!("Database {}", ix + 1))
                .icon(IconName::Database)
                .cell(format!("{}", 900 + ix * 37 % 9000))
                .cell(format!("{}.{} MB", ix % 90 + 1, ix % 10))
        })
    };
    vec![
        disk("big", "NVMe", "412 GB free", "1.2 TB")
            .badge("Default")
            .children(files("big", MANY)),
        disk("other", "Archive", "1.8 TB free", "6.4 GB").children(files("other", 40)),
        disk("empty", "Backup", "931 GB free", "").branch(),
    ]
}

fn bands(window: &mut Window, cx: &mut App) -> AnyElement {
    // Num app, o estado fica com o resto da tela, e as linhas são dadas quando mudam.
    let kept = window.use_keyed_state("tree-grid-many-state", cx, |window, cx| {
        let state = cx.new(TreeGridState::new);
        state.update(cx, |state, cx| {
            state.set_rows(many(), cx);
            state.set_expanded(["big"], window, cx);
        });
        state
    });
    let state = kept.read(cx).clone();
    div()
        .w_full()
        .h(px(380.)) // gpui: a altura do exemplo
        .child(
            TreeGrid::new("tree-grid-many")
                .state(&state)
                .accessibility_label("Storage")
                .column(TreeColumn::new("Name"))
                .column(TreeColumn::new("Games").width(80.).text_right())
                .column(TreeColumn::new("Size").width(80.).text_right())
                .row_height(36.)
                .branch_bands(true)
                .sticky_branches(true)
                .info_selection(true),
        )
        .into_any_element()
}

/// Escolher onde guardar: uma base só, e a lista já aberta nela.
fn single(window: &mut Window, cx: &mut App) -> AnyElement {
    const PLACES: [(&str, &str, usize); 3] = [
        ("study", "Studies", 14),
        ("club", "Club", 22),
        ("archive", "Archive", 9),
    ];
    let kept = window.use_keyed_state("tree-grid-single-state", cx, |window, cx| {
        let rows = PLACES.map(|(key, name, count)| {
            let files = (1..=count).map(|ix| {
                TreeRow::new(format!("{key}-{ix}"), format!("{name} {ix}"))
                    .icon(IconName::Database)
                    .cell(format!("{}", ix * 137 % 900 + 12))
            });
            TreeRow::new(key, name)
                .icon(IconName::Folder)
                .children(files)
        });
        let state = cx.new(TreeGridState::new);
        state.update(cx, |state, cx| {
            state.set_rows(rows, cx);
            state.set_selected(["club-15"], cx);
            state.reveal("club-15", window, cx);
        });
        state
    });
    let state = kept.read(cx).clone();
    div()
        .w_full()
        .h(px(300.)) // gpui: a altura do exemplo
        .child(
            TreeGrid::new("tree-grid-single")
                .state(&state)
                .single(true)
                .accessibility_label("Save in")
                .column(TreeColumn::new("Name"))
                .column(TreeColumn::new("Games").width(96.).text_right()),
        )
        .into_any_element()
}

pub const BLOCKS: &[Block] = &[
    Block::Title {
        title: "Tree Grid",
        description: "A tree with aligned columns and checkboxes: disks and what is on them, folders and files.",
    },
    Block::Preview(Preview {
        id: "tree-grid-hero",
        width: Some(600.),
        code: r#"TreeGrid::new("storage")
    .accessibility_label("Storage")
    .column(TreeColumn::new("Name"))
    .column(TreeColumn::new("Games").width(96.).text_right())
    .column(TreeColumn::new("Size").width(88.).text_right())
    .default_expanded(["ssd", "backup"])
    .row(
        TreeRow::new("ssd", "NVMe")
            .icon(IconName::HardDrive)
            .badge("Default")
            .detail("412 GB free")
            .cell("")
            .cell("13.5 GB")
            .menu(|| vec![MenuItem::new("Make default"), MenuItem::new("Open folder")])
            .child(
                TreeRow::new("mega", "Mega Database")
                    .icon(IconName::Database)
                    .cell("9,741,382")
                    .cell("11.2 GB"),
            ),
    )
    .row(TreeRow::new("backup", "Backup").branch())
    .on_select(|leaves, _, cx| { /* every chosen leaf */ })"#,
        render: |_, _, _| disks(),
    }),
    Block::Text(
        "Not part of coss ui. Built from the Scroll Area, the Table measures, the Checkbox, the Button, the Badge and the Context Menu.",
    ),
    Block::H2("Installation"),
    Block::Text("Part of `coss-gpui`; see the Button page for the dependency."),
    Block::H2("Usage"),
    Block::Code("use coss_gpui::{TreeColumn, TreeGrid, TreeLabels, TreeRow};"),
    Block::Text(
        "It takes the height of the element around it and scrolls inside. Only leaves are chosen: the checkbox of a branch stands for all of its leaves, also while it is closed, and shows a dash when only some of them are chosen.",
    ),
    Block::Code(
        r#"// Controlled: the application owns what is open and what is chosen.
TreeGrid::new("storage")
    .expanded(self.expanded.clone())
    .selected(self.selected.clone())
    .on_expand(|branches, _, cx| { /* every open branch */ })
    .on_select(|leaves, _, cx| { /* every chosen leaf */ })"#,
    ),
    Block::H3("Many rows"),
    Block::Text(
        "With a state that the app keeps, the rows are given once and not on every frame. Drawing, scrolling, walking and choosing a leaf cost the same with ten rows or a hundred thousand. A branch opens and closes in motion, and only what is seen moves.",
    ),
    Block::Preview(Preview {
        id: "tree-grid-many",
        width: Some(600.),
        code: r#"// Once, and again when the data changes.
let state = cx.new(TreeGridState::new);
state.update(cx, |state, cx| state.set_rows(rows, cx));
cx.subscribe(&state, |this, state, event, cx| match event {
    TreeGridEvent::Selected => this.count = state.read(cx).selected_count(),
    TreeGridEvent::Expanded => {}
})
.detach();

// On every frame.
TreeGrid::new("storage")
    .state(&state)
    .column(TreeColumn::new("Name"))
    .column(TreeColumn::new("Size").width(80.).text_right())
    .row_height(36.)
    .branch_bands(true)
    .sticky_branches(true)
    .info_selection(true)"#,
        render: |_, window, cx| bands(window, cx),
    }),
    Block::Bullets(&[
        "What is open and what is chosen follow the keys. A leaf that leaves the rows, in a search, stays chosen and comes back with them.",
        "`update_row` changes the texts of one row, such as the progress of a copy, without touching the rest.",
        "`branch_bands` runs the rows from edge to edge, with the branches as bands. The columns stay clear of the scrollbar.",
    ]),
    Block::H3("One choice"),
    Block::Text(
        "With `single`, one leaf at a time, with the mark of a radio: choosing another lets go of the one before, and branches only open and close. `reveal` takes a row into view, also before the tree appears, so a window can open at the current choice.",
    ),
    Block::Preview(Preview {
        id: "tree-grid-single",
        width: Some(600.),
        code: r#"state.update(cx, |state, cx| {
    state.set_rows(rows, cx);
    state.set_selected(["club-15"], cx);
    state.reveal("club-15", window, cx);
});

TreeGrid::new("save-in")
    .state(&state)
    .single(true)
    .column(TreeColumn::new("Name"))
    .column(TreeColumn::new("Games").width(96.).text_right())"#,
        render: |_, window, cx| single(window, cx),
    }),
    Block::H2("API Reference"),
    Block::H3("TreeGrid"),
    Block::Table {
        head: &["Method", "Type", "Default", "Description"],
        rows: &[
            &[
                "column",
                "TreeColumn",
                "-",
                "A column; the first one is the name and takes the free width",
            ],
            &["row / rows", "TreeRow", "-", "The first level"],
            &[
                "state",
                "&Entity<TreeGridState>",
                "-",
                "Rows, open branches and choice kept by the application, for many rows",
            ],
            &["expanded", "keys", "-", "Controlled open branches"],
            &[
                "default_expanded",
                "keys",
                "-",
                "Branches open at first, when the tree keeps them",
            ],
            &["selected", "keys", "-", "Controlled chosen leaves"],
            &[
                "single",
                "bool",
                "false",
                "One chosen leaf at a time, with the mark of a radio",
            ],
            &["row_height", "f32", "32.", "Height of each row"],
            &[
                "branch_bands",
                "bool",
                "false",
                "Branches as bands, and rows from edge to edge",
            ],
            &[
                "sticky_branches",
                "bool",
                "false",
                "A branch stays on top while its rows scroll",
            ],
            &[
                "info_selection",
                "bool",
                "false",
                "The chosen rows in the info color",
            ],
            &["surface", "Hsla", "background", "The color behind the tree"],
            &[
                "accessibility_label",
                "impl Into<SharedString>",
                "-",
                "Name of the tree",
            ],
            &[
                "labels",
                "TreeLabels",
                "English",
                "The texts of the tree itself, to translate",
            ],
            &[
                "on_select",
                "Fn(&BTreeSet<SharedString>, …)",
                "-",
                "All the chosen leaves",
            ],
            &[
                "on_expand",
                "Fn(&BTreeSet<SharedString>, …)",
                "-",
                "All the open branches",
            ],
            &[
                "on_open",
                "Fn(&SharedString, …)",
                "-",
                "Enter or a double click on a leaf",
            ],
        ],
    },
    Block::H3("TreeGridState"),
    Block::Table {
        head: &["Method", "Description"],
        rows: &[
            &[
                "set_rows",
                "The rows of the first level, with the ones inside",
            ],
            &[
                "update_row",
                "New texts, icon and menu for one row, by its key",
            ],
            &["expanded / set_expanded / is_expanded", "The open branches"],
            &[
                "selected / set_selected / is_selected",
                "The chosen leaves; `is_selected` also takes a branch",
            ],
            &["selected_count", "How many leaves are chosen"],
            &[
                "reveal",
                "Opens the branches around a row, makes it the active one and scrolls to it",
            ],
            &[
                "TreeGridEvent",
                "`Selected` and `Expanded`, when the person changes them",
            ],
        ],
    },
    Block::H3("TreeRow"),
    Block::Table {
        head: &["Method", "Type", "Default", "Description"],
        rows: &[
            &[
                "new",
                "impl Into<SharedString> × 2",
                "-",
                "A key, unique in the tree, and the name",
            ],
            &["icon", "IconName", "-", "An icon before the name"],
            &[
                "badge",
                "impl Into<SharedString>",
                "-",
                "A badge after the name",
            ],
            &[
                "detail",
                "impl Into<SharedString>",
                "-",
                "A weaker text after the name",
            ],
            &[
                "cell",
                "impl Into<SharedString>",
                "-",
                "The text of the next column",
            ],
            &[
                "menu",
                "Fn() -> Vec<MenuItem>",
                "-",
                "One menu for the \"⋯\", the right click and the Menu key",
            ],
            &["child / children", "TreeRow", "-", "The rows inside"],
            &["branch", "-", "-", "A branch even without rows inside"],
            &[
                "selectable",
                "bool",
                "true",
                "`false` removes the checkbox of a leaf",
            ],
        ],
    },
    Block::H2("Accessibility"),
    Block::Text(
        "Follows the Treegrid pattern of the WAI-ARIA APG. With `single`, Space on a branch opens or closes it, and Shift and Ctrl + A do not extend. The rows are one tab stop; the two controls of the header come before them. Screen readers hear the level, the position, whether a branch is open and whether the row is chosen.",
    ),
    Block::Table {
        head: &["Key", "Action"],
        rows: &[
            &[
                "Up / Down, Page Up / Page Down, Home / End",
                "Moves between rows",
            ],
            &["Right", "Opens the branch; open, goes to its first row"],
            &[
                "Left",
                "Closes the branch; closed or on a leaf, goes to its parent",
            ],
            &["Space", "Chooses the row, or everything in the branch"],
            &["Shift + Up / Down, Shift + click", "Extends the choice"],
            &["Ctrl + A", "Chooses everything"],
            &[
                "Enter",
                "Opens a leaf (`on_open`), opens or closes a branch",
            ],
            &["Menu, Shift + F10", "The menu of the row"],
        ],
    },
];
