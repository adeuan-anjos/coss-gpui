//! `COSS_DOCS_BENCH_CHAT=N`: mede a conversa do [`ChatHistory`] com uma
//! conversa de teste grande (`COSS_DOCS_BENCH_MESSAGES`, padrão 100 000) e
//! mídias variadas, sem mouse, numa janela só da conversa. Use com
//! `COSS_DOCS_OFFSCREEN` e `GPUI_WINDOWS_CLOAKED` (a janela nunca aparece;
//! `tools/parity/chat-bench.ps1` já define tudo).
//!
//! Fases, cada uma com `N` quadros (a última com `N / 4`):
//! 1. **subir**: a lista sobe 48 px por quadro (uma rolagem rápida), buscando
//!    as páginas antigas;
//! 2. **citação**: salta para uma mensagem a 3/4 do começo (fora da janela
//!    carregada) e conta os quadros até ela estar à vista;
//! 3. **descer**: dali desce 48 px por quadro, buscando as páginas seguintes;
//! 4. **fim**: volta ao fim (recarrega a janela) e para.
//!
//! O tempo de um quadro vai do começo do `render` da janela até o fim da
//! pintura (um `canvas` pintado por último): o trabalho da CPU para montar,
//! medir e pintar. A memória é a do processo (conjunto de trabalho e
//! privada), lida no começo, no pico e no fim.

use std::cell::RefCell;
use std::rc::Rc;
use std::time::{Duration, Instant};

use coss_gpui::kit::{
    App, AppContext as _, Context, Entity, IntoElement, ParentElement, Render, Styled, Window,
    canvas, div, px,
};
use coss_gpui::{ActiveTheme as _, ChatHistory};

use crate::mock_chat::{self, MockSource};

/// Quanto a lista anda por quadro.
const STEP: f32 = 48.;

pub fn frames() -> Option<usize> {
    std::env::var("COSS_DOCS_BENCH_CHAT").ok()?.parse().ok()
}

fn messages() -> usize {
    std::env::var("COSS_DOCS_BENCH_MESSAGES")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(100_000)
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Phase {
    Up,
    Jump,
    Down,
    Latest,
}

impl Phase {
    fn name(self) -> &'static str {
        match self {
            Self::Up => "subir",
            Self::Jump => "citação",
            Self::Down => "descer",
            Self::Latest => "fim",
        }
    }
}

#[derive(Default)]
struct Samples {
    start: Option<Instant>,
    work: Vec<(Phase, f64)>,
    frame: usize,
    jump_frames: Option<usize>,
    jump_started: Option<Instant>,
    jump_ms: Option<f64>,
    target: u64,
    pages_before: usize,
    /// Subindo: a mensagem no alto da tela e onde ela estava; o quanto ela
    /// fugiu do esperado (o passo da rolagem), em geral e nos quadros em que
    /// uma página entrou.
    watch: Option<(u64, f32)>,
    last_len: usize,
    drift_max: f32,
    drift_on_load: f32,
    loads: usize,
    /// Quadros acima do orçamento de 144 Hz (6,94 ms): (fase, quadro, ms,
    /// mensagens, imagens no cache, imagens que chegaram ao desenho neste
    /// quadro).
    slow: Vec<(Phase, usize, f64, usize, usize, usize)>,
    /// Tempo entre o fim de uma pintura e o da seguinte (inclui apresentar o
    /// quadro e esperar a GPU): o que a pessoa sente como travada.
    /// A janela camuflada anda no ritmo que o sistema der. Um
    /// intervalo longo é o que passa de 1,5 × a mediana.
    intervals: Vec<(Phase, f64)>,
    last_paint: Option<Instant>,
    ready: usize,
    /// (fase, quadro, imagens novas) de cada quadro, para os intervalos longos.
    fresh: Vec<(Phase, usize, usize)>,
    /// Mensagens carregadas no fim de cada fase.
    loaded: Vec<(Phase, usize, bool, bool)>,
    peak_ws: u64,
    peak_private: u64,
    phase_frame: usize,
}

pub struct Bench {
    history: Entity<ChatHistory<MockSource>>,
    frames: usize,
    phase: Phase,
    samples: Rc<RefCell<Samples>>,
    memory_start: (u64, u64),
    generated: Duration,
}

