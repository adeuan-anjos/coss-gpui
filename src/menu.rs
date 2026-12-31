//! Menu — `apps/ui/registry/default/ui/menu.tsx` do coss ui. Também as peças do
//! `apps/ui/registry/default/ui/context-menu.tsx`, que tem as mesmas classes
//! (o `ContextMenu` em `context_menu.rs` só muda o gatilho).
//!
//! Lista de ações que abre ao clicar no gatilho. Abrir, fechar, Escape, clique
//! fora e a devolução do foco vêm do `Popover` do `gpui-base`; a navegação do
//! Base UI fica aqui: setas para cima e para baixo, Home e End passam pelos
//! itens habilitados, Enter ou Espaço ativam, o ponteiro destaca o item sob
//! ele e a seta para a direita abre um submenu.
//!
//! ```ignore
//! Menu::new("file", Button::new("more").size(ButtonSize::Icon).icon(IconName::Ellipsis))
//!     .align(Align::End)
//!     .item(MenuItem::new("Edit").icon(IconName::SquarePen).on_click(|_, _| {}))
//!     .separator()
//!     .item(MenuItem::new("Delete").destructive());
//! ```

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;

use crate::base_popup::{NestedPopup, Popover as BasePopover};
use crate::icon::{Icon, IconName};
use crate::kit::{
    AnyElement, App, Bounds, Context, DispatchPhase, ElementId, Entity, FocusHandle, FontWeight,
    Hsla, InteractiveElement, IntoElement, KeyBinding, MouseButton, MouseUpEvent, ParentElement,
    Pixels, Point, RenderOnce, Role, ScrollHandle, SharedString, StatefulInteractiveElement as _,
    Styled, Task, WeakEntity, Window,
    base::{PopoverState, TestSupportExt as _},
    canvas, div,
    prelude::FluentBuilder as _,
    px,
};
use crate::popup::{Align, Side, SidePopup, anchor};
use crate::scroll_area::ScrollArea;
use crate::style::{popup_surface, shadow_lg};
use crate::theme::{ActiveTheme, Theme, radius, with_alpha};

const CONTEXT: &str = "CossMenu";
/// O gatilho com o foco (as setas abrem o menu).
const TRIGGER_CONTEXT: &str = "CossMenuTrigger";
/// O gatilho do `ContextMenu` (clique direito): Enter e Espaço não abrem.
pub(crate) const CONTEXT_TRIGGER_CONTEXT: &str = "CossContextMenuTrigger";
/// Atraso para abrir um submenu pelo hover (`delay` do `SubmenuTrigger`).
const SUBMENU_DELAY: std::time::Duration = std::time::Duration::from_millis(100);

crate::kit::actions!(
    coss_menu,
    [
        /// Destaca o item habilitado anterior.
        SelectPrevious,
        /// Destaca o próximo item habilitado.
        SelectNext,
        /// Destaca o primeiro item.
        SelectFirst,
        /// Destaca o último item.
        SelectLast,
        /// Ativa o item destacado.
        Activate,
        /// Abre o submenu do item destacado.
        OpenSubmenu,
        /// Fecha o submenu aberto.
        CloseSubmenu,
        /// Escape: fecha o submenu mais profundo; sem submenu, o menu.
        Dismiss,
        /// Seta para baixo no gatilho: abre com o primeiro item destacado.
        OpenFirst,
        /// Seta para cima no gatilho: abre com o último item destacado.
        OpenLast,
        /// Tecla Menu ou Shift+F10 com o foco dentro do gatilho de um
        /// `ContextMenu`: abre com o primeiro item destacado.
        OpenContext
    ]
);

/// Atalhos do menu. Chamado por [`crate::init`].
pub(crate) fn init(cx: &mut App) {
    cx.bind_keys([
        KeyBinding::new("up", SelectPrevious, Some(CONTEXT)),
        KeyBinding::new("down", SelectNext, Some(CONTEXT)),
        KeyBinding::new("home", SelectFirst, Some(CONTEXT)),
        KeyBinding::new("end", SelectLast, Some(CONTEXT)),
        KeyBinding::new("enter", Activate, Some(CONTEXT)),
        KeyBinding::new("space", Activate, Some(CONTEXT)),
        KeyBinding::new("right", OpenSubmenu, Some(CONTEXT)),
        KeyBinding::new("left", CloseSubmenu, Some(CONTEXT)),
        // Com um submenu aberto, Esc fecha só o mais profundo, onde estiver o
        // foco (`closeParentOnEsc` falso no Base UI); sem submenu, segue para
        // o `Cancel` do popover, que fecha o menu.
        KeyBinding::new("escape", Dismiss, Some(CONTEXT)),
        KeyBinding::new("down", OpenFirst, Some(TRIGGER_CONTEXT)),
        KeyBinding::new("up", OpenLast, Some(TRIGGER_CONTEXT)),
        // O gatilho do `ContextMenu` do Base UI só abre pelo clique direito:
        // Enter e Espaço com o foco dentro dele seguem para o filho focado
        // (uma foto, um botão) e não chegam ao `Confirm` do popover base.
        KeyBinding::new("enter", crate::kit::NoAction, Some(CONTEXT_TRIGGER_CONTEXT)),
        KeyBinding::new("space", crate::kit::NoAction, Some(CONTEXT_TRIGGER_CONTEXT)),
        KeyBinding::new("menu", OpenContext, Some(CONTEXT_TRIGGER_CONTEXT)),
        KeyBinding::new("shift-f10", OpenContext, Some(CONTEXT_TRIGGER_CONTEXT)),
    ]);
}

/// A largura em que a descrição de um item quebra.
const DESCRIPTION_WIDTH: f32 = 280.;
/// `data-disabled:opacity-64`.
const DISABLED_OPACITY: f32 = 0.64;
/// `[&>svg:not([class*='opacity-'])]:opacity-80`.
const ICON_OPACITY: f32 = 0.8;

type Handler = Rc<dyn Fn(&mut Window, &mut App)>;
type CheckedHandler = Rc<dyn Fn(bool, &mut Window, &mut App)>;
type ValueHandler = Rc<dyn Fn(&SharedString, &mut Window, &mut App)>;

// ------------------------------------------------------------------ itens

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MenuItemVariant {
    #[default]
    Default,
    Destructive,
}

/// MenuItem (e MenuLinkItem, com [`MenuItem::href`]).
pub struct MenuItem {
    label: SharedString,
    icon: Option<IconName>,
    shortcut: Option<SharedString>,
    detail: Option<SharedString>,
    description: Option<SharedString>,
    variant: MenuItemVariant,
    inset: bool,
    disabled: bool,
    close_on_click: bool,
    href: Option<SharedString>,
    on_click: Option<Handler>,
}

impl MenuItem {
    pub fn new(label: impl Into<SharedString>) -> Self {
        Self {
            label: label.into(),
            icon: None,
            shortcut: None,
            detail: None,
            description: None,
            variant: MenuItemVariant::Default,
            inset: false,
            disabled: false,
            close_on_click: true,
            href: None,
            on_click: None,
        }
    }

    /// Ícone de 16 px antes do texto.
    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Atalho à direita (MenuShortcut).
    pub fn shortcut(mut self, shortcut: impl Into<SharedString>) -> Self {
        self.shortcut = Some(shortcut.into());
        self
    }

    /// Um texto de apoio à direita que não é um atalho: o espaço livre de um disco, o
    /// motivo de o item estar desabilitado. Extensão do coss-gpui. O leitor de tela o
    /// ouve depois do nome.
    pub fn detail(mut self, detail: impl Into<SharedString>) -> Self {
        self.detail = Some(detail.into());
        self
    }

    /// Uma segunda linha, menor e apagada, que explica o item. Extensão do
    /// coss-gpui. Quebra em 280 px; o leitor de tela a ouve depois do nome.
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    pub fn variant(mut self, variant: MenuItemVariant) -> Self {
        self.variant = variant;
        self
    }

    pub fn destructive(mut self) -> Self {
        self.variant = MenuItemVariant::Destructive;
        self
    }

