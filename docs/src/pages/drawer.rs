//! Página Drawer — mesmo roteiro de coss.com/ui/docs/components/drawer
//! (`apps/ui/content/docs/components/drawer.mdx`), com os exemplos portados
//! dos particles `p-drawer-1`, `p-drawer-4`, `p-drawer-5`, `p-drawer-6`,
//! `p-drawer-15`, `p-drawer-7`, `p-drawer-9`, `p-drawer-11` e `p-drawer-13`.
//!
//! Classes dos particles e onde estão:
//!
//! | Classe | Aqui |
//! |---|---|
//! | `text-center` (cabeçalhos de `p-drawer-1` e `p-drawer-7`) | `DrawerHeader::text_center` |
//! | `justify-center sm:justify-center` (rodapés `bare`) | `DrawerFooter::justify_center` |
//! | `flex flex-wrap gap-2` (`p-drawer-4`, `p-drawer-5`) | `row_wrap` |
//! | `text-muted-foreground text-sm` (conteúdo das gavetas de lado) | `side_text` |
//! | `flex flex-col gap-2`, `h-12 shrink-0 rounded-xl border bg-muted` (`p-drawer-6`, `p-drawer-9`) | `boxes` |
//! | `[--drawer-height:calc(100dvh-3rem)]`, `min-h-0 flex-1`, `h-12 shrink-0 rounded-xl bg-muted`, `mx-3 mb-3` (`p-drawer-15`) | `DrawerPopup::height(janela − 48)`, `panel_inside`, `boxes(…, false)`, a margem do compositor |
//! | `flex justify-center`, `size-48 shrink-0 rounded-xl border bg-muted`, `size-32 shrink-0 rounded-full border bg-muted` (`p-drawer-7`) | `shape` |
//! | `-mx-[calc(--spacing(3)-1px)] flex flex-col gap-0.5`, `justify-start` (`p-drawer-11`) | `nav_links`: margem de −11 px e `Button::justify_start` |

use coss_gpui::kit::{
    AnyElement, App, Div, IntoElement, ParentElement as _, SharedString, Styled as _, Window, div,
    px,
};
use coss_gpui::{
    ActionAlign, ActiveTheme as _, Button, ButtonSize, ButtonVariant, Composer,
    ComposerActionGroup, ComposerActions, ComposerInput, ComposerItem, ComposerItemType,
    ComposerItemValue, ComposerList, ComposerPopup, ComposerState, ComposerSubmit, ComposerTrigger,
    Drawer, DrawerClose, DrawerDescription, DrawerFooter, DrawerFooterVariant, DrawerHandle,
    DrawerHeader, DrawerPanel, DrawerPopup, DrawerPosition, DrawerTitle, DrawerTrigger,
    DrawerVariant, IconName, Menu, MenuCheckboxItem, MenuCheckboxVariant, MenuItem, MenuRadioGroup,
    MenuRadioItem, MenuSub,
};

use crate::page::{Block, Preview};

fn outline(id: impl Into<SharedString>, label: &'static str) -> Button {
    let id: SharedString = id.into();
    Button::new(coss_gpui::kit::ElementId::Name(id))
        .variant(ButtonVariant::Outline)
        .label(label)
}

/// `flex flex-wrap gap-2`.
fn row_wrap() -> Div {
    div().flex().flex_wrap().gap(px(8.))
}

/// `<p className="text-muted-foreground text-sm">`.
fn side_text(text: &'static str, cx: &App) -> Div {
    div()
        .text_color(cx.theme().muted_foreground)
        .text_size(px(14.))
        .line_height(px(20.))
        .child(text)
}

/// `flex flex-col gap-2` com `count` caixas `h-12 shrink-0 rounded-xl
/// bg-muted` (com `border` em `p-drawer-6` e `p-drawer-9`).
fn boxes(count: usize, border: bool, cx: &App) -> Div {
    let theme = cx.theme();
    div()
        .flex()
        .flex_col()
        .gap(px(8.))
        .children((0..count).map(|_| {
            let item = div()
                .h(px(48.)) // h-12
                .flex_shrink_0()
                .rounded(px(14.)) // rounded-xl
                .bg(theme.muted);
            if border {
                item.border_1().border_color(theme.border)
            } else {
                item
            }
        }))
}

