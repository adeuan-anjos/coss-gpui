//! Medidor da matriz de mídia do visualizador (recurso `media-foundation`).
//! **Tudo mudo**: o relógio do engine anda igual, nada sai nas caixas.
//!
//! ```text
//! cargo run --release --example media_matrix --features media-foundation -- <pasta do corpus> [filtro]
//! ```
//!
//! Para cada vídeo ou música da pasta (recursivo), pela placa de vídeo e pela
//! CPU (decodificação por software, sem o gerenciador DXGI): se abriu ou o
//! erro, o tempo da abertura na thread da interface, o primeiro quadro, a
//! decodificação por hardware (o motor `VideoDecode` da placa para este
//! processo, contador do PDH), quadros perdidos contra a lista de quadros do
//! próprio arquivo (`ffprobe`, quando houver), CPU do processo, memória
//! durante e depois de fechar, a busca a 50% e o tamanho mostrado (rotação).
//! Uma captura de cada abertura fica em `target/media-matrix/`.
//!
//! `MEDIA_MATRIX_ROUNDS=N` repete a lista (memória ao reabrir).
//!
//! Rode sozinho: sem compilação em paralelo e sem jogo aberto.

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
        mf::{MfPlayer, PlayerOptions, is_audio_path},
        playback::{MediaSession, PlaybackIntent, PlaybackStatus, VideoFrame},
    };
    use std::{
        path::{Path, PathBuf},
        process::Command,
        time::{Duration, Instant},
    };
    use windows::{
        Win32::{
            Foundation::FILETIME,
            Graphics::{Direct3D11::ID3D11Device, Dxgi::*},
            System::{Performance::*, ProcessStatus::*, Threading::*},
        },
        core::{HSTRING, Interface},
    };

    const W: f32 = 960.;
    const H: f32 = 540.;
    const PLAY: Duration = Duration::from_secs(3);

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
                    .object_fit(ObjectFit::Contain)
                    .into_any_element(),
                None => div().into_any_element(),
            };
            div().size_full().bg(rgb(0x000000)).child(media)
        }
    }

    /// Uma linha da tabela.
    #[derive(Default)]
    struct Row {
        file: String,
        mode: &'static str,
        result: String,
        open_call: Option<Duration>,
        first_frame: Option<Duration>,
        video_decode: Option<f64>,
        delivered: usize,
        expected: Option<usize>,
        cpu: f64,
        poll_max: Duration,
        poll_mean: Duration,
        private_before: u64,
        private_during: u64,
        private_after: u64,
        gpu_during: u64,
        gpu_after: u64,
        seek: Option<(Option<Duration>, Option<Duration>)>,
        size: String,
    }

    fn private_bytes() -> u64 {
        let mut counters = PROCESS_MEMORY_COUNTERS_EX::default();
        let ok = unsafe {
            K32GetProcessMemoryInfo(
                GetCurrentProcess(),
                &mut counters as *mut _ as *mut PROCESS_MEMORY_COUNTERS,
                size_of::<PROCESS_MEMORY_COUNTERS_EX>() as u32,
            )
        };
        if ok.as_bool() {
            counters.PrivateUsage as u64
        } else {
            0
        }
    }

    /// Tempo de CPU do processo (usuário + núcleo).
    fn cpu_time() -> Duration {
        let (mut a, mut b, mut kernel, mut user) = Default::default();
        let ft = |t: FILETIME| ((t.dwHighDateTime as u64) << 32 | t.dwLowDateTime as u64) * 100;
        unsafe {
            if GetProcessTimes(GetCurrentProcess(), &mut a, &mut b, &mut kernel, &mut user).is_err()
            {
                return Duration::ZERO;
            }
        }
        Duration::from_nanos(ft(kernel) + ft(user))
    }

    /// Memória da placa de vídeo usada por este processo (local e não local).
    fn gpu_bytes(window: &Window) -> u64 {
        let Some(device) = window.external_texture_device() else {
            return 0;
        };
        let Some(device) = (unsafe { ID3D11Device::from_raw_borrowed(&device.native_device) })
        else {
            return 0;
        };
        let Ok(dxgi) = device.cast::<IDXGIDevice>() else {
            return 0;
        };
        let Ok(adapter) = (unsafe { dxgi.GetAdapter() }) else {
            return 0;
        };
        let Ok(adapter) = adapter.cast::<IDXGIAdapter3>() else {
            return 0;
        };
        [
            DXGI_MEMORY_SEGMENT_GROUP_LOCAL,
            DXGI_MEMORY_SEGMENT_GROUP_NON_LOCAL,
        ]
        .into_iter()
        .map(|group| {
            let mut info = DXGI_QUERY_VIDEO_MEMORY_INFO::default();
            unsafe { adapter.QueryVideoMemoryInfo(0, group, &mut info) }
                .map(|_| info.CurrentUsage)
                .unwrap_or(0)
        })
        .sum()
    }

    /// Utilização dos motores de vídeo da placa por este processo, entre
    /// `start` e `finish` (o nome em inglês vale em qualquer idioma).
    struct VideoEngines {
        query: PDH_HQUERY,
        counter: PDH_HCOUNTER,
    }

    impl VideoEngines {
        fn start() -> Option<Self> {
            let pid = std::process::id();
            let path = HSTRING::from(format!(
                r"\GPU Engine(pid_{pid}_*engtype_Video*)\Utilization Percentage"
            ));
            let mut query = PDH_HQUERY::default();
            let mut counter = PDH_HCOUNTER::default();
            unsafe {
                if PdhOpenQueryW(None, 0, &mut query) != 0 {
                    return None;
                }
                if PdhAddEnglishCounterW(query, &path, 0, &mut counter) != 0 {
                    PdhCloseQuery(query);
                    return None;
                }
                PdhCollectQueryData(query);
            }
            Some(Self { query, counter })
        }

        /// A soma (por instância) da utilização no intervalo, em %.
        fn finish(self) -> Option<f64> {
            unsafe {
                PdhCollectQueryData(self.query);
                let (mut bytes, mut count) = (0u32, 0u32);
                PdhGetFormattedCounterArrayW(
                    self.counter,
                    PDH_FMT_DOUBLE,
                    &mut bytes,
                    &mut count,
                    None,
                );
                let mut buffer = vec![0u8; bytes as usize];
                let status = PdhGetFormattedCounterArrayW(
                    self.counter,
                    PDH_FMT_DOUBLE,
                    &mut bytes,
                    &mut count,
                    Some(buffer.as_mut_ptr() as *mut PDH_FMT_COUNTERVALUE_ITEM_W),
                );
                PdhCloseQuery(self.query);
                if status != 0 {
                    return None;
                }
                let items = std::slice::from_raw_parts(
                    buffer.as_ptr() as *const PDH_FMT_COUNTERVALUE_ITEM_W,
                    count as usize,
                );
                Some(
                    items
                        .iter()
                        .map(|item| item.FmtValue.Anonymous.doubleValue)
                        .sum(),
                )
            }
        }
    }

    /// Os instantes (s) de cada quadro do arquivo, pelo `ffprobe`.
    fn file_frames(path: &Path) -> Option<Vec<f64>> {
        let out = Command::new("ffprobe")
            .args([
                "-v",
                "error",
                "-select_streams",
                "v:0",
                "-show_entries",
                "frame=pts_time,best_effort_timestamp_time",
                "-of",
                "csv=p=0",
            ])
            .arg(path)
            .output()
            .ok()?;
        let text = String::from_utf8(out.stdout).ok()?;
        let mut frames: Vec<f64> = text
            .lines()
            .filter_map(|line| line.split(',').find_map(|v| v.trim().parse().ok()))
            .collect();
        frames.sort_by(|a, b| a.total_cmp(b));
        (!frames.is_empty()).then_some(frames)
    }

    fn files(dir: &Path, filter: Option<&str>) -> Vec<PathBuf> {
        let mut out = Vec::new();
        let mut stack = vec![dir.to_path_buf()];
        while let Some(dir) = stack.pop() {
            let Ok(entries) = std::fs::read_dir(&dir) else {
                continue;
            };
            for entry in entries.flatten() {
                let path = entry.path();
                if path.is_dir() {
                    stack.push(path);
                    continue;
                }
                let ext = path
                    .extension()
                    .map(|e| e.to_string_lossy().to_lowercase())
                    .unwrap_or_default();
                let media = matches!(
                    ext.as_str(),
                    "mp4"
                        | "mov"
                        | "m4v"
                        | "webm"
                        | "mkv"
                        | "ogv"
                        | "avi"
                        | "m4a"
                        | "mp3"
                        | "aac"
                        | "opus"
                        | "ogg"
                        | "wav"
                        | "flac"
                );
                let wanted = filter.is_none_or(|f| path.to_string_lossy().contains(f));
                if media && wanted {
                    out.push(path);
                }
            }
        }
        out.sort();
        out
    }

    fn mb(bytes: u64) -> f64 {
        bytes as f64 / (1024. * 1024.)
    }

    fn ms(d: Option<Duration>) -> String {
        d.map(|d| format!("{:.0}", d.as_secs_f64() * 1000.))
            .unwrap_or_else(|| "—".into())
    }

    pub fn main() {
        let args: Vec<String> = std::env::args().skip(1).collect();
        let Some(dir) = args.first().map(PathBuf::from) else {
            eprintln!("uso: media_matrix <pasta do corpus> [filtro]");
            std::process::exit(2);
        };
        let filter = args.get(1).cloned();
        let list = files(&dir, filter.as_deref());
        if list.is_empty() {
            eprintln!(
                "nenhuma mídia em {} (rode scripts/frontend.ps1 corpus fetch no Zapzap)",
                dir.display()
            );
            std::process::exit(2);
        }
        // SAFETY: antes de qualquer thread.
        unsafe { std::env::set_var("GPUI_WINDOWS_CLOAKED", "1") };
        let shots = Path::new(env!("CARGO_MANIFEST_DIR")).join("target/media-matrix");
        let _ = std::fs::create_dir_all(&shots);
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
                .open_window(options, |_, cx| cx.new(|_| Harness { session: None, token: 0 }));
            cx.spawn(async move |cx| {
                let handle = opening.await.expect("abrir a janela");
                let executor = cx.background_executor().clone();
                let wait = |d: Duration| executor.timer(d);
                let mut rows = Vec::new();
                wait(Duration::from_millis(500)).await;
                // `MEDIA_MATRIX_ROUNDS=N`: a lista N vezes (vazamento ao reabrir).
                let rounds: usize = std::env::var("MEDIA_MATRIX_ROUNDS").ok().and_then(|v| v.parse().ok()).unwrap_or(1);
                for path in list.iter().cycle().take(list.len() * rounds) {
                    let name = path.strip_prefix(&dir).unwrap_or(path).to_string_lossy().replace('\\', "/");
                    let audio = is_audio_path(path);
                    let modes: &[(&str, bool)] = if audio { &[("placa", false)] } else { &[("placa", false), ("cpu", true)] };
                    let frames = if audio { None } else { file_frames(path) };
                    for &(mode, force_cpu) in modes {
                        let mut row = Row { file: name.clone(), mode, ..Default::default() };
                        row.private_before = private_bytes();
                        let opened = handle.update(cx, |harness, window, cx| {
                            harness.token += 1;
                            let options = PlayerOptions { muted: true, volume: 0., autoplay: true, force_cpu };
                            match MfPlayer::open(path, options, window) {
                                Ok(player) => {
                                    let session = MediaSession::new(Box::new(player), harness.token, cx);
                                    harness.session = Some(session.clone());
                                    cx.notify();
                                    Ok(session)
                                }
                                Err(error) => Err(error.to_string()),
                            }
                        });
                        let session = match opened {
                            Ok(Ok(session)) => session,
                            Ok(Err(error)) => {
                                row.result = format!("não abriu: {error}");
                                rows.push(row);
                                continue;
                            }
                            Err(_) => break,
                        };
                        // Até ficar pronto (ou falhar) e, com vídeo, até o primeiro quadro.
                        let started = Instant::now();
                        loop {
                            wait(Duration::from_millis(20)).await;
                            let (status, video, first) = session
                                .read_with(cx, |s, _| {
                                    let first = s
                                        .engine()
                                        .and_then(|e| e.downcast_ref::<MfPlayer>())
                                        .and_then(|mf| mf.metrics().first_frame);
                                    (s.state().status.clone(), s.state().has_video, first)
                                });
                            let done = match status {
                                PlaybackStatus::Failed(_) => true,
                                PlaybackStatus::Ready => !video || first.is_some(),
                                PlaybackStatus::Loading => false,
                            };
                            if done || started.elapsed() > Duration::from_secs(12) {
                                break;
                            }
                        }
                        let failed = session.read_with(cx, |s, _| match &s.state().status {
                            PlaybackStatus::Failed(error) => {
                                let code = s
                                    .engine()
                                    .and_then(|e| e.downcast_ref::<MfPlayer>())
                                    .and_then(|mf| mf.metrics().error);
                                Some(format!("{error:?} {code:?}"))
                            }
                            PlaybackStatus::Loading => Some("tempo esgotado".into()),
                            PlaybackStatus::Ready => None,
                        });
                        if let Some(error) = failed {
                            row.result = format!("falhou: {error}");
                        } else {
                            // Tocando: contadores no intervalo.
                            let index = session.read_with(cx, |s, _| {
                                s.engine().and_then(|e| e.downcast_ref::<MfPlayer>()).map(|mf| mf.metrics().pts.len()).unwrap_or(0)
                            });
                            let engines = VideoEngines::start();
                            let cpu0 = cpu_time();
                            let t0 = Instant::now();
                            wait(PLAY).await;
                            let wall = t0.elapsed();
                            row.cpu = (cpu_time() - cpu0).as_secs_f64() / wall.as_secs_f64() * 100.;
                            row.video_decode = engines.and_then(VideoEngines::finish);
                            row.private_during = private_bytes();
                            row.gpu_during = handle.update(cx, |_, window, _| gpu_bytes(window)).unwrap_or(0);
                            let (pts, state, metrics) = session.read_with(cx, |s, _| {
                                let mf = s.engine().and_then(|e| e.downcast_ref::<MfPlayer>()).unwrap();
                                (mf.metrics().pts[index.min(mf.metrics().pts.len())..].to_vec(), s.state().clone(), mf.metrics().clone())
                            });
                            row.open_call = metrics.open_call;
                            row.first_frame = metrics.first_frame;
                            row.delivered = pts.len();
                            if let (Some(frames), Some(first), Some(last)) = (&frames, pts.first(), pts.last()) {
                                let (a, b) = (*first as f64 / 1e7, *last as f64 / 1e7);
                                // O MF pode deslocar a linha do tempo (atraso dos quadros B):
                                // o deslocamento é o do quadro do arquivo mais perto do primeiro.
                                let nearest = frames.iter().min_by(|x, y| (*x - a).abs().total_cmp(&(*y - a).abs())).copied().unwrap_or(a);
                                let shift = a - nearest;
                                let half = 0.001;
                                row.expected = Some(frames.iter().filter(|t| **t + shift >= a - half && **t + shift <= b + half).count());
                            }
                            row.size = match state.video_size {
                                Some(s) => format!("{}×{}", s.width, s.height),
                                None => "só áudio".into(),
                            };
                            // Busca a 50%, tocando.
                            if state.duration > Duration::from_secs(4) {
                                session.update(cx, |s, cx| s.apply(PlaybackIntent::Seek(state.duration / 2), cx));
                                handle.update(cx, |_, w, _| w.refresh()).ok();
                                wait(Duration::from_millis(1500)).await;
                                row.seek = Some(session.read_with(cx, |s, _| {
                                    let m = s.engine().and_then(|e| e.downcast_ref::<MfPlayer>()).unwrap().metrics();
                                    (m.seek_event, m.seek_frame)
                                }));
                            }
                            let metrics = session.read_with(cx, |s, _| {
                                s.engine().and_then(|e| e.downcast_ref::<MfPlayer>()).unwrap().metrics().clone()
                            });
                            row.poll_max = metrics.poll_max;
                            row.poll_mean = metrics.poll_total / metrics.polls.max(1) as u32;
                            let stem = name.replace(['/', '.'], "_");
                            let shot = shots.join(format!("{stem}-{mode}.png"));
                            handle
                                .update(cx, |_, window, _| {
                                    if let Ok(image) = window.render_to_image() {
                                        let _ = image.save(&shot);
                                    }
                                })
                                .ok();
                            row.result = if metrics.gpu { "abriu (placa)".into() } else { "abriu (CPU)".into() };
                        }
                        // Fecha e mede depois.
                        handle
                            .update(cx, |harness, window, cx| {
                                if let Some(session) = harness.session.take() {
                                    session.update(cx, |s, cx| s.close(window, cx));
                                }
                                cx.notify();
                            })
                            .ok();
                        wait(Duration::from_millis(1500)).await;
                        row.private_after = private_bytes();
                        row.gpu_after = handle.update(cx, |_, window, _| gpu_bytes(window)).unwrap_or(0);
                        rows.push(row);
                    }
                }
                println!("| arquivo | modo | resultado | abrir (UI) ms | 1º quadro ms | VideoDecode % | quadros entregues/arquivo | CPU % (1 núcleo) | poll UI máx/médio ms | privada antes/tocando/depois MB | placa tocando/depois MB | busca evento/quadro ms | tamanho |");
                println!("|---|---|---|---|---|---|---|---|---|---|---|---|---|");
                for r in &rows {
                    println!(
                        "| {} | {} | {} | {} | {} | {} | {}/{} | {:.0} | {:.1}/{:.2} | {:.0}/{:.0}/{:.0} | {:.0}/{:.0} | {} | {} |",
                        r.file,
                        r.mode,
                        r.result,
                        ms(r.open_call),
                        ms(r.first_frame),
                        r.video_decode.map(|v| format!("{v:.1}")).unwrap_or_else(|| "—".into()),
                        r.delivered,
                        r.expected.map(|e| e.to_string()).unwrap_or_else(|| "—".into()),
                        r.cpu,
                        r.poll_max.as_secs_f64() * 1000.,
                        r.poll_mean.as_secs_f64() * 1000.,
                        mb(r.private_before),
                        mb(r.private_during),
                        mb(r.private_after),
                        mb(r.gpu_during),
                        mb(r.gpu_after),
                        r.seek.map(|(e, f)| format!("{}/{}", ms(e), ms(f))).unwrap_or_else(|| "—".into()),
                        r.size,
                    );
                }
                cx.update(|cx| cx.quit());
            })
            .detach();
        });
    }
}
