//! Os exemplos de ler uma resposta e um diff: selecionar, abrir um link, procurar e
//! comentar uma linha.

use std::ops::Range;

use coss_gpui::kit::{
    AnyElement, App, IntoElement, ParentElement as _, SharedString, Styled as _, Window, div,
    prelude::FluentBuilder as _, px,
};
use coss_gpui::{
    ActiveTheme as _, Button, ButtonSize, ButtonVariant, CodeDiff, ContextMenu, DiffLine, IconName,
    MenuItem, StreamingText, TextLinkStyle, TextSelection, Textarea,
};

use crate::pages::util::{col, row};

const ANSWER: [&str; 3] = [
    "The build fails because the lock file is behind the manifest. The new version is in Cargo.toml, but nobody updated the lock.",
    "Run the install again and commit the two files together. The change is explained in docs/releasing.md, next to the checklist.",
    "After that, the job in ci.yml passes. If it does not, the cache of the runner is the next suspect.",
];

/// A letra de uma resposta.
fn prose(this: coss_gpui::kit::Div) -> coss_gpui::kit::Div {
    this.w_full().text_size(px(14.)).line_height(px(22.))
}

fn answer() -> impl Iterator<Item = (usize, &'static str)> {
    ANSWER.into_iter().enumerate()
}

/// Os arquivos citados num parágrafo.
fn files(text: &str) -> Vec<Range<usize>> {
    ["Cargo.toml", "docs/releasing.md", "ci.yml"]
        .iter()
        .filter_map(|name| text.find(name).map(|at| at..at + name.len()))
        .collect()
}

pub(super) fn selection(window: &mut Window, cx: &mut App) -> AnyElement {
    let selection = TextSelection::new("reading-selection", window, cx);
    let quote = window.use_keyed_state("reading-quote", cx, |_, _| None::<SharedString>);
    let chosen = selection.text(cx);
    let (keep, muted) = (selection.clone(), cx.theme().muted_foreground);
    let quoted = quote.read(cx).clone();
    col(12.)
        .w_full()
        .child(selection.area().w_full().child(
            prose(div().flex().flex_col().gap(px(12.))).children(answer().map(|(ix, text)| {
                StreamingText::new(("reading-selection-text", ix), text)
                    .links(files(text), |_, _, _, _| {})
                    .selectable(&selection, ix as i64)
            })),
        ))
        .child(
            keep.keep(
                row(8.).child(
                    Button::new("reading-quote-button")
                        .size(ButtonSize::Sm)
                        .variant(ButtonVariant::Outline)
                        .icon(IconName::Reply)
                        .label("Quote")
                        .disabled(chosen.is_none())
                        .on_click(move |_, _, cx| {
                            let text = chosen.clone();
                            quote.update(cx, |quote, cx| {
                                *quote = text;
                                cx.notify();
                            });
                            selection.clear(cx);
                        }),
                ),
            ),
        )
        .children(quoted.map(|quoted| {
            prose(div())
                .text_color(muted)
                .child(StreamingText::new("reading-quoted", quoted))
        }))
        .into_any_element()
}

pub(super) fn links(window: &mut Window, cx: &mut App) -> AnyElement {
    let target = window.use_keyed_state("reading-link", cx, |_, _| None::<SharedString>);
    let name = target.read(cx).clone();
    let known = name.is_some();
    let texts = col(12.).w_full().children(answer().map(|(ix, text)| {
        let ranges = files(text);
        let names: Vec<SharedString> = ranges.iter().map(|at| text[at.clone()].into()).collect();
        let (tips, target) = (names.clone(), target.clone());
        StreamingText::new(("reading-link-text", ix), text)
            .links(ranges, |_, _, _, _| {})
            .link_style(|_| TextLinkStyle::Underline)
            .link_tooltip(move |link| Some(format!("~/project/{}", tips[link]).into()))
            .on_context_menu(move |link, _, cx| {
                // Só o parágrafo com o trecho sabe qual é; os outros dizem `None` antes.
                let name = link.map(|link| names[link].clone());
                target.update(cx, |target, cx| {
                    *target = name;
                    cx.notify();
                });
            })
    }));
    ContextMenu::new("reading-link-menu", prose(texts))
        .item(
            MenuItem::new("Open")
                .icon(IconName::ExternalLink)
                .disabled(!known),
        )
        .item(
            MenuItem::new("Copy path")
                .icon(IconName::Copy)
                .disabled(!known),
        )
        .into_any_element()
}

