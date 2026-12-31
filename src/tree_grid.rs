//! Tree Grid — **Não existe no coss ui** (extensão do coss-gpui): uma árvore
//! com colunas alinhadas e caixas de seleção, pelo padrão Treegrid do WAI-ARIA
//! APG (discos e o que há em cada um, pastas e arquivos).
//!
//! | Parte | Componente portado |
//! |---|---|
//! | lista que rola, margens e espaço entre linhas | [`crate::ItemList`] |
//! | altura do cabeçalho, tom da linha com o ponteiro e selecionada | [`crate::table`] |
//! | caixa de três estados | [`crate::checkbox::CheckboxMark`]; a do cabeçalho é o [`Checkbox`] |
//! | "expandir tudo" e "⋯" | [`Button`] fantasma (`icon-xs`), o primeiro com [`crate::Tooltip`] |
//! | selo | [`Badge`] `secondary` `sm` |
//! | menu da linha | [`crate::ContextMenu`], o mesmo para o "⋯", o botão direito e a tecla Menu |
//! | anel da linha em foco | [`crate::style::ring_2_inset`] |
//!
//! Só as folhas se escolhem: a caixa de um ramo vale por todas as folhas dele,
//! também com o ramo fechado, e mostra um traço se só parte está escolhida.
//!
//! Teclado: a lista é uma parada só do Tab, e as linhas é que têm o foco. ↑ e ↓
//! andam; → abre o ramo ou desce ao primeiro filho; ← fecha ou sobe ao pai;
//! Espaço marca; Shift com as setas estende a escolha; Home, End, Page Up e
//! Page Down; Ctrl+A escolhe tudo; Enter abre ([`TreeGrid::on_open`]); Menu ou
//! Shift+F10, o menu da linha. Os dois controles do cabeçalho vêm antes no Tab.
//!
//! ```ignore
//! TreeGrid::new("disks")
//!     .column(TreeColumn::new("Name"))
//!     .column(TreeColumn::new("Size").width(88.).text_right())
//!     .row(TreeRow::new("ssd", "NVMe").icon(IconName::HardDrive).cell("41 GB")
//!         .child(TreeRow::new("mega", "Mega").cell("12 GB")))
//!     .selected(self.selected.clone())
//!     .on_select(|selected, _, cx| { /* … */ })
//! ```

use std::cell::{Cell, RefCell};
use std::collections::{BTreeSet, HashMap};
use std::rc::Rc;

use crate::badge::{Badge, BadgeSize, BadgeVariant};
use crate::button::{Button, ButtonSize, ButtonVariant};
use crate::checkbox::{CheckState, Checkbox, CheckboxMark};
use crate::context_menu::ContextMenu;
use crate::icon::{Icon, IconName};
use crate::item_list::ItemList;
use crate::kit::{
    AccessibleAction, AnyElement, App, Bounds, Context, Div, ElementId, Entity, FocusHandle,
    FontWeight, Hsla, InteractiveElement as _, IntoElement, KeyBinding, MouseButton,
    ParentElement as _, Pixels, Point, RenderOnce, Role, ScrollStrategy, SharedString,
    StatefulInteractiveElement as _, Styled as _, UniformListScrollHandle, Window, canvas, div,
    point, prelude::FluentBuilder as _, px,
};
use crate::menu::{MenuItem, MenuOpener};
use crate::style::{focused_row, tabular_nums};
use crate::table::{HEAD_HEIGHT, TEXT_SIZE, row_tint};
use crate::theme::{ActiveTheme, radius};
use crate::tooltip::Tooltip;

crate::kit::actions!(
    coss_tree_grid,
    [
        TreeUp,
        TreeDown,
        TreeIn,
        TreeOut,
        TreeFirst,
        TreeLast,
        TreePageUp,
        TreePageDown,
        TreeExtendUp,
        TreeExtendDown,
        TreeCheck,
        TreeCheckAll,
        TreeOpen,
        TreeMenu
    ]
);

const CONTEXT: &str = "CossTreeGrid";

pub fn init(cx: &mut App) {
    let context = Some(CONTEXT);
    let all = if cfg!(target_os = "macos") {
        "cmd-a"
    } else {
        "ctrl-a"
    };
    cx.bind_keys([
        KeyBinding::new("up", TreeUp, context),
        KeyBinding::new("down", TreeDown, context),
        KeyBinding::new("right", TreeIn, context),
        KeyBinding::new("left", TreeOut, context),
        KeyBinding::new("home", TreeFirst, context),
        KeyBinding::new("end", TreeLast, context),
        KeyBinding::new("pageup", TreePageUp, context),
        KeyBinding::new("pagedown", TreePageDown, context),
        KeyBinding::new("shift-up", TreeExtendUp, context),
        KeyBinding::new("shift-down", TreeExtendDown, context),
        KeyBinding::new("space", TreeCheck, context),
        KeyBinding::new(all, TreeCheckAll, context),
        KeyBinding::new("enter", TreeOpen, context),
        KeyBinding::new("menu", TreeMenu, context),
        KeyBinding::new("shift-f10", TreeMenu, context),
    ]);
}

