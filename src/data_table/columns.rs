//! As colunas da [`DataTable`](super::DataTable) — **Não existe no coss ui**
//! (extensão do coss-gpui): como cada uma é, onde fica e a ordem escolhida pela
//! pessoa.

use crate::kit::SharedString;

/// A menor largura a que se leva uma coluna, sem [`TableColumn::min_width`].
const MIN_WIDTH: f32 = 48.;

/// Nenhuma coluna passa disto: um valor guardado que não faz sentido não
/// estraga as outras.
const MAX_WIDTH: f32 = 100_000.;

/// Uma medida que dá para usar: `None` se não é um número.
fn usable(value: f32) -> Option<f32> {
    (!value.is_nan()).then(|| value.clamp(0., MAX_WIDTH))
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum ColumnWidth {
    Fixed(f32),
    Flex(f32),
}

/// Onde o texto e o título encostam.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Align {
    Left,
    Center,
    Right,
}

/// Uma coluna da [`DataTable`](super::DataTable).
#[derive(Clone, Debug, PartialEq)]
pub struct TableColumn {
    pub(super) title: SharedString,
    pub(super) width: ColumnWidth,
    pub(super) min_width: f32,
    pub(super) sortable: bool,
    pub(super) align: Align,
    pub(super) muted: bool,
    pub(super) medium: bool,
    pub(super) opacity: f32,
    pub(super) font: Option<SharedString>,
}

impl TableColumn {
    /// Uma coluna que divide a sobra por igual com as outras sem largura.
    pub fn new(title: impl Into<SharedString>) -> Self {
        Self {
            title: title.into(),
            width: ColumnWidth::Flex(1.),
            min_width: MIN_WIDTH,
            sortable: false,
            align: Align::Left,
            muted: false,
            medium: false,
            opacity: 1.,
            font: None,
        }
    }

    /// Largura fixa, com os 10 px de cada lado do texto.
    pub fn width(mut self, width: f32) -> Self {
        self.width = ColumnWidth::Fixed(usable(width).unwrap_or(MIN_WIDTH));
        self
    }

    /// A parte da sobra que fica com esta coluna.
    pub fn flex(mut self, share: f32) -> Self {
        self.width = ColumnWidth::Flex(usable(share).unwrap_or(1.));
        self
    }

    /// O limite de quem a estreita
    /// ([`resizable`](super::DataTable::resizable)) e, com rolagem horizontal
    /// ([`scroll_x`](super::DataTable::scroll_x)), o de uma coluna que divide a
    /// sobra (padrão: 48 px).
    pub fn min_width(mut self, width: f32) -> Self {
        self.min_width = usable(width).unwrap_or(MIN_WIDTH);
        self
    }

    /// Um clique no título pede esta ordem: crescente, decrescente e nenhuma
    /// ([`on_sort`](super::DataTable::on_sort)).
    pub fn sortable(mut self) -> Self {
        self.sortable = true;
        self
    }

    /// Encosta o texto e o título à direita. O guia de tabelas do W3C pede
    /// texto à esquerda, números à direita e o título alinhado como os dados
    /// (<https://www.w3.org/WAI/tutorials/tables/tips/>).
    pub fn text_right(mut self) -> Self {
        self.align = Align::Right;
        self
    }

    /// Centraliza o texto e o título: para valores curtos do mesmo tamanho, como
    /// os resultados de uma tabela cruzada.
    pub fn text_center(mut self) -> Self {
        self.align = Align::Center;
        self
    }

    /// `text-muted-foreground`.
    pub fn muted(mut self) -> Self {
        self.muted = true;
        self
    }

    /// `font-medium`.
    pub fn medium(mut self) -> Self {
        self.medium = true;
        self
    }

    /// Multiplica a opacidade do texto.
    pub fn opacity(mut self, opacity: f32) -> Self {
        self.opacity = if opacity.is_nan() {
            1.
        } else {
            opacity.clamp(0., 1.)
        };
        self
    }

