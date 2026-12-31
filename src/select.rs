//! Select — `apps/ui/registry/default/ui/select.tsx` do coss ui, com o
//! posicionamento do `Select` do Base UI e o teclado do padrão "Select-Only
//! Combobox" do WAI-ARIA APG; e o [`SelectButton`], o botão com a aparência do
//! gatilho, usado como gatilho do [`crate::Combobox`].
//!
//! O gatilho (`SelectTrigger`, `selectTriggerVariants`) e o SelectButton:
//!
//! | Classe | Aqui |
//! |---|---|
//! | `relative inline-flex min-h-9 w-full min-w-36 select-none items-center justify-between gap-2 rounded-lg border border-input bg-background px-[calc(--spacing(3)-1px)] text-left text-base text-foreground shadow-xs/5 sm:min-h-8 sm:text-sm dark:bg-input/32` com `min-w-0` | `field::frame` e [`metrics`] |
//! | `size="lg"`: `min-h-10 sm:min-h-9`; `size="sm"`: `min-h-8 gap-1.5 px-[calc(--spacing(2.5)-1px)] sm:min-h-7` | [`metrics`] |
//! | `transition-shadow ring-ring/24 focus-visible:border-ring focus-visible:ring-[3px]` | `field::frame` com `focus_progress` |
//! | `[[data-disabled],:focus-visible,[aria-invalid],[data-pressed]]:shadow-none` e o `before:pointer-events-none before:absolute before:inset-0 before:rounded-[calc(var(--radius-lg)-1px)]` com `not-data-disabled:not-focus-visible:not-aria-invalid:not-data-pressed:before:shadow-[0_1px_--theme(--color-black/4%)]` (escuro: `dark:not-data-disabled:not-focus-visible:not-aria-invalid:not-data-pressed:before:shadow-[0_-1px_--theme(--color-white/6%)]`) | sem sombra nem reflexo aberto (`data-pressed`), focado ou desabilitado |
//! | `data-disabled:pointer-events-none data-disabled:opacity-64` | `disabled` |
//! | `flex-1 truncate in-data-placeholder:text-muted-foreground/72` | o texto, na cor do placeholder sem valor |
//! | ícone `-me-1 size-4.5 opacity-80 sm:size-4` e `[&_svg]:pointer-events-none [&_svg]:shrink-0 [&_svg:not([class*='opacity-'])]:opacity-80 [&_svg:not([class*='size-'])]:size-4.5 sm:[&_svg:not([class*='size-'])]:size-4` | `ChevronsUpDown` de 16 px a 80% |
//!
//! Classes sem efeito neste arquivo, porque a `field::frame` já as desenha:
//! `rounded-lg`, `bg-background`, `ring-ring/24`; `min-w-36` perde para o
//! `min-w-0`; `sm:min-h-9` e `sm:min-h-7` são as alturas de [`metrics`].
//!
//! `aria-invalid:border-destructive/36 focus-visible:aria-invalid:border-destructive/64
//! focus-visible:aria-invalid:ring-destructive/16 dark:aria-invalid:ring-destructive/24`:
//! [`Select::invalid`], na `field::frame`.
//!
//! | Parte do Select | Classes do coss | Aqui |
//! |---|---|---|
//! | `SelectValue` | `flex-1 truncate data-placeholder:text-muted-foreground` | o texto da escolha, ou o `placeholder` |
//! | `SelectPopup` | `origin-(--transform-origin) text-foreground outline-none z-50 select-none` | adiado, por cima de tudo; sem animação no original |
//! | | `relative h-full min-w-(--anchor-width) rounded-lg border bg-popover not-dark:bg-clip-padding shadow-lg/5 before:pointer-events-none before:absolute before:inset-0 before:rounded-[calc(var(--radius-lg)-1px)] before:shadow-[0_1px_--theme(--color-black/4%)] dark:before:shadow-[0_-1px_--theme(--color-white/6%)]` | [`crate::style::popup_surface`] |
//! | `List` | `max-h-(--available-height) overflow-y-auto p-1` | a [`ScrollArea`] com respiro 4 |
//! | setas de rolagem | `top-0 bottom-0 z-50 flex h-6 w-full cursor-default items-center justify-center before:pointer-events-none before:absolute before:inset-x-px before:top-px before:bottom-px before:h-[200%] before:rounded-t-[calc(var(--radius-lg)-1px)] before:rounded-b-[calc(var(--radius-lg)-1px)] before:bg-linear-to-b before:bg-linear-to-t before:from-50% before:from-popover` | [`arrow`]; o ícone `relative size-4.5 sm:size-4` |
//! | `SelectItem` | `grid min-h-8 in-data-[side=none]:min-w-[calc(var(--anchor-width)+1.25rem)] cursor-default grid-cols-[1rem_minmax(0,1fr)] items-center gap-2 rounded-sm py-1 ps-2 pe-4 text-base outline-none data-disabled:pointer-events-none data-highlighted:bg-accent data-highlighted:text-accent-foreground data-disabled:opacity-64 sm:min-h-7 sm:text-sm` | a linha do Autocomplete, com a marca na primeira coluna (`col-start-1`) e o texto na segunda (`wrap-anywhere col-start-2 min-w-0`) |
//! | `SelectSeparator` | `mx-2 my-1 h-px bg-border` | o [`Separator`] |
//! | `SelectLabel` | `not-in-data-[slot=field]:mb-2 inline-flex cursor-default items-center gap-2 font-medium text-base/4.5 text-foreground sm:text-sm/4` | [`Select::label`], as medidas do [`Label`] |
//! | `SelectGroupLabel` | `px-2 py-1.5 font-medium text-muted-foreground text-xs` | [`Select::group`] |
//!
//! Classes sem efeito neste arquivo, já desenhadas pelas peças de cima: `h-6` ([`ARROW`]), `rounded-sm` (a
//! linha), `my-1` (o respiro do separador), `font-medium` e `text-base/4.5`
//! (o [`Label`]). O `flex items-center gap-2` com `truncate` do `p-select-9`
//! é o [`SelectItem::icon`].
//!
//! `alignItemWithTrigger` (padrão): o popup abre por cima do gatilho, com o
//! texto do item escolhido (ou do primeiro) sobre o texto do gatilho. A menos
//! de 20 px das bordas da janela, ou sem altura para isso, abre embaixo.
//!
//! O foco fica no gatilho, e o item destacado é o descendente ativo: o Tab
//! tem uma parada só, e ao fechar não há foco a devolver.
//!
//! - Not ported: `pointer-coarse:after:absolute pointer-coarse:after:size-full
//!   pointer-coarse:after:min-h-11` (toque); `side`, `alignOffset` e `anchor` (nenhum exemplo os usa).
//! - Not ported: alinhado e cortado pela janela, o popup do Base UI cresce enquanto se rola; aqui ele fica do
//!   tamanho em que abriu.

use std::cell::Cell;
use std::rc::Rc;
use std::time::{Duration, Instant};