/// As quatro gavetas de lado de `p-drawer-4` (inset) e `p-drawer-5`
/// (straight).
fn sides(
    prefix: &'static str,
    variant: DrawerVariant,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let positions = [
        (DrawerPosition::Right, "Right", "Content from the right."),
        (DrawerPosition::Left, "Left", "Content from the left."),
        (DrawerPosition::Top, "Top", "Content from the top."),
        (DrawerPosition::Bottom, "Bottom", "Content from the bottom."),
    ];
    row_wrap()
        .children(positions.map(|(position, label, text)| {
            let handle =
                DrawerHandle::new(SharedString::from(format!("{prefix}-{label}")), window, cx);
            Drawer::new(&handle)
                .position(position)
                .child(DrawerTrigger::new(
                    &handle,
                    outline(format!("{prefix}-{label}-trigger"), label),
                ))
                .popup(move |_, _, cx| {
                    DrawerPopup::new()
                        .variant(variant)
                        .header(DrawerHeader::new().child(DrawerTitle::new(label)))
                        .panel(
                            DrawerPanel::new(SharedString::from(format!("{prefix}-{label}-panel")))
                                .child(side_text(text, cx)),
                        )
                })
        }))
        .into_any_element()
}

/// `flex justify-center` com a forma de `p-drawer-7`.
fn shape(size: f32, round: bool, cx: &App) -> Div {
    let theme = cx.theme();
    div().flex().justify_center().child(
        div()
            .size(px(size))
            .flex_shrink_0()
            .when_round(round)
            .border_1()
            .border_color(theme.border)
            .bg(theme.muted),
    )
}

trait RoundShape {
    fn when_round(self, round: bool) -> Self;
}

impl RoundShape for Div {
    fn when_round(self, round: bool) -> Self {
        if round {
            self.rounded_full() // rounded-full
        } else {
            self.rounded(px(14.)) // rounded-xl
        }
    }
}

fn centered_header(title: &'static str, description: &'static str) -> DrawerHeader {
    DrawerHeader::new()
        .text_center()
        .child(DrawerTitle::new(title))
        .child(DrawerDescription::new(description))
}

fn bare_footer() -> DrawerFooter {
    DrawerFooter::new()
        .variant(DrawerFooterVariant::Bare)
        .justify_center()
}

const HERO_CODE: &str = r#"let drawer = DrawerHandle::new("notifications", window, cx);
Drawer::new(&drawer)
    .child(DrawerTrigger::new(&drawer, Button::new("open").variant(ButtonVariant::Outline).label("Open drawer")))
    .popup(|drawer, _, _| {
        DrawerPopup::new()
            .show_bar(true)
            .header(DrawerHeader::new().text_center()
                .child(DrawerTitle::new("Notifications"))
                .child(DrawerDescription::new("This is the description of the drawer.")))
            .footer(DrawerFooter::new().variant(DrawerFooterVariant::Bare).justify_center()
                .child(DrawerClose::new(drawer, Button::new("close").variant(ButtonVariant::Outline).label("Close"))))
    })"#;

const SIDES_CODE: &str = r#"div().flex().flex_wrap().gap(px(8.)).children([
    (DrawerPosition::Right, "Right"), (DrawerPosition::Left, "Left"),
    (DrawerPosition::Top, "Top"), (DrawerPosition::Bottom, "Bottom"),
].map(|(position, label)| {
    let drawer = DrawerHandle::new(label, window, cx);
    Drawer::new(&drawer)
        .position(position)
        .child(DrawerTrigger::new(&drawer, Button::new(label).variant(ButtonVariant::Outline).label(label)))
        .popup(move |_, _, cx| DrawerPopup::new()
            .variant(DrawerVariant::Inset)
            .header(DrawerHeader::new().child(DrawerTitle::new(label)))
            .panel(DrawerPanel::new("panel").child(
                div().text_color(cx.theme().muted_foreground).text_size(px(14.)).child("Content from the right."))))
}))"#;

const SCROLL_CODE: &str = r#"Drawer::new(&drawer)
    .child(DrawerTrigger::new(&drawer, Button::new("open").variant(ButtonVariant::Outline).label("Scrollable content")))
    .popup(|drawer, _, cx| DrawerPopup::new()
        .show_bar(true)
        .header(DrawerHeader::new().child(DrawerTitle::new("Scrollable content")))
        .panel(DrawerPanel::new("panel").child(
            div().flex().flex_col().gap(px(8.)).children((0..48).map(|_| {
                div().h(px(48.)).flex_shrink_0().rounded(px(14.)).border_1()
                    .border_color(cx.theme().border).bg(cx.theme().muted)
            }))))
        .footer(DrawerFooter::new()
            .child(DrawerClose::new(drawer, Button::new("close").variant(ButtonVariant::Outline).label("Close")))))"#;

