//! Tree Grid — **Não existe no coss ui** (extensão do coss-gpui): uma árvore
//! com colunas alinhadas e caixas de seleção, pelo padrão Treegrid do WAI-ARIA
//! APG (discos e o que há em cada um, pastas e arquivos).
//!
//! | Parte | Componente portado |
//! |---|---|
//! | área que rola e barra | [`crate::ScrollArea`], com as margens da [`crate::ItemList`] |
//! | linha de 1 px entre ramos | [`crate::Separator`] |
//! | altura do cabeçalho, tom da linha com o ponteiro e escolhida, faixa do ramo | [`crate::table`] |
//! | caixa de três estados | [`crate::checkbox::CheckboxMark`]; a do cabeçalho é o [`Checkbox`] |
//! | marca de uma escolha só | a do [`crate::Radio`] |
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
//! Com [`TreeGrid::single`], uma folha por vez: os ramos não têm caixa, Espaço num ramo o
//! abre ou fecha, e Shift e Ctrl+A não estendem.
//!
//! Com muitas linhas, o app guarda um [`TreeGridState`] e dá as linhas só quando elas
//! mudam: as contas ficam em `model.rs`, e o que abre, fecha e fica preso no alto, em
//! `state.rs`. Num ramo que abre ou fecha só anima o que se vê.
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
use std::collections::BTreeSet;
use std::rc::Rc;

use crate::button::{Button, ButtonSize, ButtonVariant};
use crate::checkbox::{CheckState, Checkbox};
use crate::context_menu::ContextMenu;
#[allow(unused_imports)] // só sem o recurso `gpui-anjos`
use crate::engine::prelude::*;
use crate::icon::IconName;
use crate::item_list::ItemList;
use crate::kit::{
    AnyElement, App, Bounds, Div, ElementId, Entity, FontWeight, Hsla, InteractiveElement as _,
    IntoElement, KeyBinding, ParentElement as _, Pixels, Point, RenderOnce, Role, SharedString,
    StatefulInteractiveElement as _, Styled as _, Window, canvas, div, point,
    prelude::FluentBuilder as _, px,
};
use crate::menu::{MenuItem, MenuOpener};
use crate::scroll_area::{GUTTER, ScrollArea};
use crate::separator::Separator;
use crate::table::{HEAD_HEIGHT, TEXT_SIZE};
use crate::theme::ActiveTheme;
use crate::tooltip::Tooltip;

mod body;
mod model;
mod row;
mod state;