use crate::autocomplete::{group_label, item_row};
use crate::button::take_trigger_pressed;
use crate::combobox::TriggerAccess;
use crate::field::{FrameState, focus_progress, frame, placeholder_color};
use crate::group::Segment;
use crate::icon::{Icon, IconName};
use crate::input::InputSize;
use crate::kit::base::A11yDisabledExt as _;
use crate::kit::{
    AccessibleAction, AnyElement, App, Bounds, ClickEvent, Context, DispatchPhase, Div, ElementId,
    Entity, FocusHandle, Hsla, InteractiveElement as _, IntoElement, KeyBinding, KeyDownEvent,
    MouseButton, MouseUpEvent, ParentElement, Pixels, RenderOnce, Role, ScrollHandle, SharedString,
    StatefulInteractiveElement as _, Styled, Task, Window, canvas, div, linear_color_stop,
    linear_gradient, point, prelude::FluentBuilder as _, px,
};
use crate::label::Label;
use crate::popup::{Align, COLLISION_PADDING, Side, SidePopup, popup_at};
use crate::scroll_area::ScrollArea;
use crate::separator::Separator;
use crate::style::{popup_surface, shadow_lg, shadow_xs};
use crate::theme::{ActiveTheme, radius, with_alpha};

/// Altura, espaço dos lados (sem a borda) e entre o texto e o ícone.
const fn metrics(size: InputSize) -> (f32, f32, f32) {
    match size {
        InputSize::Sm => (28., 9., 6.),
        InputSize::Default => (32., 11., 8.),
        InputSize::Lg => (36., 11., 8.),
    }
}

type ClickHandler = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// Botão com a aparência do gatilho de um Select.
#[derive(IntoElement)]
pub struct SelectButton {
    id: ElementId,
    value: Option<SharedString>,
    placeholder: SharedString,
    size: InputSize,
    disabled: bool,
    segment: Option<Segment>,
    accessibility_label: Option<SharedString>,
    on_click: Option<ClickHandler>,
    combobox: Option<TriggerAccess>,
}

impl SelectButton {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            value: None,
            placeholder: SharedString::default(),
            size: InputSize::Default,
            disabled: false,
            segment: None,
            accessibility_label: None,
            on_click: None,
            combobox: None,
        }
    }

    /// O texto do valor. O [`crate::Combobox`] preenche sozinho.
    pub fn value(mut self, value: impl Into<SharedString>) -> Self {
        self.value = Some(value.into());
        self
    }

    /// O texto sem valor (`data-placeholder`).
    pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    pub fn size(mut self, size: InputSize) -> Self {
        self.size = size;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub(crate) fn is_disabled(&self) -> bool {
        self.disabled
    }

    /// O gatilho de um [`crate::Combobox`], para o leitor de tela.
    pub(crate) fn combobox(mut self, access: TriggerAccess) -> Self {
        self.combobox = Some(access);
        self
    }

    /// Posição dentro de um [`crate::Group`].
    pub fn segment(mut self, segment: Segment) -> Self {
        self.segment = Some(segment);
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
}

/// Como o gatilho está.
struct Look {
    /// Foco pelo teclado.
    focused: bool,
    /// Com a lista aberta.
    pressed: bool,
    invalid: bool,
    disabled: bool,
}

/// A moldura do gatilho: aberto (`data-pressed`) ou com foco, sem sombra nem
/// reflexo; o anel e a borda de foco só com o teclado.
fn shell(
    id: &ElementId,
    look: Look,
    segment: Option<Segment>,
    window: &mut Window,
    cx: &mut App,
) -> Div {
    let Look {
        focused,
        pressed,
        invalid,
        disabled,
    } = look;
    let theme = *cx.theme();
    let ring = focus_progress((id.clone(), "ring"), focused, window, cx);
    let down = focus_progress((id.clone(), "pressed"), pressed, window, cx);
    frame(
        &theme,
        FrameState {
            // O reflexo some também aberto; a borda volta abaixo.
            focused: focused || pressed,
            invalid,
            disabled,
            ring,
        },
        segment,
    )
    .when(!focused && !invalid, |this| this.border_color(theme.input))
    // `[data-pressed]:shadow-none` com o `transition-shadow`.
    .when(down > 0. && !focused, |this| {
        let rest = 1. - down;
        this.shadow(
            shadow_xs(0.05 * rest)
                .into_iter()
                .filter(|_| rest > 0.)
                .collect(),
        )
    })
}

/// `-me-1 size-4.5 opacity-80 sm:size-4`.
fn chevrons(color: Hsla) -> Div {
    div()
        .flex_shrink_0()
        .mr(px(-4.))
        .opacity(0.8)
        .child(Icon::new(IconName::ChevronsUpDown).size(16.).color(color))
}

impl RenderOnce for SelectButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let (height, padding, gap) = metrics(self.size);
        let pressed = take_trigger_pressed();
        let focus = window
            .use_keyed_state((self.id.clone(), "focus"), cx, |_, cx| cx.focus_handle())
            .read(cx)
            .clone();
        let focused =
            !self.disabled && focus.is_focused(window) && window.last_input_was_keyboard();
        let text = self.value.clone().unwrap_or(self.placeholder.clone());
        let color = if self.value.is_some() {
            theme.foreground
        } else {
            placeholder_color(&theme)
        };
        let named = self.accessibility_label.is_some();
        let label = self.accessibility_label.unwrap_or_else(|| text.clone());
        let disabled = self.disabled;
        shell(
            &self.id,
            Look {
                focused,
                pressed,
                invalid: false,
                disabled,
            },
            self.segment,
            window,
            cx,
        )
        .child(
            crate::kit::base::Button::new(self.id)
                .track_focus(&focus)
                .disabled(self.disabled)
                .accessibility_label(label)
                .when_some(self.combobox, |this, access| {
                    access.apply(this, named, disabled)
                })
                .flex_1()
                .min_w_0()
                .min_h(px(height - 2.)) // gpui: `sm:min-h-8` sem a borda, que é da moldura
                .justify_between()
                .gap(px(gap))
                .px(px(padding))
                .text_size(px(14.))
                .line_height(px(20.))
                .when_some(self.on_click.filter(|_| !self.disabled), |this, click| {
                    this.on_click(move |event, window, cx| click(event, window, cx))
                })
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .truncate()
                        .text_color(color)
                        .child(text),
                )
                .child(chevrons(theme.foreground)),
        )
    }
}

crate::kit::actions!(
    coss_select,
    [
        SelectNext,
        SelectPrevious,
        SelectFirst,
        SelectLast,
        SelectPageDown,
        SelectPageUp,
        SelectConfirm,
        SelectSpace,
        SelectClose,
        SelectTake,
        SelectShow,
        SelectLeave,
        SelectLeaveBack
    ]
);

const CONTEXT: &str = "CossSelect";

/// O teclado do gatilho. São ações, e não `on_key_down`, porque o GPUI despacha
/// as de quem está em volta (o Esc do Dialog, as setas de uma área que rola)
/// antes dos ouvintes de tecla.
pub fn init(cx: &mut App) {
    let context = Some(CONTEXT);
    cx.bind_keys([
        KeyBinding::new("down", SelectNext, context),
        KeyBinding::new("up", SelectPrevious, context),
        KeyBinding::new("home", SelectFirst, context),
        KeyBinding::new("end", SelectLast, context),
        KeyBinding::new("pagedown", SelectPageDown, context),
        KeyBinding::new("pageup", SelectPageUp, context),
        KeyBinding::new("enter", SelectConfirm, context),
        KeyBinding::new("space", SelectSpace, context),
        KeyBinding::new("escape", SelectClose, context),
        KeyBinding::new("alt-up", SelectTake, context),
        KeyBinding::new("alt-down", SelectShow, context),
        KeyBinding::new("tab", SelectLeave, context),
        KeyBinding::new("shift-tab", SelectLeaveBack, context),
    ]);
}

