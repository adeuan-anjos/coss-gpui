//! Páginas Code Block, Terminal, File Tree, Test Results e Stack Trace.

use std::time::Duration;

use coss_gpui::kit::{
    AnyElement, App, HighlightStyle, Hsla, IntoElement, ParentElement as _, SharedString,
    Styled as _, Window, div, px,
};
use coss_gpui::{
    ActiveTheme as _, AgentStatus, CodeBlock, FileTree, FileTreeNode, StackFrame, StackTrace,
    Terminal, TestCase, TestResults, TestSuite,
};

use super::Replay;
use crate::page::{Block, Preview};
use crate::pages::util::col;

const WIDTH: Option<f32> = Some(480.);

// ---------------------------------------------------------------- Code Block

const RUST: &str = "/// The theme of the window.\npub fn theme(cx: &App) -> &Theme {\n    cx.try_global::<Theme>()\n        .expect(\"call coss_gpui::init before opening a window, or the theme is missing\")\n}";

/// Um colorido mínimo, para mostrar por onde o app entra com o dele.
fn colors(code: &str, cx: &App) -> Vec<(std::ops::Range<usize>, HighlightStyle)> {
    let theme = cx.theme();
    let mut out: Vec<(std::ops::Range<usize>, HighlightStyle)> = Vec::new();
    let mut add = |text: &str, color: Hsla| {
        if let Some(start) = code.find(text) {
            out.push((
                start..start + text.len(),
                HighlightStyle {
                    color: Some(color),
                    ..Default::default()
                },
            ));
        }
    };
    add("/// The theme of the window.", theme.muted_foreground);
    add("pub fn", theme.info_foreground);
    add("App", theme.warning_foreground);
    add(
        "\"call coss_gpui::init before opening a window, or the theme is missing\"",
        theme.success_foreground,
    );
    out.sort_by_key(|(range, _)| range.start);
    out
}

