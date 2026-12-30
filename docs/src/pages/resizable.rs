//! Página Resizable (extensão: o coss ui não tem painéis redimensionáveis).

use coss_gpui::kit::{
    AnyElement, App, IntoElement, ParentElement as _, SharedString, Styled as _, Window, div, px,
};
use coss_gpui::{
    ActiveTheme as _, Button, ButtonVariant, IconName, Resizable, ResizablePanel, ResizableState,
    SidebarGroup, SidebarMenu, SidebarMenuButton,
};

use crate::page::{Block, Preview};

/// A moldura de um exemplo.
fn frame(height: f32, group: Resizable, cx: &App) -> AnyElement {
    div()
        .w_full()
        .h(px(height))
        .rounded(px(10.))
        .border_1()
        .border_color(cx.theme().border)
        .overflow_hidden()
        .child(group)
        .into_any_element()
}

/// Um nome no meio do painel.
fn label(text: &'static str) -> impl IntoElement {
    div()
        .size_full()
        .flex()
        .items_center()
        .justify_center()
        .text_size(px(14.))
        .line_height(px(20.))
        .child(text)
}

fn nested(window: &mut Window, cx: &mut App) -> AnyElement {
    let outer = ResizableState::new("resizable-outer", window, cx);
    let inner = ResizableState::new("resizable-inner", window, cx);
    let right = Resizable::vertical(&inner)
        .grip(true)
        .panel(
            ResizablePanel::new()
                .label("Board")
                .min(60.)
                .child(label("Board")),
        )
        .panel(
            ResizablePanel::new()
                .label("Moves")
                .weight(2.)
                .min(60.)
                .child(label("Moves")),
        );
    let group = Resizable::horizontal(&outer)
        .grip(true)
        .panel(
            ResizablePanel::new()
                .label("Players")
                .child(label("Players")),
        )
        .panel(ResizablePanel::new().child(right));
    frame(320., group, cx)
}

fn fixed(window: &mut Window, cx: &mut App) -> AnyElement {
    let state = ResizableState::new("resizable-fixed", window, cx);
    let group = Resizable::horizontal(&state)
        .panel(
            ResizablePanel::new()
                .size(160.)
                .min(120.)
                .max(240.)
                .child(label("List")),
        )
        .panel(ResizablePanel::new().child(label("Content")))
        .panel(
            ResizablePanel::new()
                .size(140.)
                .min(120.)
                .child(label("Details")),
        );
    frame(240., group, cx)
}

const ITEMS: [(&str, IconName); 3] = [
    ("Dashboard", IconName::LayoutGrid),
    ("Players", IconName::Users),
    ("Matches", IconName::Swords),
];

fn collapsible(window: &mut Window, cx: &mut App) -> AnyElement {
    let state = ResizableState::new("resizable-collapse", window, cx);
    let closed = state.is_collapsed(0, cx);
    let menu = SidebarMenu::new().children(ITEMS.iter().enumerate().map(|(ix, (name, icon))| {
        SidebarMenuButton::new(SharedString::from(format!("resizable-item-{ix}")), *name)
            .icon(*icon)
            .active(ix == 0)
    }));
    let toggle = {
        let state = state.clone();
        Button::new("resizable-toggle")
            .variant(ButtonVariant::Outline)
            .label(if closed { "Open" } else { "Collapse" })
            .on_click(move |_, _, cx| state.set_collapsed(0, !closed, cx))
    };
    let group = Resizable::horizontal(&state)
        .panel(
            ResizablePanel::new()
                .size(180.)
                .min(140.)
                .collapsible(48.)
                .child(SidebarGroup::new().child(menu)),
        )
        .panel(
            ResizablePanel::new().child(
                div()
                    .size_full()
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(toggle),
            ),
        );
    frame(240., group, cx)
}

