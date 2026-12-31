//! `COSS_DOCS_BENCH_AI=N`: mede os componentes de agentes de IA (`src/ai/`),
//! `N` quadros por cena (`tools/dev.ps1 bench-ai` prepara tudo; a janela fica
//! fora da tela).
//!
//! Três medidas por cena:
//!
//! - **quadro inteiro**: montar, medir, pintar e entregar à placa de vídeo, pelo
//!   mesmo caminho da janela aberta (`WM_PAINT`), um logo depois do outro. É a
//!   vazão: quantos quadros o programa consegue produzir. O monitor mostra no
//!   máximo os dele, e o tempo da placa de vídeo só aparece aqui se ela não der
//!   conta (o `Present` é sem espera);
//! - **só CPU**: montar, medir e pintar, sem entregar;
//! - **no ritmo do monitor**: a janela solta por dois segundos. Conta os quadros
//!   que faltaram e os que atrasaram em relação ao intervalo **do monitor**.
//!   Quadros por segundo altos não dizem nada sobre isto. A hora anotada é a do fim
//!   da pintura: um atraso depois dela, na composição do Windows, não aparece.
//!
//! A bancada pede um quadro atrás do outro em toda cena, também na que já parou: o
//! consumo daqui é o de uma peça se mexendo. O de repouso se mede no app aberto.
//!
//! O que se move de um quadro para o outro (saltos, paradas) não está aqui: é
//! conferido sem janela, com o relógio simulado (os roteiros `ai-smooth-*`).

use std::cell::RefCell;
use std::rc::Rc;
use std::time::{Duration, Instant};

use coss_gpui::kit::{
    AnyElement, App, AppContext as _, Context, InteractiveElement as _, IntoElement,
    ParentElement as _, Render, Styled as _, Window, WindowOptions, canvas, div, px,
};
use coss_gpui::{
    ActiveTheme as _, AgentBot, AgentPlan, AgentQuestion, AgentQuestions, AgentStatus, AgentTask,
    BotMood, CodeBlock, CodeDiff, ComposerVoice, ContextUsage, DictationState, LiveTranscript,
    MatrixLoader, MatrixPattern, Reasoning, ScrollArea, Shimmer, StatusSpinner, StreamingText,
    Terminal, ThinkingStates, ToolCall, ToolStatus, Trace, VoiceCall, VoiceCaption, VoiceLevel,
    VoiceOrb, VoiceState, VoiceWave,
};

use crate::bench_sort::stats;

pub fn frames() -> Option<usize> {
    let frames: usize = std::env::var("COSS_DOCS_BENCH_AI").ok()?.parse().ok()?;
    Some(frames.max(10))
}

/// O texto que já teria chegado, a `rate` letras por segundo, em blocos.
fn arrived(text: &str, at: Duration, rate: f32) -> String {
    let count = (at.as_secs_f32() * rate) as usize / 24 * 24;
    text.chars().take(count).collect()
}

fn long_text(paragraphs: usize) -> String {
    "The pipeline installs with a frozen lockfile, which stops when the manifest and the lockfile disagree. If the last commit raised a version and left the lockfile alone, that alone explains the failure.\n\n"
        .repeat(paragraphs)
}

/// Um programa que escreve muito, com cores.
fn long_output(lines: usize) -> String {
    (0..lines)
        .map(|ix| format!("test case_{ix:05} ... \u{1b}[32mok\u{1b}[0m\n"))
        .collect()
}

/// O que as cenas usam a cada quadro, montado uma vez: o app também não monta o
/// texto da resposta de novo a cada quadro.
struct Data {
    long: String,
    code: coss_gpui::kit::SharedString,
    /// O mesmo código com uma linha trocada a cada cem.
    changed: coss_gpui::kit::SharedString,
    output: Vec<coss_gpui::kit::SharedString>,
}

