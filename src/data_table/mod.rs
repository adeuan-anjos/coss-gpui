//! Data Table — **Não existe no coss ui** (extensão do coss-gpui): a
//! [`crate::Table`] para listas de milhões de linhas.
//!
//! É uma lista de painel: mostra as linhas à vista e nada mais: texto, um tom
//! por célula e dois desenhos simples ([`RowCells::push_split`] e
//! [`RowCells::push_share`]), pintados direto como o resto. Ela
//! sabe quantas linhas há; o texto de cada uma é pedido a quem usa quando a
//! linha entra na tela, e jogado fora quando ela sai. O que a linha representa
//! (uma partida, um documento) não passa por aqui: um clique, uma tecla ou uma
//! marca devolvem só o número da linha, e quem usa busca o resto.
//!
//! Por que é barata:
//!
//! - as linhas e as células não são elementos: um elemento só pinta as que
//!   estão à vista, com as contas de posição feitas direto;
//! - o texto de uma célula é composto uma vez, ao entrar na tela;
//! - a posição da rolagem é um `f64` ([`RowScroll`]): a do GPUI, `f32`, erra
//!   32 px em dez milhões de linhas;
//! - a seleção guarda intervalos ([`RowSet`]): "todas" é um só.
//!
//! | Parte | Componente portado |
//! |---|---|
//! | linha, divisória, medidas do cabeçalho e das células | [`crate::table`] |
//! | tom de uma célula ([`RowCells::push_toned`]) | as cores da [`crate::Badge`], em [`crate::table`] |
//! | barra dividida ([`RowCells::push_split`]) | a mesma da [`crate::SplitBar`], pintada por [`crate::table`] |
//! | barra de proporção ([`RowCells::push_share`]) | a da [`crate::Progress`], mais fina |
//! | caixa de seleção | [`crate::checkbox::CheckboxMark`]; a do cabeçalho é o [`Checkbox`] |
//! | menu da linha ([`DataTable::row_menu`]) | o [`ContextMenu`] |
//! | rolagem e barras | [`ScrollArea`] |
//! | título que ordena | o dos exemplos ordenáveis da Table do coss (`flex h-full cursor-pointer items-center justify-between gap-2`, chevron de 16 px a 80%) |
//! | título que muda de lugar | [`crate::dnd`], com a superfície do Menu na mão |
//! | linha entre colunas | [`crate::table`]; a da borda que se arrasta, [`crate::Separator`] |
//!
//! Ordenar, redimensionar, reorganizar, rolar para os lados e as linhas entre
//! as colunas são opções, todas desligadas por padrão. Sem elas, o cabeçalho
//! também só é pintado. A tabela não ordena nada: ela não tem os dados. Ela
//! avisa a ordem pedida ([`DataTable::on_sort`]) e quem usa troca o que cada
//! linha mostra.
//!
//! ```ignore
//! let table = cx.new(|cx| DataTableState::new(10_000_000, cx));
//! DataTable::new("games", &table)
//!     .column(TableColumn::new("White").flex(1.))
//!     .column(TableColumn::new("Elo").width(64.).text_right().muted())
//!     .rows(move |ix, row, _| {
//!         row.push(games.white(ix));
//!         row.push(games.elo(ix));
//!     })
//!     .on_open(|ix, window, cx| open_game(ix, window, cx));
//! ```

use std::cell::{Cell, RefCell};
use std::ops::Range;
use std::rc::Rc;

mod columns;
mod header;
mod paint;
mod rows;

pub use crate::table::CellTone;
pub use columns::{TableColumn, TableLayout, TableSort};
pub use rows::RowSet;

use crate::context_menu::ContextMenu;
use crate::dnd::Dnd;
use crate::kit::{
    App, Bounds, Context, ElementId, Entity, EntityId, FocusHandle, Focusable, Hsla,
    InteractiveElement as _, IntoElement, KeyBinding, ParentElement as _, Pixels, Point,
    RenderOnce, Role, SharedString, StatefulInteractiveElement as _, Styled as _, Window, div,
    point, prelude::FluentBuilder as _, px,
};
use crate::menu::MenuOpener;
use crate::scroll_area::ScrollArea;
use crate::smooth_wheel::{RowScroll, Running};
pub use crate::split_bar::BarPart;
use crate::split_bar::{Slice, slices};
use crate::table::{HEAD_HEIGHT, ROW_HEIGHT, TEXT_SIZE};
use crate::theme::ActiveTheme;
use paint::{Nodes, Painter, Part};

const CONTEXT: &str = "CossDataTable";
/// O passo das setas para os lados, como na [`ScrollArea`].
const SIDE_STEP: f64 = 40.;
const ALL_KEY: &str = if cfg!(target_os = "macos") {
    "cmd-a"
} else {
    "ctrl-a"
};

crate::kit::actions!(
    coss_data_table,
    [
        RowUp,
        RowDown,
        PageUp,
        PageDown,
        FirstRow,
        LastRow,
        ExtendUp,
        ExtendDown,
        ExtendPageUp,
        ExtendPageDown,
        ExtendFirst,
        ExtendLast,
        OpenRow,
        CheckRow,
        CheckAll,
        SideLeft,
        SideRight,
        CancelGesture,
        OpenRowMenu
    ]
);