/// `sideOffset`.
const SIDE_OFFSET: f32 = 4.;
/// Margem do popup alinhado até a janela (`marginTop` do Base UI).
const MARGIN: f32 = 10.;
/// Gatilho perto demais da borda para o popup abrir por cima dele.
const TRIGGER_EDGE: f32 = 20.;
/// `min-height` do popup alinhado.
const MIN_HEIGHT: f32 = 100.;
/// Altura das setas de rolagem (`h-6`) e de quanto em quanto tempo elas andam.
const ARROW: f32 = 24.;
const ARROW_EVERY: Duration = Duration::from_millis(40);
/// Uma linha (`sm:min-h-7`).
const ROW: f32 = 28.;
/// Soltar o botão do aperto que abriu só escolhe depois disto
/// (`SELECTED_DELAY`): até lá, é o clique de abrir.
const RELEASE_AFTER: Duration = Duration::from_millis(400);
/// Arrastar isto também mostra que não é o clique de abrir (o `dragY` do
/// `SelectItem`).
const DRAG: f32 = 8.;
/// `Page Up` e `Page Down` andam dez opções (APG).
const PAGE: isize = 10;
/// A busca por digitação recomeça depois disto.
const TYPEAHEAD_RESET: Duration = Duration::from_millis(750);

type ValueHandler = Rc<dyn Fn(&SharedString, &mut Window, &mut App)>;
type ValuesHandler = Rc<dyn Fn(&[SharedString], &mut Window, &mut App)>;
type OpenHandler = Rc<dyn Fn(bool, &mut Window, &mut App)>;
type ValueText = Rc<dyn Fn(&[SelectItem]) -> SharedString>;
type Measured = Rc<Cell<Option<Bounds<Pixels>>>>;

/// `SelectItem`: uma opção. O texto também aparece no gatilho quando ela é a
/// escolhida, com o ícone e a descrição. O valor não se repete numa lista (o
/// repetido nunca aparece como o escolhido).
#[derive(Clone)]
pub struct SelectItem {
    value: SharedString,
    label: SharedString,
    icon: Option<IconName>,
    description: Option<SharedString>,
    disabled: bool,
}

impl SelectItem {
    pub fn new(value: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            value: value.into(),
            label: label.into(),
            icon: None,
            description: None,
            disabled: false,
        }
    }

    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Uma segunda linha, menor.
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn value(&self) -> &SharedString {
        &self.value
    }

    pub fn label(&self) -> &SharedString {
        &self.label
    }

    /// O texto da opção, igual na lista e no gatilho.
    fn content(&self, icon: Hsla, muted: Hsla) -> AnyElement {
        if let Some(description) = &self.description {
            return div()
                .flex()
                .flex_col()
                .child(div().truncate().child(self.label.clone()))
                .child(
                    div()
                        .truncate()
                        .text_size(px(12.))
                        .line_height(px(16.))
                        .text_color(muted)
                        .child(description.clone()),
                )
                .into_any_element();
        }
        match self.icon {
            Some(name) => div()
                .flex()
                .items_center()
                .gap(px(8.))
                .child(Icon::new(name).size(16.).color(icon))
                .child(div().min_w_0().truncate().child(self.label.clone()))
                .into_any_element(),
            None => self.label.clone().into_any_element(),
        }
    }
}

#[derive(Clone)]
enum Entry {
    Item(SelectItem),
    Label(SharedString),
    Separator,
}

/// O que o Select recebeu no último quadro.
#[derive(Clone)]
struct Props {
    controlled: Option<Vec<SharedString>>,
    multiple: bool,
    disabled: bool,
    align: bool,
    items: Rc<Vec<SelectItem>>,
    /// O filho da lista em que cada opção está (os rótulos também são filhos).
    children: Rc<Vec<usize>>,
    on_change: Option<ValueHandler>,
    on_values_change: Option<ValuesHandler>,
    on_open_change: Option<OpenHandler>,
}

/// Onde o popup alinhado ao item ficou.
#[derive(Clone, Copy, PartialEq, Debug)]
struct Place {
    left: f32,
    top: f32,
    height: f32,
    scroll: f32,
}

/// O lugar do popup alinhado (`SelectPopup.js`): `popup` do tamanho inteiro,
/// `text` o texto da opção dentro dele, `value` o texto do gatilho. `None`:
/// sem lugar, o popup abre embaixo.
fn place(
    trigger: Bounds<Pixels>,
    value: Bounds<Pixels>,
    popup: Bounds<Pixels>,
    text: Bounds<Pixels>,
    window: (f32, f32),
) -> Option<Place> {
    let f = |length: Pixels| f32::from(length);
    let (width, height) = window;
    if f(trigger.top()) < TRIGGER_EDGE || f(trigger.bottom()) > height - 2. * MARGIN - TRIGGER_EDGE
    {
        return None;
    }
    let full = f(popup.size.height);
    let wanted = f(value.center().y) - f(text.center().y - popup.top());
    // Mais opções acima do que cabem: a lista começa rolada.
    let scroll = (MARGIN - wanted).max(0.);
    let top = wanted.max(MARGIN);
    let shown = (full - scroll).min(height - MARGIN - top);
    if shown + 1. < full.min(MIN_HEIGHT) {
        return None;
    }
    let left = f(value.left()) - f(text.left() - popup.left());
    let limit = width - COLLISION_PADDING - f(popup.size.width);
    Some(Place {
        left: left.min(limit).max(COLLISION_PADDING),
        top,
        height: shown,
        scroll,
    })
}

struct State {
    focus: FocusHandle,
    props: Props,
    values: Vec<SharedString>,
    open: bool,
    highlighted: Option<usize>,
    scroll: ScrollHandle,
    trigger: Measured,
    value: Measured,
    popup: Measured,
    text: Measured,
    place: Option<Place>,
    /// Alinhado, mas sem lugar: embaixo do gatilho até fechar.
    below: bool,
    viewport: (f32, f32),
    opened_at: Option<Instant>,
    /// A opção em que o botão desceu.
    down: Option<usize>,
    /// O aperto no gatilho que abriu, ainda sem soltar: a altura dele.
    pressed: Option<Pixels>,
    /// Esse aperto já andou [`DRAG`] sobre as opções.
    dragged: bool,
    typed: Option<(String, Instant)>,
    /// O ponteiro parado numa seta de rolagem.
    rolling: Option<Task<()>>,
}

fn viewport(window: &Window) -> (f32, f32) {
    let size = window.viewport_size();
    (size.width.into(), size.height.into())
}

impl State {
    fn new(props: Props, values: Vec<SharedString>, cx: &mut Context<Self>) -> Self {
        Self {
            focus: cx.focus_handle().tab_stop(true),
            props,
            values,
            open: false,
            highlighted: None,
            scroll: ScrollHandle::new(),
            trigger: Rc::default(),
            value: Rc::default(),
            popup: Rc::default(),
            text: Rc::default(),
            place: None,
            below: false,
            viewport: (0., 0.),
            opened_at: None,
            down: None,
            pressed: None,
            dragged: false,
            typed: None,
            rolling: None,
        }
    }

