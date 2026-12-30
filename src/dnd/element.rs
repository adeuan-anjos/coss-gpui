//! As peças que se desenham: itens, alvos, a alça, a área e a área com
//! rolagem.

use std::any::Any;
use std::rc::Rc;
use std::time::Duration;

use super::collision::{CollisionDetector, CollisionPriority, Modifier};
use super::state::{
    Activation, Announcement, AutoScroll, Dnd, DndEvent, DndId, DndInput, DndRef, Feedback,
    Handlers, Look, Mount, Node, SORT_DURATION, ScrollNode, Spec,
};
use crate::engine;
use crate::icon::{Icon, IconName};
use crate::kit::{
    AnyElement, App, AvailableSpace, Bounds, DispatchPhase, Div, Element, ElementId,
    GlobalElementId, Hitbox, HitboxBehavior, InspectorElementId, InteractiveElement as _,
    IntoElement, KeyDownEvent, KeyUpEvent, LayoutId, LongPressEvent, MouseButton, MouseDownEvent,
    MouseMoveEvent, MouseUpEvent, ParentElement, Pixels, Point, RenderOnce, Role, SharedString,
    StatefulInteractiveElement as _, StyleRefinement, Styled, TouchPhase, Window, accesskit,
    base::StyledExt as _, div, prelude::FluentBuilder as _, px, size,
};
use crate::smooth_wheel::WheelTarget;
use crate::style::focus_visible_ring;
use crate::theme::{ActiveTheme as _, radius};

/// O item arrastado e o cartão ficam por cima de tudo.
const LIFTED: usize = 1000;

impl Dnd {
    /// Um item que se arrasta (`useDraggable`).
    pub fn draggable(&self, id: impl Into<DndId>) -> DndItem {
        DndItem::new(self, id.into(), true, false)
    }

    /// Um lugar onde soltar (`useDroppable`).
    pub fn droppable(&self, id: impl Into<DndId>) -> DndItem {
        DndItem::new(self, id.into(), false, true)
    }

    /// Um item de uma lista que se reordena, na posição `index` do grupo
    /// (`useSortable`): é item e alvo, e anda animado quando muda de posição.
    /// O arraste é de quem usa: troque as posições no `on_over`
    /// ([`super::SortableGroups`] faz a conta).
    pub fn sortable(&self, id: impl Into<DndId>, group: impl Into<DndId>, index: usize) -> DndItem {
        let mut item = DndItem::new(self, id.into(), true, true);
        item.spec.group = Some(group.into());
        item.spec.index = Some(index);
        item
    }

    /// A alça do item `id`, posta dentro dele: só ela o pega.
    pub fn handle(&self, id: impl Into<DndId>) -> DndHandle {
        DndHandle {
            dnd: self.clone(),
            id: id.into(),
            label: None,
            child: None,
            style: StyleRefinement::default(),
        }
    }

    /// Uma área com rolagem: perto das bordas, o arraste a faz andar.
    pub fn scroll_area(
        &self,
        id: impl Into<DndId>,
        target: impl Into<WheelTarget>,
        child: impl IntoElement,
    ) -> DndScroll {
        DndScroll {
            dnd: self.clone(),
            id: id.into(),
            target: target.into(),
            child: child.into_any_element(),
        }
    }

    /// Um controle dentro de um item sem alça (um botão, um campo): apertar
    /// nele não começa o arraste.
    pub fn no_drag(&self, child: impl IntoElement) -> impl IntoElement {
        let dnd = self.clone();
        div()
            .on_mouse_down(MouseButton::Left, move |_, _, _| dnd.block())
            .child(child)
    }
}

/// Um item, um alvo ou os dois. O tamanho e o arranjo dele são os de um `div`.
pub struct DndItem {
    dnd: Dnd,
    id: DndId,
    spec: Spec,
    div: Div,
}

