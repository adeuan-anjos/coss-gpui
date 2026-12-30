//! Página Combobox — mesmo roteiro de coss.com/ui/docs/components/combobox.
//!
//! Exemplos: p-combobox-1 (topo), p-combobox-2 (Disabled), p-combobox-3 (Small
//! Size), p-combobox-4 (Large Size), p-combobox-5 (With Label), p-combobox-6
//! (Auto Highlight), p-combobox-7 (With Clear Button), p-combobox-8 (With
//! Groups), p-combobox-9 (With Multiple Selection), p-combobox-13 (With Start
//! Addon), p-combobox-14 (With Start Addon - Multiple), p-combobox-10 (With
//! Input Inside Popup), p-combobox-18 (With Select-like Button), p-combobox-11
//! (Form Integration) e p-combobox-12 (Form Integration - Multiple). O
//! "Extensions" não existe no original.
//!
//! As classes da faixa da busca de p-combobox-10 e 18 (`border-b p-2
//! rounded-md before:rounded-[calc(var(--radius-md)-1px)]`) ficam sem efeito
//! aqui na página: `p-2`, a borda e o raio são do Combobox com `trigger`.

use std::time::Duration;

use coss_gpui::kit::{
    AnyElement, Context, Entity, Focusable as _, FontWeight, IntoElement, ParentElement as _,
    PromptLevel, Styled as _, Window, div, prelude::FluentBuilder as _, px,
};
use coss_gpui::{
    AutoHighlight, Button, ButtonSize, ButtonVariant, Combobox, ComboboxGroup, ComboboxItem,
    ComboboxState, Field, FieldError, FieldLabel, Form, Group, IconName, InputSize, Label,
    SelectButton,
};

use crate::app::DocsApp;
use crate::page::{Block, Preview};

/// `items` dos exemplos de frutas.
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

/// `tagsData` de p-combobox-8, na ordem dos grupos.
const STATUS: [(&str, &str); 5] = [
    ("s-open", "Open"),
    ("s-in-progress", "In progress"),
    ("s-blocked", "Blocked"),
    ("s-resolved", "Resolved"),
    ("s-closed", "Closed"),
];
const PRIORITY: [(&str, &str); 4] = [
    ("p-low", "Low"),
    ("p-medium", "Medium"),
    ("p-high", "High"),
    ("p-urgent", "Urgent"),
];
const TEAM: [(&str, &str); 33] = [
    ("t-design", "Design"),
    ("t-frontend", "Frontend"),
    ("t-backend", "Backend"),
    ("t-devops", "DevOps"),
    ("t-qa", "QA"),
    ("t-mobile", "Mobile"),
    ("t-data", "Data"),
    ("t-security", "Security"),
    ("t-platform", "Platform"),
    ("t-infra", "Infrastructure"),
    ("t-product", "Product"),
    ("t-marketing", "Marketing"),
    ("t-sales", "Sales"),
    ("t-support", "Support"),
    ("t-research", "Research"),
    ("t-content", "Content"),
    ("t-analytics", "Analytics"),
    ("t-operations", "Operations"),
    ("t-finance", "Finance"),
    ("t-hr", "HR"),
    ("t-legal", "Legal"),
    ("t-growth", "Growth"),
    ("t-partner", "Partner"),
    ("t-community", "Community"),
    ("t-docs", "Docs"),
    ("t-l10n", "Localization"),
    ("t-a11y", "Accessibility"),
    ("t-sre", "SRE"),
    ("t-release", "Release"),
    ("t-architecture", "Architecture"),
    ("t-ux", "UX"),
    ("t-ui", "UI"),
    ("t-management", "Management"),
];

