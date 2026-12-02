//! O motor de PDF (`coss_gpui::media::pdf`) contra a DLL fixada
//! (`tools/dev.ps1 pdfium`). O PDF é montado aqui: duas páginas, a primeira
//! deitada (metade vermelha, metade azul), a segunda em pé.
#![cfg(windows)]

use std::path::PathBuf;

use coss_gpui::media::pdf::{PdfDocument, PdfError, Region};
use futures::executor::block_on;

fn library() -> PathBuf {
    let path = std::env::var_os("COSS_PDFIUM")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            // A mesma pasta que `tools/media/fetch-pdfium.ps1` usa.
            std::env::var_os("CARGO_TARGET_DIR")
                .map(PathBuf::from)
                .unwrap_or_else(|| PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target"))
                .join("pdfium/pdfium.dll")
        });
    assert!(
        path.exists(),
        "sem {}: rode tools/dev.ps1 pdfium",
        path.display()
    );
    path
}

/// Um PDF mínimo com a tabela xref certa.
fn pdf() -> Vec<u8> {
    let first = "1 0 0 rg 0 0 100 100 re f 0 0 1 rg 100 0 100 100 re f";
    let second = "0 1 0 rg 0 0 100 200 re f";
    let objects = [
        "<< /Type /Catalog /Pages 2 0 R >>".to_string(),
        "<< /Type /Pages /Kids [3 0 R 5 0 R] /Count 2 >>".to_string(),
        "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 200 100] /Contents 4 0 R >>".to_string(),
        format!(
            "<< /Length {} >>\nstream\n{first}\nendstream",
            first.len() + 1
        ),
        "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 100 200] /Contents 6 0 R >>".to_string(),
        format!(
            "<< /Length {} >>\nstream\n{second}\nendstream",
            second.len() + 1
        ),
    ];
    let mut out = b"%PDF-1.4\n".to_vec();
    let mut offsets = Vec::new();
    for (i, body) in objects.iter().enumerate() {
        offsets.push(out.len());
        out.extend(format!("{} 0 obj\n{body}\nendobj\n", i + 1).bytes());
    }
    let xref = out.len();
    out.extend(format!("xref\n0 {}\n0000000000 65535 f \n", objects.len() + 1).bytes());
    for offset in offsets {
        out.extend(format!("{offset:010} 00000 n \n").bytes());
    }
    out.extend(
        format!(
            "trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{xref}\n%%EOF\n",
            objects.len() + 1
        )
        .bytes(),
    );
    out
}

fn temp(name: &str, bytes: &[u8]) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("coss-pdfium-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join(name);
    std::fs::write(&path, bytes).unwrap();
    path
}

/// BGRA do pixel (x, y).
fn pixel(render: &coss_gpui::media::pdf::PdfRender, x: u32, y: u32) -> [u8; 4] {
    let bytes = render.image.as_bytes(0).unwrap();
    let at = (y * render.width + x) as usize * 4;
    [bytes[at], bytes[at + 1], bytes[at + 2], bytes[at + 3]]
}

#[test]
fn opens_renders_and_reports_errors() {
    let library = library();
    let path = temp("duas-paginas.pdf", &pdf());
    // O nome com acento passa pela leitura por blocos (sem caminho ANSI).
    let accented = temp("relatório ção.pdf", &pdf());
    block_on(async {
        let doc = PdfDocument::open(path.clone(), Some(library.clone()))
            .await
            .unwrap();
        assert_eq!(doc.page_count(), 2);
        assert_eq!(doc.info().pages, vec![(200., 100.), (100., 200.)]);

        // Página inteira em 2 px por ponto: vermelho à esquerda, azul à direita.
        let page = doc.render(0, 2., None).await.unwrap();
        assert_eq!((page.width, page.height), (400, 200));
        assert_eq!(pixel(&page, 100, 100), [0, 0, 255, 255]);
        assert_eq!(pixel(&page, 300, 100), [255, 0, 0, 255]);

        // Recorte: só o lado direito, na mesma escala.
        let region = Region {
            x: 200,
            y: 0,
            width: 200,
            height: 200,
        };
        let part = doc.render(0, 2., Some(region)).await.unwrap();
        assert_eq!((part.width, part.height), (200, 200));
        assert_eq!(pixel(&part, 10, 10), [255, 0, 0, 255]);

        // Segunda página: verde, encaixada numa caixa de 100 × 100.
        let scale = doc.fit_scale(1, 100., 100.);
        assert!((scale - 0.5).abs() < 1e-4);
        let second = doc.render(1, scale, None).await.unwrap();
        assert_eq!((second.width, second.height), (50, 100));
        assert_eq!(pixel(&second, 25, 50), [0, 255, 0, 255]);

        assert_eq!(doc.render(9, 1., None).await.err(), Some(PdfError::Page));

        let accented = PdfDocument::open(accented, Some(library.clone()))
            .await
            .unwrap();
        assert_eq!(accented.page_count(), 2);

        let broken = temp("quebrado.pdf", b"isto nao e um pdf");
        assert_eq!(
            PdfDocument::open(broken, Some(library.clone())).await.err(),
            Some(PdfError::Format)
        );
        let missing = path.with_file_name("nao-existe.pdf");
        assert_eq!(
            PdfDocument::open(missing, Some(library)).await.err(),
            Some(PdfError::File)
        );
    });
}
