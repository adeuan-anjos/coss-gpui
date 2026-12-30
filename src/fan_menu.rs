//! FanMenu — **Não existe no coss ui**: extensão do coss-gpui.
//!
//! Um botão redondo que se divide num leque de ações, como um líquido: as bolas
//! saem dele uma depois da outra, presas por um pescoço que se rompe, e voltam
//! juntas ao fechar. O "+" gira e vira "×". Irmão do [`crate::RadialMenu`].
//!
//! | parte | componente portado |
//! |---|---|
//! | as ações | [`Button`] `Ghost`, `IconXl`, `rounded-full` |
//! | o botão do meio | o mesmo, `Link` |
//! | o líquido | a superfície do Menu (`style::paint_floating_shape`) |
//! | o nome de cada ação | [`Tooltip`] |
//! | o fundo que fecha ao clicar fora | o do Menu modal (`menu::modal_backdrop`) |
//!
//! ```ignore
//! FanMenu::new("add")
//!     .item(RadialMenuItem::new("File").icon(IconName::FileText).on_click(|_, _| {}))
//!     .item(RadialMenuItem::new("Image").icon(IconName::Image).on_click(|_, _| {}));
//! ```

use std::cell::Cell;
use std::collections::HashMap;
use std::f32::consts::{PI, TAU};
use std::rc::Rc;
use std::time::Instant;

use crate::base_popup::{NestedPopup, Popup, PopupReference};
use crate::button::{Button, ButtonSize, ButtonVariant};
use crate::icon::{Icon, IconName};
use crate::kit::{
    App, Bounds, ClickEvent, Context, ElementId, Entity, FocusHandle, InteractiveElement as _,
    IntoElement, MouseButton, ParentElement as _, Pixels, Point, RenderOnce, Role, SharedString,
    Size, StatefulInteractiveElement as _, Styled as _, Transformation, WeakEntity, Window,
    base::TestSupportExt as _, base::actions::Cancel, canvas, div, point,
    prelude::FluentBuilder as _, px, radians,
};
use crate::menu::{OpenContext, modal_backdrop};
use crate::popup::{Align, COLLISION_PADDING, Side, anchor};
use crate::radial_menu::{
    Activate, CONTEXT, Handler, Leave, OpenChangeHandler, RadialMenuItem, SelectFirst, SelectLast,
    SelectNext, SelectPrevious, circle,
};
use crate::style::{FloatingPaint, cubic_bezier, ease, paint_floating_shape};
use crate::theme::{ActiveTheme as _, Theme, with_alpha};
use crate::tooltip::Tooltip;

/// O quanto a mola passa do lugar ([`spring`]).
const OVERSHOOT: f32 = 1.1;
/// Os passos de meia volta (5° cada) ao procurar para onde abrir.
const TURNS: i32 = 36;
/// A folga, em px, para dizer que o leque cabe.
const FITS: f32 = 0.5;
/// Raio do botão e de cada bola.
const RADIUS: f32 = ButtonSize::IconXl.metrics().height / 2.;
/// Do centro do botão ao centro de cada bola.
const DISTANCE: f32 = 60.;
/// O ângulo entre duas bolas vizinhas.
const STEP: f32 = 58. * PI / 180.;
/// O menor vão entre duas bolas paradas. É também o alcance do líquido: a essa
/// distância uma bola já não deforma a outra.
const GAP: f32 = 18.;
/// `[&_svg]:opacity-80` do Button.
const ICON_OPACITY: f32 = 0.8;

const OPEN: f32 = 350.;
const CLOSE: f32 = 170.;
/// Entre a saída de uma bola e a da seguinte, e o máximo da primeira à última.
const STAGGER: f32 = 45.;
const STAGGER_TOTAL: f32 = 180.;
/// O ícone aparece com a bola quase no lugar, e some antes de ela se fundir.
const ICON_DELAY: f32 = 130.;
const ICON_IN: f32 = 120.;
const ICON_OUT: f32 = 80.;
const TURN: f32 = 200.;

// ------------------------------------------------------------------ o líquido

/// Uma bola: o centro e o quanto ela se funde às outras.
#[derive(Clone, Copy)]
struct Drop {
    x: f32,
    y: f32,
    reach: f32,
}

impl Drop {
    /// Saindo do botão, a fusão cresce com a distância: no centro dele, a bola
    /// some sem inchar o botão.
    fn new(x: f32, y: f32) -> Self {
        let t = (x.hypot(y) / RADIUS).min(1.);
        Self {
            x,
            y,
            reach: GAP * t * t * (3. - 2. * t),
        }
    }

    fn distance(self, x: f32, y: f32) -> f32 {
        (x - self.x).hypot(y - self.y) - RADIUS
    }
}

/// A área dentro da curva, negativa se ela dá a volta ao contrário.
fn area(curve: &[(f32, f32)]) -> f32 {
    let next = curve.iter().cycle().skip(1);
    let twice: f32 = curve
        .iter()
        .zip(next)
        .map(|(a, b)| a.0 * b.1 - b.0 * a.1)
        .sum();
    twice / 2.
}

/// O líquido numa grade, para tirar dele os contornos.
struct Field {
    origin: (f32, f32),
    width: usize,
    height: usize,
    values: Vec<f32>,
}

