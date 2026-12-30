//! Resizable: painéis lado a lado (ou um sobre o outro) com uma divisória que
//! se arrasta entre eles.
//!
//! **Não existe no coss ui** (extensão do coss-gpui). A anatomia (grupo, painel
//! e divisória com alça opcional) segue o `resizable` do shadcn/ui; o desenho é
//! de peças portadas:
//!
//! | Parte | Peça |
//! |---|---|
//! | linha entre os painéis, a linha de destaque e a alça | [`Separator`] |
//! | anel do foco | `style::focus_visible_ring` |
//!
//! ```ignore
//! let panels = ResizableState::new("mail", window, cx);
//! Resizable::horizontal(&panels)
//!     .panel(ResizablePanel::new().size(280.).min(200.).child(list))
//!     .panel(ResizablePanel::new().child(message))
//! ```
//!
//! Regras:
//!
//! - Um painel com [`ResizablePanel::size`] guarda a largura em px quando a
//!   janela muda; os outros dividem o resto na proporção do
//!   [`ResizablePanel::weight`]. Sem espaço, os de px encolhem até o mínimo.
//! - Num grupo só com painéis de px, quem ocupa o que sobra é o último sem
//!   [`ResizablePanel::max`]; se todos têm máximo, crescem até ele e o resto
//!   fica vazio.
//! - Arrastar passa espaço de um lado ao outro da divisória: quem encolhe para
//!   no mínimo, e então o seguinte encolhe.
//! - Um painel [`ResizablePanel::collapsible`] recolhe quando o arraste passa da
//!   metade entre o tamanho recolhido e o mínimo, e volta do mesmo jeito. O
//!   espaço dele vai para o lado de onde a divisória veio. Recolhido a zero, o
//!   conteúdo sai do Tab.
//! - Esc durante o arraste desfaz; dois cliques voltam ao tamanho inicial.
//! - Teclado, com o foco na divisória: setas 10 px (Shift: 50), Home e End aos
//!   limites, Enter recolhe ou abre o painel vizinho. As teclas são da
//!   divisória também dentro de uma área que rola ou de um diálogo.
//! - A área que se pega tem 9 px, com a linha de 1 px no meio.
//! - Leitor de tela, como no Window Splitter da W3C: cada divisória tem o nome do
//!   painel antes dela ([`ResizablePanel::label`]; sem ele, "Panel 1"), a
//!   orientação da linha, o tamanho desse painel e a ligação com ele
//!   (`aria-controls`). Se esse painel tem tamanho fixo, a divisória muda o
//!   anterior que não tem, e é dele que ela fala ("Players, after Clock").

use std::cell::RefCell;
use std::rc::Rc;

use crate::kit::{
    AccessibleAction, AnyElement, App, AppContext as _, Axis, CursorStyle, DispatchPhase, Div,
    ElementId, Entity, FocusHandle, InteractiveElement as _, IntoElement, KeyBinding, MouseButton,
    MouseDownEvent, MouseMoveEvent, MouseUpEvent, ParentElement, Pixels, Point, RenderOnce, Role,
    SharedString, Stateful, StatefulInteractiveElement as _, Styled, Window, accesskit, canvas,
    div, prelude::FluentBuilder as _, px,
};
use crate::separator::Separator;
use crate::style::focus_visible_ring;
use crate::theme::ActiveTheme;

/// O mínimo de um painel que não diz o seu.
pub const PANEL_MIN_SIZE: f32 = 100.;

/// A área que se pega, com a linha no meio.
const HANDLE: f32 = 9.;

/// O passo das setas e o de Shift com elas.
const STEP: f32 = 10.;
const LARGE_STEP: f32 = 50.;

crate::kit::actions!(
    coss_resizable,
    [
        StepLeft, StepRight, StepUp, StepDown, LeapLeft, LeapRight, LeapUp, LeapDown, ToStart,
        ToEnd, Toggle, GiveUp
    ]
);

const CONTEXT: &str = "CossResizableHandle";

/// As teclas da divisória. São ações, e não `on_key_down`, porque o GPUI
/// despacha as ações antes: as da área que rola e do diálogo em volta ficariam
/// com a tecla.
pub(crate) fn init(cx: &mut App) {
    let context = Some(CONTEXT);
    cx.bind_keys([
        KeyBinding::new("left", StepLeft, context),
        KeyBinding::new("right", StepRight, context),
        KeyBinding::new("up", StepUp, context),
        KeyBinding::new("down", StepDown, context),
        KeyBinding::new("shift-left", LeapLeft, context),
        KeyBinding::new("shift-right", LeapRight, context),
        KeyBinding::new("shift-up", LeapUp, context),
        KeyBinding::new("shift-down", LeapDown, context),
        KeyBinding::new("home", ToStart, context),
        KeyBinding::new("end", ToEnd, context),
        KeyBinding::new("enter", Toggle, context),
        KeyBinding::new("escape", GiveUp, context),
    ]);
}

type LayoutHandler = Rc<dyn Fn(&ResizableLayout, &mut Window, &mut App)>;

/// O que a pessoa mudou num painel.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ResizablePanelLayout {
    /// O tamanho em px (num painel sem [`ResizablePanel::size`], a proporção);
    /// `None`: o inicial.
    pub size: Option<f32>,
    pub collapsed: bool,
}

/// O arranjo de um grupo, para o app guardar e devolver com
/// [`ResizableState::set_layout`].
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ResizableLayout {
    pub panels: Vec<ResizablePanelLayout>,
}

/// As medidas declaradas de um painel.
#[derive(Clone, Copy, Debug)]
struct Spec {
    size: Option<f32>,
    weight: f32,
    min: f32,
    max: f32,
    /// O tamanho recolhido, se ele recolhe.
    closed: Option<f32>,
}

