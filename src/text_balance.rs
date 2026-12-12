//! Regra do texto equilibrado (infraestrutura do portão sem janela; decisão
//! do usuário de 03/12/2026, depois de a linha de conversa da busca do
//! Zapzap, sem subtítulo, mostrar o nome colado no alto e um vazio embaixo,
//! desalinhado da foto, sem que nenhum portão visse).
//!
//! O defeito não aparece nas caixas: a coluna de texto do `Item` continua
//! centrada na foto, porque a linha vazia (`preview("")`) ocupa a altura de
//! uma linha. Aparece na tinta. Por isso a regra olha a cena pintada
//! ([`crate::painted`]): dentro da coluna de texto de cada linha com mídia
//! (medida `item-text`, gravada pelo [`crate::Item`]), o espaço livre acima
//! da tinta dos glifos e o espaço livre abaixo dela diferem no máximo
//! [`TOL`] px. Ícones (`Svg`), imagens e emoji colorido não contam; só a tinta do
//! texto.
//!
//! Dentro de um modal, só conta o texto do próprio modal: o desenhado depois
//! do fundo do popup da camada da linha ([`Part::layer`], como na regra do
//! espaço da barra). O texto da tela de trás (a conversa sob um Dialog que
//! ainda está aparecendo, meio transparente) foi desenhado antes do fundo
//! que o cobre e não é da linha; o do modal, com ou sem área rolável, vem
//! depois.
//!
//! Folga: com uma linha, o espaço do acento em cima e o da perna (g, j, p)
//! embaixo deixam até ~3 px de diferença; com duas linhas (título e
//! descrição), outro tanto. Uma linha vazia inteira (20 px) passa longe.

use gpui::Bounds;

use crate::painted::{Frame, Prim, SpriteKind};
use crate::probe::Part;

/// Diferença máxima entre o espaço acima e abaixo da tinta (px).
pub const TOL: f32 = 6.;

/// A menor ordem de desenho dos fundos do popup (a caixa dele, ou a de
/// dentro da borda com `bg-clip-padding`).
fn popup_order(popup: &Bounds<gpui::Pixels>, frame: &Frame) -> Option<u32> {
    let (x, y) = (f32::from(popup.origin.x), f32::from(popup.origin.y));
    let (w, h) = (f32::from(popup.size.width), f32::from(popup.size.height));
    frame
        .prims
        .iter()
        .filter_map(|prim| match prim {
            Prim::Quad {
                bounds,
                background: Some(_),
                order,
                ..
            } if (bounds.origin.x - x).abs() <= 1.5
                && (bounds.origin.y - y).abs() <= 1.5
                && (bounds.size.width - w).abs() <= 3.
                && (bounds.size.height - h).abs() <= 3. =>
            {
                Some(*order)
            }
            _ => None,
        })
        .min()
}