/// O lado de um quadrado da grade, em px. A curva entre os pontos é
/// interpolada: numa bola, o erro fica abaixo de 0,03 px.
const CELL: f32 = 2.;
/// O menor vão que se desenha dentro do líquido, em px².
const SPECK: f32 = 40.;

impl Field {
    fn new(drops: &[Drop]) -> Self {
        let edge = RADIUS + GAP / 4. + 2. * CELL;
        let (mut from, mut to) = ((-edge, -edge), (edge, edge));
        for drop in drops {
            from = (from.0.min(drop.x - edge), from.1.min(drop.y - edge));
            to = (to.0.max(drop.x + edge), to.1.max(drop.y + edge));
        }
        let width = ((to.0 - from.0) / CELL).ceil() as usize + 1;
        let height = ((to.1 - from.1) / CELL).ceil() as usize + 1;
        let at = |i: usize, j: usize| (from.0 + i as f32 * CELL, from.1 + j as f32 * CELL);
        // A distância até a bola mais perto, e até o líquido: a união suave.
        let mut near: Vec<f32> = (0..height)
            .flat_map(|j| (0..width).map(move |i| (i, j)))
            .map(|(i, j)| {
                let (x, y) = at(i, j);
                x.hypot(y) - RADIUS
            })
            .collect();
        let mut values = near.clone();
        // Uma bola só muda o que está ao alcance dela.
        let reach = RADIUS + GAP + CELL;
        let span = |center: f32, from: f32, count: usize| {
            let first = ((center - reach - from) / CELL).floor().max(0.) as usize;
            let last = ((center + reach - from) / CELL).ceil().max(0.) as usize;
            first.min(count)..(last + 1).min(count)
        };
        for drop in drops {
            for j in span(drop.y, from.1, height) {
                for i in span(drop.x, from.0, width) {
                    let (x, y) = at(i, j);
                    let own = drop.distance(x, y);
                    let ix = j * width + i;
                    let blend = if drop.reach > 0.01 {
                        (drop.reach - (values[ix] - own).abs()).max(0.) / drop.reach
                    } else {
                        0.
                    };
                    near[ix] = near[ix].min(own);
                    // Muitas bolas juntas não incham mais do que duas.
                    values[ix] = (values[ix].min(own) - blend * blend * drop.reach / 4.)
                        .max(near[ix] - GAP / 4.);
                }
            }
        }
        Self {
            origin: from,
            width,
            height,
            values,
        }
    }

    /// As curvas fechadas em que o líquido está a `level` da borda (negativo:
    /// por dentro).
    fn curves(&self, level: f32) -> Vec<Vec<(f32, f32)>> {
        // Cada lado de quadrado cruzado leva ao próximo (`true`: lado vertical).
        type Edge = (usize, usize, bool);
        let at = |i: usize, j: usize| self.values[j * self.width + i] - level;
        let mut next: HashMap<Edge, Edge> = HashMap::new();
        let mut order: Vec<Edge> = Vec::new();
        for j in 0..self.height - 1 {
            for i in 0..self.width - 1 {
                let corners = [at(i, j), at(i + 1, j), at(i + 1, j + 1), at(i, j + 1)];
                let inside = corners.map(|value| value < 0.);
                if inside == [true; 4] || inside == [false; 4] {
                    continue;
                }
                let edges = [
                    (i, j, false),
                    (i + 1, j, true),
                    (i, j + 1, false),
                    (i, j, true),
                ];
                // De onde o contorno do quadrado sai do líquido até onde volta.
                for side in 0..4 {
                    if inside[side] && !inside[(side + 1) % 4] {
                        // Dois cantos opostos dentro: ou se ligam pelo meio do
                        // quadrado, ou são duas bolas que já se separaram.
                        let apart = inside[(side + 2) % 4]
                            && !inside[(side + 3) % 4]
                            && corners.iter().sum::<f32>() >= 0.;
                        let back = (1..4)
                            .map(|step| if apart { side + 4 - step } else { side + step } % 4)
                            .find(|side| !inside[*side] && inside[(*side + 1) % 4]);
                        if let Some(back) = back {
                            next.insert(edges[side], edges[back]);
                            order.push(edges[side]);
                        }
                    }
                }
            }
        }
        let place = |(i, j, vertical): Edge| {
            let from = at(i, j);
            let to = if vertical { at(i, j + 1) } else { at(i + 1, j) };
            let t = from / (from - to);
            let (dx, dy) = if vertical { (0., t) } else { (t, 0.) };
            (
                self.origin.0 + (i as f32 + dx) * CELL,
                self.origin.1 + (j as f32 + dy) * CELL,
            )
        };
        let mut curves = Vec::new();
        for start in order {
            let mut curve = Vec::new();
            let mut edge = start;
            while let Some(to) = next.remove(&edge) {
                curve.push(place(edge));
                edge = to;
            }
            // Um vão fechado no meio do líquido dá a volta ao contrário. Quase
            // sumindo, ele pareceria uma sujeira.
            let size = area(&curve);
            if size > 0. || size < -SPECK {
                curves.push(curve);
            }
        }
        curves
    }
}

// ------------------------------------------------------------------ o leque

#[derive(Clone, Copy)]
struct Layout {
    count: usize,
    step: f32,
    distance: f32,
}

impl Layout {
    fn new(count: usize) -> Self {
        // Cabem seis em volta do botão; com mais, a volta inteira cresce.
        let step = STEP.min(TAU / count.max(1) as f32);
        Self {
            count,
            step,
            distance: Self::reach(step),
        }
    }

