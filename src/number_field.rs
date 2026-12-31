//! Number Field — `apps/ui/registry/default/ui/number-field.tsx` do coss ui,
//! com o comportamento do `NumberField` do Base UI e o padrão Spinbutton do
//! WAI-ARIA APG.
//!
//! | Parte | Classes do coss | Aqui |
//! |---|---|---|
//! | `NumberField` | `flex w-full flex-col items-start gap-2` | coluna, espaço 8: o rótulo de arrastar e o grupo |
//! | `NumberFieldGroup` | `relative flex w-full justify-between rounded-lg border border-input bg-background not-dark:bg-clip-padding text-base text-foreground shadow-xs/5 ring-ring/24 transition-shadow sm:text-sm dark:bg-input/32` | [`crate::field`], a moldura dos campos |
//! | | `focus-within:border-ring focus-within:ring-[3px] has-aria-invalid:border-destructive/36 focus-within:has-aria-invalid:border-destructive/64 focus-within:has-aria-invalid:ring-destructive/16 dark:has-aria-invalid:ring-destructive/24 [[data-disabled],:focus-within,[aria-invalid]]:shadow-none` | os estados da moldura |
//! | | `before:pointer-events-none before:absolute before:inset-0 before:rounded-[calc(var(--radius-lg)-1px)] not-data-disabled:not-focus-within:not-aria-invalid:before:shadow-[0_1px_--theme(--color-black/4%)] dark:not-data-disabled:not-focus-within:not-aria-invalid:before:shadow-[0_-1px_--theme(--color-white/6%)]` | o reflexo da moldura |
//! | | `data-disabled:pointer-events-none data-disabled:opacity-64` | `disabled` |
//! | | `[&_svg:not([class*='size-'])]:size-4.5 sm:[&_svg:not([class*='size-'])]:size-4 [&_svg]:pointer-events-none [&_svg]:shrink-0` | ícones de 16 px |
//! | `NumberFieldDecrement`, `NumberFieldIncrement` | `relative flex shrink-0 cursor-pointer items-center justify-center in-data-[size=sm]:px-[calc(--spacing(2.5)-1px)] px-[calc(--spacing(3)-1px)] transition-colors hover:bg-accent` | lados de 11 (9 no `sm`), fundo em 150 ms |
//! | | `rounded-s-[calc(var(--radius-lg)-1px)]`, `rounded-e-[calc(var(--radius-lg)-1px)]` | cantos de fora de 9 |
//! | `NumberFieldInput` | `h-8.5 in-data-[size=lg]:h-9.5 in-data-[size=sm]:h-7.5 w-full min-w-0 grow bg-transparent in-data-[size=sm]:px-[calc(--spacing(2.5)-1px)] px-[calc(--spacing(3)-1px)] text-center text-foreground tabular-nums sm:h-7.5 sm:in-data-[size=lg]:h-8.5 sm:in-data-[size=sm]:h-6.5` | o [`crate::Input`] sem moldura, centrado, algarismos de mesma largura |
//! | | `in-data-[size=lg]:leading-9.5 in-data-[size=sm]:leading-7.5 leading-8.5 outline-none sm:in-data-[size=lg]:leading-8.5 sm:in-data-[size=sm]:leading-8.5 sm:leading-7.5` | a linha na altura do campo |
//! | `NumberFieldScrubArea` | `flex cursor-ew-resize` com o `Label` | [`NumberField::scrub_label`] |
//!
//! Classes sem efeito neste arquivo, porque a `field::frame` e o
//! [`crate::Input`] já as desenham: `rounded-lg`, `text-foreground`,
//! `ring-ring/24`, `sm:text-sm`, `bg-transparent` e `sm:h-7.5` (a altura de
//! [`InputSize::metrics`]). O `flex flex-col items-start gap-2` do
//! `p-number-field-5` é a mesma coluna da raiz.
//!
//! Comportamento:
//!
//! - **Teclado**: ↑ e ↓ somam `step` (Shift: `large_step`), Page Up e Page
//!   Down `large_step`, Home e End vão ao mínimo e ao máximo (sem eles, movem
//!   o cursor do texto, como no Base UI). O passo parte do que está escrito.
//! - **Texto**: o digitado vale no Enter e ao sair do campo, limitado ao
//!   mínimo e ao máximo; o que não é número volta ao valor anterior; vazio é
//!   `None`.
//! - **Botões**: fora do Tab; segurar repete (a cada 60 ms depois de 400 ms,
//!   como o Base UI) até soltar, chegar ao limite ou o ponteiro sair do botão,
//!   e volta com ele. O foco vai para o texto.
//! - **Números**: sem `min` e `max`, os inteiros exatos do JavaScript
//!   (±9.007.199.254.740.991); um limite, passo ou valor que não é número
//!   (`NaN`, infinito) não conta. Com [`NumberFormat::decimals`], o valor
//!   também se arredonda.
//! - **Avisos**: `on_change` a cada valor novo; `on_commit` quando a ação
//!   termina (tecla, soltar o botão ou o rótulo, Enter, sair do campo).
//!
//! - Not ported: `pointer-coarse:after:absolute pointer-coarse:after:size-full pointer-coarse:after:min-h-11 pointer-coarse:after:min-w-11` (toque).
//! - Not ported: `NumberFieldPrimitive.ScrubAreaCursor` (`drop-shadow-[0_1px_1px_#0008] filter`, o `CursorGrowIcon`): o Base UI prende o ponteiro e desenha outro no lugar; aqui o cursor do sistema (`ew-resize`) anda.
//! - Not ported: `allowWheelScrub`, `snapOnStep`, `smallStep` (Alt), o aviso a cada letra digitada e o bloqueio de letras.