pub(super) fn search(window: &mut Window, cx: &mut App) -> AnyElement {
    const WORD: &str = "the";
    let current = window.use_keyed_state("reading-search", cx, |_, _| 0usize);
    let found: Vec<Vec<Range<usize>>> = ANSWER
        .iter()
        .map(|text| {
            let found = text.match_indices(WORD);
            found.map(|(at, word)| at..at + word.len()).collect()
        })
        .collect();
    let total: usize = found.iter().map(Vec::len).sum();
    let now = *current.read(cx) % total;
    let step = |id: &'static str, icon, label: &'static str, by: usize| {
        let current = current.clone();
        Button::new(id)
            .size(ButtonSize::IconSm)
            .variant(ButtonVariant::Outline)
            .icon(icon)
            .accessibility_label(label)
            .on_click(move |_, _, cx| {
                current.update(cx, |current, cx| {
                    *current = (now + by) % total;
                    cx.notify();
                })
            })
    };
    let bar = row(8.)
        .items_center()
        .text_size(px(14.))
        .child(format!("“{WORD}”: {} of {total}", now + 1))
        .child(step(
            "reading-previous",
            IconName::ChevronUp,
            "Previous",
            total - 1,
        ))
        .child(step("reading-next", IconName::ChevronDown, "Next", 1));
    let mut before = 0;
    let texts = answer().zip(found).map(|((ix, text), found)| {
        let here = now.checked_sub(before).filter(|at| *at < found.len());
        before += found.len();
        StreamingText::new(("reading-search-text", ix), text)
            .links(files(text), |_, _, _, _| {})
            .matches(found, here)
    });
    col(12.)
        .w_full()
        .child(bar)
        .child(prose(col(12.).w_full()).children(texts.collect::<Vec<_>>()))
        .into_any_element()
}

/// Os comentários do diff: a linha, e o texto de quem já escreveu.
#[derive(Default)]
struct Review {
    writing: Option<DiffLine>,
    done: Vec<(DiffLine, SharedString)>,
}

pub(super) fn comments(window: &mut Window, cx: &mut App) -> AnyElement {
    let review = window.use_keyed_state("reading-review", cx, |_, _| Review {
        writing: Some(DiffLine::new(2)),
        done: vec![(DiffLine::old(4), "Was anything still using this?".into())],
    });
    let field = window.use_keyed_state("reading-review-field", cx, |window, cx| {
        coss_gpui::textarea_state(window, cx).placeholder("Leave a comment")
    });
    let theme = *cx.theme();
    let (writing, done) = {
        let review = review.read(cx);
        (review.writing, review.done.clone())
    };
    let start = review.clone();
    let close = |save: bool| {
        let (review, field) = (review.clone(), field.clone());
        move |_: &coss_gpui::kit::ClickEvent, window: &mut Window, cx: &mut App| {
            let text: SharedString = field.read(cx).value();
            field.update(cx, |field, cx| field.set_value("", window, cx));
            review.update(cx, |review, cx| {
                let at = review.writing.take();
                if let Some(at) = at.filter(|_| save && !text.trim().is_empty()) {
                    review.done.push((at, text));
                }
                cx.notify();
            })
        }
    };
    let mut diff = CodeDiff::new("reading-comments", BEFORE, AFTER)
        .title("src/retry.rs")
        .on_comment(move |at, _, cx| {
            start.update(cx, |review, cx| {
                review.writing = Some(at);
                cx.notify();
            })
        });
    for (at, text) in done {
        diff = diff.note(
            at,
            row(8.)
                .text_color(theme.muted_foreground)
                .child(
                    div()
                        .font_weight(coss_gpui::kit::FontWeight::MEDIUM)
                        .child("You"),
                )
                .child(div().flex_1().min_w_0().child(text)),
        );
    }
    diff.when_some(writing, |this, at| {
        this.note(
            at,
            col(8.).w_full().child(Textarea::new(&field)).child(
                row(8.)
                    .justify_end()
                    .child(
                        Button::new("reading-comment-cancel")
                            .size(ButtonSize::Sm)
                            .variant(ButtonVariant::Ghost)
                            .label("Cancel")
                            .on_click(close(false)),
                    )
                    .child(
                        Button::new("reading-comment-save")
                            .size(ButtonSize::Sm)
                            .label("Comment")
                            .on_click(close(true)),
                    ),
            ),
        )
    })
    .into_any_element()
}

const BEFORE: &str = "pub fn retry(times: usize) -> Policy {\n    let wait = Duration::from_secs(1);\n    Policy::new(times, wait)\n        .jitter(false)\n        .build()\n}\n";
const AFTER: &str = "pub fn retry(times: usize) -> Policy {\n    let wait = Duration::from_millis(250);\n    Policy::new(times, wait)\n        .build()\n}\n";