const KEYBOARD_CODE: &str = r#"Drawer::new(&drawer)
    .child(DrawerTrigger::new(&drawer, Button::new("open").variant(ButtonVariant::Outline).label("Open chat drawer")))
    .popup(move |_, window, cx| DrawerPopup::new()
        .show_bar(true)
        .height(window.viewport_size().height.into::<f32>() - 48.) // [--drawer-height:calc(100dvh-3rem)]
        .header(DrawerHeader::new().child(DrawerTitle::new("Chat")))
        .panel_inside(div().min_h_0().flex_1(), DrawerPanel::new("panel").child(blocks))
        .child(div().mx(px(12.)).mb(px(12.)).child(
            Composer::new(&draft)
                .triggers(vec![ComposerTrigger::new("@", people), ComposerTrigger::new("/", actions)])
                .on_submit(move |_, window, cx| draft.update(cx, |d, cx| d.clear(window, cx)))
                .input(ComposerInput::new().accessibility_label("Message").placeholder("Write a message…"))
                .popup(ComposerPopup::new().list(ComposerList::new(|item, _, _, _| {
                    ComposerItem::new(item).child(item.label.clone())
                })))
                .actions(ComposerActions::new().group(ComposerActionGroup::new().align(ActionAlign::End)
                    .child(ComposerSubmit::new(&draft, Button::new("send").size(ButtonSize::Icon)
                        .icon(IconName::ArrowUp).accessibility_label("Send message")))))
        )))"#;

const NESTED_CODE: &str = r#"Drawer::new(&first)
    .child(DrawerTrigger::new(&first, Button::new("open").variant(ButtonVariant::Outline).label("Nested drawers")))
    .popup(|first, window, cx| {
        // Uma gaveta criada dentro do conteúdo de outra fica aninhada nela.
        let second = DrawerHandle::new("second", window, cx);
        DrawerPopup::new()
            .show_bar(true)
            .header(DrawerHeader::new().text_center()
                .child(DrawerTitle::new("First step"))
                .child(DrawerDescription::new("This is the first step. …")))
            .footer(DrawerFooter::new().variant(DrawerFooterVariant::Bare).justify_center()
                .child(DrawerClose::new(first, Button::new("cancel").variant(ButtonVariant::Ghost).label("Cancel")))
                .child(Drawer::new(&second)
                    .child(DrawerTrigger::new(&second, Button::new("continue").variant(ButtonVariant::Outline).label("Continue")))
                    .popup(|second, window, cx| /* "Second step", then "Third step" */ todo!())))
    })"#;

const SNAP_CODE: &str = r#"Drawer::new(&drawer)
    .position(DrawerPosition::Bottom)
    .child(DrawerTrigger::new(&drawer, Button::new("open").variant(ButtonVariant::Outline).label("With snap points")))
    .popup(|_, _, cx| DrawerPopup::new()
        .show_bar(true)
        .header(DrawerHeader::new()
            .child(DrawerTitle::new("Snap Points"))
            .child(DrawerDescription::new("Drag the drawer to snap between a compact peek and full-height view.")))
        .panel(DrawerPanel::new("panel").child(boxes(48))))"#;

const MENU_CODE: &str = r##"Drawer::new(&drawer)
    .position(DrawerPosition::Left)
    .child(DrawerTrigger::new(&drawer, Button::new("open").variant(ButtonVariant::Outline).label("Open menu")))
    .popup(|drawer, _, _| DrawerPopup::new()
        .variant(DrawerVariant::Straight)
        .show_close_button(true)
        .header(DrawerHeader::new().child(DrawerTitle::new("Menu")))
        .panel(DrawerPanel::new("panel").child(
            // gpui: -mx-[calc(--spacing(3)-1px)] (−11 px)
            div().mx(px(-11.)).flex().flex_col().gap(px(2.)).children(
                ["Home", "Profile", "Settings", "Sign out"].map(|label| {
                    DrawerClose::new(drawer, Button::new(label).variant(ButtonVariant::Ghost)
                        .justify_start().href("#").label(label))
                })))))"##;

