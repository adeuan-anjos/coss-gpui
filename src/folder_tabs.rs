//! Folder Tabs — **Não existe no coss ui** (extensão do coss-gpui).
//!
//! Abas em forma de pasta: a ativa e o painel são uma peça só, e a faixa rola
//! para os lados quando as abas não cabem. O comportamento foi medido quadro a
//! quadro nos vídeos de "scrollable tabs" do autor do Ariakit (@diegohaz,
//! 16/11/2026); as peças e as cores são as do coss:
//!
//! | Parte | Peça portada |
//! |---|---|
//! | faixa, painel e borda | as cores do `Frame` e do `FramePanel` ([`crate::frame::folder_colors`]) |
//! | aba, texto e painel | [`TabsTab`] e [`TabsPanel`], com as cores de texto da `Tabs` |
//! | setas | [`Button`] `outline`, `size="icon"` |
//! | linha entre abas | [`Separator`] |
//! | teclado | `composite` (o `CompositeRoot` do Base UI) |
//! | arraste para fora e de fora | o [`Dnd`]; o cartão é a superfície do Menu |
//!
//! Regras medidas no vídeo (faixa de 447 px com botões de 32):
//! - sem barra de rolagem; onde ainda há abas, a borda desbota e aparece uma
//!   seta. As duas coisas seguem a rolagem, não o tempo: o desbotado tem o
//!   tamanho do que já rolou, até 69 px, e a seta vai de 75% e transparente a
//!   100% nesse mesmo trecho;
//! - um clique anda a largura visível menos os dois desbotados (447 − 2 × 69 =
//!   309 px), em 400 ms com `cubic-bezier(.4, 0, 0, 1)`;
//! - ao chegar à ponta, a seta some, também sob o ponteiro, e a aba de baixo já
//!   responde. No vídeo ela ficava desligada até o ponteiro sair, e a aba
//!   parecia bloqueada. Só o clique que continua uma série rápida nela
//!   ([`EXTRA_CLICK`]) não abre a aba;
//! - o teclado ativa a aba ao chegar nela e a leva para fora do desbotado e da
//!   seta (o `scroll-padding` do CSS). As setas da faixa não entram no Tab.
//!
//! ```ignore
//! FolderTabs::new("project")
//!     .default_value("overview")
//!     .tab(TabsTab::new("overview").label("Overview"))
//!     .tab(TabsTab::new("activity").label("Activity"))
//!     .panel(TabsPanel::new("overview").child("The redesign ships in June."))
//!     .panel(TabsPanel::new("activity").child("Three changes today."));
//! ```

use std::cell::{Cell, RefCell};
use std::collections::{HashMap, HashSet};
use std::rc::Rc;
use std::time::{Duration, Instant};

use crate::button::{Button, ButtonSize, ButtonVariant};
use crate::composite::{self, Items};
use crate::dnd::{
    Activation, Collision, CollisionDetector, CollisionKind, Dnd, DndEvent, DndId, DndInput,
    DndItem, DndRef, Node, Take,
};
#[allow(unused_imports)]
use crate::engine::prelude::*;
use crate::frame::{FolderColors, folder_colors};
use crate::icon::IconName;
use crate::kit::{
    AccessibleAction, AnyElement, App, BorderStyle, Bounds, ClickEvent, ContentMask, Corners,
    DispatchPhase, Edges, Element, ElementId, Entity, FocusHandle, FontWeight, GlobalElementId,
    Hitbox, HitboxBehavior, Hsla, InspectorElementId, InteractiveElement, IntoElement, LayoutId,
    MouseButton, MouseDownEvent, MouseExitEvent, MouseMoveEvent, MouseUpEvent, ParentElement,
    Pixels, Point, RenderOnce, Role, ScrollHandle, SharedString, StatefulInteractiveElement as _,
    StyleRefinement, Styled, Subscription, Window, base::StyledExt as _, canvas, div, point,
    prelude::FluentBuilder as _, px, quad, size,
};
use crate::segmented_control::{ColorTransition, DISABLED_OPACITY, ITEM_GAP, item_icon};
use crate::separator::{Orientation, Separator};
use crate::style::{Transition, cubic_bezier};
use crate::tabs::{Part, TabState, TabsPanel, TabsSize, TabsTab, tab_parts};
use crate::theme::{ActiveTheme, over, radius, with_alpha};

/// Do realce de hover (e da seta) até a borda da faixa.
const INSET: f32 = 4.;
/// Os cantos da aba, dos pés dela e do painel.
const RADIUS: f32 = 12.;
/// Com menos folga que isto até a borda, a aba encosta nela: ao lado de uma
/// fresta, o pé não teria tamanho para uma curva.
const MIN_GAP: f32 = 8.;
/// Um clique na seta.
const SLIDE: Duration = Duration::from_millis(400);
/// O tamanho da seta quando a rolagem só começou.
const ARROW_MIN_SCALE: f32 = 0.75;
/// Depois de a seta sumir na ponta, um clique até este tempo depois do anterior
/// ainda é para ela, e não para a aba de baixo.
const EXTRA_CLICK: Duration = Duration::from_millis(300);
/// A altura da linha entre duas abas.
const DIVIDER: f32 = 16.;
/// Quanto o ponteiro anda até a aba apertada sair do lugar.
const DRAG_START: f32 = 5.;
/// As abas abrindo espaço para a arrastada, e ela indo para o lugar.
const MOVE: Duration = Duration::from_millis(200);
/// A faixa rolando com uma aba arrastada na borda, em px por segundo.
const DRAG_SCROLL: f32 = 900.;
/// Quanto o ponteiro sai da faixa até a aba arrastada se soltar dela: reordenar
/// não pede a mão firme.
const MAGNET: f32 = 12.;
/// O espaço para uma peça que não é aba numa faixa vazia.
const GUEST: f32 = 120.;
/// O lugar do fechar (ou da marca de não salva).
const CLOSE: f32 = 20.;
/// Até quanto depois de criada escolher uma aba ainda é abri-la.
const FRESH: Duration = Duration::from_millis(100);
/// Da última aba ao "+": o tamanho do pé dela, quase.
const ADD_GAP: f32 = 10.;

type ChangeHandler = Rc<dyn Fn(SharedString, &mut Window, &mut App)>;
/// A curva de [`MOVE`]: sai logo e chega devagar.
fn glide(t: f32) -> f32 {
    cubic_bezier(0.2, 0., 0., 1., t)
}

/// Quanto a aba `ix` está fora do lugar.
fn shift_of(shifts: &[f32], ix: usize) -> Pixels {
    px(shifts.get(ix).copied().unwrap_or(0.))
}

type Activate = Rc<dyn Fn(usize, &mut Window, &mut App)>;
type Reorder = Rc<dyn Fn(usize, usize, &mut Window, &mut App)>;
type Add = Rc<dyn Fn(&mut Window, &mut App)>;
type Receive = Rc<dyn Fn(&DndEvent, usize, &mut Window, &mut App)>;
type Accepts = Rc<dyn Fn(&DndRef) -> bool>;
type Customize = Rc<dyn Fn(&SharedString, DndItem) -> DndItem>;
/// A aba e se foi com o mouse.
type Close = Rc<dyn Fn(usize, bool, &mut Window, &mut App)>;

/// As medidas de um [`TabsSize`].
#[derive(Clone, Copy)]
struct Metrics {
    /// A altura do realce e da seta.
    item: f32,
    /// Da borda do realce ao texto.
    padding: f32,
    arrow: ButtonSize,
}

impl Metrics {
    fn of(size: TabsSize) -> Self {
        let (height, padding) = size.metrics();
        Self {
            item: height + 2.,
            padding: padding + 3.,
            arrow: match size {
                TabsSize::Sm => ButtonSize::IconSm,
                TabsSize::Default => ButtonSize::Icon,
                TabsSize::Lg => ButtonSize::IconLg,
            },
        }
    }

    /// A largura em que as duas setas ainda deixam ver uma aba.
    fn fits_arrows(self, width: f32) -> bool {
        width >= (self.item + INSET) * 3.
    }

    /// O desbotado inteiro e a parte dele sem nada à vista (o lugar da seta),
    /// numa faixa de `width` px: os dois lados nunca se encontram.
    fn fade(self, arrows: bool, width: f32) -> (f32, f32) {
        if arrows {
            let solid = INSET + self.item + 1.;
            ((solid + self.item).min(width / 2.).max(solid), solid)
        } else {
            ((self.item + INSET * 2.).min(width / 3.), 0.)
        }
    }
}

/// O modo da [`crate::PageTabs`]: só a faixa, reta dos lados, com abas da mesma
/// largura que se fecham e se arrastam.
pub(crate) struct Pages {
    /// Por aba: não salva, e se tem o fechar.
    pub tabs: Vec<(bool, bool)>,
    pub min_width: f32,
    pub max_width: f32,
    pub top_line: bool,
    pub on_close: Option<ChangeHandler>,
    pub on_add: Option<Add>,
    pub on_reorder: Option<Reorder>,
    pub close_label: SharedString,
    pub add_label: SharedString,
    pub unsaved_label: SharedString,
}

/// Uma aba apertada, que anda depois de [`DRAG_START`].
#[derive(Clone)]
struct Drag {
    key: SharedString,
    /// Do ponteiro ao começo da aba.
    grab: f32,
    start: f32,
    pointer: f32,
    started: bool,
    /// A largura das abas quando ela saiu do lugar.
    width: f32,
    from: usize,
    to: usize,
    /// O começo dela no conteúdo que rola.
    left: f32,
    /// Quem conduz é o [`Dnd`].
    by_dnd: bool,
    /// Fora da faixa: quem se vê é o cartão.
    out: bool,
}

impl Drag {
    /// Segue o ponteiro: onde a aba `ix` está e que lugar ela toma entre as de
    /// `slots`, com a faixa rolada em `position`.
    fn track(&mut self, view_left: f32, position: f32, slots: &[(f32, f32)], ix: usize) {
        let (from, to) = slots[ix];
        self.width = to - from;
        let end = slots.last().map_or(0., |(_, end)| *end);
        let x = self.pointer - view_left;
        self.left =
            (x + position - self.grab.min(self.width)).clamp(0., (end - self.width).max(0.));
        self.to = insertion(self.left, slots, Some(ix));
    }
}

/// O lugar, entre as abas de `slots`, de uma que começa em `left`: depois das
/// que têm o meio antes dela. As larguras podem ser diferentes. `skip` é a
/// própria, que não conta: as seguintes tomam o lugar dela.
fn insertion(left: f32, slots: &[(f32, f32)], skip: Option<usize>) -> usize {
    let hole = skip.map_or(0., |ix| slots[ix].1 - slots[ix].0);
    let others = slots.iter().enumerate().filter(|(ix, _)| Some(*ix) != skip);
    others
        .filter(|(ix, (from, to))| {
            let back = if skip.is_some_and(|skip| *ix > skip) {
                hole
            } else {
                0.
            };
            (from + to) / 2. - back <= left
        })
        .count()
}

/// O que veio de fora e está sobre a faixa.
#[derive(Clone)]
struct Guest {
    /// O começo do espaço que ele pede, na janela, e a largura.
    left: f32,
    width: f32,
    pointer: f32,
    /// Pelo teclado não há ponto do ponteiro: entra no fim.
    keyboard: bool,
}

impl Guest {
    /// Uma aba pede a largura dela; outra peça, a de uma aba comum da faixa.
    fn new(event: &DndEvent, slots: &[(f32, f32)]) -> Self {
        let pointer = f32::from(event.position.x);
        let keyboard = event.input == DndInput::Keyboard;
        if event.source.strip {
            return Self {
                left: event.shape.left().into(),
                width: event.shape.size.width.into(),
                pointer,
                keyboard,
            };
        }
        let end = slots.last().map(|(_, end)| *end);
        let width = end.map_or(GUEST, |end| end / slots.len() as f32);
        Self {
            left: pointer - width / 2.,
            width,
            pointer,
            keyboard,
        }
    }

    fn index(&self, slots: &[(f32, f32)], view_left: f32, position: f32) -> usize {
        if self.keyboard {
            return slots.len();
        }
        insertion((self.left - view_left + position).max(0.), slots, None)
    }
}

/// Um que foi solto na faixa, até a aba dele chegar.
struct Received {
    /// O valor da aba, se era uma: é assim que se reconhece a que chegou.
    value: Option<SharedString>,
    /// Onde ele estava, no conteúdo que rola.
    left: f32,
    at: Instant,
    /// Já houve um quadro sem nenhuma aba nova: outra aba que chegue sem o valor
    /// dela não é a que foi solta.
    drawn: bool,
    /// O foco do teclado estava na janela ao soltar.
    focus: bool,
}

/// O que soltar na faixa fez.
enum Landing {
    Still,
    Moved(usize, usize),
    Received(usize),
}

/// O dado de uma aba arrastada pelo [`Dnd`], lido com
/// [`DndRef::data`](crate::dnd::DndRef::data) por quem a recebe. A posição dela
/// é o `index` do [`DndRef`].
#[derive(Clone, Debug, PartialEq)]
pub struct DraggedTab {
    /// O id da [`FolderTabs`] de onde ela saiu.
    pub strip: ElementId,
    pub value: SharedString,
}

/// O que se vê de uma aba: o ícone e o nome, para ela sumir aos poucos depois
/// de o app a tirar.
#[derive(Clone, Default)]
struct Face {
    icon: Option<IconName>,
    label: Option<SharedString>,
}

/// Uma aba que saiu, no lugar em que estava.
struct Ghost {
    face: Face,
    /// As abas de quando ela saiu, e o lugar dela.
    order: Rc<[SharedString]>,
    ix: usize,
    left: f32,
    width: f32,
    start: Instant,
}

impl Ghost {
    /// O vão que ainda sobra para ela entre as vizinhas, que tomam o lugar.
    fn gap(&self, placed: &HashMap<SharedString, f32>, width: f32) -> (f32, f32) {
        let left_of = |key| placed.get(key).copied();
        let from = self.order[..self.ix]
            .iter()
            .filter_map(left_of)
            .map(|left| left + width)
            .fold(self.left, f32::max);
        let to = self.order[self.ix + 1..]
            .iter()
            .filter_map(left_of)
            .fold(self.left + self.width, f32::min);
        (from, to.max(from))
    }
}

/// Um pedido de fechar com o mouse, até o app tirar a aba.
struct Closing {
    key: SharedString,
    width: f32,
    last: bool,
}

/// A aba solta, a caminho do lugar.
#[derive(Clone)]
struct Settle {
    key: SharedString,
    left: f32,
    start: Instant,
    /// Já apareceu num quadro.
    drawn: bool,
}

/// O que divide a faixa: a largura de uma aba e o lugar do "+".
struct Limits {
    min: f32,
    max: f32,
    add: f32,
}

/// As medidas da faixa de páginas neste quadro.
struct Strip {
    width: f32,
    /// Onde as abas acabam (e o "+" começa).
    end: f32,
    /// O vazio depois da última aba.
    slack: f32,
    /// Quanto as abas passam do fim da faixa.
    max: f32,
    /// Elas não cabem.
    overflow: bool,
    /// Alguma aba está a caminho do lugar.
    moving: bool,
    /// A largura da parte que rola.
    view: f32,
}

/// Onde as abas aparecem durante um arraste.
#[derive(Default)]
struct Moved {
    /// A levantada: o índice, o começo dela na faixa e a largura.
    lifted: Option<(usize, f32, f32)>,
    /// Quanto as outras saem do lugar.
    shifts: Vec<f32>,
    /// A que não está no lugar dela: a levantada ou a que saiu da faixa.
    absent: Option<usize>,
    /// O espaço a mais no fim, para uma que vem de fora.
    gap: f32,
}

/// As abas em forma de pasta.
#[derive(IntoElement)]
pub struct FolderTabs {
    id: ElementId,
    size: TabsSize,
    value: Option<SharedString>,
    default_value: Option<SharedString>,
    tabs: Vec<TabsTab>,
    panels: Vec<TabsPanel>,
    arrows: bool,
    arrow_labels: (SharedString, SharedString),
    separators: bool,
    activate_on_focus: bool,
    accessibility_label: Option<SharedString>,
    on_value_change: Option<ChangeHandler>,
    pages: Option<Pages>,
    attached: Edges<bool>,
    /// O que fica parado no começo e no fim da faixa.
    slots: [Option<AnyElement>; 2],
    on_reorder: Option<Reorder>,
    dnd: Option<Dnd>,
    drag_item: Option<Customize>,
    accepts: Option<Accepts>,
    on_receive: Option<Receive>,
    style: StyleRefinement,
}