    /// Outra família para esta coluna (a monoespaçada dos números).
    pub fn font_family(mut self, family: impl Into<SharedString>) -> Self {
        self.font = Some(family.into());
        self
    }
}

/// A ordem pedida num título. `column` é a posição da coluna em que ela foi
/// posta na tabela, não aquela em que aparece.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TableSort {
    pub column: usize,
    pub descending: bool,
}

impl TableSort {
    /// O clique em `column`: crescente, decrescente, nenhuma.
    pub(super) fn next(now: Option<Self>, column: usize) -> Option<Self> {
        match now {
            Some(sort) if sort.column == column && sort.descending => None,
            now => Some(Self {
                column,
                descending: now.is_some_and(|sort| sort.column == column),
            }),
        }
    }
}

/// O arranjo que a pessoa deu às colunas: guarde-o para a próxima vez.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TableLayout {
    /// As colunas na ordem em que aparecem, cada uma pela posição em que foi
    /// posta na tabela.
    pub order: Vec<usize>,
    /// A largura dada a cada coluna, na ordem em que foram postas; `None`, a
    /// da própria coluna.
    pub widths: Vec<Option<f32>>,
}

impl TableLayout {
    /// Acerta o arranjo com uma tabela de `count` colunas: tira o que não
    /// existe e o que se repete, põe no fim as que faltam e esquece as larguras
    /// que não são uma medida. Chamado a cada quadro: não aloca se está certo.
    pub(super) fn fit(&mut self, count: usize) {
        let right = |order: &[usize]| {
            order.len() == count
                && order
                    .iter()
                    .enumerate()
                    .all(|(at, ix)| *ix < count && !order[..at].contains(ix))
        };
        if !right(&self.order) {
            let mut seen = vec![false; count];
            self.order
                .retain(|ix| *ix < count && !std::mem::replace(&mut seen[*ix], true));
            self.order.extend((0..count).filter(|ix| !seen[*ix]));
        }
        self.widths.resize(count, None);
        for width in &mut self.widths {
            *width = width.and_then(usable);
        }
    }

    /// Dá uma largura a uma coluna, ou devolve a dela. Vale antes do primeiro
    /// quadro e com um arranjo recém-reposto.
    pub(super) fn set_width(&mut self, column: usize, width: Option<f32>) {
        if self.widths.len() <= column {
            self.widths.resize(column + 1, None);
        }
        self.widths[column] = width;
    }
}

/// Onde uma coluna está, em px a partir do começo das linhas.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Place {
    pub column: usize,
    pub left: f32,
    pub width: f32,
}

impl Place {
    pub fn right(&self) -> f32 {
        self.left + self.width
    }
}

