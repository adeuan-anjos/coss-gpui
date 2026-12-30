//! O gerente do arraste — port de `packages/abstract` (`DragDropManager`,
//! `DragActions`, `CollisionObserver`, `CollisionNotifier`), dos sensores e da
//! rolagem automática de `packages/dom` do dnd kit (MIT, Claudéric Demers).

use std::any::Any;
use std::cell::{Cell, RefCell};
use std::collections::{HashMap, VecDeque};
use std::rc::{Rc, Weak};
use std::time::{Duration, Instant};

use super::collision::{
    Collision, CollisionDetector, CollisionInput, CollisionPriority, Direction, Modifier,
    ModifierInput, corners, distance, settles,
};
use crate::kit::{
    AnyElement, App, AsyncWindowContext, Bounds, ElementId, EntityId, FocusHandle, Keystroke,
    Pixels, Point, SharedString, Subscription, Task, Window, point, px,
};
use crate::smooth_wheel::WheelTarget;

/// Quem é um item ou um alvo. Não se repete dentro do mesmo [`Dnd`], nem entre
/// um item e um alvo: quem é os dois é um [`Dnd::sortable`].
pub type DndId = ElementId;

/// `defaultSortableTransition`: quanto os vizinhos levam para abrir espaço.
pub const SORT_DURATION: Duration = Duration::from_millis(250);
/// `dropAnimation`: quanto o item solto leva até o lugar.
pub const DROP_DURATION: Duration = Duration::from_millis(250);

/// `cubic-bezier(0.25, 1, 0.5, 1)`.
fn sort_curve(t: f32) -> f32 {
    crate::style::cubic_bezier(0.25, 1., 0.5, 1., t)
}

/// Um deslocamento que some com o tempo.
#[derive(Clone, Copy)]
pub(crate) struct Glide {
    from: Point<Pixels>,
    start: Instant,
    duration: Duration,
}

impl Glide {
    fn new(from: Point<Pixels>, duration: Duration) -> Self {
        Self {
            from,
            start: crate::clock::instant(),
            duration,
        }
    }

    /// O que falta andar, ou `None` no fim.
    fn offset(&self, now: Instant) -> Option<Point<Pixels>> {
        let t = progress(self.start, self.duration, now);
        (t < 1.).then(|| self.from * (1. - sort_curve(t)))
    }
}

fn progress(start: Instant, duration: Duration, now: Instant) -> f32 {
    if duration.is_zero() {
        return 1.;
    }
    (now.saturating_duration_since(start).as_secs_f32() / duration.as_secs_f32()).min(1.)
}

/// O que começa o arraste depois de apertar (`activationConstraints`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Activation {
    /// Andar esta distância; com `tolerance`, passar dela desiste.
    Distance { value: f32, tolerance: Option<f32> },
    /// Segurar por este tempo sem andar mais que `tolerance`.
    Delay { time: Duration, tolerance: f32 },
}

/// O padrão de um item sem alça: andar 5 px ou segurar 200 ms. Na alça, o
/// arraste começa ao apertar.
pub const DEFAULT_ACTIVATION: &[Activation] = &[
    Activation::Delay {
        time: Duration::from_millis(200),
        tolerance: 10.,
    },
    Activation::Distance {
        value: 5.,
        tolerance: None,
    },
];

/// Com o que o arraste é feito.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DndInput {
    Pointer,
    Touch,
    Keyboard,
}

/// O que se vê do item enquanto ele é arrastado (`feedback`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Feedback {
    /// Sem [`DndItem::overlay`](super::DndItem::overlay), o próprio item sai
    /// do lugar e deixa o espaço vazio; com ele, o original fica apagado.
    #[default]
    Default,
    /// O original no lugar com esta opacidade, com o cartão flutuante.
    Clone(f32),
    /// Só o gesto: nada muda de lugar.
    None,
}

/// A rolagem automática perto das bordas (`AutoScroller`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AutoScroll {
    /// Px por quadro de 60 Hz na borda da área.
    pub acceleration: f32,
    /// A fração da área, de cada lado, em que ela rola.
    pub threshold: Point<f32>,
}

impl Default for AutoScroll {
    fn default() -> Self {
        Self {
            acceleration: 25.,
            threshold: Point { x: 0.2, y: 0.2 },
        }
    }
}

/// Um item ou alvo, num [`DndEvent`].
#[derive(Clone)]
pub struct DndRef {
    pub id: DndId,
    pub kind: Option<SharedString>,
    pub group: Option<DndId>,
    pub index: Option<usize>,
    /// O nome dito pelo leitor de tela.
    pub label: Option<SharedString>,
    /// Onde ele está na janela, sem as animações.
    pub bounds: Bounds<Pixels>,
    pub(crate) data: Option<Rc<dyn Any>>,
    pub(crate) strip: bool,
}

impl DndRef {
    /// O que foi guardado com [`DndItem::data`](super::DndItem::data).
    pub fn data<T: 'static>(&self) -> Option<&T> {
        self.data.as_ref()?.downcast_ref()
    }

    fn name(&self) -> SharedString {
        self.label
            .clone()
            .unwrap_or_else(|| self.id.to_string().into())
    }
}

/// O estado do arraste no momento de um aviso.
#[derive(Clone)]
pub struct DndEvent {
    /// O item, com o grupo, a posição e a caixa de agora.
    pub source: DndRef,
    pub target: Option<DndRef>,
    pub input: DndInput,
    /// Onde o ponteiro está.
    pub position: Point<Pixels>,
    /// Quanto o item andou, já com os modificadores.
    pub transform: Point<Pixels>,
    /// A caixa do item arrastado.
    pub shape: Bounds<Pixels>,
    /// O grupo e a posição de antes do arraste.
    pub initial_group: Option<DndId>,
    pub initial_index: Option<usize>,
    /// Só no `on_end`: desistiu (Esc, janela trocada).
    pub canceled: bool,
}

/// O que o leitor de tela ouve ([`DndArea::announcements`]).
///
/// [`DndArea::announcements`]: super::DndArea::announcements
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Announcement {
    Start,
    Over,
    End,
}

fn default_announcement(what: Announcement, event: &DndEvent) -> Option<SharedString> {
    let source = event.source.name();
    let target = event.target.as_ref();
    Some(match (what, target) {
        (Announcement::Start, _) => format!("Picked up draggable item {source}.").into(),
        (Announcement::Over, Some(t)) if t.id == event.source.id => return None,
        (Announcement::Over, Some(t)) => format!(
            "Draggable item {source} was moved over droppable target {}.",
            t.name()
        )
        .into(),
        (Announcement::Over, None) => {
            format!("Draggable item {source} is no longer over a droppable target.").into()
        }
        (Announcement::End, _) if event.canceled => {
            format!("Dragging was cancelled. Draggable item {source} was dropped.").into()
        }
        (Announcement::End, Some(t)) => format!(
            "Draggable item {source} was dropped over droppable target {}",
            t.name()
        )
        .into(),
        (Announcement::End, None) => format!("Draggable item {source} was dropped.").into(),
    })
}

type Listener = Rc<dyn Fn(&DndEvent, &mut Window, &mut App)>;
type Allow = Rc<dyn Fn(&DndEvent, &mut Window, &mut App) -> bool>;
type Settle = Rc<dyn Fn(&DndEvent, &DndRef, &App) -> bool>;
type Announce = Rc<dyn Fn(Announcement, &DndEvent) -> Option<SharedString>>;
type Accepts = Rc<dyn Fn(&DndRef) -> bool>;
pub(crate) type Take = Rc<dyn Fn(&DndEvent, &mut Window, &mut App) -> bool>;

/// Os ouvintes e as opções da área, trocados a cada quadro.
#[derive(Clone)]
pub(crate) struct Handlers {
    pub before_start: Option<Allow>,
    pub start: Option<Listener>,
    pub moved: Option<Listener>,
    pub over: Option<Listener>,
    pub end: Option<Listener>,
    pub settle: Option<Settle>,
    pub announce: Announce,
    pub modifiers: Rc<[Modifier]>,
    pub auto_scroll: Option<AutoScroll>,
    pub drop_duration: Duration,
    pub instructions: SharedString,
}

/// `defaultScreenReaderInstructions`.
const INSTRUCTIONS: &str = "To pick up a draggable item, press the space bar. While dragging, use the arrow keys to move the item in a given direction. Press space again to drop the item in its new position, or press escape to cancel.";

