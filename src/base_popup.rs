//! O popup e o popover sem estilo que os componentes usam.
//!
//! Partem do `Popup`, do `Popover` e do posicionamento por canto do
//! `gpui-base` 0.11 (GPUI Kit, Apache-2.0; veja `THIRD_PARTY_NOTICES.md`), com
//! o que o Base UI faz e o Kit não oferece:
//!
//! - [`PopupReference`]: o `anchor` do Base UI, um popup posicionado contra a
//!   caixa de outro elemento;
//! - `margin`: a distância até a borda da janela (o `collisionPadding`);
//! - `pass_scroll`: o popup tapa o que cobre, mas deixa a roda do mouse passar;
//! - o gatilho alterna no clique (apertar e soltar), e o aperto que fecha o
//!   popover não o abre de novo.
//!
//! O estado de aberto e do foco (`PopoverState`) é o do Kit.

use std::cell::{Cell, RefCell};
use std::rc::{Rc, Weak};

use crate::kit::base::{
    DeferredPopover, GlobalState, LayoutDirection, POPUP_PRIORITY, PopoverState, ResolvedPosition,
    StyledExt as _, actions::Confirm, logical_anchor,
};
use crate::kit::{
    Anchor, AnyElement, App, Bounds, ClickEvent, Context, Decorations, Display, Div, Edges,
    Element, ElementId, Entity, EntityId, FocusHandle, Focusable as _, Global, GlobalElementId,
    HitboxBehavior, InspectorElementId, InteractiveElement, Interactivity, IntoElement, LayoutId,
    MouseButton, MouseDownEvent, ParentElement, Pixels, Point, Position, RenderOnce, Role, Size,
    StatefulInteractiveElement, Style, StyleRefinement, Styled, WeakEntity, Window, canvas,
    deferred, div, point, prelude::FluentBuilder as _, px,
};

/// Distância padrão entre um popup e a borda da janela.
const WINDOW_MARGIN: Pixels = px(8.);
const CONTEXT: &str = "Popover";
const CONTENT_CONTEXT: &str = "PopoverContent";

/// Os popups abertos, na ordem em que abriram: um popover com outro aberto por
/// dentro não fecha com o aperto dado nesse outro. O Kit guarda uma lista
/// igual, mas só ele a lê.
#[derive(Default)]
struct OpenPopups(Vec<OpenPopup>);

impl Global for OpenPopups {}

enum OpenPopup {
    Popover(WeakEntity<PopoverState>),
    Nested(Weak<()>),
}

impl OpenPopup {
    fn is_open(&self, cx: &App) -> bool {
        match self {
            Self::Popover(state) => state
                .upgrade()
                .is_some_and(|state| state.read(cx).is_open()),
            Self::Nested(token) => token.strong_count() > 0,
        }
    }

    fn is(&self, state: &WeakEntity<PopoverState>) -> bool {
        matches!(self, Self::Popover(other) if other == state)
    }
}

/// O registro de um popup aberto por dentro de um popover (um submenu);
/// soltá-lo o dá por fechado.
pub(crate) struct NestedPopup {
    _kit: DeferredPopover,
    _token: Rc<()>,
}

impl NestedPopup {
    pub fn register(cx: &mut App) -> Self {
        let token = Rc::new(());
        cx.default_global::<OpenPopups>()
            .0
            .push(OpenPopup::Nested(Rc::downgrade(&token)));
        Self {
            _kit: GlobalState::register_deferred_popover(cx),
            _token: token,
        }
    }
}

/// Põe o popover na lista ao abrir e o tira ao fechar.
fn track_open(state: &WeakEntity<PopoverState>, open: bool, cx: &mut App) {
    let popups = cx.default_global::<OpenPopups>();
    popups.0.retain(|popup| match popup {
        OpenPopup::Popover(other) => other != state && other.upgrade().is_some(),
        OpenPopup::Nested(token) => token.strong_count() > 0,
    });
    if open {
        popups.0.push(OpenPopup::Popover(state.clone()));
    }
}

fn has_nested_popup(state: &WeakEntity<PopoverState>, cx: &App) -> bool {
    cx.try_global::<OpenPopups>().is_some_and(|popups| {
        popups
            .0
            .iter()
            .skip_while(|popup| !popup.is(state))
            .skip(1)
            .any(|popup| popup.is_open(cx))
    })
}

