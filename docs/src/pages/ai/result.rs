//! Páginas Answer Versions, Code Diff e Artifact.

use std::time::{Duration, Instant};

use coss_gpui::kit::{
    AnyElement, App, Entity, IntoElement, ParentElement as _, SharedString, Styled as _, Window,
    div, prelude::FluentBuilder as _, px,
};
use coss_gpui::{
    ActiveTheme as _, AgentStatus, AnswerVersions, ArtifactCard, ArtifactPanel, ArtifactSplit,
    Button, ButtonSize, ButtonVariant, CodeBlock, CodeDiff, IconName, ScrollArea, StreamingText,
};

use crate::page::{Block, Preview};
use crate::pages::util::col;

const WIDTH: Option<f32> = Some(480.);

// ----------------------------------------------------------- Answer Versions

const ANSWERS: [&str; 3] = [
    "Use a queue. Each job waits its turn, and a slow one does not stop the page.",
    "A queue fits here. The page only adds a job and moves on; a worker picks the jobs up one by one, and tries again when one fails.\n\nStart with a table in the database you already have. Change it when it is not enough.",
    "In one sentence: put the slow work in a queue, and let the page answer at once.",
];

struct Versions {
    current: usize,
    /// Quando cada versão começou a ser escrita.
    started: Vec<Instant>,
}

/// O começo de `text` depois de `ms`, em blocos.
fn arrived(text: &str, ms: u64) -> String {
    text.chars().take((ms / 160 * 19) as usize).collect()
}

fn versions_hero(window: &mut Window, cx: &mut App) -> AnyElement {
    let state = window.use_keyed_state("answer-versions-state", cx, |_, _| Versions {
        current: 0,
        // A primeira já estava escrita.
        started: vec![coss_gpui::clock::instant() - Duration::from_secs(60)],
    });
    let read = state.read(cx);
    let texts: Vec<(SharedString, bool)> = read
        .started
        .iter()
        .enumerate()
        .map(|(ix, started)| {
            let full = ANSWERS[ix % ANSWERS.len()];
            let ms = coss_gpui::clock::since(*started).as_millis() as u64;
            let text = arrived(full, ms);
            let streaming = text.len() < full.len();
            (text.into(), streaming)
        })
        .collect();
    let current = read.current;
    let busy = texts[current].1;
    if busy {
        window.request_animation_frame();
    }
    let copy = texts[current].0.clone();
    let (change, again) = (state.clone(), state.clone());
    AnswerVersions::new(
        "answer-versions-hero",
        texts.len(),
        current,
        move |ix, _, _| {
            let (text, streaming) = texts[ix].clone();
            div()
                .w_full()
                .text_size(px(14.))
                .line_height(px(22.))
                .child(
                    StreamingText::new(("answer-version", ix), text)
                        .streaming(streaming)
                        .caret(true),
                )
        },
    )
    .busy(busy)
    .copy(copy)
    .on_change(move |to, _, cx| {
        change.update(cx, |state, cx| {
            state.current = to;
            cx.notify();
        })
    })
    .on_regenerate(move |_, cx| {
        again.update(cx, |state, cx| {
            state.started.push(coss_gpui::clock::instant());
            state.current = state.started.len() - 1;
            cx.notify();
        })
    })
    .into_any_element()
}