impl Default for Handlers {
    fn default() -> Self {
        Self {
            before_start: None,
            start: None,
            moved: None,
            over: None,
            end: None,
            settle: None,
            announce: Rc::new(default_announcement),
            modifiers: Rc::new([]),
            auto_scroll: Some(AutoScroll::default()),
            drop_duration: DROP_DURATION,
            instructions: INSTRUCTIONS.into(),
        }
    }
}

pub(crate) type OverlayFn = Rc<dyn Fn(&mut Window, &mut App) -> AnyElement>;

/// O que um elemento diz de si a cada quadro.
#[derive(Clone)]
pub(crate) struct Spec {
    pub draggable: bool,
    pub droppable: bool,
    pub kind: Option<SharedString>,
    pub accept: Option<Rc<[SharedString]>>,
    pub accepts: Option<Accepts>,
    pub group: Option<DndId>,
    pub index: Option<usize>,
    pub label: Option<SharedString>,
    pub data: Option<Rc<dyn Any>>,
    pub detector: CollisionDetector,
    pub priority: Option<CollisionPriority>,
    pub activation: Option<Rc<[Activation]>>,
    pub modifiers: Option<Rc<[Modifier]>>,
    pub feedback: Feedback,
    pub overlay: Option<OverlayFn>,
    /// `None`: os vizinhos pulam para o lugar.
    pub transition: Option<Duration>,
    /// Anima também fora de um arraste (`transition.idle`).
    pub transition_idle: bool,
    /// Com alça, o corpo do item também o pega.
    pub anywhere: bool,
    /// Uma aba ou a faixa dela: como alvo, desenha de novo a cada movimento.
    pub strip: bool,
    /// Solto aqui. Devolve se ficou: sem cartão voando de volta.
    pub on_drop: Option<Take>,
}

pub(crate) struct Node {
    pub id: DndId,
    pub spec: RefCell<Spec>,
    pub bounds: Cell<Bounds<Pixels>>,
    pub visible: Cell<Bounds<Pixels>>,
    pub seen: Cell<bool>,
    pub view: Cell<Option<EntityId>>,
    pub has_handle: Cell<bool>,
    pub focus: FocusHandle,
    /// O lugar na lista em que ele foi visto por último.
    place: RefCell<(Option<DndId>, Option<usize>)>,
    glide: Cell<Option<Glide>>,
    /// A área com rolagem em que ele está.
    scroller: RefCell<Option<Weak<ScrollNode>>>,
}

impl Node {
    /// As áreas com rolagem em volta dele, a de dentro primeiro.
    fn scrollers(&self) -> impl Iterator<Item = Rc<ScrollNode>> + use<> {
        let up = |node: &RefCell<Option<Weak<ScrollNode>>>| node.borrow().as_ref()?.upgrade();
        std::iter::successors(up(&self.scroller), move |node| up(&node.parent))
    }

    fn reference(&self) -> DndRef {
        let spec = self.spec.borrow();
        DndRef {
            id: self.id.clone(),
            kind: spec.kind.clone(),
            group: spec.group.clone(),
            index: spec.index,
            label: spec.label.clone(),
            bounds: self.bounds.get(),
            data: spec.data.clone(),
            strip: spec.strip,
        }
    }

    fn accepts(&self, source: &DndRef) -> bool {
        let spec = self.spec.borrow();
        if !spec.droppable || !self.seen.get() {
            return false;
        }
        if let Some(accepts) = &spec.accepts {
            return accepts(source);
        }
        spec.accept.as_ref().is_none_or(|accept| {
            source
                .kind
                .as_ref()
                .is_some_and(|kind| accept.contains(kind))
        })
    }
}

pub(crate) struct ScrollNode {
    pub target: RefCell<WheelTarget>,
    pub bounds: Cell<Bounds<Pixels>>,
    /// A área com rolagem em volta desta.
    parent: RefCell<Option<Weak<ScrollNode>>>,
    pub view: Cell<Option<EntityId>>,
    /// Quanto ela estava rolada no último quadro.
    at: Cell<Point<Pixels>>,
}

struct Pending {
    source: DndId,
    at: Point<Pixels>,
    constraints: Vec<Activation>,
    /// A janela estava na frente: ao deixar de estar, o gesto não vale mais.
    focused: bool,
    _timer: Option<Task<()>>,
}

struct Drag {
    source: DndRef,
    input: DndInput,
    initial: Bounds<Pixels>,
    origin: Point<Pixels>,
    position: Point<Pixels>,
    direction: Option<Direction>,
    transform: Point<Pixels>,
    target: Option<DndId>,
    /// O alvo entregue por último e a entrada (movimento do ponteiro) que o
    /// deu: a mesma entrada não o entrega de novo depois que a lista muda.
    applied: Option<(u64, Option<DndId>)>,
    moves: u64,
    /// Teclado: o alvo pedido e o lugar do item antes dele. No quadro
    /// seguinte, a caixa vai para onde o item ficou.
    follow: Option<(DndId, Option<DndId>, Option<usize>)>,
    glide: Option<Glide>,
    /// Teclado: a tecla que pegou o item ainda está apertada.
    key_held: bool,
    unlocked: Unlocked,
    scrolled_at: Option<Instant>,
    scroller: Option<DndId>,
    overlay: Option<OverlayFn>,
    feedback: Feedback,
    /// Já soltou, com a lista ainda por desenhar: acaba no próximo quadro.
    releasing: bool,
    /// A janela estava na frente: ao deixar de estar, o arraste acaba.
    focused: bool,
    _keys: Subscription,
}

/// `ScrollIntentTracker`: a área só rola para um lado depois que o ponteiro
/// andou para ele. Pegar um item já perto da borda não a faz sair andando.
#[derive(Clone, Copy, Default)]
struct Unlocked {
    left: bool,
    right: bool,
    up: bool,
    down: bool,
}

impl Drag {
    fn shape(&self) -> Bounds<Pixels> {
        self.initial + self.transform
    }

    /// Do canto do item a onde o ponteiro o pegou.
    fn grab(&self) -> Point<Pixels> {
        self.origin - self.initial.origin
    }

    fn event(&self, target: Option<DndRef>, canceled: bool) -> DndEvent {
        DndEvent {
            source: self.source.clone(),
            target,
            input: self.input,
            position: self.position,
            transform: self.transform,
            shape: self.shape(),
            initial_group: self.source.group.clone(),
            initial_index: self.source.index,
            canceled,
        }
    }
}

struct Dropping {
    source: DndId,
    from: Bounds<Pixels>,
    start: Instant,
    duration: Duration,
    overlay: Option<OverlayFn>,
    feedback: Feedback,
    grab: Point<Pixels>,
}

#[derive(Default)]
struct State {
    nodes: HashMap<DndId, Weak<Node>>,
    scrollers: HashMap<DndId, Weak<ScrollNode>>,
    pending: Option<Pending>,
    drag: Option<Drag>,
    dropping: Option<Dropping>,
    view: Option<EntityId>,
    area: Bounds<Pixels>,
    announcement: SharedString,
}

#[derive(Default)]
struct Shared {
    state: RefCell<State>,
    handlers: RefCell<Handlers>,
    /// Quanto os itens de fora já deslocaram o que está sendo desenhado: a
    /// caixa de um item não conta a animação de quem o contém.
    shifted: Cell<Point<Pixels>>,
    /// Um controle dentro do item ficou com o clique ([`Dnd::no_drag`]).
    blocked: Cell<bool>,
    collide_later: Cell<bool>,
    /// A lista pode ter mudado e ainda não foi desenhada: as caixas e as
    /// posições guardadas são as de antes.
    stale: Cell<bool>,
    /// A faixa de abas não tem mais a aba arrastada ([`Dnd::lose`]).
    lost: Cell<bool>,
    /// O cartão flutuante está sendo montado: a alça dele é só o desenho.
    floating: Cell<bool>,
    /// Setas que chegaram antes de a anterior aparecer na tela.
    steps: RefCell<VecDeque<Step>>,
    /// A área com rolagem que está sendo desenhada.
    inside: RefCell<Option<Weak<ScrollNode>>>,
    /// A [`DndArea`](super::DndArea) que está na tela ([`Mount`]).
    owner: Cell<u64>,
    /// Quantas vezes a busca do alvo rodou (testes e medidas).
    searches: Cell<u64>,
}

/// Uma seta à espera do quadro.
#[derive(Clone, Copy)]
struct Step {
    direction: Direction,
    /// Com Shift.
    far: bool,
    /// Quantas vezes a lista já rolou à procura do vizinho.
    tries: u8,
}

