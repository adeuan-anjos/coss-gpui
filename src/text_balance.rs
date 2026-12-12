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
//! Folga: com uma linha, o espaço do acento em cima e o da perna (g, j, p)
//! embaixo deixam até ~3 px de diferença; com duas linhas (título e
//! descrição), outro tanto. Uma linha vazia inteira (20 px) passa longe.

use crate::painted::{Frame, Prim, SpriteKind};
use crate::probe::Part;

/// Diferença máxima entre o espaço acima e abaixo da tinta (px).
pub const TOL: f32 = 6.;

/// As colunas de texto desequilibradas, com a medida.
pub fn unbalanced(parts: &[Part], frame: &Frame) -> Vec<String> {
    let mut out = Vec::new();
    for part in parts.iter().filter(|p| p.kind == "item-text") {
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
                ..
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
