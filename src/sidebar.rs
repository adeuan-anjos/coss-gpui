//! Sidebar — `apps/ui/registry/default/ui/sidebar.tsx` do coss ui.
//!
//! A coluna na extremidade do app: aberta (`w-64`, ícone e texto) ou recolhida,
//! numa faixa de ícones de 48 px (`collapsible="icon"`) ou fora da vista
//! (`"offcanvas"`). O [`SidebarHandle`] é o `useSidebar`: guarda o estado e
//! abre ou fecha de qualquer lugar.
//!
//! ```ignore
//! let sidebar = SidebarHandle::new("app", window, cx);
//! SidebarProvider::new(&sidebar)
//!     .child(
//!         Sidebar::new(&sidebar)
//!             .collapsible(SidebarCollapsible::Icon)
//!             .child(SidebarHeader::new().child(/* logo */))
//!             .child(SidebarContent::new("nav").child(SidebarGroup::new().child(/* menu */)))
//!             .child(SidebarFooter::new().child(/* usuário */)),
//!     )
//!     .child(SidebarInset::new().child(SidebarTrigger::new(&sidebar)));
//! ```
//!
//! | Classe do original | Aqui |
//! |---|---|
//! | `fixed inset-y-0 z-10 h-svh w-(--sidebar-width) transition-[left,right,width] duration-200 ease-linear` e o vão `sidebar-gap` (`relative w-(--sidebar-width) bg-transparent transition-[width]`) | uma caixa só na linha do [`SidebarProvider`]: a largura do vão e a da coluna andam juntas (200 ms, linear) |
//! | `left-[calc(var(--sidebar-width)*-1)]` / `right-[calc(var(--sidebar-width)*-1)]` | `offcanvas`: a coluna continua com a largura inteira e sai pela borda |
//! | `group-data-[collapsible=icon]:w-(--sidebar-width-icon)` | 48 px |
//! | `transition-[width,height,padding]` do botão | 150 ms com a curva do Tailwind, até `size-8! p-2!` (`lg`: `p-0!`) |
//! | `event.key === "b" && (metaKey \|\| ctrlKey)` na janela | o mesmo, depois das ações: um campo que use Ctrl+B (negrito) fica com a tecla |
//!
//! Recolhida em ícones, o `SidebarContent` do original corta o que passa da
//! altura (`overflow-hidden`) e os últimos botões somem; aqui ele rola, sem
//! barra. Aberta, com rolagem, as linhas deixam livre o espaço da barra.
//!
//! ## SidebarMenuAction
//!
//! O botão de ação de uma linha de menu (o "…" ou a seta que abre o menu).
//!
//! `flex aspect-square w-5 items-center justify-center rounded-lg p-0
//! text-sidebar-foreground ring-sidebar-ring transition-transform
//! hover:bg-sidebar-accent hover:text-sidebar-accent-foreground
//! focus-visible:ring-2 [&>svg:not([class*='size-'])]:size-4`.
//!
//! Com 20 px, ele cabe numa linha de texto `text-sm` (20 px) sem mudar a
//! altura dela. O `absolute top-1.5 right-1` do original é a posição dentro
//! do `SidebarMenuItem`; aqui quem usa decide onde ele fica, e os métodos de
//! estilo fazem o papel do `className` (por exemplo `-me-0.5`, a margem
//! negativa que o coss usa para alinhar ícones de tamanhos diferentes).
//!
//! - [`SidebarMenuAction::show_on_hover`] é o `showOnHover` do coss
//!   (`group-hover/menu-item:opacity-100 group-focus-within/menu-item:opacity-100
//!   data-[state=open]:opacity-100 md:opacity-0`): aparece e some sem
//!   transição (o original só tem `transition-transform`).
//! - Gatilho de um Menu aberto: o Base UI marca o botão
//!   (`data-popup-open`) e, no navegador, o ponteiro continua sobre ele, então
//!   o `hover:bg-sidebar-accent` fica à vista enquanto o menu está aberto. No
//!   GPUI o fundo do menu tira o hover; o botão lê a marca do Menu e mantém o
//!   mesmo visual de hover.
//! - [`SidebarMenuAction::slide_in`] **não existe no coss** (extensão do
//!   coss-gpui): em vez de só aparecer, o botão abre o próprio espaço,
//!   empurrando o que está antes dele (o horário de uma conversa), em 150 ms
//!   com a curva do `transition` do Tailwind.

