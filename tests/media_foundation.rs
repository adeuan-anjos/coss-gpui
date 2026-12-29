//! O player do Media Foundation de verdade (recurso `media-foundation`), numa
//! janela fora da tela e camuflada, com a placa de vídeo do computador.
//! **Tudo mudo** (`muted` e volume zero): o relógio do engine anda igual.
//!
//! Prova, com os arquivos de `tests/fixtures` (gerados pelo FFmpeg, com o
//! número do quadro em 12 bits no alto, x = 16 + 40·bit, y = 16, 32 px):
//! - o quadro chega como textura da placa de vídeo, sem cópia para a CPU;
//! - sincronia: o número lido na tela bate com a posição do engine;
//! - busca pausada mostra o quadro do novo tempo;
//! - fim, vídeo sem áudio, música (só áudio) e codec indisponível;
//! - a reserva pela CPU funciona e conta as cópias;
//! - ao fechar, todas as texturas do conjunto são soltas.
//!
//! O vídeo toca em tempo real (~20 s no total). `COSS_MF_PART=reproducao` faz
//! os itens 1 a 8 e `COSS_MF_PART=fechar`, o 8 e o 9, que mede se a interface trava e
//! o portão roda sozinho. Sem a variável, tudo em seguida.

#[cfg(not(windows))]
fn main() {}

#[cfg(windows)]
fn main() {
    run::main();
}

#[cfg(windows)]
mod run {
    use coss_gpui::kit::*;
    use coss_gpui::media::{
        mf::{MfPlayer, PlayerOptions},
        playback::{MediaSession, PlaybackError, PlaybackIntent, PlaybackStatus, VideoFrame},
    };
    use std::{
        path::{Path, PathBuf},
        sync::{Arc, Mutex},
        time::Duration,
    };

    const W: f32 = 640.;
    const H: f32 = 360.;

    struct Harness {
        session: Option<Entity<MediaSession>>,
        token: u64,
    }