/// Um painel durante um movimento.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Slot {
    size: f32,
    min: f32,
    max: f32,
    closed: Option<f32>,
    collapsed: bool,
}

/// Move a divisória `handle` (entre os painéis `handle` e `handle + 1`) em
/// `delta` px, a partir de `start`.
fn moved(start: &[Slot], handle: usize, delta: f32) -> Vec<Slot> {
    let mut slots = start.to_vec();
    if delta == 0. || handle + 1 >= slots.len() {
        return slots;
    }
    // Do mais perto da divisória ao mais longe.
    let before: Vec<usize> = (0..=handle).rev().collect();
    let after: Vec<usize> = (handle + 1..slots.len()).collect();
    let (grow, shrink) = if delta > 0. {
        (before, after)
    } else {
        (after, before)
    };
    let mut amount = delta.abs();

    // O vizinho que cresce está recolhido: abre ao passar da metade do mínimo.
    let first = grow[0];
    let opening = slots[first].collapsed;
    if opening {
        let least = slots[first].min - slots[first].size;
        if amount < least / 2. {
            return slots;
        }
        amount = amount.max(least);
        slots[first].collapsed = false;
        let room: f32 = shrink.iter().map(|&ix| give(&slots[ix])).sum();
        if room < least {
            return start.to_vec();
        }
    }

    // O vizinho que encolhe recolhe ao passar da metade do mínimo, e o espaço
    // dele vai para o outro lado da divisória, se couber lá.
    let next = shrink[0];
    let space: f32 = grow.iter().map(|&ix| take(&slots[ix])).sum();
    let mut freed = 0.;
    if let (false, false, Some(closed)) = (opening, slots[next].collapsed, slots[next].closed)
        && slots[next].size - amount < (closed + slots[next].min) / 2.
        && slots[next].size - closed <= space
    {
        freed = slots[next].size - closed;
        amount = amount.max(freed);
        slots[next].size = closed;
        slots[next].collapsed = true;
    }

    let room: f32 = freed + shrink.iter().map(|&ix| give(&slots[ix])).sum::<f32>();
    amount = amount.min(room).min(space);
    let (mut left, mut right) = (amount - freed, amount);
    for ix in shrink {
        let part = give(&slots[ix]).min(left);
        slots[ix].size -= part;
        left -= part;
    }
    for ix in grow {
        let part = take(&slots[ix]).min(right);
        slots[ix].size += part;
        right -= part;
    }
    slots
}

/// Quanto um painel pode dar.
fn give(slot: &Slot) -> f32 {
    if slot.collapsed {
        0.
    } else {
        (slot.size - slot.min).max(0.)
    }
}

/// Quanto um painel pode receber.
fn take(slot: &Slot) -> f32 {
    if slot.collapsed {
        0.
    } else {
        (slot.max - slot.size).max(0.)
    }
}

/// O tamanho guardado de um painel. Um arranjo salvo pode vir de fora: um
/// número que não serve vale como nenhum.
fn stored(layout: &ResizableLayout, ix: usize) -> Option<f32> {
    let size = layout.panels.get(ix)?.size?;
    (size.is_finite() && size > 0.).then_some(size)
}

/// O mesmo arranjo (um painel que falta é um painel sem mudança).
fn same(a: &ResizableLayout, b: &ResizableLayout) -> bool {
    let panel =
        |layout: &ResizableLayout, ix: usize| layout.panels.get(ix).copied().unwrap_or_default();
    (0..a.panels.len().max(b.panels.len())).all(|ix| panel(a, ix) == panel(b, ix))
}

/// O arranjo depois de um movimento de `start` a `end`, partindo de `before`.
fn commit(
    before: &ResizableLayout,
    specs: &[Spec],
    start: &[Slot],
    end: &[Slot],
) -> ResizableLayout {
    let mut layout = before.clone();
    if start == end {
        return layout;
    }
    layout.panels.resize(specs.len(), Default::default());
    for (panel, slot) in layout.panels.iter_mut().zip(end) {
        panel.collapsed = slot.collapsed;
    }
    // Os elásticos passam a valer pelos px que têm; um recolhido, sem medida,
    // guarda a proporção que tinha com eles.
    let weight = |ix: usize| stored(before, ix).unwrap_or(specs[ix].weight);
    let shown = |ix: &usize| specs[*ix].size.is_none() && !start[*ix].collapsed;
    let weights: f32 = (0..specs.len()).filter(shown).map(weight).sum();
    let sizes: f32 = (0..specs.len())
        .filter(shown)
        .map(|ix| start[ix].size)
        .sum();
    let scale = if weights > 0. { sizes / weights } else { 1. };
    // Encolhidos ou esticados pela janela, os de px não estão no tamanho que
    // guardam: todos passam a valer pelo que se vê, ou o próximo quadro
    // dividiria a diferença de novo e mexeria em quem ninguém tocou.
    let off = (specs.iter().enumerate()).any(|(ix, spec)| {
        spec.size.is_some_and(|initial| {
            let kept = stored(before, ix).unwrap_or(initial);
            !start[ix].collapsed && (start[ix].size - kept).abs() > 0.5
        })
    });
    for (ix, spec) in specs.iter().enumerate() {
        let panel = &mut layout.panels[ix];
        match (spec.size, end[ix].collapsed) {
            // Um recolhido volta com o que tinha.
            (Some(_), true) => {}
            (None, true) => panel.size = Some(weight(ix) * scale),
            (Some(_), false) if !off && start[ix].size == end[ix].size => {}
            _ => panel.size = Some(end[ix].size.round()),
        }
    }
    layout
}

/// A divisória na mão.
#[derive(Clone)]
struct Drag {
    handle: usize,
    pointer: Point<Pixels>,
    start: Rc<Vec<Slot>>,
    before: ResizableLayout,
    /// A janela estava ativa: sair dela larga a divisória.
    active: bool,
}