pub const VERSIONS: &[Block] = &[
    Block::Title {
        title: "Answer Versions",
        description: "Generate an answer again without losing the last one, and go back and forth between them.",
    },
    Block::Preview(Preview {
        id: "answer-versions",
        width: WIDTH,
        code: r#"AnswerVersions::new("answer", answers.len(), current, move |ix, _, _| {
    StreamingText::new(("version", ix), answers[ix].text.clone())
        .streaming(answers[ix].streaming)
})
.busy(streaming)
.copy(text)
.on_change(|to, window, cx| { /* … */ })
.on_regenerate(|window, cx| { /* … */ })"#,
        render: |_, window, cx| versions_hero(window, cx),
    }),
    Block::Text(
        "Not part of coss ui: a coss-gpui extension, made of Button and the text you draw inside it.",
    ),
    Block::H2("Usage"),
    Block::Code("use coss_gpui::AnswerVersions;"),
    Block::Bullets(&[
        "You draw a version by its number. During the change the one that leaves is drawn too, so give each version its own id.",
        "The arrows appear from the second version on.",
        "While it writes (`busy`), copying and generating again wait, and the row keeps its place.",
        "It works for your own messages too: each edit is a version.",
    ]),
    Block::H2("API Reference"),
    Block::Table {
        head: &["Method", "Type", "Default", "Description"],
        rows: &[
            &[
                "new",
                "id, count, current, draw",
                "-",
                "`draw` receives the number of the version",
            ],
            &[
                "busy",
                "bool",
                "false",
                "Still writing the one on the screen",
            ],
            &[
                "copy",
                "impl Into<SharedString>",
                "-",
                "Shows the copy button",
            ],
            &[
                "action",
                "impl IntoElement",
                "-",
                "One more button in the row",
            ],
            &["on_change", "Fn(usize, …)", "-", "Go to a version"],
            &[
                "on_regenerate",
                "Fn(&mut Window, &mut App)",
                "-",
                "Shows the button to generate again",
            ],
        ],
    },
];

// ----------------------------------------------------------------- Code Diff

const BEFORE: &str = r#"use std::time::Duration;

/// How long the page waits for the server.
const TIMEOUT: Duration = Duration::from_secs(5);

pub struct Client {
    base: String,
    retries: u32,
}

impl Client {
    pub fn new(base: impl Into<String>) -> Self {
        Self {
            base: base.into(),
            retries: 0,
        }
    }

    pub fn base(&self) -> &str {
        &self.base
    }

    pub fn retries(&self) -> u32 {
        self.retries
    }

    pub async fn get(&self, path: &str) -> Result<Page, Error> {
        let url = format!("{}/{path}", self.base);
        send(&url, TIMEOUT).await
    }
}
"#;

const AFTER: &str = r#"use std::time::Duration;

/// How long the page waits for the server.
const TIMEOUT: Duration = Duration::from_secs(30);

pub struct Client {
    base: String,
    retries: u32,
}

impl Client {
    pub fn new(base: impl Into<String>) -> Self {
        Self {
            base: base.into(),
            retries: 3,
        }
    }

    pub fn base(&self) -> &str {
        &self.base
    }

    pub fn retries(&self) -> u32 {
        self.retries
    }

    pub async fn get(&self, path: &str) -> Result<Page, Error> {
        let url = format!("{}/{path}", self.base);
        let mut last = Error::Offline;
        for _ in 0..=self.retries {
            match send(&url, TIMEOUT).await {
                Ok(page) => return Ok(page),
                Err(error) => last = error,
            }
        }
        Err(last)
    }
}
"#;

fn diff_decide(window: &mut Window, cx: &mut App) -> AnyElement {
    let state = window.use_keyed_state("code-diff-decision", cx, |_, _| None::<bool>);
    let decision = *state.read(cx);
    let (decide, undo) = (state.clone(), state);
    col(12.)
        .w_full()
        .child(
            CodeDiff::new(
                "code-diff-decide",
                "{\n  \"react\": \"19.1.0\",\n  \"vite\": \"7.0.0\"\n}\n",
                "{\n  \"react\": \"19.2.0\",\n  \"vite\": \"7.0.0\",\n  \"zod\": \"4.0.1\"\n}\n",
            )
            .title("package.json")
            .decision(decision)
            .on_decide(move |accepted, _, cx| {
                decide.update(cx, |decision, cx| {
                    *decision = Some(accepted);
                    cx.notify();
                })
            }),
        )
        .when(decision.is_some(), |this| {
            this.child(
                div().child(
                    Button::new("code-diff-undo")
                        .size(ButtonSize::Sm)
                        .variant(ButtonVariant::Outline)
                        .icon(IconName::RotateCcw)
                        .label("Ask again")
                        .on_click(move |_, _, cx| {
                            undo.update(cx, |decision, cx| {
                                *decision = None;
                                cx.notify();
                            })
                        }),
                ),
            )
        })
        .into_any_element()
}

