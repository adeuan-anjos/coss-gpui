//! Página Radial Menu (extensão: o coss ui não tem roda de opções).

use coss_gpui::kit::{
    AnyElement, App, Entity, IntoElement, MouseButton, ParentElement as _, SharedString,
    Styled as _, Window, div, prelude::FluentBuilder as _, px,
};
use coss_gpui::{Avatar, Button, ButtonSize, ButtonVariant, IconName, RadialMenu, RadialMenuItem};

use crate::page::{Block, Preview};
use crate::pages::util::row;

const MARKS: [(&str, IconName); 6] = [
    ("Star", IconName::Star),
    ("Pin", IconName::Pin),
    ("Alert", IconName::Bell),
    ("Photo", IconName::Image),
    ("Mail", IconName::Mail),
    ("Lock", IconName::Lock),
];

fn slot(ix: usize, slots: &Entity<Vec<Option<usize>>>, cx: &App) -> impl IntoElement + use<> {
    let current = slots.read(cx)[ix];
    let set = {
        let slots = slots.clone();
        move |mark: Option<usize>, cx: &mut App| {
            slots.update(cx, |slots, cx| {
                slots[ix] = mark;
                cx.notify();
            })
        }
    };
    let id = SharedString::from(format!("radial-slot-{ix}"));
    let button = Button::new(SharedString::from(format!("{id}-button")))
        .variant(ButtonVariant::Outline)
        .size(ButtonSize::IconXl)
        .accessibility_label(match current {
            Some(mark) => format!("Slot {}, {}", ix + 1, MARKS[mark].0),
            None => format!("Slot {}, empty", ix + 1),
        })
        .when_some(current, |this, mark| this.icon(MARKS[mark].1));
    let remove = set.clone();
    let probe = coss_gpui::probe::here(
        {
            let id = id.clone();
            move || format!("{id}/slot")
        },
        "radial-slot",
        coss_gpui::probe::square(),
        Some(current.map_or(-1., |mark| mark as f32)),
    );
    let menu = RadialMenu::new(id, button)
        .accessibility_label(format!("Mark slot {}", ix + 1))
        .items(MARKS.iter().enumerate().map(|(mark, (name, icon))| {
            let set = set.clone();
            RadialMenuItem::new(*name)
                .icon(*icon)
                .on_click(move |_, cx| set(Some(mark), cx))
        }))
        .when(current.is_some(), |this| {
            this.on_remove(move |_, cx| remove(None, cx))
        });
    div().relative().child(menu).children(probe)
}

fn slots(window: &mut Window, cx: &mut App) -> AnyElement {
    let slots = window.use_keyed_state("radial-slots", cx, |_, _| {
        vec![Some(0), None, Some(3), None, Some(1), None]
    });
    row(8.)
        .children((0..6).map(|ix| slot(ix, &slots, cx)))
        .into_any_element()
}

const STATUS: [(&str, IconName); 4] = [
    ("Online", IconName::CircleCheck),
    ("Away", IconName::Clock),
    ("Busy", IconName::Ban),
    ("Muted", IconName::BellOff),
];

fn status(window: &mut Window, cx: &mut App) -> AnyElement {
    let current = window.use_keyed_state("radial-status-value", cx, |_, _| 0usize);
    let (name, icon) = STATUS[*current.read(cx)];
    let button = Button::new("radial-status-button")
        .variant(ButtonVariant::Outline)
        .icon(icon)
        .label(name);
    RadialMenu::new("radial-status", button)
        .accessibility_label("Status")
        .items(STATUS.iter().enumerate().map(|(ix, (name, icon))| {
            let selected = *current.read(cx) == ix;
            let current = current.clone();
            RadialMenuItem::new(*name)
                .icon(*icon)
                .selected(selected)
                .on_click(move |_, cx| {
                    current.update(cx, |current, cx| {
                        *current = ix;
                        cx.notify();
                    })
                })
        }))
        .into_any_element()
}

const TOOLS: [(&str, IconName); 12] = [
    ("Search", IconName::Search),
    ("Edit", IconName::Pencil),
    ("Copy", IconName::Copy),
    ("Share", IconName::Share2),
    ("Download", IconName::Download),
    ("Archive", IconName::Archive),
    ("Link", IconName::Link),
    ("Play", IconName::Play),
    ("Record", IconName::Mic),
    ("Film", IconName::Film),
    ("Music", IconName::Music),
    ("Settings", IconName::Settings),
];