    /// Do centro do botão às bolas, para as vizinhas ficarem a [`GAP`].
    fn reach(step: f32) -> f32 {
        DISTANCE.max((RADIUS + GAP / 2.) / (step / 2.).sin())
    }

    /// O lugar da bola `ix`, com o leque virado para `angle` (0: para cima).
    fn place(self, ix: usize, angle: f32) -> (f32, f32) {
        let first = angle - self.step * (self.count.max(1) - 1) as f32 / 2.;
        let (sin, cos) = (first + ix as f32 * self.step).sin_cos();
        (sin * self.distance, -cos * self.distance)
    }

    /// Num canto da janela só há um quarto de volta: o leque estreita, e as
    /// bolas vão mais longe para não se tocarem.
    fn narrow(self) -> Self {
        let step = self
            .step
            .min(PI / 2. / self.count.saturating_sub(1).max(1) as f32);
        Self {
            step,
            distance: Self::reach(step),
            ..self
        }
    }

    /// Quanto a pior bola passa da margem da janela, parada, ou da própria
    /// janela no ponto mais longe da mola.
    fn outside(self, angle: f32, center: Point<Pixels>, viewport: Size<Pixels>) -> f32 {
        let (x, y) = (f32::from(center.x), f32::from(center.y));
        let (width, height) = (f32::from(viewport.width), f32::from(viewport.height));
        (0..self.count)
            .flat_map(|ix| {
                let (dx, dy) = self.place(ix, angle);
                [(1., RADIUS + COLLISION_PADDING), (OVERSHOOT, RADIUS)].map(|(out, edge)| {
                    let (x, y) = (x + dx * out, y + dy * out);
                    (edge - x)
                        .max(x + edge - width)
                        .max(edge - y)
                        .max(y + edge - height)
                })
            })
            .fold(0_f32, f32::max)
    }

    /// Como abrir com o botão em `center`: para `wanted`, ou para o lado mais
    /// perto dele em que tudo cabe na janela.
    fn fit(self, wanted: f32, center: Point<Pixels>, viewport: Size<Pixels>) -> (Self, f32) {
        let mut best = ((self, wanted), self.outside(wanted, center, viewport));
        let turns = (0..=TURNS).flat_map(|turn| [turn, -turn]);
        for layout in [self, self.narrow()] {
            for turn in turns.clone() {
                if best.1 <= FITS {
                    return best.0;
                }
                let angle = wanted + turn as f32 * PI / TURNS as f32;
                let out = layout.outside(angle, center, viewport);
                if out < best.1 - 0.5 {
                    best = ((layout, angle), out);
                }
            }
        }
        best.0
    }
}

// ------------------------------------------------------------------ estado

/// Uma bola num instante: 0 no botão, 1 no lugar; e a opacidade do ícone.
#[derive(Clone, Copy, Default)]
struct Ball {
    out: f32,
    icon: f32,
}

struct Fan {
    open: bool,
    /// O começo do movimento de agora; `None`, parado.
    moving: Option<Instant>,
    /// De onde cada parte saiu: abrir no meio do fechamento não salta.
    from: Vec<Ball>,
    turn_from: f32,
    angle: f32,
    /// O leque estreito de um canto da janela.
    narrow: bool,
    focus: FocusHandle,
    previous: Option<FocusHandle>,
    highlighted: Option<usize>,
    /// Aberto pelo teclado: a primeira ação começa destacada.
    highlight_first: bool,
    /// O que cada ação faz (`None`: desabilitada), só com o leque aberto.
    actions: Vec<Option<Handler>>,
    trigger: Rc<Cell<Option<Bounds<Pixels>>>>,
    /// Aberto dentro de um popover, um clique numa ação não é fora dele.
    _nested: Option<NestedPopup>,
}

fn stagger(count: usize) -> f32 {
    STAGGER.min(STAGGER_TOTAL / count.saturating_sub(1).max(1) as f32)
}

fn tween(from: f32, to: f32, elapsed: f32, duration: f32, curve: fn(f32) -> f32) -> f32 {
    from + (to - from) * curve((elapsed / duration).clamp(0., 1.))
}

/// Passa um pouco do lugar e volta.
fn spring(t: f32) -> f32 {
    cubic_bezier(0.34, 1.56, 0.64, 1., t)
}

impl Fan {
    fn new(cx: &mut App) -> Self {
        Self {
            open: false,
            moving: None,
            from: Vec::new(),
            turn_from: 0.,
            angle: 0.,
            narrow: false,
            focus: cx.focus_handle(),
            previous: None,
            highlighted: None,
            highlight_first: false,
            actions: Vec::new(),
            trigger: Rc::default(),
            _nested: None,
        }
    }

    fn elapsed(&self) -> Option<f32> {
        self.moving
            .map(|start| crate::clock::since(start).as_secs_f32() * 1000.)
    }

    fn duration(&self, count: usize) -> f32 {
        if self.open {
            OPEN + stagger(count) * count.saturating_sub(1) as f32
        } else {
            CLOSE.max(TURN)
        }
    }