pub const DIFF: &[Block] = &[
    Block::Title {
        title: "Code Diff",
        description: "What the agent changed in a file, line by line.",
    },
    Block::Preview(Preview {
        id: "code-diff",
        width: Some(560.),
        code: r#"CodeDiff::new("client", before, after).title("src/client.rs")"#,
        render: |_, _, _| {
            CodeDiff::new("code-diff-hero", BEFORE, AFTER)
                .title("src/client.rs")
                .into_any_element()
        },
    }),
    Block::Text(
        "Not part of coss ui: a coss-gpui extension, made of the ported Frame background, Scroll Area, Button and Badge.",
    ),
    Block::H2("Usage"),
    Block::Code("use coss_gpui::CodeDiff;"),
    Block::Bullets(&[
        "Give it the two whole texts: it finds the difference by itself, once. A new file has an empty text before.",
        "Lines that did not change are folded. Press the count to open them.",
        "If only the line endings changed, it says so. A line of more than 2,000 letters is shown cut; copy takes all of it.",
        "In a line that was swapped for a similar one, the part that changed is stronger.",
        "Long lines scroll sideways and the numbers stay. Copy takes the text after the change.",
        "Added and removed lines also have a sign, for whoever does not tell the colors apart.",
    ]),
    Block::H2("Examples"),
    Block::H3("Accept or reject"),
    Block::Preview(Preview {
        id: "code-diff-decision-demo",
        width: WIDTH,
        code: r#"CodeDiff::new("manifest", before, after)
    .title("package.json")
    .decision(decision)
    .on_decide(|accepted, window, cx| { /* … */ })"#,
        render: |_, window, cx| diff_decide(window, cx),
    }),
    Block::H3("Comment on a line"),
    Block::Text(
        "Point at a line and press the plus. With the keyboard, Tab reaches it and the up and down arrows take it from line to line. What goes below a line is the app's, with any height.",
    ),
    Block::Preview(Preview {
        id: "code-diff-comments",
        width: WIDTH,
        code: r#"CodeDiff::new("retry", before, after)
    .on_comment(|at, window, cx| start_writing(at, window, cx))
    .note(DiffLine::old(4), comment)
    .note(DiffLine::new(2), field)"#,
        render: |_, window, cx| super::reading::comments(window, cx),
    }),
    Block::H2("API Reference"),
    Block::Table {
        head: &["Method", "Type", "Default", "Description"],
        rows: &[
            &[
                "title",
                "impl Into<SharedString>",
                "Changes",
                "Name of the file",
            ],
            &[
                "title_end",
                "impl IntoElement",
                "-",
                "Something at the end of the title",
            ],
            &[
                "context",
                "usize",
                "3",
                "Unchanged lines around each change",
            ],
            &["max_height", "f32", "320", "Height before it scrolls"],
            &[
                "highlights",
                "before, after",
                "-",
                "Syntax colors, as ranges, from the app",
            ],
            &[
                "decision",
                "Option<bool>",
                "None",
                "What the person decided",
            ],
            &["on_decide", "Fn(bool, …)", "-", "Shows Accept and Reject"],
            &[
                "on_comment",
                "Fn(DiffLine, …)",
                "-",
                "Shows a plus on the line under the pointer",
            ],
            &[
                "note",
                "DiffLine, impl IntoElement",
                "-",
                "Something below a line, which is then never folded",
            ],
        ],
    },
];

// ------------------------------------------------------------------ Artifact

pub(super) const OVERVIEW: &str = "# Project overview\n\nA small shop with a page, a server and a queue.\n\n## The page\n\nIt shows the products and the cart. It never waits for a slow job: it asks the server, and the server answers at once.\n\n## The server\n\nIt checks each order, saves it and puts the slow work in the queue. It has no state of its own, so you can run as many as you need.\n\n## The queue\n\nA worker sends the emails and prepares the invoices. When a job fails it tries again, three times.\n\n## Where to start\n\nRead the order route first. It touches the three parts, and it is short.\n";