    impl Render for Harness {
        fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let mut frame = None;
            if let Some(session) = &self.session {
                session.update(cx, |session, cx| session.sync(window, cx));
                frame = session.read(cx).frame().cloned();
            }
            let media = match frame {
                Some(VideoFrame::Gpu(texture)) => {
                    surface(texture).w(px(W)).h(px(H)).into_any_element()
                }
                Some(VideoFrame::Cpu(image)) => img(ImageSource::Render(image))
                    .w(px(W))
                    .h(px(H))
                    .into_any_element(),
                None => div().into_any_element(),
            };
            div().size_full().bg(rgb(0x000000)).child(media)
        }
    }

    fn fixture(name: &str) -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures")
            .join(name)
    }

    fn muted() -> PlayerOptions {
        PlayerOptions {
            muted: true,
            volume: 0.,
            ..Default::default()
        }
    }

    /// O número do quadro na tela (os 12 quadrados do alto).
    fn barcode(image: &image::RgbaImage, scale: f32) -> u32 {
        (0..12)
            .filter(|bit| {
                let x = ((16. + 40. * *bit as f32 + 16.) * scale) as u32;
                let y = (32. * scale) as u32;
                image.get_pixel(x, y).0[0] > 128
            })
            .map(|bit| 1 << bit)
            .sum()
    }

    type Failures = Arc<Mutex<Vec<String>>>;

    fn fail(failures: &Failures, message: String) {
        println!("FALHA {message}");
        failures.lock().unwrap().push(message);
    }

    pub fn main() {
        // SAFETY: antes de qualquer thread.
        unsafe { std::env::set_var("GPUI_WINDOWS_CLOAKED", "1") };
        let failures: Failures = Arc::default();
        let result = failures.clone();
        application().run(move |cx: &mut App| {
            coss_gpui::init(cx);
            let options = WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(Bounds {
                    origin: point(px(-4000.), px(-4000.)),
                    size: size(px(W), px(H)),
                })),
                focus: false,
                ..Default::default()
            };
            let opening = cx
                .open_window(options, |_, cx| {
                    cx.new(|_| Harness {
                        session: None,
                        token: 0,
                    })
                });
            cx.spawn(async move |cx| {
                let handle = opening.await.expect("abrir a janela");
                let executor = cx.background_executor().clone();
                let wait = |ms: u64| executor.timer(Duration::from_millis(ms));
                // Abre um arquivo; devolve a sessão.
                let open = |cx: &mut AsyncApp, path: PathBuf, options: PlayerOptions| {
                    handle
                        .update(cx, |harness, window, cx| {
                            if let Some(old) = harness.session.take() {
                                old.update(cx, |s, cx| s.close(window, cx));
                            }
                            harness.token += 1;
                            let player = MfPlayer::open(&path, options, window)
                                .expect("abrir o player");
                            let session = MediaSession::new(Box::new(player), harness.token, cx);
                            harness.session = Some(session.clone());
                            cx.notify();
                            session
                        })
                        .unwrap()
                };
                let player = |cx: &mut AsyncApp, session: &Entity<MediaSession>, f: &mut dyn FnMut(&MfPlayer, &coss_gpui::media::playback::PlaybackState)| {
                    session.update(cx, |s, _| {
                        let state = s.state().clone();
                        let mf = s.engine().and_then(|e| e.downcast_ref::<MfPlayer>());
                        if let Some(mf) = mf {
                            f(mf, &state);
                        }
                    });
                };
                let capture = |cx: &mut AsyncApp| {
                    handle
                        .update(cx, |_, window, _| {
                            (window.render_to_image().expect("pixels"), window.scale_factor())
                        })
                        .unwrap()
                };

                let part = std::env::var("COSS_MF_PART").unwrap_or_default();
                assert!(
                    ["", "reproducao", "fechar"].contains(&part.as_str()),
                    "COSS_MF_PART desconhecida: {part}"
                );
                if part != "fechar" {
                // 1. Placa de vídeo, sincronia.
                let session = open(cx, fixture("contador.mp4"), muted());
                wait(1500).await;
                // Pausa antes de ler: tocando, o engine entrega quadros entre a
                // captura e a leitura das medidas. Pausado, o último quadro
                // entregue é o que fica na cena.
                let playing = session.read_with(cx, |s, _| s.state().clone());
                session.update(cx, |s, cx| s.apply(PlaybackIntent::TogglePlay, cx));
                handle.update(cx, |_, w, _| w.refresh()).ok();
                wait(300).await;
                let (image, scale) = capture(cx);
                let shown = barcode(&image, scale);
                player(cx, &session, &mut |mf, _| {
                    let state = &playing;
                    let m = mf.metrics();
                    if !m.gpu || m.cpu_copies != 0 {
                        fail(&failures, format!("caminho da placa: gpu={} cópias={}", m.gpu, m.cpu_copies));
                    }
                    if m.transfers < 10 {
                        fail(&failures, format!("poucos quadros: {}", m.transfers));
                    }
                    if !state.playing || !state.has_audio || !state.has_video {
                        fail(&failures, format!("estado ao tocar: {state:?}"));
                    }
                    let position = state.position.as_secs_f64();
                    // O quadro na tela é o que o engine diz ter entregue.
                    let pts_frame = m.last_pts.map(|p| (p as f64 / 10_000_000. * 30.).round() as u32);
                    let drift = median(&m.drift) * 1000.;
                    let p95 = percentile(&m.drift, 0.95) * 1000.;
                    let span = (m.pts.last().unwrap_or(&0) - m.pts.first().unwrap_or(&0)) as f64 / 1e7;
                    let expected = (span * 30.).round() as usize + 1;
                    println!(
                        "sincronia: quadro {shown} na tela, PTS do último quadro → {pts_frame:?}, engine {position:.3} s; engine−PTS mediana {drift:.1} ms, p95 {p95:.1} ms; {} quadros novos de {expected} no trecho; primeiro quadro {:?}",
                        m.pts.len(),
                        m.first_frame
                    );
                    if pts_frame != Some(shown) {
                        fail(&failures, format!("na tela o quadro {shown}, o engine entregou {pts_frame:?}"));
                    }
                    if drift.abs() > 50. || p95 > 100. {
                        fail(&failures, format!("vídeo fora do relógio: mediana {drift:.1} ms, p95 {p95:.1} ms"));
                    }
                });
                // 2. Busca pausada (já pausado).

                session
                    .update(cx, |s, cx| s.apply(PlaybackIntent::Seek(Duration::from_secs(4)), cx));
                handle.update(cx, |_, w, _| w.refresh()).ok();
                wait(700).await;
                let (image, scale) = capture(cx);
                let shown = barcode(&image, scale);
                player(cx, &session, &mut |mf, state| {
                    println!(
                        "busca pausada: quadro {shown}, engine {:.3} s, evento {:?}, quadro {:?}",
                        state.position.as_secs_f64(),
                        mf.metrics().seek_event,
                        mf.metrics().seek_frame
                    );
                    if state.playing || !(119..=123).contains(&shown) {
                        fail(&failures, format!("busca pausada mostrou {shown} (esperado ~120)"));
                    }
                });
                // 3. Fim.
                session
                    .update(cx, |s, cx| s.apply(PlaybackIntent::Seek(Duration::from_millis(5600)), cx));
                session.update(cx, |s, cx| s.apply(PlaybackIntent::TogglePlay, cx));
                handle.update(cx, |_, w, _| w.refresh()).ok();
                wait(1500).await;
                player(cx, &session, &mut |_, state| {
                    if !state.ended || state.playing {
                        fail(&failures, format!("fim: {state:?}"));
                    }
                });
                // 4. Fechar solta as texturas.
                let mut slots = Vec::new();
                player(cx, &session, &mut |mf, _| slots = mf.slots());
                handle
                    .update(cx, |harness, window, cx| {
                        if let Some(s) = harness.session.take() {
                            s.update(cx, |s, cx| s.close(window, cx));
                        }
                        cx.notify();
                    })
                    .ok();
                drop(session);
                wait(300).await;
                handle.update(cx, |_, w, _| w.refresh()).ok();
                wait(300).await;
                let alive = slots.iter().filter(|w| w.strong_count() > 0).count();
                println!("fechar: {} texturas no conjunto, {alive} vivas depois", slots.len());
                if slots.is_empty() || alive != 0 {
                    fail(&failures, format!("texturas presas depois de fechar: {alive}/{}", slots.len()));
                }
                // 5. Sem áudio.
                let session = open(cx, fixture("sem-audio.mp4"), muted());
                wait(800).await;
                player(cx, &session, &mut |mf, state| {
                    if state.has_audio || !state.has_video || mf.metrics().transfers == 0 {
                        fail(&failures, format!("sem áudio: {state:?}"));
                    }
                });
                // 6. Música (só áudio).
                let session = open(cx, fixture("tom.m4a"), muted());
                wait(800).await;
                player(cx, &session, &mut |_, state| {
                    if !state.has_audio || state.has_video || !state.playing {
                        fail(&failures, format!("música: {state:?}"));
                    }
                });
                // 7. Codec indisponível.
                let session = open(cx, fixture("ffv1.mkv"), muted());
                wait(2500).await;
                player(cx, &session, &mut |mf, state| {
                    println!("codec indisponível: {:?}, erro {:?}", state.status, mf.metrics().error);
                    if state.status != PlaybackStatus::Failed(PlaybackError::Unsupported) {
                        fail(&failures, format!("ffv1 devia falhar como indisponível: {:?}", state.status));
                    }
                });
                }
                // 8. Reserva pela CPU. Nas duas partes: o fechamento começa por
                // reabrir pela placa logo depois de um player pela CPU.
                let session = open(
                    cx,
                    fixture("contador.mp4"),
                    PlayerOptions { force_cpu: true, ..muted() },
                );
                wait(1200).await;
                let (image, scale) = capture(cx);
                let shown = barcode(&image, scale);
                player(cx, &session, &mut |mf, state| {
                    let m = mf.metrics();
                    println!("CPU: {} cópias, quadro {shown}, engine {:.3} s", m.cpu_copies, state.position.as_secs_f64());
                    if m.gpu || m.cpu_copies == 0 || shown == 0 {
                        fail(&failures, format!("reserva pela CPU: gpu={} cópias={}", m.gpu, m.cpu_copies));
                    }
                });
                handle
                    .update(cx, |harness, window, cx| {
                        if let Some(s) = harness.session.take() {
                            s.update(cx, |s, cx| s.close(window, cx));
                        }
                    })
                    .ok();
                // 9. Custo do fechamento com o vídeo tocando (o que a troca
                // de item paga na thread da interface): 5 vezes pela placa e 3
                // pela CPU; `COSS_MF_CLOSE_VIDEO` mede também outro arquivo.
                let mut cases = vec![
                    ("placa", fixture("contador.mp4"), false, 5),
                    ("CPU", fixture("contador.mp4"), true, 3),
                ];
                if let Some(path) = std::env::var_os("COSS_MF_CLOSE_VIDEO") {
                    cases.push(("placa, COSS_MF_CLOSE_VIDEO", PathBuf::from(&path), false, 5));
                    cases.push(("CPU, COSS_MF_CLOSE_VIDEO", PathBuf::from(path), true, 3));
                }
                if part == "reproducao" {
                    cases.clear();
                }
                for (label, path, force_cpu, runs) in cases {
                    let mut ui = Vec::new();
                    let mut last = Vec::new();
                    let mut opens = Vec::new();
                    for _ in 0..runs {
                        let session = open(cx, path.clone(), PlayerOptions { force_cpu, ..muted() });
                        wait(1000).await;
                        player(cx, &session, &mut |mf, state| {
                            if let Some(d) = mf.metrics().open_call {
                                opens.push(d.as_secs_f64() * 1000.);
                            }
                            if !state.playing {
                                fail(&failures, format!("fechar tocando: não tocava ({label})"));
                            }
                        });
                        let started = std::time::Instant::now();
                        handle
                            .update(cx, |harness, window, cx| {
                                if let Some(s) = harness.session.take() {
                                    s.update(cx, |s, cx| s.close(window, cx));
                                }
                            })
                            .ok();
                        drop(session);
                        ui.push(started.elapsed().as_secs_f64() * 1000.);
                        if let Some(m) = coss_gpui::media::mf::last_close() {
                            last.push(m);
                        }
                        wait(300).await;
                    }
                    let ms = |d: Duration| d.as_secs_f64() * 1000.;
                    let pick = |f: &dyn Fn(&coss_gpui::media::mf::CloseMetrics) -> f64| {
                        let values: Vec<f64> = last.iter().map(f).collect();
                        (median(&values), values.iter().cloned().fold(0., f64::max))
                    };
                    let (shutdown, shutdown_max) = pick(&|m| ms(m.shutdown));
                    let (release, release_max) = pick(&|m| ms(m.release));
                    let (mf, mf_max) = pick(&|m| ms(m.mf_shutdown));
                    let (close_ui, close_ui_max) = pick(&|m| ms(m.ui_thread));
                    let close_max = ui.iter().cloned().fold(0., f64::max);
                    println!(
                        "fechar tocando ({label}, {runs}×): thread da interface mediana {:.1} ms (máx {close_max:.1}); close {close_ui:.1} (máx {close_ui_max:.1}): Shutdown {shutdown:.1} (máx {shutdown_max:.1}), soltar o engine {release:.1} (máx {release_max:.1}), Media Foundation {mf:.1} (máx {mf_max:.1}); abrir (thread da interface) mediana {:.1} ms (máx {:.1})",
                        median(&ui),
                        median(&opens),
                        opens.iter().cloned().fold(0., f64::max),
                    );
                    // O fechamento típico não segura a interface por um quadro
                    // de 60 Hz (era ~200 ms pelo MFShutdown). A mediana, não o
                    // máximo: o `Shutdown` do engine já passou de 80 ms uma vez
                    // com o `cargo test` rodando outros testes junto.
                    let close_median = median(&ui);
                    if close_median > 16. {
                        fail(&failures, format!("fechar tocando ({label}) segurou a interface {close_median:.1} ms (mediana)"));
                    }
                }
                // 10. Na saída, o par MFStartup/MFShutdown fecha sem esperar o
                // prazo (todos os players fechados).
                let started = std::time::Instant::now();
                let off = coss_gpui::media::mf::shutdown_platform();
                println!(
                    "desligar na saída: {} em {:.1} ms",
                    if off { "desligado" } else { "ainda ligado" },
                    started.elapsed().as_secs_f64() * 1000.
                );
                if !off {
                    fail(&failures, "o Media Foundation não desligou na saída".into());
                }
                cx.update(|cx| cx.quit());
            })
            .detach();
        });
        let failures = result.lock().unwrap();
        if failures.is_empty() {
            println!(
                "parte: {}",
                std::env::var("COSS_MF_PART").unwrap_or("tudo".into())
            );
            println!(
                "ok media_foundation: placa de vídeo, sincronia, busca, fim, sem áudio, música, codec indisponível, CPU e fechar"
            );
        } else {
            std::process::exit(1);
        }
    }

    pub fn percentile(values: &[f64], p: f64) -> f64 {
        if values.is_empty() {
            return 0.;
        }
        let mut v = values.to_vec();
        v.sort_by(|a, b| a.partial_cmp(b).unwrap());
        v[((v.len() - 1) as f64 * p).round() as usize]
    }

    pub fn median(values: &[f64]) -> f64 {
        if values.is_empty() {
            return 0.;
        }
        let mut v = values.to_vec();
        v.sort_by(|a, b| a.partial_cmp(b).unwrap());
        v[v.len() / 2]
    }
}