type Scene = (&'static str, fn(&Data, Duration) -> AnyElement);

const SCENES: &[Scene] = &[
    ("janela vazia", |_, _| div().into_any_element()),
    ("StatusSpinner", |_, _| {
        StatusSpinner::new("s", AgentStatus::Running).into_any_element()
    }),
    ("Shimmer", |_, _| {
        Shimmer::new("Reading the project").into_any_element()
    }),
    ("MatrixLoader 5x5", |_, _| {
        MatrixLoader::new().size(40.).into_any_element()
    }),
    ("MatrixLoader, 7 de 16x16", |_, _| {
        div()
            .flex()
            .children(
                MatrixPattern::ALL
                    .map(|pattern| MatrixLoader::new().pattern(pattern).size(64.).grid(16)),
            )
            .into_any_element()
    }),
    ("ThinkingStates", |_, _| {
        ThinkingStates::new("t")
            .states(["Thinking", "Reading files", "Writing"])
            .interval(Duration::from_millis(400))
            .into_any_element()
    }),
    ("StreamingText, resposta curta", |data, at| {
        StreamingText::new("st", arrived(&data.long[..1000], at, 400.))
            .streaming(true)
            .caret(true)
            .into_any_element()
    }),
    ("StreamingText, 40 mil letras", |data, at| {
        let start = data.long.len() - 2000;
        let text = format!(
            "{}{}",
            &data.long[..start],
            arrived(&data.long[start..], at, 400.)
        );
        StreamingText::new("sl", text)
            .streaming(true)
            .caret(true)
            .into_any_element()
    }),
    (
        "StreamingText com trechos, 2 mil parágrafos",
        |data, at| {
            let text = format!(
                "{}{}",
                "See file.rs:1 and then go on with the rest of it.\n".repeat(2000),
                arrived(&data.long[..2000], at, 400.)
            );
            let links = (0..2000).map(|ix| ix * 50 + 4..ix * 50 + 13);
            StreamingText::new("sr", text)
                .streaming(true)
                .links(links, |_, _, _, _| {})
                .into_any_element()
        },
    ),
    (
        "StreamingText com trechos, um parágrafo de 100 mil letras",
        |data, at| {
            let text = format!(
                "{}{}",
                "a word and one more ".repeat(5000),
                arrived(&data.long[..2000], at, 400.)
            );
            StreamingText::new("sp", text)
                .streaming(true)
                .links([], |_, _, _, _| {})
                .into_any_element()
        },
    ),
    ("Reasoning, pensando", |data, at| {
        Reasoning::new("r", arrived(&data.long[..8000], at, 600.))
            .streaming(true)
            .into_any_element()
    }),
    ("Trace, 12 passos, 2 rodando", |_, _| steps(12, 6)),
    ("Trace, 60 passos rodando", |_, _| steps(60, 1)),
    ("parte: 60 StatusSpinner", |_, _| {
        div()
            .children((0..60usize).map(|ix| StatusSpinner::new(("ps", ix), AgentStatus::Running)))
            .into_any_element()
    }),
    ("parte: 60 Shimmer", |_, _| {
        div()
            .children((0..60usize).map(|ix| Shimmer::new(format!("Reading file number {ix}"))))
            .into_any_element()
    }),
    ("parte: 60 TraceLine prontas", |_, _| {
        Trace::new()
            .children((0..60usize).map(|ix| {
                coss_gpui::TraceLine::new(("pl", ix), format!("Reading file number {ix}"))
                    .icon(coss_gpui::IconName::Globe)
            }))
            .into_any_element()
    }),
    ("parte: 60 Collapsible vazios", |_, _| {
        div()
            .children((0..60usize).map(|ix| {
                coss_gpui::Collapsible::new(("pc", ix)).content(|state, _, _| {
                    div()
                        .child(state.trigger("t").child("Reading"))
                        .child(state.panel())
                })
            }))
            .into_any_element()
    }),
    ("parte: 60 TraceCollapsible prontas", |_, _| {
        Trace::new()
            .children((0..60usize).map(|ix| {
                coss_gpui::TraceCollapsible::new(
                    ("pt", ix),
                    coss_gpui::TraceLine::new(("ptl", ix), format!("Reading file number {ix}"))
                        .icon(coss_gpui::IconName::Globe),
                )
                .child("ok")
            }))
            .into_any_element()
    }),
    ("Terminal, 200 linhas chegando", |data, at| {
        Terminal::new("tm", "cargo test")
            .output(data.output[(at.as_millis() / 10) as usize % 200].clone())
            .running(true)
            .into_any_element()
    }),
    ("Terminal, 5 mil linhas", |data, _| {
        Terminal::new("tl", "cargo test")
            .output(data.output[200].clone())
            .running(true)
            .into_any_element()
    }),
    ("Terminal, 5 mil linhas crescendo", |data, at| {
        // Vinte linhas novas a cada 20 ms.
        let full = &data.output[200];
        let line = full.len() / 5000;
        let end = (4000 + at.as_millis() as usize % 1000) / 20 * 20 * line;
        Terminal::new("tg", "cargo test")
            .output(full[..end].to_string())
            .running(true)
            .into_any_element()
    }),
    ("CodeBlock, 2 mil linhas", |data, _| {
        CodeBlock::new("cb", data.code.clone())
            .title("main.rs")
            .into_any_element()
    }),
    ("AgentBot 180 px", |_, _| {
        AgentBot::new("bot").size(180.).into_any_element()
    }),
    ("AgentBot, trabalhando", |_, _| {
        AgentBot::new("bw")
            .mood(BotMood::Working)
            .size(180.)
            .into_any_element()
    }),
    ("AgentBot, 30 de uma vez", |_, _| {
        div()
            .flex()
            .flex_wrap()
            .children((0..30usize).map(|ix| {
                AgentBot::new(("bm", ix))
                    .mood(BotMood::ALL[ix % 10])
                    .size(56.)
            }))
            .into_any_element()
    }),
    ("VoiceOrb 220 px", |_, at| {
        VoiceOrb::new("orb", VoiceState::Speaking)
            .level(&loud(at))
            .size(220.)
            .into_any_element()
    }),
    ("VoiceWave, faixa inteira", |_, at| {
        VoiceWave::new("wave", &loud(at))
            .height(48.)
            .into_any_element()
    }),
    ("ComposerVoice, ditando", |_, at| {
        div()
            .flex()
            .child(ComposerVoice::new("dic", DictationState::Listening, &loud(at)).elapsed(at))
            .into_any_element()
    }),
    ("ComposerVoice, abrindo e fechando", |_, at| {
        // Troca de estado a cada 300 ms: a faixa nunca para.
        let state = match at.as_millis() / 300 % 3 {
            0 => DictationState::Listening,
            1 => DictationState::Transcribing,
            _ => DictationState::Idle,
        };
        div()
            .flex()
            .child(ComposerVoice::new("swap", state, &loud(at)).elapsed(at))
            .into_any_element()
    }),
    ("CodeDiff, 2 mil linhas", |data, _| {
        CodeDiff::new("diff", data.code.clone(), data.changed.clone())
            .context(400)
            .into_any_element()
    }),
    ("CodeDiff, arquivo novo de 5 mil linhas", |data, _| {
        CodeDiff::new("new", "", data.output[200].clone()).into_any_element()
    }),
    ("AgentQuestions", |_, _| {
        AgentQuestions::new(
            "ask",
            [AgentQuestion::new("Which tests should I write first?")
                .option_with("Unit tests", "Small and fast, one function at a time.")
                .option_with("End to end", "The whole path, as a person would do it.")
                .option("Both")],
        )
        .into_any_element()
    }),
    ("VoiceCaption, falando", |data, at| {
        let spoken = at.as_millis() as usize * 17 / 1000;
        VoiceCaption::new("cap", VoiceState::Speaking, &loud(at))
            .text(data.long[..4000].to_string(), spoken)
            .into_any_element()
    }),
    ("LiveTranscript, 6 mil letras", |data, at| {
        let text = arrived(&data.long[..6000], at + Duration::from_secs(14), 400.);
        let settled = text.len().saturating_sub(40);
        LiveTranscript::new("live", text)
            .settled(settled)
            .caret(&loud(at))
            .into_any_element()
    }),
    ("VoiceCall", |data, at| {
        VoiceCall::new("call", "Nova")
            .state(VoiceState::Speaking)
            .level(&loud(at))
            .elapsed(at)
            .caption("turn", arrived(&data.long[..400], at, 60.), true)
            .into_any_element()
    }),
    ("conversa: tudo junto", |data, at| {
        div()
            .flex()
            .flex_col()
            .gap(px(16.))
            .child(
                Trace::new()
                    .child(
                        Reasoning::new("cr", arrived(&data.long[..4000], at, 400.)).streaming(true),
                    )
                    .child(ToolCall::new("c1", "Read 12 files").output("ok"))
                    .child(ToolCall::new("c2", "Searching").status(ToolStatus::Running)),
            )
            .child(
                AgentPlan::new("cp", "Migrate the dialog").tasks((0..5).map(|ix| {
                    AgentTask::new(
                        format!("Step {ix}"),
                        if ix == 2 {
                            AgentStatus::Running
                        } else {
                            AgentStatus::Complete
                        },
                    )
                })),
            )
            .child(
                Terminal::new("ct", "cargo test")
                    .output(data.output[199].clone())
                    .running(true)
                    .max_height(120.),
            )
            .child(
                StreamingText::new("cs", arrived(&data.long[..4000], at, 400.))
                    .streaming(true)
                    .caret(true),
            )
            .child(ContextUsage::new("cu", 84_000, 200_000))
            .into_any_element()
    }),
];

/// Um microfone de mentira.
fn loud(at: Duration) -> VoiceLevel {
    let level = VoiceLevel::new();
    level.set(0.5 + 0.5 * (at.as_secs_f32() * 13.).sin());
    level
}

fn steps(count: usize, every: usize) -> AnyElement {
    Trace::new()
        .children((0..count).map(|ix| {
            ToolCall::new(("step", ix), format!("Reading file number {ix}"))
                .status(if ix % every == 0 {
                    ToolStatus::Running
                } else {
                    ToolStatus::Complete
                })
                .output("42 lines")
        }))
        .into_any_element()
}

struct Bench {
    data: Data,
    scene: usize,
    started: Instant,
    /// O começo da montagem e o fim da pintura de cada quadro.
    painted: Rc<RefCell<Vec<(Instant, Instant)>>>,
}

impl Render for Bench {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // Toda cena anda: também a que só tem texto parado.
        window.request_animation_frame();
        let painted = self.painted.clone();
        let begun = Instant::now();
        div()
            .size_full()
            .bg(cx.theme().background)
            .text_color(cx.theme().foreground)
            .font_family(coss_gpui::FONT_SANS)
            .text_size(px(14.))
            .line_height(px(22.))
            .child(
                ScrollArea::new("bench-scroll")
                    .vertical(true)
                    .size_full()
                    .child(
                        div()
                            .id(("scene", self.scene))
                            .w(px(640.))
                            .p(px(24.))
                            .child((SCENES[self.scene].1)(&self.data, self.started.elapsed())),
                    ),
            )
            .child(
                canvas(
                    |_, _, _| {},
                    move |_, _, _, _| painted.borrow_mut().push((begun, Instant::now())),
                )
                .absolute()
                .size(px(1.)),
            )
    }
}

