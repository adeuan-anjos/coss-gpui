//! Portão de geometria das extensões: as regras de desenho dos anexos do
//! chat, conferidas sobre as medidas das partes (`coss_gpui::probe`) de tudo
//! o que a página desenhou. O passo `contracts` do roteiro roda as regras e
//! imprime cada violação (`script: contrato ...`).
//!
//! As extensões não têm original no coss.com para a comparação de pixels;
//! sem estas regras, nada media o alinhamento delas (o desalinhamento do
//! áudio e do documento passou assim). Cada regra vem de uma decisão escrita
//! (`docs/components.md` e página Chat Media):
//!
//! 1. **Respiro único.** Toda mídia e toda linha de arquivo fica a 4 px
//!    (`p-1`) das bordas do balão que encosta: esquerda e direita sempre (a
//!    mídia ocupa o balão inteiro), em cima e embaixo quando nada fica entre
//!    elas e a borda.
//! 2. **Cantos concêntricos.** Num canto encostado nas duas bordas do balão,
//!    raio = raio do balão − 4; nos outros, `rounded-2xl` − 4 = 12.
//! 3. **Linha de arquivo** (áudio e documento): frente 40 × 40, corpo a 12
//!    dela, lugar de trás 40 × 40 a 12 do corpo e a 4 da borda direita; tudo
//!    centralizado na mesma altura.
//! 4. **Colunas iguais entre anexos.** Em todos os balões da página, a
//!    frente, o começo do corpo e o lugar de trás ficam na mesma distância da
//!    borda do balão.
//! 5. **Ação no lugar.** O botão de baixar e o mesmo botão girando têm a
//!    mesma caixa, centrada no lugar de trás.
//! 6. **Barra ligada à ação.** A barra do download começa no corpo e termina
//!    a 12 px do lugar de trás (o mesmo `gap-3` entre frente e corpo).
//! 7. **Nada passado e jogado fora.** Uma peça que o aplicativo passou e o
//!    componente não desenha (a barra de ações de uma mensagem com
//!    `bubble(false)`, que no coss não tem barra) é um defeito: o componente
//!    marca a parte `dropped` e a regra reprova.
//! 8. **Documento de páginas com prévia.** Um documento com número de
//!    páginas (PDF, DOCX, PPTX) mostra a primeira página, como o WhatsApp; o
//!    `ChatDocument` sem ela marca `no-preview` e a regra reprova (o "Cartão
//!    de embarque.pdf" passou sem prévia).
//! 9. **Texto junto do anexo centrado.** A legenda (depois do anexo) e a
//!    citação (antes) ficam com o mesmo espaço acima e abaixo, os 10 px do
//!    `py-2.5` de um balão de texto: até o anexo de um lado e até a borda do
//!    balão do outro (a legenda tinha 4 px em cima e 10 embaixo, grudada no
//!    alto).
//! 10. **O álbum é uma mídia só.** A grade do [`crate::ChatAlbum`] segue as
//!     regras 1 e 2 como uma foto sozinha; as peças de dentro só têm canto
//!     arredondado onde tocam a borda da grade (os outros são retos).
//! 11. **Mídia inteira no palco.** O que o aplicativo desenha no palco
//!     (`picture`) tem a caixa que o [`crate::media_stage::pan_zoom`] deu
//!     (`pan`) e, no ajuste (zoom 1), fica a 16 px ou mais das bordas do
//!     palco. Um `img` sem `aspect_ratio` crescia pela proporção da imagem: o
//!     palco cortava a foto em pé e ela encostava no campo da legenda.
//! 12. **Sugestões na largura do campo.** A lista das menções do
//!     [`crate::ChatComposer`] tem a largura da moldura, com a borda (o
//!     `w-(--anchor-width)` do coss): media por dentro da borda e ficava 2 px
//!     mais estreita.

use crate::kit::{Bounds, Pixels};
use crate::probe::Part;

