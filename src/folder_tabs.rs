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
//!
//! Regras medidas no vídeo (faixa de 447 px com botões de 32):
//! - sem barra de rolagem; onde ainda há abas, a borda desbota e aparece uma
//!   seta. As duas coisas seguem a rolagem, não o tempo: o desbotado tem o
//!   tamanho do que já rolou, até 69 px, e a seta vai de 75% e transparente a
//!   100% nesse mesmo trecho;
//! - um clique anda a largura visível menos os dois desbotados (447 − 2 × 69 =
//!   309 px), em 400 ms com `cubic-bezier(.4, 0, 0, 1)`;
//! - ao chegar à ponta, a seta sob o ponteiro fica desligada e fraca, e só sai
//!   quando o ponteiro sai dela: um clique a mais não cai na aba de baixo;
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
#[allow(unused_imports)]
use crate::engine::prelude::*;
use crate::frame::{FolderColors, folder_colors};
use crate::icon::IconName;
use crate::kit::{
    AccessibleAction, AnyElement, App, BorderStyle, Bounds, ContentMask, Corners, Edges, ElementId,
    FocusHandle, FontWeight, Hsla, InteractiveElement, IntoElement, MouseExitEvent, MouseMoveEvent,
    ParentElement, Pixels, RenderOnce, Role, ScrollHandle, SharedString,
    StatefulInteractiveElement as _, StyleRefinement, Styled, Window, base::StyledExt as _, canvas,
    div, point, prelude::FluentBuilder as _, px, quad, size,
};
use crate::segmented_control::{ColorTransition, DISABLED_OPACITY, ITEM_GAP};
use crate::separator::{Orientation, Separator};
use crate::style::cubic_bezier;
use crate::tabs::{TabState, TabsPanel, TabsSize, TabsTab, tab_parts};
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
/// A seta desligada sob o ponteiro, na ponta.
const ARROW_HELD_OPACITY: f32 = 0.6;
/// A altura da linha entre duas abas.
const DIVIDER: f32 = 16.;

type ChangeHandler = Rc<dyn Fn(SharedString, &mut Window, &mut App)>;
type Activate = Rc<dyn Fn(usize, &mut Window, &mut App)>;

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
            style: StyleRefinement::default(),
        }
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
        keys.push(if !seen.insert(&tab.value) {
            format!("{}#{ix}", tab.value).into()
        } else {
            tab.value.clone()
        });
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
}