pub(crate) fn init(cx: &mut App) {
    let context = Some(CONTEXT);
    cx.bind_keys([
        KeyBinding::new("up", RowUp, context),
        KeyBinding::new("down", RowDown, context),
        KeyBinding::new("pageup", PageUp, context),
        KeyBinding::new("pagedown", PageDown, context),
        KeyBinding::new("home", FirstRow, context),
        KeyBinding::new("end", LastRow, context),
        KeyBinding::new("shift-up", ExtendUp, context),
        KeyBinding::new("shift-down", ExtendDown, context),
        KeyBinding::new("shift-pageup", ExtendPageUp, context),
        KeyBinding::new("shift-pagedown", ExtendPageDown, context),
        KeyBinding::new("shift-home", ExtendFirst, context),
        KeyBinding::new("shift-end", ExtendLast, context),
        KeyBinding::new("enter", OpenRow, context),
        KeyBinding::new("space", CheckRow, context),
        KeyBinding::new(ALL_KEY, CheckAll, context),
        KeyBinding::new("left", SideLeft, context),
        KeyBinding::new("right", SideRight, context),
        KeyBinding::new("escape", CancelGesture, context),
        KeyBinding::new("menu", OpenRowMenu, context),
        KeyBinding::new("shift-f10", OpenRowMenu, context),
    ]);
}

/// O que uma célula tem além do texto.
#[derive(Clone, Debug)]
enum Drawing {
    Split(Box<[Slice]>),
    /// De 0 a 1.
    Share(f32),
}

/// Os textos de uma linha, um por coluna, na ordem.
#[derive(Default)]
pub struct RowCells {
    texts: Vec<SharedString>,
    /// Vazio, ou até a última célula com tom.
    tones: Vec<Option<CellTone>>,
    /// Só as células com desenho, na ordem das colunas.
    drawings: Vec<(usize, Drawing)>,
    pending: bool,
}

impl RowCells {
    pub fn push(&mut self, text: impl Into<SharedString>) {
        self.texts.push(text.into());
    }

    /// Uma célula com um tom, que a pinta inteira. A cor não diz nada a quem não
    /// a vê: o texto tem de bastar ("1", "½", "0"). Em [`CellTone::Void`] ele não
    /// aparece e é só o nome para o leitor de tela ("Same player"); vazio, a
    /// célula fica calada.
    pub fn push_toned(&mut self, text: impl Into<SharedString>, tone: CellTone) {
        self.tones.resize(self.texts.len(), None);
        self.tones.push(Some(tone));
        self.texts.push(text.into());
    }

    /// Uma barra que enche a célula, dividida em partes na proporção dos valores.
    /// `label` é o que o leitor de tela ouve, e o que [`RowCells::texts`]
    /// devolve; ele não aparece. Diga o que cada parte é ("White 42%, draws 30%, Black 28%").
    /// Vazio, ele ouve só os textos das partes.
    pub fn push_split(
        &mut self,
        label: impl Into<SharedString>,
        parts: impl IntoIterator<Item = BarPart>,
    ) {
        let drawing = Drawing::Split(slices(parts));
        self.drawings.push((self.texts.len(), drawing));
        self.texts.push(label.into());
    }

    /// Um texto, em geral um número, com uma barra fina embaixo cheia até
    /// `share` (de 0 a 1). O leitor de tela ouve o texto e a porcentagem, a não
    /// ser que o texto já seja uma ("37%"). `NaN` tira a barra.
    pub fn push_share(&mut self, text: impl Into<SharedString>, share: f32) {
        if !share.is_nan() {
            let share = Drawing::Share(share.clamp(0., 1.));
            self.drawings.push((self.texts.len(), share));
        }
        self.texts.push(text.into());
    }

    /// O tom da célula `ix`.
    pub fn tone(&self, ix: usize) -> Option<CellTone> {
        self.tones.get(ix).copied().flatten()
    }

    /// Os textos postos até agora.
    pub fn texts(&self) -> &[SharedString] {
        &self.texts
    }

    /// Esvazia, para usar com outra linha.
    pub fn clear(&mut self) {
        self.texts.clear();
        self.tones.clear();
        self.drawings.clear();
        self.pending = false;
    }

    /// Os dados desta linha ainda não chegaram: ela aparece vazia até
    /// [`DataTableState::reload_rows`].
    pub fn pending(&mut self) {
        self.pending = true;
    }
}

type RowSource = Rc<dyn Fn(usize, &mut RowCells, &mut App)>;
type BuildMenu = Rc<dyn Fn(usize, ContextMenu) -> ContextMenu>;
type RowHandler = Rc<dyn Fn(usize, &mut Window, &mut App)>;
type CheckHandler = Rc<dyn Fn(&RowSet, &mut Window, &mut App)>;
type RangeHandler = Rc<dyn Fn(Range<usize>, &mut Window, &mut App)>;
type SortHandler = Rc<dyn Fn(Option<TableSort>, &mut Window, &mut App)>;
type LayoutHandler = Rc<dyn Fn(&TableLayout, &mut Window, &mut App)>;