pub fn open(frames: usize, options: WindowOptions, title: Option<String>, cx: &mut App) {
    let window = coss_gpui::kit::open_window(options, cx, move |_, cx| {
        let line = "    let value = compute(index, &mut state, Options::default());\n";
        let output = (1..=200).map(|n| long_output(n).into());
        cx.new(|_| Bench {
            data: Data {
                long: long_text(200),
                code: line.repeat(2000).into(),
                changed: (line.repeat(99) + "    let value = changed(index);\n")
                    .repeat(20)
                    .into(),
                output: output.chain([long_output(5000).into()]).collect(),
            },
            scene: 0,
            started: Instant::now(),
            painted: Rc::default(),
        })
    });
    cx.spawn(async move |cx| {
        let (window, bench) = window.await.expect("não foi possível abrir a janela");
        let title = title.expect("a bancada precisa de COSS_DOCS_OFFSCREEN");
        crate::offscreen::park(&title, 720., 900.);
        cx.background_executor()
            .timer(Duration::from_millis(600))
            .await;
        let painted = cx.update(|cx| bench.read(cx).painted.clone());
        let only = std::env::var("COSS_DOCS_BENCH_ONLY").unwrap_or_default();
        // `COSS_DOCS_BENCH_HOLD=8`: mais tempo por cena, para medir a placa de vídeo
        // por fora.
        let hold = std::env::var("COSS_DOCS_BENCH_HOLD")
            .ok()
            .and_then(|secs| secs.parse().ok())
            .map_or(Duration::from_secs(2), Duration::from_secs);
        let mut text = String::new();
        for (scene, (name, _)) in SCENES.iter().enumerate() {
            if !name.contains(&only) {
                continue;
            }
            bench.update(cx, |bench, cx| {
                bench.scene = scene;
                bench.started = Instant::now();
                cx.notify();
            });
            text += &format!("\n{name}\n");
            // O primeiro quadro: a conta que só se faz uma vez (as linhas de um diff, a
            // medida de um texto) não aparece nas médias.
            let first = Instant::now();
            crate::offscreen::repaint(&title);
            let first = first.elapsed().as_secs_f64() * 1000.;
            text += &format!("  primeiro quadro: {first:.1} ms\n");
            // Fora do `update`: o quadro pedido aqui entra no App de novo, como
            // o do sistema.
            let real = |count: usize| -> Vec<f64> {
                (0..count)
                    .map(|_| {
                        let start = Instant::now();
                        crate::offscreen::repaint(&title);
                        start.elapsed().as_secs_f64() * 1000.
                    })
                    .collect()
            };
            real(200);
            painted.borrow_mut().clear();
            let times = real(frames);
            let drawn = painted.borrow().len();
            text += &stats("  quadro inteiro", times);
            if drawn < frames {
                text += &format!("  ATENÇÃO: só {drawn} de {frames} quadros foram desenhados\n");
            }
            let cpu = window
                .update(cx, |_, window, cx| {
                    (0..frames / 2)
                        .map(|_| {
                            window.refresh();
                            let start = Instant::now();
                            window.draw(cx).clear(cx);
                            start.elapsed().as_secs_f64() * 1000.
                        })
                        .collect::<Vec<_>>()
                })
                .unwrap_or_default();
            text += &stats("  só CPU        ", cpu);
            // Os pedidos de quadro que a medida acima juntou são atendidos aqui, e
            // não no meio da próxima.
            let _ = real(20);
            let monitor = window
                .update(cx, |_, window, cx| window.refresh_interval(cx))
                .ok()
                .flatten()
                .unwrap_or(Duration::from_secs_f64(1. / 60.));
            bench.update(cx, |bench, _| bench.started = Instant::now());
            cx.background_executor()
                .timer(Duration::from_millis(100))
                .await;
            let from = Instant::now();
            painted.borrow_mut().clear();
            let spent = cpu_time();
            cx.background_executor().timer(hold).await;
            let spent = (cpu_time() - spent).as_secs_f64() / from.elapsed().as_secs_f64();
            text += &cadence(from, &painted.borrow(), Instant::now(), monitor);
            text += &format!(
                "  consumo no ritmo do monitor: {:.1}% de um núcleo\n",
                spent * 100.
            );
        }
        text += &window
            .update(cx, |_, window, cx| {
                format!(
                    "\njanela de {:?} a {}x; monitor: {:?} entre quadros\n",
                    window.viewport_size(),
                    window.scale_factor(),
                    window.refresh_interval(cx)
                )
            })
            .unwrap_or_default();
        if let Some(path) = std::env::var_os("COSS_DOCS_BENCH_OUT") {
            std::fs::write(path, text).ok();
        }
        cx.update(|cx| cx.quit());
    })
    .detach();
}