impl Reveal {
    fn new(key: SharedString, animate: bool) -> Self {
        Self {
            key,
            animate,
            measured: false,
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
}

impl FolderState {
    fn position(&self) -> f32 {
        -f32::from(self.scroll.offset().x)
    }

    /// `pixel`: metade de um pixel da tela, o menor movimento que conta.
    fn slide_to(&mut self, to: f32, animate: bool, pixel: f32, now: Instant) {
        let to = to.clamp(0., self.geometry.borrow().max);
        let from = self.position();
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
            Joint::Edge => radius,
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
    bar: Pixels,
    radius: Pixels,
    colors: FolderColors,
    scale: f32,
}

impl Folder {
    /// Tudo em pixels inteiros da tela: a aba, os pés e o painel são caixas
    /// separadas, e meio pixel entre duas vira um degrau na curva.
    fn new(bounds: Bounds<Pixels>, bar: f32, colors: FolderColors, scale: f32) -> Self {
        let whole = |x: Pixels| px((f32::from(x) * scale).round() / scale);
        Self {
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
        if right <= b.left() || left >= b.right() {
            return None;
        }
        let (left, right) = (self.snap(left), self.snap(right));
        let joint = |gap: Pixels| {
            if gap < px(MIN_GAP) {
                Joint::Edge
            } else {
                // Perto da borda, o pé e o canto do painel dividem a folga: um
                // por cima do outro, a curva acabava cortada.
                let half = f32::from(gap) / 2. * self.scale;
                Joint::Foot(self.radius.min(px(half.floor() / self.scale)))
            }
        };
        let joints = [joint(left - b.left()), joint(b.right() - right)];
        Some(TabShape {
            left: if joints[0] == Joint::Edge {
                b.left()
            } else {
                left
            },
            right: if joints[1] == Joint::Edge {
                b.right()
            } else {
                right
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
        window.paint_quad(quad(
            Bounds::new(b.origin, size(b.size.width, self.bar + r)),
            Corners {
                top_left: r,
                top_right: r,
                ..Default::default()
            },
            color(self.colors.bar),
            px(1.),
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
                top_left: top[0],
                top_right: top[1],
                bottom_left: self.radius,
                bottom_right: self.radius,
            },
            color(self.colors.panel),
            px(1.),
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
        let [at_left, at_right] = joints.map(|joint| joint == Joint::Edge);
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
        let cut = |clipped: bool| {
            if clipped {
                r.min((tab_width - r).max(zero))
            } else {
                r.min(tab_width / 2.)
            }
        };
        let body = quad(
            Bounds::from_corners(point(left, b.top()), point(right, join)),
            Corners {
                top_left: cut(at_left),
                top_right: cut(at_right),
                ..Default::default()
            },
            fill,
            Edges {
                top: width,
                left: width,
                right: width,
                bottom: zero,
            },
            stroke,
            BorderStyle::default(),
        );
        if ring.is_some() {
            // O contorno para onde os pés começam.
            let foot = |joint: Joint| match joint {
                Joint::Edge => join,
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
                if ring.is_none() {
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
        let bottom = b.top() + self.bar + self.radius;
        let mut column = |from: f32, to: f32, alpha: f32| {
            let (from, to) = (px(from / self.scale), px(to / self.scale));
            let (left, right) = if side == 0 {
                (b.left() + from, b.left() + to)
            } else {
                (b.right() - to, b.right() - from)
            };
            let (left, right) = (self.snap(left), self.snap(right));
            let middle = b.top() + self.bar;
            // Só o canto do painel tem a faixa por trás: no resto, ela
            // escureceria o painel por baixo dele.
            let corner = from < self.radius;
            let bar_bottom = if corner { bottom } else { middle };
            let mut part = |top: Pixels, bottom: Pixels, paint: fn(&Self, f32, &mut Window)| {
                let bounds = Bounds::from_corners(point(left, top), point(right, bottom));
                self.masked(bounds, window, |window| paint(self, alpha, window));
            };
            part(b.top(), bar_bottom, Self::paint_bar);
            part(middle, bottom, Self::paint_panel);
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

impl RenderOnce for FolderTabs {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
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

        // O valor, como na `Tabs`.
        let controlled = self.value.is_some();
        let stored = self.value.clone().or_else(|| state.read(cx).value.clone());
        let enabled_with =
            |value: &SharedString| values.iter().zip(&disabled).any(|(v, d)| v == value && !*d);
        let value = match stored {
            Some(value) if controlled || enabled_with(&value) => Some(value),
            _ => values
                .iter()
                .zip(&disabled)
                .find(|(_, d)| !**d)
                .map(|(v, _)| v.clone()),
        };
        let active = value
            .as_ref()
            .and_then(|value| values.iter().position(|v| v == value));
        let focused = items.focused_index(window);
        let tab_stop = items.tab_stop(focused.or(active).unwrap_or(0));
        let keyboard = window.last_input_was_keyboard();
        if lost_focus && let Some(handle) = tab_stop.map(|ix| handles[ix].clone()) {
            window.defer(cx, move |window, cx| handle.focus(window, cx));
        }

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
                let animate = state.had_active;
                state.active = value.clone();
                state.had_active = active.is_some();
                state.reveal = active.map(|ix| Reveal::new(keys[ix].clone(), animate));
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
            let kept = focused.filter(|_| keyboard).or(active).filter(|_| measured);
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
                    ..Reveal::new(kept.key.clone(), false)
                });
            }
            match &mut state.reveal {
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
            if state.advance(now) {
                window.request_animation_frame();
            }
            let position = state.position().clamp(0., geometry.max);
            if measured {
                state.kept = kept.map(|kept| Kept {
                    seen: kept.range.1 > position && kept.range.0 < position + kept.width,
                    ..kept
                });
            }
            Frame {
                position,
                max: geometry.max,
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

        // As setas. O lugar é o do último quadro: o layout arredonda cada medida
        // para a tela, e a conta em px erraria a beirada. Sem ele (a seta vai
        // aparecer agora), a conta serve.
        let distances = [position, max - position];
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
        let next_shown = [0, 1]
            .map(|side| with_arrows && (distances[side] > pixel || (shown[side] && over[side])));
        state.update(cx, |state, _| state.shown = next_shown);
        let labels = [self.arrow_labels.0.clone(), self.arrow_labels.1.clone()];
        let arrows: Vec<AnyElement> = [0, 1]
            .into_iter()
            .filter(|side| next_shown[*side])
            .map(|side| {
                let ended = distances[side] <= pixel;
                let progress = (distances[side] / fade).clamp(0., 1.);
                let (scale, opacity) = if ended {
                    (1., ARROW_HELD_OPACITY)
                } else if over[side] {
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
                    // A aba de baixo não recebe o clique nem o hover, também
                    // com a seta desligada; a roda continua a rolar.
                    .block_mouse_except_scroll()
                    .when(ended, |this| this.cursor_not_allowed())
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
                                .tab_stop(false)
                                .accessibility_label(labels[side].clone())
                                .disabled(ended)
                                .when(ended, |this| {
                                    this.border_color(with_alpha(theme.foreground, 0.))
                                })
                                .on_click(move |_, window, cx| {
                                    let now = crate::clock::instant();
                                    let animate = !cx.reduce_motion();
                                    state.update(cx, |state, cx| {
                                        state.page(side, fade, animate, pixel, now);
                                        cx.notify();
                                    });
                                    window.refresh();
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
                window.refresh();
            })
        };

        let hovered = state.read(cx).hovered.clone();
        let hovered = hovered.and_then(|key| keys.iter().position(|k| *k == key));
        let hovered = hovered.filter(|ix| !disabled[*ix]);
        let quiet = |ix: usize| active != Some(ix) && hovered != Some(ix);
        let muted = theme.muted_foreground;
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
            let size = of_tab(&tab);
            let name = tab.accessible_name();
            let parts = tab_parts(
                tab.parts,
                TabState {
                    active: is_active,
                    hovered: is_hovered,
                    disabled: tab.disabled,
                },
                color,
            );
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
                        .on_click(move |_, window, cx| activate(ix, window, cx))
                })
                .on_hover(move |hover, window, cx| {
                    hover_state.update(cx, |state, _| {
                        if *hover {
                            state.hovered = Some(hover_key.clone());
                        } else if state.hovered.as_ref() == Some(&hover_key) {
                            state.hovered = None;
                        }
                    });
                    window.refresh();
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
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_center()
                        .gap(px(ITEM_GAP))
                        .h(px(size.item))
                        .px(px(size.padding))
                        .rounded(px(radius::MD))
                        .bg(bg)
                        .children(parts)
                        .refine_style(&tab.style),
                )
                .into_any_element();
            tab_elements.push(match tab.tooltip {
                Some(text) => crate::tooltip::Tooltip::new(
                    (
                        id.clone(),
                        SharedString::from(format!("tooltip-{}", keys[ix])),
                    ),
                    element,
                )
                .content(text)
                .into_any_element(),
                None => element,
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
                let max = content.last().map_or(0., |(_, end)| (end - width).max(0.));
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
            // A roda comum é da página; aqui rolam o trackpad e Shift + roda.
            .restrict_scroll_to_axis()
            .smooth_wheel_scroll()
            .track_scroll(&scroll)
            // A roda assume a animação do clique.
            .on_scroll({
                let state = state.clone();
                move |event, _, cx| {
                    let delta = event.delta.pixel_delta(px(1.));
                    if delta.x != px(0.) {
                        state.update(cx, |state, _| state.slide = None);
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
        let rail = composite::keyboard(rail, items, Orientation::Horizontal, true, true, on_move)
            .children(tab_elements);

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
        let folder = move |bounds: Bounds<Pixels>, window: &Window| {
            Folder::new(bounds, bar, colors, window.scale_factor())
        };
        let focus_ring = focused.filter(|_| keyboard);
        let under_geometry = geometry.clone();
        let under = canvas(
            |_, _, _| {},
            move |bounds, _, window, _| {
                let folder = folder(bounds, window);
                let geometry = under_geometry.borrow();
                let shape = active
                    .and_then(|ix| geometry.tabs.get(ix))
                    .and_then(|tab| folder.shape(tab.left(), tab.right()));
                let corners = shape.map_or([folder.radius; 2], |s| s.panel_corners(folder.radius));
                folder.paint_bar(1., window);
                folder.paint_panel_with(corners, 1., window);
                if let Some(shape) = shape {
                    folder.paint_tab(shape, None, window);
                }
            },
        )
        .absolute()
        .inset_0();

        // Por cima: o contorno do foco e o desbotado, com a rolagem deste quadro.
        let probe_id = id.clone();
        let drawn_at = position;
        let held = [0, 1].map(|side| next_shown[side] && distances[side] <= pixel);
        let over_canvas = canvas(
            |_, _, _| {},
            move |bounds, _, window, _| {
                let folder = folder(bounds, window);
                let geometry = geometry.borrow();
                if let Some(tab) = focus_ring
                    .filter(|_| focus_ring == active)
                    .and_then(|ix| geometry.tabs.get(ix))
                    && let Some(shape) = folder.shape(tab.left(), tab.right())
                {
                    folder.paint_tab(shape, Some(theme.ring), window);
                }
                // Só com `activate_on_focus(false)`: o foco numa aba parada.
                if let Some(tab) = focus_ring
                    .filter(|_| focus_ring != active)
                    .and_then(|ix| geometry.tabs.get(ix))
                {
                    let ring = Bounds::from_corners(
                        tab.origin + point(px(INSET), px(INSET)),
                        tab.bottom_right() - point(px(INSET), px(INSET)),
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
                // A roda animada anda no layout, depois de as setas serem
                // decididas: no último passo dela, falta um quadro.
                if (position.clamp(0., geometry.max) - drawn_at).abs() > 0.01 {
                    window.request_animation_frame();
                }
                for (side, distance) in [position, geometry.max - position].into_iter().enumerate()
                {
                    let length = distance.min(fade);
                    if length > pixel {
                        folder.paint_fade(side, length, solid * length / fade, window);
                    }
                }
                // A seta desligada sai assim que o ponteiro sai dela, também
                // direto para fora da janela.
                let held_area = [0, 1]
                    .into_iter()
                    .find(|side| held[*side])
                    .map(|side| geometry.arrows[side].unwrap_or(arrow_box(side, scroll.bounds())));
                let left_window = pointer_out.clone();
                window.on_mouse_event(move |event: &MouseMoveEvent, _, window, _| {
                    pointer_out.set(false);
                    if held_area.is_some_and(|area| !area.contains(&event.position)) {
                        window.refresh();
                    }
                });
                window.on_mouse_event(move |_: &MouseExitEvent, _, window, _| {
                    left_window.set(true);
                    if held_area.is_some() {
                        window.refresh();
                    }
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
                        crate::probe::record(
                            key(&format!("tab-{ix}")),
                            "folder-tab",
                            *tab,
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
                                Some(if held[side] { 0. } else { 1. }),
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
            .child(rail)
            .child(over_canvas)
            .children(arrows)
            .children(panel)
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use super::{Metrics, device_stroke, fade_alpha, forget, keys, reveal_position};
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
}