#[derive(Default)]
struct Inner {
    layout: ResizableLayout,
    drag: Option<Drag>,
    /// Os tamanhos do último quadro.
    sizes: Rc<RefCell<Vec<f32>>>,
    /// Os focos das divisórias.
    focus: Vec<FocusHandle>,
    nodes: PanelNodes,
}

/// O estado de um [`Resizable`]: os tamanhos e o que está recolhido.
#[derive(Clone)]
pub struct ResizableState {
    id: ElementId,
    state: Entity<Inner>,
}

impl ResizableState {
    /// O estado guardado com este id.
    pub fn new(id: impl Into<ElementId>, window: &mut Window, cx: &mut App) -> Self {
        let id: ElementId = id.into();
        let state = window.use_keyed_state((id.clone(), "resizable"), cx, |_, _| Inner::default());
        Self { id, state }
    }

    /// Um estado guardado por quem o cria (para já começar com o arranjo salvo).
    pub fn create(id: impl Into<ElementId>, layout: ResizableLayout, cx: &mut App) -> Self {
        Self {
            id: id.into(),
            state: cx.new(|_| Inner {
                layout,
                ..Inner::default()
            }),
        }
    }

    pub fn layout(&self, cx: &App) -> ResizableLayout {
        self.state.read(cx).layout.clone()
    }

    /// Troca o arranjo. Não chama o [`Resizable::on_change`].
    pub fn set_layout(&self, layout: ResizableLayout, cx: &mut App) {
        self.state.update(cx, |state, cx| {
            state.drag = None;
            state.layout = layout;
            cx.notify();
        });
    }

    /// Todos os painéis nos tamanhos iniciais.
    pub fn reset(&self, cx: &mut App) {
        self.set_layout(ResizableLayout::default(), cx);
    }

    pub fn is_collapsed(&self, panel: usize, cx: &App) -> bool {
        let state = self.state.read(cx);
        state.layout.panels.get(panel).is_some_and(|p| p.collapsed)
    }

    /// Recolhe ou abre um painel [`ResizablePanel::collapsible`]. Não chama o
    /// [`Resizable::on_change`].
    pub fn set_collapsed(&self, panel: usize, collapsed: bool, cx: &mut App) {
        let mut layout = self.layout(cx);
        if layout.panels.len() <= panel {
            layout.panels.resize(panel + 1, Default::default());
        }
        layout.panels[panel].collapsed = collapsed;
        self.set_layout(layout, cx);
    }
}

/// Um painel de um [`Resizable`].
pub struct ResizablePanel {
    spec: Spec,
    label: Option<SharedString>,
    children: Vec<AnyElement>,
}

impl ResizablePanel {
    pub fn new() -> Self {
        Self {
            spec: Spec {
                size: None,
                weight: 1.,
                min: PANEL_MIN_SIZE,
                max: f32::INFINITY,
                closed: None,
            },
            label: None,
            children: Vec::new(),
        }
    }

    /// O nome do painel para o leitor de tela ("Players"). É também o da
    /// divisória logo depois dele, que muda o tamanho dele.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// O tamanho inicial em px, que fica o mesmo quando a janela muda. Sem ele,
    /// o painel divide o que sobra.
    pub fn size(mut self, size: f32) -> Self {
        self.spec.size = Some(size);
        self
    }

    /// Num painel sem [`Self::size`], a parte dele no que sobra (padrão 1): 1 e
    /// 3 dão 25% e 75%.
    pub fn weight(mut self, weight: f32) -> Self {
        self.spec.weight = weight.clamp(0.001, 1e6);
        if weight.is_nan() {
            self.spec.weight = 1.;
        }
        self
    }

    /// O menor tamanho, em px (padrão [`PANEL_MIN_SIZE`]).
    pub fn min(mut self, min: f32) -> Self {
        self.spec.min = min.max(0.);
        self
    }

    /// O maior tamanho, em px (padrão: sem limite). Num grupo só com painéis de
    /// [`Self::size`], deixe um sem máximo: é ele que ocupa o que sobra.
    pub fn max(mut self, max: f32) -> Self {
        self.spec.max = max;
        self
    }

    /// O painel recolhe até `size` px (0: some; 48: uma faixa de ícones).
    pub fn collapsible(mut self, size: f32) -> Self {
        self.spec.closed = Some(size.max(0.));
        self
    }
}

impl Default for ResizablePanel {
    fn default() -> Self {
        Self::new()
    }
}

impl ParentElement for ResizablePanel {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

/// O grupo de painéis. Ocupa o tamanho que o pai der.
#[derive(IntoElement)]
pub struct Resizable {
    handle: ResizableState,
    axis: Axis,
    grip: bool,
    panels: Vec<ResizablePanel>,
    on_change: Option<LayoutHandler>,
}

impl Resizable {
    /// Painéis lado a lado.
    pub fn horizontal(state: &ResizableState) -> Self {
        Self::new(state, Axis::Horizontal)
    }

    /// Painéis um sobre o outro.
    pub fn vertical(state: &ResizableState) -> Self {
        Self::new(state, Axis::Vertical)
    }

    fn new(state: &ResizableState, axis: Axis) -> Self {
        Self {
            handle: state.clone(),
            axis,
            grip: false,
            panels: Vec::new(),
            on_change: None,
        }
    }

    pub fn panel(mut self, panel: ResizablePanel) -> Self {
        self.panels.push(panel);
        self
    }

    /// Mostra uma alça no meio das divisórias.
    pub fn grip(mut self, grip: bool) -> Self {
        self.grip = grip;
        self
    }