/// A borda de uma coluna na mão.
#[derive(Clone, Copy, Debug)]
struct Resize {
    column: usize,
    /// Onde o botão desceu, e a largura de então.
    pointer: f32,
    width: f32,
    /// A largura guardada até ali, para desistir.
    before: Option<f32>,
    /// A janela estava ativa: se deixar de estar, o gesto acaba.
    focused: bool,
}

#[derive(Clone, Copy, PartialEq)]
struct MenuRow {
    ix: usize,
    table: EntityId,
    order: u64,
}

impl MenuRow {
    fn new(ix: usize, state: &Entity<DataTableState>, cx: &App) -> Self {
        Self {
            ix,
            table: state.entity_id(),
            order: state.read(cx).order,
        }
    }
}

/// O menu das linhas: um só, porque elas não são elementos.
#[derive(Clone, Default)]
struct RowMenu {
    opener: MenuOpener,
    /// A linha para a qual ele abriu, de qual tabela e em que ordem dos dados.
    row: Rc<Cell<Option<MenuRow>>>,
    /// Onde estão as linhas, no último quadro.
    area: Rc<Cell<Bounds<Pixels>>>,
}

/// O que o cabeçalho e as linhas dividem num quadro.
#[derive(Default)]
struct Shared {
    /// Quanto as colunas rolaram, pelo cabeçalho: ele é montado antes, e os
    /// dois têm de concordar.
    left: Cell<Option<f32>>,
    /// O que o leitor de tela recebe das linhas à vista.
    nodes: RefCell<Nodes>,
}

/// O estado de uma [`DataTable`]: quantas linhas, onde está a rolagem, a linha
/// ativa e as marcadas.
pub struct DataTableState {
    len: usize,
    scroll: RowScroll,
    wheel: Running,
    active: Option<usize>,
    /// Dividido com quem ouve as mudanças: copiar milhões de intervalos a cada
    /// clique custaria caro.
    checked: Rc<RowSet>,
    /// De onde o Shift estende as marcas.
    anchor: Option<usize>,
    version: u64,
    /// Muda quando um número pode passar a ser o de outra linha.
    order: u64,
    visible: Rc<Cell<(usize, usize)>>,
    /// Linha pedida antes do primeiro layout, quando não há altura ainda.
    reveal: Rc<Cell<Option<usize>>>,
    focus: FocusHandle,
    sort: Option<TableSort>,
    layout: TableLayout,
    resizing: Rc<Cell<Option<Resize>>>,
    /// A coluna do título com o foco, para ela não sumir ao rolar.
    title: Rc<Cell<Option<usize>>>,
    dnd: Dnd,
}

impl DataTableState {
    pub fn new(len: usize, cx: &mut App) -> Self {
        Self {
            len,
            scroll: RowScroll::default(),
            wheel: Running::default(),
            active: None,
            checked: Rc::default(),
            anchor: None,
            version: 0,
            order: 0,
            visible: Rc::default(),
            reveal: Rc::default(),
            focus: cx.focus_handle(),
            sort: None,
            layout: TableLayout::default(),
            resizing: Rc::default(),
            title: Rc::default(),
            dnd: Dnd::new(),
        }
    }

