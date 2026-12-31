//! Table — `apps/ui/registry/default/ui/table.tsx` do coss ui.
//!
//! O original é uma `<table>` do navegador. O GPUI não tem esse layout, então
//! ele está aqui: a largura que sobra é dividida entre as colunas na proporção
//! do conteúdo mais largo de cada uma; a coluna do Checkbox (`w-px`) fica do
//! tamanho dela; as bordas são compartilhadas (`border-collapse`) na variante
//! comum e de cada célula na `card`.
//!
//! | Parte | Classes do coss | Aqui |
//! |---|---|---|
//! | medidas | `h-10`, `px-2.5`, `p-2.5`, `text-sm` | [`HEAD_HEIGHT`], [`CELL_PADDING`], [`TEXT_SIZE`] |
//! | `Table` | `w-full caption-bottom text-sm`, `in-data-[variant=card]:border-separate in-data-[variant=card]:border-spacing-0`, `relative` | [`Table`] |
//! | `TableHeader` | `[&_tr]:border-b` | [`Table::header`] |
//! | `TableBody` | `relative in-data-[variant=card]:rounded-xl in-data-[variant=card]:shadow-xs/5 before:pointer-events-none before:absolute before:inset-px not-in-data-[variant=card]:before:hidden before:rounded-[calc(var(--radius-xl)-1px)] before:shadow-[0_1px_--theme(--color-black/4%)] dark:before:shadow-[0_-1px_--theme(--color-white/8%)] [&_tr:last-child]:border-0` | [`Table::row`]; a superfície só na `card` |
//! | células da `card` | `in-data-[variant=card]:*:[tr]:border-0 in-data-[variant=card]:*:[tr]:*:[td]:border-b in-data-[variant=card]:*:[tr]:*:[td]:bg-card in-data-[variant=card]:*:[tr]:first:*:[td]:first:rounded-ss-xl in-data-[variant=card]:*:[tr]:*:[td]:first:border-s in-data-[variant=card]:*:[tr]:first:*:[td]:border-t in-data-[variant=card]:*:[tr]:last:*:[td]:last:rounded-ee-xl in-data-[variant=card]:*:[tr]:*:[td]:last:border-e in-data-[variant=card]:*:[tr]:first:*:[td]:last:rounded-se-xl in-data-[variant=card]:*:[tr]:last:*:[td]:first:rounded-es-xl` | bordas e cantos por posição |
//! | hover e seleção da `card` | `in-data-[variant=card]:*:[tr]:hover:*:[td]:bg-[color-mix(in_srgb,var(--card),var(--color-black)_2%)] in-data-[variant=card]:*:[tr]:data-[state=selected]:*:[td]:bg-[color-mix(in_srgb,var(--card),var(--color-black)_4%)] dark:in-data-[variant=card]:*:[tr]:data-[state=selected]:*:[td]:bg-[color-mix(in_srgb,var(--card),var(--color-white)_4%)] dark:in-data-[variant=card]:*:[tr]:hover:*:[td]:bg-[color-mix(in_srgb,var(--card),var(--color-white)_2%)]` | [`row_tint`] sobre `--card` |
//! | `TableFooter` | `border-t in-data-[variant=card]:border-none` e, sem efeito fora da `card`, `bg-transparent`: `border-t in-data-[variant=card]:border-none bg-transparent not-in-data-[variant=card]:bg-[color-mix(in_srgb,var(--card),var(--color-black)_2%)] font-medium dark:not-in-data-[variant=card]:bg-[color-mix(in_srgb,var(--card),var(--color-white)_2%)] [&>tr]:last:border-b-0` | [`Table::footer`] |
//! | `TableRow` | `relative border-b not-in-data-[variant=card]:hover:bg-[color-mix(in_srgb,var(--background),var(--color-black)_2%)] not-in-data-[variant=card]:data-[state=selected]:bg-[color-mix(in_srgb,var(--background),var(--color-black)_4%)] dark:not-in-data-[variant=card]:data-[state=selected]:bg-[color-mix(in_srgb,var(--background),var(--color-white)_4%)] dark:not-in-data-[variant=card]:hover:bg-[color-mix(in_srgb,var(--background),var(--color-white)_2%)]` | [`TableRow`], [`row_tint`] sobre `--background` |
//! | `TableHead` | `h-10 whitespace-nowrap px-2.5 text-left align-middle font-medium text-muted-foreground leading-none` | [`TableHead`] |
//! | `TableCell` | `whitespace-nowrap bg-clip-padding p-2.5 in-data-[slot=table-footer]:py-3.5 align-middle leading-none in-data-[variant=card]:first:ps-[calc(--spacing(2.5)-1px)] in-data-[variant=card]:last:pe-[calc(--spacing(2.5)-1px)]` | [`TableCell`] |
//! | coluna do Checkbox | `has-[[role=checkbox]]:w-px last:has-[[role=checkbox]]:ps-0 first:has-[[role=checkbox]]:pe-0` | [`TableCell::checkbox`] |
//! | `TableCaption` | `in-data-[variant=card]:my-4 mt-4 text-muted-foreground text-sm` | [`Table::caption`] |
//!
//! - Not ported: `overflow-x-auto` (uma tabela mais larga que o lugar dela é cortada; ponha-a numa [`crate::ScrollArea`]).
//!
//! Para muitas linhas, use a [`crate::DataTable`], que só cuida das visíveis.

