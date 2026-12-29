//! As marcas da [`DataTable`](super::DataTable) — **Não existe no coss ui**
//! (extensão do coss-gpui).

use std::ops::Range;

/// Um conjunto de linhas guardado em intervalos, em ordem e sem se tocarem.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RowSet {
    ranges: Vec<Range<usize>>,
    /// Quantas linhas há em todos: com milhões de intervalos, somar a cada
    /// quadro custaria mais que a tabela.
    count: usize,
}

impl RowSet {
    pub fn new() -> Self {
        Self::default()
    }

    /// Todas as linhas até `len`.
    pub fn all(len: usize) -> Self {
        let mut set = Self::default();
        set.insert(0..len);
        set
    }

    pub fn contains(&self, ix: usize) -> bool {
        let at = self.ranges.partition_point(|range| range.end <= ix);
        self.ranges.get(at).is_some_and(|range| range.start <= ix)
    }

    pub fn insert(&mut self, rows: Range<usize>) {
        if rows.is_empty() {
            return;
        }
        // Junta os que tocam ou cruzam o novo.
        let from = self.ranges.partition_point(|range| range.end < rows.start);
        let to = self.ranges.partition_point(|range| range.start <= rows.end);
        let mut merged = rows;
        let before: usize = self.ranges[from..to]
            .iter()
            .map(ExactSizeIterator::len)
            .sum();
        if from < to {
            merged.start = merged.start.min(self.ranges[from].start);
            merged.end = merged.end.max(self.ranges[to - 1].end);
        }
        self.count = self.count - before + merged.len();
        self.ranges.splice(from..to, [merged]);
    }

    pub fn remove(&mut self, rows: Range<usize>) {
        if rows.is_empty() {
            return;
        }
        let from = self.ranges.partition_point(|range| range.end <= rows.start);
        let to = self.ranges.partition_point(|range| range.start < rows.end);
        if from >= to {
            return;
        }
        let before = self.ranges[from].start..rows.start;
        let after = rows.end..self.ranges[to - 1].end;
        let gone: usize = self.ranges[from..to]
            .iter()
            .map(ExactSizeIterator::len)
            .sum();
        self.count = self.count - gone + before.len() + after.len();
        self.ranges.splice(
            from..to,
            [before, after]
                .into_iter()
                .filter(|range| !range.is_empty()),
        );
    }

    pub fn set(&mut self, rows: Range<usize>, on: bool) {
        if on {
            self.insert(rows);
        } else {
            self.remove(rows);
        }
    }

    /// Quantas linhas há nele.
    pub fn len(&self) -> usize {
        self.count
    }

    pub fn is_empty(&self) -> bool {
        self.ranges.is_empty()
    }

    /// Os intervalos, em ordem.
    pub fn ranges(&self) -> &[Range<usize>] {
        &self.ranges
    }

    pub fn iter(&self) -> impl Iterator<Item = usize> + '_ {
        self.ranges.iter().flat_map(Clone::clone)
    }
}

#[cfg(test)]
#[allow(clippy::single_range_in_vec_init)]
mod tests {
    use super::*;

    fn set(ranges: &[Range<usize>]) -> RowSet {
        RowSet {
            count: ranges.iter().map(ExactSizeIterator::len).sum(),
            ranges: ranges.to_vec(),
        }
    }

    #[test]
    fn rows_join_and_split() {
        let mut rows = RowSet::new();
        rows.insert(5..8);
        rows.insert(10..12);
        rows.insert(8..10);
        assert_eq!(rows, set(&[5..12]));
        rows.remove(7..9);
        assert_eq!(rows, set(&[5..7, 9..12]));
        rows.insert(0..1);
        rows.insert(6..10);
        assert_eq!(rows, set(&[0..1, 5..12]));
        assert_eq!(rows.len(), 8);
        rows.remove(0..100);
        assert!(rows.is_empty());
    }

    /// Contra um conjunto comum, com operações em sequência fixa.
    #[test]
    fn rows_match_a_plain_set() {
        let (mut rows, mut plain) = (RowSet::new(), std::collections::BTreeSet::new());
        let mut seed = 7u64;
        for _ in 0..4000 {
            seed = seed
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            let start = (seed >> 33) as usize % 60;
            let range = start..start + (seed >> 50) as usize % 9;
            let on = seed >> 62 & 1 == 0;
            rows.set(range.clone(), on);
            for ix in range {
                if on {
                    plain.insert(ix);
                } else {
                    plain.remove(&ix);
                }
            }
            assert!(rows.iter().eq(plain.iter().copied()));
            assert_eq!(rows.len(), plain.len());
            assert!((0..70).all(|ix| rows.contains(ix) == plain.contains(&ix)));
            assert!(
                rows.ranges
                    .windows(2)
                    .all(|pair| pair[0].end < pair[1].start)
            );
        }
    }
}
