//! Regra do começo (infraestrutura do portão; decisão do usuário de
//! 03/12/2026, depois de a lista de resultados da busca do Zapzap abrir
//! rolada até o fim sem que nenhum portão visse).
//!
//! Uma área com rolagem descansa no começo: conteúdo que chega (lotes de uma
//! busca, linhas que carregam) não a leva para baixo sozinho. Ela só sai do
//! começo por um gesto de rolagem (roda, arrasto, teclado, clique, `reveal`).
//! As áreas que acompanham o conteúdo de propósito (o fim de uma conversa, o
//! cursor de um campo) se marcam com [`crate::ScrollArea::follows_content`]
//! (a medida `scroll-viewport` vale 1) e ficam de fora.
//!
//! Como se mede: as medidas do `ScrollArea` (`id/scrollbar`, valor = fração
//! rolada, só com rolagem; `id/scroll-viewport`). Depois de um passo sem
//! gesto que veio de outro passo sem gesto (a rolagem suave de um gesto
//! anterior já terminou ou foi gravada), toda área que estava no começo, ou
//! que ainda não tinha barra, tem de continuar no começo.

use std::collections::BTreeMap;

use crate::probe::Part;

/// Abaixo disso, a área está no começo (fração da trilha).
const TOL: f32 = 0.001;

/// As áreas que descansam no começo e a fração rolada de cada uma.
pub fn areas(parts: &[Part]) -> BTreeMap<String, f32> {
    let follows: Vec<&str> = parts
        .iter()
        .filter(|p| p.kind == "scroll-viewport" && p.value.is_some_and(|v| v > 0.5))
        .filter_map(|p| p.key.strip_suffix("/scroll-viewport"))
        .collect();
    parts
        .iter()
        .filter(|p| p.kind == "scrollbar")
        .filter_map(|p| {
            let owner = p.key.strip_suffix("/scrollbar")?;
            (!follows.contains(&owner)).then(|| (owner.to_string(), p.value.unwrap_or(0.)))
        })
        .collect()
}

/// As áreas que saíram do começo entre `before` e `after` (com o motivo).
pub fn moved(before: &BTreeMap<String, f32>, after: &BTreeMap<String, f32>) -> Vec<String> {
    after
        .iter()
        .filter(|&(_, &now)| now > TOL)
        .filter_map(|(owner, &now)| match before.get(owner) {
            Some(&was) if was <= TOL => Some(format!(
                "{owner}: estava no começo e rolou sozinha até {:.0} % sem gesto de rolagem",
                now * 100.
            )),
            Some(_) => None,
            None => Some(format!(
                "{owner}: apareceu já rolada ({:.0} %) sem gesto de rolagem (a lista nova abre no começo)",
                now * 100.
            )),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::{areas, moved};
    use crate::kit::{Bounds, Corners, px};
    use crate::probe::Part;

    fn part(key: &str, kind: &'static str, value: Option<f32>) -> Part {
        Part {
            key: key.into(),
            kind,
            bounds: Bounds::default(),
            corners: Corners::all(px(0.)),
            value,
            layer: 0,
        }
    }

    #[test]
    fn lista_que_aparece_rolada_reprova() {
        let before = areas(&[]);
        let after = areas(&[
            part("busca/scrollbar", "scrollbar", Some(0.99)),
            part("busca/scroll-viewport", "scroll-viewport", None),
        ]);
        assert_eq!(moved(&before, &after).len(), 1);
    }

    #[test]
    fn lista_que_acompanha_o_conteudo_fica_de_fora() {
        let after = areas(&[
            part("conversa/scrollbar", "scrollbar", Some(1.)),
            part("conversa/scroll-viewport", "scroll-viewport", Some(1.)),
        ]);
        assert!(after.is_empty());
    }

    #[test]
    fn lista_no_comeco_que_continua_no_comeco_passa() {
        let parts = [
            part("busca/scrollbar", "scrollbar", Some(0.)),
            part("busca/scroll-viewport", "scroll-viewport", None),
        ];
        assert!(moved(&areas(&[]), &areas(&parts)).is_empty());
        let rolled = [part("busca/scrollbar", "scrollbar", Some(0.4))];
        assert_eq!(moved(&areas(&parts), &areas(&rolled)).len(), 1);
        // Já rolada pelo usuário: pode continuar onde está ou mudar.
        assert!(moved(&areas(&rolled), &areas(&rolled)).is_empty());
    }
}