const RESPONSIVE_MENU_CODE: &str = r#"// At desktop width the example shows the Menu; the drawer branch is for
// narrow screens (see Not ported).
Menu::new("menu", Button::new("open").size(ButtonSize::Icon).variant(ButtonVariant::Outline)
        .icon(IconName::Ellipsis).accessibility_label("Open menu"))
    .label("Actions")
    .item(MenuItem::new("Edit").icon(IconName::Pencil))
    .item(MenuItem::new("Duplicate").icon(IconName::Copy))
    .item(MenuItem::new("Share").icon(IconName::Share))
    .separator()
    .checkbox(MenuCheckboxItem::new("Shuffle"))
    // …
    .label("Danger zone")
    .item(MenuItem::new("Delete").icon(IconName::Trash).destructive())"#;

pub const BLOCKS: &[Block] = &[
    Block::Title {
        title: "Drawer",
        description: "A panel that slides in from the edge of the screen with swipe gestures, snap points, and nested drawer support.",
    },
    // p-drawer-1
    Block::Preview(Preview {
        id: "drawer-hero",
        width: None,
        code: HERO_CODE,
        render: |_, window, cx| {
            let handle = DrawerHandle::new("drawer-hero-drawer", window, cx);
            if crate::pages::util::opened("drawer-hero-drawer") && !handle.is_open(cx) {
                let open = handle.clone();
                window.defer(cx, move |window, cx| open.open(window, cx));
            }
            Drawer::new(&handle)
                .child(DrawerTrigger::new(
                    &handle,
                    outline("drawer-hero-trigger", "Open drawer"),
                ))
                .popup(|drawer, _, _| {
                    DrawerPopup::new()
                        .show_bar(true)
                        .header(centered_header(
                            "Notifications",
                            "This is the description of the drawer.",
                        ))
                        .footer(bare_footer().child(DrawerClose::new(
                            drawer,
                            outline("drawer-hero-close", "Close"),
                        )))
                })
                .into_any_element()
        },
    }),
    Block::H2("Installation"),
    Block::Text("Part of `coss-gpui`; see the Button page for the dependency."),
    Block::H2("Usage"),
    Block::Code(
        "use coss_gpui::{Drawer, DrawerClose, DrawerDescription, DrawerFooter, DrawerHandle, DrawerHeader, DrawerPanel, DrawerPopup, DrawerTitle, DrawerTrigger};",
    ),
    Block::Code(
        r#"let drawer = DrawerHandle::new("drawer", window, cx);
Drawer::new(&drawer)
    .child(DrawerTrigger::new(&drawer, Button::new("open").label("Open")))
    .popup(|drawer, _, _| DrawerPopup::new()
        .header(DrawerHeader::new()
            .child(DrawerTitle::new("Drawer Title"))
            .child(DrawerDescription::new("Drawer Description")))
        .panel(DrawerPanel::new("panel").child("Content"))
        .footer(DrawerFooter::new()
            .child(DrawerClose::new(drawer, Button::new("close").label("Close")))))"#,
    ),
    Block::Text(
        "The drawer is modal: the page below does not react, focus stays inside, and Escape or a click outside closes the front drawer. Focus moves into the drawer when it opens and returns to the trigger when it closes. Entry takes 450 ms and exit 400 ms on `cubic-bezier(0.32, 0.72, 0, 1)`; with reduced motion the drawer appears at once.",
    ),
    Block::H2("API Reference"),
    Block::H3("Drawer"),
    Block::Table {
        head: &["Method", "Type", "Default", "Description"],
        rows: &[
            &[
                "new",
                "&DrawerHandle",
                "-",
                "Root. The handle keeps the open state (`DrawerCreateHandle`); triggers anywhere can use it",
            ],
            &[
                "position",
                "DrawerPosition",
                "Bottom",
                "Controls which edge the drawer opens from",
            ],
            &["open", "bool", "-", "Controlled open state"],
            &[
                "on_open_change",
                "Fn(bool, &DrawerOpenChange, &mut Window, &mut App)",
                "-",
                "Open requests with their reason; `details.cancel()` keeps the drawer as it is",
            ],
            &[
                "on_open_change_complete",
                "Fn(bool, &mut Window, &mut App)",
                "-",
                "Called when the exit animation ends",
            ],
            &[
                "popup",
                "Fn(&DrawerHandle, &mut Window, &mut App) -> DrawerPopup",
                "-",
                "The popup, built while the drawer is visible. A `DrawerHandle` created inside it is a nested drawer",
            ],
        ],
    },
    Block::H3("DrawerTrigger"),
    Block::Text(
        "`DrawerTrigger::new(&handle, button)`: the button opens the drawer. `on_click` runs before opening.",
    ),
    Block::H3("DrawerPopup"),
    Block::Table {
        head: &["Method", "Type", "Default", "Description"],
        rows: &[
            &[
                "variant",
                "DrawerVariant",
                "Default",
                "`Straight` removes rounded corners, `Inset` adds 16 px around the drawer",
            ],
            &[
                "show_close_button",
                "bool",
                "false",
                "A close button in the top-right corner",
            ],
            &[
                "close_label",
                "impl Into<SharedString>",
                "\"Close\"",
                "The accessible name of the close button",
            ],
            &["show_bar", "bool", "false", "A drag bar indicator"],
            &[
                "height",
                "f32",
                "auto",
                "Fixed height of top and bottom drawers (`--drawer-height`)",
            ],
            &[
                "header / panel / footer / child",
                "parts",
                "-",
                "The content, in order. `panel_inside` puts the panel in a wrapper",
            ],
        ],
    },
    Block::H3("DrawerHeader"),
    Block::Text(
        "Title and description: `flex flex-col gap-2 p-6`, `pb-3` when the popup has a panel.",
    ),
    Block::H3("DrawerFooter"),
    Block::Table {
        head: &["Method", "Type", "Default", "Description"],
        rows: &[&[
            "variant",
            "DrawerFooterVariant",
            "Default",
            "`Default` includes border and background, `Bare` removes them",
        ]],
    },
    Block::H3("DrawerTitle"),
    Block::Text("`font-bold font-heading text-xl leading-none`."),
    Block::H3("DrawerDescription"),
    Block::Text("`text-muted-foreground text-sm`."),
    Block::H3("DrawerPanel"),
    Block::Table {
        head: &["Method", "Type", "Default", "Description"],
        rows: &[
            &[
                "scrollable",
                "bool",
                "true",
                "Wraps the content in a `ScrollArea`",
            ],
            &[
                "scroll_fade",
                "bool",
                "true",
                "Fades the scroll edges (when scrollable)",
            ],
        ],
    },
    Block::H3("DrawerClose"),
    Block::Text("`DrawerClose::new(&handle, button)`: the button closes the drawer."),
    Block::H3("DrawerBar"),
    Block::Text("Drag handle indicator shown by `show_bar`."),
    Block::H2("Examples"),
    Block::H3("Inset variant"),
    // p-drawer-4
    Block::Preview(Preview {
        id: "drawer-inset",
        width: None,
        code: SIDES_CODE,
        render: |_, window, cx| sides("drawer-inset", DrawerVariant::Inset, window, cx),
    }),
    Block::H3("Straight variant"),
    // p-drawer-5
    Block::Preview(Preview {
        id: "drawer-straight",
        width: None,
        code: SIDES_CODE,
        render: |_, window, cx| sides("drawer-straight", DrawerVariant::Straight, window, cx),
    }),
    Block::H3("Scrollable content"),
    // p-drawer-6
    Block::Preview(Preview {
        id: "drawer-scrollable",
        width: None,
        code: SCROLL_CODE,
        render: |_, window, cx| {
            let handle = DrawerHandle::new("drawer-scrollable-drawer", window, cx);
            Drawer::new(&handle)
                .child(DrawerTrigger::new(
                    &handle,
                    outline("drawer-scrollable-trigger", "Scrollable content"),
                ))
                .popup(|drawer, _, cx| {
                    DrawerPopup::new()
                        .show_bar(true)
                        .header(DrawerHeader::new().child(DrawerTitle::new("Scrollable content")))
                        .panel(
                            DrawerPanel::new("drawer-scrollable-panel").child(boxes(48, true, cx)),
                        )
                        .footer(DrawerFooter::new().child(DrawerClose::new(
                            drawer,
                            outline("drawer-scrollable-close", "Close"),
                        )))
                })
                .into_any_element()
        },
    }),
    Block::H3("Software keyboard"),
    Block::Text(
        "Bottom drawers in the browser move up for a software keyboard. GPUI on the desktop has none, so the drawer keeps its layout.",
    ),
    Block::Text(
        "Put scrolling fields in `DrawerPanel`. For a persistent input or action row, place it after the panel, outside its scroll area. Set `height` on `DrawerPopup` when the layout needs a fixed height.",
    ),
    // p-drawer-15
    Block::Preview(Preview {
        id: "drawer-keyboard",
        width: None,
        code: KEYBOARD_CODE,
        render: |_, window, cx| {
            let handle = DrawerHandle::new("drawer-keyboard-drawer", window, cx);
            let draft = window.use_keyed_state("drawer-keyboard-draft", cx, ComposerState::new);
            Drawer::new(&handle)
                .child(DrawerTrigger::new(
                    &handle,
                    outline("drawer-keyboard-trigger", "Open chat drawer"),
                ))
                .popup(move |_, window, cx| {
                    let height = f32::from(window.viewport_size().height) - 48.; // [--drawer-height:calc(100dvh-3rem)]
                    let people = [("alex", "Alex Morgan"), ("sam", "Sam Rivera")]
                        .map(|(id, label)| ComposerItemValue::new(id, label))
                        .to_vec();
                    let actions = [("summarize", "Summarize"), ("rewrite", "Rewrite")]
                        .map(|(id, label)| {
                            ComposerItemValue::new(id, label).item_type(ComposerItemType::Action)
                        })
                        .to_vec();
                    let clear = draft.clone();
                    let composer = Composer::new(&draft)
                        .triggers(vec![
                            ComposerTrigger::new("@", people),
                            ComposerTrigger::new("/", actions),
                        ])
                        .on_submit(move |_, window, cx| {
                            clear.update(cx, |draft, cx| draft.clear(window, cx))
                        })
                        .input(
                            ComposerInput::new()
                                .accessibility_label("Message")
                                .placeholder("Write a message…"),
                        )
                        .popup(
                            ComposerPopup::new().list(ComposerList::new(|item, _, _, _| {
                                ComposerItem::new(item).child(item.label.clone())
                            })),
                        )
                        .actions(
                            ComposerActions::new().group(
                                ComposerActionGroup::new().align(ActionAlign::End).child(
                                    ComposerSubmit::new(
                                        &draft,
                                        Button::new("drawer-keyboard-send")
                                            .size(ButtonSize::Icon)
                                            .icon(IconName::ArrowUp)
                                            .accessibility_label("Send message"),
                                    ),
                                ),
                            ),
                        );
                    DrawerPopup::new()
                        .show_bar(true)
                        .height(height)
                        .header(DrawerHeader::new().child(DrawerTitle::new("Chat")))
                        .panel_inside(
                            div().min_h_0().flex_1().flex().flex_col(),
                            DrawerPanel::new("drawer-keyboard-panel").child(boxes(32, false, cx)),
                        )
                        .child(div().mx(px(12.)).mb(px(12.)).child(composer)) // mx-3 mb-3
                })
                .into_any_element()
        },
    }),
    Block::H3("Nested drawers"),
    // p-drawer-7
    Block::Preview(Preview {
        id: "drawer-nested",
        width: None,
        code: NESTED_CODE,
        render: |_, window, cx| {
            let first = DrawerHandle::new("drawer-nested-first", window, cx);
            Drawer::new(&first)
                .child(DrawerTrigger::new(
                    &first,
                    outline("drawer-nested-trigger", "Nested drawers"),
                ))
                .popup(|first, window, cx| {
                    let second = DrawerHandle::new("drawer-nested-second", window, cx);
                    DrawerPopup::new()
                        .show_bar(true)
                        .header(centered_header(
                            "First step",
                            "This is the first step. Tap the button below to continue to the next screen.",
                        ))
                        .footer(
                            bare_footer()
                                .child(DrawerClose::new(
                                    first,
                                    Button::new("drawer-nested-cancel")
                                        .variant(ButtonVariant::Ghost)
                                        .label("Cancel"),
                                ))
                                .child(
                                    Drawer::new(&second)
                                        .child(DrawerTrigger::new(
                                            &second,
                                            outline("drawer-nested-continue", "Continue"),
                                        ))
                                        .popup(|second, window, cx| {
                                            let third = DrawerHandle::new(
                                                "drawer-nested-third",
                                                window,
                                                cx,
                                            );
                                            DrawerPopup::new()
                                                .show_bar(true)
                                                .header(centered_header(
                                                    "Second step",
                                                    "You’ve reached the second step. Tap the button below to continue to the next screen.",
                                                ))
                                                .panel(
                                                    DrawerPanel::new("drawer-nested-second-panel")
                                                        .child(shape(192., false, cx)), // size-48
                                                )
                                                .footer(
                                                    bare_footer()
                                                        .child(DrawerClose::new(
                                                            second,
                                                            Button::new("drawer-nested-back")
                                                                .variant(ButtonVariant::Ghost)
                                                                .label("Back"),
                                                        ))
                                                        .child(
                                                            Drawer::new(&third)
                                                                .child(DrawerTrigger::new(
                                                                    &third,
                                                                    outline(
                                                                        "drawer-nested-continue-2",
                                                                        "Continue",
                                                                    ),
                                                                ))
                                                                .popup(|_, _, cx| {
                                                                    DrawerPopup::new()
                                                                        .show_bar(true)
                                                                        .header(centered_header(
                                                                            "Third step",
                                                                            "You’ve reached the final step. You can close this drawer or go back.",
                                                                        ))
                                                                        .panel(
                                                                            DrawerPanel::new("drawer-nested-third-panel")
                                                                                .child(shape(128., true, cx)), // size-32
                                                                        )
                                                                }),
                                                        ),
                                                )
                                        }),
                                ),
                        )
                })
                .into_any_element()
        },
    }),
    Block::H3("Snap points"),
    Block::Text(
        "Snap points are not ported yet: the drawer opens at full height (see Not ported).",
    ),
    // p-drawer-9
    Block::Preview(Preview {
        id: "drawer-snap",
        width: None,
        code: SNAP_CODE,
        render: |_, window, cx| {
            let handle = DrawerHandle::new("drawer-snap-drawer", window, cx);
            Drawer::new(&handle)
                .position(DrawerPosition::Bottom)
                .child(DrawerTrigger::new(
                    &handle,
                    outline("drawer-snap-trigger", "With snap points"),
                ))
                .popup(|_, _, cx| {
                    DrawerPopup::new()
                        .show_bar(true)
                        .header(
                            DrawerHeader::new()
                                .child(DrawerTitle::new("Snap Points"))
                                .child(DrawerDescription::new(
                                    "Drag the drawer to snap between a compact peek and full-height view.",
                                )),
                        )
                        .panel(DrawerPanel::new("drawer-snap-panel").child(boxes(48, true, cx)))
                })
                .into_any_element()
        },
    }),
    Block::H3("Mobile menu"),
    // p-drawer-11
    Block::Preview(Preview {
        id: "drawer-mobile-menu",
        width: None,
        code: MENU_CODE,
        render: |_, window, cx| {
            let handle = DrawerHandle::new("drawer-mobile-menu-drawer", window, cx);
            Drawer::new(&handle)
                .position(DrawerPosition::Left)
                .child(DrawerTrigger::new(
                    &handle,
                    outline("drawer-mobile-menu-trigger", "Open menu"),
                ))
                .popup(|drawer, _, _| {
                    let links = ["Home", "Profile", "Settings", "Sign out"].map(|label| {
                        DrawerClose::new(
                            drawer,
                            Button::new(SharedString::from(format!("drawer-mobile-menu-{label}")))
                                .variant(ButtonVariant::Ghost)
                                .justify_start()
                                .href("#")
                                .label(label),
                        )
                    });
                    DrawerPopup::new()
                        .variant(DrawerVariant::Straight)
                        .show_close_button(true)
                        .header(DrawerHeader::new().child(DrawerTitle::new("Menu")))
                        .panel(
                            DrawerPanel::new("drawer-mobile-menu-panel").child(
                                div()
                                    // gpui: -mx-[calc(--spacing(3)-1px)] (−11 px)
                                    .mx(px(-11.))
                                    .flex()
                                    .flex_col()
                                    .gap(px(2.)) // gap-0.5
                                    .children(links),
                            ),
                        )
                })
                .into_any_element()
        },
    }),
    Block::H3("Responsive dialog"),
    Block::Text(
        "Use `Drawer` on small screens and `Dialog` on larger ones to show the same content in a modal on desktop and a bottom sheet on mobile. Not ported: `p-drawer-12` (the Dialog is not ported yet).",
    ),
    Block::H3("Responsive menu"),
    Block::Text(
        "Pair `Drawer` with `Menu` so actions appear in a dropdown on desktop and a swipe-up sheet on mobile. The documentation window is a desktop, so it shows the Menu.",
    ),
    // p-drawer-13
    Block::Preview(Preview {
        id: "drawer-responsive-menu",
        width: None,
        code: RESPONSIVE_MENU_CODE,
        render: |_, _, _| {
            Menu::new(
                "drawer-responsive-menu-menu",
                Button::new("drawer-responsive-menu-trigger")
                    .size(ButtonSize::Icon)
                    .variant(ButtonVariant::Outline)
                    .icon(IconName::Ellipsis)
                    .accessibility_label("Open menu"),
            )
            .label("Actions")
            .item(MenuItem::new("Edit").icon(IconName::Pencil))
            .item(MenuItem::new("Duplicate").icon(IconName::Copy))
            .item(MenuItem::new("Share").icon(IconName::Share))
            .separator()
            .checkbox(MenuCheckboxItem::new("Shuffle"))
            .checkbox(MenuCheckboxItem::new("Repeat"))
            .checkbox(MenuCheckboxItem::new("Enhanced Audio").disabled(true))
            .separator()
            .label("Sort by")
            .radio_group(
                MenuRadioGroup::new()
                    .item(MenuRadioItem::new("artist", "Artist"))
                    .item(MenuRadioItem::new("album", "Album"))
                    .item(MenuRadioItem::new("title", "Title")),
            )
            .separator()
            .checkbox(MenuCheckboxItem::new("Auto save").variant(MenuCheckboxVariant::Switch))
            .separator()
            .submenu(
                MenuSub::new("Add to Playlist")
                    .item(MenuItem::new("Jazz"))
                    .submenu(
                        MenuSub::new("Rock")
                            .item(MenuItem::new("Hard Rock"))
                            .item(MenuItem::new("Soft Rock"))
                            .item(MenuItem::new("Classic Rock"))
                            .separator()
                            .item(MenuItem::new("Metal"))
                            .item(MenuItem::new("Punk"))
                            .item(MenuItem::new("Grunge"))
                            .item(MenuItem::new("Alternative"))
                            .item(MenuItem::new("Indie"))
                            .item(MenuItem::new("Electronic")),
                    )
                    .item(MenuItem::new("Pop")),
            )
            .separator()
            .label("Danger zone")
            .item(MenuItem::new("Delete").icon(IconName::Trash).destructive())
            .into_any_element()
        },
    }),
    Block::H2("Not ported"),
    Block::Bullets(&[
        "`p-drawer-12` (Responsive dialog): Dialog, Form and Field are not ported yet (its `contents`, `grid gap-4`, `flex flex-col-reverse gap-2` and `sm:max-w-sm` go with them). `max-md` is the `useMediaQuery` breakpoint: the window is always desktop. `block-` is a React key of `p-drawer-15`, not a class.",
        "Swipe gestures (drag to dismiss, `DrawerSwipeArea`, `swipeDirection`) and snap points (`snapPoints`, `p-drawer-9` opens at full height).",
        "Software keyboard handling (`VirtualKeyboardProvider`): GPUI on the desktop has no software keyboard.",
        "The 95% scale of drawers behind a nested drawer (GPUI does not scale elements); they keep the front drawer's height, peek 23 px and darken.",
        "`DrawerMenu`, `DrawerMenuItem`, `DrawerMenuSeparator`, `DrawerMenuGroup`, `DrawerMenuGroupLabel`, `DrawerMenuTrigger`, `DrawerMenuCheckboxItem`, `DrawerMenuRadioGroup`, `DrawerMenuRadioItem`: they appear only below `md`; the documentation window is a desktop and `p-drawer-13` shows its Menu.",
        "`use-media-query.ts`: the window is always desktop, so `p-drawer-12` would show its Dialog and `p-drawer-13` shows its Menu.",
        "`allowSelection` (`DrawerContent`), `portalProps`, `initialFocus`/`finalFocus`: focus goes to the first focusable element and returns to whatever had it before.",
        "`nativeButton={false}` with `next/link` in `p-drawer-11`: the links are `Button::href`.",
    ]),
];
