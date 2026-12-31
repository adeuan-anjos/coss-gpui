//! Página Select — mesmo roteiro de coss.com/ui/docs/components/select.

use std::cell::Cell;
use std::rc::Rc;
use std::time::Duration;

use coss_gpui::kit::{
    AnyElement, App, Entity, FocusHandle, IntoElement, ParentElement as _, PromptLevel,
    SharedString, Styled as _, Window, prelude::FluentBuilder as _, px,
};
use coss_gpui::{
    Button, Combobox, ComboboxItem, ComboboxState, Field, FieldDescription, FieldError, FieldLabel,
    Form, FormControl, IconName, InputSize, Label, Select, SelectButton, SelectItem,
};

use crate::page::{Block, Preview};

const LANGUAGES: [(&str, &str); 10] = [
    ("cpp", "C++"),
    ("csharp", "C#"),
    ("go", "Go"),
    ("java", "Java"),
    ("javascript", "JavaScript"),
    ("php", "PHP"),
    ("python", "Python"),
    ("rust", "Rust"),
    ("swift", "Swift"),
    ("typescript", "TypeScript"),
];

const FRUITS: [(&str, &str); 10] = [
    ("apple", "Apple"),
    ("banana", "Banana"),
    ("orange", "Orange"),
    ("grape", "Grape"),
    ("strawberry", "Strawberry"),
    ("mango", "Mango"),
    ("pineapple", "Pineapple"),
    ("kiwi", "Kiwi"),
    ("peach", "Peach"),
    ("pear", "Pear"),
];

/// `renderValue` do `p-select-7`.
fn languages(chosen: &[SelectItem]) -> SharedString {
    match chosen {
        [] => "Select languages…".into(),
        [one] => one.label().clone(),
        [first, more @ ..] => format!("{} (+{} more)", first.label(), more.len()).into(),
    }
}

/// O campo obrigatório do `p-select-11`: a escolha é do app, e o Form a confere.
#[derive(Clone)]
struct Framework {
    value: Entity<Option<SharedString>>,
    focus: FocusHandle,
    invalid: Rc<Cell<bool>>,
}

impl FormControl for Framework {
    fn check_validity(&self, window: &mut Window, cx: &mut App) -> bool {
        let valid = self.value.read(cx).is_some();
        self.invalid.set(!valid);
        window.refresh();
        valid
    }

    fn focus_control(&self, window: &mut Window, cx: &mut App) {
        window.focus(&self.focus, cx);
    }
}

fn form(window: &mut Window, cx: &mut App) -> AnyElement {
    let field = window
        .use_keyed_state("select-form-field", cx, |_, cx| Framework {
            value: coss_gpui::kit::AppContext::new(cx, |_| None),
            focus: cx.focus_handle(),
            invalid: Rc::default(),
        })
        .read(cx)
        .clone();
    let loading = window.use_keyed_state("select-form-loading", cx, |_, _| false);
    let is_loading = *loading.read(cx);
    let (submitted, chosen) = (field.clone(), field.clone());
    let invalid = field.invalid.get();
    Form::new("select-form")
        .flex()
        .flex_col()
        .w_full()
        .max_w(px(256.))
        .gap(px(16.))
        .control(&field)
        .on_submit(move |window, cx| {
            let value = submitted.value.read(cx).clone().unwrap_or_default();
            loading.update(cx, |loading, cx| {
                *loading = true;
                cx.notify();
            });
            let loading = loading.clone();
            window
                .spawn(cx, async move |cx| {
                    cx.background_executor()
                        .timer(Duration::from_millis(800))
                        .await;
                    cx.update(|window, cx| {
                        loading.update(cx, |loading, cx| {
                            *loading = false;
                            cx.notify();
                        });
                        // `alert(…)`.
                        drop(window.prompt(
                            PromptLevel::Info,
                            &format!("Framework: {value}"),
                            None,
                            &["OK"],
                            cx,
                        ));
                    })
                    .ok();
                })
                .detach();
        })
        .child(
            Field::new()
                .child(
                    FieldLabel::new("Framework")
                        .id("select-form-label")
                        .html_for(field.focus.clone()),
                )
                .child(
                    Select::new("select-form-select")
                        .accessibility_label("Select framework")
                        .placeholder("Select a framework")
                        .value(field.value.read(cx).clone())
                        .track_focus(&field.focus)
                        .invalid(invalid)
                        .items([
                            SelectItem::new("next", "Next.js"),
                            SelectItem::new("vite", "Vite"),
                            SelectItem::new("astro", "Astro"),
                        ])
                        .on_change(move |value, _, cx| {
                            chosen.invalid.set(false);
                            chosen.value.update(cx, |own, cx| {
                                *own = Some(value.clone());
                                cx.notify();
                            });
                        }),
                )
                .child(FieldDescription::new("Pick your favorite."))
                .when(invalid, |this| {
                    this.child(FieldError::new("Please select a value."))
                }),
        )
        .submit(
            Button::new("select-form-submit")
                .full_width()
                .loading(is_loading)
                .label("Submit"),
        )
        .into_any_element()
}