    fn ball(&self, ix: usize, count: usize) -> Ball {
        let to = if self.open { 1. } else { 0. };
        let Some(elapsed) = self.elapsed() else {
            return Ball { out: to, icon: to };
        };
        let from = self.from.get(ix).copied().unwrap_or_default();
        if self.open {
            let elapsed = elapsed - stagger(count) * ix as f32;
            Ball {
                out: tween(from.out, to, elapsed, OPEN, spring),
                icon: tween(from.icon, to, elapsed - ICON_DELAY, ICON_IN, ease),
            }
        } else {
            Ball {
                out: tween(from.out, to, elapsed, CLOSE, ease),
                icon: tween(from.icon, to, elapsed, ICON_OUT, ease),
            }
        }
    }

    /// O quanto o "+" virou "×".
    fn turn(&self) -> f32 {
        let to = if self.open { 1. } else { 0. };
        self.elapsed()
            .map_or(to, |elapsed| tween(self.turn_from, to, elapsed, TURN, ease))
    }

    fn set_open(
        &mut self,
        open: bool,
        layout: Layout,
        wanted: f32,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        if self.open == open {
            return false;
        }
        let from = (0..layout.count)
            .map(|ix| self.ball(ix, layout.count))
            .collect();
        let turn = self.turn();
        let resting = self.moving.is_none();
        self.from = from;
        self.turn_from = turn;
        self.open = open;
        self.highlighted = None;
        self.moving = (!cx.reduce_motion()).then(crate::clock::instant);
        if open {
            // No meio do fechamento, as bolas voltam para onde estavam.
            if resting {
                self.angle = wanted;
                self.narrow = false;
            }
            self.keep_inside(layout, wanted, window);
            self._nested = Some(NestedPopup::register(cx));
            self.previous = window.focused(cx);
            self.focus.focus(window, cx);
        } else {
            self.actions.clear();
            self._nested = None;
            let previous = self.previous.take();
            if self.focus.contains_focused(window, cx) {
                match previous {
                    Some(previous) => previous.focus(window, cx),
                    None => window.blur(cx),
                }
            }
        }
        cx.notify();
        true
    }

    /// Vira o leque se, onde o botão está agora, ele não cabe mais: a janela
    /// mudou, o botão andou ou há outras ações.
    fn keep_inside(&mut self, layout: Layout, wanted: f32, window: &Window) {
        let Some(trigger) = self.trigger.get() else {
            return;
        };
        let (center, viewport) = (trigger.center(), window.viewport_size());
        let current = if self.narrow { layout.narrow() } else { layout };
        if current.outside(self.angle, center, viewport) > FITS {
            let (fitted, angle) = layout.fit(wanted, center, viewport);
            self.angle = angle;
            self.narrow = fitted.step < layout.step;
        }
    }

    fn step(&mut self, forward: bool, cx: &mut Context<Self>) {
        let enabled: Vec<usize> = self.enabled().collect();
        let last = enabled.len().saturating_sub(1);
        let at = self
            .highlighted
            .and_then(|ix| enabled.iter().position(|other| *other == ix));
        let next = match at {
            None if forward => 0,
            None => last,
            Some(at) if forward => (at + 1) % enabled.len(),
            Some(at) => at.checked_sub(1).unwrap_or(last),
        };
        self.highlight(enabled.get(next).copied(), cx);
    }

    fn enabled(&self) -> impl DoubleEndedIterator<Item = usize> + '_ {
        self.actions
            .iter()
            .enumerate()
            .filter(|(_, action)| action.is_some())
            .map(|(ix, _)| ix)
    }

    fn highlight(&mut self, ix: Option<usize>, cx: &mut Context<Self>) {
        if self.highlighted != ix {
            self.highlighted = ix;
            cx.notify();
        }
    }
}

// ------------------------------------------------------------------ FanMenu

/// Um botão redondo que se divide num leque de ações.
#[derive(IntoElement)]
pub struct FanMenu {
    id: ElementId,
    items: Vec<RadialMenuItem>,
    side: Side,
    icon: IconName,
    label: SharedString,
    close_label: SharedString,
    disabled: bool,
    on_open_change: Option<OpenChangeHandler>,
}

impl FanMenu {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            items: Vec::new(),
            side: Side::Top,
            icon: IconName::Plus,
            label: "Actions".into(),
            close_label: "Close".into(),
            disabled: false,
            on_open_change: None,
        }
    }

    /// Mais uma ação, da esquerda para a direita (no sentido do relógio).
    pub fn item(mut self, item: RadialMenuItem) -> Self {
        self.items.push(item);
        self
    }

    pub fn items(mut self, items: impl IntoIterator<Item = RadialMenuItem>) -> Self {
        self.items.extend(items);
        self
    }

    /// Para onde o leque abre (padrão: para cima). Sem espaço na janela, ele
    /// vira para o lado mais perto em que cabe.
    pub fn side(mut self, side: Side) -> Self {
        self.side = side;
        self
    }

    /// O ícone do botão (padrão: `Plus`), que gira 45° ao abrir.
    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = icon;
        self
    }

    /// O nome do botão para o leitor de tela (padrão: "Actions").
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
        self
    }

    /// O nome do botão com o leque aberto (padrão: "Close").
    pub fn close_label(mut self, label: impl Into<SharedString>) -> Self {
        self.close_label = label.into();
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn on_open_change(
        mut self,
        handler: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_open_change = Some(Rc::new(handler));
        self
    }
}

type SetOpen = Rc<dyn Fn(bool, &mut Window, &mut App)>;

