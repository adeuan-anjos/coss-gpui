//! Página Toolbar — mesmo roteiro de coss.com/ui/docs/components/toolbar.

use coss_gpui::kit::{IntoElement, ParentElement as _};
use coss_gpui::{
    Button, ButtonSize, ButtonVariant, IconName, Select, SelectItem, ToggleGroup, ToggleGroupItem,
    Toolbar, ToolbarGroup, ToolbarSeparator, Tooltip,
};

use crate::page::{Block, Preview};

// O exemplo principal: porte de `p-toolbar-1` (o particle do `.mdx`). O
// `className` do ToggleGroup fica sem efeito aqui (`border-none p-0`): o
// nosso ToggleGroup não tem borda nem padding próprios.
const HERO_CODE: &str = r#"let tip = |id, trigger, text| Tooltip::new(id, trigger).content(text).side_offset(8.);
Toolbar::new("toolbar")
    .child(
        ToggleGroup::new("align")
            .default_value(["left"])
            .item(ToggleGroupItem::new("left").icon(IconName::AlignLeft)
                .accessibility_label("Align left").tooltip("Align left").tooltip_side_offset(8.))
            .item(ToggleGroupItem::new("center").icon(IconName::AlignCenter)
                .accessibility_label("Align center").tooltip("Align center").tooltip_side_offset(8.))
            .item(ToggleGroupItem::new("right").icon(IconName::AlignRight)
                .accessibility_label("Align right").tooltip("Align right").tooltip_side_offset(8.)),
    )
    .child(ToolbarSeparator::vertical())
    .child(
        ToolbarGroup::new("format")
            .child(tip("currency", Button::new("currency-btn").size(ButtonSize::Icon)
                .variant(ButtonVariant::Ghost).icon(IconName::DollarSign)
                .accessibility_label("Format as currency"), "Format as currency"))
            .child(tip("percent", Button::new("percent-btn").size(ButtonSize::Icon)
                .variant(ButtonVariant::Ghost).icon(IconName::Percent)
                .accessibility_label("Format as percent"), "Format as percent")),
    )
    .child(ToolbarSeparator::vertical())
    .child(ToolbarGroup::new("font").child(tip(
        "font-tip",
        Select::new("font")
            .default_value("helvetica")
            .accessibility_label("Font")
            .items([
                SelectItem::new("helvetica", "Helvetica"),
                SelectItem::new("arial", "Arial"),
                SelectItem::new("times-new-roman", "Times New Roman"),
            ]),
        "Select a different font",
    )))
    .child(ToolbarSeparator::vertical())
    .child(ToolbarGroup::new("save").child(Button::new("save").label("Save")))"#;