    /// Avisa quando a pessoa termina de mudar os tamanhos (para guardar o
    /// arranjo): ao soltar a divisória e a cada tecla.
    pub fn on_change(
        mut self,
        handler: impl Fn(&ResizableLayout, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }
}

/// O que uma tecla pede.
#[derive(Clone, Copy)]
enum Key {
    Move(f32),
    Toggle,
    GiveUp,
}

/// Os nós dos painéis na árvore do leitor de tela, para cada divisória dizer
/// qual painel controla (o `aria-controls`).
///
/// O GPUI não dá o id do nó de um elemento, e um `controls` que aponta para um
/// nó ausente derruba o adaptador. Então o id é o que o hash do caminho do
/// elemento escreve ([`Self::guess`]), e só vale depois de o próprio nó o
/// confirmar ([`Self::confirm`]) no mesmo quadro.
#[derive(Clone, Default)]
struct PanelNodes(Rc<RefCell<Vec<PanelNode>>>);

#[derive(Clone, Copy)]
struct PanelNode {
    id: accesskit::NodeId,
    present: bool,
}

impl PanelNodes {
    /// Antes dos painéis, no elemento que os contém.
    fn guess(&self, ids: &[ElementId], window: &mut Window) {
        let mut nodes = self.0.borrow_mut();
        nodes.clear();
        if window.is_a11y_active() {
            nodes.extend(ids.iter().map(|id| PanelNode {
                id: window.with_global_id(id.clone(), |id, _| {
                    let mut written = Written(0);
                    std::hash::Hash::hash(id, &mut written);
                    accesskit::NodeId(written.0)
                }),
                present: false,
            }));
        }
    }

    /// No nó do painel: o id de um filho sai do id do pai, e bate com a conta
    /// feita aqui só se o do pai é o esperado.
    fn confirm(&self, ix: usize, tree: &crate::kit::A11ySubtreeBuilder) {
        if let Some(node) = self.0.borrow_mut().get_mut(ix) {
            let mut hasher = std::hash::DefaultHasher::default();
            std::hash::Hash::hash(&node.id.0, &mut hasher);
            std::hash::Hash::hash(&ix, &mut hasher);
            let child = std::hash::Hasher::finish(&hasher);
            node.present = tree.synthetic_node_id(ix).0 == child;
        }
    }

    /// Liga o nó da divisória ao painel que ela controla.
    fn link(&self, ix: usize, divider: &mut accesskit::Node) {
        if let Some(panel) = self.0.borrow().get(ix)
            && panel.present
        {
            divider.set_controls(vec![panel.id]);
        }
    }
}

/// Guarda o número que um hash escreve, sem misturar nada.
struct Written(u64);

impl std::hash::Hasher for Written {
    fn finish(&self) -> u64 {
        self.0
    }

    fn write(&mut self, _: &[u8]) {}

    fn write_u64(&mut self, value: u64) {
        self.0 = value;
    }
}

/// O que as divisórias precisam para agir.
#[derive(Clone)]
struct Shared {
    state: Entity<Inner>,
    specs: Rc<Vec<Spec>>,
    /// Os nomes dos painéis, que são os das divisórias depois deles.
    names: Rc<Vec<SharedString>>,
    nodes: PanelNodes,
    on_change: Option<LayoutHandler>,
}

impl Shared {
    fn collapsed(&self, ix: usize, cx: &App) -> bool {
        self.specs[ix].closed.is_some()
            && (self.state.read(cx).layout.panels.get(ix)).is_some_and(|p| p.collapsed)
    }

    /// Os painéis como estão na tela.
    fn slots(&self, cx: &App) -> Vec<Slot> {
        let sizes = self.state.read(cx).sizes.borrow().clone();
        (self.specs.iter().enumerate())
            .map(|(ix, spec)| Slot {
                size: sizes.get(ix).copied().unwrap_or(spec.min),
                min: spec.min,
                max: spec.max.max(spec.min),
                closed: spec.closed,
                collapsed: self.collapsed(ix, cx),
            })
            .collect()
    }

    fn set(&self, layout: ResizableLayout, cx: &mut App) {
        self.state.update(cx, |state, cx| {
            if !same(&state.layout, &layout) {
                state.layout = layout;
                cx.notify();
            }
        });
    }

    /// Uma mudança de uma vez só (tecla, dois cliques), com o aviso.
    fn apply(&self, layout: ResizableLayout, window: &mut Window, cx: &mut App) {
        if same(&self.state.read(cx).layout, &layout) {
            return;
        }
        self.set(layout.clone(), cx);
        if let Some(handler) = &self.on_change {
            handler(&layout, window, cx);
        }
    }

    fn step(&self, handle: usize, delta: f32, window: &mut Window, cx: &mut App) {
        let start = self.slots(cx);
        let mut end = moved(&start, handle, delta);
        // Uma tecla não recolhe: isso é do Enter.
        if (start.iter().zip(&end)).any(|(a, b)| !a.collapsed && b.collapsed) {
            let firm: Vec<Slot> = (start.iter())
                .map(|slot| Slot {
                    closed: None,
                    ..*slot
                })
                .collect();
            end = moved(&firm, handle, delta);
        }
        let layout = commit(&self.state.read(cx).layout, &self.specs, &start, &end);
        self.apply(layout, window, cx);
    }

    /// Enter: recolhe ou abre o vizinho que recolhe (o de antes primeiro).
    fn toggle(&self, handle: usize, window: &mut Window, cx: &mut App) -> bool {
        let Some(ix) = [handle, handle + 1]
            .into_iter()
            .find(|&ix| self.specs[ix].closed.is_some())
        else {
            return false;
        };
        let collapsed = self.collapsed(ix, cx);
        let mut layout = self.state.read(cx).layout.clone();
        layout.panels.resize(self.specs.len(), Default::default());
        layout.panels[ix].collapsed = !collapsed;
        self.apply(layout, window, cx);
        true
    }

