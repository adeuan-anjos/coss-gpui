//! As contas da árvore, sem desenho: as linhas achatadas uma vez, os contadores da
//! escolha em cada ramo e o lugar de cada linha.
//!
//! Tudo o que é proporcional ao total acontece quando os dados mudam ou um ramo abre
//! e fecha. Marcar uma folha sobe até a raiz; achar uma linha é uma busca binária.

use std::collections::{BTreeSet, HashMap};
use std::ops::Range;

use super::{Keys, TreeRow};
use crate::checkbox::CheckState;
use crate::kit::SharedString;

pub(super) const NONE: u32 = u32::MAX;

/// Uma linha da árvore. Os descendentes vêm logo depois dela, até `end`.
pub(super) struct Node {
    /// Sem os filhos, que são os nós seguintes.
    pub row: TreeRow,
    pub level: u32,
    pub parent: u32,
    pub end: u32,
    pub position: u32,
    pub siblings: u32,
    /// Quantas folhas se escolhem aqui dentro (numa folha, ela mesma).
    pub leaves: u32,
}

impl Node {
    pub fn is_leaf(&self) -> bool {
        self.leaves == 1 && !self.row.branch
    }
}

/// Uma linha da lista: um nó, ou o aviso de que o ramo `node` está vazio.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Line {
    pub node: u32,
    pub notice: bool,
}

/// As medidas da lista.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct Metrics {
    /// A altura que uma linha ocupa, com o espaço até a seguinte.
    pub slot: f64,
    /// Entre um ramo de fora e o seguinte.
    pub separator: f64,
    /// Em cima da primeira linha e embaixo da última.
    pub padding: f64,
}

#[derive(Default)]
pub(super) struct Model {
    pub nodes: Vec<Node>,
    /// O nó de cada chave.
    places: HashMap<SharedString, u32>,
    pub open: Vec<bool>,
    /// Só as folhas contam.
    pub picked: Vec<bool>,
    /// As escolhidas dentro de cada nó.
    on: Vec<u32>,
    /// Chaves que o app deu e não estão na árvore de agora.
    stray_open: Keys,
    pub stray_picked: Keys,
    pub branches: usize,
    /// Quantos deles estão abertos.
    opened: usize,
    /// As folhas escolhidas e todas elas, na árvore inteira: o cabeçalho as lê a cada
    /// quadro.
    total: (u32, u32),
    /// A última folha escolhida: numa escolha só, é ela, sem procurar.
    recent: Option<u32>,
    /// As chaves que vieram mais de uma vez.
    repeated: Vec<SharedString>,
    pub has_menu: bool,
    pub lines: Vec<Line>,
    /// A linha de cada nó; [`NONE`] dentro de um ramo fechado.
    line_of: Vec<u32>,
    /// O alto de cada linha.
    tops: Vec<f64>,
    metrics: Metrics,
}

fn flatten(rows: Vec<TreeRow>, level: u32, parent: u32, out: &mut Vec<Node>) -> u32 {
    let siblings = rows.len() as u32;
    let mut total = 0;
    for (ix, mut row) in rows.into_iter().enumerate() {
        let children = std::mem::take(&mut row.children);
        row.branch |= !children.is_empty();
        let own = out.len();
        let leaf = !row.branch && row.selectable;
        out.push(Node {
            row,
            level,
            parent,
            end: 0,
            position: ix as u32 + 1,
            siblings,
            leaves: leaf.into(),
        });
        if !children.is_empty() {
            out[own].leaves = flatten(children, level + 1, own as u32, out);
        }
        out[own].end = out.len() as u32;
        total += out[own].leaves;
    }
    total
}

/// Tira os nós de `gone`, com o que há neles, e refaz as contas dos que ficam.
fn without(nodes: Vec<Node>, gone: &[u32]) -> Vec<Node> {
    let mut moved = vec![NONE; nodes.len()];
    let mut kept: Vec<Node> = Vec::with_capacity(nodes.len());
    let mut skip = 0;
    for (ix, mut node) in nodes.into_iter().enumerate() {
        if gone.binary_search(&(ix as u32)).is_ok() {
            skip = skip.max(node.end as usize);
        }
        if ix < skip {
            continue;
        }
        moved[ix] = kept.len() as u32;
        if node.parent != NONE {
            node.parent = moved[node.parent as usize];
        }
        node.end = kept.len() as u32 + 1;
        node.leaves = (!node.row.branch && node.row.selectable).into();
        kept.push(node);
    }
    let mut children: HashMap<u32, u32> = HashMap::new();
    for node in &mut kept {
        let count = children.entry(node.parent).or_default();
        *count += 1;
        node.position = *count;
    }
    for ix in (0..kept.len()).rev() {
        kept[ix].siblings = children[&kept[ix].parent];
        let (parent, end, leaves) = (kept[ix].parent, kept[ix].end, kept[ix].leaves);
        if parent != NONE {
            let up = &mut kept[parent as usize];
            up.end = up.end.max(end);
            up.leaves += leaves;
        }
    }
    kept
}