use std::cell::Cell;
use std::rc::Rc;

use crate::badge::Badge;
use crate::checkbox::Checkbox;
use crate::kit::{
    AnyElement, App, AvailableSpace, Bounds, ContentMask, Corners, DispatchPhase, Edges, Element,
    ElementId, FontWeight, GlobalElementId, Hitbox, HitboxBehavior, Hsla, InspectorElementId,
    InteractiveElement as _, IntoElement, LayoutId, MouseMoveEvent, ParentElement as _, Pixels,
    RenderOnce, Role, SharedString, StatefulInteractiveElement as _, Style, Styled as _, Window,
    accesskit, div, hsla, point, prelude::FluentBuilder as _, px, relative, size,
};
use crate::style::{clip_columns, edge_shadows, on_pixels, paint_box, shadow_xs};
use crate::theme::{ActiveTheme, Theme, over, radius};

/// `text-sm`.
pub const TEXT_SIZE: f32 = 14.; // text-sm
/// `h-10` do `TableHead`.
pub const HEAD_HEIGHT: f32 = 40.; // h-10
/// `p-2.5` do `TableCell`, `px-2.5` do `TableHead`.
pub const CELL_PADDING: f32 = 10.; // p-2.5 px-2.5
/// `in-data-[slot=table-footer]:py-3.5`.
const FOOTER_PADDING: f32 = 14.;
/// A altura de uma linha só de texto, com a borda: `leading-none` de 14 px,
/// `p-2.5` e `border-b`.
pub const ROW_HEIGHT: f32 = TEXT_SIZE + CELL_PADDING * 2. + 1.;

/// O fundo de uma linha com o ponteiro em cima ou selecionada:
/// `color-mix(in srgb, <base>, black N%)` no claro e `white N%` no escuro, com
/// 2% no hover e 4% na seleção.
pub fn row_tint(theme: &Theme, base: Hsla, hovered: bool, selected: bool) -> Option<Hsla> {
    let amount = match (selected, hovered) {
        // As variantes `data-*` saem depois das de `hover` no CSS: ganham.
        (true, _) => 0.04,
        (false, true) => 0.02,
        (false, false) => return None,
    };
    let light = if theme.is_dark { 1. } else { 0. };
    Some(over(hsla(0., 0., light, amount), base))
}

/// O fundo de uma faixa que separa grupos de linhas: `bg-muted`, e `bg-input` com o
/// ponteiro.
pub(crate) fn band_tint(theme: &Theme, base: Hsla, hovered: bool) -> Hsla {
    over(if hovered { theme.input } else { theme.muted }, base)
}

/// A linha escolhida com a cor de `--info`: a 16% numa faixa inteira, a 8% numa linha.
pub(crate) fn chosen_tint(theme: &Theme, base: Hsla, band: bool) -> Hsla {
    over(
        crate::theme::with_alpha(theme.info, if band { 0.16 } else { 0.08 }),
        base,
    )
}

/// `hover:bg-accent` numa linha que vai de borda a borda.
pub(crate) fn accent_tint(theme: &Theme, base: Hsla) -> Hsla {
    over(theme.accent, base)
}

/// Como uma linha da [`crate::DataTable`] está.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct RowLook {
    pub hovered: bool,
    pub selected: bool,
    /// A linha em foco na lista.
    pub active: bool,
    /// Com o `border-b`: todas menos a última.
    pub divider: bool,
}