impl DndItem {
    fn new(dnd: &Dnd, id: DndId, draggable: bool, droppable: bool) -> Self {
        Self {
            dnd: dnd.clone(),
            id,
            spec: Spec {
                draggable,
                droppable,
                kind: None,
                accept: None,
                accepts: None,
                group: None,
                index: None,
                label: None,
                data: None,
                detector: CollisionDetector::Default,
                priority: None,
                activation: None,
                modifiers: None,
                feedback: Feedback::Default,
                overlay: None,
                transition: Some(SORT_DURATION),
                transition_idle: false,
                anywhere: false,
                strip: false,
                on_drop: None,
            },
            div: div(),
        }
    }

    /// Quem ele é, para uma peça que se registra sem o elemento do item (nem o
    /// foco dele).
    pub(crate) fn into_spec(self) -> (DndId, Spec) {
        (self.id, self.spec)
    }

    /// O que falta neste item fica como em `standard`: quem devolve outro item
    /// só para trocar o id não perde o cartão, o dado, o nome nem o gesto.
    pub(crate) fn filled_from(mut self, standard: Spec) -> Self {
        let spec = &mut self.spec;
        spec.overlay = spec.overlay.take().or(standard.overlay);
        spec.data = spec.data.take().or(standard.data);
        spec.label = spec.label.take().or(standard.label);
        spec.activation = spec.activation.take().or(standard.activation);
        self
    }

    pub(crate) fn spec(&self) -> &Spec {
        &self.spec
    }

    /// O tipo do item (`type`), que os alvos aceitam ou não.
    pub fn kind(mut self, kind: impl Into<SharedString>) -> Self {
        self.spec.kind = Some(kind.into());
        self
    }

    /// Os tipos que o alvo aceita; sem isto, qualquer item.
    pub fn accept<S: Into<SharedString>>(mut self, kinds: impl IntoIterator<Item = S>) -> Self {
        self.spec.accept = Some(kinds.into_iter().map(Into::into).collect());
        self
    }

    /// Como o [`Self::accept`], com a decisão de quem usa.
    pub fn accept_with(mut self, accepts: impl Fn(&DndRef) -> bool + 'static) -> Self {
        self.spec.accepts = Some(Rc::new(accepts));
        self
    }

    pub fn disabled(self, disabled: bool) -> Self {
        self.drag_disabled(disabled).drop_disabled(disabled)
    }

    /// Não se arrasta; continua como alvo.
    pub fn drag_disabled(mut self, disabled: bool) -> Self {
        self.spec.draggable &= !disabled;
        self
    }

    /// Não recebe; continua como item.
    pub fn drop_disabled(mut self, disabled: bool) -> Self {
        self.spec.droppable &= !disabled;
        self
    }

    /// O nome dito pelo leitor de tela, no lugar do id.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.spec.label = Some(label.into());
        self
    }

    /// Um dado de quem usa, lido em [`DndRef::data`].
    pub fn data<T: 'static>(mut self, data: T) -> Self {
        self.spec.data = Some(Rc::new(data) as Rc<dyn Any>);
        self
    }

    /// Como o alvo é atingido.
    pub fn collision(mut self, detector: CollisionDetector) -> Self {
        self.spec.detector = detector;
        self
    }

    /// Quem ganha entre alvos no mesmo ponto: `Low` num contêiner deixa os
    /// itens dele virem antes.
    pub fn priority(mut self, priority: CollisionPriority) -> Self {
        self.spec.priority = Some(priority);
        self
    }

    /// O que começa o arraste; vazio, começa ao apertar.
    pub fn activation(mut self, constraints: impl IntoIterator<Item = Activation>) -> Self {
        self.spec.activation = Some(constraints.into_iter().collect());
        self
    }

    /// Limites do movimento deste item, no lugar dos da área.
    pub fn modifiers(mut self, modifiers: impl IntoIterator<Item = Modifier>) -> Self {
        self.spec.modifiers = Some(modifiers.into_iter().collect());
        self
    }

    /// Com uma alça, o resto do item também o pega com o ponteiro.
    pub fn drag_anywhere(mut self, anywhere: bool) -> Self {
        self.spec.anywhere = anywhere;
        self
    }

    pub fn feedback(mut self, feedback: Feedback) -> Self {
        self.spec.feedback = feedback;
        self
    }

    /// O cartão que segue o ponteiro (`DragOverlay`), com a largura do item
    /// disponível. O original fica no lugar, apagado.
    pub fn overlay<E: IntoElement>(
        mut self,
        build: impl Fn(&mut Window, &mut App) -> E + 'static,
    ) -> Self {
        self.spec.overlay = Some(Rc::new(move |window, cx| {
            build(window, cx).into_any_element()
        }));
        self
    }

    /// Quanto o item leva até a posição nova; `None`, vai direto.
    pub fn transition(mut self, duration: Option<Duration>) -> Self {
        self.spec.transition = duration;
        self
    }

    /// Anima a mudança de posição também fora de um arraste.
    pub fn transition_idle(mut self, idle: bool) -> Self {
        self.spec.transition_idle = idle;
        self
    }
}