impl Model {
    /// Troca as linhas. O que está aberto e escolhido segue as chaves. Devolve se a
    /// árvore é outra; com as mesmas chaves nos mesmos lugares, só os textos mudam.
    pub fn load(&mut self, rows: Vec<TreeRow>) -> bool {
        let mut nodes = Vec::with_capacity(self.nodes.len());
        flatten(rows, 1, NONE, &mut nodes);
        self.has_menu = nodes.iter().any(|node| node.row.menu.is_some());
        let same = nodes.len() == self.nodes.len()
            && nodes.iter().zip(&self.nodes).all(|(new, old)| {
                new.row.key == old.row.key
                    && (new.end, new.level, new.leaves) == (old.end, old.level, old.leaves)
                    && new.row.branch == old.row.branch
            });
        if same {
            self.nodes = nodes;
            return false;
        }
        let mut open = std::mem::take(&mut self.stray_open);
        open.extend(self.open_keys());
        let mut picked = std::mem::take(&mut self.stray_picked);
        picked.extend(self.picked_keys());
        // Uma chave repetida não diz de qual linha se fala: fica a primeira.
        let mut places = std::mem::take(&mut self.places);
        let mut place = |nodes: &[Node]| {
            places.clear();
            places.reserve(nodes.len());
            let nodes = nodes.iter().zip(0..);
            nodes
                .filter(|(node, ix)| *places.entry(node.row.key.clone()).or_insert(*ix) != *ix)
                .map(|(_, ix)| ix)
                .collect::<Vec<u32>>()
        };
        let gone = place(&nodes);
        let repeated: Vec<_> = gone
            .iter()
            .map(|ix| nodes[*ix as usize].row.key.clone())
            .collect();
        if !gone.is_empty() {
            nodes = without(nodes, &gone);
            place(&nodes);
        }
        self.places = places;
        if cfg!(debug_assertions) && !repeated.is_empty() && repeated != self.repeated {
            eprintln!(
                "TreeGrid: chaves repetidas, só a primeira linha de cada uma aparece: {repeated:?}"
            );
        }
        self.repeated = repeated;
        self.branches = nodes.iter().filter(|node| node.row.branch).count();
        self.nodes = nodes;
        self.set_open(open);
        self.set_picked(picked);
        self.lay_out(self.metrics);
        true
    }

    /// Troca o conteúdo de uma linha, sem os filhos.
    pub fn replace(&mut self, mut row: TreeRow) -> bool {
        let Some(node) = self.node(&row.key) else {
            return false;
        };
        let old = &mut self.nodes[node as usize].row;
        row.children = Vec::new();
        row.branch = old.branch;
        row.selectable = old.selectable;
        self.has_menu |= row.menu.is_some();
        *old = row;
        true
    }

    pub fn node(&self, key: &str) -> Option<u32> {
        self.places.get(key).copied()
    }

    pub fn at(&self, node: u32) -> &Node {
        &self.nodes[node as usize]
    }

    pub fn under(&self, node: u32) -> Range<usize> {
        node as usize..self.at(node).end as usize
    }