/// O fundo de uma linha da [`crate::DataTable`], pintado direto na janela: as
/// cores do `TableRow` e, na linha ativa, as do cartão marcado dos exemplos
/// "Card Style" (`has-data-checked:border-primary/48
/// has-data-checked:bg-accent/50`).
/// `base`: a cor por trás da tabela, `--background` no original.
///
/// O tom das células ([`paint_tone`]) vai entre este fundo e o
/// [`paint_row_lines`]: é translúcido, e o hover e a seleção aparecem através
/// dele.
pub(crate) fn paint_row(
    window: &mut Window,
    bounds: Bounds<Pixels>,
    theme: &Theme,
    base: Hsla,
    look: RowLook,
) {
    if let Some(color) = row_tint(theme, base, look.hovered, look.selected) {
        window.paint_quad(crate::kit::fill(bounds, color));
    }
}

/// A divisória e a linha ativa, por cima do fundo e do tom das células.
pub(crate) fn paint_row_lines(
    window: &mut Window,
    bounds: Bounds<Pixels>,
    theme: &Theme,
    look: RowLook,
) {
    // A borda vai por cima do fundo, como no CSS: ele é opaco.
    if look.divider {
        paint_divider(window, bounds, theme);
    }
    if look.active {
        paint_box(
            window,
            bounds,
            Corners::default(),
            Some(crate::theme::with_alpha(theme.accent, 0.5)),
            Edges::all(px(1.)),
            crate::theme::with_alpha(theme.primary, 0.48),
        );
    }
}

/// O tom de uma célula da [`crate::DataTable`]
/// ([`RowCells::push_toned`](crate::RowCells::push_toned)).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CellTone {
    Success,
    Neutral,
    Destructive,
    /// A célula não se aplica (alguém contra si mesmo): só a hachura. O texto
    /// não aparece; é o nome dela para o leitor de tela.
    Void,
}

impl CellTone {
    /// A cor do texto por cima do tom.
    pub(crate) fn text(self, theme: &Theme) -> Hsla {
        match self {
            Self::Success => theme.success_foreground,
            Self::Destructive => theme.destructive_foreground,
            Self::Neutral | Self::Void => theme.muted_foreground,
        }
    }
}

/// O fundo de uma célula com tom, de borda a borda. As cores são as da
/// [`crate::Badge`] (`bg-success/8 dark:bg-success/16`, o mesmo na destrutiva) e
/// `bg-muted`.
pub(crate) fn paint_tone(
    window: &mut Window,
    bounds: Bounds<Pixels>,
    theme: &Theme,
    tone: CellTone,
) {
    let tint = |color| crate::theme::with_alpha(color, if theme.is_dark { 0.16 } else { 0.08 });
    let color = match tone {
        CellTone::Success => tint(theme.success),
        CellTone::Destructive => tint(theme.destructive),
        CellTone::Neutral => theme.muted,
        CellTone::Void => {
            // Riscos de 1 px a cada 5 px, um retângulo só por célula. O GPUI
            // conta essas medidas em pixels do monitor, na diagonal.
            let diagonal = window.scale_factor() * std::f32::consts::SQRT_2;
            let color = crate::theme::with_alpha(theme.muted_foreground, 0.24);
            let slash = crate::kit::pattern_slash(color, diagonal, diagonal * 4.);
            window.paint_quad(crate::kit::fill(bounds, slash));
            return;
        }
    };
    window.paint_quad(crate::kit::fill(bounds, color));
}

/// A altura da barra dividida de uma célula: a da [`crate::Badge`] (`h-5`).
pub(crate) const SPLIT_HEIGHT: f32 = 20.;