/// A caixa contra a qual um popup se posiciona quando não é a do gatilho: o
/// `anchor` do Base UI (o menu aberto por um botão de uma barra, posicionado
/// contra a barra inteira). O elemento dono da caixa a registra a cada quadro
/// com [`PopupReference::measure`]; até a primeira medida, vale o gatilho.
#[derive(Clone, Default)]
pub struct PopupReference(Rc<Cell<Option<Bounds<Pixels>>>>, Rc<Cell<bool>>);

impl PopupReference {
    pub fn new() -> Self {
        Self::default()
    }

    /// The last measured box.
    pub fn bounds(&self) -> Option<Bounds<Pixels>> {
        self.0.get()
    }

    /// Fixes the box, for a popup that should not follow its trigger.
    pub(crate) fn set(&self, bounds: Bounds<Pixels>) {
        self.0.set(Some(bounds));
        self.1.set(true);
    }

    fn is_fixed(&self) -> bool {
        self.1.get()
    }

    /// An element that fills its parent (add it as a child of the reference
    /// element) and records the parent's box. A change asks for one more
    /// frame, so an open popup follows.
    pub fn measure(&self) -> impl IntoElement + use<> {
        let cell = self.0.clone();
        canvas(
            move |bounds, window, _| {
                if cell.replace(Some(bounds)) != Some(bounds) {
                    window.request_animation_frame();
                }
            },
            |_, _, _, _| {},
        )
        .absolute()
        .size_full()
        .top_0()
        .left_0()
    }
}

/// Recebe a posição do popup e a caixa contra a qual ele foi posto.
type PositionObserver = Box<dyn Fn(ResolvedPosition, Bounds<Pixels>)>;

#[derive(Default)]
struct PopupAnchorState {
    bounds: Bounds<Pixels>,
    captured: bool,
}

/// An unstyled trigger and anchored popup host.
///
/// `Popup` owns trigger measurement, anchor-point calculation, first-frame
/// synchronization, deferred rendering, and window-edge snapping. Callers own
/// open state, interaction, popup content, appearance, and motion.
#[derive(crate::kit::IntoElement)]
pub struct Popup {
    id: ElementId,
    base: crate::kit::Stateful<Div>,
    style: StyleRefinement,
    anchor: Anchor,
    offset: Pixels,
    margin: Pixels,
    on_position: Option<PositionObserver>,
    reference: Option<PopupReference>,
    trigger: AnyElement,
    content: Option<AnyElement>,
    pass_scroll: bool,
    pass_pointer: bool,
}

impl Popup {
    pub fn new(id: impl Into<ElementId>, trigger: impl IntoElement) -> Self {
        let id = id.into();
        Self {
            base: div().id(id.clone()),
            id,
            style: StyleRefinement::default(),
            anchor: Anchor::TopLeft,
            offset: px(0.),
            margin: WINDOW_MARGIN,
            on_position: None,
            reference: None,
            trigger: trigger.into_any_element(),
            content: None,
            pass_scroll: false,
            pass_pointer: false,
        }
    }

    /// The popup still blocks hover and clicks on what it covers, but lets
    /// the scroll wheel through to it (a tooltip over a scrolling list: the
    /// list keeps scrolling instead of the wheel stopping dead on the tip).
    pub fn pass_scroll(mut self) -> Self {
        self.pass_scroll = true;
        self
    }

    /// The popup does not cover the pointer: one that is only finishing its
    /// closing animation.
    pub fn pass_pointer(mut self, pass: bool) -> Self {
        self.pass_pointer = pass;
        self
    }

    pub fn anchor(mut self, anchor: impl Into<Anchor>) -> Self {
        self.anchor = anchor.into();
        self
    }

    /// Places the popup against another element's box instead of the
    /// trigger's (Base UI `anchor`).
    pub fn reference(mut self, reference: PopupReference) -> Self {
        self.reference = Some(reference);
        self
    }

    /// Gap from the trigger along the anchor's outward direction, zero by default.
    pub fn offset(mut self, offset: Pixels) -> Self {
        self.offset = offset;
        self
    }

    /// Smallest distance kept between the popup and the window edges, 8 px
    /// by default.
    pub fn margin(mut self, margin: Pixels) -> Self {
        self.margin = margin;
        self
    }

    /// Observe resolved popup and trigger bounds before content prepaint.
    pub fn on_position(
        mut self,
        callback: impl Fn(ResolvedPosition, Bounds<Pixels>) + 'static,
    ) -> Self {
        self.on_position = Some(Box::new(callback));
        self
    }