impl Bench {
    pub fn new(frames: usize, cx: &mut Context<Self>) -> Self {
        let generated = Instant::now();
        mock_chat::media_dir();
        let count = messages();
        let history = cx.new(|cx| ChatHistory::new(MockSource::new(count, Duration::ZERO), cx));
        if let Some(mb) = std::env::var("COSS_DOCS_BENCH_BUDGET_MB")
            .ok()
            .and_then(|v| v.parse::<usize>().ok())
        {
            let images = history.read(cx).image_cache().clone();
            images.update(cx, |c, _| c.set_budget(mb * 1024 * 1024));
        }
        let generated = generated.elapsed();
        let samples = Samples {
            target: (count / 4) as u64,
            ..Default::default()
        };
        Self {
            history,
            frames,
            phase: Phase::Up,
            samples: Rc::new(RefCell::new(samples)),
            memory_start: memory(),
            generated,
        }
    }

    fn advance(&mut self, window: &mut Window, cx: &mut App) -> bool {
        let list = self.history.read(cx).list_state().clone();
        let mut samples = self.samples.borrow_mut();
        samples.frame += 1;
        samples.phase_frame += 1;
        let (images, ready) = {
            let cache = self.history.read(cx).image_cache().read(cx);
            (cache.len(), cache.ready())
        };
        let fresh = ready.saturating_sub(samples.ready);
        samples.ready = ready;
        if let Some((phase, ms)) = samples.work.last().copied()
            && ms > 6.94
        {
            let len = self.history.read(cx).len();
            let frame = samples.frame;
            samples.slow.push((phase, frame, ms, len, images, fresh));
        }
        let (phase, frame) = (self.phase, samples.frame);
        samples.fresh.push((phase, frame, fresh));
        if self.phase == Phase::Up {
            let h = self.history.read(cx);
            let len = h.len();
            let loaded = len != samples.last_len && samples.last_len != 0;
            if let Some((key, top)) = samples.watch
                && let Some(bounds) = h.index_of(&key).and_then(|ix| list.bounds_for_item(ix))
            {
                let drift = (f32::from(bounds.top()) - (top + STEP)).abs();
                samples.drift_max = samples.drift_max.max(drift);
                if loaded {
                    samples.drift_on_load = samples.drift_on_load.max(drift);
                    samples.loads += 1;
                }
            }
            samples.last_len = len;
            let ix = list.logical_scroll_top().item_ix;
            samples.watch = h
                .get(ix)
                .and_then(|m| list.bounds_for_item(ix).map(|b| (m.id, f32::from(b.top()))));
        }
        let (ws, private) = memory();
        samples.peak_ws = samples.peak_ws.max(ws);
        samples.peak_private = samples.peak_private.max(private);
        let quota = match self.phase {
            Phase::Latest => self.frames / 4,
            _ => self.frames,
        };
        match self.phase {
            Phase::Up => coss_gpui::scroll_area::scroll_list_by(&list, px(-STEP)),
            Phase::Down => coss_gpui::scroll_area::scroll_list_by(&list, px(STEP)),
            Phase::Jump => {
                if samples.phase_frame == 1 {
                    let target = samples.target;
                    samples.jump_started = Some(Instant::now());
                    drop(samples);
                    self.history.update(cx, |h, cx| {
                        h.jump_to(target, cx);
                    });
                    window.request_animation_frame();
                    return true;
                }
                if samples.jump_frames.is_none() {
                    let target = samples.target;
                    let visible = self
                        .history
                        .read(cx)
                        .index_of(&target)
                        .and_then(|ix| list.bounds_for_item(ix))
                        .is_some_and(|b| b.intersects(&list.viewport_bounds()));
                    if visible {
                        samples.jump_frames = Some(samples.phase_frame - 1);
                        samples.jump_ms = samples
                            .jump_started
                            .map(|s| s.elapsed().as_secs_f64() * 1000.);
                    }
                }
            }
            Phase::Latest => {
                if samples.phase_frame == 1 {
                    drop(samples);
                    self.history.update(cx, |h, cx| h.scroll_to_latest(cx));
                    window.request_animation_frame();
                    return true;
                }
            }
        }
        if samples.phase_frame >= quota {
            samples.phase_frame = 0;
            let h = self.history.read(cx);
            samples
                .loaded
                .push((self.phase, h.len(), h.at_start(), h.at_end()));
            self.phase = match self.phase {
                Phase::Up => Phase::Jump,
                Phase::Jump => Phase::Down,
                Phase::Down => Phase::Latest,
                Phase::Latest => return false,
            };
        }
        true
    }