    fn open_keys(&self) -> impl Iterator<Item = SharedString> + '_ {
        let open = self.nodes.iter().zip(&self.open);
        open.filter(|(_, open)| **open)
            .map(|(node, _)| node.row.key.clone())
    }

    pub fn picked_keys(&self) -> impl Iterator<Item = SharedString> + '_ {
        let picked = self.nodes.iter().zip(&self.picked);
        picked
            .filter(|(_, on)| **on)
            .map(|(node, _)| node.row.key.clone())
    }

    /// Os ramos abertos, com os que não estão na árvore.
    pub fn expanded(&self) -> Keys {
        self.stray_open
            .iter()
            .cloned()
            .chain(self.open_keys())
            .collect()
    }

    /// As folhas escolhidas, com as que não estão na árvore.
    pub fn selected(&self) -> Keys {
        let stray = self.stray_picked.iter().cloned();
        stray.chain(self.picked_keys()).collect()
    }

    /// Quais ramos `keys` abre; as outras chaves, à parte.
    pub fn opening(&self, keys: Keys) -> (Vec<bool>, Keys) {
        let mut open = vec![false; self.nodes.len()];
        let stray = keys.into_iter().filter(|key| match self.node(key) {
            Some(node) if self.at(node).row.branch => {
                open[node as usize] = true;
                false
            }
            _ => true,
        });
        let stray = stray.collect();
        (open, stray)
    }

    pub fn set_open(&mut self, keys: Keys) {
        let (open, stray) = self.opening(keys);
        self.stray_open = stray;
        self.open_as(open);
    }

    pub fn open_as(&mut self, open: Vec<bool>) {
        self.opened = open.iter().filter(|open| **open).count();
        self.open = open;
    }

    pub fn repeated(&self) -> &[SharedString] {
        &self.repeated
    }

    pub fn set_stray_open(&mut self, keys: Keys) {
        self.stray_open = keys;
    }

    pub fn all_open(&self) -> bool {
        self.branches > 0 && self.opened == self.branches
    }

    /// Que folhas `keys` escolhe; as outras chaves, à parte.
    pub fn picking(&self, keys: Keys) -> (Vec<bool>, Keys) {
        let mut picked = vec![false; self.nodes.len()];
        let stray = keys.into_iter().filter(|key| match self.node(key) {
            Some(node) if self.at(node).is_leaf() => {
                picked[node as usize] = true;
                false
            }
            _ => true,
        });
        let stray = stray.collect();
        (picked, stray)
    }

    pub fn set_picked(&mut self, keys: Keys) {
        let (picked, stray) = self.picking(keys);
        self.stray_picked = stray;
        self.restore(picked);
    }

    /// Troca a escolha inteira e conta de novo.
    pub fn restore(&mut self, picked: Vec<bool>) {
        self.picked = picked;
        self.on = self.picked.iter().map(|on| u32::from(*on)).collect();
        // Os filhos vêm depois do pai: de trás para a frente, cada um já está somado.
        for ix in (0..self.nodes.len()).rev() {
            let parent = self.nodes[ix].parent;
            if parent != NONE {
                self.on[parent as usize] += self.on[ix];
            }
        }
        let on = self.picked.iter().filter(|on| **on).count() as u32;
        let all = self.nodes.iter().filter(|node| node.is_leaf()).count() as u32;
        self.total = (on, all);
    }

    pub fn pick(&mut self, node: u32, on: bool) -> bool {
        if !self.at(node).is_leaf() || self.picked[node as usize] == on {
            return false;
        }
        self.picked[node as usize] = on;
        if on {
            self.recent = Some(node);
        }
        self.total.0 = if on {
            self.total.0 + 1
        } else {
            self.total.0 - 1
        };
        let mut up = node;
        while up != NONE {
            let count = &mut self.on[up as usize];
            *count = if on { *count + 1 } else { *count - 1 };
            up = self.at(up).parent;
        }
        true
    }

    /// A primeira folha escolhida; sendo uma só, ela.
    fn chosen(&self) -> Option<u32> {
        let recent = self.recent.filter(|_| self.total.0 == 1);
        let on = |node: &u32| self.picked.get(*node as usize) == Some(&true);
        recent.filter(on).or_else(|| {
            let any = self.total.0 > 0;
            any.then(|| self.picked.iter().position(|on| *on))?
                .map(|ix| ix as u32)
        })
    }

    /// Escolhe só esta folha. Numa escolha que já é de uma só, não depende de quantas
    /// linhas há.
    pub fn pick_only(&mut self, node: u32) -> bool {
        if !self.at(node).is_leaf() {
            return false;
        }
        let mut changed = !std::mem::take(&mut self.stray_picked).is_empty();
        if self.total.0 > 1 {
            self.keep_one();
            changed = true;
        }
        if let Some(other) = self.chosen().filter(|other| *other != node) {
            changed |= self.pick(other, false);
        }
        self.pick(node, true) || changed
    }

    /// De uma escolha com várias, fica a primeira da árvore; sem nenhuma nela, a primeira
    /// das que não estão.
    pub fn keep_one(&mut self) {
        if self.total.0 as usize + self.stray_picked.len() <= 1 {
            return;
        }
        match self.chosen() {
            Some(first) => {
                self.stray_picked.clear();
                let mut picked = vec![false; self.nodes.len()];
                picked[first as usize] = true;
                self.restore(picked);
                self.recent = Some(first);
            }
            None => {
                let first = self.stray_picked.pop_first();
                self.stray_picked = first.into_iter().collect();
            }
        }
    }

    /// Escolhe ou solta tudo dentro de `node`.
    pub fn pick_under(&mut self, node: u32, on: bool) -> bool {
        if self.at(node).is_leaf() {
            return self.pick(node, on);
        }
        let goal = if on { self.at(node).leaves } else { 0 };
        let before = self.on[node as usize];
        if before == goal {
            return false;
        }
        for ix in self.under(node) {
            let inside = &self.nodes[ix];
            self.picked[ix] = on && inside.is_leaf();
            self.on[ix] = if on { inside.leaves } else { 0 };
        }
        self.total.0 = self.total.0 - before + goal;
        let mut up = self.at(node).parent;
        while up != NONE {
            self.on[up as usize] = self.on[up as usize] - before + goal;
            up = self.at(up).parent;
        }
        true
    }

    /// Quantas folhas estão escolhidas, e quantas há.
    pub fn count(&self) -> (u32, u32) {
        self.total
    }

    pub fn check(&self, node: u32) -> CheckState {
        check(self.on[node as usize], self.at(node).leaves)
    }

    /// Tudo o que há dentro está escolhido, e há alguma coisa.
    pub fn is_picked(&self, node: u32) -> bool {
        self.at(node).leaves > 0 && self.check(node) == CheckState::Checked
    }

    /// Refaz as linhas à vista e o lugar delas.
    pub fn lay_out(&mut self, metrics: Metrics) {
        self.metrics = metrics;
        self.lines.clear();
        self.tops.clear();
        self.line_of.clear();
        self.line_of.resize(self.nodes.len(), NONE);
        let mut top = metrics.padding;
        let mut ix = 0;
        while let Some(node) = self.nodes.get(ix) {
            if node.level == 1 && ix > 0 {
                top += metrics.separator;
            }
            self.line_of[ix] = self.lines.len() as u32;
            let own = ix as u32;
            let mut push = |notice| {
                self.lines.push(Line { node: own, notice });
                self.tops.push(top);
                top += metrics.slot;
            };
            push(false);
            if !self.open[ix] {
                ix = node.end as usize;
                continue;
            }
            ix += 1;
            if node.end as usize == ix {
                push(true);
            }
        }
    }

    pub fn metrics(&self) -> Metrics {
        self.metrics
    }

    /// A altura de tudo, sem as animações.
    pub fn height(&self) -> f64 {
        match self.tops.last() {
            Some(top) => top + self.metrics.slot + self.metrics.padding,
            None => 0.,
        }
    }

    pub fn top(&self, line: usize) -> f64 {
        self.tops[line]
    }

    pub fn bottom(&self, line: usize) -> f64 {
        self.tops[line] + self.metrics.slot
    }

    pub fn line(&self, node: u32) -> Option<usize> {
        let line = *self.line_of.get(node as usize)?;
        (line != NONE).then_some(line as usize)
    }

    /// A última linha que começa em `y` ou antes, entre `from` e `to`.
    pub fn line_at(&self, y: f64, lines: Range<usize>) -> usize {
        let tops = &self.tops[lines.clone()];
        let ix = tops.partition_point(|top| *top <= y).saturating_sub(1);
        lines.start + ix
    }

    /// A linha depois de tudo o que `node` mostra.
    pub fn after(&self, node: u32) -> usize {
        // O irmão seguinte, ou o de um ancestral, é o primeiro nó depois dele.
        let end = self.at(node).end;
        self.line(end).unwrap_or_else(|| match end as usize {
            end if end >= self.nodes.len() => self.lines.len(),
            _ => self.line(node).map_or(self.lines.len(), |line| line + 1),
        })
    }

    /// O ancestral de `node` nesse nível, ou ele mesmo.
    pub fn ancestor(&self, node: u32, level: u32) -> Option<u32> {
        let mut at = node;
        while self.at(at).level > level {
            at = self.at(at).parent;
        }
        (self.at(at).level == level).then_some(at)
    }

    /// `node`, ou o ancestral mais perto que está à vista.
    pub fn shown(&self, node: u32) -> Option<u32> {
        let mut at = node;
        while at != NONE {
            if self.line(at).is_some() {
                return Some(at);
            }
            at = self.at(at).parent;
        }
        None
    }

    /// A `by` linhas de `from`, sem dar a volta e sem parar num aviso.
    pub fn beside(&self, from: usize, by: isize) -> usize {
        let on = |ix: &usize| !self.lines[*ix].notice;
        let steps = by.unsigned_abs();
        let found = match by < 0 {
            true => (0..from).rev().filter(on).take(steps).last(),
            false => (from + 1..self.lines.len()).filter(on).take(steps).last(),
        };
        found.unwrap_or(from)
    }

    pub fn last(&self) -> Option<usize> {
        let last = self.lines.len().checked_sub(1)?;
        Some(last - usize::from(self.lines[last].notice))
    }
}