const INSET: f32 = 4.;
const BUBBLE: f32 = 16.;
const INNER: f32 = BUBBLE - INSET;
const SIDE: f32 = 40.;
const GAP: f32 = 12.;
/// Tolerância: meio pixel lógico.
const TOL: f32 = 0.5;
/// Uma parte mais perto que isso de uma borda do balão encosta nela.
const NEAR: f32 = 16.;

struct Edges {
    left: f32,
    top: f32,
    right: f32,
    bottom: f32,
}

fn edges(b: &Bounds<Pixels>) -> Edges {
    let (x, y) = (f32::from(b.origin.x), f32::from(b.origin.y));
    let (w, h) = (f32::from(b.size.width), f32::from(b.size.height));
    Edges {
        left: x,
        top: y,
        right: x + w,
        bottom: y + h,
    }
}

fn center(b: &Bounds<Pixels>) -> (f32, f32) {
    let e = edges(b);
    ((e.left + e.right) / 2., (e.top + e.bottom) / 2.)
}

fn near(a: f32, b: f32) -> bool {
    (a - b).abs() <= TOL
}

/// O balão que contém o centro da parte (o menor, se houver mais de um).
fn bubble_of<'a>(part: &Part, bubbles: &[&'a Part]) -> Option<&'a Part> {
    let (cx, cy) = center(&part.bounds);
    bubbles
        .iter()
        .filter(|b| {
            let e = edges(&b.bounds);
            cx >= e.left && cx <= e.right && cy >= e.top && cy <= e.bottom
        })
        .min_by(|a, b| {
            let area = |p: &Part| f32::from(p.bounds.size.width) * f32::from(p.bounds.size.height);
            area(a).total_cmp(&area(b))
        })
        .copied()
}

/// O componente de uma parte (`id/parte` → `id`).
fn owner(part: &Part) -> &str {
    part.key.rsplit_once('/').map_or(&part.key, |(id, _)| id)
}

fn sibling<'a>(parts: &'a [Part], part: &Part, name: &str) -> Option<&'a Part> {
    let key = format!("{}/{name}", owner(part));
    parts.iter().find(|p| p.key == key)
}