/// A [`DndArea`](super::DndArea) na tela, no estado do elemento dela. Quando
/// ela sai, o arraste acaba e os ouvintes são soltos: eles costumam segurar
/// quem guarda o [`Dnd`], e o ciclo nunca seria liberado.
pub(crate) struct Mount {
    dnd: Dnd,
    token: u64,
    cx: AsyncWindowContext,
}

impl Drop for Mount {
    fn drop(&mut self) {
        let dnd = self.dnd.clone();
        // Outra área já tomou o lugar desta.
        if dnd.0.owner.get() != self.token {
            return;
        }
        dnd.0.owner.set(0);
        let busy = {
            let state = dnd.0.state.borrow();
            state.drag.is_some() || state.pending.is_some()
        };
        if !busy {
            dnd.release();
            return;
        }
        // Aqui a janela está ocupada desenhando.
        self.cx
            .spawn(async move |cx| {
                cx.update(|window, cx| {
                    if dnd.0.owner.get() == 0 {
                        dnd.abort(window, cx);
                    }
                })
                .ok();
                if dnd.0.owner.get() == 0 {
                    dnd.release();
                }
            })
            .detach();
    }
}

/// O arraste de uma área: guarde um por quadro, lista ou janela e passe-o às
/// peças ([`Dnd::draggable`], [`Dnd::droppable`], [`Dnd::sortable`],
/// [`DndArea`](super::DndArea)). Barato de clonar.
#[derive(Clone, Default)]
pub struct Dnd(Rc<Shared>);

/// Como um item é desenhado agora.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Look {
    Rest,
    /// Apagado no lugar, com o cartão flutuante por cima.
    Faded(f32),
    /// Fora do lugar, com o canto aqui.
    Lifted(Point<Pixels>),
}

pub(crate) struct OverlayFrame {
    pub overlay: OverlayFn,
    pub origin: Point<Pixels>,
    pub width: Pixels,
}

impl Dnd {
    pub fn new() -> Self {
        Self::default()
    }

    /// Se há um item sendo arrastado.
    pub fn is_dragging(&self) -> bool {
        self.0.state.borrow().drag.is_some()
    }

    /// O item arrastado, com o grupo e a posição de antes do arraste.
    pub fn source(&self) -> Option<DndRef> {
        let state = self.0.state.borrow();
        state.drag.as_ref().map(|drag| drag.source.clone())
    }

    /// Se o item está sendo arrastado ou voltando ao lugar.
    pub fn is_source(&self, id: &DndId) -> bool {
        let state = self.0.state.borrow();
        state.drag.as_ref().is_some_and(|d| d.source.id == *id)
            || state.dropping.as_ref().is_some_and(|d| d.source == *id)
    }

    /// O alvo de agora.
    pub fn target(&self) -> Option<DndId> {
        self.0.state.borrow().drag.as_ref()?.target.clone()
    }

    /// `isDropTarget`.
    pub fn is_target(&self, id: &DndId) -> bool {
        let state = self.0.state.borrow();
        state
            .drag
            .as_ref()
            .is_some_and(|d| d.target.as_ref() == Some(id))
    }

    /// O arraste de agora, com o alvo.
    pub(crate) fn motion(&self) -> Option<DndEvent> {
        let event = {
            let state = self.0.state.borrow();
            state.drag.as_ref()?.event(None, false)
        };
        let target = self.target().and_then(|id| self.reference(&id));
        Some(DndEvent { target, ..event })
    }

    /// Do canto do item a onde o ponteiro o pegou, também ao soltar. O ponto do
    /// ponteiro no aviso não conta os modificadores.
    pub(crate) fn grab(&self) -> Point<Pixels> {
        let state = self.0.state.borrow();
        let drag = state.drag.as_ref().map(Drag::grab);
        drag.or_else(|| state.dropping.as_ref().map(|drop| drop.grab))
            .unwrap_or_default()
    }

    /// Se os dois são o mesmo arraste.
    pub(crate) fn same(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }

    /// O item arrastado saiu da lista: se nenhum outro lugar o desenhar neste
    /// quadro, o arraste acaba. Só quem tem a lista toda sabe disso: numa lista
    /// que desenha só as linhas à vista, sair da tela não é sair da lista.
    pub(crate) fn lose(&self) {
        self.0.lost.set(true);
    }

    /// Quantas buscas de alvo já rodaram; para medir.
    #[doc(hidden)]
    pub fn searches(&self) -> u64 {
        self.0.searches.get()
    }

    /// A área está sendo desenhada. O registro dela, no estado do elemento.
    pub(crate) fn mount(&self, kept: Option<Mount>, window: &Window, cx: &App) -> Mount {
        thread_local!(static NEXT: Cell<u64> = const { Cell::new(1) });
        let mount = kept
            .filter(|mount| Rc::ptr_eq(&mount.dnd.0, &self.0))
            .unwrap_or_else(|| Mount {
                dnd: self.clone(),
                token: NEXT.replace(NEXT.get() + 1),
                cx: window.to_async(cx),
            });
        self.0.owner.set(mount.token);
        mount
    }

    /// Solta tudo o que é de quem usa, sem avisar.
    fn release(&self) {
        self.abandon();
        let dropping = self.0.state.borrow_mut().dropping.take();
        let handlers = self.0.handlers.take();
        drop((dropping, handlers));
    }

    /// O arraste acaba sem aviso: o item não existe mais.
    pub(crate) fn abandon(&self) {
        let (drag, pending) = {
            let mut state = self.0.state.borrow_mut();
            (state.drag.take(), state.pending.take())
        };
        drop((drag, pending));
    }

    /// A lista mudou fora do arraste: até ela ser desenhada, as posições
    /// guardadas são as de antes.
    pub(crate) fn changed(&self) {
        if self.is_dragging() {
            self.0.stale.set(true);
        }
    }

    pub(crate) fn set_handlers(&self, handlers: Handlers) {
        *self.0.handlers.borrow_mut() = handlers;
    }

    fn handlers(&self) -> Handlers {
        self.0.handlers.borrow().clone()
    }

    fn node(&self, id: &DndId) -> Option<Rc<Node>> {
        self.0.state.borrow().nodes.get(id)?.upgrade()
    }

    pub(crate) fn reference(&self, id: &DndId) -> Option<DndRef> {
        self.node(id).map(|node| node.reference())
    }

    /// O registro do elemento, o mesmo enquanto ele for desenhado em algum
    /// lugar (também ao passar de uma coluna para outra).
    pub(crate) fn register(
        &self,
        id: &DndId,
        kept: Option<Rc<Node>>,
        spec: Spec,
        cx: &mut App,
    ) -> Rc<Node> {
        let kept = kept.filter(|node| node.id == *id);
        let current = self.node(id);
        let node = match (current, kept) {
            (Some(node), _) => node,
            (None, Some(node)) => {
                self.insert(&node);
                node
            }
            (None, None) => {
                let node = Rc::new(Node {
                    id: id.clone(),
                    place: RefCell::new((spec.group.clone(), spec.index)),
                    spec: RefCell::new(spec),
                    bounds: Cell::default(),
                    visible: Cell::default(),
                    seen: Cell::new(false),
                    view: Cell::new(None),
                    has_handle: Cell::new(false),
                    focus: cx.focus_handle().tab_stop(true),
                    glide: Cell::new(None),
                    scroller: RefCell::default(),
                });
                self.insert(&node);
                return node;
            }
        };
        node.spec.replace(spec);
        node
    }

    fn insert(&self, node: &Rc<Node>) {
        let nodes = &mut self.0.state.borrow_mut().nodes;
        // Tira os que já saíram da tela, de vez em quando.
        if nodes.len() == nodes.capacity() {
            nodes.retain(|_, node| node.strong_count() > 0);
        }
        nodes.insert(node.id.clone(), Rc::downgrade(node));
    }

    pub(crate) fn register_scroller(
        &self,
        id: &DndId,
        kept: Option<Rc<ScrollNode>>,
        target: &WheelTarget,
    ) -> Rc<ScrollNode> {
        let node = kept.unwrap_or_else(|| {
            Rc::new(ScrollNode {
                target: RefCell::new(target.clone()),
                bounds: Cell::default(),
                parent: RefCell::default(),
                view: Cell::new(None),
                at: Cell::new(target.scrolled()),
            })
        });
        *node.target.borrow_mut() = target.clone();
        let scrollers = &mut self.0.state.borrow_mut().scrollers;
        if scrollers.len() == scrollers.capacity() {
            scrollers.retain(|_, node| node.strong_count() > 0);
        }
        scrollers.insert(id.clone(), Rc::downgrade(&node));
        node
    }