use std::cell::RefCell;
use std::panic::Location;
use std::rc::{Rc, Weak};
use std::time::Duration;

use crate::button::{Button, ButtonSize, ButtonVariant};
use crate::context::{Provider, current};
use crate::hover_group::HoverGroup;
use crate::icon::{Icon, IconName};
use crate::kit::{
    AbsoluteLength, AnyElement, App, ClickEvent, DefiniteLength, Div, ElementId, Entity,
    InteractiveElement as _, IntoElement, Length, ParentElement, RenderOnce, SharedString,
    StatefulInteractiveElement as _, StyleRefinement, Styled, Subscription, WeakEntity, Window,
    base::StyledExt as _, div, prelude::FluentBuilder as _, px,
};
use crate::popup::{Align, Side};
use crate::scroll_area::ScrollArea;
use crate::separator::Separator;
use crate::style::{TRANSITION, Transition, ease, focus_visible_shadows, ring_2};
use crate::theme::{ActiveTheme, radius};
use crate::tooltip::Tooltip;

/// `SIDEBAR_WIDTH` (`16rem`).
pub const SIDEBAR_WIDTH: f32 = 256.;

/// `SIDEBAR_WIDTH_ICON` (`3rem`).
pub const SIDEBAR_WIDTH_ICON: f32 = 48.;

/// `duration-200` da largura e do rótulo dos grupos.
const PANEL_TRANSITION: Duration = Duration::from_millis(200);

/// `ease-linear`.
fn linear(t: f32) -> f32 {
    t
}

/// Lado do botão (`w-5`).
pub const MENU_ACTION_SIZE: f32 = 20.;

type ClickHandler = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

type OpenChangeFn = dyn Fn(bool, &mut Window, &mut App);
type OpenChange = Rc<OpenChangeFn>;

struct SidebarState {
    open: bool,
    /// O aviso do [`SidebarProvider`], que é quem o guarda: guardado aqui, um
    /// aviso com o [`SidebarHandle`] dentro prenderia o estado (e o atalho) na
    /// memória para sempre.
    on_open_change: Option<Weak<OpenChangeFn>>,
    _shortcut: Subscription,
}

/// O estado da Sidebar (`useSidebar`): aberta ou recolhida. Enquanto existe,
/// Ctrl+B (Cmd+B no Mac) a abre ou recolhe.
#[derive(Clone)]
pub struct SidebarHandle {
    id: ElementId,
    state: Entity<SidebarState>,
}

impl SidebarHandle {
    /// O estado guardado com este id; começa aberta (`defaultOpen`).
    pub fn new(id: impl Into<ElementId>, window: &mut Window, cx: &mut App) -> Self {
        Self::with_default_open(id, true, window, cx)
    }

    /// `defaultOpen`: o estado da primeira vez (por exemplo, o que o app
    /// guardou em [`SidebarProvider::on_open_change`], o cookie do original).
    pub fn with_default_open(
        id: impl Into<ElementId>,
        open: bool,
        window: &mut Window,
        cx: &mut App,
    ) -> Self {
        let id: ElementId = id.into();
        let own = window.window_handle();
        let state = window.use_keyed_state((id.clone(), "sidebar"), cx, |_, cx| {
            let weak: WeakEntity<SidebarState> = cx.weak_entity();
            let app: &mut App = cx;
            // Depois das ações, e só sem nenhuma: o negrito de um campo de
            // texto fica com o Ctrl+B dele.
            let shortcut = app.observe_keystrokes(move |event, window, cx| {
                let keys = &event.keystroke.modifiers;
                if event.action.is_none()
                    && window.window_handle() == own
                    && event.keystroke.key == "b"
                    && (keys.control || keys.platform)
                    && !keys.shift
                    && !keys.alt
                    && let Some(state) = weak.upgrade()
                {
                    let open = !state.read(cx).open;
                    set_open(&state, open, window, cx);
                }
            });
            SidebarState {
                open,
                on_open_change: None,
                _shortcut: shortcut,
            }
        });
        Self { id, state }
    }

    pub fn is_open(&self, cx: &App) -> bool {
        self.state.read(cx).open
    }

    /// `setOpen`.
    pub fn set_open(&self, open: bool, window: &mut Window, cx: &mut App) {
        set_open(&self.state, open, window, cx);
    }

