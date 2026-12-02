//! Matriz dos motores de documento e imagem, sem janela: PDF (PDFium),
//! imagens (WIC) e miniaturas do Windows Shell, contra o corpus do Zapzap.
//!
//! cargo run --release --example document_matrix --features pdfium,wic,shell -- <pasta do corpus> [pdfium.dll]
//!
//! PDF: tempo de abrir, da primeira página encaixada em 1600 × 900, da
//! seguinte, de 200% (o recorte da tela, não a página inteira) e a memória
//! privada do processo antes e depois de 100 páginas (as imagens soltas a
//! cada página, como o `PageCache` faz). Imagens: tempo do WIC, tamanho,
//! orientação e se é animada (fica com o GPUI). Os demais: a miniatura do
//! Shell (prévia ou ícone) e o tempo dela.

#[cfg(not(windows))]
fn main() {}

#[cfg(windows)]
fn main() {
    use std::path::{Path, PathBuf};
    use std::time::{Duration, Instant};

    use coss_gpui::media::pdf::{PdfDocument, Region};
    use coss_gpui::media::{shell, wic};
    use futures::executor::block_on;
    use windows::Win32::System::ProcessStatus::{
        K32GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS, PROCESS_MEMORY_COUNTERS_EX,
    };
    use windows::Win32::System::Threading::GetCurrentProcess;

    fn private_mb() -> f64 {
        let mut counters = PROCESS_MEMORY_COUNTERS_EX::default();
        let ok = unsafe {
            K32GetProcessMemoryInfo(
                GetCurrentProcess(),
                &mut counters as *mut _ as *mut PROCESS_MEMORY_COUNTERS,
                size_of::<PROCESS_MEMORY_COUNTERS_EX>() as u32,
            )
        };
        if ok.as_bool() {
            counters.PrivateUsage as f64 / 1048576.
        } else {
            0.
        }
    }
    fn ms(d: Duration) -> String {
        format!("{:.0} ms", d.as_secs_f64() * 1000.)
    }

    let mut args = std::env::args().skip(1);
    let Some(corpus) = args.next().map(PathBuf::from) else {
        eprintln!("uso: document_matrix <pasta do corpus> [pdfium.dll]");
        std::process::exit(2);
    };
    let library = args.next().map(PathBuf::from).unwrap_or_else(|| {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target/pdfium/pdfium.dll")
    });
    let mut files: Vec<PathBuf> = ["gerados", "baixados"]
        .iter()
        .flat_map(|dir| {
            std::fs::read_dir(corpus.join(dir))
                .into_iter()
                .flatten()
                .flatten()
        })
        .map(|entry| entry.path())
        .collect();
    files.sort();
    let extension = |path: &Path| {
        path.extension()
            .and_then(|e| e.to_str())
            .unwrap_or("")
            .to_ascii_lowercase()
    };
    let name = |path: &Path| path.file_name().unwrap().to_string_lossy().into_owned();

    println!("== PDF (PDFium, viewport 1600 × 900)");
    for path in files.iter().filter(|p| extension(p) == "pdf") {
        let before = private_mb();
        let started = Instant::now();
        let doc = match block_on(PdfDocument::open(path.clone(), Some(library.clone()))) {
            Ok(doc) => doc,
            Err(error) => {
                println!("{}: não abriu ({error})", name(path));
                continue;
            }
        };
        let opened = started.elapsed();
        let fit = doc.fit_scale(0, 1600., 900.);
        let t = Instant::now();
        let first = block_on(doc.render(0, fit, None)).unwrap();
        let first_time = t.elapsed();
        let next_time = (doc.page_count() > 1).then(|| {
            let t = Instant::now();
            let _ = block_on(doc.render(1, doc.fit_scale(1, 1600., 900.), None)).unwrap();
            t.elapsed()
        });
        // 200%: só o recorte visível (1600 × 900) no centro da página.
        let t = Instant::now();
        let zoom = fit * 2.;
        let (w, h) = doc.info().pages[0];
        let region = Region {
            x: ((w * zoom - 1600.) / 2.).max(0.) as i32,
            y: ((h * zoom - 900.) / 2.).max(0.) as i32,
            width: 1600,
            height: 900,
        };
        let _ = block_on(doc.render(0, zoom, Some(region))).unwrap();
        let zoom_time = t.elapsed();
        let mut hundred = String::new();
        if doc.page_count() >= 100 {
            let start = private_mb();
            let t = Instant::now();
            let mut slowest = Duration::ZERO;
            for page in 0..100 {
                let p = Instant::now();
                let render =
                    block_on(doc.render(page, doc.fit_scale(page, 1600., 900.), None)).unwrap();
                drop(render);
                slowest = slowest.max(p.elapsed());
            }
            hundred = format!(
                "; 100 páginas em {} (média {:.0} ms, pior {}), memória {:.0} -> {:.0} MB",
                ms(t.elapsed()),
                t.elapsed().as_secs_f64() * 10.,
                ms(slowest),
                start,
                private_mb()
            );
        }
        let pages = doc.page_count();
        drop(doc);
        std::thread::sleep(Duration::from_millis(100));
        println!(
            "{}: {} páginas; abrir {}, 1ª página {} ({}×{}), seguinte {}, 200% {}{}; memória antes {:.0} MB, depois de fechar {:.0} MB",
            name(path),
            pages,
            ms(opened),
            ms(first_time),
            first.width,
            first.height,
            next_time.map(ms).unwrap_or_else(|| "-".into()),
            ms(zoom_time),
            hundred,
            before,
            private_mb()
        );
    }

    println!("\n== Imagens (WIC, lado máximo 4096; animadas ficam com o GPUI)");
    for path in files.iter().filter(|p| {
        matches!(
            extension(p).as_str(),
            "jpg"
                | "jpeg"
                | "png"
                | "gif"
                | "webp"
                | "heic"
                | "heif"
                | "avif"
                | "bmp"
                | "tif"
                | "tiff"
        )
    }) {
        let animated = wic::is_animated(path);
        let t = Instant::now();
        let result = wic::decode(path, 4096);
        let elapsed = t.elapsed();
        match result {
            Ok(image) => println!(
                "{}: {}×{} (original {}×{}), orientação {}, {}{}",
                name(path),
                image.width,
                image.height,
                image.original.0,
                image.original.1,
                image.orientation,
                ms(elapsed),
                if animated {
                    ", animada: o GPUI toca os quadros"
                } else {
                    ""
                }
            ),
            Err(error) => println!("{}: {error} ({})", name(path), ms(elapsed)),
        }
    }

    println!("\n== Miniaturas do Windows Shell (256 px)");
    for path in files.iter().filter(|p| {
        matches!(
            extension(p).as_str(),
            "docx"
                | "xlsx"
                | "pptx"
                | "pdf"
                | "mp3"
                | "m4a"
                | "mp4"
                | "mov"
                | "mkv"
                | "webm"
                | "ogv"
        )
    }) {
        let t = Instant::now();
        let music = matches!(extension(path).as_str(), "mp3" | "m4a");
        // Música: só a capa (sem capa, o app mostra o ícone do componente).
        match shell::thumbnail(path, 256, !music) {
            Ok(thumb) => println!(
                "{}: {} {}×{} em {}{}",
                name(path),
                if thumb.is_icon { "ícone" } else { "prévia" },
                thumb.width,
                thumb.height,
                ms(t.elapsed()),
                if shell::can_open(path) {
                    "; abre no programa padrão"
                } else {
                    ""
                }
            ),
            Err(error) => println!("{}: {error} ({})", name(path), ms(t.elapsed())),
        }
    }
}
