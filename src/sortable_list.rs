//! Sortable List — **Não existe no coss ui** (extensão do coss-gpui): lista
//! que se reordena arrastando, com ou sem grupos. O item anda dentro do grupo
//! e entre grupos, e um grupo inteiro anda pelo título.
//!
//! | Parte | De onde vem |
//! |---|---|
//! | arrastar, teclado, rolagem na borda | [`crate::dnd`] (o comportamento do dnd kit) |
//! | lista que rola, margens e barra | [`crate::ItemList`] |
//! | título flutuante | a superfície do [`crate::Menu`] |
//! | linha | o que quem usa passar (um [`crate::Item`] `outline`) |
//! | menu do título | o [`ContextMenu`] |
//! | título do grupo | [`crate::SidebarGroupLabel`] (medidas e letra), [`crate::Badge`] |
//!
//! O id de um item não se repete na lista, nem o de um grupo entre os grupos.
//!
//! O [`SortableListState`] guarda a ordem. Só as linhas à vista são montadas,
//! e mover um item não refaz as outras: o custo de um quadro não depende do
//! tamanho da lista.
//!
//! ```ignore
//! let state = cx.new(|_| SortableListState::new([
//!     SortableGroup::new("system", "System").items(["elite", "articles"]),
//!     SortableGroup::new("mine", "Mine"),
//! ]));
//! SortableList::new("bases", &state, |row, _, cx| {
//!     Item::new("card").variant(ItemVariant::Outline)
//!         .media(ItemMedia::new(row.handle()))
//!         .content(ItemContent::new().title(name(row.id())))
//! })
//! .on_reorder(|change, _, cx| save(change))
//! ```

use std::rc::Rc;
use std::time::Duration;

use crate::badge::{Badge, BadgeVariant};
use crate::context_menu::ContextMenu;
use crate::dnd::{
    Activation, Dnd, DndArea, DndEvent, DndHandle, DndId, DndItem, DndRef, Feedback, Modifier,
    settles,
};
use crate::icon::{Icon, IconName};
use crate::item_list::ItemList;
use crate::kit::{
    AnyElement, App, Bounds, Context, Div, ElementId, Entity, FontWeight, InteractiveElement as _,
    IntoElement, ListAlignment, ListState, ParentElement as _, Pixels, RenderOnce, SharedString,
    StatefulInteractiveElement as _, Styled as _, Task, Transformation, Window, div,
    prelude::FluentBuilder as _, px, radians,
};
use crate::sidebar::SidebarGroupLabel;
use crate::theme::{ActiveTheme as _, radius, with_alpha};

/// Os tipos de quem se arrasta aqui.
const ITEM: &str = "sortable-item";
const GROUP: &str = "sortable-group";

/// O título de um grupo no arraste: um grupo e um item podem ter o mesmo id.
fn header_id(group: &DndId) -> DndId {
    (group.clone(), "header").into()
}

/// Quanto esperar sobre um grupo fechado até ele abrir.
const EXPAND_AFTER: Duration = Duration::from_millis(500);

/// Um grupo da lista.
#[derive(Clone, Debug)]
pub struct SortableGroup {
    id: DndId,
    title: SharedString,
    items: Vec<DndId>,
    collapsed: bool,
}

impl SortableGroup {
    pub fn new(id: impl Into<DndId>, title: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            items: Vec::new(),
            collapsed: false,
        }
    }

    pub fn items<I: Into<DndId>>(mut self, items: impl IntoIterator<Item = I>) -> Self {
        self.items = items.into_iter().map(Into::into).collect();
        self
    }

    pub fn collapsed(mut self, collapsed: bool) -> Self {
        self.collapsed = collapsed;
        self
    }

    pub fn id(&self) -> &DndId {
        &self.id
    }

    pub fn title(&self) -> &SharedString {
        &self.title
    }

    /// Os itens, na ordem.
    pub fn order(&self) -> &[DndId] {
        &self.items
    }

    pub fn is_collapsed(&self) -> bool {
        self.collapsed
    }
}

/// Uma linha da lista: o que ela é e o grupo dela. A posição no grupo sai da
/// posição na lista, e mover um item não reescreve as outras linhas.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Row {
    Header(u32),
    Item(u32),
    /// O lugar de soltar de um grupo vazio.
    Empty(u32),
}