    fn enabled(&self, ix: usize) -> bool {
        self.props.items.get(ix).is_some_and(|item| !item.disabled)
    }

    /// A primeira opção escolhida, na ordem da lista.
    fn chosen(&self) -> Option<usize> {
        self.props
            .items
            .iter()
            .position(|item| self.values.contains(&item.value))
    }

    /// Marcada como escolhida: de um valor repetido, só a primeira.
    fn picked(&self, ix: usize) -> bool {
        let value = &self.props.items[ix].value;
        self.values.contains(value)
            && self
                .props
                .items
                .iter()
                .position(|item| item.value == *value)
                == Some(ix)
    }

    fn first(&self) -> Option<usize> {
        (0..self.props.items.len()).find(|ix| self.enabled(*ix))
    }

    fn last(&self) -> Option<usize> {
        (0..self.props.items.len())
            .rev()
            .find(|ix| self.enabled(*ix))
    }

    fn aligned(&self) -> bool {
        self.props.align && !self.below
    }

    fn show(&mut self, at: Option<usize>, window: &mut Window, cx: &mut Context<Self>) {
        if self.open || self.props.disabled {
            return;
        }
        self.open = true;
        self.highlighted = at.or(self.chosen().filter(|ix| self.enabled(*ix)));
        self.popup.set(None);
        self.text.set(None);
        self.place = None;
        self.below = false;
        self.viewport = viewport(window);
        self.opened_at = Some(crate::clock::instant());
        self.down = None;
        self.typed = None;
        self.scroll.set_offset(point(px(0.), px(0.)));
        // Sem escolha, o teclado começa na primeira. O ponteiro, só na lista por
        // cima do gatilho, onde ela já está sob ele.
        if self.props.align || window.last_input_was_keyboard() {
            self.highlighted = self.highlighted.or(self.first());
        }
        if !self.props.align {
            self.reveal(0);
        }
        self.opened(true, window, cx);
    }

    fn hide(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.open {
            return;
        }
        self.open = false;
        self.highlighted = None;
        self.rolling = None;
        self.typed = None;
        self.pressed = None;
        self.dragged = false;
        self.opened(false, window, cx);
    }

    fn opened(&self, open: bool, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(handler) = self.props.on_open_change.clone() {
            window.defer(cx, move |window, cx| handler(open, window, cx));
        }
        cx.notify();
    }

    /// Põe o destaque à vista. Indo para baixo ou para cima, com a opção
    /// seguinte também: ela é que fica sob a seta de rolagem.
    fn reveal(&self, direction: isize) {
        let Some(ix) = self.highlighted else { return };
        let Some(child) = self.props.children.get(ix) else {
            return;
        };
        let last = self.props.children.last().copied().unwrap_or(0);
        self.scroll
            .scroll_to_item(child.saturating_add_signed(direction).min(last));
    }

    fn highlight(&mut self, ix: Option<usize>, cx: &mut Context<Self>) {
        let Some(ix) = ix else { return };
        let before = self.highlighted.replace(ix);
        self.reveal(match before {
            Some(before) if ix < before => -1,
            _ => 1,
        });
        cx.notify();
    }

    /// Anda `by` opções, sem dar a volta, pulando as desabilitadas.
    fn step(&mut self, by: isize, cx: &mut Context<Self>) {
        let on: Vec<usize> = (0..self.props.items.len())
            .filter(|ix| self.enabled(*ix))
            .collect();
        let Some(last) = on.len().checked_sub(1) else {
            return;
        };
        let at = self
            .highlighted
            .and_then(|ix| on.iter().position(|on| *on == ix));
        let next = match at {
            Some(at) => at.saturating_add_signed(by).min(last),
            None if by < 0 => last,
            None => 0,
        };
        self.highlight(Some(on[next]), cx);
    }

    fn change(&mut self, values: Vec<SharedString>, window: &mut Window, cx: &mut Context<Self>) {
        if values == self.values {
            return;
        }
        self.values = values.clone();
        cx.notify();
        let (one, many) = (
            self.props.on_change.clone(),
            self.props.on_values_change.clone(),
        );
        window.defer(cx, move |window, cx| {
            if let (Some(handler), Some(value)) = (one, values.first()) {
                handler(value, window, cx);
            }
            if let Some(handler) = many {
                handler(&values, window, cx);
            }
        });
    }

    /// Escolhe a opção: uma só fecha; com várias, marca ou desmarca.
    fn pick(&mut self, ix: usize, window: &mut Window, cx: &mut Context<Self>) {
        if !self.enabled(ix) {
            return;
        }
        let value = self.props.items[ix].value.clone();
        if !self.props.multiple {
            self.change(vec![value], window, cx);
            self.hide(window, cx);
            return;
        }
        let mut values = self.values.clone();
        match values.iter().position(|own| *own == value) {
            Some(at) => drop(values.remove(at)),
            None => values.push(value),
        }
        self.change(values, window, cx);
    }

    fn confirm(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        match (self.open, self.highlighted) {
            (true, Some(ix)) => self.pick(ix, window, cx),
            (true, None) => self.hide(window, cx),
            (false, _) => self.show(None, window, cx),
        }
    }

    /// Uma letra: aberto, anda até o nome; fechado, com uma escolha só, já a
    /// troca, como o `<select>`.
    fn type_text(&mut self, text: &str, window: &mut Window, cx: &mut Context<Self>) {
        if self.props.disabled || (!self.open && self.props.multiple) {
            return;
        }
        let now = crate::clock::instant();
        let (typed, _) = self
            .typed
            .take()
            .filter(|(_, at)| now.saturating_duration_since(*at) < TYPEAHEAD_RESET)
            .unwrap_or((String::new(), now));
        let typed = typed + &text.to_lowercase();
        // A mesma letra de novo anda entre os nomes que começam com ela.
        let first = typed.chars().next();
        let same = typed.chars().all(|c| Some(c) == first);
        let sought = if same {
            typed.chars().take(1).collect()
        } else {
            typed.clone()
        };
        let current = if self.open {
            self.highlighted
        } else {
            self.chosen()
        };
        let start = current.map_or(0, |ix| if same { ix + 1 } else { ix });
        let count = self.props.items.len();
        let found = (0..count).map(|step| (start + step) % count).find(|ix| {
            self.enabled(*ix)
                && self.props.items[*ix]
                    .label
                    .to_lowercase()
                    .starts_with(&sought)
        });
        self.typed = Some((typed, now));
        match found {
            Some(ix) if self.open => self.highlight(Some(ix), cx),
            Some(ix) => self.change(vec![self.props.items[ix].value.clone()], window, cx),
            None => {}
        }
    }

    /// O meio de uma busca, em que o Espaço faz parte do nome.
    fn typing(&self) -> bool {
        self.typed.as_ref().is_some_and(|(_, at)| {
            crate::clock::instant().saturating_duration_since(*at) < TYPEAHEAD_RESET
        })
    }

    /// Quanto falta rolar para cima e para baixo.
    fn hidden(&self) -> (f32, f32) {
        let above = -f32::from(self.scroll.offset().y);
        (above, f32::from(self.scroll.max_offset().y) - above)
    }

