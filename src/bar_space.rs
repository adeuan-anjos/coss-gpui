//! Regra do espaço da barra (infraestrutura do portão; decisão do usuário de
//! 02/12/2026, depois de o destaque das linhas da busca do Zapzap passar por
//! baixo da barra de rolagem sem que nenhum portão visse).
//!
//! Em toda área com rolagem vertical, o espaço da barra é a faixa da trilha
//! (`m-1 w-1.5`) até a borda direita da área: [`crate::scroll_area::GUTTER`]
//! px. O destaque de hover, a seleção e o foco de uma linha não podem entrar
//! nele: a barra aparece por cima e corta o destaque (a lista normal de
//! conversas deixa o espaço livre; a da busca não deixava).
//!
//! Como se mede, sem depender de marcação em cada componente: a cena
//! desenhada ([`crate::painted`]) de agora contra a de antes do gesto. O que
//! é **novo** (um quad ou sombra cuja forma e cor não existiam antes: o fundo
//! do hover, a seleção, o anel de foco) e foi desenhado **dentro** da área
//! (recortado por ela) não pode cruzar a borda do espaço da barra. O que
//! só muda de lugar (rolagem) não é novo; o fundo da área inteira (da altura
//! dela) e o degradê do `scrollFade` não são destaque; o polegar e a trilha
//! ficam dentro do espaço e não cruzam a borda.
//!
//! Os roteiros conferem a regra depois de cada passo (o quadro do passo
//! contra o do anterior), no `hover-all` (cada parte contra o ponteiro fora)
//! e no `bar-sweep`, que passa o ponteiro por cada linha de cada área.

use std::collections::HashMap;

use gpui::{Bounds, point, size};

use crate::painted::{Frame, Prim};
use crate::probe::Part;

/// Exceções: áreas (pelo começo da chave do dono) que o coss desenha com o
/// conteúdo por baixo da barra de propósito, com o motivo. Vazia: nada no
/// coss-gpui nem no Zapzap precisou de uma.
pub const EXCEPTIONS: &[(&str, &str)] = &[];

/// Tolerância: meio pixel lógico.
const TOL: f32 = 0.5;

/// O espaço da barra vertical de uma área com rolagem.
#[derive(Clone, Debug)]
pub struct Space {
    /// A chave da área (`id` do `ScrollArea`).
    pub owner: String,
    /// A caixa da área.
    pub viewport: Bounds<f32>,
    /// Da trilha até a borda direita, na altura da trilha.
    pub bar: Bounds<f32>,
}

fn f(b: &Bounds<gpui::Pixels>) -> Bounds<f32> {
    Bounds {
        origin: point(f32::from(b.origin.x), f32::from(b.origin.y)),
        size: size(f32::from(b.size.width), f32::from(b.size.height)),
    }
}

/// Os espaços das barras verticais à vista (as áreas com rolagem medidas
/// pelo `ScrollArea`: `scrollbar-track` e `scroll-viewport`).
pub fn spaces(parts: &[Part]) -> Vec<Space> {
    parts
        .iter()
        .filter(|p| p.kind == "scrollbar-track")
        .filter_map(|track| {
            let owner = track.key.strip_suffix("/scrollbar-track")?;
            let viewport = parts.iter().find(|p| {
                p.kind == "scroll-viewport" && p.key == format!("{owner}/scroll-viewport")
            })?;
            let (track, viewport) = (f(&track.bounds), f(&viewport.bounds));
            if EXCEPTIONS
                .iter()
                .any(|(prefix, _)| owner.starts_with(prefix))
            {
                return None;
            }
            Some(Space {
                owner: owner.to_string(),
                viewport,
                bar: Bounds {
                    origin: track.origin,
                    size: size(viewport.right() - track.left(), track.size.height),
                },
            })
        })
        .collect()
}

/// Forma, cor e posição horizontal de uma primitiva, sem a vertical (rolar
/// não a faz nova; ir para o lado, encostar na barra, faz).
fn signature(prim: &Prim) -> Option<Vec<i32>> {
    let q = |v: f32| (v * 4.).round() as i32;
    let c = |c: &[f32; 4]| {
        c.iter()
            .map(|v| (v * 1000.).round() as i32)
            .collect::<Vec<_>>()
    };
    match prim {
        Prim::Quad {
            bounds,
            background,
            border_widths,
            border_color,
            radii,
            ..
        } => {
            let mut s = vec![
                0,
                q(bounds.left()),
                q(bounds.size.width),
                q(bounds.size.height),
            ];
            s.extend(background.as_ref().map(c).unwrap_or_default());
            s.extend(border_widths.iter().map(|v| q(*v)));
            s.extend(c(border_color));
            s.extend(radii.iter().map(|v| q(*v)));
            Some(s)
        }
        Prim::Shadow {
            shape,
            blur,
            color,
            inset,
            ..
        } => {
            let mut s = vec![
                1,
                q(shape.left()),
                q(shape.size.width),
                q(shape.size.height),
                q(*blur),
            ];
            s.extend(c(color));
            s.push(*inset as i32);
            Some(s)
        }
        _ => None,
    }
}

