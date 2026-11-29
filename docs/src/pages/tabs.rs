//! Página Tabs — mesmo roteiro de coss.com/ui/docs/components/tabs, com os
//! exemplos dos particles `p-tabs-1` a `p-tabs-15`.

use coss_gpui::kit::{
    App, IntoElement, ParentElement as _, Styled as _, div, prelude::FluentBuilder as _, px,
};
use coss_gpui::{
    ActiveTheme as _, Badge, BadgeSize, BadgeVariant, IconName, Orientation, Tabs, TabsList,
    TabsPanel, TabsSize, TabsTab, TabsVariant,
};

use crate::page::{Block, Preview};

/// `<p className="p-4 text-center text-muted-foreground text-xs">`.
fn panel(value: &'static str, text: &'static str, cx: &App) -> TabsPanel {
    TabsPanel::new(value).child(
        div()
            .p(px(16.))
            .text_center()
            .text_color(cx.theme().muted_foreground)
            .text_size(px(12.))
            .line_height(px(16.))
            .child(text),
    )
}

/// As três abas de texto dos particles 1 a 5, 14 e 15.
fn numbered(id: &'static str, list: TabsList, cx: &App) -> Tabs {
    Tabs::new(id)
        .default_value("tab-1")
        .list(
            list.tab(TabsTab::new("tab-1").label("Tab 1"))
                .tab(TabsTab::new("tab-2").label("Tab 2"))
                .tab(TabsTab::new("tab-3").label("Tab 3")),
        )
        .panel(panel("tab-1", "Tab 1 content", cx))
        .panel(panel("tab-2", "Tab 2 content", cx))
        .panel(panel("tab-3", "Tab 3 content", cx))
}

/// Ícone e nome (Overview, Projects, Settings) dos particles 6, 7 e 11.
fn with_icons(id: &'static str, list: TabsList, cx: &App) -> Tabs {
    Tabs::new(id)
        .default_value("tab-1")
        .list(
            list.tab(
                TabsTab::new("tab-1")
                    .icon(IconName::House)
                    .label("Overview"),
            )
            .tab(
                TabsTab::new("tab-2")
                    .icon(IconName::PanelsTopLeft)
                    .label("Projects"),
            )
            .tab(
                TabsTab::new("tab-3")
                    .icon(IconName::Settings)
                    .label("Settings"),
            ),
        )
        .panel(panel("tab-1", "Overview content", cx))
        .panel(panel("tab-2", "Projects content", cx))
        .panel(panel("tab-3", "Settings content", cx))
}

/// Só o ícone, com `aria-label` (particles 8, 12 e 13).
fn icon_tab(value: &'static str, icon: IconName, label: &'static str) -> TabsTab {
    TabsTab::new(value).icon(icon).accessibility_label(label)
}

/// Overview, Projects e Settings só com ícones (particles 8 e 13).
fn icon_only(id: &'static str, tooltips: bool, cx: &App) -> Tabs {
    let tab = |value, icon, label| {
        let tab = icon_tab(value, icon, label);
        if tooltips { tab.tooltip(label) } else { tab }
    };
    Tabs::new(id)
        .items_center()
        .default_value("tab-1")
        .list(
            TabsList::new()
                .tab(tab("tab-1", IconName::House, "Overview"))
                .tab(tab("tab-2", IconName::PanelsTopLeft, "Projects"))
                .tab(tab("tab-3", IconName::Settings, "Settings")),
        )
        .panel(panel("tab-1", "Overview content", cx))
        .panel(panel("tab-2", "Projects content", cx))
        .panel(panel("tab-3", "Settings content", cx))
}

/// `<div className="border-b"><TabsList variant="underline">` (vertical:
/// `border-s`).
fn underline(vertical: bool, cx: &App) -> TabsList {
    let border = cx.theme().border;
    TabsList::new()
        .variant(TabsVariant::Underline)
        .wrap(move |list| {
            div()
                .flex()
                .map(|this| {
                    if vertical {
                        this.border_l_1()
                    } else {
                        this.border_b_1()
                    }
                })
                .border_color(border)
                .child(list)
                .into_any_element()
        })
}

/// `<Tabs className="w-full flex-row" orientation="vertical">` (particles 4 e
/// 11; o 3 sem `flex-row`, que a vertical já tem).
fn vertical(tabs: Tabs) -> Tabs {
    tabs.orientation(Orientation::Vertical).w_full()
}