/// Um botão redondo, sem fundo próprio: quem o pinta é o líquido. O do meio é
/// `Link`, sem fundo nem no hover, que recortaria um disco no líquido.
fn round(id: ElementId) -> Button {
    Button::new(id)
        .variant(ButtonVariant::Ghost)
        .size(ButtonSize::IconXl)
        .radius(f32::INFINITY)
}

/// O ícone do botão, no meio dele. Gira, o que o [`Button::icon`] não faz.
fn sign(icon: IconName, turn: f32, theme: &Theme) -> impl IntoElement {
    let icon = Icon::new(icon)
        .size(ButtonSize::IconXl.metrics().icon_size)
        .color(with_alpha(theme.foreground, ICON_OPACITY))
        .with_transformation(Transformation::rotate(radians(turn * PI / 4.)));
    div()
        .absolute()
        .inset_0()
        .flex()
        .items_center()
        .justify_center()
        .child(icon)
}

/// O desenho de uma ação, igual ao do botão dela.
fn face(item: RadialMenuItem, theme: &Theme) -> impl IntoElement {
    let icon = item.icon.filter(|_| item.content.is_none()).map(|icon| {
        Icon::new(icon)
            .size(ButtonSize::IconXl.metrics().icon_size)
            .color(with_alpha(theme.foreground, ICON_OPACITY))
    });
    div()
        .size_full()
        .flex()
        .items_center()
        .justify_center()
        .when(item.disabled, |this| this.opacity(0.64))
        .children(icon)
        .children(item.content)
}

/// Pinta o líquido, com o botão no meio do elemento.
fn paint_liquid(drops: Vec<Drop>, theme: Theme) -> impl IntoElement {
    canvas(
        |_, _, _| {},
        move |bounds: Bounds<Pixels>, _, window, _| {
            let center = bounds.center();
            let field = (!drops.is_empty()).then(|| Field::new(&drops));
            let curves = |level: f32| -> Vec<Vec<Point<Pixels>>> {
                // Fechado, é só o círculo.
                field
                    .as_ref()
                    .map_or_else(|| vec![circle(RADIUS + level)], |field| field.curves(level))
                    .into_iter()
                    .map(|curve| {
                        curve
                            .into_iter()
                            .map(|(x, y)| point(center.x + px(x), center.y + px(y)))
                            .collect()
                    })
                    .collect()
            };
            paint_floating_shape(
                FloatingPaint::new(&theme),
                &curves(0.),
                &curves(-0.5),
                window,
            );
        },
    )
    .absolute()
    .size_full()
}

/// O GPUI também clica quando outro botão é solto com o esquerdo apertado.
fn is_press(event: &ClickEvent) -> bool {
    match event {
        ClickEvent::Mouse(click) => click.up.button == MouseButton::Left,
        _ => true,
    }
}

/// Fecha o leque e faz a ação `ix`.
fn choose(fan: &WeakEntity<Fan>, ix: usize, set: &SetOpen, window: &mut Window, cx: &mut App) {
    let action = fan
        .upgrade()
        .and_then(|fan| fan.read(cx).actions.get(ix).cloned().flatten());
    if let Some(action) = action {
        set(false, window, cx);
        action(window, cx);
    }
}

impl RenderOnce for FanMenu {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let id = self.id;
        let fan = window.use_keyed_state((id.clone(), "fan"), cx, |_, cx| Fan::new(cx));
        let layout = Layout::new(self.items.len());
        let wanted = match self.side {
            Side::Top => 0.,
            Side::Right => PI / 2.,
            Side::Bottom => PI,
            Side::Left => -PI / 2.,
        };
        let set: SetOpen = Rc::new({
            let fan = fan.downgrade();
            let notify = self.on_open_change;
            move |open, window, cx| {
                let changed =
                    fan.update(cx, |fan, cx| fan.set_open(open, layout, wanted, window, cx));
                if changed.unwrap_or(false)
                    && let Some(notify) = &notify
                {
                    notify(open, window, cx);
                }
            }
        });
        // Desabilitado com o leque aberto: ele fecha.
        if self.disabled && fan.read(cx).open {
            let set = set.clone();
            window.defer(cx, move |window, cx| set(false, window, cx));
        }

        let reduce = cx.reduce_motion();
        fan.update(cx, |fan, _| {
            if reduce
                || fan
                    .elapsed()
                    .is_some_and(|elapsed| elapsed >= fan.duration(layout.count))
            {
                fan.moving = None;
            }
            if fan.open {
                fan.keep_inside(layout, wanted, window);
                fan.actions = self
                    .items
                    .iter()
                    .map(|item| {
                        (!item.disabled).then(|| {
                            item.on_click
                                .clone()
                                .unwrap_or_else(|| Rc::new(|_: &mut Window, _: &mut App| {}))
                        })
                    })
                    .collect();
                if fan
                    .highlighted
                    .is_some_and(|ix| !fan.enabled().any(|other| other == ix))
                {
                    fan.highlighted = None;
                }
                if std::mem::take(&mut fan.highlight_first) {
                    let selected = self.items.iter().position(|item| item.selected);
                    let first = fan.enabled().find(|ix| Some(*ix) == selected);
                    let first = first.or_else(|| fan.enabled().next());
                    fan.highlighted = first;
                }
            }
        });
        let state = fan.read(cx);
        let (open, moving, turn) = (state.open, state.moving.is_some(), state.turn());
        let trigger_box = state.trigger.clone();
        let layout = if state.narrow {
            layout.narrow()
        } else {
            layout
        };
        if moving {
            window.request_animation_frame();
        }

