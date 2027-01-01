//! Páginas Confirmation, Sources, Suggestions, Context Usage, Checkpoint e
//! Model Selector.

use coss_gpui::kit::{
    AnyElement, App, AppContext as _, IntoElement, ParentElement as _, SharedString, Styled as _,
    Window, div, px, rgb,
};
use coss_gpui::{
    AgentQuestion, AgentQuestions, AgentQuestionsState, Button, ButtonSize, ButtonVariant,
    Checkpoint, CodeBlock, Confirmation, ConfirmationAnswer, ContextUsage, Icon, IconName,
    InlineCitation, ModelOption, ModelProvider, ModelSelector, QuestionAnswer, Source, Sources,
    Suggestions,
};

use crate::page::{Block, Preview};
use crate::pages::util::{col, opened, row};

const WIDTH: Option<f32> = Some(420.);

// -------------------------------------------------------------- Confirmation

fn confirmation_hero(window: &mut Window, cx: &mut App) -> AnyElement {
    let answer =
        window.use_keyed_state("confirmation-answer", cx, |_, _| None::<ConfirmationAnswer>);
    let current = *answer.read(cx);
    col(12.)
        .w_full()
        .child(
            Confirmation::new("confirmation-hero", "Run this command?")
                .description("It publishes version 0.4.0 for everyone.")
                .icon(IconName::Terminal)
                .allow_always(true)
                .answer(current)
                .on_answer(move |given, _, cx| {
                    answer.update(cx, |answer, cx| {
                        *answer = Some(given);
                        cx.notify();
                    })
                })
                .child(
                    CodeBlock::new("confirmation-command", "npm publish --access public")
                        .wrap(true),
                ),
        )
        .into_any_element()
}

/// As perguntas do exemplo, também as da conversa inteira.
pub(super) fn sample_questions() -> Vec<AgentQuestion> {
    vec![
        AgentQuestion::new("Which tests should I write first?")
            .option_with("Unit tests", "Small and fast, one function at a time.")
            .option_with("End to end", "The whole path, as a person would do it.")
            .option_with("Both", "It takes longer, and covers more."),
        AgentQuestion::new("What should they cover?")
            .multiple(true)
            .option("Signing in")
            .option("The settings page")
            .option("Payments")
            .option("Error messages"),
        AgentQuestion::new("May I change the code if it is hard to test?")
            .option_with("Yes, small changes", "I show you each one in the summary.")
            .option_with("No, only tests", "I tell you what I could not reach."),
    ]
}

fn questions_hero(window: &mut Window, cx: &mut App) -> AnyElement {
    let answers = window.use_keyed_state("questions-hero-answers", cx, |_, _| {
        (0usize, None::<Vec<QuestionAnswer>>)
    });
    let (round, given) = answers.read(cx).clone();
    let (submit, again) = (answers.clone(), answers.clone());
    let done = given.is_some();
    col(12.)
        .w_full()
        .child(
            AgentQuestions::new(("questions-hero", round), sample_questions())
                .answers(given)
                .on_submit(move |given, _, cx| {
                    let given = given.to_vec();
                    submit.update(cx, |answers, cx| {
                        answers.1 = Some(given);
                        cx.notify();
                    })
                }),
        )
        .children(done.then(|| {
            div().child(
                Button::new("questions-again")
                    .variant(ButtonVariant::Outline)
                    .size(ButtonSize::Sm)
                    .icon(IconName::RotateCcw)
                    .label("Ask again")
                    .on_click(move |_, _, cx| {
                        again.update(cx, |answers, cx| {
                            *answers = (answers.0 + 1, None);
                            cx.notify();
                        })
                    }),
            )
        }))
        .into_any_element()
}