impl Row {
    fn group(self) -> usize {
        match self {
            Self::Header(g) | Self::Item(g) | Self::Empty(g) => g as usize,
        }
    }
}

/// Um item ou um grupo mudou de lugar.
#[derive(Clone, Debug, PartialEq)]
pub enum SortableChange {
    /// Posições: (grupo, posição nele).
    Item {
        id: DndId,
        from: (DndId, usize),
        to: (DndId, usize),
    },
    Group {
        id: DndId,
        from: usize,
        to: usize,
    },
}

/// De onde o que está sendo arrastado saiu.
#[derive(Clone, Debug)]
enum Origin {
    Item(DndId, usize),
    Group(usize),
}

/// A ordem da lista e a rolagem dela.
pub struct SortableListState {
    dnd: Dnd,
    groups: Vec<SortableGroup>,
    /// A linha em que cada grupo começa.
    starts: Vec<usize>,
    rows: Vec<Row>,
    /// Uma lista só, sem títulos.
    flat: bool,
    list: ListState,
    origin: Option<Origin>,
    /// O grupo em que o item arrastado está agora.
    holder: Option<usize>,
    expanding: Option<Task<()>>,
}

impl SortableListState {
    /// Uma lista com grupos.
    pub fn new(groups: impl IntoIterator<Item = SortableGroup>) -> Self {
        Self::build(groups.into_iter().collect(), false)
    }

    /// Uma lista só, sem títulos.
    pub fn flat<I: Into<DndId>>(items: impl IntoIterator<Item = I>) -> Self {
        Self::build(vec![SortableGroup::new("items", "").items(items)], true)
    }

    fn build(groups: Vec<SortableGroup>, flat: bool) -> Self {
        let mut this = Self {
            dnd: Dnd::new(),
            groups,
            starts: Vec::new(),
            rows: Vec::new(),
            flat,
            list: ListState::new(0, ListAlignment::Top, px(200.)),
            origin: None,
            holder: None,
            expanding: None,
        };
        this.rebuild();
        this.list.reset(this.rows.len());
        this
    }

    /// Os grupos, na ordem de agora (durante um arraste, a que se vê).
    pub fn groups(&self) -> &[SortableGroup] {
        &self.groups
    }

    /// Os itens de uma lista sem grupos.
    pub fn items(&self) -> &[DndId] {
        self.groups.first().map_or(&[], |group| &group.items)
    }

    /// O arraste desta lista.
    pub fn dnd(&self) -> &Dnd {
        &self.dnd
    }

    pub fn list_state(&self) -> &ListState {
        &self.list
    }

    /// Troca tudo (os dados chegaram de novo), sem perder a rolagem. Um arraste
    /// em curso continua, contado a partir do lugar do item nos dados novos; se
    /// o item não está neles, acaba.
    pub fn set_groups(
        &mut self,
        groups: impl IntoIterator<Item = SortableGroup>,
        cx: &mut Context<Self>,
    ) {
        self.groups = groups.into_iter().collect();
        self.expanding = None;
        self.origin = None;
        self.holder = None;
        self.resplice();
        if let Some(source) = self.dnd.source() {
            self.track(&source);
            if self.origin.is_none() {
                self.dnd.abandon();
            }
            self.dnd.changed();
            self.dnd.retarget();
        }
        cx.notify();
    }

    /// Troca os itens de uma lista sem grupos.
    pub fn set_items<I: Into<DndId>>(
        &mut self,
        items: impl IntoIterator<Item = I>,
        cx: &mut Context<Self>,
    ) {
        let group = SortableGroup::new("items", "").items(items);
        self.set_groups([group], cx);
    }

    /// Abre ou fecha um grupo.
    pub fn set_collapsed(&mut self, group: &DndId, collapsed: bool, cx: &mut Context<Self>) {
        let Some(g) = self.groups.iter().position(|group_| group_.id == *group) else {
            return;
        };
        if self.groups[g].collapsed == collapsed {
            return;
        }
        // Só as linhas do grupo entram ou saem.
        let old = self.body(g);
        self.groups[g].collapsed = collapsed;
        self.rebuild();
        let new = self.body(g);
        self.list.splice(old, new.len());
        self.dnd.changed();
        cx.notify();
    }