/// A altura padrão de uma linha.
const ROW: f32 = 32.;
/// O lugar da seta e o da caixa: cada nível começa um deles adiante.
const SLOT: f32 = 28.;
/// O lugar do "⋯".
const ACTION: f32 = 32.;
/// Entre as colunas e dentro da primeira.
const GAP: f32 = 8.;
/// Dos lados da linha, por dentro.
const INSET: f32 = 8.;

type Keys = BTreeSet<SharedString>;
type SelectHandler = Rc<dyn Fn(&BTreeSet<SharedString>, &mut Window, &mut App)>;
type ExpandHandler = Rc<dyn Fn(&BTreeSet<SharedString>, &mut Window, &mut App)>;
type OpenHandler = Rc<dyn Fn(&SharedString, &mut Window, &mut App)>;
type BuildMenu = Rc<dyn Fn() -> Vec<MenuItem>>;

/// Uma coluna. A primeira é a do nome e ocupa o que sobra.
#[derive(Clone)]
pub struct TreeColumn {
    title: SharedString,
    width: f32,
    right: bool,
}

impl TreeColumn {
    pub fn new(title: impl Into<SharedString>) -> Self {
        Self {
            title: title.into(),
            width: 96.,
            right: false,
        }
    }

    /// A largura (padrão 96); não vale para a primeira.
    pub fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }

    /// Alinhada à direita, com algarismos da mesma largura: números.
    pub fn text_right(mut self) -> Self {
        self.right = true;
        self
    }
}

/// Uma linha, com as de dentro dela.
#[derive(Clone)]
pub struct TreeRow {
    key: SharedString,
    name: SharedString,
    icon: Option<IconName>,
    badge: Option<SharedString>,
    detail: Option<SharedString>,
    cells: Vec<SharedString>,
    menu: Option<BuildMenu>,
    children: Vec<TreeRow>,
    branch: bool,
    selectable: bool,
}

impl TreeRow {
    /// `key` identifica a linha na escolha e no que está aberto: não pode se
    /// repetir na árvore.
    pub fn new(key: impl Into<SharedString>, name: impl Into<SharedString>) -> Self {
        Self {
            key: key.into(),
            name: name.into(),
            icon: None,
            badge: None,
            detail: None,
            cells: Vec::new(),
            menu: None,
            children: Vec::new(),
            branch: false,
            selectable: true,
        }
    }

    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Um selo depois do nome.
    pub fn badge(mut self, badge: impl Into<SharedString>) -> Self {
        self.badge = Some(badge.into());
        self
    }

    /// Um texto mais fraco depois do nome e do selo.
    pub fn detail(mut self, detail: impl Into<SharedString>) -> Self {
        self.detail = Some(detail.into());
        self
    }

    /// O texto da coluna seguinte (a segunda, a terceira…); vazio é uma célula
    /// sem nada.
    pub fn cell(mut self, text: impl Into<SharedString>) -> Self {
        self.cells.push(text.into());
        self
    }

    /// O menu da linha: o do "⋯", do botão direito e da tecla Menu. Montado só
    /// aberto.
    pub fn menu(mut self, items: impl Fn() -> Vec<MenuItem> + 'static) -> Self {
        self.menu = Some(Rc::new(items));
        self
    }

    pub fn child(mut self, row: TreeRow) -> Self {
        self.children.push(row);
        self
    }

    pub fn children(mut self, rows: impl IntoIterator<Item = TreeRow>) -> Self {
        self.children.extend(rows);
        self
    }

    /// Um ramo mesmo sem filhos: abre e mostra [`TreeLabels::empty`].
    pub fn branch(mut self) -> Self {
        self.branch = true;
        self
    }

    /// `false`: a folha não tem caixa.
    pub fn selectable(mut self, selectable: bool) -> Self {
        self.selectable = selectable;
        self
    }
}

/// Os textos da própria árvore, para traduzir.
#[derive(Clone)]
pub struct TreeLabels {
    pub expand_all: SharedString,
    pub collapse_all: SharedString,
    pub select_all: SharedString,
    /// Dentro de um ramo sem filhos.
    pub empty: SharedString,
    /// Sem nenhuma linha.
    pub no_rows: SharedString,
    /// O nome do botão "⋯" da linha com este nome.
    pub actions: fn(&str) -> String,
}

impl Default for TreeLabels {
    fn default() -> Self {
        Self {
            expand_all: "Expand all".into(),
            collapse_all: "Collapse all".into(),
            select_all: "Select all".into(),
            empty: "Empty".into(),
            no_rows: "No rows".into(),
            actions: |name| format!("Actions for {name}"),
        }
    }
}

/// Uma linha à vista na lista achatada.
struct Flat {
    /// `None`: o aviso de um ramo vazio, que não recebe foco.
    row: Option<Shown>,
    level: usize,
    parent: Option<usize>,
}

struct Shown {
    key: SharedString,
    name: SharedString,
    icon: Option<IconName>,
    badge: Option<SharedString>,
    detail: Option<SharedString>,
    cells: Vec<SharedString>,
    menu: Option<BuildMenu>,
    branch: bool,
    open: bool,
    /// As folhas que a caixa vale (numa folha, ela mesma).
    leaves: Vec<SharedString>,
    check: CheckState,
    position: usize,
    siblings: usize,
}

fn leaves(row: &TreeRow, out: &mut Vec<SharedString>) {
    if row.children.is_empty() {
        if row.selectable && !row.branch {
            out.push(row.key.clone());
        }
    } else {
        for child in &row.children {
            leaves(child, out);
        }
    }
}