fn intersect(a: Bounds<f32>, b: Bounds<f32>) -> Option<Bounds<f32>> {
    let left = a.left().max(b.left());
    let top = a.top().max(b.top());
    let right = a.right().min(b.right());
    let bottom = a.bottom().min(b.bottom());
    (right - left > TOL && bottom - top > TOL).then(|| Bounds {
        origin: point(left, top),
        size: size(right - left, bottom - top),
    })
}

fn within(inner: Bounds<f32>, outer: Bounds<f32>) -> bool {
    inner.left() >= outer.left() - TOL
        && inner.top() >= outer.top() - TOL
        && inner.right() <= outer.right() + TOL
        && inner.bottom() <= outer.bottom() + TOL
}

/// Uma primitiva nova que entra no espaço da barra.
#[derive(Clone, Debug, PartialEq)]
pub struct Invasion {
    pub owner: String,
    /// `destaque` (quad) ou `anel` (sombra).
    pub what: &'static str,
    /// O que se vê da primitiva (recortada pela área).
    pub visible: Bounds<f32>,
    /// Onde começa o espaço da barra.
    pub bar_left: f32,
    /// A caixa inteira, o fundo (rgba), a borda e os raios: para achar a
    /// peça que pintou.
    pub detail: String,
}

impl Invasion {
    pub fn describe(&self) -> String {
        let v = self.visible;
        format!(
            "{}: {} em x {:.1}–{:.1}, y {:.1}–{:.1} entra {:.1} px no espaço da barra (de x {:.1}; {})",
            self.owner,
            self.what,
            v.left(),
            v.right(),
            v.top(),
            v.bottom(),
            v.right().min(self.bar_left + 10.) - self.bar_left,
            self.bar_left,
            self.detail,
        )
    }
}

/// O que há de novo em `now` (contra `before`; `None`: tudo é novo) e
/// invade o espaço de alguma barra.
pub fn invasions(before: Option<&Frame>, now: &Frame, spaces: &[Space]) -> Vec<Invasion> {
    if spaces.is_empty() {
        return Vec::new();
    }
    let mut seen: HashMap<Vec<i32>, usize> = HashMap::new();
    for prim in before.map(|f| f.prims.as_slice()).unwrap_or(&[]) {
        if let Some(s) = signature(prim) {
            *seen.entry(s).or_default() += 1;
        }
    }
    let mut out: Vec<Invasion> = Vec::new();
    for prim in &now.prims {
        let Some(sig) = signature(prim) else { continue };
        if let Some(n) = seen.get_mut(&sig)
            && *n > 0
        {
            *n -= 1;
            continue;
        }
        let r = |v: &[f32]| {
            v.iter()
                .map(|x| format!("{x:.2}"))
                .collect::<Vec<_>>()
                .join(" ")
        };
        let (what, shape, clip, visible_paint, detail) = match prim {
            Prim::Quad {
                bounds,
                clip,
                background,
                border_widths,
                border_color,
                radii,
                ..
            } => {
                // Sem fundo liso (o degradê do `scrollFade`) e sem nada
                // pintado: não é destaque.
                let fill = background.is_some_and(|c| c[3] > 0.02);
                let line = border_widths.iter().any(|w| *w > 0.) && border_color[3] > 0.02;
                let detail = format!(
                    "caixa {:.1}×{:.1}, fundo [{}], borda [{}] [{}], raios [{}]",
                    bounds.size.width,
                    bounds.size.height,
                    background.map(|c| r(&c)).unwrap_or_default(),
                    r(border_widths),
                    r(border_color),
                    r(radii)
                );
                ("destaque", *bounds, *clip, fill || line, detail)
            }
            Prim::Shadow {
                shape,
                clip,
                color,
                blur,
                ..
            } => (
                "anel",
                *shape,
                *clip,
                color[3] > 0.02,
                format!(
                    "forma {:.1}×{:.1}, cor [{}], desfoque {blur:.1}",
                    shape.size.width,
                    shape.size.height,
                    r(color)
                ),
            ),
            _ => continue,
        };
        if !visible_paint {
            continue;
        }
        let Some(visible) = intersect(shape, clip) else {
            continue;
        };
        for space in spaces {
            // Desenhada dentro da área (o recorte dela), não um popup por cima.
            if !within(clip, space.viewport) {
                continue;
            }
            // O fundo da área inteira (da altura e da largura dela, mesmo
            // recortado por um canto ou pela moldura) não é destaque de
            // linha. A largura conta: uma linha mais alta que a área (uma
            // bolha longa) não passa por fundo.
            let tall = shape.size.height >= space.viewport.size.height - 1.
                || visible.size.height >= space.viewport.size.height - 1.;
            let full = space.viewport.size.width - 1.;
            let wide = shape.size.width >= full || visible.size.width >= full;
            if tall && wide {
                continue;
            }
            let crosses = visible.left() < space.bar.left() - TOL
                && visible.right() > space.bar.left() + TOL
                && intersect(visible, space.bar).is_some();
            if crosses {
                let invasion = Invasion {
                    owner: space.owner.clone(),
                    what,
                    visible,
                    bar_left: space.bar.left(),
                    detail: format!(
                        "{detail}; área {:.1},{:.1} {:.1}×{:.1}; recorte {:.1},{:.1} {:.1}×{:.1}",
                        space.viewport.left(),
                        space.viewport.top(),
                        space.viewport.size.width,
                        space.viewport.size.height,
                        clip.left(),
                        clip.top(),
                        clip.size.width,
                        clip.size.height
                    ),
                };
                if !out.contains(&invasion) {
                    out.push(invasion);
                }
            }
        }
    }
    out
}