    fn resplice(&mut self) {
        let (count, top) = (self.rows.len(), self.list.logical_scroll_top());
        self.rebuild();
        self.list.splice(0..count, self.rows.len());
        self.list.scroll_to(top);
    }

    fn rebuild(&mut self) {
        self.rows.clear();
        self.starts.clear();
        for (g, group) in self.groups.iter().enumerate() {
            self.starts.push(self.rows.len());
            let g = g as u32;
            if !self.flat {
                self.rows.push(Row::Header(g));
            }
            if group.collapsed {
                continue;
            }
            if group.items.is_empty() {
                if !self.flat {
                    self.rows.push(Row::Empty(g));
                }
            } else {
                let items = std::iter::repeat_n(Row::Item(g), group.items.len());
                self.rows.extend(items);
            }
        }
    }

    /// As linhas de um grupo, com o título.
    fn block(&self, group: usize) -> std::ops::Range<usize> {
        let end = self.starts.get(group + 1).copied();
        self.starts[group]..end.unwrap_or(self.rows.len())
    }

    /// As linhas de um grupo, sem o título.
    fn body(&self, group: usize) -> std::ops::Range<usize> {
        let block = self.block(group);
        block.start + usize::from(!self.flat)..block.end
    }

    fn group_index(&self, id: &DndId) -> Option<usize> {
        self.groups.iter().position(|group| group.id == *id)
    }

    /// Uma linha a menos em `at`; as seguintes sobem.
    fn remove_row(&mut self, at: usize) {
        self.rows.remove(at);
        self.list.splice(at..at + 1, 0);
        for start in &mut self.starts {
            *start -= usize::from(*start > at);
        }
    }

    /// Uma linha a mais em `at`, do grupo dela.
    fn insert_row(&mut self, at: usize, row: Row) {
        self.rows.insert(at, row);
        self.list.splice(at..at, 1);
        for start in &mut self.starts[row.group() + 1..] {
            *start += 1;
        }
    }

    /// Leva um item a outro lugar; só as linhas que mudaram são refeitas.
    fn move_item(&mut self, from: (usize, usize), to: (usize, usize)) -> bool {
        if from == to {
            return false;
        }
        if from.0 == to.0 {
            // As linhas do grupo são iguais: só a altura guardada muda.
            let group = &mut self.groups[from.0];
            let to = to.1.min(group.items.len() - 1);
            crate::dnd::array_move(&mut group.items, from.1, to);
            if !group.collapsed {
                let body = self.body(from.0).start;
                self.list.splice(body + from.1..body + from.1 + 1, 0);
                self.list.splice(body + to..body + to, 1);
            }
            self.holder = Some(from.0);
            return from.1 != to;
        }
        let item = self.groups[from.0].items.remove(from.1);
        if !self.groups[from.0].collapsed {
            let body = self.body(from.0).start;
            self.remove_row(body + from.1);
            if self.groups[from.0].items.is_empty() && !self.flat {
                self.insert_row(body, Row::Empty(from.0 as u32));
            }
        }
        let (group, index) = (to.0, to.1.min(self.groups[to.0].items.len()));
        if !self.groups[group].collapsed {
            let body = self.body(group).start;
            if self.groups[group].items.is_empty() && !self.flat {
                self.remove_row(body);
            }
            self.insert_row(body + index, Row::Item(group as u32));
        }
        self.groups[group].items.insert(index, item);
        self.holder = Some(group);
        true
    }

    fn move_group(&mut self, from: usize, to: usize) -> bool {
        if from == to {
            return false;
        }
        let block = self.block(from);
        let count = block.len();
        self.list.splice(block, 0);
        crate::dnd::array_move(&mut self.groups, from, to);
        self.rebuild();
        let at = self.starts[to];
        self.list.splice(at..at, count);
        true
    }

    /// (grupo, posição) do item na linha `row`.
    fn item_at(&self, row: usize) -> Option<(usize, usize)> {
        match self.rows.get(row)? {
            Row::Item(g) => {
                let g = *g as usize;
                Some((g, row - self.body(g).start))
            }
            _ => None,
        }
    }