/// O documento desenhado. Um leitor de Markdown é do app; aqui, o mínimo.
fn document(text: &str) -> AnyElement {
    div()
        .flex()
        .flex_col()
        .gap(px(12.))
        .p(px(20.))
        .text_size(px(14.))
        .line_height(px(22.))
        .children(text.split("\n\n").map(|part| {
            let part = part.trim();
            let bold = coss_gpui::kit::FontWeight::SEMIBOLD;
            if let Some(title) = part.strip_prefix("## ") {
                div().pt(px(4.)).font_weight(bold).child(title.to_string())
            } else if let Some(title) = part.strip_prefix("# ") {
                div()
                    .text_size(px(20.))
                    .line_height(px(28.))
                    .font_weight(bold)
                    .child(title.to_string())
            } else {
                div().child(part.to_string())
            }
        }))
        .into_any_element()
}

/// O painel do exemplo, também na conversa inteira. `height` é o que sobra para o
/// código.
pub(super) fn overview(
    id: &'static str,
    view: SharedString,
    on_view: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
    on_close: impl Fn(&mut Window, &mut App) + 'static,
    height: f32,
    cx: &App,
) -> ArtifactPanel {
    let theme = *cx.theme();
    let code = view.as_ref() == "code";
    let content = if code {
        div()
            .p(px(8.))
            .child(
                CodeBlock::new((id, 1usize), OVERVIEW)
                    .title("overview.md")
                    .wrap(true)
                    // O cabeçalho do painel (64), o do bloco (36) e os respiros (30).
                    .max_height(height - 130.),
            )
            .into_any_element()
    } else {
        ScrollArea::new((id, 2usize))
            .vertical(true)
            .scroll_fade(true)
            .surface(theme.background)
            .size_full()
            .child(document(OVERVIEW))
            .into_any_element()
    };
    ArtifactPanel::new(id, "Project overview")
        .description("Document")
        .view("preview", "Preview", IconName::Eye)
        .view("code", "Code", IconName::Code)
        .on_view(view, on_view)
        .action(
            Button::new((id, 3usize))
                .size(ButtonSize::IconSm)
                .variant(ButtonVariant::Ghost)
                .icon(IconName::Download)
                .accessibility_label("Download")
                .on_click(|_, _, _| coss_gpui::probe::note("download")),
        )
        .on_close(on_close)
        .child(content)
}

fn artifact_hero(window: &mut Window, cx: &mut App) -> AnyElement {
    const HEIGHT: f32 = 460.;
    let state: Entity<(bool, SharedString)> =
        window.use_keyed_state("artifact-state", cx, |_, _| (false, "preview".into()));
    let (open, view) = state.read(cx).clone();
    let set_open = |open: bool| {
        let state = state.clone();
        move |_: &mut Window, cx: &mut App| {
            state.update(cx, |state, cx| {
                state.0 = open;
                cx.notify();
            })
        }
    };
    let on_view = {
        let state = state.clone();
        move |view: &SharedString, _: &mut Window, cx: &mut App| {
            state.update(cx, |state, cx| {
                state.1 = view.clone();
                cx.notify();
            })
        }
    };
    let conversation = col(16.)
        .w_full()
        .text_size(px(14.))
        .line_height(px(22.))
        .child("I read the whole project and wrote an overview of it. It explains the three parts, how they talk to each other, and where to start.")
        .child(
            ArtifactCard::new("artifact-hero-card", "Project overview")
                .description("Document")
                .open(open)
                .on_click(set_open(!open)),
        );
    let close = set_open(false);
    div()
        .w_full()
        .h(px(HEIGHT))
        .p(px(16.))
        .bg(cx.theme().background)
        .child(
            ArtifactSplit::new("artifact-hero", open, conversation)
                .width(320.)
                .panel(move |_, cx| {
                    overview(
                        "artifact-hero-panel",
                        view,
                        on_view,
                        close,
                        HEIGHT - 32.,
                        cx,
                    )
                }),
        )
        .into_any_element()
}

