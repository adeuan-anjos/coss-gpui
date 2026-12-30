//! Páginas Trace, Reasoning, Chain of Thought, Tool Call, Agent Plan e
//! Subagent.

use std::time::Duration;

use coss_gpui::kit::{AnyElement, App, IntoElement, ParentElement as _, Styled as _, Window, div};
use coss_gpui::{
    AgentPlan, AgentQueue, AgentStatus, AgentTask, Badge, BadgeVariant, ChainOfThought, ChainStep,
    IconName, Reasoning, Subagent, ToolCall, ToolStatus, Trace, TraceCollapsible, TraceLine,
};

use super::Replay;
use crate::page::{Block, Preview};
use crate::pages::util::col;

const WIDTH: Option<f32> = Some(420.);

// --------------------------------------------------------------------- Trace

fn trace_hero() -> AnyElement {
    Trace::new()
        .child(
            TraceCollapsible::new(
                "trace-thought",
                TraceLine::new("trace-thought-line", "Thought for 5 seconds")
                    .status(AgentStatus::Complete),
            )
            .default_open(true)
            .child("The install is frozen, so it stops when the manifest and the lockfile disagree. First, what the last commit changed."),
        )
        .child(
            TraceLine::new("trace-diff", "Compared the last two commits")
                .status(AgentStatus::Complete)
                .description("0.4s"),
        )
        .child(
            TraceLine::new("trace-install", "Failed to install the packages")
                .status(AgentStatus::Error),
        )
        .child(
            TraceLine::new("trace-search", "Searching the documentation")
                .status(AgentStatus::Running)
                .description("3s"),
        )
        .child(TraceLine::new("trace-answer", "Write the answer").status(AgentStatus::Pending))
        .into_any_element()
}