use std::cell::Cell;
use std::rc::Rc;
use std::time::Duration;

use crate::field::{FrameState, focus_progress, frame};
use crate::icon::{Icon, IconName};
use crate::input::{Input, InputSize};
use crate::kit::base::A11yDisabledExt as _;
use crate::kit::base::input::{Enter, InputEvent, InputState, MoveDown, MoveEnd, MoveHome};
use crate::kit::base::input::{MovePageDown, MovePageUp, MoveUp};
use crate::kit::{
    AccessibleAction, App, AppContext as _, Bounds, Context, Element, ElementId, Entity,
    Focusable as _, InteractiveElement as _, IntoElement, KeyBinding, MouseButton, MouseMoveEvent,
    MouseUpEvent, ParentElement, Pixels, Point, RenderOnce, Role, SharedString,
    StatefulInteractiveElement as _, Styled, Subscription, Task, TextAlign, Window, canvas, div,
    prelude::FluentBuilder as _, px,
};
use crate::label::Label;
use crate::style::tabular_nums;
use crate::theme::ActiveTheme;

crate::kit::actions!(coss_number_field, [LargeUp, LargeDown]);

const CONTEXT: &str = "NumberField";

/// Shift com as setas: no editor do Kit elas selecionam linhas, que um campo
/// de uma linha não tem.
pub fn init(cx: &mut App) {
    let context = Some("NumberField > Input");
    cx.bind_keys([
        KeyBinding::new("shift-up", LargeUp, context),
        KeyBinding::new("shift-down", LargeDown, context),
    ]);
}

/// `START_AUTO_CHANGE_DELAY` e `CHANGE_VALUE_TICK_DELAY` do Base UI: passada a
/// espera, começa o intervalo, e o primeiro passo é no fim dele.
const REPEAT_START: Duration = Duration::from_millis(400 + 60);
const REPEAT_EVERY: Duration = Duration::from_millis(60);
/// `pixelSensitivity` do `NumberFieldScrubArea`: quanto se arrasta até contar.
const SCRUB_PIXELS: f32 = 2.;
/// `Number.MAX_SAFE_INTEGER`: o limite de quem não deu um.
const SAFE: f64 = 9_007_199_254_740_991.;

type ValueHandler = Rc<dyn Fn(Option<f64>, &mut Window, &mut App)>;
type Formatter = Rc<dyn Fn(f64) -> String>;
type Parser = Rc<dyn Fn(&str) -> Option<f64>>;

/// Como o número vira texto e o texto vira número.
#[derive(Clone)]
pub struct NumberFormat {
    group: Option<char>,
    decimal: char,
    min_decimals: usize,
    max_decimals: usize,
    /// As casas foram pedidas: o valor também se arredonda.
    rounds: bool,
    prefix: SharedString,
    suffix: SharedString,
    custom: Option<(Formatter, Parser)>,
}

impl Default for NumberFormat {
    /// O `Intl.NumberFormat` em inglês: `16,384` e `0.5`, até 3 casas.
    fn default() -> Self {
        Self {
            group: Some(','),
            decimal: '.',
            min_decimals: 0,
            max_decimals: 3,
            rounds: false,
            prefix: SharedString::default(),
            suffix: SharedString::default(),
            custom: None,
        }
    }
}

impl NumberFormat {
    /// Português do Brasil: `16.384` e `0,5`.
    pub fn pt_br() -> Self {
        Self {
            group: Some('.'),
            decimal: ',',
            ..Self::default()
        }
    }

    /// Formato próprio, com a volta: `parse` devolve `None` para o que não é
    /// número.
    pub fn custom(
        format: impl Fn(f64) -> String + 'static,
        parse: impl Fn(&str) -> Option<f64> + 'static,
    ) -> Self {
        Self {
            custom: Some((Rc::new(format), Rc::new(parse))),
            ..Self::default()
        }
    }

    /// O separador de milhar (`None`: nenhum).
    pub fn group(mut self, group: Option<char>) -> Self {
        self.group = group;
        self
    }

    /// Quantas casas decimais, no mínimo e no máximo (até 15). O valor do campo
    /// também passa a se arredondar a elas, como no Base UI.
    pub fn decimals(mut self, min: usize, max: usize) -> Self {
        self.max_decimals = max.min(15);
        self.min_decimals = min.min(self.max_decimals);
        self.rounds = true;
        self
    }

    /// Texto antes do número (`$`).
    pub fn prefix(mut self, prefix: impl Into<SharedString>) -> Self {
        self.prefix = prefix.into();
        self
    }