fn branches(rows: &[TreeRow], out: &mut Keys) {
    for row in rows {
        if row.branch || !row.children.is_empty() {
            out.insert(row.key.clone());
            branches(&row.children, out);
        }
    }
}

fn check_of(leaves: &[SharedString], selected: &Keys) -> CheckState {
    match leaves.iter().filter(|key| selected.contains(*key)).count() {
        0 => CheckState::Unchecked,
        on if on == leaves.len() => CheckState::Checked,
        _ => CheckState::Indeterminate,
    }
}

fn flatten(
    rows: &[TreeRow],
    level: usize,
    parent: Option<usize>,
    expanded: &Keys,
    selected: &Keys,
    out: &mut Vec<Flat>,
) {
    for (ix, row) in rows.iter().enumerate() {
        let branch = row.branch || !row.children.is_empty();
        let open = branch && expanded.contains(&row.key);
        let mut under = Vec::new();
        leaves(row, &mut under);
        let own = out.len();
        out.push(Flat {
            row: Some(Shown {
                key: row.key.clone(),
                name: row.name.clone(),
                icon: row.icon,
                badge: row.badge.clone(),
                detail: row.detail.clone(),
                cells: row.cells.clone(),
                menu: row.menu.clone(),
                branch,
                open,
                check: check_of(&under, selected),
                leaves: under,
                position: ix + 1,
                siblings: rows.len(),
            }),
            level,
            parent,
        });
        if open {
            if row.children.is_empty() {
                out.push(Flat {
                    row: None,
                    level: level + 1,
                    parent: Some(own),
                });
            }
            flatten(&row.children, level + 1, Some(own), expanded, selected, out);
        }
    }
}

struct State {
    focus: FocusHandle,
    scroll: UniformListScrollHandle,
    active: Option<SharedString>,
    expanded: Keys,
    selected: Keys,
    /// De onde o Shift estende, e a escolha de antes dele.
    anchor: Option<(SharedString, Keys)>,
    /// O que a última extensão escolheu: com o valor do app, outra escolha
    /// vinda dele solta a âncora.
    extended: Option<Keys>,
    rows: Rc<Vec<Flat>>,
    /// O lugar de cada chave em `rows`.
    places: HashMap<SharedString, usize>,
    controlled: (bool, bool),
    on_select: Option<SelectHandler>,
    on_expand: Option<ExpandHandler>,
}

impl State {
    fn at(&self, key: Option<&SharedString>) -> Option<usize> {
        self.places.get(key?).copied()
    }

    /// A linha em foco; sem ela (nunca houve, ou sumiu), a primeira.
    fn active(&self) -> Option<usize> {
        self.at(self.active.as_ref())
            .or_else(|| self.rows.iter().position(|flat| flat.row.is_some()))
    }

    fn row(&self, ix: usize) -> Option<&Shown> {
        self.rows.get(ix)?.row.as_ref()
    }

    fn go(&mut self, ix: usize, cx: &mut Context<Self>) {
        if let Some(key) = self.row(ix).map(|row| row.key.clone()) {
            self.active = Some(key);
            self.scroll.scroll_to_item(ix, ScrollStrategy::Nearest);
            cx.notify();
        }
    }

    /// A `by` linhas da ativa, sem dar a volta.
    fn beside(&self, by: isize) -> Option<usize> {
        let at = self.active()?;
        let on = |ix: &usize| self.rows[*ix].row.is_some();
        let steps = by.unsigned_abs();
        // Passando da ponta, fica na última linha achada.
        let found = match by < 0 {
            true => (0..at).rev().filter(on).take(steps).last(),
            false => (at + 1..self.rows.len()).filter(on).take(steps).last(),
        };
        Some(found.unwrap_or(at))
    }

    fn walk(&mut self, by: isize, cx: &mut Context<Self>) {
        self.anchor = None;
        if let Some(ix) = self.beside(by) {
            self.go(ix, cx);
        }
    }

    fn edge(&mut self, last: bool, cx: &mut Context<Self>) {
        self.anchor = None;
        let on = |ix: &usize| self.rows[*ix].row.is_some();
        let ix = match last {
            true => (0..self.rows.len()).rev().find(on),
            false => (0..self.rows.len()).find(on),
        };
        if let Some(ix) = ix {
            self.go(ix, cx);
        }
    }

    fn expand(&mut self, keys: Keys, window: &mut Window, cx: &mut Context<Self>) {
        if !self.controlled.0 {
            self.expanded = keys.clone();
        }
        cx.notify();
        if let Some(handler) = self.on_expand.clone() {
            window.defer(cx, move |window, cx| handler(&keys, window, cx));
        }
    }

    fn toggle_open(&mut self, ix: usize, window: &mut Window, cx: &mut Context<Self>) {
        let Some(row) = self.row(ix).filter(|row| row.branch) else {
            return;
        };
        let key = row.key.clone();
        let mut keys = self.expanded.clone();
        if !keys.remove(&key) {
            keys.insert(key);
        }
        self.expand(keys, window, cx);
    }