    fn report(&self, cx: &App) {
        let mut text = String::new();
        macro_rules! out {
            ($($arg:tt)*) => {{
                text.push_str(&format!($($arg)*));
                text.push_str("
");
            }};
        }
        let samples = self.samples.borrow();
        let stats = |name: &str, values: Vec<f64>| -> String {
            let mut sorted = values;
            sorted.sort_by(f64::total_cmp);
            if sorted.is_empty() {
                return String::new();
            }
            let at = |p: f64| sorted[((sorted.len() - 1) as f64 * p) as usize];
            let mean = sorted.iter().sum::<f64>() / sorted.len() as f64;
            let over = sorted.iter().filter(|v| **v > 1000. / 144.).count();
            let over_240 = sorted.iter().filter(|v| **v > 1000. / 240.).count();
            format!(
                "{name}: média {mean:.2} ms, p50 {:.2}, p95 {:.2}, p99 {:.2}, máx {:.2}; {over} de {} acima de 6,94 ms (144 Hz), {over_240} acima de 4,17 ms (240 Hz)",
                at(0.5),
                at(0.95),
                at(0.99),
                sorted[sorted.len() - 1],
                sorted.len()
            )
        };
        out!(
            "conversa: {} mensagens geradas em {:.0} ms (com as imagens de teste)",
            messages(),
            self.generated.as_secs_f64() * 1000.
        );
        for phase in [Phase::Up, Phase::Jump, Phase::Down, Phase::Latest] {
            let values: Vec<f64> = samples
                .work
                .iter()
                .skip(1)
                .filter(|(p, _)| *p == phase)
                .map(|(_, v)| *v)
                .collect();
            let line = stats(phase.name(), values);
            out!("{line}");
        }
        for phase in [Phase::Up, Phase::Jump, Phase::Down, Phase::Latest] {
            let values: Vec<f64> = samples
                .intervals
                .iter()
                .skip(1)
                .filter(|(p, _)| *p == phase)
                .map(|(_, v)| *v)
                .collect();
            let line = stats(&format!("intervalo {}", phase.name()), values);
            out!("{line}");
        }
        let mut sorted: Vec<f64> = samples.intervals.iter().map(|(_, v)| *v).collect();
        sorted.sort_by(f64::total_cmp);
        let median = sorted.get(sorted.len() / 2).copied().unwrap_or(0.);
        // `intervals[i]` termina na pintura do quadro `i + 2` (o primeiro não
        // tem anterior); `fresh[j]` é do quadro `j + 1`.
        let long: Vec<_> = samples
            .intervals
            .iter()
            .enumerate()
            .skip(1)
            .filter(|(_, (_, ms))| *ms > median * 1.5)
            .collect();
        out!(
            "intervalos longos (acima de 1,5 × a mediana de {median:.1} ms): {}",
            long.len()
        );
        for (i, (phase, ms)) in long.iter().take(12) {
            let fresh = samples.fresh.get(*i).map_or(0, |f| f.2);
            out!(
                "intervalo longo: {} #{} {ms:.1} ms, {fresh} imagens novas no quadro",
                phase.name(),
                i + 2
            );
        }
        out!(
            "subir: {} páginas entraram; a mensagem no alto andou no máximo {:.2} px fora do passo nesses quadros ({:.2} px em qualquer quadro)",
            samples.loads,
            samples.drift_on_load,
            samples.drift_max
        );
        for (phase, frame, ms, len, images, fresh) in samples.slow.iter().take(12) {
            out!(
                "quadro lento: {} #{frame} {ms:.1} ms, {len} mensagens, {images} imagens no cache, {fresh} novas no quadro",
                phase.name()
            );
        }
        for (phase, len, start, end) in &samples.loaded {
            out!(
                "{}: {len} mensagens carregadas no fim{}{}",
                phase.name(),
                if *start { ", começo da conversa" } else { "" },
                if *end {
                    ", fim da conversa"
                } else {
                    ", longe do fim"
                }
            );
        }
        match (samples.jump_frames, samples.jump_ms) {
            (Some(frames), Some(ms)) => out!(
                "citação: mensagem {} à vista em {frames} quadros ({ms:.0} ms)",
                samples.target
            ),
            _ => out!("citação: a mensagem {} não ficou à vista", samples.target),
        }
        let history = self.history.read(cx);
        let images = history.image_cache().read(cx);
        out!(
            "janela: {} mensagens carregadas; cache de imagens: {} imagens, {:.0} MB",
            history.len(),
            images.len(),
            images.bytes() as f64 / 1e6
        );
        let (ws, private) = memory();
        let mb = |b: u64| b as f64 / 1e6;
        out!(
            "memória (conjunto de trabalho / privada): início {:.0}/{:.0} MB, pico {:.0}/{:.0} MB, fim {:.0}/{:.0} MB",
            mb(self.memory_start.0),
            mb(self.memory_start.1),
            mb(samples.peak_ws),
            mb(samples.peak_private),
            mb(ws),
            mb(private)
        );
        let _ = samples.pages_before;
        // O programa é de janela: o relatório vai para o arquivo pedido.
        match std::env::var_os("COSS_DOCS_BENCH_OUT") {
            Some(path) => {
                std::fs::write(path, text).ok();
            }
            None => print!("{text}"),
        }
    }
}

impl Render for Bench {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.samples.borrow_mut().start = Some(Instant::now());
        let entity = self.history.clone();
        let rows = self.history.clone();
        let probe = cx.entity().downgrade();
        let samples = self.samples.clone();
        let phase = self.phase;
        div()
            .size_full()
            .flex()
            .flex_col()
            .bg(cx.theme().background)
            .text_color(cx.theme().foreground)
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .w(px(720.))
                    .child(ChatHistory::conversation(
                        &entity,
                        "bench-chat",
                        "Bench conversation",
                        "Jump to latest",
                        move |row, window, cx| mock_chat::render_row(&rows, None, row, window, cx),
                    )),
            )
            .child(
                canvas(
                    |_, _, _| {},
                    move |_, _, window, cx| {
                        let now = Instant::now();
                        {
                            let mut s = samples.borrow_mut();
                            if let Some(start) = s.start.take() {
                                s.work.push((phase, (now - start).as_secs_f64() * 1000.));
                            }
                            if let Some(last) = s.last_paint.replace(now) {
                                s.intervals
                                    .push((phase, (now - last).as_secs_f64() * 1000.));
                            }
                        }
                        let Some(bench) = probe.upgrade() else {
                            return;
                        };
                        let more = bench.update(cx, |bench, cx| bench.advance(window, cx));
                        if more {
                            window.request_animation_frame();
                        } else {
                            bench.read(cx).report(cx);
                            // Fora do desenho: sair no meio da pintura não fecha limpo.
                            window.defer(cx, |_, cx| cx.quit());
                        }
                    },
                )
                .size_0(),
            )
    }
}