/// Uma barra dividida em partes: onde cada uma acaba, de 0 a 1, e a cor dela,
/// opaca. Cada parte é a barra inteira recortada: os cantos saem redondos também
/// quando a primeira é mais estreita que o raio.
pub(crate) fn paint_split(
    window: &mut Window,
    bar: Bounds<Pixels>,
    theme: &Theme,
    parts: impl Iterator<Item = (f32, Hsla)>,
) {
    let scale = window.scale_factor();
    let bar = on_pixels(bar, scale);
    let corners = Corners::all(px(crate::theme::radius::SM).min(bar.size.height / 2.));
    let wide = (f32::from(bar.size.width) * scale).round();
    let mut from = 0.;
    for (end, color) in parts {
        let to = (wide * end).round();
        if to > from {
            clip_columns(window, bar, (from, to), |window| {
                window.paint_quad(crate::kit::fill(bar, color).corner_radii(corners));
            });
            from = to;
        }
    }
    if from == 0. {
        window.paint_quad(crate::kit::fill(bar, theme.input).corner_radii(corners));
    }
    // Uma parte da cor do fundo ainda mostra onde acaba.
    let none = crate::theme::with_alpha(theme.border, 0.);
    paint_box(
        window,
        bar,
        corners,
        Some(none),
        Edges::all(px(1.)),
        theme.border,
    );
}

/// O `border-b` de uma linha: 1 px no pé dela.
pub(crate) fn paint_divider(window: &mut Window, bounds: Bounds<Pixels>, theme: &Theme) {
    let line = Bounds::new(
        point(bounds.left(), bounds.bottom() - px(1.)),
        size(bounds.size.width, px(1.)),
    );
    window.paint_quad(crate::kit::fill(line, theme.border));
}

/// A linha entre uma coluna da [`crate::DataTable`] e a seguinte: 1 px na borda
/// `x`, na cor do `border-b` das linhas.
pub(crate) fn paint_column_line(
    window: &mut Window,
    x: Pixels,
    y: std::ops::Range<Pixels>,
    theme: &Theme,
) {
    let line = Bounds::from_corners(point(x - px(1.), y.start), point(x, y.end));
    window.paint_quad(crate::kit::fill(line, theme.border));
}

/// `data-variant`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TableVariant {
    #[default]
    Default,
    /// O corpo é um cartão, com o cabeçalho e o rodapé fora dele.
    Card,
}

enum Content {
    Text(SharedString),
    /// Um elemento centrado na linha, com o ajuste vertical do navegador, que
    /// o assenta na linha de base do texto, e a folga que isso dá à linha.
    Inline {
        child: AnyElement,
        shift: f32,
        extra: f32,
    },
}

/// Uma célula: `TableCell`, ou `TableHead` no cabeçalho.
pub struct TableCell {
    content: Content,
    medium: bool,
    right: bool,
    col_span: usize,
    checkbox: bool,
}

/// `TableHead`: uma célula do cabeçalho.
pub type TableHead = TableCell;

impl TableCell {
    fn with(content: Content) -> Self {
        Self {
            content,
            medium: false,
            right: false,
            col_span: 1,
            checkbox: false,
        }
    }

    pub fn new(text: impl Into<SharedString>) -> Self {
        Self::with(Content::Text(text.into()))
    }

    /// Um elemento qualquer, centrado na altura da linha.
    pub fn child(child: impl IntoElement) -> Self {
        Self::with(Content::Inline {
            child: child.into_any_element(),
            shift: 0.,
            extra: 0.,
        })
    }

    pub fn badge(badge: Badge) -> Self {
        Self::with(Content::Inline {
            child: badge.into_any_element(),
            shift: 0.25,
            extra: 0.5,
        })
    }

    /// A caixa de seleção da linha; a coluna fica do tamanho dela.
    pub fn checkbox(checkbox: Checkbox) -> Self {
        Self {
            checkbox: true,
            ..Self::with(Content::Inline {
                child: checkbox.into_any_element(),
                shift: -0.75,
                extra: 0.,
            })
        }
    }

    /// `className="font-medium"`.
    pub fn medium(mut self) -> Self {
        self.medium = true;
        self
    }

    /// `className="text-right"`.
    pub fn text_right(mut self) -> Self {
        self.right = true;
        self
    }

    /// `colSpan`, até 1000 como no HTML.
    pub fn col_span(mut self, columns: usize) -> Self {
        self.col_span = columns.clamp(1, 1000);
        self
    }
}

/// `TableRow`.
#[derive(Default)]
pub struct TableRow {
    cells: Vec<TableCell>,
    selected: bool,
}

impl TableRow {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn cell(mut self, cell: TableCell) -> Self {
        self.cells.push(cell);
        self
    }

