//! Mover itens entre listas — port de `packages/helpers/src/move.ts` do dnd
//! kit (MIT, Claudéric Demers).

use super::{DndEvent, DndId};

/// Leva o item de `from` para `to` (`arrayMove`).
pub fn array_move<T>(items: &mut [T], from: usize, to: usize) {
    if from < to {
        items[from..=to].rotate_left(1);
    } else {
        items[to..=from].rotate_right(1);
    }
}

/// Troca dois itens (`arraySwap`).
pub fn array_swap<T>(items: &mut [T], from: usize, to: usize) {
    items.swap(from, to);
}

/// Listas de ids em que um item anda dentro da sua e entre elas: uma lista,
/// uma grade, as colunas de um quadro. Guarde-o na view e chame
/// [`Self::drag_over`] no `on_over` e [`Self::cancel`] no `on_end` cancelado.
#[derive(Clone, Debug, Default)]
pub struct SortableGroups {
    groups: Vec<(DndId, Vec<DndId>)>,
}

impl SortableGroups {
    pub fn new<G: Into<DndId>, I: Into<DndId>>(
        groups: impl IntoIterator<Item = (G, Vec<I>)>,
    ) -> Self {
        Self {
            groups: groups
                .into_iter()
                .map(|(id, items)| (id.into(), items.into_iter().map(Into::into).collect()))
                .collect(),
        }
    }

    pub fn groups(&self) -> &[(DndId, Vec<DndId>)] {
        &self.groups
    }

    /// Os itens de um grupo.
    pub fn items(&self, group: &DndId) -> &[DndId] {
        self.groups
            .iter()
            .find(|(id, _)| id == group)
            .map_or(&[], |(_, items)| items)
    }

    /// Onde um item está: (grupo, posição).
    pub fn position(&self, item: &DndId) -> Option<(usize, usize)> {
        self.groups
            .iter()
            .enumerate()
            .find_map(|(g, (_, items))| Some((g, items.iter().position(|i| i == item)?)))
    }

    fn relocate(&mut self, from: (usize, usize), to: (usize, usize)) -> bool {
        if from == to {
            return false;
        }
        if from.0 == to.0 {
            // A lista pode ter encolhido desde o começo do arraste.
            let items = &mut self.groups[from.0].1;
            let to = to.1.min(items.len() - 1);
            if from.1 == to {
                return false;
            }
            array_move(items, from.1, to);
        } else {
            let item = self.groups[from.0].1.remove(from.1);
            let into = &mut self.groups[to.0].1;
            into.insert(to.1.min(into.len()), item);
        }
        true
    }

    /// O item passou por cima de um alvo: anda para o lugar dele. Sobre um
    /// item de outro grupo, entra antes ou depois dele, conforme o lado; sobre
    /// o próprio grupo (um contêiner), no começo ou no fim. Devolve se algo
    /// mudou.
    pub fn drag_over(&mut self, event: &DndEvent) -> bool {
        let Some(target) = &event.target else {
            return false;
        };
        let Some(from) = self.position(&event.source.id) else {
            return false;
        };
        let below = event.shape.center().y > target.bounds.center().y;
        if let Some(to) = self.position(&target.id) {
            let after = usize::from(from.0 != to.0 && below);
            return self.relocate(from, (to.0, to.1 + after));
        }
        let Some(group) = self.groups.iter().position(|(id, _)| *id == target.id) else {
            return false;
        };
        if group == from.0 {
            return false;
        }
        let end = if below { self.groups[group].1.len() } else { 0 };
        self.relocate(from, (group, end))
    }

    /// Devolve o item ao grupo e à posição de antes do arraste.
    pub fn cancel(&mut self, event: &DndEvent) -> bool {
        let (Some(group), Some(index)) = (&event.initial_group, event.initial_index) else {
            return false;
        };
        let (Some(from), Some(group)) = (
            self.position(&event.source.id),
            self.groups.iter().position(|(id, _)| id == group),
        ) else {
            return false;
        };
        self.relocate(from, (group, index))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn array_move_goes_both_ways() {
        let mut items = [0, 1, 2, 3];
        array_move(&mut items, 0, 2);
        assert_eq!(items, [1, 2, 0, 3]);
        array_move(&mut items, 3, 1);
        assert_eq!(items, [1, 3, 2, 0]);
        array_move(&mut items, 1, 1);
        assert_eq!(items, [1, 3, 2, 0]);
        array_swap(&mut items, 0, 3);
        assert_eq!(items, [0, 3, 2, 1]);
    }

    #[test]
    fn items_move_between_groups() {
        let mut groups = SortableGroups::new([("a", vec!["1", "2"]), ("b", vec!["3"])]);
        assert!(groups.relocate((0, 0), (1, 1)));
        assert_eq!(groups.position(&"1".into()), Some((1, 1)));
        assert_eq!(groups.items(&"a".into()), ["2".into()]);
        // A posição de antes pode não existir mais.
        assert!(groups.relocate((1, 0), (1, 9)));
        assert_eq!(groups.position(&"3".into()), Some((1, 1)));
        assert!(!groups.relocate((1, 1), (1, 9)));
    }
}
