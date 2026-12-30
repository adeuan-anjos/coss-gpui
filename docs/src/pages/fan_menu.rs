//! Página Fan Menu (extensão: o coss ui não tem leque de ações).

use coss_gpui::kit::{AnyElement, App, IntoElement, ParentElement as _, Styled as _, Window, div};
use coss_gpui::{FanMenu, IconName, RadialMenuItem, Side};

use crate::page::{Block, Preview};
use crate::pages::util::row;

const ADD: [(&str, IconName); 3] = [
    ("File", IconName::FileText),
    ("Image", IconName::Image),
    ("Album", IconName::Images),
];

fn fan(cx: &mut App, window: &mut Window) -> AnyElement {
    let picked = window.use_keyed_state("fan-picked", cx, |_, _| -1_i32);
    let probe = coss_gpui::probe::here(
        || "fan/picked".into(),
        "fan-picked",
        coss_gpui::probe::square(),
        Some(*picked.read(cx) as f32),
    );
    let menu = FanMenu::new("fan")
        .accessibility_label("Add")
        .items(ADD.iter().enumerate().map(|(ix, (name, icon))| {
            let picked = picked.clone();
            RadialMenuItem::new(*name)
                .icon(*icon)
                .on_click(move |_, cx| picked.update(cx, |picked, _| *picked = ix as i32))
        }));
    div()
        .relative()
        .child(menu)
        .children(probe)
        .into_any_element()
}

fn fan_sides() -> AnyElement {
    let side = |id: &'static str, side: Side| {
        FanMenu::new(id)
            .accessibility_label("Add")
            .side(side)
            .items(
                ADD.iter()
                    .map(|(name, icon)| RadialMenuItem::new(*name).icon(*icon)),
            )
    };
    row(140.)
        .child(side("fan-left", Side::Left))
        .child(side("fan-bottom", Side::Bottom))
        .child(side("fan-right", Side::Right))
        .into_any_element()
}

pub const BLOCKS: &[Block] = &[
    Block::Title {
        title: "Fan Menu",
        description: "A round button that splits into its actions like a liquid.",
    },
    Block::Preview(Preview {
        id: "fan",
        width: None,
        code: r#"FanMenu::new("add")
    .accessibility_label("Add")
    .item(RadialMenuItem::new("File").icon(IconName::FileText).on_click(|_, _| {}))
    .item(RadialMenuItem::new("Image").icon(IconName::Image).on_click(|_, _| {}))
    .item(RadialMenuItem::new("Album").icon(IconName::Images).on_click(|_, _| {}))"#,
        render: |_, window, cx| fan(cx, window),
    }),
    Block::Text(
        "Not part of coss ui: a coss-gpui extension, made of the ported Button, the Menu's surface and backdrop, and the Tooltip.",
    ),
    Block::H2("Installation"),
    Block::Text("Part of `coss-gpui`; see the Button page for the dependency."),
    Block::H2("Usage"),
    Block::Code("use coss_gpui::{FanMenu, RadialMenuItem};"),
    Block::Bullets(&[
        "It belongs to a fixed place, like an \"add\" button, and takes the same `RadialMenuItem` as the Radial Menu. The names show in a tooltip. `child` is a drawing, not a control of its own.",
        "Click to open and click an action. The button itself, a click outside, Esc and Tab close it, and a click in the middle of the movement turns it around.",
        "With the keyboard, Enter opens it on the first action, the arrows, Home and End move, Enter or Space picks.",
        "With reduced motion, it opens and closes at once.",
    ]),
    Block::H2("Layout rules"),
    Block::Bullets(&[
        "The button and the actions are 40 px circles, 60 px apart from center to center, 58° from one action to the next. At rest none touches another: at least 18 px between them. In a corner of the window the fan narrows to a quarter turn and the actions go farther.",
        "The actions leave 45 ms apart (less with more than five, so the last leaves within 180 ms) and take 350 ms, going a little too far and coming back. Closing takes 170 ms, all together, and the icon in the middle 200 ms to turn.",
        "Up to six actions go around the button; with more, the circle grows.",
    ]),
    Block::H2("Examples"),
    Block::H3("Sides"),
    Block::Text(
        "`side` turns the fan. Without room in the window, it turns to the nearest side where it fits. Up to six actions go around the button; with more, the circle grows.",
    ),
    Block::Preview(Preview {
        id: "fan-sides",
        width: None,
        code: r#"FanMenu::new("add").side(Side::Right).items(actions)"#,
        render: |_, _, _| fan_sides(),
    }),
    Block::H2("API Reference"),
    Block::H3("FanMenu"),
    Block::Table {
        head: &["Method", "Type", "Default", "Description"],
        rows: &[
            &[
                "item / items",
                "RadialMenuItem",
                "-",
                "Adds actions, clockwise",
            ],
            &["side", "Side", "Top", "Where the fan opens"],
            &[
                "icon",
                "IconName",
                "Plus",
                "The button's icon; it turns 45° when open",
            ],
            &[
                "accessibility_label",
                "impl Into<SharedString>",
                "\"Actions\"",
                "The button's name for a screen reader",
            ],
            &[
                "close_label",
                "impl Into<SharedString>",
                "\"Close\"",
                "The name of the button while the fan is open",
            ],
            &["disabled", "bool", "false", "Disables the button"],
            &[
                "on_open_change",
                "Fn(bool, …)",
                "-",
                "The fan opened or closed",
            ],
        ],
    },
];
