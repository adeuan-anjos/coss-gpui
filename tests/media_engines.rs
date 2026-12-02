//! Os motores de imagem (`media::wic`) e do Windows Shell (`media::shell`)
//! com arquivos pequenos (`tests/fixtures/README.md`). Nada abre no desktop:
//! `open_external` só é checado pelas regras (`can_open`).
#![cfg(windows)]

use std::path::{Path, PathBuf};

use coss_gpui::media::shell::{self, ShellError};
use coss_gpui::media::wic::{self, ImageError, StillImage};

fn fixture(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(name)
}

fn temp(name: &str, bytes: &[u8]) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("coss-engines-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join(name);
    std::fs::write(&path, bytes).unwrap();
    path
}

/// O JPEG com um segmento EXIF (APP1) de orientação logo após o SOI.
fn with_orientation(jpeg: &[u8], orientation: u16) -> Vec<u8> {
    let mut tiff = b"II*\0".to_vec();
    tiff.extend(8u32.to_le_bytes());
    tiff.extend(1u16.to_le_bytes());
    tiff.extend(0x0112u16.to_le_bytes());
    tiff.extend(3u16.to_le_bytes());
    tiff.extend(1u32.to_le_bytes());
    tiff.extend(orientation.to_le_bytes());
    tiff.extend([0, 0]);
    tiff.extend(0u32.to_le_bytes());
    let mut app1 = vec![0xFF, 0xE1];
    app1.extend(((2 + 6 + tiff.len()) as u16).to_be_bytes());
    app1.extend(b"Exif\0\0");
    app1.extend(tiff);
    let mut out = jpeg[..2].to_vec();
    out.extend(app1);
    out.extend(&jpeg[2..]);
    out
}

/// O pixel (x, y) é mais vermelho ou mais azul (BGRA).
fn color(image: &StillImage, x: u32, y: u32) -> &'static str {
    let bytes = image.image.as_bytes(0).unwrap();
    let at = (y * image.width + x) as usize * 4;
    let (b, r) = (bytes[at], bytes[at + 2]);
    assert_eq!(bytes[at + 3], 255);
    if r > 200 && b < 60 {
        "vermelho"
    } else if b > 200 && r < 60 {
        "azul"
    } else {
        "outro"
    }
}

#[test]
fn wic_decodes_orients_and_reduces() {
    let jpeg = std::fs::read(fixture("meio-a-meio.jpg")).unwrap();
    let plain = wic::decode(&fixture("meio-a-meio.jpg"), 4096).unwrap();
    assert_eq!((plain.width, plain.height, plain.orientation), (64, 32, 1));
    assert_eq!(color(&plain, 8, 16), "vermelho");
    assert_eq!(color(&plain, 56, 16), "azul");

    // Orientação 6: girar 90° no sentido horário; a esquerda vai para cima.
    let rotated_path = temp("girada-6.jpg", &with_orientation(&jpeg, 6));
    let rotated = wic::decode(&rotated_path, 4096).unwrap();
    assert_eq!(
        (rotated.width, rotated.height, rotated.orientation),
        (32, 64, 6)
    );
    assert_eq!(rotated.original, (32, 64));
    assert_eq!(color(&rotated, 16, 8), "vermelho");
    assert_eq!(color(&rotated, 16, 56), "azul");

    // Orientação 8: anti-horário; a esquerda vai para baixo.
    let left = wic::decode(&temp("girada-8.jpg", &with_orientation(&jpeg, 8)), 4096).unwrap();
    assert_eq!(color(&left, 16, 56), "vermelho");

    // Redução: o maior lado vira 16, na orientação certa.
    let small = wic::decode(&rotated_path, 16).unwrap();
    assert_eq!((small.width, small.height), (8, 16));
    assert_eq!(small.original, (32, 64));

    assert_eq!(
        wic::decode(&temp("texto.jpg", b"nada aqui"), 64).err(),
        Some(ImageError::Format)
    );
    assert_eq!(
        wic::decode(&fixture("nao-existe.jpg"), 64).err(),
        Some(ImageError::File)
    );
}

#[test]
fn animated_goes_to_gpui() {
    assert!(wic::is_animated(&fixture("dois-quadros.gif")));
    assert!(!wic::is_animated(&fixture("meio-a-meio.jpg")));
    // WebP animado: cabeçalho VP8X com o bit de animação.
    let mut webp = b"RIFF\0\0\0\0WEBPVP8X".to_vec();
    webp.extend([10, 0, 0, 0, 0x02, 0, 0, 0]);
    assert!(wic::is_animated(&temp("animado.webp", &webp)));
    webp[20] = 0;
    assert!(!wic::is_animated(&temp("parado.webp", &webp)));
}

#[test]
fn shell_rules_and_thumbnails() {
    let pdf = temp("relatório.pdf", b"%PDF-1.4\n");
    assert!(shell::can_open(&pdf));
    for refused in [
        "programa.exe",
        "atalho.lnk",
        "script.ps1",
        "pagina.html",
        "sem-extensao",
    ] {
        assert!(
            !shell::can_open(&temp(refused, b"x")),
            "{refused} não pode abrir"
        );
    }
    assert!(!shell::can_open(Path::new(r"\\servidor\pasta\a.pdf")));
    assert!(!shell::can_open(Path::new("file:///C:/a.pdf")));
    assert!(!shell::can_open(Path::new("relativo.pdf")));
    assert!(!shell::can_open(&pdf.with_file_name("nao-existe.pdf")));
    assert_eq!(
        shell::open_external(&temp("outro.bat", b"x")).err(),
        Some(ShellError::NotAllowed)
    );
    // Fluxo alternativo do NTFS: a extensão é a do fluxo, não a do arquivo.
    let host = temp("hospede.bat", b"x");
    assert!(!shell::can_open(Path::new(&format!(
        "{}:.pdf",
        host.display()
    ))));
    // Um `.pdf` que é link para um `.bat` (quando o Windows deixa criar).
    let target = temp("alvo.bat", b"x");
    let link = target.with_file_name("disfarce.pdf");
    let _ = std::fs::remove_file(&link);
    if std::os::windows::fs::symlink_file(&target, &link).is_ok() {
        assert!(!shell::can_open(&link));
    }

    // Uma foto tem prévia do conteúdo.
    let photo = shell::thumbnail(&fixture("meio-a-meio.jpg"), 96, false).unwrap();
    assert!(!photo.is_icon);
    assert!(photo.width.max(photo.height) >= 32);
    // Um tipo desconhecido: só o ícone, e só se pedido.
    let unknown = temp("dados.qwz", b"x");
    assert_eq!(
        shell::thumbnail(&unknown, 96, false).err(),
        Some(ShellError::NoThumbnail)
    );
    assert!(shell::thumbnail(&unknown, 96, true).unwrap().is_icon);
}