pub const BLOCKS: &[Block] = &[
    Block::Title {
        title: "Toolbar",
        description: "A container for grouping a set of buttons and controls.",
    },
    Block::Preview(Preview {
        id: "toolbar-hero",
        width: None,
        code: HERO_CODE,
        render: |_, _, _| {
            let align = |value: &'static str, icon, label: &'static str| {
                ToggleGroupItem::new(value)
                    .icon(icon)
                    .accessibility_label(label)
                    .tooltip(label)
                    .tooltip_side_offset(8.)
            };
            let format = |id: &'static str, icon, label: &'static str| {
                Tooltip::new(
                    id,
                    Button::new(format!("{id}-btn"))
                        .size(ButtonSize::Icon)
                        .variant(ButtonVariant::Ghost)
                        .icon(icon)
                        .accessibility_label(label),
                )
                .content(label)
                .side_offset(8.)
            };
            Toolbar::new("toolbar-hero")
                .child(
                    ToggleGroup::new("toolbar-hero-align")
                        .default_value(["left"])
                        .item(align("left", IconName::AlignLeft, "Align left"))
                        .item(align("center", IconName::AlignCenter, "Align center"))
                        .item(align("right", IconName::AlignRight, "Align right")),
                )
                .child(ToolbarSeparator::vertical())
                .child(
                    ToolbarGroup::new("toolbar-hero-format")
                        .child(format(
                            "toolbar-hero-currency",
                            IconName::DollarSign,
                            "Format as currency",
                        ))
                        .child(format(
                            "toolbar-hero-percent",
                            IconName::Percent,
                            "Format as percent",
                        )),
                )
                .child(ToolbarSeparator::vertical())
                .child(
                    ToolbarGroup::new("toolbar-hero-font").child(
                        Tooltip::new(
                            "toolbar-hero-font-tip",
                            Select::new("toolbar-hero-select")
                                .default_value("helvetica")
                                .accessibility_label("Font")
                                .items([
                                    SelectItem::new("helvetica", "Helvetica"),
                                    SelectItem::new("arial", "Arial"),
                                    SelectItem::new("times-new-roman", "Times New Roman"),
                                ]),
                        )
                        .content("Select a different font")
                        .side_offset(8.),
                    ),
                )
                .child(ToolbarSeparator::vertical())
                .child(
                    ToolbarGroup::new("toolbar-hero-save")
                        .child(Button::new("toolbar-hero-save-btn").label("Save")),
                )
                .into_any_element()
        },
    }),
    Block::H2("Installation"),
    Block::Text("Part of `coss-gpui`; see the Button page for the dependency."),
    Block::H2("Usage"),
    Block::Code("use coss_gpui::{Button, Toggle, Toolbar, ToolbarGroup, ToolbarSeparator};"),
    Block::Code(
        r#"Toolbar::new("toolbar")
    .child(
        ToolbarGroup::new("style")
            .child(Toggle::new("bold").label("Bold"))
            .child(Toggle::new("underline").label("Underline")),
    )
    .child(ToolbarSeparator::vertical())
    .child(Button::new("save").label("Save"))"#,
    ),
    Block::H2("API Reference"),
    Block::H3("Toolbar"),
    Block::Text(
        "Root component, on top of the `Toolbar` behavior of `gpui-base` (Base UI's `Toolbar.Root`): the arrow keys move focus between the controls inside it and wrap around at the ends.",
    ),
    Block::Table {
        head: &["Method", "Type", "Default", "Description"],
        rows: &[
            &["new", "ElementId", "-", ""],
            &[
                "vertical",
                "-",
                "-",
                "`orientation=\"vertical\"`: a column, with ↑ and ↓",
            ],
            &["label", "SharedString", "-", "`aria-label`"],
            &[
                "disabled",
                "bool",
                "false",
                "Stops the arrow-key navigation",
            ],
        ],
    },
    Block::H3("ToolbarGroup"),
    Block::Text(
        "Groups related toolbar items (`flex items-center gap-1`), like `Toolbar.Group` from Base UI. `label` names the group for assistive technology.",
    ),
    Block::H3("ToolbarButton"),
    Block::Text(
        "In coss ui, `ToolbarButton` renders the control passed to `render` (a Button, Toggle or ToggleGroupItem) and adds nothing visible. Here those components go into the toolbar directly: the arrow keys reach them through focus.",
    ),
    Block::H3("ToolbarSeparator"),
    Block::Text(
        "Visual separator between toolbar items: a Separator with the toolbar's margins. `ToolbarSeparator::vertical()` for horizontal toolbars, `horizontal()` for vertical ones.",
    ),
    Block::H3("ToolbarLink"),
    Block::Text("Not ported: see below."),
    Block::H2("Not ported"),
    Block::Bullets(&[
        "`ToolbarLink` and `ToolbarInput`: links and inputs are added as ordinary children; there is no dedicated wrapper.",
        "`Toolbar.Group`'s `disabled`: a group cannot disable its children (GPUI has no context to pass it down).",
        "`TooltipProvider`: tooltips do not share an open delay between triggers.",
        "`not-dark:bg-clip-padding`: GPUI always paints the background under the border.",
        "One roving Tab stop for the whole toolbar: each control keeps its own Tab stop, and a ToggleGroup inside keeps its own arrow-key loop.",
        "`disabled` on the root only stops the arrow keys; the controls inside are disabled by their owner.",
    ]),
];