    /// Onde um item está agora: (grupo, posição). A linha dele pode estar fora
    /// da tela.
    fn locate(&self, id: &DndId) -> Option<(usize, usize)> {
        // Quase sempre, a linha do último quadro ainda é a dele.
        let seen = self.dnd.reference(id).and_then(|item| item.index);
        if let Some((g, i)) = seen.and_then(|row| self.item_at(row))
            && self.groups[g].items.get(i) == Some(id)
        {
            return Some((g, i));
        }
        self.groups
            .iter()
            .enumerate()
            .find_map(|(g, group)| Some((g, group.items.iter().position(|item| item == id)?)))
    }

    /// A linha de um item; a do título, se o grupo está fechado.
    fn row_of(&self, (group, index): (usize, usize)) -> usize {
        if self.groups[group].collapsed {
            self.starts[group]
        } else {
            self.body(group).start + index
        }
    }

    /// Aonde um item do grupo `own`, na linha `from`, vai ao passar pela linha
    /// `over`.
    fn destination(&self, own: usize, from: usize, over: usize) -> Option<(usize, usize)> {
        match *self.rows.get(over)? {
            Row::Item(_) => {
                let to = self.item_at(over)?;
                // Descendo, fica depois do alvo; subindo, antes dele.
                let after = usize::from(to.0 != own && over > from);
                Some((to.0, to.1 + after))
            }
            Row::Empty(g) => Some((g as usize, 0)),
            Row::Header(g) => {
                let g = g as usize;
                if g == own {
                    // Por cima do próprio título: o fim do grupo de cima.
                    let above = g.checked_sub(1)?;
                    Some((above, self.groups[above].items.len()))
                } else {
                    Some((g, 0))
                }
            }
        }
    }

    fn over(&mut self, event: &DndEvent, cx: &mut Context<Self>) {
        self.expanding = None;
        let Some(over) = event.target.as_ref().and_then(|target| target.index) else {
            return;
        };
        let Some(target) = self.rows.get(over).copied() else {
            return;
        };
        let source = &event.source;
        let moved = if event.source.kind.as_deref() == Some(GROUP) {
            let Some(from) = self.dragged_group(source) else {
                return;
            };
            self.move_group(from, target.group())
        } else {
            let Some(at) = self.locate(&source.id) else {
                return;
            };
            let from = self.row_of(at);
            if from == over && !self.groups[at.0].collapsed {
                return;
            }
            let Some(to) = self.destination(at.0, from, over) else {
                return;
            };
            if self.groups[to.0].collapsed {
                // Um grupo fechado abre para quem esperar em cima dele.
                let id = self.groups[to.0].id.clone();
                let task = cx.spawn(async move |this, cx| {
                    cx.background_executor().timer(EXPAND_AFTER).await;
                    this.update(cx, |this, cx| {
                        this.set_collapsed(&id, false, cx);
                        this.dnd.retarget();
                    })
                    .ok();
                });
                self.expanding = Some(task);
                return;
            }
            self.move_item(at, to)
        };
        if moved {
            cx.notify();
        }
    }

    fn dragged_group(&self, source: &DndRef) -> Option<usize> {
        self.group_index(source.group.as_ref()?)
    }

    /// Guarda de onde o arraste sai.
    fn track(&mut self, source: &DndRef) {
        self.origin = if source.kind.as_deref() == Some(GROUP) {
            self.dragged_group(source).map(Origin::Group)
        } else {
            self.locate(&source.id)
                .map(|(g, i)| Origin::Item(self.groups[g].id.clone(), i))
        };
    }

    /// Acabou: devolve o que mudou, ou desfaz se a pessoa desistiu.
    fn finish(&mut self, event: &DndEvent, cx: &mut Context<Self>) -> Option<SortableChange> {
        self.expanding = None;
        self.holder = None;
        let id = event.source.id.clone();
        let change = match self.origin.take()? {
            Origin::Group(from) => {
                let id = event.source.group.clone()?;
                let to = self.group_index(&id)?;
                if event.canceled {
                    self.move_group(to, from);
                    None
                } else {
                    (from != to).then_some(SortableChange::Group { id, from, to })
                }
            }
            Origin::Item(group, index) => {
                let at = self.locate(&id)?;
                if event.canceled {
                    let home = self.group_index(&group)?;
                    self.move_item(at, (home, index));
                    self.holder = None;
                    None
                } else {
                    let to = (self.groups[at.0].id.clone(), at.1);
                    let from = (group, index);
                    (from != to).then_some(SortableChange::Item { id, from, to })
                }
            }
        };
        cx.notify();
        change
    }

