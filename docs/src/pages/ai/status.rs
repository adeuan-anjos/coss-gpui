//! Páginas Status Spinner, Matrix Loader, Shimmer, Thinking States e
//! Streaming Text.

use std::time::Duration;

use coss_gpui::kit::{
    AnyElement, App, IntoElement, ParentElement as _, Styled as _, Window, div, px,
};
use coss_gpui::{
    ActiveTheme as _, AgentStatus, MatrixLoader, MatrixPattern, Shimmer, StatusSpinner,
    StreamingText, TextBlock, ThinkingIndicator, ThinkingStates,
};

use super::{Replay, named};
use crate::page::{Block, Preview};
use crate::pages::util::{col, row};

// ------------------------------------------------------------ Status Spinner

/// Gira, termina, espera e recomeça.
fn cycling(id: &'static str, end: AgentStatus, window: &mut Window, cx: &mut App) -> AgentStatus {
    let started = *window
        .use_keyed_state(id, cx, |_, _| coss_gpui::clock::instant())
        .read(cx);
    window.request_animation_frame();
    let ms = coss_gpui::clock::since(started).as_millis() % 4200;
    if ms < 2200 { AgentStatus::Running } else { end }
}

fn spinner_hero(window: &mut Window, cx: &mut App) -> AnyElement {
    let ok = cycling("status-hero-ok", AgentStatus::Complete, window, cx);
    let bad = cycling("status-hero-bad", AgentStatus::Error, window, cx);
    row(40.)
        .child(StatusSpinner::new("status-ok", ok).size(40.))
        .child(StatusSpinner::new("status-bad", bad).size(40.))
        .into_any_element()
}

fn spinner_states(cx: &App) -> AnyElement {
    let one = |status, name| {
        named(
            StatusSpinner::new(name, status)
                .size(24.)
                .accessibility_label(name),
            name,
            cx,
        )
    };
    row(40.)
        .child(one(AgentStatus::Pending, "Pending"))
        .child(one(AgentStatus::Running, "Running"))
        .child(one(AgentStatus::Complete, "Complete"))
        .child(one(AgentStatus::Error, "Error"))
        .into_any_element()
}

fn spinner_sizes(window: &mut Window, cx: &mut App) -> AnyElement {
    let status = cycling("status-sizes", AgentStatus::Complete, window, cx);
    row(24.)
        .children(
            [14., 16., 20., 24., 32., 48.]
                .map(|size| StatusSpinner::new(("status-size", size as usize), status).size(size)),
        )
        .into_any_element()
}