/// `<Badge variant="outline" className="not-in-data-active:text-muted-foreground">`
/// do particle 10.
fn count_tab(value: &'static str, label: &'static str, count: &'static str, cx: &App) -> TabsTab {
    let muted = cx.theme().muted_foreground;
    TabsTab::new(value).label(label).child_with(move |state| {
        Badge::new(count)
            .variant(BadgeVariant::Outline)
            .label(count)
            .when(!state.active, |this| this.text_color(muted))
            .into_any_element()
    })
}

/// p-tabs-9: `h-auto! flex-col gap-1.5 py-[calc(--spacing(N)-1px)]` e ícone
/// `opacity-64`.
fn stacked(value: &'static str, icon: IconName, label: &'static str, py: f32) -> TabsTab {
    let tab = TabsTab::new(value)
        .icon_with_opacity(icon, 0.64)
        .label(label);
    tab.h_auto().flex_col().gap(px(6.)).py(px(py))
}

const NUMBERED_CODE: &str = r#"// `content` = div().p(px(16.)).text_center().text_xs().text_color(muted)
Tabs::new("tabs")
    .default_value("tab-1")
    .list(
        TabsList::new()
            .tab(TabsTab::new("tab-1").label("Tab 1"))
            .tab(TabsTab::new("tab-2").label("Tab 2"))
            .tab(TabsTab::new("tab-3").label("Tab 3")),
    )
    .panel(TabsPanel::new("tab-1").child(content("Tab 1 content")))
    .panel(TabsPanel::new("tab-2").child(content("Tab 2 content")))
    .panel(TabsPanel::new("tab-3").child(content("Tab 3 content")))"#;

const UNDERLINE_LIST: &str = r#"TabsList::new()
    .variant(TabsVariant::Underline)
    .wrap(|list| div().flex().border_b_1().border_color(theme.border).child(list).into_any_element())"#;

