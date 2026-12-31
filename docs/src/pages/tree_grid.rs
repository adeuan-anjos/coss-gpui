//! Página Tree Grid (extensão: o coss ui não tem árvore com colunas).

use coss_gpui::kit::{AnyElement, IntoElement, ParentElement as _, Styled as _, div, px};
use coss_gpui::{IconName, MenuItem, TreeColumn, TreeGrid, TreeRow};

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
        "Not part of coss ui. Built from the Item List, the Table measures, the Checkbox, the Button, the Badge and the Context Menu.",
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
            &["expanded", "keys", "-", "Controlled open branches"],
            &[
                "default_expanded",
                "keys",
                "-",
                "Branches open at first, when the tree keeps them",
            ],
            &["selected", "keys", "-", "Controlled chosen leaves"],
            &["row_height", "f32", "32.", "Height of each row"],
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
        "Follows the Treegrid pattern of the WAI-ARIA APG. The rows are one tab stop; the two controls of the header come before them. Screen readers hear the level, the position, whether a branch is open and whether the row is chosen.",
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