    /// Se o arrastado já pode trocar de lugar com o alvo: só quando, no lugar
    /// novo, ele continuar sob o ponteiro.
    fn settles(&self, event: &DndEvent, target: &DndRef) -> bool {
        let Some(source) = self.dnd.reference(&event.source.id) else {
            return true;
        };
        let over = target.index.and_then(|row| self.rows.get(row)).copied();
        let Some(over) = over else {
            return true;
        };
        if event.source.kind.as_deref() == Some(GROUP) {
            let own = self.dragged_group(&event.source);
            let own = own.and_then(|group| self.block_bounds(group));
            let other = self.block_bounds(over.group());
            return match (own, other) {
                (Some(own), Some(other)) => settles(own, other, event.position),
                _ => true,
            };
        }
        // Subindo para fora do grupo: só na metade de cima do título, para
        // quem mira o título ficar neste grupo.
        let own = self.locate(&event.source.id).map(|(group, _)| group);
        if own.is_some_and(|own| over == Row::Header(own as u32)) {
            return event.position.y <= target.bounds.center().y;
        }
        settles(source.bounds, target.bounds, event.position)
    }

    /// A caixa das linhas de um grupo que estão montadas.
    fn block_bounds(&self, group: usize) -> Option<Bounds<Pixels>> {
        let view = self.list.viewport_bounds();
        let edge = |row: usize| self.list.bounds_for_item(row);
        let block = self.block(group);
        let first = edge(block.start);
        let last = edge(block.end.checked_sub(1)?);
        match (first, last) {
            (Some(first), Some(last)) => Some(first.union(&last)),
            // O começo ou o fim está fora da tela.
            (Some(first), None) => Some(Bounds::from_corners(first.origin, view.bottom_right())),
            (None, Some(last)) => Some(Bounds::from_corners(view.origin, last.bottom_right())),
            (None, None) => Some(view),
        }
    }
}

/// Uma linha, para quem a desenha.
#[derive(Clone)]
pub struct SortableRow {
    dnd: Dnd,
    id: DndId,
    group: DndId,
    index: usize,
    overlay: bool,
}

impl SortableRow {
    pub fn id(&self) -> &DndId {
        &self.id
    }

    pub fn group(&self) -> &DndId {
        &self.group
    }

    /// A posição no grupo.
    pub fn index(&self) -> usize {
        self.index
    }

    /// Se é o cartão flutuante.
    pub fn is_overlay(&self) -> bool {
        self.overlay
    }

    /// Os seis pontinhos que pegam a linha. Sem eles, a linha toda pega.
    pub fn handle(&self) -> DndHandle {
        self.dnd.handle(self.id.clone())
    }
}

type RenderItem = Rc<dyn Fn(&SortableRow, &mut Window, &mut App) -> AnyElement>;
type GroupMenu = Rc<dyn Fn(&DndId, ContextMenu) -> ContextMenu>;
type OnReorder = Rc<dyn Fn(&SortableChange, &mut Window, &mut App)>;

/// A lista.
#[derive(IntoElement)]
pub struct SortableList {
    id: ElementId,
    state: Entity<SortableListState>,
    render: RenderItem,
    on_reorder: Option<OnReorder>,
    group_menu: Option<GroupMenu>,
    gap: f32,
    empty: SharedString,
    modifiers: Vec<Modifier>,
    disabled: bool,
}

impl SortableList {
    /// Altura do título de um grupo.
    pub const HEADER: f32 = SidebarGroupLabel::HEIGHT;
    /// Altura do lugar de soltar de um grupo vazio.
    pub const EMPTY: f32 = 56.;
    /// Espaço entre as linhas.
    pub const GAP: f32 = 6.;