    /// Dois cliques: os dois vizinhos voltam ao começo.
    fn reset(&self, handle: usize, window: &mut Window, cx: &mut App) {
        let mut layout = self.state.read(cx).layout.clone();
        layout.panels.resize(self.specs.len(), Default::default());
        let pair = [handle, handle + 1];
        let start = self.slots(cx);
        let elastic = |ix: usize| self.specs[ix].size.is_none();
        if pair.into_iter().all(elastic) {
            // Dois elásticos dividem o que têm juntos na proporção inicial; os
            // outros não mudam.
            let kept = |ix: usize| stored(&layout, ix).unwrap_or(self.specs[ix].weight);
            let total = kept(handle) + kept(handle + 1);
            let weights = self.specs[handle].weight + self.specs[handle + 1].weight;
            let parts = pair.map(|ix| total * self.specs[ix].weight / weights);
            for (ix, part) in pair.into_iter().zip(parts) {
                if (part - stored(&layout, ix).unwrap_or(self.specs[ix].weight)).abs() > 0.01 {
                    layout.panels[ix].size = Some(part);
                }
            }
        } else if let Some(partner) = pair.into_iter().find(|&ix| elastic(ix))
            && !start[partner].collapsed
        {
            // Um de px e um elástico: o elástico fica com a diferença, para os
            // outros elásticos não a dividirem com ele.
            let fixed = if partner == handle {
                handle + 1
            } else {
                handle
            };
            let initial = self.specs[fixed].size.unwrap_or(start[fixed].size);
            let mut end = start.clone();
            end[fixed].size = initial;
            end[fixed].collapsed = false;
            end[partner].size =
                (start[partner].size + start[fixed].size - initial).max(start[partner].min);
            layout = commit(&layout, &self.specs, &start, &end);
            layout.panels.resize(self.specs.len(), Default::default());
        }
        for ix in pair {
            if !elastic(ix) {
                layout.panels[ix].size = None;
            }
            layout.panels[ix].collapsed = false;
        }
        self.apply(layout, window, cx);
    }

    /// Larga a divisória. Sem `keep`, volta ao arranjo de antes.
    fn end(&self, keep: bool, window: &mut Window, cx: &mut App) -> bool {
        let Some(drag) = self.state.update(cx, |state, cx| {
            cx.notify();
            state.drag.take()
        }) else {
            return false;
        };
        if !keep {
            self.set(drag.before, cx);
            return true;
        }
        let layout = self.state.read(cx).layout.clone();
        if !same(&layout, &drag.before)
            && let Some(handler) = &self.on_change
        {
            handler(&layout, window, cx);
        }
        true
    }

    /// O que uma tecla faz na divisória; a que não é dela segue adiante.
    fn key(&self, handle: usize, key: Key, window: &mut Window, cx: &mut App) {
        let dragging = self.state.read(cx).drag.is_some();
        match key {
            Key::GiveUp if dragging => {
                self.end(false, window, cx);
            }
            // Com a divisória na mão, só o Esc.
            _ if dragging => {}
            Key::Move(delta) => self.step(handle, delta, window, cx),
            Key::Toggle if self.toggle(handle, window, cx) => {}
            _ => cx.propagate(),
        }
    }

    /// O painel que a divisória muda: o de antes dela ou, se ele tem tamanho
    /// fixo, o anterior que não tem.
    fn controlled(&self, handle: usize) -> usize {
        let fixed = |spec: &Spec| spec.max <= spec.min && spec.closed.is_none();
        (0..=handle)
            .rfind(|&ix| !fixed(&self.specs[ix]))
            .unwrap_or(handle)
    }

    /// As teclas da divisória `handle`, no elemento dela.
    fn keys(&self, element: Stateful<Div>, handle: usize, axis: Axis) -> Stateful<Div> {
        macro_rules! on {
            ($element:expr, $($action:ty => $key:expr),* $(,)?) => {
                $element$(.on_action({
                    let shared = self.clone();
                    move |_: &$action, window, cx| shared.key(handle, $key, window, cx)
                }))*
            };
        }
        let element = on!(element.key_context(CONTEXT),
            ToStart => Key::Move(f32::MIN),
            ToEnd => Key::Move(f32::MAX),
            Toggle => Key::Toggle,
            GiveUp => Key::GiveUp,
        );
        // As setas do outro sentido não são dela.
        match axis {
            Axis::Horizontal => on!(element,
                StepLeft => Key::Move(-STEP),
                StepRight => Key::Move(STEP),
                LeapLeft => Key::Move(-LARGE_STEP),
                LeapRight => Key::Move(LARGE_STEP),
            ),
            Axis::Vertical => on!(element,
                StepUp => Key::Move(-STEP),
                StepDown => Key::Move(STEP),
                LeapUp => Key::Move(-LARGE_STEP),
                LeapDown => Key::Move(LARGE_STEP),
            ),
        }
    }