use body::Body;
use model::{Metrics, keys};
use row::Painter;
pub use state::{TreeGridEvent, TreeGridState};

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
    /// repetir na árvore. Das linhas com a mesma chave só a primeira aparece
    /// ([`TreeGridState::repeated_keys`]).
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
    state: Option<Entity<TreeGridState>>,
    expanded: Option<Keys>,
    selected: Option<Keys>,
    default_expanded: Keys,
    row_height: f32,
    surface: Option<Hsla>,
    label: Option<SharedString>,
    labels: TreeLabels,
    bands: bool,
    sticky: bool,
    info: bool,
    single: bool,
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
            state: None,
            expanded: None,
            selected: None,
            default_expanded: Keys::new(),
            row_height: ROW,
            surface: None,
            label: None,
            labels: TreeLabels::default(),
            bands: false,
            sticky: false,
            info: false,
            single: false,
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

    /// As linhas, o que está aberto e a escolha ficam neste estado, que o app guarda. É
    /// o jeito de ter muitas linhas: elas são dadas uma vez
    /// ([`TreeGridState::set_rows`]), e não a cada quadro. [`Self::rows`],
    /// [`Self::expanded`], [`Self::default_expanded`] e [`Self::selected`] não valem
    /// aqui.
    pub fn state(mut self, state: &Entity<TreeGridState>) -> Self {
        self.state = Some(state.clone());
        self
    }

    /// Os ramos abertos, controlados pelo app. Sem isto, a árvore os guarda.
    pub fn expanded(mut self, keys: impl IntoIterator<Item = impl Into<SharedString>>) -> Self {
        self.expanded = Some(self::keys(keys));
        self
    }

    /// Os ramos que começam abertos, quando a árvore os guarda.
    pub fn default_expanded(
        mut self,
        keys: impl IntoIterator<Item = impl Into<SharedString>>,
    ) -> Self {
        self.default_expanded = self::keys(keys);
        self
    }

    /// As folhas escolhidas, controladas pelo app. Sem isto, a árvore as guarda.
    pub fn selected(mut self, keys: impl IntoIterator<Item = impl Into<SharedString>>) -> Self {
        self.selected = Some(self::keys(keys));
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

    /// Os ramos são faixas de borda a borda, com 1 px entre os de fora, e as folhas
    /// também vão até a borda, sem espaço entre as linhas. As colunas continuam fora do
    /// caminho da barra de rolagem.
    pub fn branch_bands(mut self, bands: bool) -> Self {
        self.bands = bands;
        self
    }

    /// A linha do ramo fica presa no alto enquanto o que há nele rola.
    pub fn sticky_branches(mut self, sticky: bool) -> Self {
        self.sticky = sticky;
        self
    }

    /// As linhas escolhidas na cor `--info`: mais forte num ramo todo escolhido.
    pub fn info_selection(mut self, info: bool) -> Self {
        self.info = info;
        self
    }

    /// Uma folha escolhida por vez, com a marca do [`crate::Radio`] no lugar da caixa:
    /// clicar numa, ou Espaço nela, solta a de antes, e a escolhida não se solta. Os ramos
    /// só abrem e fecham, e o cabeçalho não tem "selecionar tudo". Shift e Ctrl+A não
    /// estendem a escolha. De uma escolha com várias, dada pelo app, fica a primeira.
    pub fn single(mut self, single: bool) -> Self {
        self.single = single;
        self
    }

    /// Todas as folhas escolhidas, a cada mudança. Com um [`TreeGridState`] de muitas
    /// linhas, prefira o [`TreeGridEvent`]: aqui a lista é montada a cada vez.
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

/// Os lados de uma linha: por fora do destaque, e do destaque até o que há nela.
#[derive(Clone, Copy)]
struct Sides {
    out: f32,
    left: f32,
    right: f32,
}

impl Sides {
    fn new(bands: bool) -> Self {
        match bands {
            // Com o lugar da seta, o ícone dela fica a 16 px da borda (`ps-3`).
            true => Self {
                out: 0.,
                left: 10., // gpui: 16 menos a folga de 6 da seta
                right: 16. + GUTTER,
            },
            false => Self {
                out: ItemList::SIDE,
                left: INSET,
                right: INSET,
            },
        }
    }
}

impl RenderOnce for TreeGrid {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let id = self.id;
        let surface = self.surface.unwrap_or(theme.background);
        let external = self.state.is_some();
        let state = match self.state {
            Some(state) => {
                crate::style::watch(&state, window, cx);
                state
            }
            None => window.use_keyed_state((id.clone(), "tree-grid"), cx, |_, cx| {
                TreeGridState::new(cx)
            }),
        };
        let menu = window
            .use_keyed_state((id.clone(), "row-menu"), cx, |_, _| RowMenu::default())
            .read(cx)
            .clone();
        let metrics = Metrics {
            slot: f64::from(match self.bands {
                true => self.row_height,
                false => ItemList::row_height(self.row_height),
            }),
            separator: if self.bands { 1. } else { 0. },
            padding: match self.bands {
                true => 0.,
                false => f64::from(ItemList::PADDING - ItemList::GAP / 2.),
            },
        };
        let first = window.use_keyed_state((id.clone(), "first"), cx, |_, _| Cell::new(true));
        let first = first.read(cx).replace(false);
        let (rows, expanded, selected) = (self.rows, self.expanded, self.selected);
        let default_expanded = self.default_expanded;
        state.update(cx, |state, cx| {
            state.on_select = self.on_select;
            state.on_expand = self.on_expand;
            state.sticky = self.sticky;
            state.single = self.single;
            state.controlled = match external {
                true => (false, false),
                false => (expanded.is_some(), selected.is_some()),
            };
            if !external {
                state.load(rows);
                if let Some(keys) = expanded.or(first.then_some(default_expanded)) {
                    state.open_only(keys, window, cx);
                }
                if let Some(keys) = selected {
                    state.choose_only(keys);
                }
            }
            if self.single {
                state.model.keep_one();
            }
            state.measure(metrics);
        });
        let own = state.read(cx);
        let (focus, scroll) = (own.focus.clone(), own.scroll.clone());
        let columns = Rc::new(self.columns);
        let (has_menu, branches) = (own.model.has_menu, own.model.branches);
        let (on, leaves) = own.model.count();
        let (all_open, lines) = (own.model.all_open(), own.model.lines.len());
        let checked = model::check(on, leaves);

        // Cabeçalho: cada controle em cima da coluna dele.
        let (icon, label) = match all_open {
            true => (IconName::ListCollapse, self.labels.collapse_all.clone()),
            false => (IconName::ListTree, self.labels.expand_all.clone()),
        };
        let toggle = (branches > 0).then(|| {
            let state = state.clone();
            let button = Button::new((id.clone(), "expand-all"))
                .variant(ButtonVariant::Ghost)
                .size(ButtonSize::IconXs)
                .icon(icon)
                .accessibility_label(label.clone())
                .on_click(move |_, window, cx| {
                    state.update(cx, |state, cx| state.open_all(!all_open, window, cx));
                });
            Tooltip::new((id.clone(), "expand-all-tip"), button)
                .content(label)
                .into_any_element()
        });
        let pick = (leaves > 0 && !self.single).then(|| {
            let state = state.clone();
            Checkbox::new((id.clone(), "select-all"))
                .checked(checked == CheckState::Checked)
                .indeterminate(checked == CheckState::Indeterminate)
                .accessibility_label(self.labels.select_all.clone())
                .on_change(move |on, window, cx| {
                    state.update(cx, |state, cx| state.check_all(on, external, window, cx));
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
        let sides = Sides::new(self.bands);
        let header = div()
            .id((id.clone(), "header"))
            .role(Role::Row)
            .flex()
            .flex_none()
            .items_center()
            .h(px(HEAD_HEIGHT))
            .pl(px(sides.out + sides.left))
            .pr(px(sides.out + sides.right))
            .text_size(px(TEXT_SIZE))
            .line_height(px(20.))
            .font_weight(FontWeight::MEDIUM)
            .text_color(theme.muted_foreground)
            .child(slot(toggle))
            .when(!self.single, |this| this.child(slot(pick)))
            .children(titles)
            .when(has_menu, |this| this.child(div().flex_none().w(px(ACTION))));

        let list: AnyElement = if lines == 0 {
            div()
                .pl(px(sides.out + sides.left))
                .pr(px(sides.out + sides.right))
                .py(px(INSET))
                .text_size(px(TEXT_SIZE))
                .line_height(px(20.))
                .text_color(theme.muted_foreground)
                .child(self.labels.no_rows.clone())
                .into_any_element()
        } else {
            let body = Body {
                painter: Painter {
                    id: id.clone(),
                    state: state.clone(),
                    columns: columns.clone(),
                    menu: menu.clone(),
                    labels: self.labels,
                    surface,
                    on_open: self.on_open.clone(),
                    height: self.row_height,
                    sides,
                    bands: self.bands,
                    info: self.info,
                },
            };
            ScrollArea::new((id.clone(), "rows"))
                .list(true)
                .surface(surface)
                .rows(&scroll, body)
                .into_any_element()
        };

        // O menu da linha, montado só aberto.
        let empty = ContextMenu::new((id.clone(), "menu"), div()).opener(&menu.opener);
        let filled = match menu.opener.is_open(cx) {
            false => empty,
            true => {
                let key = menu.row.borrow().clone();
                let model = &state.read(cx).model;
                let node = key.and_then(|key| model.node(&key));
                let items = node.and_then(|node| model.at(node).row.menu.clone());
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
            .aria_row_count(lines)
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
            TreePageUp => |s, _window, cx| s.walk(-s.page(), cx),
            TreePageDown => |s, _window, cx| s.walk(s.page(), cx),
            TreeFirst => |s, _window, cx| s.edge(false, cx),
            TreeLast => |s, _window, cx| s.edge(true, cx),
            TreeIn => |s, window, cx| s.go_in(window, cx),
            TreeOut => |s, window, cx| s.go_out(window, cx),
            TreeCheck => |s, window, cx| if let Some(node) = s.active_node() { s.check(node, window, cx) },
            TreeCheckAll => |s, window, cx| s.check_all(true, external, window, cx),
            TreeExtendUp => |s, window, cx| s.extend_by(-1, window, cx),
            TreeExtendDown => |s, window, cx| s.extend_by(1, window, cx),
        );
        let (enter, keyed) = (state.clone(), state.clone());
        let (on_open, opened) = (self.on_open, menu.clone());
        let area = menu.area.clone();
        let tree = tree
            .on_action(move |_: &TreeOpen, window, cx| {
                let own = enter.read(cx);
                let Some(node) = own.active_node() else {
                    return;
                };
                let row = &own.model.at(node).row;
                if row.branch {
                    enter.update(cx, |state, cx| state.toggle_open(node, window, cx));
                } else if let Some(on_open) = &on_open {
                    let key = row.key.clone();
                    on_open(&key, window, cx);
                } else {
                    cx.propagate();
                }
            })
            .on_action(move |_: &TreeMenu, window, cx| {
                let own = keyed.read(cx);
                let node = own
                    .active_node()
                    .filter(|node| own.model.at(*node).row.menu.is_some());
                let Some(node) = node else {
                    return cx.propagate();
                };
                let key = own.model.at(node).row.key.clone();
                let area = opened.area.get();
                let now = window.frame_time(cx);
                let (parts, _) = own.parts(now);
                let top = own.screen_top(node, &parts).unwrap_or_default();
                let middle = px((top + metrics.slot / 2.) as f32);
                let at = point(
                    area.center().x,
                    area.top() + middle.max(px(0.)).min(area.size.height),
                );
                keyed.update(cx, |state, cx| state.go(node, cx));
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
            .when(self.bands, |this| this.child(Separator::horizontal()))
            .child(tree)
    }
}