pub const BLOCKS: &[Block] = &[
    Block::Title {
        title: "Resizable",
        description: "Panels with a divider you drag to share the space between them.",
    },
    Block::Preview(Preview {
        id: "resizable-nested",
        width: None,
        code: r#"let outer = ResizableState::new("outer", window, cx);
let inner = ResizableState::new("inner", window, cx);

Resizable::horizontal(&outer)
    .grip(true)
    .panel(ResizablePanel::new().label("Players").child("Players"))
    .panel(ResizablePanel::new().child(
        Resizable::vertical(&inner)
            .grip(true)
            .panel(ResizablePanel::new().label("Board").min(60.).child("Board"))
            .panel(ResizablePanel::new().label("Moves").weight(2.).min(60.).child("Moves")),
    ))"#,
        render: |_, window, cx| nested(window, cx),
    }),
    Block::Text(
        "Not part of coss ui: a coss-gpui extension, made of the ported Separator and the focus ring.",
    ),
    Block::H2("Installation"),
    Block::Text("Part of `coss-gpui`; see the Button page for the dependency."),
    Block::H2("Usage"),
    Block::Code("use coss_gpui::{Resizable, ResizablePanel, ResizableState};"),
    Block::Code(
        r#"let panels = ResizableState::new("panels", window, cx);

Resizable::horizontal(&panels)
    .panel(ResizablePanel::new().size(280.).min(200.).child(list))
    .panel(ResizablePanel::new().child(content))"#,
    ),
    Block::Bullets(&[
        "Drag the divider; Esc while dragging puts it back, and a double click restores the initial sizes.",
        "With the keyboard, Tab reaches the divider: arrows move it 10 px (50 with Shift), Home and End go to the limits, Enter collapses or opens a collapsible panel.",
        "For a screen reader, each divider has the name of the panel before it (`label`; \"Panel 1\" without one), its orientation, the size of that panel and a link to it, as in the W3C Window Splitter pattern.",
    ]),
    Block::H2("Examples"),
    Block::H3("Fixed and elastic"),
    Block::Text(
        "A panel with `size` keeps its pixels when the window changes; the ones without it share what is left, by `weight`. `min` and `max` limit both. In a group with only fixed panels, the last one without a `max` fills the rest; if all have one, they grow up to it and the rest stays empty.",
    ),
    Block::Preview(Preview {
        id: "resizable-fixed",
        width: None,
        code: r#"Resizable::horizontal(&panels)
    .panel(ResizablePanel::new().size(160.).min(120.).max(240.).child(list))
    .panel(ResizablePanel::new().child(content))
    .panel(ResizablePanel::new().size(140.).min(120.).child(details))"#,
        render: |_, window, cx| fixed(window, cx),
    }),
    Block::H3("Collapsible"),
    Block::Text(
        "`collapsible(48.)` lets a panel shut to 48 px when the drag goes past half of its minimum, and open again the same way. Shut to 0, its content leaves the Tab order. `set_collapsed` does it from a button.",
    ),
    Block::Preview(Preview {
        id: "resizable-collapse",
        width: None,
        code: r#"Resizable::horizontal(&panels)
    .panel(ResizablePanel::new().size(180.).min(140.).collapsible(48.).child(menu))
    .panel(ResizablePanel::new().child(content));

panels.set_collapsed(0, true, cx);"#,
        render: |_, window, cx| collapsible(window, cx),
    }),
    Block::H3("Saving the sizes"),
    Block::Text(
        "`on_change` hands over the layout when the person lets go of the divider and at each key; `ResizableState::create` starts with a saved one.",
    ),
    Block::Code(
        r#"let panels = ResizableState::create("panels", saved, cx); // once, kept by the app

Resizable::horizontal(&panels)
    .on_change(|layout, _, _| save(layout.clone()))"#,
    ),
    Block::H2("API Reference"),
    Block::H3("Resizable"),
    Block::Table {
        head: &["Method", "Type", "Default", "Description"],
        rows: &[
            &[
                "horizontal / vertical",
                "&ResizableState",
                "-",
                "Side by side, or one above the other",
            ],
            &["panel", "ResizablePanel", "-", "Adds a panel"],
            &[
                "grip",
                "bool",
                "false",
                "Shows a handle in the middle of the dividers",
            ],
            &[
                "on_change",
                "Fn(&ResizableLayout, …)",
                "-",
                "The person changed the sizes",
            ],
        ],
    },
    Block::H3("ResizablePanel"),
    Block::Table {
        head: &["Method", "Type", "Default", "Description"],
        rows: &[
            &[
                "label",
                "impl Into<SharedString>",
                "\"Panel N\"",
                "The panel's name for a screen reader, also the name of the divider after it",
            ],
            &["size", "f32", "-", "Initial size in px; the panel keeps it"],
            &[
                "weight",
                "f32",
                "1",
                "Share of what is left, without `size`",
            ],
            &["min", "f32", "100", "Smallest size in px"],
            &["max", "f32", "-", "Largest size in px"],
            &["collapsible", "f32", "-", "Shuts to this size (0 hides it)"],
        ],
    },
    Block::H3("ResizableState"),
    Block::Table {
        head: &["Method", "Type", "Default", "Description"],
        rows: &[
            &[
                "layout / set_layout",
                "ResizableLayout",
                "-",
                "Reads and replaces the sizes",
            ],
            &["reset", "-", "-", "Back to the initial sizes"],
            &[
                "is_collapsed / set_collapsed",
                "usize, bool",
                "-",
                "Reads and changes a collapsible panel",
            ],
        ],
    },
];
