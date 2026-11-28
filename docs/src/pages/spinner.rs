//! Página Spinner — mesmo roteiro de coss.com/ui/docs/components/spinner.

use coss_gpui::kit::IntoElement;
use coss_gpui::{Button, Input, InputGroup, InputGroupAddon, Spinner};

use crate::page::{Block, Preview};
use crate::pages::util::input;

pub const BLOCKS: &[Block] = &[
    Block::Title {
        title: "Spinner",
        description: "An indicator that can be used to show a loading state.",
    },
    // `p-spinner-1`: `<Spinner />`.
    Block::Preview(Preview {
        id: "spinner-hero",
        width: None,
        code: "Spinner::new()",
        render: |_, _, _| Spinner::new().into_any_element(),
    }),
    Block::H2("Installation"),
    Block::Text("Part of `coss-gpui`; see the Button page for the dependency."),
    Block::H2("Usage"),
    Block::Code("use coss_gpui::Spinner;"),
    Block::Code("Spinner::new()"),
    Block::H2("API Reference"),
    Block::H3("Spinner"),
    Block::Text(
        "Use the `Spinner` component to display a loading indicator: the `loader-circle` icon turning once per second at a constant speed (`animate-spin`).",
    ),
    Block::Table {
        head: &["Method", "Type", "Default", "Description"],
        rows: &[
            &["size", "f32", "16.", "Icon size (`size-4`)"],
            &["color", "Hsla", "--foreground", "Stroke color"],
        ],
    },
    Block::H2("Examples"),
    Block::H3("Input Group"),
    // `p-input-12`: campo desabilitado com o Spinner no complemento do início.
    Block::Preview(Preview {
        id: "spinner-input-group",
        width: Some(256.),
        code: r#"InputGroup::new("processing")
    .input(Input::new(&query).disabled(true))
    .addon(InputGroupAddon::new().spinner())"#,
        render: |_, window, cx| {
            let state = input("spinner-input-group-state", "Processing…", window, cx);
            InputGroup::new("spinner-input-group-group")
                .input(Input::new(&state).disabled(true))
                .addon(InputGroupAddon::new().spinner())
                .into_any_element()
        },
    }),
    Block::H3("Button"),
    // `p-button-18`: `<Button disabled><Spinner />Loading...</Button>`.
    Block::Preview(Preview {
        id: "spinner-button",
        width: None,
        code: r#"Button::new("loading")
    .disabled(true)
    .spinner()
    .label("Loading...")"#,
        render: |_, _, _| {
            Button::new("spinner-button-button")
                .disabled(true)
                .spinner()
                .label("Loading...")
                .into_any_element()
        },
    }),
    Block::H2("Not ported"),
    Block::Bullets(&[
        "`role=\"status\"` and `aria-label=\"Loading\"`: the spinner is an icon that assistive technology does not announce.",
        "`className`: only `size` and `color` can be changed; other icon props (`strokeWidth`, opacity) are not exposed.",
        "`type=\"search\"` on the Input Group example's input: Input has no search type.",
    ]),
];