    pub fn len(&self) -> usize {
        self.len
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// Outra quantidade de linhas (um filtro, mais dados). O texto das linhas
    /// à vista é pedido de novo; as marcas e a linha ativa que passam do fim
    /// caem.
    pub fn set_len(&mut self, len: usize, cx: &mut Context<Self>) {
        self.len = len;
        self.active = self.active.filter(|ix| *ix < len);
        self.anchor = self.anchor.filter(|ix| *ix < len);
        Rc::make_mut(&mut self.checked).remove(len..usize::MAX);
        self.reload(cx);
    }

    /// Os dados mudaram (outra ordem, outro filtro): pede o texto das linhas à
    /// vista de novo.
    /// Fecha o menu de uma linha ([`DataTable::row_menu`]): o número dela pode ser
    /// agora o de outra.
    pub fn reload(&mut self, cx: &mut Context<Self>) {
        self.version += 1;
        self.order += 1;
        cx.notify();
    }

    /// Só estas linhas mudaram, ou os dados delas chegaram.
    pub fn reload_rows(&mut self, rows: Range<usize>, cx: &mut Context<Self>) {
        let (start, end) = self.visible.get();
        if rows.start < end && start < rows.end {
            self.version += 1;
            cx.notify();
        }
    }

    /// A linha ativa, a última clicada ou alcançada pelo teclado.
    pub fn active(&self) -> Option<usize> {
        self.active
    }

    /// Muda a linha ativa sem avisar [`DataTable::on_active`].
    pub fn set_active(&mut self, row: Option<usize>, cx: &mut Context<Self>) {
        self.active = row.filter(|ix| *ix < self.len);
        cx.notify();
    }

    pub fn checked(&self) -> &RowSet {
        &self.checked
    }

    pub fn set_checked(&mut self, rows: RowSet, cx: &mut Context<Self>) {
        let mut rows = rows;
        rows.remove(self.len..usize::MAX);
        self.checked = Rc::new(rows);
        cx.notify();
    }

    /// As linhas à vista no último quadro.
    pub fn visible_rows(&self) -> Range<usize> {
        let (start, end) = self.visible.get();
        start..end
    }

    /// Rola o mínimo para a linha ficar inteira à vista.
    pub fn scroll_to_row(&mut self, ix: usize, cx: &mut Context<Self>) {
        self.wheel.stop();
        self.reveal.set(Some(ix.min(self.len.saturating_sub(1))));
        cx.notify();
    }

    /// A ordem marcada no cabeçalho.
    pub fn sort(&self) -> Option<TableSort> {
        self.sort
    }

    /// Marca uma ordem no cabeçalho sem avisar [`DataTable::on_sort`].
    pub fn set_sort(&mut self, sort: Option<TableSort>, cx: &mut Context<Self>) {
        self.sort = sort;
        cx.notify();
    }

    /// A ordem e as larguras que a pessoa deu às colunas.
    pub fn layout(&self) -> &TableLayout {
        &self.layout
    }

    /// Repõe um arranjo guardado; `TableLayout::default()` volta ao original.
    pub fn set_layout(&mut self, layout: TableLayout, cx: &mut Context<Self>) {
        // Uma borda na mão não desfaz o arranjo novo.
        self.resizing.set(None);
        self.layout = layout;
        cx.notify();
    }

    fn reveal_now(&self, height: f64) {
        let Some(ix) = self.reveal.take() else { return };
        let (top, view) = (
            self.scroll.top(),
            f64::from(f32::from(self.scroll.view().height)),
        );
        let row = ix as f64 * height;
        if row < top || view < height {
            self.scroll.scroll_to(row);
        } else if row + height > top + view {
            self.scroll.scroll_to(row + height - view);
        }
    }
}

impl Focusable for DataTableState {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

/// Os avisos de uma [`DataTable`].
#[derive(Clone, Default)]
struct Handlers {
    active: Option<RowHandler>,
    open: Option<RowHandler>,
    check: Option<CheckHandler>,
    sort: Option<SortHandler>,
    layout: Option<LayoutHandler>,
    visible: Option<RangeHandler>,
}

/// O que se liga numa [`DataTable`].
#[derive(Clone, Copy, Default)]
struct Options {
    header: bool,
    selectable: bool,
    multi_select: bool,
    resizable: bool,
    reorderable: bool,
    scroll_x: bool,
    column_lines: bool,
    scroll_fade: bool,
    scroll_fade_x: bool,
}

#[derive(IntoElement)]
pub struct DataTable {
    id: ElementId,
    state: Entity<DataTableState>,
    columns: Vec<TableColumn>,
    source: RowSource,
    row_height: f32,
    options: Options,
    surface: Option<Hsla>,
    header: bool,
    label: Option<SharedString>,
    handlers: Handlers,
    row_menu: Option<BuildMenu>,
}

impl DataTable {
    pub fn new(id: impl Into<ElementId>, state: &Entity<DataTableState>) -> Self {
        Self {
            id: id.into(),
            state: state.clone(),
            columns: Vec::new(),
            source: Rc::new(|_, _, _| {}),
            row_height: ROW_HEIGHT,
            options: Options::default(),
            surface: None,
            header: true,
            label: None,
            handlers: Handlers::default(),
            row_menu: None,
        }
    }

    pub fn column(mut self, column: TableColumn) -> Self {
        self.columns.push(column);
        self
    }

    /// Várias colunas de uma vez, na ordem.
    pub fn columns(mut self, columns: impl IntoIterator<Item = TableColumn>) -> Self {
        self.columns.extend(columns);
        self
    }

    /// De onde vem o texto. Chamado uma vez quando a linha entra na tela: ponha
    /// um texto por coluna, na ordem, sem demorar (o quadro espera). Se os
    /// dados não estão à mão, chame [`RowCells::pending`] e depois
    /// [`DataTableState::reload_rows`].
    pub fn rows(mut self, source: impl Fn(usize, &mut RowCells, &mut App) + 'static) -> Self {
        self.source = Rc::new(source);
        self
    }

    /// Altura de cada linha, com a divisória (padrão: a da [`crate::Table`],
    /// 35 px).
    pub fn row_height(mut self, height: f32) -> Self {
        self.row_height = height.max(1.);
        self
    }

    /// Uma caixa por linha, e a de todas no cabeçalho.
    pub fn selectable(mut self, selectable: bool) -> Self {
        self.options.selectable = selectable;
        self
    }

    /// As linhas se selecionam como no Explorador de Arquivos, com ou sem as
    /// caixas: um clique ou uma seta deixa só aquela, Ctrl (Cmd no macOS) com o
    /// clique soma ou tira, e Shift estende desde a última. É o mesmo conjunto
    /// das caixas, [`DataTableState::checked`] (padrão: não).
    pub fn multi_select(mut self, multi: bool) -> Self {
        self.options.multi_select = multi;
        self
    }