    /// `data-state="selected"`.
    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Section {
    Header,
    Body,
    Footer,
}

#[derive(IntoElement)]
pub struct Table {
    id: ElementId,
    label: Option<SharedString>,
    variant: TableVariant,
    rows: Vec<(Section, TableRow)>,
    caption: Option<SharedString>,
}

impl Table {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            label: None,
            variant: TableVariant::Default,
            rows: Vec::new(),
            caption: None,
        }
    }

    pub fn variant(mut self, variant: TableVariant) -> Self {
        self.variant = variant;
        self
    }

    /// Uma linha do `TableHeader`.
    pub fn header(mut self, row: TableRow) -> Self {
        self.rows.push((Section::Header, row));
        self
    }

    /// Uma linha do `TableBody`.
    pub fn row(mut self, row: TableRow) -> Self {
        self.rows.push((Section::Body, row));
        self
    }

    pub fn rows(mut self, rows: impl IntoIterator<Item = TableRow>) -> Self {
        self.rows
            .extend(rows.into_iter().map(|row| (Section::Body, row)));
        self
    }

    /// Uma linha do `TableFooter`.
    pub fn footer(mut self, row: TableRow) -> Self {
        self.rows.push((Section::Footer, row));
        self
    }

    /// O nome da tabela para o leitor de tela (padrão: a legenda).
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// `TableCaption`, embaixo da tabela.
    pub fn caption(mut self, text: impl Into<SharedString>) -> Self {
        self.caption = Some(text.into());
        self
    }
}

impl RenderOnce for Table {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let muted = cx.theme().muted_foreground;
        let mut rows = self.rows;
        rows.sort_by_key(|(section, _)| *section as u8);
        div()
            .relative()
            .w_full()
            .text_size(px(TEXT_SIZE))
            .child(Grid {
                label: self.label.or_else(|| self.caption.clone()),
                ..Grid::new(self.id, self.variant, rows, muted)
            })
            .when_some(self.caption, |this, caption| {
                this.child(
                    div()
                        // `mt-4`, `text-sm`.
                        .mt(px(16.))
                        .line_height(px(20.))
                        .text_center()
                        .text_color(muted)
                        .child(caption),
                )
            })
    }
}

struct GridCell {
    child: AnyElement,
    /// Onde a coluna dela começa, e quantas ocupa.
    column: usize,
    span: usize,
    right: bool,
    fixed: bool,
    padding: (f32, f32),
    shift: f32,
    size: crate::kit::Size<Pixels>,
}

struct GridRow {
    section: Section,
    selected: bool,
    cells: Vec<GridCell>,
    /// Bordas de cima e de baixo que contam na altura.
    edges: (f32, f32),
    height: f32,
}

struct Grid {
    id: ElementId,
    label: Option<SharedString>,
    variant: TableVariant,
    rows: Vec<GridRow>,
}