    fn roll(&mut self, up: bool, window: &mut Window, cx: &mut Context<Self>) {
        self.highlighted = None;
        self.rolling = Some(cx.spawn_in(window, async move |this, cx| {
            loop {
                cx.background_executor().timer(ARROW_EVERY).await;
                let going = this.update(cx, |this, cx| {
                    let (above, below) = this.hidden();
                    let by = if up { above } else { below }.min(ROW);
                    if by <= 0. {
                        return false;
                    }
                    let to = if up { above - by } else { above + by };
                    this.scroll.set_offset(point(px(0.), px(-to)));
                    cx.notify();
                    true
                });
                if !going.unwrap_or(false) {
                    break;
                }
            }
        }));
    }

    /// Depois do quadro que mediu o popup inteiro, acha o lugar dele.
    fn settle(&mut self) {
        if !self.aligned() || self.place.is_some() {
            return;
        }
        // Sem opção não há texto para alinhar, e a medida não terminaria.
        if self.props.items.is_empty() {
            self.below = true;
            return;
        }
        if let (Some(trigger), Some(value), Some(popup), Some(text)) = (
            self.trigger.get(),
            self.value.get(),
            self.popup.get(),
            self.text.get(),
        ) {
            match place(trigger, value, popup, text, self.viewport) {
                Some(place) => {
                    self.scroll.set_offset(point(px(0.), px(-place.scroll)));
                    self.place = Some(place);
                    // Aberto no End, o destaque pode estar longe da alinhada.
                    if self.highlighted != self.chosen().or(Some(0)) {
                        self.reveal(0);
                    }
                }
                None => {
                    self.below = true;
                    self.reveal(0);
                }
            }
        }
    }
}

/// Anota a caixa do elemento em volta.
fn measure(cell: &Measured) -> impl IntoElement + use<> {
    let cell = cell.clone();
    canvas(move |bounds, _, _| cell.set(Some(bounds)), |_, _, _, _| {})
        .absolute()
        .top_0()
        .left_0()
        .size_full()
}

/// O mesmo, com a borda de 1 px do elemento: um filho absoluto parte de dentro
/// dela.
fn measure_outside(cell: &Measured) -> impl IntoElement + use<> {
    div()
        .absolute()
        .top(px(-1.))
        .left(px(-1.))
        .right(px(-1.))
        .bottom(px(-1.))
        .child(measure(cell))
}

/// Soltar fora do gatilho e da lista o aperto que a abriu a fecha
/// (`cancelOpen`).
fn release_outside(state: &Entity<State>) -> impl IntoElement + use<> {
    let state = state.clone();
    canvas(
        |_, _, _| {},
        move |_, _, window, _| {
            window.on_mouse_event(move |event: &MouseUpEvent, phase, window, cx| {
                // Na descida: a opção sob o ponteiro ainda vai receber o evento.
                if phase != DispatchPhase::Capture || event.button != MouseButton::Left {
                    return;
                }
                state.update(cx, |state, cx| {
                    let inside = [&state.trigger, &state.popup].into_iter().any(|area| {
                        area.get()
                            .is_some_and(|area| area.contains(&event.position))
                    });
                    if state.pressed.take().is_some() && !inside {
                        state.hide(window, cx);
                    }
                });
            });
        },
    )
    .absolute()
    .size_0()
}

/// `ScrollUpArrow` e `ScrollDownArrow`: rolam enquanto o ponteiro está em
/// cima.
fn arrow(state: &Entity<State>, id: &ElementId, up: bool, cx: &App) -> AnyElement {
    let theme = *cx.theme();
    let (enter, inner) = (state.clone(), px(radius::LG - 1.));
    let shade = div()
        .absolute()
        .left_0()
        .right_0()
        .h(px(2. * ARROW)) // gpui: h-[200%] de h-6
        .bg(linear_gradient(
            if up { 180. } else { 0. },
            linear_color_stop(theme.popover, 0.5), // from-50% from-popover
            linear_color_stop(with_alpha(theme.popover, 0.), 1.),
        ));
    div()
        .id((id.clone(), if up { "arrow-up" } else { "arrow-down" }))
        .absolute()
        .left_0()
        .right_0()
        .h(px(ARROW))
        .flex()
        .items_center()
        .justify_center()
        .cursor_default()
        .on_hover(move |on, window, cx| {
            enter.update(cx, |state, cx| match on {
                true => state.roll(up, window, cx),
                false => state.rolling = None,
            })
        })
        .map(|this| match up {
            true => this
                .top_0()
                .child(shade.top_0().rounded_tl(inner).rounded_tr(inner)),
            false => this
                .bottom_0()
                .child(shade.bottom_0().rounded_bl(inner).rounded_br(inner)),
        })
        .child(
            div().relative().child(
                Icon::new(if up {
                    IconName::ChevronUp
                } else {
                    IconName::ChevronDown
                })
                .size(16.)
                .color(theme.foreground),
            ),
        )
        .into_any_element()
}

/// Uma escolha entre opções numa lista que abre.
///
/// ```ignore
/// Select::new("backend")
///     .value(self.backend.clone())
///     .items([SelectItem::new("cuda", "CUDA"), SelectItem::new("cpu", "CPU")])
///     .accessibility_label("Acceleration")
///     .on_change(|value, _, cx| { /* … */ })
/// ```
#[derive(IntoElement)]
pub struct Select {
    id: ElementId,
    size: InputSize,
    invalid: bool,
    entries: Vec<Entry>,
    controlled: Option<Vec<SharedString>>,
    defaults: Vec<SharedString>,
    multiple: bool,
    disabled: bool,
    align: bool,
    placeholder: SharedString,
    icon: Option<IconName>,
    label: Option<Label>,
    accessibility_label: Option<SharedString>,
    value_text: Option<ValueText>,
    focus: Option<FocusHandle>,
    segment: Option<Segment>,
    on_change: Option<ValueHandler>,
    on_values_change: Option<ValuesHandler>,
    on_open_change: Option<OpenHandler>,
}