pub const SPINNER: &[Block] = &[
    Block::Title {
        title: "Status Spinner",
        description: "A spinner that closes into a check, or a cross, when the work ends.",
    },
    Block::Preview(Preview {
        id: "status-spinner",
        width: None,
        code: r#"StatusSpinner::new("job", if done { AgentStatus::Complete } else { AgentStatus::Running })
    .size(40.)"#,
        render: |_, window, cx| spinner_hero(window, cx),
    }),
    Block::Text(
        "Not part of coss ui: a coss-gpui extension. It draws the same Lucide icons as Spinner (`loader-circle`) and the rest of the library (`circle-check`, `circle-x`), as one shape that moves from one to the other.",
    ),
    Block::H2("Usage"),
    Block::Code("use coss_gpui::{AgentStatus, StatusSpinner};"),
    Block::Code(r#"StatusSpinner::new("job", AgentStatus::Running)"#),
    Block::Bullets(&[
        "Keep the same id while the status changes: the id is what ties the spinner to its check.",
        "The arc keeps turning while it closes (280 ms), and the mark is drawn over the end of it (240 ms).",
        "It animates only on a change. A list that opens with finished steps shows them finished.",
        "With reduced motion it goes from one icon to the other at once.",
    ]),
    Block::H2("Examples"),
    Block::H3("States"),
    Block::Preview(Preview {
        id: "status-spinner-states",
        width: None,
        code: r#"StatusSpinner::new("pending", AgentStatus::Pending)
StatusSpinner::new("running", AgentStatus::Running)
StatusSpinner::new("complete", AgentStatus::Complete)
StatusSpinner::new("error", AgentStatus::Error)"#,
        render: |_, _, cx| spinner_states(cx),
    }),
    Block::H3("Sizes"),
    Block::Preview(Preview {
        id: "status-spinner-sizes",
        width: None,
        code: r#"StatusSpinner::new("job", status).size(48.)"#,
        render: |_, window, cx| spinner_sizes(window, cx),
    }),
    Block::H2("API Reference"),
    Block::Table {
        head: &["Method", "Type", "Default", "Description"],
        rows: &[
            &["size", "f32", "16", "Side in px"],
            &["color", "Hsla", "text color", "Color while it turns"],
            &[
                "toned",
                "bool",
                "true",
                "Ends in green or red; off, it keeps its color",
            ],
            &[
                "accessibility_label",
                "impl Into<SharedString>",
                "-",
                "Name for a screen reader; without it the drawing is decorative",
            ],
        ],
    },
];

// ------------------------------------------------------------- Matrix Loader

const PATTERNS: [(MatrixPattern, &str); 7] = [
    (MatrixPattern::Wave, "Wave"),
    (MatrixPattern::Ripple, "Ripple"),
    (MatrixPattern::Orbit, "Orbit"),
    (MatrixPattern::Rain, "Rain"),
    (MatrixPattern::Scan, "Scan"),
    (MatrixPattern::Bars, "Bars"),
    (MatrixPattern::Snake, "Snake"),
];

fn matrix_hero(cx: &App) -> AnyElement {
    row(36.)
        .flex_wrap()
        .justify_center()
        .px(px(24.))
        .children(
            PATTERNS.map(|(pattern, name)| {
                named(MatrixLoader::new().pattern(pattern).size(40.), name, cx)
            }),
        )
        .into_any_element()
}

fn matrix_sizes() -> AnyElement {
    row(28.)
        .child(MatrixLoader::new().size(16.).grid(4))
        .child(MatrixLoader::new().size(20.))
        .child(MatrixLoader::new().size(32.).grid(6))
        .child(MatrixLoader::new().size(56.).grid(8))
        .into_any_element()
}

fn matrix_square(cx: &App) -> AnyElement {
    let theme = *cx.theme();
    row(32.)
        .child(
            MatrixLoader::new()
                .pattern(MatrixPattern::Ripple)
                .size(48.)
                .grid(7)
                .square(true),
        )
        .child(
            MatrixLoader::new()
                .pattern(MatrixPattern::Bars)
                .size(48.)
                .grid(7)
                .square(true)
                .color(theme.info),
        )
        .child(
            MatrixLoader::new()
                .pattern(MatrixPattern::Orbit)
                .size(48.)
                .grid(7)
                .square(true)
                .color(theme.success),
        )
        .into_any_element()
}

/// Um tabuleiro que se alterna.
fn checker(x: usize, y: usize, _: usize, t: f32) -> f32 {
    let wave = 0.5 + 0.5 * (t * std::f32::consts::TAU).cos();
    if (x + y).is_multiple_of(2) {
        wave
    } else {
        1. - wave
    }
}

pub const MATRIX: &[Block] = &[
    Block::Title {
        title: "Matrix Loader",
        description: "A grid of dots that light up in patterns, for a wait with nothing to show yet.",
    },
    Block::Preview(Preview {
        id: "matrix-loader",
        width: None,
        code: r#"MatrixLoader::new().pattern(MatrixPattern::Wave).size(40.)"#,
        render: |_, _, cx| matrix_hero(cx),
    }),
    Block::Text(
        "Not part of coss ui: a coss-gpui extension. It takes the color of the text around it, like an icon.",
    ),
    Block::H2("Usage"),
    Block::Code("use coss_gpui::{MatrixLoader, MatrixPattern};"),
    Block::Code("MatrixLoader::new().pattern(MatrixPattern::Orbit)"),
    Block::Bullets(&[
        "The end of each cycle meets its start, so the loop has no jump.",
        "The dots sit on whole screen pixels: they stay the same size and the same distance apart at 125% and 150%.",
        "Every loader on the screen shares one clock. With reduced motion the dots rest at one even tone.",
    ]),
    Block::H2("Examples"),
    Block::H3("Sizes"),
    Block::Preview(Preview {
        id: "matrix-sizes",
        width: None,
        code: r#"MatrixLoader::new().size(16.).grid(4)
MatrixLoader::new().size(20.)
MatrixLoader::new().size(32.).grid(6)
MatrixLoader::new().size(56.).grid(8)"#,
        render: |_, _, _| matrix_sizes(),
    }),
    Block::H3("Square dots and color"),
    Block::Preview(Preview {
        id: "matrix-square",
        width: None,
        code: r#"MatrixLoader::new()
    .pattern(MatrixPattern::Bars)
    .size(48.)
    .grid(7)
    .square(true)
    .color(theme.info)"#,
        render: |_, _, cx| matrix_square(cx),
    }),
    Block::H3("Your own pattern"),
    Block::Text(
        "`MatrixPattern::Custom` takes a function: column, row, dots per side and the point of the cycle (0 to 1) give the light of the dot (0 to 1).",
    ),
    Block::Preview(Preview {
        id: "matrix-custom",
        width: None,
        code: r#"fn checker(x: usize, y: usize, _: usize, t: f32) -> f32 {
    let wave = 0.5 + 0.5 * (t * TAU).cos();
    if (x + y) % 2 == 0 { wave } else { 1. - wave }
}

MatrixLoader::new().pattern(MatrixPattern::Custom(checker)).size(40.)"#,
        render: |_, _, _| {
            MatrixLoader::new()
                .pattern(MatrixPattern::Custom(checker))
                .size(40.)
                .into_any_element()
        },
    }),
    Block::H2("API Reference"),
    Block::Table {
        head: &["Method", "Type", "Default", "Description"],
        rows: &[
            &[
                "pattern",
                "MatrixPattern",
                "Wave",
                "Wave, Ripple, Orbit, Rain, Scan, Bars, Snake or Custom",
            ],
            &["size", "f32", "20", "Side in px"],
            &["grid", "usize", "5", "Dots per side, from 2 to 16"],
            &["color", "Hsla", "text color", "Color of the dots"],
            &[
                "duration",
                "Duration",
                "of the pattern",
                "Time of one cycle",
            ],
            &["square", "bool", "false", "Square dots"],
        ],
    },
];