    /// Texto depois do número (`" MB"`).
    pub fn suffix(mut self, suffix: impl Into<SharedString>) -> Self {
        self.suffix = suffix.into();
        self
    }

    /// O valor nas casas pedidas em [`Self::decimals`].
    fn round(&self, value: f64) -> f64 {
        if !self.rounds || self.custom.is_some() {
            return value;
        }
        round_text(value.abs(), self.max_decimals)
            .parse::<f64>()
            .map_or(value, |rounded| rounded.copysign(value))
    }

    pub fn format(&self, value: f64) -> String {
        if let Some((format, _)) = &self.custom {
            return format(value);
        }
        let digits = round_text(value.abs(), self.max_decimals);
        let (whole, fraction) = digits.split_once('.').unwrap_or((&digits, ""));
        let kept = fraction.trim_end_matches('0').len().max(self.min_decimals);
        let fraction = &fraction[..kept.min(fraction.len())];
        let zero = digits.bytes().all(|b| matches!(b, b'0' | b'.'));
        let mut text = String::new();
        if value < 0. && !zero {
            text.push('-');
        }
        text.push_str(&self.prefix);
        for (ix, digit) in whole.chars().enumerate() {
            if ix > 0
                && (whole.len() - ix).is_multiple_of(3)
                && let Some(group) = self.group
            {
                text.push(group);
            }
            text.push(digit);
        }
        if !fraction.is_empty() {
            text.push(self.decimal);
            text.push_str(fraction);
        }
        text.push_str(&self.suffix);
        text
    }

    pub fn parse(&self, text: &str) -> Option<f64> {
        if let Some((_, parse)) = &self.custom {
            return parse(text).filter(|value| value.is_finite());
        }
        let mut text = text.trim();
        let mut negative = false;
        if let Some(rest) = text.strip_prefix(['-', '−']) {
            (negative, text) = (true, rest.trim_start());
        }
        text = text
            .strip_prefix(self.prefix.trim())
            .unwrap_or(text)
            .trim_start();
        text = text
            .strip_suffix(self.suffix.trim())
            .unwrap_or(text)
            .trim_end();
        let mut plain = String::new();
        for c in text.chars() {
            match c {
                '0'..='9' => plain.push(c),
                c if c == self.decimal => plain.push('.'),
                c if Some(c) == self.group || c.is_whitespace() => {}
                _ => return None,
            }
        }
        // Só algarismos e um ponto: `f64` recusa o resto (vazio, dois pontos).
        // Algarismos demais viram infinito, que também não é número.
        let value = plain.parse().ok().filter(|value: &f64| value.is_finite())?;
        Some(if negative { -value } else { value })
    }
}

/// `value` (sem sinal) com `places` casas; o meio vai para cima, como no
/// `Intl.NumberFormat` (o `format!` do Rust leva 2,5 ao par, 2).
fn round_text(value: f64, places: usize) -> String {
    let text = format!("{value}");
    let (whole, fraction) = text.split_once('.').unwrap_or((&text, ""));
    let up = (fraction.as_bytes().get(places)).is_some_and(|digit| *digit >= b'5');
    let mut digits = format!("{whole}{:0<places$.places$}", fraction).into_bytes();
    if up {
        let kept = digits.iter().rposition(|digit| *digit != b'9');
        let from = kept.map_or(0, |ix| ix + 1);
        digits[from..].fill(b'0');
        match kept {
            Some(ix) => digits[ix] += 1,
            None => digits.insert(0, b'1'),
        }
    }
    if places > 0 {
        digits.insert(digits.len() - places, b'.');
    }
    String::from_utf8(digits).unwrap_or(text)
}

/// O que o campo recebeu no último quadro, para os gestos e as teclas.
#[derive(Clone)]
struct Props {
    controlled: Option<Option<f64>>,
    min: Option<f64>,
    max: Option<f64>,
    step: f64,
    large_step: f64,
    disabled: bool,
    format: NumberFormat,
    on_change: Option<ValueHandler>,
    on_commit: Option<ValueHandler>,
}

/// Um botão apertado.
struct Held {
    up: bool,
    /// O ponteiro está em cima dele.
    over: bool,
}

/// O rótulo sendo arrastado.
struct Scrub {
    /// Onde o ponteiro estava no último movimento.
    x: f32,
    /// Quanto andou desde a última vez que contou.
    moved: f32,
    /// O pedaço de pixel que sobrou do último movimento: numa tela a 150% o
    /// ponteiro anda em frações, e o navegador conta pixels inteiros.
    rest: f32,
}

struct State {
    input: Entity<InputState>,
    /// O valor de agora. No controlado, o do último quadro mais o que os
    /// gestos avisaram depois dele.
    value: Option<f64>,
    /// O texto que o campo pôs; diferente do que está lá, há algo digitado.
    written: SharedString,
    props: Props,
    /// Segurar um botão: soltar a tarefa para de repetir.
    repeat: Option<Task<()>>,
    /// O valor antes do gesto, para o `on_commit` só avisar se mudou.
    gesture: Option<Option<f64>>,
    held: Option<Held>,
    scrub: Option<Scrub>,
    /// As caixas dos botões de menos e de mais.
    buttons: [Rc<Cell<Option<Bounds<Pixels>>>>; 2],
    /// Os avisos ainda por dar.
    notices: Vec<(ValueHandler, Option<f64>)>,
    _events: Subscription,
}

