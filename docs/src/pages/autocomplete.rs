//! Página Autocomplete — mesmo roteiro de coss.com/ui/docs/components/autocomplete.
//!
//! Exemplos: p-autocomplete-1 (topo), p-autocomplete-2 (Disabled), p-autocomplete-3
//! (Small Size), p-autocomplete-4 (Large Size), p-autocomplete-5 (With Label),
//! p-autocomplete-6 (Inline Autocomplete), p-autocomplete-7 (Auto Highlight),
//! p-autocomplete-8 (With Clear Button), p-autocomplete-9 (With Trigger and
//! Clear Buttons), p-autocomplete-14 (With Start Addon), p-autocomplete-10
//! (With Groups), p-autocomplete-11 (With Limit Results), p-autocomplete-12
//! (Async Search). O p-autocomplete-13 (`flex w-full max-w-64 flex-col gap-4`
//! no `Form`) está em "Not ported".

use std::time::Duration;

use coss_gpui::kit::{
    AnyElement, App, Context, Entity, IntoElement, ParentElement as _, SharedString, Styled as _,
    Window, div, px,
};
use coss_gpui::{
    ActiveTheme as _, AutoHighlight, Autocomplete, AutocompleteFilter, AutocompleteGroup,
    AutocompleteItem, AutocompleteMode, AutocompleteState, AutocompleteStatus, IconName, InputSize,
    Label, Spinner,
};

use crate::app::DocsApp;
use crate::page::{Block, Preview};

/// `items` de p-autocomplete-1 a 9 e 14.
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

/// `tagsData` de p-autocomplete-10, na ordem dos grupos.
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

/// `manyTags` de p-autocomplete-11.
const LANGUAGES: [(&str, &str); 24] = [
    ("lang-js", "JavaScript"),
    ("lang-ts", "TypeScript"),
    ("lang-py", "Python"),
    ("lang-java", "Java"),
    ("lang-csharp", "C#"),
    ("lang-cpp", "C++"),
    ("lang-c", "C"),
    ("lang-go", "Go"),
    ("lang-rust", "Rust"),
    ("lang-rb", "Ruby"),
    ("lang-php", "PHP"),
    ("lang-swift", "Swift"),
    ("lang-kotlin", "Kotlin"),
    ("lang-scala", "Scala"),
    ("lang-elixir", "Elixir"),
    ("lang-hs", "Haskell"),
    ("lang-dart", "Dart"),
    ("lang-objc", "Objective-C"),
    ("lang-julia", "Julia"),
    ("lang-r", "R"),
    ("lang-perl", "Perl"),
    ("lang-lua", "Lua"),
    ("lang-ocaml", "OCaml"),
    ("lang-fsharp", "F#"),
];

/// `top100Movies` de p-autocomplete-12.
const MOVIES: [(&str, &str, u32); 8] = [
    ("1", "The Shawshank Redemption", 1994),
    ("2", "The Godfather", 1972),
    ("3", "The Dark Knight", 2008),
    ("4", "The Godfather Part II", 1974),
    ("5", "12 Angry Men", 1957),
    ("8", "Pulp Fiction", 1994),
    ("11", "Forrest Gump", 1994),
    ("14", "Inception", 2010),
];

/// p-autocomplete-11: `const limit = 7`.
const LIMIT: usize = 7;

fn items(list: &[(&'static str, &'static str)]) -> Vec<AutocompleteItem> {
    list.iter()
        .map(|(value, label)| AutocompleteItem::new(*value, *label))
        .collect()
}

fn state(
    id: &'static str,
    placeholder: &'static str,
    window: &mut Window,
    cx: &mut Context<DocsApp>,
) -> Entity<AutocompleteState> {
    window.use_keyed_state(id, cx, move |window, cx| {
        AutocompleteState::new(window, cx, |input| input.placeholder(placeholder))
    })
}

/// Os exemplos de frutas: o mesmo `Autocomplete` com uma opção a mais.
fn fruits(
    id: &'static str,
    window: &mut Window,
    cx: &mut Context<DocsApp>,
    options: impl FnOnce(Autocomplete) -> Autocomplete,
) -> AnyElement {
    let state = state(id, "Search items…", window, cx);
    options(
        Autocomplete::new(id, &state)
            .accessibility_label("Search items")
            .items(items(&FRUITS))
            .empty("No items found."),
    )
    .into_any_element()
}