pub const BLOCKS: &[Block] = &[
    Block::Title {
        title: "Select",
        description: "A common form component for choosing a predefined value in a dropdown menu.",
    },
    Block::Preview(Preview {
        id: "select-hero",
        width: Some(256.),
        code: r#"// p-select-1
Select::new("framework")
    .default_value("next")
    .accessibility_label("Select framework")
    .items([
        SelectItem::new("next", "Next.js"),
        SelectItem::new("vite", "Vite"),
        SelectItem::new("astro", "Astro"),
    ])"#,
        render: |_, _, _| {
            Select::new("select-hero-select")
                .default_value("next")
                .accessibility_label("Select framework")
                .items([
                    SelectItem::new("next", "Next.js"),
                    SelectItem::new("vite", "Vite"),
                    SelectItem::new("astro", "Astro"),
                ])
                .into_any_element()
        },
    }),
    Block::H2("Installation"),
    Block::Text("Part of `coss-gpui`; see the Button page for the dependency."),
    Block::H2("Usage"),
    Block::Code("use coss_gpui::{Select, SelectItem};"),
    Block::Code(
        r#"// Controlled: the application owns the choice.
Select::new("backend")
    .value(Some(backend))
    .items([SelectItem::new("cuda", "CUDA"), SelectItem::new("cpu", "CPU")])
    .accessibility_label("Acceleration")
    .on_change(|value, _, cx| { /* … */ })"#,
    ),
    Block::H2("API Reference"),
    Block::H3("Select"),
    Block::Table {
        head: &["Method", "Type", "Default", "Description"],
        rows: &[
            &[
                "value",
                "Option<impl Into<SharedString>>",
                "-",
                "Controlled choice; `None` shows the placeholder",
            ],
            &[
                "default_value",
                "impl Into<SharedString>",
                "-",
                "First choice of a select that keeps its own",
            ],
            &[
                "multiple",
                "bool",
                "false",
                "Several choices; the list stays open",
            ],
            &[
                "values / default_values",
                "impl IntoIterator",
                "-",
                "The choices with `multiple`",
            ],
            &["item / items", "SelectItem", "-", "The options, in order"],
            &[
                "group",
                "impl Into<SharedString>, items",
                "-",
                "A label and its options",
            ],
            &["separator", "-", "-", "A line between groups"],
            &[
                "placeholder",
                "impl Into<SharedString>",
                "-",
                "Text without a choice",
            ],
            &[
                "value_text",
                "Fn(&[SelectItem]) -> SharedString",
                "the labels",
                "Text of the trigger from the chosen options",
            ],
            &[
                "icon",
                "IconName",
                "-",
                "A fixed icon at the start of the trigger",
            ],
            &["size", "InputSize", "Default", "`Sm`, `Default` or `Lg`"],
            &[
                "disabled",
                "bool",
                "false",
                "Ignores the pointer and the keyboard",
            ],
            &["invalid", "bool", "false", "Error border and ring"],
            &[
                "align_item_with_trigger",
                "bool",
                "true",
                "Opens over the trigger, with the chosen option on its text; `false` opens below",
            ],
            &[
                "label",
                "Label",
                "-",
                "A label above the field; a click on it focuses the field",
            ],
            &[
                "accessibility_label",
                "impl Into<SharedString>",
                "the label",
                "Name of the field for screen readers",
            ],
            &[
                "track_focus",
                "&FocusHandle",
                "-",
                "The focus of the trigger, kept by the application",
            ],
            &["segment", "Segment", "-", "Position inside a Group"],
            &["on_change", "Fn(&SharedString, …)", "-", "The new choice"],
            &[
                "on_values_change",
                "Fn(&[SharedString], …)",
                "-",
                "All the choices, with `multiple`",
            ],
            &[
                "on_open_change",
                "Fn(bool, …)",
                "-",
                "The list opened or closed",
            ],
        ],
    },
    Block::H3("SelectItem"),
    Block::Table {
        head: &["Method", "Type", "Default", "Description"],
        rows: &[
            &[
                "new",
                "impl Into<SharedString> × 2",
                "-",
                "The value and the text",
            ],
            &["icon", "IconName", "-", "An icon before the text"],
            &[
                "description",
                "impl Into<SharedString>",
                "-",
                "A second, smaller line",
            ],
            &["disabled", "bool", "false", "Shown, but cannot be chosen"],
        ],
    },
    Block::H2("Accessibility"),
    Block::Text(
        "Follows the Select-Only Combobox pattern of the WAI-ARIA APG: the focus stays on the trigger, a combobox, and the highlighted option of the listbox is its active descendant. Escape closes the list and leaves a Dialog around it open.",
    ),
    Block::Table {
        head: &["Key", "Action"],
        rows: &[
            &[
                "Enter, Space, Up, Down, Alt + Down",
                "Opens the list on the chosen option",
            ],
            &[
                "Home / End",
                "The first / last option; opens the list if closed",
            ],
            &["Up / Down, Page Up / Page Down", "One option / ten options"],
            &[
                "Letters",
                "The next option that starts with them; closed, chooses it",
            ],
            &["Enter, Space, Alt + Up", "Chooses the highlighted option"],
            &["Escape", "Closes without choosing"],
            &["Tab", "Closes without choosing and moves on"],
        ],
    },
    Block::H2("Examples"),
    Block::H3("Small Size"),
    Block::Preview(Preview {
        id: "select-small-size",
        width: Some(256.),
        code: r#"// p-select-2
Select::new("framework")
    .size(InputSize::Sm)
    .placeholder("Select framework")
    .accessibility_label("Select framework")
    .items([
        SelectItem::new("next", "Next.js"),
        SelectItem::new("vite", "Vite"),
        SelectItem::new("astro", "Astro"),
    ])"#,
        render: |_, _, _| {
            Select::new("select-small-size-select")
                .size(InputSize::Sm)
                .placeholder("Select framework")
                .accessibility_label("Select framework")
                .items([
                    SelectItem::new("next", "Next.js"),
                    SelectItem::new("vite", "Vite"),
                    SelectItem::new("astro", "Astro"),
                ])
                .into_any_element()
        },
    }),
    Block::H3("Large Size"),
    Block::Preview(Preview {
        id: "select-large-size",
        width: Some(256.),
        code: r#"// p-select-3
Select::new("framework")
    .size(InputSize::Lg)
    .placeholder("Select framework")
    .accessibility_label("Select framework")
    .items([
        SelectItem::new("next", "Next.js"),
        SelectItem::new("vite", "Vite"),
        SelectItem::new("astro", "Astro"),
    ])"#,
        render: |_, _, _| {
            Select::new("select-large-size-select")
                .size(InputSize::Lg)
                .placeholder("Select framework")
                .accessibility_label("Select framework")
                .items([
                    SelectItem::new("next", "Next.js"),
                    SelectItem::new("vite", "Vite"),
                    SelectItem::new("astro", "Astro"),
                ])
                .into_any_element()
        },
    }),
    Block::H3("Disabled"),
    Block::Preview(Preview {
        id: "select-disabled",
        width: Some(256.),
        code: r#"// p-select-4
Select::new("framework")
    .disabled(true)
    .placeholder("Select framework")
    .accessibility_label("Select framework")
    .items([
        SelectItem::new("next", "Next.js"),
        SelectItem::new("vite", "Vite"),
        SelectItem::new("astro", "Astro"),
    ])"#,
        render: |_, _, _| {
            Select::new("select-disabled-select")
                .disabled(true)
                .placeholder("Select framework")
                .accessibility_label("Select framework")
                .items([
                    SelectItem::new("next", "Next.js"),
                    SelectItem::new("vite", "Vite"),
                    SelectItem::new("astro", "Astro"),
                ])
                .into_any_element()
        },
    }),
    Block::H3("Without Item Alignment"),
    Block::Preview(Preview {
        id: "select-without-item-alignment",
        width: Some(256.),
        code: r#"// p-select-5
Select::new("framework")
    .align_item_with_trigger(false)
    .placeholder("Select framework")
    .accessibility_label("Select framework")
    .items([
        SelectItem::new("next", "Next.js"),
        SelectItem::new("vite", "Vite"),
        SelectItem::new("astro", "Astro"),
    ])"#,
        render: |_, _, _| {
            Select::new("select-without-item-alignment-select")
                .align_item_with_trigger(false)
                .placeholder("Select framework")
                .accessibility_label("Select framework")
                .items([
                    SelectItem::new("next", "Next.js"),
                    SelectItem::new("vite", "Vite"),
                    SelectItem::new("astro", "Astro"),
                ])
                .into_any_element()
        },
    }),
    Block::H3("With Groups"),
    Block::Preview(Preview {
        id: "select-with-groups",
        width: Some(256.),
        code: r#"// p-select-6
Select::new("framework")
    .placeholder("Select framework")
    .accessibility_label("Select framework")
    .group("Frontend", [
        SelectItem::new("next", "Next.js"),
        SelectItem::new("vite", "Vite"),
        SelectItem::new("astro", "Astro"),
    ])
    .separator()
    .group("Backend", [
        SelectItem::new("express", "Express"),
        SelectItem::new("nestjs", "NestJS"),
        SelectItem::new("fastify", "Fastify"),
        SelectItem::new("django", "Django"),
        SelectItem::new("flask", "Flask"),
        SelectItem::new("rails", "Rails"),
    ])"#,
        render: |_, _, _| {
            Select::new("select-with-groups-select")
                .placeholder("Select framework")
                .accessibility_label("Select framework")
                .group(
                    "Frontend",
                    [
                        SelectItem::new("next", "Next.js"),
                        SelectItem::new("vite", "Vite"),
                        SelectItem::new("astro", "Astro"),
                    ],
                )
                .separator()
                .group(
                    "Backend",
                    [
                        SelectItem::new("express", "Express"),
                        SelectItem::new("nestjs", "NestJS"),
                        SelectItem::new("fastify", "Fastify"),
                        SelectItem::new("django", "Django"),
                        SelectItem::new("flask", "Flask"),
                        SelectItem::new("rails", "Rails"),
                    ],
                )
                .into_any_element()
        },
    }),
    Block::H3("With Label"),
    Block::Preview(Preview {
        id: "select-with-label",
        width: Some(256.),
        code: r#"// p-select-23
Select::new("framework")
    .label(Label::new("Fruits"))
    .default_value("apple")
    .accessibility_label("Select fruit")
    .items([
        SelectItem::new("apple", "Apple"),
        SelectItem::new("banana", "Banana"),
        SelectItem::new("orange", "Orange"),
    ])"#,
        render: |_, _, _| {
            Select::new("select-with-label-select")
                .label(Label::new("Fruits"))
                .default_value("apple")
                .accessibility_label("Select fruit")
                .items([
                    SelectItem::new("apple", "Apple"),
                    SelectItem::new("banana", "Banana"),
                    SelectItem::new("orange", "Orange"),
                ])
                .into_any_element()
        },
    }),
    Block::H3("Multiple Selection"),
    Block::Preview(Preview {
        id: "select-multiple-selection",
        width: Some(256.),
        code: r#"// p-select-7
Select::new("framework")
    .multiple(true)
    .default_values(["javascript", "typescript"])
    .align_item_with_trigger(false)
    .accessibility_label("Select languages")
    .value_text(languages) // "JavaScript (+1 more)"
    .items(LANGUAGES.iter().map(|(value, label)| SelectItem::new(*value, *label)))"#,
        render: |_, _, _| {
            Select::new("select-multiple-selection-select")
                .multiple(true)
                .default_values(["javascript", "typescript"])
                .align_item_with_trigger(false)
                .accessibility_label("Select languages")
                .value_text(languages) // "JavaScript (+1 more)"
                .items(
                    LANGUAGES
                        .iter()
                        .map(|(value, label)| SelectItem::new(*value, *label)),
                )
                .into_any_element()
        },
    }),
    Block::H3("With Icon"),
    Block::Preview(Preview {
        id: "select-with-icon",
        width: Some(256.),
        code: r#"// p-select-8
Select::new("framework")
    .icon(IconName::Cable)
    .default_value("next")
    .align_item_with_trigger(false)
    .accessibility_label("Select framework with icon")
    .items([
        SelectItem::new("next", "Next.js"),
        SelectItem::new("vite", "Vite"),
        SelectItem::new("astro", "Astro"),
    ])"#,
        render: |_, _, _| {
            Select::new("select-with-icon-select")
                .icon(IconName::Cable)
                .default_value("next")
                .align_item_with_trigger(false)
                .accessibility_label("Select framework with icon")
                .items([
                    SelectItem::new("next", "Next.js"),
                    SelectItem::new("vite", "Vite"),
                    SelectItem::new("astro", "Astro"),
                ])
                .into_any_element()
        },
    }),
    Block::H3("Options with Icon"),
    Block::Preview(Preview {
        id: "select-options-with-icon",
        width: Some(256.),
        code: r#"// p-select-9
Select::new("framework")
    .default_value("components")
    .accessibility_label("Select category")
    .items([
        SelectItem::new("components", "Components").icon(IconName::Layers),
        SelectItem::new("performance", "Performance").icon(IconName::Zap),
        SelectItem::new("network", "Network").icon(IconName::Globe),
        SelectItem::new("development", "Development").icon(IconName::CodeXml),
    ])"#,
        render: |_, _, _| {
            Select::new("select-options-with-icon-select")
                .default_value("components")
                .accessibility_label("Select category")
                .items([
                    SelectItem::new("components", "Components").icon(IconName::Layers),
                    SelectItem::new("performance", "Performance").icon(IconName::Zap),
                    SelectItem::new("network", "Network").icon(IconName::Globe),
                    SelectItem::new("development", "Development").icon(IconName::CodeXml),
                ])
                .into_any_element()
        },
    }),
    Block::H3("With Object Values"),
    Block::Preview(Preview {
        id: "select-with-object-values",
        width: Some(256.),
        code: r#"// p-select-10
Select::new("framework")
    .default_value("next")
    .accessibility_label("Select framework with command")
    .items([
        SelectItem::new("next", "Next.js").description("npx create-next-app"),
        SelectItem::new("vite", "Vite").description("npm create vite@latest"),
        SelectItem::new("astro", "Astro").description("npm create astro@latest"),
        SelectItem::new("remix", "Remix").description("npx create-remix"),
    ])"#,
        render: |_, _, _| {
            Select::new("select-with-object-values-select")
                .default_value("next")
                .accessibility_label("Select framework with command")
                .items([
                    SelectItem::new("next", "Next.js").description("npx create-next-app"),
                    SelectItem::new("vite", "Vite").description("npm create vite@latest"),
                    SelectItem::new("astro", "Astro").description("npm create astro@latest"),
                    SelectItem::new("remix", "Remix").description("npx create-remix"),
                ])
                .into_any_element()
        },
    }),
    Block::H3("SelectButton with Combobox"),
    Block::Text(
        "A Combobox with a `SelectButton` as the trigger looks like a select with a search.",
    ),
    Block::Preview(Preview {
        id: "select-selectbutton-with-combobox",
        width: Some(256.),
        code: r#"// p-combobox-18
Combobox::new("fruits", &fruits)
    .trigger(SelectButton::new("fruit").placeholder("Select a fruit"))
    .full_width(true)
    .items(FRUITS.iter().map(|(value, label)| ComboboxItem::new(*value, *label)))
    .empty("No items found.")"#,
        render: |_, window, cx| {
            let id = "select-combobox";
            let state = window.use_keyed_state(id, cx, |window, cx| {
                ComboboxState::new(window, cx, |input| input.placeholder("Search fruits..."))
            });
            Combobox::new(id, &state)
                .trigger(SelectButton::new("select-combobox-fruit").placeholder("Select a fruit"))
                .full_width(true)
                .items(
                    FRUITS
                        .iter()
                        .map(|(value, label)| ComboboxItem::new(*value, *label)),
                )
                .empty("No items found.")
                .into_any_element()
        },
    }),
    Block::H3("Form Integration"),
    Block::Preview(Preview {
        id: "select-form-integration",
        width: Some(256.),
        code: r#"// p-select-11
Form::new("form")
    .flex()
    .flex_col()
    .w_full()
    .max_w(px(256.))
    .gap(px(16.))
    .control(&framework) // your FormControl: checks that there is a choice
    .on_submit(move |window, cx| submit(window, cx))
    .child(
        Field::new()
            .child(FieldLabel::new("Framework").id("label").html_for(focus.clone()))
            .child(
                Select::new("framework")
                    .placeholder("Select a framework")
                    .value(value)
                    .track_focus(&focus)
                    .invalid(invalid)
                    .items(frameworks)
                    .on_change(choose),
            )
            .child(FieldDescription::new("Pick your favorite."))
            .when(invalid, |this| this.child(FieldError::new("Please select a value."))),
    )
    .submit(Button::new("submit").full_width().loading(loading).label("Submit"))"#,
        render: |_, window, cx| form(window, cx),
    }),
    Block::H2("Not ported"),
    Block::Bullets(&[
        "`side`, `alignOffset` and `anchor` of the popup: no example uses them.",
        "`readOnly`: a list that opens but does not change the value.",
        "A list cut by the window grows while it scrolls in Base UI; here it keeps the size it opened with.",
        "The larger touch area (`pointer-coarse`).",
    ]),
];