fn questions_draft(window: &mut Window, cx: &mut App) -> AnyElement {
    let draft = window.use_keyed_state("questions-draft-state", cx, |_, cx| {
        (true, cx.new(AgentQuestionsState::new))
    });
    let (shown, state) = draft.read(cx).clone();
    let questions = [AgentQuestion::new("What should I call the new page?")
        .option("Preferences")
        .option("Settings")];
    col(12.)
        .w_full()
        .min_h(px(290.))
        .child(
            div().flex().child(coss_gpui::probe::wrap(
                Button::new("questions-draft-toggle")
                    .variant(ButtonVariant::Outline)
                    .size(ButtonSize::Sm)
                    .label(if shown {
                        "Take it off"
                    } else {
                        "Bring it back"
                    })
                    .on_click(move |_, _, cx| {
                        draft.update(cx, |draft, cx| {
                            draft.0 = !draft.0;
                            cx.notify();
                        })
                    }),
                || "questions-draft/toggle".into(),
                "question-control",
                None,
                true,
            )),
        )
        .children(shown.then(|| {
            AgentQuestions::new("questions-draft", questions)
                .state(&state)
                .on_submit(|_, window, _| {
                    coss_gpui::probe::note("questions");
                    window.refresh();
                })
        }))
        .into_any_element()
}

pub const QUESTIONS: &[Block] = &[
    Block::Title {
        title: "Agent Questions",
        description: "The agent asks before it guesses: one or many questions, with room for an answer of your own.",
    },
    Block::Preview(Preview {
        id: "agent-questions",
        width: WIDTH,
        code: r#"AgentQuestions::new("plan", [
    AgentQuestion::new("Which tests should I write first?")
        .option_with("Unit tests", "Small and fast, one function at a time.")
        .option_with("End to end", "The whole path, as a person would do it."),
    AgentQuestion::new("What should they cover?")
        .multiple(true)
        .option("Signing in")
        .option("Payments"),
])
.answers(answers)
.on_submit(|answers, window, cx| agent.answer(answers, window, cx))"#,
        render: |_, window, cx| questions_hero(window, cx),
    }),
    Block::Text(
        "Not part of coss ui: a coss-gpui extension, made of Frame, Item, Button, Kbd and Composer.",
    ),
    Block::H2("Usage"),
    Block::Code("use coss_gpui::{AgentQuestion, AgentQuestions, QuestionAnswer};"),
    Block::Bullets(&[
        "Nothing is sent before the end. The arrows go back and forth, and each question keeps its answer.",
        "The options are a guess. The field takes an answer of your own, or a comment on the one you picked.",
        "Skip leaves a question empty. `QuestionAnswer::text` turns an answer into words for the model, empty when it was skipped.",
        "Keyboard: the numbers pick, the left and right arrows change the question, Enter in the field goes on.",
        "For a yes or no before doing something, use Confirmation.",
    ]),
    Block::H2("Examples"),
    Block::H3("One question"),
    Block::Preview(Preview {
        id: "agent-questions-one",
        width: WIDTH,
        code: r#"AgentQuestions::new("name", [
    AgentQuestion::new("What should I call the new page?")
        .option("Preferences")
        .option("Settings"),
])"#,
        render: |_, _, _| {
            AgentQuestions::new(
                "questions-one",
                [AgentQuestion::new("What should I call the new page?")
                    .option("Preferences")
                    .option("Settings")],
            )
            .on_submit(|_, window, _| {
                coss_gpui::probe::note("questions");
                window.refresh();
            })
            .into_any_element()
        },
    }),
    Block::H3("Keeping the draft"),
    Block::Text(
        "In a virtual list, or behind another tab, the card leaves the screen. With a state that the app keeps, it comes back as it was: the question, the options and the text.",
    ),
    Block::Preview(Preview {
        id: "agent-questions-draft",
        width: WIDTH,
        code: r#"// Kept with the message.
let state = cx.new(AgentQuestionsState::new);

AgentQuestions::new("name", questions)
    .state(&state)
    .on_submit(|answers, window, cx| agent.answer(answers, window, cx))"#,
        render: |_, window, cx| questions_draft(window, cx),
    }),
    Block::Text(
        "focus_handle of the state holds the focus of the whole card: give it to the list, so that the row stays while someone types.",
    ),
    Block::H2("API Reference"),
    Block::H3("AgentQuestions"),
    Block::Table {
        head: &["Method", "Type", "Default", "Description"],
        rows: &[
            &[
                "state",
                "&Entity<AgentQuestionsState>",
                "-",
                "Keeps the answers in the app; without it they last while the card is on the screen",
            ],
            &[
                "answers",
                "Option<Vec<QuestionAnswer>>",
                "None",
                "The answers given; it becomes one line",
            ],
            &[
                "on_submit",
                "Fn(&[QuestionAnswer], …)",
                "-",
                "One answer per question, in order",
            ],
        ],
    },
    Block::H3("AgentQuestion"),
    Block::Table {
        head: &["Method", "Type", "Default", "Description"],
        rows: &[
            &["option", "impl Into<SharedString>", "-", "One more option"],
            &[
                "option_with",
                "label, description",
                "-",
                "An option and what it means",
            ],
            &["multiple", "bool", "false", "More than one can be picked"],
            &[
                "note",
                "Option<SharedString>",
                "Something else? …",
                "Placeholder of the field; None removes it",
            ],
        ],
    },
];