    /// `toggleSidebar`.
    pub fn toggle(&self, window: &mut Window, cx: &mut App) {
        self.set_open(!self.is_open(cx), window, cx);
    }
}

fn set_open(state: &Entity<SidebarState>, open: bool, window: &mut Window, cx: &mut App) {
    if state.read(cx).open == open {
        return;
    }
    state.update(cx, |state, cx| {
        state.open = open;
        cx.notify();
    });
    window.refresh();
    let listener = state
        .read(cx)
        .on_open_change
        .as_ref()
        .and_then(Weak::upgrade);
    if let Some(listener) = listener {
        listener(open, window, cx);
    }
}

/// O que as peças leem da Sidebar em volta (`group-data-[collapsible=icon]:`).
/// Fora de uma, valem os da Sidebar aberta.
#[derive(Clone, Copy, Default)]
struct Scope {
    /// Recolhida em ícones.
    icon: bool,
    /// 0 aberta, 1 recolhida: 200 ms linear (o rótulo dos grupos).
    panel: f32,
    /// O mesmo em 150 ms com a curva do Tailwind (os botões).
    button: f32,
}

fn scope() -> Scope {
    current::<Scope>().map(|scope| *scope).unwrap_or_default()
}

/// SidebarProvider: a linha com a Sidebar e o conteúdo (`flex min-h-svh
/// w-full`; aqui, a altura do pai).
#[derive(IntoElement)]
pub struct SidebarProvider {
    handle: SidebarHandle,
    on_open_change: Option<OpenChange>,
    children: Vec<AnyElement>,
}

impl SidebarProvider {
    pub fn new(handle: &SidebarHandle) -> Self {
        Self {
            handle: handle.clone(),
            on_open_change: None,
            children: Vec::new(),
        }
    }

    /// `onOpenChange`: avisa ao abrir e ao recolher (para guardar o estado).
    pub fn on_open_change(
        mut self,
        listener: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_open_change = Some(Rc::new(listener));
        self
    }
}

impl ParentElement for SidebarProvider {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for SidebarProvider {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let listener = self.on_open_change;
        // Vive enquanto o provedor estiver na tela.
        let kept =
            window.use_keyed_state((self.handle.id.clone(), "sidebar-listener"), cx, |_, _| {
                None::<OpenChange>
            });
        self.handle.state.update(cx, |state, _| {
            state.on_open_change = listener.as_ref().map(Rc::downgrade)
        });
        kept.update(cx, |kept, _| *kept = listener);
        div().flex().size_full().min_h_0().children(self.children)
    }
}

/// `side` da Sidebar.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SidebarSide {
    #[default]
    Left,
    Right,
}

/// `collapsible` da Sidebar.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SidebarCollapsible {
    /// Recolhida, sai pela borda.
    #[default]
    Offcanvas,
    /// Recolhida, vira a faixa de ícones de 48 px.
    Icon,
    /// Não recolhe.
    None,
}

/// Sidebar, variante `sidebar`.
#[derive(IntoElement)]
pub struct Sidebar {
    handle: SidebarHandle,
    side: SidebarSide,
    collapsible: SidebarCollapsible,
    width: f32,
    children: Vec<AnyElement>,
}

impl Sidebar {
    pub fn new(handle: &SidebarHandle) -> Self {
        Self {
            handle: handle.clone(),
            side: SidebarSide::Left,
            collapsible: SidebarCollapsible::Offcanvas,
            width: SIDEBAR_WIDTH,
            children: Vec::new(),
        }
    }

    pub fn side(mut self, side: SidebarSide) -> Self {
        self.side = side;
        self
    }

    pub fn collapsible(mut self, collapsible: SidebarCollapsible) -> Self {
        self.collapsible = collapsible;
        self
    }

    /// `--sidebar-width`: a largura aberta (padrão [`SIDEBAR_WIDTH`]).
    pub fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }
}