pub(super) fn check(on: u32, all: u32) -> CheckState {
    match on {
        0 => CheckState::Unchecked,
        on if on == all => CheckState::Checked,
        _ => CheckState::Indeterminate,
    }
}

pub(super) fn keys(keys: impl IntoIterator<Item = impl Into<SharedString>>) -> Keys {
    keys.into_iter().map(Into::into).collect::<BTreeSet<_>>()
}

#[cfg(test)]
mod tests {
    use super::*;

    const METRICS: Metrics = Metrics {
        slot: 10.,
        separator: 1.,
        padding: 2.,
    };

    fn row(key: &str, children: Vec<TreeRow>) -> TreeRow {
        TreeRow::new(key.to_string(), key.to_string()).children(children)
    }

    /// a(a1 a2(x y) a3) · b(vazio) · c
    fn model() -> Model {
        let mut model = Model::default();
        let a2 = row("a2", vec![row("x", vec![]), row("y", vec![])]);
        let a = row("a", vec![row("a1", vec![]), a2, row("a3", vec![])]);
        let b = row("b", vec![]).branch();
        assert!(model.load(vec![a, b, row("c", vec![])]));
        model.lay_out(METRICS);
        model
    }

    fn shown(model: &Model) -> Vec<String> {
        let lines = model.lines.iter();
        lines
            .map(|line| {
                let mark = if line.notice { "!" } else { "" };
                format!("{}{mark}", model.at(line.node).row.key)
            })
            .collect()
    }