/// O tempo de CPU que o processo inteiro já gastou, somados os núcleos.
#[cfg(windows)]
fn cpu_time() -> Duration {
    use std::ffi::c_void;
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetCurrentProcess() -> *mut c_void;
        fn GetProcessTimes(
            process: *mut c_void,
            created: *mut u64,
            exited: *mut u64,
            kernel: *mut u64,
            user: *mut u64,
        ) -> i32;
    }
    let (mut created, mut exited, mut kernel, mut user) = (0, 0, 0, 0);
    // SAFETY: os quatro ponteiros são de variáveis locais do tamanho de um FILETIME.
    unsafe {
        GetProcessTimes(
            GetCurrentProcess(),
            &mut created,
            &mut exited,
            &mut kernel,
            &mut user,
        );
    }
    // Em unidades de 100 ns.
    Duration::from_nanos((kernel + user) * 100)
}

#[cfg(not(windows))]
fn cpu_time() -> Duration {
    Duration::ZERO
}

/// Quantos dos quadros que o monitor pediu faltaram, e quantos chegaram mais de
/// meio intervalo atrasados. As pontas contam: uma pausa antes do primeiro também é
/// uma pausa.
fn cadence(from: Instant, at: &[(Instant, Instant)], to: Instant, monitor: Duration) -> String {
    let ends: Vec<Instant> = at.iter().map(|(_, end)| *end).collect();
    let all: Vec<Instant> = [&[from], &ends[..], &[to]].concat();
    // O quadro mais demorado de montar e pintar: separa o que é trabalho nosso do
    // que é espera do sistema.
    let (slowest, when) = at
        .iter()
        .map(|(begun, end)| (*end - *begun, *begun - from))
        .max()
        .unwrap_or_default();
    let gaps: Vec<f64> = all
        .windows(2)
        .map(|w| (w[1] - w[0]).as_secs_f64() * 1000.)
        .collect();
    let monitor = monitor.as_secs_f64() * 1000.;
    let wanted = ((to - from).as_secs_f64() * 1000. / monitor) as usize;
    let late = gaps.iter().filter(|gap| **gap > monitor * 1.5).count();
    let longest = gaps.iter().copied().fold(0., f64::max);
    format!(
        "  no ritmo do monitor: {} de {wanted} quadros, {late} atrasados, o maior intervalo {longest:.1} ms (o do monitor: {monitor:.1}); o quadro mais demorado, {:.1} ms aos {} ms\n",
        at.len(),
        slowest.as_secs_f64() * 1000.,
        when.as_millis()
    )
}