impl ParentElement for Sidebar {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Sidebar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = self.handle.id.clone();
        if self.collapsible == SidebarCollapsible::None {
            return surface(div(), cx)
                .h_full()
                .flex_none()
                .w(px(self.width))
                .children(self.children);
        }
        let collapsed = !self.handle.is_open(cx);
        let target = if collapsed { 1. } else { 0. };
        let motion = window
            .use_keyed_state((id.clone(), "sidebar-motion"), cx, move |_, _| {
                Rc::new(RefCell::new([
                    Transition::at(target, PANEL_TRANSITION, Duration::ZERO, linear),
                    Transition::at(target, TRANSITION, Duration::ZERO, ease),
                ]))
            })
            .read(cx)
            .clone();
        let now = crate::clock::instant();
        let reduce = cx.reduce_motion();
        let [panel, button] = {
            let mut motion = motion.borrow_mut();
            for part in motion.iter_mut() {
                part.set_motion(target, now, reduce);
            }
            if motion.iter().any(|part| part.running(now)) {
                window.request_animation_frame();
            }
            [motion[0].value(now), motion[1].value(now)]
        };
        let icon = self.collapsible == SidebarCollapsible::Icon;
        let closed = if icon { SIDEBAR_WIDTH_ICON } else { 0. };
        // A largura na linha; a coluna em si só encolhe em ícones.
        let width = self.width + (closed - self.width) * panel;
        let column = if icon { width } else { self.width };
        let scope = if icon {
            Scope {
                icon: collapsed,
                panel,
                button,
            }
        } else {
            Scope::default()
        };
        let border = cx.theme().border;
        let left = self.side == SidebarSide::Left;
        let inner = surface(div(), cx)
            .absolute()
            .top_0()
            .bottom_0()
            .w(px(column))
            // Fora da vista, a coluna sai pela borda do lado dela.
            .map(|this| {
                if left {
                    this.right_0().border_r_1()
                } else {
                    this.left_0().border_l_1()
                }
            })
            .border_color(border)
            // Fora da vista, também fora do Tab e do leitor de tela.
            .when(!icon && panel >= 1., |this| this.invisible())
            .children(self.children);
        div()
            .relative()
            .h_full()
            .flex_none()
            .w(px(width))
            .overflow_hidden()
            .child(Provider::new(scope, inner.into_any_element()))
            .children(crate::probe::here(
                || crate::probe::key(&id, "sidebar"),
                "sidebar",
                crate::probe::square(),
                Some(width),
            ))
    }
}

/// SidebarTrigger: o botão que abre e recolhe (`Button` `ghost` de 28 px com
/// o `PanelLeftIcon`).
#[derive(IntoElement)]
pub struct SidebarTrigger {
    handle: SidebarHandle,
    id: SharedString,
}

impl SidebarTrigger {
    /// Uma Sidebar pode ter vários: cada lugar do código que cria um dá um
    /// botão próprio. Criados num laço, precisam do [`Self::id`].
    #[track_caller]
    pub fn new(handle: &SidebarHandle) -> Self {
        Self {
            handle: handle.clone(),
            id: Location::caller().to_string().into(),
        }
    }

    /// O que o separa dos outros botões da mesma Sidebar.
    pub fn id(mut self, id: impl Into<SharedString>) -> Self {
        self.id = id.into();
        self
    }
}

impl RenderOnce for SidebarTrigger {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let handle = self.handle;
        let id = handle.id.clone();
        crate::probe::wrap(
            // `size="icon"` com `size-7`: o `icon-sm`.
            Button::new((id.clone(), self.id))
                .variant(ButtonVariant::Ghost)
                .size(ButtonSize::IconSm)
                .icon(IconName::PanelLeft)
                .accessibility_label("Toggle Sidebar")
                .on_click(move |_, window, cx| handle.toggle(window, cx)),
            move || crate::probe::key(&id, "sidebar-trigger"),
            "sidebar-trigger",
            None,
            true,
        )
    }
}

/// SidebarInset: o conteúdo ao lado (`relative flex w-full flex-1 flex-col
/// bg-background`).
#[derive(IntoElement, Default)]
pub struct SidebarInset {
    children: Vec<AnyElement>,
}

impl SidebarInset {
    pub fn new() -> Self {
        Self::default()
    }
}

impl ParentElement for SidebarInset {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for SidebarInset {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        div()
            .relative()
            .flex()
            .flex_1()
            .min_w_0()
            .h_full()
            .flex_col()
            .bg(cx.theme().background)
            .children(self.children)
    }
}

/// `flex flex-col gap-2 p-2`, do SidebarHeader e do SidebarFooter.
fn bar(children: Vec<AnyElement>) -> Div {
    div()
        .flex()
        .flex_col()
        .flex_shrink_0()
        .gap(px(8.))
        .p(px(8.))
        .children(children)
}

