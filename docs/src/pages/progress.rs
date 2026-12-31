//! Página Progress — mesmo roteiro de coss.com/ui/docs/components/progress.

use std::cell::Cell;
use std::time::Duration;

use coss_gpui::kit::{
    App, ElementId, IntoElement, ParentElement as _, Styled as _, Window, div, px,
};
use coss_gpui::{Progress, ProgressIndicator, ProgressLabel, ProgressTrack, ProgressValue};

use crate::page::{Block, Preview};

/// `Math.random()` do `p-progress-1`: um xorshift semeado pelo relógio.
fn random(seed: &Cell<u64>) -> f32 {
    let mut x = seed.get();
    x ^= x << 13;
    x ^= x >> 7;
    x ^= x << 17;
    seed.set(x);
    (x >> 40) as f32 / (1u64 << 24) as f32
}

/// O valor do `p-progress-1`: começa em 20 e, a cada segundo, sobe
/// `Math.round(atual + Math.random() * 25)`, até 100.
fn hero_value(window: &mut Window, cx: &mut App) -> f32 {
    // A referência do site já aguardou esses ticks. Reproduz a mesma
    // evolução com semente fixa, sem depender do relógio da máquina.
    if let Some(ms) =
        coss_gpui::script::var("COSS_DOCS_ELAPSED").and_then(|s| s.parse::<u64>().ok())
    {
        let seed = Cell::new(0x9e37_79b9);
        let mut value = 20.0_f32;
        for _ in 0..ms / 1000 {
            value = (value + random(&seed) * 25. + 0.5).floor().min(100.);
        }
        return value;
    }
    *window
        .use_keyed_state(
            ElementId::Name("progress-hero-value".into()),
            cx,
            |window, cx| {
                let seed = Cell::new(
                    std::time::SystemTime::now()
                        .duration_since(std::time::UNIX_EPOCH)
                        .map_or(0x9e37_79b9, |d| d.as_nanos() as u64)
                        | 1,
                );
                cx.spawn_in(window, async move |value, cx| {
                    loop {
                        cx.background_executor()
                            .timer(Duration::from_millis(1000))
                            .await;
                        let step = random(&seed) * 25.;
                        let done = value.update(cx, |value: &mut f32, cx| {
                            *value = (*value + step + 0.5).floor().min(100.);
                            cx.notify();
                            *value >= 100.
                        });
                        if done.unwrap_or(true) {
                            break;
                        }
                    }
                })
                .detach();
                20.
            },
        )
        .read(cx)
}