    /// Desenha o que está dentro de uma área com rolagem.
    pub(crate) fn within(&self, node: &Rc<ScrollNode>, draw: impl FnOnce()) {
        let outer = self.0.inside.replace(Some(Rc::downgrade(node)));
        node.parent.replace(outer.clone());
        draw();
        self.0.inside.replace(outer);
        // A roda andou com o ponteiro parado: o que está sob ele mudou.
        let at = node.target.borrow().scrolled();
        if node.at.replace(at) != at {
            let state = self.0.state.borrow();
            let drag = state.drag.as_ref();
            if drag.is_some_and(|drag| drag.input != DndInput::Keyboard) {
                self.0.collide_later.set(true);
            }
        }
    }

    pub(crate) fn focus_handle(&self, id: &DndId) -> Option<FocusHandle> {
        self.node(id).map(|node| node.focus.clone())
    }

    /// Monta o cartão flutuante.
    pub(crate) fn float<R>(&self, build: impl FnOnce() -> R) -> R {
        self.0.floating.set(true);
        let result = build();
        self.0.floating.set(false);
        result
    }

    /// Se a alça de `id` o pega: não a do cartão flutuante nem a de um item
    /// que não se arrasta.
    pub(crate) fn grips(&self, id: &DndId) -> bool {
        !self.0.floating.get()
            && self
                .node(id)
                .is_none_or(|node| node.spec.borrow().draggable)
    }

    pub(crate) fn mark_handle(&self, id: &DndId) {
        if let Some(node) = self.node(id) {
            node.has_handle.set(true);
        }
    }

    pub(crate) fn block(&self) {
        self.0.blocked.set(true);
    }

    pub(crate) fn unblock(&self) {
        self.0.blocked.set(false);
    }

    /// Guarda onde o item está neste quadro e devolve quanto desenhá-lo fora
    /// do lugar (a animação de quem mudou de posição na lista).
    pub(crate) fn place(
        &self,
        node: &Node,
        bounds: Bounds<Pixels>,
        window: &mut Window,
        cx: &mut App,
    ) -> Point<Pixels> {
        let bounds = bounds - self.0.shifted.get();
        let now = crate::clock::instant();
        let spec = node.spec.borrow();
        let place = (spec.group.clone(), spec.index);
        if *node.place.borrow() != place {
            let busy = {
                let state = self.0.state.borrow();
                state.drag.is_some() || state.dropping.is_some()
            };
            let from = node.bounds.get().origin
                + node
                    .glide
                    .get()
                    .and_then(|glide| glide.offset(now))
                    .unwrap_or_default();
            let delta = from - bounds.origin;
            node.glide.set(match spec.transition {
                Some(duration)
                    if node.seen.get()
                        && (busy || spec.transition_idle)
                        && !cx.reduce_motion()
                        && delta != Point::default() =>
                {
                    Some(Glide::new(delta, duration))
                }
                _ => None,
            });
            node.place.replace(place);
        }
        node.bounds.set(bounds);
        node.visible
            .set(window.content_mask().bounds.intersect(&bounds));
        node.seen.set(true);
        node.view.set(Some(window.current_view()));
        node.scroller.replace(self.0.inside.borrow().clone());
        let Some(offset) = node.glide.get().and_then(|glide| glide.offset(now)) else {
            node.glide.set(None);
            return Point::default();
        };
        window.request_animation_frame();
        window.pixel_snap_point(offset)
    }

    /// Desenha o que está dentro do item com ele deslocado.
    pub(crate) fn shifted<R>(&self, by: Point<Pixels>, draw: impl FnOnce() -> R) -> R {
        let before = self.0.shifted.get();
        self.0.shifted.set(before + by);
        let result = draw();
        self.0.shifted.set(before);
        result
    }

    pub(crate) fn look(&self, id: &DndId, window: &Window) -> Look {
        let state = self.0.state.borrow();
        let now = crate::clock::instant();
        let (feedback, overlay, origin) =
            if let Some(drag) = state.drag.as_ref().filter(|drag| drag.source.id == *id) {
                let glide = drag.glide.and_then(|g| g.offset(now)).unwrap_or_default();
                (
                    drag.feedback,
                    drag.overlay.is_some(),
                    drag.shape().origin + glide,
                )
            } else if let Some(drop) = state.dropping.as_ref().filter(|drop| drop.source == *id) {
                let to = state.nodes.get(id).and_then(Weak::upgrade);
                let to = to.map_or(drop.from.origin, |node| node.bounds.get().origin);
                let t = crate::style::css_ease(progress(drop.start, drop.duration, now));
                (
                    drop.feedback,
                    drop.overlay.is_some(),
                    drop.from.origin + (to - drop.from.origin) * t,
                )
            } else {
                return Look::Rest;
            };
        match (feedback, overlay) {
            (Feedback::None, _) => Look::Rest,
            (Feedback::Clone(opacity), _) => Look::Faded(opacity),
            (Feedback::Default, true) => Look::Faded(0.5),
            (Feedback::Default, false) => Look::Lifted(window.pixel_snap_point(origin)),
        }
    }

    fn notify(&self, ids: &[&DndId], cx: &mut App) {
        let mut views: Vec<EntityId> = Vec::new();
        {
            let state = self.0.state.borrow();
            views.extend(state.view);
            for id in ids {
                let node = state.nodes.get(*id).and_then(Weak::upgrade);
                if let Some(view) = node.and_then(|node| node.view.get())
                    && !views.contains(&view)
                {
                    views.push(view);
                }
            }
        }
        for view in views {
            cx.notify(view);
        }
    }

    /// Desenha de novo uma view de dentro da área: a animação da área não a
    /// alcança quando ela está em cache.
    fn wake(&self, view: Option<EntityId>, window: &Window) {
        if let Some(view) = view
            && self.0.state.borrow().view != Some(view)
        {
            window.on_next_frame(move |_, cx| cx.notify(view));
        }
    }

    /// O evento com o item onde ele está agora.
    fn live(&self, mut event: DndEvent) -> DndEvent {
        if let Some(now) = self.reference(&event.source.id) {
            event.source = now;
        }
        event
    }

    fn announce(&self, what: Announcement, event: &DndEvent) {
        let text = (self.0.handlers.borrow().announce)(what, event);
        if let Some(text) = text {
            self.0.state.borrow_mut().announcement = text;
        }
    }

    pub(crate) fn instructions(&self) -> SharedString {
        self.0.handlers.borrow().instructions.clone()
    }

    pub(crate) fn announcement(&self) -> SharedString {
        self.0.state.borrow().announcement.clone()
    }

    // --- Começo ---

    /// Apertou um item ou a alça dele. Devolve se o arraste ficou com o gesto.
    pub(crate) fn press(
        &self,
        id: &DndId,
        at: Point<Pixels>,
        handle: bool,
        window: &mut Window,
        cx: &mut App,
    ) -> bool {
        let Some(node) = self.node(id) else {
            return false;
        };
        {
            let state = self.0.state.borrow();
            let spec = node.spec.borrow();
            if !spec.draggable
                || state.pending.is_some()
                || state.drag.is_some()
                || self.0.blocked.get()
                || (node.has_handle.get() && !handle && !spec.anywhere)
            {
                return false;
            }
        }
        let constraints = match (&node.spec.borrow().activation, handle) {
            (Some(own), _) => own.to_vec(),
            (None, true) => Vec::new(),
            (None, false) => DEFAULT_ACTIVATION.to_vec(),
        };
        if constraints.is_empty() {
            return self.start(id, at, DndInput::Pointer, window, cx);
        }
        let delay = constraints.iter().find_map(|c| match c {
            Activation::Delay { time, .. } => Some(*time),
            _ => None,
        });
        let timer = delay.map(|time| {
            let (dnd, id) = (self.clone(), id.clone());
            window.spawn(cx, async move |cx| {
                cx.background_executor().timer(time).await;
                cx.update(|window, cx| dnd.held(&id, window, cx)).ok();
            })
        });
        self.0.state.borrow_mut().pending = Some(Pending {
            source: id.clone(),
            at,
            constraints,
            focused: window.is_window_active(),
            _timer: timer,
        });
        true
    }