    /// →: abre, ou desce ao primeiro filho.
    fn go_in(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(ix) = self.active() else { return };
        match self.row(ix).map(|row| (row.branch, row.open)) {
            Some((true, false)) => self.toggle_open(ix, window, cx),
            Some((true, true)) if self.row(ix + 1).is_some() => self.walk(1, cx),
            _ => {}
        }
    }

    /// ←: fecha, ou sobe ao pai.
    fn go_out(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(ix) = self.active() else { return };
        if self.row(ix).is_some_and(|row| row.open) {
            self.toggle_open(ix, window, cx);
        } else if let Some(parent) = self.rows[ix].parent {
            self.anchor = None;
            self.go(parent, cx);
        }
    }

    /// Uma escolha nova; a âncora do Shift era da anterior.
    fn select(&mut self, keys: Keys, window: &mut Window, cx: &mut Context<Self>) {
        self.anchor = None;
        if keys == self.selected {
            return;
        }
        if !self.controlled.1 {
            self.selected = keys.clone();
        }
        cx.notify();
        if let Some(handler) = self.on_select.clone() {
            window.defer(cx, move |window, cx| handler(&keys, window, cx));
        }
    }

    /// Marca ou desmarca a linha; um ramo, tudo o que há nele.
    fn check(&mut self, ix: usize, window: &mut Window, cx: &mut Context<Self>) {
        let Some(row) = self.row(ix) else { return };
        let mut keys = self.selected.clone();
        let on = row.check != CheckState::Checked;
        for key in &row.leaves {
            if on {
                keys.insert(key.clone());
            } else {
                keys.remove(key);
            }
        }
        self.select(keys, window, cx);
    }

    /// Estende a escolha da âncora até `to`, somada à de antes do Shift. Um
    /// ramo fechado no caminho entra inteiro; de um aberto, só as folhas dele
    /// que estão no caminho.
    fn extend(&mut self, to: usize, window: &mut Window, cx: &mut Context<Self>) {
        // A âncora que sumiu da árvore não vale: recomeça da linha ativa.
        let anchor = self.anchor.take();
        let anchor = anchor.filter(|(key, _)| self.places.contains_key(key));
        let (key, before) = match anchor {
            Some(anchor) => anchor,
            None => match self.active().and_then(|ix| self.row(ix)) {
                Some(row) => (row.key.clone(), self.selected.clone()),
                None => return,
            },
        };
        let Some(at) = self.at(Some(&key)) else {
            return;
        };
        let mut keys = before.clone();
        for ix in at.min(to)..=at.max(to) {
            if let Some(row) = self.row(ix).filter(|row| !row.open) {
                keys.extend(row.leaves.iter().cloned());
            }
        }
        self.go(to, cx);
        self.extended = Some(keys.clone());
        self.select(keys, window, cx);
        self.anchor = Some((key, before));
    }

    fn all(&self, rows: &[SharedString]) -> Keys {
        rows.iter().cloned().collect()
    }
}

/// O menu aberto numa linha.
#[derive(Clone, Default)]
struct RowMenu {
    opener: MenuOpener,
    row: Rc<RefCell<Option<SharedString>>>,
    /// A área das linhas, para o menu do teclado.
    area: Rc<Cell<Bounds<Pixels>>>,
}

impl RowMenu {
    fn open(&self, key: SharedString, at: Point<Pixels>, window: &mut Window, cx: &mut App) {
        *self.row.borrow_mut() = Some(key);
        self.opener.open_at(at, window, cx);
    }
}

/// Uma árvore com colunas e escolha.
#[derive(IntoElement)]
pub struct TreeGrid {
    id: ElementId,
    columns: Vec<TreeColumn>,
    rows: Vec<TreeRow>,
    expanded: Option<Keys>,
    selected: Option<Keys>,
    default_expanded: Keys,
    row_height: f32,
    surface: Option<Hsla>,
    label: Option<SharedString>,
    labels: TreeLabels,
    on_select: Option<SelectHandler>,
    on_expand: Option<ExpandHandler>,
    on_open: Option<OpenHandler>,
}