fn artifact_cards() -> AnyElement {
    col(8.)
        .w_full()
        .child(
            ArtifactCard::new("artifact-writing", "Release notes")
                .description("Writing…")
                .status(AgentStatus::Running),
        )
        .child(ArtifactCard::new("artifact-ready", "Release notes").description("Document"))
        .child(
            ArtifactCard::new("artifact-page", "Landing page")
                .description("Page")
                .icon(IconName::Globe),
        )
        .child(
            ArtifactCard::new("artifact-failed", "Sales by month")
                .description("Could not read the file")
                .status(AgentStatus::Error),
        )
        .into_any_element()
}

pub const ARTIFACT: &[Block] = &[
    Block::Title {
        title: "Artifact",
        description: "What the agent made, next to the conversation: a document, a page, a file.",
    },
    Block::Showcase(Preview {
        id: "artifact",
        width: None,
        code: r#"ArtifactSplit::new("work", open, conversation) // with an ArtifactCard in it
    .width(420.)
    .panel(move |window, cx| {
        ArtifactPanel::new("overview", "Project overview")
            .description("Document")
            .view("preview", "Preview", IconName::Eye)
            .view("code", "Code", IconName::Code)
            .on_view(view, on_view)
            .action(download)
            .on_close(close)
            .child(content)
    })"#,
        render: |_, window, cx| artifact_hero(window, cx),
    }),
    Block::Text(
        "Not part of coss ui: a coss-gpui extension, made of Frame, Item, Segmented Control and Button. Press the card to open it.",
    ),
    Block::H2("Usage"),
    Block::Code("use coss_gpui::{ArtifactCard, ArtifactPanel, ArtifactSplit};"),
    Block::Bullets(&[
        "When it covers the conversation, the conversation leaves the keyboard and the screen reader, and the focus comes back when it closes.",
        "The card stays in the conversation and opens the panel. While it is open, the card is marked.",
        "Artifact Split makes room for the panel. If both do not fit, the panel covers the conversation instead of squeezing it.",
        "The panel is only built while it is on the screen.",
        "To let people drag the divider, put the panel in a Resizable.",
        "Drawing the content is up to your app: Markdown, a page, a table.",
    ]),
    Block::H2("Examples"),
    Block::H3("Cards"),
    Block::Preview(Preview {
        id: "artifact-cards",
        width: Some(400.),
        code: r#"ArtifactCard::new("notes", "Release notes")
    .description("Writing…")
    .status(AgentStatus::Running)"#,
        render: |_, _, _| artifact_cards(),
    }),
    Block::H2("API Reference"),
    Block::H3("ArtifactPanel"),
    Block::Table {
        head: &["Method", "Type", "Default", "Description"],
        rows: &[
            &["description", "impl Into<SharedString>", "-", "What it is"],
            &[
                "view",
                "value, label, icon",
                "-",
                "A way to see it; tabs from the second on",
            ],
            &[
                "on_view",
                "current, Fn(&SharedString, …)",
                "-",
                "The one in use, and the change",
            ],
            &["action", "impl IntoElement", "-", "A button next to close"],
            &[
                "on_close",
                "Fn(&mut Window, &mut App)",
                "-",
                "Shows the close button",
            ],
        ],
    },
    Block::H3("ArtifactSplit"),
    Block::Table {
        head: &["Method", "Type", "Default", "Description"],
        rows: &[
            &[
                "new",
                "id, open, conversation",
                "-",
                "Both take the height of the parent",
            ],
            &["width", "f32", "420", "Width of the panel"],
            &["gap", "f32", "12", "Space between the two"],
            &["panel", "FnOnce(&mut Window, &mut App)", "-", "The panel"],
        ],
    },
    Block::H3("ArtifactCard"),
    Block::Table {
        head: &["Method", "Type", "Default", "Description"],
        rows: &[
            &["description", "impl Into<SharedString>", "-", "What it is"],
            &["icon", "IconName", "FileText", "The icon"],
            &[
                "status",
                "AgentStatus",
                "Complete",
                "Still being made, or failed",
            ],
            &["open", "bool", "false", "Its panel is open"],
            &[
                "on_click",
                "Fn(&mut Window, &mut App)",
                "-",
                "Open or close the panel",
            ],
        ],
    },
];