/// Conjunto de trabalho e memória privada do processo, em bytes.
#[cfg(windows)]
fn memory() -> (u64, u64) {
    #[repr(C)]
    #[derive(Default)]
    struct Counters {
        cb: u32,
        page_fault_count: u32,
        peak_working_set: usize,
        working_set: usize,
        quota_peak_paged: usize,
        quota_paged: usize,
        quota_peak_nonpaged: usize,
        quota_nonpaged: usize,
        pagefile: usize,
        peak_pagefile: usize,
        private: usize,
    }
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetCurrentProcess() -> *mut std::ffi::c_void;
        fn K32GetProcessMemoryInfo(
            process: *mut std::ffi::c_void,
            counters: *mut Counters,
            size: u32,
        ) -> i32;
    }
    let mut counters = Counters {
        cb: std::mem::size_of::<Counters>() as u32,
        ..Default::default()
    };
    // SAFETY: estrutura do tamanho declarado em `cb`, do próprio processo.
    let ok = unsafe { K32GetProcessMemoryInfo(GetCurrentProcess(), &mut counters, counters.cb) };
    if ok == 0 {
        return (0, 0);
    }
    (counters.working_set as u64, counters.private as u64)
}

#[cfg(not(windows))]
fn memory() -> (u64, u64) {
    (0, 0)
}