/// Confere as regras; devolve uma linha por violação.
pub fn check(parts: &[Part]) -> Vec<String> {
    let mut problems = Vec::new();
    for part in parts {
        let size = part.bounds.size;
        let width = f32::from(size.width);
        let height = f32::from(size.height);
        // Os botões de um pedido de licença ficam dentro do cartão: um texto
        // comprido quebra, não alarga (defeito de 30/12/2026, a 150%).
        if part.kind == "confirmation-button"
            && let Some(card) = sibling(parts, part, "card")
        {
            let (button, card) = (edges(&part.bounds), edges(&card.bounds));
            if button.right > card.right + TOL || button.left < card.left - TOL {
                problems.push(format!(
                    "{}: botão de {:.0} a {:.0} fora do cartão ({:.0} a {:.0})",
                    part.key, button.left, button.right, card.left, card.right
                ));
            }
        }
        let expected = match part.kind {
            "window-control" => Some((46., part.value.unwrap_or(height))),
            "search-toggle" => Some((28., 28.)),
            "unread-status" => Some((width, 16.)),
            _ => None,
        };
        if let Some((w, h)) = expected
            && (!near(width, w) || !near(height, h))
        {
            problems.push(format!(
                "{}: caixa {width} × {height} (regra: {w} × {h})",
                part.key
            ));
        }
    }
    // 7. Nada passado e jogado fora.
    for part in parts.iter().filter(|p| p.kind == "dropped") {
        problems.push(format!(
            "{}: peça passada e não desenhada (barra de ações com `bubble(false)`: use `bare(true)`)",
            part.key
        ));
    }
    let bubbles: Vec<&Part> = parts.iter().filter(|p| p.kind == "bubble").collect();
    let mut columns: Vec<(String, [f32; 3])> = Vec::new();
    // 10. As peças de um álbum ficam por conta da grade.
    let albums: Vec<String> = parts
        .iter()
        .filter(|p| p.kind == "media")
        .filter_map(|p| p.key.strip_suffix("/album").map(|a| format!("{a}/item-")))
        .collect();
    for part in parts {
        if !matches!(part.kind, "media" | "lead" | "row") {
            continue;
        }
        if albums.iter().any(|a| part.key.starts_with(a.as_str())) {
            continue;
        }
        let Some(bubble) = bubble_of(part, &bubbles) else {
            continue;
        };
        let p = edges(&part.bounds);
        let b = edges(&bubble.bounds);
        let gaps = [
            ("esquerda", p.left - b.left),
            ("em cima", p.top - b.top),
            ("direita", b.right - p.right),
            ("embaixo", b.bottom - p.bottom),
        ];
        // 1. Respiro único.
        for (ix, (side, gap)) in gaps.iter().enumerate() {
            let sideways = ix == 0 || ix == 2;
            // A frente só encosta à esquerda (e em cima/embaixo).
            let required = match part.kind {
                "lead" => ix != 2 && *gap < NEAR,
                _ => sideways || *gap < NEAR,
            };
            if required && !near(*gap, INSET) {
                problems.push(format!(
                    "{}: respiro {side} de {gap:.2} px (regra: {INSET} px)",
                    part.key
                ));
            }
        }
        // 2. Cantos concêntricos (mídia e frente).
        if part.kind != "row" {
            let touches = |a: f32, b: f32| near(a, INSET) && near(b, INSET);
            let corners = [
                (
                    "superior esquerdo",
                    part.corners.top_left,
                    bubble.corners.top_left,
                    touches(gaps[0].1, gaps[1].1),
                ),
                (
                    "superior direito",
                    part.corners.top_right,
                    bubble.corners.top_right,
                    touches(gaps[2].1, gaps[1].1),
                ),
                (
                    "inferior direito",
                    part.corners.bottom_right,
                    bubble.corners.bottom_right,
                    touches(gaps[2].1, gaps[3].1),
                ),
                (
                    "inferior esquerdo",
                    part.corners.bottom_left,
                    bubble.corners.bottom_left,
                    touches(gaps[0].1, gaps[3].1),
                ),
            ];
            for (name, inner, outer, touching) in corners {
                let expected = if touching {
                    f32::from(outer) - INSET
                } else {
                    INNER
                };
                if !near(f32::from(inner), expected) {
                    problems.push(format!(
                        "{}: canto {name} com raio {:.2} (regra: {expected} = concêntrico com o balão)",
                        part.key,
                        f32::from(inner)
                    ));
                }
            }
        }
        // 3. Linha de arquivo.
        if part.kind == "row" {
            let (Some(lead), Some(body), Some(trail)) = (
                sibling(parts, part, "lead"),
                sibling(parts, part, "body"),
                sibling(parts, part, "trail"),
            ) else {
                problems.push(format!(
                    "{}: linha sem frente, corpo ou lugar de trás",
                    part.key
                ));
                continue;
            };
            let (l, bo, t) = (
                edges(&lead.bounds),
                edges(&body.bounds),
                edges(&trail.bounds),
            );
            for (name, e) in [("frente", &l), ("lugar de trás", &t)] {
                let (w, h) = (e.right - e.left, e.bottom - e.top);
                if !near(w, SIDE) || !near(h, SIDE) {
                    problems.push(format!(
                        "{}: {name} de {w:.2} × {h:.2} (regra: {SIDE} × {SIDE})",
                        part.key
                    ));
                }
            }
            if !near(bo.left - l.right, GAP) {
                problems.push(format!(
                    "{}: corpo a {:.2} px da frente (regra: {GAP})",
                    part.key,
                    bo.left - l.right
                ));
            }
            if !near(t.left - bo.right, GAP) {
                problems.push(format!(
                    "{}: lugar de trás a {:.2} px do corpo (regra: {GAP})",
                    part.key,
                    t.left - bo.right
                ));
            }
            let cy = |e: &Edges| (e.top + e.bottom) / 2.;
            if !near(cy(&l), cy(&bo)) || !near(cy(&t), cy(&bo)) {
                problems.push(format!(
                    "{}: frente, corpo e lugar de trás fora da mesma altura ({:.2}, {:.2}, {:.2})",
                    part.key,
                    cy(&l),
                    cy(&bo),
                    cy(&t)
                ));
            }
            columns.push((
                part.key.clone(),
                [l.left - b.left, bo.left - b.left, b.right - t.right],
            ));
            // 5. Ação no lugar.
            if let Some(action) = sibling(parts, part, "action") {
                let (ax, ay) = center(&action.bounds);
                let (tx, ty) = center(&trail.bounds);
                if !near(ax, tx) || !near(ay, ty) {
                    problems.push(format!(
                        "{}: botão fora do centro do lugar de trás ({:.2}, {:.2} × {tx:.2}, {ty:.2})",
                        action.key, ax, ay
                    ));
                }
            }
            // 6. Barra ligada à ação: só aparece com o botão girando ao lado.
            if let Some(progress) = sibling(parts, part, "progress") {
                let pr = edges(&progress.bounds);
                if !sibling(parts, part, "action").is_some_and(|a| a.value == Some(1.)) {
                    problems.push(format!(
                        "{}: barra de download sem o botão girando no lugar de trás",
                        progress.key
                    ));
                }
                if !near(pr.left, bo.left) || !near(t.left - pr.right, GAP) {
                    problems.push(format!(
                        "{}: barra de {:.2} a {:.2} (regra: do começo do corpo, {:.2}, até {GAP} px do lugar de trás, {:.2})",
                        progress.key,
                        pr.left,
                        pr.right,
                        bo.left,
                        t.left - GAP
                    ));
                }
            }
        }
    }
    // 4. Colunas iguais entre todos os anexos de arquivo.
    if let Some((first, reference)) = columns.first().cloned() {
        for (key, values) in &columns[1..] {
            for (ix, name) in ["frente", "começo do corpo", "lugar de trás"]
                .iter()
                .enumerate()
            {
                if !near(values[ix], reference[ix]) {
                    problems.push(format!(
                        "{key}: {name} a {:.2} px da borda do balão, {first} a {:.2}",
                        values[ix], reference[ix]
                    ));
                }
            }
        }
    }
    // 9. Texto junto do anexo: o mesmo espaço acima e abaixo.
    for text in parts.iter().filter(|p| p.kind == "attachment-text") {
        let Some(bubble) = bubble_of(text, &bubbles) else {
            continue;
        };
        let Some(attachment) = sibling(parts, text, "attachment") else {
            continue;
        };
        let (t, b, a) = (
            edges(&text.bounds),
            edges(&bubble.bounds),
            edges(&attachment.bounds),
        );
        let (above, below) = if t.top >= a.bottom - TOL {
            (t.top - a.bottom, b.bottom - t.bottom)
        } else {
            (t.top - b.top, a.top - t.bottom)
        };
        if !near(above, below) || !near(above, 10.) {
            problems.push(format!(
                "{}: texto junto do anexo com {above:.1} px acima e {below:.1} px abaixo (esperado 10 e 10)",
                text.key
            ));
        }
    }
    // 11. Mídia inteira no palco.
    for picture in parts.iter().filter(|p| p.kind == "viewer-picture") {
        let Some(given) = sibling(parts, picture, "pan") else {
            continue;
        };
        let size = |p: &Part| {
            (
                f32::from(p.bounds.size.width),
                f32::from(p.bounds.size.height),
            )
        };
        let ((w, h), (gw, gh)) = (size(picture), size(given));
        if !near(w, gw) || !near(h, gh) {
            problems.push(format!(
                "{}: mídia de {w:.1} × {h:.1} numa caixa de {gw:.1} × {gh:.1} (sai cortada; falta `aspect_ratio` no `img`?)",
                picture.key
            ));
        }
        if picture.value == Some(1.)
            && let Some(stage) = sibling(parts, picture, "stage")
        {
            let (p, s) = (edges(&picture.bounds), edges(&stage.bounds));
            let gap = (p.left - s.left)
                .min(s.right - p.right)
                .min(p.top - s.top)
                .min(s.bottom - p.bottom);
            if gap < crate::media_stage::INSET - TOL {
                problems.push(format!(
                    "{}: mídia a {gap:.1} px da borda do palco no ajuste (regra: {} ou mais)",
                    picture.key,
                    crate::media_stage::INSET
                ));
            }
        }
    }
    // 12. Sugestões na largura do campo.
    for popup in parts.iter().filter(|p| p.kind == "composer-popup") {
        let at = edges(&popup.bounds);
        // A moldura encostada na lista, em cima ou embaixo dela.
        let gap = |e: &Edges| (e.top - at.bottom).abs().min((at.top - e.bottom).abs());
        let owner = parts
            .iter()
            .filter(|p| p.kind == "composer-frame")
            .map(|p| (p, edges(&p.bounds)))
            .filter(|(_, e)| e.left < at.right && at.left < e.right)
            .min_by(|(_, a), (_, b)| gap(a).total_cmp(&gap(b)));
        if let (Some(width), Some((frame, e))) = (popup.value, owner)
            && !near(width, e.right - e.left)
        {
            problems.push(format!(
                "{}: lista de sugestões com {width:.1} px de largura (regra: {:.1}, a da moldura)",
                frame.key,
                e.right - e.left
            ));
        }
    }
    // 8. Documento de páginas sem a primeira página.
    for part in parts.iter().filter(|p| p.kind == "no-preview") {
        problems.push(format!(
            "{}: documento com páginas sem a prévia da primeira página",
            owner(part)
        ));
    }
    // 5. Mesma caixa para o botão em todos os estados.
    let actions: Vec<&Part> = parts.iter().filter(|p| p.kind == "action").collect();
    if let Some(first) = actions.first() {
        let size = |p: &Part| {
            (
                f32::from(p.bounds.size.width),
                f32::from(p.bounds.size.height),
            )
        };
        let (w, h) = size(first);
        for action in &actions[1..] {
            let (aw, ah) = size(action);
            if !near(aw, w) || !near(ah, h) {
                problems.push(format!(
                    "{}: botão de {aw:.2} × {ah:.2}, {} de {w:.2} × {h:.2} (o mesmo botão em todos os estados)",
                    action.key, first.key
                ));
            }
        }
    }
    problems
}