pub const BLOCKS: &[Block] = &[
    Block::Title {
        title: "Tabs",
        description: "A component for toggling between related panels on the same page.",
    },
    Block::Preview(Preview {
        id: "tabs-hero",
        width: None,
        code: NUMBERED_CODE,
        render: |_, _, cx| numbered("tabs-hero-tabs", TabsList::new(), cx).into_any_element(),
    }),
    Block::H2("Installation"),
    Block::Text(
        "Part of `coss-gpui`; see the Button page for the dependency. Tabs shares its sizes, icon layout and indicator surface with the Segmented Control, as in coss ui.",
    ),
    Block::H2("Usage"),
    Block::Code("use coss_gpui::{Tabs, TabsList, TabsPanel, TabsTab};"),
    Block::Code(
        r#"Tabs::new("tabs")
    .default_value("tab-1")
    .list(
        TabsList::new()
            .tab(TabsTab::new("tab-1").label("Tab 1"))
            .tab(TabsTab::new("tab-2").label("Tab 2"))
            .tab(TabsTab::new("tab-3").label("Tab 3")),
    )
    .panel(TabsPanel::new("tab-1").child("Tab 1 content"))
    .panel(TabsPanel::new("tab-2").child("Tab 2 content"))
    .panel(TabsPanel::new("tab-3").child("Tab 3 content"))"#,
    ),
    Block::H2("API Reference"),
    Block::H3("Tabs"),
    Block::Text(
        "Root component (`Tabs.Root` from Base UI): a column with an 8 px gap, a row when vertical. Accepts style methods, like `className`.",
    ),
    Block::Table {
        head: &["Method", "Type", "Default", "Description"],
        rows: &[
            &[
                "default_value",
                "SharedString",
                "first enabled tab",
                "Initial value when the tabs keep their own; a missing or disabled value falls back to the first enabled tab",
            ],
            &["value", "SharedString", "-", "Controlled value"],
            &[
                "on_value_change",
                "Fn(SharedString, &mut Window, &mut App)",
                "-",
                "Receives the value of the activated tab",
            ],
            &[
                "orientation",
                "Orientation",
                "Horizontal",
                "Layout and arrow keys (Up and Down when vertical)",
            ],
            &["list / panel", "TabsList / TabsPanel", "-", "The parts"],
        ],
    },
    Block::H3("TabsList"),
    Block::Text(
        "Container for tab triggers (`Tabs.List`). The list is a single Tab stop on the active tab; the arrow keys move focus between tabs and wrap, Home and End go to the ends, and moving focus does not activate.",
    ),
    Block::Table {
        head: &["Method", "Type", "Default", "Description"],
        rows: &[
            &[
                "size",
                "TabsSize",
                "Default",
                "Controls the size of all tab items: Sm (26 px), Default (30 px) or Lg (34 px)",
            ],
            &[
                "variant",
                "TabsVariant",
                "Default",
                "Controls the tabs styling: Default or Underline",
            ],
            &[
                "radius",
                "f32",
                "10",
                "`[--radius:N]`: the list's `rounded-lg`; tabs and indicator use N − 2",
            ],
            &[
                "wrap",
                "FnOnce(AnyElement) -> AnyElement",
                "-",
                "Places the list inside a container (the bordered `div` of the underline examples)",
            ],
        ],
    },
    Block::H3("TabsTab"),
    Block::Text(
        "Individual tab trigger (`Tabs.Tab`). Inactive text is `muted-foreground` at 72% (full in the underline variant), full on hover, `foreground` when active, with a 150 ms transition; underline tabs get an `accent` background on hover; keyboard focus draws a 2 px `ring`. Accepts style methods, like `className`.",
    ),
    Block::Table {
        head: &["Method", "Type", "Default", "Description"],
        rows: &[
            &[
                "icon / label",
                "IconName / SharedString",
                "-",
                "Content; icons are 16 px at 80%",
            ],
            &[
                "icon_with_opacity",
                "IconName, f32",
                "-",
                "An icon with its own `opacity-*`",
            ],
            &[
                "child_with",
                "FnOnce(TabState) -> AnyElement",
                "-",
                "Other content built from the tab state (`in-data-active:`)",
            ],
            &["size", "TabsSize", "list size", "Overrides the list size"],
            &["tooltip", "SharedString", "-", "Wraps the tab in a Tooltip"],
            &["disabled", "bool", "false", "64% opacity, not focusable"],
            &[
                "accessibility_label",
                "SharedString",
                "-",
                "Required for icon-only tabs",
            ],
        ],
    },
    Block::H3("TabsPanel"),
    Block::Text(
        "Content panel for each tab (`Tabs.Panel`). Only the active panel is rendered, and it is a Tab stop. Accepts children and style methods.",
    ),
    Block::H3("TabsIndicator"),
    Block::Text(
        "Visual indicator for the active tab (`Tabs.Indicator`), drawn by the list: the Segmented Control surface behind the tabs, or a 2 px `primary` line in the underline variant. It moves to the active tab over 200 ms with the Tailwind ease-in-out curve (width and position; the height jumps) and is hidden until the tabs are measured.",
    ),
    Block::H2("Examples"),
    Block::Text(
        "For guidance on choosing between Tabs, Radio Group, Toggle Group, and navigation links, see Segmented Control.",
    ),
    Block::Text(
        "Tabs use the same optical sizing as segmented controls. The default surface is slightly taller than a Button of the same size so its inset active indicator remains visually balanced alongside adjacent controls.",
    ),
    Block::H3("Small"),
    Block::Preview(Preview {
        id: "tabs-sm",
        width: None,
        code: r#"Tabs::new("tabs")
    .default_value("tab-1")
    .list(TabsList::new().size(TabsSize::Sm) /* tabs */)
    /* panels */"#,
        render: |_, _, cx| {
            numbered("tabs-sm-tabs", TabsList::new().size(TabsSize::Sm), cx).into_any_element()
        },
    }),
    Block::H3("Large"),
    Block::Preview(Preview {
        id: "tabs-lg",
        width: None,
        code: r#"Tabs::new("tabs")
    .default_value("tab-1")
    .list(TabsList::new().size(TabsSize::Lg) /* tabs */)
    /* panels */"#,
        render: |_, _, cx| {
            numbered("tabs-lg-tabs", TabsList::new().size(TabsSize::Lg), cx).into_any_element()
        },
    }),
    Block::H3("Underline Variant"),
    Block::Preview(Preview {
        id: "tabs-underline",
        width: None,
        code: UNDERLINE_LIST,
        render: |_, _, cx| {
            numbered("tabs-underline-tabs", underline(false, cx), cx).into_any_element()
        },
    }),
    Block::H3("Vertical Orientation"),
    Block::Preview(Preview {
        id: "tabs-vertical",
        width: Some(320.),
        code: r#"Tabs::new("tabs")
    .orientation(Orientation::Vertical)
    .w_full()
    .default_value("tab-1")
    .list(TabsList::new() /* tabs */)
    /* panels */"#,
        render: |_, _, cx| {
            vertical(numbered("tabs-vertical-tabs", TabsList::new(), cx)).into_any_element()
        },
    }),
    Block::H3("Underline with Vertical Orientation"),
    Block::Preview(Preview {
        id: "tabs-underline-vertical",
        width: Some(320.),
        code: r#"Tabs::new("tabs")
    .orientation(Orientation::Vertical)
    .w_full()
    .default_value("tab-1")
    .list(
        TabsList::new()
            .variant(TabsVariant::Underline)
            .wrap(|list| div().flex().border_l_1().border_color(theme.border).child(list).into_any_element()),
    )
    /* panels */"#,
        render: |_, _, cx| {
            vertical(numbered(
                "tabs-underline-vertical-tabs",
                underline(true, cx),
                cx,
            ))
            .into_any_element()
        },
    }),
    Block::H2("More examples"),
    Block::Text("The other Tabs particles of coss ui."),
    Block::H3("Full rounded triggers"),
    Block::Preview(Preview {
        id: "tabs-rounded",
        width: None,
        code: r#"TabsList::new().radius(9999.) /* `[--radius:9999px]` */"#,
        render: |_, _, cx| {
            numbered("tabs-rounded-tabs", TabsList::new().radius(9999.), cx).into_any_element()
        },
    }),
    Block::H3("Icon before name"),
    Block::Preview(Preview {
        id: "tabs-icons",
        width: None,
        code: r#"TabsList::new()
    .tab(TabsTab::new("tab-1").icon(IconName::House).label("Overview"))
    .tab(TabsTab::new("tab-2").icon(IconName::PanelsTopLeft).label("Projects"))
    .tab(TabsTab::new("tab-3").icon(IconName::Settings).label("Settings"))"#,
        render: |_, _, cx| with_icons("tabs-icons-tabs", TabsList::new(), cx).into_any_element(),
    }),
    Block::H3("Icon before name and underline"),
    Block::Preview(Preview {
        id: "tabs-icons-underline",
        width: None,
        code: r#"TabsList::new()
    .variant(TabsVariant::Underline)
    .wrap(|list| div().flex().border_b_1().border_color(theme.border).child(list).into_any_element())
    .tab(TabsTab::new("tab-1").icon(IconName::House).label("Overview"))
    /* … */"#,
        render: |_, _, cx| {
            with_icons("tabs-icons-underline-tabs", underline(false, cx), cx).into_any_element()
        },
    }),
    Block::H3("Icon only"),
    Block::Preview(Preview {
        id: "tabs-icon-only",
        width: None,
        code: r#"Tabs::new("tabs")
    .items_center()
    .default_value("tab-1")
    .list(
        TabsList::new()
            .tab(TabsTab::new("tab-1").icon(IconName::House).accessibility_label("Overview"))
            .tab(TabsTab::new("tab-2").icon(IconName::PanelsTopLeft).accessibility_label("Projects"))
            .tab(TabsTab::new("tab-3").icon(IconName::Settings).accessibility_label("Settings")),
    )
    /* panels */"#,
        render: |_, _, cx| icon_only("tabs-icon-only-tabs", false, cx).into_any_element(),
    }),
    Block::H3("Underline and icon on top"),
    Block::Preview(Preview {
        id: "tabs-stacked",
        width: None,
        code: r#"TabsTab::new("tab-1")
    .icon_with_opacity(IconName::House, 0.64)
    .label("Overview")
    .h_auto()
    .flex_col()
    .gap(px(6.))
    .py(px(7.)) // Packages: py(px(9.)), as in the particle"#,
        render: |_, _, cx| {
            Tabs::new("tabs-stacked-tabs")
                .items_center()
                .default_value("tab-1")
                .list(
                    underline(false, cx)
                        .tab(stacked("tab-1", IconName::House, "Overview", 7.))
                        .tab(stacked("tab-2", IconName::PanelsTopLeft, "Projects", 7.))
                        .tab(stacked("tab-3", IconName::Box, "Packages", 9.)),
                )
                .panel(panel("tab-1", "Overview content", cx))
                .panel(panel("tab-2", "Projects content", cx))
                .panel(panel("tab-3", "Packages content", cx))
                .into_any_element()
        },
    }),
    Block::H3("Count badge"),
    Block::Preview(Preview {
        id: "tabs-count",
        width: None,
        code: r#"TabsTab::new("tab-1").label("All").child_with(move |state| {
    Badge::new("all-count")
        .variant(BadgeVariant::Outline)
        .label("128")
        .when(!state.active, |this| this.text_color(theme.muted_foreground))
        .into_any_element()
})"#,
        render: |_, _, cx| {
            Tabs::new("tabs-count-tabs")
                .default_value("tab-1")
                .list(
                    TabsList::new()
                        .tab(count_tab("tab-1", "All", "128", cx))
                        .tab(count_tab("tab-2", "Pending", "8", cx))
                        .tab(count_tab("tab-3", "Completed", "120", cx)),
                )
                .panel(panel("tab-1", "All items content", cx))
                .panel(panel("tab-2", "Pending items content", cx))
                .panel(panel("tab-3", "Completed items content", cx))
                .into_any_element()
        },
    }),
    Block::H3("Vertical with underline and icon before name"),
    Block::Preview(Preview {
        id: "tabs-icons-underline-vertical",
        width: Some(320.),
        code: r#"Tabs::new("tabs")
    .orientation(Orientation::Vertical)
    .w_full()
    .list(
        TabsList::new()
            .variant(TabsVariant::Underline)
            .wrap(|list| div().flex().border_l_1().border_color(theme.border).child(list).into_any_element())
            .tab(TabsTab::new("tab-1").icon(IconName::House).label("Overview"))
            /* … */,
    )"#,
        render: |_, _, cx| {
            vertical(with_icons(
                "tabs-icons-underline-vertical-tabs",
                underline(true, cx),
                cx,
            ))
            .into_any_element()
        },
    }),
    Block::H3("Icon only and count badge"),
    Block::Preview(Preview {
        id: "tabs-icon-badge",
        width: None,
        code: r#"TabsTab::new("tab-2")
    .icon(IconName::Inbox)
    .accessibility_label("Inbox")
    .w(px(40.)) // `size-10!`
    .h(px(40.))
    .child_with(move |state| {
        Badge::new("inbox-count")
            .size(BadgeSize::Sm)
            .radius(f32::INFINITY)
            .label("5")
            .absolute()
            .top_0()
            .right_0()
            .when(!state.active, |this| this.group_opacity(0.64, over(theme.muted, theme.background)))
            .into_any_element()
    })"#,
        render: |_, _, cx| {
            // A superfície opaca por baixo: `bg-muted` da lista sobre o fundo.
            let muted = coss_gpui::theme::over(cx.theme().muted, cx.theme().background);
            let square = |tab: TabsTab| tab.w(px(40.)).h(px(40.));
            Tabs::new("tabs-icon-badge-tabs")
                .items_center()
                .default_value("tab-1")
                .list(
                    TabsList::new()
                        .tab(square(icon_tab("tab-1", IconName::House, "Overview")))
                        .tab(square(
                            icon_tab("tab-2", IconName::Inbox, "Inbox").child_with(move |state| {
                                Badge::new("tabs-icon-badge-count")
                                    .size(BadgeSize::Sm)
                                    .radius(f32::INFINITY)
                                    .label("5")
                                    .absolute()
                                    .top_0()
                                    .right_0()
                                    .when(!state.active, |this| this.group_opacity(0.64, muted))
                                    .into_any_element()
                            }),
                        ))
                        .tab(square(icon_tab("tab-3", IconName::Settings, "Settings"))),
                )
                .panel(panel("tab-1", "Overview content", cx))
                .panel(panel("tab-2", "Inbox content", cx))
                .panel(panel("tab-3", "Settings content", cx))
                .into_any_element()
        },
    }),
    Block::H3("Icon only and grouped tooltips"),
    Block::Preview(Preview {
        id: "tabs-tooltips",
        width: None,
        code: r#"TabsTab::new("tab-1")
    .icon(IconName::House)
    .accessibility_label("Overview")
    .tooltip("Overview")"#,
        render: |_, _, cx| icon_only("tabs-tooltips-tabs", true, cx).into_any_element(),
    }),
    Block::H2("Not ported"),
    Block::Bullets(&[
        "Disabled tabs: Base UI keeps them focusable (`focusableWhenDisabled`) and reachable with the arrow keys; here they are skipped and leave the Tab order, because GPUI cannot mark a focusable element as disabled for assistive technology.",
        "`activateOnFocus` and `loopFocus={false}` on the list: focus never activates and always wraps, the Base UI defaults.",
        "`keepMounted` on panels: inactive panels are never rendered.",
        "Right-to-left layouts: the arrow keys always follow left-to-right order.",
        "`TooltipProvider` (instant switching between neighbouring tooltips in \"Icon only and grouped tooltips\"): not ported, see Tooltip.",
        "Touch sizing (`h-8.5`, `text-base` below the `sm` breakpoint): the desktop sizes are used.",
    ]),
];