impl Grid {
    fn new(
        id: ElementId,
        variant: TableVariant,
        rows: Vec<(Section, TableRow)>,
        muted: Hsla,
    ) -> Self {
        let card = variant == TableVariant::Card;
        let sections: Vec<_> = rows.iter().map(|(section, _)| *section).collect();
        let rows = rows
            .into_iter()
            .enumerate()
            .map(|(ix, (section, row))| {
                let first = ix == 0 || sections[ix - 1] != section;
                let last = sections.get(ix + 1) != Some(&section);
                let edges = match (card, section) {
                    (true, Section::Body) => (if first { 1. } else { 0. }, 1.),
                    (true, _) => (0., 0.),
                    // Bordas compartilhadas: metade para cada linha.
                    (false, _) => (
                        if ix == 0 { 0. } else { 0.5 },
                        if last && ix + 1 == sections.len() {
                            0.
                        } else {
                            0.5
                        },
                    ),
                };
                let count = row.cells.len();
                let mut column = 0;
                let cells = row
                    .cells
                    .into_iter()
                    .enumerate()
                    .map(|(i, cell)| {
                        let (first, last) = (i == 0, i + 1 == count);
                        // Na `card`, a célula da ponta desconta a borda: no
                        // corpo ela volta como borda, no rodapé não.
                        let edge = if card && section == Section::Footer {
                            1.
                        } else {
                            0.
                        };
                        let padding = (
                            match (first, last && cell.checkbox) {
                                (_, true) => 0.,
                                (true, _) => CELL_PADDING - edge,
                                _ => CELL_PADDING,
                            },
                            match (last, first && cell.checkbox) {
                                (_, true) => 0.,
                                (true, _) => CELL_PADDING - edge,
                                _ => CELL_PADDING,
                            },
                        );
                        let medium = cell.medium || section != Section::Body;
                        // O texto é o nome da célula; um elemento fala por si.
                        let spoken = match &cell.content {
                            Content::Text(text) => Some(text.clone()),
                            Content::Inline { .. } => None,
                        };
                        let (child, shift, extra) = match cell.content {
                            Content::Text(text) => (text.into_any_element(), 0., 0.),
                            Content::Inline {
                                child,
                                shift,
                                extra,
                            } => (child, shift, extra),
                        };
                        let child = div()
                            .id(("cell", ix * 1000 + i))
                            .role(if section == Section::Header {
                                Role::ColumnHeader
                            } else {
                                Role::Cell
                            })
                            .aria_row_index(ix)
                            .aria_column_index(column)
                            .when_some(spoken, |this, text| this.aria_label(text))
                            .flex()
                            .flex_shrink_0()
                            .whitespace_nowrap()
                            .line_height(px(TEXT_SIZE))
                            .when(medium, |this| this.font_weight(FontWeight::MEDIUM))
                            .when(section == Section::Header, |this| this.text_color(muted))
                            .pb(px(extra))
                            .child(child)
                            .into_any_element();
                        let at = column;
                        column += cell.col_span;
                        GridCell {
                            child,
                            column: at,
                            span: cell.col_span,
                            right: cell.right,
                            fixed: cell.checkbox,
                            padding,
                            // A folga fica embaixo; o centro volta com ela.
                            shift: shift + extra / 2.,
                            size: Default::default(),
                        }
                    })
                    .collect();
                GridRow {
                    section,
                    selected: row.selected,
                    cells,
                    edges,
                    height: 0.,
                }
            })
            .collect();
        Self {
            id,
            label: None,
            variant,
            rows,
        }
    }

    fn count(&self) -> usize {
        let cells = self.rows.iter().flat_map(|row| &row.cells);
        cells.map(|cell| cell.column + cell.span).max().unwrap_or(0)
    }

    /// A largura de cada coluna para uma tabela de `width` px, como a
    /// `table-layout: auto` do navegador.
    fn columns(&self, width: f32) -> Vec<f32> {
        let count = self.count();
        let mut content = vec![0f32; count];
        let mut fixed = vec![false; count];
        let cells = || self.rows.iter().flat_map(|row| &row.cells);
        let wide = |cell: &GridCell| f32::from(cell.size.width) + cell.padding.0 + cell.padding.1;
        for cell in cells().filter(|cell| cell.span == 1) {
            content[cell.column] = content[cell.column].max(wide(cell));
            fixed[cell.column] |= cell.fixed;
        }
        for cell in cells().filter(|cell| cell.span > 1) {
            let range = cell.column..cell.column + cell.span;
            let sum: f32 = content[range.clone()].iter().sum();
            let missing = wide(cell) - sum;
            if missing > 0. {
                for ix in range {
                    content[ix] += if sum > 0. {
                        missing * content[ix] / sum
                    } else {
                        missing / cell.span as f32
                    };
                }
            }
        }
        let total: f32 = content.iter().sum();
        let flexible: f32 = content
            .iter()
            .zip(&fixed)
            .filter(|(_, fixed)| !**fixed)
            .map(|(width, _)| width)
            .sum();
        let spare = (width - total).max(0.);
        if flexible > 0. {
            for (width, _) in content.iter_mut().zip(&fixed).filter(|(_, f)| !**f) {
                *width += spare * *width / flexible;
            }
        }
        content
    }
}

/// As linhas, as larguras das colunas e a linha debaixo do ponteiro.
type Placed = (Vec<RowBox>, Vec<f32>, Rc<Cell<Option<usize>>>);

struct RowBox {
    bounds: Bounds<Pixels>,
    hitbox: Option<Hitbox>,
}

impl Element for Grid {
    type RequestLayoutState = ();
    type PrepaintState = Placed;