/// As colunas na ordem em que aparecem, a partir de `start`, numa tabela de
/// `width` px. Com `scroll`, as que dividem a sobra não ficam menores que o
/// mínimo delas, e o resto rola.
pub(super) fn place(
    columns: &[TableColumn],
    layout: &TableLayout,
    start: f32,
    width: f32,
    scroll: bool,
) -> Vec<Place> {
    let of = |ix: usize| match layout.widths.get(ix).copied().flatten() {
        Some(width) => ColumnWidth::Fixed(width.max(columns[ix].min_width)),
        None => columns[ix].width,
    };
    let least = |ix: usize| if scroll { columns[ix].min_width } else { 0. };
    let mut widths: Vec<Option<f32>> = (0..columns.len())
        .map(|ix| match of(ix) {
            ColumnWidth::Fixed(width) => Some(width),
            ColumnWidth::Flex(_) => None,
        })
        .collect();
    // Quem não chega ao mínimo fica com ele, e o resto divide de novo.
    loop {
        let taken: f32 = widths.iter().flatten().sum();
        let spare = (width - start - taken).max(0.);
        let open = |ix: usize| match of(ix) {
            ColumnWidth::Flex(share) if widths[ix].is_none() => Some(share),
            _ => None,
        };
        let shares: f32 = (0..columns.len()).filter_map(open).sum();
        let given: Vec<(usize, f32)> = (0..columns.len())
            .filter_map(|ix| Some((ix, spare * open(ix)? / shares.max(f32::EPSILON))))
            .collect();
        let short: Vec<usize> = given
            .iter()
            .filter(|(ix, width)| *width < least(*ix))
            .map(|(ix, _)| *ix)
            .collect();
        if short.is_empty() {
            for (ix, width) in given {
                widths[ix] = Some(width);
            }
            break;
        }
        for ix in short {
            widths[ix] = Some(least(ix));
        }
    }
    let mut left = start;
    layout
        .order
        .iter()
        .filter(|ix| **ix < columns.len())
        .map(|&column| {
            let width = widths[column].unwrap_or(0.);
            let at = left;
            left += width;
            Place {
                column,
                left: at,
                width,
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn boxes(
        columns: &[TableColumn],
        layout: &TableLayout,
        width: f32,
        scroll: bool,
    ) -> Vec<(usize, f32, f32)> {
        place(columns, layout, 26., width, scroll)
            .iter()
            .map(|place| (place.column, place.left, place.width))
            .collect()
    }

    fn columns() -> [TableColumn; 3] {
        [
            TableColumn::new("a").width(50.),
            TableColumn::new("b").min_width(60.),
            TableColumn::new("c").flex(3.),
        ]
    }

    #[test]
    fn columns_share_what_is_left() {
        let mut layout = TableLayout::default();
        layout.fit(3);
        assert_eq!(
            boxes(&columns(), &layout, 276., false),
            [(0, 26., 50.), (1, 76., 50.), (2, 126., 150.)]
        );
        // Sem lugar, as que dividem a sobra somem; as fixas ficam.
        assert_eq!(boxes(&columns(), &layout, 10., false)[1].2, 0.);
        // Com rolagem, a que não chega ao mínimo fica com ele.
        assert_eq!(
            boxes(&columns(), &layout, 276., true),
            [(0, 26., 50.), (1, 76., 60.), (2, 136., 140.)]
        );
        assert_eq!(
            boxes(&columns(), &layout, 10., true),
            [(0, 26., 50.), (1, 76., 60.), (2, 136., 48.)]
        );
    }

    #[test]
    fn the_layout_is_the_persons() {
        let layout = TableLayout {
            order: vec![2, 0, 1],
            widths: vec![None, Some(100.), Some(10.)],
        };
        assert_eq!(
            boxes(&columns(), &layout, 276., false),
            [(2, 26., 48.), (0, 74., 50.), (1, 124., 100.)]
        );
        // Guardado de uma versão com outras colunas.
        let mut old = TableLayout {
            order: vec![4, 1, 1, 0],
            widths: vec![Some(70.)],
        };
        old.fit(3);
        assert_eq!(old.order, [1, 0, 2]);
        assert_eq!(old.widths, [Some(70.), None, None]);
        // Do tamanho certo, mas com o que não presta dentro.
        let mut wrong = TableLayout {
            order: vec![0, 0, 9],
            widths: vec![Some(f32::NAN), Some(-5.), Some(f32::INFINITY)],
        };
        wrong.fit(3);
        assert_eq!(wrong.order, [0, 1, 2]);
        assert_eq!(wrong.widths, [None, Some(0.), Some(MAX_WIDTH)]);
    }

    #[test]
    fn a_title_goes_up_down_and_off() {
        let up = TableSort::next(None, 1);
        assert_eq!(
            up,
            Some(TableSort {
                column: 1,
                descending: false
            })
        );
        let down = TableSort::next(up, 1);
        assert_eq!(
            down,
            Some(TableSort {
                column: 1,
                descending: true
            })
        );
        assert_eq!(TableSort::next(down, 1), None);
        // Outra coluna começa do crescente.
        assert_eq!(
            TableSort::next(down, 0),
            Some(TableSort {
                column: 0,
                descending: false
            })
        );
    }
}