pub const BLOCKS: &[Block] = &[
    Block::Title {
        title: "Progress",
        description: "Displays the status of a task that takes a long time.",
    },
    Block::Preview(Preview {
        id: "progress-hero",
        width: Some(256.),
        code: r#"// p-progress-1: começa em 20 e sobe um pouco a cada segundo, até 100.
Progress::new(Some(value))
    .id("loading")
    .accessibility_label("Loading progress")"#,
        render: |_, window, cx| {
            let value = hero_value(window, cx);
            Progress::new(Some(value))
                .id("progress-hero-bar")
                .accessibility_label("Loading progress")
                .into_any_element()
        },
    }),
    Block::H2("Installation"),
    Block::Text("Part of `coss-gpui`; see the Button page for the dependency."),
    Block::H2("Usage"),
    Block::Code(
        "use coss_gpui::{Progress, ProgressIndicator, ProgressLabel, ProgressTrack, ProgressValue};",
    ),
    Block::Code(r#"Progress::new(Some(40.))"#),
    Block::Text(
        "Note: If you add children to `Progress`, you must also include `ProgressTrack` and `ProgressIndicator` inside it. Without them, the bar will not display. When no children are provided, a default track and indicator are rendered for you.",
    ),
    Block::Text(
        "The parts read the value from the `Progress` around them, like the Base UI context, at any depth. `None` is the indeterminate state: only the track shows, unless you ask for `indeterminate_motion`. Give the progress an `id` to animate the indicator width (`transition-all duration-500`).",
    ),
    Block::H2("API Reference"),
    Block::H3("Progress"),
    Block::Text(
        "Root component, after `Progress.Root` from Base UI. When no children are provided, automatically renders a track and indicator.",
    ),
    Block::Table {
        head: &["Method", "Type", "Default", "Description"],
        rows: &[
            &[
                "new",
                "Option<f32>",
                "-",
                "The value; None is indeterminate",
            ],
            &["min", "f32", "0.", "Minimum value"],
            &["max", "f32", "100.", "Maximum value"],
            &[
                "id",
                "impl Into<ElementId>",
                "-",
                "Keeps the indicator width transition between frames",
            ],
            &[
                "accessibility_label",
                "impl Into<SharedString>",
                "-",
                "aria-label of the progress bar",
            ],
            &[
                "indeterminate_motion",
                "bool",
                "false",
                "Without a value, a piece slides across the track",
            ],
            &[
                "value_text",
                "impl Into<SharedString>",
                "the percentage",
                "What a screen reader hears when there is a value (`getAriaValueText`)",
            ],
            &[
                "indeterminate_text",
                "impl Into<SharedString>",
                "\"indeterminate progress\"",
                "What a screen reader hears when there is no value",
            ],
            &[
                "Styled, ParentElement",
                "-",
                "flex w-full flex-col gap-2",
                "className and children",
            ],
        ],
    },
    Block::H3("ProgressTrack"),
    Block::Text(
        "Track container for the progress indicator (`Progress.Track`): 6 px tall, fully rounded, `bg-input`.",
    ),
    Block::H3("ProgressIndicator"),
    Block::Text(
        "Visual indicator showing the current progress (`Progress.Indicator`): `bg-primary`, as wide as the percentage, clipped by the rounded track.",
    ),
    Block::H3("ProgressLabel"),
    Block::Text("Label text for the progress bar (`Progress.Label`): 14 px, medium."),
    Block::H3("ProgressValue"),
    Block::Text(
        "Displays the current value (`Progress.Value`) as a whole percentage, or the text returned by `format(|formatted, value| …)`, the children function of the original.",
    ),
    Block::H2("Examples"),
    Block::H3("With Label and Value"),
    Block::Preview(Preview {
        id: "progress-label-value",
        width: Some(256.),
        code: r#"// p-progress-2
Progress::new(Some(60.))
    .child(div().flex().items_center().justify_between().gap(px(8.))
        .child(ProgressLabel::new("Export data"))
        .child(ProgressValue::new()))
    .child(ProgressTrack::new().child(ProgressIndicator::new()))"#,
        render: |_, _, _| {
            Progress::new(Some(60.))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap(px(8.))
                        .child(ProgressLabel::new("Export data"))
                        .child(ProgressValue::new()),
                )
                .child(ProgressTrack::new().child(ProgressIndicator::new()))
                .into_any_element()
        },
    }),
    Block::H3("With Formatted Value"),
    Block::Preview(Preview {
        id: "progress-formatted",
        width: Some(256.),
        code: r#"// p-progress-3
Progress::new(Some(502.))
    .max(512.)
    .child(div().flex().items_center().justify_between().gap(px(8.))
        .child(ProgressLabel::new("Upload"))
        .child(ProgressValue::new()
            .format(|_formatted, value| format!("{} / 512", value.unwrap_or(0.)).into())))
    .child(ProgressTrack::new().child(ProgressIndicator::new()))"#,
        render: |_, _, _| {
            Progress::new(Some(502.))
                .max(512.)
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap(px(8.))
                        .child(ProgressLabel::new("Upload"))
                        .child(ProgressValue::new().format(|_formatted, value| {
                            format!("{} / 512", value.unwrap_or(0.)).into()
                        })),
                )
                .child(ProgressTrack::new().child(ProgressIndicator::new()))
                .into_any_element()
        },
    }),
    Block::H3("Without a Value"),
    Block::Text(
        "Not part of coss ui, where a progress without a value is just the track. With `indeterminate_motion`, a third of the track slides across it in a loop. When a value arrives, that piece turns into the bar. With reduced motion, the whole track is filled and still. `indeterminate_text` is what a screen reader hears in place of the percentage.",
    ),
    Block::Preview(Preview {
        id: "progress-indeterminate",
        width: Some(256.),
        code: r#"Progress::new(None)
    .id("signing-in")
    .indeterminate_motion(true)
    .accessibility_label("Signing in")
    .indeterminate_text("Waiting for the browser")
    .child(ProgressTrack::new().h(px(4.)).child(ProgressIndicator::new())) // gpui: 4 px tall"#,
        render: |_, _, _| {
            Progress::new(None)
                .id("progress-indeterminate-bar")
                .indeterminate_motion(true)
                .accessibility_label("Signing in")
                .indeterminate_text("Waiting for the browser")
                .child(
                    ProgressTrack::new()
                        .h(px(4.)) // gpui: exemplo da extensão, sem original
                        .child(ProgressIndicator::new()),
                )
                .into_any_element()
        },
    }),
    Block::H2("Not ported"),
    Block::Bullets(&[
        "`format` and `locale` (`Intl.NumberFormat` options): the value is always a whole percentage in English, or the text from `ProgressValue::format`.",
        "`aria-labelledby` from `ProgressLabel`: GPUI has no label association; give the progress the same text with `accessibility_label`.",
        "The `data-progressing`, `data-complete` and `data-indeterminate` attributes: no coss class uses them.",
    ]),
];