/// SidebarHeader: o alto, fora da rolagem (`flex flex-col gap-2 p-2`).
#[derive(IntoElement, Default)]
pub struct SidebarHeader {
    children: Vec<AnyElement>,
}

impl SidebarHeader {
    pub fn new() -> Self {
        Self::default()
    }
}

impl ParentElement for SidebarHeader {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for SidebarHeader {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        bar(self.children)
    }
}

/// SidebarFooter: o pé, fora da rolagem (`flex flex-col gap-2 p-2`).
#[derive(IntoElement, Default)]
pub struct SidebarFooter {
    children: Vec<AnyElement>,
}

impl SidebarFooter {
    pub fn new() -> Self {
        Self::default()
    }
}

impl ParentElement for SidebarFooter {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for SidebarFooter {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        bar(self.children)
    }
}

/// SidebarSeparator (`mx-2 w-auto bg-sidebar-border`). Os métodos de estilo
/// fazem o papel do `className`: `mx(px(0.))` leva a linha às bordas.
#[derive(IntoElement, Default)]
pub struct SidebarSeparator {
    style: StyleRefinement,
}

impl SidebarSeparator {
    pub fn new() -> Self {
        Self::default()
    }
}

impl Styled for SidebarSeparator {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for SidebarSeparator {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        Separator::horizontal()
            .color(cx.theme().sidebar_border)
            .w_auto()
            .mx(px(8.))
            .refine_style(&self.style)
    }
}

/// SidebarContent: os grupos, na área que rola entre o alto e o pé
/// (`ScrollArea` `min-h-0 flex-1 fill scrollFade` com `flex h-full flex-col
/// gap-2`).
#[derive(IntoElement)]
pub struct SidebarContent {
    id: ElementId,
    children: Vec<AnyElement>,
}

impl SidebarContent {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            children: Vec::new(),
        }
    }
}

impl ParentElement for SidebarContent {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for SidebarContent {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        // O `p-2` dos grupos já deixa 8 dos 10 px do espaço da barra.
        const GUTTER_LEFT: f32 = crate::scroll_area::GUTTER - 8.;
        div().flex_1().min_h_0().w_full().child(
            ScrollArea::new(self.id)
                .vertical(true)
                .fill(true)
                .scroll_fade(true)
                .surface(cx.theme().sidebar)
                .scrollbar_gutter(true)
                .gutter_size(GUTTER_LEFT)
                .no_bar(scope().icon)
                .child(
                    div()
                        .flex()
                        .flex_grow(1.)
                        .flex_col()
                        .gap(px(8.))
                        .children(self.children),
                ),
        )
    }
}

/// SidebarMenuAction.
#[derive(IntoElement)]
pub struct SidebarMenuAction {
    id: ElementId,
    icon: IconName,
    accessibility_label: Option<SharedString>,
    on_click: Option<ClickHandler>,
    show_on_hover: Option<HoverGroup>,
    slide_in: bool,
    style: StyleRefinement,
}

impl SidebarMenuAction {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            icon: IconName::Ellipsis,
            accessibility_label: None,
            on_click: None,
            show_on_hover: None,
            slide_in: false,
            style: StyleRefinement::default(),
        }
    }

    /// Ícone de 16 px (`size-4`).
    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = icon;
        self
    }

    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }

    /// `showOnHover`: só aparece com o hover ou o foco do teclado na linha
    /// `group` ou com um menu dela aberto. Escondido, continua no lugar e
    /// alcançável pelo Tab, como o `opacity-0` do original.
    pub fn show_on_hover(mut self, group: &HoverGroup) -> Self {
        self.show_on_hover = Some(group.clone());
        self
    }

    /// Extensão (não existe no coss): com [`Self::show_on_hover`], em vez de
    /// só aparecer, abre o próprio espaço (largura de 0 até o botão com as
    /// margens) em 150 ms. Com movimento reduzido, aparece sem deslizar.
    pub fn slide_in(mut self) -> Self {
        self.slide_in = true;
        self
    }
}