    pub fn content(mut self, content: impl IntoElement) -> Self {
        self.content = Some(content.into_any_element());
        self
    }
}

/// Match the popup's anchor to the opposite edge of the measured trigger.
fn anchor_position(anchor: Anchor, trigger: Bounds<Pixels>, offset: Pixels) -> Point<Pixels> {
    match anchor {
        Anchor::TopLeft => trigger.bottom_left() + point(px(0.), offset),
        Anchor::TopCenter => trigger.bottom_center() + point(px(0.), offset),
        Anchor::TopRight => trigger.bottom_right() + point(px(0.), offset),
        Anchor::BottomLeft => trigger.origin - point(px(0.), offset),
        Anchor::BottomCenter => trigger.top_center() - point(px(0.), offset),
        Anchor::BottomRight => trigger.top_right() - point(px(0.), offset),
        Anchor::LeftCenter => trigger.right_center() + point(offset, px(0.)),
        Anchor::RightCenter => trigger.left_center() - point(offset, px(0.)),
    }
}

impl Styled for Popup {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl InteractiveElement for Popup {
    fn interactivity(&mut self) -> &mut Interactivity {
        self.base.interactivity()
    }
}

impl StatefulInteractiveElement for Popup {}

impl RenderOnce for Popup {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state =
            window.use_keyed_state((self.id, "anchor"), cx, |_, _| PopupAnchorState::default());
        let anchor = logical_anchor(self.anchor, LayoutDirection::global(cx));
        let trigger_bounds = Rc::new(Cell::new(state.read(cx).bounds));
        let offset = self.offset;
        let position = Rc::new(Cell::new(anchor_position(
            anchor,
            state.read(cx).bounds,
            offset,
        )));

        // A closed popup places nothing: it notes its trigger's bounds, for when
        // it opens, without asking for another frame.
        let has_content = self.content.is_some();
        let root = self
            .base
            .child(self.trigger)
            .child(
                canvas(
                    {
                        let state = state.clone();
                        let position = position.clone();
                        let trigger_bounds = trigger_bounds.clone();
                        let reference = self.reference.clone();
                        move |bounds, window, cx| {
                            let bounds = reference
                                .as_ref()
                                .and_then(PopupReference::bounds)
                                .unwrap_or(bounds);
                            trigger_bounds.set(bounds);
                            position.set(anchor_position(anchor, bounds, offset));
                            let first = state.update(cx, |state, _| {
                                let first = !state.captured;
                                state.bounds = bounds;
                                state.captured = true;
                                first
                            });
                            if first && has_content {
                                window.request_animation_frame();
                            }
                        }
                    },
                    |_, _, _, _| {},
                )
                .absolute()
                .size_full()
                .top_0()
                .left_0(),
            )
            .refine_style(&self.style);

        let Some(content) = self.content else {
            return root;
        };
        if !state.read(cx).captured {
            return root;
        }

        // O popup tapa o que cobre, para nenhum dono ter de lembrar.
        let corner = Corner {
            anchor,
            position,
            fixed: (self.reference.as_ref()).is_some_and(PopupReference::is_fixed),
            margin: self.margin,
            block: if self.pass_pointer {
                HitboxBehavior::Normal
            } else if self.pass_scroll {
                HitboxBehavior::BlockMouseExceptScroll
            } else {
                HitboxBehavior::BlockMouse
            },
            on_position: self.on_position.map(|callback| -> CornerObserver {
                Box::new(move |position| callback(position, trigger_bounds.get()))
            }),
            child: content,
        };
        root.child(deferred(corner).with_priority(POPUP_PRIORITY))
    }
}

type CornerObserver = Box<dyn Fn(ResolvedPosition)>;

/// Põe um canto do conteúdo em `position`, dentro da janela. A posição é lida
/// depois do layout, para o popup acompanhar o gatilho no mesmo quadro.
struct Corner {
    anchor: Anchor,
    position: Rc<Cell<Point<Pixels>>>,
    /// [`PopupReference::set`]: não acompanha o gatilho.
    fixed: bool,
    margin: Pixels,
    block: HitboxBehavior,
    on_position: Option<CornerObserver>,
    child: AnyElement,
}

/// A margem que a moldura desenhada pelo app ocupa na janela (a sombra dela).
/// Um lado encostado na tela não tem sombra; com a moldura do sistema, nenhum.
fn frame_insets(decorations: Decorations, inset: Pixels) -> Edges<Pixels> {
    let side = |tiled: bool| if tiled { px(0.) } else { inset };
    match decorations {
        Decorations::Server => Edges::default(),
        Decorations::Client { tiling } => Edges {
            top: side(tiling.top),
            right: side(tiling.right),
            bottom: side(tiling.bottom),
            left: side(tiling.left),
        },
    }
}