pub const CONFIRMATION: &[Block] = &[
    Block::Title {
        title: "Confirmation",
        description: "The agent asks before it does.",
    },
    Block::Preview(Preview {
        id: "confirmation",
        width: WIDTH,
        code: r#"Confirmation::new("publish", "Run this command?")
    .description("It publishes version 0.4.0 for everyone.")
    .icon(IconName::Terminal)
    .allow_always(true)
    .answer(answer)
    .on_answer(|answer, window, cx| agent.answer(answer, window, cx))
    .child(CodeBlock::new("command", "npm publish --access public").wrap(true))"#,
        render: |_, window, cx| confirmation_hero(window, cx),
    }),
    Block::Text(
        "Not part of coss ui: a coss-gpui extension, made of Item (the Frame panel) and the ported Button.",
    ),
    Block::H2("Usage"),
    Block::Code("use coss_gpui::{Confirmation, ConfirmationAnswer};"),
    Block::Code(r#"Confirmation::new("delete", "Delete 3 files?").on_answer(|answer, _, _| {})"#),
    Block::Bullets(&[
        "It is a question, not a step: it stays out of the Trace. Once answered it becomes a line like the others.",
        "The question and the description break into lines and are never cut: nobody approves what they cannot read.",
        "Nothing is approved by default, by time or by Enter in another field.",
    ]),
    Block::H2("Examples"),
    Block::H3("Destructive"),
    Block::Preview(Preview {
        id: "confirmation-destructive",
        width: WIDTH,
        code: r#"Confirmation::new("drop", "Delete the table?")
    .description("There is no backup of it.")
    .destructive(true)
    .labels("Delete", "Always", "Keep it")"#,
        render: |_, _, _| {
            Confirmation::new("confirmation-drop", "Delete the table?")
                .description("The agent wants to delete customers_old, with 1,204 rows. There is no backup of it.")
                .destructive(true)
                .labels("Delete", "Always", "Keep it")
                .on_answer(|_, window, _| {
                    coss_gpui::probe::note("confirmation");
                    window.refresh();
                })
                .into_any_element()
        },
    }),
    Block::H2("API Reference"),
    Block::Table {
        head: &["Method", "Type", "Default", "Description"],
        rows: &[
            &[
                "description",
                "impl Into<SharedString>",
                "-",
                "What happens if the person agrees",
            ],
            &["icon", "IconName", "ShieldAlert", "The icon"],
            &[
                "answer",
                "Option<ConfirmationAnswer>",
                "None",
                "Approved, Always or Denied: shows the answer",
            ],
            &[
                "allow_always",
                "bool",
                "false",
                "Also offers \"Always allow\"",
            ],
            &["destructive", "bool", "false", "The approve button is red"],
            &[
                "labels",
                "3 × impl Into<SharedString>",
                "Approve, Always allow, Deny",
                "The buttons",
            ],
            &[
                "on_answer",
                "Fn(ConfirmationAnswer, …)",
                "-",
                "The person answered",
            ],
            &[
                "child / children",
                "impl IntoElement",
                "-",
                "What is going to run",
            ],
        ],
    },
];

// ------------------------------------------------------------------- Sources

pub(super) fn sample_sources() -> Vec<Source> {
    vec![
        Source::new("https://pnpm.io/cli/install")
            .title("pnpm install")
            .quote("With a frozen lockfile, the install fails if the lockfile needs an update."),
        Source::new("https://docs.npmjs.com/cli/commands/npm-ci").title("npm ci"),
        Source::new("https://semver.org"),
    ]
}

fn citation() -> AnyElement {
    row(6.)
        .flex_wrap()
        .text_size(px(14.))
        .line_height(px(22.))
        .child("A frozen install fails when the lockfile is behind.")
        .child(
            InlineCitation::new("citation", sample_sources().into_iter().take(2))
                .default_open(opened("citation")),
        )
        .into_any_element()
}

pub const SOURCES: &[Block] = &[
    Block::Title {
        title: "Sources",
        description: "Where the answer came from: a list at the end, and a citation beside the sentence.",
    },
    Block::Preview(Preview {
        id: "sources",
        width: WIDTH,
        code: r#"Sources::new("sources", [
    Source::new("https://pnpm.io/cli/install").title("pnpm install"),
    Source::new("https://semver.org"),
])"#,
        render: |_, _, _| {
            Sources::new("sources-hero", sample_sources())
                .default_open(true)
                .into_any_element()
        },
    }),
    Block::Text(
        "Not part of coss ui: a coss-gpui extension, made of Trace and the ported Button, Badge and Popover.",
    ),
    Block::H2("Usage"),
    Block::Code("use coss_gpui::{InlineCitation, Source, Sources};"),
    Block::Code(r#"Sources::new("sources", sources)"#),
    Block::H2("Examples"),
    Block::H3("Inline citation"),
    Block::Text(
        "A badge with the site of the first source and how many more there are. Point at it, or reach it with Tab, to see the titles and the quotes; a click opens the first one.",
    ),
    Block::Preview(Preview {
        id: "inline-citation",
        width: Some(480.),
        code: r#"InlineCitation::new("citation", [
    Source::new("https://pnpm.io/cli/install")
        .title("pnpm install")
        .quote("With a frozen lockfile, the install fails if…"),
])"#,
        render: |_, _, _| citation(),
    }),
    Block::H2("API Reference"),
    Block::Table {
        head: &["Method", "Type", "Default", "Description"],
        rows: &[
            &[
                "Source::title",
                "impl Into<SharedString>",
                "the site",
                "The name of the page",
            ],
            &[
                "Source::quote",
                "impl Into<SharedString>",
                "-",
                "The passage, in the citation",
            ],
            &[
                "Sources::label",
                "impl Into<SharedString>",
                "\"Used 3 sources\"",
                "The text of the line",
            ],
            &["Sources::default_open", "bool", "false", "Starts open"],
            &[
                "InlineCitation::label",
                "impl Into<SharedString>",
                "the site and +N",
                "The text of the badge",
            ],
        ],
    },
    Block::H2("Not supported"),
    Block::Bullets(&[
        "A citation in the middle of a line: GPUI has no inline elements in a text, so it goes beside the paragraph.",
    ]),
];