impl FolderTabs {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            size: TabsSize::Default,
            value: None,
            default_value: None,
            tabs: Vec::new(),
            panels: Vec::new(),
            arrows: true,
            arrow_labels: ("Previous tabs".into(), "Next tabs".into()),
            separators: true,
            activate_on_focus: true,
            accessibility_label: None,
            on_value_change: None,
            pages: None,
            attached: Edges::default(),
            slots: [None, None],
            on_reorder: None,
            dnd: None,
            drag_item: None,
            accepts: None,
            on_receive: None,
            style: StyleRefinement::default(),
        }
    }

    pub(crate) fn pages(mut self, pages: Pages) -> Self {
        self.pages = Some(Pages {
            // Como no CSS, o mínimo ganha.
            max_width: pages.max_width.max(pages.min_width),
            ..pages
        });
        self
    }

    pub fn size(mut self, size: TabsSize) -> Self {
        self.size = size;
        self
    }

    /// Valor controlado pela aplicação.
    pub fn value(mut self, value: impl Into<SharedString>) -> Self {
        self.value = Some(value.into());
        self
    }

    /// Valor inicial quando as abas guardam o próprio estado; sem ele, a
    /// primeira habilitada.
    pub fn default_value(mut self, value: impl Into<SharedString>) -> Self {
        self.default_value = Some(value.into());
        self
    }

    pub fn tab(mut self, tab: TabsTab) -> Self {
        self.tabs.push(tab);
        self
    }

    pub fn panel(mut self, panel: TabsPanel) -> Self {
        self.panels.push(panel);
        self
    }

    /// As setas onde ainda há abas (padrão: ligadas). Sem elas, só o
    /// desbotado, para uma tela de toque.
    pub fn arrows(mut self, arrows: bool) -> Self {
        self.arrows = arrows;
        self
    }

    /// Os nomes das setas para o leitor de tela.
    pub fn arrow_labels(
        mut self,
        previous: impl Into<SharedString>,
        next: impl Into<SharedString>,
    ) -> Self {
        self.arrow_labels = (previous.into(), next.into());
        self
    }

    /// A linha entre duas abas paradas (padrão: ligada).
    pub fn separators(mut self, separators: bool) -> Self {
        self.separators = separators;
        self
    }

    /// Os lados que encostam noutra peça reta (uma divisória, uma barra, a borda
    /// da janela): ali a linha é da vizinha, e os cantos ficam retos. Com
    /// `Edges::all(true)`, as abas ocupam um painel inteiro sem moldura.
    pub fn attached(mut self, sides: Edges<bool>) -> Self {
        self.attached = sides;
        self
    }

    /// Uma peça parada antes da primeira aba, como a alça que leva o painel inteiro. As
    /// abas rolam ao lado dela. Não é uma aba: tem a própria parada do Tab, antes das
    /// abas, não conta nas posições de [`Self::on_reorder`] e [`Self::on_receive`], e
    /// soltar nela não é soltar na faixa. A altura da faixa não muda: uma peça mais alta
    /// é cortada.
    pub fn start(mut self, element: impl IntoElement) -> Self {
        self.slots[0] = Some(element.into_any_element());
        self
    }

    /// Como [`Self::start`], no fim da faixa e depois das abas na ordem do Tab.
    pub fn end(mut self, element: impl IntoElement) -> Self {
        self.slots[1] = Some(element.into_any_element());
        self
    }

    /// As teclas de seta já ativam a aba (padrão). Desligado, só movem o foco,
    /// como na [`crate::Tabs`], e Enter ou Espaço ativam: para painéis caros
    /// de montar.
    pub fn activate_on_focus(mut self, activate: bool) -> Self {
        self.activate_on_focus = activate;
        self
    }

    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    /// Recebe o valor da aba ativada.
    pub fn on_value_change(
        mut self,
        handler: impl Fn(SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_value_change = Some(Rc::new(handler));
        self
    }

    /// Liga o arrastar e o Ctrl+Shift+Page Up/Down; recebe de onde para onde a
    /// aba foi, para o app mudar a lista. Com ele (ou com [`Self::dnd`]), a aba
    /// abre ao apertar, como na [`crate::PageTabs`].
    pub fn on_reorder(
        mut self,
        handler: impl Fn(usize, usize, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_reorder = Some(Rc::new(handler));
        self
    }

    /// As abas entram neste [`Dnd`]: fora da faixa, a arrastada vira um cartão
    /// que se solta em qualquer alvo dele. Tudo fica dentro da mesma
    /// [`DndArea`](crate::DndArea), e o id das abas não se repete no `Dnd`.
    ///
    /// Quem recebe a aba lê [`DraggedTab`] em `event.source.data()`. Elas não
    /// ganham uma parada do Tab: o foco continua a ser um só.
    pub fn dnd(mut self, dnd: &Dnd) -> Self {
        self.dnd = Some(dnd.clone());
        self
    }

    /// Muda o item de uma aba no [`Dnd`]: o cartão (`overlay`), o dado, o tipo, o
    /// nome, o que começa o arraste. Para outro id, devolva um novo
    /// `dnd.draggable(id)`: o que ele não disser fica como o da aba. O estilo e
    /// os filhos dele não são desenhados.
    pub fn drag_item(
        mut self,
        customize: impl Fn(&SharedString, DndItem) -> DndItem + 'static,
    ) -> Self {
        self.drag_item = Some(Rc::new(customize));
        self
    }

    /// Recebe o que é solto na faixa vindo de fora (de outra `FolderTabs` ou de
    /// qualquer item do mesmo [`Dnd`]) e a posição em que ele entra. Pôr a aba na
    /// lista, e tirá-la da outra, é de quem usa. Sem isto, a faixa só aceita as
    /// abas dela.
    pub fn on_receive(
        mut self,
        handler: impl Fn(&DndEvent, usize, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_receive = Some(Rc::new(handler));
        self
    }

    /// O que pode entrar vindo de fora; sem isto, qualquer item.
    pub fn accept_with(mut self, accepts: impl Fn(&DndRef) -> bool + 'static) -> Self {
        self.accepts = Some(Rc::new(accepts));
        self
    }
}

impl Styled for FolderTabs {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// O que o layout do quadro mediu.
#[derive(Default)]
struct Geometry {
    /// De quais abas são as medidas ([`keys`]).
    keys: Vec<SharedString>,
    /// As abas na janela.
    tabs: Vec<Bounds<Pixels>>,
    /// O começo e o fim de cada aba no conteúdo que rola.
    content: Vec<(f32, f32)>,
    width: f32,
    max: f32,
    /// As setas (esquerda, direita), onde foram desenhadas.
    arrows: [Option<Bounds<Pixels>>; 2],
}

/// Uma chave por aba: o valor dela. Valores repetidos são erro de quem usa, mas
/// ganham chaves diferentes: com a mesma, as duas dividiriam o foco e as cores,
/// e cada quadro pediria outro.
fn keys(tabs: &[TabsTab]) -> Vec<SharedString> {
    let mut seen = HashSet::with_capacity(tabs.len());
    let mut keys: Vec<SharedString> = Vec::with_capacity(tabs.len());
    for (ix, tab) in tabs.iter().enumerate() {
        if seen.insert(tab.value.clone()) {
            keys.push(tab.value.clone());
            continue;
        }
        // Nem a de outra aba que tenha esse nome de verdade.
        let key = (ix..)
            .map(|n| SharedString::from(format!("{}#{n}", tab.value)))
            .find(|key| !seen.contains(key) && tabs.iter().all(|tab| tab.value != *key))
            .expect("há sempre um número livre");
        seen.insert(key.clone());
        keys.push(key);
    }
    keys
}

/// Esquece as abas que saíram.
fn forget<T>(map: &mut HashMap<SharedString, T>, keys: &[SharedString]) {
    if map.len() > keys.len() {
        map.retain(|key, _| keys.contains(key));
    }
}

/// A rolagem animada de um clique ou de uma aba levada à vista.
#[derive(Clone, Copy)]
struct Slide {
    from: f32,
    to: f32,
    start: Instant,
}

/// O que este quadro desenha da rolagem.
struct Frame {
    position: f32,
    max: f32,
    /// As setas cabem.
    arrows: bool,
    fade: f32,
    solid: f32,
}

/// Levar uma aba para fora do desbotado.
#[derive(Clone)]
struct Reveal {
    key: SharedString,
    animate: bool,
    /// Já houve um layout com o conteúdo de agora: o texto das abas pode ter
    /// mudado junto com o pedido.
    measured: bool,
    /// Espera o ponteiro que está fechando abas sair da faixa.
    waits: bool,
}

impl Reveal {
    fn new(key: SharedString, animate: bool) -> Self {
        Self {
            key,
            animate,
            measured: false,
            waits: false,
        }
    }
}

/// A aba que fica à vista quando as medidas mudam: a do foco do teclado ou a
/// ativa.
#[derive(Clone, PartialEq)]
struct Kept {
    key: SharedString,
    range: (f32, f32),
    width: f32,
    /// Estava à vista no último quadro.
    seen: bool,
}

struct FolderState {
    value: Option<SharedString>,
    /// A ativa do quadro anterior: mudou, vai à vista.
    active: Option<SharedString>,
    /// Ela estava entre as abas.
    had_active: bool,
    focused: Option<SharedString>,
    handles: HashMap<SharedString, FocusHandle>,
    panel_handles: HashMap<SharedString, FocusHandle>,
    hovered: Option<SharedString>,
    colors: HashMap<SharedString, (ColorTransition, ColorTransition)>,
    scroll: ScrollHandle,
    geometry: Rc<RefCell<Geometry>>,
    slide: Option<Slide>,
    reveal: Option<Reveal>,
    kept: Option<Kept>,
    /// O ponteiro saiu da janela: a posição dele, que o GPUI guarda, não vale.
    pointer_out: Rc<Cell<bool>>,
    /// As setas mostradas no quadro anterior (esquerda, direita).
    shown: [bool; 2],
    drag: Option<Drag>,
    settle: Option<Settle>,
    shifts: HashMap<SharedString, Transition>,
    /// Depois de fechar com o mouse, a largura das abas: ela não muda até o
    /// ponteiro sair, para o próximo fechar ficar sob ele.
    frozen: Option<f32>,
    closing: Option<Closing>,
    /// O vazio depois da última aba, com a largura congelada: a faixa rolada não
    /// anda ao fechar, ou o próximo fechar sairia de baixo do ponteiro.
    slack: Option<Transition>,
    faces: HashMap<SharedString, Face>,
    ghosts: Vec<Ghost>,
    /// As últimas abas que chegaram, e quando.
    fresh: Option<(Vec<SharedString>, Instant)>,
    /// A seta em que se clicou, e até quando um clique no lugar dela ainda é da
    /// mesma série.
    clicked_arrow: Option<(usize, Instant)>,
    /// Onde foi o último clique que fechou.
    closed_at: Point<Pixels>,
    /// Esc durante um arraste, onde quer que esteja o foco.
    escape: Option<Subscription>,
    /// A faixa inteira, com o "+", e o lugar das abas nela.
    whole: Rc<Cell<Option<Bounds<Pixels>>>>,
    room: f32,
    /// A largura das abas e onde elas acabam, a caminho do valor novo.
    width: Option<Transition>,
    end: Option<Transition>,
    /// As abas do último quadro e onde cada uma aparecia na faixa.
    laid: Vec<SharedString>,
    placed: HashMap<SharedString, f32>,
    /// O começo e o fim do lugar de cada aba neste quadro. Vazio se a largura de
    /// alguma ainda não se sabe.
    slots: Vec<(f32, f32)>,
    /// O último passo da rolagem com o arraste perto da borda.
    edge: Option<Instant>,
    guest: Option<Guest>,
    gap: Option<Transition>,
    received: Option<Received>,
    /// A aba recebida levou o foco que a outra faixa perdeu.
    refocus: Option<SharedString>,
    /// O [`Dnd`] do último quadro.
    dnd: Option<Dnd>,
    /// Cada aba nele, na ordem delas, e a faixa.
    ids: Vec<DndId>,
    nodes: HashMap<SharedString, Rc<Node>>,
    zone: Option<Rc<Node>>,
    /// A aba arrastada está na faixa: o cartão não aparece.
    inside: Rc<Cell<bool>>,
}

impl FolderState {
    fn position(&self) -> f32 {
        -f32::from(self.scroll.offset().x)
    }

    /// Os índices das abas que não estavam no último quadro. Parada, a lista não
    /// é percorrida para cada aba.
    fn arrived(&self, keys: &[SharedString]) -> Vec<usize> {
        if self.laid == keys {
            return Vec::new();
        }
        let laid: HashSet<&SharedString> = self.laid.iter().collect();
        let new = |ix: &usize| !laid.contains(&keys[*ix]);
        (0..keys.len()).filter(new).collect()
    }

    /// Uma aba nova pode ter sido medida depois da conta deste quadro: soltar
    /// antes do próximo usa a medida.
    fn catch_up(&mut self) {
        let geometry = self.geometry.borrow();
        if self.slots.len() != self.laid.len() && geometry.keys == self.laid {
            self.slots = geometry.content.clone();
        }
    }

    /// A faixa saiu do [`Dnd`]: ele não a acha mais, nem às abas dela.
    fn leave_dnd(&mut self) {
        let Some(dnd) = self.dnd.take() else { return };
        self.lose_source(&dnd, &[]);
        self.ids.clear();
        self.nodes.clear();
        (self.zone, self.guest, self.received) = (None, None, None);
        self.drag.take_if(|drag| drag.by_dnd);
    }

    /// A aba arrastada saiu da lista: não há mais o que soltar.
    fn lose_source(&self, dnd: &Dnd, ids: &[DndId]) {
        if let Some(source) = dnd.source()
            && self.ids.contains(&source.id)
            && !ids.contains(&source.id)
        {
            dnd.lose();
        }
    }

    /// O arraste sem o [`Dnd`] acaba se a faixa deixou de reordenar ou se a aba
    /// foi desabilitada: sem isto, o Esc continuaria preso nele.
    fn check_drag(&mut self, keys: &[SharedString], disabled: &[bool], listens: bool) {
        let Some(drag) = self.drag.as_ref().filter(|drag| !drag.by_dnd) else {
            return;
        };
        let ix = keys.iter().position(|key| *key == drag.key);
        if !listens || ix.is_some_and(|ix| disabled[ix]) {
            self.drop_tab(None);
        }
    }

    /// A largura das abas e o caminho de cada uma até o lugar novo: ao fechar ou
    /// mudar a ordem, ela parte de onde aparecia no último quadro. `None` até o
    /// primeiro layout. Uma aba nova já aparece pronta, com as outras no lugar:
    /// quem a abriu vai usá-la, e não espera uma animação. Quando é a janela que
    /// muda de tamanho, tudo também acompanha na hora.
    fn lay_out(
        &mut self,
        keys: &[SharedString],
        limits: &Limits,
        now: Instant,
        reduce: bool,
        pixel: f32,
        window: &mut Window,
    ) -> Option<Strip> {
        let whole = self.whole.get()?;
        let room = (f32::from(whole.size.width) - limits.add).max(1.);
        let n = keys.len() as f32;
        let new = self.arrived(keys).into_iter().map(|ix| keys[ix].clone());
        let new: Vec<SharedString> = new.collect();
        let opened = !new.is_empty();
        if opened {
            self.fresh = Some((new, now));
        }
        let reduce = reduce || opened;
        if self.laid != keys {
            let inside = !self.pointer_out.get() && whole.contains(&window.mouse_position());
            let slack = self.freeze(keys, limits, room, inside);
            self.slack = Some(Transition::at(slack, MOVE, Duration::ZERO, glide));
            self.part(keys, now, reduce);
        }
        if (room - self.room).abs() > pixel {
            self.frozen = None;
        }
        self.ghosts
            .retain(|ghost| now.saturating_duration_since(ghost.start) < MOVE);
        let target = match self.frozen {
            Some(width) => width,
            None => (room / n.max(1.)).min(limits.max).max(limits.min),
        };
        let resized = (room - self.room).abs() > pixel;
        self.room = room;
        let toward = |value: &mut Option<Transition>, target: f32| {
            let value =
                value.get_or_insert_with(|| Transition::at(target, MOVE, Duration::ZERO, glide));
            value.set_motion(target, now, reduce || resized);
            (value.value(now), value.running(now))
        };
        let (width, widening) = toward(&mut self.width, target);
        let (slack, closing) = match (&self.frozen, &self.slack) {
            (Some(_), Some(slack)) => (slack.value(now), false),
            _ => toward(&mut self.slack, 0.),
        };
        let (end, ending) = toward(&mut self.end, (n * target + slack).min(room));

        // Com menos abas, a rolagem pode acabar antes.
        let position = self.position();
        let last = (n * width + slack - room).max(0.);
        if position > last {
            self.slide = None;
            self.write(last);
        }
        let position = position.min(last);
        self.slots = (0..keys.len())
            .map(|ix| (ix as f32 * width, (ix + 1) as f32 * width))
            .collect();
        self.glide_from_before(keys, position, now, reduce, pixel);
        let sliding = self.drag.as_ref().is_none_or(|drag| !drag.started)
            && self.shifts.values().any(|shift| shift.running(now));
        let moving = widening || ending || closing || sliding || !self.ghosts.is_empty();
        if moving {
            window.request_animation_frame();
        }
        Some(Strip {
            width,
            end,
            slack,
            max: (n * width - room).max(0.),
            overflow: n * target > room + pixel || slack > pixel,
            moving,
            view: room,
        })
    }

    /// Se a lista mudou, cada aba parte de onde aparecia para o lugar novo.
    fn glide_from_before(
        &mut self,
        keys: &[SharedString],
        position: f32,
        now: Instant,
        reduce: bool,
        pixel: f32,
    ) {
        if self.laid == keys {
            return;
        }
        // A ordem nova chegou com a aba solta já a caminho: ela segue de onde
        // está.
        if let Some(settle) = &mut self.settle
            && settle.drawn
            && let Some(left) = self.placed.get(&settle.key)
        {
            settle.left = left + position;
            settle.start = now;
        }
        let settling = self.settle.as_ref().map(|settle| settle.key.clone());
        for (ix, key) in keys.iter().enumerate() {
            let Some(before) = self.placed.get(key) else {
                continue;
            };
            let from = (self.slots.get(ix)).map_or(0., |(slot, _)| before - (slot - position));
            if settling.as_ref() == Some(key) || from.abs() <= pixel || reduce {
                self.shifts.remove(key);
                continue;
            }
            let mut shift = Transition::at(from, MOVE, Duration::ZERO, glide);
            shift.set(0., now);
            self.shifts.insert(key.clone(), shift);
        }
        self.laid = keys.to_vec();
    }

    /// O [`Self::lay_out`] das abas que têm a largura do nome: os lugares delas e
    /// o caminho até eles. `natural` dá a largura de uma aba ainda sem medida.
    /// Devolve se alguma está a caminho.
    fn lay_out_folder(
        &mut self,
        keys: &[SharedString],
        natural: impl Fn(usize) -> Option<f32>,
        now: Instant,
        reduce: bool,
        pixel: f32,
        window: &mut Window,
    ) -> bool {
        let known = {
            let geometry = self.geometry.borrow();
            if geometry.keys == keys {
                Some(geometry.content.clone())
            } else {
                let measured = |key: &SharedString| {
                    let at = geometry.keys.iter().position(|k| k == key)?;
                    let (from, to) = geometry.content.get(at)?;
                    Some(to - from)
                };
                let mut end = 0.;
                keys.iter()
                    .enumerate()
                    .map(|(ix, key)| {
                        let from = end;
                        end += measured(key).or_else(|| natural(ix))?;
                        Some((from, end))
                    })
                    .collect()
            }
        };
        self.slots = known.unwrap_or_default();
        self.received
            .take_if(|received| now.saturating_duration_since(received.at) >= FRESH);
        if self.laid != keys {
            let new = self.arrived(keys);
            let landed = self.received.as_ref().and_then(|received| {
                let same = |ix: &&usize| Some(&keys[**ix]) == received.value.as_ref();
                // Com outro valor, ou vinda de outra peça, só a que o app pôs ao
                // receber: uma que chegue depois não tem a ver com o arraste.
                let first = new.first().filter(|_| !received.drawn);
                new.iter().find(same).or(first).copied()
            });
            // Uma aba nova já aparece pronta; a que foi solta aqui vem do ponteiro,
            // e o espaço dela já estava aberto.
            let opened = !new.is_empty() && landed.is_none();
            let received = landed.and_then(|ix| Some((ix, self.received.take()?)));
            if let Some((ix, received)) = received {
                let key = keys[ix].clone();
                self.gap = None;
                self.refocus = received.focus.then(|| key.clone());
                self.settle = Some(Settle {
                    key,
                    left: received.left,
                    start: now,
                    drawn: false,
                });
            }
            let position = self.position();
            self.glide_from_before(keys, position, now, reduce || opened, pixel);
        }
        if let Some(received) = &mut self.received {
            received.drawn = true;
        }
        let held = self.guest.is_some() || self.drag.as_ref().is_some_and(|drag| drag.started);
        let moving = !held
            && (self.settle.is_some()
                || self.gap.as_ref().is_some_and(|gap| gap.running(now))
                || self.shifts.values().any(|shift| shift.running(now)));
        if moving {
            window.request_animation_frame();
        }
        moving
    }

    /// O que o [`Dnd`] está arrastando: uma aba daqui, ou algo de fora sobre a
    /// faixa.
    fn follow_dnd(&mut self, dnd: &Dnd, zone: &DndId, keys: &[SharedString], now: Instant) {
        let event = dnd.motion();
        let here = |event: &DndEvent| event.target.as_ref().is_some_and(|t| t.id == *zone);
        let own = |event: &DndEvent| self.ids.iter().position(|id| *id == event.source.id);
        self.guest = None;
        if let Some(event) = &event
            && let Some(ix) = own(event)
        {
            let before = self.drag.take().filter(|drag| drag.key == keys[ix]);
            if before.is_none() {
                self.settle = None;
                self.hovered = None;
            }
            self.inside.set(here(event));
            self.drag = Some(Drag {
                out: !here(event),
                left: before.map_or(0., |drag| drag.left),
                ..Self::dnd_drag(event, dnd.grab(), keys[ix].clone(), ix)
            });
            return;
        }
        if let Some(event) = event.filter(here) {
            self.guest = Some(Guest::new(&event, &self.slots));
            self.hovered = None;
        }
        // Acabou sem soltar na faixa: a que estava nela volta ao lugar. A de fora
        // volta no cartão.
        if let Some(drag) = self.drag.take_if(|drag| drag.by_dnd)
            && !drag.out
        {
            self.settle = Some(Settle {
                key: drag.key,
                left: drag.left,
                start: now,
                drawn: false,
            });
        }
    }

    /// `grab`: do canto da aba a onde o ponteiro a pegou. O ponteiro que conta é
    /// o que os modificadores deixam andar.
    fn dnd_drag(event: &DndEvent, grab: Point<Pixels>, key: SharedString, ix: usize) -> Drag {
        let x = f32::from(event.shape.left() + grab.x);
        Drag {
            key,
            grab: grab.x.into(),
            start: x,
            pointer: x,
            started: true,
            width: 0.,
            from: ix,
            to: ix,
            left: 0.,
            by_dnd: true,
            out: false,
        }
    }

    /// Soltaram na faixa. O último movimento pode não ter chegado a um quadro.
    /// `focus`: algo na janela tinha o foco do teclado.
    fn land(&mut self, event: &DndEvent, grab: Point<Pixels>, focus: bool) -> Landing {
        self.catch_up();
        let view_left = f32::from(self.scroll.bounds().left());
        let position = self.position();
        let now = crate::clock::instant();
        let own = self.ids.iter().position(|id| *id == event.source.id);
        let Some(ix) = own else {
            let guest = Guest::new(event, &self.slots);
            self.guest = None;
            let tab = event.source.data::<DraggedTab>();
            self.received = Some(Received {
                value: tab.map(|tab| tab.value.clone()),
                left: guest.left - view_left + position,
                at: now,
                drawn: false,
                focus: focus && event.source.strip,
            });
            return Landing::Received(guest.index(&self.slots, view_left, position));
        };
        self.drag = None;
        self.inside.set(true);
        if ix >= self.slots.len() {
            return Landing::Still;
        }
        let mut drag = Self::dnd_drag(event, grab, self.laid[ix].clone(), ix);
        drag.track(view_left, position, &self.slots, ix);
        self.settle = Some(Settle {
            key: drag.key,
            left: drag.left,
            start: now,
            drawn: false,
        });
        if drag.to == ix {
            Landing::Still
        } else {
            Landing::Moved(ix, drag.to)
        }
    }

    /// A lista mudou. Se foi o fechar com o mouse que tirou a aba, e o ponteiro
    /// ainda está na faixa, a largura fica congelada e outro fechar vai para
    /// baixo dele: o da aba seguinte, que toma o lugar, ou o da anterior, se era
    /// a última. Devolve o vazio que sobra no fim.
    fn freeze(&mut self, keys: &[SharedString], limits: &Limits, room: f32, inside: bool) -> f32 {
        let gone = self.closing.take_if(|closing| !keys.contains(&closing.key));
        let added = keys.iter().any(|key| !self.laid.contains(key));
        if keys.len() == self.laid.len() && !added {
            // Só a ordem.
            return self
                .slack
                .as_ref()
                .filter(|_| self.frozen.is_some())
                .map_or(0., |slack| slack.value(crate::clock::instant()));
        }
        self.frozen = None;
        let Some(closing) = gone.filter(|_| inside && !added && !keys.is_empty()) else {
            return 0.;
        };
        let count = keys.len() as f32;
        let width = closing.width;
        let position = self.position();
        let position = if !closing.last {
            position
        } else if position >= width {
            position - width
        } else {
            // Não há o que rolar de volta: as outras crescem até a nova última
            // acabar onde a fechada acabava.
            let right = width * (count + 1.) - position;
            self.write(0.);
            self.frozen = Some((right / count).max(width).min(limits.max));
            return 0.;
        };
        self.slide = None;
        self.write(position);
        self.frozen = Some(width);
        if position > 0. {
            (position + room - count * width).max(0.)
        } else {
            0.
        }
    }

    /// As abas que saíram ficam no lugar, sumindo.
    fn part(&mut self, keys: &[SharedString], now: Instant, reduce: bool) {
        if self.laid.is_empty() || reduce {
            self.ghosts.clear();
            return;
        }
        let width = self.width.as_ref().map_or(0., |width| width.value(now));
        let order: Rc<[SharedString]> = self.laid.clone().into();
        for (ix, key) in order.iter().enumerate() {
            if keys.contains(key) {
                continue;
            }
            if let (Some(left), Some(face)) = (self.placed.get(key), self.faces.get(key)) {
                self.ghosts.push(Ghost {
                    face: face.clone(),
                    order: order.clone(),
                    ix,
                    left: *left,
                    width,
                    start: now,
                });
            }
        }
    }

    /// Um clique seguido no mesmo ponto, com as abas ainda a caminho: a aba cujo
    /// fechar vai parar em `at`.
    fn next_close(&self, at: Point<Pixels>, bar: f32) -> Option<usize> {
        let width = self.frozen?;
        let near = |d: Pixels| d.abs() <= px(CLOSE / 2.);
        let still = at - self.closed_at;
        let view = self.scroll.bounds();
        let y = at.y - view.top() - px(bar / 2.);
        if !near(still.x) || !near(still.y) || !near(y) {
            return None;
        }
        let x = f32::from(at.x - view.left()) + self.position();
        let ix = (x / width).floor() as usize;
        let center = (ix + 1) as f32 * width - INSET * 2. - CLOSE / 2.;
        (ix < self.laid.len() && near(px(x - center))).then_some(ix)
    }

    /// Com o arraste em `x` (da faixa), perto de uma borda ela rola, mais depressa
    /// quanto mais perto. Devolve onde ela fica.
    fn scroll_at_edge(&mut self, x: f32, now: Instant, window: &mut Window) -> f32 {
        let (view, max) = {
            let geometry = self.geometry.borrow();
            // O layout arredonda cada peça para a tela, e a rolagem para antes do
            // fim da conta: sem o limite dela, a faixa pediria quadros sem parar.
            let max = geometry.max.min(self.scroll.max_offset().x.into());
            (geometry.width, max.max(self.position()))
        };
        let zone = 48_f32.min(view / 4.);
        let depth = if x < zone {
            -((zone - x) / zone).min(1.)
        } else if x > view - zone {
            ((x - view + zone) / zone).min(1.)
        } else {
            0.
        };
        let position = self.position();
        let elapsed = self
            .edge
            .map_or(0., |at| now.saturating_duration_since(at).as_secs_f32());
        let to = (position + depth * DRAG_SCROLL * elapsed.min(0.05)).clamp(0., max);
        let more = if depth < 0. {
            position > 0.1
        } else {
            position < max - 0.1
        };
        self.edge = (depth != 0. && more).then_some(now);
        if self.edge.is_some() {
            self.write(to);
            window.request_animation_frame();
        }
        to
    }

    /// Um quadro do arraste: a aba segue o ponteiro, as outras abrem espaço e a
    /// faixa rola perto das bordas. `movable`: a ordem pode mudar. `flying`: a
    /// aba que ainda volta no cartão.
    fn drag_frame(
        &mut self,
        keys: &[SharedString],
        movable: bool,
        flying: Option<usize>,
        now: Instant,
        reduce: bool,
        window: &mut Window,
    ) -> Moved {
        let mut moved = Moved::default();
        let index = |key: &SharedString| keys.iter().position(|k| k == key);
        let view_left = f32::from(self.scroll.bounds().left());
        let mut opened = 0.;
        if let Some(mut drag) = self.drag.take() {
            // A aba arrastada saiu da lista: o gesto acaba.
            let Some(ix) = index(&drag.key) else {
                self.escape = None;
                self.returning(keys, &mut moved, now, reduce, window);
                return moved;
            };
            if let Some((from, to)) = self.slots.get(ix).copied().filter(|_| drag.started) {
                moved.absent = Some(ix);
                drag.from = ix;
                if drag.out {
                    // As seguintes tomam o lugar dela.
                    self.edge = None;
                    (drag.width, drag.to) = (to - from, ix);
                    let width = drag.width;
                    let target = |other| if other > ix { -width } else { 0. };
                    self.make_room(keys, target, &mut moved, now, reduce, window);
                } else {
                    // Só a aba que segue o ponteiro rola a faixa.
                    let position = self.scroll_at_edge(drag.pointer - view_left, now, window);
                    drag.track(view_left, position, &self.slots, ix);
                    if !movable {
                        drag.to = ix;
                    }
                    moved.lifted = Some((ix, drag.left - position, drag.width));
                    let (to, width) = (drag.to, drag.width);
                    let target = |other| {
                        if (ix + 1..=to).contains(&other) {
                            -width
                        } else if (to..ix).contains(&other) {
                            width
                        } else {
                            0.
                        }
                    };
                    self.make_room(keys, target, &mut moved, now, reduce, window);
                }
            }
            self.drag = Some(drag);
        } else if let Some(guest) = self.guest.clone() {
            let position = if guest.keyboard {
                self.position()
            } else {
                self.scroll_at_edge(guest.pointer - view_left, now, window)
            };
            let at = guest.index(&self.slots, view_left, position);
            opened = guest.width;
            let target = |other| if other >= at { guest.width } else { 0. };
            self.make_room(keys, target, &mut moved, now, reduce, window);
        } else {
            self.edge = None;
            if let Some(settle) = &mut self.settle {
                settle.drawn = true;
                let settle = settle.clone();
                let t =
                    now.saturating_duration_since(settle.start).as_secs_f32() / MOVE.as_secs_f32();
                let slot = index(&settle.key)
                    .filter(|_| t < 1. && !reduce)
                    .and_then(|ix| Some((ix, *self.slots.get(ix)?)));
                match slot {
                    Some((ix, (from, to))) => {
                        let left = settle.left + (from - settle.left) * glide(t);
                        moved.absent = Some(ix);
                        moved.lifted = Some((ix, left - self.position(), to - from));
                        window.request_animation_frame();
                    }
                    None => self.settle = None,
                }
            } else {
                moved.absent = flying;
            }
        }
        if moved.shifts.is_empty() {
            self.returning(keys, &mut moved, now, reduce, window);
        }
        if opened > 0. || self.gap.is_some() {
            let gap = self
                .gap
                .get_or_insert_with(|| Transition::at(0., MOVE, Duration::ZERO, glide));
            gap.set_motion(opened, now, reduce);
            moved.gap = gap.value(now);
            if gap.running(now) {
                window.request_animation_frame();
            } else if opened == 0. {
                self.gap = None;
            }
        }
        moved
    }

    /// As outras abas vão para `target`, quanto cada uma sai do lugar.
    fn make_room(
        &mut self,
        keys: &[SharedString],
        target: impl Fn(usize) -> f32,
        moved: &mut Moved,
        now: Instant,
        reduce: bool,
        window: &mut Window,
    ) {
        for (ix, key) in keys.iter().enumerate() {
            let shift = self
                .shifts
                .entry(key.clone())
                .or_insert_with(|| Transition::at(0., MOVE, Duration::ZERO, glide));
            shift.set_motion(target(ix), now, reduce);
            if shift.running(now) {
                window.request_animation_frame();
            }
            moved.shifts.push(shift.value(now));
        }
    }

    /// Sem arraste, cada aba volta ao lugar dela.
    fn returning(
        &mut self,
        keys: &[SharedString],
        moved: &mut Moved,
        now: Instant,
        reduce: bool,
        window: &mut Window,
    ) {
        let shifts = keys.iter().map(|key| {
            self.shifts.get_mut(key).map_or(0., |shift| {
                shift.set_motion(0., now, reduce);
                if shift.running(now) {
                    window.request_animation_frame();
                }
                shift.value(now)
            })
        });
        moved.shifts = shifts.collect();
    }

    /// O ponteiro andou com a aba apertada: depois de [`DRAG_START`], ela sai do
    /// lugar.
    fn drag_to(&mut self, x: Pixels) -> bool {
        let width = {
            let geometry = self.geometry.borrow();
            geometry.content.first().map_or(0., |(from, to)| to - from)
        };
        let Some(drag) = &mut self.drag else {
            return false;
        };
        drag.pointer = x.into();
        if !drag.started && (drag.pointer - drag.start).abs() >= DRAG_START && width > 0. {
            drag.started = true;
            drag.width = width;
            self.hovered = None;
        }
        drag.started
    }

    /// Solta a aba em `x`, ou desiste; devolve de onde para onde ela foi.
    fn drop_tab(&mut self, x: Option<Pixels>) -> Option<(usize, usize)> {
        self.escape = None;
        self.catch_up();
        // O último movimento pode não ter chegado a um quadro.
        if let Some(x) = x {
            self.drag_to(x);
        }
        let mut drag = self.drag.take().filter(|drag| drag.started)?;
        let from = self.laid.iter().position(|key| *key == drag.key)?;
        if from >= self.slots.len() {
            return None;
        }
        let view_left = f32::from(self.scroll.bounds().left());
        drag.track(view_left, self.position(), &self.slots, from);
        self.settle = Some(Settle {
            key: drag.key,
            left: drag.left,
            start: crate::clock::instant(),
            drawn: false,
        });
        (x.is_some() && from != drag.to).then_some((from, drag.to))
    }

    /// `pixel`: metade de um pixel da tela, o menor movimento que conta.
    fn slide_to(&mut self, to: f32, animate: bool, pixel: f32, now: Instant) {
        let to = to.clamp(0., self.geometry.borrow().max);
        let from = self.position();
        // Já a caminho: recomeçar só a atrasaria.
        if animate && self.slide.is_some_and(|s| (s.to - to).abs() < pixel) {
            return;
        }
        self.slide = None;
        if (to - from).abs() < pixel {
            return;
        }
        if animate {
            self.slide = Some(Slide {
                from,
                to,
                start: now,
            });
        } else {
            self.write(to);
        }
    }

    fn write(&self, position: f32) {
        let y = self.scroll.offset().y;
        self.scroll.set_offset(point(px(-position), y));
    }

    /// Anda com a animação; devolve se ela continua.
    fn advance(&mut self, now: Instant) -> bool {
        let Some(slide) = self.slide else {
            return false;
        };
        let t = now.saturating_duration_since(slide.start).as_secs_f32() / SLIDE.as_secs_f32();
        let next = slide.from + (slide.to - slide.from) * cubic_bezier(0.4, 0., 0., 1., t);
        self.write(next);
        if t >= 1. {
            self.slide = None;
        }
        t < 1.
    }

    /// Um clique na seta: a largura visível menos os dois desbotados, a partir
    /// de onde o clique anterior vai parar.
    fn page(&mut self, side: usize, fade: f32, animate: bool, pixel: f32, now: Instant) {
        let width = self.geometry.borrow().width;
        let step = (width - fade * 2.).max(width / 4.);
        let base = self.slide.map_or(self.position(), |slide| slide.to);
        let to = if side == 0 { base - step } else { base + step };
        self.slide_to(to, animate, pixel, now);
    }
}

/// Onde a rolagem para com a aba `(start, end)` fora do desbotado; `None` se
/// ela já está.
fn reveal_position(
    (start, end): (f32, f32),
    position: f32,
    width: f32,
    max: f32,
    fade: f32,
    pixel: f32,
) -> Option<f32> {
    // Numa faixa estreita, o desbotado não pode tomar o lugar todo.
    let fade = fade.min((width - (end - start)).max(0.) / 2.);
    let to = if end - start >= width || start - position < fade {
        start - fade
    } else if end - position > width - fade {
        end - width + fade
    } else {
        return None;
    };
    let to = to.clamp(0., max);
    ((to - position).abs() >= pixel).then_some(to)
}

/// A opacidade do fundo por cima das abas a `x` px da borda, com um desbotado
/// de `length` dos quais `solid` cobrem tudo.
fn fade_alpha(x: f32, length: f32, solid: f32) -> f32 {
    if x <= solid {
        1.
    } else {
        (1. - (x - solid) / (length - solid).max(0.01)).clamp(0., 1.)
    }
}

/// Um lado da aba ativa.
#[derive(Clone, Copy, PartialEq)]
enum Joint {
    /// Encostado na borda da faixa (ou a menos de [`MIN_GAP`]), ou cortado por ela.
    Edge,
    /// Cortado pela parte que rola, longe da borda: ali começa o lugar do começo ou
    /// do fim da faixa.
    Cut,
    /// Um pé, com o raio dele.
    Foot(Pixels),
}

/// A aba ativa dentro da faixa.
#[derive(Clone, Copy)]
struct TabShape {
    left: Pixels,
    right: Pixels,
    /// Esquerda e direita.
    joints: [Joint; 2],
}

impl TabShape {
    /// Os cantos de cima do painel ao lado da aba.
    fn panel_corners(&self, radius: Pixels) -> [Pixels; 2] {
        self.joints.map(|joint| match joint {
            // A aba os cobre.
            Joint::Edge | Joint::Cut => radius,
            Joint::Foot(foot) => foot,
        })
    }
}

/// Quantos pixels da tela o GPUI dá a uma linha de `width` px: arredonda, com a
/// metade para baixo, e nunca menos de um (o `snap_stroke` dele). A 150%, uma
/// linha de 1 px tem 1 pixel, não 2.
fn device_stroke(width: f32, scale: f32) -> f32 {
    (width * scale - 0.5).ceil().max(1.)
}

/// O desenho da faixa e do painel, na grade de pixels da tela.
#[derive(Clone, Copy)]
struct Folder {
    bounds: Bounds<Pixels>,
    /// A parte que rola: antes e depois dela ficam o começo e o fim da faixa, e na de
    /// páginas o "+".
    view: (Pixels, Pixels),
    /// De que lado ainda há abas para rolar, com um lugar ali.
    more: [bool; 2],
    /// Só a faixa, sem painel.
    page: bool,
    /// Os lados sem linha e sem canto redondo.
    flat: Edges<bool>,
    bar: Pixels,
    radius: Pixels,
    colors: FolderColors,
    scale: f32,
}

impl Folder {
    /// Tudo em pixels inteiros da tela: a aba, os pés e o painel são caixas
    /// separadas, e meio pixel entre duas vira um degrau na curva.
    fn new(
        bounds: Bounds<Pixels>,
        bar: f32,
        colors: FolderColors,
        scale: f32,
        page: Option<Bounds<Pixels>>,
        flat: Edges<bool>,
    ) -> Self {
        let whole = |x: Pixels| px((f32::from(x) * scale).round() / scale);
        let view = page.unwrap_or(bounds);
        Self {
            view: (whole(view.left()), whole(view.right())),
            page: page.is_some(),
            more: [false; 2],
            flat,
            bounds: Bounds::from_corners(
                point(whole(bounds.left()), whole(bounds.top())),
                point(whole(bounds.right()), whole(bounds.bottom())),
            ),
            bar: whole(px(bar)),
            radius: whole(px(RADIUS)),
            colors,
            scale,
        }
    }

    /// Com um lugar no começo ou no fim: `view` é a parte que rola.
    fn slotted(mut self, view: Bounds<Pixels>, more: [bool; 2]) -> Self {
        self.view = (self.snap(view.left()), self.snap(view.right()));
        self.more = more;
        self
    }

    /// Os cantos da peça toda: retos onde um dos dois lados encosta.
    fn corners(&self, corners: Corners<Pixels>) -> Corners<Pixels> {
        let flat = self.flat;
        let cut = |radius: Pixels, flat: bool| if flat { px(0.) } else { radius };
        Corners {
            top_left: cut(corners.top_left, flat.top || flat.left),
            top_right: cut(corners.top_right, flat.top || flat.right),
            bottom_left: cut(corners.bottom_left, flat.bottom || flat.left),
            bottom_right: cut(corners.bottom_right, flat.bottom || flat.right),
        }
    }

    /// A linha de cada lado: a do que encosta é da vizinha.
    fn borders(&self, width: Pixels) -> Edges<Pixels> {
        let line = |flat: bool| if flat { px(0.) } else { width };
        Edges {
            top: line(self.flat.top),
            right: line(self.flat.right),
            bottom: line(self.flat.bottom),
            left: line(self.flat.left),
        }
    }

    fn snap(&self, x: Pixels) -> Pixels {
        px((f32::from(x) * self.scale).round() / self.scale)
    }

    /// Uma linha de `width` px na espessura em que o GPUI a pinta.
    fn stroke(&self, width: f32) -> Pixels {
        px(device_stroke(width, self.scale) / self.scale)
    }

    /// Pinta só dentro de `bounds`. O GPUI alarga o recorte até o pixel
    /// inteiro: a folga impede que um erro de conta vire um pixel a mais.
    fn masked(&self, bounds: Bounds<Pixels>, window: &mut Window, paint: impl FnOnce(&mut Window)) {
        let slack = px(0.05 / self.scale);
        let bounds = Bounds::from_corners(
            bounds.origin + point(slack, slack),
            bounds.bottom_right() - point(slack, slack),
        );
        window.with_content_mask(Some(ContentMask { bounds }), paint);
    }

    /// Onde ficam os lados, os pés e os cantos de uma aba de `left` a
    /// `right`; `None` se ela está fora da faixa.
    fn shape(&self, left: Pixels, right: Pixels) -> Option<TabShape> {
        let b = self.bounds;
        let (from, to) = self.view;
        if right <= from || left >= to {
            return None;
        }
        // Cortada pela parte que rola; a borda da direita só conta depois do "+".
        let cut = [
            left < from - px(0.5) || self.more[0],
            right > to + px(0.5) || self.more[1],
        ];
        let start = if cut[0] || self.page { from } else { b.left() };
        let end = if cut[1] { to } else { b.right() };
        // Longe da borda, o corte não tem a linha nem o canto dela.
        let inner = [
            start > b.left() && !self.page,
            end < b.right() && !self.page,
        ];
        let b = Bounds::from_corners(point(start, b.top()), point(end, b.bottom()));
        let (left, right) = (self.snap(left), self.snap(right));
        let joint = |gap: Pixels, flat: bool, inner: bool| {
            if gap < px(MIN_GAP) {
                if inner { Joint::Cut } else { Joint::Edge }
            } else if flat {
                Joint::Foot(self.radius.min(gap))
            } else {
                // Perto da borda, o pé e o canto do painel dividem a folga: um
                // por cima do outro, a curva acabava cortada.
                let half = f32::from(gap) / 2. * self.scale;
                Joint::Foot(self.radius.min(px(half.floor() / self.scale)))
            }
        };
        let joints = [
            joint(left - b.left(), self.flat.left, inner[0]),
            joint(b.right() - right, self.flat.right, inner[1]),
        ];
        Some(TabShape {
            left: match joints[0] {
                Joint::Foot(_) => left,
                _ => b.left(),
            },
            right: match joints[1] {
                Joint::Foot(_) => right,
                _ => b.right(),
            },
            joints,
        })
    }

    /// A faixa, que passa por trás dos cantos de cima do painel. Com `alpha`,
    /// por cima das abas já pintadas: o mesmo resultado de uma máscara nelas.
    fn paint_bar(&self, alpha: f32, window: &mut Window) {
        let b = self.bounds;
        let r = self.radius;
        let color = |color: Hsla| with_alpha(color, alpha);
        if self.page {
            let line = self.stroke(1.);
            window.paint_quad(quad(
                Bounds::new(b.origin, size(b.size.width, self.bar + line)),
                px(0.),
                color(self.colors.bar),
                Edges {
                    bottom: line,
                    ..self.borders(line)
                },
                color(self.colors.border),
                BorderStyle::default(),
            ));
            return;
        }
        window.paint_quad(quad(
            Bounds::new(b.origin, size(b.size.width, self.bar + r)),
            self.corners(Corners {
                top_left: r,
                top_right: r,
                ..Default::default()
            }),
            color(self.colors.bar),
            self.borders(px(1.)),
            color(self.colors.border),
            BorderStyle::default(),
        ));
    }

    fn paint_panel(&self, alpha: f32, window: &mut Window) {
        self.paint_panel_with([self.radius; 2], alpha, window);
    }

    /// `top`: os cantos de cima, à esquerda e à direita.
    fn paint_panel_with(&self, top: [Pixels; 2], alpha: f32, window: &mut Window) {
        let b = self.bounds;
        let color = |color: Hsla| with_alpha(color, alpha);
        window.paint_quad(quad(
            Bounds::from_corners(point(b.left(), b.top() + self.bar), b.bottom_right()),
            Corners {
                // Estes ficam embaixo da faixa: só o lado os encosta.
                top_left: if self.flat.left { px(0.) } else { top[0] },
                top_right: if self.flat.right { px(0.) } else { top[1] },
                ..self.corners(Corners::all(self.radius))
            },
            color(self.colors.panel),
            // A de cima separa o painel da faixa.
            Edges {
                top: px(1.),
                ..self.borders(px(1.))
            },
            color(self.colors.border),
            BorderStyle::default(),
        ));
    }

    /// A aba ativa, colada no painel: sem a borda de baixo e com os dois pés
    /// curvos. Encostada na borda da faixa, segue reta para dentro do painel.
    /// Com `ring`, só o contorno do foco.
    fn paint_tab(&self, shape: TabShape, ring: Option<Hsla>, window: &mut Window) {
        let b = self.bounds;
        let r = self.radius;
        let zero = px(0.);
        let line = self.stroke(1.);
        let TabShape {
            left,
            right,
            joints,
        } = shape;
        let [at_left, at_right] = joints.map(|joint| !matches!(joint, Joint::Foot(_)));
        // O corte não tem linha nem canto, como o lado encostado.
        let straight = [
            self.flat.left || joints[0] == Joint::Cut,
            self.flat.right || joints[1] == Joint::Cut,
        ];
        // Até o fim da borda de cima do painel, que a aba cobre.
        let join = b.top() + self.bar + line;
        let clear = with_alpha(self.colors.panel, 0.);
        let (fill, stroke, width) = match ring {
            Some(ring) => (clear, ring, self.stroke(2.)),
            // A borda translúcida já sobre o painel: sobre a faixa, a curva dos
            // pés sairia mais apagada que os lados.
            None => (
                self.colors.panel,
                over(self.colors.border, self.colors.panel),
                line,
            ),
        };
        let masked = |window: &mut Window, bounds: Bounds<Pixels>, paint: &dyn Fn(&mut Window)| {
            self.masked(bounds, window, |window| paint(window));
        };

        let tab_width = right - left;
        let page = self.page;
        let cut = |clipped: bool, flat: bool| {
            if clipped && (flat || self.flat.top) {
                zero
            } else if clipped {
                r.min((tab_width - r).max(zero))
            } else {
                r.min(tab_width / 2.)
            }
        };
        let body = quad(
            Bounds::from_corners(point(left, b.top()), point(right, join)),
            Corners {
                top_left: cut(at_left, straight[0]),
                top_right: cut(at_right, straight[1]),
                ..Default::default()
            },
            fill,
            // O lado encostado é da vizinha, que já tem a linha dela.
            Edges {
                top: if self.flat.top && ring.is_none() {
                    zero
                } else {
                    width
                },
                left: if straight[0] && at_left && ring.is_none() {
                    zero
                } else {
                    width
                },
                right: if straight[1] && at_right && ring.is_none() {
                    zero
                } else {
                    width
                },
                bottom: zero,
            },
            stroke,
            BorderStyle::default(),
        );
        if ring.is_some() {
            // O contorno para onde os pés começam.
            let foot = |joint: Joint| match joint {
                Joint::Edge | Joint::Cut => join,
                Joint::Foot(r) => join - r,
            };
            let middle = left + tab_width / 2.;
            for (from, to, bottom) in [
                (left, middle, foot(joints[0])),
                (middle, right, foot(joints[1])),
            ] {
                masked(
                    window,
                    Bounds::from_corners(point(from, b.top()), point(to, bottom)),
                    &|window| window.paint_quad(body.clone()),
                );
            }
        } else {
            window.paint_quad(body);
        }

        for (joint, is_left) in joints.into_iter().zip([true, false]) {
            let Joint::Foot(r) = joint else {
                // O canto do painel fica debaixo da aba.
                if ring.is_none() && !page && joint == Joint::Edge {
                    let flat = if is_left {
                        self.flat.left
                    } else {
                        self.flat.right
                    };
                    let width = if flat { zero } else { width };
                    let x = if is_left { left } else { right - r };
                    window.paint_quad(quad(
                        Bounds::from_corners(point(x, join - line), point(x + r, join + r)),
                        zero,
                        fill,
                        Edges {
                            left: if is_left { width } else { zero },
                            right: if is_left { zero } else { width },
                            ..Default::default()
                        },
                        stroke,
                        BorderStyle::default(),
                    ));
                }
                continue;
            };
            if r < width {
                continue;
            }
            // O pé: um quadrado da cor do painel e, por cima, o canto redondo
            // da faixa, com a borda dela.
            let (from, to) = if is_left {
                (left + width - r, left + width)
            } else {
                (right - width, right - width + r)
            };
            let square = Bounds::from_corners(point(from, join - r), point(to, join));
            let far = r * 3.;
            let curve = quad(
                Bounds::from_corners(
                    point(if is_left { from - far } else { from }, square.top() - far),
                    point(if is_left { to } else { to + far }, join),
                ),
                Corners {
                    bottom_right: if is_left { r } else { zero },
                    bottom_left: if is_left { zero } else { r },
                    ..Default::default()
                },
                if ring.is_some() {
                    clear
                } else {
                    self.colors.bar
                },
                Edges {
                    top: zero,
                    bottom: width,
                    right: if is_left { width } else { zero },
                    left: if is_left { zero } else { width },
                },
                stroke,
                BorderStyle::default(),
            );
            masked(window, square.intersect(&b), &|window| {
                if ring.is_none() {
                    window.paint_quad(quad(
                        square,
                        zero,
                        fill,
                        zero,
                        clear,
                        BorderStyle::default(),
                    ));
                }
                window.paint_quad(curve.clone());
            });
        }
    }

    /// O desbotado de um lado, em colunas de 1 px da tela.
    fn paint_fade(&self, side: usize, length: f32, solid: f32, window: &mut Window) {
        let b = self.bounds;
        let (view_left, view_right) = self.view;
        let page = self.page;
        // Só na borda da peça há um canto do painel embaixo.
        let at_border = match side {
            0 => view_left <= b.left(),
            _ => view_right >= b.right(),
        };
        let bottom = b.top() + self.bar + if page { self.stroke(1.) } else { self.radius };
        let mut column = |from: f32, to: f32, alpha: f32| {
            let (from, to) = (px(from / self.scale), px(to / self.scale));
            let (left, right) = if side == 0 {
                (view_left + from, view_left + to)
            } else {
                (view_right - to, view_right - from)
            };
            let (left, right) = (self.snap(left), self.snap(right));
            let middle = b.top() + self.bar;
            // Só o canto do painel tem a faixa por trás: no resto, ela
            // escureceria o painel por baixo dele.
            let corner = page || (at_border && from < self.radius);
            let bar_bottom = if corner { bottom } else { middle };
            let mut part = |top: Pixels, bottom: Pixels, paint: fn(&Self, f32, &mut Window)| {
                let bounds = Bounds::from_corners(point(left, top), point(right, bottom));
                self.masked(bounds, window, |window| paint(self, alpha, window));
            };
            part(b.top(), bar_bottom, Self::paint_bar);
            if !page {
                part(middle, bottom, Self::paint_panel);
            }
        };
        let solid_end = (solid * self.scale).floor();
        if solid_end > 0. {
            column(0., solid_end, 1.);
        }
        let mut x = solid_end;
        while x < length * self.scale {
            let alpha = fade_alpha((x + 0.5) / self.scale, length, solid);
            if alpha > 0. {
                column(x, x + 1., alpha);
            }
            x += 1.;
        }
    }
}

/// Um elemento recortado nos pixels da caixa dele. O recorte do próprio `div`
/// vai até o pixel inteiro, e um erro de conta (1546,0001) deixa passar uma
/// linha de letra: nas abas, por cima da linha da vizinha; na lista de um popup
/// (Autocomplete, Combobox), por cima da borda de baixo dele.
pub(crate) struct Clip(pub(crate) AnyElement);

impl Element for Clip {
    type RequestLayoutState = ();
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
    ) -> (LayoutId, ()) {
        (self.0.request_layout(window, cx), ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        self.0.prepaint(window, cx);
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        let slack = px(0.05 / window.scale_factor());
        let slack = point(slack, slack);
        let bounds = Bounds::from_corners(bounds.origin + slack, bounds.bottom_right() - slack);
        window.with_content_mask(Some(ContentMask { bounds }), |window| {
            self.0.paint(window, cx);
        });
    }
}

/// Quanto do caminho já foi, de 0 a 1.
fn progress_since(start: Instant, now: Instant) -> f32 {
    let t = now.saturating_duration_since(start).as_secs_f32() / MOVE.as_secs_f32();
    glide(t.min(1.))
}

/// Uma aba que saiu: some aos poucos no vão que as outras vão tomando.
fn ghost_tab(
    ghost: &Ghost,
    (from, to): (f32, f32),
    bar: f32,
    metrics: Metrics,
    color: Hsla,
    now: Instant,
) -> AnyElement {
    let shown = 1. - progress_since(ghost.start, now);
    let label = ghost.face.label.clone();
    div()
        .absolute()
        .top_0()
        .left(px(from))
        .w(px(to - from))
        .h(px(bar))
        .overflow_hidden()
        .opacity(shown)
        .child(
            div()
                .relative()
                .left(px(ghost.left - from))
                .w(px(ghost.width))
                .h(px(bar))
                .flex()
                .items_center()
                .gap(px(ITEM_GAP))
                .pl(px(INSET + metrics.padding))
                .pr(px(INSET * 2. + CLOSE + ITEM_GAP))
                .text_size(px(14.))
                .line_height(px(20.))
                .font_weight(FontWeight::MEDIUM)
                .text_color(color)
                .children(ghost.face.icon.map(|icon| item_icon(icon, color, None)))
                .children(label.map(|label| div().flex_1().min_w_0().truncate().child(label))),
        )
        .into_any_element()
}

/// A largura de uma aba de página: a do caminho, ou a sua parte da faixa.
fn page_width<E: Styled>(this: E, fixed: Option<f32>, pages: &Pages) -> E {
    match fixed {
        Some(width) => this.w(px(width)).flex_shrink_0(),
        None => this
            .flex_1()
            .min_w(px(pages.min_width))
            .max_w(px(pages.max_width)),
    }
}

/// O conteúdo de uma aba de página: o texto comprido termina em reticências.
fn page_parts(parts: Vec<Part>, state: TabState, color: Hsla) -> Vec<AnyElement> {
    parts
        .into_iter()
        .map(|part| match part {
            Part::Label(text) => div()
                .flex_1()
                .min_w_0()
                .truncate()
                .child(text)
                .into_any_element(),
            Part::Icon(icon, opacity) => item_icon(icon, color, opacity),
            Part::Child(child) => child(state),
        })
        .collect()
}

/// O fim da aba: a marca de não salva ou o fechar.
fn page_slot(
    id: (ElementId, SharedString),
    color: Hsla,
    unsaved: bool,
    closable: bool,
    label: SharedString,
    on_close: Option<impl Fn(&mut Window, &mut App) + 'static>,
) -> AnyElement {
    div()
        .size(px(CLOSE))
        .flex_shrink_0()
        .flex()
        .items_center()
        .justify_center()
        .map(|this| {
            if unsaved {
                return this.child(div().size(px(8.)).rounded_full().bg(color));
            }
            let Some(on_close) = on_close.filter(|_| closable) else {
                return this;
            };
            // Apertar o fechar não abre a aba nem começa um arraste.
            this.on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .child(
                    Button::new(id)
                        .variant(ButtonVariant::Ghost)
                        .size(ButtonSize::IconXs)
                        .scale(CLOSE / 24.)
                        .radius(radius::SM)
                        .icon_sized(IconName::X, 14.)
                        .mouse_only()
                        .accessibility_label(label)
                        .on_click(move |_, window, cx| on_close(window, cx)),
                )
        })
        .into_any_element()
}

/// A vizinha de uma aba que saiu, pela ordem de antes: primeiro a da direita.
fn neighbor(
    before: &[SharedString],
    gone: &SharedString,
    values: &[SharedString],
) -> Option<SharedString> {
    let ix = before.iter().position(|key| key == gone)?;
    let (left, right) = (&before[..ix], &before[ix + 1..]);
    right
        .iter()
        .chain(left.iter().rev())
        .find(|key| values.contains(key))
        .cloned()
}

/// O ponteiro saiu da faixa: as abas voltam a dividir a largura.
fn unfreeze(state: &Entity<FolderState>, cx: &mut App) {
    if state.read(cx).frozen.is_some() {
        state.update(cx, |state, cx| {
            state.frozen = None;
            cx.notify();
        });
    }
}

/// O ponteiro durante o arraste, em qualquer lugar da janela.
fn listen_drag(state: &Entity<FolderState>, on_drop: Option<Reorder>, window: &mut Window) {
    let moving = state.clone();
    window.on_mouse_event(move |event: &MouseMoveEvent, phase, window, cx| {
        if phase != DispatchPhase::Capture || moving.read(cx).drag.is_none() {
            return;
        }
        let changed = moving.update(cx, |state, _| {
            // O botão foi solto fora da janela.
            if event.pressed_button != Some(MouseButton::Left) {
                state.drop_tab(None);
                return true;
            }
            state.drag_to(event.position.x)
        });
        if changed && moving.read(cx).escape.is_none() && moving.read(cx).drag.is_some() {
            // O foco pode ter ido para outro lugar: a tecla é ouvida antes dele.
            let (state, handle) = (moving.downgrade(), window.window_handle());
            let escape = cx.intercept_keystrokes(move |event, window, cx| {
                // As teclas de todas as janelas passam por aqui.
                if event.keystroke.key == "escape" && window.window_handle() == handle {
                    state
                        .update(cx, |state, cx| {
                            state.drop_tab(None);
                            cx.notify();
                        })
                        .ok();
                    cx.stop_propagation();
                }
            });
            moving.update(cx, |state, _| state.escape = Some(escape));
        }
        if changed {
            moving.update(cx, |_, cx| cx.notify());
        }
    });
    let dropping = state.clone();
    window.on_mouse_event(move |event: &MouseUpEvent, phase, window, cx| {
        if phase != DispatchPhase::Capture
            || event.button != MouseButton::Left
            || dropping.read(cx).drag.is_none()
        {
            return;
        }
        let (dragged, dropped) = dropping.update(cx, |state, _| {
            let dragged = state.drag_to(event.position.x);
            (dragged, state.drop_tab(Some(event.position.x)))
        });
        if dragged {
            // Soltar a aba não é um clique em quem está em volta da faixa.
            cx.stop_propagation();
        }
        if let Some((from, to)) = dropped
            && let Some(on_drop) = &on_drop
        {
            on_drop(from, to, window, cx);
        }
        dropping.update(cx, |_, cx| cx.notify());
    });
}

/// A largura de uma aba com só ícone e nome, antes de o layout a medir.
fn natural_width(tab: &TabsTab, metrics: Metrics, window: &Window) -> Option<f32> {
    let mut style = window.text_style();
    style.font_weight = FontWeight::MEDIUM;
    let mut width = (INSET + metrics.padding) * 2.;
    width += ITEM_GAP * tab.parts.len().saturating_sub(1) as f32;
    for part in &tab.parts {
        width += match part {
            // 16 px, com 2 px de margem negativa de cada lado.
            Part::Icon(..) => 12.,
            Part::Label(text) => {
                // Uma linha por vez, como o layout: a largura é a da maior.
                let widths = text.split('\n').map(|line| {
                    let run = style.to_run(line.len());
                    let line = SharedString::from(line.to_owned());
                    let system = window.text_system();
                    f32::from(system.shape_line(line, px(14.), &[run], None).width)
                });
                widths.fold(0., f32::max)
            }
            Part::Child(_) => return None,
        };
    }
    Some(width)
}

/// O cartão de uma aba fora da faixa.
fn tab_card(id: &ElementId, face: &Face, bar: f32, metrics: Metrics, cx: &App) -> AnyElement {
    let theme = cx.theme();
    let color = theme.foreground;
    crate::style::menu_surface(theme)
        .h(px(bar))
        .px(px(INSET + metrics.padding - 1.))
        .flex()
        .items_center()
        .gap(px(ITEM_GAP))
        .whitespace_nowrap()
        .text_size(px(14.))
        .line_height(px(20.))
        .font_weight(FontWeight::MEDIUM)
        .text_color(color)
        .children(face.icon.map(|icon| item_icon(icon, color, None)))
        .children(face.label.clone())
        .relative()
        .children(crate::probe::here(
            || crate::probe::key(id, "card"),
            "folder-tab-card",
            Corners::all(px(radius::LG)),
            None,
        ))
        .into_any_element()
}

/// Os ids das abas no [`Dnd`], os registros delas e o da faixa.
type Nodes = (
    Vec<DndId>,
    HashMap<SharedString, Rc<Node>>,
    Option<Rc<Node>>,
);

impl FolderTabs {
    /// Põe as abas e a faixa no [`Dnd`]. Um [`DndItem`] em volta de cada aba
    /// seria mais uma parada do Tab: aqui só o registro dele é usado.
    #[allow(clippy::too_many_arguments)]
    fn register(
        &self,
        dnd: &Dnd,
        state: &Entity<FolderState>,
        keys: &[SharedString],
        faces: &HashMap<SharedString, Face>,
        on_reorder: Option<Reorder>,
        bar: f32,
        metrics: Metrics,
        cx: &mut App,
    ) -> Nodes {
        let (before, zone, inside) = {
            let state = state.read(cx);
            // Os registros são de um `Dnd` só.
            let same = state.dnd.as_ref().is_some_and(|before| before.same(dnd));
            let nodes = if same {
                state.nodes.clone()
            } else {
                HashMap::new()
            };
            let zone = state.zone.clone().filter(|_| same);
            (nodes, zone, state.inside.clone())
        };
        let mut ids = Vec::with_capacity(keys.len());
        let mut nodes = HashMap::with_capacity(keys.len());
        for (ix, (key, tab)) in keys.iter().zip(&self.tabs).enumerate() {
            let face = faces.get(key).cloned().unwrap_or_default();
            let card_id = self.id.clone();
            let mut item = dnd
                .draggable((self.id.clone(), key.clone()))
                .data(DraggedTab {
                    strip: self.id.clone(),
                    value: tab.value.clone(),
                })
                .activation([Activation::Distance {
                    value: DRAG_START,
                    tolerance: None,
                }])
                .overlay(move |_, cx| tab_card(&card_id, &face, bar, metrics, cx));
            if let Some(name) = tab.accessible_name() {
                item = item.label(name);
            }
            if let Some(customize) = &self.drag_item {
                let standard = item.spec().clone();
                item = customize(&tab.value, item).filled_from(standard);
            }
            let (id, mut spec) = item.drag_disabled(tab.disabled).into_spec();
            spec.droppable = false;
            spec.group = Some(self.id.clone());
            spec.index = Some(ix);
            spec.transition = None;
            spec.strip = true;
            spec.overlay = spec.overlay.map(|overlay| {
                let inside = inside.clone();
                Rc::new(move |window: &mut Window, cx: &mut App| {
                    if inside.get() {
                        div().into_any_element()
                    } else {
                        overlay(window, cx)
                    }
                }) as _
            });
            let node = dnd.register(&id, before.get(key).cloned(), spec, cx);
            nodes.insert(key.clone(), node);
            ids.push(id);
        }

        let own: Rc<[DndId]> = ids.clone().into();
        let receives = self.on_receive.is_some();
        let accepts = self.accepts.clone();
        // Fraco: o registro é guardado no próprio estado.
        let weak = state.downgrade();
        let on_receive = self.on_receive.clone();
        let drop_dnd = dnd.clone();
        let on_drop: Take = Rc::new(move |event, window, cx| {
            let (grab, focus) = (drop_dnd.grab(), window.focused(cx).is_some());
            let Ok(landing) = weak.update(cx, |state, _| state.land(event, grab, focus)) else {
                return false;
            };
            match landing {
                Landing::Still => {}
                Landing::Moved(from, to) => {
                    if let Some(on_reorder) = &on_reorder {
                        on_reorder(from, to, window, cx);
                    }
                }
                Landing::Received(ix) => {
                    if let Some(on_receive) = &on_receive {
                        on_receive(event, ix, window, cx);
                    }
                }
            }
            weak.update(cx, |_, cx| cx.notify()).ok();
            true
        });
        let (hit_dnd, hit_id) = (dnd.clone(), self.id.clone());
        let hit = CollisionDetector::custom(move |input| {
            // Já nela, um pouco além da borda ainda é ela.
            let reach = px(if hit_dnd.is_target(&hit_id) {
                MAGNET
            } else {
                0.
            });
            let size = input.target.size;
            let area = f32::from(size.width) * f32::from(size.height);
            input
                .visible
                .dilate(reach)
                .contains(&input.pointer)
                .then(|| {
                    // Entre alvos um dentro do outro, o menor.
                    Collision::new(CollisionKind::PointerIntersection, 1. / (1. + area))
                })
        });
        let mut item =
            dnd.droppable(self.id.clone())
                .collision(hit)
                .accept_with(move |source: &DndRef| {
                    own.contains(&source.id)
                        || (receives && accepts.as_ref().is_none_or(|accepts| accepts(source)))
                });
        if let Some(name) = &self.accessibility_label {
            item = item.label(name.clone());
        }
        let (id, mut spec) = item.into_spec();
        spec.strip = true;
        spec.on_drop = Some(on_drop);
        let zone = dnd.register(&id, zone, spec, cx);
        (ids, nodes, Some(zone))
    }
}

impl RenderOnce for FolderTabs {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let view = window.current_view();
        let theme = *cx.theme();
        let colors = folder_colors(&theme);
        let now = crate::clock::instant();
        let reduce_motion = cx.reduce_motion();
        let id = self.id.clone();
        let metrics = Metrics::of(self.size);
        let of_tab = |tab: &TabsTab| tab.size.map_or(metrics, Metrics::of);
        // A faixa tem a altura da maior aba.
        let bar = self
            .tabs
            .iter()
            .map(|tab| of_tab(tab).item)
            .fold(metrics.item, f32::max)
            + INSET * 2.;
        let arrow_top = (bar - metrics.item) / 2.;
        // Meio pixel da tela: menos que isso não se vê.
        let pixel = 0.5 / window.scale_factor();

        let default_value = self.default_value.clone();
        let state =
            window.use_keyed_state((id.clone(), "folder-tabs"), cx, move |_, _| FolderState {
                value: default_value,
                active: None,
                had_active: false,
                focused: None,
                handles: HashMap::new(),
                panel_handles: HashMap::new(),
                hovered: None,
                colors: HashMap::new(),
                scroll: ScrollHandle::new(),
                geometry: Rc::default(),
                slide: None,
                reveal: None,
                kept: None,
                pointer_out: Rc::default(),
                shown: [false; 2],
                drag: None,
                settle: None,
                shifts: HashMap::new(),
                frozen: None,
                closing: None,
                slack: None,
                faces: HashMap::new(),
                ghosts: Vec::new(),
                fresh: None,
                clicked_arrow: None,
                closed_at: Point::default(),
                escape: None,
                whole: Rc::default(),
                room: 0.,
                width: None,
                end: None,
                laid: Vec::new(),
                placed: HashMap::new(),
                slots: Vec::new(),
                edge: None,
                guest: None,
                gap: None,
                received: None,
                refocus: None,
                dnd: None,
                ids: Vec::new(),
                nodes: HashMap::new(),
                zone: None,
                inside: Rc::default(),
            });
        let values: Vec<SharedString> = self.tabs.iter().map(|tab| tab.value.clone()).collect();
        let keys = keys(&self.tabs);
        let disabled: Vec<bool> = self.tabs.iter().map(|tab| tab.disabled).collect();
        // O foco estava numa aba que saiu: sem outro lugar, as teclas iriam
        // para a raiz da janela.
        let lost_focus = {
            let state = state.read(cx);
            let gone = state.focused.as_ref().filter(|key| !keys.contains(key));
            gone.and_then(|key| state.handles.get(key))
                .is_some_and(|handle| handle.is_focused(window))
        };
        let handles: Vec<FocusHandle> = state.update(cx, |state, cx| {
            forget(&mut state.colors, &keys);
            if state
                .hovered
                .as_ref()
                .is_some_and(|key| !keys.contains(key))
            {
                state.hovered = None;
            }
            let handles = keys
                .iter()
                .map(|key| {
                    state
                        .handles
                        .entry(key.clone())
                        .or_insert_with(|| cx.focus_handle())
                        .clone()
                })
                .collect();
            forget(&mut state.handles, &keys);
            state.panel_handles.retain(|key, _| values.contains(key));
            handles
        });
        let items = Items {
            handles: handles.clone(),
            disabled: disabled.clone(),
        };

        // A aba que se arrasta abre ao apertar, como a de página.
        let paged = self.pages.is_some();
        let on_reorder = match &self.pages {
            Some(pages) => pages.on_reorder.clone(),
            None => self.on_reorder.clone(),
        };
        let dnd = self.dnd.clone().filter(|_| !paged);
        let grips = on_reorder.is_some() || dnd.is_some();
        let opens_on_press = paged || grips;

        // O valor, como na `Tabs`.
        let controlled = self.value.is_some();
        let stored = self.value.clone().or_else(|| state.read(cx).value.clone());
        let enabled_with =
            |value: &SharedString| values.iter().zip(&disabled).any(|(v, d)| v == value && !*d);
        let value = match stored {
            Some(value) if controlled || enabled_with(&value) => Some(value),
            // A página aberta fechou: a da direita, ou a da esquerda.
            Some(gone) if opens_on_press => {
                let open = values.iter().zip(&disabled).filter(|(_, d)| !**d);
                let open: Vec<SharedString> = open.map(|(v, _)| v.clone()).collect();
                neighbor(&state.read(cx).laid, &gone, &open).or_else(|| open.first().cloned())
            }
            _ => values
                .iter()
                .zip(&disabled)
                .find(|(_, d)| !**d)
                .map(|(v, _)| v.clone()),
        };
        // Todas desabilitadas, nenhuma abre, e a de antes volta com elas.
        let settled = value.is_some() || values.is_empty();
        if opens_on_press && !controlled && settled && state.read(cx).value != value {
            // Escolhida, ela fica: mudar de lugar não troca a página aberta.
            state.update(cx, |state, _| state.value = value.clone());
        }
        let active = value
            .as_ref()
            .and_then(|value| values.iter().position(|v| v == value));
        let focused = items.focused_index(window);
        let tab_stop = items.tab_stop(focused.or(active).unwrap_or(0));
        let keyboard = window.last_input_was_keyboard();
        if lost_focus && let Some(handle) = tab_stop.map(|ix| handles[ix].clone()) {
            window.defer(cx, move |window, cx| handle.focus(window, cx));
        }

        let faces: Option<HashMap<SharedString, Face>> = opens_on_press.then(|| {
            let faces = self.tabs.iter().map(|tab| {
                let mut face = Face::default();
                for part in &tab.parts {
                    match part {
                        Part::Icon(icon, _) => face.icon = face.icon.or(Some(*icon)),
                        Part::Label(label) => face.label = Some(label.clone()),
                        Part::Child(_) => {}
                    }
                }
                if face.label.is_none() && face.icon.is_none() {
                    face.label = tab.accessible_name();
                }
                face
            });
            keys.iter().cloned().zip(faces).collect()
        });
        // Com o `Dnd`, quem ouve o ponteiro é a área dele.
        let listens = grips && dnd.is_none();
        state.update(cx, |state, _| {
            if dnd.is_none() {
                state.leave_dnd();
            }
            state.check_drag(&keys, &disabled, listens);
        });
        // A faixa de páginas: a largura das abas e as que estão a caminho.
        let strip = self.pages.as_ref().and_then(|pages| {
            let add = match pages.on_add {
                Some(_) => ADD_GAP + metrics.item + INSET,
                None => 0.,
            };
            // Como o layout as arredonda: a 112,5%, 140 px são 157 pixels da tela,
            // e meio pixel por aba faria a conta passar do fim da faixa.
            let scale = window.scale_factor();
            let device = |width: f32| (width * scale - 0.5).ceil() / scale;
            let limits = Limits {
                min: device(pages.min_width),
                max: device(pages.max_width),
                add,
            };
            state.update(cx, |state, _| {
                let strip = state.lay_out(&keys, &limits, now, reduce_motion, pixel, window);
                state.faces = faces.clone().unwrap_or_default();
                strip
            })
        });
        let zone_id = id.clone();
        if let (Some(dnd), Some(faces)) = (&dnd, &faces) {
            let nodes = self.register(
                dnd,
                &state,
                &keys,
                faces,
                on_reorder.clone(),
                bar,
                metrics,
                cx,
            );
            state.update(cx, |state, _| {
                if state.dnd.as_ref().is_some_and(|before| !before.same(dnd)) {
                    state.leave_dnd();
                }
                state.lose_source(dnd, &nodes.0);
                (state.ids, state.nodes, state.zone) = nodes;
                state.dnd = Some(dnd.clone());
                state.follow_dnd(dnd, &zone_id, &keys, now);
            });
        }
        let moving = match &strip {
            Some(strip) => strip.moving,
            None if grips => {
                let natural =
                    |ix: usize| natural_width(&self.tabs[ix], of_tab(&self.tabs[ix]), window);
                let new = state.read(cx).arrived(&keys).into_iter();
                let widths: HashMap<usize, Option<f32>> = new.map(|ix| (ix, natural(ix))).collect();
                let (moving, refocus) = state.update(cx, |state, _| {
                    let natural = |ix| widths.get(&ix).copied().flatten();
                    let moving =
                        state.lay_out_folder(&keys, natural, now, reduce_motion, pixel, window);
                    (moving, state.refocus.take())
                });
                // Era a última da outra faixa: o foco vem com ela, ou as teclas
                // iriam para a raiz da janela.
                let refocus = refocus.and_then(|key| keys.iter().position(|k| *k == key));
                if let Some(ix) = refocus.filter(|ix| !disabled[*ix]) {
                    let handle = handles[ix].clone();
                    window.defer(cx, move |window, cx| {
                        if window.focused(cx).is_none() {
                            handle.focus(window, cx);
                        }
                    });
                }
                moving
            }
            None => false,
        };

        // A rolagem deste quadro: a aba nova vai à vista, a animação anda.
        let pointer = window.mouse_position();
        let frame = state.update(cx, |state, _| {
            let geometry = state.geometry.clone();
            let geometry = geometry.borrow();
            let measured = geometry.keys == keys;
            let arrows = self.arrows && metrics.fits_arrows(geometry.width);
            let (fade, solid) = metrics.fade(arrows, geometry.width);
            if state.active != value || state.had_active != active.is_some() {
                // Só anima de uma aba para outra: a primeira posição e a aba
                // que chegou depois do valor já aparecem no lugar.
                state.clicked_arrow = None;
                // O app pode escolher a aba nova um pouco depois de criá-la.
                let fresh = active.is_some_and(|ix| {
                    state.fresh.as_ref().is_some_and(|(new, at)| {
                        new.contains(&keys[ix]) && now.saturating_duration_since(*at) < FRESH
                    })
                });
                let opened = strip.as_ref().filter(|_| fresh);
                let animate = state.had_active && opened.is_none();
                // A aba nova já nasce à vista, sem esperar as medidas dela.
                if let (Some(strip), Some(ix)) = (opened, active) {
                    let tab = (ix as f32 * strip.width, (ix + 1) as f32 * strip.width);
                    let (at, view) = (state.position(), strip.view);
                    state.slide = None;
                    if let Some(to) = reveal_position(tab, at, view, strip.max, fade, pixel) {
                        state.write(to);
                    }
                }
                let closed = state
                    .active
                    .as_ref()
                    .is_some_and(|before| !values.contains(before));
                state.active = value.clone();
                state.had_active = active.is_some();
                state.reveal = active.map(|ix| Reveal {
                    waits: closed,
                    ..Reveal::new(keys[ix].clone(), animate)
                });
            }
            let focused_key = focused.map(|ix| keys[ix].clone());
            if state.focused != focused_key {
                state.focused = focused_key;
                if let Some(ix) = focused.filter(|_| keyboard) {
                    state.reveal = Some(Reveal::new(keys[ix].clone(), true));
                }
            }
            // As medidas mudaram (a janela, os textos, as abas): a aba que
            // estava à vista continua.
            // Com as abas a caminho, as medidas mudam a cada quadro: espera.
            let kept = focused
                .filter(|_| keyboard)
                .or(active)
                .filter(|_| measured && !moving);
            let kept = kept.map(|ix| Kept {
                key: keys[ix].clone(),
                range: geometry.content[ix],
                width: geometry.width,
                seen: false,
            });
            if let (Some(kept), Some(before)) = (&kept, &state.kept)
                && before.seen
                && before.key == kept.key
                && (before.range, before.width) != (kept.range, kept.width)
                && state.reveal.is_none()
            {
                state.reveal = Some(Reveal {
                    measured: true,
                    waits: true,
                    ..Reveal::new(kept.key.clone(), opens_on_press)
                });
            }
            let frozen = state.frozen.is_some();
            match &mut state.reveal {
                Some(reveal) if reveal.waits && frozen => {}
                // As medidas do último passo ainda são as de antes dele.
                Some(reveal) if moving => reveal.measured = false,
                Some(reveal) if !reveal.measured => {
                    reveal.measured = true;
                    window.request_animation_frame();
                }
                // Sem medidas destas abas, espera: o layout avisa.
                Some(reveal) if measured => {
                    let (key, animate) = (reveal.key.clone(), reveal.animate);
                    state.reveal = None;
                    let position = state.slide.map_or(state.position(), |slide| slide.to);
                    let to = keys.iter().position(|k| *k == key).and_then(|ix| {
                        reveal_position(
                            geometry.content[ix],
                            position,
                            geometry.width,
                            geometry.max,
                            fade,
                            pixel,
                        )
                    });
                    if let Some(to) = to {
                        state.slide_to(to, animate && !reduce_motion, pixel, now);
                    }
                }
                _ => {}
            }
            if state.guest.is_some() || state.drag.as_ref().is_some_and(|drag| drag.started) {
                // Quem rola é o arraste.
                state.slide = None;
                state.reveal = None;
            }
            if state.advance(now) {
                window.request_animation_frame();
            }
            let (position, max) = match &strip {
                None => (state.position().clamp(0., geometry.max), geometry.max),
                // A conta deste quadro: a medida é a do anterior, e uma aba a mais
                // nela mostraria a seta em cima do fechar.
                Some(strip) => {
                    let position = state.position().max(0.);
                    let max = if strip.overflow { strip.max } else { 0. };
                    (position, max.max(position))
                }
            };
            if measured && !moving {
                state.kept = kept.map(|kept| Kept {
                    seen: kept.range.1 > position && kept.range.0 < position + kept.width,
                    ..kept
                });
            }
            Frame {
                position,
                max,
                arrows,
                fade,
                solid,
            }
        });
        let Frame {
            position,
            max,
            arrows: with_arrows,
            fade,
            solid,
        } = frame;
        let (shown, scroll, geometry, pointer_out) = {
            let state = state.read(cx);
            (
                state.shown,
                state.scroll.clone(),
                state.geometry.clone(),
                state.pointer_out.clone(),
            )
        };

        // O arraste de uma aba e a largura congelada (só na faixa de páginas).
        let count = keys.len();
        let (moved, dragging, frozen, ghosts) = state.update(cx, |state, _| {
            forget(&mut state.shifts, &keys);
            // A que saiu da faixa e ainda volta no cartão.
            let flying = dnd
                .as_ref()
                .filter(|_| !state.inside.get())
                .and_then(|dnd| {
                    let ix = state.ids.iter().position(|id| dnd.is_source(id))?;
                    state.settle.is_none().then_some(ix)
                });
            let movable = on_reorder.is_some();
            let moved = if opens_on_press {
                state.drag_frame(&keys, movable, flying, now, reduce_motion, window)
            } else {
                Moved::default()
            };
            if opens_on_press {
                // De onde cada uma parte, se a ordem mudar.
                state.placed = keys
                    .iter()
                    .zip(&state.slots)
                    .enumerate()
                    .map(|(ix, (key, (from, _)))| {
                        let slot = from - position;
                        let left = match moved.lifted {
                            Some((lifted, left, _)) if lifted == ix => left,
                            _ => slot + moved.shifts.get(ix).copied().unwrap_or(0.),
                        };
                        (key.clone(), left)
                    })
                    .collect();
            }
            (
                moved,
                state.drag.as_ref().is_some_and(|drag| drag.started),
                state.frozen.is_some(),
                state
                    .ghosts
                    .iter()
                    .map(|ghost| {
                        let width = strip.as_ref().map_or(0., |strip| strip.width);
                        let gap = ghost.gap(&state.placed, width);
                        ghost_tab(ghost, gap, bar, metrics, theme.muted_foreground, now)
                    })
                    .collect::<Vec<_>>(),
            )
        });
        let lifted_at = moved.lifted;
        let (absent, gap) = (moved.absent, moved.gap);
        // Num arraste, nem hover, nem linha entre as abas.
        let busy = absent.is_some() || gap > 0.;
        let slots = state.read(cx).slots.clone();
        // Paradas e sem largura congelada, o próprio layout as divide. Uma fora
        // do lugar ou com dica tem um elemento em volta, que ele dividiria de outro
        // jeito.
        let wrapped = moved.shifts.iter().any(|shift| *shift != 0.)
            || self.tabs.iter().any(|tab| tab.tooltip.is_some());
        let fixed = strip.filter(|strip| strip.moving || frozen || wrapped);
        let scale_factor = window.scale_factor();
        // Em pixels inteiros, como o layout as divide: cada uma arredondada por
        // si somaria um desvio na faixa toda.
        let edge = move |ix: usize, width: f32| {
            (ix as f32 * width * scale_factor - 0.5).ceil() / scale_factor
        };
        let fixed_width = fixed
            .as_ref()
            .map(|strip| strip.width)
            .map(|width| move |ix: usize| edge(ix + 1, width) - edge(ix, width));

        // As setas. O lugar é o do último quadro: o layout arredonda cada medida
        // para a tela, e a conta em px erraria a beirada. Sem ele (a seta vai
        // aparecer agora), a conta serve.
        let distances = [position, max - position];
        // Na faixa de páginas o fim vem da conta, e a rolagem para na medida: o
        // "+", as abas e a faixa, cada um arredondado, somam até 1,5 pixel da tela.
        let least = if paged { 3. * pixel } else { pixel };
        let viewport = scroll.bounds();
        let arrow_box = move |side: usize, viewport: Bounds<Pixels>| {
            let item = px(metrics.item);
            let x = if side == 0 {
                viewport.left() + px(INSET)
            } else {
                viewport.right() - px(INSET) - item
            };
            Bounds::new(point(x, viewport.top() + px(arrow_top)), size(item, item))
        };
        let over = [0, 1].map(|side| {
            let drawn = geometry.borrow().arrows[side].filter(|_| shown[side]);
            let area = drawn.unwrap_or_else(|| arrow_box(side, viewport));
            !pointer_out.get() && area.contains(&pointer)
        });
        let (next_shown, arriving) = state.update(cx, |state, _| {
            state.shown = [0, 1].map(|side| with_arrows && distances[side] > least);
            // A seta sumiu com o ponteiro parado nela: o GPUI só avisa do hover
            // quando ele anda, e a aba de baixo já responde.
            if [0, 1].map(|side| over[side] && shown[side] && !state.shown[side]) != [false; 2] {
                let x = f32::from(pointer.x - viewport.left()) + position;
                let geometry = state.geometry.borrow();
                let at = |(from, to): &(f32, f32)| (*from..*to).contains(&x);
                let below = geometry.content.iter().position(at);
                state.hovered = below.and_then(|ix| keys.get(ix).cloned());
            }
            // O clique que leva até a ponta: a seta some no caminho.
            // Ela sai do tamanho que tinha, mesmo se faltava pouco.
            let arriving = [0, 1].map(|side| {
                let slide = state.slide?;
                let left = if side == 0 { slide.to } else { max - slide.to };
                let whole = (slide.to - slide.from).abs().min(fade);
                (left <= least && whole > 0.).then_some(whole)
            });
            (state.shown, arriving)
        });
        let labels = [self.arrow_labels.0.clone(), self.arrow_labels.1.clone()];
        let arrows: Vec<AnyElement> = [0, 1]
            .into_iter()
            .filter(|side| next_shown[*side])
            .map(|side| {
                let whole = arriving[side].filter(|_| over[side]).unwrap_or(fade);
                let progress = (distances[side] / whole).clamp(0., 1.);
                let (scale, opacity) = if over[side] && arriving[side].is_none() {
                    (1., 1.)
                } else {
                    (
                        ARROW_MIN_SCALE + (1. - ARROW_MIN_SCALE) * progress,
                        progress,
                    )
                };
                let (name, icon) = if side == 0 {
                    ("previous", IconName::ChevronLeft)
                } else {
                    ("next", IconName::ChevronRight)
                };
                let state = state.clone();
                div()
                    .id((id.clone(), name))
                    .absolute()
                    .top(px(arrow_top))
                    .map(|this| {
                        if side == 0 {
                            this.left(px(INSET))
                        } else {
                            this.right(px(INSET))
                        }
                    })
                    .size(px(metrics.item))
                    .flex()
                    .items_center()
                    .justify_center()
                    .opacity(opacity)
                    // A aba de baixo não recebe o clique nem o hover; a roda
                    // continua a rolar.
                    .block_mouse_except_scroll()
                    .child({
                        let geometry = geometry.clone();
                        canvas(
                            move |bounds, _, _| geometry.borrow_mut().arrows[side] = Some(bounds),
                            |_, _, _, _| {},
                        )
                        .absolute()
                        .inset_0()
                    })
                    // O fundo do botão é translúcido no tema escuro: sem a cor
                    // da faixa por trás, o texto da aba apareceria nele.
                    .child(
                        div().rounded(px(radius::MD * scale)).bg(colors.bar).child(
                            Button::new((id.clone(), SharedString::from(format!("{name}-button"))))
                                .variant(ButtonVariant::Outline)
                                .size(metrics.arrow)
                                .radius(radius::MD * scale)
                                .icon(icon)
                                .surface(colors.bar)
                                .scale(scale)
                                .mouse_only()
                                .accessibility_label(labels[side].clone())
                                .on_click(move |_, _, cx| {
                                    let now = crate::clock::instant();
                                    let animate = !cx.reduce_motion();
                                    state.update(cx, |state, cx| {
                                        let slide = if animate { SLIDE } else { Duration::ZERO };
                                        let until = now + slide + EXTRA_CLICK;
                                        state.clicked_arrow = Some((side, until));
                                        state.page(side, fade, animate, pixel, now);
                                        cx.notify();
                                    });
                                }),
                        ),
                    )
                    .into_any_element()
            })
            .collect();

        // Ativar: o clique, Enter, Espaço ou a chegada pelo teclado.
        let activate: Activate = {
            let state = state.clone();
            let (values, keys) = (values.clone(), keys.clone());
            let on_change = self.on_value_change.clone();
            Rc::new(move |ix, window, cx| {
                let value = values[ix].clone();
                state.update(cx, |state, cx| {
                    state.reveal = Some(Reveal::new(keys[ix].clone(), true));
                    if !controlled {
                        state.value = Some(value.clone());
                    }
                    cx.notify();
                });
                // Pelo valor: uma aba de valor repetido já está ativa pela outra.
                if active.map(|ix| &values[ix]) != Some(&value)
                    && let Some(on_change) = &on_change
                {
                    on_change(value, window, cx);
                }
            })
        };

        // Fechar: com o mouse, as outras abas não mudam de largura.
        let close: Option<Close> = self.pages.as_ref().and_then(|pages| {
            let on_close = pages.on_close.clone()?;
            let closable: Vec<bool> = pages.tabs.iter().map(|(_, closable)| *closable).collect();
            let (state, values) = (state.clone(), values.clone());
            let closing_keys = keys.clone();
            Some(Rc::new(
                move |ix: usize, by_mouse: bool, window: &mut Window, cx: &mut App| {
                    if !closable.get(ix).copied().unwrap_or(false) {
                        return;
                    }
                    // Durante um arraste, a lista não muda por aqui.
                    if state.read(cx).drag.as_ref().is_some_and(|d| d.started) {
                        return;
                    }
                    let count = values.len();
                    let pointer = window.mouse_position();
                    state.update(cx, |state, cx| {
                        // A da conta, não a medida: esta vem arredondada para a
                        // tela, e o erro, somado em todas as abas, faria a faixa
                        // passar do fim e a seta aparecer em cima do fechar.
                        let now = crate::clock::instant();
                        let width = state.width.as_ref().map(|width| width.value(now));
                        // O app pode perguntar antes, ou recusar: nada muda até a
                        // aba sair da lista.
                        state.closing = width.filter(|_| by_mouse).map(|width| Closing {
                            key: closing_keys[ix].clone(),
                            width,
                            last: ix + 1 == count,
                        });
                        state.closed_at = pointer;
                        cx.notify();
                    });
                    on_close(values[ix].clone(), window, cx);
                },
            ) as Close)
        });

        let hovered = state.read(cx).hovered.clone();
        let hovered = hovered.and_then(|key| keys.iter().position(|k| *k == key));
        let hovered = hovered.filter(|ix| !disabled[*ix]);
        let hovered = hovered.filter(|_| !busy);
        let quiet = |ix: usize| active != Some(ix) && hovered != Some(ix) && !busy;
        let muted = theme.muted_foreground;
        let press = {
            let (state, activate, dnd) = (state.clone(), activate.clone(), dnd.clone());
            let press_shifts = moved.shifts.clone();
            Rc::new(
                move |ix: usize,
                      key: &SharedString,
                      movable: bool,
                      at: Point<Pixels>,
                      window: &mut Window,
                      cx: &mut App| {
                    let x = at.x;
                    activate(ix, window, cx);
                    if !movable {
                        return;
                    }
                    if let Some(dnd) = &dnd {
                        if let Some(id) = state.read(cx).ids.get(ix).cloned() {
                            dnd.press(&id, at, false, window, cx);
                        }
                        return;
                    }
                    state.update(cx, |state, _| {
                        // Onde ela aparece, também a caminho do lugar.
                        let left = state.geometry.borrow().tabs.get(ix).map(|tab| tab.left());
                        let left = left.map(|left| left + shift_of(&press_shifts, ix));
                        let Some(left) = left else { return };
                        state.settle = None;
                        state.drag = Some(Drag {
                            key: key.clone(),
                            grab: (x - left).into(),
                            start: x.into(),
                            pointer: x.into(),
                            started: false,
                            width: 0.,
                            from: ix,
                            to: ix,
                            left: 0.,
                            by_dnd: false,
                            out: false,
                        });
                    });
                },
            )
        };
        let mut lifted_content: Option<AnyElement> = None;
        let mut tab_elements: Vec<AnyElement> = Vec::with_capacity(values.len());
        for (ix, tab) in self.tabs.into_iter().enumerate() {
            let is_active = active == Some(ix);
            let is_hovered = hovered == Some(ix);
            // As cores da `Tabs` e o hover da variante `underline`.
            let target_text = if is_active { theme.foreground } else { muted };
            let target_bg =
                with_alpha(theme.accent, if is_hovered && !is_active { 1. } else { 0. });
            let (color, bg) = state.update(cx, |state, _| {
                let (text, bg) = state.colors.entry(keys[ix].clone()).or_insert((
                    ColorTransition::at(target_text, now),
                    ColorTransition::at(target_bg, now),
                ));
                text.set(target_text, now);
                bg.set(target_bg, now);
                if text.running(now) || bg.running(now) {
                    window.request_animation_frame();
                }
                (text.value(now), bg.value(now))
            });
            let has_tooltip = tab.tooltip.is_some();
            let size = of_tab(&tab);
            let name = tab.accessible_name();
            let tab_state = TabState {
                active: is_active,
                hovered: is_hovered,
                disabled: tab.disabled,
            };
            let page = self.pages.as_ref().map(|pages| (pages, pages.tabs[ix]));
            let name = match (&page, name) {
                (Some((pages, (true, _))), Some(name)) => {
                    Some(format!("{name}, {}", pages.unsaved_label).into())
                }
                (_, name) => name,
            };
            let inner = div()
                .flex()
                .items_center()
                .gap(px(ITEM_GAP))
                .h(px(size.item))
                .rounded(px(radius::MD))
                .bg(bg);
            let inner = match page {
                None => inner
                    .justify_center()
                    .px(px(size.padding))
                    .children(tab_parts(tab.parts, tab_state, color)),
                Some((pages, (unsaved, closable))) => {
                    let closable = closable && pages.on_close.is_some();
                    let close_label = match &name {
                        Some(name) => format!("{} {name}", pages.close_label).into(),
                        None => pages.close_label.clone(),
                    };
                    let slot = page_slot(
                        (
                            id.clone(),
                            SharedString::from(format!("close-{}", keys[ix])),
                        ),
                        color,
                        unsaved && !(is_hovered && closable),
                        closable && (is_active || is_hovered),
                        close_label,
                        close.clone().map(|close| {
                            move |window: &mut Window, cx: &mut App| close(ix, true, window, cx)
                        }),
                    );
                    // Parada, a aba não guarda lugar para o fechar: o nome o usa.
                    let slotted = unsaved || (closable && (is_active || is_hovered));
                    inner
                        .w_full()
                        .min_w_0()
                        .pl(px(size.padding))
                        .pr(px(if slotted { INSET } else { size.padding }))
                        .children(page_parts(tab.parts, tab_state, color))
                        .when(slotted, |this| this.child(slot))
                }
            }
            .refine_style(&tab.style);
            // A levantada é desenhada por cima das outras; as outras abrem
            // espaço sem mudar o layout.
            let shift = moved.shifts.get(ix).copied().unwrap_or(0.);
            let slot = slots.get(ix).copied().filter(|_| !paged);
            let slot_width = slot.map(|(from, to)| to - from);
            let child = if absent == Some(ix) {
                lifted_content = Some(inner.when(!paged, |this| this.flex_1()).into_any_element());
                None
            } else {
                Some(inner)
            };
            let hover_state = state.clone();
            let hover_key = keys[ix].clone();
            let activate = activate.clone();
            let element = crate::kit::base::Button::new((id.clone(), keys[ix].clone()))
                .track_focus(&handles[ix])
                .tab_stop(tab_stop == Some(ix))
                .disabled(tab.disabled)
                .role(Role::Tab)
                .aria_selected(is_active)
                .when_some(name, |this, name| this.accessibility_label(name))
                .relative()
                .flex()
                .flex_shrink_0()
                .items_center()
                // A área do clique é a aba inteira, sem vão entre duas.
                .h(px(bar))
                .px(px(INSET))
                .whitespace_nowrap()
                .text_size(px(14.))
                .line_height(px(20.))
                .font_weight(FontWeight::MEDIUM)
                .text_color(color)
                .when(tab.disabled, |this| this.opacity(DISABLED_OPACITY))
                .when(!tab.disabled, |this| {
                    let from_reader = activate.clone();
                    this.cursor_pointer()
                        // O GPUI faria um clique no meio da aba, que pode estar
                        // debaixo da seta ou fora da faixa.
                        .on_a11y_action(AccessibleAction::Click, move |_, window, cx| {
                            from_reader(ix, window, cx)
                        })
                        .on_click(move |event, window, cx| {
                            // Na faixa de páginas, apertar já abriu.
                            if !opens_on_press || !matches!(event, ClickEvent::Mouse(_)) {
                                activate(ix, window, cx)
                            }
                        })
                })
                .on_hover(move |hover, _, cx| {
                    hover_state.update(cx, |state, cx| {
                        cx.notify();
                        if *hover {
                            state.hovered = Some(hover_key.clone());
                        } else if state.hovered.as_ref() == Some(&hover_key) {
                            state.hovered = None;
                        }
                    });
                })
                .when(
                    self.separators && ix > 0 && quiet(ix) && quiet(ix - 1),
                    |this| {
                        this.child(
                            Separator::vertical()
                                .absolute()
                                .left_0()
                                .top(px((bar - DIVIDER) / 2.))
                                .h(px(DIVIDER)),
                        )
                    },
                )
                .children(child)
                .map(|this| {
                    // Vazia, ela guarda o lugar.
                    let width = slot_width.filter(|_| absent == Some(ix));
                    let this = this.when_some(width, |this, width| this.w(px(width)));
                    if paged || !grips {
                        return this;
                    }
                    let (press, key) = (press.clone(), keys[ix].clone());
                    this.when(shift != 0. && !has_tooltip, |this| this.left(px(shift)))
                        .when(!tab.disabled, |this| {
                            this.on_mouse_down(MouseButton::Left, move |event, window, cx| {
                                press(ix, &key, true, event.position, window, cx)
                            })
                        })
                })
                .when_some(self.pages.as_ref(), |this, pages| {
                    let this = if has_tooltip {
                        this.w_full()
                    } else if shift != 0. {
                        // A caminho do lugar: o clique e o hover vão com ela, e
                        // o espaço dela no layout fica num elemento em volta.
                        this.w_full().left(px(shift))
                    } else {
                        page_width(this, fixed_width.map(|width| width(ix)), pages)
                    };
                    let movable = pages.on_reorder.is_some();
                    let (press, key) = (press.clone(), keys[ix].clone());
                    let close = close.clone();
                    // Como no navegador: abre ao apertar, e o arraste começa daí.
                    this.when(!tab.disabled, |this| {
                        this.on_mouse_down(MouseButton::Left, move |event, window, cx| {
                            press(ix, &key, movable, event.position, window, cx)
                        })
                    })
                    .when_some(close, |this, close| {
                        this.on_aux_click(move |event, window, cx| {
                            if event.is_middle_click() {
                                close(ix, true, window, cx)
                            }
                        })
                    })
                })
                .into_any_element();
            tab_elements.push(match tab.tooltip {
                Some(text) => {
                    let tooltip = crate::tooltip::Tooltip::new(
                        (
                            id.clone(),
                            SharedString::from(format!("tooltip-{}", keys[ix])),
                        ),
                        element,
                    )
                    .content(text);
                    match &self.pages {
                        // A dica põe um elemento em volta: a largura é dele.
                        Some(pages) => page_width(div(), fixed_width.map(|width| width(ix)), pages)
                            .child(
                                div()
                                    .w_full()
                                    .when(shift != 0., |this| this.relative().left(px(shift)))
                                    .child(tooltip.full_width()),
                            )
                            .into_any_element(),
                        None if shift != 0. => div()
                            .flex_shrink_0()
                            .child(div().relative().left(px(shift)).child(tooltip))
                            .into_any_element(),
                        None => tooltip.into_any_element(),
                    }
                }
                None => match &self.pages {
                    Some(pages) if shift != 0. => {
                        page_width(div(), fixed_width.map(|width| width(ix)), pages)
                            .child(element)
                            .into_any_element()
                    }
                    // O espaço dela no layout fica no elemento em volta.
                    None if shift != 0. => div().flex_shrink_0().child(element).into_any_element(),
                    _ => element,
                },
            });
        }

        let measure = geometry.clone();
        let measured_keys = keys.clone();
        let measure_scroll = scroll.clone();
        let rail = div()
            .on_children_prepainted(move |_, window, _| {
                let view = measure_scroll.bounds();
                let offset = measure_scroll.offset();
                // Numa área com `track_scroll`, as caixas dos filhos ficam no
                // `ScrollHandle`, sem a rolagem.
                let bounds: Vec<Bounds<Pixels>> = (0..measured_keys.len())
                    .filter_map(|ix| measure_scroll.bounds_for_item(ix))
                    .collect();
                let content: Vec<(f32, f32)> = bounds
                    .iter()
                    .map(|b| {
                        let from = view.left();
                        (f32::from(b.left() - from), f32::from(b.right() - from))
                    })
                    .collect();
                let width = f32::from(view.size.width);
                let max = content
                    .last()
                    .map_or(0., |(_, end)| (end + gap - width).max(0.));
                let mut geometry = measure.borrow_mut();
                let same = |a: f32, b: f32| (a - b).abs() < 0.1;
                let changed = geometry.keys != measured_keys
                    || !same(geometry.width, width)
                    || !same(geometry.max, max)
                    || geometry.content.len() != content.len()
                    || geometry
                        .content
                        .iter()
                        .zip(&content)
                        .any(|(a, b)| !same(a.0, b.0) || !same(a.1, b.1));
                *geometry = Geometry {
                    keys: measured_keys.clone(),
                    arrows: geometry.arrows,
                    tabs: bounds
                        .into_iter()
                        .map(|b| Bounds::new(b.origin + offset, b.size))
                        .collect(),
                    content,
                    width,
                    max,
                };
                // As setas e o desbotado foram decididos com a medida velha.
                if changed {
                    window.request_animation_frame();
                }
            })
            .id((id.clone(), "list"))
            .role(Role::TabList)
            .aria_orientation(crate::kit::Orientation::Horizontal)
            .when_some(self.accessibility_label, |this, label| {
                this.aria_label(label)
            })
            .w_full()
            .h(px(bar))
            .flex_shrink_0()
            .flex()
            .overflow_x_scroll()
            // A roda comum é da página; aqui rolam o trackpad e Shift + roda. A
            // faixa de páginas não está dentro do que rola: a roda é dela.
            .when(!paged, |this| this.restrict_scroll_to_axis())
            .smooth_wheel_scroll()
            .track_scroll(&scroll)
            // A roda assume a animação do clique.
            .on_scroll({
                let state = state.clone();
                move |event, _, cx| {
                    let delta = event.delta.pixel_delta(px(1.));
                    if delta.x != px(0.) || (paged && delta.y != px(0.)) {
                        state.update(cx, |state, _| {
                            state.slide = None;
                            state.clicked_arrow = None;
                        });
                    }
                }
            });
        let on_move = {
            let activate = activate.clone();
            let activates = self.activate_on_focus;
            move |ix: usize, window: &mut Window, cx: &mut App| {
                if activates {
                    activate(ix, window, cx);
                }
            }
        };
        let rail = composite::keyboard(
            rail,
            items.clone(),
            Orientation::Horizontal,
            true,
            true,
            on_move,
        )
        .when(paged || on_reorder.is_some(), |this| {
            let (close, on_reorder) = (close.clone(), on_reorder.clone());
            let state = state.clone();
            this.capture_key_down(move |event, window, cx| {
                let key = &event.keystroke;
                if state.read(cx).drag.as_ref().is_some_and(|d| d.started) {
                    return;
                }
                let Some(ix) = items.focused_index(window) else {
                    return;
                };
                let held = key.modifiers;
                let step = match key.key.as_str() {
                    "delete" if !held.modified() => {
                        if let Some(close) = &close {
                            close(ix, false, window, cx);
                            cx.stop_propagation();
                        }
                        return;
                    }
                    "pageup" if held.control && held.shift => -1,
                    "pagedown" if held.control && held.shift => 1,
                    _ => return,
                };
                let to = ix as isize + step;
                // Desabilitada com o foco nela, ela continua focada, mas parada.
                if let Some(on_reorder) = &on_reorder
                    && !items.disabled[ix]
                    && (0..count as isize).contains(&to)
                {
                    on_reorder(ix, to as usize, window, cx);
                    cx.notify(view);
                }
                cx.stop_propagation();
            })
        })
        .children(tab_elements)
        .children(
            fixed
                .as_ref()
                .filter(|strip| strip.slack > 0.)
                .map(|strip| div().w(px(strip.slack)).h(px(1.)).flex_shrink_0()),
        )
        .children((gap > 0.).then(|| div().w(px(gap)).h(px(1.)).flex_shrink_0()));

        // Só o painel ativo é montado; ele entra na ordem do Tab.
        let panel = value.as_ref().and_then(|value| {
            let index = self.panels.iter().position(|p| &p.value == value)?;
            self.panels.into_iter().nth(index)
        });
        let panel = panel.map(|panel| {
            let handle = state.update(cx, |state, cx| {
                state
                    .panel_handles
                    .entry(panel.value.clone())
                    .or_insert_with(|| cx.focus_handle().tab_stop(true))
                    .clone()
            });
            div()
                .id((
                    id.clone(),
                    SharedString::from(format!("panel-{}", panel.value)),
                ))
                .track_focus(&handle)
                .role(Role::TabPanel)
                .flex_1()
                .px(px(INSET + metrics.padding))
                .py(px(metrics.padding))
                .text_size(px(14.))
                .line_height(px(20.))
                .children(panel.children)
                .refine_style(&panel.style)
        });

        // Por baixo das abas: a faixa, o painel e a forma da aba ativa.
        let flat = match &self.pages {
            Some(pages) => Edges {
                top: !pages.top_line,
                right: true,
                bottom: false,
                left: true,
            },
            None => self.attached,
        };
        let slotted = !paged && self.slots.iter().any(Option::is_some);
        let has_slot = [self.slots[0].is_some(), self.slots[1].is_some()];
        // A faixa inteira, com o "+": as camadas de cima só cobrem as abas.
        let whole = state.read(cx).whole.clone();
        let measure_whole = whole.clone();
        let folder = {
            let (scroll, geometry) = (scroll.clone(), geometry.clone());
            move |bounds: Bounds<Pixels>, window: &Window| {
                let bounds = whole.get().filter(|_| paged || slotted).unwrap_or(bounds);
                let page = paged.then(|| scroll.bounds());
                let folder = Folder::new(bounds, bar, colors, window.scale_factor(), page, flat);
                if !slotted {
                    return folder;
                }
                let position = -f32::from(scroll.offset().x);
                let left = geometry.borrow().max - position;
                let more = [position > pixel, left > pixel];
                folder.slotted(
                    scroll.bounds(),
                    [has_slot[0] && more[0], has_slot[1] && more[1]],
                )
            }
        };
        let lifted_folder = folder.clone();
        let over_folder = folder.clone();
        let focus_ring = focused.filter(|_| keyboard);
        let under_geometry = geometry.clone();
        let shifts: Rc<[f32]> = moved.shifts.into();
        let under_shifts = shifts.clone();
        let thaw = state.clone();
        let next_close = close.clone();
        let closable: Vec<bool> = (self.pages.iter())
            .flat_map(|pages| pages.tabs.iter().map(|(_, closable)| *closable))
            .collect();
        let (extra, under_scroll) = (state.clone(), scroll.clone());
        let under = canvas(
            move |bounds, window, _| {
                if measure_whole.replace(Some(bounds)) != Some(bounds) && (paged || slotted) {
                    window.request_animation_frame();
                }
                // Os cliques ouvidos na captura só valem sem nada por cima da
                // faixa: um menu aberto ali tem os dele.
                window.insert_hitbox(bounds, HitboxBehavior::Normal)
            },
            move |bounds, hitbox: Hitbox, window, _| {
                let folder = folder(bounds, window);
                {
                    let (state, geometry) = (extra.clone(), under_geometry.clone());
                    let arrow_hitbox = hitbox.clone();
                    let viewport = under_scroll.bounds();
                    window.on_mouse_event(move |event: &MouseDownEvent, phase, window, cx| {
                        let Some((side, until)) = state.read(cx).clicked_arrow else {
                            return;
                        };
                        if phase != DispatchPhase::Capture
                            || event.button != MouseButton::Left
                            || next_shown[side]
                            || !arrow_hitbox.is_hovered(window)
                        {
                            return;
                        }
                        let area = geometry.borrow().arrows[side];
                        let area = area.unwrap_or_else(|| arrow_box(side, viewport));
                        let now = crate::clock::instant();
                        let extra = now < until && area.contains(&event.position);
                        state.update(cx, |state, _| {
                            state.clicked_arrow =
                                extra.then_some((side, until.max(now + EXTRA_CLICK)));
                        });
                        if extra {
                            window.prevent_default();
                            cx.stop_propagation();
                        }
                    });
                }
                let geometry = under_geometry.borrow();
                let shape = active
                    .filter(|ix| absent != Some(*ix))
                    .and_then(|ix| Some((geometry.tabs.get(ix)?, shift_of(&under_shifts, ix))))
                    .and_then(|(tab, shift)| folder.shape(tab.left() + shift, tab.right() + shift));
                // A levantada também muda os cantos do painel, se é a ativa.
                let lifted = lifted_at.filter(|(ix, ..)| active == Some(*ix)).and_then(
                    |(_, left, width)| {
                        let left = under_scroll.bounds().left() + px(left);
                        folder.shape(left, left + px(width))
                    },
                );
                let corners = shape
                    .or(lifted)
                    .map_or([folder.radius; 2], |s| s.panel_corners(folder.radius));
                folder.paint_bar(1., window);
                if paged {
                    if moving && let Some(close) = next_close.clone() {
                        let state = thaw.clone();
                        window.on_mouse_event(move |event: &MouseDownEvent, phase, window, cx| {
                            if phase != DispatchPhase::Capture
                                || event.button != MouseButton::Left
                                || !hitbox.is_hovered(window)
                            {
                                return;
                            }
                            // Uma aba que não fecha recebe o clique ela mesma.
                            if let Some(ix) = state
                                .read(cx)
                                .next_close(event.position, bar)
                                .filter(|ix| closable.get(*ix).copied().unwrap_or(false))
                            {
                                close(ix, true, window, cx);
                                window.prevent_default();
                                cx.stop_propagation();
                            }
                        });
                    }
                    // Numa tela de toque, nenhum ponteiro sai da faixa.
                    let state = thaw.clone();
                    window.on_mouse_event(move |event: &MouseDownEvent, _, _, cx| {
                        if !bounds.contains(&event.position) {
                            unfreeze(&state, cx);
                        }
                    });
                    let state = thaw.clone();
                    window.on_mouse_event(move |event: &MouseMoveEvent, _, _, cx| {
                        if !bounds.contains(&event.position) {
                            unfreeze(&state, cx);
                        }
                    });
                } else {
                    folder.paint_panel_with(corners, 1., window);
                }
                if let Some(shape) = shape {
                    folder.paint_tab(shape, None, window);
                }
            },
        )
        .absolute()
        .inset_0();

        // Por cima: o contorno do foco e o desbotado, com a rolagem deste quadro.
        let probe_id = id.clone();
        let (drag_state, on_drop, exit_state) = (state.clone(), on_reorder, state.clone());
        let drawn_at = position;
        let (place_dnd, place_state, place_keys) = (dnd, state.clone(), keys.clone());
        let (place_geometry, place_shifts) = (geometry.clone(), shifts.clone());

        let over_canvas = canvas(
            move |bounds, window, cx| {
                // Onde cada aba e a faixa estão, para o Dnd.
                let Some(dnd) = place_dnd else { return };
                let state = place_state.read(cx);
                let zone = state.zone.clone();
                let nodes: Vec<Option<Rc<Node>>> = place_keys
                    .iter()
                    .map(|key| state.nodes.get(key).cloned())
                    .collect();
                let tabs = place_geometry.borrow().tabs.clone();
                for (ix, (node, tab)) in nodes.into_iter().zip(tabs).enumerate() {
                    if let Some(node) = node {
                        let shift = point(shift_of(&place_shifts, ix), px(0.));
                        dnd.place(&node, tab + shift, window, cx);
                    }
                }
                if let Some(zone) = zone {
                    let strip = Bounds::new(bounds.origin, size(bounds.size.width, px(bar)));
                    dnd.place(&zone, strip, window, cx);
                }
            },
            move |bounds, _, window, _| {
                let folder = over_folder(bounds, window);
                let geometry = geometry.borrow();
                if listens {
                    listen_drag(&drag_state, on_drop.clone(), window);
                }
                if let Some(tab) = focus_ring
                    .filter(|_| focus_ring == active && absent.is_none())
                    .and_then(|ix| {
                        let shift = shift_of(&shifts, ix);
                        let tab = geometry.tabs.get(ix)?;
                        Some(Bounds::new(tab.origin + point(shift, px(0.)), tab.size))
                    })
                    && let Some(shape) = folder.shape(tab.left(), tab.right())
                {
                    folder.paint_tab(shape, Some(theme.ring), window);
                }
                // Só com `activate_on_focus(false)`: o foco numa aba parada.
                if let Some(tab) = focus_ring
                    .filter(|ix| focus_ring != active && absent != Some(*ix))
                    .and_then(|ix| geometry.tabs.get(ix))
                {
                    let shift = focus_ring.map_or(px(0.), |ix| shift_of(&shifts, ix));
                    let ring = Bounds::from_corners(
                        tab.origin + point(shift + px(INSET), px(INSET)),
                        tab.bottom_right() + point(shift - px(INSET), px(-INSET)),
                    );
                    window.with_content_mask(Some(ContentMask { bounds }), |window| {
                        window.paint_quad(quad(
                            ring,
                            px(radius::MD),
                            with_alpha(theme.ring, 0.),
                            px(2.),
                            theme.ring,
                            BorderStyle::default(),
                        ));
                    });
                }
                let position = -f32::from(scroll.offset().x);
                let max = if paged {
                    max.max(position)
                } else {
                    geometry.max
                };
                // A roda animada anda no layout, depois de as setas serem
                // decididas: no último passo dela, falta um quadro.
                if (position.clamp(0., max) - drawn_at).abs() > 0.01 {
                    window.request_animation_frame();
                }
                for (side, distance) in [position, max - position].into_iter().enumerate() {
                    let length = distance.min(fade);
                    if length > pixel {
                        folder.paint_fade(side, length, solid * length / fade, window);
                    }
                }
                let left_window = pointer_out.clone();
                let (hover_state, rail) = (exit_state.clone(), scroll.bounds());
                window.on_mouse_event(move |event: &MouseMoveEvent, _, _, cx| {
                    pointer_out.set(false);
                    if !rail.contains(&event.position) && hover_state.read(cx).hovered.is_some() {
                        hover_state.update(cx, |state, cx| {
                            state.hovered = None;
                            cx.notify();
                        });
                    }
                });
                window.on_mouse_event(move |_: &MouseExitEvent, _, _, cx| {
                    left_window.set(true);
                    unfreeze(&exit_state, cx);
                });
                if crate::probe::enabled() {
                    let key = |part: &str| crate::probe::key(&probe_id, part);
                    crate::probe::record(
                        key("list"),
                        "folder-tabs-list",
                        scroll.bounds(),
                        Some(position),
                        false,
                        window,
                    );
                    for (ix, tab) in geometry.tabs.iter().enumerate() {
                        // A que saiu da faixa não está nela.
                        if absent == Some(ix) && lifted_at.is_none() {
                            continue;
                        }
                        // Onde ela aparece, também durante um arraste.
                        let x = match lifted_at {
                            Some((lifted, left, _)) if lifted == ix => {
                                scroll.bounds().left() + px(left)
                            }
                            _ => tab.left() + shift_of(&shifts, ix),
                        };
                        crate::probe::record(
                            key(&format!("tab-{ix}")),
                            "folder-tab",
                            Bounds::new(point(x, tab.top()), tab.size),
                            Some(if active == Some(ix) {
                                1.
                            } else if hovered == Some(ix) {
                                0.5
                            } else {
                                0.
                            }),
                            true,
                            window,
                        );
                    }
                    for (side, name) in ["previous", "next"].into_iter().enumerate() {
                        if next_shown[side] {
                            crate::probe::record(
                                key(name),
                                "folder-tabs-arrow",
                                geometry.arrows[side].unwrap_or(arrow_box(side, scroll.bounds())),
                                Some(1.),
                                true,
                                window,
                            );
                        }
                    }
                }
            },
        )
        .absolute()
        .inset_0();

        // A aba levantada: a forma dela e o conteúdo, por cima das outras.
        let lifted = lifted_content
            .zip(lifted_at)
            .map(|(content, (ix, left, width))| {
                let shape = canvas(
                    |_, _, _| {},
                    move |bounds, _, window, _| {
                        let folder = lifted_folder(bounds, window);
                        let left = bounds.left() + px(left);
                        if active == Some(ix)
                            && let Some(shape) = folder.shape(left, left + px(width))
                        {
                            folder.paint_tab(shape, None, window);
                        }
                    },
                )
                .absolute()
                .inset_0();
                let color = if active == Some(ix) {
                    theme.foreground
                } else {
                    muted
                };
                let content = div()
                    .absolute()
                    .top_0()
                    .left_0()
                    .right_0()
                    .h(px(bar))
                    .overflow_hidden()
                    .child(
                        div()
                            .absolute()
                            .left(px(left))
                            .whitespace_nowrap()
                            .w(px(width))
                            .h(px(bar))
                            .flex()
                            .items_center()
                            .px(px(INSET))
                            .text_size(px(14.))
                            .line_height(px(20.))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(color)
                            .child(content),
                    );
                [
                    shape.into_any_element(),
                    Clip(content.into_any_element()).into_any_element(),
                ]
            });
        if let Some(pages) = self.pages {
            let width = match &fixed {
                Some(strip) => strip.end,
                None => count as f32 * pages.max_width,
            };
            let strip = div()
                .relative()
                .flex_shrink(1.)
                .min_w_0()
                .w(px(width))
                .children((!ghosts.is_empty()).then(|| {
                    let area = div().absolute().inset_0().overflow_hidden();
                    Clip(area.children(ghosts).into_any_element())
                }))
                .child(Clip(rail.into_any_element()))
                .children(lifted.into_iter().flatten())
                .child(over_canvas)
                .children(arrows);
            let add = pages.on_add.map(|on_add| {
                // Depois do pé da última aba.
                div().flex_shrink_0().pl(px(ADD_GAP)).pr(px(INSET)).child(
                    Button::new((id.clone(), "add"))
                        .variant(ButtonVariant::Ghost)
                        .size(metrics.arrow)
                        .radius(radius::MD)
                        .icon(IconName::Plus)
                        .accessibility_label(pages.add_label)
                        .on_click(move |_, window, cx| on_add(window, cx)),
                )
            });
            return div()
                .id(id)
                .relative()
                .flex()
                .flex_shrink_0()
                .items_start()
                .w_full()
                // Uma linha a mais: a de baixo, que a aba ativa abre.
                .h(px(bar + 1.))
                .refine_style(&self.style)
                .when(dragging, |this| this.cursor_grabbing())
                .child(under)
                .child(strip)
                .children(add.map(|add| add.h(px(bar)).flex().items_center()));
        }

        div()
            .id(id)
            .relative()
            .flex()
            .flex_col()
            .w_full()
            // O painel vazio ainda tem os quatro cantos.
            .min_h(px(bar + RADIUS * 2.))
            .refine_style(&self.style)
            .child(under)
            .when(dragging, |this| this.cursor_grabbing())
            .map(|this| {
                let rail = Clip(rail.into_any_element());
                let lifted = lifted.into_iter().flatten();
                if !slotted {
                    return this
                        .child(rail)
                        .children(lifted)
                        .child(over_canvas)
                        .children(arrows);
                }
                let [start, end] = self.slots;
                let slot = |element: AnyElement| {
                    div()
                        .flex_shrink_0()
                        .h_full()
                        .flex()
                        .items_center()
                        .overflow_hidden()
                        .child(element)
                };
                let strip = div()
                    .relative()
                    .flex_1()
                    .min_w_0()
                    .child(rail)
                    .children(lifted)
                    .child(over_canvas)
                    .children(arrows);
                this.child(
                    div()
                        .flex()
                        .flex_shrink_0()
                        .w_full()
                        .h(px(bar))
                        // O pé da primeira aba e o da última cabem ao lado.
                        .children(start.map(|start| slot(start).pl(px(INSET)).pr(px(ADD_GAP))))
                        .child(strip)
                        .children(end.map(|end| slot(end).pl(px(ADD_GAP)).pr(px(INSET)))),
                )
            })
            .children(panel)
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;
    use std::rc::Rc;
    use std::time::Instant;

    use super::{Face, Ghost, Metrics, device_stroke, fade_alpha, forget, keys, reveal_position};
    use crate::kit::SharedString;
    use crate::tabs::{TabsSize, TabsTab};

    /// As medidas do vídeo: 69 px de desbotado, 37 deles cobertos.
    #[test]
    fn the_fade_has_the_measured_size() {
        assert_eq!(Metrics::of(TabsSize::Default).fade(true, 447.), (69., 37.));
        assert_eq!(fade_alpha(30., 69., 37.), 1.);
        assert_eq!(fade_alpha(53., 69., 37.), 0.5);
        assert_eq!(fade_alpha(69., 69., 37.), 0.);
    }

    /// Defeito de 29/12/2026: a 150%, os pés da aba saíam 1 pixel fora do lugar.
    #[test]
    fn a_line_is_as_thick_as_gpui_paints_it() {
        let lines = [1., 1.25, 1.5, 1.75, 2., 2.5, 3.].map(|scale| device_stroke(1., scale));
        assert_eq!(lines, [1., 1., 1., 2., 2., 2., 3.]);
        assert_eq!(device_stroke(2., 1.5), 3.);
    }

    /// Uma faixa estreita nunca fica toda coberta.
    #[test]
    fn the_two_fades_never_meet() {
        for size in [TabsSize::Sm, TabsSize::Default, TabsSize::Lg] {
            let metrics = Metrics::of(size);
            for width in 20..500 {
                let width = width as f32;
                let (fade, solid) = metrics.fade(metrics.fits_arrows(width), width);
                assert!(fade * 2. <= width && solid <= fade, "{width}: {fade}");
            }
        }
    }

    #[test]
    fn repeated_values_have_their_own_keys() {
        let tabs = ["a", "b", "a"].map(TabsTab::new);
        assert_eq!(keys(&tabs), ["a", "b", "a#2"]);
    }

    #[test]
    fn closed_tabs_are_forgotten() {
        let mut map: HashMap<SharedString, ()> = HashMap::new();
        for ix in 0..100 {
            let key: SharedString = format!("tab {ix}").into();
            map.insert(key.clone(), ());
            forget(&mut map, &[key]);
        }
        assert_eq!(map.len(), 1);
    }

    #[test]
    fn a_revealed_tab_clears_the_fade() {
        // À direita: o fim da aba para a 69 px da borda.
        assert_eq!(
            reveal_position((400., 500.), 0., 447., 600., 69., 0.5),
            Some(122.)
        );
        // À esquerda.
        assert_eq!(
            reveal_position((100., 200.), 300., 447., 600., 69., 0.5),
            Some(31.)
        );
        // Já à vista, e a primeira vai até o começo.
        assert_eq!(
            reveal_position((100., 200.), 0., 447., 600., 69., 0.5),
            None
        );
        assert_eq!(
            reveal_position((0., 90.), 50., 447., 600., 69., 0.5),
            Some(0.)
        );
        // A aba mais larga que a faixa mostra o começo dela.
        assert_eq!(
            reveal_position((300., 900.), 0., 200., 900., 69., 0.5),
            Some(300.)
        );
    }

    /// A aba que sai nunca aparece por cima das que chegam, venham de que lado
    /// vierem.
    #[test]
    fn a_closed_tab_only_fills_the_gap() {
        let order: Rc<[SharedString]> = ["a", "b", "c"].map(SharedString::from).into();
        let ghost = |ix: usize| Ghost {
            face: Face::default(),
            order: order.clone(),
            ix,
            left: ix as f32 * 100.,
            width: 100.,
            start: Instant::now(),
        };
        let placed = |places: &[(&str, f32)]| -> HashMap<SharedString, f32> {
            places
                .iter()
                .map(|(key, left)| (SharedString::from(key.to_string()), *left))
                .collect()
        };
        // A do meio: a da direita vem vindo.
        let gap = ghost(1).gap(&placed(&[("a", 0.), ("c", 160.)]), 100.);
        assert_eq!(gap, (100., 160.));
        // A última: a da esquerda vem vindo.
        let gap = ghost(2).gap(&placed(&[("a", 40.), ("b", 140.)]), 100.);
        assert_eq!(gap, (240., 300.));
        // Tomado: não sobra nada, nem negativo.
        let gap = ghost(1).gap(&placed(&[("a", 0.), ("c", 90.)]), 100.);
        assert_eq!(gap, (100., 100.));
    }
}
