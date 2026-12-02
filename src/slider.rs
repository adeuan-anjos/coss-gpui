//! Slider — `apps/ui/registry/default/ui/slider.tsx` do coss ui, com o
//! comportamento do `Slider` do Base UI com `thumbAlignment="edge"`.
//!
//! Registro de conversão (classe → código):
//!
//! - raiz (`Slider.Root`): `data-[orientation=horizontal]:w-full`; os filhos
//!   (rótulo, `SliderValue`) vêm antes do controle, um embaixo do outro como
//!   no bloco do navegador.
//! - controle (`Slider.Control`): `flex touch-none select-none
//!   data-[orientation=horizontal]:w-full
//!   data-[orientation=horizontal]:min-w-44 data-disabled:opacity-64
//!   data-disabled:pointer-events-none` (desabilitado, os cliques passam
//!   para quem está em volta). O `opacity-64` vale para o controle inteiro:
//!   as cores saem prontas por `theme::group_opacity`, senão o trilho
//!   apareceria através do polegar.
//! - trilho (`Slider.Track`): `relative grow
//!   data-[orientation=horizontal]:h-1 data-[orientation=horizontal]:w-full`
//!   e o `before:absolute before:rounded-full before:bg-input
//!   data-[orientation=horizontal]:before:inset-x-0.5
//!   data-[orientation=horizontal]:before:inset-y-0` (a barra de fundo, 2 px
//!   para dentro de cada ponta).
//! - indicador (`Slider.Indicator`): `rounded-full bg-primary
//!   data-[orientation=horizontal]:ms-0.5`, com o estilo do Base UI
//!   `height: inherit; width: var(--start-position)` (a posição do centro do
//!   polegar).
//! - polegar (`Slider.Thumb`): `block size-5 sm:size-4 shrink-0 rounded-full
//!   border border-input dark:border-background bg-white
//!   not-dark:bg-clip-padding shadow-xs/5 outline-none
//!   transition-[box-shadow,scale]`, o reflexo `before:absolute before:inset-0
//!   before:rounded-full before:shadow-[0_1px_--theme(--color-black/4%)]`
//!   (sem variante escura: a sombra de baixo nos dois temas,
//!   `style::edge_shadow`), `has-focus-visible:ring-[3px]
//!   has-focus-visible:ring-ring/24 dark:has-focus-visible:ring-ring/48`,
//!   `data-dragging:scale-120` e `[:has(*:focus-visible),[data-dragging]]:shadow-none`.
//!   O `transition-[box-shadow,scale]` (150 ms, curva do Tailwind) anima o
//!   anel, a sombra e a escala. O GPUI não tem `scale`: o polegar cresce no
//!   tamanho, na borda e no anel em volta do mesmo centro.
//! - `SliderValue`: `flex justify-end text-sm`, o valor como o
//!   `Intl.NumberFormat` padrão (até 3 casas, milhar com vírgula) ou o texto de
//!   [`SliderValue::format`].
//!
//! Sem efeito no GPUI (classes do original): `touch-none` e `select-none`
//! (gestos e seleção do navegador), `outline-none`,
//! `not-dark:bg-clip-padding`.
//!
//! Not ported: a orientação vertical (nenhum exemplo a usa), com
//! `data-[orientation=vertical]:h-full data-[orientation=vertical]:min-h-44
//! data-[orientation=vertical]:flex-col` no controle,
//! `data-[orientation=vertical]:w-1
//! data-[orientation=vertical]:before:inset-x-0
//! data-[orientation=vertical]:before:inset-y-0.5` no trilho e
//! `data-[orientation=vertical]:mb-0.5` no indicador; o slider de faixa (dois
//! polegares); `format`/`locale`; direita para a esquerda e toque.
//!
//! Comportamento do Base UI (`SliderRoot`, `SliderControl`, `SliderThumb`):
//!
//! - **Borda** (`thumbAlignment="edge"`): o centro do polegar anda de meia
//!   largura do polegar até a outra ponta menos meia largura
//!   (`tamanho/2 + (largura − tamanho) × fração`), e o ponteiro converte a
//!   posição com o mesmo desconto. A posição só é recalculada quando o valor
//!   muda (como o `getInsetPosition`), com o tamanho que o polegar tem
//!   naquele instante (crescido, durante o arrasto).
//! - **Ponteiro**: apertar no controle leva o valor ao ponto (arredondado ao
//!   `step` contado a partir de `min`); apertar no polegar não muda nada e
//!   guarda a distância até o centro, para o polegar não pular. Nos dois
//!   casos o polegar recebe o foco (sem anel: foco de ponteiro) e fica
//!   `data-dragging` até soltar o botão, em qualquer lugar da janela. O
//!   aperto é do slider: o evento não chega a quem está em volta (um clique
//!   no pai não dispara).
//! - **Teclado** (no polegar focado): setas um `step` (Shift: `large_step`),
//!   Page Up/Page Down `large_step`, Home/End `min`/`max`; o valor parte do
//!   atual arredondado ao `step`.
//! - **Avisos**: `on_value_change` a cada valor novo (aperto no trilho,
//!   arrasto, tecla); `on_value_committed` ao soltar o botão (só se o valor
//!   mudou no gesto) e a cada tecla que mudou o valor. Um valor igual ao
//!   atual não avisa nada.
//! - **Controlado**: com [`Slider::new`] o valor é da aplicação; o slider só
//!   avisa e desenha o que receber. [`Slider::uncontrolled`] guarda o próprio
//!   valor.
//!
//! O `Slider` do `gpui-base` não serve de base: ele centraliza o polegar nas
//! pontas (sem `thumbAlignment="edge"`), põe o foco na raiz e não no
//! polegar, faz o polegar pular para o ponteiro no primeiro movimento e não
//! tem `largeStep`.
//!
//! **Extensão (não existe no coss ui): [`Slider::waveform`].** A mensagem de
//! voz do chat ([`crate::ChatVoice`]) mostra a posição numa forma de onda,
//! como os apps de mensagem, e não num trilho com polegar. A opção troca o
//! trilho e o polegar por barras (a parte tocada em `bg-primary`, o resto em
//! `text-muted-foreground`, que aparece sobre o balão; o `bg-input` do
//! trilho some nele) e mantém tudo o que é do Slider: aperto e arrasto pela
//! janela, teclado, avisos, acessibilidade. Sem polegar, o foco fica no
//! controle inteiro, com o anel do foco dos campos (`style::focus_ring_at`),
//! e o ponteiro mapeia de ponta a ponta (sem o desconto da meia largura do
//! polegar).
//!
//! ```ignore
//! Slider::new("seek", position)
//!     .max(duration)
//!     .on_value_change(|value, _, cx| { /* … */ })
//!     .on_value_committed(|value, _, cx| { /* … */ })
//! ```