impl Select {
    /// Guarda a própria escolha; com [`Self::value`] ou [`Self::values`], ela é
    /// do app.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            size: InputSize::Default,
            invalid: false,
            entries: Vec::new(),
            controlled: None,
            defaults: Vec::new(),
            multiple: false,
            disabled: false,
            align: true,
            placeholder: SharedString::default(),
            icon: None,
            label: None,
            accessibility_label: None,
            value_text: None,
            focus: None,
            segment: None,
            on_change: None,
            on_values_change: None,
            on_open_change: None,
        }
    }

    pub fn item(mut self, item: SelectItem) -> Self {
        self.entries.push(Entry::Item(item));
        self
    }

    pub fn items(mut self, items: impl IntoIterator<Item = SelectItem>) -> Self {
        self.entries.extend(items.into_iter().map(Entry::Item));
        self
    }

    /// `SelectGroup` com o `SelectGroupLabel`.
    pub fn group(
        mut self,
        label: impl Into<SharedString>,
        items: impl IntoIterator<Item = SelectItem>,
    ) -> Self {
        self.entries.push(Entry::Label(label.into()));
        self.items(items)
    }

    /// `SelectSeparator`.
    pub fn separator(mut self) -> Self {
        self.entries.push(Entry::Separator);
        self
    }

    /// `value` controlado (`None`: nada escolhido).
    pub fn value(mut self, value: Option<impl Into<SharedString>>) -> Self {
        self.controlled = Some(value.into_iter().map(Into::into).collect());
        self
    }

    /// `defaultValue`.
    pub fn default_value(mut self, value: impl Into<SharedString>) -> Self {
        self.defaults = vec![value.into()];
        self
    }

    /// `multiple`: várias escolhas, e a lista fica aberta ao escolher.
    pub fn multiple(mut self, multiple: bool) -> Self {
        self.multiple = multiple;
        self
    }

    /// As escolhas controladas, com [`Self::multiple`].
    pub fn values(mut self, values: impl IntoIterator<Item = impl Into<SharedString>>) -> Self {
        self.controlled = Some(values.into_iter().map(Into::into).collect());
        self
    }

    /// As primeiras escolhas, com [`Self::multiple`].
    pub fn default_values(
        mut self,
        values: impl IntoIterator<Item = impl Into<SharedString>>,
    ) -> Self {
        self.defaults = values.into_iter().map(Into::into).collect();
        self
    }

    /// O texto do gatilho a partir das opções escolhidas (a função do
    /// `SelectValue`); vazio, a lista chega vazia.
    pub fn value_text(mut self, text: impl Fn(&[SelectItem]) -> SharedString + 'static) -> Self {
        self.value_text = Some(Rc::new(text));
        self
    }

    /// O texto sem escolha.
    pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    /// Um ícone fixo no começo do gatilho.
    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }

    pub fn size(mut self, size: InputSize) -> Self {
        self.size = size;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// `aria-invalid`.
    pub fn invalid(mut self, invalid: bool) -> Self {
        self.invalid = invalid;
        self
    }

    /// `alignItemWithTrigger` (padrão `true`): a lista abre por cima do
    /// gatilho, com a opção escolhida no lugar do texto; `false`, embaixo.
    pub fn align_item_with_trigger(mut self, align: bool) -> Self {
        self.align = align;
        self
    }

    /// `SelectLabel`: o rótulo em cima, que dá o nome ao campo e o foca.
    pub fn label(mut self, label: Label) -> Self {
        self.label = Some(label);
        self
    }

    /// O nome do campo para o leitor de tela.
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    /// O foco do gatilho, guardado pelo app (um rótulo de fora, o primeiro
    /// campo inválido de um formulário).
    pub fn track_focus(mut self, focus: &FocusHandle) -> Self {
        self.focus = Some(focus.clone());
        self
    }

    /// Posição dentro de um [`crate::Group`].
    pub fn segment(mut self, segment: Segment) -> Self {
        self.segment = Some(segment);
        self
    }

    /// `onValueChange` de uma escolha só.
    pub fn on_change(
        mut self,
        handler: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }

    /// `onValueChange` com [`Self::multiple`]: todas as escolhas.
    pub fn on_values_change(
        mut self,
        handler: impl Fn(&[SharedString], &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_values_change = Some(Rc::new(handler));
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

/// Uma opção da lista. `text` anota onde o texto dela ficou.
fn option(
    id: &ElementId,
    state: &Entity<State>,
    ix: usize,
    item: &SelectItem,
    text: Option<&Measured>,
    min_width: Option<Pixels>,
    cx: &App,
) -> AnyElement {
    let theme = *cx.theme();
    let own = state.read(cx);
    let highlighted = own.highlighted == Some(ix);
    let selected = own.picked(ix);
    let color = if highlighted {
        theme.accent_foreground
    } else {
        theme.foreground
    };
    let row = item_row(
        (id.clone(), format!("item-{ix}")).into(),
        highlighted,
        item.disabled,
        4.,
        &theme,
    )
    .gap(px(8.))
    .pr(px(16.)) // pe-4
    .when_some(min_width, |this, width| this.min_w(width))
    .role(Role::ListBoxOption)
    .aria_label(item.label.clone())
    .aria_selected(selected)
    .child(div().flex_shrink_0().size(px(16.)).when(selected, |this| {
        this.child(Icon::new(IconName::CheckMark).size(16.).color(color))
    }))
    .child(
        div()
            .relative()
            .flex_1()
            .min_w_0()
            .child(item.content(color, theme.muted_foreground))
            .children(text.map(measure)),
    );
    if item.disabled {
        return row.a11y_disabled(true).into_any_element();
    }
    let (over, down, up, click) = (state.clone(), state.clone(), state.clone(), state.clone());
    row.on_mouse_move(move |event, _, cx| {
        over.update(cx, |state, cx| {
            if event.pressed_button == Some(MouseButton::Left)
                && (state.pressed).is_some_and(|from| (event.position.y - from).abs() >= px(DRAG))
            {
                state.dragged = true;
            }
            if state.highlighted != Some(ix) {
                state.highlighted = Some(ix);
                cx.notify();
            }
        })
    })
    .on_mouse_down(MouseButton::Left, move |_, _, cx| {
        down.update(cx, |state, _| {
            state.down = Some(ix);
            state.dragged = false;
        });
    })
    // Apertar o gatilho, arrastar e soltar na opção também escolhe.
    .on_mouse_up(MouseButton::Left, move |_, window, cx| {
        up.update(cx, |state, cx| {
            let held = state
                .opened_at
                .is_some_and(|at| crate::clock::since(at) >= RELEASE_AFTER);
            // Arrastar vale antes disso, menos sobre a que já é a escolhida.
            let held = held || (state.dragged && !state.picked(ix));
            if state.down.take().map_or(held, |down| down == ix) {
                state.pick(ix, window, cx);
            }
        });
    })
    .on_a11y_action(AccessibleAction::Click, move |_, window, cx| {
        click.update(cx, |state, cx| state.pick(ix, window, cx));
    })
    .into_any_element()
}

impl RenderOnce for Select {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let id = self.id;
        let mut items = Vec::new();
        let mut children = Vec::new();
        for (child, entry) in self.entries.iter().enumerate() {
            if let Entry::Item(item) = entry {
                items.push(item.clone());
                children.push(child);
            }
        }
        let props = Props {
            controlled: self.controlled,
            multiple: self.multiple,
            disabled: self.disabled,
            align: self.align,
            items: Rc::new(items),
            children: Rc::new(children),
            on_change: self.on_change,
            on_values_change: self.on_values_change,
            on_open_change: self.on_open_change,
        };
        let state = window.use_keyed_state((id.clone(), "select"), cx, {
            let props = props.clone();
            let first = props.controlled.clone().unwrap_or(self.defaults);
            move |_, cx| State::new(props, first, cx)
        });
        let size = viewport(window);
        state.update(cx, |state, cx| {
            if let Some(values) = &props.controlled {
                state.values = values.clone();
            }
            state.props = props;
            if let Some(focus) = self.focus {
                state.focus = focus.tab_stop(true);
            }
            if state.highlighted.is_some_and(|ix| !state.enabled(ix)) {
                state.highlighted = None;
            }
            if state.open && (state.props.disabled || state.viewport != size) {
                // Como no Base UI, mudar o tamanho da janela fecha a lista.
                cx.defer_in(window, |state, window, cx| state.hide(window, cx));
            }
            if state.open {
                // O foco saiu do gatilho (o app o levou): a lista não fica
                // aberta sem quem a comande.
                if !state.focus.is_focused(window) {
                    cx.defer_in(window, |state, window, cx| state.hide(window, cx));
                }
                state.settle();
            }
        });

        let own = state.read(cx);
        let (focus, open) = (own.focus.clone(), own.open);
        // Na ordem em que foram escolhidas, como o `value` do Base UI.
        let picked: Vec<SelectItem> = own
            .values
            .iter()
            .filter_map(|value| own.props.items.iter().find(|item| item.value == *value))
            .cloned()
            .collect();
        let (trigger_box, value_box) = (own.trigger.clone(), own.value.clone());
        let disabled = self.disabled;
        let (height, padding, gap) = metrics(self.size);
        let trigger_icon = with_alpha(theme.foreground, 0.8); // [&_svg]:opacity-80

        // O texto do gatilho, e o mesmo para o leitor de tela.
        let shown: SharedString = match (&self.value_text, picked.as_slice()) {
            (Some(text), picked) => text(picked),
            (None, []) => self.placeholder.clone(),
            (None, picked) => picked
                .iter()
                .map(|item| item.label.as_ref())
                .collect::<Vec<_>>()
                .join(", ")
                .into(),
        };
        let rich = (self.value_text.is_none() && picked.len() == 1).then(|| &picked[0]);
        let value = match rich {
            Some(item) => item.content(trigger_icon, theme.muted_foreground),
            None => shown.clone().into_any_element(),
        };
        let two_lines = rich.is_some_and(|item| item.description.is_some());
        let name = self
            .accessibility_label
            .or(self.label.as_ref().and_then(Label::text));

        // O destaque como descendente ativo, dentro de quem responde pelo foco
        // (a lista é desenhada fora do gatilho; ver o Combobox).
        let highlighted = own.highlighted.filter(|_| open);
        let speaker = (window.is_a11y_active() && focus.is_focused(window))
            .then_some(highlighted)
            .flatten()
            .map(|ix| {
                let item = &own.props.items[ix];
                let selected = own.picked(ix);
                div()
                    .id((id.clone(), "active"))
                    .absolute()
                    .inset_0()
                    .track_focus(&focus.clone().tab_stop(false))
                    .role(Role::ComboBox)
                    .when_some(name.clone(), |this, name| this.aria_label(name))
                    .aria_value(shown.clone())
                    .aria_expanded(true)
                    .child(
                        div()
                            .id((id.clone(), format!("active-{ix}")))
                            .size_full()
                            .role(Role::ListBoxOption)
                            .aria_active_descendant()
                            .aria_label(item.label.clone())
                            .aria_selected(selected),
                    )
            });

        let focused =
            !disabled && !open && focus.is_focused(window) && window.last_input_was_keyboard();
        let mut trigger = div()
            .id((id.clone(), "trigger"))
            .relative()
            .flex()
            .flex_1()
            .min_w_0()
            .items_center()
            .justify_between()
            .min_h(px(height - 2.)) // gpui: `sm:min-h-8` sem a borda, que é da moldura
            .gap(px(gap))
            .px(px(padding))
            // `py-1` do `p-select-10`, sem a borda.
            .when(two_lines, |this| this.py(px(4.)))
            .text_size(px(14.))
            .line_height(px(20.));
        if speaker.is_none() {
            trigger = trigger
                .role(Role::ComboBox)
                .when_some(name, |this, name| this.aria_label(name))
                .aria_value(shown)
                .aria_expanded(open);
        }
        if !disabled {
            macro_rules! on {
                ($($action:ty => |$s:ident, $w:ident, $cx:ident| $body:expr),* $(,)?) => {
                    $(trigger = trigger.on_action({
                        let state = state.clone();
                        move |_: &$action, $w, cx| state.update(cx, |$s, $cx| $body)
                    });)*
                };
            }
            on!(
                SelectNext => |s, window, cx| if s.open { s.step(1, cx) } else { s.show(None, window, cx) },
                SelectPrevious => |s, window, cx| if s.open { s.step(-1, cx) } else { s.show(None, window, cx) },
                SelectFirst => |s, window, cx| { let ix = s.first(); if s.open { s.highlight(ix, cx) } else { s.show(ix, window, cx) } },
                SelectLast => |s, window, cx| { let ix = s.last(); if s.open { s.highlight(ix, cx) } else { s.show(ix, window, cx) } },
                SelectConfirm => |s, window, cx| s.confirm(window, cx),
                SelectSpace => |s, window, cx| if s.typing() { s.type_text(" ", window, cx) } else { s.confirm(window, cx) },
                SelectShow => |s, window, cx| s.show(None, window, cx),
            );
            // Fechado, estas são de quem está em volta (o Esc do Dialog).
            macro_rules! open_only {
                ($($action:ty => |$s:ident, $w:ident, $cx:ident| $body:expr),* $(,)?) => {
                    $(trigger = trigger.on_action({
                        let state = state.clone();
                        move |_: &$action, $w, cx| {
                            if !state.read(cx).open {
                                return cx.propagate();
                            }
                            state.update(cx, |$s, $cx| $body)
                        }
                    });)*
                };
            }
            open_only!(
                SelectPageDown => |s, _window, cx| s.step(PAGE, cx),
                SelectPageUp => |s, _window, cx| s.step(-PAGE, cx),
                SelectClose => |s, window, cx| s.hide(window, cx),
                SelectTake => |s, window, cx| s.confirm(window, cx),
            );
            // O Tab fecha sem escolher e segue, sem sair do modal em volta.
            let (leave, back) = (state.clone(), state.clone());
            let (press, typed) = (state.clone(), state.clone());
            let (expand, collapse) = (state.clone(), state.clone());
            trigger = trigger
                .key_context(CONTEXT)
                .track_focus(&focus)
                .on_action(move |_: &SelectLeave, window, cx| {
                    leave.update(cx, |state, cx| state.hide(window, cx));
                    crate::popup::tab_past(None, false, window, cx);
                })
                .on_action(move |_: &SelectLeaveBack, window, cx| {
                    back.update(cx, |state, cx| state.hide(window, cx));
                    crate::popup::tab_past(None, true, window, cx);
                })
                .on_key_down(move |event: &KeyDownEvent, window, cx| {
                    // Aberto, as setas dos lados não são da Toolbar em volta.
                    let sideways = matches!(event.keystroke.key.as_str(), "left" | "right");
                    if sideways && typed.read(cx).open {
                        return cx.stop_propagation();
                    }
                    if let Some(text) = crate::combobox::typed_text(event) {
                        cx.stop_propagation();
                        typed.update(cx, |state, cx| state.type_text(&text, window, cx));
                    }
                })
                .on_mouse_down(MouseButton::Left, move |event, window, cx| {
                    window.prevent_default();
                    press.update(cx, |state, cx| {
                        window.focus(&state.focus.clone(), cx);
                        state.show(None, window, cx);
                        state.pressed = Some(event.position.y);
                        state.dragged = false;
                    });
                })
                .on_a11y_action(AccessibleAction::Expand, move |_, window, cx| {
                    expand.update(cx, |state, cx| {
                        window.focus(&state.focus.clone(), cx);
                        state.show(None, window, cx);
                    });
                })
                .on_a11y_action(AccessibleAction::Collapse, move |_, window, cx| {
                    collapse.update(cx, |state, cx| state.hide(window, cx));
                });
        }
        let trigger = trigger
            .children(self.icon.map(|icon| {
                div()
                    .flex_shrink_0()
                    .child(Icon::new(icon).size(16.).color(trigger_icon))
            }))
            .child(
                div()
                    .relative()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .when(picked.is_empty(), |this| {
                        this.text_color(theme.muted_foreground)
                    })
                    .child(value)
                    .child(measure(&value_box)),
            )
            .child(chevrons(theme.foreground));
        let trigger = if disabled {
            trigger.a11y_disabled(true).into_any_element()
        } else {
            trigger.into_any_element()
        };
        let field = shell(
            &id,
            Look {
                focused,
                pressed: open,
                invalid: self.invalid,
                disabled,
            },
            self.segment,
            window,
            cx,
        )
        .min_w(px(144.)) // min-w-36
        .children(speaker)
        .child(trigger)
        .child(measure_outside(&trigger_box));
        let label = self.label.map(|label| match disabled {
            true => label,
            false => label.id((id.clone(), "label")).html_for(focus),
        });
        let column = |field: AnyElement| {
            div()
                .flex()
                .flex_col()
                .w_full()
                .items_start()
                .gap(px(8.)) // not-in-data-[slot=field]:mb-2
                .children(label)
                .child(field)
        };
        if !open {
            return column(
                SidePopup::new((id.clone(), "anchor"), field)
                    .full_width()
                    .into_any_element(),
            );
        }

        let own = state.read(cx);
        let (aligned, at) = (own.aligned(), own.place);
        let anchor = own.trigger.get().unwrap_or_default();
        let measuring = aligned && at.is_none();
        let above = f32::from(anchor.top());
        let below = size.1 - f32::from(anchor.bottom());
        let available = above.max(below) - SIDE_OFFSET - COLLISION_PADDING;
        let max_height = match (aligned, at) {
            (true, Some(at)) => at.height,
            (true, None) => f32::MAX / 4.,
            (false, _) => available,
        } - 2.; // a borda
        let reference = own.chosen().or((!own.props.items.is_empty()).then_some(0));
        let (popup_box, text_box) = (own.popup.clone(), own.text.clone());
        let scroll = own.scroll.clone();
        let (up, down) = own.hidden();
        let min_width = aligned.then(|| anchor.size.width + px(20.)); // + 1.25rem
        let mut next = 0;
        let rows: Vec<AnyElement> = self
            .entries
            .iter()
            .map(|entry| match entry {
                Entry::Label(text) => group_label(text.clone(), &theme).into_any_element(),
                Entry::Separator => div()
                    .px(px(8.))
                    .py(px(4.))
                    .child(Separator::horizontal())
                    .into_any_element(),
                Entry::Item(item) => {
                    let ix = next;
                    next += 1;
                    let text = (measuring && reference == Some(ix)).then_some(&text_box);
                    option(&id, &state, ix, item, text, min_width, cx)
                }
            })
            .collect();
        let outside = state.clone();
        let popup = popup_surface(&theme, radius::LG, shadow_lg(0.05))
            .id((id.clone(), "popup"))
            .flex_col()
            .when(!aligned, |this| this.min_w(anchor.size.width))
            // gpui: `max-w-(--available-width)`, a janela menos o `collisionPadding`.
            .max_w(px(size.0 - 2. * COLLISION_PADDING))
            // O quadro que só mede não aparece.
            .when(measuring, |this| this.opacity(0.))
            // O foco fica no gatilho.
            .on_any_mouse_down(|_, window, cx| {
                window.prevent_default();
                cx.stop_propagation();
            })
            .on_mouse_down_out(move |_, window, cx| {
                outside.update(cx, |state, cx| state.hide(window, cx));
            })
            .child(
                div()
                    .id((id.clone(), "list"))
                    .role(Role::ListBox)
                    .flex()
                    .flex_col()
                    .min_h_0()
                    .child(
                        ScrollArea::new((id.clone(), "scroll"))
                            .track_scroll(&scroll)
                            .list(true)
                            .no_bar(aligned)
                            .scrollbar_gutter(!aligned)
                            .content_padding(4.) // p-1
                            .max_height(max_height)
                            .surface(theme.popover)
                            .children(rows),
                    ),
            )
            .children((aligned && !measuring && up > 1.).then(|| arrow(&state, &id, true, cx)))
            .children((aligned && !measuring && down > 1.).then(|| arrow(&state, &id, false, cx)))
            .child(measure_outside(&popup_box))
            .child(release_outside(&state));
        if measuring {
            window.request_animation_frame();
        }
        // Modal, como no Base UI: o que está atrás não reage nem rola.
        let backdrop = crate::menu::modal_backdrop(window, None);
        if !aligned {
            return column(
                SidePopup::new((id.clone(), "anchor"), field)
                    .full_width()
                    .side(Side::Bottom)
                    .align(Align::Start)
                    .side_offset(SIDE_OFFSET)
                    .content(popup)
                    .into_any_element(),
            )
            .child(backdrop);
        }
        let corner = at.map_or(anchor.origin, |at| point(px(at.left), px(at.top)));
        column(
            SidePopup::new((id.clone(), "anchor"), field)
                .full_width()
                .into_any_element(),
        )
        .child(backdrop)
        .child(popup_at(corner, popup))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kit::size;

    fn boxed(x: f32, y: f32, w: f32, h: f32) -> Bounds<Pixels> {
        Bounds::new(point(px(x), px(y)), size(px(w), px(h)))
    }

    /// O gatilho de 32 px em `y`, o popup de `rows` linhas e a opção `chosen`.
    fn at(y: f32, rows: usize, chosen: usize) -> Option<Place> {
        let popup = boxed(100., y, 230., rows as f32 * ROW + 10.);
        let row = 5. + chosen as f32 * ROW;
        place(
            boxed(100., y, 200., 32.),
            boxed(112., y + 6., 150., 20.),
            popup,
            boxed(137., y + row + 4., 160., 20.),
            (800., 600.),
        )
    }

    #[test]
    fn the_chosen_option_covers_the_value() {
        let first = at(300., 3, 0).unwrap();
        // O centro da linha (5 + 14) sobre o do gatilho (16).
        assert_eq!((first.left, first.top), (75., 297.));
        assert_eq!((first.height, first.scroll), (94., 0.));
        assert_eq!(at(300., 3, 2).unwrap().top, 297. - 2. * ROW);
    }

    #[test]
    fn a_long_list_is_cut_by_the_window_and_starts_scrolled() {
        let down = at(300., 40, 0).unwrap();
        assert_eq!(down.top + down.height, 590.);
        assert_eq!(down.scroll, 0.);
        let up = at(300., 40, 39).unwrap();
        assert_eq!(up.top, 10.);
        assert_eq!(up.scroll, 10. - (297. - 39. * ROW));
        // A última linha acaba logo abaixo do gatilho.
        assert_eq!(up.top + up.height, 297. + ROW + 10.);
    }

    #[test]
    fn close_to_the_edge_it_opens_below() {
        assert_eq!(at(10., 3, 0), None);
        assert_eq!(at(560., 3, 0), None);
    }
}