pub const CODE_BLOCK: &[Block] = &[
    Block::Title {
        title: "Code Block",
        description: "A piece of code or output, with a button to copy it.",
    },
    Block::Preview(Preview {
        id: "code-block",
        width: WIDTH,
        code: r#"CodeBlock::new("theme", code)
    .title("src/theme.rs")
    .highlights(my_highlighter(code))"#,
        render: |_, _, cx| {
            CodeBlock::new("code-block-hero", RUST)
                .title("src/theme.rs")
                .highlights(colors(RUST, cx))
                .into_any_element()
        },
    }),
    Block::Text(
        "Not part of coss ui: a coss-gpui extension, made of the ported Frame background, Scroll Area and Button.",
    ),
    Block::H2("Usage"),
    Block::Code("use coss_gpui::CodeBlock;"),
    Block::Code(r#"CodeBlock::new("snippet", code).title("main.rs")"#),
    Block::Bullets(&[
        "Long lines scroll sideways; `wrap(true)` breaks them instead. Past `max_height` the block scrolls.",
        "The syntax colors come from the app, as ranges: the library does not carry a parser.",
        "The font is Cascadia Mono, which comes with Windows 11, with Consolas and others behind it. `font_family` changes it.",
        "Copy shows a check for two seconds.",
    ]),
    Block::H2("Examples"),
    Block::H3("Without a title, and an error"),
    Block::Preview(Preview {
        id: "code-block-plain",
        width: WIDTH,
        code: r#"CodeBlock::new("install", "cargo add coss-gpui --git …")
CodeBlock::new("error", message).wrap(true).destructive(true)"#,
        render: |_, _, _| {
            col(12.)
                .w_full()
                .child(CodeBlock::new("code-block-install", "git switch -c settings-page"))
                .child(
                    CodeBlock::new(
                        "code-block-error",
                        "error[E0425]: cannot find value `them` in this scope, a local variable with a similar name exists: `theme`",
                    )
                    .wrap(true)
                    .destructive(true),
                )
                .into_any_element()
        },
    }),
    Block::H2("API Reference"),
    Block::Table {
        head: &["Method", "Type", "Default", "Description"],
        rows: &[
            &[
                "title",
                "impl IntoElement",
                "-",
                "The file name or the language",
            ],
            &[
                "title_end",
                "impl IntoElement",
                "-",
                "An element at the end of the title line",
            ],
            &[
                "highlights",
                "impl IntoIterator<Item = (Range<usize>, HighlightStyle)>",
                "-",
                "Syntax colors, in order",
            ],
            &[
                "matches",
                "ranges, Option<usize>",
                "-",
                "Marks what a search found, and scrolls to the current one",
            ],
            &["wrap", "bool", "false", "Breaks long lines"],
            &[
                "destructive",
                "bool",
                "false",
                "The text in the error color",
            ],
            &["copy", "bool", "true", "Shows the copy button"],
            &[
                "max_height",
                "f32",
                "260",
                "Height of the code before it scrolls",
            ],
            &[
                "font_family",
                "impl Into<SharedString>",
                "Cascadia Mono",
                "The font of the code",
            ],
            &[
                "surface",
                "Hsla",
                "--background",
                "The color behind the block, for the faded edges",
            ],
        ],
    },
    Block::H2("Not supported"),
    Block::Bullets(&[
        "Line numbers, diffs and text selection.",
        "A single line of many thousands of letters (minified code) is drawn whole, and costs accordingly.",
    ]),
];

// ------------------------------------------------------------------ Terminal

const TEST_OUTPUT: &str = "\u{1b}[1m\u{1b}[32m   Compiling\u{1b}[0m settings v0.4.0\n\u{1b}[1m\u{1b}[32m    Finished\u{1b}[0m in 3.21s\n\u{1b}[1m\u{1b}[32m     Running\u{1b}[0m tests/settings.rs\n\nrunning 6 tests\ntest opens_on_the_first_page ... \u{1b}[32mok\u{1b}[0m\ntest remembers_the_theme ... \u{1b}[32mok\u{1b}[0m\ntest follows_the_system ... \u{1b}[32mok\u{1b}[0m\ntest closes_with_escape ... \u{1b}[32mok\u{1b}[0m\ntest keeps_the_focus ... \u{1b}[32mok\u{1b}[0m\ntest saves_on_change ... \u{1b}[32mok\u{1b}[0m\n\ntest result: \u{1b}[32mok\u{1b}[0m. 6 passed; 0 failed";

fn terminal_hero(window: &mut Window, cx: &mut App) -> AnyElement {
    let replay = Replay::new("terminal-hero", Duration::from_millis(6000), window, cx);
    let lines = (replay.at.as_millis() / 320) as usize;
    let output: SharedString = TEST_OUTPUT
        .split_inclusive('\n')
        .take(lines)
        .collect::<String>()
        .into();
    let running = output.len() < TEST_OUTPUT.len();
    let mut terminal = Terminal::new("terminal-hero-block", "cargo test --test settings")
        .output(output)
        .running(running)
        .max_height(180.);
    if !running {
        terminal = terminal.exit_code(0);
    }
    replay.frame(480., div().min_h(px(216.)).child(terminal))
}

pub const TERMINAL: &[Block] = &[
    Block::Title {
        title: "Terminal",
        description: "A command the agent runs, with its output as it streams.",
    },
    Block::Preview(Preview {
        id: "terminal",
        width: None,
        code: r#"Terminal::new("tests", "cargo test --test settings")
    .output(output_so_far)
    .running(true)"#,
        render: |_, window, cx| terminal_hero(window, cx),
    }),
    Block::Text(
        "Not part of coss ui: a coss-gpui extension, made of Code Block, Status Spinner and Badge.",
    ),
    Block::H2("Usage"),
    Block::Code("use coss_gpui::Terminal;"),
    Block::Code(r#"Terminal::new("build", "cargo build").output(output).exit_code(0)"#),
    Block::Bullets(&[
        "The colors a program writes (`ESC[32m`) become the ones of the theme, readable in light and dark. Codes that move the cursor disappear.",
        "A line rewritten with `\\r` (a progress bar) shows its last version.",
        "While it runs, the output follows the end. Scroll up and it stays where you left it.",
        "Copy takes the text without the codes.",
    ]),
    Block::H2("Examples"),
    Block::H3("Failed"),
    Block::Preview(Preview {
        id: "terminal-failed",
        width: WIDTH,
        code: r#"Terminal::new("install", "npm ci").output(output).exit_code(1)"#,
        render: |_, _, _| {
            Terminal::new("terminal-failed-block", "npm ci")
                .output("\u{1b}[31mnpm error\u{1b}[0m The lockfile is out of date\n\u{1b}[31mnpm error\u{1b}[0m Missing: left-pad@1.3.0 from lock file")
                .exit_code(1)
                .into_any_element()
        },
    }),
    Block::H2("API Reference"),
    Block::Table {
        head: &["Method", "Type", "Default", "Description"],
        rows: &[
            &[
                "output",
                "impl Into<SharedString>",
                "-",
                "Everything the program wrote so far",
            ],
            &["running", "bool", "false", "Still running"],
            &[
                "exit_code",
                "i32",
                "-",
                "0 is a check; any other is written, in red",
            ],
            &[
                "max_height",
                "f32",
                "220",
                "Height of the output before it scrolls",
            ],
            &[
                "font_family",
                "impl Into<SharedString>",
                "Cascadia Mono",
                "The font",
            ],
            &[
                "surface",
                "Hsla",
                "--background",
                "The color behind the block",
            ],
        ],
    },
    Block::H2("Not supported"),
    Block::Bullets(&["The 256-color and true-color palettes: that text keeps the color it had."]),
];

// ----------------------------------------------------------------- File Tree

fn file_tree(window: &mut Window, cx: &mut App) -> AnyElement {
    let selected = window.use_keyed_state("file-tree-selected", cx, |_, _| {
        SharedString::from("src/settings/theme.rs")
    });
    let current = selected.read(cx).clone();
    FileTree::new(
        "file-tree-hero",
        [
            FileTreeNode::folder(
                "src",
                [
                    FileTreeNode::folder(
                        "settings",
                        [
                            FileTreeNode::file("mod.rs").changes(4, 1),
                            FileTreeNode::file("theme.rs").changes(62, 0),
                        ],
                    ),
                    FileTreeNode::file("app.rs").changes(12, 8),
                ],
            ),
            FileTreeNode::folder("tests", [FileTreeNode::file("settings.rs").changes(48, 0)])
                .closed(true),
            FileTreeNode::file("CHANGELOG.md").changes(1, 0),
        ],
    )
    .selected(current)
    .on_select(move |path, _, cx| {
        let path = path.clone();
        selected.update(cx, |selected, cx| {
            *selected = path;
            cx.notify();
        })
    })
    .into_any_element()
}

pub const FILE_TREE: &[Block] = &[
    Block::Title {
        title: "File Tree",
        description: "The files the agent changed, in folders.",
    },
    Block::Preview(Preview {
        id: "file-tree",
        width: Some(300.),
        code: r#"FileTree::new("changes", [
    FileTreeNode::folder("src", [
        FileTreeNode::file("app.rs").changes(12, 8),
    ]),
    FileTreeNode::file("CHANGELOG.md").changes(1, 0),
])
.selected(path)
.on_select(|path, window, cx| open(path, window, cx))"#,
        render: |_, window, cx| file_tree(window, cx),
    }),
    Block::Text(
        "Not part of coss ui: a coss-gpui extension, made of the ported Button, Collapsible and Separator.",
    ),
    Block::H2("Usage"),
    Block::Code("use coss_gpui::{FileTree, FileTreeNode};"),
    Block::Code(r#"FileTree::new("changes", nodes).on_select(|path, _, _| {})"#),
    Block::Bullets(&[
        "`on_select` and `selected` use the whole path (`src/app.rs`).",
        "Folders start open and open or close by themselves.",
        "It builds every row, so it is for the files of a change, not for a whole disk.",
    ]),
    Block::H2("API Reference"),
    Block::Table {
        head: &["Method", "Type", "Default", "Description"],
        rows: &[
            &[
                "FileTree::selected",
                "impl Into<SharedString>",
                "-",
                "The path of the open file",
            ],
            &[
                "FileTree::on_select",
                "Fn(&SharedString, …)",
                "-",
                "A file was clicked",
            ],
            &[
                "FileTreeNode::changes",
                "u32, u32",
                "0, 0",
                "Lines added and removed",
            ],
            &[
                "FileTreeNode::closed",
                "bool",
                "false",
                "The folder starts closed",
            ],
        ],
    },
    Block::H2("Not supported"),
    Block::Bullets(&["The tree role and its arrow keys: each row is a button, reached with Tab."]),
];

// -------------------------------------------------------------- Test Results

fn test_results() -> AnyElement {
    let ms = Duration::from_millis;
    TestResults::new(
        "test-results-hero",
        [
            TestSuite::new(
                "tests/settings.rs",
                [
                    TestCase::new("opens on the first page", AgentStatus::Complete)
                        .duration(ms(12)),
                    TestCase::new("remembers the theme", AgentStatus::Error)
                        .duration(ms(31))
                        .error("expected: Dark\n   found: Light"),
                    TestCase::new("syncs between windows", AgentStatus::Pending),
                ],
            ),
            TestSuite::new(
                "tests/shortcuts.rs",
                [
                    TestCase::new("closes with Escape", AgentStatus::Complete).duration(ms(8)),
                    TestCase::new("saves with Ctrl+S", AgentStatus::Complete).duration(ms(9)),
                ],
            ),
        ],
    )
    .duration(ms(1340))
    .into_any_element()
}

pub const TEST_RESULTS: &[Block] = &[
    Block::Title {
        title: "Test Results",
        description: "A test run by the agent, with its suites and failures.",
    },
    Block::Preview(Preview {
        id: "test-results",
        width: Some(420.),
        code: r#"TestResults::new("run", [
    TestSuite::new("tests/settings.rs", [
        TestCase::new("opens on the first page", AgentStatus::Complete),
        TestCase::new("remembers the theme", AgentStatus::Error)
            .error("expected: Dark\n   found: Light"),
    ]),
])
.duration(Duration::from_millis(1340))"#,
        render: |_, _, _| test_results(),
    }),
    Block::Text(
        "Not part of coss ui: a coss-gpui extension, made of Trace, Code Block and the ported Badge.",
    ),
    Block::H2("Usage"),
    Block::Code("use coss_gpui::{TestCase, TestResults, TestSuite};"),
    Block::Code(r#"TestResults::new("run", suites)"#),
    Block::Bullets(&[
        "The badges count every suite. A suite with a failure starts open; the others start closed.",
        "`AgentStatus::Pending` is a skipped test.",
    ]),
    Block::H2("API Reference"),
    Block::Table {
        head: &["Method", "Type", "Default", "Description"],
        rows: &[
            &[
                "TestResults::duration",
                "Duration",
                "-",
                "How long the run took",
            ],
            &["TestResults::default_open", "bool", "true", "Starts open"],
            &[
                "TestCase::duration",
                "Duration",
                "-",
                "How long the test took",
            ],
            &[
                "TestCase::error",
                "impl Into<SharedString>",
                "-",
                "The message of the failure",
            ],
        ],
    },
];