// --------------------------------------------------------------- Suggestions

fn suggestions_hero(window: &mut Window, cx: &mut App) -> AnyElement {
    use coss_gpui::ActiveTheme as _;
    let picked = window.use_keyed_state("suggestions-picked", cx, |_, _| SharedString::default());
    let text = picked.read(cx).clone();
    let muted = cx.theme().muted_foreground;
    col(16.)
        .w_full()
        .child(
            Suggestions::new("suggestions-hero")
                .icon_item(IconName::FlaskConical, "Write the missing tests")
                .icon_item(IconName::Search, "Find where the theme is read")
                .icon_item(IconName::FileText, "Explain this file")
                .on_select(move |text, _, cx| {
                    coss_gpui::probe::note("suggestion");
                    let text = text.clone();
                    picked.update(cx, |picked, cx| {
                        *picked = text;
                        cx.notify();
                    })
                }),
        )
        .child(
            div()
                .min_h(px(20.))
                .text_size(px(14.))
                .line_height(px(20.))
                .text_color(muted)
                .child(text),
        )
        .into_any_element()
}

pub const SUGGESTIONS: &[Block] = &[
    Block::Title {
        title: "Suggestions",
        description: "Ready requests, one click away.",
    },
    Block::Preview(Preview {
        id: "suggestions",
        width: Some(480.),
        code: r#"Suggestions::new("start")
    .icon_item(IconName::FlaskConical, "Write the missing tests")
    .icon_item(IconName::FileText, "Explain this file")
    .on_select(|text, window, cx| agent.send(text, window, cx))"#,
        render: |_, window, cx| suggestions_hero(window, cx),
    }),
    Block::Text("Not part of coss ui: a coss-gpui extension. Each one is the ported Button."),
    Block::H2("Usage"),
    Block::Code("use coss_gpui::Suggestions;"),
    Block::Code(
        r#"Suggestions::new("start").items(["Explain this file"]).on_select(|text, _, _| {})"#,
    ),
    Block::H2("Examples"),
    Block::H3("Stacked"),
    Block::Text("One per line, for the questions that come after an answer."),
    Block::Preview(Preview {
        id: "suggestions-stacked",
        width: WIDTH,
        code: r#"Suggestions::new("next").stacked(true).items(["Why did it only fail in the pipeline?"])"#,
        render: |_, _, _| {
            Suggestions::new("suggestions-next")
                .stacked(true)
                .icon_item(
                    IconName::CornerDownRight,
                    "Why did it only fail in the pipeline?",
                )
                .icon_item(
                    IconName::CornerDownRight,
                    "How do I stop it from happening again?",
                )
                .on_select(|_, window, _| {
                    coss_gpui::probe::note("suggestion");
                    window.refresh();
                })
                .into_any_element()
        },
    }),
    Block::H2("API Reference"),
    Block::Table {
        head: &["Method", "Type", "Default", "Description"],
        rows: &[
            &[
                "item / items",
                "impl Into<SharedString>",
                "-",
                "Adds suggestions",
            ],
            &[
                "icon_item",
                "IconName, impl Into<SharedString>",
                "-",
                "One with an icon",
            ],
            &["stacked", "bool", "false", "One per line, without a border"],
            &[
                "centered",
                "bool",
                "false",
                "In the middle, for an empty conversation",
            ],
            &["disabled", "bool", "false", "While the agent answers"],
            &["on_select", "Fn(&SharedString, …)", "-", "One was picked"],
        ],
    },
];