    fn id(&self) -> Option<ElementId> {
        Some(self.id.clone())
    }

    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        None
    }

    fn a11y_role(&self) -> Option<Role> {
        Some(Role::Table)
    }

    fn write_a11y_info(&self, node: &mut accesskit::Node) {
        if let Some(label) = &self.label {
            node.set_label(label.to_string());
        }
        node.set_row_count(self.rows.len());
        node.set_column_count(self.count());
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        let free = size(AvailableSpace::MaxContent, AvailableSpace::MaxContent);
        for row in &mut self.rows {
            let mut content = TEXT_SIZE;
            for cell in &mut row.cells {
                cell.size = cell.child.layout_as_root(free, window, cx);
                content = content.max(cell.size.height.into());
            }
            row.height = match row.section {
                Section::Header => HEAD_HEIGHT.max(content + row.edges.0 + row.edges.1),
                Section::Body => content + CELL_PADDING * 2. + row.edges.0 + row.edges.1,
                Section::Footer => content + FOOTER_PADDING * 2. + row.edges.0 + row.edges.1,
            };
        }
        let height: f32 = self.rows.iter().map(|row| row.height).sum();
        let mut style = Style::default();
        style.size.width = relative(1.).into();
        style.size.height = px(height).into();
        (window.request_layout(style, [], cx), ())
    }

    fn prepaint(
        &mut self,
        id: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) -> Self::PrepaintState {
        let columns = &self.columns(bounds.size.width.into());
        let hovered = window.with_element_state(
            id.expect("a tabela tem id"),
            |kept: Option<Rc<Cell<Option<usize>>>>, _| {
                let kept = kept.unwrap_or_default();
                (kept.clone(), kept)
            },
        );
        let mut top = bounds.top();
        let mut boxes = Vec::with_capacity(self.rows.len());
        for row in &mut self.rows {
            let area = Bounds::new(
                point(bounds.left(), top),
                size(bounds.size.width, px(row.height)),
            );
            let hitbox = window.insert_hitbox(area, HitboxBehavior::Normal);
            let inner = row.height - row.edges.0 - row.edges.1;
            let center = area.top() + px(row.edges.0 + inner / 2.);
            for cell in &mut row.cells {
                let left: f32 = columns[..cell.column].iter().sum();
                let width: f32 = columns[cell.column..cell.column + cell.span].iter().sum();
                let x = if cell.right {
                    left + width - cell.padding.1 - f32::from(cell.size.width)
                } else {
                    left + cell.padding.0
                };
                let origin = point(
                    area.left() + px(x),
                    center - cell.size.height / 2. + px(cell.shift),
                );
                window.with_content_mask(cut(columns, bounds), |window| {
                    cell.child.prepaint_at(origin, window, cx)
                });
            }
            boxes.push(RowBox {
                bounds: area,
                hitbox: Some(hitbox),
            });
            top += px(row.height);
        }
        (boxes, columns.clone(), hovered)
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        state: &mut Self::PrepaintState,
        window: &mut Window,
        cx: &mut App,
    ) {
        let mask = cut(&state.1, bounds);
        window.with_content_mask(mask, |window| self.paint_rows(state, window, cx));
    }
}

/// O recorte de uma tabela mais larga que o lugar dela.
fn cut(columns: &[f32], bounds: Bounds<Pixels>) -> Option<ContentMask<Pixels>> {
    let wide: f32 = columns.iter().sum();
    (wide > f32::from(bounds.size.width) + 0.5).then_some(ContentMask { bounds })
}