impl Styled for DndItem {
    fn style(&mut self) -> &mut StyleRefinement {
        self.div.style()
    }
}

impl ParentElement for DndItem {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.div.extend(elements);
    }
}

impl IntoElement for DndItem {
    type Element = ItemElement;

    fn into_element(self) -> ItemElement {
        ItemElement {
            dnd: self.dnd,
            id: self.id,
            spec: Some(self.spec),
            div: Some(self.div),
        }
    }
}

/// O elemento de um [`DndItem`].
pub struct ItemElement {
    dnd: Dnd,
    id: DndId,
    spec: Option<Spec>,
    div: Option<Div>,
}

/// O item entre o layout e a pintura.
pub struct ItemLayout {
    child: Option<AnyElement>,
    node: Rc<Node>,
    look: Look,
}

/// Um elemento de teclado pega o item com Espaço ou Enter.
fn pick_up_key(dnd: Dnd, id: DndId) -> impl Fn(&KeyDownEvent, &mut Window, &mut App) + 'static {
    move |event, window, cx| {
        let key = event.keystroke.key.as_str();
        // Só com o foco no próprio elemento: um campo dentro dele escreve.
        let focused = dnd
            .focus_handle(&id)
            .is_some_and(|focus| focus.is_focused(window));
        if event.is_held || !focused || !matches!(key, "space" | "enter") {
            return;
        }
        let at = dnd.reference(&id).map(|item| item.bounds.center());
        if at.is_some_and(|at| dnd.start(&id, at, DndInput::Keyboard, window, cx)) {
            window.prevent_default();
            cx.stop_propagation();
        }
    }
}

/// Apertar ou segurar o dedo em `hitbox` pega o item.
fn listen(dnd: &Dnd, id: &DndId, hitbox: &Hitbox, handle: bool, window: &mut Window) {
    let (own, item, area) = (dnd.clone(), id.clone(), hitbox.clone());
    window.on_mouse_event(move |event: &MouseDownEvent, phase, window, cx| {
        // O item de dentro ouve antes; o de fora vê o gesto já tomado.
        if phase == DispatchPhase::Bubble
            && event.button == MouseButton::Left
            && area.is_hovered(window)
        {
            own.press(&item, event.position, handle, window, cx);
        }
    });
    let (own, item, area) = (dnd.clone(), id.clone(), hitbox.clone());
    window.on_mouse_event(move |event: &LongPressEvent, phase, window, cx| {
        if phase == DispatchPhase::Bubble
            && event.phase == TouchPhase::Started
            && !window.default_prevented()
            && area.is_hovered(window)
            && own.start(&item, event.start_position, DndInput::Touch, window, cx)
        {
            window.prevent_default();
            cx.stop_propagation();
        }
    });
}

impl Element for ItemElement {
    type RequestLayoutState = ItemLayout;
    type PrepaintState = Option<Hitbox>;