// ------------------------------------------------------------- Context Usage

pub const CONTEXT: &[Block] = &[
    Block::Title {
        title: "Context Usage",
        description: "How much of the context window the conversation has used.",
    },
    Block::Preview(Preview {
        id: "context-usage",
        width: None,
        code: r#"ContextUsage::new("context", 84_200, 200_000)
    .row("Input", 61_400)
    .row("Output", 9_300)
    .row("Reasoning", 13_500)
    .footer("Cost", "$0.42")"#,
        render: |_, _, _| {
            ContextUsage::new("context-hero", 84_200, 200_000)
                .row("Input", 61_400)
                .row("Output", 9_300)
                .row("Reasoning", 13_500)
                .footer("Cost", "$0.42")
                .default_open(opened("context-hero"))
                .into_any_element()
        },
    }),
    Block::Text(
        "Not part of coss ui: a coss-gpui extension, made of the ported Button, Popover and Progress.",
    ),
    Block::H2("Usage"),
    Block::Code("use coss_gpui::ContextUsage;"),
    Block::Code(r#"ContextUsage::new("context", used, limit)"#),
    Block::Bullets(&[
        "Point at it, or reach it with Tab, for the details.",
        "The ring turns to the warning color at 80% and to the error color at 95%.",
        "`format_tokens` writes a count the same way: 950, 12.4k, 1.2M.",
    ]),
    Block::H2("Examples"),
    Block::H3("Near the end, and only the ring"),
    Block::Preview(Preview {
        id: "context-levels",
        width: None,
        code: r#"ContextUsage::new("warning", 168_000, 200_000)
ContextUsage::new("full", 196_000, 200_000)
ContextUsage::new("ring", 84_200, 200_000).show_label(false)"#,
        render: |_, _, _| {
            row(12.)
                .child(ContextUsage::new("context-low", 24_000, 200_000))
                .child(ContextUsage::new("context-warning", 168_000, 200_000))
                .child(ContextUsage::new("context-full", 196_000, 200_000))
                .child(ContextUsage::new("context-ring", 84_200, 200_000).show_label(false))
                .into_any_element()
        },
    }),
    Block::H2("API Reference"),
    Block::Table {
        head: &["Method", "Type", "Default", "Description"],
        rows: &[
            &[
                "row",
                "impl Into<SharedString>, u64",
                "-",
                "A line of the count, in tokens",
            ],
            &[
                "footer",
                "2 × impl Into<SharedString>",
                "-",
                "A line apart at the end",
            ],
            &[
                "show_label",
                "bool",
                "true",
                "The percentage beside the ring",
            ],
            &["default_open", "bool", "false", "Starts open"],
        ],
    },
];

// ---------------------------------------------------------------- Checkpoint

pub const CHECKPOINT: &[Block] = &[
    Block::Title {
        title: "Checkpoint",
        description: "A point of the conversation you can go back to.",
    },
    Block::Preview(Preview {
        id: "checkpoint",
        width: Some(480.),
        code: r#"Checkpoint::new("before", "Before the migration")
    .on_restore(|window, cx| agent.restore(id, window, cx))"#,
        render: |_, _, _| {
            col(24.)
                .w_full()
                .child(
                    Checkpoint::new("checkpoint-before", "Before the migration").on_restore(
                        |window, _| {
                            coss_gpui::probe::note("restore");
                            window.refresh();
                        },
                    ),
                )
                .child(Checkpoint::new("checkpoint-now", "Migration done"))
                .into_any_element()
        },
    }),
    Block::Text(
        "Not part of coss ui: a coss-gpui extension, made of the ported Separator and Button.",
    ),
    Block::H2("Usage"),
    Block::Code("use coss_gpui::Checkpoint;"),
    Block::Code(r#"Checkpoint::new("before", "Before the migration").on_restore(|_, _| {})"#),
    Block::Bullets(&[
        "Leave `on_restore` out at the point where the conversation already is: there is nowhere to go back to.",
    ]),
    Block::H2("API Reference"),
    Block::Table {
        head: &["Method", "Type", "Default", "Description"],
        rows: &[
            &[
                "on_restore",
                "Fn(&mut Window, &mut App)",
                "-",
                "Shows the button",
            ],
            &[
                "action_label",
                "impl Into<SharedString>",
                "\"Restore\"",
                "The text of the button",
            ],
        ],
    },
];

// ------------------------------------------------------------ Model Selector

pub(super) fn models() -> [ModelOption; 3] {
    [
        ModelOption::new("large", "Large"),
        ModelOption::new("medium", "Medium"),
        ModelOption::new("small", "Small"),
    ]
}

pub(super) fn efforts() -> [ModelOption; 3] {
    [
        ModelOption::new("low", "Low"),
        ModelOption::new("medium", "Balanced"),
        ModelOption::new("high", "High"),
    ]
}

/// O seletor com estado próprio, também na página AI Agent.
pub(super) fn selector(id: &'static str, window: &mut Window, cx: &mut App) -> ModelSelector {
    let chosen = window.use_keyed_state(SharedString::from(format!("{id}-chosen")), cx, |_, _| {
        [SharedString::from("large"), SharedString::from("medium")]
    });
    let [model, effort] = chosen.read(cx).clone();
    let set = |ix: usize| {
        let chosen = chosen.clone();
        move |value: &SharedString, _: &mut Window, cx: &mut App| {
            let value = value.clone();
            chosen.update(cx, |chosen, cx| {
                chosen[ix] = value;
                cx.notify();
            })
        }
    };
    ModelSelector::new(id)
        .models(model, models(), set(0))
        .efforts(effort, efforts(), set(1))
}

/// O que o app guarda do seletor com provedores.
struct Choices {
    model: SharedString,
    effort: SharedString,
    favorites: Vec<SharedString>,
    fast: bool,
}

/// Provedores inventados: um com poucos modelos, um com centenas e um sem níveis.
fn catalog() -> Vec<ModelOption> {
    let aurora = [
        ModelOption::new("aurora-5", "Aurora 5")
            .default_effort("high")
            .fast(true),
        ModelOption::new("aurora-5-mini", "Aurora 5 Mini").default_effort("medium"),
        ModelOption::new("aurora-4", "Aurora 4")
            .efforts(["low", "medium"])
            .default_effort("medium")
            .secondary(true),
        ModelOption::new("aurora-3", "Aurora 3")
            .efforts(Vec::<SharedString>::new())
            .secondary(true),
    ];
    let cinder = [
        ModelOption::new("cinder-local", "Cinder Local")
            .efforts(Vec::<SharedString>::new())
            .note("on this computer"),
        ModelOption::new("cinder-cloud", "Cinder Cloud").efforts(Vec::<SharedString>::new()),
    ];
    let relays = ["Northlight", "Harbor", "Quarry"];
    let basalt = (1..=240).map(move |ix| {
        ModelOption::new(format!("basalt-{ix}"), format!("Basalt {ix}"))
            .note(relays[ix % relays.len()])
            .provider("basalt")
    });
    let aurora = aurora.map(|model| model.provider("aurora"));
    let cinder = cinder.map(|model| model.provider("cinder"));
    aurora.into_iter().chain(basalt).chain(cinder).collect()
}

fn providers() -> [ModelProvider; 3] {
    let logo = |icon: IconName, color: u32| {
        move |size: f32| Icon::new(icon).size(size).color(rgb(color).into())
    };
    [
        ModelProvider::new("aurora", "Aurora").logo(logo(IconName::Sparkles, 0x8b5cf6)),
        ModelProvider::new("basalt", "Basalt").logo(logo(IconName::Globe, 0x0ea5e9)),
        ModelProvider::new("cinder", "Cinder").logo(logo(IconName::Bot, 0xf97316)),
    ]
}

fn full_selector(window: &mut Window, cx: &mut App) -> AnyElement {
    let choices = window.use_keyed_state("model-selector-choices", cx, |_, _| Choices {
        model: "aurora-5".into(),
        effort: "medium".into(),
        favorites: vec!["aurora-5".into(), "basalt-7".into()],
        fast: true,
    });
    let selector = |id: &'static str, cx: &App| {
        let now = choices.read(cx);
        let (model, effort) = (choices.clone(), choices.clone());
        let (favorite, speed) = (choices.clone(), choices.clone());
        ModelSelector::new(id)
            .providers(providers())
            .models(now.model.clone(), catalog(), move |value, _, cx| {
                let value = value.clone();
                model.update(cx, |now, cx| {
                    now.model = value;
                    cx.notify();
                })
            })
            .efforts(now.effort.clone(), efforts(), move |value, _, cx| {
                let value = value.clone();
                effort.update(cx, |now, cx| {
                    now.effort = value;
                    cx.notify();
                })
            })
            .favorites(now.favorites.clone(), move |value, on, _, cx| {
                let value = value.clone();
                favorite.update(cx, |now, cx| {
                    now.favorites.retain(|it| *it != value);
                    if on {
                        now.favorites.push(value);
                    }
                    cx.notify();
                })
            })
            .speed(now.fast, move |fast, _, cx| {
                speed.update(cx, |now, cx| {
                    now.fast = fast;
                    cx.notify();
                })
            })
    };
    // Num lugar fixo, como no compositor: o que está à direita não empurra o botão.
    row(16.)
        .w(px(420.))
        .child(selector("model-selector-full", cx))
        .child(selector("model-selector-compact", cx).compact(true))
        .into_any_element()
}

pub const MODEL: &[Block] = &[
    Block::Title {
        title: "Model Selector",
        description: "Which model answers, and how hard it thinks.",
    },
    Block::Preview(Preview {
        id: "model-selector",
        width: None,
        code: r#"ModelSelector::new("model")
    .models(model, [
        ModelOption::new("large", "Large"),
        ModelOption::new("small", "Small"),
    ], |value, _, cx| set_model(value, cx))
    .efforts(effort, [
        ModelOption::new("low", "Low"),
        ModelOption::new("high", "High"),
    ], |value, _, cx| set_effort(value, cx))"#,
        render: |_, window, cx| selector("model-selector-hero", window, cx).into_any_element(),
    }),
    Block::Text(
        "Not part of coss ui: a coss-gpui extension. It is the ported Menu, opened by a ghost Button.",
    ),
    Block::H2("With Providers"),
    Block::Text(
        "With `providers`, the button opens a popup instead of the menu: the providers and the favorites on the left, a search over all of them, and the effort on the right. Nothing moves while it is open: the levels and the speed a model does not have are dimmed in place. Built from the ported Popover, Toggle Group, Autocomplete, Radio Group and Segmented Control.",
    ),
    Block::Preview(Preview {
        id: "model-selector-providers",
        width: None,
        code: r#"ModelSelector::new("model")
    .providers([
        ModelProvider::new("aurora", "Aurora").logo(|size| aurora_logo(size)),
        ModelProvider::new("basalt", "Basalt").logo(|size| basalt_logo(size)),
    ])
    .models(model, [
        ModelOption::new("aurora-5", "Aurora 5")
            .provider("aurora")
            .default_effort("high")
            .fast(true),
        ModelOption::new("aurora-3", "Aurora 3")
            .provider("aurora")
            .efforts(Vec::<SharedString>::new()) // every level dimmed
            .secondary(true), // behind "Show more"
        ModelOption::new("basalt-7", "Basalt 7").provider("basalt").note("Harbor"),
    ], |value, _, cx| set_model(value, cx))
    .efforts(effort, efforts, |value, _, cx| set_effort(value, cx))
    .favorites(favorites, |value, on, _, cx| set_favorite(value, on, cx))
    .speed(fast, |fast, _, cx| set_fast(fast, cx))
    .compact(narrow)"#,
        render: |_, window, cx| full_selector(window, cx),
    }),
    Block::Bullets(&[
        "The arrows walk the list and Enter picks. With `efforts` or `speed`, the popup stays open to adjust them; picking the same model again closes it.",
        "Ctrl+1 to 9 (⌘ on macOS) pick one of the first rows and close. Ctrl+D adds the highlighted model to the favorites, or removes it.",
        "Tab goes from the search to the providers, the effort and the speed. The focus returns to the button on close.",
        "The app keeps the choices. If the current effort is not one of the new model's, change it in the `models` callback; until then none is checked.",
        "The `value` of a model is unique across the providers: of two equal ones, only the first shows.",
    ]),
    Block::H2("Usage"),
    Block::Code("use coss_gpui::{ModelOption, ModelSelector};"),
    Block::Code(r#"ModelSelector::new("model").models(value, options, |value, _, _| {})"#),
    Block::Bullets(&[
        "The menu opens upwards, for a composer at the bottom of the window. `side` changes it.",
    ]),
    Block::H2("API Reference"),
    Block::Table {
        head: &["Method", "Type", "Default", "Description"],
        rows: &[
            &[
                "models",
                "value, options, Fn(&SharedString, …)",
                "-",
                "The models",
            ],
            &[
                "efforts",
                "value, options, Fn(&SharedString, …)",
                "-",
                "The levels of effort",
            ],
            &[
                "providers",
                "ModelProvider",
                "-",
                "Opens the popup with search",
            ],
            &[
                "favorites",
                "values, Fn(&SharedString, bool, …)",
                "-",
                "The starred models",
            ],
            &["speed", "bool, Fn(bool, …)", "-", "Standard or fast"],
            &["compact", "bool", "false", "Only the logo in the button"],
            &["side", "Side", "Top", "Where the menu opens"],
            &[
                "handle",
                "&PopoverHandle",
                "-",
                "Opens and closes it by code, with the focus in the search; closing gives the focus back",
            ],
            &[
                "anchor",
                "PopupReference",
                "-",
                "Lines up with another element, such as the whole composer, and not the button",
            ],
            &["disabled", "bool", "false", "Cannot be changed now"],
            &["ModelOption::disabled", "bool", "false", "Cannot be picked"],
            &["ModelOption::provider", "&str", "-", "Who offers it"],
            &["ModelOption::note", "&str", "-", "Small text by the name"],
            &[
                "ModelOption::secondary",
                "bool",
                "false",
                "Behind \"Show more\"",
            ],
            &[
                "ModelOption::efforts",
                "values",
                "all",
                "The levels it has; empty for none",
            ],
            &[
                "ModelOption::default_effort",
                "&str",
                "-",
                "The level marked as default",
            ],
            &["ModelOption::fast", "bool", "false", "Has the fast speed"],
        ],
    },
];