// --------------------------------------------------------------- Stack Trace

fn stack_trace() -> AnyElement {
    StackTrace::new(
        "stack-trace-hero",
        "TypeError: cannot read \"theme\" of undefined",
        [
            StackFrame::new("readTheme", "src/settings/theme.ts", 42),
            StackFrame::new("SettingsPage", "src/settings/page.tsx", 18),
            StackFrame::new("renderWithHooks", "react-dom/index.js", 14985).internal(true),
            StackFrame::new("beginWork", "react-dom/index.js", 19049).internal(true),
        ],
    )
    .default_open(true)
    .on_open_file(|frame, window, _| {
        coss_gpui::probe::note(&format!("open {}:{}", frame.file(), frame.line()));
        window.refresh();
    })
    .into_any_element()
}

pub const STACK_TRACE: &[Block] = &[
    Block::Title {
        title: "Stack Trace",
        description: "An error, and the way it came.",
    },
    Block::Preview(Preview {
        id: "stack-trace",
        width: WIDTH,
        code: r#"StackTrace::new("error", "TypeError: cannot read \"theme\" of undefined", [
    StackFrame::new("readTheme", "src/settings/theme.ts", 42),
    StackFrame::new("beginWork", "react-dom/index.js", 19049).internal(true),
])
.on_open_file(|frame, window, cx| editor.open(frame.file(), frame.line()))"#,
        render: |_, _, _| stack_trace(),
    }),
    Block::Text("Not part of coss ui: a coss-gpui extension, made of Trace and the ported Button."),
    Block::H2("Usage"),
    Block::Code("use coss_gpui::{StackFrame, StackTrace};"),
    Block::Code(r#"StackTrace::new("error", message, frames)"#),
    Block::Bullets(&[
        "The frames of a library (`internal(true)`) start hidden behind a button: the fix is almost never there.",
        "With `on_open_file` each place is a link; without it, plain text.",
    ]),
    Block::H2("API Reference"),
    Block::Table {
        head: &["Method", "Type", "Default", "Description"],
        rows: &[
            &["default_open", "bool", "false", "Starts open"],
            &[
                "on_open_file",
                "Fn(&StackFrame, …)",
                "-",
                "A place was clicked",
            ],
            &[
                "font_family",
                "impl Into<SharedString>",
                "Cascadia Mono",
                "The font",
            ],
            &[
                "StackFrame::internal",
                "bool",
                "false",
                "Comes from a library",
            ],
        ],
    },
];