/// `value` andado de `by`, sem a sujeira do ponto flutuante (0,1 + 0,2), como o
/// `removeFloatingPointErrors`: 15 algarismos, se a diferença é só sujeira.
fn add(value: f64, by: f64) -> f64 {
    let sum = value + by;
    let clean: f64 = format!("{sum:.14e}").parse().unwrap_or(sum);
    let dust = (f64::EPSILON * sum.abs().max(1.)).min(1e-10);
    if (clean - sum).abs() <= dust {
        clean
    } else {
        sum
    }
}

/// Muda o campo e avisa o app na hora: quem recebe o Enter em seguida (o
/// `Form`) já encontra o valor novo.
fn act(
    state: &Entity<State>,
    window: &mut Window,
    cx: &mut App,
    change: impl FnOnce(&mut State, &mut Window, &mut Context<State>),
) {
    let notices = state.update(cx, |state, cx| {
        change(state, window, cx);
        std::mem::take(&mut state.notices)
    });
    for (handler, value) in notices {
        handler(value, window, cx);
    }
}

impl State {
    fn new(props: Props, value: Option<f64>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let input = cx.new(|cx| {
            let mut input = InputState::new(window, cx);
            input.set_text_align(TextAlign::Center, cx); // text-center
            input
        });
        let events = cx.subscribe_in(&input, window, |this, _, event, window, cx| match event {
            InputEvent::Blur => {
                this.commit_text(window, cx);
                this.notify_later(window, cx);
            }
            InputEvent::Change => cx.notify(),
            _ => {}
        });
        Self {
            input,
            value,
            written: SharedString::default(),
            props,
            repeat: None,
            gesture: None,
            held: None,
            scrub: None,
            buttons: Default::default(),
            notices: Vec::new(),
            _events: events,
        }
    }

    fn text_of(&self, value: Option<f64>) -> SharedString {
        value
            .map(|value| self.props.format.format(value))
            .unwrap_or_default()
            .into()
    }

    /// Há algo digitado que ainda não vale.
    fn typed(&self, cx: &App) -> bool {
        self.input.read(cx).value() != self.written
    }

    /// Põe o texto do valor no campo.
    fn write(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let text = self.text_of(self.value);
        self.written = text.clone();
        self.input.update(cx, |input, cx| {
            if input.value() != text {
                input.set_value(text, window, cx);
            }
        });
    }

    fn min(&self) -> f64 {
        self.props.min.unwrap_or(-SAFE)
    }

    fn max(&self) -> f64 {
        self.props.max.unwrap_or(SAFE)
    }

    fn clamp(&self, value: f64) -> f64 {
        value.max(self.min()).min(self.max())
    }

    /// Os avisos de quem mudou sozinho (a repetição, sair do campo), com o
    /// estado já solto.
    fn notify_later(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        for (handler, value) in std::mem::take(&mut self.notices) {
            window.defer(cx, move |window, cx| handler(value, window, cx));
        }
    }

    /// O valor de onde o passo parte: o digitado, se é um número.
    fn current(&self, cx: &App) -> Option<f64> {
        if self.typed(cx) {
            self.props
                .format
                .parse(&self.input.read(cx).value())
                .or(self.value)
        } else {
            self.value
        }
    }

    fn set(&mut self, value: Option<f64>, window: &mut Window, cx: &mut Context<Self>) {
        // Limitar antes de arredondar, e de novo se o arredondado passou.
        let value = value.map(|value| self.clamp(self.props.format.round(self.clamp(value))));
        let changed = value != self.value;
        self.value = value;
        self.write(window, cx);
        cx.notify();
        if changed && let Some(on_change) = self.props.on_change.clone() {
            self.notices.push((on_change, value));
        }
    }

    fn commit(&mut self, before: Option<f64>) {
        let value = self.value;
        if value != before
            && let Some(on_commit) = self.props.on_commit.clone()
        {
            self.notices.push((on_commit, value));
        }
    }

    /// Enter ou sair do campo: o digitado passa a valer.
    fn commit_text(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.typed(cx) || self.props.disabled {
            return;
        }
        let before = self.value;
        let text = self.input.read(cx).value();
        let value = if text.trim().is_empty() {
            None
        } else {
            self.props.format.parse(&text).or(before)
        };
        self.set(value, window, cx);
        self.commit(before);
    }

    /// Anda `by`; sem valor, começa no zero (ou no limite mais perto dele).
    fn step(&mut self, by: f64, window: &mut Window, cx: &mut Context<Self>) {
        if self.props.disabled {
            return;
        }
        let next = match self.current(cx) {
            Some(value) => add(value, by),
            None => 0.,
        };
        self.set(Some(next), window, cx);
    }

    /// Uma tecla: anda e já vale.
    fn key(&mut self, by: f64, window: &mut Window, cx: &mut Context<Self>) {
        let before = self.value;
        self.step(by, window, cx);
        self.commit(before);
    }