/// Os métodos de estilo fazem o papel do `className` (margens de
/// alinhamento, por exemplo).
impl Styled for SidebarMenuAction {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// Uma margem em px (as outras unidades contam como zero).
fn margin_px(length: Option<Length>) -> f32 {
    match length {
        Some(Length::Definite(DefiniteLength::Absolute(AbsoluteLength::Pixels(value)))) => {
            f32::from(value)
        }
        _ => 0.,
    }
}

impl RenderOnce for SidebarMenuAction {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        // `group-data-[collapsible=icon]:hidden`.
        if scope().icon {
            return div().into_any_element();
        }
        let theme = *cx.theme();
        let hover_bg = theme.sidebar_accent;
        let hover_fg = theme.sidebar_accent_foreground;
        let on_click = self.on_click;
        // Gatilho de um Menu aberto: fica com o visual de hover.
        let open = crate::button::take_trigger_pressed();
        let visible = self
            .show_on_hover
            .as_ref()
            .is_none_or(|group| group.active(window, cx));
        let span = MENU_ACTION_SIZE
            + margin_px(self.style.margin.left)
            + margin_px(self.style.margin.right);
        let button = crate::kit::base::Button::new(self.id.clone())
            .when_some(self.accessibility_label, |this, label| {
                this.accessibility_label(label)
            })
            .flex()
            .flex_shrink_0()
            .items_center()
            .justify_center()
            .size(px(MENU_ACTION_SIZE))
            .rounded(px(radius::LG))
            .text_color(theme.sidebar_foreground)
            .when(open, |this| this.bg(hover_bg).text_color(hover_fg))
            .cursor_pointer()
            .hover(move |s| s.bg(hover_bg).text_color(hover_fg))
            .when_some(on_click, |this, on_click| {
                this.on_click(move |event, window, cx| on_click(event, window, cx))
            })
            .refine_style(&self.style)
            .child(Icon::new(self.icon).size(16.));
        let button = focus_visible_shadows(button, ring_2(theme.sidebar_ring));

        if self.show_on_hover.is_none() || !self.slide_in {
            // `opacity-0` / `opacity-100`, sem transição.
            return button
                .when(!visible, |this| this.opacity(0.))
                .into_any_element();
        }

        let target = if visible { 1. } else { 0. };
        let slide = window
            .use_keyed_state((self.id.clone(), "slide"), cx, move |_, _| {
                Rc::new(std::cell::RefCell::new(Transition::at(
                    target,
                    TRANSITION,
                    Duration::ZERO,
                    ease,
                )))
            })
            .read(cx)
            .clone();
        let now = crate::clock::instant();
        let t = {
            let mut slide = slide.borrow_mut();
            if cx.reduce_motion() {
                *slide = Transition::at(target, TRANSITION, Duration::ZERO, ease);
            }
            slide.set(target, now);
            if slide.running(now) {
                window.request_animation_frame();
            }
            slide.value(now)
        };
        // A largura cresce de 0 até o botão com as margens; cortado só
        // enquanto anda, para o anel de foco aparecer inteiro.
        div()
            .flex_none()
            .flex()
            .justify_end()
            .w(px(span * t))
            .when(t < 1., |this| this.overflow_hidden())
            .opacity(t)
            .child(button)
            .into_any_element()
    }
}

/// SidebarGroupLabel: o título de um grupo de linhas
/// (`flex h-8 shrink-0 items-center rounded-lg px-2 font-medium
/// text-sidebar-foreground text-xs`). Na Sidebar recolhida em ícones, some e
/// o grupo sobe para o lugar dele (`-mt-8 opacity-0`, 200 ms linear).
///
/// Não portados: o anel de foco (o rótulo do original não é focável sem
/// `render`) e `[&>svg]:size-4` (o texto vem de fora, sem ícone).
#[derive(IntoElement)]
pub struct SidebarGroupLabel {
    text: SharedString,
}

impl SidebarGroupLabel {
    /// Altura (`h-8`).
    pub const HEIGHT: f32 = 32.;

    pub fn new(text: impl Into<SharedString>) -> Self {
        Self { text: text.into() }
    }
}

impl RenderOnce for SidebarGroupLabel {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let t = scope().panel;
        div()
            .mt(px(-Self::HEIGHT * t))
            .opacity(1. - t)
            .flex()
            .h(px(Self::HEIGHT))
            .flex_shrink_0()
            .items_center()
            .rounded(px(radius::LG))
            .px(px(8.))
            .font_weight(crate::kit::FontWeight::MEDIUM)
            .text_color(theme.sidebar_foreground)
            .text_size(px(12.))
            .line_height(px(16.))
            .child(self.text)
    }
}