    fn id(&self) -> Option<ElementId> {
        Some(self.id.clone())
    }

    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        global_id: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ItemLayout) {
        let spec = self.spec.take().expect("um layout por quadro");
        let draggable = spec.draggable;
        let label = spec.label.clone();
        let (dnd, id) = (&self.dnd, &self.id);
        let node = window.with_element_state(
            global_id.expect("o item tem id"),
            |kept: Option<Rc<Node>>, _| {
                let node = dnd.register(id, kept, spec, cx);
                (node.clone(), node)
            },
        );
        let look = dnd.look(id, window);
        let div = self.div.take().expect("um layout por quadro");
        let div = div.when_some(
            match look {
                Look::Faded(opacity) => Some(opacity),
                _ => None,
            },
            |this, opacity| this.opacity(opacity),
        );
        // Sem alça (a do quadro anterior), o foco e as teclas são do item. O
        // `id` fica nos dois casos: o estado dos filhos não se perde.
        let focusable = draggable && !node.has_handle.get();
        let mut child = div
            .id("item")
            .when(focusable, |this| {
                focus_visible_ring(
                    this.track_focus(&node.focus)
                        .role(Role::Button)
                        .aria_description(dnd.instructions())
                        .when_some(label, |this, label| this.aria_label(label))
                        .on_key_down(pick_up_key(dnd.clone(), id.clone())),
                    cx.theme(),
                )
            })
            .into_any_element();
        node.has_handle.set(false);
        let layout = child.request_layout(window, cx);
        (
            layout,
            ItemLayout {
                child: Some(child),
                node,
                look,
            },
        )
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        layout: &mut ItemLayout,
        window: &mut Window,
        cx: &mut App,
    ) -> Option<Hitbox> {
        let dnd = self.dnd.clone();
        let offset = dnd.place(&layout.node, bounds, window, cx);
        let child = layout.child.as_mut().expect("o filho do layout");
        if let Look::Lifted(origin) = layout.look {
            // Fora do lugar e por cima de tudo; o espaço dele fica vazio.
            let to = window.element_offset() + (origin - bounds.origin);
            let child = layout.child.take().expect("o filho do layout");
            window.defer_draw(child, to, LIFTED, None);
            return None;
        }
        window.with_element_offset(offset, |window| {
            let hitbox = layout
                .node
                .spec
                .borrow()
                .draggable
                .then(|| window.insert_hitbox(bounds + offset, HitboxBehavior::Normal));
            dnd.shifted(offset, || child.prepaint(window, cx));
            hitbox
        })
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        layout: &mut ItemLayout,
        hitbox: &mut Option<Hitbox>,
        window: &mut Window,
        cx: &mut App,
    ) {
        if crate::probe::enabled() && !layout.node.has_handle.get() {
            let spec = layout.node.spec.borrow();
            if spec.draggable {
                crate::probe::record(
                    crate::probe::key(&self.id, "item"),
                    "dnd-item",
                    bounds,
                    spec.index.map(|index| index as f32),
                    true,
                    window,
                );
            }
        }
        // Antes dos filhos: na volta do clique, eles ouvem primeiro.
        if let Some(hitbox) = hitbox
            && (!layout.node.has_handle.get() || layout.node.spec.borrow().anywhere)
        {
            listen(&self.dnd, &self.id, hitbox, false, window);
            window.set_cursor_style(engine::GRAB, hitbox);
        }
        if let Some(child) = &mut layout.child {
            child.paint(window, cx);
        }
    }
}

/// A alça de um item: os seis pontinhos, ou o elemento que quem usa passar.
/// Ela recebe o foco do teclado: Espaço ou Enter pega, as setas movem, Espaço
/// ou Enter solta e Esc desiste.
#[derive(IntoElement)]
pub struct DndHandle {
    dnd: Dnd,
    id: DndId,
    label: Option<SharedString>,
    child: Option<AnyElement>,
    style: StyleRefinement,
}

impl DndHandle {
    /// Lado do botão da alça.
    pub const SIZE: f32 = 24.;

    /// O nome dito pelo leitor de tela.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// No lugar dos pontinhos.
    pub fn child(mut self, child: impl IntoElement) -> Self {
        self.child = Some(child.into_any_element());
        self
    }
}