impl TreeGrid {
    /// Ocupa a altura que o elemento em volta dá, e rola dentro dela.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            columns: Vec::new(),
            rows: Vec::new(),
            expanded: None,
            selected: None,
            default_expanded: Keys::new(),
            row_height: ROW,
            surface: None,
            label: None,
            labels: TreeLabels::default(),
            on_select: None,
            on_expand: None,
            on_open: None,
        }
    }

    /// A primeira é a do nome.
    pub fn column(mut self, column: TreeColumn) -> Self {
        self.columns.push(column);
        self
    }

    pub fn row(mut self, row: TreeRow) -> Self {
        self.rows.push(row);
        self
    }

    pub fn rows(mut self, rows: impl IntoIterator<Item = TreeRow>) -> Self {
        self.rows.extend(rows);
        self
    }

    /// Os ramos abertos, controlados pelo app. Sem isto, a árvore os guarda.
    pub fn expanded(mut self, keys: impl IntoIterator<Item = impl Into<SharedString>>) -> Self {
        self.expanded = Some(keys.into_iter().map(Into::into).collect());
        self
    }

    /// Os ramos que começam abertos, quando a árvore os guarda.
    pub fn default_expanded(
        mut self,
        keys: impl IntoIterator<Item = impl Into<SharedString>>,
    ) -> Self {
        self.default_expanded = keys.into_iter().map(Into::into).collect();
        self
    }

    /// As folhas escolhidas, controladas pelo app. Sem isto, a árvore as guarda.
    pub fn selected(mut self, keys: impl IntoIterator<Item = impl Into<SharedString>>) -> Self {
        self.selected = Some(keys.into_iter().map(Into::into).collect());
        self
    }

    /// A altura de cada linha (padrão 32).
    pub fn row_height(mut self, height: f32) -> Self {
        self.row_height = height;
        self
    }

    /// A cor por trás da árvore (padrão: `--background`).
    pub fn surface(mut self, color: Hsla) -> Self {
        self.surface = Some(color);
        self
    }

    /// O nome da árvore para o leitor de tela.
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn labels(mut self, labels: TreeLabels) -> Self {
        self.labels = labels;
        self
    }

    /// Todas as folhas escolhidas, a cada mudança.
    pub fn on_select(
        mut self,
        handler: impl Fn(&BTreeSet<SharedString>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_select = Some(Rc::new(handler));
        self
    }

    /// Todos os ramos abertos, a cada mudança.
    pub fn on_expand(
        mut self,
        handler: impl Fn(&BTreeSet<SharedString>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_expand = Some(Rc::new(handler));
        self
    }

    /// Enter ou duplo clique numa folha. Num ramo, os dois abrem e fecham.
    pub fn on_open(
        mut self,
        handler: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_open = Some(Rc::new(handler));
        self
    }
}

fn slot(content: Option<AnyElement>) -> Div {
    div()
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .w(px(SLOT))
        .h_full()
        .children(content)
}

/// O que cada linha precisa para se desenhar.
#[derive(Clone)]
struct Painter {
    id: ElementId,
    state: Entity<State>,
    columns: Rc<Vec<TreeColumn>>,
    menu: RowMenu,
    labels: TreeLabels,
    surface: Hsla,
    on_open: Option<OpenHandler>,
    height: f32,
    has_menu: bool,
}

impl Painter {
    fn row(&self, ix: usize, window: &Window, cx: &App) -> AnyElement {
        let theme = *cx.theme();
        let own = self.state.read(cx);
        let rows = own.rows.clone();
        let flat = &rows[ix];
        let indent = px(INSET + SLOT * (flat.level - 1) as f32);
        let line = div()
            .flex()
            .items_center()
            .w_full()
            .h(px(self.height))
            .pl(indent)
            .pr(px(INSET))
            .rounded(px(radius::MD))
            .text_size(px(TEXT_SIZE))
            .line_height(px(20.));
        let Some(row) = &flat.row else {
            return line
                .pl(indent + px(SLOT + 4.)) // gpui: onde começam os ícones do ramo
                .text_color(theme.muted_foreground)
                .child(self.labels.empty.clone())
                .into_any_element();
        };
        let active = own.active() == Some(ix);
        let ringed = active && own.focus.is_focused(window) && window.last_input_was_keyboard();
        let selected = row.check == CheckState::Checked && !row.leaves.is_empty();
        let menu_here =
            self.menu.opener.is_open(cx) && self.menu.row.borrow().as_ref() == Some(&row.key);

        // O nome inteiro da linha: é o que se ouve ao chegar nela.
        let mut spoken = vec![row.name.to_string()];
        spoken.extend(row.badge.iter().chain(&row.detail).map(|t| t.to_string()));
        for (column, cell) in self.columns.iter().skip(1).zip(&row.cells) {
            if !cell.is_empty() {
                spoken.push(format!("{} {cell}", column.title));
            }
        }

        let arrow = row.branch.then(|| {
            let toggle = self.state.clone();
            let icon = match row.open {
                true => IconName::ChevronDown,
                false => IconName::ChevronRight,
            };
            div()
                .id((self.id.clone(), format!("arrow-{}", row.key)))
                .flex()
                .items_center()
                .justify_center()
                .size_full()
                .on_click(move |_, window, cx| {
                    cx.stop_propagation();
                    toggle.update(cx, |state, cx| state.toggle_open(ix, window, cx));
                })
                .child(Icon::new(icon).size(16.).color(theme.muted_foreground))
                .into_any_element()
        });
        let mark = (!row.leaves.is_empty()).then(|| {
            let check = self.state.clone();
            div()
                .id((self.id.clone(), format!("check-{}", row.key)))
                .flex()
                .items_center()
                .justify_center()
                .size_full()
                .on_click(move |event, window, cx| {
                    cx.stop_propagation();
                    let extend = event.modifiers().shift;
                    check.update(cx, |state, cx| match extend {
                        true => state.extend(ix, window, cx),
                        false => {
                            state.go(ix, cx);
                            state.check(ix, window, cx)
                        }
                    });
                })
                .child(CheckboxMark::new(row.check, self.surface).element())
                .into_any_element()
        });
        let weight = match row.branch {
            true => FontWeight::MEDIUM,
            false => FontWeight::NORMAL,
        };
        let name = div()
            .id((self.id.clone(), format!("name-{}", row.key)))
            .role(Role::GridCell)
            .aria_label(row.name.clone())
            .aria_column_index(0)
            .flex()
            .flex_1()
            .min_w_0()
            .items_center()
            .gap(px(GAP))
            .pl(px(4.)) // gpui: a folga entre a caixa e o ícone
            .children(row.icon.map(|icon| {
                div()
                    .flex_none()
                    .child(Icon::new(icon).size(16.).color(theme.muted_foreground))
            }))
            .child(
                div()
                    .min_w_0()
                    .truncate()
                    .font_weight(weight)
                    .child(row.name.clone()),
            )
            .children(row.badge.clone().map(|badge| {
                div().flex_none().child(
                    Badge::new((self.id.clone(), format!("badge-{}", row.key)))
                        .variant(BadgeVariant::Secondary)
                        .size(BadgeSize::Sm)
                        .label(badge),
                )
            }))
            .children(row.detail.clone().map(|detail| {
                div()
                    .flex_shrink(1.)
                    .min_w_0()
                    .truncate()
                    .text_color(theme.muted_foreground)
                    .child(detail)
            }));
        let cells = self.columns.iter().enumerate().skip(1).map(|(at, column)| {
            let text = row.cells.get(at - 1).cloned().unwrap_or_default();
            div()
                .id((self.id.clone(), format!("cell-{at}-{}", row.key)))
                .role(Role::GridCell)
                .aria_label(text.clone())
                .aria_column_index(at)
                .flex_none()
                .w(px(column.width))
                .pl(px(GAP))
                .truncate()
                .text_color(theme.muted_foreground)
                .when(column.right, |this| {
                    this.text_right().font_features(tabular_nums())
                })
                .child(text)
        });
        let action = self.has_menu.then(|| {
            div()
                .flex()
                .flex_none()
                .justify_end()
                .w(px(ACTION))
                .children(row.menu.as_ref().map(|_| {
                    let (menu, key, own) = (self.menu.clone(), row.key.clone(), self.state.clone());
                    Button::new((self.id.clone(), format!("actions-{}", row.key)))
                        .variant(ButtonVariant::Ghost)
                        .size(ButtonSize::IconXs)
                        .icon(IconName::Ellipsis)
                        // O Tab é da lista; pelo teclado, a tecla Menu.
                        .mouse_only()
                        .accessibility_label((self.labels.actions)(&row.name))
                        .on_click(move |event, window, cx| {
                            cx.stop_propagation();
                            own.update(cx, |state, cx| state.go(ix, cx));
                            menu.open(key.clone(), event.position(), window, cx);
                        })
                }))
        });

        let (press, click, speak) = (self.state.clone(), self.state.clone(), self.state.clone());
        let on_open = self.on_open.clone();
        let (branch, key) = (row.branch, row.key.clone());
        let context = row.menu.as_ref().map(|_| {
            let (menu, key, own) = (self.menu.clone(), row.key.clone(), self.state.clone());
            move |event: &crate::kit::MouseDownEvent, window: &mut Window, cx: &mut App| {
                window.prevent_default();
                own.update(cx, |state, cx| {
                    window.focus(&state.focus.clone(), cx);
                    state.go(ix, cx);
                });
                menu.open(key.clone(), event.position, window, cx);
            }
        });
        let hover = row_tint(&theme, self.surface, true, selected);
        line.id((self.id.clone(), format!("row-{}", row.key)))
            .role(Role::Row)
            .aria_label(spoken.join(", "))
            .aria_level(flat.level)
            .aria_row_index(ix)
            .aria_position_in_set(row.position)
            .aria_size_of_set(row.siblings)
            .when(row.branch, |this| this.aria_expanded(row.open))
            .when(!row.leaves.is_empty(), |this| {
                this.aria_selected(selected).aria_toggled(match row.check {
                    CheckState::Unchecked => crate::kit::accesskit::Toggled::False,
                    CheckState::Checked => crate::kit::accesskit::Toggled::True,
                    CheckState::Indeterminate => crate::kit::accesskit::Toggled::Mixed,
                })
            })
            // O foco é da lista; quem o leitor de tela segue é esta linha.
            .when(active && own.focus.is_focused(window), |this| {
                this.aria_active_descendant()
            })
            .when_some(
                row_tint(&theme, self.surface, menu_here, selected),
                |this, color| this.bg(color),
            )
            .when_some(hover, |this, color| this.hover(move |row| row.bg(color)))
            .when(ringed, |this| focused_row(this, &theme))
            .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                window.prevent_default();
                press.update(cx, |state, cx| window.focus(&state.focus.clone(), cx));
            })
            .when_some(context, |this, open| {
                this.on_mouse_down(MouseButton::Right, open)
            })
            .on_click(move |event, window, cx| {
                let extend = event.modifiers().shift;
                let opens = event.click_count() == 2;
                click.update(cx, |state, cx| {
                    if extend {
                        return state.extend(ix, window, cx);
                    }
                    state.go(ix, cx);
                    match branch {
                        true => state.toggle_open(ix, window, cx),
                        false => state.check(ix, window, cx),
                    }
                });
                if let Some(on_open) = on_open.as_ref().filter(|_| opens && !branch) {
                    on_open(&key, window, cx);
                }
            })
            .on_a11y_action(AccessibleAction::Click, move |_, window, cx| {
                speak.update(cx, |state, cx| {
                    state.go(ix, cx);
                    state.check(ix, window, cx);
                });
            })
            .child(slot(arrow))
            .child(slot(mark))
            .child(name)
            .children(cells)
            .children(action)
            .into_any_element()
    }
}