fn clamp(
    mut bounds: Bounds<Pixels>,
    viewport: Size<Pixels>,
    margin: Edges<Pixels>,
) -> Bounds<Pixels> {
    let right = (viewport.width - margin.right).max(margin.left);
    let bottom = (viewport.height - margin.bottom).max(margin.top);
    if bounds.right() > right {
        bounds.origin.x -= bounds.right() - right;
    }
    if bounds.left() < margin.left {
        bounds.origin.x = margin.left;
    }
    if bounds.bottom() > bottom {
        bounds.origin.y -= bounds.bottom() - bottom;
    }
    if bounds.top() < margin.top {
        bounds.origin.y = margin.top;
    }
    bounds
}

impl Element for Corner {
    type RequestLayoutState = LayoutId;
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, LayoutId) {
        let child = self.child.request_layout(window, cx);
        let style = Style {
            position: Position::Absolute,
            display: Display::Flex,
            ..Style::default()
        };
        (window.request_layout(style, [child], cx), child)
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        child: &mut LayoutId,
        window: &mut Window,
        cx: &mut App,
    ) {
        let size = window.layout_bounds(*child).size;
        let frame = frame_insets(
            window.window_decorations(),
            window.client_inset().unwrap_or(px(0.)),
        );
        let position = ResolvedPosition {
            bounds: clamp(
                Bounds::from_anchor_and_size(self.anchor, self.position.get(), size),
                window.viewport_size(),
                frame.map(|inset| *inset + self.margin),
            ),
            placement: None,
        };
        if let Some(callback) = &self.on_position {
            callback(position);
        }
        // Antes do conteúdo: tapa o que está atrás do popup sem tapar o que
        // está nele.
        window.insert_hitbox(position.bounds, self.block);
        let offset = match self.fixed {
            // O lugar é este, em pixels da tela, onde quer que o gatilho esteja.
            true => {
                let scale = window.scale_factor();
                let snap = |at: Pixels| px((at.as_f32() * scale).round() / scale);
                let origin = position.bounds.origin;
                point(snap(origin.x), snap(origin.y)) - bounds.origin
            }
            false => {
                let offset = position.bounds.origin - bounds.origin;
                point(offset.x.round(), offset.y.round())
            }
        };
        window.with_element_offset(offset, |window| self.child.prepaint(window, cx));
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut LayoutId,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        self.child.paint(window, cx);
    }
}

type OpenChangeHandler = Rc<dyn Fn(&bool, &mut Window, &mut App)>;
/// Onde foi o aperto que fechou o popover por fora.
type ClosingPress = Rc<Cell<Option<Point<Pixels>>>>;
/// Abre e fecha um popover por código, como um clique no gatilho: um comando digitado,
/// um atalho. Barato de clonar; guarde-o na view. O foco vai para dentro do popup e, ao
/// fechar, volta a quem o tinha. Sem o popover na tela, não faz nada.
#[derive(Clone, Default)]
pub struct PopoverHandle(Rc<RefCell<Option<LinkedPopover>>>);

/// O estado de um popover e a view que o desenha.
type LinkedPopover = (WeakEntity<PopoverState>, EntityId);

impl PopoverHandle {
    pub fn new() -> Self {
        Self::default()
    }

    fn state(&self) -> Option<(Entity<PopoverState>, EntityId)> {
        let linked = self.0.borrow();
        let (state, view) = linked.as_ref()?;
        Some((state.upgrade()?, *view))
    }

    pub fn is_open(&self, cx: &App) -> bool {
        self.state()
            .is_some_and(|(state, _)| state.read(cx).is_open())
    }

    pub fn open(&self, window: &mut Window, cx: &mut App) {
        if let Some((state, view)) = self.state() {
            state.update(cx, |state, cx| state.show(window, cx));
            cx.notify(view);
        }
    }

    pub fn close(&self, window: &mut Window, cx: &mut App) {
        if let Some((state, view)) = self.state() {
            state.update(cx, |state, cx| state.dismiss(window, cx));
            cx.notify(view);
        }
    }

    /// Solta o popover: desabilitado, ele não abre por código.
    pub(crate) fn unlink(&self) {
        self.0.take();
    }
}