fn tools(id: &'static str, remove: bool) -> AnyElement {
    let button = Button::new(SharedString::from(format!("{id}-button")))
        .variant(ButtonVariant::Outline)
        .label("Tools");
    RadialMenu::new(id, button)
        .accessibility_label("Tools")
        .show_labels(false)
        .when(remove, |this| this.separated(true).on_remove(|_, _| {}))
        .items(TOOLS.iter().map(|(name, icon)| {
            RadialMenuItem::new(*name)
                .icon(*icon)
                .disabled(*name == "Record")
        }))
        .into_any_element()
}

const PEOPLE: [(&str, &str); 5] = [
    ("Ana", "AN"),
    ("Bruno", "BR"),
    ("Clara", "CL"),
    ("Davi", "DA"),
    ("Elisa", "EL"),
];

/// A roda sobre um texto, para ver o que ela deixa passar.
fn over_text(id: &'static str, separated: bool) -> AnyElement {
    let button = Button::new(SharedString::from(format!("{id}-button")))
        .variant(ButtonVariant::Outline)
        .label("Mark");
    let menu = RadialMenu::new(id, button)
        .translucent(true)
        .separated(separated)
        .on_remove(|_, _| {})
        .items(marks());
    div()
        .relative()
        .flex()
        .items_center()
        .justify_center()
        .w_full()
        .child(
            div()
                .w(px(480.))
                .text_size(px(14.))
                .line_height(px(24.))
                .child(TEXT),
        )
        .child(div().absolute().child(menu))
        .into_any_element()
}

const TEXT: &str = "The wheel opens over whatever is on the screen. With a solid surface the text behind it disappears until the wheel closes; with a translucent one it stays there, out of focus, so the place being marked is never lost from sight. The names and icons keep their full color in both. Open the wheel over this paragraph to compare: the lines near the middle turn soft, and the ones outside stay as they are, ready to be read again.";

fn marks() -> impl Iterator<Item = RadialMenuItem> {
    MARKS
        .iter()
        .map(|(name, icon)| RadialMenuItem::new(*name).icon(*icon))
}

fn separated() -> AnyElement {
    let button = Button::new("radial-separated-button")
        .variant(ButtonVariant::Outline)
        .label("Mark");
    RadialMenu::new("radial-separated", button)
        .separated(true)
        .on_remove(|_, _| {})
        .items(marks())
        .into_any_element()
}

fn people() -> AnyElement {
    let button = Button::new("radial-people-button")
        .variant(ButtonVariant::Outline)
        .label("Right-click to assign");
    RadialMenu::new("radial-people", button)
        .accessibility_label("Assign to")
        .mouse_button(MouseButton::Right)
        .items(PEOPLE.iter().map(|(name, initials)| {
            RadialMenuItem::new(*name).child(Avatar::new().size(32.).fallback(*initials))
        }))
        .into_any_element()
}