    /// O tempo do `Delay` passou com o item ainda apertado.
    fn held(&self, id: &DndId, window: &mut Window, cx: &mut App) {
        let at = {
            let mut state = self.0.state.borrow_mut();
            let waiting = state.pending.as_ref().is_some_and(|p| {
                p.source == *id
                    && p.constraints
                        .iter()
                        .any(|c| matches!(c, Activation::Delay { .. }))
            });
            if !waiting {
                return;
            }
            // Solta a tarefa depois: ela é a que está rodando.
            let Some(pending) = state.pending.take() else {
                return;
            };
            if let Some(timer) = pending._timer {
                timer.detach();
            }
            pending.at
        };
        self.start(id, at, DndInput::Pointer, window, cx);
    }

    pub(crate) fn start(
        &self,
        id: &DndId,
        at: Point<Pixels>,
        input: DndInput,
        window: &mut Window,
        cx: &mut App,
    ) -> bool {
        self.0.state.borrow_mut().pending = None;
        let Some(node) = self.node(id) else {
            return false;
        };
        if !node.spec.borrow().draggable || !node.seen.get() || self.is_dragging() {
            return false;
        }
        let source = node.reference();
        let (dnd, handle) = (Rc::downgrade(&self.0), window.window_handle());
        let keys = cx.intercept_keystrokes(move |event, window, cx| {
            if window.window_handle() == handle
                && let Some(shared) = dnd.upgrade()
                && Dnd(shared).key(&event.keystroke, window, cx)
            {
                cx.stop_propagation();
            }
        });
        let drag = {
            let spec = node.spec.borrow();
            Drag {
                initial: source.bounds,
                source,
                input,
                origin: at,
                position: at,
                direction: None,
                transform: Point::default(),
                target: None,
                applied: None,
                moves: 0,
                follow: None,
                glide: None,
                key_held: input == DndInput::Keyboard,
                unlocked: Unlocked::default(),
                scrolled_at: None,
                scroller: None,
                overlay: spec.overlay.clone(),
                feedback: spec.feedback,
                releasing: false,
                focused: window.is_window_active(),
                _keys: keys,
            }
        };
        let handlers = self.handlers();
        let event = drag.event(None, false);
        if let Some(allow) = &handlers.before_start
            && !allow(&event, window, cx)
        {
            return false;
        }
        {
            let mut state = self.0.state.borrow_mut();
            state.dropping = None;
            state.drag = Some(drag);
        }
        self.0.stale.set(false);
        self.0.lost.set(false);
        self.0.steps.borrow_mut().clear();
        self.announce(Announcement::Start, &event);
        if let Some(start) = &handlers.start {
            start(&event, window, cx);
        }
        self.collide(window, cx);
        self.notify(&[id], cx);
        true
    }

    // --- Movimento ---

    /// O ponteiro (ou o dedo) andou. Devolve se o movimento é do arraste.
    pub(crate) fn pointer_moved(
        &self,
        with: DndInput,
        to: Point<Pixels>,
        pressed: bool,
        window: &mut Window,
        cx: &mut App,
    ) -> bool {
        let activate = {
            let mut state = self.0.state.borrow_mut();
            match &mut state.pending {
                None => None,
                Some(_) if !pressed => {
                    state.pending = None;
                    None
                }
                Some(pending) => {
                    let moved = distance(pending.at, to);
                    pending.constraints.retain(|constraint| match constraint {
                        Activation::Distance { tolerance, .. } => {
                            tolerance.is_none_or(|tolerance| moved <= tolerance)
                        }
                        Activation::Delay { tolerance, .. } => moved <= *tolerance,
                    });
                    let go = pending
                        .constraints
                        .iter()
                        .any(|c| matches!(c, Activation::Distance { value, .. } if moved > *value));
                    let found = go.then(|| (pending.source.clone(), pending.at));
                    if !go && pending.constraints.is_empty() {
                        state.pending = None;
                    }
                    found
                }
            }
        };
        if let Some((id, at)) = activate
            && !self.start(&id, at, DndInput::Pointer, window, cx)
        {
            return false;
        }
        let drag = {
            let state = self.0.state.borrow();
            state.drag.as_ref().map(|d| (d.input, d.releasing))
        };
        match drag {
            // O mouse não mexe no que o dedo ou o teclado pegou.
            Some((input, _)) if input != with => false,
            None => false,
            Some((_, true)) => true,
            Some(_) if !pressed => {
                // O botão foi solto onde a janela não viu.
                self.abort(window, cx);
                true
            }
            Some(_) => {
                self.move_to(to, window, cx);
                self.collide(window, cx);
                self.notify_moving(cx);
                true
            }
        }
    }

    /// Sem cartão flutuante, quem anda é o próprio item, na view dele. Uma faixa
    /// de abas abre o espaço no ponto do ponteiro.
    fn notify_moving(&self, cx: &mut App) {
        let source = {
            let state = self.0.state.borrow();
            let drag = state.drag.as_ref();
            drag.filter(|drag| drag.overlay.is_none())
                .map(|drag| drag.source.id.clone())
        };
        let strip = self.target().and_then(|id| self.reference(&id));
        let strip = strip.filter(|target| target.strip).map(|target| target.id);
        let ids: Vec<&DndId> = source.iter().chain(&strip).collect();
        self.notify(&ids, cx);
    }

    /// Leva o ponteiro do arraste a `to`.
    fn move_to(&self, to: Point<Pixels>, window: &mut Window, cx: &mut App) {
        let handlers = self.handlers();
        let (own, origin, initial, area) = {
            let mut state = self.0.state.borrow_mut();
            let area = state.area;
            let source = state
                .drag
                .as_ref()
                .and_then(|d| state.nodes.get(&d.source.id))
                .and_then(Weak::upgrade);
            let Some(drag) = &mut state.drag else {
                return;
            };
            let by = to - drag.position;
            if by == Point::default() {
                return;
            }
            drag.moves += 1;
            drag.direction = Some(if by.x.abs() > by.y.abs() {
                if by.x > px(0.) {
                    Direction::Right
                } else {
                    Direction::Left
                }
            } else if by.y > px(0.) {
                Direction::Down
            } else {
                Direction::Up
            });
            drag.unlocked.left |= by.x < px(0.);
            drag.unlocked.right |= by.x > px(0.);
            drag.unlocked.up |= by.y < px(0.);
            drag.unlocked.down |= by.y > px(0.);
            drag.position = to;
            let own = source.and_then(|node| node.spec.borrow().modifiers.clone());
            (own, drag.origin, drag.initial, area)
        };
        // Sem nada emprestado: um limite de quem usa pode consultar o arraste.
        let mut transform = to - origin;
        for modifier in own.as_ref().unwrap_or(&handlers.modifiers).iter() {
            transform = modifier.apply(&ModifierInput {
                transform,
                initial,
                window: Bounds::new(Point::default(), window.viewport_size()),
                area,
            });
        }
        let event = {
            let mut state = self.0.state.borrow_mut();
            let Some(drag) = &mut state.drag else {
                return;
            };
            drag.transform = transform;
            handlers.moved.is_some().then(|| drag.event(None, false))
        };
        if let (Some(event), Some(moved)) = (event, &handlers.moved) {
            let mut event = self.live(event);
            event.target = self.target().and_then(|id| self.reference(&id));
            moved(&event, window, cx);
        }
    }

    /// `computeCollisions` e `CollisionNotifier`: acha o alvo e avisa se mudou.
    fn collide(&self, window: &mut Window, cx: &mut App) {
        if self.0.stale.get() {
            self.0.collide_later.set(true);
            return;
        }
        self.0.searches.set(self.0.searches.get() + 1);
        let found = {
            let Some((nodes, source, shape, pointer, direction)) = self.candidates() else {
                return;
            };
            let mut best: Option<(Collision, Rc<Node>)> = None;
            for node in nodes {
                if !node.accepts(&source) {
                    continue;
                }
                let spec = node.spec.borrow();
                let Some(mut hit) = spec.detector.detect(&CollisionInput {
                    pointer,
                    shape,
                    direction,
                    target: node.bounds.get(),
                    visible: node.visible.get(),
                }) else {
                    continue;
                };
                if let Some(priority) = spec.priority {
                    hit.priority = priority;
                }
                drop(spec);
                if best.as_ref().is_none_or(|(b, _)| hit.beats(b)) {
                    best = Some((hit, node));
                }
            }
            best.map(|(_, node)| node.reference())
        };
        if let Some(target) = &found
            && !self.settled(target, cx)
        {
            return;
        }
        let moves = {
            let state = self.0.state.borrow();
            let Some(drag) = &state.drag else {
                return;
            };
            let id = found.as_ref().map(|target| &target.id);
            if id == drag.target.as_ref()
                || drag
                    .applied
                    .as_ref()
                    .is_some_and(|(moves, last)| *moves == drag.moves && last.as_ref() == id)
            {
                return;
            }
            drag.moves
        };
        self.set_target(found, moves, window, cx);
    }