use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

use crate::kit::{
    AccessibleAction, AnyElement, App, Bounds, DispatchPhase, ElementId, FocusHandle, Hsla,
    InteractiveElement as _, IntoElement, KeyDownEvent, MouseButton, MouseDownEvent,
    MouseMoveEvent, MouseUpEvent, Orientation as A11yOrientation, ParentElement, Pixels, Point,
    RenderOnce, Role, SharedString, StatefulInteractiveElement as _, StyleRefinement, Styled,
    Window, base::StyledExt as _, canvas, div, fill, prelude::FluentBuilder as _, px, relative,
    white,
};
use crate::style::{TRANSITION, Transition, ease, edge_shadow, ring_3_at, shadow_xs};
use crate::theme::{ActiveTheme, group_opacity, with_alpha};

/// O polegar: `size-5 sm:size-4`.
pub const THUMB_SIZE: f32 = 16.; // sm:size-4
/// `data-dragging:scale-120`.
const DRAGGING_SCALE: f32 = 1.2;
/// `data-disabled:opacity-64`.
const DISABLED_OPACITY: f32 = 0.64;
/// `largeStep` padrão do Base UI.
const LARGE_STEP: f32 = 10.;

type ValueHandler = Rc<dyn Fn(f32, &mut Window, &mut App)>;

/// Slider do coss ui (um polegar, horizontal).
#[derive(IntoElement)]
pub struct Slider {
    id: ElementId,
    value: Option<f32>,
    default_value: f32,
    min: f32,
    max: f32,
    step: f32,
    large_step: f32,
    disabled: bool,
    accessibility_label: Option<SharedString>,
    focus: Option<FocusHandle>,
    on_value_change: Option<ValueHandler>,
    on_value_committed: Option<ValueHandler>,
    surface: Option<Hsla>,
    waveform: Option<Rc<[u8]>>,
    hit_slop: f32,
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

/// Altura da forma de onda ([`Slider::waveform`]).
pub const WAVEFORM_HEIGHT: f32 = 24.;
/// Largura de uma barra da forma de onda.
pub const WAVEFORM_BAR: f32 = 3.;
/// Espaço entre as barras.
pub const WAVEFORM_GAP: f32 = 2.;
/// Altura mínima de uma barra (silêncio ainda aparece).
const WAVEFORM_MIN_BAR: f32 = 3.;

/// As alturas (0 a 1) de `count` barras a partir das amostras de volume de
/// um áudio (o WhatsApp manda 64 bytes; qualquer quantidade serve): cada
/// barra é o maior volume do seu trecho, em relação ao maior de todos. Sem
/// amostras, todas ficam no mínimo.
pub fn waveform_bars(samples: &[u8], count: usize) -> Vec<f32> {
    let peak = samples.iter().copied().max().unwrap_or(0);
    if count == 0 {
        return Vec::new();
    }
    if peak == 0 {
        return vec![0.; count];
    }
    (0..count)
        .map(|ix| {
            let start = (ix * samples.len() / count).min(samples.len() - 1);
            let end = ((ix + 1) * samples.len() / count).clamp(start + 1, samples.len());
            let value = samples[start..end].iter().copied().max().unwrap_or(0);
            value as f32 / peak as f32
        })
        .collect()
}

impl Slider {
    /// Slider controlado: `value` é da aplicação, que o atualiza em
    /// [`Slider::on_value_change`].
    pub fn new(id: impl Into<ElementId>, value: f32) -> Self {
        Self {
            value: Some(value),
            ..Self::uncontrolled(id, 0.)
        }
    }

    /// Slider que guarda o próprio valor, começando em `default_value` (o
    /// `defaultValue` do original).
    pub fn uncontrolled(id: impl Into<ElementId>, default_value: f32) -> Self {
        Self {
            id: id.into(),
            value: None,
            default_value,
            min: 0.,
            max: 100.,
            step: 1.,
            large_step: LARGE_STEP,
            disabled: false,
            accessibility_label: None,
            focus: None,
            on_value_change: None,
            on_value_committed: None,
            surface: None,
            waveform: None,
            hit_slop: 0.,
            style: StyleRefinement::default(),
            children: Vec::new(),
        }
    }

    /// Extensão (não existe no coss ui): mostra o valor numa forma de onda
    /// em vez do trilho e do polegar (ver o módulo). `samples`: volumes do
    /// áudio, em qualquer escala (o maior vira a barra mais alta).
    pub fn waveform(mut self, samples: impl Into<Rc<[u8]>>) -> Self {
        self.waveform = Some(samples.into());
        self
    }

    /// Extensão (não existe no coss ui): área de clique e de arraste
    /// `slop` px acima e abaixo do trilho, invisível. No original o
    /// `Slider.Control` só tem a altura do trilho (`h-1`, 4 px) e o polegar;
    /// num player, acertar 4 px exige precisão demais. Nenhuma caixa muda:
    /// a faixa é uma camada absoluta sobre o controle (padrão 0 = original).
    /// A forma de onda (`waveform`) não usa: o controle dela já tem a altura
    /// das barras.
    pub fn hit_slop(mut self, slop: f32) -> Self {
        self.hit_slop = slop.max(0.);
        self
    }

    /// `min` (padrão 0).
    pub fn min(mut self, min: f32) -> Self {
        self.min = min;
        self
    }