pub const TRACE: &[Block] = &[
    Block::Title {
        title: "Trace",
        description: "What the agent did, one step per line. The base of the other steps.",
    },
    Block::Preview(Preview {
        id: "trace",
        width: WIDTH,
        code: r#"Trace::new()
    .child(TraceCollapsible::new("thought", TraceLine::new("line", "Thought for 5 seconds")
        .status(AgentStatus::Complete))
        .child(reasoning))
    .child(TraceLine::new("search", "Searching the documentation")
        .status(AgentStatus::Running)
        .description("3s"))"#,
        render: |_, _, _| trace_hero(),
    }),
    Block::Text(
        "Not part of coss ui: a coss-gpui extension, made of the ported Collapsible and Separator. Reasoning, Tool Call, Sources, Plan and Subagent are Traces with a job: reach for them first.",
    ),
    Block::H2("Usage"),
    Block::Code("use coss_gpui::{Trace, TraceCollapsible, TraceLine};"),
    Block::Code(r#"TraceLine::new("step", "Read src/main.rs").status(AgentStatus::Complete)"#),
    Block::Bullets(&[
        "A line starts with an `icon` or, without one, with a Status Spinner.",
        "While it runs, the title shimmers. An error turns the line red. What has not started is fainter.",
        "The title is cut with an ellipsis; the description never is.",
        "A `TraceCollapsible` without content is only the line: no arrow and nothing to click.",
        "`Trace::growing(id)` is for a list that grows while the agent works: each new step slides in, and what is below it does not jump. `Appear` does the same for any other block of the conversation.",
        "With dozens of steps, give the content of each one with `lazy`: it is only built while the step is open.",
    ]),
    Block::H2("Examples"),
    Block::H3("Icons and badges"),
    Block::Preview(Preview {
        id: "trace-icons",
        width: WIDTH,
        code: r#"TraceLine::new("read", "Read the settings page")
    .icon(IconName::FileText)
    .end(Badge::new("count").variant(BadgeVariant::Secondary).label("3 files"))"#,
        render: |_, _, _| {
            Trace::new()
                .child(
                    TraceLine::new("trace-icon-read", "Read the settings page")
                        .icon(IconName::FileText)
                        .end(
                            Badge::new("trace-icon-count")
                                .variant(BadgeVariant::Secondary)
                                .label("3 files"),
                        ),
                )
                .child(
                    TraceLine::new("trace-icon-web", "Searched the web").icon(IconName::Globe),
                )
                .child(
                    TraceLine::new(
                        "trace-icon-long",
                        "Edited a file with a name that is much longer than the column that has to hold it",
                    )
                    .icon(IconName::Pencil)
                    .description("12s"),
                )
                .into_any_element()
        },
    }),
    Block::H2("API Reference"),
    Block::H3("TraceLine"),
    Block::Table {
        head: &["Method", "Type", "Default", "Description"],
        rows: &[
            &["icon", "IconName", "-", "In place of the Status Spinner"],
            &[
                "status",
                "AgentStatus",
                "-",
                "Pending, Running, Complete or Error",
            ],
            &[
                "description",
                "impl Into<SharedString>",
                "-",
                "A count or a time",
            ],
            &[
                "end",
                "impl IntoElement",
                "-",
                "An element at the end, like a Badge",
            ],
        ],
    },
    Block::H3("TraceCollapsible"),
    Block::Table {
        head: &["Method", "Type", "Default", "Description"],
        rows: &[
            &["child / children", "impl IntoElement", "-", "What opens"],
            &[
                "lazy",
                "Fn(…) -> impl IntoElement",
                "-",
                "What opens, built only while open",
            ],
            &["default_open", "bool", "false", "Starts open"],
            &["open", "bool", "-", "Controlled"],
            &[
                "on_open_change",
                "Fn(bool, …)",
                "-",
                "Opened or closed by the person",
            ],
            &["flush", "bool", "false", "No indent and no vertical line"],
        ],
    },
];

// ----------------------------------------------------------------- Reasoning

pub(super) const THOUGHT: &str = "The build passes on a laptop and fails in the pipeline, so something differs between the two. The pipeline installs with a frozen lockfile, which stops when the manifest and the lockfile disagree.\n\nThe last commit touched the manifest. If it raised a version and left the lockfile alone, that alone explains the failure. A cache problem would fail in another step, and a network problem would not fail every time.\n\nThe fix is to install once locally, commit the lockfile and push again. It is worth saying why it happened too, so it does not happen again.";

fn reasoning_hero(window: &mut Window, cx: &mut App) -> AnyElement {
    let replay = Replay::new("reasoning-hero", Duration::from_millis(9000), window, cx);
    let text = replay.chunks(THOUGHT, 300, 260);
    let streaming = text.len() < THOUGHT.len();
    replay.frame(
        440.,
        div()
            .min_h(coss_gpui::kit::px(190.))
            .child(Reasoning::new("reasoning-hero-block", text).streaming(streaming)),
    )
}

pub const REASONING: &[Block] = &[
    Block::Title {
        title: "Reasoning",
        description: "What the model thinks, while it thinks.",
    },
    Block::Preview(Preview {
        id: "reasoning",
        width: None,
        code: r#"Reasoning::new("reasoning", message.reasoning())
    .streaming(message.is_reasoning())"#,
        render: |_, window, cx| reasoning_hero(window, cx),
    }),
    Block::Text(
        "Not part of coss ui: a coss-gpui extension, made of Trace, Streaming Text and the ported Scroll Area.",
    ),
    Block::H2("Usage"),
    Block::Code("use coss_gpui::Reasoning;"),
    Block::Code(r#"Reasoning::new("reasoning", text_so_far).streaming(true)"#),
    Block::Bullets(&[
        "It opens by itself when the reasoning starts and closes one second after it ends.",
        "The text runs inside a fixed height (six lines and a half), following the end, so it does not push the conversation. Scroll up and it stays where you left it.",
        "Whoever opens or closes it by hand has the last word: from then on it does not move by itself.",
        "It counts the time while it streams. For a saved conversation, pass `duration`.",
    ]),
    Block::H2("Examples"),
    Block::H3("From a saved conversation"),
    Block::Preview(Preview {
        id: "reasoning-saved",
        width: WIDTH,
        code: r#"Reasoning::new("reasoning", text)
    .duration(Duration::from_secs(12))
    .icon(IconName::Brain)
    .default_open(true)"#,
        render: |_, _, _| {
            Reasoning::new("reasoning-saved-block", THOUGHT)
                .duration(Duration::from_secs(12))
                .icon(IconName::Brain)
                .default_open(true)
                .into_any_element()
        },
    }),
    Block::H2("API Reference"),
    Block::Table {
        head: &["Method", "Type", "Default", "Description"],
        rows: &[
            &["streaming", "bool", "false", "The model is still thinking"],
            &["duration", "Duration", "measured", "How long it took"],
            &[
                "default_open",
                "bool",
                "false",
                "A finished reasoning starts open",
            ],
            &[
                "auto_close",
                "bool",
                "true",
                "Closes one second after the end",
            ],
            &[
                "label",
                "impl Into<SharedString>",
                "\"Thinking\"",
                "The title while it thinks",
            ],
            &["icon", "IconName", "-", "In place of the Status Spinner"],
            &[
                "max_height",
                "f32",
                "143",
                "Height of the text before it scrolls",
            ],
            &[
                "surface",
                "Hsla",
                "--background",
                "The color behind it, for the faded edges",
            ],
        ],
    },
];

// ---------------------------------------------------------- Chain of Thought

fn chain_hero() -> AnyElement {
    ChainOfThought::new("chain-hero")
        .title("Planning the trip")
        .default_open(true)
        .step(
            ChainStep::new("Looked for train times")
                .icon(IconName::Search)
                .results(["bahn.example", "sncf.example", "rail.example"]),
        )
        .step(
            ChainStep::new("Compared the three routes")
                .description(
                    "The one through Basel is 40 minutes longer and has no change at night.",
                )
                .status(AgentStatus::Complete),
        )
        .step(ChainStep::new("Checking the prices").status(AgentStatus::Running))
        .step(ChainStep::new("Write the itinerary").status(AgentStatus::Pending))
        .into_any_element()
}

pub const CHAIN: &[Block] = &[
    Block::Title {
        title: "Chain of Thought",
        description: "A summary that opens into the steps the agent took.",
    },
    Block::Preview(Preview {
        id: "chain-of-thought",
        width: WIDTH,
        code: r#"ChainOfThought::new("chain")
    .title("Planning the trip")
    .step(ChainStep::new("Looked for train times")
        .icon(IconName::Search)
        .results(["bahn.example", "sncf.example"]))
    .step(ChainStep::new("Checking the prices").status(AgentStatus::Running))
    .step(ChainStep::new("Write the itinerary").status(AgentStatus::Pending))"#,
        render: |_, _, _| chain_hero(),
    }),
    Block::Text(
        "Not part of coss ui: a coss-gpui extension, made of Trace and the ported Separator and Badge. Use Reasoning for the model's own words, and this for steps with names.",
    ),
    Block::H2("Usage"),
    Block::Code("use coss_gpui::{ChainOfThought, ChainStep};"),
    Block::Code(r#"ChainOfThought::new("chain").step(ChainStep::new("Read the brief"))"#),
    Block::Bullets(&[
        "The line joins each step to the next one; the last has none.",
        "The title shimmers while any step runs.",
        "A step takes any element with `child`, below its text.",
    ]),
    Block::H2("API Reference"),
    Block::H3("ChainOfThought"),
    Block::Table {
        head: &["Method", "Type", "Default", "Description"],
        rows: &[
            &[
                "title",
                "impl Into<SharedString>",
                "\"Chain of thought\"",
                "The summary",
            ],
            &["icon", "IconName", "Brain", "The icon of the summary"],
            &["default_open", "bool", "false", "Starts open"],
            &["step / steps", "ChainStep", "-", "Adds steps"],
        ],
    },
    Block::H3("ChainStep"),
    Block::Table {
        head: &["Method", "Type", "Default", "Description"],
        rows: &[
            &[
                "description",
                "impl Into<SharedString>",
                "-",
                "A smaller text below",
            ],
            &["icon", "IconName", "-", "In place of the Status Spinner"],
            &[
                "status",
                "AgentStatus",
                "Complete",
                "Pending, Running, Complete or Error",
            ],
            &[
                "results",
                "impl IntoIterator",
                "-",
                "What a search found, as badges",
            ],
            &[
                "child / children",
                "impl IntoElement",
                "-",
                "Any other content",
            ],
        ],
    },
];

// ----------------------------------------------------------------- Tool Call

const INPUT: &str = "{\n  \"path\": \"src/settings.rs\",\n  \"lines\": [1, 80]\n}";
const OUTPUT: &str = "pub struct Settings {\n    pub theme: Theme,\n    pub language: Language,\n}";

fn tool_hero(window: &mut Window, cx: &mut App) -> AnyElement {
    let replay = Replay::new("tool-hero", Duration::from_millis(4000), window, cx);
    let status = match replay.at.as_millis() {
        0..700 => ToolStatus::Pending,
        700..2800 => ToolStatus::Running,
        _ => ToolStatus::Complete,
    };
    let title = match status {
        ToolStatus::Complete => "Read src/settings.rs",
        _ => "Reading src/settings.rs",
    };
    let mut tool = ToolCall::new("tool-hero-call", title)
        .status(status)
        .input(INPUT);
    if status == ToolStatus::Complete {
        tool = tool.output(OUTPUT).duration(Duration::from_secs(2));
    }
    replay.frame(
        420.,
        div()
            .min_h(coss_gpui::kit::px(290.))
            .child(tool.default_open(true)),
    )
}

fn tool_states() -> AnyElement {
    let call =
        |id: &'static str, title: &'static str, status| ToolCall::new(id, title).status(status);
    Trace::new()
        .child(call(
            "tool-state-pending",
            "Preparing the query",
            ToolStatus::Pending,
        ))
        .child(call(
            "tool-state-running",
            "Running the query",
            ToolStatus::Running,
        ))
        .child(call(
            "tool-state-asking",
            "Delete the old table",
            ToolStatus::AwaitingApproval,
        ))
        .child(call("tool-state-done", "Ran the query", ToolStatus::Complete).output("42 rows"))
        .child(call(
            "tool-state-denied",
            "Delete the old table",
            ToolStatus::Denied,
        ))
        .child(
            call(
                "tool-state-error",
                "Failed to run the query",
                ToolStatus::Error,
            )
            .error("column \"emial\" does not exist")
            .default_open(true),
        )
        .into_any_element()
}

fn tool_cards() -> AnyElement {
    col(12.)
        .w_full()
        .child(
            ToolCall::new("tool-card-open", "search_flights")
                .card(true)
                .status(ToolStatus::Complete)
                .duration(Duration::from_secs(3))
                .input("{ \"from\": \"GRU\", \"to\": \"LIS\" }")
                .output("7 flights, from 09:40 to 23:15")
                .default_open(true),
        )
        .child(
            ToolCall::new("tool-card-running", "book_seat")
                .card(true)
                .status(ToolStatus::Running),
        )
        .into_any_element()
}

pub const TOOL: &[Block] = &[
    Block::Title {
        title: "Tool Call",
        description: "A tool the agent called, from the request to the result.",
    },
    Block::Preview(Preview {
        id: "tool-call",
        width: None,
        code: r#"ToolCall::new("read", "Read src/settings.rs")
    .status(ToolStatus::Complete)
    .duration(Duration::from_secs(2))
    .input(input)
    .output(output)"#,
        render: |_, window, cx| tool_hero(window, cx),
    }),
    Block::Text(
        "Not part of coss ui: a coss-gpui extension, made of Trace and Code Block; the card is the ported Frame panel with a Badge.",
    ),
    Block::H2("Usage"),
    Block::Code("use coss_gpui::{ToolCall, ToolStatus};"),
    Block::Code(r#"ToolCall::new("read", "Read src/main.rs").status(ToolStatus::Running)"#),
    Block::Bullets(&[
        "The title is for people: \"Read src/main.rs\", not `read_file`.",
        "A call with nothing to show is only the line.",
        "A result with a drawing of its own (a table, a map) goes in with `child`.",
    ]),
    Block::H2("Examples"),
    Block::H3("States"),
    Block::Preview(Preview {
        id: "tool-states",
        width: WIDTH,
        code: r#"ToolCall::new("query", "Failed to run the query")
    .status(ToolStatus::Error)
    .error("column \"emial\" does not exist")"#,
        render: |_, _, _| tool_states(),
    }),
    Block::H3("Card"),
    Block::Text(
        "`card(true)` gives the call a surface and writes its state, for one that deserves attention.",
    ),
    Block::Preview(Preview {
        id: "tool-card",
        width: WIDTH,
        code: r#"ToolCall::new("flights", "search_flights").card(true).input(input).output(output)"#,
        render: |_, _, _| tool_cards(),
    }),
    Block::H2("API Reference"),
    Block::Table {
        head: &["Method", "Type", "Default", "Description"],
        rows: &[
            &[
                "status",
                "ToolStatus",
                "Complete",
                "Pending, Running, AwaitingApproval, Complete, Denied or Error",
            ],
            &["icon", "IconName", "-", "In place of the Status Spinner"],
            &[
                "input / output / error",
                "impl Into<SharedString>",
                "-",
                "The blocks inside, already as text",
            ],
            &["duration", "Duration", "-", "How long it took"],
            &["default_open", "bool", "false", "Starts open"],
            &["card", "bool", "false", "A card in place of a line"],
            &[
                "child / children",
                "impl IntoElement",
                "-",
                "Any other content",
            ],
        ],
    },
];

// ---------------------------------------------------------------- Agent Plan

const STEPS: [&str; 4] = [
    "Read the current dialog",
    "Move it to the new primitives",
    "Update the pages that use it",
    "Run the tests",
];

/// As tarefas quando a de número `current` está rodando.
fn tasks(names: &[&'static str], current: usize) -> Vec<AgentTask> {
    names
        .iter()
        .enumerate()
        .map(|(ix, name)| {
            AgentTask::new(
                *name,
                match ix.cmp(&current) {
                    std::cmp::Ordering::Less => AgentStatus::Complete,
                    std::cmp::Ordering::Equal => AgentStatus::Running,
                    std::cmp::Ordering::Greater => AgentStatus::Pending,
                },
            )
        })
        .collect()
}

fn plan_hero(window: &mut Window, cx: &mut App) -> AnyElement {
    let replay = Replay::new("plan-hero", Duration::from_millis(7000), window, cx);
    let current = (replay.at.as_millis() / 1500) as usize;
    replay.frame(
        380.,
        AgentPlan::new("plan-hero-plan", "Migrate the dialog").tasks(tasks(&STEPS, current)),
    )
}

fn queue(window: &mut Window, cx: &mut App) -> AnyElement {
    let replay = Replay::new("queue", Duration::from_millis(9000), window, cx);
    let current = (replay.at.as_millis() / 2000) as usize;
    replay.frame(
        380.,
        div()
            .min_h(coss_gpui::kit::px(230.))
            .child(AgentQueue::new("queue-list").tasks(tasks(&STEPS, current))),
    )
}

pub const PLAN: &[Block] = &[
    Block::Title {
        title: "Agent Plan",
        description: "What the agent is going to do, and how far it has got.",
    },
    Block::Preview(Preview {
        id: "agent-plan",
        width: None,
        code: r#"AgentPlan::new("plan", "Migrate the dialog")
    .task(AgentTask::new("Read the current dialog", AgentStatus::Complete))
    .task(AgentTask::new("Move it to the new primitives", AgentStatus::Running))
    .task(AgentTask::new("Run the tests", AgentStatus::Pending))"#,
        render: |_, window, cx| plan_hero(window, cx),
    }),
    Block::Text("Not part of coss ui: a coss-gpui extension, made of Trace."),
    Block::H2("Usage"),
    Block::Code("use coss_gpui::{AgentPlan, AgentQueue, AgentStatus, AgentTask};"),
    Block::Code(r#"AgentPlan::new("plan", "Migrate the dialog").tasks(tasks)"#),
    Block::Bullets(&[
        "`AgentPlan` keeps the steps in order, with the count beside the title.",
        "`AgentQueue` splits the same tasks into what is left and what is done, for a list that changes during the work.",
        "`AgentTask::detail` puts a short text after the title.",
    ]),
    Block::H2("Examples"),
    Block::H3("Queue"),
    Block::Preview(Preview {
        id: "agent-queue",
        width: None,
        code: r#"AgentQueue::new("queue").tasks(tasks)"#,
        render: |_, window, cx| queue(window, cx),
    }),
    Block::H2("API Reference"),
    Block::Table {
        head: &["Method", "Type", "Default", "Description"],
        rows: &[
            &[
                "task / tasks",
                "AgentTask",
                "-",
                "Adds tasks (plan and queue)",
            ],
            &[
                "default_open",
                "bool",
                "true",
                "Starts open (plan and queue)",
            ],
        ],
    },
];

// ------------------------------------------------------------------ Subagent

fn subagents() -> AnyElement {
    Trace::new()
        .child(
            Subagent::new("subagent-explore", "Explore: find where the theme is read")
                .status(AgentStatus::Complete)
                .duration(Duration::from_secs(48))
                .default_open(true)
                .child(
                    ToolCall::new("subagent-search", "Searched for \"theme\"")
                        .output("14 matches in 6 files"),
                )
                .child(ToolCall::new("subagent-read", "Read 6 files"))
                .result("The theme is read in app.rs when the window opens, and nowhere else."),
        )
        .child(
            Subagent::new("subagent-review", "Review: check the migration")
                .status(AgentStatus::Running)
                .duration(Duration::from_secs(75))
                .child(
                    ToolCall::new("subagent-diff", "Reading the diff").status(ToolStatus::Running),
                ),
        )
        .into_any_element()
}

pub const SUBAGENT: &[Block] = &[
    Block::Title {
        title: "Subagent",
        description: "An agent that another agent put to work, with its steps and its result.",
    },
    Block::Preview(Preview {
        id: "subagent",
        width: WIDTH,
        code: r#"Subagent::new("explore", "Explore: find where the theme is read")
    .status(AgentStatus::Complete)
    .duration(Duration::from_secs(48))
    .child(ToolCall::new("search", "Searched for \"theme\"").output("14 matches in 6 files"))
    .result("The theme is read in app.rs…")"#,
        render: |_, _, _| subagents(),
    }),
    Block::Text("Not part of coss ui: a coss-gpui extension, made of Trace."),
    Block::H2("Usage"),
    Block::Code("use coss_gpui::Subagent;"),
    Block::Code(
        r#"Subagent::new("explore", "Explore: find the theme").status(AgentStatus::Running)"#,
    ),
    Block::Bullets(&[
        "The steps are the other pieces: Tool Call, Reasoning, even another Subagent.",
    ]),
    Block::H2("API Reference"),
    Block::Table {
        head: &["Method", "Type", "Default", "Description"],
        rows: &[
            &[
                "status",
                "AgentStatus",
                "Complete",
                "Pending, Running, Complete or Error",
            ],
            &["icon", "IconName", "Bot", "The icon of the line"],
            &[
                "duration",
                "Duration",
                "-",
                "How long it took, or is taking",
            ],
            &["child / children", "impl IntoElement", "-", "The steps"],
            &[
                "result",
                "impl Into<SharedString>",
                "-",
                "What it gave back",
            ],
            &["default_open", "bool", "false", "Starts open"],
        ],
    },
];