    /// A conta de cada ramo, feita do zero.
    fn verify(model: &Model) {
        for ix in 0..model.nodes.len() {
            let on = model
                .under(ix as u32)
                .filter(|at| model.picked[*at])
                .count();
            assert_eq!(model.on[ix] as usize, on, "{}", model.nodes[ix].row.key);
            let inside = model.under(ix as u32);
            let all = inside.filter(|at| model.nodes[*at].is_leaf()).count();
            assert_eq!(model.nodes[ix].leaves as usize, all);
        }
        // Os totais, que o desenho lê sem percorrer nada.
        let on = model.picked.iter().filter(|on| **on).count() as u32;
        let all = model.nodes.iter().filter(|node| node.is_leaf()).count() as u32;
        assert_eq!(model.count(), (on, all));
        let branches = model.nodes.iter().zip(&model.open);
        let mut branches = branches.filter(|(node, _)| node.row.branch).peekable();
        let any = branches.peek().is_some();
        assert_eq!(model.all_open(), any && branches.all(|(_, open)| *open));
    }

    #[test]
    fn counters_follow_every_change() {
        let mut model = model();
        let node = |model: &Model, key| model.node(key).unwrap();
        let (a, a2, x, b) = (
            node(&model, "a"),
            node(&model, "a2"),
            node(&model, "x"),
            node(&model, "b"),
        );
        assert_eq!(model.at(a).leaves, 4);
        assert_eq!(model.count(), (0, 5));
        assert!(model.pick(x, true) && !model.pick(x, true));
        verify(&model);
        assert_eq!(model.check(a), CheckState::Indeterminate);
        assert!(model.pick_under(a2, true) && !model.pick_under(a2, true));
        verify(&model);
        assert_eq!(model.check(a2), CheckState::Checked);
        assert!(model.pick_under(a, true));
        verify(&model);
        assert!(model.pick_under(a2, false));
        verify(&model);
        assert_eq!(model.count(), (2, 5));
        assert!(!model.pick_under(b, true) && !model.is_picked(b));
        model.set_picked(keys(["y", "c", "gone", "a"]));
        verify(&model);
        assert_eq!(model.selected(), keys(["y", "c", "gone", "a"]));
        assert_eq!(model.count(), (2, 5));
    }