impl RenderOnce for TreeGrid {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let id = self.id;
        let surface = self.surface.unwrap_or(theme.background);
        let first = self.default_expanded;
        let state = window.use_keyed_state((id.clone(), "tree-grid"), cx, move |_, cx| State {
            focus: cx.focus_handle(),
            scroll: UniformListScrollHandle::new(),
            active: None,
            expanded: first,
            selected: Keys::new(),
            anchor: None,
            extended: None,
            places: HashMap::new(),
            rows: Rc::default(),
            controlled: (false, false),
            on_select: None,
            on_expand: None,
        });
        let menu = window
            .use_keyed_state((id.clone(), "row-menu"), cx, |_, _| RowMenu::default())
            .read(cx)
            .clone();
        let mut every = Vec::new();
        for row in &self.rows {
            leaves(row, &mut every);
        }
        let mut nodes = Keys::new();
        branches(&self.rows, &mut nodes);
        state.update(cx, |state, _| {
            state.controlled = (self.expanded.is_some(), self.selected.is_some());
            if let Some(keys) = self.expanded {
                state.expanded = keys;
            }
            if let Some(keys) = self.selected {
                if keys != state.selected && Some(&keys) != state.extended.as_ref() {
                    state.anchor = None;
                }
                state.selected = keys;
            }
            let mut rows = Vec::new();
            flatten(
                &self.rows,
                1,
                None,
                &state.expanded,
                &state.selected,
                &mut rows,
            );
            state.places.clear();
            for (ix, flat) in rows.iter().enumerate() {
                if let Some(row) = &flat.row {
                    state.places.entry(row.key.clone()).or_insert(ix);
                }
            }
            state.rows = Rc::new(rows);
            state.on_select = self.on_select;
            state.on_expand = self.on_expand;
        });
        let own = state.read(cx);
        let (rows, focus, scroll) = (own.rows.clone(), own.focus.clone(), own.scroll.clone());
        let columns = Rc::new(self.columns);
        let has_menu = rows
            .iter()
            .any(|flat| flat.row.as_ref().is_some_and(|row| row.menu.is_some()));