    /// Com uma divisória na mão, o ponteiro manda nela na janela toda.
    fn listen(&self, axis: Axis, window: &mut Window, cx: &mut App) {
        if let Some(drag) = self.state.read(cx).drag.clone() {
            // Um painel saiu, ou a pessoa foi para outra janela.
            let gone = drag.start.len() != self.specs.len();
            if gone || (drag.active && !window.is_window_active()) {
                let shared = self.clone();
                window.defer(cx, move |window, cx| {
                    shared.end(!gone, window, cx);
                });
                return;
            }
            window.set_window_cursor_style(match axis {
                Axis::Horizontal => CursorStyle::ResizeColumn,
                Axis::Vertical => CursorStyle::ResizeRow,
            });
        }
        // Sempre, e não só com a divisória na mão: apertar e soltar antes do
        // próximo quadro não passaria por ouvintes postos depois do aperto.
        window.on_mouse_event({
            let shared = self.clone();
            move |event: &MouseMoveEvent, phase, window, cx| {
                if phase != DispatchPhase::Capture {
                    return;
                }
                let Some(drag) = shared.state.read(cx).drag.clone() else {
                    return;
                };
                if drag.start.len() != shared.specs.len() {
                    return;
                }
                cx.stop_propagation();
                if event.pressed_button != Some(MouseButton::Left) {
                    shared.end(true, window, cx);
                    return;
                }
                let by = event.position - drag.pointer;
                let delta = match axis {
                    Axis::Horizontal => f32::from(by.x),
                    Axis::Vertical => f32::from(by.y),
                };
                let end = moved(&drag.start, drag.handle, delta);
                // De volta ao começo, nada mudou: apertar sem andar não fixa nada.
                let layout = if end == *drag.start {
                    drag.before.clone()
                } else {
                    commit(&drag.before, &shared.specs, &drag.start, &end)
                };
                shared.set(layout, cx);
            }
        });
        let shared = self.clone();
        window.on_mouse_event(move |event: &MouseUpEvent, phase, window, cx| {
            let left = phase == DispatchPhase::Capture && event.button == MouseButton::Left;
            if left && shared.state.read(cx).drag.is_some() {
                shared.end(true, window, cx);
            }
        });
    }

    /// A área que se pega, sobre a linha entre os painéis `handle` e
    /// `handle + 1`; filha do segundo.
    fn handle(
        &self,
        id: &ElementId,
        handle: usize,
        axis: Axis,
        grip: bool,
        window: &Window,
        cx: &App,
    ) -> AnyElement {
        let theme = cx.theme();
        let along = axis == Axis::Horizontal;
        let state = self.state.read(cx);
        let focus = state.focus[handle].clone();
        let held = state
            .drag
            .as_ref()
            .is_some_and(|drag| drag.handle == handle);
        let focused = focus.is_focused(window) && window.last_input_was_keyboard();
        let slots = self.slots(cx);
        let controlled = self.controlled(handle);
        let name = if controlled == handle {
            self.names[handle].clone()
        } else {
            format!("{}, after {}", self.names[controlled], self.names[handle]).into()
        };
        let limit = |delta: f32| {
            let firm: Vec<Slot> = (slots.iter())
                .map(|slot| Slot {
                    closed: None,
                    ..*slot
                })
                .collect();
            moved(&firm, handle, delta)[controlled].size as f64
        };
        let line = |axis: Axis| match axis {
            Axis::Horizontal => Separator::vertical(),
            Axis::Vertical => Separator::horizontal(),
        };
        let group = SharedString::from(format!("{id}-handle-{handle}"));
        let (down, more, less) = (self.clone(), self.clone(), self.clone());
        let press = focus.clone();
        let nodes = self.nodes.clone();
        // O foco é da linha: o anel fica em volta dela, não da área que se pega.
        let line_with_focus = div()
            .id((id.clone(), SharedString::from(format!("line-{handle}"))))
            .flex()
            .map(|this| if along { this.h_full() } else { this.w_full() })
            .track_focus(&focus.tab_index(0).tab_stop(true))
            .role(Role::Splitter)
            .aria_label(name)
            // A orientação é a da linha, não a do grupo.
            .aria_orientation(match axis {
                Axis::Horizontal => accesskit::Orientation::Vertical,
                Axis::Vertical => accesskit::Orientation::Horizontal,
            })
            // O painel vem antes da divisória na tela: o nó dele já existe.
            .a11y_synthetic_children(move |tree| nodes.link(controlled, tree.parent_node()))
            .aria_numeric_value(slots[controlled].size as f64)
            .aria_min_numeric_value(limit(f32::MIN))
            .aria_max_numeric_value(limit(f32::MAX))
            .on_a11y_action(AccessibleAction::Increment, move |_, window, cx| {
                more.step(handle, STEP, window, cx)
            })
            .on_a11y_action(AccessibleAction::Decrement, move |_, window, cx| {
                less.step(handle, -STEP, window, cx)
            })
            .opacity(if held || focused { 1. } else { 0. })
            .group_hover(group.clone(), |style| style.opacity(1.))
            .child(line(axis).color(theme.ring));
        let line_with_focus = focus_visible_ring(line_with_focus, theme);
        div()
            .id((id.clone(), SharedString::from(format!("handle-{handle}"))))
            .group(group.clone())
            .absolute()
            .map(|this| {
                // A linha está logo antes do painel: 4 px de cada lado dela.
                let before = px(-(HANDLE + 1.) / 2.);
                if along {
                    this.top_0()
                        .left(before)
                        .h_full()
                        .w(px(HANDLE))
                        .cursor_col_resize()
                } else {
                    this.left_0()
                        .top(before)
                        .w_full()
                        .h(px(HANDLE))
                        .flex_col()
                        .cursor_row_resize()
                }
            })
            .flex()
            .items_center()
            .justify_center()
            // Quem está embaixo não vê o ponteiro.
            .occlude()
            .map(|this| self.keys(this, handle, axis))
            .on_mouse_down(
                MouseButton::Left,
                move |event: &MouseDownEvent, window, cx| {
                    cx.stop_propagation();
                    window.prevent_default();
                    // O Esc do gesto e as setas depois dele são da divisória.
                    press.focus(window, cx);
                    if event.click_count == 2 {
                        down.end(true, window, cx);
                        down.reset(handle, window, cx);
                        return;
                    }
                    let start = Rc::new(down.slots(cx));
                    let active = window.is_window_active();
                    down.state.update(cx, |state, cx| {
                        state.drag = Some(Drag {
                            handle,
                            pointer: event.position,
                            start,
                            before: state.layout.clone(),
                            active,
                        });
                        cx.notify();
                    });
                },
            )
            .children(crate::probe::here_interactive(
                || format!("{id}/handle-{handle}"),
                "resizable-handle",
                crate::probe::square(),
                Some(if held { 1. } else { 0. }),
            ))
            .child(line_with_focus)
            .when(grip, |this| {
                // Por cima da linha, no meio dela.
                let pill = line(axis).rounded(px(2.));
                this.child(
                    div()
                        .absolute()
                        .inset_0()
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(if along {
                            pill.w(px(4.)).h(px(24.))
                        } else {
                            pill.h(px(4.)).w(px(24.))
                        }),
                )
            })
            .into_any_element()
    }
}

impl RenderOnce for Resizable {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        crate::style::watch(&self.handle.state, window, cx);
        let id = self.handle.id.clone();
        let axis = self.axis;
        let along = axis == Axis::Horizontal;
        let count = self.panels.len();
        self.handle.state.update(cx, |state, cx| {
            while state.focus.len() + 1 < count {
                state.focus.push(cx.focus_handle());
            }
            state.sizes.borrow_mut().resize(count, 0.);
        });
        let shared = Shared {
            state: self.handle.state.clone(),
            specs: Rc::new(self.panels.iter().map(|panel| panel.spec).collect()),
            names: Rc::new(
                (self.panels.iter().enumerate())
                    .map(|(ix, panel)| match &panel.label {
                        Some(label) => label.clone(),
                        None => format!("Panel {}", ix + 1).into(),
                    })
                    .collect(),
            ),
            nodes: self.handle.state.read(cx).nodes.clone(),
            on_change: self.on_change,
        };
        let panel_ids: Vec<ElementId> = (0..count)
            .map(|ix| (id.clone(), SharedString::from(format!("panel-{ix}"))).into())
            .collect();
        let layout = self.handle.state.read(cx).layout.clone();
        let collapsed: Vec<bool> = (0..count).map(|ix| shared.collapsed(ix, cx)).collect();
        let size = |ix: usize| stored(&layout, ix);
        // Alguém ocupa o que sobra: os elásticos abertos; sem um, o último painel
        // sem máximo; sem esse, todos, até o máximo de cada um.
        let elastic = (0..count).any(|ix| shared.specs[ix].size.is_none() && !collapsed[ix]);
        let free = (0..count).rfind(|&ix| !collapsed[ix] && !shared.specs[ix].max.is_finite());
        let fills = |ix: usize| !elastic && free.is_none_or(|free| free == ix);
        let sizes = self.handle.state.read(cx).sizes.clone();