    /// `render` desenha uma linha, e também o cartão flutuante dela.
    pub fn new<E: IntoElement>(
        id: impl Into<ElementId>,
        state: &Entity<SortableListState>,
        render: impl Fn(&SortableRow, &mut Window, &mut App) -> E + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            state: state.clone(),
            render: Rc::new(move |row, window, cx| render(row, window, cx).into_any_element()),
            on_reorder: None,
            group_menu: None,
            gap: Self::GAP,
            empty: "Drop here".into(),
            modifiers: Vec::new(),
            disabled: false,
        }
    }

    /// Um item ou um grupo foi solto num lugar novo. Desistir não avisa.
    pub fn on_reorder(
        mut self,
        f: impl Fn(&SortableChange, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_reorder = Some(Rc::new(f));
        self
    }

    /// O menu do clique direito no título de um grupo, como o
    /// [`crate::Item::context_menu`]: `menu` recebe o id do grupo e o
    /// [`ContextMenu`] vazio, já em volta do título, e o devolve preenchido. Abre
    /// também pela tecla Menu e por Shift+F10, com o foco no título. O clique
    /// ainda abre e fecha o grupo, e o arraste ainda o move.
    pub fn group_menu(
        mut self,
        menu: impl Fn(&DndId, ContextMenu) -> ContextMenu + 'static,
    ) -> Self {
        self.group_menu = Some(Rc::new(menu));
        self
    }

    /// Espaço entre as linhas (o da [`ItemList`], 4 px, é o menor).
    pub fn gap(mut self, gap: f32) -> Self {
        self.gap = gap;
        self
    }

    /// O texto de um grupo vazio.
    pub fn empty_text(mut self, text: impl Into<SharedString>) -> Self {
        self.empty = text.into();
        self
    }

    /// Por onde o cartão flutuante pode andar (só na vertical, por exemplo).
    pub fn modifiers(mut self, modifiers: impl IntoIterator<Item = Modifier>) -> Self {
        self.modifiers = modifiers.into_iter().collect();
        self
    }

    /// Mostra a lista sem deixar arrastar.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

/// O que as linhas precisam para se desenhar.
#[derive(Clone)]
struct Rows {
    state: Entity<SortableListState>,
    render: RenderItem,
    group_menu: Option<GroupMenu>,
    gap: f32,
    empty: SharedString,
    disabled: bool,
}

/// O conteúdo do título de um grupo, o mesmo na lista e no cartão flutuante.
fn header_content(title: SharedString, count: usize, open: bool, cx: &App) -> Div {
    let theme = cx.theme();
    let turn = if open {
        0.
    } else {
        -std::f32::consts::FRAC_PI_2
    };
    div()
        .flex()
        .items_center()
        .gap(px(8.))
        .child(
            Icon::new(IconName::ChevronDown)
                .size(16.)
                .color(theme.muted_foreground)
                .with_transformation(Transformation::rotate(radians(turn))),
        )
        .child(
            div()
                .min_w_0()
                .truncate()
                .font_weight(FontWeight::MEDIUM)
                .text_size(px(12.))
                .line_height(px(16.))
                .text_color(theme.muted_foreground)
                .child(title),
        )
        .child(
            Badge::new("count")
                .variant(BadgeVariant::Secondary)
                .label(SharedString::from(count.to_string())),
        )
}

impl Rows {
    fn row(&self, ix: usize, window: &mut Window, cx: &mut App) -> AnyElement {
        let list = self.state.read(cx);
        let Some(row) = list.rows.get(ix).copied() else {
            return div().into_any_element();
        };
        let dnd = list.dnd.clone();
        let g = row.group();
        let group = &list.groups[g];
        let (block, flat) = (list.block(g), list.flat);
        // Um item de fora está neste grupo: ele fica marcado inteiro.
        let receiving = !flat
            && list.holder == Some(g)
            && matches!(&list.origin, Some(Origin::Item(home, _)) if *home != group.id);
        // O grupo anda inteiro: as linhas dele também ficam apagadas.
        let leaving = row != Row::Header(g as u32) && dnd.is_source(&header_id(&group.id));

        let base = |id: DndId| {
            let own = header_id(&group.id);
            dnd.sortable(id, group.id.clone(), ix)
                .w_full()
                .accept_with(move |source| source.kind.as_deref() == Some(ITEM) || source.id != own)
                .transition_idle(true)
        };
        let content = match row {
            Row::Header(_) => self
                .header(base(header_id(&group.id)), group, &dnd, cx)
                .into_any_element(),
            Row::Empty(_) => {
                let theme = cx.theme();
                base((group.id.clone(), "empty").into())
                    .drag_disabled(true)
                    .h(px(SortableList::EMPTY))
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded(px(radius::LG))
                    .border_1()
                    .border_dashed()
                    .border_color(with_alpha(theme.ring, 0.5))
                    .text_size(px(12.))
                    .line_height(px(16.))
                    .text_color(theme.muted_foreground)
                    .children(crate::probe::here(
                        || crate::probe::key(&group.id, "empty"),
                        "sortable-empty",
                        crate::probe::square(),
                        None,
                    ))
                    .child(self.empty.clone())
                    .into_any_element()
            }
            Row::Item(_) => {
                let index = ix - list.body(g).start;
                let id = group.items[index].clone();
                let data = SortableRow {
                    dnd: dnd.clone(),
                    id: id.clone(),
                    group: group.id.clone(),
                    index,
                    overlay: false,
                };
                let item = base(id.clone())
                    .kind(ITEM)
                    .drag_disabled(self.disabled)
                    .overlay({
                        let render = self.render.clone();
                        let data = SortableRow {
                            overlay: true,
                            ..data.clone()
                        };
                        move |window, cx| {
                            crate::style::lifted(radius::XL).child(render(&data, window, cx))
                        }
                    })
                    .children(crate::probe::here(
                        || crate::probe::key(&id, "row"),
                        "sortable-row",
                        crate::probe::square(),
                        Some(ix as f32),
                    ));
                item.child((self.render)(&data, window, cx))
                    .into_any_element()
            }
        };
        let theme = cx.theme();
        let (first, last) = (ix == block.start, ix + 1 == block.end);
        div()
            .relative()
            .w_full()
            .py(px((self.gap - ItemList::GAP).max(0.) / 2.))
            .when(receiving, |this| {
                // Um trecho por linha, emendado no da vizinha por cima do
                // espaço entre elas; fora do espaço da barra (4 px de folga).
                let seam = px(-ItemList::GAP / 2.);
                let line = with_alpha(theme.ring, 0.5);
                this.child(
                    div()
                        .absolute()
                        .left(px(-ItemList::GAP))
                        .right(px(-ItemList::GAP))
                        .top(if first { px(0.) } else { seam })
                        .bottom(seam)
                        .bg(with_alpha(theme.accent, 0.5))
                        .border_color(line)
                        .border_l_1()
                        .border_r_1()
                        .when(first, |this| this.border_t_1().rounded_t(px(radius::XL)))
                        .when(last, |this| this.border_b_1().rounded_b(px(radius::XL))),
                )
            })
            .child(
                div()
                    .relative()
                    .w_full()
                    .when(leaving, |this| this.opacity(0.5))
                    .child(content),
            )
            .into_any_element()
    }

    fn header(&self, item: DndItem, group: &SortableGroup, dnd: &Dnd, cx: &App) -> DndItem {
        let (title, count, open) = (group.title.clone(), group.items.len(), !group.collapsed);
        let (state, id) = (self.state.clone(), group.id.clone());
        let hover = SharedString::from("sortable-header");
        let toggle = crate::kit::base::Button::new("toggle")
            .aria_expanded(open)
            .aria_label(title.clone())
            .flex_1()
            .min_w_0()
            .h_full()
            .justify_start()
            .px(px(8.))
            .rounded(px(radius::LG))
            .on_click(move |_, _, cx| {
                state.update(cx, |state, cx| state.set_collapsed(&id, open, cx));
            })
            .child(header_content(title.clone(), count, open, cx))
            .children(crate::probe::here_interactive(
                || crate::probe::key(&group.id, "toggle"),
                "sortable-toggle",
                crate::probe::square(),
                Some(if open { 1. } else { 0. }),
            ));
        let toggle = crate::style::focus_visible_ring(toggle, cx.theme());
        let bar = div()
            .h(px(SortableList::HEADER))
            .flex()
            .items_center()
            .group(hover.clone())
            .child(toggle)
            .when(!self.disabled, |this| {
                this.child(
                    div()
                        .id("grip")
                        .opacity(0.)
                        .group_hover(hover, |style| style.opacity(1.))
                        .child(dnd.handle(header_id(&group.id))),
                )
            });
        let bar = match &self.group_menu {
            Some(menu) => div()
                .w_full()
                .child(menu(
                    &group.id,
                    ContextMenu::new(SharedString::from(format!("{}-menu", group.id)), bar),
                ))
                .into_any_element(),
            None => bar.into_any_element(),
        };
        item.kind(GROUP)
            .label(title.clone())
            .drag_disabled(self.disabled)
            .drag_anywhere(true)
            // Um clique demorado no título ainda abre e fecha o grupo.
            .activation([Activation::Distance {
                value: 5.,
                tolerance: None,
            }])
            .feedback(Feedback::Clone(0.5))
            .overlay(move |_, cx| {
                crate::style::menu_surface(cx.theme()).child(
                    header_content(title.clone(), count, open, cx)
                        .h(px(SortableList::HEADER))
                        .px(px(8.)),
                )
            })
            .child(bar)
    }
}

impl RenderOnce for SortableList {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        crate::style::watch(&self.state, window, cx);
        let (dnd, list) = {
            let state = self.state.read(cx);
            (state.dnd.clone(), state.list.clone())
        };
        let rows = Rows {
            state: self.state.clone(),
            render: self.render,
            group_menu: self.group_menu,
            gap: self.gap,
            empty: self.empty,
            disabled: self.disabled,
        };
        let on_reorder = self.on_reorder;
        let [start, over, end, settle] = std::array::from_fn(|_| self.state.clone());
        let id = self.id;
        DndArea::new(id.clone(), &dnd)
            .modifiers(self.modifiers)
            .on_start(move |event, _, cx| start.update(cx, |state, _| state.track(&event.source)))
            .on_over(move |event, _, cx| over.update(cx, |state, cx| state.over(event, cx)))
            .on_end(move |event, window, cx| {
                let change = end.update(cx, |state, cx| state.finish(event, cx));
                if let (Some(change), Some(on_reorder)) = (change, &on_reorder) {
                    on_reorder(&change, window, cx);
                }
            })
            .settle_when(move |event, target, cx| settle.read(cx).settles(event, target))
            .child(dnd.scroll_area(
                "scroll",
                &list,
                ItemList::variable(id, &list, move |ix, window, cx| rows.row(ix, window, cx)),
            ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn state() -> SortableListState {
        SortableListState::new([
            SortableGroup::new("a", "A").items(["1", "2", "3"]),
            SortableGroup::new("b", "B"),
            SortableGroup::new("c", "C").items(["4"]).collapsed(true),
        ])
    }

    /// As linhas mudadas aos poucos têm de ser as de uma lista montada do zero.
    fn check(state: &mut SortableListState) {
        let (rows, starts) = (state.rows.clone(), state.starts.clone());
        assert_eq!(state.list.item_count(), rows.len());
        state.rebuild();
        assert_eq!((rows, starts), (state.rows.clone(), state.starts.clone()));
    }

    #[test]
    fn moves_keep_the_rows_in_step() {
        let mut s = state();
        check(&mut s);
        for (from, to) in [
            ((0, 0), (0, 2)),
            ((0, 1), (1, 0)),
            ((1, 0), (0, 0)),
            ((0, 0), (2, 1)),
            ((0, 0), (1, 0)),
            ((0, 0), (1, 1)),
        ] {
            assert!(s.move_item(from, to), "{from:?} -> {to:?}");
            check(&mut s);
        }
        assert!(s.groups[0].items.is_empty());
        assert!(s.move_group(0, 2));
        check(&mut s);
        assert!(s.move_group(2, 0));
        check(&mut s);
    }

    #[test]
    fn a_header_leads_to_the_nearest_group() {
        let s = state();
        // 0 A, 1 2 3 itens, 4 B, 5 vazio, 6 C.
        assert_eq!(s.destination(0, 1, 3), Some((0, 2)));
        assert_eq!(s.destination(0, 3, 1), Some((0, 0)));
        assert_eq!(s.destination(0, 3, 4), Some((1, 0)));
        assert_eq!(s.destination(0, 3, 5), Some((1, 0)));
        assert_eq!(s.destination(0, 1, 0), None);
        assert_eq!(s.destination(0, 3, 6), Some((2, 0)));
    }
}