        // Cabeçalho: cada controle em cima da coluna dele.
        let all_open = !nodes.is_empty() && nodes.iter().all(|key| own.expanded.contains(key));
        let checked = check_of(&every, &own.selected);
        let everything = own.all(&every);
        let (icon, label) = match all_open {
            true => (IconName::ListCollapse, self.labels.collapse_all.clone()),
            false => (IconName::ListTree, self.labels.expand_all.clone()),
        };
        let toggle = (!nodes.is_empty()).then(|| {
            let state = state.clone();
            let button = Button::new((id.clone(), "expand-all"))
                .variant(ButtonVariant::Ghost)
                .size(ButtonSize::IconXs)
                .icon(icon)
                .accessibility_label(label.clone())
                .on_click(move |_, window, cx| {
                    let keys = match all_open {
                        true => Keys::new(),
                        false => nodes.clone(),
                    };
                    state.update(cx, |state, cx| state.expand(keys, window, cx));
                });
            Tooltip::new((id.clone(), "expand-all-tip"), button)
                .content(label)
                .into_any_element()
        });
        let pick = (!every.is_empty()).then(|| {
            let (state, everything) = (state.clone(), everything.clone());
            Checkbox::new((id.clone(), "select-all"))
                .checked(checked == CheckState::Checked)
                .indeterminate(checked == CheckState::Indeterminate)
                .accessibility_label(self.labels.select_all.clone())
                .on_change(move |on, window, cx| {
                    let keys = match on {
                        true => everything.clone(),
                        false => Keys::new(),
                    };
                    state.update(cx, |state, cx| state.select(keys, window, cx));
                })
                .into_any_element()
        });
        let titles = columns.iter().enumerate().map(|(at, column)| {
            div()
                .id((id.clone(), format!("title-{at}")))
                .role(Role::ColumnHeader)
                .aria_label(column.title.clone())
                .aria_column_index(at)
                .map(|this| match at {
                    0 => this.flex_1().min_w_0().pl(px(4.)), // gpui: como no nome
                    _ => this.flex_none().w(px(column.width)).pl(px(GAP)),
                })
                .truncate()
                .when(column.right, |this| this.text_right())
                .child(column.title.clone())
        });
        let header = div()
            .id((id.clone(), "header"))
            .role(Role::Row)
            .flex()
            .flex_none()
            .items_center()
            .h(px(HEAD_HEIGHT))
            .px(px(ItemList::SIDE + INSET))
            .text_size(px(TEXT_SIZE))
            .line_height(px(20.))
            .font_weight(FontWeight::MEDIUM)
            .text_color(theme.muted_foreground)
            .child(slot(toggle))
            .child(slot(pick))
            .children(titles)
            .when(has_menu, |this| this.child(div().flex_none().w(px(ACTION))));