    /// Arrastar a borda de um título muda a largura da coluna; um clique duplo
    /// nela volta à original (padrão: não).
    pub fn resizable(mut self, resizable: bool) -> Self {
        self.options.resizable = resizable;
        self
    }

    /// Arrastar um título muda a coluna de lugar (padrão: não).
    pub fn reorderable(mut self, reorderable: bool) -> Self {
        self.options.reorderable = reorderable;
        self
    }

    /// As colunas que não cabem rolam para os lados, em vez de cortadas; as que
    /// dividem a sobra param no [`TableColumn::min_width`] (padrão: não).
    pub fn scroll_x(mut self, scroll: bool) -> Self {
        self.options.scroll_x = scroll;
        self
    }

    /// Uma linha entre as colunas (padrão: não).
    pub fn column_lines(mut self, lines: bool) -> Self {
        self.options.column_lines = lines;
        self
    }

    /// Desbota em cima e embaixo onde ainda há linhas para rolar, como o
    /// `scrollFade` da [`ScrollArea`] (padrão: não).
    pub fn scroll_fade(mut self, fade: bool) -> Self {
        self.options.scroll_fade = fade;
        self
    }

    /// Desbota também os lados, com os títulos, onde ainda há colunas para
    /// rolar com o [`scroll_x`](Self::scroll_x) (padrão: não).
    pub fn scroll_fade_x(mut self, fade: bool) -> Self {
        self.options.scroll_fade_x = fade;
        self
    }

    /// A cor por trás da tabela: o desbotado termina nela, e o hover e a
    /// seleção partem dela (padrão: `--background`).
    pub fn surface(mut self, color: Hsla) -> Self {
        self.surface = Some(color);
        self
    }

    /// Mostra os títulos das colunas (padrão: sim).
    pub fn header(mut self, header: bool) -> Self {
        self.header = header;
        self
    }

    /// O nome da tabela para o leitor de tela.
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Outra linha ficou ativa, por um clique ou pelo teclado.
    pub fn on_active(mut self, f: impl Fn(usize, &mut Window, &mut App) + 'static) -> Self {
        self.handlers.active = Some(Rc::new(f));
        self
    }

    /// Clique duplo ou Enter numa linha: a hora de buscar o que ela
    /// representa.
    pub fn on_open(mut self, f: impl Fn(usize, &mut Window, &mut App) + 'static) -> Self {
        self.handlers.open = Some(Rc::new(f));
        self
    }

    /// As marcas mudaram.
    pub fn on_check(mut self, f: impl Fn(&RowSet, &mut Window, &mut App) + 'static) -> Self {
        self.handlers.check = Some(Rc::new(f));
        self
    }