#[cfg(test)]
mod tests {
    use crate::kit::{Bounds, Corners, point, px, size};
    use crate::probe::Part;

    use super::check;

    fn part(key: &str, kind: &'static str, x: f32, y: f32, w: f32, h: f32, r: [f32; 4]) -> Part {
        Part {
            key: key.into(),
            kind,
            bounds: Bounds::new(point(px(x), px(y)), size(px(w), px(h))),
            corners: Corners {
                top_left: px(r[0]),
                top_right: px(r[1]),
                bottom_right: px(r[2]),
                bottom_left: px(r[3]),
            },
            layer: 0,
            value: None,
        }
    }

    /// Um balão de 288 × 48 com uma linha de arquivo certa.
    /// Regra 12: a lista com a largura da moldura passa; 2 px mais estreita
    /// (a medida por dentro da borda), não.
    #[test]
    fn suggestions_are_as_wide_as_the_frame() {
        let parts = |width: f32| {
            let mut popup = part(
                "composer-popup-1",
                "composer-popup",
                17.,
                1.,
                98.,
                20.,
                [0.; 4],
            );
            popup.value = Some(width);
            let frame = part("c-frame", "composer-frame", 16., 26., 100., 48., [0.; 4]);
            vec![popup, frame]
        };
        assert_eq!(check(&parts(100.)), Vec::<String>::new());
        assert_eq!(check(&parts(98.)).len(), 1);
    }