    /// Os elementos à vista e o arraste, sem nada emprestado: quem usa decide o
    /// que um alvo aceita e como é atingido, e pode consultar o arraste.
    #[allow(clippy::type_complexity)]
    fn candidates(
        &self,
    ) -> Option<(
        Vec<Rc<Node>>,
        DndRef,
        Bounds<Pixels>,
        Point<Pixels>,
        Option<Direction>,
    )> {
        let state = self.0.state.borrow();
        let drag = state.drag.as_ref()?;
        let nodes = state.nodes.values().filter_map(Weak::upgrade).collect();
        let source = Self::offered(&state, drag);
        Some((nodes, source, drag.shape(), drag.position, drag.direction))
    }

    /// O item como um alvo o julga: o tipo e o dado de agora, que são os que ele
    /// recebe, com o grupo e a posição de antes do arraste.
    fn offered(state: &State, drag: &Drag) -> DndRef {
        let mut source = drag.source.clone();
        if let Some(node) = state.nodes.get(&source.id).and_then(Weak::upgrade) {
            let spec = node.spec.borrow();
            source.kind = spec.kind.clone();
            source.data = spec.data.clone();
        }
        source
    }

    /// O alvo deixou de aceitar o item depois de escolhido: pelo teclado,
    /// ninguém o procura de novo ao soltar.
    fn refused(&self) -> bool {
        let (source, target) = {
            let state = self.0.state.borrow();
            let Some(drag) = &state.drag else {
                return false;
            };
            let target = drag.target.as_ref().filter(|id| **id != drag.source.id);
            let target = target.and_then(|id| state.nodes.get(id)?.upgrade());
            (Self::offered(&state, drag), target)
        };
        target.is_some_and(|target| !target.accepts(&source))
    }

    /// O alvo mudou por dentro (um grupo abriu): procura de novo no próximo
    /// quadro, com o ponteiro parado.
    pub(crate) fn retarget(&self) {
        if let Some(drag) = &mut self.0.state.borrow_mut().drag {
            drag.target = None;
            drag.applied = None;
            self.0.collide_later.set(true);
        }
    }

    /// Na mesma lista, a troca espera o ponteiro chegar aonde o item vai ficar.
    fn settled(&self, target: &DndRef, cx: &App) -> bool {
        let handlers = self.0.handlers.borrow().settle.clone();
        let (event, source) = {
            let state = self.0.state.borrow();
            let Some(drag) = &state.drag else {
                return true;
            };
            let source = state.nodes.get(&drag.source.id).and_then(Weak::upgrade);
            let Some(source) = source else {
                return true;
            };
            (drag.event(None, false), source.reference())
        };
        if target.id == source.id {
            return true;
        }
        if let Some(settle) = handlers {
            return settle(&self.live(event), target, cx);
        }
        if source.index.is_none() || target.index.is_none() || source.group != target.group {
            return true;
        }
        settles(source.bounds, target.bounds, event.position)
    }

    fn set_target(&self, target: Option<DndRef>, moves: u64, window: &mut Window, cx: &mut App) {
        let id = target.as_ref().map(|target| target.id.clone());
        let (event, before) = {
            let mut state = self.0.state.borrow_mut();
            let Some(drag) = &mut state.drag else {
                return;
            };
            drag.applied = Some((moves, id.clone()));
            let before = std::mem::replace(&mut drag.target, id.clone());
            (drag.event(target, false), before)
        };
        let event = self.live(event);
        self.0.stale.set(true);
        self.announce(Announcement::Over, &event);
        let over = self.0.handlers.borrow().over.clone();
        if let Some(over) = over {
            over(&event, window, cx);
        }
        let mut changed = vec![&event.source.id];
        changed.extend(&before);
        changed.extend(&id);
        self.notify(&changed, cx);
    }

    // --- Teclado ---

    /// Soltou a tecla que pegou o item: a próxima já o solta.
    pub(crate) fn key_released(&self) {
        if let Some(drag) = &mut self.0.state.borrow_mut().drag {
            drag.key_held = false;
        }
    }

    /// Uma tecla durante o arraste. Devolve se era dele.
    fn key(&self, stroke: &Keystroke, window: &mut Window, cx: &mut App) -> bool {
        let Some((input, held)) = ({
            let state = self.0.state.borrow();
            state.drag.as_ref().map(|d| (d.input, d.key_held))
        }) else {
            return false;
        };
        if stroke.key == "escape" {
            self.abort(window, cx);
            return true;
        }
        if input != DndInput::Keyboard {
            return false;
        }
        if self.releasing() {
            return true;
        }
        let direction = match stroke.key.as_str() {
            "space" | "enter" | "tab" => {
                // A repetição da tecla que pegou o item não o solta.
                if !held || stroke.key == "tab" {
                    // As setas que ainda esperam o quadro vêm antes.
                    if self.0.stale.get() {
                        self.finish_later(cx);
                    } else {
                        self.finish(false, window, cx);
                    }
                }
                return true;
            }
            "up" => Direction::Up,
            "down" => Direction::Down,
            "left" => Direction::Left,
            "right" => Direction::Right,
            _ => return false,
        };
        self.key_released();
        let step = Step {
            direction,
            far: stroke.modifiers.shift,
            tries: 0,
        };
        self.step(step, window, cx);
        true
    }

    /// Se os limites do item o deixam andar para este lado.
    fn allows(&self, source: &Node, direction: Direction) -> bool {
        let sideways = matches!(direction, Direction::Left | Direction::Right);
        let shared = self.0.handlers.borrow().modifiers.clone();
        let own = source.spec.borrow().modifiers.clone().unwrap_or(shared);
        !own.iter().any(|modifier| match modifier {
            Modifier::VerticalAxis => sideways,
            Modifier::HorizontalAxis => !sideways,
            _ => false,
        })
    }

    /// Numa lista em que só as linhas à vista existem, o vizinho pode estar
    /// logo depois da borda: rola a altura de um item na direção da seta.
    fn scroll_toward(&self, source: &Node, direction: Direction) -> bool {
        let size = source.bounds.get().size;
        source.scrollers().any(|scroller| {
            let view = scroller.bounds.get().size;
            let target = scroller.target.borrow();
            let room = target.room();
            let (x, y) = (size.width.min(view.width), size.height.min(view.height));
            let (free, by) = match direction {
                Direction::Up => (room.y.0, point(px(0.), -y)),
                Direction::Down => (room.y.1, point(px(0.), y)),
                Direction::Left => (room.x.0, point(-x, px(0.))),
                Direction::Right => (room.x.1, point(x, px(0.))),
            };
            free && target.nudge(by)
        })
    }