    /// Um título pediu outra ordem ([`TableColumn::sortable`]): ordene os
    /// dados e chame [`DataTableState::reload`]. `None`, a original.
    pub fn on_sort(
        mut self,
        f: impl Fn(Option<TableSort>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.handlers.sort = Some(Rc::new(f));
        self
    }

    /// A pessoa mudou uma largura ou a ordem das colunas: a hora de guardar.
    pub fn on_layout(mut self, f: impl Fn(&TableLayout, &mut Window, &mut App) + 'static) -> Self {
        self.handlers.layout = Some(Rc::new(f));
        self
    }

    /// O menu do botão direito numa linha: recebe o número dela e um
    /// [`ContextMenu`] vazio, e o devolve preenchido. Abre também com a tecla Menu
    /// e com Shift+F10, na linha ativa.
    ///
    /// Antes de abrir, a linha fica ativa e, com o
    /// [`multi_select`](Self::multi_select), selecionada sozinha; se já estava
    /// entre as selecionadas, todas continuam. Só com as caixas
    /// ([`selectable`](Self::selectable)), as marcas não mudam. No cabeçalho e no
    /// espaço sem linhas ele não abre.
    ///
    /// Só é chamado com o menu aberto, a cada quadro. Se os dados mudam com ele
    /// aberto ([`DataTableState::reload`], [`DataTableState::set_len`]), ele fecha:
    /// o número pode ser agora o de outra linha.
    pub fn row_menu(mut self, menu: impl Fn(usize, ContextMenu) -> ContextMenu + 'static) -> Self {
        self.row_menu = Some(Rc::new(menu));
        self
    }

    /// As linhas à vista mudaram: a hora de adiantar os dados em volta.
    pub fn on_visible(mut self, f: impl Fn(Range<usize>, &mut Window, &mut App) + 'static) -> Self {
        self.handlers.visible = Some(Rc::new(f));
        self
    }
}

/// Muda a linha ativa, traz ela à vista e avisa.
fn activate(
    state: &Entity<DataTableState>,
    handlers: &Handlers,
    ix: usize,
    window: &mut Window,
    cx: &mut App,
) {
    let changed = state.update(cx, |state, cx| {
        // O quadro à vista pode ser de antes de a lista encolher.
        if ix >= state.len {
            return false;
        }
        let changed = state.active != Some(ix);
        state.active = Some(ix);
        state.scroll_to_row(ix, cx);
        changed
    });
    if changed && let Some(active) = &handlers.active {
        active(ix, window, cx);
    }
}

/// Abre `ix`, se ainda existe; devolve se havia quem ouvisse.
fn open_row(
    state: &Entity<DataTableState>,
    handlers: &Handlers,
    ix: usize,
    window: &mut Window,
    cx: &mut App,
) -> bool {
    match &handlers.open {
        Some(open) if ix < state.read(cx).len => {
            open(ix, window, cx);
            true
        }
        _ => false,
    }
}

/// Larga a borda de uma coluna. Sem `keep`, a largura volta à de antes.
fn end_resize(
    state: &Entity<DataTableState>,
    handlers: &Handlers,
    keep: bool,
    window: &mut Window,
    cx: &mut App,
) -> bool {
    let Some(resize) = state.read(cx).resizing.take() else {
        return false;
    };
    let layout = state.update(cx, |state, cx| {
        cx.notify();
        if !keep {
            state.layout.set_width(resize.column, resize.before);
            return None;
        }
        // Um clique sem arrastar não mudou nada.
        let width = state.layout.widths.get(resize.column).copied().flatten();
        (width != resize.before).then(|| state.layout.clone())
    });
    if let (Some(layout), Some(handler)) = (layout, &handlers.layout) {
        handler(&layout, window, cx);
    }
    true
}

/// Alterna a marca de `ix`; com `extend`, leva a do ponto de partida até ela.
fn check(
    state: &Entity<DataTableState>,
    handlers: &Handlers,
    ix: usize,
    extend: bool,
    window: &mut Window,
    cx: &mut App,
) {
    let checked = state.update(cx, |state, cx| {
        if ix >= state.len {
            return None;
        }
        let checked = Rc::make_mut(&mut state.checked);
        match state.anchor.filter(|_| extend) {
            Some(anchor) => {
                let on = checked.contains(anchor);
                checked.set(anchor.min(ix)..anchor.max(ix) + 1, on);
            }
            None => {
                let on = !checked.contains(ix);
                checked.set(ix..ix + 1, on);
                state.anchor = Some(ix);
            }
        }
        cx.notify();
        handlers.check.is_some().then(|| state.checked.clone())
    });
    if let (Some(rows), Some(check)) = (checked, &handlers.check) {
        check(&rows, window, cx);
    }
}

/// O que um gesto numa linha faz com as marcas
/// ([`DataTable::multi_select`]).
#[derive(Clone, Copy, PartialEq, Eq)]
enum Select {
    /// Só ela.
    Only,
    /// Soma ou tira.
    Toggle,
    /// Da última até ela, e nada mais.
    Extend,
}

/// Seleciona antes de [`activate`]: sem marca nenhuma, o Shift estende da linha
/// que estava ativa.
fn select(
    state: &Entity<DataTableState>,
    handlers: &Handlers,
    ix: usize,
    how: Select,
    window: &mut Window,
    cx: &mut App,
) {
    if how == Select::Toggle {
        return check(state, handlers, ix, false, window, cx);
    }
    let rows = state.update(cx, |state, cx| {
        if ix >= state.len {
            return None;
        }
        let from = match how {
            Select::Extend => state.anchor.or(state.active).unwrap_or(ix),
            _ => ix,
        };
        state.anchor = Some(from);
        let mut rows = RowSet::new();
        rows.insert(from.min(ix)..from.max(ix) + 1);
        if *state.checked == rows {
            return None;
        }
        state.checked = Rc::new(rows);
        cx.notify();
        Some(state.checked.clone())
    });
    if let (Some(rows), Some(check)) = (rows, &handlers.check) {
        check(&rows, window, cx);
    }
}

/// Abre o menu de `ix` em `at`, com a linha já selecionada.
#[allow(clippy::too_many_arguments)]
fn open_menu(
    menu: &RowMenu,
    state: &Entity<DataTableState>,
    handlers: &Handlers,
    ix: usize,
    multi: bool,
    at: impl FnOnce(&App) -> Point<Pixels>,
    window: &mut Window,
    cx: &mut App,
) {
    // Uma coluna na mão: o gesto continua.
    if state.read(cx).resizing.get().is_some() {
        return;
    }
    let row = MenuRow::new(ix, state, cx);
    if multi && !state.read(cx).checked.contains(ix) {
        select(state, handlers, ix, Select::Only, window, cx);
    }
    activate(state, handlers, ix, window, cx);
    // Quem ouve pode ter mudado a lista: o número já seria o de outra linha.
    if ix < state.read(cx).len && row == MenuRow::new(ix, state, cx) {
        menu.row.set(Some(row));
        let at = at(cx);
        menu.opener.open_at(at, window, cx);
    }
}

fn check_all(
    state: &Entity<DataTableState>,
    handlers: &Handlers,
    on: bool,
    window: &mut Window,
    cx: &mut App,
) {
    let rows = state.update(cx, |state, cx| {
        state.checked = Rc::new(if on {
            RowSet::all(state.len)
        } else {
            RowSet::default()
        });
        cx.notify();
        state.checked.clone()
    });
    if let Some(check) = &handlers.check {
        check(&rows, window, cx);
    }
}

impl RenderOnce for DataTable {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        crate::style::watch(&self.state, window, cx);
        let theme = *cx.theme();
        let state = self.state.clone();
        let count = self.columns.len();
        let (rows, scroll, wheel, focus) = {
            let state = state.read(cx);
            (
                state.len,
                state.scroll.clone(),
                state.wheel.clone(),
                state.focus.clone(),
            )
        };
        // O foco do teclado: com uma linha ativa, o contorno dela já o mostra.
        // Sem ela, o anel em volta, por cima das linhas, que o cobririam.
        let ring = state.read(cx).active.is_none()
            && focus.is_focused(window)
            && window.last_input_was_keyboard();
        // Sem avisar: quem desenha já é este quadro.
        state.update(cx, |state, _| state.layout.fit(count));
        let handlers = self.handlers;
        let options = Options {
            header: self.header,
            ..self.options
        };
        let shared = Rc::new(Shared::default());
        let height = self.row_height;
        // As teclas são da tabela só com o foco nela: num título ou na caixa do
        // cabeçalho, o Espaço e o Enter são deles.
        let own = {
            let focus = focus.clone();
            move |window: &Window, cx: &mut App| {
                let own = focus.is_focused(window);
                if !own {
                    cx.propagate();
                }
                own
            }
        };
        // Para onde uma tecla leva a linha ativa.
        let go = |target: fn(Option<usize>, usize, usize) -> usize, how: Select| {
            let (state, handlers, scroll) = (state.clone(), handlers.clone(), scroll.clone());
            let own = own.clone();
            move |window: &mut Window, cx: &mut App| {
                let (len, active) = {
                    let state = state.read(cx);
                    (state.len, state.active)
                };
                if !own(window, cx) {
                    return;
                }
                if len == 0 {
                    cx.propagate();
                } else {
                    scroll.moved_by_key();
                    let page = (f32::from(scroll.view().height) / height) as usize;
                    let ix = target(active, page.max(2) - 1, len).min(len - 1);
                    if options.multi_select {
                        select(&state, &handlers, ix, how, window, cx);
                    }
                    activate(&state, &handlers, ix, window, cx);
                }
            }
        };
        // Em cada par, a tecla sozinha e com o Shift.
        let keys = |target| (go(target, Select::Only), go(target, Select::Extend));
        let (up, more_up) = keys(|at, _, _| at.map_or(0, |ix| ix.saturating_sub(1)));
        let (down, more_down) = keys(|at, _, _| at.map_or(0, |ix| ix.saturating_add(1)));
        let (page_up, more_page_up) =
            keys(|at, page, _| at.map_or(0, |ix| ix.saturating_sub(page)));
        let (page_down, more_page_down) =
            keys(|at, page, _| at.map_or(0, |ix| ix.saturating_add(page)));
        let (first, more_first) = keys(|_, _, _| 0);
        let (last, more_last) = keys(|_, _, len| len - 1);
        let side = |by: f64| {
            let (own, scroll) = (own.clone(), scroll.clone());
            let (wheel, state) = (wheel.clone(), state.clone());
            move |window: &mut Window, cx: &mut App| {
                if own(window, cx) {
                    wheel.stop();
                    scroll.moved_by_key();
                    if scroll.scroll_to_left(scroll.left() + by) {
                        state.update(cx, |_, cx| cx.notify());
                    } else {
                        cx.propagate();
                    }
                }
            }
        };
        let (left, right) = (side(-SIDE_STEP), side(SIDE_STEP));
        let menu = self.row_menu.as_ref().map(|_| {
            window
                .use_keyed_state((self.id.clone(), "row-menu"), cx, |_, _| RowMenu::default())
                .read(cx)
                .clone()
        });
        let columns = Rc::new(self.columns);
        let part = |part: Part| Painter {
            id: self.id.clone(),
            state: state.clone(),
            columns: columns.clone(),
            source: self.source.clone(),
            height,
            options,
            surface: self.surface,
            part,
            shared: shared.clone(),
            handlers: handlers.clone(),
            menu: menu.clone(),
        };
        let (menu_own, menu_handlers) = (own.clone(), handlers.clone());
        let spoken = shared.clone();
        let table = div()
            .id(self.id.clone())
            .key_context(CONTEXT)
            .track_focus(&focus.tab_stop(true))
            .role(Role::Table)
            .when_some(self.label, |this, label| this.aria_label(label))
            .aria_row_count(rows)
            .aria_column_count(count + usize::from(options.selectable))
            // As linhas não são elementos: o leitor de tela recebe um nó para
            // cada uma das que estão à vista.
            .a11y_synthetic_children(move |tree| {
                let nodes = spoken.nodes.take();
                for (id, node) in nodes.nodes {
                    tree.push_child(id, node);
                }
                if let Some(active) = nodes.active {
                    tree.parent_node().set_active_descendant(active);
                }
            })
            .relative()
            .flex()
            .flex_col()
            .size_full()
            .text_size(px(TEXT_SIZE))
            .line_height(px(TEXT_SIZE))
            .on_action(move |_: &RowUp, window, cx| up(window, cx))
            .on_action(move |_: &RowDown, window, cx| down(window, cx))
            .on_action(move |_: &PageUp, window, cx| page_up(window, cx))
            .on_action(move |_: &PageDown, window, cx| page_down(window, cx))
            .on_action(move |_: &FirstRow, window, cx| first(window, cx))
            .on_action(move |_: &LastRow, window, cx| last(window, cx))
            .on_action(move |_: &SideLeft, window, cx| left(window, cx))
            .on_action(move |_: &SideRight, window, cx| right(window, cx))
            .on_action({
                let (state, handlers, own) = (state.clone(), handlers.clone(), own.clone());
                move |_: &OpenRow, window, cx| {
                    if own(window, cx) {
                        let active = state.read(cx).active;
                        if !active.is_some_and(|ix| open_row(&state, &handlers, ix, window, cx)) {
                            cx.propagate();
                        }
                    }
                }
            })
            .on_action({
                let (state, handlers) = (state.clone(), handlers.clone());
                move |_: &CancelGesture, window, cx| {
                    if !end_resize(&state, &handlers, false, window, cx) {
                        cx.propagate();
                    }
                }
            })
            .when(options.multi_select, |this| {
                this.on_action(move |_: &ExtendUp, window, cx| more_up(window, cx))
                    .on_action(move |_: &ExtendDown, window, cx| more_down(window, cx))
                    .on_action(move |_: &ExtendPageUp, window, cx| more_page_up(window, cx))
                    .on_action(move |_: &ExtendPageDown, window, cx| more_page_down(window, cx))
                    .on_action(move |_: &ExtendFirst, window, cx| more_first(window, cx))
                    .on_action(move |_: &ExtendLast, window, cx| more_last(window, cx))
            })
            .when(options.selectable || options.multi_select, |this| {
                let (state, handlers) = (state.clone(), handlers.clone());
                let (all_state, all_handlers) = (state.clone(), handlers.clone());
                let all_own = own.clone();
                this.on_action(move |_: &CheckRow, window, cx| {
                    if own(window, cx)
                        && let Some(ix) = state.read(cx).active
                    {
                        check(&state, &handlers, ix, false, window, cx);
                    }
                })
                .on_action(move |_: &CheckAll, window, cx| {
                    if all_own(window, cx) {
                        check_all(&all_state, &all_handlers, true, window, cx);
                    }
                })
            })
            .when(self.header, |this| {
                this.child(
                    div()
                        .flex_shrink_0()
                        .h(px(HEAD_HEIGHT))
                        .child(part(Part::Header)),
                )
            })
            .child(
                div().flex_1().min_h_0().child(
                    ScrollArea::new((self.id.clone(), "area"))
                        .list(true)
                        .rows(&scroll, part(Part::Rows)),
                ),
            );
        let table = table.when_some(menu.zip(self.row_menu), |this, (menu, build)| {
            let id = SharedString::from(format!("{}-row-menu", self.id));
            let empty = ContextMenu::new(id, div()).opener(&menu.opener);
            let row = menu.row.get().filter(|_| menu.opener.is_open(cx));
            let filled = match row {
                Some(row) if row.ix < rows && row == MenuRow::new(row.ix, &state, cx) => {
                    build(row.ix, empty)
                }
                Some(_) => {
                    // Os dados mudaram.
                    let opener = menu.opener.clone();
                    window.defer(cx, move |window, cx| opener.close(window, cx));
                    empty
                }
                None => empty,
            };
            let state = state.clone();
            this.on_action(move |_: &OpenRowMenu, window, cx| {
                if !menu_own(window, cx) {
                    return;
                }
                let Some(ix) = state.read(cx).active else {
                    return cx.propagate();
                };
                let at = |cx: &App| {
                    // `activate` pediu a linha à vista: já, para saber onde ela fica.
                    let state = state.read(cx);
                    let tall = f64::from(height);
                    state.reveal_now(tall);
                    let area = menu.area.get();
                    let top = (ix as f64 * tall - state.scroll.top()) as f32;
                    let middle = (top + height / 2.).clamp(0., f32::from(area.size.height));
                    point(area.center().x, area.top() + px(middle))
                };
                let multi = options.multi_select;
                open_menu(&menu, &state, &menu_handlers, ix, multi, at, window, cx);
            })
            .child(div().absolute().top_0().left_0().size_0().child(filled))
        });
        table.when(ring, |this| {
            this.child(
                div()
                    .absolute()
                    .inset_0()
                    .shadow(crate::style::ring_2_inset(theme.ring))
                    .children(crate::probe::here(
                        || format!("{}/focus-ring", self.id),
                        "data-table-focus-ring",
                        crate::probe::square(),
                        None,
                    )),
            )
        })
    }
}