        let mut parts: Vec<AnyElement> = Vec::with_capacity(count * 2);
        for (ix, panel) in self.panels.into_iter().enumerate() {
            let spec = panel.spec;
            if ix > 0 {
                parts.push(if along {
                    Separator::vertical().into_any_element()
                } else {
                    Separator::horizontal().into_any_element()
                });
            }
            let limits = |this: Stateful<Div>, min: f32, max: f32| {
                let this = if along {
                    this.min_w(px(min))
                } else {
                    this.min_h(px(min))
                };
                if !max.is_finite() {
                    this
                } else if along {
                    this.max_w(px(max))
                } else {
                    this.max_h(px(max))
                }
            };
            let nodes = shared.nodes.clone();
            let shell = div()
                .id(panel_ids[ix].clone())
                .role(Role::Pane)
                .when_some(panel.label, |this, label| this.aria_label(label))
                .a11y_synthetic_children(move |tree| nodes.confirm(ix, tree))
                .relative()
                .map(|this| if along { this.h_full() } else { this.w_full() });
            let shell = if collapsed[ix] {
                let closed = spec.closed.unwrap_or(0.);
                limits(shell, closed, closed)
                    .flex_basis(px(closed))
                    .flex_grow(0.)
                    .flex_shrink(0.)
            } else if let Some(initial) = spec.size {
                limits(shell, spec.min, spec.max)
                    .flex_basis(px(size(ix).unwrap_or(initial)))
                    .flex_grow(if fills(ix) { 1. } else { 0. })
                    .flex_shrink(1.)
            } else {
                // Vezes mil: uma soma abaixo de 1 não ocuparia tudo.
                limits(shell, spec.min, spec.max)
                    .flex_basis(px(0.))
                    .flex_grow(size(ix).unwrap_or(spec.weight).min(1e6) * 1000.)
                    .flex_shrink(1.)
            };
            let measured = sizes.clone();
            let probe = crate::probe::enabled().then(|| format!("{id}/panel-{ix}"));
            parts.push(
                shell
                    .child(
                        div()
                            .id("content")
                            .size_full()
                            .overflow_hidden()
                            // Fora da vista, também fora do Tab e do leitor de tela
                            // (invisível, o GPUI ainda conta os filhos a ele).
                            .when(collapsed[ix] && spec.closed == Some(0.), |this| {
                                this.invisible()
                                    .role(Role::Group)
                                    .a11y_synthetic_children(|tree| tree.parent_node().set_hidden())
                            })
                            .children(panel.children),
                    )
                    .child(
                        canvas(
                            |_, _, _| {},
                            move |bounds, _, window, _| {
                                let size = f32::from(if along {
                                    bounds.size.width
                                } else {
                                    bounds.size.height
                                });
                                // As divisórias contam ao leitor de tela o tamanho do
                                // quadro anterior: mudou, mais um quadro.
                                if let Some(slot) = measured.borrow_mut().get_mut(ix)
                                    && *slot != size
                                {
                                    *slot = size;
                                    window.request_animation_frame();
                                }
                                if let Some(key) = probe {
                                    crate::probe::record(
                                        key,
                                        "resizable-panel",
                                        bounds,
                                        Some(size),
                                        false,
                                        window,
                                    );
                                }
                            },
                        )
                        .absolute()
                        .inset_0(),
                    )
                    .when(ix > 0, |this| {
                        this.child(shared.handle(&id, ix - 1, axis, self.grip, window, cx))
                    })
                    .into_any_element(),
            );
        }
        div()
            .id(id)
            .relative()
            .flex()
            .when(!along, |this| this.flex_col())
            .size_full()
            .min_w_0()
            .min_h_0()
            .overflow_hidden()
            .child({
                let nodes = shared.nodes.clone();
                canvas(
                    move |_, window, _| nodes.guess(&panel_ids, window),
                    |_, _, _, _| {},
                )
                .absolute()
                .size_0()
            })
            .children(parts)
            .child(
                canvas(
                    |_, _, _| {},
                    move |_, _, window, cx| shared.listen(axis, window, cx),
                )
                .absolute()
                .size_0(),
            )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn slot(size: f32) -> Slot {
        Slot {
            size,
            min: 100.,
            max: f32::INFINITY,
            closed: None,
            collapsed: false,
        }
    }