    fn step(&self, step: Step, window: &mut Window, cx: &mut App) {
        /// Quantas vezes a lista rola à procura do vizinho.
        const TRIES: u8 = 3;
        /// Quanto o centro do alvo tem de estar adiante (`TOLERANCE`).
        const TOLERANCE: f32 = 10.;
        /// `KeyboardSensor.offset`; com Shift, cinco vezes.
        const OFFSET: f32 = 10.;
        if self.0.stale.get() {
            self.0.steps.borrow_mut().push_back(step);
            return;
        }
        let Step { direction, far, .. } = step;
        let Some(source) = ({
            let state = self.0.state.borrow();
            state
                .drag
                .as_ref()
                .map(|d| (d.source.id.clone(), d.source.index.is_some()))
        }) else {
            return;
        };
        let (source, listed) = source;
        let origin = self.node(&source);
        let current = origin.as_ref().map(|node| node.reference());
        // Um item de lista que saiu da tela não tem de onde andar.
        if listed && current.is_none() {
            return;
        }
        let Some(current) = current.filter(|source| source.index.is_some()) else {
            // Fora de uma lista, o item anda 10 px.
            let step = px(if far { OFFSET * 5. } else { OFFSET });
            let by = match direction {
                Direction::Up => point(px(0.), -step),
                Direction::Down => point(px(0.), step),
                Direction::Left => point(-step, px(0.)),
                Direction::Right => point(step, px(0.)),
            };
            let position = self.0.state.borrow().drag.as_ref().map(|d| d.position);
            if let Some(position) = position {
                self.move_to(position + by, window, cx);
                self.collide(window, cx);
                self.notify(&[&source], cx);
            }
            return;
        };
        if origin
            .as_ref()
            .is_some_and(|node| !self.allows(node, direction))
        {
            return;
        }
        let found = {
            let Some((nodes, dragged, ..)) = self.candidates() else {
                return;
            };
            // Onde o item está agora: a lista pode ter rolado.
            let shape = current.bounds;
            let center = shape.center();
            let tolerance = px(TOLERANCE);
            let mut best: Option<((CollisionPriority, bool, f32), Rc<Node>)> = None;
            for node in nodes {
                let bounds = node.bounds.get();
                let to = bounds.center();
                let ahead = match direction {
                    Direction::Down => center.y + tolerance < to.y,
                    Direction::Up => center.y - tolerance > to.y,
                    Direction::Left => center.x - tolerance > to.x,
                    Direction::Right => center.x + tolerance < to.x,
                };
                if !ahead || node.id == source || !node.accepts(&dragged) {
                    continue;
                }
                let spec = node.spec.borrow();
                // Um vizinho do mesmo grupo vem antes do mais perto.
                let rank = (
                    spec.priority.unwrap_or(CollisionPriority::Normal),
                    spec.index.is_some() && spec.group == current.group,
                    -corners(shape, bounds),
                );
                drop(spec);
                let better = best.as_ref().is_none_or(|(other, _)| {
                    rank.0
                        .cmp(&other.0)
                        .then(rank.1.cmp(&other.1))
                        .then(rank.2.total_cmp(&other.2))
                        .is_gt()
                });
                if better {
                    best = Some((rank, node));
                }
            }
            best.map(|(_, node)| node.reference())
        };
        let Some(target) = found else {
            if step.tries < TRIES && origin.is_some_and(|node| self.scroll_toward(&node, direction))
            {
                let tries = step.tries + 1;
                self.0.steps.borrow_mut().push_front(Step { tries, ..step });
                self.0.stale.set(true);
                self.notify(&[&source], cx);
            }
            return;
        };
        let moves = {
            let mut state = self.0.state.borrow_mut();
            let Some(drag) = &mut state.drag else {
                return;
            };
            drag.moves += 1;
            drag.follow = Some((target.id.clone(), current.group.clone(), current.index));
            drag.moves
        };
        self.set_target(Some(target), moves, window, cx);
    }

    /// Depois de uma seta: leva a caixa (e a rolagem) até onde o item ficou.
    fn follow(&self, window: &mut Window, cx: &mut App) {
        let Some((target, group, index)) = ({
            let state = self.0.state.borrow();
            state.drag.as_ref().and_then(|drag| drag.follow.clone())
        }) else {
            return;
        };
        let give_up = || {
            if let Some(drag) = &mut self.0.state.borrow_mut().drag {
                drag.follow = None;
            }
        };
        let Some(source) = self.source().and_then(|s| self.node(&s.id)) else {
            return give_up();
        };
        let moved = {
            let spec = source.spec.borrow();
            spec.group != group || spec.index != index
        };
        let Some(node) = (if moved {
            Some(source.clone())
        } else {
            self.node(&target)
        }) else {
            return give_up();
        };
        let bounds = node.bounds.get();
        let scrolled = self.reveal(&node, window);
        self.wake(source.view.get(), window);
        let mut state = self.0.state.borrow_mut();
        if let Some(drag) = &mut state.drag {
            let shape = drag.shape();
            let by = bounds.origin - shape.origin;
            if by != Point::default() {
                let now = crate::clock::instant();
                let left = drag.glide.and_then(|g| g.offset(now)).unwrap_or_default();
                drag.position += by;
                drag.transform += by;
                drag.glide = (!cx.reduce_motion()).then(|| Glide::new(left - by, SORT_DURATION));
            }
            if moved {
                drag.target = Some(drag.source.id.clone());
            }
            if !scrolled {
                drag.follow = None;
            }
        }
        window.request_animation_frame();
    }

    /// Rola as áreas em volta do item até ele aparecer inteiro. Devolve se
    /// alguma andou.
    fn reveal(&self, node: &Node, window: &Window) -> bool {
        let bounds = node.bounds.get();
        let mut moved = false;
        for scroller in node.scrollers() {
            let view = scroller.bounds.get();
            let along = |start: Pixels, end: Pixels, from: Pixels, to: Pixels| {
                if start < from {
                    start - from
                } else if end > to {
                    (end - to).min(start - from)
                } else {
                    px(0.)
                }
            };
            let by = point(
                along(bounds.left(), bounds.right(), view.left(), view.right()),
                along(bounds.top(), bounds.bottom(), view.top(), view.bottom()),
            );
            if by != Point::default() {
                moved |= scroller.target.borrow().nudge(by);
                self.wake(scroller.view.get(), window);
            }
        }
        moved
    }

    // --- Fim ---

    /// Soltou o botão (ou o dedo). Devolve se havia um arraste dele.
    pub(crate) fn released(
        &self,
        with: DndInput,
        at: Point<Pixels>,
        window: &mut Window,
        cx: &mut App,
    ) -> bool {
        self.0.state.borrow_mut().pending = None;
        let input = self.0.state.borrow().drag.as_ref().map(|d| d.input);
        if input != Some(with) {
            return false;
        }
        if self.releasing() {
            return true;
        }
        self.move_to(at, window, cx);
        if self.0.stale.get() {
            // A lista acabou de mudar: o alvo sai das caixas do próximo quadro.
            self.0.collide_later.set(true);
            self.finish_later(cx);
            return true;
        }
        self.collide(window, cx);
        self.finish(false, window, cx);
        true
    }

    fn releasing(&self) -> bool {
        let state = self.0.state.borrow();
        state.drag.as_ref().is_some_and(|drag| drag.releasing)
    }

    fn finish_later(&self, cx: &mut App) {
        if let Some(drag) = &mut self.0.state.borrow_mut().drag {
            drag.releasing = true;
        }
        self.notify(&[], cx);
    }

    /// Desiste do arraste: o item volta de onde saiu. O `on_end` vem logo
    /// depois do que está rodando, para poder ser chamado de dentro da
    /// atualização de uma view.
    pub fn cancel(&self, window: &mut Window, cx: &mut App) {
        let dnd = self.clone();
        window.defer(cx, move |window, cx| dnd.abort(window, cx));
    }

    pub(crate) fn abort(&self, window: &mut Window, cx: &mut App) {
        self.0.state.borrow_mut().pending = None;
        self.finish(true, window, cx);
    }

    fn finish(&self, canceled: bool, window: &mut Window, cx: &mut App) {
        let handlers = self.handlers();
        // Com o arraste ainda de pé: quem decide pode consultá-lo.
        let refused = !canceled && self.refused();
        let Some(mut drag) = self.0.state.borrow_mut().drag.take() else {
            return;
        };
        let left = drag.target.take_if(|_| refused);
        let target = drag.target.as_ref().and_then(|id| self.reference(id));
        let event = self.live(drag.event(target, canceled));
        let now = crate::clock::instant();
        let glide = drag.glide.and_then(|g| g.offset(now)).unwrap_or_default();
        let duration = if cx.reduce_motion() || drag.feedback == Feedback::None {
            Duration::ZERO
        } else {
            handlers.drop_duration
        };
        self.0.state.borrow_mut().dropping = Some(Dropping {
            source: drag.source.id.clone(),
            from: drag.shape() + glide,
            start: now,
            duration,
            overlay: drag.overlay.clone(),
            feedback: drag.feedback,
            grab: drag.grab(),
        });
        self.announce(Announcement::End, &event);
        let target = drag.target.as_ref().filter(|_| !canceled);
        let on_drop = target
            .and_then(|id| self.node(id))
            .and_then(|node| node.spec.borrow().on_drop.clone());
        if on_drop.is_some_and(|on_drop| on_drop(&event, window, cx))
            && let Some(dropping) = &mut self.0.state.borrow_mut().dropping
        {
            dropping.duration = Duration::ZERO;
        }
        if let Some(end) = &handlers.end {
            end(&event, window, cx);
        }
        let mut changed = vec![&drag.source.id];
        changed.extend(drag.target.iter().chain(&left));
        self.notify(&changed, cx);
    }

    // --- Quadro ---