/// O fundo da Sidebar (`data-slot="sidebar-inner"`: `flex h-full w-full
/// flex-col bg-sidebar`, com `text-sidebar-foreground` do `Sidebar`). Quem
/// põe uma coluna de Sidebar dentro de outra superfície (o
/// [`crate::DialogPopup::sidebar`]) pinta com esta função.
pub(crate) fn surface(element: Div, cx: &App) -> Div {
    let theme = cx.theme();
    element
        .flex()
        .flex_col()
        .bg(theme.sidebar)
        .text_color(theme.sidebar_foreground)
}

/// SidebarGroup (`relative flex w-full min-w-0 flex-col p-2`). Os métodos de
/// estilo fazem o papel do `className`: `mt_auto()` leva o grupo ao pé do
/// [`SidebarContent`].
#[derive(IntoElement, Default)]
pub struct SidebarGroup {
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

impl SidebarGroup {
    pub fn new() -> Self {
        Self::default()
    }
}

impl Styled for SidebarGroup {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl ParentElement for SidebarGroup {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for SidebarGroup {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .relative()
            .flex()
            .w_full()
            .min_w_0()
            .flex_col()
            .p(px(8.))
            .refine_style(&self.style)
            .children(self.children)
    }
}

/// SidebarMenu (`flex w-full min-w-0 flex-col gap-1`); cada filho é um
/// `SidebarMenuItem` (`group/menu-item relative`).
#[derive(IntoElement, Default)]
pub struct SidebarMenu {
    children: Vec<AnyElement>,
}

impl SidebarMenu {
    pub fn new() -> Self {
        Self::default()
    }
}

impl ParentElement for SidebarMenu {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for SidebarMenu {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .flex()
            .w_full()
            .min_w_0()
            .flex_col()
            .gap(px(4.))
            .children(
                self.children
                    .into_iter()
                    .map(|child| div().relative().child(child)),
            )
    }
}

/// `size` do `SidebarMenuButton`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SidebarMenuButtonSize {
    /// `h-8 text-sm`.
    #[default]
    Default,
    /// `h-12 text-sm`.
    Lg,
    /// `h-7 text-xs`.
    Sm,
}

/// SidebarMenuButton, variante `default`: `flex w-full items-center gap-2
/// overflow-hidden rounded-lg p-2 text-left text-sm ring-sidebar-ring
/// hover:bg-sidebar-accent hover:text-sidebar-accent-foreground
/// focus-visible:ring-2 active:bg-sidebar-accent
/// active:text-sidebar-accent-foreground data-[active=true]:bg-sidebar-accent
/// data-[active=true]:font-medium
/// data-[active=true]:text-sidebar-accent-foreground [&>span:last-child]:truncate
/// [&>svg:not([class*='size-'])]:size-4 [&>svg]:shrink-0`.
///
/// Na Sidebar recolhida em ícones, encolhe até 32 × 32 (`size-8! p-2!`;
/// `lg`: `p-0!`) em 150 ms, e o texto fica cortado.
///
/// Não portados: a variante `outline` e
/// `group-has-data-[sidebar=menu-action]/menu-item:pe-8`.
#[derive(IntoElement)]
pub struct SidebarMenuButton {
    id: ElementId,
    icon: Option<IconName>,
    leading: Option<AnyElement>,
    label: SharedString,
    content: Option<AnyElement>,
    tooltip: Option<SharedString>,
    active: bool,
    size: SidebarMenuButtonSize,
    on_click: Option<ClickHandler>,
}

impl SidebarMenuButton {
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            icon: None,
            leading: None,
            label: label.into(),
            content: None,
            tooltip: None,
            active: false,
            size: SidebarMenuButtonSize::Default,
            on_click: None,
        }
    }

    /// Ícone de 16 px antes do texto.
    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Outro elemento no lugar do ícone (a logo ou o avatar de 32 px de um
    /// botão `lg`): o que fica à vista com a Sidebar recolhida.
    pub fn leading(mut self, element: impl IntoElement) -> Self {
        self.leading = Some(element.into_any_element());
        self
    }

    /// Outro conteúdo no lugar do texto (nome e e-mail em duas linhas). O
    /// `label` continua sendo o nome para o leitor de tela.
    pub fn content(mut self, element: impl IntoElement) -> Self {
        self.content = Some(element.into_any_element());
        self
    }

    /// `tooltip`: a dica ao lado do botão, só com a Sidebar recolhida em
    /// ícones.
    pub fn tooltip(mut self, text: impl Into<SharedString>) -> Self {
        self.tooltip = Some(text.into());
        self
    }

    /// `isActive`.
    pub fn active(mut self, active: bool) -> Self {
        self.active = active;
        self
    }

    pub fn size(mut self, size: SidebarMenuButtonSize) -> Self {
        self.size = size;
        self
    }

    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for SidebarMenuButton {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let accent = theme.sidebar_accent;
        let accent_fg = theme.sidebar_accent_foreground;
        let (height, text, line) = match self.size {
            SidebarMenuButtonSize::Default => (32., 14., 20.),
            SidebarMenuButtonSize::Lg => (48., 14., 20.),
            SidebarMenuButtonSize::Sm => (28., 12., 16.),
        };
        // `group-data-[collapsible=icon]:size-8! p-2!` (`lg`: `p-0!`).
        let scope = scope();
        let t = scope.button;
        let height = height + (32. - height) * t;
        let padding = match self.size {
            SidebarMenuButtonSize::Lg => 8. * (1. - t),
            _ => 8.,
        };
        let on_click = self.on_click;
        let id = self.id.clone();
        let active = self.active;
        // Gatilho de um Menu aberto (`data-[state=open]:hover:bg-sidebar-accent`):
        // o fundo do menu tira o hover, e o botão o mantém.
        let open = crate::button::take_trigger_pressed();
        let button = crate::kit::base::Button::new(self.id)
            .accessibility_label(self.label.clone())
            .relative()
            .children(crate::probe::here_interactive(
                || crate::probe::key(&id, "sidebar-menu-button"),
                "sidebar-menu-button",
                crate::probe::square(),
                Some(if active { 1. } else { 0. }),
            ))
            .flex()
            .w_full()
            .h(px(height))
            .items_center()
            .justify_start() // text-left
            .gap(px(8.))
            .overflow_hidden()
            .rounded(px(radius::LG))
            .p(px(padding))
            .text_size(px(text))
            .line_height(px(line))
            .cursor_pointer()
            .when(self.active, |this| {
                this.bg(accent)
                    .font_weight(crate::kit::FontWeight::MEDIUM)
                    .text_color(accent_fg)
            })
            .when(open, |this| this.bg(accent).text_color(accent_fg))
            .hover(move |s| s.bg(accent).text_color(accent_fg))
            .active(move |s| s.bg(accent).text_color(accent_fg))
            .when_some(on_click, |this, on_click| {
                this.on_click(move |event, window, cx| on_click(event, window, cx))
            })
            .when_some(
                self.icon.filter(|_| self.leading.is_none()),
                |this, icon| this.child(div().flex_shrink_0().child(Icon::new(icon).size(16.))),
            )
            .when_some(self.leading, |this, leading| {
                this.child(div().flex_shrink_0().child(leading))
            })
            .child(match self.content {
                Some(content) => div().flex_1().min_w_0().overflow_hidden().child(content),
                None => div().flex_1().min_w_0().truncate().child(self.label),
            });
        let button = focus_visible_shadows(button, ring_2(theme.sidebar_ring));
        let button = match self.tooltip {
            Some(tooltip) => Tooltip::new((id, "sidebar-tooltip"), button)
                .content(tooltip)
                .side(Side::Right)
                .align(Align::Center)
                .full_width()
                // `hidden={state !== "collapsed"}`.
                .disabled(!scope.icon)
                .into_any_element(),
            None => button.into_any_element(),
        };
        // Da largura do pai (`w-full`) até 32 px: com base de 32 e
        // `flex-grow` abaixo de 1, o botão leva essa fração do que sobra.
        // Recolhida, a borda da coluna deixa 31 px para os 32 do botão: a largura
        // mínima leva junto quem o embrulha (o gatilho do Menu).
        div().flex().w_full().min_w(px(32.)).child(
            div()
                .flex_basis(px(32.))
                .flex_grow(1. - t)
                .flex_shrink(0.)
                .min_w_0()
                .child(button),
        )
    }
}