        // O botão do lugar: fica no layout e tem o foco. Aberto, o leque desenha
        // outro igual por cima.
        let reference = window
            .use_keyed_state((id.clone(), "reference"), cx, |_, _| PopupReference::new())
            .read(cx)
            .clone();
        let toggle = set.clone();
        let keyboard = fan.downgrade();
        let button = round((id.clone(), "trigger").into())
            .variant(ButtonVariant::Link)
            .accessibility_label(self.label.clone())
            .disabled(self.disabled)
            .expanded(open)
            .on_click(move |event, window, cx| {
                if !is_press(event) {
                    return;
                }
                let open = keyboard.upgrade().is_some_and(|fan| fan.read(cx).open);
                toggle(!open, window, cx);
                if !open && event.is_keyboard() {
                    keyboard
                        .update(cx, |fan, _| fan.highlight_first = true)
                        .ok();
                }
            });
        let trigger = div()
            .relative()
            .flex_shrink_0()
            .size(px(2. * RADIUS))
            .when(self.disabled, |this| this.opacity(0.64))
            .child(
                canvas(
                    move |bounds, window, _| {
                        // Aberto, o leque acompanha o botão.
                        if trigger_box.replace(Some(bounds)) != Some(bounds) && open {
                            window.request_animation_frame();
                        }
                    },
                    |_, _, _, _| {},
                )
                .absolute()
                .size_full(),
            )
            .child(paint_liquid(Vec::new(), theme))
            // Aberto, a caixa contra a qual o leque se posiciona: a do botão, e não
            // a do lugar que o pai lhe deu, que pode ser mais larga.
            .when(open || moving, |this| this.child(reference.measure()))
            // A tecla que escolheu uma ação, ainda apertada, não abre de novo.
            .capture_key_down(|event, _, cx| {
                if event.is_held {
                    cx.stop_propagation();
                }
            })
            .child(button)
            .child(sign(self.icon, turn, &theme))
            .children(crate::probe::here_interactive(
                || crate::probe::key(&id, "fan-trigger"),
                "fan-trigger",
                crate::probe::square(),
                Some(if open { 1. } else { 0. }),
            ))
            .when(open, |this| this.child(modal_backdrop(window, None)));

        // O leque cabe num quadrado com o botão no meio.
        let half = layout.distance * OVERSHOOT + RADIUS + GAP;
        let popup = Popup::new(id.clone(), trigger)
            .flex()
            .reference(reference)
            .anchor(anchor(Side::Bottom, Align::Center))
            .offset(px(-half - RADIUS))
            // Preso ao botão, mesmo que passe da janela.
            .margin(px(-2. * half))
            .pass_pointer(!open);
        if !open && !moving {
            return popup;
        }
        popup.content(render_fan(
            FanContent {
                id,
                items: self.items,
                layout,
                half,
                icon: self.icon,
                label: self.label,
                close_label: self.close_label,
            },
            &fan,
            set,
            &theme,
            window,
            cx,
        ))
    }
}

struct FanContent {
    id: ElementId,
    items: Vec<RadialMenuItem>,
    layout: Layout,
    half: f32,
    icon: IconName,
    label: SharedString,
    close_label: SharedString,
}