    fn sizes(slots: &[Slot]) -> Vec<f32> {
        slots.iter().map(|slot| slot.size).collect()
    }

    #[test]
    fn space_goes_from_one_side_to_the_other() {
        let start = [slot(200.), slot(300.), slot(400.)];
        assert_eq!(sizes(&moved(&start, 0, 50.)), [250., 250., 400.]);
        assert_eq!(sizes(&moved(&start, 1, -50.)), [200., 250., 450.]);
        // O vizinho chega ao mínimo e o seguinte continua.
        assert_eq!(sizes(&moved(&start, 0, 250.)), [450., 100., 350.]);
        // Todos no mínimo: para ali.
        assert_eq!(sizes(&moved(&start, 0, f32::MAX)), [700., 100., 100.]);
        assert_eq!(sizes(&moved(&start, 1, f32::MIN)), [100., 100., 700.]);
    }

    #[test]
    fn the_largest_size_holds_and_the_total_stays() {
        let start = [
            Slot {
                max: 220.,
                ..slot(200.)
            },
            slot(300.),
        ];
        let end = moved(&start, 0, 90.);
        assert_eq!(sizes(&end), [220., 280.]);
    }

    #[test]
    fn a_panel_collapses_past_half_of_its_least_size_and_opens_the_same_way() {
        let start = [
            Slot {
                closed: Some(40.),
                ..slot(200.)
            },
            slot(300.),
        ];
        // Metade entre 40 e 100: 70.
        assert!(!moved(&start, 0, -125.)[0].collapsed);
        assert_eq!(sizes(&moved(&start, 0, -125.)), [100., 400.]);
        assert!(moved(&start, 0, -131.)[0].collapsed);

        let closed = [
            Slot {
                closed: Some(40.),
                collapsed: true,
                ..slot(40.)
            },
            slot(460.),
        ];
        assert!(moved(&closed, 0, 29.)[0].collapsed);
        let open = moved(&closed, 0, 31.);
        assert!(!open[0].collapsed);
        assert_eq!(sizes(&open), [100., 400.]);
    }

    #[test]
    fn a_collapsed_elastic_panel_keeps_its_share() {
        let spec = Spec {
            size: None,
            weight: 1.,
            min: 100.,
            max: f32::INFINITY,
            closed: Some(0.),
        };
        let shut = Slot {
            closed: Some(0.),
            collapsed: true,
            ..slot(0.)
        };
        let start = [shut, slot(300.), slot(300.)];
        let end = moved(&start, 1, 100.);
        let layout = commit(&ResizableLayout::default(), &[spec; 3], &start, &end);
        let kept: Vec<_> = layout.panels.iter().map(|panel| panel.size).collect();
        assert_eq!(kept, [Some(300.), Some(400.), Some(200.)]);
    }

    struct Panels(ResizableState);

    impl crate::kit::Render for Panels {
        fn render(
            &mut self,
            _: &mut Window,
            _: &mut crate::kit::Context<Self>,
        ) -> impl IntoElement {
            Resizable::horizontal(&self.0)
                .panel(ResizablePanel::new().label("Players").size(200.))
                .panel(ResizablePanel::new().label("Board"))
                .panel(ResizablePanel::new().size(200.))
        }
    }

    /// Cada divisória aponta para o nó de verdade do painel antes dela: um
    /// `controls` para um nó ausente derruba o adaptador do leitor de tela.
    #[gpui::test]
    fn a_divider_controls_the_panel_before_it(cx: &mut gpui::TestAppContext) {
        cx.update(crate::init);
        let state = cx.update(|cx| ResizableState::create("panels", Default::default(), cx));
        let (_, cx) = cx.add_window_view({
            let state = state.clone();
            move |_, _| Panels(state)
        });
        cx.simulate_accessibility_activation();
        cx.run_until_parked();
        cx.update(|window, cx| {
            window.refresh();
            window.draw(cx).clear(cx)
        });
        let tree = cx.update(|window, _| window.debug_a11y_tree_json());
        let tree = tree.unwrap();
        let node = |id: accesskit::NodeId| {
            let id = format!("\"{}\"", id.0);
            tree.split("\"accesskit_id\"")
                .skip(1)
                .find(|node| node.contains(&id))
        };
        for (ix, name) in [(0, "Players"), (1, "Board")] {
            let mut divider = accesskit::Node::new(Role::Splitter);
            cx.update(|_, cx| state.state.read(cx).nodes.link(ix, &mut divider));
            let [panel] = divider.controls() else {
                panic!("a divisória {ix} não controla um painel");
            };
            let panel = node(*panel).expect("o painel está na árvore");
            assert!(panel.contains("\"Pane\""), "{panel}");
            assert!(panel.contains(&format!("\"{name}\"")), "{panel}");
        }
    }
}