impl Styled for DndHandle {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for DndHandle {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let (dnd, id) = (self.dnd, self.id);
        let grips = dnd.grips(&id);
        dnd.mark_handle(&id);
        let base = match self.child {
            Some(child) => div().child(child),
            None => div()
                .size(px(Self::SIZE))
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(radius::SM))
                .text_color(theme.muted_foreground)
                .child(
                    Icon::new(IconName::GripVertical)
                        .size(16.)
                        .color(theme.muted_foreground),
                ),
        };
        let label = self
            .label
            .or_else(|| dnd.reference(&id).and_then(|item| item.label));
        let button = focus_visible_ring(
            base.flex_shrink_0()
                .refine_style(&self.style)
                .id("handle")
                .relative()
                .when(grips, |this| {
                    this.when_some(dnd.focus_handle(&id), |this, focus| {
                        this.track_focus(&focus)
                    })
                    .role(Role::Button)
                    .aria_description(dnd.instructions())
                    .when_some(label, |this, label| this.aria_label(label))
                    .on_key_down(pick_up_key(dnd.clone(), id.clone()))
                })
                .children(crate::probe::here_interactive(
                    || crate::probe::key(&id, "handle"),
                    "dnd-handle",
                    crate::probe::square(),
                    None,
                )),
            theme,
        );
        HandleElement {
            dnd,
            id,
            grips,
            child: button.into_any_element(),
        }
    }
}

struct HandleElement {
    dnd: Dnd,
    id: DndId,
    /// Pega o item; senão, é só o desenho.
    grips: bool,
    child: AnyElement,
}

impl Element for HandleElement {
    type RequestLayoutState = ();
    type PrepaintState = Hitbox;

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
    ) -> (LayoutId, ()) {
        (self.child.request_layout(window, cx), ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) -> Hitbox {
        let hitbox = window.insert_hitbox(bounds, HitboxBehavior::Normal);
        self.child.prepaint(window, cx);
        hitbox
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        hitbox: &mut Hitbox,
        window: &mut Window,
        cx: &mut App,
    ) {
        if self.grips {
            listen(&self.dnd, &self.id, hitbox, true, window);
            window.set_cursor_style(engine::GRAB, hitbox);
        }
        self.child.paint(window, cx);
    }
}

/// Uma área com rolagem ([`Dnd::scroll_area`]).
pub struct DndScroll {
    dnd: Dnd,
    id: DndId,
    target: WheelTarget,
    child: AnyElement,
}

impl Element for DndScroll {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        Some(self.id.clone())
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
    ) -> (LayoutId, ()) {
        (self.child.request_layout(window, cx), ())
    }

    fn prepaint(
        &mut self,
        global_id: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        let (dnd, id, target) = (&self.dnd, &self.id, &self.target);
        let node = window.with_element_state(
            global_id.expect("a área tem id"),
            |kept: Option<Rc<ScrollNode>>, _| {
                let node = dnd.register_scroller(id, kept, target);
                (node.clone(), node)
            },
        );
        node.bounds
            .set(window.content_mask().bounds.intersect(&bounds));
        node.view.set(Some(window.current_view()));
        let child = &mut self.child;
        dnd.within(&node, || {
            child.prepaint(window, cx);
        });
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        self.child.paint(window, cx);
    }
}

/// A área do arraste (`DragDropProvider`): fica em volta de todos os itens e
/// alvos do mesmo [`Dnd`], uma por janela, ouve o ponteiro e desenha o cartão
/// flutuante.
pub struct DndArea {
    id: ElementId,
    dnd: Dnd,
    handlers: Handlers,
    child: Option<AnyElement>,
    style: StyleRefinement,
}

impl Styled for DndArea {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl DndArea {
    pub fn new(id: impl Into<ElementId>, dnd: &Dnd) -> Self {
        Self {
            id: id.into(),
            dnd: dnd.clone(),
            handlers: Handlers::default(),
            child: None,
            style: StyleRefinement::default(),
        }
    }

    pub fn child(mut self, child: impl IntoElement) -> Self {
        self.child = Some(child.into_any_element());
        self
    }