    fn file_message(id: &str, y: f32) -> Vec<Part> {
        vec![
            part(
                &format!("{id}-msg/bubble"),
                "bubble",
                0.,
                y,
                288.,
                48.,
                [8., 16., 16., 16.],
            ),
            part(&format!("{id}/row"), "row", 4., y + 4., 280., 40., [0.; 4]),
            part(
                &format!("{id}/lead"),
                "lead",
                4.,
                y + 4.,
                40.,
                40.,
                [4., 12., 12., 12.],
            ),
            part(
                &format!("{id}/body"),
                "body",
                56.,
                y + 4.,
                176.,
                40.,
                [0.; 4],
            ),
            part(
                &format!("{id}/trail"),
                "trail",
                244.,
                y + 4.,
                40.,
                40.,
                [0.; 4],
            ),
            part(
                &format!("{id}/action"),
                "action",
                250.,
                y + 10.,
                28.,
                28.,
                [0.; 4],
            ),
        ]
    }

    #[test]
    fn the_right_layout_passes() {
        let mut parts = file_message("voice", 0.);
        parts.extend(file_message("doc", 100.));
        assert_eq!(check(&parts), Vec::<String>::new());
    }

    #[test]
    fn a_thicker_inset_fails() {
        // O áudio antigo: conteúdo a 14 px das bordas.
        let mut parts = file_message("voice", 0.);
        parts[1].bounds.origin.x = px(14.);
        assert!(!check(&parts).is_empty());
    }