fn render_fan(
    content: FanContent,
    entity: &Entity<Fan>,
    set: SetOpen,
    theme: &Theme,
    window: &Window,
    cx: &mut App,
) -> impl IntoElement {
    let FanContent {
        id,
        items,
        layout,
        half,
        icon,
        label,
        close_label,
    } = content;
    let fan = entity.downgrade();
    let state = entity.read(cx);
    let (open, moving) = (state.open, state.moving.is_some());
    let (turn, highlighted) = (state.turn(), state.highlighted);
    let focus = state.focus.clone();
    let focused = focus.is_focused(window);
    let balls: Vec<(Ball, (f32, f32))> = (0..layout.count)
        .map(|ix| {
            let ball = state.ball(ix, layout.count);
            let (x, y) = layout.place(ix, state.angle);
            (ball, (x * ball.out, y * ball.out))
        })
        .collect();
    let drops = balls.iter().map(|(_, (x, y))| Drop::new(*x, *y)).collect();
    let spots: Vec<(f32, f32)> = [(0., 0.)]
        .into_iter()
        .chain(balls.iter().map(|(_, spot)| *spot))
        .collect();

    let choice = items.iter().any(|item| item.selected);
    let buttons = items
        .into_iter()
        .zip(&balls)
        .enumerate()
        .map(|(ix, (item, (ball, (x, y))))| {
            // Com o nome: outra ação que chega ao mesmo lugar não herda o aperto.
            let button_id: ElementId = (id.clone(), format!("action-{ix}-{}", item.label)).into();
            let current = highlighted == Some(ix);
            let ball_at = div()
                .absolute()
                .left(px(half + x - RADIUS))
                .top(px(half + y - RADIUS))
                .size(px(2. * RADIUS))
                .opacity(ball.icon);
            // Fechando, só o desenho: o clique é de quem está embaixo.
            if !open {
                return ball_at.child(face(item, theme));
            }
            let button = round(button_id.clone())
                .mouse_only()
                .menu_item(focused && current, choice.then_some(item.selected))
                .pressed(current || highlighted.is_none() && item.selected)
                .disabled(item.disabled)
                .accessibility_label(item.label.clone())
                .map(|this| match (item.content, item.icon) {
                    (Some(content), _) => this.child(content),
                    (None, Some(icon)) => this.icon(icon),
                    (None, None) => this,
                })
                .on_click({
                    let (fan, set) = (fan.clone(), set.clone());
                    move |event, window, cx| {
                        if is_press(event) {
                            choose(&fan, ix, &set, window, cx);
                        }
                    }
                });
            ball_at
                .child(
                    Tooltip::new((button_id, "tooltip"), button)
                        .content(item.label)
                        .disabled(moving),
                )
                .children(crate::probe::here_interactive(
                    || crate::probe::key(&id, &format!("action-{ix}")),
                    "fan-action",
                    crate::probe::square(),
                    Some(if current { 1. } else { 0. }),
                ))
        });
    let buttons: Vec<_> = buttons.collect();

    let act = |f: fn(&mut Fan, &mut Context<Fan>)| {
        let fan = fan.clone();
        move |cx: &mut App| {
            fan.update(cx, f).ok();
        }
    };
    let next = act(|fan, cx| fan.step(true, cx));
    let previous = act(|fan, cx| fan.step(false, cx));
    let first = act(|fan, cx| {
        let first = fan.enabled().next();
        fan.highlight(first, cx);
    });
    let last = act(|fan, cx| {
        let last = fan.enabled().next_back();
        fan.highlight(last, cx);
    });
    let close = {
        let set = set.clone();
        move |window: &mut Window, cx: &mut App| set(false, window, cx)
    };
    let (on_leave, on_outside, on_press) = (close.clone(), close.clone(), close.clone());
    let toggled = fan.clone();
    let center = Rc::new(Cell::new(Point::default()));
    let measured = center.clone();

    let body = div()
        .id((id.clone(), "fan-popup"))
        .test_support()
        .relative()
        .size(px(2. * half))
        .child(
            canvas(
                move |bounds, _, _| measured.set(bounds.center()),
                |_, _, _, _| {},
            )
            .absolute()
            .size_full(),
        )
        .child(paint_liquid(drops, *theme))
        .children(buttons)
        .when(open, |this| {
            this.role(Role::Menu)
                .aria_label(label.clone())
                .key_context(CONTEXT)
                .track_focus(&focus)
                .on_action(|_: &OpenContext, _, _| {})
                .on_action(move |_: &SelectNext, _, cx| next(cx))
                .on_action(move |_: &SelectPrevious, _, cx| previous(cx))
                .on_action(move |_: &SelectFirst, _, cx| first(cx))
                .on_action(move |_: &SelectLast, _, cx| last(cx))
                .on_action({
                    let (fan, set) = (fan.clone(), set.clone());
                    move |_: &Activate, window, cx| {
                        let current = fan.upgrade().and_then(|fan| fan.read(cx).highlighted);
                        if let Some(ix) = current {
                            choose(&fan, ix, &set, window, cx);
                        }
                    }
                })
                .on_action(move |_: &Leave, window, cx| on_leave(window, cx))
                .on_mouse_down_out(move |_, window, cx| on_outside(window, cx))
                // Entre as bolas também é fora. Na captura: o foco não sai do
                // leque, e os cantos da caixa de um botão não são dele.
                .capture_any_mouse_down(move |event, window, cx| {
                    window.prevent_default();
                    let at = event.position - center.get();
                    let (x, y) = (f32::from(at.x), f32::from(at.y));
                    if spots
                        .iter()
                        .all(|spot| (x - spot.0).hypot(y - spot.1) > RADIUS)
                    {
                        cx.stop_propagation();
                        on_press(window, cx);
                    }
                })
        })
        .child(
            div()
                .absolute()
                .left(px(half - RADIUS))
                .top(px(half - RADIUS))
                .size(px(2. * RADIUS))
                // Fechando, o clique é do botão do lugar.
                .when(open, |this| {
                    this.child(
                        round((id.clone(), "close").into())
                            .variant(ButtonVariant::Link)
                            .mouse_only()
                            .accessibility_label(close_label)
                            .menu_item(false, None)
                            .on_click(move |event, window, cx| {
                                // Dois cliques antes do próximo quadro: fecha e abre.
                                let open = toggled.upgrade().is_some_and(|fan| fan.read(cx).open);
                                if is_press(event) {
                                    set(!open, window, cx);
                                }
                            }),
                    )
                })
                .child(sign(icon, turn, theme))
                .children(
                    open.then(|| {
                        crate::probe::here_interactive(
                            || crate::probe::key(&id, "fan-close"),
                            "fan-close",
                            crate::probe::square(),
                            None,
                        )
                    })
                    .flatten(),
                ),
        );
    // O Esc do popover do Kit.
    div()
        .key_context("Popover")
        .on_action(move |_: &Cancel, window, cx| close(window, cx))
        .child(body)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn drops(layout: Layout, out: f32) -> Vec<Drop> {
        (0..layout.count)
            .map(|ix| {
                let (x, y) = layout.place(ix, 0.);
                Drop::new(x * out, y * out)
            })
            .collect()
    }

    /// Paradas, as bolas são círculos perfeitos e não se tocam.
    #[test]
    fn at_rest_every_ball_is_a_circle() {
        for count in 0..=30 {
            let layout = Layout::new(count);
            let curves = Field::new(&drops(layout, 1.)).curves(0.);
            assert_eq!(curves.len(), count + 1, "{count}");
            for curve in &curves {
                let size = curve.len() as f32;
                let x = curve.iter().map(|p| p.0).sum::<f32>() / size;
                let y = curve.iter().map(|p| p.1).sum::<f32>() / size;
                let center = (0..count)
                    .map(|ix| layout.place(ix, 0.))
                    .chain([(0., 0.)])
                    .min_by(|a, b| {
                        let away = |p: &(f32, f32)| (p.0 - x).hypot(p.1 - y);
                        away(a).total_cmp(&away(b))
                    })
                    .unwrap();
                for (px, py) in curve {
                    let away = (px - center.0).hypot(py - center.1);
                    assert!((away - RADIUS).abs() < 0.05, "{count}: {away}");
                }
            }
        }
    }

    /// Saindo, elas ficam presas ao botão; no começo e no fim não o incham.
    #[test]
    fn on_the_way_the_liquid_is_one_piece() {
        let layout = Layout::new(3);
        let circle = PI * RADIUS * RADIUS;
        for (out, pieces) in [(0., 1), (0.3, 1), (0.6, 1), (1., 4)] {
            let curves = Field::new(&drops(layout, out)).curves(0.);
            assert_eq!(curves.len(), pieces, "{out}");
        }
        let start = Field::new(&drops(layout, 0.)).curves(0.);
        assert!((area(&start[0]) - circle).abs() < 5.);
        // Sem salto: um passo pequeno muda pouco a área.
        let total = |out: f32| -> f32 {
            let field = Field::new(&drops(layout, out));
            field.curves(0.).iter().map(|curve| area(curve)).sum()
        };
        let mut before = total(0.);
        for step in 1..=100 {
            let now = total(step as f32 / 100.);
            assert!((now - before).abs() < 160., "{step}: {before} → {now}");
            before = now;
        }
    }

    /// No canto, com muitas ações, o líquido nunca chega à borda da grade: as
    /// curvas fecham sozinhas.
    #[test]
    fn many_drops_stay_in_the_grid() {
        for count in [2, 7, 12, 30] {
            for layout in [Layout::new(count), Layout::new(count).narrow()] {
                for step in 0..=55 {
                    let out = step as f32 / 50.;
                    let field = Field::new(&drops(layout, out));
                    let (width, height) = (field.width, field.height);
                    for (at, value) in field.values.iter().enumerate() {
                        let (i, j) = (at % width, at / width);
                        if i == 0 || j == 0 || i == width - 1 || j == height - 1 {
                            assert!(*value > 0., "{count} ações, {out}: {value}");
                        }
                    }
                }
            }
        }
    }

    /// A curva da mola fica dentro do que o encaixe e o popup reservam.
    #[test]
    fn the_spring_stays_within_its_overshoot() {
        let far = (0..=1000).map(|t| spring(t as f32 / 1000.));
        assert!(far.fold(0., f32::max) <= OVERSHOOT);
    }

    /// Os casos da auditoria em que só um ângulo fora dos 45° serve.
    #[test]
    fn a_tight_place_still_finds_its_angle() {
        for (count, x, y, width, height) in [
            (7, 25., 170., 600., 400.),
            (2, 25., 45., 400., 120.),
            (3, 300., 85., 600., 400.),
            (1, 300., 85., 600., 400.),
        ] {
            let viewport = Size {
                width: px(width),
                height: px(height),
            };
            let center = point(px(x), px(y));
            let (layout, angle) = Layout::new(count).fit(0., center, viewport);
            // As bolas de verdade, no ponto mais longe da mola e paradas.
            let peak = (0..=100)
                .map(|t| spring(t as f32 / 100.))
                .fold(0., f32::max);
            for (out, margin) in [(peak, 0.), (1., COLLISION_PADDING)] {
                let edge = RADIUS + margin - 1.;
                for ix in 0..count {
                    let (dx, dy) = layout.place(ix, angle);
                    let (x, y) = (x + dx * out, y + dy * out);
                    let inside = x >= edge && y >= edge && x <= width - edge && y <= height - edge;
                    assert!(inside, "{count} ações, {out}: ({x}, {y})");
                }
            }
        }
    }

    #[test]
    fn the_fan_turns_to_where_it_fits() {
        let layout = Layout::new(3);
        let window = Size {
            width: px(600.),
            height: px(400.),
        };
        let fits = |x: f32, y: f32, (layout, angle): (Layout, f32)| {
            (0..3).all(|ix| {
                let (dx, dy) = layout.place(ix, angle);
                let (x, y) = (x + dx, y + dy);
                x >= RADIUS && y >= RADIUS && x <= 600. - RADIUS && y <= 400. - RADIUS
            })
        };
        for x in [25., 80., 300., 520., 575.] {
            for y in [25., 85., 200., 375.] {
                let fan = layout.fit(0., point(px(x), px(y)), window);
                assert!(fits(x, y, fan), "({x}, {y}): {}", fan.1);
            }
        }
        let middle = layout.fit(0., point(px(300.), px(200.)), window);
        assert_eq!((middle.0.step, middle.1), (layout.step, 0.));
    }
}