const FRUITS_CODE: &str = r#"let fruits = window.use_keyed_state("fruits", cx, |window, cx| {
    AutocompleteState::new(window, cx, |input| input.placeholder("Search items…"))
});
Autocomplete::new("fruits", &fruits)
    .accessibility_label("Search items")
    .items(FRUITS.iter().map(|(value, label)| AutocompleteItem::new(*value, *label)))
    .empty("No items found.")"#;

/// p-autocomplete-12: a busca demora (300 ms de espera e a "rede").
struct MovieSearch {
    query: SharedString,
    loading: bool,
    results: Vec<(&'static str, &'static str, u32)>,
    error: Option<&'static str>,
    generation: u64,
}

/// `Math.random() * 500 + 100` do original, fixo no meio para os roteiros.
const NETWORK: Duration = Duration::from_millis(350);
/// `setTimeout(…, 300)` antes de buscar.
const DEBOUNCE: Duration = Duration::from_millis(300);

fn search(search: &Entity<MovieSearch>, query: &SharedString, window: &mut Window, cx: &mut App) {
    let query = query.clone();
    let generation = search.update(cx, |search, cx| {
        search.query = query.clone();
        search.generation += 1;
        if query.is_empty() {
            search.results.clear();
            search.loading = false;
        } else {
            search.loading = true;
            search.error = None;
        }
        cx.notify();
        search.generation
    });
    if query.is_empty() {
        return;
    }
    let search = search.downgrade();
    window
        .spawn(cx, async move |cx| {
            cx.background_executor().timer(DEBOUNCE + NETWORK).await;
            search
                .update(cx, |search, cx| {
                    if search.generation != generation {
                        return;
                    }
                    search.loading = false;
                    if query.as_ref() == "will_error" {
                        search.error = Some("Failed to fetch movies. Please try again.");
                        search.results.clear();
                    } else {
                        search.results = MOVIES
                            .iter()
                            .filter(|(_, title, year)| {
                                coss_gpui::composer::filter::contains(title, &query)
                                    || coss_gpui::composer::filter::contains(
                                        &year.to_string(),
                                        &query,
                                    )
                            })
                            .copied()
                            .collect();
                    }
                    cx.notify();
                })
                .ok();
        })
        .detach();
}

fn movies(window: &mut Window, cx: &mut Context<DocsApp>) -> AnyElement {
    let id = "autocomplete-async-search";
    let state = state(id, "e.g. Pulp Fiction or 1994", window, cx);
    let movies =
        window.use_keyed_state("autocomplete-async-search-movies", cx, |_, _| MovieSearch {
            query: SharedString::default(),
            loading: false,
            results: Vec::new(),
            error: None,
            generation: 0,
        });
    let theme = *cx.theme();
    let search_state = movies.read(cx);
    let count = search_state.results.len();
    let status: AnyElement = if search_state.loading {
        // `flex items-center justify-between gap-2 text-muted-foreground`.
        div()
            .flex()
            .items_center()
            .justify_between()
            .gap(px(8.))
            .text_color(theme.muted_foreground)
            .child("Searching...")
            .child(Spinner::new().size(16.))
            .into_any_element()
    } else if let Some(error) = search_state.error {
        // `font-normal text-destructive text-sm`.
        div()
            .font_weight(coss_gpui::kit::FontWeight::NORMAL)
            .text_size(px(14.))
            .line_height(px(20.))
            .text_color(theme.destructive)
            .child(error)
            .into_any_element()
    } else if count == 0 && !search_state.query.is_empty() {
        div()
            .font_weight(coss_gpui::kit::FontWeight::NORMAL)
            .text_size(px(14.))
            .line_height(px(20.))
            .text_color(theme.muted_foreground)
            .child(format!(
                "Movie or year \"{}\" does not exist in the Top 100 IMDb movies",
                search_state.query
            ))
            .into_any_element()
    } else {
        div()
            .child(format!(
                "{count} result{} found",
                if count == 1 { "" } else { "s" }
            ))
            .into_any_element()
    };
    let results: Vec<AutocompleteItem> = search_state
        .results
        .iter()
        .map(|(id, title, year)| AutocompleteItem::new(*id, *title).detail(year.to_string()))
        .collect();
    let open = !search_state.query.is_empty();
    let mut autocomplete = Autocomplete::new(id, &state)
        .filter(AutocompleteFilter::None)
        .items(results)
        .on_value_change(move |value, window, cx| search(&movies, value, window, cx))
        // `flex w-full flex-col gap-1`: o título em `font-medium` e o ano em
        // `text-muted-foreground text-xs`.
        .item_content(|item, _, theme| {
            div()
                .flex()
                .w_full()
                .flex_col()
                .gap(px(4.))
                .child(
                    div()
                        .font_weight(coss_gpui::kit::FontWeight::MEDIUM)
                        .child(item.label.clone()),
                )
                .child(
                    div()
                        .text_size(px(12.))
                        .line_height(px(16.))
                        .text_color(theme.muted_foreground)
                        .children(item.detail.clone()),
                )
                .into_any_element()
        });
    if open {
        autocomplete = autocomplete.before_list(AutocompleteStatus::new().child(status));
    }
    autocomplete.into_any_element()
}