type TriggerBuilder = Box<dyn FnOnce(bool, &Window, &App) -> AnyElement>;
type ContentBuilder =
    Box<dyn FnOnce(&mut PopoverState, &mut Window, &mut Context<PopoverState>) -> AnyElement>;

/// An unstyled popover owning trigger interaction, open state, dismissal, and focus.
///
/// Enter and Space on the trigger toggle the popover. Inside its content, those
/// keys belong to the focused control instead; Escape dismisses the popover and
/// restores the previous focus.
#[derive(crate::kit::IntoElement)]
pub struct Popover {
    id: ElementId,
    style: StyleRefinement,
    anchor: Anchor,
    offset: Pixels,
    margin: Option<Pixels>,
    on_position: Option<PositionObserver>,
    reference: Option<PopupReference>,
    default_open: bool,
    open: Option<bool>,
    tracked_focus_handle: Option<FocusHandle>,
    trigger: Option<TriggerBuilder>,
    content: Option<ContentBuilder>,
    mouse_button: MouseButton,
    overlay_closable: bool,
    on_open_change: Option<OpenChangeHandler>,
    handle: Option<PopoverHandle>,
}

impl Popover {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            style: StyleRefinement::default(),
            anchor: Anchor::TopLeft,
            offset: px(0.),
            margin: None,
            on_position: None,
            reference: None,
            default_open: false,
            open: None,
            tracked_focus_handle: None,
            trigger: None,
            content: None,
            mouse_button: MouseButton::Left,
            overlay_closable: true,
            on_open_change: None,
            handle: None,
        }
    }

    pub fn handle(mut self, handle: PopoverHandle) -> Self {
        self.handle = Some(handle);
        self
    }

    pub fn anchor(mut self, anchor: impl Into<Anchor>) -> Self {
        self.anchor = anchor.into();
        self
    }

    /// Gap from the trigger along the anchor's outward direction, zero by default.
    pub fn offset(mut self, offset: Pixels) -> Self {
        self.offset = offset;
        self
    }

    /// Places the popup against another element's box; see
    /// [`Popup::reference`].
    pub fn reference(mut self, reference: PopupReference) -> Self {
        self.reference = Some(reference);
        self
    }

    /// Smallest distance kept between the popup and the window edges; see
    /// [`Popup::margin`].
    pub fn margin(mut self, margin: Pixels) -> Self {
        self.margin = Some(margin);
        self
    }

    /// Observe geometry to supply presentation such as a pointer arrow.
    pub fn on_position(
        mut self,
        callback: impl Fn(ResolvedPosition, Bounds<Pixels>) + 'static,
    ) -> Self {
        self.on_position = Some(Box::new(callback));
        self
    }

    pub fn mouse_button(mut self, mouse_button: MouseButton) -> Self {
        self.mouse_button = mouse_button;
        self
    }

    /// Supplies a trigger builder for higher-level presentation facades.
    pub fn trigger_with(
        mut self,
        trigger: impl FnOnce(bool, &Window, &App) -> AnyElement + 'static,
    ) -> Self {
        self.trigger = Some(Box::new(trigger));
        self
    }

    pub fn default_open(mut self, open: bool) -> Self {
        self.default_open = open;
        self
    }

    pub fn open(mut self, open: bool) -> Self {
        self.open = Some(open);
        self
    }

    pub fn track_focus(mut self, handle: &FocusHandle) -> Self {
        self.tracked_focus_handle = Some(handle.clone());
        self
    }

    pub fn overlay_closable(mut self, closable: bool) -> Self {
        self.overlay_closable = closable;
        self
    }

    pub fn on_open_change(
        mut self,
        callback: impl Fn(&bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_open_change = Some(Rc::new(callback));
        self
    }

    pub fn content<F, E>(mut self, content: F) -> Self
    where
        E: IntoElement,
        F: FnOnce(&mut PopoverState, &mut Window, &mut Context<PopoverState>) -> E + 'static,
    {
        self.content = Some(Box::new(move |state, window, cx| {
            content(state, window, cx).into_any_element()
        }));
        self
    }
}

/// Styles the trigger container: the element that takes part in the parent
/// layout and whose bounds the popup is anchored to.
impl Styled for Popover {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for Popover {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = window.use_keyed_state(self.id.clone(), cx, |_, cx| {
            PopoverState::new(self.default_open, cx)
        });
        state.update(cx, |state, cx| {
            state.track_focus(self.tracked_focus_handle);
            state.set_on_open_change(self.on_open_change);
            if let Some(open) = self.open {
                state.sync_open(open, window, cx);
            }
        });