        let painter = Painter {
            id: id.clone(),
            state: state.clone(),
            columns: columns.clone(),
            menu: menu.clone(),
            labels: self.labels.clone(),
            surface,
            on_open: self.on_open.clone(),
            height: self.row_height,
            has_menu,
        };
        let height = ItemList::row_height(self.row_height);
        let page = {
            let area = f32::from(menu.area.get().size.height);
            ((area / height) as isize - 1).max(1)
        };
        let list: AnyElement = if rows.is_empty() {
            div()
                .px(px(ItemList::SIDE + INSET))
                .py(px(INSET))
                .text_size(px(TEXT_SIZE))
                .line_height(px(20.))
                .text_color(theme.muted_foreground)
                .child(self.labels.no_rows.clone())
                .into_any_element()
        } else {
            ItemList::uniform(
                (id.clone(), "rows"),
                rows.len(),
                self.row_height,
                move |range, window, cx| {
                    range
                        .map(|ix| painter.row(ix, window, cx))
                        .collect::<Vec<_>>()
                },
            )
            .track_scroll(&scroll)
            .surface(surface)
            // O teclado e o Tab são da árvore.
            .no_keys()
            .into_any_element()
        };

        // O menu da linha, montado só aberto.
        let empty = ContextMenu::new((id.clone(), "menu"), div()).opener(&menu.opener);
        let filled = match menu.opener.is_open(cx) {
            false => empty,
            true => {
                let key = menu.row.borrow().clone();
                let items = rows
                    .iter()
                    .filter_map(|flat| flat.row.as_ref())
                    .find(|row| Some(&row.key) == key.as_ref())
                    .and_then(|row| row.menu.clone());
                match items {
                    Some(items) => items().into_iter().fold(empty, ContextMenu::item),
                    None => {
                        // A linha sumiu com o menu aberto.
                        let opener = menu.opener.clone();
                        window.defer(cx, move |window, cx| opener.close(window, cx));
                        empty
                    }
                }
            }
        };

        let mut tree = div()
            .id(id.clone())
            .role(Role::TreeGrid)
            .when_some(self.label, |this, label| this.aria_label(label))
            .aria_row_count(rows.len())
            .aria_column_count(columns.len())
            .key_context(CONTEXT)
            .track_focus(&focus.tab_stop(true))
            .relative()
            .flex_1()
            .min_h_0()
            .flex()
            .flex_col();
        macro_rules! on {
            ($($action:ty => |$s:ident, $w:ident, $cx:ident| $body:expr),* $(,)?) => {
                $(tree = tree.on_action({
                    let state = state.clone();
                    move |_: &$action, $w, cx| state.update(cx, |$s, $cx| $body)
                });)*
            };
        }
        on!(
            TreeUp => |s, _window, cx| s.walk(-1, cx),
            TreeDown => |s, _window, cx| s.walk(1, cx),
            TreePageUp => |s, _window, cx| s.walk(-page, cx),
            TreePageDown => |s, _window, cx| s.walk(page, cx),
            TreeFirst => |s, _window, cx| s.edge(false, cx),
            TreeLast => |s, _window, cx| s.edge(true, cx),
            TreeIn => |s, window, cx| s.go_in(window, cx),
            TreeOut => |s, window, cx| s.go_out(window, cx),
            TreeCheck => |s, window, cx| if let Some(ix) = s.active() { s.check(ix, window, cx) },
            TreeCheckAll => |s, window, cx| s.select(everything.clone(), window, cx),
            TreeExtendUp => |s, window, cx| if let Some(ix) = s.beside(-1) { s.extend(ix, window, cx) },
            TreeExtendDown => |s, window, cx| if let Some(ix) = s.beside(1) { s.extend(ix, window, cx) },
        );
        let (enter, keyed) = (state.clone(), state.clone());
        let (on_open, opened) = (self.on_open, menu.clone());
        let area = menu.area.clone();
        let tree = tree
            .on_action(move |_: &TreeOpen, window, cx| {
                let own = enter.read(cx);
                let Some(ix) = own.active() else { return };
                let Some(row) = own.row(ix) else { return };
                if row.branch {
                    enter.update(cx, |state, cx| state.toggle_open(ix, window, cx));
                } else if let Some(on_open) = &on_open {
                    let key = row.key.clone();
                    on_open(&key, window, cx);
                } else {
                    cx.propagate();
                }
            })
            .on_action(move |_: &TreeMenu, window, cx| {
                let own = keyed.read(cx);
                let row = own
                    .active()
                    .and_then(|ix| Some((ix, own.row(ix).filter(|row| row.menu.is_some())?)));
                let Some((ix, row)) = row else {
                    return cx.propagate();
                };
                let key = row.key.clone();
                let area = opened.area.get();
                let offset = own.scroll.0.borrow().base_handle.offset().y;
                let middle = px(ItemList::PADDING - ItemList::GAP / 2. + (ix as f32 + 0.5) * height)
                    + offset;
                let at = point(
                    area.center().x,
                    area.top() + middle.max(px(0.)).min(area.size.height),
                );
                keyed.update(cx, |state, cx| state.go(ix, cx));
                opened.open(key, at, window, cx);
            })
            .child(list)
            .child(
                canvas(move |bounds, _, _| area.set(bounds), |_, _, _, _| {})
                    .absolute()
                    .top_0()
                    .left_0()
                    .size_full(),
            )
            .child(div().absolute().top_0().left_0().size_0().child(filled));
        div()
            .flex()
            .flex_col()
            .size_full()
            .min_h_0()
            .text_color(theme.foreground)
            .child(header)
            .child(tree)
    }
}