    #[test]
    fn a_corner_that_is_not_concentric_fails() {
        let mut parts = file_message("doc", 0.);
        parts[2].corners.top_left = px(10.); // `rounded-lg` no quadrado do tipo
        assert!(
            check(&parts)
                .iter()
                .any(|p| p.contains("canto superior esquerdo"))
        );
    }

    #[test]
    fn columns_that_do_not_line_up_fail() {
        let mut parts = file_message("voice", 0.);
        let mut doc = file_message("doc", 100.);
        // O corpo do documento 4 px mais para a direita que o do áudio.
        doc[3].bounds.origin.x = px(60.);
        doc[3].bounds.size.width = px(172.);
        parts.extend(doc);
        let problems = check(&parts);
        assert!(
            problems.iter().any(|p| p.contains("começo do corpo")),
            "{problems:?}"
        );
    }

    #[test]
    fn a_media_narrower_than_the_bubble_fails() {
        // A foto em pé com a legenda alargando o balão.
        let parts = vec![
            part(
                "m/bubble",
                "bubble",
                0.,
                0.,
                292.,
                400.,
                [16., 8., 16., 16.],
            ),
            part("p/media", "media", 4., 4., 280., 320., [12., 4., 12., 12.]),
        ];
        let problems = check(&parts);
        assert!(
            problems.iter().any(|p| p.contains("respiro direita")),
            "{problems:?}"
        );
    }

    #[test]
    fn a_dropped_piece_fails() {
        let mut parts = file_message("doc", 0.);
        parts.push(part(
            "sticker/dropped",
            "dropped",
            0.,
            0.,
            10.,
            10.,
            [0.; 4],
        ));
        let problems = check(&parts);
        assert!(
            problems.iter().any(|p| p.contains("não desenhada")),
            "{problems:?}"
        );
    }

    #[test]
    fn a_caption_stuck_to_the_attachment_fails() {
        // Balão 0..200 × 0..100, anexo de 4 a 60, legenda de 64 a 86 (4 px
        // acima, 14 abaixo): reprova; de 70 a 86 (10 e 10... com 90 no fim).
        let bubble = part("m/bubble", "bubble", 0., 0., 200., 100., [16.; 4]);
        let attachment = part("m/attachment", "attachment", 4., 4., 192., 56., [12.; 4]);
        let stuck = part(
            "m/text-after",
            "attachment-text",
            14.,
            64.,
            172.,
            22.,
            [0.; 4],
        );
        let problems = check(&[bubble.clone(), attachment.clone(), stuck]);
        assert!(
            problems.iter().any(|p| p.contains("texto junto do anexo")),
            "{problems:?}"
        );
        let centered = part(
            "m/text-after",
            "attachment-text",
            14.,
            70.,
            172.,
            20.,
            [0.; 4],
        );
        let problems = check(&[bubble, attachment, centered]);
        assert!(
            !problems.iter().any(|p| p.contains("texto junto do anexo")),
            "{problems:?}"
        );
    }