        let open = state.read(cx).is_open();
        let handle = state.downgrade();
        // Se este popover já está na lista dos abertos, e onde foi o aperto
        // que o fechou por fora: se foi no gatilho, o clique desse aperto não
        // o abre de novo (o quadro desenhado entre apertar e soltar já dá ao
        // gatilho `open == false`).
        let (tracked, closing_press) = window
            .use_keyed_state((self.id.clone(), "press"), cx, |_, _| {
                (Rc::new(Cell::new(false)), ClosingPress::default())
            })
            .read(cx)
            .clone();
        if tracked.replace(open) != open {
            track_open(&handle, open, cx);
        }
        let focus_handle = state.read(cx).focus_handle(cx);
        let Some(trigger) = self.trigger else {
            return div().id("empty").into_any_element();
        };
        let parent_view_id = window.current_view();
        if let Some(linked) = &self.handle {
            linked.0.replace(Some((state.downgrade(), parent_view_id)));
        }
        let popup = Popup::new(self.id, trigger(open, window, cx))
            .refine_style(&self.style)
            .anchor(self.anchor)
            .offset(self.offset)
            .when_some(self.reference, |this, reference| this.reference(reference))
            .when_some(self.margin, |this, margin| this.margin(margin))
            .when_some(self.on_position, |this, callback| {
                this.on_position(callback)
            })
            .key_context(CONTEXT)
            .on_action({
                let state = state.clone();
                move |_: &Confirm, window, cx| {
                    state.update(cx, |state, cx| state.toggle_open(window, cx));
                    cx.notify(parent_view_id);
                }
            })
            // The Base UI trigger toggles on click (press and release on it),
            // not on press. A press while open is a press outside the content,
            // which closes it first; the release then finds it already closed.
            .when(self.mouse_button == MouseButton::Left, |this| {
                this.on_click({
                    let state = state.clone();
                    let closing_press = closing_press.clone();
                    move |event: &ClickEvent, window, cx| {
                        state.update(cx, |state, cx| {
                            let closing = closing_press.take();
                            if let ClickEvent::Mouse(click) = event
                                && closing == Some(click.down.position)
                            {
                                return;
                            }
                            if state.is_open() == open {
                                state.toggle_open(window, cx);
                            }
                        });
                        cx.notify(parent_view_id);
                    }
                })
            })
            .when(self.mouse_button != MouseButton::Left, |this| {
                this.on_mouse_down(self.mouse_button, {
                    let state = state.clone();
                    move |_, window, cx| {
                        cx.stop_propagation();
                        state.update(cx, |state, cx| {
                            if state.is_open() == open {
                                state.toggle_open(window, cx);
                            }
                        });
                        cx.notify(parent_view_id);
                    }
                })
            });
        if !open {
            return popup.into_any_element();
        }

        let content = div()
            .id("content")
            // A popover surface is a non-modal dialog: it takes focus and is
            // dismissed with Escape, which is what this role tells assistive
            // technology to expect.
            .role(Role::Dialog)
            .occlude()
            .tab_group()
            .track_focus(&focus_handle)
            .key_context(CONTENT_CONTEXT)
            .on_action(window.listener_for(&state, PopoverState::on_action_cancel))
            .when_some(self.content, |this, content| {
                this.child(state.update(cx, |state, cx| (content)(state, window, cx)))
            })
            .when(self.overlay_closable, |this| {
                this.on_mouse_down_out({
                    let state = state.clone();
                    move |event: &MouseDownEvent, window, cx| {
                        let position = event.position;
                        if !has_nested_popup(&handle, cx) {
                            closing_press.set(Some(position));
                            state.update(cx, |state, cx| state.dismiss(window, cx));
                            cx.notify(parent_view_id);
                            return;
                        }
                        // A popup opened from inside is drawn outside these
                        // bounds. A press outside it too closes it during this
                        // event; one inside it leaves it open, and is not a
                        // press outside the popover.
                        let state = state.clone();
                        let handle = handle.clone();
                        let closing_press = closing_press.clone();
                        window.defer(cx, move |window, cx| {
                            if !has_nested_popup(&handle, cx) {
                                closing_press.set(Some(position));
                                state.update(cx, |state, cx| state.dismiss(window, cx));
                                cx.notify(parent_view_id);
                            }
                        });
                    }
                })
            });
        popup.content(content).into_any_element()
    }
}