    fn jump(&mut self, to: f64, window: &mut Window, cx: &mut Context<Self>) {
        if self.props.disabled {
            return;
        }
        let before = self.value;
        self.set(Some(to), window, cx);
        self.commit(before);
    }

    /// O botão desabilitado do Base UI: não há mais para onde andar.
    fn at_limit(&self, up: bool, cx: &App) -> bool {
        match (self.current(cx), up) {
            (Some(value), true) => value >= self.max(),
            (Some(value), false) => value <= self.min(),
            (None, _) => false,
        }
    }

    fn press(&mut self, up: bool, large: bool, window: &mut Window, cx: &mut Context<Self>) {
        if self.props.disabled || self.at_limit(up, cx) {
            return;
        }
        self.input.update(cx, |input, cx| input.focus(window, cx));
        self.gesture = Some(self.value);
        self.held = Some(Held { up, over: true });
        self.hold(up, large, window, cx);
    }

    /// O primeiro passo e, segurando, os seguintes.
    fn hold(&mut self, up: bool, large: bool, window: &mut Window, cx: &mut Context<Self>) {
        let size = if large {
            self.props.large_step
        } else {
            self.props.step
        };
        let by = if up { size } else { -size };
        self.step(by, window, cx);
        self.repeat = Some(cx.spawn_in(window, async move |this, cx| {
            let mut wait = REPEAT_START;
            loop {
                cx.background_executor().timer(wait).await;
                wait = REPEAT_EVERY;
                let going = this.update_in(cx, |this, window, cx| {
                    let going = !this.props.disabled && !this.at_limit(up, cx);
                    if going {
                        this.step(by, window, cx);
                        this.notify_later(window, cx);
                    }
                    going
                });
                if !going.unwrap_or(false) {
                    break;
                }
            }
        }));
    }

    /// O ponteiro andou com um botão apertado: fora dele a repetição para, de
    /// volta recomeça.
    fn hold_to(
        &mut self,
        to: Point<Pixels>,
        large: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(held) = &mut self.held else { return };
        let up = held.up;
        let bounds = self.buttons[usize::from(up)].get();
        let over = bounds.is_some_and(|bounds| bounds.contains(&to));
        if over == held.over {
            return;
        }
        held.over = over;
        self.repeat = None;
        if over && !self.at_limit(up, cx) {
            self.hold(up, large, window, cx);
        }
    }

    /// Soltou o botão ou o rótulo, em qualquer lugar da janela.
    fn release(&mut self, cx: &mut Context<Self>) {
        self.repeat = None;
        self.held = None;
        self.scrub = None;
        if let Some(before) = self.gesture.take() {
            self.commit(before);
            cx.notify();
        }
    }

    /// Como no Base UI: passados 2 px, o valor anda o tamanho do movimento, um
    /// passo por pixel (devagar, dá um passo a cada 2 px).
    fn scrub_to(&mut self, x: f32, large: bool, window: &mut Window, cx: &mut Context<Self>) {
        let Some(scrub) = &mut self.scrub else { return };
        let by = x - scrub.x + scrub.rest;
        let pixels = by.trunc();
        (scrub.x, scrub.rest) = (x, by - pixels);
        scrub.moved += pixels;
        if scrub.moved.abs() < SCRUB_PIXELS {
            return;
        }
        scrub.moved = 0.;
        let size = if large {
            self.props.large_step
        } else {
            self.props.step
        };
        self.step(size * f64::from(pixels), window, cx);
    }
}

/// Um campo numérico com os botões de menos e de mais.
///
/// ```ignore
/// NumberField::new("hash")
///     .value(Some(hash))
///     .min(1.)
///     .max(16_384.)
///     .format(NumberFormat::pt_br())
///     .accessibility_label("Hash")
///     .on_change(|value, _, cx| { /* … */ })
/// ```
#[derive(IntoElement)]
pub struct NumberField {
    id: ElementId,
    size: InputSize,
    invalid: bool,
    default_value: Option<f64>,
    label: Option<SharedString>,
    title: Option<Label>,
    scrub_label: Option<SharedString>,
    decrement_label: SharedString,
    increment_label: SharedString,
    props: Props,
}