    #[test]
    fn a_single_choice_lets_go_of_the_one_before() {
        let mut model = model();
        let node = |model: &Model, key| model.node(key).unwrap();
        let (a, x, c) = (node(&model, "a"), node(&model, "x"), node(&model, "c"));
        assert!(model.pick_only(x) && !model.pick_only(x));
        verify(&model);
        assert!(model.pick_only(c) && !model.pick_only(a));
        verify(&model);
        assert_eq!(model.selected(), keys(["c"]));
        // Várias de antes, dentro e fora da árvore.
        model.set_picked(keys(["y", "x", "gone"]));
        assert!(model.pick_only(x));
        verify(&model);
        assert_eq!(model.selected(), keys(["x"]));
        model.set_picked(keys(["c", "y", "gone"]));
        model.keep_one();
        verify(&model);
        assert_eq!(model.selected(), keys(["y"]));
        model.set_picked(keys(["gone", "away"]));
        model.keep_one();
        assert_eq!(model.selected(), keys(["away"]));
        assert!(model.pick_only(c));
        assert_eq!(model.selected(), keys(["c"]));
    }

    #[test]
    fn lines_and_places_follow_what_is_open() {
        let mut model = model();
        assert_eq!(shown(&model), ["a", "b", "c"]);
        model.set_open(keys(["a", "b"]));
        model.lay_out(METRICS);
        assert_eq!(shown(&model), ["a", "a1", "a2", "a3", "b", "b!", "c"]);
        assert!(!model.all_open());
        model.set_open(keys(["a", "a2", "b"]));
        assert!(model.all_open());
        model.lay_out(METRICS);
        let node = |key| model.node(key).unwrap();
        assert_eq!(model.after(node("a")), 6);
        assert_eq!(model.after(node("a2")), 5);
        assert_eq!(model.after(node("b")), 8);
        assert_eq!(model.after(node("c")), 9);
        // 2 em cima, seis de 10, o separador, b.
        assert_eq!(model.top(6), 63.);
        assert_eq!(model.line_at(62.5, 0..9), 5);
        assert_eq!(model.line_at(63., 0..9), 6);
        assert_eq!(model.height(), 2. + 90. + 2. + 2.);
        assert_eq!(model.beside(6, 1), 8);
        assert_eq!(model.beside(8, -1), 6);
        assert_eq!(model.beside(8, 5), 8);
        assert_eq!(model.ancestor(node("y"), 1), Some(node("a")));
    }

    #[test]
    fn a_repeated_key_keeps_only_the_first_row() {
        let mut model = Model::default();
        let b = row("b", vec![row("x", vec![]), row("y", vec![])]);
        let rows = vec![
            row("a", vec![row("x", vec![]), row("z", vec![])]),
            b,
            row("a", vec![row("w", vec![])]),
            row("c", vec![]),
        ];
        assert!(model.load(rows));
        model.set_open(keys(["a", "b"]));
        model.lay_out(METRICS);
        verify(&model);
        assert_eq!(shown(&model), ["a", "x", "z", "b", "y", "c"]);
        assert_eq!(model.repeated(), ["x", "a"]);
        let places: Vec<_> = model
            .nodes
            .iter()
            .map(|n| (n.position, n.siblings))
            .collect();
        assert_eq!(places, [(1, 3), (1, 2), (2, 2), (2, 3), (1, 1), (3, 3)]);
        for ix in 0..model.nodes.len() as u32 {
            assert_eq!(model.node(&model.at(ix).row.key), Some(ix));
            model.pick(ix, true);
        }
        verify(&model);
        assert_eq!(model.count().0 as usize, model.selected().len());
    }

    #[test]
    fn new_rows_keep_what_was_open_and_chosen() {
        let mut model = model();
        model.set_open(keys(["a", "a2"]));
        model.set_picked(keys(["x", "c"]));
        // Só o texto de uma linha.
        let texts = vec![
            row(
                "a",
                vec![
                    row("a1", vec![]).badge("new"),
                    row("a2", vec![row("x", vec![]), row("y", vec![])]),
                    row("a3", vec![]),
                ],
            ),
            row("b", vec![]).branch(),
            row("c", vec![]),
        ];
        assert!(!model.load(texts));
        assert_eq!(model.nodes[1].row.badge.as_deref(), Some("new"));
        assert!(model.load(vec![row("a2", vec![row("x", vec![])])]));
        verify(&model);
        assert_eq!(shown(&model), ["a2", "x"]);
        assert_eq!(model.count(), (1, 1));
        assert_eq!(model.selected(), keys(["x", "c"]));
        assert_eq!(model.expanded(), keys(["a", "a2"]));
    }
}