// ------------------------------------------------------------------- Shimmer

pub const SHIMMER: &[Block] = &[
    Block::Title {
        title: "Shimmer",
        description: "A light that runs through a text while the agent works.",
    },
    Block::Preview(Preview {
        id: "shimmer",
        width: None,
        code: r#"Shimmer::new("Reading the project…")"#,
        render: |_, _, _| {
            div()
                .text_size(px(16.))
                .line_height(px(24.))
                .child(Shimmer::new("Reading the project…"))
                .into_any_element()
        },
    }),
    Block::Text(
        "Not part of coss ui: a coss-gpui extension. Only the color of the letters changes.",
    ),
    Block::H2("Usage"),
    Block::Code("use coss_gpui::Shimmer;"),
    Block::Code(r#"Shimmer::new("Thinking")"#),
    Block::Bullets(&[
        "The band goes from `--muted-foreground` to `--foreground`, never to the background: every letter can be read all the time.",
        "Font, size and line height come from the element around it.",
        "`active(false)` is the same text at rest, in the same place.",
    ]),
    Block::H2("Examples"),
    Block::H3("Speed and width"),
    Block::Preview(Preview {
        id: "shimmer-speed",
        width: None,
        code: r#"Shimmer::new("Slow and wide").duration(Duration::from_secs(4)).spread(12.)
Shimmer::new("Quick and narrow").duration(Duration::from_millis(1000)).spread(3.)"#,
        render: |_, _, _| {
            col(16.)
                .items_center()
                .child(
                    Shimmer::new("Slow and wide, over a longer sentence")
                        .duration(Duration::from_secs(4))
                        .spread(12.),
                )
                .child(
                    Shimmer::new("Quick and narrow, over a longer sentence")
                        .duration(Duration::from_millis(1000))
                        .spread(3.),
                )
                .into_any_element()
        },
    }),
    Block::H3("Another color"),
    Block::Preview(Preview {
        id: "shimmer-color",
        width: None,
        code: r#"Shimmer::new("Generating an image").highlight(theme.info)"#,
        render: |_, _, cx| {
            Shimmer::new("Generating an image")
                .highlight(cx.theme().info)
                .into_any_element()
        },
    }),
    Block::H2("API Reference"),
    Block::Table {
        head: &["Method", "Type", "Default", "Description"],
        rows: &[
            &["active", "bool", "true", "Off, the plain text"],
            &["duration", "Duration", "2 s", "Time of one pass"],
            &[
                "spread",
                "f32",
                "7",
                "Half the width of the band, in letters",
            ],
            &["color", "Hsla", "--muted-foreground", "Color at rest"],
            &["highlight", "Hsla", "--foreground", "Color of the band"],
        ],
    },
];

// ----------------------------------------------------------- Thinking States

fn thinking_hero(window: &mut Window, cx: &mut App) -> AnyElement {
    let replay = Replay::new("thinking-hero", Duration::from_millis(9000), window, cx);
    let state = match replay.at.as_millis() {
        0..2000 => "Thinking",
        2000..4200 => "Reading 12 files",
        4200..6400 => "Searching the documentation",
        _ => "Writing the answer",
    };
    let done = replay.after(8400);
    replay.frame(
        260.,
        ThinkingStates::new("thinking-hero-line")
            .state(state)
            .done(done),
    )
}

pub const THINKING: &[Block] = &[
    Block::Title {
        title: "Thinking States",
        description: "What the agent is doing now, in one living line.",
    },
    Block::Preview(Preview {
        id: "thinking-states",
        width: None,
        code: r#"ThinkingStates::new("status")
    .state(agent.current_step())
    .done(agent.is_done())"#,
        render: |_, window, cx| thinking_hero(window, cx),
    }),
    Block::Text(
        "Not part of coss ui: a coss-gpui extension, made of Status Spinner (or Matrix Loader) and Shimmer.",
    ),
    Block::H2("Usage"),
    Block::Code("use coss_gpui::{ThinkingIndicator, ThinkingStates};"),
    Block::Code(r#"ThinkingStates::new("status").state("Reading files")"#),
    Block::Bullets(&[
        "`state` is for an app that knows what the agent is doing. `states` takes turns through a list, for one that does not.",
        "When the state changes, the old text leaves upwards while the new one comes from below, and the width follows: the time beside it slides instead of jumping.",
        "`done(true)` closes the spinner into a check and tells how long it took. The clock starts when the line appears.",
        "A screen reader hears each state, but not the seconds.",
    ]),
    Block::H2("Examples"),
    Block::H3("A list of states"),
    Block::Preview(Preview {
        id: "thinking-list",
        width: Some(260.),
        code: r#"ThinkingStates::new("status")
    .states(["Thinking", "Considering the options", "Checking the details"])
    .elapsed(false)"#,
        render: |_, _, _| {
            ThinkingStates::new("thinking-list-line")
                .states([
                    "Thinking",
                    "Considering the options",
                    "Checking the details",
                ])
                .elapsed(false)
                .into_any_element()
        },
    }),
    Block::H3("With a matrix"),
    Block::Preview(Preview {
        id: "thinking-matrix",
        width: Some(260.),
        code: r#"ThinkingStates::new("status")
    .state("Looking for a pattern")
    .indicator(ThinkingIndicator::Matrix(MatrixPattern::Orbit))"#,
        render: |_, _, _| {
            col(16.)
                .child(
                    ThinkingStates::new("thinking-matrix-orbit")
                        .state("Looking for a pattern")
                        .indicator(ThinkingIndicator::Matrix(MatrixPattern::Orbit)),
                )
                .child(
                    ThinkingStates::new("thinking-matrix-rain")
                        .state("Downloading the model")
                        .indicator(ThinkingIndicator::Matrix(MatrixPattern::Rain)),
                )
                .child(
                    ThinkingStates::new("thinking-matrix-bars")
                        .state("Listening")
                        .indicator(ThinkingIndicator::Matrix(MatrixPattern::Bars)),
                )
                .into_any_element()
        },
    }),
    Block::H2("API Reference"),
    Block::Table {
        head: &["Method", "Type", "Default", "Description"],
        rows: &[
            &[
                "state",
                "impl Into<SharedString>",
                "\"Thinking\"",
                "The state of now",
            ],
            &["states", "impl IntoIterator", "-", "States that take turns"],
            &[
                "interval",
                "Duration",
                "2.6 s",
                "How long each one of the list stays",
            ],
            &[
                "indicator",
                "ThinkingIndicator",
                "Spinner",
                "Spinner, Matrix(pattern) or None",
            ],
            &["elapsed", "bool", "true", "Shows the time while it works"],
            &["done", "bool", "false", "The work ended"],
            &[
                "done_label",
                "impl Into<SharedString>",
                "\"Thought for …\"",
                "The text of the end",
            ],
        ],
    },
];

// ------------------------------------------------------------ Streaming Text

const ANSWER: &str = "Frozen installs fail when the lockfile and the manifest disagree. The last commit raised a version in the manifest and left the lockfile behind.\n\nRun the install once on your machine, commit the new lockfile and push again. The pipeline will then find the two files in agreement, and the step that failed will pass.";

fn streaming_hero(window: &mut Window, cx: &mut App) -> AnyElement {
    let replay = Replay::new("streaming-hero", Duration::from_millis(7000), window, cx);
    let text = replay.chunks(ANSWER, 500, 260);
    let streaming = text.len() < ANSWER.len();
    replay.frame(
        440.,
        div()
            .min_h(px(168.))
            .text_size(px(14.))
            .line_height(px(24.))
            .child(
                StreamingText::new("streaming-hero-text", text)
                    .streaming(streaming)
                    .caret(true),
            ),
    )
}

fn streaming_compare(window: &mut Window, cx: &mut App) -> AnyElement {
    let replay = Replay::new("streaming-compare", Duration::from_millis(7000), window, cx);
    let text = replay.chunks(ANSWER, 500, 260);
    let streaming = text.len() < ANSWER.len();
    let muted = cx.theme().muted_foreground;
    let column = |name: &'static str, element: AnyElement| {
        div()
            .flex()
            .flex_col()
            .flex_1()
            .min_w_0()
            .gap(px(8.))
            .child(div().text_size(px(12.)).text_color(muted).child(name))
            .child(element)
    };
    replay.frame(
        600.,
        div()
            .flex()
            .gap(px(32.))
            .min_h(px(260.))
            .text_size(px(14.))
            .line_height(px(22.))
            .child(column(
                "As it arrives",
                div().w_full().child(text.clone()).into_any_element(),
            ))
            .child(column(
                "Paced",
                StreamingText::new("streaming-compare-text", text)
                    .streaming(streaming)
                    .into_any_element(),
            )),
    )
}

const REVIEW: &str = "What broke the build\nThe lockfile is behind the manifest. The version went up in Cargo.toml:14, and nobody ran the install again, so ci.yml:31 stops at the first check.\n\nHow to fix it\nRun the install once on your machine. It writes Cargo.lock again, with the version from the manifest.\nCommit the two files together.\nPush, and look at ci.yml:31: it now finds them in agreement.\n\nBefore you push\nThe tests in tests/install.rs:8 cover this case.\nThey need the network.";
const REVIEW_FILES: &[&str] = &[
    "Cargo.toml:14",
    "ci.yml:31",
    "Cargo.lock",
    "ci.yml:31",
    "tests/install.rs:8",
];

/// O que o app faria: acha no texto que chegou os trechos que conhece. Um que está
/// chegando vai até o fim do texto.
fn review_links(text: &str) -> Vec<std::ops::Range<usize>> {
    let mut from = 0;
    REVIEW_FILES
        .iter()
        .map_while(|name| {
            let start = from + REVIEW[from..].find(name)?;
            from = start + name.len();
            (start < text.len()).then(|| start..from.min(text.len()))
        })
        .collect()
}

fn streaming_marks(window: &mut Window, cx: &mut App) -> AnyElement {
    let open = window.use_keyed_state("streaming-marks-open", cx, |_, _| None::<usize>);
    let replay = Replay::new("streaming-marks", Duration::from_millis(9000), window, cx);
    let text = replay.chunks(REVIEW, 500, 180);
    let streaming = text.len() < REVIEW.len();
    let line = |start: &str| REVIEW.find(start).unwrap_or(REVIEW.len());
    let blocks = [
        (0, TextBlock::Heading(2)),
        (line("How to fix"), TextBlock::Heading(2)),
        (line("Run the install"), TextBlock::number(1)),
        (line("Commit the two"), TextBlock::number(2)),
        (line("Push, and"), TextBlock::number(3)),
        (line("Before you"), TextBlock::Heading(2)),
        (line("The tests in"), TextBlock::bullet()),
        (line("They need"), TextBlock::bullet()),
    ];
    let bold = |part: &str| line(part)..line(part) + part.len();
    let active = *open.read(cx);
    replay.frame(
        440.,
        div()
            .min_h(px(320.))
            .text_size(px(14.))
            .line_height(px(22.))
            .child(
                StreamingText::new("streaming-marks-text", text.clone())
                    .streaming(streaming)
                    .links(review_links(&text), move |link, _, _, cx| {
                        open.update(cx, |open, cx| {
                            *open = Some(link);
                            cx.notify();
                        })
                    })
                    .active_link(active)
                    .strong(["behind the manifest", "together"].map(bold))
                    .blocks(blocks),
            ),
    )
}

pub const STREAMING: &[Block] = &[
    Block::Title {
        title: "Streaming Text",
        description: "The model's answer arriving, word by word.",
    },
    Block::Preview(Preview {
        id: "streaming-text",
        width: None,
        code: r#"StreamingText::new("answer", message.text())
    .streaming(message.is_streaming())
    .caret(true)"#,
        render: |_, window, cx| streaming_hero(window, cx),
    }),
    Block::Text(
        "Not part of coss ui: a coss-gpui extension. Font, size and color come from the element around it.",
    ),
    Block::H2("Usage"),
    Block::Code("use coss_gpui::StreamingText;"),
    Block::Code(r#"StreamingText::new("answer", text_so_far).streaming(true)"#),
    Block::Bullets(&[
        "Give it everything that has arrived so far, on every frame. It finds out what is new.",
        "Models send blocks of uneven size. The words leave at an even pace that speeds up with the queue, so the text stays a fraction of a second behind.",
        "Only whole words leave, so none starts on one line and jumps to the next. Chinese and Japanese go letter by letter.",
        "A text that is born finished appears whole, without motion: opening an old conversation does not type it again.",
        "A screen reader gets the whole text that has arrived. With reduced motion, so does everyone.",
    ]),
    Block::H2("Examples"),
    Block::H3("Pace"),
    Block::Text("The same blocks, as they arrive and paced."),
    Block::Preview(Preview {
        id: "streaming-compare",
        width: None,
        code: r#"StreamingText::new("answer", text).streaming(true).paced(true)"#,
        render: |_, window, cx| streaming_compare(window, cx),
    }),
    Block::H3("Links, bold and lists"),
    Block::Text(
        "The app finds the parts of the text; the component draws them. A link is a Badge in the middle of the sentence: it comes in whole, with the punctuation next to it, and the line never breaks inside it.",
    ),
    Block::Preview(Preview {
        id: "streaming-marks",
        width: None,
        code: r#"StreamingText::new("answer", text)
    .streaming(true)
    .links(files.ranges(), |file, _, window, cx| open(file, window, cx))
    .active_link(opened)
    .strong([behind])
    .blocks([
        (0, TextBlock::Heading(2)),
        (how, TextBlock::Heading(2)),
        (run, TextBlock::number(1)),
        (commit, TextBlock::number(2)),
    ])"#,
        render: |_, window, cx| streaming_marks(window, cx),
    }),
    Block::Bullets(&[
        "Ranges are in bytes of the text you give. While a link is still arriving, make its range reach the end of the text: it waits for the rest.",
        "Call links from the start in a text that may have some, even with none yet, so that no line breaks differently later.",
        "Each link is a button with a name. Tab follows the order of the text, and Enter or Space press it, also while the text arrives.",
        "The marker of a list item is not part of the text, and the lines below the first align with the text. Links and lists are left to right only.",
    ]),
    Block::H3("Links as text"),
    Block::Text(
        "A link can also be the letters themselves, colored and underlined, and break between two lines. Rest the pointer for the address; the right button says which link is under it.",
    ),
    Block::Preview(Preview {
        id: "streaming-links",
        width: Some(480.),
        code: r#"ContextMenu::new(
    "menu",
    StreamingText::new("answer", text)
        .links(files.ranges(), |file, _, window, cx| open(file, window, cx))
        .link_style(|_| TextLinkStyle::Underline)
        .link_tooltip(|file| Some(paths[file].clone()))
        .on_context_menu(|file, _, cx| remember(file, cx)),
)
.item(MenuItem::new("Open"))"#,
        render: |_, window, cx| super::reading::links(window, cx),
    }),
    Block::H3("Selection across paragraphs"),
    Block::Text(
        "Each paragraph is a text of its own. A TextSelection joins them: drag from one to another, and Ctrl+C copies.",
    ),
    Block::Preview(Preview {
        id: "streaming-selection",
        width: Some(480.),
        code: r#"let selection = TextSelection::new("selection", window, cx);

selection.area().child(conversation); // around all the texts

StreamingText::new(id, text).selectable(&selection, order)

// The app's bar: pressing it keeps the selection.
if let Some(text) = selection.text(cx).filter(|_| !selection.is_selecting(cx)) {
    let at = selection.bounds(cx); // where it is, in the window
    selection.keep(bar(text, at));
}"#,
        render: |_, window, cx| super::reading::selection(window, cx),
    }),
    Block::Bullets(&[
        "The order is the place of the text among the others. It must not change while the conversation grows: an old message that enters above gets a smaller number.",
        "A row that leaves the screen stays selected. In a virtual list, dragging past the edge scrolls.",
        "Copy takes every text that has been on screen. For the ones a selection reaches without showing them, give source to the area.",
    ]),
    Block::H3("Search"),
    Block::Text(
        "The matches get a mark behind the letters, and the current one is stronger. Going from one to the next does not measure or break the text again. Chat Text, Code Block and Terminal have the same method.",
    ),
    Block::Preview(Preview {
        id: "streaming-search",
        width: Some(480.),
        code: r#"StreamingText::new("answer", text).matches(found, Some(current))"#,
        render: |_, window, cx| super::reading::search(window, cx),
    }),
    Block::H2("API Reference"),
    Block::Table {
        head: &["Method", "Type", "Default", "Description"],
        rows: &[
            &["streaming", "bool", "false", "More is coming"],
            &[
                "paced",
                "bool",
                "true",
                "Lets the words out at an even pace",
            ],
            &[
                "caret",
                "bool",
                "false",
                "A dot after the last word while more is coming",
            ],
            &[
                "fade",
                "Duration",
                "320 ms",
                "How long a word takes to appear",
            ],
            &[
                "links",
                "ranges, Fn(usize, …)",
                "-",
                "Parts of the text that are buttons",
            ],
            &[
                "active_link",
                "Option<usize>",
                "None",
                "The link of now, drawn as the default Badge",
            ],
            &[
                "link_style",
                "Fn(usize) -> TextLinkStyle",
                "Badge",
                "How each link is drawn: a Badge, or underlined letters",
            ],
            &[
                "link_tooltip",
                "Fn(usize) -> Option<SharedString>",
                "-",
                "What appears when the pointer rests on a link",
            ],
            &[
                "on_context_menu",
                "Fn(Option<usize>, …)",
                "-",
                "On right press: the link under the pointer, before the menu opens",
            ],
            &[
                "selectable",
                "&TextSelection, i64",
                "-",
                "Joins a selection, at this place among the other texts",
            ],
            &[
                "matches",
                "ranges, Option<usize>",
                "-",
                "Marks what a search found, and which one is current",
            ],
            &["strong", "ranges", "-", "Parts in semibold"],
            &[
                "blocks",
                "(usize, TextBlock)",
                "-",
                "The lines that are a heading or a list item, by the byte they start at",
            ],
        ],
    },
    Block::H2("Not supported"),
    Block::Bullets(&[
        "Markdown: the app reads it and says what is a link, bold, a heading or a list item. Code goes in a Code Block.",
    ]),
];