/// O destaque que o ponteiro acendeu numa área (o maior quad novo sob o
/// ponteiro), para a comparação numérica entre listas: a caixa e a folga
/// até o espaço da barra.
pub fn highlight_at(
    before: &Frame,
    now: &Frame,
    space: &Space,
    pointer: (f32, f32),
) -> Option<Bounds<f32>> {
    let mut seen: HashMap<Vec<i32>, usize> = HashMap::new();
    for prim in &before.prims {
        if let Some(s) = signature(prim) {
            *seen.entry(s).or_default() += 1;
        }
    }
    let mut best: Option<Bounds<f32>> = None;
    for prim in &now.prims {
        let Prim::Quad {
            bounds,
            clip,
            background: Some(bg),
            ..
        } = prim
        else {
            continue;
        };
        let Some(sig) = signature(prim) else { continue };
        if let Some(n) = seen.get_mut(&sig)
            && *n > 0
        {
            *n -= 1;
            continue;
        }
        if bg[3] <= 0.02 || !within(*clip, space.viewport) {
            continue;
        }
        let (x, y) = pointer;
        if x < bounds.left() || x > bounds.right() || y < bounds.top() || y > bounds.bottom() {
            continue;
        }
        if bounds.size.height >= space.viewport.size.height - 1. {
            continue;
        }
        let area = |b: &Bounds<f32>| b.size.width * b.size.height;
        if best.is_none_or(|b| area(bounds) > area(&b)) {
            best = Some(*bounds);
        }
    }
    best
}

#[cfg(test)]
mod tests {
    use super::{Space, invasions};
    use crate::painted::{Frame, Prim};
    use gpui::{Bounds, point, size};

    fn b(x: f32, y: f32, w: f32, h: f32) -> Bounds<f32> {
        Bounds {
            origin: point(x, y),
            size: size(w, h),
        }
    }

    fn quad(bounds: Bounds<f32>, clip: Bounds<f32>, alpha: f32) -> Prim {
        Prim::Quad {
            bounds,
            clip,
            background: Some([0.5, 0.5, 0.5, alpha]),
            border_widths: [0.; 4],
            border_color: [0.; 4],
            radii: [8.; 4],
            order: 0,
        }
    }

    fn space() -> Space {
        // Área de 360 × 600 em (0, 0); trilha a 4 px da borda, 6 de largura.
        Space {
            owner: "lista".into(),
            viewport: b(0., 0., 360., 600.),
            bar: b(350., 4., 10., 592.),
        }
    }

    fn frame(prims: Vec<Prim>) -> Frame {
        Frame {
            prims,
            ..Frame::default()
        }
    }

    #[test]
    fn hover_into_bar_is_caught() {
        let area = b(0., 0., 360., 600.);
        let before = frame(vec![]);
        // O destaque da busca: 8 px da borda, entra 2 px na barra.
        let now = frame(vec![quad(b(8., 100., 344., 62.), area, 1.)]);
        let found = invasions(Some(&before), &now, &[space()]);
        assert_eq!(found.len(), 1, "{found:?}");
        // A lista de conversas: 14 px da borda, fora do espaço.
        let ok = frame(vec![quad(b(14., 100., 332., 62.), area, 1.)]);
        assert!(invasions(Some(&before), &ok, &[space()]).is_empty());
    }

    #[test]
    fn moved_thumb_popup_and_background_are_not_highlights() {
        let area = b(0., 0., 360., 600.);
        let window = b(0., 0., 1280., 820.);
        let row = quad(b(8., 100., 344., 62.), area, 1.);
        let before = frame(vec![row.clone()]);
        // Só rolou: mesma forma em outro lugar.
        let moved = frame(vec![quad(b(8., 40., 344., 62.), area, 1.)]);
        assert!(invasions(Some(&before), &moved, &[space()]).is_empty());
        // O polegar dentro da trilha, um menu por cima (recorte da janela) e
        // o fundo da área inteira.
        let now = frame(vec![
            row,
            quad(b(350., 4., 6., 80.), area, 0.2),
            quad(b(200., 100., 220., 120.), window, 1.),
            quad(b(0., 0., 360., 600.), area, 1.),
        ]);
        assert!(invasions(Some(&before), &now, &[space()]).is_empty());
    }
}