pub const BLOCKS: &[Block] = &[
    Block::Title {
        title: "Autocomplete",
        description: "An input that suggests options as you type.",
    },
    Block::Preview(Preview {
        id: "autocomplete-hero",
        width: Some(256.),
        code: FRUITS_CODE,
        render: |_, window, cx| fruits("autocomplete-hero", window, cx, |a| a),
    }),
    Block::H2("Installation"),
    Block::Text(
        "Part of `coss-gpui`; see the Button page for the dependency. The text, caret, selection and clipboard come from `InputState` in `gpui-base`; filtering, the highlighted item and the keyboard follow Base UI's `Autocomplete`.",
    ),
    Block::H2("Usage"),
    Block::Code("use coss_gpui::{Autocomplete, AutocompleteItem, AutocompleteState};"),
    Block::Code(FRUITS_CODE),
    Block::H2("Examples"),
    Block::H3("Disabled"),
    Block::Preview(Preview {
        id: "autocomplete-disabled",
        width: Some(256.),
        code: r#"Autocomplete::new("fruits", &fruits)
    .disabled(true)
    .accessibility_label("Search items")
    .items(FRUITS.iter().map(|(value, label)| AutocompleteItem::new(*value, *label)))
    .empty("No items found.")"#,
        render: |_, window, cx| fruits("autocomplete-disabled", window, cx, |a| a.disabled(true)),
    }),
    Block::H3("Small Size"),
    Block::Preview(Preview {
        id: "autocomplete-small-size",
        width: Some(256.),
        code: r#"Autocomplete::new("fruits", &fruits)
    .size(InputSize::Sm)
    .accessibility_label("Search items")
    .items(FRUITS.iter().map(|(value, label)| AutocompleteItem::new(*value, *label)))
    .empty("No items found.")"#,
        render: |_, window, cx| {
            fruits("autocomplete-small-size", window, cx, |a| {
                a.size(InputSize::Sm)
            })
        },
    }),
    Block::H3("Large Size"),
    Block::Preview(Preview {
        id: "autocomplete-large-size",
        width: Some(256.),
        code: r#"Autocomplete::new("fruits", &fruits)
    .size(InputSize::Lg)
    .accessibility_label("Search items")
    .items(FRUITS.iter().map(|(value, label)| AutocompleteItem::new(*value, *label)))
    .empty("No items found.")"#,
        render: |_, window, cx| {
            fruits("autocomplete-large-size", window, cx, |a| {
                a.size(InputSize::Lg)
            })
        },
    }),
    Block::H3("With Label"),
    Block::Preview(Preview {
        id: "autocomplete-with-label",
        width: Some(256.),
        code: r#"div()
    .flex()
    .flex_col()
    .items_start()
    .gap(px(8.))
    .child(Label::new("Fruits").html_for(fruits.read(cx).input().read(cx).focus_handle(cx)))
    .child(
        Autocomplete::new("fruits", &fruits)
            .items(FRUITS.iter().map(|(value, label)| AutocompleteItem::new(*value, *label)))
            .empty("No items found."),
    )"#,
        render: |_, window, cx| {
            use coss_gpui::kit::Focusable as _;
            let id = "autocomplete-with-label";
            let state = state(id, "Search items…", window, cx);
            let focus = state.read(cx).input().read(cx).focus_handle(cx);
            div()
                .flex()
                .flex_col()
                .items_start()
                .gap(px(8.))
                .w_full()
                .child(
                    Label::new("Fruits")
                        .id("autocomplete-label")
                        .html_for(focus),
                )
                .child(
                    Autocomplete::new(id, &state)
                        .items(items(&FRUITS))
                        .empty("No items found."),
                )
                .into_any_element()
        },
    }),
    Block::H3("Inline Autocomplete"),
    Block::Text(
        "Autofill the input with the highlighted item while navigating with arrow keys using the `mode` prop. Accepts `aria-autocomplete` values `list`, `both`, `inline`, or `none`.",
    ),
    Block::Preview(Preview {
        id: "autocomplete-inline-autocomplete",
        width: Some(256.),
        code: r#"Autocomplete::new("fruits", &fruits)
    .mode(AutocompleteMode::Both)
    .accessibility_label("Search items")
    .items(FRUITS.iter().map(|(value, label)| AutocompleteItem::new(*value, *label)))
    .empty("No items found.")"#,
        render: |_, window, cx| {
            fruits("autocomplete-inline-autocomplete", window, cx, |a| {
                a.mode(AutocompleteMode::Both)
            })
        },
    }),
    Block::H3("Auto Highlight"),
    Block::Text("Automatically highlight the first matching option."),
    Block::Preview(Preview {
        id: "autocomplete-auto-highlight",
        width: Some(256.),
        code: r#"Autocomplete::new("fruits", &fruits)
    .auto_highlight(AutoHighlight::InputChange)
    .accessibility_label("Search items")
    .items(FRUITS.iter().map(|(value, label)| AutocompleteItem::new(*value, *label)))
    .empty("No items found.")"#,
        render: |_, window, cx| {
            fruits("autocomplete-auto-highlight", window, cx, |a| {
                a.auto_highlight(AutoHighlight::InputChange)
            })
        },
    }),
    Block::H3("With Clear Button"),
    Block::Preview(Preview {
        id: "autocomplete-with-clear-button",
        width: Some(256.),
        code: r#"Autocomplete::new("fruits", &fruits)
    .show_clear(true)
    .accessibility_label("Search items")
    .items(FRUITS.iter().map(|(value, label)| AutocompleteItem::new(*value, *label)))
    .empty("No items found.")"#,
        render: |_, window, cx| {
            fruits("autocomplete-with-clear-button", window, cx, |a| {
                a.show_clear(true)
            })
        },
    }),
    Block::H3("With Trigger and Clear Buttons"),
    Block::Preview(Preview {
        id: "autocomplete-with-trigger-and-clear-buttons",
        width: Some(256.),
        code: r#"Autocomplete::new("fruits", &fruits)
    .show_clear(true)
    .show_trigger(true)
    .accessibility_label("Search items")
    .items(FRUITS.iter().map(|(value, label)| AutocompleteItem::new(*value, *label)))
    .empty("No items found.")"#,
        render: |_, window, cx| {
            fruits(
                "autocomplete-with-trigger-and-clear-buttons",
                window,
                cx,
                |a| a.show_clear(true).show_trigger(true),
            )
        },
    }),
    Block::H3("With Start Addon"),
    Block::Preview(Preview {
        id: "autocomplete-with-start-addon",
        width: Some(256.),
        code: r#"Autocomplete::new("fruits", &fruits)
    .start_addon(IconName::Search)
    .accessibility_label("Search items")
    .items(FRUITS.iter().map(|(value, label)| AutocompleteItem::new(*value, *label)))
    .empty("No items found.")"#,
        render: |_, window, cx| {
            fruits("autocomplete-with-start-addon", window, cx, |a| {
                a.start_addon(IconName::Search)
            })
        },
    }),
    Block::H3("With Groups"),
    Block::Preview(Preview {
        id: "autocomplete-with-groups",
        width: Some(256.),
        code: r#"Autocomplete::new("tags", &tags)
    .accessibility_label("Search tags")
    .groups([
        AutocompleteGroup::new("Status", STATUS.map(item)).separator(true),
        AutocompleteGroup::new("Priority", PRIORITY.map(item)).separator(true),
        AutocompleteGroup::new("Team", TEAM.map(item)),
    ])
    .empty("No tags found.")"#,
        render: |_, window, cx| {
            let id = "autocomplete-with-groups";
            let state = state(id, "e.g. feature", window, cx);
            // `flex flex-col items-start gap-2` em volta do campo.
            div()
                .flex()
                .flex_col()
                .items_start()
                .gap(px(8.))
                .w_full()
                .child(
                    Autocomplete::new(id, &state)
                        .accessibility_label("Search tags")
                        .groups([
                            AutocompleteGroup::new("Status", items(&STATUS)).separator(true),
                            AutocompleteGroup::new("Priority", items(&PRIORITY)).separator(true),
                            AutocompleteGroup::new("Team", items(&TEAM)),
                        ])
                        .empty("No tags found."),
                )
                .into_any_element()
        },
    }),
    Block::H3("With Limit Results"),
    Block::Preview(Preview {
        id: "autocomplete-with-limit-results",
        width: Some(256.),
        code: r#"let typed = tags.read(cx).query().trim().to_string();
let total = LANGUAGES.iter().filter(|(_, label)| filter::contains(label, &typed)).count();
let more = total.saturating_sub(LIMIT);
let autocomplete = Autocomplete::new("tags", &tags)
    .items(LANGUAGES.iter().map(|(value, label)| AutocompleteItem::new(*value, *label)))
    .limit(LIMIT)
    .empty("No tags found.");
if more > 0 {
    autocomplete.after_list(
        AutocompleteStatus::new().child(format!("+{more} more (keep typing to narrow down)")),
    )
} else {
    autocomplete
}"#,
        render: |_, window, cx| {
            let id = "autocomplete-with-limit-results";
            let state = state(id, "e.g. feature", window, cx);
            let typed = state.read(cx).query().trim().to_string();
            let total = LANGUAGES
                .iter()
                .filter(|(_, label)| coss_gpui::composer::filter::contains(label, &typed))
                .count();
            let more = total.saturating_sub(LIMIT);
            let autocomplete = Autocomplete::new(id, &state)
                .items(items(&LANGUAGES))
                .limit(LIMIT)
                .empty("No tags found.");
            if more > 0 {
                autocomplete
                    .after_list(
                        AutocompleteStatus::new()
                            .child(format!("+{more} more (keep typing to narrow down)")),
                    )
                    .into_any_element()
            } else {
                autocomplete.into_any_element()
            }
        },
    }),
    Block::H3("Async Search"),
    Block::Preview(Preview {
        id: "autocomplete-async-search",
        width: Some(256.),
        code: r#"Autocomplete::new("movies", &movies)
    .filter(AutocompleteFilter::None)
    .items(results.iter().map(|(id, title, year)| {
        AutocompleteItem::new(*id, *title).detail(year.to_string())
    }))
    .on_value_change(move |value, window, cx| search(&search_state, value, window, cx))
    .item_content(|item, _, theme| {
        div()
            .flex()
            .w_full()
            .flex_col()
            .gap(px(4.))
            .child(div().font_weight(FontWeight::MEDIUM).child(item.label.clone()))
            .child(
                div()
                    .text_size(px(12.))
                    .text_color(theme.muted_foreground)
                    .children(item.detail.clone()),
            )
            .into_any_element()
    })
    .before_list(AutocompleteStatus::new().child(status))"#,
        render: |_, window, cx| movies(window, cx),
    }),
    Block::H2("Not ported"),
    Block::Bullets(&[
        "Form Integration (p-autocomplete-13, `flex w-full max-w-64 flex-col gap-4`): the ported `Form` only checks the Combobox for now.",
        "`mode=\"inline\"` and `mode=\"none\"`: no example uses them; `AutocompleteMode` has `List` and `Both`.",
        "Async Search (p-autocomplete-12): the original waits a random 100–600 ms and fails 1% of the time; here the wait is a fixed 350 ms and only the query `will_error` fails, so the scripts can repeat it.",
        "`AutocompleteRow` (grid layout) and `AutocompleteValue`: no example uses them.",
    ]),
];
