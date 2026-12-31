//! Página Alert — mesmo roteiro de coss.com/ui/docs/components/alert:
//! `p-alert-1` a `p-alert-7`, na ordem do site.

use coss_gpui::kit::IntoElement as _;
use coss_gpui::{Alert, AlertVariant, Button, ButtonSize, ButtonVariant, IconName};

use crate::page::{Block, Preview};

pub const BLOCKS: &[Block] = &[
    Block::Title {
        title: "Alert",
        description: "A callout for displaying important information.",
    },
    // `p-alert-1`.
    Block::Preview(Preview {
        id: "alert-hero",
        width: Some(768.),
        code: r#"Alert::new("alert-hero-example")
    .title("Heads up!")
    .description("Describe what can be done about it here.")"#,
        render: |_, _, _| {
            Alert::new("alert-hero-example")
                .title("Heads up!")
                .description("Describe what can be done about it here.")
                .into_any_element()
        },
    }),
    Block::H2("Installation"),
    Block::Text("Part of `coss-gpui`; see the Button page for the dependency."),
    Block::H2("Usage"),
    Block::Code("use coss_gpui::{Alert, AlertDescription, AlertVariant};"),
    Block::H2("Examples"),
    Block::H3("With Icon"),
    // `p-alert-2`.
    Block::Preview(Preview {
        id: "alert-with-icon",
        width: Some(768.),
        code: r#"Alert::new("alert-with-icon-example")
    .icon(IconName::Info)
    .title("Heads up!")
    .description("Describe what can be done about it here.")"#,
        render: |_, _, _| {
            Alert::new("alert-with-icon-example")
                .icon(IconName::Info)
                .title("Heads up!")
                .description("Describe what can be done about it here.")
                .into_any_element()
        },
    }),
    Block::H3("With Icon and Action Buttons"),
    // `p-alert-3`.
    Block::Preview(Preview {
        id: "alert-with-icon-and-action-buttons",
        width: Some(768.),
        code: r#"Alert::new("alert-with-icon-and-action-buttons-example")
    .icon(IconName::Info)
    .title("Heads up!")
    .description("Describe what can be done about it here.")
    .action(
        Button::new("alert-dismiss")
            .size(ButtonSize::Xs)
            .variant(ButtonVariant::Ghost)
            .label("Dismiss"),
    )
    .action(Button::new("alert-ok").size(ButtonSize::Xs).label("Ok"))"#,
        render: |_, _, _| {
            Alert::new("alert-with-icon-and-action-buttons-example")
                .icon(IconName::Info)
                .title("Heads up!")
                .description("Describe what can be done about it here.")
                .action(
                    Button::new("alert-dismiss")
                        .size(ButtonSize::Xs)
                        .variant(ButtonVariant::Ghost)
                        .label("Dismiss"),
                )
                .action(Button::new("alert-ok").size(ButtonSize::Xs).label("Ok"))
                .into_any_element()
        },
    }),
    Block::H3("Info Alert"),
    // `p-alert-4`.
    Block::Preview(Preview {
        id: "alert-info-alert",
        width: Some(768.),
        code: r#"Alert::new("alert-info-alert-example")
    .variant(AlertVariant::Info)
    .icon(IconName::Info)
    .icon_label("Information")
    .title("Heads up!")
    .description("Describe what can be done about it here.")"#,
        render: |_, _, _| {
            Alert::new("alert-info-alert-example")
                .variant(AlertVariant::Info)
                .icon(IconName::Info)
                .icon_label("Information")
                .title("Heads up!")
                .description("Describe what can be done about it here.")
                .into_any_element()
        },
    }),
    Block::H3("Success Alert"),
    // `p-alert-5`.
    Block::Preview(Preview {
        id: "alert-success-alert",
        width: Some(768.),
        code: r#"Alert::new("alert-success-alert-example")
    .variant(AlertVariant::Success)
    .icon(IconName::CircleCheck)
    .icon_label("Success")
    .title("Heads up!")
    .description("Describe what can be done about it here.")"#,
        render: |_, _, _| {
            Alert::new("alert-success-alert-example")
                .variant(AlertVariant::Success)
                .icon(IconName::CircleCheck)
                .icon_label("Success")
                .title("Heads up!")
                .description("Describe what can be done about it here.")
                .into_any_element()
        },
    }),
    Block::H3("Warning Alert"),
    // `p-alert-6`.
    Block::Preview(Preview {
        id: "alert-warning-alert",
        width: Some(768.),
        code: r#"Alert::new("alert-warning-alert-example")
    .variant(AlertVariant::Warning)
    .icon(IconName::TriangleAlert)
    .icon_label("Warning")
    .title("Heads up!")
    .description("Describe what can be done about it here.")"#,
        render: |_, _, _| {
            Alert::new("alert-warning-alert-example")
                .variant(AlertVariant::Warning)
                .icon(IconName::TriangleAlert)
                .icon_label("Warning")
                .title("Heads up!")
                .description("Describe what can be done about it here.")
                .into_any_element()
        },
    }),
    Block::H3("Error Alert"),
    // `p-alert-7`.
    Block::Preview(Preview {
        id: "alert-error-alert",
        width: Some(768.),
        code: r#"Alert::new("alert-error-alert-example")
    .variant(AlertVariant::Error)
    .icon(IconName::CircleAlert)
    .icon_label("Error")
    .title("Heads up!")
    .description("Describe what can be done about it here.")"#,
        render: |_, _, _| {
            Alert::new("alert-error-alert-example")
                .variant(AlertVariant::Error)
                .icon(IconName::CircleAlert)
                .icon_label("Error")
                .title("Heads up!")
                .description("Describe what can be done about it here.")
                .into_any_element()
        },
    }),
    Block::H2("Screen readers"),
    Block::Bullets(&[
        "The title and the text are read together, right away, when the alert appears or its text changes. The focus stays where it was.",
        "The buttons, and what you add under the text with `AlertDescription::child`, are not part of that reading. They stay in the Tab order.",
        "The icon is decorative. `icon_label` gives it a name, read before the title.",
        "An alert that is already there when the window opens is not announced, as in a browser.",
    ]),
    Block::H2("Not ported"),
    Block::Bullets(&[
        "In a window narrower than 640 px, an alert with buttons and no icon: the original puts the text beside the title. Here it stays under it.",
    ]),
];