/// `countries` de p-combobox-10 (o primeiro é o "Select country").
const COUNTRIES: [(&str, &str); 188] = [
    ("", "Select country"),
    ("af", "Afghanistan"),
    ("al", "Albania"),
    ("dz", "Algeria"),
    ("ad", "Andorra"),
    ("ao", "Angola"),
    ("ar", "Argentina"),
    ("am", "Armenia"),
    ("au", "Australia"),
    ("at", "Austria"),
    ("az", "Azerbaijan"),
    ("bs", "Bahamas"),
    ("bh", "Bahrain"),
    ("bd", "Bangladesh"),
    ("bb", "Barbados"),
    ("by", "Belarus"),
    ("be", "Belgium"),
    ("bz", "Belize"),
    ("bj", "Benin"),
    ("bt", "Bhutan"),
    ("bo", "Bolivia"),
    ("ba", "Bosnia and Herzegovina"),
    ("bw", "Botswana"),
    ("br", "Brazil"),
    ("bn", "Brunei"),
    ("bg", "Bulgaria"),
    ("bf", "Burkina Faso"),
    ("bi", "Burundi"),
    ("kh", "Cambodia"),
    ("cm", "Cameroon"),
    ("ca", "Canada"),
    ("cv", "Cape Verde"),
    ("cf", "Central African Republic"),
    ("td", "Chad"),
    ("cl", "Chile"),
    ("cn", "China"),
    ("co", "Colombia"),
    ("km", "Comoros"),
    ("cg", "Congo"),
    ("cr", "Costa Rica"),
    ("hr", "Croatia"),
    ("cu", "Cuba"),
    ("cy", "Cyprus"),
    ("cz", "Czech Republic"),
    ("dk", "Denmark"),
    ("dj", "Djibouti"),
    ("dm", "Dominica"),
    ("do", "Dominican Republic"),
    ("ec", "Ecuador"),
    ("eg", "Egypt"),
    ("sv", "El Salvador"),
    ("gq", "Equatorial Guinea"),
    ("er", "Eritrea"),
    ("ee", "Estonia"),
    ("et", "Ethiopia"),
    ("fj", "Fiji"),
    ("fi", "Finland"),
    ("fr", "France"),
    ("ga", "Gabon"),
    ("gm", "Gambia"),
    ("ge", "Georgia"),
    ("de", "Germany"),
    ("gh", "Ghana"),
    ("gr", "Greece"),
    ("gd", "Grenada"),
    ("gt", "Guatemala"),
    ("gn", "Guinea"),
    ("gw", "Guinea-Bissau"),
    ("gy", "Guyana"),
    ("ht", "Haiti"),
    ("hn", "Honduras"),
    ("hu", "Hungary"),
    ("is", "Iceland"),
    ("in", "India"),
    ("id", "Indonesia"),
    ("ir", "Iran"),
    ("iq", "Iraq"),
    ("ie", "Ireland"),
    ("il", "Israel"),
    ("it", "Italy"),
    ("jm", "Jamaica"),
    ("jp", "Japan"),
    ("jo", "Jordan"),
    ("kz", "Kazakhstan"),
    ("ke", "Kenya"),
    ("kw", "Kuwait"),
    ("kg", "Kyrgyzstan"),
    ("la", "Laos"),
    ("lv", "Latvia"),
    ("lb", "Lebanon"),
    ("ls", "Lesotho"),
    ("lr", "Liberia"),
    ("ly", "Libya"),
    ("li", "Liechtenstein"),
    ("lt", "Lithuania"),
    ("lu", "Luxembourg"),
    ("mg", "Madagascar"),
    ("mw", "Malawi"),
    ("my", "Malaysia"),
    ("mv", "Maldives"),
    ("ml", "Mali"),
    ("mt", "Malta"),
    ("mh", "Marshall Islands"),
    ("mr", "Mauritania"),
    ("mu", "Mauritius"),
    ("mx", "Mexico"),
    ("fm", "Micronesia"),
    ("md", "Moldova"),
    ("mc", "Monaco"),
    ("mn", "Mongolia"),
    ("me", "Montenegro"),
    ("ma", "Morocco"),
    ("mz", "Mozambique"),
    ("mm", "Myanmar"),
    ("na", "Namibia"),
    ("nr", "Nauru"),
    ("np", "Nepal"),
    ("nl", "Netherlands"),
    ("nz", "New Zealand"),
    ("ni", "Nicaragua"),
    ("ne", "Niger"),
    ("ng", "Nigeria"),
    ("kp", "North Korea"),
    ("mk", "North Macedonia"),
    ("no", "Norway"),
    ("om", "Oman"),
    ("pk", "Pakistan"),
    ("pw", "Palau"),
    ("ps", "Palestine"),
    ("pa", "Panama"),
    ("pg", "Papua New Guinea"),
    ("py", "Paraguay"),
    ("pe", "Peru"),
    ("ph", "Philippines"),
    ("pl", "Poland"),
    ("pt", "Portugal"),
    ("qa", "Qatar"),
    ("ro", "Romania"),
    ("ru", "Russia"),
    ("rw", "Rwanda"),
    ("ws", "Samoa"),
    ("sm", "San Marino"),
    ("sa", "Saudi Arabia"),
    ("sn", "Senegal"),
    ("rs", "Serbia"),
    ("sc", "Seychelles"),
    ("sl", "Sierra Leone"),
    ("sg", "Singapore"),
    ("sk", "Slovakia"),
    ("si", "Slovenia"),
    ("sb", "Solomon Islands"),
    ("so", "Somalia"),
    ("za", "South Africa"),
    ("kr", "South Korea"),
    ("ss", "South Sudan"),
    ("es", "Spain"),
    ("lk", "Sri Lanka"),
    ("sd", "Sudan"),
    ("sr", "Suriname"),
    ("se", "Sweden"),
    ("ch", "Switzerland"),
    ("sy", "Syria"),
    ("tw", "Taiwan"),
    ("tj", "Tajikistan"),
    ("tz", "Tanzania"),
    ("th", "Thailand"),
    ("tl", "Timor-Leste"),
    ("tg", "Togo"),
    ("to", "Tonga"),
    ("tt", "Trinidad and Tobago"),
    ("tn", "Tunisia"),
    ("tr", "Turkey"),
    ("tm", "Turkmenistan"),
    ("tv", "Tuvalu"),
    ("ug", "Uganda"),
    ("ua", "Ukraine"),
    ("ae", "United Arab Emirates"),
    ("gb", "United Kingdom"),
    ("us", "United States"),
    ("uy", "Uruguay"),
    ("uz", "Uzbekistan"),
    ("vu", "Vanuatu"),
    ("va", "Vatican City"),
    ("ve", "Venezuela"),
    ("vn", "Vietnam"),
    ("ye", "Yemen"),
    ("zm", "Zambia"),
    ("zw", "Zimbabwe"),
];