impl NumberField {
    /// Guarda o próprio valor; com [`Self::value`], o valor é do app.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            size: InputSize::Default,
            invalid: false,
            default_value: None,
            label: None,
            title: None,
            scrub_label: None,
            decrement_label: "Decrease".into(),
            increment_label: "Increase".into(),
            props: Props {
                controlled: None,
                min: None,
                max: None,
                step: 1.,
                large_step: 10.,
                disabled: false,
                format: NumberFormat::default(),
                on_change: None,
                on_commit: None,
            },
        }
    }

    /// `value` controlado (`None`: vazio): o campo mostra este valor e avisa
    /// os novos em [`Self::on_change`].
    pub fn value(mut self, value: Option<f64>) -> Self {
        self.props.controlled = Some(value.filter(|value| value.is_finite()));
        self
    }

    /// O primeiro valor de um campo que guarda o próprio.
    pub fn default_value(mut self, value: f64) -> Self {
        self.default_value = Some(value).filter(|value| value.is_finite());
        self
    }

    pub fn min(mut self, min: f64) -> Self {
        self.props.min = Some(min).filter(|min| min.is_finite());
        self
    }

    pub fn max(mut self, max: f64) -> Self {
        self.props.max = Some(max).filter(|max| max.is_finite());
        self
    }

    /// O passo das setas e dos botões (padrão 1).
    pub fn step(mut self, step: f64) -> Self {
        if step.is_finite() {
            self.props.step = step;
        }
        self
    }

    /// O passo de Page Up, Page Down e Shift (padrão 10).
    pub fn large_step(mut self, step: f64) -> Self {
        if step.is_finite() {
            self.props.large_step = step;
        }
        self
    }

    pub fn size(mut self, size: InputSize) -> Self {
        self.size = size;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.props.disabled = disabled;
        self
    }

    /// `aria-invalid`.
    pub fn invalid(mut self, invalid: bool) -> Self {
        self.invalid = invalid;
        self
    }

    pub fn format(mut self, format: NumberFormat) -> Self {
        self.props.format = format;
        self
    }

    /// Um [`Label`] em cima do campo (`htmlFor`): o clique nele foca o campo,
    /// e o texto dá o nome ao campo.
    pub fn label(mut self, label: Label) -> Self {
        self.title = Some(label);
        self
    }

    /// `NumberFieldScrubArea`: o rótulo em cima do campo, que muda o valor ao
    /// ser arrastado para os lados e dá o nome ao campo.
    pub fn scrub_label(mut self, label: impl Into<SharedString>) -> Self {
        self.scrub_label = Some(label.into());
        self
    }

    /// O nome do campo para o leitor de tela.
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Os nomes dos botões de menos e de mais (padrão "Decrease" e "Increase").
    pub fn button_labels(
        mut self,
        decrement: impl Into<SharedString>,
        increment: impl Into<SharedString>,
    ) -> Self {
        self.decrement_label = decrement.into();
        self.increment_label = increment.into();
        self
    }

    /// `onValueChange`: a cada valor novo, inclusive enquanto se segura.
    pub fn on_change(
        mut self,
        handler: impl Fn(Option<f64>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.props.on_change = Some(Rc::new(handler));
        self
    }

    /// `onValueCommitted`: quando a ação termina com outro valor.
    pub fn on_commit(
        mut self,
        handler: impl Fn(Option<f64>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.props.on_commit = Some(Rc::new(handler));
        self
    }
}

/// Um dos botões (`up`: o de mais).
fn stepper(
    id: &ElementId,
    state: &Entity<State>,
    up: bool,
    label: SharedString,
    padding: f32,
    window: &mut Window,
    cx: &mut App,
) -> impl Element + use<> {
    let theme = *cx.theme();
    let name = if up { "increment" } else { "decrement" };
    let hovered = window.use_keyed_state((id.clone(), format!("{name}-hover")), cx, |_, _| false);
    let on = *hovered.read(cx) && !state.read(cx).props.disabled;
    let shade = focus_progress((id.clone(), format!("{name}-shade")), on, window, cx);
    let inner = px(9.); // rounded-[calc(var(--radius-lg)-1px)]
    let own = state.read(cx);
    let disabled = own.props.disabled;
    // No limite o botão do Base UI também está desabilitado, sem mudar de cara.
    let off = disabled || own.at_limit(up, cx);
    let bounds = own.buttons[usize::from(up)].clone();
    let (press, reader) = (state.clone(), state.clone());
    div()
        .id((id.clone(), name))
        .role(Role::Button)
        .aria_label(label)
        .relative()
        .flex()
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .px(px(padding))
        .map(|this| match up {
            true => this.rounded_tr(inner).rounded_br(inner),
            false => this.rounded_tl(inner).rounded_bl(inner),
        })
        .when(shade > 0., |this| this.bg(theme.accent.opacity(shade)))
        .when(!disabled, |this| {
            this.cursor_pointer()
                .on_hover(move |on, _, cx| {
                    hovered.update(cx, |hovered, cx| {
                        *hovered = *on;
                        cx.notify();
                    })
                })
                .on_mouse_down(MouseButton::Left, move |event, window, cx| {
                    // O foco fica no texto (e não na moldura nem em volta).
                    window.prevent_default();
                    let large = event.modifiers.shift;
                    act(&press, window, cx, |state, window, cx| {
                        state.press(up, large, window, cx)
                    });
                })
        })
        .when(!off, |this| {
            this.on_a11y_action(AccessibleAction::Click, move |_, window, cx| {
                act(&reader, window, cx, |state, window, cx| {
                    let step = state.props.step;
                    state.key(if up { step } else { -step }, window, cx)
                });
            })
        })
        .child(Icon::new(if up { IconName::Plus } else { IconName::Minus }).size(16.))
        .child(
            canvas(move |area, _, _| bounds.set(Some(area)), |_, _, _, _| {})
                .absolute()
                .top_0()
                .left_0()
                .size_full(),
        )
        .a11y_disabled(off)
}

impl RenderOnce for NumberField {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let (id, props) = (self.id, self.props);
        let first = props.controlled.unwrap_or(self.default_value);
        let state = window.use_keyed_state((id.clone(), "state"), cx, {
            let props = props.clone();
            move |window, cx| State::new(props, first, window, cx)
        });
        state.update(cx, |state, cx| {
            state.props = props.clone();
            if let Some(value) = props.controlled {
                state.value = value;
            }
            if props.disabled {
                state.repeat = None;
                state.held = None;
                state.scrub = None;
                state.gesture = None;
            }
            // Um valor ou formato novo aparece, mas não apaga o que se digita.
            if state.text_of(state.value) != state.written && !state.typed(cx)
                || state.typed(cx) && props.disabled
            {
                state.write(window, cx);
            }
        });
        let input = state.read(cx).input.clone();
        let value = state.read(cx).value;
        let focus = input.read(cx).focus_handle(cx);
        let focused = focus.is_focused(window);
        let padding = self.size.metrics().padding_x;
        let name = self
            .label
            .or(self.title.as_ref().and_then(Label::text))
            .or(self.scrub_label.clone());
        let title = self.title.map(|title| match props.disabled {
            true => title,
            false => title.id((id.clone(), "label")).html_for(focus.clone()),
        });

        let mut text = Input::new(&input).size(self.size).disabled(props.disabled);
        text.unstyled = true;
        // O papel e o valor vão na moldura: o editor não entra na árvore.
        let text = text.access(crate::input::InputAccess {
            role: None,
            expanded: None,
        });

        macro_rules! keys {
            ($this:expr, $($action:ty => |$s:ident| $by:expr),* $(,)?) => {
                $this$(.capture_action({
                    let state = state.clone();
                    move |_: &$action, window, cx| {
                        cx.stop_propagation();
                        act(&state, window, cx, |$s, window, cx| {
                            let by = $by;
                            $s.key(by, window, cx)
                        });
                    }
                }))*
            };
        }
        let ring = focus_progress((id.clone(), "ring"), focused, window, cx);
        let decrement = stepper(
            &id,
            &state,
            false,
            self.decrement_label,
            padding,
            window,
            cx,
        );
        let increment = stepper(&id, &state, true, self.increment_label, padding, window, cx);
        let release = state.clone();
        let group = frame(
            &theme,
            FrameState {
                focused,
                invalid: self.invalid,
                disabled: props.disabled,
                ring,
            },
            None,
        )
        .id((id.clone(), "group"))
        .role(Role::SpinButton)
        .key_context(CONTEXT)
        // Fora do Tab: a parada é a do editor, que tem este mesmo foco.
        // Desabilitado, nem o ponteiro o dá.
        .when(!props.disabled, |this| {
            this.track_focus(&focus.clone().tab_stop(false))
        })
        .when_some(name, |this, name| this.aria_label(name))
        .when_some(value, |this, value| {
            this.aria_numeric_value(value)
                .aria_value(props.format.format(value))
        })
        .when_some(props.min, |this, min| this.aria_min_numeric_value(min))
        .when_some(props.max, |this, max| this.aria_max_numeric_value(max))
        .aria_numeric_value_step(props.step)
        .map(|this| crate::field::blur_on_outside_click(this, focus))
        .when(!props.disabled, |this| {
            let this = keys!(this,
                MoveUp => |s| s.props.step,
                MoveDown => |s| -s.props.step,
                LargeUp => |s| s.props.large_step,
                LargeDown => |s| -s.props.large_step,
                MovePageUp => |s| s.props.large_step,
                MovePageDown => |s| -s.props.large_step,
            );
            let (enter, up, down) = (state.clone(), state.clone(), state.clone());
            this.capture_action(move |_: &Enter, window, cx| {
                act(&enter, window, cx, State::commit_text);
            })
            .when_some(props.min, |this, min| {
                let state = state.clone();
                this.capture_action(move |_: &MoveHome, window, cx| {
                    cx.stop_propagation();
                    act(&state, window, cx, |state, window, cx| {
                        state.jump(min, window, cx)
                    });
                })
            })
            .when_some(props.max, |this, max| {
                let state = state.clone();
                this.capture_action(move |_: &MoveEnd, window, cx| {
                    cx.stop_propagation();
                    act(&state, window, cx, |state, window, cx| {
                        state.jump(max, window, cx)
                    });
                })
            })
            .on_a11y_action(AccessibleAction::Increment, move |_, window, cx| {
                act(&up, window, cx, |state, window, cx| {
                    state.key(state.props.step, window, cx)
                })
            })
            .on_a11y_action(AccessibleAction::Decrement, move |_, window, cx| {
                act(&down, window, cx, |state, window, cx| {
                    state.key(-state.props.step, window, cx)
                })
            })
        })
        .child(decrement)
        .child(
            div()
                .flex()
                .flex_1()
                .min_w_0()
                .cursor_text()
                .font_features(tabular_nums())
                .child(text),
        )
        .child(increment)
        // Soltar em qualquer lugar da janela termina o gesto.
        .child(
            canvas(
                |_, _, _| {},
                move |_, _, window, _| {
                    let moved = release.clone();
                    window.on_mouse_event(move |event: &MouseMoveEvent, _, window, cx| {
                        let own = moved.read(cx);
                        if own.scrub.is_none() && own.held.is_none() {
                            return;
                        }
                        let (to, large) = (event.position, event.modifiers.shift);
                        act(&moved, window, cx, |state, window, cx| {
                            state.scrub_to(f32::from(to.x), large, window, cx);
                            state.hold_to(to, large, window, cx);
                        });
                    });
                    window.on_mouse_event(move |event: &MouseUpEvent, _, window, cx| {
                        if event.button == MouseButton::Left && release.read(cx).gesture.is_some() {
                            act(&release, window, cx, |state, _, cx| state.release(cx));
                        }
                    });
                },
            )
            .absolute()
            .size_0(),
        );
        let group = group
            // `pointer-events-none`: nem o editor recebe o ponteiro. A roda passa.
            .when(props.disabled, |this| {
                this.child(
                    div()
                        .absolute()
                        .top_0()
                        .left_0()
                        .size_full()
                        .block_mouse_except_scroll(),
                )
            })
            .a11y_disabled(props.disabled);

        let scrub = self.scrub_label.map(|label| {
            let state = state.clone();
            div()
                .id((id.clone(), "scrub"))
                .flex()
                .cursor_ew_resize()
                .when(!props.disabled, |this| {
                    this.on_mouse_down(MouseButton::Left, move |event, window, cx| {
                        window.prevent_default();
                        let x = f32::from(event.position.x);
                        state.update(cx, |state, cx| {
                            state.input.update(cx, |input, cx| input.focus(window, cx));
                            state.scrub = Some(Scrub {
                                x,
                                moved: 0.,
                                rest: 0.,
                            });
                            state.gesture = Some(state.value);
                        });
                    })
                })
                .child(Label::new(label))
        });
        div()
            .flex()
            .flex_col()
            .w_full()
            .items_start()
            .gap(px(8.)) // gap-2
            .children(title)
            .children(scrub)
            .child(group)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{Render, TestAppContext, accesskit};

    /// Os botões de menos e de mais de um campo de 1 a 10.
    struct Buttons(Rc<Cell<[bool; 2]>>, f64);

    impl Render for Buttons {
        fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let props = NumberField::new("field").min(1.).max(10.).props;
            let state = cx.new(|cx| State::new(props, Some(self.1), window, cx));
            self.0.set([false, true].map(|up| {
                let button = stepper(&"field".into(), &state, up, "".into(), 0., window, cx);
                let mut node = accesskit::Node::new(Role::Button);
                button.write_a11y_info(&mut node);
                node.is_disabled()
            }));
            div()
        }
    }

    #[gpui::test]
    fn a_button_at_the_limit_is_disabled_for_the_screen_reader(cx: &mut TestAppContext) {
        cx.update(crate::init);
        for (value, disabled) in [
            (1., [true, false]),
            (5., [false, false]),
            (10., [false, true]),
        ] {
            let seen = Rc::new(Cell::new([false; 2]));
            let kept = seen.clone();
            cx.add_window_view(|_, _| Buttons(kept, value));
            cx.run_until_parked();
            assert_eq!(seen.get(), disabled, "{value}");
        }
    }

    #[test]
    fn numbers_go_to_text_and_back() {
        let br = NumberFormat::pt_br();
        assert_eq!(br.format(16_384.), "16.384");
        assert_eq!(br.format(100_000_000.), "100.000.000");
        assert_eq!(br.format(-0.5), "-0,5");
        assert_eq!(br.parse("16.384"), Some(16_384.));
        assert_eq!(br.parse(" -1.000,25 "), Some(-1000.25));
        for wrong in ["", "abc", "1,2,3", "12a", "-"] {
            assert_eq!(br.parse(wrong), None, "{wrong:?}");
        }
        let usd = NumberFormat::default().prefix("$").decimals(2, 2);
        assert_eq!(usd.format(1234.5), "$1,234.50");
        assert_eq!(usd.format(-3.), "-$3.00");
        assert_eq!(usd.parse("-$3.00"), Some(-3.));
        assert_eq!(NumberFormat::default().format(-0.0001), "0");
    }

    #[test]
    fn halves_round_up_like_intl() {
        let whole = NumberFormat::default().decimals(0, 0);
        for (value, text) in [(2.5, "3"), (-2.5, "-3"), (9.5, "10"), (2.4, "2")] {
            assert_eq!(whole.format(value), text);
            assert_eq!(whole.parse(text), Some(whole.round(value)));
        }
        assert_eq!(round_text(1.005, 2), "1.01");
        assert_eq!(round_text(999.9996, 3), "1000.000");
        assert_eq!(round_text(0.5, 3), "0.500");
        assert_eq!(NumberFormat::default().round(0.12345), 0.12345);
    }

    #[test]
    fn what_is_not_finite_is_not_a_number() {
        assert_eq!(NumberFormat::default().parse(&"9".repeat(400)), None);
    }

    #[test]
    fn steps_leave_no_floating_point_dust() {
        assert_eq!(add(0.1, 0.2), 0.3);
        assert_eq!(add(1., -0.1), 0.9);
        // Um passo menor que 15 casas anda.
        assert_eq!(add(1e-16, 1e-16), 2e-16);
    }
}
