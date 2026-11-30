//! Portão sem janela (recurso `headless`, decisão do usuário de 30/11/2026):
//! os roteiros de [`crate::script`] num `TestAppContext` do GPUI, sem janela
//! nem placa de vídeo, com o relógio simulado (o tempo só anda quando o
//! laço manda: 16 ms por quadro enquanto algo anima, ou direto até o próximo
//! temporizador do roteiro) e com as medidas de texto do DirectWrite (as
//! mesmas quebras de linha e alturas da janela real; o modo sem janela do
//! GPUI usaria medidas falsas).
//!
//! Cada roteiro roda numa linha de execução própria, com o próprio
//! aplicativo, relógio, medidas e variáveis ([`crate::script::set_vars`]):
//! vários ao mesmo tempo no mesmo processo. Os passos que medem pixels
//! (`ink`, [`crate::script::PIXEL_STEPS`]) ficam com a janela real.
//!
//! Quem usa (a documentação, um aplicativo) diz como montar a janela
//! ([`Scenario::build`]) e o que iniciar ([`Scenario::init`]); o resultado
//! são as mesmas linhas `script: …` que o portão de janela lê.

use std::path::PathBuf;
use std::rc::Rc;
use std::sync::Arc;
use std::time::{Duration, Instant};

use gpui::{Platform as _, TestAppContext, TestDispatcher};

use crate::kit::{
    AnyView, App, AppContext as _, Bounds, Context, IntoElement, Pixels, Render, Size, Window,
    WindowBounds, WindowOptions, point, px,
};
use crate::script::{BuildRoot, ScriptConfig};

/// Um roteiro a rodar sem janela.
#[derive(Clone)]
pub struct Scenario {
    /// O nome (o mesmo do portão de janela).
    pub name: String,
    /// Os passos.
    pub script: String,
    /// As variáveis da página ([`crate::script::var`]), desta linha de
    /// execução.
    pub vars: Vec<(String, String)>,
}

/// O resultado de um roteiro sem janela.
#[derive(Debug, Clone)]
pub struct Run {
    pub name: String,
    /// As linhas `script: ...` (o que o portão de janela lê).
    pub lines: Vec<String>,
    /// Voltas do laço (quadros ou saltos até o próximo temporizador).
    pub frames: usize,
    /// O tempo simulado do roteiro.
    pub simulated: Duration,
    /// Quanto tempo levou de verdade.
    pub wall: Duration,
    /// O roteiro não terminou (prazo simulado de 180 s).
    pub timed_out: bool,
}

impl Run {
    /// As linhas de falha (`FALHOU`, pânico).
    pub fn failures(&self) -> Vec<&String> {
        self.lines
            .iter()
            .filter(|l| l.contains("FALHOU") || l.contains("panicked"))
            .collect()
    }
}

/// Como montar a janela de um roteiro: o que iniciar no aplicativo (temas,
/// textos) e a raiz.
pub struct Host {
    /// Chamado uma vez no aplicativo de teste, depois de `kit::init` e
    /// `coss_gpui::init`.
    pub init: Rc<dyn Fn(&mut App)>,
    /// A raiz da janela (a mesma do `ScriptConfig::build`).
    pub build: BuildRoot,
    /// O tamanho da janela (a do portão de janela).
    pub size: Size<Pixels>,
}

/// A raiz da janela de teste: só desenha a raiz de quem usa.
struct HostRoot(AnyView);

impl Render for HostRoot {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        self.0.clone()
    }
}

/// Roda um roteiro num `TestAppContext` novo, nesta linha de execução.
pub fn run(app: &Host, scenario: &Scenario, seed: u64) -> Run {
    let started = Instant::now();
    let vars: Vec<(&str, &str)> = scenario
        .vars
        .iter()
        .map(|(k, v)| (k.as_str(), v.as_str()))
        .collect();
    crate::script::set_vars(&vars);
    crate::probe::enable();
    crate::script::take_log();
    let text = text_system();
    let dispatcher = TestDispatcher::new(seed);
    let cx = TestAppContext::build_with_text_system(dispatcher.clone(), None, text);
    // As animações do coss andam com o relógio simulado.
    let executor = cx.executor();
    crate::clock::set_source(Some(Box::new(move || executor.now())));
    let script = scenario.script.clone();
    let build = app.build.clone();
    let init = app.init.clone();
    let size = app.size;
    let window = cx.update(|cx| {
        crate::kit::init(cx);
        crate::init(cx);
        init(cx);
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(Bounds {
                origin: point(px(0.), px(0.)),
                size,
            })),
            focus: true,
            ..Default::default()
        };
        let root = build.clone();
        crate::kit::open_window(options, cx, move |window, cx| {
            crate::script::start(
                window,
                cx,
                ScriptConfig {
                    script: Some(script),
                    build: Some(build.clone()),
                    marker_dir: PathBuf::from("target").join("parity"),
                    settle: Duration::from_millis(6000),
                    headless: true,
                    ..Default::default()
                },
            );
            let view = root(None, window, cx);
            cx.new(|_| HostRoot(view))
        })
        .map(|(window, _)| window)
    });
    let mut frames = 0;
    let mut simulated = Duration::ZERO;
    let mut timed_out = true;
    if let Ok(window) = window {
        let start_clock = cx.executor().now();
        while simulated < Duration::from_secs(180) {
            let animating = cx
                .update(|cx| {
                    cx.update_window(window, |_, window, cx| window.simulate_next_frame(cx))
                })
                .ok();
            let Some(animating) = animating else {
                timed_out = false;
                break;
            };
            cx.run_until_parked();
            frames += 1;
            // Sem animação, o próximo temporizador (a espera do roteiro):
            // nada muda sem quadro pedido. Com animação, o quadro seguinte.
            if animating > 0 || !dispatcher.advance_clock_to_next_timer() {
                dispatcher.advance_clock(Duration::from_millis(16));
            }
            simulated = cx.executor().now() - start_clock;
        }
    }
    crate::clock::set_source(None);
    crate::script::set_vars(&[]);
    cx.update(|cx| cx.quit());
    Run {
        name: scenario.name.clone(),
        lines: crate::script::take_log(),
        frames,
        simulated,
        wall: started.elapsed(),
        timed_out,
    }
}