    #[test]
    fn shell_controls_reject_oversized_hit_targets_and_status() {
        for (kind, width, height, bad_width, bad_height) in [
            ("window-control", 46., 40., 47., 40.),
            ("search-toggle", 28., 28., 28., 30.),
            ("unread-status", 32., 16., 32., 18.),
        ] {
            for (w, h, valid) in [(width, height, true), (bad_width, bad_height, false)] {
                let mut measured = part("example/part", kind, 0., 0., w, h, [0.; 4]);
                measured.value = Some(height);
                assert_eq!(check(&[measured]).is_empty(), valid, "{kind} {w} × {h}");
            }
        }
    }

    #[test]
    fn a_paged_document_without_preview_fails() {
        let mut parts = file_message("doc", 0.);
        parts.push(part(
            "doc/no-preview",
            "no-preview",
            0.,
            0.,
            10.,
            10.,
            [0.; 4],
        ));
        let problems = check(&parts);
        assert!(
            problems.iter().any(|p| p.contains("sem a prévia")),
            "{problems:?}"
        );
    }

    #[test]
    fn a_media_cut_by_the_stage_fails() {
        // Palco 1000 × 600 e foto 3:4, encaixada em 426 × 568.
        let scene = |height: f32, zoom: f32| {
            let mut picture = part(
                "preview/picture",
                "viewer-picture",
                287.,
                16.,
                426.,
                height,
                [0.; 4],
            );
            picture.value = Some(zoom);
            vec![
                part(
                    "preview/stage",
                    "viewer-stage",
                    0.,
                    0.,
                    1000.,
                    600.,
                    [0.; 4],
                ),
                part("preview/pan", "viewer-pan", 287., 16., 426., 568., [0.; 4]),
                picture,
            ]
        };
        assert_eq!(check(&scene(568., 1.)), Vec::<String>::new());
        // A imagem mais alta que a caixa dela: cortada e na borda do palco.
        let problems = check(&scene(757., 1.));
        assert!(
            problems.iter().any(|p| p.contains("cortada")),
            "{problems:?}"
        );
        assert!(
            problems.iter().any(|p| p.contains("borda do palco")),
            "{problems:?}"
        );
        // Ampliada, passar do palco é o esperado.
        let zoomed: Vec<_> = scene(568., 2.)
            .into_iter()
            .map(|mut p| {
                if p.kind != "viewer-stage" {
                    p.bounds.size.height = px(1136.);
                }
                p
            })
            .collect();
        assert_eq!(check(&zoomed), Vec::<String>::new());
    }

    #[test]
    fn a_bar_without_the_spinning_button_fails() {
        // Documento já baixado (sem botão) que ainda recebia o progresso.
        let mut parts = file_message("doc", 0.);
        parts.retain(|p| p.kind != "action");
        parts.push(part(
            "doc/progress",
            "progress",
            56.,
            28.,
            176.,
            16.,
            [0.; 4],
        ));
        let problems = check(&parts);
        assert!(
            problems.iter().any(|p| p.contains("sem o botão")),
            "{problems:?}"
        );
    }

    #[test]
    fn a_confirmation_button_outside_the_card_fails() {
        let at = |x| {
            check(&[
                part("ask/card", "confirmation-card", 0., 0., 420., 120., [0.; 4]),
                part("ask/deny", "confirmation-button", x, 80., 60., 28., [0.; 4]),
            ])
        };
        assert_eq!(at(340.), Vec::<String>::new());
        assert!(at(480.).iter().any(|p| p.contains("fora do cartão")));
    }

    #[test]
    fn a_loose_progress_bar_fails() {
        let mut parts = file_message("doc", 0.);
        // A barra de antes: de ponta a ponta do cartão.
        parts.push(part(
            "doc/progress",
            "progress",
            14.,
            30.,
            260.,
            16.,
            [0.; 4],
        ));
        assert!(check(&parts).iter().any(|p| p.contains("barra")));
    }
}