pub const BLOCKS: &[Block] = &[
    Block::Title {
        title: "Radial Menu",
        description: "A wheel of options around the pointer; the direction picks one.",
    },
    Block::Preview(Preview {
        id: "radial-slots",
        width: None,
        code: r#"RadialMenu::new("slot", button)
    .items(MARKS.map(|(name, icon)| {
        RadialMenuItem::new(name).icon(icon).on_click(move |_, cx| set(Some(name), cx))
    }))
    // Only a filled slot has something to remove.
    .when(filled, |menu| menu.on_remove(|_, cx| set(None, cx)))"#,
        render: |_, window, cx| slots(window, cx),
    }),
    Block::Text(
        "Not part of coss ui: a coss-gpui extension, made of the ported Menu (surface, item colors, modal backdrop) and Button.",
    ),
    Block::Text("For an \"add\" button that splits into its actions, see Fan Menu."),
    Block::H2("Installation"),
    Block::Text("Part of `coss-gpui`; see the Button page for the dependency."),
    Block::H2("Usage"),
    Block::Code("use coss_gpui::{RadialMenu, RadialMenuItem};"),
    Block::Code(
        r#"RadialMenu::new("mark", trigger)
    .item(RadialMenuItem::new("Star").icon(IconName::Star).on_click(|_, _| {}))
    .item(RadialMenuItem::new("Pin").icon(IconName::Pin).on_click(|_, _| {}))"#,
    ),
    Block::Bullets(&[
        "Click to open and click an option; or press, move towards the option and release. While the button is down only the direction from the center of the wheel counts, even outside it.",
        "`on_remove` puts a remove button in the middle. A double click on the trigger only opens the wheel: it never removes.",
        "With the keyboard, Enter opens the wheel over the trigger, the arrows go around it (the remove button is the last stop), Home and End go to the ends, Enter picks, Delete removes, Esc and Tab close. The trigger has to be focusable, like a Button.",
        "A trigger that can also be dragged (`on_drag`) keeps its drag: the wheel gives way, and a click still opens it.",
    ]),
    Block::H2("Layout rules"),
    Block::Bullets(&[
        "The wheel is 256 px wide and centered on the click. Near the edge of the window it moves inside, 5 px away; in a small window it shrinks.",
        "The first option is at the top and the others follow clockwise, all with the same angle.",
        "With many options they move away from the center, where each slice is wider, until the content fits or reaches the rim.",
        "Within 36 px of the center no option is picked. Releasing the button before moving 8 px and out of the part where it went down keeps the wheel open: near an edge, where the press lands on an option, a small drag picks nothing.",
    ]),
    Block::H2("Examples"),
    Block::H3("Current option"),
    Block::Text("`selected` keeps the option in use lit until another one is pointed at."),
    Block::Preview(Preview {
        id: "radial-status",
        width: None,
        code: r#"RadialMenu::new("status", button)
    .item(RadialMenuItem::new("Online").icon(IconName::CircleCheck).selected(true))
    .item(RadialMenuItem::new("Away").icon(IconName::Clock))
    .item(RadialMenuItem::new("Busy").icon(IconName::Ban))
    .item(RadialMenuItem::new("Muted").icon(IconName::BellOff))"#,
        render: |_, window, cx| status(window, cx),
    }),
    Block::H3("Icons only"),
    Block::Text(
        "With many options (up to about 12) the names do not fit: `show_labels(false)` leaves the icons, and the middle tells the name of the option under the pointer. With a remove button in the middle, the name goes in a balloon above the wheel (or beside it, near the edge of the window).",
    ),
    Block::Preview(Preview {
        id: "radial-tools",
        width: None,
        code: r#"RadialMenu::new("tools", button)
    .show_labels(false)
    .items(TOOLS.map(|(name, icon)| RadialMenuItem::new(name).icon(icon)))"#,
        render: |_, _, _| tools("radial-tools", false),
    }),
    Block::Preview(Preview {
        id: "radial-tools-remove",
        width: None,
        code: r#"RadialMenu::new("tools", button)
    .show_labels(false)
    .separated(true)
    .on_remove(|_, _| {})
    .items(TOOLS.map(|(name, icon)| RadialMenuItem::new(name).icon(icon)))"#,
        render: |_, _, _| tools("radial-tools-remove", true),
    }),
    Block::H3("Separated"),
    Block::Text(
        "`separated(true)` makes each option a slice of its own, with a border and a gap to the next one, in place of a single disc.",
    ),
    Block::Preview(Preview {
        id: "radial-separated",
        width: None,
        code: r#"RadialMenu::new("mark", button).separated(true).items(options)"#,
        render: |_, _, _| separated(),
    }),
    Block::H3("Translucent"),
    Block::Text("`translucent(true)` lets what is behind show through, blurred."),
    Block::Preview(Preview {
        id: "radial-translucent",
        width: None,
        code: r#"RadialMenu::new("mark", button).translucent(true).items(options)"#,
        render: |_, _, _| over_text("radial-translucent", false),
    }),
    Block::H3("Separated and translucent"),
    Block::Text("Both together, the closest to the weapon wheel of a game."),
    Block::Preview(Preview {
        id: "radial-glass",
        width: None,
        code: r#"RadialMenu::new("mark", button).separated(true).translucent(true).items(options)"#,
        render: |_, _, _| over_text("radial-glass", true),
    }),
    Block::H3("Right click and custom content"),
    Block::Text(
        "`mouse_button` changes the button that opens the wheel; with the right one, the keyboard uses the Menu key or Shift+F10. `child` puts any element in place of the icon.",
    ),
    Block::Preview(Preview {
        id: "radial-people",
        width: None,
        code: r#"RadialMenu::new("people", button)
    .mouse_button(MouseButton::Right)
    .item(RadialMenuItem::new("Ana").child(Avatar::new().fallback("AN")))"#,
        render: |_, _, _| people(),
    }),
    Block::H2("API Reference"),
    Block::H3("RadialMenu"),
    Block::Table {
        head: &["Method", "Type", "Default", "Description"],
        rows: &[
            &[
                "item / items",
                "RadialMenuItem",
                "-",
                "Adds options, clockwise from the top",
            ],
            &[
                "on_remove",
                "Fn(&mut Window, &mut App)",
                "-",
                "Shows the remove button in the middle; call it only when there is something to remove",
            ],
            &[
                "remove_label",
                "impl Into<SharedString>",
                "\"Remove\"",
                "The button's name for a screen reader",
            ],
            &[
                "accessibility_label",
                "impl Into<SharedString>",
                "-",
                "The wheel's name for a screen reader",
            ],
            &["size", "f32", "256", "Diameter in px"],
            &[
                "hole",
                "f32",
                "36",
                "Radius of the opening in the middle; a larger one makes the slices short and wide",
            ],
            &[
                "center_on",
                "Fn(Option<Point<Pixels>>, &App) -> Point<Pixels>",
                "the pointer",
                "Where the center goes, in the window; gets the click, or None from the keyboard",
            ],
            &["remove_icon", "IconName", "Trash", "Its icon"],
            &[
                "remove_variant",
                "ButtonVariant",
                "DestructiveOutline",
                "Its colors",
            ],
            &["style", "RadialMenuStyle", "-", "The table below"],
            &[
                "show_caption",
                "bool",
                "true",
                "Without names under the icons, shows the name of the option pointed at",
            ],
            &["show_labels", "bool", "true", "The name under each icon"],
            &[
                "separated",
                "bool",
                "false",
                "Each option is a slice with its own border",
            ],
            &[
                "translucent",
                "bool",
                "false",
                "What is behind shows through, blurred (the blur needs gpui-anjos)",
            ],
            &[
                "mouse_button",
                "MouseButton",
                "Left",
                "The button that opens the wheel",
            ],
            &[
                "on_open_change",
                "Fn(bool, …)",
                "-",
                "The wheel opened or closed",
            ],
        ],
    },
    Block::H3("RadialMenuStyle"),
    Block::Text(
        "A struct with a `Default`: `RadialMenuStyle { gap: 6., ..Default::default() }`. A value that does not fit the wheel becomes the closest one that does.",
    ),
    Block::Table {
        head: &["Field", "Type", "Default", "Description"],
        rows: &[
            &["corner_radius", "f32", "6", "Corners of each slice"],
            &["gap", "f32", "4", "Between two slices"],
            &[
                "hub_gap",
                "f32",
                "4",
                "Between the slices and the middle circle",
            ],
            &[
                "inset",
                "f32",
                "4",
                "From the rim of the wheel to the slices",
            ],
            &[
                "content_offset",
                "Option<f32>",
                "None",
                "Moves the content outwards (or inwards, negative) from the middle of the ring; None lets the wheel decide",
            ],
            &[
                "start_angle",
                "f32",
                "0",
                "Degrees from the top to the first option, clockwise",
            ],
            &[
                "theme",
                "Option<Theme>",
                "the app's",
                "Theme of the wheel alone; the trigger and `child` keep the app's",
            ],
            &[
                "background, hub_background",
                "Option<Hsla>",
                "the Menu's",
                "Fill of the slices and of the middle circle",
            ],
            &[
                "highlight",
                "Option<Hsla>",
                "the Menu's",
                "Painted over the option pointed at",
            ],
            &[
                "border, border_width",
                "Option<Hsla>, f32",
                "the Menu's, 1",
                "0 removes the border",
            ],
            &[
                "opacity, blur",
                "f32, f32",
                "0.66, 8",
                "With `translucent`: how much the fills cover, and the blur behind them",
            ],
            &[
                "enter",
                "Duration",
                "150 ms",
                "Duration::ZERO, or reduced motion: no entrance",
            ],
            &[
                "window_margin",
                "f32",
                "5",
                "The least distance from the edge of the window",
            ],
        ],
    },
    Block::H3("RadialMenuItem"),
    Block::Table {
        head: &["Method", "Type", "Default", "Description"],
        rows: &[
            &["icon", "IconName", "-", "Icon"],
            &[
                "child",
                "impl IntoElement",
                "-",
                "Any element, in place of the icon, in its own size: keep it under 40 px",
            ],
            &["selected", "bool", "false", "The option in use"],
            &["disabled", "bool", "false", "Cannot be picked"],
            &[
                "on_click",
                "Fn(&mut Window, &mut App)",
                "-",
                "Picked; the wheel is already closed",
            ],
        ],
    },
];