    /// Antes do layout: a rolagem automática anda e a lista já é montada no
    /// lugar novo.
    pub(crate) fn frame_start(&self, handlers: Handlers, window: &mut Window, cx: &mut App) {
        self.set_handlers(handlers);
        let left = {
            let mut state = self.0.state.borrow_mut();
            let active = window.is_window_active();
            // No Windows, o clique que ativa a janela chega antes do aviso.
            let lost = |focused: &mut bool| {
                *focused |= active;
                *focused && !active
            };
            let drag = state.drag.as_mut().is_some_and(|d| lost(&mut d.focused));
            let pending = state.pending.as_mut();
            drag || pending.is_some_and(|p| lost(&mut p.focused))
        };
        if left {
            let dnd = self.clone();
            window.defer(cx, move |window, cx| dnd.abort(window, cx));
        }
        self.0.state.borrow_mut().view = Some(window.current_view());
        self.0.shifted.set(Point::default());
        if let Some(view) = self.auto_scroll() {
            self.wake(view, window);
            self.0.collide_later.set(true);
            window.request_animation_frame();
        }
    }

    /// `Scroller.scroll` e `detectScrollIntent`: rola a área sob o ponteiro
    /// perto da borda, mais depressa quanto mais perto. Devolve a view da área
    /// que rolou.
    fn auto_scroll(&self) -> Option<Option<EntityId>> {
        /// Quanto o ponteiro pode sair de lado (`defaultTolerance`).
        const TOLERANCE: f32 = 10.;
        /// Um engasgo não vira um salto.
        const MAX_STEP: f32 = 0.05;
        let options = self.0.handlers.borrow().auto_scroll;
        let options = options.filter(|options| options.acceleration > 0.)?;
        let mut state = self.0.state.borrow_mut();
        let state = &mut *state;
        let drag = state.drag.as_mut()?;
        if drag.input == DndInput::Keyboard {
            return None;
        }
        let at = drag.position;
        let mut under: Vec<(DndId, Rc<ScrollNode>)> = state
            .scrollers
            .iter()
            .filter_map(|(id, node)| Some((id.clone(), node.upgrade()?)))
            .filter(|(id, node)| {
                // Fora de todas, continua a que estava rolando.
                node.bounds.get().contains(&at) || drag.scroller.as_ref() == Some(id)
            })
            .collect();
        // A de dentro primeiro.
        under.sort_by(|a, b| {
            let area = |n: &ScrollNode| {
                let size = n.bounds.get().size;
                f32::from(size.width) * f32::from(size.height)
            };
            let inside = |n: &ScrollNode| !n.bounds.get().contains(&at);
            inside(&a.1)
                .cmp(&inside(&b.1))
                .then(area(&a.1).total_cmp(&area(&b.1)))
        });
        let now = crate::clock::instant();
        let elapsed = drag.scrolled_at.map_or(1. / 60., |last| {
            now.saturating_duration_since(last).as_secs_f32()
        });
        for (id, node) in under {
            let b = node.bounds.get();
            let target = node.target.borrow();
            let tolerance = px(TOLERANCE);
            let speed = |at: Pixels, start: Pixels, end: Pixels, part: f32| -> f32 {
                let edge = (end - start) * part;
                let speed = if edge <= px(0.) {
                    0.
                } else if at <= start + edge {
                    -((start + edge - at) / edge)
                } else if at >= end - edge {
                    (at - (end - edge)) / edge
                } else {
                    0.
                };
                // Fora da área, a velocidade é a da borda.
                speed.clamp(-1., 1.)
            };
            let room = target.room();
            let limit = |speed: f32, back: bool, forth: bool, room: (bool, bool)| {
                let free = if speed < 0. {
                    back && room.0
                } else {
                    forth && room.1
                };
                if free { speed } else { 0. }
            };
            let unlocked = drag.unlocked;
            let y = if at.x >= b.left() - tolerance && at.x <= b.right() + tolerance {
                limit(
                    speed(at.y, b.top(), b.bottom(), options.threshold.y),
                    unlocked.up,
                    unlocked.down,
                    room.y,
                )
            } else {
                0.
            };
            let x = if at.y >= b.top() - tolerance && at.y <= b.bottom() + tolerance {
                limit(
                    speed(at.x, b.left(), b.right(), options.threshold.x),
                    unlocked.left,
                    unlocked.right,
                    room.x,
                )
            } else {
                0.
            };
            if x == 0. && y == 0. {
                continue;
            }
            let step = options.acceleration * 60. * elapsed.min(MAX_STEP);
            target.nudge(point(px(x * step), px(y * step)));
            drag.scrolled_at = Some(now);
            drag.scroller = Some(id);
            return Some(node.view.get());
        }
        drag.scrolled_at = None;
        drag.scroller = None;
        None
    }

    /// Depois do layout: o que falta deste quadro, com as caixas novas.
    pub(crate) fn frame_end(
        &self,
        area: Bounds<Pixels>,
        window: &mut Window,
        cx: &mut App,
    ) -> Option<OverlayFrame> {
        self.0.state.borrow_mut().area = area;
        self.0.stale.set(false);
        self.follow(window, cx);
        let lost = self.0.lost.replace(false);
        let (following, over) = {
            let state = self.0.state.borrow();
            let drag = state.drag.as_ref();
            let node = drag.and_then(|d| state.nodes.get(&d.source.id)?.upgrade());
            (
                drag.is_some_and(|d| d.follow.is_some()),
                node.map_or(lost, |node| !node.spec.borrow().draggable),
            )
        };
        if over {
            // Deixou de poder ser arrastado, ou de existir, no meio do caminho.
            let dnd = self.clone();
            window.defer(cx, move |window, cx| dnd.abort(window, cx));
        }
        if self.0.collide_later.replace(false) {
            let dnd = self.clone();
            window.defer(cx, move |window, cx| dnd.collide(window, cx));
        }
        if following {
            // Ainda rolando até o item: a próxima seta espera.
            self.0.stale.set(true);
        } else if let Some(step) = self.0.steps.borrow_mut().pop_front() {
            let dnd = self.clone();
            window.defer(cx, move |window, cx| {
                dnd.step(step, window, cx);
                if !dnd.0.stale.get() {
                    // Ela não mudou nada; o que vem depois ainda espera um quadro.
                    dnd.notify(&[], cx);
                }
            });
        } else if self.releasing() {
            let dnd = self.clone();
            window.defer(cx, move |window, cx| dnd.finish(false, window, cx));
        }
        let now = crate::clock::instant();
        // Sem cartão, é o item que se anima, e a view dele pode estar em cache.
        let animated = {
            let state = self.0.state.borrow();
            let id = match (&state.drag, &state.dropping) {
                (Some(drag), _) if drag.glide.is_some() => Some(&drag.source.id),
                (None, Some(drop)) => Some(&drop.source),
                _ => None,
            };
            id.and_then(|id| state.nodes.get(id)?.upgrade()?.view.get())
        };
        self.wake(animated, window);
        let mut state = self.0.state.borrow_mut();
        if let Some(drag) = &mut state.drag {
            let glide = drag.glide.and_then(|g| g.offset(now));
            if glide.is_some() {
                window.request_animation_frame();
            } else {
                drag.glide = None;
            }
            let origin = drag.shape().origin + glide.unwrap_or_default();
            let (width, id) = (drag.initial.size.width, drag.source.id.clone());
            // O cartão mais novo, se a view o trocou no meio do arraste.
            let fresh = state
                .nodes
                .get(&id)
                .and_then(Weak::upgrade)
                .and_then(|node| node.spec.borrow().overlay.clone());
            let drag = state.drag.as_mut()?;
            if fresh.is_some() {
                drag.overlay = fresh;
            }
            return Some(OverlayFrame {
                overlay: drag.overlay.clone()?,
                origin: window.pixel_snap_point(origin),
                width,
            });
        }
        let drop = state.dropping.as_ref()?;
        let t = progress(drop.start, drop.duration, now);
        let node = state.nodes.get(&drop.source).and_then(Weak::upgrade);
        // Fora da tela não há lugar aonde ir.
        if t >= 1. || node.is_none() {
            state.dropping = None;
            // O original ainda foi desenhado apagado neste quadro.
            window.request_animation_frame();
            if let Some(view) = node.and_then(|node| node.view.get()) {
                window.defer(cx, move |_, cx| cx.notify(view));
            }
            return None;
        }
        window.request_animation_frame();
        let to = node?.bounds.get();
        let t = crate::style::css_ease(t);
        Some(OverlayFrame {
            overlay: drop.overlay.clone()?,
            origin: window.pixel_snap_point(drop.from.origin + (to.origin - drop.from.origin) * t),
            width: drop.from.size.width + (to.size.width - drop.from.size.width) * t,
        })
    }
}