    /// Recuo de 32 px para alinhar com itens que têm ícone ou marca.
    pub fn inset(mut self) -> Self {
        self.inset = true;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Fechar o menu ao ativar (padrão: sim).
    pub fn close_on_click(mut self, close: bool) -> Self {
        self.close_on_click = close;
        self
    }

    /// Item de link (MenuLinkItem): ativar abre o endereço.
    pub fn href(mut self, href: impl Into<SharedString>) -> Self {
        self.href = Some(href.into());
        self
    }

    pub fn on_click(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MenuCheckboxVariant {
    /// Marca de seleção à esquerda.
    #[default]
    Default,
    /// Interruptor à direita.
    Switch,
}

/// MenuCheckboxItem: marca ligada/desligada. Sem [`MenuCheckboxItem::checked`],
/// o item guarda o próprio estado (começando em `default_checked`).
pub struct MenuCheckboxItem {
    label: SharedString,
    icon: Option<IconName>,
    description: Option<SharedString>,
    checked: Option<bool>,
    default_checked: bool,
    variant: MenuCheckboxVariant,
    disabled: bool,
    close_on_click: bool,
    on_change: Option<CheckedHandler>,
}

impl MenuCheckboxItem {
    pub fn new(label: impl Into<SharedString>) -> Self {
        Self {
            label: label.into(),
            icon: None,
            description: None,
            checked: None,
            default_checked: false,
            variant: MenuCheckboxVariant::Default,
            disabled: false,
            close_on_click: false,
            on_change: None,
        }
    }

    /// Ícone de 16 px antes do texto. Extensão do coss-gpui.
    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Uma segunda linha, menor e apagada, que explica o item. Extensão do
    /// coss-gpui. Quebra em 280 px; o leitor de tela a ouve depois do nome.
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Estado controlado pela aplicação.
    pub fn checked(mut self, checked: bool) -> Self {
        self.checked = Some(checked);
        self
    }

    /// Estado inicial quando o item guarda o próprio estado.
    pub fn default_checked(mut self, checked: bool) -> Self {
        self.default_checked = checked;
        self
    }

    pub fn variant(mut self, variant: MenuCheckboxVariant) -> Self {
        self.variant = variant;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Fechar o menu ao marcar (padrão: não, como no Base UI).
    pub fn close_on_click(mut self, close: bool) -> Self {
        self.close_on_click = close;
        self
    }

    /// Recebe o novo estado.
    pub fn on_change(mut self, handler: impl Fn(bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }
}

/// Uma opção de [`MenuRadioGroup`].
pub struct MenuRadioItem {
    value: SharedString,
    label: SharedString,
    icon: Option<IconName>,
    description: Option<SharedString>,
    swatch: Option<Hsla>,
    disabled: bool,
}

impl MenuRadioItem {
    pub fn new(value: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            value: value.into(),
            label: label.into(),
            icon: None,
            description: None,
            swatch: None,
            disabled: false,
        }
    }

    /// Ícone de 16 px antes do texto. Extensão do coss-gpui.
    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Uma segunda linha, menor e apagada, que explica o item. Extensão do
    /// coss-gpui. Quebra em 280 px; o leitor de tela a ouve depois do nome.
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Extensão: uma bolinha desta cor antes do texto, para escolher uma cor. O
    /// leitor de tela só lê o texto: diga nele o nome da cor.
    pub fn swatch(mut self, color: Hsla) -> Self {
        self.swatch = Some(color);
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

/// MenuRadioGroup: uma opção marcada entre várias. Sem
/// [`MenuRadioGroup::value`], o grupo guarda a escolha (começando em
/// `default_value`).
pub struct MenuRadioGroup {
    value: Option<SharedString>,
    default_value: Option<SharedString>,
    items: Vec<MenuRadioItem>,
    close_on_click: bool,
    on_change: Option<ValueHandler>,
}

impl Default for MenuRadioGroup {
    fn default() -> Self {
        Self::new()
    }
}

impl MenuRadioGroup {
    pub fn new() -> Self {
        Self {
            value: None,
            default_value: None,
            items: Vec::new(),
            close_on_click: false,
            on_change: None,
        }
    }

    /// Opção marcada, controlada pela aplicação.
    pub fn value(mut self, value: impl Into<SharedString>) -> Self {
        self.value = Some(value.into());
        self
    }

    /// Opção marcada no início, quando o grupo guarda a escolha.
    pub fn default_value(mut self, value: impl Into<SharedString>) -> Self {
        self.default_value = Some(value.into());
        self
    }

    pub fn item(mut self, item: MenuRadioItem) -> Self {
        self.items.push(item);
        self
    }

    pub fn close_on_click(mut self, close: bool) -> Self {
        self.close_on_click = close;
        self
    }

    pub fn on_change(
        mut self,
        handler: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }
}

/// MenuSub: item que abre outro menu ao lado (`side="inline-end"`).
pub struct MenuSub {
    label: SharedString,
    icon: Option<IconName>,
    inset: bool,
    disabled: bool,
    entries: Vec<Entry>,
}

impl MenuSub {
    pub fn new(label: impl Into<SharedString>) -> Self {
        Self {
            label: label.into(),
            icon: None,
            inset: false,
            disabled: false,
            entries: Vec::new(),
        }
    }

    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }

    pub fn inset(mut self) -> Self {
        self.inset = true;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

enum Entry {
    Item(MenuItem),
    Checkbox(MenuCheckboxItem),
    Radio(MenuRadioGroup),
    Label { text: SharedString, inset: bool },
    Separator,
    Sub(MenuSub),
}

/// Métodos de montagem comuns ao [`Menu`] e ao [`MenuSub`].
macro_rules! entry_methods {
    ($ty:ty) => {
        impl $ty {
            pub fn item(mut self, item: MenuItem) -> Self {
                self.entries.push(Entry::Item(item));
                self
            }

            pub fn checkbox(mut self, item: MenuCheckboxItem) -> Self {
                self.entries.push(Entry::Checkbox(item));
                self
            }

            pub fn radio_group(mut self, group: MenuRadioGroup) -> Self {
                self.entries.push(Entry::Radio(group));
                self
            }

            /// MenuGroupLabel: título de um grupo de itens.
            pub fn label(mut self, text: impl Into<SharedString>) -> Self {
                self.entries.push(Entry::Label {
                    text: text.into(),
                    inset: false,
                });
                self
            }

            /// MenuGroupLabel recuado (`inset`).
            pub fn inset_label(mut self, text: impl Into<SharedString>) -> Self {
                self.entries.push(Entry::Label {
                    text: text.into(),
                    inset: true,
                });
                self
            }

            /// MenuSeparator.
            pub fn separator(mut self) -> Self {
                self.entries.push(Entry::Separator);
                self
            }

            pub fn submenu(mut self, sub: MenuSub) -> Self {
                self.entries.push(Entry::Sub(sub));
                self
            }
        }
    };
}

entry_methods!(MenuSub);
entry_methods!(Menu);

// ------------------------------------------------------------------ estado

/// O que acontece ao ativar a linha `n` (clique, Enter ou Espaço).
#[derive(Clone)]
struct Row {
    activate: Option<Handler>,
    /// Submenu habilitado desta linha: abrir em vez de ativar.
    submenu: Option<Entity<Level>>,
}

/// Estado de um nível do menu (o popup principal ou um submenu).
///
/// As linhas guardam os callbacks da aplicação; elas são apagadas quando o
/// menu fecha, e os callbacks só guardam referências fracas ao popover e aos
/// níveis, para não formar ciclos que segurariam o menu na memória.
struct Level {
    highlighted: Option<usize>,
    rows: Vec<Row>,
    /// Posição de cada linha entre os filhos da lista, para rolar até ela.
    row_children: Vec<usize>,
    focus: FocusHandle,
    scroll: ScrollHandle,
    /// Submenu aberto a partir da linha indicada.
    open_sub: Option<usize>,
    /// Nível de cima e o foco dele (só em submenus).
    parent: Option<(WeakEntity<Level>, FocusHandle)>,
    /// Destacar o primeiro item na próxima montagem (submenu aberto pelo teclado).
    highlight_first: bool,
    /// Destacar o último item na próxima montagem (seta para cima no gatilho).
    highlight_last: bool,
    /// A linha destacada ao abrir ainda não foi levada à vista.
    reveal: bool,
    /// Estado dos checkboxes e radios sem controle da aplicação. Fica no nível
    /// raiz, que vive enquanto o gatilho do menu está na tela, e não se perde
    /// quando o popup fecha.
    checks: HashMap<SharedString, bool>,
    radios: HashMap<SharedString, SharedString>,
    /// Submenu esperando o atraso de abertura por hover, com a linha dele.
    pending_sub: Option<(usize, Task<()>)>,
    /// Caixa deste nível no último quadro, para o clique fora saber se caiu
    /// num submenu aberto a partir dele.
    bounds: Rc<Cell<Option<Bounds<Pixels>>>>,
    /// Só no nível raiz (os submenus usam o dele, como o
    /// `allowMouseUpTriggerRef` do Base UI): o aperto que abriu o menu.
    press: PressGesture,
    _registration: Option<NestedPopup>,
}

/// Menos que isto entre apertar o gatilho e soltar sobre um item não o ativa
/// (`allowMouseUpTriggerTimeout.start(200, …)` do `MenuTrigger` do Base UI).
const MOUSE_UP_TRIGGER_DELAY: std::time::Duration = std::time::Duration::from_millis(200);

/// O aperto no gatilho que abriu o menu, até o botão ser solto (o
/// `allowMouseUpTriggerRef` do Base UI, com o instante no lugar do timer).
#[derive(Clone, Default)]
struct PressGesture(Rc<Cell<Option<std::time::Instant>>>);

impl PressGesture {
    fn start(&self) {
        self.0.set(Some(crate::clock::instant()));
    }

    fn active(&self) -> bool {
        self.0.get().is_some()
    }

    fn clear(&self) {
        self.0.set(None);
    }

    /// O botão foi solto: termina o gesto e diz se soltar sobre um item o
    /// ativa (o botão ficou apertado pelo menos 200 ms).
    fn release(&self) -> bool {
        self.0
            .take()
            .is_some_and(|at| crate::clock::since(at) >= MOUSE_UP_TRIGGER_DELAY)
    }
}

impl Level {
    fn new(cx: &mut App) -> Self {
        Self {
            highlighted: None,
            rows: Vec::new(),
            row_children: Vec::new(),
            focus: cx.focus_handle(),
            scroll: ScrollHandle::new(),
            open_sub: None,
            parent: None,
            highlight_first: false,
            highlight_last: false,
            reveal: false,
            checks: HashMap::new(),
            radios: HashMap::new(),
            pending_sub: None,
            bounds: Rc::default(),
            press: PressGesture::default(),
            _registration: None,
        }
    }

    fn enabled(&self) -> impl Iterator<Item = usize> + '_ {
        self.rows
            .iter()
            .enumerate()
            .filter(|(_, row)| row.activate.is_some() || row.submenu.is_some())
            .map(|(ix, _)| ix)
    }

    fn step(&mut self, forward: bool, cx: &mut Context<Self>) {
        let enabled: Vec<usize> = self.enabled().collect();
        if enabled.is_empty() {
            return;
        }
        let next = match self
            .highlighted
            .and_then(|h| enabled.iter().position(|&ix| ix == h))
        {
            None if forward => enabled[0],
            None => enabled[enabled.len() - 1],
            Some(pos) if forward => enabled[(pos + 1) % enabled.len()],
            Some(pos) => enabled[(pos + enabled.len() - 1) % enabled.len()],
        };
        self.highlight_and_reveal(Some(next), cx);
    }

    fn highlight(&mut self, row: Option<usize>, cx: &mut Context<Self>) {
        // Outra linha destacada (ponteiro ou teclado) cancela o submenu que
        // esperava o atraso.
        if self
            .pending_sub
            .as_ref()
            .is_some_and(|(r, _)| Some(*r) != row)
        {
            self.pending_sub = None;
        }
        if self.highlighted != row {
            self.highlighted = row;
            cx.notify();
        }
    }

    /// Destaca pelo teclado e rola a lista até a linha, se ela estiver fora.
    fn highlight_and_reveal(&mut self, row: Option<usize>, cx: &mut Context<Self>) {
        self.highlight(row, cx);
        if let Some(child) = row.and_then(|ix| self.row_children.get(ix)) {
            self.scroll.scroll_to_item(*child);
        }
    }

    /// Leva à vista a linha destacada ao abrir. Só com a altura do popup já
    /// decidida: antes, tudo cabe e nada rola.
    fn reveal(&mut self) {
        if std::mem::take(&mut self.reveal)
            && let Some(child) = self.highlighted.and_then(|ix| self.row_children.get(ix))
        {
            self.scroll.scroll_to_item(*child);
        }
    }

    /// Ponteiro sobre o gatilho de um submenu: abre depois de
    /// [`SUBMENU_DELAY`] se ele continuar ali (o `delay` do `SubmenuTrigger`
    /// do Base UI). Sem isso, um submenu que surge sob o ponteiro abriria o
    /// próximo em cascata.
    fn open_sub_after_delay(&mut self, row: usize, cx: &mut Context<Self>) {
        self.highlight(Some(row), cx);
        if self.open_sub == Some(row) {
            return;
        }
        if self.pending_sub.as_ref().is_some_and(|(r, _)| *r == row) {
            return;
        }
        let task = cx.spawn(async move |this, cx| {
            cx.background_executor().timer(SUBMENU_DELAY).await;
            this.update(cx, |level, cx| {
                if level.highlighted == Some(row) {
                    level.set_sub(Some(row), cx);
                }
            })
            .ok();
        });
        self.pending_sub = Some((row, task));
    }

    /// O ponteiro saiu do gatilho de um submenu: cancela a abertura pendente
    /// e, se o submenu não abriu, tira o destaque.
    fn leave_sub_trigger(&mut self, row: usize, cx: &mut Context<Self>) {
        if self.pending_sub.as_ref().is_some_and(|(r, _)| *r == row) {
            self.pending_sub = None;
        }
        if self.highlighted == Some(row) && self.open_sub != Some(row) {
            self.highlight(None, cx);
        }
    }

    /// Nível do submenu aberto a partir da linha `row`.
    fn child(&self, row: Option<usize>) -> Option<Entity<Level>> {
        row.and_then(|ix| self.rows.get(ix))
            .and_then(|row| row.submenu.clone())
    }

    fn set_sub(&mut self, row: Option<usize>, cx: &mut Context<Self>) {
        self.pending_sub = None;
        if self.open_sub != row {
            // O submenu que fecha leva junto os que estavam abertos a partir
            // dele; senão o registro deles seguraria o menu aberto.
            if let Some(old) = self.child(self.open_sub) {
                old.update(cx, |old, cx| {
                    old.highlight(None, cx);
                    old.set_sub(None, cx);
                });
            }
            self.open_sub = row;
            self._registration = row.map(|_| NestedPopup::register(cx));
            cx.notify();
        }
    }

    /// Menu fechado: sem destaque, sem submenu e sem os callbacks das linhas.
    fn reset(&mut self, cx: &mut Context<Self>) {
        for row in std::mem::take(&mut self.rows) {
            if let Some(sub) = row.submenu {
                sub.update(cx, |sub, cx| sub.reset(cx));
            }
        }
        self.row_children.clear();
        self.press.clear();
        self.highlight(None, cx);
        self.set_sub(None, cx);
    }
}

/// Abre o submenu da linha `ix`, leva o foco para ele e destaca o primeiro item.
fn open_submenu(level: &Entity<Level>, ix: usize, window: &mut Window, cx: &mut App) {
    let Some(sub) = level
        .read(cx)
        .rows
        .get(ix)
        .and_then(|row| row.submenu.clone())
    else {
        return;
    };
    level.update(cx, |level, cx| {
        level.highlight(Some(ix), cx);
        level.set_sub(Some(ix), cx);
    });
    let focus = sub.update(cx, |sub, cx| {
        sub.highlight_first = true;
        cx.notify();
        sub.focus.clone()
    });
    focus.focus(window, cx);
}

/// Escape: fecha o submenu mais profundo aberto a partir deste nível (aberto
/// pelo teclado ou pelo hover) e leva o foco para o nível dele. Sem submenu
/// aberto, um submenu fecha a si mesmo; devolve `false` no nível raiz, para o
/// Escape seguir até o popover.
fn dismiss(level: &Entity<Level>, window: &mut Window, cx: &mut App) -> bool {
    let mut current = level.clone();
    loop {
        let child = {
            let read = current.read(cx);
            read.child(read.open_sub)
        };
        let Some(child) = child else {
            break;
        };
        if child.read(cx).open_sub.is_none() {
            current.update(cx, |current, cx| current.set_sub(None, cx));
            let focus = current.read(cx).focus.clone();
            focus.focus(window, cx);
            return true;
        }
        current = child;
    }
    if level.read(cx).parent.is_some() {
        close_submenu(level, window, cx);
        return true;
    }
    false
}

/// O ponto cai na caixa de algum submenu aberto a partir deste nível?
fn inside_open_submenu(level: &Entity<Level>, position: Point<Pixels>, cx: &App) -> bool {
    let mut current = {
        let read = level.read(cx);
        read.child(read.open_sub)
    };
    while let Some(child) = current {
        let read = child.read(cx);
        if read.bounds.get().is_some_and(|b| b.contains(&position)) {
            return true;
        }
        current = read.child(read.open_sub);
    }
    false
}

/// Fecha o submenu deste nível ou, se não houver, volta para o nível de cima.
fn close_submenu(level: &Entity<Level>, window: &mut Window, cx: &mut App) {
    if level.read(cx).open_sub.is_some() {
        level.update(cx, |level, cx| level.set_sub(None, cx));
        return;
    }
    let parent = level.read(cx).parent.clone();
    if let Some((parent, focus)) = parent
        && let Some(parent) = parent.upgrade()
    {
        parent.update(cx, |parent, cx| parent.set_sub(None, cx));
        focus.focus(window, cx);
    }
}

// ------------------------------------------------------------------ Menu

#[derive(IntoElement)]
pub struct Menu {
    id: ElementId,
    trigger: AnyElement,
    entries: Vec<Entry>,
    side: Side,
    align: Align,
    side_offset: f32,
    width: Option<f32>,
    open_on_hover: bool,
    default_open: bool,
    on_open_change: Vec<OpenChangeHandler>,
    anchor_to: Option<crate::base_popup::PopupReference>,
    /// O gatilho é o de um [`crate::ContextMenu`]: abre com o botão direito,
    /// no ponto do clique.
    context: bool,
    /// Quem abre o de contexto num ponto qualquer ([`MenuOpener`]).
    opener: Option<MenuOpener>,
    full_width: bool,
}

type OpenChangeHandler = Rc<dyn Fn(bool, &mut Window, &mut App)>;

/// `delay` padrão do `Menu.Trigger` do Base UI com `openOnHover`.
pub const HOVER_DELAY: std::time::Duration = std::time::Duration::from_millis(100);

impl Menu {
    pub fn new(id: impl Into<ElementId>, trigger: impl IntoElement) -> Self {
        Self {
            id: id.into(),
            trigger: trigger.into_any_element(),
            entries: Vec::new(),
            side: Side::Bottom,
            align: Align::Center,
            side_offset: 4.,
            width: None,
            open_on_hover: false,
            default_open: false,
            on_open_change: Vec::new(),
            anchor_to: None,
            context: false,
            opener: None,
            full_width: false,
        }
    }

    /// O gatilho ocupa a largura do pai (um `SidebarMenuButton`, `w-full`): no
    /// coss o gatilho é o próprio botão, sem elemento em volta.
    pub fn full_width(mut self) -> Self {
        self.full_width = true;
        self
    }

    /// O gatilho do `ContextMenu.Trigger` do Base UI ([`crate::ContextMenu`]).
    pub(crate) fn context_trigger(mut self) -> Self {
        self.context = true;
        self
    }

    /// O menu de contexto abre por `opener`; o gatilho só diz de onde o ponto é
    /// contado.
    pub(crate) fn opener(mut self, opener: &MenuOpener) -> Self {
        self.opener = Some(opener.clone());
        self
    }

    /// `anchor` do `MenuPopup`: o menu se posiciona contra a caixa de outro
    /// elemento (registrada com [`crate::base_popup::PopupReference::measure`]).
    /// O menu "mais" da barra de ações do chat usa a barra inteira.
    pub fn anchor(mut self, reference: crate::base_popup::PopupReference) -> Self {
        self.anchor_to = Some(reference);
        self
    }

    /// `onOpenChange` do `Menu.Root`: avisa quando o menu abre ou fecha
    /// (clique, teclado, clique fora, Escape ou hover). Pode ser chamado mais
    /// de uma vez; todos os ouvintes recebem o aviso.
    pub fn on_open_change(
        mut self,
        handler: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_open_change.push(Rc::new(handler));
        self
    }

    /// Começa aberto (`defaultOpen`).
    pub fn default_open(mut self, open: bool) -> Self {
        self.default_open = open;
        self
    }

    /// Abre com o ponteiro sobre o gatilho (`openOnHover`), depois de 100 ms.
    pub fn open_on_hover(mut self, open_on_hover: bool) -> Self {
        self.open_on_hover = open_on_hover;
        self
    }

    pub fn side(mut self, side: Side) -> Self {
        self.side = side;
        self
    }

    pub fn align(mut self, align: Align) -> Self {
        self.align = align;
        self
    }

    pub fn side_offset(mut self, offset: f32) -> Self {
        self.side_offset = offset;
        self
    }

    /// Largura fixa do popup (padrão: o conteúdo, no mínimo 128 px).
    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }
}

/// Cores de uma linha.
pub(crate) fn row_colors(
    theme: &Theme,
    highlighted: bool,
    destructive: bool,
) -> (Option<Hsla>, Hsla) {
    // `data-[variant=destructive]:text-destructive-foreground` vem depois de
    // `data-highlighted:text-accent-foreground` na folha gerada: o vermelho
    // vence também com o item destacado.
    let fg = if destructive {
        theme.destructive_foreground
    } else if highlighted {
        theme.accent_foreground
    } else {
        theme.foreground
    };
    (highlighted.then_some(theme.accent), fg)
}

/// A base das linhas: `flex min-h-7 items-center gap-2 rounded-sm px-2 py-1 text-sm`.
fn row_base(id: ElementId, inset: bool) -> crate::kit::Stateful<crate::kit::Div> {
    div()
        .id(id)
        .flex()
        .items_center()
        .gap(px(8.))
        .min_h(px(28.))
        .rounded(px(radius::SM))
        .px(px(8.))
        .when(inset, |this| this.pl(px(32.)))
        .py(px(4.))
        .text_size(px(14.))
        .line_height(px(20.))
        .whitespace_nowrap()
}

fn icon_part(icon: IconName, color: Hsla) -> AnyElement {
    div()
        .mx(px(-2.))
        .flex_shrink_0()
        .child(
            Icon::new(icon)
                .size(16.)
                .color(with_alpha(color, ICON_OPACITY)),
        )
        .into_any_element()
}

/// MenuShortcut: `ms-auto font-medium text-muted-foreground/72 text-xs
/// tracking-widest`. O GPUI não tem `letter-spacing`; o espaçamento de 0,1 em
/// vira uma margem depois de cada caractere. `font-sans`: os símbolos de
/// tecla (⌘, ⇧, ⌫) caem na mesma fonte que o Chrome usa, como no Kbd
/// (`style::symbol_fallbacks`).
pub(crate) fn shortcut(text: &SharedString, theme: &Theme) -> AnyElement {
    let mut root = div();
    root.text_style().font_fallbacks = Some(crate::style::symbol_fallbacks());
    root.ml_auto()
        .flex()
        .font_weight(FontWeight::MEDIUM)
        .text_size(px(12.))
        .text_color(with_alpha(theme.muted_foreground, 0.72))
        .children(
            text.chars()
                .map(|ch| div().mr(px(1.2)).child(SharedString::from(ch.to_string()))),
        )
        .into_any_element()
}

/// O nome e, embaixo, a descrição (`text-xs text-muted-foreground`, como a da
/// [`crate::Radio`]).
fn label_part(
    label: &SharedString,
    description: Option<&SharedString>,
    theme: &Theme,
) -> AnyElement {
    let Some(description) = description else {
        return div().child(label.clone()).into_any_element();
    };
    div()
        .flex()
        .flex_col()
        .child(label.clone())
        .child(
            div()
                // gpui: extensão; as classes da descrição da `Radio`.
                .max_w(px(DESCRIPTION_WIDTH))
                .whitespace_normal()
                .text_size(px(12.))
                .line_height(px(16.))
                .text_color(theme.muted_foreground)
                .child(description.clone()),
        )
        .into_any_element()
}

/// Uma peça ao lado do nome (ícone, marca, atalho), centrada na linha dele mesmo com
/// a descrição embaixo.
fn beside(part: AnyElement, tall: bool) -> AnyElement {
    if !tall {
        return part;
    }
    div()
        .flex()
        .flex_shrink_0()
        .items_center()
        .h(px(20.)) // gpui: a linha do nome (text-sm)
        .child(part)
        .into_any_element()
}

/// O nome para o leitor de tela, seguido do que explica o item.
fn spoken(label: SharedString, rest: [Option<SharedString>; 2]) -> SharedString {
    let parts = std::iter::once(label).chain(rest.into_iter().flatten());
    parts.collect::<Vec<_>>().join(", ").into()
}

/// [`MenuItem::detail`]: `ms-auto ps-4 text-muted-foreground text-xs tabular-nums`.
fn detail_part(text: &SharedString, theme: &Theme) -> AnyElement {
    div()
        .ml_auto()
        .pl(px(16.))
        .flex_shrink_0()
        .whitespace_nowrap()
        .text_size(px(12.))
        .line_height(px(16.))
        .text_color(theme.muted_foreground)
        .font_features(crate::style::tabular_nums())
        .child(text.clone())
        .into_any_element()
}

/// A marca de seleção do coss ui (`M5.252 12.7 10.2 18.63 18.748 5.37`).
fn check_mark(color: Hsla) -> AnyElement {
    div()
        .ml(px(-2.))
        .child(Icon::new(IconName::CheckMark).size(16.).color(color))
        .into_any_element()
}

/// A coluna de 12 px da marca (`grid-cols-[.75rem_1fr]`).
fn mark_part(checked: bool, color: Hsla, tall: bool) -> AnyElement {
    let mark = div()
        .w(px(12.))
        .flex_shrink_0()
        .when(checked, |this| this.child(check_mark(color)));
    beside(mark.into_any_element(), tall)
}

/// O interruptor do `MenuCheckboxItem variant="switch"`: as classes do
/// Switch com `--thumb-size: --spacing(3)` e `inset-shadow-[0_1px_black/4%]`;
/// o `:active` é o da linha inteira (`in-[[data-slot=menu-checkbox-item]:active]`).
fn switch_indicator(
    id: ElementId,
    checked: bool,
    theme: &Theme,
    window: &mut Window,
    cx: &mut App,
) -> (AnyElement, crate::switch::MotionState) {
    const THUMB: f32 = 12.;
    let parts = crate::switch::switch_parts(id, checked, false, THUMB, theme.popover, window, cx);
    let indicator = div()
        .relative()
        .flex_shrink_0()
        .h(px(THUMB + 2.))
        .w(px(THUMB * 2. - 2.))
        .rounded_full()
        .bg(parts.track)
        .shadow(vec![crate::kit::BoxShadow {
            color: crate::kit::black().opacity(0.04),
            offset: crate::kit::point(px(0.), px(1.)),
            blur_radius: px(0.),
            spread_radius: px(0.),
            inset: true,
        }])
        .child(parts.thumb)
        .into_any_element();
    (indicator, parts.motion)
}

/// Tudo o que uma linha precisa para reagir ao ponteiro.
struct RowContext {
    level: Entity<Level>,
    index: usize,
    role: Role,
    label: SharedString,
    checked: Option<bool>,
    /// A linha destacada do nível com o foco: é a que o leitor de tela lê.
    current: bool,
    /// O aperto no gatilho que abriu o menu (do nível raiz).
    press: PressGesture,
}

fn interactive_row(
    row: crate::kit::Stateful<crate::kit::Div>,
    context: RowContext,
    enabled: bool,
    on_activate: Option<Handler>,
) -> AnyElement {
    let RowContext {
        level,
        index,
        role,
        label,
        checked,
        current,
        press,
    } = context;
    let level = level.downgrade();
    row.role(role)
        .aria_label(label)
        .when_some(checked, |this, checked| this.aria_toggled(checked.into()))
        // O foco fica no menu, e não na linha.
        .when(current, |this| this.aria_active_descendant())
        .when(!enabled, |this| this.opacity(DISABLED_OPACITY))
        .when(enabled, |this| {
            this.on_hover(move |hovered, window, cx| {
                let Some(level) = level.upgrade() else {
                    return;
                };
                if *hovered {
                    focus_on_hover(&level, window, cx);
                }
                level.update(cx, |level, cx| {
                    if *hovered {
                        level.highlight(Some(index), cx);
                        if level.open_sub.is_some_and(|sub| sub != index) {
                            level.set_sub(None, cx);
                        }
                    } else if level.highlighted == Some(index) && level.open_sub != Some(index) {
                        level.highlight(None, cx);
                    }
                })
            })
            .when_some(on_activate, |this, activate| {
                let release = activate.clone();
                this.on_mouse_down(MouseButton::Left, |_, window, _| window.prevent_default())
                    .on_click(move |_, window, cx| activate(window, cx))
                    // Base UI (`useMenuItemCommonProps`, `onMouseUp`): apertar
                    // no gatilho, arrastar até o item e soltar o ativa, desde
                    // que o botão tenha ficado apertado 200 ms. O clique não
                    // dispara aqui (o aperto foi no gatilho).
                    .on_mouse_up(MouseButton::Left, move |_, window, cx| {
                        if press.release() {
                            release(window, cx);
                        }
                    })
            })
        })
        .test_support()
        .into_any_element()
}

/// O foco acompanha o ponteiro entre os níveis, como no Base UI: depois de
/// passar por um submenu, as setas e o Escape agem nele.
fn focus_on_hover(level: &Entity<Level>, window: &mut Window, cx: &mut App) {
    let focus = level.read(cx).focus.clone();
    if !focus.is_focused(window) {
        focus.focus(window, cx);
    }
}

/// O que `render_level` recebe além das entradas.
struct LevelContext<'a> {
    id: &'a ElementId,
    level: &'a Entity<Level>,
    /// Nível raiz, dono do estado dos checkboxes e radios sem controle.
    root: &'a Entity<Level>,
    close_all: &'a Handler,
    theme: &'a Theme,
    /// Menu aberto por hover: o ponteiro sobre um submenu conta como dentro.
    hover: Option<&'a Entity<crate::popup::HoverOpen>>,
}

/// Monta as linhas de um nível e registra o que cada uma faz.
fn render_level(
    entries: Vec<Entry>,
    context: &LevelContext,
    window: &mut Window,
    cx: &mut App,
) -> Vec<AnyElement> {
    let LevelContext {
        id,
        level,
        root,
        close_all,
        theme,
        hover,
    } = *context;
    let highlighted = level.read(cx).highlighted;
    let open_sub = level.read(cx).open_sub;
    let focused = level.read(cx).focus.is_focused(window);
    let is_current = |index: usize| focused && highlighted == Some(index);
    let press = root.read(cx).press.clone();
    let weak_root = root.downgrade();
    let mut rows: Vec<Row> = Vec::new();
    let mut row_children: Vec<usize> = Vec::new();
    let mut elements = Vec::new();
    for (entry_ix, entry) in entries.into_iter().enumerate() {
        match entry {
            // MenuSeparator: `mx-2 my-1 h-px bg-border`, a mesma linha da Separator.
            // A margem fica num invólucro: a Separator horizontal tem
            // `w-full`, e com `mx-2` nela mesma passaria da borda direita.
            Entry::Separator => elements.push(
                div()
                    .px(px(8.))
                    .py(px(4.))
                    .child(crate::separator::Separator::horizontal())
                    .into_any_element(),
            ),
            Entry::Label { text, inset } => elements.push(
                div()
                    .px(px(8.))
                    .py(px(6.))
                    .when(inset, |this| this.pl(px(32.)))
                    .font_weight(FontWeight::MEDIUM)
                    .text_size(px(12.))
                    .line_height(px(16.))
                    .text_color(theme.muted_foreground)
                    .child(text)
                    .into_any_element(),
            ),
            Entry::Item(item) => {
                let index = rows.len();
                let is_highlighted = highlighted == Some(index);
                let destructive = item.variant == MenuItemVariant::Destructive;
                let (bg, fg) = row_colors(theme, is_highlighted, destructive);
                let activate: Option<Handler> = (!item.disabled).then(|| {
                    let on_click = item.on_click.clone();
                    let href = item.href.clone();
                    let close = item.close_on_click.then(|| close_all.clone());
                    Rc::new(move |window: &mut Window, cx: &mut App| {
                        if let Some(close) = &close {
                            close(window, cx);
                        }
                        if let Some(href) = &href {
                            cx.open_url(href);
                        }
                        if let Some(on_click) = &on_click {
                            on_click(window, cx);
                        }
                    }) as Handler
                });
                rows.push(Row {
                    activate: activate.clone(),
                    submenu: None,
                });
                row_children.push(elements.len());
                let description = item.description.as_ref();
                let tall = description.is_some();
                let row = row_base((id.clone(), format!("item-{entry_ix}")).into(), item.inset)
                    .text_color(fg)
                    .when_some(bg, |this, bg| this.bg(bg))
                    .when(tall, |this| this.items_start())
                    .when_some(item.icon, |this, icon| {
                        this.child(beside(icon_part(icon, fg), tall))
                    })
                    .map(|this| match tall {
                        true => this.child(label_part(&item.label, description, theme)),
                        false => this.child(item.label.clone()),
                    })
                    .when_some(item.detail.as_ref(), |this, text| {
                        this.child(detail_part(text, theme))
                    })
                    .when_some(item.shortcut.as_ref(), |this, text| {
                        this.child(shortcut(text, theme))
                    });
                let element = interactive_row(
                    row,
                    RowContext {
                        level: level.clone(),
                        index,
                        role: Role::MenuItem,
                        label: spoken(item.label, [item.detail, item.description]),
                        checked: None,
                        current: is_current(index),
                        press: press.clone(),
                    },
                    !item.disabled,
                    activate,
                );
                // Medidas para os roteiros (`coss_gpui::probe`): cada item com
                // ação é uma parte com gesto (`menu-item`, valor = posição).
                elements.push(if crate::probe::enabled() {
                    let key = format!("{id}/menu-item-{index}");
                    let probe = if item.disabled {
                        crate::probe::here(
                            move || key,
                            "menu-item",
                            crate::probe::square(),
                            Some(index as f32),
                        )
                    } else {
                        crate::probe::here_interactive(
                            move || key,
                            "menu-item",
                            crate::probe::square(),
                            Some(index as f32),
                        )
                    };
                    div()
                        .relative()
                        .w_full()
                        .child(element)
                        .children(probe)
                        .into_any_element()
                } else {
                    element
                });
            }
            Entry::Checkbox(item) => {
                let index = rows.len();
                let is_highlighted = highlighted == Some(index);
                let (bg, fg) = row_colors(theme, is_highlighted, false);
                let key: SharedString = format!("{id}/check-{entry_ix}").into();
                let checked = item.checked.unwrap_or_else(|| {
                    root.read(cx)
                        .checks
                        .get(&key)
                        .copied()
                        .unwrap_or(item.default_checked)
                });
                let controlled = item.checked.is_some();
                let default_checked = item.default_checked;
                let activate: Option<Handler> = (!item.disabled).then(|| {
                    let on_change = item.on_change.clone();
                    let close = item.close_on_click.then(|| close_all.clone());
                    let root = weak_root.clone();
                    Rc::new(move |window: &mut Window, cx: &mut App| {
                        if let Some(close) = &close {
                            close(window, cx);
                        }
                        // Lido na hora: dois cliques antes de redesenhar alternam duas vezes.
                        let next = match root.upgrade() {
                            Some(root) if !controlled => root.update(cx, |root, cx| {
                                let current =
                                    root.checks.get(&key).copied().unwrap_or(default_checked);
                                root.checks.insert(key.clone(), !current);
                                cx.notify();
                                !current
                            }),
                            _ => !checked,
                        };
                        if let Some(on_change) = &on_change {
                            on_change(next, window, cx);
                        }
                    }) as Handler
                });
                rows.push(Row {
                    activate: activate.clone(),
                    submenu: None,
                });
                row_children.push(elements.len());
                let row_id: ElementId = (id.clone(), format!("check-{entry_ix}")).into();
                let description = item.description.as_ref();
                let tall = description.is_some();
                let label = label_part(&item.label, description, theme);
                let icon = item.icon.map(|icon| beside(icon_part(icon, fg), tall));
                let row = match item.variant {
                    // `grid-cols-[.75rem_1fr] pe-4`
                    MenuCheckboxVariant::Default => row_base(row_id, false)
                        .pr(px(16.))
                        .when(tall, |this| this.items_start())
                        .child(mark_part(checked, fg, tall))
                        .children(icon)
                        .child(label),
                    // `grid-cols-[1fr_auto] gap-4 pe-1.5`
                    MenuCheckboxVariant::Switch => {
                        let (indicator, motion) = switch_indicator(
                            (row_id.clone(), "switch").into(),
                            checked,
                            theme,
                            window,
                            cx,
                        );
                        row_base(row_id, false)
                            .gap(px(16.))
                            .pr(px(6.))
                            .when(!item.disabled, |this| crate::switch::press(this, motion))
                            .child(
                                div()
                                    .flex()
                                    .flex_1()
                                    .gap(px(8.))
                                    .when(tall, |this| this.items_start())
                                    .when(!tall, |this| this.items_center())
                                    .children(icon)
                                    .child(label),
                            )
                            .child(indicator)
                    }
                };
                elements.push(interactive_row(
                    row.text_color(fg).when_some(bg, |this, bg| this.bg(bg)),
                    RowContext {
                        level: level.clone(),
                        index,
                        role: Role::MenuItemCheckBox,
                        label: spoken(item.label, [item.description, None]),
                        checked: Some(checked),
                        current: is_current(index),
                        press: press.clone(),
                    },
                    !item.disabled,
                    activate,
                ));
            }
            Entry::Radio(group) => {
                let key: SharedString = format!("{id}/radio-{entry_ix}").into();
                let controlled = group.value.is_some();
                let current = group.value.clone().or_else(|| {
                    root.read(cx)
                        .radios
                        .get(&key)
                        .cloned()
                        .or_else(|| group.default_value.clone())
                });
                for (radio_ix, radio) in group.items.into_iter().enumerate() {
                    let index = rows.len();
                    let is_highlighted = highlighted == Some(index);
                    let (bg, fg) = row_colors(theme, is_highlighted, false);
                    let checked = current.as_ref() == Some(&radio.value);
                    let activate: Option<Handler> = (!radio.disabled).then(|| {
                        let on_change = group.on_change.clone();
                        let value = radio.value.clone();
                        let close = group.close_on_click.then(|| close_all.clone());
                        let root = weak_root.clone();
                        let key = key.clone();
                        Rc::new(move |window: &mut Window, cx: &mut App| {
                            if let Some(close) = &close {
                                close(window, cx);
                            }
                            if !controlled && let Some(root) = root.upgrade() {
                                root.update(cx, |root, cx| {
                                    root.radios.insert(key.clone(), value.clone());
                                    cx.notify();
                                });
                            }
                            if let Some(on_change) = &on_change {
                                on_change(&value, window, cx);
                            }
                        }) as Handler
                    });
                    rows.push(Row {
                        activate: activate.clone(),
                        submenu: None,
                    });
                    row_children.push(elements.len());
                    let tall = radio.description.is_some();
                    let row = row_base(
                        (id.clone(), format!("radio-{entry_ix}-{radio_ix}")).into(),
                        false,
                    )
                    .pr(px(16.))
                    .text_color(fg)
                    .when_some(bg, |this, bg| this.bg(bg))
                    .when(tall, |this| this.items_start())
                    .child(mark_part(checked, fg, tall))
                    .children(radio.icon.map(|icon| beside(icon_part(icon, fg), tall)))
                    .children(radio.swatch.map(|color| {
                        let swatch = div()
                            .flex_shrink_0()
                            // gpui: extensão; a borda separa a cor de um fundo igual.
                            .size(px(12.))
                            .rounded_full()
                            .border_1()
                            .border_color(with_alpha(theme.foreground, 0.16))
                            .bg(color)
                            .children(crate::probe::here(
                                || crate::probe::key(id, &format!("swatch-{entry_ix}-{radio_ix}")),
                                "menu-swatch",
                                crate::probe::square(),
                                None,
                            ));
                        beside(swatch.into_any_element(), tall)
                    }))
                    .child(label_part(
                        &radio.label,
                        radio.description.as_ref(),
                        theme,
                    ));
                    elements.push(interactive_row(
                        row,
                        RowContext {
                            level: level.clone(),
                            index,
                            role: Role::MenuItemRadio,
                            label: spoken(radio.label, [radio.description, None]),
                            checked: Some(checked),
                            current: is_current(index),
                            press: press.clone(),
                        },
                        !radio.disabled,
                        activate,
                    ));
                }
            }
            Entry::Sub(sub) => {
                let index = rows.len();
                let is_open = open_sub == Some(index);
                let is_highlighted = highlighted == Some(index) || is_open;
                let (bg, fg) = row_colors(theme, is_highlighted, false);
                let sub_id: ElementId = (id.clone(), format!("sub-{entry_ix}")).into();
                let sub_level =
                    window.use_keyed_state((sub_id.clone(), "level"), cx, |_, cx| Level::new(cx));
                let parent = (level.downgrade(), level.read(cx).focus.clone());
                sub_level.update(cx, |sub_level, _| sub_level.parent = Some(parent));
                rows.push(Row {
                    activate: None,
                    submenu: (!sub.disabled).then(|| sub_level.clone()),
                });
                row_children.push(elements.len());
                let weak_level = level.downgrade();
                let trigger = row_base((sub_id.clone(), "trigger").into(), sub.inset)
                    .role(Role::MenuItem)
                    .aria_label(sub.label.clone())
                    .aria_expanded(is_open)
                    .when(is_current(index), |this| this.aria_active_descendant())
                    .text_color(fg)
                    .when_some(bg, |this, bg| this.bg(bg))
                    .when_some(sub.icon, |this, icon| this.child(icon_part(icon, fg)))
                    .child(sub.label)
                    .child(
                        div().ml_auto().mr(px(-2.)).child(
                            Icon::new(IconName::ChevronRight)
                                .size(16.)
                                .color(with_alpha(fg, ICON_OPACITY)),
                        ),
                    )
                    .when(sub.disabled, |this| this.opacity(DISABLED_OPACITY))
                    .when(!sub.disabled, |this| {
                        let hover_level = weak_level.clone();
                        this.on_hover(move |hovered, window, cx| {
                            let Some(level) = hover_level.upgrade() else {
                                return;
                            };
                            if *hovered {
                                focus_on_hover(&level, window, cx);
                            }
                            level.update(cx, |level, cx| {
                                if *hovered {
                                    level.open_sub_after_delay(index, cx);
                                } else {
                                    level.leave_sub_trigger(index, cx);
                                }
                            });
                        })
                        .on_mouse_down(MouseButton::Left, |_, window, _| window.prevent_default())
                        .on_click(move |_, _, cx| {
                            if let Some(level) = weak_level.upgrade() {
                                level.update(cx, |level, cx| level.set_sub(Some(index), cx));
                            }
                        })
                    });
                // `MenuSubPopup`: `side="inline-end" align="start" alignOffset={-5}`.
                let mut popup = SidePopup::new(sub_id.clone(), trigger)
                    .side(Side::Right)
                    .align(Align::Start)
                    .align_offset(-5.);
                if is_open {
                    let children = render_level(
                        sub.entries,
                        &LevelContext {
                            id: &sub_id,
                            level: &sub_level,
                            root,
                            close_all,
                            theme,
                            hover,
                        },
                        window,
                        cx,
                    );
                    sub_level.update(cx, |level, _| level.reveal());
                    let sub_hover = hover.cloned();
                    let sub_max_height = f32::from(window.viewport_size().height)
                        - 2. * crate::popup::COLLISION_PADDING;
                    popup = popup.content(
                        div()
                            .id((sub_id.clone(), "hover-content"))
                            .when_some(sub_hover, |this, hover| {
                                this.on_hover(move |hovered, _, cx| {
                                    hover.update(cx, |state, cx| state.hover_content(*hovered, cx));
                                })
                            })
                            .child(menu_body(
                                &sub_id,
                                &sub_level,
                                children,
                                MenuBodyOptions {
                                    width: None,
                                    // O submenu cabe na janela; o que passar rola.
                                    max_height: Some((sub_max_height - 2.).max(0.)),
                                    close_on_outside: Some(level.downgrade()),
                                },
                                theme,
                                cx,
                            )),
                    );
                }
                elements.push(popup.into_any_element());
            }
        }
    }
    level.update(cx, |level, _| {
        level.rows = rows;
        level.row_children = row_children;
        if std::mem::take(&mut level.highlight_last) {
            let last = level.enabled().last();
            level.highlighted = last;
            level.highlight_first = false;
            level.reveal = true;
        } else if std::mem::take(&mut level.highlight_first) {
            let first = level.enabled().next();
            level.highlighted = first;
            level.reveal = true;
        }
    });
    elements
}

/// Opções da caixa de um nível.
struct MenuBodyOptions {
    width: Option<f32>,
    max_height: Option<f32>,
    /// Submenu: um clique fora dele fecha só ele (o nível de cima decide o resto).
    close_on_outside: Option<WeakEntity<Level>>,
}

/// `MenuPopup`: a caixa com `min-w-32`, `p-1` e as ações de teclado.
fn menu_body(
    id: &ElementId,
    level: &Entity<Level>,
    children: Vec<AnyElement>,
    options: MenuBodyOptions,
    theme: &Theme,
    cx: &App,
) -> AnyElement {
    let focus = level.read(cx).focus.clone();
    let scroll = level.read(cx).scroll.clone();
    let weak = level.downgrade();
    let with = move |f: fn(&mut Level, &mut Context<Level>)| {
        let weak = weak.clone();
        move |cx: &mut App| {
            if let Some(level) = weak.upgrade() {
                level.update(cx, f);
            }
        }
    };
    let next = with(|level, cx| level.step(true, cx));
    let previous = with(|level, cx| level.step(false, cx));
    let first = with(|level, cx| {
        let first = level.enabled().next();
        level.highlight_and_reveal(first, cx);
    });
    let last = with(|level, cx| {
        let last = level.enabled().last();
        level.highlight_and_reveal(last, cx);
    });
    let activate_level = level.downgrade();
    let open_level = level.downgrade();
    let close_level = level.downgrade();
    let dismiss_level = level.downgrade();
    popup_surface(theme, radius::LG, shadow_lg(0.05))
        .id((id.clone(), "popup"))
        .test_support()
        .role(Role::Menu)
        .key_context(CONTEXT)
        // Num menu aberto, a tecla Menu não chega ao `ContextMenu` em volta.
        .on_action(|_: &OpenContext, _, _| {})
        .track_focus(&focus)
        // `not-[class*='w-']:min-w-32`: o mínimo só vale sem largura dada.
        .map(|this| match options.width {
            Some(width) => this.w(px(width)),
            None => this.min_w(px(128.)),
        })
        .when_some(options.close_on_outside, |this, parent| {
            let own = level.downgrade();
            this.on_mouse_down_out(move |event, _, cx| {
                // Um clique num submenu aberto a partir deste cai "fora" dele,
                // mas não fecha nada. Fora de todos, este fecha (e leva os de
                // dentro) antes de o popover raiz decidir se fecha também.
                if own
                    .upgrade()
                    .is_some_and(|own| inside_open_submenu(&own, event.position, cx))
                {
                    return;
                }
                if let Some(parent) = parent.upgrade() {
                    parent.update(cx, |parent, cx| parent.set_sub(None, cx));
                }
            })
        })
        .on_action(move |_: &SelectNext, _, cx| next(cx))
        .on_action(move |_: &SelectPrevious, _, cx| previous(cx))
        .on_action(move |_: &SelectFirst, _, cx| first(cx))
        .on_action(move |_: &SelectLast, _, cx| last(cx))
        .on_action(move |_: &Activate, window, cx| {
            let Some(level) = activate_level.upgrade() else {
                return;
            };
            let Some(ix) = level.read(cx).highlighted else {
                return;
            };
            let Some(row) = level.read(cx).rows.get(ix).cloned() else {
                return;
            };
            if row.submenu.is_some() {
                open_submenu(&level, ix, window, cx);
            } else if let Some(activate) = row.activate {
                activate(window, cx);
            }
        })
        .on_action(move |_: &OpenSubmenu, window, cx| {
            if let Some(level) = open_level.upgrade()
                && let Some(ix) = level.read(cx).highlighted
            {
                open_submenu(&level, ix, window, cx);
            }
        })
        .on_action(move |_: &CloseSubmenu, window, cx| {
            if let Some(level) = close_level.upgrade() {
                close_submenu(&level, window, cx);
            }
        })
        .on_action(move |_: &Dismiss, window, cx| {
            if !dismiss_level
                .upgrade()
                .is_some_and(|level| dismiss(&level, window, cx))
            {
                cx.propagate();
            }
        })
        .child({
            let bounds = level.read(cx).bounds.clone();
            canvas(move |b, _, _| bounds.set(Some(b)), |_, _, _, _| {})
                .absolute()
                .size_full()
        })
        // Para os roteiros: a linha destacada (−1: nenhuma).
        .children({
            let highlighted = level.read(cx).highlighted;
            crate::probe::here(
                || crate::probe::key(id, "highlight"),
                "menu-highlight",
                crate::probe::square(),
                Some(highlighted.map_or(-1., |ix| ix as f32)),
            )
        })
        .child(
            // `max-h-(--available-height) overflow-y-auto p-1`; a borda de 1 px
            // da caixa fica fora da altura disponível. A rolagem usa a
            // Scroll Area (o GPUI não tem barra nativa), com as linhas como
            // filhas diretas, para o teclado rolar até a destacada.
            ScrollArea::new((id.clone(), "items"))
                .track_scroll(&scroll)
                .list(true)
                // Divergência intencional: o original rola com `overflow-y-auto`
                // sem desbotado; seguimos os popups parecidos do coss (Combobox,
                // Autocomplete), que usam a Scroll Area com `scrollFade`.
                .scroll_fade(true)
                .content_padding(4.)
                .max_height(options.max_height.unwrap_or(f32::MAX).max(0.))
                .surface(theme.popover)
                .text_color(theme.foreground)
                .children(children),
        )
        .into_any_element()
}

/// Abre o menu a partir do gatilho focado: o mesmo `Confirm` que Enter e
/// Espaço mandam ao popover do `gpui-base`.
fn open_from_trigger(window: &mut Window, cx: &mut App) {
    window.dispatch_action(
        Box::new(crate::kit::base::actions::Confirm { secondary: false }),
        cx,
    );
}

/// O fundo do menu modal (o `InternalBackdrop` do Base UI): ocupa a janela
/// toda, abaixo dos popups, e segura o ponteiro e a roda do mouse. Com
/// `cutout` (a caixa do gatilho), deixa essa caixa de fora, como o `cutout`
/// do Base UI: o gatilho com `openOnHover` continua sob o ponteiro.
pub(crate) fn modal_backdrop(window: &Window, cutout: Option<Bounds<Pixels>>) -> AnyElement {
    let size = window.viewport_size();
    let hole = cutout.unwrap_or_default();
    let (left, right) = (hole.left().max(px(0.)), hole.right().min(size.width));
    let (top, bottom) = (hole.top().max(px(0.)), hole.bottom().min(size.height));
    // Acima, abaixo, à esquerda e à direita do gatilho; sem ele, a de baixo
    // ocupa a janela toda.
    let strips = [
        (px(0.), px(0.), size.width, top),
        (px(0.), bottom, size.width, size.height - bottom),
        (px(0.), top, left, bottom - top),
        (right, top, size.width - right, bottom - top),
    ];
    crate::kit::deferred(
        crate::kit::anchored()
            .position_mode(crate::kit::AnchoredPositionMode::Window)
            .position(crate::kit::point(px(0.), px(0.)))
            .child(
                div().relative().w(size.width).h(size.height).children(
                    strips
                        .into_iter()
                        .enumerate()
                        .filter(|(_, (_, _, w, h))| *w > px(0.) && *h > px(0.))
                        .map(|(ix, (x, y, w, h))| {
                            div()
                                .id(("coss-menu-backdrop", ix))
                                .absolute()
                                .left(x)
                                .top(y)
                                .w(w)
                                .h(h)
                                .occlude()
                                .on_scroll(|_, _, cx| cx.stop_propagation())
                        }),
                ),
            ),
    )
    .with_priority(crate::kit::base::POPUP_PRIORITY - 1)
    .into_any_element()
}

/// O ouvinte do `mouseup` do documento que o `MenuTrigger` do Base UI põe ao
/// abrir pelo aperto (`handleDocumentMouseUp`): o botão solto termina o gesto;
/// solto fora do gatilho e de todos os níveis do menu, fecha (`cancelOpen`).
/// Fica sobre o gatilho para saber a caixa dele; os itens, desenhados depois,
/// recebem o `mouseup` antes (e ativam pelo [`PressGesture::release`]).
fn release_outside(
    press: PressGesture,
    level: WeakEntity<Level>,
    popover: WeakEntity<PopoverState>,
) -> AnyElement {
    canvas(
        |_, _, _| {},
        move |trigger, _, window, _| {
            window.on_mouse_event(move |event: &MouseUpEvent, phase, window, cx| {
                if phase != DispatchPhase::Bubble
                    || event.button != MouseButton::Left
                    || !press.active()
                {
                    return;
                }
                press.clear();
                if trigger.contains(&event.position) {
                    return;
                }
                let Some(level) = level.upgrade() else {
                    return;
                };
                let inside = level
                    .read(cx)
                    .bounds
                    .get()
                    .is_some_and(|b| b.contains(&event.position))
                    || inside_open_submenu(&level, event.position, cx);
                if inside {
                    return;
                }
                if let Some(popover) = popover.upgrade() {
                    popover.update(cx, |state, cx| state.dismiss(window, cx));
                }
            });
        },
    )
    .absolute()
    .inset_0()
    .into_any_element()
}

/// O ponto do clique direito de um [`crate::ContextMenu`], relativo ao
/// gatilho, e a caixa de tamanho zero nele contra a qual o menu se
/// posiciona: o `anchor` virtual do `ContextMenuTrigger` do Base UI (um
/// `getBoundingClientRect` de largura e altura 0 em `clientX`/`clientY`).
#[derive(Clone, Default)]
pub(crate) struct ContextPoint {
    at: Rc<Cell<Option<Point<Pixels>>>>,
    /// O canto do gatilho no último quadro (para tornar o clique relativo).
    origin: Rc<Cell<Point<Pixels>>>,
    /// O centro da parte do gatilho que está à vista, relativo ao canto dele:
    /// onde o menu abre pelo teclado.
    center: Rc<Cell<Option<Point<Pixels>>>>,
    pub(crate) reference: crate::base_popup::PopupReference,
}

impl ContextPoint {
    /// Abre onde o ponteiro apertou.
    pub(crate) fn at_pointer(&self, position: Point<Pixels>) {
        self.at.set(Some(position - self.origin.get()));
    }

    /// Abre no centro da parte do gatilho que está à vista.
    pub(crate) fn at_center(&self) {
        self.at.set(self.center.get());
    }

    /// O que vai dentro do gatilho (com `relative`): a medida da caixa dele e
    /// a caixa de tamanho zero no ponto, só com o menu aberto (fechada, ela
    /// pediria um quadro por gatilho a cada rolagem).
    pub(crate) fn layers(&self, open: bool) -> (AnyElement, Option<AnyElement>) {
        let (origin, center) = (self.origin.clone(), self.center.clone());
        let measure = canvas(
            move |bounds, window, _| {
                origin.set(bounds.origin);
                let visible = bounds.intersect(&window.content_mask().bounds);
                center.set(Some(visible.center() - bounds.origin));
            },
            |_, _, _, _| {},
        )
        .absolute()
        .inset_0();
        let marker = || {
            div().absolute().size_0().map(|this| match self.at.get() {
                Some(at) => this.left(at.x).top(at.y),
                None => this
                    .left(crate::kit::relative(0.5))
                    .top(crate::kit::relative(0.5)),
            })
        };
        (
            measure.into_any_element(),
            open.then(|| marker().child(self.reference.measure()).into_any_element()),
        )
    }
}

/// Abre um [`crate::ContextMenu`] num ponto da janela, para conteúdo que não é
/// elemento (as linhas da [`crate::DataTable`]).
#[derive(Clone, Default)]
pub(crate) struct MenuOpener {
    point: ContextPoint,
    /// O do menu no último quadro.
    popover: Rc<RefCell<WeakPopover>>,
}

type WeakPopover = Option<WeakEntity<PopoverState>>;

impl MenuOpener {
    fn popover(&self) -> Option<Entity<PopoverState>> {
        self.popover.borrow().as_ref()?.upgrade()
    }

    pub(crate) fn is_open(&self, cx: &App) -> bool {
        self.popover()
            .is_some_and(|popover| popover.read(cx).is_open())
    }

    /// Abre em `position`, com o primeiro item destacado se foi pelo teclado.
    pub(crate) fn open_at(&self, position: Point<Pixels>, window: &mut Window, cx: &mut App) {
        if let Some(popover) = self.popover() {
            self.point.at_pointer(position);
            popover.update(cx, |state, cx| state.show(window, cx));
        }
    }

    pub(crate) fn close(&self, window: &mut Window, cx: &mut App) {
        if let Some(popover) = self.popover() {
            popover.update(cx, |state, cx| state.dismiss(window, cx));
        }
    }
}

/// O `ContextMenuTrigger`: um bloco em volta do conteúdo que guarda o ponto do
/// clique direito (antes de o popover abrir, que trata o mesmo aperto depois)
/// e desenha nele a caixa de tamanho zero que o menu segue. Sem clique ainda
/// (aberto de início), o ponto é o centro do gatilho. Aberto, o fundo modal
/// do Base UI cobre a janela.
///
/// Pela tecla Menu ou Shift+F10, com o foco em algo dentro do gatilho, o ponto é
/// o centro da parte do gatilho à vista. O Chrome usa o centro do elemento
/// focado; o GPUI não diz a caixa dele, só quem tem o foco.
fn context_trigger(
    id: &ElementId,
    (point, opened_elsewhere): (ContextPoint, bool),
    trigger: AnyElement,
    popover: Entity<PopoverState>,
    open: bool,
    window: &Window,
) -> AnyElement {
    // Para os roteiros: o gatilho responde ao botão direito.
    // Com quem o abra de fora, ele não responde a nada.
    let probe = (!opened_elsewhere)
        .then(|| {
            crate::probe::here_interactive(
                || crate::probe::key(id, "context-trigger"),
                "context-trigger",
                crate::probe::square(),
                Some(if open { 1. } else { 0. }),
            )
        })
        .flatten();
    let (measure, marker) = point.layers(open);
    let record = point.clone();
    div()
        .relative()
        .key_context(CONTEXT_TRIGGER_CONTEXT)
        .on_mouse_down(MouseButton::Right, move |event, _, _| {
            record.at_pointer(event.position);
        })
        .on_action({
            move |_: &OpenContext, window, cx| {
                // Aberto, a tecla é do menu e não o muda de lugar.
                if !popover.read(cx).is_open() {
                    point.at_center();
                    popover.update(cx, |state, cx| state.show(window, cx));
                }
            }
        })
        .child(measure)
        .child(trigger)
        .children(probe)
        .children(marker)
        .when(open, |this| this.child(modal_backdrop(window, None)))
        .into_any_element()
}

impl RenderOnce for Menu {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let view = window.current_view();
        let theme = *cx.theme();
        let level = window.use_keyed_state((self.id.clone(), "level"), cx, |_, cx| Level::new(cx));
        let focus = level.read(cx).focus.clone();
        let id = self.id.clone();
        let entries = self.entries;
        let width = self.width;
        let trigger = self.trigger;
        // `openOnHover`: o estado de hover manda abrir; fechar por clique fora
        // ou Escape volta para ele por `on_open_change`.
        let hover = self
            .open_on_hover
            .then(|| crate::popup::hover_state(self.id.clone(), self.default_open, window, cx));
        let flip = crate::popup::Flip::state(self.id.clone(), window, cx);
        // Aberto ou fechado pelo hover, o popover sincroniza sem chamar o
        // `on_open_change` dele: os ouvintes de `Menu::on_open_change` são
        // avisados aqui, quando o estado do hover muda.
        if let Some(hover) = &hover {
            let open = hover.read(cx).is_open();
            let last = window
                // Nascer aberto não é uma mudança.
                .use_keyed_state((self.id.clone(), "hover-notified"), cx, |_, _| {
                    Rc::new(Cell::new(self.default_open))
                })
                .read(cx)
                .clone();
            if last.replace(open) != open {
                // Depois do quadro: os ouvintes podem mexer em estado que
                // está sendo desenhado agora.
                let notify = self.on_open_change.clone();
                window.defer(cx, move |window, cx| {
                    for notify in &notify {
                        notify(open, window, cx);
                    }
                });
            }
        }
        // Fechado pelo hover, o popover sincroniza sem chamar `on_open_change`:
        // a limpeza acontece aqui.
        if hover
            .as_ref()
            .is_some_and(|hover| !hover.read(cx).is_open())
        {
            flip.reset();
            level.update(cx, |level, cx| level.reset(cx));
        }
        let trigger = match &hover {
            Some(hover) => {
                let hover = hover.clone();
                div()
                    .id((self.id.clone(), "hover-trigger"))
                    .flex()
                    .on_hover(move |hovered, _, cx| {
                        hover.update(cx, |state, cx| {
                            state.hover_trigger(*hovered, HOVER_DELAY, cx)
                        });
                    })
                    .child(trigger)
                    .into_any_element()
            }
            None => trigger,
        };
        let content_hover = hover.clone();
        let trigger_level = level.clone();
        let release_level = level.clone();
        let press = level.read(cx).press.clone();
        // O fundo modal existe aberto pelo aperto, pelo teclado ou de início,
        // nunca pelo hover (`MenuPositioner`: `modal && lastOpenChangeReason
        // !== triggerHover`).
        let modal = hover
            .as_ref()
            .is_none_or(|hover| !hover.read(cx).opened_by_hover());
        // Com `openOnHover`, a caixa do gatilho no último quadro: fora do
        // fundo modal e do clique fora.
        let trigger_box = hover.as_ref().map(|_| {
            window
                .use_keyed_state((self.id.clone(), "trigger-box"), cx, |_, _| {
                    Rc::new(Cell::new(None::<Bounds<Pixels>>))
                })
                .read(cx)
                .clone()
        });
        let trigger_hover = hover.clone();
        let content_trigger = trigger_box.clone();
        let side = flip.side(self.side);
        let viewport = window.viewport_size();
        let max_height = flip.available_height();
        let probe = flip.clone();
        // O estado do popover do `gpui-base`, no mesmo lugar em que ele o
        // guarda (o componente sem estado entra na pilha de ids pelo nome do
        // tipo): o gatilho do Menu abre no `mousedown`, não no clique.
        let default_open = self.default_open;
        // `defaultOpen`: `PopoverState::new(true)` nasceria aberto sem dar o foco
        // ao menu nem guardar quem o tinha. Aberto pela transição comum, ele
        // recebe o teclado e o devolve ao fechar.
        let mut created = false;
        let popover = window.with_id(std::any::type_name::<BasePopover>(), |window| {
            window.use_keyed_state(self.id.clone(), cx, |_, cx| {
                created = true;
                PopoverState::new(false, cx)
            })
        });
        if created && default_open {
            popover.update(cx, |state, cx| state.sync_open(true, window, cx));
        }
        let trigger_id = self.id.clone();
        let full_width = self.full_width;
        let elsewhere = self.opener.is_some();
        let context_point = self.context.then(|| {
            if let Some(opener) = &self.opener {
                opener.popover.replace(Some(popover.downgrade()));
                return opener.point.clone();
            }
            window
                .use_keyed_state((self.id.clone(), "context-point"), cx, |_, _| {
                    ContextPoint::default()
                })
                .read(cx)
                .clone()
        });
        BasePopover::new(self.id)
            .default_open(self.default_open)
            // O `ContextMenu.Trigger` do Base UI é um `<div>` (bloco) em volta
            // do conteúdo; o `Menu.Trigger` é o próprio botão.
            .when(!self.context, |this| this.flex())
            .when(full_width, |this| this.w_full())
            .when_some(self.anchor_to, |this, reference| this.reference(reference))
            // `contextmenu` (botão direito): abre no ponto do clique, contra
            // uma caixa de tamanho zero ali (o `anchor` virtual do
            // `ContextMenuTrigger`).
            .when_some(context_point.as_ref(), |this, point| {
                this.mouse_button(MouseButton::Right)
                    .reference(point.reference.clone())
            })
            .anchor(anchor(side, self.align))
            .on_position(flip.observer(side, self.side_offset, viewport))
            .offset(px(self.side_offset))
            .margin(px(crate::popup::COLLISION_PADDING))
            .track_focus(&focus)
            // Com `openOnHover`, o clique fora é tratado no conteúdo: o aperto
            // no gatilho não conta como fora (ele fixa ou fecha).
            .when_some(hover.as_ref(), |this, hover| {
                this.open(hover.read(cx).is_open()).overlay_closable(false)
            })
            .on_open_change({
                let level = level.downgrade();
                let hover = hover.as_ref().map(Entity::downgrade);
                let notify = self.on_open_change.clone();
                let hover_open = hover.is_some();
                move |open, window, cx| {
                    // Com hover, o aviso sai do estado do hover (acima).
                    if !hover_open {
                        for notify in &notify {
                            notify(*open, window, cx);
                        }
                    }
                    // Aberto pelo teclado (Enter, Espaço ou as setas): o foco
                    // entra no primeiro item, como no Base UI.
                    if *open
                        && window.last_input_was_keyboard()
                        && let Some(level) = level.upgrade()
                    {
                        level.update(cx, |level, _| {
                            if !level.highlight_last {
                                level.highlight_first = true;
                            }
                        });
                    }
                    if let Some(hover) = hover.as_ref().and_then(WeakEntity::upgrade) {
                        // Aberto pelo teclado, o motivo é o do aperto.
                        let open = *open;
                        hover.update(cx, |state, cx| {
                            if open {
                                state.open_by_press(cx)
                            } else {
                                state.close(cx)
                            }
                        });
                    }
                    if !*open {
                        flip.reset();
                        if let Some(level) = level.upgrade() {
                            level.update(cx, |level, cx| level.reset(cx));
                        }
                    }
                }
            })
            .trigger_with(move |open, window, _| {
                if let Some(point) = context_point {
                    return context_trigger(
                        &trigger_id,
                        (point, elsewhere),
                        trigger,
                        popover,
                        open,
                        window,
                    );
                }
                // `modal` do Base UI (padrão do Menu): aberto pelo clique, um
                // fundo invisível cobre a janela; um clique fora só fecha o
                // menu e nada por baixo reage ou rola. Aberto pelo hover, não.
                div()
                    .flex()
                    // Cresce em vez de `w-full`: com largura dada, a caixa não
                    // acompanharia um botão maior que o espaço.
                    .when(full_width, |this| this.flex_grow(1.))
                    .key_context(TRIGGER_CONTEXT)
                    .on_action({
                        let level = trigger_level.clone();
                        move |_: &OpenFirst, window, cx| {
                            level.update(cx, |level, _| level.highlight_first = true);
                            open_from_trigger(window, cx);
                        }
                    })
                    .on_action({
                        let level = trigger_level.clone();
                        move |_: &OpenLast, window, cx| {
                            level.update(cx, |level, _| level.highlight_last = true);
                            open_from_trigger(window, cx);
                        }
                    })
                    // O `Menu.Trigger` do Base UI abre ao apertar (`useClick`
                    // com `event: 'mousedown'`), não ao soltar como o
                    // `Popover`. Parar a propagação tira o clique do
                    // `gpui-base`, que alternaria de novo ao soltar. Aberto, o
                    // fundo modal cobre o gatilho: o aperto fora fecha. Com
                    // `openOnHover`, o estado do hover decide se o aperto
                    // abre, fixa ou fecha, e o popover o segue.
                    .on_mouse_down(MouseButton::Left, {
                        let press = press.clone();
                        let popover = popover.clone();
                        move |_, window, cx| {
                            cx.stop_propagation();
                            match &trigger_hover {
                                Some(hover) => {
                                    hover.update(cx, |state, cx| state.toggle_pinned(cx))
                                }
                                None => popover.update(cx, |state, cx| {
                                    if state.is_open() == open {
                                        state.toggle_open(window, cx);
                                    }
                                }),
                            }
                            // Abrindo: soltar sobre um item depois de 200 ms o
                            // ativa; soltar fora fecha (`cancelOpen`).
                            if open {
                                press.clear();
                            } else {
                                press.start();
                            }
                            cx.notify(view);
                        }
                    })
                    .when(open && press.active(), |this| {
                        this.relative().child(release_outside(
                            press.clone(),
                            release_level.downgrade(),
                            popover.downgrade(),
                        ))
                    })
                    // `data-pressed` no botão enquanto o menu está aberto.
                    .child(crate::button::PressedScope {
                        pressed: open,
                        child: trigger,
                    })
                    .when_some(trigger_box.clone(), |this, trigger_box| {
                        this.relative().child(
                            canvas(
                                move |bounds, _, _| trigger_box.set(Some(bounds)),
                                |_, _, _, _| {},
                            )
                            .absolute()
                            .inset_0(),
                        )
                    })
                    .when(open && modal, |this| {
                        let cutout = trigger_box.and_then(|trigger_box| trigger_box.get());
                        this.child(modal_backdrop(window, cutout))
                    })
                    .into_any_element()
            })
            .content(move |_, window, cx: &mut Context<PopoverState>| {
                let popover = cx.entity().downgrade();
                let close_all: Handler = Rc::new(move |window, cx| {
                    if let Some(popover) = popover.upgrade() {
                        popover.update(cx, |state, cx| state.dismiss(window, cx));
                    }
                });
                let close_outside = close_all.clone();
                let children = render_level(
                    entries,
                    &LevelContext {
                        id: &id,
                        level: &level,
                        root: &level,
                        close_all: &close_all,
                        theme: &theme,
                        hover: content_hover.as_ref(),
                    },
                    window,
                    cx,
                );
                if probe.settled() {
                    level.update(cx, |level, _| level.reveal());
                }
                let popup = div()
                    .flex_shrink_0()
                    .id((id.clone(), "hover-content"))
                    .when_some(content_hover, |this, hover| {
                        let level = level.downgrade();
                        this.on_hover(move |hovered, _, cx| {
                            hover.update(cx, |state, cx| state.hover_content(*hovered, cx));
                        })
                        .on_mouse_down_out(move |event, window, cx| {
                            let on_trigger = content_trigger
                                .as_ref()
                                .and_then(|trigger| trigger.get())
                                .is_some_and(|trigger| trigger.contains(&event.position));
                            let in_submenu = level.upgrade().is_some_and(|level| {
                                inside_open_submenu(&level, event.position, cx)
                            });
                            if !on_trigger && !in_submenu {
                                close_outside(window, cx);
                            }
                        })
                    })
                    .child(menu_body(
                        &id,
                        &level,
                        children,
                        MenuBodyOptions {
                            width,
                            max_height: max_height.map(|h| match side {
                                Side::Left | Side::Right => (h - 2.).max(0.),
                                _ => h,
                            }),
                            close_on_outside: None,
                        },
                        &theme,
                        cx,
                    ));
                div()
                    // gpui: o posicionador limita a caixa inteira à margem da
                    // janela. No coss o limite é do conteúdo; as bordas do
                    // popup podem avançar no lado oposto ao gatilho.
                    .when_some(max_height, |this, height| match side {
                        Side::Bottom => this.max_h(px(height)),
                        Side::Top => this.max_h(px(height)).flex().flex_col().justify_end(),
                        _ => this,
                    })
                    .child(popup)
                    .child(probe.probe())
                    // O `MenuPopup` do coss não tem transição: aparece de uma
                    // vez. Só o primeiro quadro, em que o lado e a altura ainda
                    // não foram decididos, fica invisível.
                    .when(!probe.settled(), |this| this.opacity(0.))
            })
    }
}