    /// Antes de começar (`beforedragstart`): `false` impede o arraste.
    pub fn before_start(
        mut self,
        allow: impl Fn(&DndEvent, &mut Window, &mut App) -> bool + 'static,
    ) -> Self {
        self.handlers.before_start = Some(Rc::new(allow));
        self
    }

    /// `dragstart`.
    pub fn on_start(mut self, f: impl Fn(&DndEvent, &mut Window, &mut App) + 'static) -> Self {
        self.handlers.start = Some(Rc::new(f));
        self
    }

    /// `dragmove`: a cada movimento.
    pub fn on_move(mut self, f: impl Fn(&DndEvent, &mut Window, &mut App) + 'static) -> Self {
        self.handlers.moved = Some(Rc::new(f));
        self
    }

    /// `dragover`: o alvo mudou (ou deixou de haver um).
    pub fn on_over(mut self, f: impl Fn(&DndEvent, &mut Window, &mut App) + 'static) -> Self {
        self.handlers.over = Some(Rc::new(f));
        self
    }

    /// `dragend`: soltou, ou desistiu ([`DndEvent::canceled`]).
    pub fn on_end(mut self, f: impl Fn(&DndEvent, &mut Window, &mut App) + 'static) -> Self {
        self.handlers.end = Some(Rc::new(f));
        self
    }

    /// Quando um item pode trocar de lugar com o alvo; o padrão é o item já
    /// ficar sob o ponteiro no lugar novo.
    pub fn settle_when(mut self, f: impl Fn(&DndEvent, &DndRef, &App) -> bool + 'static) -> Self {
        self.handlers.settle = Some(Rc::new(f));
        self
    }

    /// Limites do movimento, aplicados na ordem.
    pub fn modifiers(mut self, modifiers: impl IntoIterator<Item = Modifier>) -> Self {
        self.handlers.modifiers = modifiers.into_iter().collect();
        self
    }

    /// A rolagem perto das bordas; `None` a desliga.
    pub fn auto_scroll(mut self, options: impl Into<Option<AutoScroll>>) -> Self {
        self.handlers.auto_scroll = options.into();
        self
    }

    /// Quanto o item solto leva até o lugar; zero, vai direto.
    pub fn drop_animation(mut self, duration: Duration) -> Self {
        self.handlers.drop_duration = duration;
        self
    }

    /// Como arrastar pelo teclado, dito pelo leitor de tela no foco de um item
    /// (`screenReaderInstructions`).
    pub fn instructions(mut self, text: impl Into<SharedString>) -> Self {
        self.handlers.instructions = text.into();
        self
    }