impl Grid {
    fn paint_rows(
        &mut self,
        (boxes, columns, hovered): &mut Placed,
        window: &mut Window,
        cx: &mut App,
    ) {
        let theme = *cx.theme();
        let card = self.variant == TableVariant::Card;
        let over_row = boxes
            .iter()
            .position(|row| row.hitbox.as_ref().is_some_and(|h| h.is_hovered(window)));
        hovered.set(over_row);
        if card {
            self.paint_card(boxes, &theme, window);
        }
        for (ix, row) in self.rows.iter().enumerate() {
            let area = boxes[ix].bounds;
            let hover = over_row == Some(ix);
            if card {
                if row.section == Section::Body {
                    self.paint_card_row(ix, area, columns, hover, &theme, window);
                }
                continue;
            }
            let footer = row.section == Section::Footer;
            let line = |yes: bool| px(if yes { 1. } else { 0. });
            // `[&_tr:last-child]:border-0` no corpo; o rodapé tem a de cima.
            let last = self
                .rows
                .get(ix + 1)
                .is_none_or(|next| next.section != row.section);
            let bottom = !footer && (!last || row.section == Section::Header);
            let edges = Edges {
                top: line(footer),
                bottom: line(bottom),
                ..Default::default()
            };
            let color = row_tint(&theme, theme.background, hover, row.selected);
            if footer {
                // O fundo é do `tfoot`; o do hover, da linha por cima dele, para
                // antes da borda. O fundo vai em dois pedaços, o de baixo da
                // borda e o resto: no claro ele e o hover têm a mesma cor, e o
                // comparador só os separa pelo recorte igual.
                let cut = area.top() + edges.top;
                let under = Bounds::from_corners(area.origin, point(area.right(), cut));
                let rest = Bounds::from_corners(point(area.left(), cut), area.bottom_right());
                let clipped = |bounds, color: Hsla, window: &mut Window| {
                    window.with_content_mask(Some(ContentMask { bounds }), |window| {
                        window.paint_quad(crate::kit::fill(area, color))
                    });
                };
                if let Some(base) = row_tint(&theme, theme.card, true, false) {
                    clipped(under, base, window);
                    clipped(rest, base, window);
                }
                paint_box(window, area, Corners::default(), None, edges, theme.border);
                if let Some(color) = color {
                    clipped(rest, color, window);
                }
                continue;
            }
            paint_box(window, area, Corners::default(), color, edges, theme.border);
        }
        for row in &mut self.rows {
            for cell in &mut row.cells {
                cell.child.paint(window, cx);
            }
        }
        let hitboxes: Vec<_> = boxes
            .iter_mut()
            .filter_map(|row| row.hitbox.take())
            .collect();
        let hovered = hovered.clone();
        let view = window.current_view();
        window.on_mouse_event(move |_: &MouseMoveEvent, phase, window, cx| {
            if phase == DispatchPhase::Bubble {
                let now = hitboxes.iter().position(|hitbox| hitbox.is_hovered(window));
                if now != hovered.replace(now) {
                    cx.notify(view);
                }
            }
        });
    }
}

impl Grid {
    /// A sombra e o reflexo do corpo da `card`.
    fn paint_card(&self, boxes: &[RowBox], theme: &Theme, window: &mut Window) {
        let mut body = self
            .rows
            .iter()
            .zip(boxes)
            .filter(|(row, _)| row.section == Section::Body)
            .map(|(_, row)| row.bounds);
        let Some(first) = body.next() else { return };
        let body = body.fold(first, |all, row| all.union(&row));
        window.paint_drop_shadows(body, Corners::all(px(radius::XL)), &shadow_xs(0.05));
        // `before:inset-px`.
        let edge = Bounds::new(
            body.origin + point(px(1.), px(1.)),
            size(body.size.width - px(2.), body.size.height - px(2.)),
        );
        window.paint_drop_shadows(
            edge,
            Corners::all(px(radius::XL - 1.)),
            &edge_shadows(theme, 0.04, 0.08),
        );
    }

    fn paint_card_row(
        &self,
        ix: usize,
        area: Bounds<Pixels>,
        columns: &[f32],
        hover: bool,
        theme: &Theme,
        window: &mut Window,
    ) {
        let row = &self.rows[ix];
        let first_row = row.edges.0 > 0.;
        let last_row = self
            .rows
            .get(ix + 1)
            .is_none_or(|next| next.section != Section::Body);
        let color = row_tint(theme, theme.card, hover, row.selected).unwrap_or(theme.card);
        let last_cell = row.cells.len().saturating_sub(1);
        for (i, cell) in row.cells.iter().enumerate() {
            let left: f32 = columns[..cell.column].iter().sum();
            let width: f32 = columns[cell.column..cell.column + cell.span].iter().sum();
            let bounds = Bounds::new(
                point(area.left() + px(left), area.top()),
                size(px(width), area.size.height),
            );
            let (start, end) = (i == 0, i == last_cell);
            let on = |yes: bool| if yes { 1. } else { 0. };
            let edges = [on(first_row), on(end), 1., on(start)];
            let corner = |yes: bool| px(if yes { radius::XL } else { 0. });
            let corners = Corners {
                top_left: corner(first_row && start),
                top_right: corner(first_row && end),
                bottom_right: corner(last_row && end),
                bottom_left: corner(last_row && start),
            };
            paint_box(
                window,
                bounds,
                corners,
                Some(color),
                Edges {
                    top: px(edges[0]),
                    right: px(edges[1]),
                    bottom: px(edges[2]),
                    left: px(edges[3]),
                },
                theme.border,
            );
        }
    }
}