/// O exemplo da extensão: coleções com a quantidade à direita.
const RECENT: [(&str, &str, &str); 3] = [
    ("inbox", "Inbox", "1,284"),
    ("drafts", "Drafts", "12"),
    ("reading", "Reading list", "318"),
];
const LIBRARY: [(&str, &str, &str); 6] = [
    ("articles", "Articles", "48,210"),
    ("books", "Books", "2,046"),
    ("papers", "Papers", "967"),
    ("photos", "Photos", "125,903"),
    ("recipes", "Recipes", "84"),
    ("videos", "Videos", "531"),
];

fn items(list: &[(&'static str, &'static str)]) -> Vec<ComboboxItem> {
    list.iter()
        .map(|(value, label)| ComboboxItem::new(*value, *label))
        .collect()
}

fn counted(list: &[(&'static str, &'static str, &'static str)]) -> Vec<ComboboxItem> {
    list.iter()
        .map(|(value, label, count)| ComboboxItem::new(*value, *label).detail(*count))
        .collect()
}

/// O estado de um exemplo de frutas, com as posições em `chosen` escolhidas.
fn state(
    id: &'static str,
    placeholder: &'static str,
    chosen: &'static [usize],
    window: &mut Window,
    cx: &mut Context<DocsApp>,
) -> Entity<ComboboxState> {
    window.use_keyed_state(id, cx, move |window, cx| {
        ComboboxState::new(window, cx, |input| input.placeholder(placeholder))
            .default_value(chosen.iter().flat_map(|ix| items(&FRUITS[*ix..=*ix])))
    })
}

/// p-combobox-11 e 12: o envio espera 800 ms e mostra um aviso do sistema.
fn form(
    id: &'static str,
    multiple: bool,
    window: &mut Window,
    cx: &mut Context<DocsApp>,
) -> AnyElement {
    let (title, placeholder, error) = if multiple {
        (
            "Favorite items",
            "Select items…",
            "Please select at least one item.",
        )
    } else {
        (
            "Favorite item",
            "Select an item...",
            "Please select a item.",
        )
    };
    let state = state(id, placeholder, &[], window, cx);
    let loading = window.use_keyed_state((id, 0usize), cx, |_, _| false);
    let is_loading = *loading.read(cx);
    let (focus, invalid) = {
        let state = state.read(cx);
        (state.input().read(cx).focus_handle(cx), state.is_invalid())
    };
    let submitted = state.clone();
    // `flex w-full max-w-64 flex-col gap-4`.
    Form::new((id, 1usize))
        .flex()
        .flex_col()
        .w_full()
        .max_w(px(256.))
        .gap(px(16.))
        .control(&state)
        .on_submit(move |window, cx| {
            let values = submitted
                .read(cx)
                .selected()
                .iter()
                .map(|item| item.value.to_string())
                .collect::<Vec<_>>()
                .join(", ");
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
                            &format!("{title}: {values}"),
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
                .child(FieldLabel::new(title).id((id, 2usize)).html_for(focus))
                .child(
                    Combobox::new(id, &state)
                        .multiple(multiple)
                        .required(true)
                        .items(items(&FRUITS))
                        .empty(if multiple {
                            "No items found."
                        } else {
                            "No results found."
                        }),
                )
                .when(invalid, |this| this.child(FieldError::new(error))),
        )
        .submit(
            Button::new((id, 3usize))
                .full_width()
                .loading(is_loading)
                .label("Submit"),
        )
        .into_any_element()
}

/// p-combobox-9 e 14.
fn chips(
    id: &'static str,
    chosen: &'static [usize],
    addon: Option<IconName>,
    window: &mut Window,
    cx: &mut Context<DocsApp>,
) -> AnyElement {
    let state = state(id, "Select a item...", chosen, window, cx);
    Combobox::new(id, &state)
        .multiple(true)
        .when_some(addon, |this, icon| this.start_addon(icon))
        .accessibility_label("Select a item")
        .items(items(&FRUITS))
        .empty("No items found.")
        .into_any_element()
}

const HERO_CODE: &str = r#"let fruits = window.use_keyed_state("fruits", cx, |window, cx| {
    ComboboxState::new(window, cx, |input| input.placeholder("Select a item…"))
});
Combobox::new("fruits", &fruits)
    .accessibility_label("Select a item")
    .items(FRUITS.iter().map(|(value, label)| ComboboxItem::new(*value, *label)))
    .empty("No items found.")"#;

pub const BLOCKS: &[Block] = &[
    Block::Title {
        title: "Combobox",
        description: "An input combined with a list of predefined items to select.",
    },
    Block::Preview(Preview {
        id: "combobox-hero",
        width: Some(256.),
        code: HERO_CODE,
        render: |_, window, cx| {
            let state = state("combobox-hero", "Select a item…", &[], window, cx);
            Combobox::new("combobox-hero", &state)
                .accessibility_label("Select a item")
                .items(items(&FRUITS))
                .empty("No items found.")
                .into_any_element()
        },
    }),
    Block::H2("Installation"),
    Block::Text(
        "Part of `coss-gpui`; see the Button page for the dependency. The text, caret, selection and clipboard come from `InputState` in `gpui-base`; filtering, the highlighted item, the chips and the keyboard follow Base UI's `Combobox`.",
    ),
    Block::H2("Usage"),
    Block::H3("Single Selection"),
    Block::Code("use coss_gpui::{Combobox, ComboboxItem, ComboboxState};"),
    Block::Code(HERO_CODE),
    Block::Text(
        "The first argument of `ComboboxItem::new` identifies the item; the second is its text, which the search reads. Read the choice with `state.read(cx).selected()`, or follow it with `on_value_change`.",
    ),
    Block::H3("Multiple Selection"),
    Block::Code(
        r#"Combobox::new("fruits", &fruits)
    .multiple(true)
    .items(FRUITS.iter().map(|(value, label)| ComboboxItem::new(*value, *label)))
    .empty("No items found.")"#,
    ),
    Block::H2("Examples"),
    Block::H3("Disabled"),
    Block::Preview(Preview {
        id: "combobox-disabled",
        width: Some(256.),
        code: r#"let fruits = window.use_keyed_state("fruits", cx, |window, cx| {
    ComboboxState::new(window, cx, |input| input.placeholder("Select an item…"))
        .default_value([ComboboxItem::new("orange", "Orange")])
});
Combobox::new("fruits", &fruits)
    .disabled(true)
    .accessibility_label("Select an item")
    .items(FRUITS.iter().map(|(value, label)| ComboboxItem::new(*value, *label)))
    .empty("No items found.")"#,
        render: |_, window, cx| {
            let state = state("combobox-disabled", "Select an item…", &[2], window, cx);
            Combobox::new("combobox-disabled", &state)
                .disabled(true)
                .accessibility_label("Select an item")
                .items(items(&FRUITS))
                .empty("No items found.")
                .into_any_element()
        },
    }),
    Block::H3("Small Size"),
    Block::Preview(Preview {
        id: "combobox-small-size",
        width: Some(256.),
        code: r#"let fruits = window.use_keyed_state("fruits", cx, |window, cx| {
    ComboboxState::new(window, cx, |input| input.placeholder("Select an item..."))
});
Combobox::new("fruits", &fruits)
    .size(InputSize::Sm)
    .accessibility_label("Select an item")
    .items(FRUITS.iter().map(|(value, label)| ComboboxItem::new(*value, *label)))
    .empty("No results found.")"#,
        render: |_, window, cx| {
            let state = state("combobox-small-size", "Select an item...", &[], window, cx);
            Combobox::new("combobox-small-size", &state)
                .size(InputSize::Sm)
                .accessibility_label("Select an item")
                .items(items(&FRUITS))
                .empty("No results found.")
                .into_any_element()
        },
    }),
    Block::H3("Large Size"),
    Block::Preview(Preview {
        id: "combobox-large-size",
        width: Some(256.),
        code: r#"let fruits = window.use_keyed_state("fruits", cx, |window, cx| {
    ComboboxState::new(window, cx, |input| input.placeholder("Select an item..."))
});
Combobox::new("fruits", &fruits)
    .size(InputSize::Lg)
    .accessibility_label("Select an item")
    .items(FRUITS.iter().map(|(value, label)| ComboboxItem::new(*value, *label)))
    .empty("No results found.")"#,
        render: |_, window, cx| {
            let state = state("combobox-large-size", "Select an item...", &[], window, cx);
            Combobox::new("combobox-large-size", &state)
                .size(InputSize::Lg)
                .accessibility_label("Select an item")
                .items(items(&FRUITS))
                .empty("No results found.")
                .into_any_element()
        },
    }),
    Block::H3("With Label"),
    Block::Preview(Preview {
        id: "combobox-with-label",
        width: Some(256.),
        code: r#"div()
    .flex()
    .flex_col()
    .items_start()
    .gap(px(8.))
    .child(Label::new("Fruits").html_for(fruits.read(cx).input().read(cx).focus_handle(cx)))
    .child(
        Combobox::new("fruits", &fruits)
            .items(FRUITS.iter().map(|(value, label)| ComboboxItem::new(*value, *label)))
            .empty("No results found."),
    )"#,
        render: |_, window, cx| {
            let id = "combobox-with-label";
            let state = state(id, "Select an item...", &[], window, cx);
            let focus = state.read(cx).input().read(cx).focus_handle(cx);
            div()
                .flex()
                .flex_col()
                .items_start()
                .gap(px(8.))
                .w_full()
                .child(Label::new("Fruits").id("combobox-label").html_for(focus))
                .child(
                    Combobox::new(id, &state)
                        .items(items(&FRUITS))
                        .empty("No results found."),
                )
                .into_any_element()
        },
    }),
    Block::H3("Auto Highlight"),
    Block::Text("Automatically highlight the first matching option."),
    Block::Preview(Preview {
        id: "combobox-auto-highlight",
        width: Some(256.),
        code: r#"let fruits = window.use_keyed_state("fruits", cx, |window, cx| {
    ComboboxState::new(window, cx, |input| input.placeholder("Select an item..."))
});
Combobox::new("fruits", &fruits)
    .auto_highlight(AutoHighlight::InputChange)
    .accessibility_label("Select an item")
    .items(FRUITS.iter().map(|(value, label)| ComboboxItem::new(*value, *label)))
    .empty("No results found.")"#,
        render: |_, window, cx| {
            let state = state(
                "combobox-auto-highlight",
                "Select an item...",
                &[],
                window,
                cx,
            );
            Combobox::new("combobox-auto-highlight", &state)
                .auto_highlight(AutoHighlight::InputChange)
                .accessibility_label("Select an item")
                .items(items(&FRUITS))
                .empty("No results found.")
                .into_any_element()
        },
    }),
    Block::H3("With Clear Button"),
    Block::Preview(Preview {
        id: "combobox-with-clear-button",
        width: Some(256.),
        code: r#"let fruits = window.use_keyed_state("fruits", cx, |window, cx| {
    ComboboxState::new(window, cx, |input| input.placeholder("Select a item…"))
});
Combobox::new("fruits", &fruits)
    .show_clear(true)
    .accessibility_label("Select a item")
    .items(FRUITS.iter().map(|(value, label)| ComboboxItem::new(*value, *label)))
    .empty("No items found.")"#,
        render: |_, window, cx| {
            let state = state(
                "combobox-with-clear-button",
                "Select a item…",
                &[],
                window,
                cx,
            );
            Combobox::new("combobox-with-clear-button", &state)
                .show_clear(true)
                .accessibility_label("Select a item")
                .items(items(&FRUITS))
                .empty("No items found.")
                .into_any_element()
        },
    }),
    Block::H3("With Groups"),
    Block::Preview(Preview {
        id: "combobox-with-groups",
        width: Some(256.),
        code: r#"Combobox::new("tags", &tags)
    .accessibility_label("Search tags")
    .groups([
        ComboboxGroup::new("Status", STATUS.map(item)).separator(true),
        ComboboxGroup::new("Priority", PRIORITY.map(item)).separator(true),
        ComboboxGroup::new("Team", TEAM.map(item)),
    ])
    .empty("No tags found.")"#,
        render: |_, window, cx| {
            let id = "combobox-with-groups";
            let state = state(id, "e.g. feature", &[], window, cx);
            // `flex flex-col items-start gap-2` em volta do campo.
            div()
                .flex()
                .flex_col()
                .items_start()
                .gap(px(8.))
                .w_full()
                .child(
                    Combobox::new(id, &state)
                        .accessibility_label("Search tags")
                        .groups([
                            ComboboxGroup::new("Status", items(&STATUS)).separator(true),
                            ComboboxGroup::new("Priority", items(&PRIORITY)).separator(true),
                            ComboboxGroup::new("Team", items(&TEAM)),
                        ])
                        .empty("No tags found."),
                )
                .into_any_element()
        },
    }),
    Block::H3("With Multiple Selection"),
    Block::Preview(Preview {
        id: "combobox-with-multiple-selection",
        width: Some(256.),
        code: r#"let fruits = window.use_keyed_state("fruits", cx, |window, cx| {
    ComboboxState::new(window, cx, |input| input.placeholder("Select a item..."))
        .default_value([
            ComboboxItem::new("apple", "Apple"),
            ComboboxItem::new("strawberry", "Strawberry"),
        ])
});
Combobox::new("fruits", &fruits)
    .multiple(true)
    .accessibility_label("Select a item")
    .items(FRUITS.iter().map(|(value, label)| ComboboxItem::new(*value, *label)))
    .empty("No items found.")"#,
        render: |_, window, cx| {
            chips(
                "combobox-with-multiple-selection",
                &[0, 4],
                None,
                window,
                cx,
            )
        },
    }),
    Block::H3("With Start Addon"),
    Block::Text("Display an icon at the start of the input using `start_addon`."),
    Block::Preview(Preview {
        id: "combobox-with-start-addon",
        width: Some(256.),
        code: r#"let fruits = window.use_keyed_state("fruits", cx, |window, cx| {
    ComboboxState::new(window, cx, |input| input.placeholder("Search items…"))
});
Combobox::new("fruits", &fruits)
    .start_addon(IconName::Search)
    .accessibility_label("Search items")
    .items(FRUITS.iter().map(|(value, label)| ComboboxItem::new(*value, *label)))
    .empty("No items found.")"#,
        render: |_, window, cx| {
            let state = state(
                "combobox-with-start-addon",
                "Search items…",
                &[],
                window,
                cx,
            );
            Combobox::new("combobox-with-start-addon", &state)
                .start_addon(IconName::Search)
                .accessibility_label("Search items")
                .items(items(&FRUITS))
                .empty("No items found.")
                .into_any_element()
        },
    }),
    Block::H3("With Start Addon - Multiple"),
    Block::Text("With `multiple`, the icon goes before the chips."),
    Block::Preview(Preview {
        id: "combobox-with-start-addon-multiple",
        width: Some(256.),
        code: r#"Combobox::new("fruits", &fruits)
    .multiple(true)
    .start_addon(IconName::Search)
    .accessibility_label("Select a item")
    .items(FRUITS.iter().map(|(value, label)| ComboboxItem::new(*value, *label)))
    .empty("No items found.")"#,
        render: |_, window, cx| {
            chips(
                "combobox-with-start-addon-multiple",
                &[0, 3],
                Some(IconName::Search),
                window,
                cx,
            )
        },
    }),
    Block::H3("With Input Inside Popup"),
    Block::Text(
        "`trigger` takes the button that opens the list; the search moves into the popup and gets the focus. In a Group, pass the segment to the button: `Group::custom(|segment| Combobox::new(…).trigger(button.segment(segment)))`.",
    ),
    Block::Preview(Preview {
        id: "combobox-with-input-inside-popup",
        width: Some(256.),
        code: r#"let countries = window.use_keyed_state("countries", cx, |window, cx| {
    ComboboxState::new(window, cx, |input| input.placeholder("e.g. United Kingdom"))
        .default_value([ComboboxItem::new("", "Select country")])
});
Combobox::new("countries", &countries)
    .trigger(
        Button::new("country")
            .variant(ButtonVariant::Outline)
            .full_width()
            .justify_between()
            .font_weight(FontWeight::NORMAL)
            .label(countries.read(cx).label().unwrap_or_default())
            .icon(IconName::ChevronsUpDown)
            .icon_end_margin(-4.),
    )
    .full_width(true)
    .items(COUNTRIES.iter().map(|(code, label)| ComboboxItem::new(*code, *label)))
    .empty("No countries found.")"#,
        render: |_, window, cx| {
            let id = "combobox-with-input-inside-popup";
            let state = window.use_keyed_state(id, cx, |window, cx| {
                ComboboxState::new(window, cx, |input| input.placeholder("e.g. United Kingdom"))
                    .default_value(items(&COUNTRIES[..1]))
            });
            let label = state.read(cx).label().unwrap_or_default();
            Combobox::new(id, &state)
                .trigger(
                    Button::new("combobox-country")
                        .variant(ButtonVariant::Outline)
                        .full_width()
                        .justify_between()
                        .font_weight(FontWeight::NORMAL)
                        .label(label)
                        .icon(IconName::ChevronsUpDown)
                        .icon_end_margin(-4.), // -me-1!
                )
                .full_width(true)
                .items(items(&COUNTRIES))
                .empty("No countries found.")
                .into_any_element()
        },
    }),
    Block::H3("With Select-like Button"),
    Block::Text("Pass a `SelectButton` as the `trigger` to make it look like a select."),
    Block::Preview(Preview {
        id: "combobox-with-select-like-button",
        width: Some(256.),
        code: r#"Combobox::new("fruits", &fruits)
    .trigger(SelectButton::new("fruit").placeholder("Select a fruit"))
    .full_width(true)
    .items(FRUITS.iter().map(|(value, label)| ComboboxItem::new(*value, *label)))
    .empty("No items found.")"#,
        render: |_, window, cx| {
            let id = "combobox-with-select-like-button";
            let state = state(id, "Search fruits...", &[], window, cx);
            Combobox::new(id, &state)
                .trigger(SelectButton::new("combobox-fruit").placeholder("Select a fruit"))
                .full_width(true)
                .items(items(&FRUITS))
                .empty("No items found.")
                .into_any_element()
        },
    }),
    Block::H3("Form Integration"),
    Block::Preview(Preview {
        id: "combobox-form-integration",
        width: Some(256.),
        code: r#"Form::new("form")
    .flex()
    .flex_col()
    .w_full()
    .max_w(px(256.))
    .gap(px(16.))
    .control(&fruits)
    .on_submit(move |window, cx| submit(window, cx))
    .child(
        Field::new()
            .child(FieldLabel::new("Favorite item").html_for(focus))
            .child(
                Combobox::new("fruits", &fruits)
                    .required(true)
                    .items(FRUITS.iter().map(|(value, label)| ComboboxItem::new(*value, *label)))
                    .empty("No results found."),
            )
            .when(fruits.read(cx).is_invalid(), |this| {
                this.child(FieldError::new("Please select a item."))
            }),
    )
    .submit(Button::new("submit").full_width().loading(loading).label("Submit"))"#,
        render: |_, window, cx| form("combobox-form-integration", false, window, cx),
    }),
    Block::H3("Form Integration - Multiple"),
    Block::Preview(Preview {
        id: "combobox-form-integration-multiple",
        width: Some(256.),
        code: r#"Form::new("form")
    .flex()
    .flex_col()
    .w_full()
    .max_w(px(256.))
    .gap(px(16.))
    .control(&fruits)
    .on_submit(move |window, cx| submit(window, cx))
    .child(
        Field::new()
            .child(FieldLabel::new("Favorite items").html_for(focus))
            .child(
                Combobox::new("fruits", &fruits)
                    .multiple(true)
                    .required(true)
                    .items(FRUITS.iter().map(|(value, label)| ComboboxItem::new(*value, *label)))
                    .empty("No items found."),
            )
            .when(fruits.read(cx).is_invalid(), |this| {
                this.child(FieldError::new("Please select at least one item."))
            }),
    )
    .submit(Button::new("submit").full_width().loading(loading).label("Submit"))"#,
        render: |_, window, cx| form("combobox-form-integration-multiple", true, window, cx),
    }),
    Block::H2("Extensions"),
    Block::H3("With Counts and Footer"),
    Block::Text(
        "Not part of coss ui. `ComboboxItem::detail` puts a short text at the end of each row, and `footer` keeps a row of buttons at the bottom of the popup. `ComboboxState::cancel` closes and brings back the choice from when the popup opened; `close` keeps it. The trigger is a button of a Group.",
    ),
    Block::Preview(Preview {
        id: "combobox-counts-footer",
        width: None,
        code: r#"let (cancel, apply) = (collections.clone(), collections.clone());
let combobox = |segment| {
    Combobox::new("collections", &collections)
        .multiple(true)
        .trigger(
            Button::new("collections-trigger")
                .variant(ButtonVariant::Outline)
                .segment(segment)
                .size(ButtonSize::Icon)
                .icon(IconName::ChevronDown)
                .accessibility_label("Choose collections"),
        )
        .groups([
            ComboboxGroup::new("Recent", RECENT.map(|(value, label, count)| {
                ComboboxItem::new(value, label).detail(count)
            })),
            ComboboxGroup::new("Library", LIBRARY.map(|(value, label, count)| {
                ComboboxItem::new(value, label).detail(count)
            })),
        ])
        .empty("No collections found.")
        .footer([
            Button::new("cancel").variant(ButtonVariant::Ghost).size(ButtonSize::Sm).label("Cancel")
                .on_click(move |_, window, cx| cancel.update(cx, |state, cx| state.cancel(window, cx))),
            Button::new("apply").size(ButtonSize::Sm).label("Apply")
                .on_click(move |_, window, cx| apply.update(cx, |state, cx| state.close(window, cx))),
        ])
};
Group::new("send")
    .button(Button::new("send-to").variant(ButtonVariant::Outline).label("Send to"))
    .separator()
    .custom(combobox)"#,
        render: |_, window, cx| {
            let id = "combobox-counts-footer";
            let state = window.use_keyed_state(id, cx, |window, cx| {
                ComboboxState::new(window, cx, |input| {
                    input.placeholder("Search collections...")
                })
                .default_value(counted(&RECENT[..1]))
            });
            let label = match state.read(cx).selected() {
                [] => "Send to".to_string(),
                [item] => format!("Send to {}", item.label),
                items => format!("Send to {} collections", items.len()),
            };
            Group::new("combobox-group")
                .accessibility_label("Send")
                .button(
                    Button::new("combobox-send")
                        .variant(ButtonVariant::Outline)
                        .label(label),
                )
                .separator()
                .custom(move |segment| {
                    let (cancel, apply) = (state.clone(), state.clone());
                    Combobox::new(id, &state)
                        .multiple(true)
                        .trigger(
                            Button::new("combobox-collections")
                                .variant(ButtonVariant::Outline)
                                .segment(segment)
                                .size(ButtonSize::Icon)
                                .icon(IconName::ChevronDown)
                                .accessibility_label("Choose collections"),
                        )
                        .groups([
                            ComboboxGroup::new("Recent", counted(&RECENT)),
                            ComboboxGroup::new("Library", counted(&LIBRARY)),
                        ])
                        .empty("No collections found.")
                        .footer([
                            Button::new("combobox-cancel")
                                .variant(ButtonVariant::Ghost)
                                .size(ButtonSize::Sm)
                                .label("Cancel")
                                .on_click(move |_, window, cx| {
                                    cancel.update(cx, |state, cx| state.cancel(window, cx));
                                }),
                            Button::new("combobox-apply")
                                .size(ButtonSize::Sm)
                                .label("Apply")
                                .on_click(move |_, window, cx| {
                                    apply.update(cx, |state, cx| state.close(window, cx));
                                }),
                        ])
                })
                .into_any_element()
        },
    }),
    Block::H2("Not ported"),
    Block::Bullets(&[
        "`ComboboxRow` (grid layout) and Base UI's `readOnly`, `modal`, `inline` and `virtualized`: no example uses them.",
        "`createComboboxItems`: `ComboboxItem::new(value, label)` already separates the value from the text.",
    ]),
];
