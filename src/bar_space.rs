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
//! Duas coisas do desenho que não são destaque (12/12/2026, quando o
//! Dialog chegou): o GPUI desenha um quad com cantos ou borda em pedaços
//! (miolo e tiras), e a tira de um popup sobre uma lista tem o recorte
//! dentro dela — o lugar do quad é a união dos recortes dos pedaços; e,
//! com um modal aberto, só contam as áreas da camada do modal de cima ou
//! acima dela, pela ordem de desenho (a camada cobre o resto com `occlude`).
//!
//! Os roteiros conferem a regra depois de cada passo (o quadro do passo
//! contra o do anterior), no `hover-all` (cada parte contra o ponteiro fora)
//! e no `bar-sweep`, que passa o ponteiro por cada linha de cada área.

use std::collections::HashMap;

use gpui::{Bounds, point, size};

use crate::painted::{Frame, Prim};
use crate::probe::Part;

/// Exceções: áreas (pelo começo da chave do dono) que o coss desenha com o
/// conteúdo por baixo da barra de propósito, com o motivo.
pub const EXCEPTIONS: &[(&str, &str)] = &[(
    "tree-grid-many",
    "`TreeGrid::branch_bands`: as faixas vão de borda a borda e a barra passa por cima \
     delas, como no app de origem; as colunas ficam fora do espaço da barra (decisão do \
     usuário de 31/12/2026, só para esta opção)",
)];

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
///
/// Com um modal aberto (Drawer, Dialog, AlertDialog: a camada dele cobre a
/// janela com `occlude`), só contam as áreas da camada do modal de cima ou
/// acima dela (a lista do popup, um menu aberto dele): as de baixo não
/// recebem o ponteiro nem o teclado, e o popup que as cobre não é destaque
/// de linha delas. A camada é a ordem de desenho ([`Part::layer`]), não o
/// lugar: um menu que passa da borda do popup continua conferido.
pub fn spaces(parts: &[Part]) -> Vec<Space> {
    let top = parts
        .iter()
        .filter(|p| p.kind == "modal-popup")
        .map(|p| p.layer)
        .max()
        .unwrap_or(0);
    parts
        .iter()
        .filter(|p| p.kind == "scrollbar-track")
        .filter(|track| {
            parts.iter().any(|p| {
                p.kind == "scroll-viewport"
                    && track.key.strip_suffix("/scrollbar-track")
                        == p.key.strip_suffix("/scroll-viewport")
                    && p.layer >= top
            })
        })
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

/// A chave dos pedaços de um mesmo quad: a caixa inteira e o fundo.
///
/// O GPUI (`Window::insert_quad`) desenha um quad com cantos ou borda em
/// pedaços: o miolo (sem raios nem borda) e quatro tiras (o quad inteiro, ou
/// a cor da borda), cada um com o recorte original cortado ao pedaço. Todos
/// guardam a caixa inteira; o fundo é o do quad, ou a cor da borda nas
/// tiras de uma borda lisa (que juntam entre si).
fn piece_key(prim: &Prim) -> Vec<i32> {
    let q = |v: f32| (v * 4.).round() as i32;
    match prim {
        Prim::Quad {
            bounds, background, ..
        } => {
            let mut k = vec![
                q(bounds.left()),
                q(bounds.top()),
                q(bounds.size.width),
                q(bounds.size.height),
            ];
            k.extend(
                background
                    .unwrap_or_default()
                    .iter()
                    .map(|v| (v * 1000.).round() as i32),
            );
            k
        }
        _ => Vec::new(),
    }
}

/// Para cada quad, a união dos recortes dos pedaços dele: o recorte com que
/// foi desenhado (o pedaço sozinho só mostra o recorte cortado à tira). Sem
/// isso, a tira esquerda de um popup que passa sobre uma lista tem o recorte
/// dentro da lista e parece desenhada nela. A união nunca passa do recorte
/// original: um destaque de linha continua preso à área dele.
fn drawn_in(frame: &Frame) -> HashMap<Vec<i32>, Bounds<f32>> {
    let mut out: HashMap<Vec<i32>, Bounds<f32>> = HashMap::new();
    for prim in &frame.prims {
        if let Prim::Quad { clip, .. } = prim {
            out.entry(piece_key(prim))
                .and_modify(|u| *u = u.union(clip))
                .or_insert(*clip);
        }
    }
    out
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
    let origins = drawn_in(now);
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
        // Onde o quad foi desenhado: a união dos recortes dos pedaços dele
        // (ver [`drawn_in`]); a sombra não é dividida.
        let drawn = match prim {
            Prim::Quad { .. } => origins.get(&piece_key(prim)).copied().unwrap_or(clip),
            _ => clip,
        };
        for space in spaces {
            // Desenhada dentro da área (o recorte dela), não um popup por cima.
            if !within(drawn, space.viewport) {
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
    use crate::probe::Part;
    use gpui::{Bounds, point, px, size};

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

    /// Os pedaços em que o GPUI (`insert_quad`) desenha um quad com cantos:
    /// o miolo (sem raios) e as quatro tiras, cada um com o recorte cortado.
    fn pieces(bounds: Bounds<f32>, clip: Bounds<f32>, edge: f32) -> Vec<Prim> {
        let inner = b(
            bounds.left() + edge,
            bounds.top() + edge,
            bounds.size.width - 2. * edge,
            bounds.size.height - 2. * edge,
        );
        let strips = [
            b(bounds.left(), bounds.top(), bounds.size.width, edge),
            b(bounds.left(), inner.bottom(), bounds.size.width, edge),
            b(bounds.left(), inner.top(), edge, inner.size.height),
            b(inner.right(), inner.top(), edge, inner.size.height),
        ];
        let cut = |piece: Bounds<f32>| super::intersect(clip, piece);
        let mut out = Vec::new();
        if let Some(c) = cut(inner) {
            out.push(Prim::Quad {
                bounds,
                clip: c,
                background: Some([0.5, 0.5, 0.5, 1.]),
                border_widths: [0.; 4],
                border_color: [0.; 4],
                radii: [0.; 4],
                order: 0,
            });
        }
        out.extend(
            strips
                .into_iter()
                .filter_map(cut)
                .map(|c| quad(bounds, c, 1.)),
        );
        out
    }

    #[test]
    fn popup_strips_over_a_list_are_not_highlights() {
        // Um Dialog de 512 de largura cuja tira esquerda (10 px) cai sobre o
        // espaço da barra da lista: o recorte da tira fica dentro da lista,
        // mas o popup foi desenhado com o recorte da janela.
        let window = b(0., 0., 1280., 820.);
        let popup = pieces(b(345., 150., 512., 227.), window, 10.);
        assert!(
            popup.iter().any(
                |p| matches!(p, Prim::Quad { clip, .. } if super::within(*clip, space().viewport))
            ),
            "uma tira tem o recorte dentro da lista"
        );
        let found = invasions(Some(&frame(vec![])), &frame(popup), &[space()]);
        assert!(found.is_empty(), "{found:?}");
    }

    #[test]
    fn sliced_row_highlight_into_bar_is_caught() {
        // O destaque de linha com cantos também chega em pedaços; recortado
        // pela área, continua dela e continua pego ao entrar na barra.
        let area = b(0., 0., 360., 600.);
        let row = pieces(b(8., 100., 344., 62.), area, 8.);
        let found = invasions(Some(&frame(vec![])), &frame(row), &[space()]);
        assert!(!found.is_empty());
        // Um destaque maior que a área (passa da borda) também.
        let wide = pieces(b(8., 100., 420., 62.), area, 8.);
        let found = invasions(Some(&frame(vec![])), &frame(wide), &[space()]);
        assert!(!found.is_empty());
    }

    fn part(key: &str, kind: &'static str, x: f32, y: f32, w: f32, h: f32, v: Option<f32>) -> Part {
        let layer = key
            .strip_prefix("coss-modal-")
            .and_then(|k| k.split('/').next()?.parse().ok())
            .unwrap_or(0);
        Part {
            layer,
            key: key.into(),
            kind,
            bounds: Bounds {
                origin: point(px(x), px(y)),
                size: size(px(w), px(h)),
            },
            corners: crate::probe::square(),
            value: v,
        }
    }

    #[test]
    fn under_a_modal_only_the_top_layer_areas_count() {
        let on = |mut p: Part, layer: u32| {
            p.layer = layer;
            p
        };
        // A lista da janela, a lista do Dialog e, por cima, um AlertDialog.
        let list = [
            part(
                "lista/scrollbar-track",
                "scrollbar-track",
                350.,
                4.,
                6.,
                592.,
                None,
            ),
            part(
                "lista/scroll-viewport",
                "scroll-viewport",
                0.,
                0.,
                360.,
                600.,
                None,
            ),
        ];
        let inner = [
            on(
                part(
                    "dados/scrollbar-track",
                    "scrollbar-track",
                    880.,
                    104.,
                    6.,
                    500.,
                    None,
                ),
                1,
            ),
            on(
                part(
                    "dados/scroll-viewport",
                    "scroll-viewport",
                    384.,
                    100.,
                    512.,
                    508.,
                    None,
                ),
                1,
            ),
        ];
        // Um menu aberto de dentro do Dialog, passando da borda do popup.
        let menu = [
            on(
                part(
                    "menu/scrollbar-track",
                    "scrollbar-track",
                    1000.,
                    304.,
                    6.,
                    192.,
                    None,
                ),
                1,
            ),
            on(
                part(
                    "menu/scroll-viewport",
                    "scroll-viewport",
                    850.,
                    300.,
                    160.,
                    200.,
                    None,
                ),
                1,
            ),
        ];
        let dialog = part(
            "coss-modal-1/modal-popup",
            "modal-popup",
            384.,
            40.,
            512.,
            600.,
            Some(0.),
        );
        let alert = part(
            "coss-modal-2/modal-popup",
            "modal-popup",
            384.,
            200.,
            512.,
            200.,
            Some(1.),
        );
        let owners = |parts: &[Part]| {
            super::spaces(parts)
                .into_iter()
                .map(|s| s.owner)
                .collect::<Vec<_>>()
        };
        let mut parts: Vec<Part> = list.iter().chain(&inner).cloned().collect();
        assert_eq!(owners(&parts), ["lista", "dados"]);
        parts.push(dialog.clone());
        assert_eq!(
            owners(&parts),
            ["dados"],
            "o hover dentro do Dialog continua conferido"
        );
        parts.extend(menu.iter().cloned());
        assert_eq!(
            owners(&parts),
            ["dados", "menu"],
            "o menu aberto do Dialog continua conferido, mesmo fora do popup"
        );
        parts.push(alert);
        assert!(owners(&parts).is_empty());
        // O hover que entra na barra da lista do Dialog continua pego.
        let mut with_dialog: Vec<Part> = list.iter().chain(&inner).cloned().collect();
        with_dialog.push(dialog);
        let spaces = super::spaces(&with_dialog);
        let area = b(384., 100., 512., 508.);
        let row = frame(vec![quad(b(392., 200., 496., 62.), area, 1.)]);
        assert_eq!(invasions(Some(&frame(vec![])), &row, &spaces).len(), 1);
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