    /// O texto dito pelo leitor de tela (o padrão é em inglês); `None` não
    /// diz nada.
    pub fn announcements(
        mut self,
        text: impl Fn(Announcement, &DndEvent) -> Option<SharedString> + 'static,
    ) -> Self {
        self.handlers.announce = Rc::new(text);
        self
    }
}

impl Element for DndArea {
    type RequestLayoutState = AnyElement;
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        Some(self.id.clone())
    }

    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        global_id: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, AnyElement) {
        let dnd = &self.dnd;
        window.with_element_state(
            global_id.expect("a área tem id"),
            |kept: Option<Mount>, window| ((), dnd.mount(kept, window, cx)),
        );
        self.dnd
            .frame_start(std::mem::take(&mut self.handlers), window, cx);
        let mut child = div()
            .relative()
            .size_full()
            .refine_style(&self.style)
            .children(self.child.take())
            .child(Live(self.dnd.announcement()))
            .on_key_up({
                let dnd = self.dnd.clone();
                move |_: &KeyUpEvent, _, _| dnd.key_released()
            })
            .into_any_element();
        (child.request_layout(window, cx), child)
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        child: &mut AnyElement,
        window: &mut Window,
        cx: &mut App,
    ) {
        child.prepaint(window, cx);
        if let Some(frame) = self.dnd.frame_end(bounds, window, cx) {
            let card = self.dnd.float(|| {
                let mut card = div()
                    .id("dnd-overlay")
                    .flex()
                    .items_start()
                    .w(frame.width)
                    .child((frame.overlay)(window, cx))
                    .into_any_element();
                card.layout_as_root(
                    size(
                        AvailableSpace::Definite(frame.width),
                        AvailableSpace::MinContent,
                    ),
                    window,
                    cx,
                );
                card
            });
            window.defer_draw(card, frame.origin, LIFTED, None);
        }
        if self.dnd.is_dragging() {
            let mut cover = Cover.into_any_element();
            cover.layout_as_root(AvailableSpace::min_size(), window, cx);
            window.defer_draw(cover, Point::default(), LIFTED - 1, None);
        }
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        child: &mut AnyElement,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        let dnd = self.dnd.clone();
        window.on_mouse_event(move |_: &MouseDownEvent, phase, _, _| {
            if phase == DispatchPhase::Capture {
                dnd.unblock();
            }
        });
        child.paint(window, cx);
        let dnd = self.dnd.clone();
        window.on_mouse_event(move |event: &MouseMoveEvent, phase, window, cx| {
            if phase == DispatchPhase::Capture {
                let pressed = event.dragging();
                dnd.pointer_moved(DndInput::Pointer, event.position, pressed, window, cx);
            }
        });
        // Depois dos filhos: cada um já esqueceu o clique dele na captura, e
        // soltar o item não conta como clique em nada.
        let dnd = self.dnd.clone();
        window.on_mouse_event(move |event: &MouseUpEvent, phase, window, cx| {
            if phase == DispatchPhase::Capture
                && event.button == MouseButton::Left
                && dnd.released(DndInput::Pointer, event.position, window, cx)
            {
                cx.stop_propagation();
            }
        });
        let dnd = self.dnd.clone();
        window.on_mouse_event(move |event: &LongPressEvent, phase, window, cx| {
            if phase != DispatchPhase::Capture || !dnd.is_dragging() {
                return;
            }
            match event.phase {
                TouchPhase::Moved => {
                    dnd.pointer_moved(DndInput::Touch, event.position, true, window, cx);
                }
                TouchPhase::Ended => {
                    dnd.released(DndInput::Touch, event.position, window, cx);
                }
                TouchPhase::Cancelled => dnd.abort(window, cx),
                _ => return,
            }
            cx.stop_propagation();
        });
    }
}

/// Durante o arraste, a janela inteira: nada por baixo responde ao ponteiro,
/// só à roda, e o cursor é a mão fechada.
struct Cover;

impl Element for Cover {
    type RequestLayoutState = ();
    type PrepaintState = Hitbox;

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
    ) -> (LayoutId, ()) {
        (window.request_layout(Default::default(), [], cx), ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        _: &mut App,
    ) -> Hitbox {
        let whole = Bounds::new(Point::default(), window.viewport_size());
        window.insert_hitbox(whole, HitboxBehavior::BlockMouseExceptScroll)
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        _: &mut Hitbox,
        window: &mut Window,
        _: &mut App,
    ) {
        window.set_window_cursor_style(engine::GRABBING);
    }
}

/// O que o leitor de tela ouve quando muda (`aria-live="polite"`), sem nada na
/// tela.
struct Live(SharedString);

impl Element for Live {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        Some("dnd-live".into())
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
    ) -> (LayoutId, ()) {
        let style = crate::kit::Style {
            position: crate::kit::Position::Absolute,
            ..Default::default()
        };
        (window.request_layout(style, [], cx), ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        _: &mut Window,
        _: &mut App,
    ) {
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        _: &mut (),
        _: &mut Window,
        _: &mut App,
    ) {
    }

    fn a11y_role(&self) -> Option<Role> {
        Some(Role::Status)
    }

    fn write_a11y_info(&self, node: &mut accesskit::Node) {
        node.set_live(accesskit::Live::Polite);
        if !self.0.is_empty() {
            node.set_label(self.0.to_string());
            node.set_value(self.0.to_string());
        }
    }
}