/// As colunas de texto desequilibradas, com a medida.
pub fn unbalanced(parts: &[Part], frame: &Frame) -> Vec<String> {
    let mut out = Vec::new();
    for part in parts.iter().filter(|p| p.kind == "item-text") {
        // A ordem do fundo do popup da camada da linha (fora de modal, ou
        // sem fundo achado, nenhuma: todo texto conta).
        let floor: Option<u32> = (part.layer > 0)
            .then(|| {
                parts
                    .iter()
                    .find(|p| p.kind == "modal-popup" && p.layer == part.layer)
            })
            .flatten()
            .and_then(|p| popup_order(&p.bounds, frame));
        let b = &part.bounds;
        let (left, top) = (f32::from(b.origin.x), f32::from(b.origin.y));
        let (right, bottom) = (
            left + f32::from(b.size.width),
            top + f32::from(b.size.height),
        );
        // A coluna inteira à vista: uma linha cortada pela borda da lista
        // não diz nada.
        let clip = crate::probe::visible(part);
        if f32::from(clip.size.height) + 0.5 < f32::from(b.size.height) {
            continue;
        }
        let mut ink: Option<(f32, f32)> = None;
        for prim in &frame.prims {
            // Só glifos de texto: o emoji colorido (sem cor própria, a
            // imagem do glifo) tem a caixa do desenho maior que a linha.
            let Prim::Sprite {
                bounds,
                kind: SpriteKind::Glyph { .. },
                clip: glyph_clip,
                color: Some(_),
                order,
            } = prim
            else {
                continue;
            };
            // Só o texto da própria linha: o recorte dele contém a coluna
            // inteira (a lista em volta) ou cabe dentro dela (o corte com
            // reticências do título ou da descrição). Um menu aberto por
            // cima tem o próprio recorte, que não é nenhum dos dois.
            let (cl, ct) = (glyph_clip.origin.x, glyph_clip.origin.y);
            let (cr, cb) = (cl + glyph_clip.size.width, ct + glyph_clip.size.height);
            let contains =
                cl <= left + 0.5 && ct <= top + 0.5 && cr >= right - 0.5 && cb >= bottom - 0.5;
            let inside =
                cl >= left - 0.5 && ct >= top - 0.5 && cr <= right + 0.5 && cb <= bottom + 0.5;
            if !contains && !inside {
                continue;
            }
            let cx = bounds.origin.x + bounds.size.width / 2.;
            let cy = bounds.origin.y + bounds.size.height / 2.;
            if cx < left || cx > right || cy < top || cy > bottom {
                continue;
            }
            if floor.is_some_and(|floor| *order <= floor) {
                continue;
            }
            let (t, btm) = (bounds.origin.y, bounds.origin.y + bounds.size.height);
            ink = Some(match ink {
                Some((a, z)) => (a.min(t), z.max(btm)),
                None => (t, btm),
            });
        }
        let Some((ink_top, ink_bottom)) = ink else {
            continue;
        };
        let above = ink_top - top;
        let below = bottom - ink_bottom;
        if (above - below).abs() > TOL {
            out.push(format!(
                "{}: texto desequilibrado na linha ({above:.1} px livres acima da tinta, {below:.1} abaixo; máximo {TOL} de diferença): uma linha vazia ou o texto fora do centro da foto",
                part.key
            ));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use gpui::{Bounds, point, px, size};

    use super::unbalanced;
    use crate::painted::{Frame, Prim, SpriteKind};
    use crate::probe::Part;

    fn b(x: f32, y: f32, w: f32, h: f32) -> Bounds<f32> {
        Bounds {
            origin: point(x, y),
            size: size(w, h),
        }
    }

    fn glyph(y: f32, clip: Bounds<f32>, order: u32) -> Prim {
        Prim::Sprite {
            bounds: b(120., y, 10., 20.),
            clip,
            color: Some([1., 1., 1., 1.]),
            kind: SpriteKind::Glyph {
                font: gpui::FontId(0),
                size: 14.,
            },
            order,
        }
    }

    /// O fundo do popup (ordem 2).
    fn popup() -> Prim {
        Prim::Quad {
            bounds: b(50., 50., 600., 600.),
            clip: b(0., 0., 1280., 820.),
            background: Some([0.1, 0.1, 0.1, 0.5]),
            border_widths: [0.; 4],
            border_color: [0.; 4],
            radii: [0.; 4],
            order: 2,
        }
    }

    fn frame(prims: Vec<Prim>) -> Frame {
        Frame {
            prims,
            layout: Vec::new(),
            at: None,
        }
    }

    fn part(key: &str, kind: &'static str, x: f32, y: f32, w: f32, h: f32) -> Part {
        Part {
            key: key.into(),
            kind,
            bounds: Bounds {
                origin: point(px(x), px(y)),
                size: size(px(w), px(h)),
            },
            corners: crate::probe::square(),
            value: None,
            layer: 1,
        }
    }

    /// Uma linha dentro de um Dialog (camada 1) e o popup dele.
    fn modal() -> Vec<Part> {
        vec![
            part(
                "coss-modal-1/modal-popup",
                "modal-popup",
                50.,
                50.,
                600.,
                600.,
            ),
            part("teste-texto/item-text", "item-text", 100., 100., 300., 40.),
        ]
    }

    #[test]
    fn text_behind_a_modal_does_not_count() {
        // A conversa de trás (antes do fundo do popup, meio transparente)
        // tem texto na coluna; a linha do Dialog está centrada.
        let window = b(0., 0., 1280., 820.);
        let behind = glyph(125., window, 1);
        let own = glyph(110., window, 3);
        let found = unbalanced(&modal(), &frame(vec![behind, popup(), own]));
        assert!(found.is_empty(), "{found:?}");
    }

    #[test]
    fn stray_text_of_the_modal_itself_still_unbalances() {
        // O mesmo texto desalinhado, mas do próprio Dialog (depois do fundo,
        // sem área rolável: recorte da janela), reprova.
        let window = b(0., 0., 1280., 820.);
        let stray = glyph(125., window, 3);
        let own = glyph(110., window, 3);
        let found = unbalanced(&modal(), &frame(vec![popup(), stray, own]));
        assert_eq!(found.len(), 1, "{found:?}");
    }

    #[test]
    fn small_clipped_text_behind_a_modal_does_not_count() {
        // Texto de trás com recorte pequeno sob o popup (uma bolha) também
        // não é da linha.
        let behind = glyph(125., b(100., 100., 300., 60.), 1);
        let own = glyph(110., b(0., 0., 1280., 820.), 3);
        let found = unbalanced(&modal(), &frame(vec![behind, popup(), own]));
        assert!(found.is_empty(), "{found:?}");
    }
}