/// Roda os roteiros, até `jobs` ao mesmo tempo, cada um numa linha de
/// execução nova (o estado guardado por linha de execução, como as reações e
/// o áudio do exemplo, não passa de um roteiro para outro: como o processo
/// novo de cada roteiro do portão de janela). `make_app` monta o [`Host`] em
/// cada linha (as raízes não atravessam linhas). Devolve na ordem dada.
pub fn run_all(
    scenarios: &[Scenario],
    jobs: usize,
    make_app: impl Fn() -> Host + Send + Sync + 'static,
) -> Vec<Run> {
    let make_app = Arc::new(make_app);
    let mut pending: std::collections::VecDeque<(usize, Scenario)> =
        scenarios.iter().cloned().enumerate().collect();
    let mut active: Vec<std::thread::JoinHandle<(usize, Run)>> = Vec::new();
    let mut done: Vec<(usize, Run)> = Vec::new();
    while !pending.is_empty() || !active.is_empty() {
        while active.len() < jobs.max(1) {
            let Some((ix, scenario)) = pending.pop_front() else {
                break;
            };
            let make_app = make_app.clone();
            active.push(
                std::thread::Builder::new()
                    .stack_size(16 * 1024 * 1024)
                    .spawn(move || {
                        let outcome =
                            std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                                let app = make_app();
                                run(&app, &scenario, ix as u64)
                            }));
                        let run = outcome.unwrap_or_else(|panic| {
                            let message = panic
                                .downcast_ref::<String>()
                                .cloned()
                                .or_else(|| panic.downcast_ref::<&str>().map(|s| s.to_string()))
                                .unwrap_or_default();
                            Run {
                                name: scenario.name.clone(),
                                lines: vec![format!("script: FALHOU panicked: {message}")],
                                frames: 0,
                                simulated: Duration::ZERO,
                                wall: Duration::ZERO,
                                timed_out: false,
                            }
                        });
                        (ix, run)
                    })
                    .expect("linha de execução do portão"),
            );
        }
        let (finished, running): (Vec<_>, Vec<_>) =
            active.drain(..).partition(|handle| handle.is_finished());
        active = running;
        for handle in finished {
            if let Ok(result) = handle.join() {
                done.push(result);
            }
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    done.sort_by_key(|(ix, _)| *ix);
    done.into_iter().map(|(_, run)| run).collect()
}

/// Grava cada resultado em `dir/NOME.out.txt` (as linhas, como o portão de
/// janela grava a saída) e um resumo `dir/summary.tsv` (nome, segundos de
/// verdade, segundos simulados, voltas, prazo estourado).
pub fn write(dir: &std::path::Path, runs: &[Run]) -> std::io::Result<()> {
    std::fs::create_dir_all(dir)?;
    let mut summary = String::new();
    for run in runs {
        std::fs::write(
            dir.join(format!("{}.out.txt", run.name)),
            run.lines.join("\n"),
        )?;
        summary.push_str(&format!(
            "{}\t{:.1}\t{:.1}\t{}\t{}\n",
            run.name,
            run.wall.as_secs_f32(),
            run.simulated.as_secs_f32(),
            run.frames,
            run.timed_out
        ));
    }
    std::fs::write(dir.join("summary.tsv"), summary)
}

/// Os roteiros pedidos pelo portão (`GATE_SCENARIOS`, nomes separados por
/// vírgula; vazio: todos), quantas linhas de execução (`GATE_JOBS`,
/// padrão 6) e, para investigar, outros passos na mesma página
/// (`GATE_SCRIPT`).
pub fn selection(all: Vec<Scenario>) -> (Vec<Scenario>, usize) {
    let jobs = std::env::var("GATE_JOBS")
        .ok()
        .and_then(|j| j.parse().ok())
        .unwrap_or(6);
    let wanted: Vec<String> = std::env::var("GATE_SCENARIOS")
        .ok()
        .map(|list| {
            list.split(',')
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .collect()
        })
        .unwrap_or_default();
    let mut list: Vec<Scenario> = if wanted.is_empty() {
        all
    } else {
        all.into_iter()
            .filter(|s| wanted.contains(&s.name))
            .collect()
    };
    // `GATE_SCRIPT`: outros passos na mesma página (para investigar).
    if let Ok(script) = std::env::var("GATE_SCRIPT") {
        for scenario in &mut list {
            scenario.script = script.clone();
        }
    }
    (list, jobs)
}

/// O texto do DirectWrite (Windows); nas outras plataformas, o do GPUI de
/// teste.
#[cfg(windows)]
fn text_system() -> std::sync::Arc<dyn gpui::PlatformTextSystem> {
    gpui_windows::WindowsPlatform::new(false)
        .expect("DirectWrite")
        .text_system()
}

#[cfg(not(windows))]
fn text_system() -> std::sync::Arc<dyn gpui::PlatformTextSystem> {
    std::sync::Arc::new(gpui::NoopTextSystem::new())
}