    /// `max` (padrão 100).
    pub fn max(mut self, max: f32) -> Self {
        self.max = max;
        self
    }

    /// `step` (padrão 1): o valor anda de `step` em `step` a partir de `min`.
    pub fn step(mut self, step: f32) -> Self {
        self.step = step;
        self
    }

    /// `largeStep` (padrão 10): Page Up/Page Down e Shift com as setas.
    pub fn large_step(mut self, large_step: f32) -> Self {
        self.large_step = large_step;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Nome acessível do polegar (o `getAriaLabel` do original).
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    /// O foco do polegar (o `<input type="range">` do original). Dê o mesmo
    /// a um `Label::html_for` para o rótulo focar o polegar, como o
    /// `FieldLabel`. Sem ele, o slider cria o próprio.
    pub fn focus_handle(mut self, focus: FocusHandle) -> Self {
        self.focus = Some(focus);
        self
    }

    /// `onValueChange`: cada valor novo, inclusive durante o arrasto.
    pub fn on_value_change(
        mut self,
        handler: impl Fn(f32, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_value_change = Some(Rc::new(handler));
        self
    }

    /// `onValueCommitted`: o valor ao soltar o botão do mouse e a cada tecla.
    pub fn on_value_committed(
        mut self,
        handler: impl Fn(f32, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_value_committed = Some(Rc::new(handler));
        self
    }

    /// Cor por trás do slider (padrão: `--background`), para a opacidade de
    /// grupo quando desabilitado (ver `theme::group_opacity`).
    pub fn surface(mut self, color: Hsla) -> Self {
        self.surface = Some(color);
        self
    }
}

impl Styled for Slider {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl ParentElement for Slider {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

/// `valueToPercent` do Base UI, como fração: 0 em `min`, 1 em `max` (0 se
/// os dois coincidem).
fn value_to_fraction(value: f32, min: f32, max: f32) -> f32 {
    let fraction = (value - min) / (max - min);
    if fraction.is_finite() { fraction } else { 0. }
}

/// `getDecimalPrecision`: casas decimais de `value` como o JavaScript o
/// escreve (o menor texto que volta ao mesmo número).
fn decimal_precision(value: f32) -> i32 {
    let text = format!("{value}");
    text.split_once('.')
        .map_or(0, |(_, decimals)| decimals.len() as i32)
}

/// `Number(x.toFixed(digits))`.
fn to_fixed(value: f64, digits: i32) -> f64 {
    let scale = 10f64.powi(digits.clamp(0, 15));
    (value * scale).round() / scale
}

/// `roundValueToStep`: o passo mais próximo contado a partir de `min`
/// (`Math.round`: metade para cima), com as casas do `step` e do `min`. Um
/// `step` que não é positivo e finito deixa o valor como está.
fn round_to_step(value: f32, step: f32, min: f32) -> f32 {
    if !(step > 0. && step.is_finite()) {
        return value;
    }
    let (value, step64, min64) = (value as f64, step as f64, min as f64);
    let nearest = ((value - min64) / step64 + 0.5).floor() * step64 + min64;
    to_fixed(nearest, decimal_precision(step).max(decimal_precision(min))) as f32
}

/// O valor que uma tecla dá ao polegar em `value` (o `onKeyDown` do
/// `SliderThumb`), ou `None` para outra tecla.
fn key_value(
    key: &str,
    shift: bool,
    value: f32,
    min: f32,
    max: f32,
    step: f32,
    large_step: f32,
) -> Option<f32> {
    let increment = if shift { large_step } else { step };
    let (increment, direction) = match key {
        "up" | "right" => (increment, 1.),
        "down" | "left" => (increment, -1.),
        "pageup" => (large_step, 1.),
        "pagedown" => (large_step, -1.),
        "end" => return Some(max),
        "home" => return Some(min),
        _ => return None,
    };
    // `getNewValue`: parte do valor arredondado ao passo.
    let rounded = round_to_step(value, step, min);
    let digits = decimal_precision(rounded)
        .max(decimal_precision(increment))
        .max(decimal_precision(min));
    let next = to_fixed(rounded as f64 + increment as f64 * direction, digits) as f32;
    Some(next.clamp(min, max))
}

/// O valor no ponto `x` do ponteiro (o `getFingerState` do controle): `left`
/// e `width` são a caixa do controle, `inset` a meia largura do polegar
/// (`thumbAlignment="edge"`) e `offset` a distância do aperto até o centro do
/// polegar, quando ele foi apertado.
#[allow(clippy::too_many_arguments)]
fn pointer_value(
    x: f32,
    left: f32,
    width: f32,
    inset: f32,
    offset: f32,
    min: f32,
    max: f32,
    step: f32,
) -> f32 {
    let size = width - inset * 2.;
    let along = x - offset - left;
    let rescaled = if size > 0. {
        ((along - inset) / size).clamp(0., 1.)
    } else {
        0.
    };
    round_to_step((max - min) * rescaled + min, step, min).clamp(min, max)
}

/// O texto do `Intl.NumberFormat` padrão em inglês: até 3 casas, sem zeros
/// no fim, milhares separados por vírgula.
pub fn format_number(value: f32) -> String {
    let rounded = to_fixed(value as f64, 3);
    let negative = rounded < 0.;
    let text = format!("{:.3}", rounded.abs());
    let (whole, decimals) = text.split_once('.').unwrap_or((&text, ""));
    let decimals = decimals.trim_end_matches('0');
    let mut grouped = String::new();
    for (ix, digit) in whole.chars().enumerate() {
        if ix > 0 && (whole.len() - ix) % 3 == 0 {
            grouped.push(',');
        }
        grouped.push(digit);
    }
    let sign = if negative && (grouped != "0" || !decimals.is_empty()) {
        "-"
    } else {
        ""
    };
    if decimals.is_empty() {
        format!("{sign}{grouped}")
    } else {
        format!("{sign}{grouped}.{decimals}")
    }
}

/// O que o slider guarda entre os quadros.
struct State {
    /// O valor de [`Slider::uncontrolled`].
    own: f32,
    /// O último valor conhecido (o dado ou o próprio), com que um valor novo
    /// é comparado.
    latest: f32,
    /// A caixa do controle no último quadro.
    control: Option<Bounds<Pixels>>,
    /// Um gesto do ponteiro em andamento.
    pressed: bool,
    /// `data-dragging`.
    dragging: bool,
    /// `pressedThumbCenterOffset`: do aperto ao centro do polegar.
    thumb_offset: f32,
    /// `insetThumbOffset`: meia largura do polegar no aperto.
    inset: f32,
    /// `currentInteractionValue`: o último valor que o gesto aplicou.
    interaction: Option<f32>,
    /// A fração da última posição calculada e o tamanho do polegar naquele
    /// instante (o `getInsetPosition`).
    applied: Option<f32>,
    extent: f32,
    /// `scale`: 1 solto, 1,2 arrastando.
    scale: Transition,
    /// O anel do foco pelo teclado: 0 sem, 1 com.
    ring: Transition,
    /// `shadow-none`: 0 com a `shadow-xs`, 1 sem.
    flat: Transition,
}

impl State {
    fn new(value: f32) -> Self {
        let at = |value| Transition::at(value, TRANSITION, Duration::ZERO, ease);
        Self {
            own: value,
            latest: value,
            control: None,
            pressed: false,
            dragging: false,
            thumb_offset: 0.,
            inset: THUMB_SIZE / 2.,
            interaction: None,
            applied: None,
            extent: THUMB_SIZE,
            scale: at(1.),
            ring: at(0.),
            flat: at(0.),
        }
    }

    /// O centro do polegar, a partir da ponta esquerda do controle.
    fn thumb_center(&self, width: f32) -> f32 {
        let fraction = self.applied.unwrap_or(0.);
        self.extent / 2. + (width - self.extent) * fraction
    }
}

/// O que os tratadores de evento de um quadro precisam.
struct Shared {
    state: Rc<RefCell<State>>,
    focus: FocusHandle,
    min: f32,
    max: f32,
    step: f32,
    large_step: f32,
    controlled: bool,
    /// Forma de onda: sem polegar, o ponteiro mapeia de ponta a ponta.
    waveform: bool,
    on_value_change: Option<ValueHandler>,
    on_value_committed: Option<ValueHandler>,
}

impl Shared {
    /// `setValue`: avisa e guarda um valor diferente do atual.
    fn set_value(&self, next: f32, window: &mut Window, cx: &mut App) -> bool {
        {
            let mut state = self.state.borrow_mut();
            if next.is_nan() || next == state.latest {
                return false;
            }
            state.latest = next;
            if !self.controlled {
                state.own = next;
            }
        }
        if let Some(handler) = &self.on_value_change {
            handler(next, window, cx);
        }
        window.refresh();
        true
    }

    fn commit(&self, value: f32, window: &mut Window, cx: &mut App) {
        if let Some(handler) = &self.on_value_committed {
            handler(value, window, cx);
        }
    }

    /// `pointerdown` no controle (`on_thumb` falso) ou no polegar.
    fn press(&self, position: Point<Pixels>, on_thumb: bool, window: &mut Window, cx: &mut App) {
        let value = {
            let mut state = self.state.borrow_mut();
            let Some(control) = state.control else {
                return;
            };
            let left = f32::from(control.origin.x);
            let width = f32::from(control.size.width);
            let x = f32::from(position.x);
            state.thumb_offset = if on_thumb {
                x - (left + state.thumb_center(width))
            } else {
                0.
            };
            // `thumbRect.width / 2`, com o tamanho que o polegar tem agora.
            state.inset = if self.waveform {
                0.
            } else {
                THUMB_SIZE * state.scale.value(crate::clock::instant()) / 2.
            };
            state.pressed = true;
            state.dragging = true;
            state.interaction = None;
            pointer_value(
                x,
                left,
                width,
                state.inset,
                state.thumb_offset,
                self.min,
                self.max,
                self.step,
            )
        };
        self.focus.focus(window, cx);
        if !on_thumb && self.set_value(value, window, cx) {
            self.state.borrow_mut().interaction = Some(value);
        }
        // O aperto é do slider: o foco fica no polegar (o `blur_on_outside_click`
        // dele respeita o `prevent_default`) e quem está em volta não recebe.
        window.prevent_default();
        cx.stop_propagation();
        window.refresh();
    }

    /// `pointermove` durante o gesto.
    fn drag(&self, event: &MouseMoveEvent, window: &mut Window, cx: &mut App) {
        if !self.state.borrow().pressed {
            return;
        }
        if event.pressed_button != Some(MouseButton::Left) {
            // Soltou fora de alcance (`buttons === 0`).
            self.release(window, cx);
            return;
        }
        let value = {
            let state = self.state.borrow();
            let Some(control) = state.control else {
                return;
            };
            pointer_value(
                f32::from(event.position.x),
                f32::from(control.origin.x),
                f32::from(control.size.width),
                state.inset,
                state.thumb_offset,
                self.min,
                self.max,
                self.step,
            )
        };
        if self.set_value(value, window, cx) {
            self.state.borrow_mut().interaction = Some(value);
        }
    }

    /// `pointerup`: fim do gesto; confirma o valor se ele mudou.
    fn release(&self, window: &mut Window, cx: &mut App) {
        let committed = {
            let mut state = self.state.borrow_mut();
            if !state.pressed {
                return;
            }
            state.pressed = false;
            state.dragging = false;
            state.thumb_offset = 0.;
            state.interaction.take()
        };
        if let Some(value) = committed {
            self.commit(value, window, cx);
        }
        window.refresh();
    }

    /// Uma tecla no polegar focado; `true` se era do slider.
    fn key(&self, event: &KeyDownEvent, window: &mut Window, cx: &mut App) -> bool {
        let keystroke = &event.keystroke;
        let current = {
            let state = self.state.borrow();
            state.latest.clamp(self.min, self.max)
        };
        let Some(next) = key_value(
            keystroke.key.as_str(),
            keystroke.modifiers.shift,
            current,
            self.min,
            self.max,
            self.step,
            self.large_step,
        ) else {
            return false;
        };
        let next = next.clamp(self.min, self.max);
        if self.set_value(next, window, cx) {
            self.commit(next, window, cx);
        }
        true
    }

    /// Uma tecla de rolagem que chegou como ação (o controle dentro de uma
    /// área rolável: o GPUI despacha as ações das teclas da área antes do
    /// `on_key_down` do controle). Como no navegador, o controle focado fica
    /// com as setas, Page Up/Down, Home e End.
    fn key_named(&self, key: &str, window: &mut Window, cx: &mut App) {
        let current = self.state.borrow().latest.clamp(self.min, self.max);
        if let Some(next) = key_value(
            key,
            false,
            current,
            self.min,
            self.max,
            self.step,
            self.large_step,
        ) {
            let next = next.clamp(self.min, self.max);
            if self.set_value(next, window, cx) {
                self.commit(next, window, cx);
            }
        }
    }

    /// Incremento e decremento das tecnologias assistivas: um `step`.
    fn step_by(&self, direction: f32, window: &mut Window, cx: &mut App) {
        let current = self.state.borrow().latest.clamp(self.min, self.max);
        let key = if direction > 0. { "up" } else { "down" };
        if let Some(next) = key_value(
            key,
            false,
            current,
            self.min,
            self.max,
            self.step,
            self.large_step,
        ) && self.set_value(next, window, cx)
        {
            self.commit(next, window, cx);
        }
    }
}

/// O valor do `Slider` em volta, para o [`SliderValue`].
struct SliderContext {
    value: f32,
}

impl RenderOnce for Slider {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let (min, max) = (self.min, self.max);
        let disabled = self.disabled;
        let default = self.default_value;
        let state = window
            .use_keyed_state((self.id.clone(), "slider"), cx, move |_, _| {
                Rc::new(RefCell::new(State::new(default)))
            })
            .read(cx)
            .clone();
        let focus = match self.focus {
            Some(focus) => focus,
            None => window
                .use_keyed_state((self.id.clone(), "focus"), cx, |_, cx| cx.focus_handle())
                .read(cx)
                .clone(),
        };
        if disabled && focus.is_focused(window) {
            // O Base UI tira o foco de um slider que fica desabilitado.
            window.defer(cx, |window, cx| window.blur(cx));
        }
        let focus_visible =
            !disabled && focus.is_focused(window) && window.last_input_was_keyboard();
        let now = crate::clock::instant();
        let reduce = cx.reduce_motion();
        let (value, fraction, scale, ring, flat, extent, animating) = {
            let mut state = state.borrow_mut();
            if let Some(value) = self.value {
                state.latest = value;
            } else {
                state.latest = state.own;
            }
            if disabled && state.pressed {
                state.pressed = false;
                state.dragging = false;
                state.interaction = None;
            }
            let value = state.latest.clamp(min, max);
            let fraction = value_to_fraction(value, min, max);
            let dragging = state.dragging;
            // Com movimento reduzido, os estados chegam sem animar.
            state
                .scale
                .set_motion(if dragging { DRAGGING_SCALE } else { 1. }, now, reduce);
            state
                .ring
                .set_motion(if focus_visible { 1. } else { 0. }, now, reduce);
            state
                .flat
                .set_motion(if focus_visible || dragging { 1. } else { 0. }, now, reduce);
            let scale = state.scale.value(now);
            // `getInsetPosition`: a posição muda com o valor, medida com o
            // polegar do tamanho de agora.
            if state.applied != Some(fraction) {
                state.applied = Some(fraction);
                state.extent = THUMB_SIZE * scale;
            }
            let animating =
                state.scale.running(now) || state.ring.running(now) || state.flat.running(now);
            (
                value,
                fraction,
                scale,
                state.ring.value(now),
                state.flat.value(now),
                state.extent,
                animating,
            )
        };
        if animating {
            window.request_animation_frame();
        }
        let shared = Rc::new(Shared {
            state: state.clone(),
            focus: focus.clone(),
            min,
            max,
            step: self.step,
            large_step: self.large_step,
            controlled: self.value.is_some(),
            waveform: self.waveform.is_some(),
            on_value_change: self.on_value_change,
            on_value_committed: self.on_value_committed,
        });

        let surface = self.surface.unwrap_or(theme.background);
        let fade = |color: Hsla| {
            if disabled {
                group_opacity(color, DISABLED_OPACITY, surface)
            } else {
                color
            }
        };
        let alpha = |alpha: f32| {
            if disabled {
                alpha * DISABLED_OPACITY
            } else {
                alpha
            }
        };

        if let Some(samples) = self.waveform.clone() {
            let control = waveform_control(
                Waveform {
                    id: self.id.clone(),
                    samples,
                    fraction,
                    value,
                    step: self.step,
                    label: self.accessibility_label.clone(),
                    disabled,
                    ring,
                    played: fade(theme.primary),        // bg-primary
                    rest: fade(theme.muted_foreground), // text-muted-foreground
                },
                &shared,
                &state,
                &focus,
                &theme,
            );
            let root = div()
                .id(self.id)
                .flex()
                .flex_col()
                .w_full()
                .refine_style(&self.style)
                .role(Role::Group)
                .children(self.children)
                .child(control);
            return crate::context::Provider::new(SliderContext { value }, root.into_any_element());
        }

        // O polegar, crescido (`scale`) em volta do centro.
        let size = THUMB_SIZE * scale;
        let ring_color = with_alpha(theme.ring, if theme.is_dark { 0.48 } else { 0.24 });
        let mut shadows = if ring > 0. {
            ring_3_at(ring_color, ring, scale)
        } else {
            Vec::new()
        };
        shadows.extend(shadow_xs(alpha(0.05) * (1. - flat))); // shadow-xs/5
        let border = if theme.is_dark {
            theme.background // dark:border-background
        } else {
            theme.input // border-input
        };
        let thumb = div()
            .id((self.id.clone(), "thumb"))
            .absolute()
            .left(px(-size / 2.))
            .top(px(2. - size / 2.)) // gpui: centro na altura do trilho (`top: 50%; translate: -50%`)
            .size(px(size))
            .flex_shrink_0()
            .rounded_full()
            .border(px(scale)) // border
            .border_color(fade(border))
            .bg(fade(white())) // bg-white
            .shadow(shadows)
            .child(edge_shadow(size / 2., alpha(0.04)))
            .track_focus(&focus.clone().tab_index(0).tab_stop(!disabled))
            .role(Role::Slider)
            .aria_orientation(A11yOrientation::Horizontal)
            .aria_numeric_value(value as f64)
            .aria_min_numeric_value(min as f64)
            .aria_max_numeric_value(max as f64)
            .aria_numeric_value_step(self.step as f64)
            .when_some(self.accessibility_label, |this, label| {
                this.aria_label(label)
            })
            .when(!disabled, |this| {
                let keys = shared.clone();
                let down = shared.clone();
                let increment = shared.clone();
                let decrement = shared.clone();
                this.on_key_down(move |event, window, cx| {
                    if keys.key(event, window, cx) {
                        cx.stop_propagation();
                    }
                })
                .on_mouse_down(
                    MouseButton::Left,
                    move |event: &MouseDownEvent, window, cx| {
                        down.press(event.position, true, window, cx)
                    },
                )
                .on_a11y_action(AccessibleAction::Increment, move |_, window, cx| {
                    increment.step_by(1., window, cx)
                })
                .on_a11y_action(AccessibleAction::Decrement, move |_, window, cx| {
                    decrement.step_by(-1., window, cx)
                })
            });
        let thumb = crate::field::blur_on_outside_click(thumb, focus);

        // A barra do `::before`, 2 px para dentro de cada ponta.
        let before = div()
            .absolute()
            .left(px(2.)) // data-[orientation=horizontal]:before:inset-x-0.5
            .right(px(2.))
            .top_0() // data-[orientation=horizontal]:before:inset-y-0
            .bottom_0()
            .rounded_full()
            .bg(fade(theme.input)); // before:bg-input
        // Os trilhos invisíveis da posição: o centro do polegar fica em
        // `extent/2 + (largura − extent) × fração`, a mesma conta do Base UI,
        // sem precisar medir o controle.
        let rail = |shift: f32| {
            div()
                .absolute()
                .top_0()
                .bottom_0()
                .left(px(extent / 2. + shift)) // gpui: trilho da posição (`--position`)
                .right(px(extent / 2. - shift))
        };
        // `ms-0.5` e `width: var(--start-position)`: de 2 px até 2 px depois
        // do centro do polegar.
        let indicator = rail(2.).child(
            div()
                .absolute()
                .top_0()
                .bottom_0()
                .left(px(-extent / 2.)) // gpui: volta à ponta (ms-0.5 conta no trilho)
                .right(relative(1. - fraction))
                .rounded_full()
                .bg(fade(theme.primary)), // bg-primary
        );
        let thumb_rail = rail(0.).child(
            div()
                .absolute()
                .top_0()
                .left(relative(fraction))
                .child(thumb),
        );
        let measure = {
            let state = state.clone();
            let shared = shared.clone();
            canvas(
                move |bounds, _, _| {
                    let mut state = state.borrow_mut();
                    if state.control != Some(bounds) {
                        state.control = Some(bounds);
                    }
                },
                move |_, _, window, _| {
                    if disabled {
                        return;
                    }
                    // O gesto segue o ponteiro pela janela toda até soltar
                    // (`setPointerCapture`).
                    let moves = shared.clone();
                    window.on_mouse_event(move |event: &MouseMoveEvent, phase, window, cx| {
                        if phase == DispatchPhase::Capture {
                            moves.drag(event, window, cx);
                        }
                    });
                    let ups = shared.clone();
                    window.on_mouse_event(move |event: &MouseUpEvent, phase, window, cx| {
                        if phase == DispatchPhase::Capture && event.button == MouseButton::Left {
                            ups.release(window, cx);
                        }
                    });
                },
            )
            .absolute()
            .size_full()
        };
        let track = div()
            .relative()
            .flex_grow(1.)
            .h(px(4.)) // data-[orientation=horizontal]:h-1
            .w_full()
            .child(before)
            .child(indicator)
            .when(self.hit_slop > 0. && !disabled, |this| {
                // gpui: extensão `hit_slop` — a faixa invisível que aceita o
                // clique perto do trilho (atrás do polegar, que fica por cima).
                let down = shared.clone();
                let slop = self.hit_slop;
                this.child(
                    div()
                        .id((self.id.clone(), "hit"))
                        .absolute()
                        .left_0()
                        .right_0()
                        .top(px(-slop))
                        .bottom(px(-slop))
                        .on_mouse_down(
                            MouseButton::Left,
                            move |event: &MouseDownEvent, window, cx| {
                                // Dentro do trilho, o próprio controle já
                                // trata (e o polegar, por cima, também).
                                let skip = {
                                    let state = down.state.borrow();
                                    state.pressed
                                        || state
                                            .control
                                            .is_some_and(|c| c.contains(&event.position))
                                };
                                if !skip {
                                    down.press(event.position, false, window, cx)
                                }
                            },
                        ),
                )
            })
            .child(thumb_rail)
            .child(measure);
        let control = div()
            .id((self.id.clone(), "control"))
            .flex()
            .w_full()
            .min_w(px(176.)) // data-[orientation=horizontal]:min-w-44
            .when(!disabled, |this| {
                let down = shared.clone();
                this.on_mouse_down(
                    MouseButton::Left,
                    move |event: &MouseDownEvent, window, cx| {
                        down.press(event.position, false, window, cx)
                    },
                )
            })
            .child(track);
        let root = div()
            .id(self.id)
            .flex()
            .flex_col()
            .w_full()
            .refine_style(&self.style)
            .role(Role::Group)
            .children(self.children)
            .child(control);
        crate::context::Provider::new(SliderContext { value }, root.into_any_element())
    }
}

/// O que a forma de onda precisa do quadro.
struct Waveform {
    id: ElementId,
    samples: Rc<[u8]>,
    fraction: f32,
    value: f32,
    step: f32,
    label: Option<SharedString>,
    disabled: bool,
    /// O anel do foco pelo teclado, de 0 a 1.
    ring: f32,
    played: Hsla,
    rest: Hsla,
}

/// Extensão: o controle da forma de onda ([`Slider::waveform`]). As barras
/// se pintam num `canvas` a partir da largura que o controle recebe (mais
/// barras numa coluna larga, menos numa estreita), com o mesmo passo.
fn waveform_control(
    wave: Waveform,
    shared: &Rc<Shared>,
    state: &Rc<RefCell<State>>,
    focus: &FocusHandle,
    theme: &crate::theme::Theme,
) -> AnyElement {
    let Waveform {
        id,
        samples,
        fraction,
        value,
        step,
        label,
        disabled,
        ring,
        played,
        rest,
    } = wave;
    let (min, max) = (shared.min, shared.max);
    let measure = {
        let state = state.clone();
        let shared = shared.clone();
        canvas(
            move |bounds, _, _| {
                state.borrow_mut().control = Some(bounds);
            },
            move |bounds, _, window, _| {
                let width = f32::from(bounds.size.width);
                let height = f32::from(bounds.size.height);
                let pitch = WAVEFORM_BAR + WAVEFORM_GAP;
                let count = ((width + WAVEFORM_GAP) / pitch).floor().max(1.) as usize;
                // A primeira barra no começo do controle (a mesma coluna do
                // texto embaixo e do nome de um arquivo empilhado); a sobra
                // da divisão fica à direita.
                let left = 0.;
                let split = fraction * width;
                for (ix, level) in waveform_bars(&samples, count).into_iter().enumerate() {
                    let x = left + ix as f32 * pitch;
                    let bar = (level * height).max(WAVEFORM_MIN_BAR).round();
                    let y = ((height - bar) / 2.).round();
                    let color = if fraction > 0. && x + WAVEFORM_BAR / 2. <= split {
                        played
                    } else {
                        rest
                    };
                    window.paint_quad(
                        fill(
                            Bounds::new(
                                bounds.origin + crate::kit::point(px(x), px(y)),
                                crate::kit::size(px(WAVEFORM_BAR), px(bar)),
                            ),
                            color,
                        )
                        .corner_radii(px(WAVEFORM_BAR / 2.)),
                    );
                }
                if disabled {
                    return;
                }
                // O gesto segue o ponteiro pela janela toda até soltar.
                let moves = shared.clone();
                window.on_mouse_event(move |event: &MouseMoveEvent, phase, window, cx| {
                    if phase == DispatchPhase::Capture {
                        moves.drag(event, window, cx);
                    }
                });
                let ups = shared.clone();
                window.on_mouse_event(move |event: &MouseUpEvent, phase, window, cx| {
                    if phase == DispatchPhase::Capture && event.button == MouseButton::Left {
                        ups.release(window, cx);
                    }
                });
            },
        )
        .size_full()
    };
    let control = div()
        .id((id, "control"))
        .relative()
        .flex()
        .w_full()
        .min_w_0()
        .h(px(WAVEFORM_HEIGHT)) // gpui: extensão (forma de onda)
        .rounded(px(crate::theme::radius::SM)) // gpui: extensão (cantos do anel do foco)
        .when(ring > 0., |this| {
            this.shadow(crate::style::focus_ring_at(theme, ring))
        })
        .track_focus(&focus.clone().tab_index(0).tab_stop(!disabled))
        .role(Role::Slider)
        .aria_orientation(A11yOrientation::Horizontal)
        .aria_numeric_value(value as f64)
        .aria_min_numeric_value(min as f64)
        .aria_max_numeric_value(max as f64)
        .aria_numeric_value_step(step as f64)
        .when_some(label, |this, label| this.aria_label(label))
        .when(!disabled, |this| {
            let keys = shared.clone();
            let down = shared.clone();
            let increment = shared.clone();
            let decrement = shared.clone();
            let named = |key: &'static str| {
                let shared = shared.clone();
                move |window: &mut Window, cx: &mut App| shared.key_named(key, window, cx)
            };
            let (key_up, key_down, key_left, key_right) =
                (named("up"), named("down"), named("left"), named("right"));
            let (page_up, page_down) = (named("pageup"), named("pagedown"));
            let (home, end) = (named("home"), named("end"));
            use crate::scroll_area::{
                ScrollLineDown, ScrollLineLeft, ScrollLineRight, ScrollLineUp, ScrollPageDown,
                ScrollPageUp, ScrollToEnd, ScrollToStart,
            };
            this.cursor_pointer()
                .on_key_down(move |event, window, cx| {
                    if keys.key(event, window, cx) {
                        cx.stop_propagation();
                    }
                })
                // Dentro de uma área rolável, as mesmas teclas chegam como as
                // ações dela, antes do `on_key_down`: o controle as pega
                // (sem propagar) e a área não rola.
                .on_action(move |_: &ScrollLineUp, window, cx| key_up(window, cx))
                .on_action(move |_: &ScrollLineDown, window, cx| key_down(window, cx))
                .on_action(move |_: &ScrollLineLeft, window, cx| key_left(window, cx))
                .on_action(move |_: &ScrollLineRight, window, cx| key_right(window, cx))
                .on_action(move |_: &ScrollPageUp, window, cx| page_up(window, cx))
                .on_action(move |_: &ScrollPageDown, window, cx| page_down(window, cx))
                .on_action(move |_: &ScrollToStart, window, cx| home(window, cx))
                .on_action(move |_: &ScrollToEnd, window, cx| end(window, cx))
                .on_mouse_down(
                    MouseButton::Left,
                    move |event: &MouseDownEvent, window, cx| {
                        down.press(event.position, false, window, cx)
                    },
                )
                .on_a11y_action(AccessibleAction::Increment, move |_, window, cx| {
                    increment.step_by(1., window, cx)
                })
                .on_a11y_action(AccessibleAction::Decrement, move |_, window, cx| {
                    decrement.step_by(-1., window, cx)
                })
        })
        .child(measure);
    crate::field::blur_on_outside_click(control, focus.clone()).into_any_element()
}

/// `SliderValue`: o valor em texto, `flex justify-end text-sm`.
#[derive(IntoElement)]
pub struct SliderValue {
    format: Option<ValueFormat>,
    style: StyleRefinement,
}

type ValueFormat = Box<dyn FnOnce(&str, f32) -> SharedString>;

impl SliderValue {
    pub fn new() -> Self {
        Self {
            format: None,
            style: StyleRefinement::default(),
        }
    }

    /// O `children` em função do original: recebe o valor formatado e o
    /// valor.
    pub fn format(mut self, format: impl FnOnce(&str, f32) -> SharedString + 'static) -> Self {
        self.format = Some(Box::new(format));
        self
    }
}

impl Default for SliderValue {
    fn default() -> Self {
        Self::new()
    }
}

impl Styled for SliderValue {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for SliderValue {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let value = crate::context::current::<SliderContext>().map(|context| context.value);
        let text = value.map(|value| {
            let formatted = format_number(value);
            match self.format {
                Some(format) => format(&formatted, value),
                None => formatted.into(),
            }
        });
        div()
            .flex()
            .justify_end()
            .text_size(px(14.))
            .line_height(px(20.)) // text-sm
            .refine_style(&self.style)
            .when_some(text, |this, text| this.child(text))
    }
}

#[cfg(test)]
mod tests {
    use super::{format_number, key_value, pointer_value, round_to_step, value_to_fraction};

    #[test]
    fn value_becomes_a_fraction_of_the_range() {
        assert_eq!(value_to_fraction(50., 0., 100.), 0.5);
        assert_eq!(value_to_fraction(15., 5., 35.), 1. / 3.);
        assert_eq!(value_to_fraction(5., 0., 12.), 5. / 12.);
        assert_eq!(value_to_fraction(0., 0., 100.), 0.);
        // `min == max` não tem posição: fica no começo.
        assert_eq!(value_to_fraction(3., 3., 3.), 0.);
    }

    #[test]
    fn steps_count_from_min() {
        assert_eq!(round_to_step(9.4, 5., 3.), 8.);
        assert_eq!(round_to_step(10.5, 5., 3.), 13.);
        assert_eq!(round_to_step(42.4, 1., 0.), 42.);
        // `Math.round`: metade para cima.
        assert_eq!(round_to_step(42.5, 1., 0.), 43.);
        // As casas do passo: 0,1 + 0,2 não vira 0,30000000000000004.
        assert_eq!(round_to_step(0.3, 0.1, 0.), 0.3);
        assert_eq!(round_to_step(0.27, 0.05, 0.), 0.25);
        // Passo que não é positivo: contínuo.
        assert_eq!(round_to_step(42.25, 0., 0.), 42.25);
    }

    #[test]
    fn keys_move_by_step_large_step_and_ends() {
        let key =
            |key: &str, shift: bool, value: f32| key_value(key, shift, value, 0., 100., 1., 10.);
        assert_eq!(key("right", false, 50.), Some(51.));
        assert_eq!(key("up", false, 50.), Some(51.));
        assert_eq!(key("left", false, 50.), Some(49.));
        assert_eq!(key("down", false, 50.), Some(49.));
        assert_eq!(key("right", true, 50.), Some(60.));
        assert_eq!(key("left", true, 50.), Some(40.));
        assert_eq!(key("pageup", false, 50.), Some(60.));
        assert_eq!(key("pagedown", false, 50.), Some(40.));
        assert_eq!(key("home", false, 50.), Some(0.));
        assert_eq!(key("end", false, 50.), Some(100.));
        assert_eq!(key("pageup", false, 95.), Some(100.));
        assert_eq!(key("left", false, 0.), Some(0.));
        assert_eq!(key("a", false, 50.), None);
        // Parte do valor arredondado ao passo (de `min`): 7 → 5 + 5 = 10.
        assert_eq!(key_value("right", false, 7., 0., 35., 5., 10.), Some(10.));
        assert_eq!(key_value("right", false, 15., 5., 35., 1., 10.), Some(16.));
        // Passo decimal sem erro de arredondamento.
        assert_eq!(key_value("up", false, 0.2, 0., 1., 0.1, 0.5), Some(0.3));
    }

    #[test]
    fn waveform_bars_follow_the_loudest_sample() {
        use super::waveform_bars;
        assert_eq!(waveform_bars(&[0, 50, 100, 25], 2), vec![0.5, 1.]);
        assert_eq!(waveform_bars(&[10, 20], 4), vec![0.5, 0.5, 1., 1.]);
        assert_eq!(waveform_bars(&[], 3), vec![0.; 3]);
        assert!(waveform_bars(&[1, 2, 3], 0).is_empty());
    }

    #[test]
    fn the_pointer_maps_inside_the_thumb_edges() {
        // Controle de 256 px a partir de 100, polegar de 16 (meia largura 8).
        let at = |x: f32, offset: f32| pointer_value(x, 100., 256., 8., offset, 0., 100., 1.);
        // O centro do polegar vai de 8 a 248: 128 é o meio.
        assert_eq!(at(228., 0.), 50.);
        assert_eq!(at(108., 0.), 0.);
        assert_eq!(at(100., 0.), 0.);
        assert_eq!(at(348., 0.), 100.);
        assert_eq!(at(400., 0.), 100.);
        // Apertado 3 px à direita do centro: o valor segue o centro.
        assert_eq!(at(231., 3.), 50.);
        // Com passo, a partir de `min`.
        assert_eq!(pointer_value(160., 100., 256., 8., 0., 5., 35., 5.), 10.);
    }

    #[test]
    fn numbers_format_like_intl() {
        assert_eq!(format_number(50.), "50");
        assert_eq!(format_number(0.), "0");
        assert_eq!(format_number(2.5), "2.5");
        assert_eq!(format_number(1.23456), "1.235");
        assert_eq!(format_number(1234.), "1,234");
        assert_eq!(format_number(-1234567.5), "-1,234,567.5");
    }
}
