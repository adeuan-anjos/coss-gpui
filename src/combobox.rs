//! Combobox — `apps/ui/registry/default/ui/combobox.tsx` do coss ui, com o
//! comportamento do `Combobox` do Base UI 1.9 (`AriaCombobox`,
//! `ComboboxInput`, `ComboboxTrigger`, `ComboboxChips` e `ComboboxItem`).
//!
//! Três formas, como nos exemplos do original:
//!
//! - o campo com a lista embaixo (`ComboboxInput`);
//! - várias escolhas em etiquetas ([`Combobox::multiple`]: `ComboboxChips`);
//! - um botão que abre a lista com a busca dentro ([`Combobox::trigger`]).
//!
//! | Parte do coss | Peça portada usada |
//! |---|---|
//! | `ComboboxInput` (`render={<Input className="has-disabled:opacity-100" nativeInput size>}`) | [`crate::Input`] |
//! | `ComboboxTrigger` e `ComboboxClear` dentro do campo | os botões do [`crate::Autocomplete`], aqui com `transition-opacity` |
//! | `ComboboxTrigger render={<Button>}` e `render={<SelectButton>}` | [`crate::Button`] e [`crate::SelectButton`] |
//! | `ComboboxPopup` | `style::popup_surface` e `popup::SidePopup` (`side="bottom" align="start" sideOffset={4}`) |
//! | `ComboboxList` (`ScrollArea overscrollContain scrollbarGutter scrollFade`) | [`crate::ScrollArea`] |
//! | `ComboboxItem`, `ComboboxGroupLabel`, `ComboboxEmpty`, `ComboboxStatus`, `ComboboxSeparator` | as linhas do [`crate::Autocomplete`] (mesmas classes) e a [`crate::Separator`] |
//! | `ComboboxChips` (a moldura de `input.tsx`) | `field::frame` |
//!
//! Classes por parte (as que o código não traz escritas; valem os `sm:` do
//! desktop):
//!
//! | Classe | Aqui |
//! |---|---|
//! | grupo do campo `relative not-has-[>*.w-full]:w-fit w-full text-foreground has-disabled:opacity-64` | invólucro `relative w_full`, opacidade 0,64 desabilitado |
//! | `startAddon`: `pointer-events-none absolute inset-y-0 start-px z-10 flex items-center ps-[calc(--spacing(3)-1px)] opacity-80 has-[+[data-size=sm]]:ps-[calc(--spacing(2.5)-1px)] [&_svg:not([class*='size-'])]:size-4.5 sm:[&_svg:not([class*='size-'])]:size-4 [&_svg]:-mx-0.5` | `START_ADDON_LEFT`, ícone de 16 px com `-mx-0.5` |
//! | `data-[size=sm]:*:data-[slot=combobox-input]:ps-[calc(--spacing(7.5)-1px)] *:data-[slot=combobox-input]:ps-[calc(--spacing(8.5)-1px)] sm:data-[size=sm]:*:data-[slot=combobox-input]:ps-[calc(--spacing(7)-1px)] sm:*:data-[slot=combobox-input]:ps-[calc(--spacing(8)-1px)]` | `padding_left` 31 (27) |
//! | `has-[+[data-slot=combobox-trigger],+[data-slot=combobox-clear]]:*:data-[slot=combobox-input]:pe-7` (`sm`: `has-[+[data-slot=combobox-trigger],+[data-slot=combobox-clear]]:*:data-[slot=combobox-input]:pe-6.5`) | `padding_right` 28 (26) |
//! | gatilho e limpar `absolute top-1/2 inline-flex size-8 shrink-0 -translate-y-1/2 cursor-pointer items-center justify-center rounded-md border border-transparent opacity-80 outline-none transition-opacity hover:opacity-100 has-[+[data-slot=combobox-clear]]:hidden sm:size-7 end-0.5` (`sm`: `end-0`) | `EndButton` |
//! | posicionador `z-50 select-none`; popup `relative flex max-h-full min-w-(--anchor-width) max-w-(--available-width) origin-(--transform-origin) rounded-lg border bg-popover not-dark:bg-clip-padding shadow-lg/5` | `popup_surface`, com as larguras medidas |
//! | popup de dentro `flex max-h-[min(var(--available-height),23rem)] flex-1 flex-col text-foreground` | [`POPUP_MAX_HEIGHT`] ou o espaço da janela |
//! | `transition-[scale,opacity]` (sem `data-starting-style`) | nada anima ao abrir |
//! | reflexo `before:pointer-events-none before:absolute before:inset-0 before:rounded-[calc(var(--radius-lg)-1px)] before:shadow-[0_1px_--theme(--color-black/4%)] dark:before:shadow-[0_-1px_--theme(--color-white/6%)]` | `popup_surface` |
//! | item `grid min-h-8 cursor-default grid-cols-[1rem_minmax(0,1fr)] items-center gap-2 rounded-sm py-1 ps-2 pe-4 text-base outline-none data-disabled:pointer-events-none data-highlighted:bg-accent data-highlighted:text-accent-foreground data-disabled:opacity-64 sm:min-h-7 sm:text-sm` | `autocomplete::item_row` com a coluna de 16 px da marca |
//! | `in-data-[side=none]:min-w-[calc(var(--anchor-width)+1.25rem)]` | sem efeito aqui: o popup abre sempre num lado |
//! | marca `col-start-1` e conteúdo `wrap-anywhere col-start-2 min-w-0` | a caixa de 16 px e o conteúdo flexível |
//! | grupo `[[role=group]+&]:mt-1.5` | 6 px em cima de um grupo logo depois de outro |
//! | rótulo `px-2 py-1.5 font-medium text-muted-foreground text-xs` | `autocomplete::group_label` |
//! | separador `mx-2 my-1 h-px bg-border last:hidden` | a [`Separator`]; o do fim não aparece |
//! | vazio `not-empty:p-2 text-center text-base text-muted-foreground sm:text-sm` | `AutocompleteEmpty` |
//! | status `px-3 py-2 font-medium text-muted-foreground text-xs empty:m-0 empty:p-0` | [`ComboboxStatus`] |
//! | lista `not-empty:scroll-py-1 not-empty:px-1 not-empty:py-1 in-data-has-overflow-y:pe-3` | `content_padding(4.)` com `scrollbar_gutter` |
//! | etiquetas `relative inline-flex min-h-9 w-full flex-wrap gap-1 rounded-lg border border-input bg-background p-[calc(--spacing(1)-1px)] text-base shadow-xs/5 outline-none ring-ring/24 transition-shadow *:min-h-7 sm:min-h-8 sm:text-sm sm:*:min-h-6` | `field::frame` e [`chips_metrics`] |
//! | `has-data-[size=lg]:min-h-10 has-data-[size=sm]:min-h-8 has-data-[size=lg]:*:min-h-8 has-data-[size=sm]:*:min-h-6 sm:has-data-[size=lg]:min-h-9 sm:has-data-[size=sm]:min-h-7 sm:has-data-[size=lg]:*:min-h-7 sm:has-data-[size=sm]:*:min-h-5` | [`chips_metrics`] |
//! | `focus-within:border-ring focus-within:ring-[3px] has-disabled:pointer-events-none has-disabled:opacity-64 has-aria-invalid:border-destructive/36 focus-within:has-aria-invalid:border-destructive/64 focus-within:has-aria-invalid:ring-destructive/16 dark:has-aria-invalid:ring-destructive/24 has-[:disabled,:focus-within,[aria-invalid]]:shadow-none dark:not-has-disabled:bg-input/32` | `field::frame` (desabilitado no escuro, `bg-background`) |
//! | `not-has-disabled:not-focus-within:not-aria-invalid:before:shadow-[0_1px_--theme(--color-black/4%)] dark:not-has-disabled:not-focus-within:not-aria-invalid:before:shadow-[0_-1px_--theme(--color-white/6%)]` | `field::frame` |
//! | ícone das etiquetas `flex shrink-0 items-center ps-2 opacity-80 has-[~[data-size=sm]]:has-[+[data-slot=combobox-chip]]:pe-1.5 has-[~[data-size=sm]]:ps-1.5 has-[+[data-slot=combobox-chip]]:pe-2 [&_svg]:pointer-events-none [&_svg]:-ms-0.5 [&_svg]:-me-1.5` | [`Combobox::start_addon`] com `multiple` |
//! | etiqueta `flex items-center rounded-[calc(var(--radius-md)-1px)] bg-accent ps-2 font-medium text-accent-foreground text-sm outline-none sm:text-xs/(--text-xs--line-height) [&_svg:not([class*='size-'])]:size-4 sm:[&_svg:not([class*='size-'])]:size-3.5` | [`Combobox::chip`] |
//! | tirar a etiqueta `h-full shrink-0 cursor-pointer px-1.5 opacity-80 hover:opacity-100` | o botão da etiqueta |
//! | campo das etiquetas `min-w-12 flex-1 text-base text-foreground outline-none sm:text-sm [[data-slot=combobox-chip]+&]:ps-0.5 ps-2` (`sm`: `ps-1.5`) | [`Combobox::chips_input`] |
//! | alvos de toque `pointer-coarse:after:absolute pointer-coarse:after:min-h-11 pointer-coarse:after:min-w-11` | sem efeito aqui (mouse) |
//!
//! Classes sem efeito neste arquivo, porque o Autocomplete já as desenha (os
//! botões do campo e as linhas): `start-px`, `border-transparent`, `sm:size-7`,
//! `[&_svg]:shrink-0`, `rounded-sm`.
//!
//! - Not ported: `ComboboxRow` (`grid`), `readOnly`, `modal`, `inline`, `virtualized`, `loopFocus={false}`,
//!   `highlightItemOnHover={false}` e `submitOnItemClick` do Base UI: nenhum exemplo os usa.
//!
//! Extensões (não existem no original): o texto à direita de cada item
//! ([`AutocompleteItem::detail`]) e o rodapé do popup ([`Combobox::footer`]),
//! desenhado como a faixa da busca do original (`border-b p-2`), do outro lado.
//!
//! ```ignore
//! let fruits = window.use_keyed_state("fruits", cx, |window, cx| {
//!     ComboboxState::new(window, cx, |input| input.placeholder("Select a item…"))
//! });
//! Combobox::new("fruits", &fruits)
//!     .items(ITEMS.iter().map(|(value, label)| ComboboxItem::new(*value, *label)))
//!     .empty("No items found.")
//! ```

use std::cell::Cell;
use std::collections::{HashMap, HashSet};
use std::rc::{Rc, Weak};
use std::time::{Duration, Instant};

use crate::autocomplete::{
    AutoHighlight, AutocompleteEmpty, AutocompleteFilter, AutocompleteGroup, AutocompleteItem,
    AutocompleteStatus, Block, CONTROL_OPACITY, ClickHandler, EndButton, Entries, POPUP_MAX_HEIGHT,
    SIDE_OFFSET, START_ADDON_LEFT, filter_entries, group_label, item_row,
};
use crate::button::{Button, PressedScope};
use crate::composer::filter;
use crate::field::{DISABLED_OPACITY, FrameState, focus_progress, frame};
use crate::form::FormControl;
use crate::icon::{Icon, IconName};
use crate::input::{FIT_CONTENT_WIDTH, Input, InputAccess, InputSize};
use crate::kit::base::A11yDisabledExt as _;
use crate::kit::base::actions::Cancel;
use crate::kit::base::input::{
    Backspace, Enter, Escape, IndentInline, InputEvent, InputState, MoveDown, MoveLeft, MoveUp,
    OutdentInline,
};
use crate::kit::{
    AccessibleAction, AnyElement, App, AppContext as _, Bounds, Context, Div, Element, ElementId,
    Entity, FocusHandle, Focusable as _, FontWeight, InteractiveElement, IntoElement, KeyDownEvent,
    MouseButton, ParentElement, Pixels, RenderOnce, Role, ScrollHandle, SharedString, Stateful,
    StatefulInteractiveElement as _, Styled, Subscription, Window, canvas, div, point,
    prelude::FluentBuilder as _, px,
};
use crate::popup::{Align, COLLISION_PADDING, Side, SidePopup};
use crate::scroll_area::ScrollArea;
use crate::select::SelectButton;
use crate::separator::Separator;
use crate::style::{popup_surface, shadow_lg};
use crate::theme::{ActiveTheme, Theme, radius, with_alpha};

/// Um item: `value` identifica a escolha, `label` é o texto (e o que a busca
/// lê). `detail` é a extensão do texto à direita.
pub type ComboboxItem = AutocompleteItem;
/// `ComboboxGroup` com o `ComboboxGroupLabel` e a `ComboboxCollection`.
pub type ComboboxGroup = AutocompleteGroup;
/// `ComboboxStatus`: uma linha pequena antes ou depois da lista.
pub type ComboboxStatus = AutocompleteStatus;

/// `resetMs` do `useTypeahead`: o tempo para juntar as letras digitadas no
/// gatilho fechado.
const TYPEAHEAD_RESET: Duration = Duration::from_millis(750);

/// A altura mínima da caixa das etiquetas (sem a borda e o espaço de dentro)
/// e a de cada filho dela, iguais: `sm:min-h-8 sm:*:min-h-6` e os tamanhos.
const fn chips_metrics(size: InputSize) -> f32 {
    match size {
        InputSize::Sm => 20.,
        InputSize::Default => 24.,
        InputSize::Lg => 28.,
    }
}

type OnChange = dyn Fn(&[ComboboxItem], &mut Window, &mut App);
type OnOpen = dyn Fn(bool, &mut Window, &mut App);
type ChangeHandler = Rc<OnChange>;
type OpenHandler = Rc<OnOpen>;
type ContentBuilder = Rc<dyn Fn(&ComboboxItem, bool, &Theme) -> AnyElement>;

/// Os avisos de quem usa. Moram no elemento (somem com ele) e o estado só os
/// aponta: um aviso que captura o próprio estado não o prende na memória.
#[derive(Default)]
struct Handlers {
    value: Option<ChangeHandler>,
    open: Option<OpenHandler>,
}

/// Um item da lista, seja qual for a posição: o valor e quantos iguais vêm
/// antes dele.
type RowKey = (SharedString, usize);

fn row_keys(rows: &[ComboboxItem]) -> Vec<RowKey> {
    let mut seen: HashMap<&SharedString, usize> = HashMap::new();
    rows.iter()
        .map(|item| {
            let count = seen.entry(&item.value).or_default();
            *count += 1;
            (item.value.clone(), *count - 1)
        })
        .collect()
}

/// O item em que o botão do mouse desceu (`pointerDownItemRef`).
struct ItemPress {
    key: RowKey,
    ix: usize,
    /// A lista mudou debaixo do ponteiro: soltar não é arrastar até outro item.
    moved: bool,
}

/// O que o estado precisa saber do último quadro para o teclado.
#[derive(Clone, Copy, Default)]
struct Config {
    /// Já houve um quadro: o resto vale.
    known: bool,
    multiple: bool,
    /// A busca dentro do popup (`inputInsidePopup`).
    inside: bool,
    disabled: bool,
    required: bool,
    auto_highlight: AutoHighlight,
    keep_highlight: bool,
    footer: bool,
}

/// Um destaque à espera da lista do próximo quadro.
#[derive(Clone)]
enum Pending {
    /// Acabou de abrir: o item escolhido ou, sem nenhum, o primeiro (↓) ou o
    /// último (↑).
    Open(Option<isize>),
    /// O texto da busca sumiu: volta ao item escolhido.
    Selection,
    /// `autoHighlight` à espera do primeiro resultado da busca.
    Query,
    /// Um item que acabou de ser escolhido continua destacado.
    Value(SharedString),
}

/// O estado do Combobox: a escolha, o texto da busca, se o popup está aberto
/// e o item destacado.
pub struct ComboboxState {
    input: Entity<InputState>,
    placeholder: SharedString,
    selected: Vec<ComboboxItem>,
    /// A escolha de quando o popup abriu ([`Self::cancel`]).
    selected_on_open: Vec<ComboboxItem>,
    open: bool,
    highlighted: Option<usize>,
    pending: Option<Pending>,
    /// `queryChangedAfterOpen`: antes de digitar, o texto do campo é o da
    /// escolha e não filtra.
    query_changed: bool,
    /// O texto do campo ainda não segue a escolha.
    stale_text: bool,
    invalid: bool,
    /// Já passou por um envio: confere de novo a cada mudança.
    validated: bool,
    /// Os itens que a lista mostra, na ordem (o último quadro).
    rows: Vec<ComboboxItem>,
    row_children: Vec<usize>,
    config: Config,
    scroll: ScrollHandle,
    /// O campo (ou o gatilho) e o popup, medidos no quadro anterior.
    anchor: Rc<Cell<Option<Bounds<Pixels>>>>,
    popup: Rc<Cell<Option<Bounds<Pixels>>>>,
    popup_focus: FocusHandle,
    trigger_focus: FocusHandle,
    chip_focus: FocusHandle,
    /// A etiqueta com o foco do teclado.
    chip: Option<usize>,
    item_down: Option<ItemPress>,
    /// O gatilho abriu e o botão do mouse ainda não subiu.
    trigger_down: bool,
    /// O aperto foi num botão de dentro do campo.
    button_down: Rc<Cell<bool>>,
    typeahead: Option<(String, Instant)>,
    on_value_change: Option<Weak<OnChange>>,
    on_open_change: Option<Weak<OnOpen>>,
    _subscriptions: [Subscription; 3],
}

fn index_of(items: &[ComboboxItem], value: &SharedString) -> Option<usize> {
    items.iter().position(|item| item.value == *value)
}

impl ComboboxState {
    /// `configure` recebe o estado do campo (o placeholder sai dali).
    pub fn new(
        window: &mut Window,
        cx: &mut Context<Self>,
        configure: impl FnOnce(InputState) -> InputState,
    ) -> Self {
        let input = cx.new(|cx| configure(InputState::new(window, cx)));
        let placeholder = input.read(cx).presentation().placeholder().clone();
        let popup_focus = cx.focus_handle().tab_stop(false);
        let trigger_focus = cx.focus_handle().tab_stop(false);
        let subscriptions = [
            cx.subscribe_in(&input, window, |this, _, event, window, cx| match event {
                InputEvent::Change => this.typed(window, cx),
                InputEvent::Blur => this.focus_left(window, cx),
                _ => {}
            }),
            cx.on_focus_out(&popup_focus, window, |this, _, window, cx| {
                this.focus_left(window, cx)
            }),
            // `useTypeahead`: sair do gatilho encerra a busca por digitação.
            cx.on_focus_out(&trigger_focus, window, |this, _, _, _| {
                this.typeahead = None;
            }),
        ];
        Self {
            input,
            placeholder,
            selected: Vec::new(),
            selected_on_open: Vec::new(),
            open: false,
            highlighted: None,
            pending: None,
            query_changed: false,
            stale_text: true,
            invalid: false,
            validated: false,
            rows: Vec::new(),
            row_children: Vec::new(),
            config: Config::default(),
            scroll: ScrollHandle::new(),
            anchor: Rc::default(),
            popup: Rc::default(),
            popup_focus,
            trigger_focus,
            chip_focus: cx.focus_handle().tab_stop(false),
            chip: None,
            item_down: None,
            trigger_down: false,
            button_down: Rc::default(),
            typeahead: None,
            on_value_change: None,
            on_open_change: None,
            _subscriptions: subscriptions,
        }
    }

    /// `defaultValue`: um item, ou vários com `multiple` (sem ele, vale o
    /// primeiro).
    pub fn default_value(mut self, items: impl IntoIterator<Item = ComboboxItem>) -> Self {
        self.selected = items.into_iter().collect();
        self
    }

    /// O estado do texto do campo.
    pub fn input(&self) -> &Entity<InputState> {
        &self.input
    }

    /// Os itens escolhidos (no máximo um sem `multiple`).
    pub fn selected(&self) -> &[ComboboxItem] {
        &self.selected
    }

    /// O texto da escolha (`ComboboxValue`); vários itens vêm separados por
    /// vírgula. `None` sem escolha.
    pub fn label(&self) -> Option<SharedString> {
        match self.selected.as_slice() {
            [] => None,
            [item] => Some(item.label.clone()),
            items => Some(
                items
                    .iter()
                    .map(|item| item.label.as_ref())
                    .collect::<Vec<_>>()
                    .join(", ")
                    .into(),
            ),
        }
    }

    pub fn is_open(&self) -> bool {
        self.open
    }

    /// O último envio encontrou o campo vazio (`required`).
    pub fn is_invalid(&self) -> bool {
        self.invalid && !self.config.disabled
    }

    /// O item destacado, se houver.
    pub fn highlighted(&self) -> Option<&ComboboxItem> {
        self.highlighted.and_then(|ix| self.rows.get(ix))
    }

    /// Troca a escolha sem avisar `on_value_change`, como um `value`
    /// controlado. Sem `multiple`, vale o primeiro item.
    pub fn set_selected(
        &mut self,
        items: impl IntoIterator<Item = ComboboxItem>,
        cx: &mut Context<Self>,
    ) {
        let mut items: Vec<ComboboxItem> = items.into_iter().collect();
        if self.config.known && !self.config.multiple {
            items.truncate(1);
        }
        // A mesma escolha de novo não apaga o que está sendo digitado.
        let same = items.len() == self.selected.len()
            && items
                .iter()
                .zip(&self.selected)
                .all(|(a, b)| a.value == b.value && a.label == b.label);
        self.selected = items;
        self.stale_text |= !same;
        self.revalidate();
        cx.notify();
    }

    /// Depois de um envio, o campo se confere a cada mudança.
    fn revalidate(&mut self) {
        if self.validated {
            self.invalid = self.config.required && self.selected.is_empty();
        }
    }

    /// Abre o popup. Com a busca dentro dele, o foco vai para ela.
    pub fn open(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.open_with(None, window, cx);
    }

    /// Fecha o popup. Se o foco estava dentro dele, volta ao gatilho.
    pub fn close(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.open {
            return;
        }
        self.open = false;
        self.highlighted = None;
        self.pending = None;
        self.query_changed = false;
        self.item_down = None;
        self.trigger_down = false;
        self.popup.set(None);
        self.sync_text(window, cx);
        self.return_focus(window, cx);
        self.notify_open(window, cx);
        cx.notify();
    }

    /// Fecha e desfaz o que mudou desde que o popup abriu (o "Cancel" de um
    /// [`Combobox::footer`]).
    pub fn cancel(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.open {
            let before = self.selected_on_open.clone();
            let same = before.len() == self.selected.len()
                && before
                    .iter()
                    .zip(&self.selected)
                    .all(|(a, b)| a.value == b.value);
            if !same {
                self.selected = before;
                self.changed(window, cx);
            }
        }
        self.close(window, cx);
    }

    /// Esvazia a escolha e o texto, e põe o foco no campo (`ComboboxClear`).
    pub fn clear(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.set_text("", window, cx);
        self.highlighted = None;
        self.pending = None;
        if !self.selected.is_empty() {
            self.selected.clear();
            self.changed(window, cx);
        }
        self.focus(window, cx);
        cx.notify();
    }

    /// Põe o foco no campo, ou no gatilho quando a busca fica dentro do popup
    /// fechado.
    pub fn focus(&self, window: &mut Window, cx: &mut App) {
        if self.config.inside && !self.open {
            crate::popover::focus_first(&self.trigger_focus, window, cx);
        } else {
            self.input.update(cx, |input, cx| input.focus(window, cx));
        }
    }

    fn open_with(&mut self, step: Option<isize>, window: &mut Window, cx: &mut Context<Self>) {
        if self.open || self.config.disabled {
            return;
        }
        self.open = true;
        self.selected_on_open = self.selected.clone();
        self.highlighted = None;
        self.typeahead = None;
        self.scroll.set_offset(point(px(0.), px(0.)));
        self.pending = (!self.query_changed).then_some(Pending::Open(step));
        if self.config.inside {
            cx.defer_in(window, |this, window, cx| {
                // Fechado no mesmo evento, a busca não existe.
                if this.open {
                    this.input.update(cx, |input, cx| input.focus(window, cx));
                }
            });
        }
        self.notify_open(window, cx);
        cx.notify();
    }

    fn notify_open(&self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(handler) = self.on_open_change.as_ref().and_then(Weak::upgrade) {
            let open = self.open;
            // Depois deste gesto: quem ouve pode ler e mudar este estado.
            window.defer(cx, move |window, cx| handler(open, window, cx));
        }
    }

    /// A escolha mudou por um gesto: confere e avisa.
    fn changed(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.revalidate();
        if let Some(handler) = self.on_value_change.as_ref().and_then(Weak::upgrade) {
            let selected = self.selected.clone();
            window.defer(cx, move |window, cx| handler(&selected, window, cx));
        }
        cx.notify();
    }

    fn set_text(&mut self, text: impl Into<SharedString>, window: &mut Window, cx: &mut App) {
        let text = text.into();
        if self.input.read(cx).value() != text {
            self.input
                .update(cx, |input, cx| input.set_value(text, window, cx));
        }
    }

    /// Fechado, o campo mostra a escolha; com etiquetas ou a busca dentro do
    /// popup, fica vazio.
    fn sync_text(&mut self, window: &mut Window, cx: &mut App) {
        self.stale_text = false;
        let text = self.closed_text();
        self.set_text(text, window, cx);
    }

    fn closed_text(&self) -> SharedString {
        if self.config.multiple || self.config.inside {
            return SharedString::default();
        }
        self.selected
            .first()
            .map(|item| item.label.clone())
            .unwrap_or_default()
    }

    /// O filtro: enquanto o campo mostra a própria escolha, nada
    /// (`shouldBypassFiltering`).
    fn query(&self, cx: &App) -> SharedString {
        let text = self.input.read(cx).value();
        let query = text.trim();
        let chosen = (!self.config.multiple && !self.query_changed)
            .then(|| self.selected.first())
            .flatten()
            .is_some_and(|item| {
                item.label.chars().count() == query.chars().count()
                    && filter::contains(&item.label, query)
            });
        if chosen {
            SharedString::default()
        } else {
            query.to_string().into()
        }
    }

    /// O primeiro item da lista que está escolhido.
    fn selection_index(&self) -> Option<usize> {
        let selected = self.selected_values();
        self.rows
            .iter()
            .position(|item| selected.contains(&item.value))
    }

    /// Os valores escolhidos, para marcar a lista sem percorrer a escolha a
    /// cada item.
    fn selected_values(&self) -> HashSet<&SharedString> {
        self.selected.iter().map(|item| &item.value).collect()
    }

    /// `ComboboxInput.onChange`.
    fn typed(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let value = self.input.read(cx).value();
        let has_query = !value.trim().is_empty();
        if has_query {
            self.query_changed = true;
        }
        // Apagar tudo tira a escolha (o campo é o valor).
        if value.is_empty()
            && !self.config.multiple
            && !self.config.inside
            && !self.selected.is_empty()
        {
            self.selected.clear();
            self.changed(window, cx);
        }
        if has_query {
            self.open_with(None, window, cx);
        }
        self.scroll.set_offset(point(px(0.), px(0.)));
        self.pending = None;
        match (self.config.auto_highlight, has_query) {
            (AutoHighlight::Off, _) => self.highlighted = None,
            (_, true) => self.highlighted = Some(0),
            (AutoHighlight::Always, false) => self.highlighted = Some(0),
            // O destaque fica onde estava.
            (AutoHighlight::InputChange, false) => {}
        }
        if has_query && self.config.auto_highlight != AutoHighlight::Off {
            self.pending = Some(Pending::Query);
        } else if !has_query && !self.selected.is_empty() {
            self.pending = Some(Pending::Selection);
        }
        cx.notify();
    }

    fn holds_focus(&self, window: &Window, cx: &App) -> bool {
        self.input.read(cx).focus_handle(cx).is_focused(window)
            || self.popup_focus.contains_focused(window, cx)
    }

    /// O foco saiu do campo ou do popup (`FloatingFocusManager`,
    /// `closeOnFocusOut`). A decisão espera o fim do evento.
    fn focus_left(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        cx.defer_in(window, |this, window, cx| {
            // Trocar de janela não muda o foco dentro dela: nada fecha.
            if this.open && !this.holds_focus(window, cx) {
                this.close(window, cx);
            }
        });
    }

    /// `returnFocus`: só se o foco ainda está no popup.
    fn return_focus(&self, window: &mut Window, cx: &mut App) {
        if self.config.inside && self.holds_focus(window, cx) {
            crate::popover::focus_first(&self.trigger_focus, window, cx);
        } else if self.popup_focus.contains_focused(window, cx) {
            self.input.update(cx, |input, cx| input.focus(window, cx));
        }
    }

    /// O destaque depois que a lista mudou.
    fn settle(&mut self) {
        let len = self.rows.len();
        match self.pending.take() {
            Some(_) if !self.open => {}
            Some(Pending::Open(step)) => {
                self.highlighted = self.selection_index().or(match step {
                    Some(step) if len > 0 => Some(if step > 0 { 0 } else { len - 1 }),
                    _ => None,
                });
                self.scroll_to_highlight();
            }
            Some(Pending::Selection) => {
                self.highlighted = self.selection_index();
                self.scroll_to_highlight();
            }
            // A lista filtrada de fora pode chegar depois.
            Some(Pending::Query) if len == 0 => self.pending = Some(Pending::Query),
            Some(Pending::Query) => self.highlighted = Some(0),
            Some(Pending::Value(value)) => {
                self.highlighted = index_of(&self.rows, &value).or_else(|| self.selection_index());
                self.scroll_to_highlight();
            }
            None => {}
        }
        if self.highlighted.is_some_and(|ix| ix >= len) {
            self.highlighted = None;
        }
        if self.config.auto_highlight == AutoHighlight::Always
            && self.highlighted.is_none()
            && len > 0
            && self.open
        {
            self.highlighted = Some(0);
        }
    }

    fn scroll_to_highlight(&self) {
        if let Some(child) = self.highlighted.and_then(|ix| self.row_children.get(ix)) {
            self.scroll.scroll_to_item(*child);
        }
    }

    /// Setas (`useListNavigation` com `loopFocus`): sem `autoHighlight`,
    /// depois do último nada fica destacado.
    fn step(&mut self, direction: isize, cx: &mut Context<Self>) {
        let len = self.rows.len() as isize;
        if len == 0 {
            return;
        }
        let next = match self.highlighted {
            None if direction > 0 => Some(0),
            None => Some(len - 1),
            Some(ix) => {
                let next = ix as isize + direction;
                if (0..len).contains(&next) {
                    Some(next)
                } else if self.config.auto_highlight == AutoHighlight::Off {
                    None
                } else {
                    Some(next.rem_euclid(len))
                }
            }
        };
        self.highlighted = next.map(|ix| ix as usize);
        self.scroll_to_highlight();
        cx.notify();
    }

    /// `handleSelection`: escolhe e fecha; com `multiple`, põe ou tira o item
    /// e só fecha se havia uma busca no campo de fora.
    fn select(&mut self, ix: usize, window: &mut Window, cx: &mut Context<Self>) {
        let Some(item) = self.rows.get(ix).filter(|item| !item.disabled).cloned() else {
            return;
        };
        if !self.config.multiple {
            self.selected = vec![item];
            self.changed(window, cx);
            self.close(window, cx);
            return;
        }
        let was_selected = index_of(&self.selected, &item.value);
        match was_selected {
            Some(at) => {
                self.selected.remove(at);
            }
            None => self.selected.push(item.clone()),
        }
        self.changed(window, cx);
        if self.input.read(cx).value().trim().is_empty() {
            return;
        }
        if self.config.inside {
            self.set_text("", window, cx);
            self.scroll.set_offset(point(px(0.), px(0.)));
            self.pending = Some(if was_selected.is_some() {
                Pending::Selection
            } else {
                Pending::Value(item.value)
            });
        } else {
            self.close(window, cx);
        }
    }

    fn point_at(&mut self, ix: usize, cx: &mut Context<Self>) {
        if self.highlighted != Some(ix) {
            self.highlighted = Some(ix);
            cx.notify();
        }
    }

    /// `resetOnPointerLeave` (sem `keepHighlight`).
    fn leave(&mut self, cx: &mut Context<Self>) {
        if self.open && !self.config.keep_highlight && self.highlighted.is_some() {
            self.highlighted = None;
            cx.notify();
        }
    }

    /// O aperto no gatilho: abre ou fecha.
    fn toggle(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.open {
            self.close(window, cx);
        } else {
            self.open_with(None, window, cx);
        }
        if !self.config.inside {
            self.focus(window, cx);
        }
    }

    /// Enter: escolhe o destacado; sem destaque, fecha e deixa o Enter seguir
    /// (o formulário envia). Diz se o Enter foi usado.
    fn key_enter(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        if !self.open {
            return false;
        }
        match self.highlighted {
            Some(ix) => {
                self.select(ix, window, cx);
                true
            }
            None => {
                self.close(window, cx);
                false
            }
        }
    }

    /// Escape: aberto, fecha; fechado, esvazia a escolha e o campo. Diz se o
    /// Escape parou aqui (sem nada para esvaziar, um Dialog em volta fecha).
    fn key_escape(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        if self.config.disabled {
            return false;
        }
        if self.open {
            self.close(window, cx);
            return true;
        }
        self.set_text("", window, cx);
        cx.notify();
        if self.selected.is_empty() {
            return false;
        }
        self.selected.clear();
        self.changed(window, cx);
        true
    }

    /// ↑/↓: com o popup fechado, abrem; abertos, andam. Diz se a tecla foi
    /// usada.
    fn key_arrow(&mut self, direction: isize, window: &mut Window, cx: &mut Context<Self>) -> bool {
        if self.config.disabled {
            return false;
        }
        if self.open {
            self.step(direction, cx);
        } else {
            self.open_with(Some(direction), window, cx);
        }
        true
    }

    /// Tab no campo: com um rodapé, vai aos botões dele; senão fecha e segue
    /// para o próximo controle. Diz se o Tab parou aqui.
    fn key_tab(&mut self, back: bool, window: &mut Window, cx: &mut Context<Self>) -> bool {
        if !self.open {
            return false;
        }
        if self.config.footer && !back {
            if self.config.inside {
                return false;
            }
            return crate::popover::focus_first(&self.popup_focus, window, cx);
        }
        // Com a busca dentro do popup, o próximo é o do gatilho.
        self.close(window, cx);
        self.tab_past_popup(back, window, cx);
        true
    }

    /// O Tab do `Root` a partir do foco atual, sem parar no popup que acabou
    /// de fechar: a ordem do quadro na tela ainda o tem.
    fn tab_past_popup(&self, back: bool, window: &mut Window, cx: &mut App) {
        let trap = crate::kit::base::active_focus_trap(window, cx);
        let start = window.focused(cx);
        let mut visited = Vec::new();
        loop {
            if back {
                window.focus_prev(cx);
            } else {
                window.focus_next(cx);
            }
            let stale = self.popup_focus.contains_focused(window, cx);
            let trapped = (trap.as_ref()).is_none_or(|trap| trap.contains_focused(window, cx));
            if !stale && trapped {
                return;
            }
            let focused = window.focused(cx);
            // Uma volta inteira sem outro lugar: fica onde estava.
            if visited.contains(&focused) {
                if let Some(start) = start {
                    window.focus(&start, cx);
                }
                return;
            }
            visited.push(focused);
        }
    }

    /// Backspace com o campo vazio tira a última etiqueta. Diz se foi usado.
    fn key_backspace(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        if self.config.disabled
            || !self.config.multiple
            || self.config.inside
            || !self.input.read(cx).value().is_empty()
        {
            return false;
        }
        if self.selected.pop().is_none() {
            return false;
        }
        self.highlighted = None;
        self.changed(window, cx);
        true
    }

    /// ← com o cursor no começo leva o foco à última etiqueta.
    fn key_left(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        if self.config.disabled
            || !self.config.multiple
            || self.config.inside
            || self.selected.is_empty()
            || self.input.read(cx).selected_range().start > 0
        {
            return false;
        }
        self.focus_chip(self.selected.len() - 1, window, cx);
        // O foco saiu do campo: a lista fecha.
        self.close(window, cx);
        true
    }

    fn focus_chip(&mut self, ix: usize, window: &mut Window, cx: &mut Context<Self>) {
        self.chip = Some(ix);
        window.focus(&self.chip_focus, cx);
        cx.notify();
    }

    /// A etiqueta com o foco saiu por fora ([`Self::set_selected`]): o foco vai
    /// para a última ou, sem nenhuma, para o campo.
    fn keep_chip_focus(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let count = self.selected.len();
        if self.chip.is_none_or(|ix| ix < count) || !self.chip_focus.is_focused(window) {
            return;
        }
        self.chip = count.checked_sub(1);
        if self.chip.is_none() {
            cx.defer_in(window, |this, window, cx| this.focus_input(window, cx));
        }
    }

    /// Tira a etiqueta `ix`.
    fn remove_chip(&mut self, ix: usize, window: &mut Window, cx: &mut Context<Self>) {
        if ix >= self.selected.len() {
            return;
        }
        let item = self.selected.remove(ix);
        if self
            .highlighted()
            .is_some_and(|highlighted| highlighted.value == item.value)
        {
            self.highlighted = None;
        }
        self.changed(window, cx);
    }

    /// O teclado com uma etiqueta no foco (`ComboboxChip`). Diz se a tecla
    /// foi usada.
    fn chip_key(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let Some(ix) = self
            .chip
            .filter(|_| self.chip_focus.is_focused(window) && !self.config.disabled)
        else {
            return false;
        };
        let count = self.selected.len();
        let next = match event.keystroke.key.as_str() {
            "left" => ix.checked_sub(1),
            "right" => (ix + 1 < count).then_some(ix + 1),
            "backspace" | "delete" => {
                self.remove_chip(ix, window, cx);
                // `getIndexAfterChipRemoval`.
                if ix + 1 >= count {
                    count.checked_sub(2)
                } else {
                    Some(ix)
                }
            }
            "enter" | "space" => None,
            "down" | "up" => {
                self.open_with(None, window, cx);
                None
            }
            // Um texto volta ao campo e entra nele.
            _ => match typed_text(event) {
                Some(text) => {
                    self.focus_input(window, cx);
                    self.input
                        .update(cx, |input, cx| input.replace(text, window, cx));
                    self.typed(window, cx);
                    return true;
                }
                None => return false,
            },
        };
        match next {
            Some(ix) => self.focus_chip(ix, window, cx),
            None => self.focus_input(window, cx),
        }
        true
    }

    fn focus_input(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.chip = None;
        self.input.update(cx, |input, cx| input.focus(window, cx));
        cx.notify();
    }

    /// Digitar no gatilho fechado escolhe o item que começa com o texto
    /// (`useTypeahead`). `items` são os da lista sem busca. Diz se a tecla foi
    /// usada.
    fn trigger_key(
        &mut self,
        event: &KeyDownEvent,
        items: impl FnOnce() -> Vec<ComboboxItem>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        if self.open || self.config.disabled || self.config.multiple {
            return false;
        }
        let Some(key) = typed_text(event) else {
            return false;
        };
        let now = crate::clock::instant();
        let mut typed = self
            .typeahead
            .take()
            .filter(|(_, at)| now.saturating_duration_since(*at) < TYPEAHEAD_RESET)
            .map(|(text, _)| text)
            .unwrap_or_default();
        // O Espaço sozinho abre; no meio de um nome, faz parte dele.
        if typed.is_empty() && key == " " {
            return false;
        }
        let all = items();
        // A mesma letra de novo anda para o próximo, se nenhum nome começa
        // com ela dobrada.
        let doubled = all.iter().any(|item| {
            let mut letters = item.label.chars().flat_map(char::to_lowercase);
            letters.next().is_some_and(|a| letters.next() == Some(a))
        });
        if typed == key && !doubled {
            typed.clear();
        }
        typed.push_str(&key);
        let current = self
            .selected
            .first()
            .and_then(|item| index_of(&all, &item.value));
        // Uma busca que continua confere primeiro o item atual.
        let start = match current {
            Some(ix) if typed.chars().count() > 1 => ix,
            Some(ix) => ix + 1,
            None => 0,
        };
        let len = all.len();
        let lower = typed.to_lowercase();
        let found = (0..len).map(|offset| (start + offset) % len).find(|ix| {
            let item = &all[*ix];
            !item.disabled && item.label.to_lowercase().starts_with(&lower)
        });
        if let Some(ix) = found {
            self.typeahead = Some((typed, now));
            if current != Some(ix) {
                self.selected = vec![all[ix].clone()];
                self.changed(window, cx);
            }
        }
        true
    }
}

/// O texto de uma tecla, sem atalho (`event.key.length === 1`).
fn typed_text(event: &KeyDownEvent) -> Option<String> {
    let keystroke = &event.keystroke;
    let modifiers = keystroke.modifiers;
    if modifiers.control || modifiers.alt || modifiers.platform {
        return None;
    }
    if keystroke.key == "space" {
        return Some(" ".into());
    }
    keystroke
        .key_char
        .clone()
        .filter(|text| text.chars().count() == 1 && !text.chars().any(char::is_control))
}

impl FormControl for Entity<ComboboxState> {
    fn check_validity(&self, _: &mut Window, cx: &mut App) -> bool {
        self.update(cx, |state, cx| {
            state.validated = true;
            state.revalidate();
            cx.notify();
            // Um campo desabilitado não entra na conferência.
            !state.is_invalid()
        })
    }

    fn focus_control(&self, window: &mut Window, cx: &mut App) {
        self.update(cx, |state, cx| state.focus(window, cx));
    }
}

/// O que o botão que abre a lista diz ao leitor de tela (`role="combobox"` do
/// `ComboboxTrigger`).
pub(crate) struct TriggerAccess {
    open: bool,
    /// O nome dado ao Combobox; o do próprio botão vale mais.
    label: Option<SharedString>,
    value: Option<SharedString>,
    toggle: ClickHandler,
}

impl TriggerAccess {
    /// `named` diz se o botão já tem nome próprio.
    pub(crate) fn apply(
        self,
        button: crate::kit::base::Button,
        named: bool,
        disabled: bool,
    ) -> crate::kit::base::Button {
        let (expand, collapse) = (self.toggle.clone(), self.toggle);
        let open = self.open;
        button
            .role(Role::ComboBox)
            .aria_expanded(open)
            .when_some(self.label.filter(|_| !named), |this, label| {
                this.accessibility_label(label)
            })
            .when_some(self.value, |this, value| this.aria_value(value))
            // No Windows, um combobox se abre por estas ações, não pelo clique.
            .when(!disabled, |this| {
                this.on_a11y_action(AccessibleAction::Expand, move |_, window, cx| {
                    if !open {
                        expand(window, cx);
                    }
                })
                .on_a11y_action(
                    AccessibleAction::Collapse,
                    move |_, window, cx| {
                        if open {
                            collapse(window, cx);
                        }
                    },
                )
            })
    }
}

/// O botão que abre a lista (`ComboboxTrigger render={…}`).
pub enum ComboboxTrigger {
    /// `<Button className="w-full justify-between font-normal" variant="outline" />`.
    Button(Box<Button>),
    /// `<SelectButton />`: o texto do valor é o da escolha.
    Select(Box<SelectButton>),
}

impl From<Button> for ComboboxTrigger {
    fn from(button: Button) -> Self {
        Self::Button(Box::new(button))
    }
}

impl From<SelectButton> for ComboboxTrigger {
    fn from(button: SelectButton) -> Self {
        Self::Select(Box::new(button))
    }
}

/// O conteúdo de um item: o rótulo e, se houver, o texto à direita (extensão).
fn default_content(item: &ComboboxItem, _: bool, theme: &Theme) -> AnyElement {
    let Some(detail) = item.detail.clone() else {
        return div().child(item.label.clone()).into_any_element();
    };
    div()
        .flex()
        .items_center()
        .gap(px(8.))
        .child(div().flex_1().min_w_0().child(item.label.clone()))
        .child(
            div()
                .flex_shrink_0()
                .text_size(px(12.))
                .line_height(px(16.))
                .text_color(theme.muted_foreground)
                .child(detail),
        )
        .into_any_element()
}

/// Campo com uma lista de opções para escolher.
#[derive(IntoElement)]
pub struct Combobox {
    id: ElementId,
    state: Entity<ComboboxState>,
    entries: Entries,
    multiple: bool,
    trigger: Option<ComboboxTrigger>,
    full_width: bool,
    size: InputSize,
    disabled: bool,
    required: bool,
    invalid: bool,
    show_clear: bool,
    show_trigger: bool,
    start_addon: Option<IconName>,
    accessibility_label: Option<SharedString>,
    auto_highlight: AutoHighlight,
    keep_highlight: bool,
    filter: AutocompleteFilter,
    limit: Option<usize>,
    empty: Option<SharedString>,
    before_list: Vec<AnyElement>,
    after_list: Vec<AnyElement>,
    footer: Option<Vec<AnyElement>>,
    content: ContentBuilder,
    on_value_change: Option<ChangeHandler>,
    on_open_change: Option<OpenHandler>,
}

impl Combobox {
    pub fn new(id: impl Into<ElementId>, state: &Entity<ComboboxState>) -> Self {
        Self {
            id: id.into(),
            state: state.clone(),
            entries: Entries::Items(Vec::new()),
            multiple: false,
            trigger: None,
            full_width: false,
            size: InputSize::Default,
            disabled: false,
            required: false,
            invalid: false,
            show_clear: false,
            show_trigger: true,
            start_addon: None,
            accessibility_label: None,
            auto_highlight: AutoHighlight::Off,
            keep_highlight: false,
            filter: AutocompleteFilter::Contains,
            limit: None,
            empty: None,
            before_list: Vec::new(),
            after_list: Vec::new(),
            footer: None,
            content: Rc::new(default_content),
            on_value_change: None,
            on_open_change: None,
        }
    }

    /// `items` sem grupos.
    pub fn items(mut self, items: impl IntoIterator<Item = ComboboxItem>) -> Self {
        self.entries = Entries::Items(items.into_iter().collect());
        self
    }

    /// `items` em grupos com título ([`ComboboxGroup`]).
    pub fn groups(mut self, groups: impl IntoIterator<Item = ComboboxGroup>) -> Self {
        self.entries = Entries::Groups(groups.into_iter().collect());
        self
    }

    /// `multiple`: várias escolhas, em etiquetas (`ComboboxChips`). Com
    /// [`Self::trigger`], sem etiquetas: o botão mostra a escolha.
    pub fn multiple(mut self, multiple: bool) -> Self {
        self.multiple = multiple;
        self
    }

    /// Um botão abre a lista, com a busca dentro do popup e já no foco: um
    /// [`Button`] ou um [`SelectButton`].
    pub fn trigger(mut self, trigger: impl Into<ComboboxTrigger>) -> Self {
        self.trigger = Some(trigger.into());
        self
    }

    /// Com [`Self::trigger`]: ocupa a largura do pai (o `w-full` do botão).
    pub fn full_width(mut self, full: bool) -> Self {
        self.full_width = full;
        self
    }

    /// `size` do `ComboboxInput` ou do `ComboboxChipsInput`.
    pub fn size(mut self, size: InputSize) -> Self {
        self.size = size;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// `required`: o [`crate::Form`] só envia com uma escolha.
    pub fn required(mut self, required: bool) -> Self {
        self.required = required;
        self
    }

    /// `aria-invalid`: borda e anel vermelhos. O [`crate::Form`] põe sozinho.
    pub fn invalid(mut self, invalid: bool) -> Self {
        self.invalid = invalid;
        self
    }

    /// `showClear`: o X que tira a escolha, no lugar do gatilho.
    pub fn show_clear(mut self, show: bool) -> Self {
        self.show_clear = show;
        self
    }

    /// `showTrigger` (ligado por padrão): o botão das setas no campo.
    pub fn show_trigger(mut self, show: bool) -> Self {
        self.show_trigger = show;
        self
    }

    /// `startAddon`: ícone antes do texto (ou das etiquetas).
    pub fn start_addon(mut self, icon: IconName) -> Self {
        self.start_addon = Some(icon);
        self
    }

    /// `aria-label` do campo; com [`Self::trigger`], do botão e da busca.
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    pub fn auto_highlight(mut self, auto: AutoHighlight) -> Self {
        self.auto_highlight = auto;
        self
    }

    /// `keepHighlight`: o destaque fica quando o ponteiro sai da lista.
    pub fn keep_highlight(mut self, keep: bool) -> Self {
        self.keep_highlight = keep;
        self
    }

    /// [`AutocompleteFilter::None`] é o `filter={null}`: a lista vem filtrada
    /// de fora.
    pub fn filter(mut self, filter: AutocompleteFilter) -> Self {
        self.filter = filter;
        self
    }

    /// `limit`: no máximo tantos itens na lista.
    pub fn limit(mut self, limit: usize) -> Self {
        self.limit = Some(limit);
        self
    }

    /// `ComboboxEmpty`: o texto da lista sem resultados.
    pub fn empty(mut self, text: impl Into<SharedString>) -> Self {
        self.empty = Some(text.into());
        self
    }

    /// Partes do popup antes da lista (um [`ComboboxStatus`]).
    pub fn before_list(mut self, element: impl IntoElement) -> Self {
        self.before_list.push(element.into_any_element());
        self
    }

    /// Partes do popup depois da lista (um [`ComboboxStatus`]).
    pub fn after_list(mut self, element: impl IntoElement) -> Self {
        self.after_list.push(element.into_any_element());
        self
    }

    /// Extensão: uma faixa fixa no fim do popup, com os botões à direita (o
    /// "Cancel" com [`ComboboxState::cancel`], o "Apply" com
    /// [`ComboboxState::close`]).
    pub fn footer(mut self, buttons: impl IntoIterator<Item = impl IntoElement>) -> Self {
        self.footer = Some(
            buttons
                .into_iter()
                .map(IntoElement::into_any_element)
                .collect(),
        );
        self
    }

    /// O conteúdo de cada item (padrão: o rótulo e o `detail`). Recebe o item,
    /// se está destacado e o tema.
    pub fn item_content(
        mut self,
        content: impl Fn(&ComboboxItem, bool, &Theme) -> AnyElement + 'static,
    ) -> Self {
        self.content = Rc::new(content);
        self
    }

    /// `onValueChange`: a escolha mudou. O estado já pode ser lido.
    pub fn on_value_change(
        mut self,
        handler: impl Fn(&[ComboboxItem], &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_value_change = Some(Rc::new(handler));
        self
    }

    /// `onOpenChange`: o popup abriu ou fechou.
    pub fn on_open_change(
        mut self,
        handler: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_open_change = Some(Rc::new(handler));
        self
    }

    /// O item destacado como descendente ativo (`aria-activedescendant`). O
    /// GPUI só o aceita dentro do elemento com o foco, e a lista é desenhada
    /// fora do campo: enquanto há destaque, este elemento sem desenho responde
    /// pelo campo, com o item dentro. Vem antes do campo, que continua sendo
    /// quem recebe o teclado.
    fn active_option(&self, window: &Window, cx: &App) -> Option<AnyElement> {
        if !window.is_a11y_active() {
            return None;
        }
        let state = self.state.read(cx);
        let ix = state.highlighted.filter(|_| state.open)?;
        let item = state.rows.get(ix)?;
        let input = state.input.read(cx);
        let focus = input.focus_handle(cx);
        if !focus.is_focused(window) {
            return None;
        }
        let placeholder = state.placeholder.clone();
        let selected = index_of(&state.selected, &item.value).is_some();
        let option = div()
            .id((self.id.clone(), format!("active-{ix}-{}", item.value)))
            .aria_active_descendant()
            .size_full();
        Some(
            div()
                .id((self.id.clone(), "active"))
                .absolute()
                .inset_0()
                // Uma parada de Tab só: a do campo.
                .track_focus(&focus.tab_stop(false))
                .role(Role::EditableComboBox)
                .aria_label(self.accessibility_label.clone().unwrap_or(placeholder))
                .aria_value(input.value())
                .aria_expanded(true)
                .child(option_access(option, item, selected))
                .into_any_element(),
        )
    }

    /// O que o campo diz ao leitor de tela; com `active`, quem responde é o
    /// [`Self::active_option`].
    fn input_access(&self, active: bool, cx: &App) -> InputAccess {
        InputAccess {
            role: (!active).then_some(Role::EditableComboBox),
            expanded: Some(self.state.read(cx).open),
        }
    }

    /// O `ComboboxInput`: o campo com o ícone, o gatilho e o limpar.
    fn field(&self, inside: bool, window: &mut Window, cx: &mut App) -> AnyElement {
        let theme = *cx.theme();
        let state = self.state.clone();
        let (input_state, button_down, invalid, has_value) = {
            let state = state.read(cx);
            (
                state.input.clone(),
                state.button_down.clone(),
                state.is_invalid() || self.invalid,
                !state.selected.is_empty(),
            )
        };
        // Dentro do popup, os exemplos usam `showTrigger={false}` e o ícone.
        let show_clear = !inside && self.show_clear && has_value;
        let show_trigger = !inside && self.show_trigger && !show_clear;
        let addon = self.start_addon.or(inside.then_some(IconName::Search));
        let size = if inside {
            InputSize::Default
        } else {
            self.size
        };
        let sm = size == InputSize::Sm;
        let active = self.active_option(window, cx);
        let mut input = Input::new(&input_state)
            .access(self.input_access(active.is_some(), cx))
            .size(size)
            .disabled(self.disabled)
            .invalid(invalid && !inside)
            .keep_opacity();
        if inside {
            // `rounded-md before:rounded-[calc(var(--radius-md)-1px)]`.
            input = input.radius(radius::MD).grow_ring();
        }
        if let Some(label) = self.accessibility_label.clone() {
            input = input.accessibility_label(label);
        }
        if addon.is_some() {
            input = input.padding_left(if sm { 27. } else { 31. });
        }
        if show_clear || show_trigger {
            input = input.padding_right(if sm { 26. } else { 28. });
        }
        let addon = addon.map(|icon| {
            div()
                .absolute()
                .top_0()
                .bottom_0()
                .left(px(if sm {
                    START_ADDON_LEFT.1
                } else {
                    START_ADDON_LEFT.0
                }))
                .flex()
                .items_center()
                .opacity(CONTROL_OPACITY)
                .child(
                    div()
                        .mx(px(-2.))
                        .child(Icon::new(icon).size(16.).color(theme.foreground)),
                )
        });
        let end = (show_clear || show_trigger).then(|| {
            let press = state.clone();
            let part = if show_clear { "clear" } else { "trigger" };
            EndButton {
                id: (self.id.clone(), part).into(),
                key: format!("{}/{part}", self.id),
                // `ComboboxTrigger`: abre e fecha no aperto (`mousedown`).
                on_press: show_trigger,
                icon: if show_clear {
                    IconName::X
                } else {
                    IconName::ChevronsUpDown
                },
                right: if sm { 0. } else { 2. }, // end-0.5 (`sm`: end-0)
                label: if show_clear { "Clear" } else { "Open" },
                on_click: (!self.disabled).then(|| {
                    Rc::new(move |window: &mut Window, cx: &mut App| {
                        press.update(cx, |state, cx| {
                            if show_clear {
                                state.clear(window, cx);
                            } else {
                                state.toggle(window, cx);
                            }
                        });
                    }) as ClickHandler
                }),
                fade: true,
                pressed: Some(button_down.clone()),
            }
        });
        let group = div()
            .id((self.id.clone(), "group"))
            .relative()
            .w_full()
            .text_color(theme.foreground)
            .when(self.disabled, |this| this.opacity(DISABLED_OPACITY))
            .when(!self.disabled && !inside, |this| {
                open_on_press(this, &state)
            });
        self.keys(group)
            .children(active)
            .child(input)
            .when(!inside, |this| {
                this.children(self.probes(&input_state, window, cx))
            })
            .when(inside, |this| {
                let key = format!("{}/search", self.id);
                this.children(crate::probe::here_interactive(
                    move || key,
                    "combobox-input",
                    crate::probe::square(),
                    None,
                ))
            })
            .children(addon)
            .children(end)
            .into_any_element()
    }

    /// O teclado do campo.
    fn keys(&self, this: Stateful<Div>) -> Stateful<Div> {
        // Cada ação para aqui se o Combobox a usou.
        macro_rules! key {
            ($this:expr, $action:ty, |$state:ident, $window:ident, $cx:ident| $body:expr) => {{
                let state = self.state.clone();
                $this.capture_action(move |_: &$action, window, cx| {
                    let used = state.update(cx, |$state, $cx| {
                        let $window = &mut *window;
                        $body
                    });
                    if used {
                        cx.stop_propagation();
                    }
                })
            }};
        }
        let this = key!(this, MoveDown, |s, window, cx| s.key_arrow(1, window, cx));
        let this = key!(this, MoveUp, |s, window, cx| s.key_arrow(-1, window, cx));
        // Com Ctrl ou Shift, o Enter não escolhe.
        let state = self.state.clone();
        let this = this.capture_action(move |enter: &Enter, window, cx| {
            if enter.secondary || enter.shift {
                return;
            }
            if state.update(cx, |state, cx| state.key_enter(window, cx)) {
                cx.stop_propagation();
            }
        });
        let this = key!(this, Escape, |s, window, cx| s.key_escape(window, cx));
        let this = key!(this, Backspace, |s, window, cx| s.key_backspace(window, cx));
        let this = key!(this, MoveLeft, |s, window, cx| s.key_left(window, cx));
        let this = key!(this, IndentInline, |s, window, cx| s
            .key_tab(false, window, cx));
        key!(this, OutdentInline, |s, window, cx| s
            .key_tab(true, window, cx))
    }

    /// As medidas para os roteiros: aberto, foco no campo, destaque (−1 sem),
    /// tamanho do texto e quantos escolhidos.
    fn probes(
        &self,
        input: &Entity<InputState>,
        window: &mut Window,
        cx: &mut App,
    ) -> Vec<AnyElement> {
        let state = self.state.read(cx);
        let input = input.read(cx);
        let flag = |on: bool| if on { 1. } else { 0. };
        [
            ("input", flag(state.open)),
            ("focus", flag(input.focus_handle(cx).is_focused(window))),
            ("highlight", state.highlighted.map_or(-1., |ix| ix as f32)),
            ("value", input.value().chars().count() as f32),
            ("selected", state.selected.len() as f32),
            ("invalid", flag(state.is_invalid())),
        ]
        .into_iter()
        .filter_map(|(part, value)| {
            let key = format!("{}/{part}", self.id);
            let square = crate::probe::square();
            if part == "input" {
                crate::probe::here_interactive(move || key, "combobox-input", square, Some(value))
                    .map(IntoElement::into_any_element)
            } else {
                crate::probe::here(move || key, "combobox-state", square, Some(value))
                    .map(IntoElement::into_any_element)
            }
        })
        .collect()
    }

    /// `ComboboxChips`: a caixa com as etiquetas e o campo.
    fn chips(&self, window: &mut Window, cx: &mut App) -> AnyElement {
        let theme = *cx.theme();
        let state = self.state.clone();
        state.update(cx, |state, cx| state.keep_chip_focus(window, cx));
        let (input_state, chip_focus, focused_chip, selected, placeholder, invalid) = {
            let state = state.read(cx);
            (
                state.input.clone(),
                state.chip_focus.clone(),
                state.chip,
                state.selected.clone(),
                state.placeholder.clone(),
                state.is_invalid() || self.invalid,
            )
        };
        let height = chips_metrics(self.size);
        let sm = self.size == InputSize::Sm;
        let focused = !self.disabled
            && (input_state.read(cx).focus_handle(cx).is_focused(window)
                || chip_focus.is_focused(window));
        let ring = focus_progress((self.id.clone(), "ring"), focused, window, cx);
        // `placeholder={value.length > 0 ? undefined : …}`.
        let shown = if selected.is_empty() {
            placeholder
        } else {
            SharedString::default()
        };
        if *input_state.read(cx).presentation().placeholder() != shown {
            input_state.update(cx, |input, cx| input.set_placeholder(shown, window, cx));
        }
        let addon = self.start_addon.map(|icon| {
            let edge = if sm { 6. } else { 8. }; // ps-2 (`sm`: ps-1.5)
            div()
                .flex()
                .flex_shrink_0()
                .items_center()
                .min_h(px(height))
                .pl(px(edge))
                .when(!selected.is_empty(), |this| this.pr(px(edge))) // pe-2 (`sm`: pe-1.5)
                .opacity(CONTROL_OPACITY)
                .child(
                    div()
                        .ml(px(-2.))
                        .mr(px(-6.))
                        .child(Icon::new(icon).size(16.).color(theme.foreground)),
                )
        });
        let chips: Vec<AnyElement> = selected
            .iter()
            .enumerate()
            .map(|(ix, item)| {
                let focus = (focused_chip == Some(ix)).then(|| chip_focus.clone());
                self.chip(ix, item, height, focus, &theme, cx)
            })
            .collect();
        let active = self.active_option(window, cx);
        let access = self.input_access(active.is_some(), cx);
        let field = self.chips_input(&input_state, height, !selected.is_empty(), access, cx);
        let chip_keys = state.clone();
        let boxed = frame(
            &theme,
            FrameState {
                focused,
                invalid,
                disabled: self.disabled,
                ring,
            },
            None,
        )
        // `dark:not-has-disabled:bg-input/32`: desabilitado, `bg-background`.
        .when(self.disabled, |this| this.bg(theme.background))
        .id((self.id.clone(), "chips"))
        .flex_wrap()
        .gap(px(4.))
        .p(px(3.)) // p-[calc(--spacing(1)-1px)]
        .when(!self.disabled, |this| {
            open_on_press(this.cursor_text(), &state)
        })
        .on_key_down(move |event, window, cx| {
            if chip_keys.update(cx, |state, cx| state.chip_key(event, window, cx)) {
                cx.stop_propagation();
            }
        });
        self.keys(boxed)
            .children(active)
            .children(addon)
            .children(chips)
            .child(field)
            .children(self.probes(&input_state, window, cx))
            .into_any_element()
    }

    /// `ComboboxChip` com o `ComboboxChipRemove`.
    fn chip(
        &self,
        ix: usize,
        item: &ComboboxItem,
        height: f32,
        focus: Option<FocusHandle>,
        theme: &Theme,
        cx: &mut App,
    ) -> AnyElement {
        let remove = self.state.clone();
        let button_down = self.state.read(cx).button_down.clone();
        let glyph = Icon::new(IconName::X)
            .size(14.)
            .color(theme.accent_foreground);
        let key = format!("{}/chip-{ix}", self.id);
        let remove_key = format!("{}/chip-remove-{ix}", self.id);
        div()
            .id((self.id.clone(), format!("chip-{ix}")))
            .when_some(focus, |this, focus| this.track_focus(&focus))
            .aria_label(item.label.clone())
            .relative()
            .flex()
            .items_center()
            .min_h(px(height))
            // gpui: rounded-[calc(var(--radius-md)-1px)]
            .rounded(px(radius::MD - 1.))
            .bg(theme.accent)
            .pl(px(8.))
            .font_weight(FontWeight::MEDIUM)
            .text_size(px(12.))
            .line_height(px(16.))
            .text_color(theme.accent_foreground)
            .child(item.label.clone())
            .child(
                crate::kit::base::Button::new((self.id.clone(), format!("chip-remove-{ix}")))
                    .disabled(self.disabled)
                    .tab_stop(false)
                    .focusable(false)
                    .accessibility_label(format!("Remove {}", item.label))
                    .relative()
                    .flex_shrink_0()
                    .h(px(height))
                    .px(px(6.))
                    .opacity(CONTROL_OPACITY)
                    .child(glyph)
                    .when(!self.disabled, |this| {
                        this.cursor_pointer()
                            .hover(|this| this.opacity(1.))
                            .on_mouse_down(MouseButton::Left, move |_, window, _| {
                                window.prevent_default();
                                button_down.set(true);
                            })
                            .on_click(move |_, window, cx| {
                                remove.update(cx, |state, cx| {
                                    state.remove_chip(ix, window, cx);
                                    state.focus_input(window, cx);
                                });
                            })
                    })
                    .children(crate::probe::here_interactive(
                        move || remove_key,
                        "combobox-button",
                        crate::probe::square(),
                        None,
                    )),
            )
            .children(crate::probe::here(
                move || key,
                "combobox-chip",
                crate::probe::square(),
                Some(ix as f32),
            ))
            .into_any_element()
    }

    /// `ComboboxChipsInput`: só o texto, sem moldura.
    fn chips_input(
        &self,
        input: &Entity<InputState>,
        height: f32,
        after_chip: bool,
        access: InputAccess,
        cx: &mut App,
    ) -> AnyElement {
        crate::input::sync_state(
            input,
            self.disabled,
            self.accessibility_label.clone(),
            access,
            false,
            cx,
        );
        // Sem `placeholder:` nas classes, vale o do preflight do Tailwind: a cor
        // do texto a 50%.
        let mut style = crate::input::editor_style(cx.theme());
        style.muted_foreground = with_alpha(style.foreground, 0.5);
        input.update(cx, |input, _| input.set_editor_style(style));
        let focus = input.read(cx).focus_handle(cx);
        let padding = match (after_chip, self.size) {
            (true, _) => 2.,
            (false, InputSize::Sm) => 6.,
            (false, _) => 8.,
        };
        crate::field::blur_on_outside_click(div(), focus)
            .flex_1()
            .min_w(px(48.))
            .pl(px(padding))
            .text_size(px(14.))
            // gpui: o Chrome centra o texto no `min-h-6` do campo; aqui é a altura da linha.
            .line_height(px(height))
            .text_color(cx.theme().foreground)
            .child(div().h(px(height)).child(input.clone()))
            .into_any_element()
    }

    /// As linhas da lista.
    fn list(
        &self,
        rows: &[ComboboxItem],
        keys: Vec<RowKey>,
        blocks: Vec<Block>,
        max_height: f32,
        inside: bool,
        cx: &mut App,
    ) -> Option<AnyElement> {
        if blocks.is_empty() {
            return None;
        }
        let theme = *cx.theme();
        let state = self.state.read(cx);
        let (highlighted, scroll) = (state.highlighted, state.scroll.clone());
        let selected = state.selected_values();
        let children: Vec<AnyElement> = blocks
            .into_iter()
            .map(|block| match block {
                Block::Label { text, after_group } => group_label(text, &theme)
                    .when(after_group, |this| this.mt(px(6.)))
                    .into_any_element(),
                Block::Separator => div()
                    .px(px(8.))
                    .py(px(4.))
                    .child(Separator::horizontal())
                    .into_any_element(),
                Block::Item(ix) => {
                    let is_selected = selected.contains(&rows[ix].value);
                    let is_highlighted = highlighted == Some(ix);
                    self.item(
                        ix,
                        &keys[ix],
                        &rows[ix],
                        is_highlighted,
                        is_selected,
                        &theme,
                    )
                }
            })
            .collect();
        let corner = |touches: bool| px(if touches { radius::LG - 1. } else { 0. });
        let top = !inside && self.before_list.is_empty();
        let bottom = self.after_list.is_empty() && self.footer.is_none();
        let leave = self.state.clone();
        Some(
            div()
                .id((self.id.clone(), "list"))
                .role(Role::ListBox)
                .flex()
                .flex_col()
                .min_h_0()
                .on_hover(move |hovered, window, cx| {
                    // Uma tecla com o ponteiro parado aqui não é ele saindo.
                    if !*hovered && !window.last_input_was_keyboard() {
                        leave.update(cx, |state, cx| state.leave(cx));
                    }
                })
                .child(crate::folder_tabs::Clip(
                    ScrollArea::new((self.id.clone(), "scroll"))
                        // A área cede o espaço das outras partes do popup.
                        .flex()
                        .flex_col()
                        // O desbotado segue os cantos de dentro do popup onde
                        // a lista encosta.
                        .rounded_t(corner(top))
                        .rounded_b(corner(bottom))
                        .track_scroll(&scroll)
                        .list(true)
                        .scrollbar_gutter(true)
                        .scroll_fade(true)
                        .content_padding(4.)
                        .max_height(max_height)
                        .surface(theme.popover)
                        .children(children)
                        .into_any_element(),
                ))
                .into_any_element(),
        )
    }

    /// `ComboboxItem`.
    fn item(
        &self,
        ix: usize,
        row_key: &RowKey,
        item: &ComboboxItem,
        highlighted: bool,
        selected: bool,
        theme: &Theme,
    ) -> AnyElement {
        let color = if highlighted {
            theme.accent_foreground
        } else {
            theme.foreground
        };
        let row = item_row(
            // Pelo valor: se a lista muda durante o clique, ele não passa para
            // o item que tomou o lugar.
            (self.id.clone(), format!("item-{}-{}", row_key.1, row_key.0)).into(),
            highlighted,
            item.disabled,
            4.,
            theme,
        )
        .gap(px(8.))
        .pr(px(16.))
        .child(div().flex_shrink_0().size(px(16.)).when(selected, |this| {
            this.child(Icon::new(IconName::CheckMark).size(16.).color(color))
        }))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .child((self.content)(item, highlighted, theme)),
        )
        .when(!item.disabled, |this| {
            let (hover, down, up, click) = (
                self.state.clone(),
                self.state.clone(),
                self.state.clone(),
                self.state.clone(),
            );
            let (pressed_key, released_key) = (row_key.clone(), row_key.clone());
            this.on_mouse_move(move |_, _, cx| {
                hover.update(cx, |state, cx| state.point_at(ix, cx));
            })
            // O campo continua com o foco.
            .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                window.prevent_default();
                let key = pressed_key.clone();
                down.update(cx, |state, _| {
                    state.item_down = Some(ItemPress {
                        key,
                        ix,
                        moved: false,
                    })
                });
            })
            // Apertar o gatilho ou outro item, arrastar e soltar neste o
            // escolhe; o aperto que começou aqui é do clique.
            .on_mouse_up(MouseButton::Left, move |_, window, cx| {
                up.update(cx, |state, cx| {
                    let press = state.item_down.take();
                    let ours = press.is_some_and(|press| press.moved || press.key == released_key);
                    if !ours && state.highlighted == Some(ix) {
                        state.select(ix, window, cx);
                    }
                });
            })
            .on_click(move |_, window, cx| {
                click.update(cx, |state, cx| state.select(ix, window, cx));
            })
        });
        let row = option_access(row, item, selected);
        let key = format!("{}/combobox-item-{ix}", self.id);
        let value = Some(if selected { 1. } else { 0. });
        let square = crate::probe::square();
        let probe = if item.disabled {
            crate::probe::here(move || key, "combobox-item", square, value)
                .map(IntoElement::into_any_element)
        } else {
            crate::probe::here_interactive(move || key, "combobox-item", square, value)
                .map(IntoElement::into_any_element)
        };
        match probe {
            Some(probe) => div()
                .relative()
                .w_full()
                .child(row)
                .child(probe)
                .into_any_element(),
            None => row.into_any_element(),
        }
    }

    /// O botão de fora, com a busca no popup.
    fn trigger_element(
        &self,
        trigger: ComboboxTrigger,
        items: impl Fn() -> Vec<ComboboxItem> + 'static,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let state = self.state.clone();
        let (open, focus, label, input) = {
            let state = state.read(cx);
            (
                state.open,
                state.trigger_focus.clone(),
                state.label(),
                state.input.clone(),
            )
        };
        let keyboard = state.clone();
        // O mouse age no aperto, no invólucro; o teclado, no botão.
        let on_click = move |event: &crate::kit::ClickEvent, window: &mut Window, cx: &mut App| {
            if event.is_keyboard() {
                keyboard.update(cx, |state, cx| state.toggle(window, cx));
            }
        };
        let disabled = self.disabled
            || match &trigger {
                ComboboxTrigger::Button(button) => button.is_disabled(),
                ComboboxTrigger::Select(button) => button.is_disabled(),
            };
        let toggle = state.clone();
        let access = TriggerAccess {
            open,
            label: self.accessibility_label.clone(),
            value: label.clone(),
            toggle: Rc::new(move |window, cx| {
                toggle.update(cx, |state, cx| state.toggle(window, cx));
            }),
        };
        let button = match trigger {
            ComboboxTrigger::Button(button) => button
                .disabled(disabled)
                .combobox(access)
                .on_click(on_click)
                .into_any_element(),
            ComboboxTrigger::Select(button) => {
                let button = match label {
                    Some(label) => button.value(label),
                    None => *button,
                };
                button
                    .disabled(disabled)
                    .combobox(access)
                    .on_click(on_click)
                    .into_any_element()
            }
        };
        let (press, release, type_key, arrow) =
            (state.clone(), state.clone(), state.clone(), state.clone());
        div()
            .id((self.id.clone(), "trigger-box"))
            .track_focus(&focus)
            .relative()
            .flex()
            .flex_col()
            .when(self.full_width, |this| this.w_full())
            .when(!disabled, |this| {
                this.capture_key_down(move |event, window, cx| {
                    let used = type_key
                        .update(cx, |state, cx| state.trigger_key(event, &items, window, cx));
                    if used {
                        cx.stop_propagation();
                    }
                })
                .on_key_down(move |event, window, cx| {
                    if matches!(event.keystroke.key.as_str(), "down" | "up")
                        && !event.keystroke.modifiers.modified()
                    {
                        cx.stop_propagation();
                        arrow.update(cx, |state, cx| state.open(window, cx));
                    }
                })
                .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                    press.update(cx, |state, cx| {
                        state.toggle(window, cx);
                        state.trigger_down = state.open;
                    });
                })
                // `cancelOpen`: soltar longe do gatilho e do popup desiste.
                .capture_any_mouse_up({
                    let release = release.clone();
                    move |_, _, cx| release.update(cx, |state, _| state.trigger_down = false)
                })
                .on_mouse_up_out(MouseButton::Left, move |event, window, cx| {
                    release.update(cx, |state, cx| {
                        let inside = state
                            .popup
                            .get()
                            .is_some_and(|popup| popup.contains(&event.position));
                        if std::mem::take(&mut state.trigger_down) && !inside {
                            state.close(window, cx);
                        }
                    });
                })
            })
            .child(PressedScope {
                pressed: open,
                child: button,
            })
            .children(self.probes(&input, window, cx))
            .into_any_element()
    }
}

/// Um item para o leitor de tela: nome, se está escolhido e se está
/// desabilitado (`role="option"`).
fn option_access(row: Stateful<Div>, item: &ComboboxItem, selected: bool) -> impl Element + use<> {
    row.role(Role::ListBoxOption)
        .aria_label(item.label.clone())
        .aria_selected(selected)
        .a11y_disabled(item.disabled)
}

/// Apertar o campo (fora dos botões dele) põe o foco no texto e abre
/// (`handleInputPress` e `openOnInputClick`).
fn open_on_press(this: Stateful<Div>, state: &Entity<ComboboxState>) -> Stateful<Div> {
    let state = state.clone();
    this.on_mouse_down(MouseButton::Left, move |_, window, cx| {
        state.update(cx, |state, cx| {
            if state.button_down.take() {
                return;
            }
            window.prevent_default();
            state.focus_input(window, cx);
            state.open(window, cx);
        });
    })
}

/// Mede o elemento em volta para o próximo quadro.
fn measure(cell: Rc<Cell<Option<Bounds<Pixels>>>>) -> impl IntoElement {
    canvas(move |bounds, _, _| cell.set(Some(bounds)), |_, _, _, _| {})
        .absolute()
        .top_0()
        .left_0()
        .size_full()
}

impl RenderOnce for Combobox {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        crate::style::watch(&self.state, window, cx);
        let theme = *cx.theme();
        let state = self.state.clone();
        let inside = self.trigger.is_some();
        let config = Config {
            known: true,
            multiple: self.multiple,
            inside,
            disabled: self.disabled,
            required: self.required,
            auto_highlight: self.auto_highlight,
            keep_highlight: self.keep_highlight,
            footer: self.footer.is_some(),
        };
        let handlers = Handlers {
            value: self.on_value_change.take(),
            open: self.on_open_change.take(),
        };
        state.update(cx, |state, cx| {
            state.config = config;
            state.on_value_change = handlers.value.as_ref().map(Rc::downgrade);
            state.on_open_change = handlers.open.as_ref().map(Rc::downgrade);
            if !config.multiple {
                state.selected.truncate(1);
            }
            if config.disabled && state.open {
                // Fecha como nos outros casos: o texto volta e quem ouve sabe.
                cx.defer_in(window, |state, window, cx| state.close(window, cx));
            }
            // Aberto, só o campo de uma escolha mostra o texto dela.
            if state.stale_text && (!state.open || !(config.multiple || config.inside)) {
                state.sync_text(window, cx);
            }
        });
        window
            .use_keyed_state((self.id.clone(), "handlers"), cx, |_, _| {
                Handlers::default()
            })
            .update(cx, |kept, _| *kept = handlers);
        // Fechada, a lista não é desenhada: nada a filtrar.
        let open = state.read(cx).open && !config.disabled;
        let query = state.read(cx).query(cx);
        let (rows, blocks) = if open {
            filter_entries(&self.entries, &query, self.filter, self.limit)
        } else {
            (Vec::new(), Vec::new())
        };
        let row_children: Vec<usize> = blocks
            .iter()
            .enumerate()
            .filter_map(|(child, block)| matches!(block, Block::Item(_)).then_some(child))
            .collect();
        let keys = row_keys(&rows);
        let (anchor, popup_bounds, popup_focus) = state.update(cx, |state, _| {
            state.rows = rows.clone();
            state.row_children = row_children;
            if let Some(press) = &mut state.item_down
                && keys.get(press.ix) != Some(&press.key)
            {
                press.moved = true;
            }
            state.settle();
            (
                state.anchor.clone(),
                state.popup.clone(),
                state.popup_focus.clone(),
            )
        });

        let field = match self.trigger.take() {
            Some(trigger) => {
                // Só a busca por digitação os lê, e só quando há uma tecla.
                let entries = std::mem::replace(&mut self.entries, Entries::Items(Vec::new()));
                let entries = (!open && !self.multiple).then_some(entries);
                let limit = self.limit;
                let items = move || {
                    entries.as_ref().map_or_else(Vec::new, |entries| {
                        filter_entries(entries, "", AutocompleteFilter::None, limit).0
                    })
                };
                self.trigger_element(trigger, items, window, cx)
            }
            None if self.multiple => self.chips(window, cx),
            None => self.field(false, window, cx),
        };
        let full_width = !inside || self.full_width;
        let field = div()
            .relative()
            .when(full_width, |this| this.w_full())
            .child(field)
            .child(measure(anchor.clone()));
        let border = if inside || self.multiple { 0. } else { 1. };
        let mut root = SidePopup::new((self.id.clone(), "anchor"), field)
            .side(Side::Bottom)
            .align(Align::Start)
            // A âncora do campo é o `<input>`, dentro da borda de 1 px.
            .align_offset(border)
            .side_offset(SIDE_OFFSET - border);
        if full_width {
            root = root.full_width();
        }
        if !open {
            return root.into_any_element();
        }

        let viewport = window.viewport_size();
        // `--available-height`: o maior dos dois lados (o popup vira para ele
        // quando não cabe embaixo).
        let available = anchor.get().map_or(POPUP_MAX_HEIGHT, |anchor| {
            let below = f32::from(viewport.height - anchor.bottom());
            let above = f32::from(anchor.top());
            below.max(above) - SIDE_OFFSET - COLLISION_PADDING
        });
        let max_height = POPUP_MAX_HEIGHT.min(available - 2.).max(0.);
        let search = inside.then(|| {
            // `border-b p-2` em volta da busca (a borda é do `<div>` do original).
            div()
                .flex_shrink_0()
                .min_w(px(FIT_CONTENT_WIDTH + 60.)) // gpui: o `<input>` do Chrome tem largura própria, mais 31 + 11 dos lados, a borda e o `p-2`
                .p(px(8.))
                .border_b_1()
                .border_color(theme.border)
                .child(self.field(true, window, cx))
        });
        let list = self.list(&rows, keys, blocks, max_height, inside, cx);
        let empty = list
            .is_none()
            .then_some(self.empty.clone())
            .flatten()
            .map(AutocompleteEmpty::new);
        // Extensão: o rodapé, com a linha do outro lado (`border-t p-2`).
        let footer = self.footer.take().map(|buttons| {
            div()
                .flex()
                .flex_shrink_0()
                .justify_end()
                .gap(px(8.))
                .p(px(8.))
                .border_t_1()
                .border_color(theme.border)
                .children(buttons)
        });
        let (cancel, outside) = (state.clone(), state.clone());
        let popup = popup_surface(&theme, radius::LG, shadow_lg(0.05))
            .id((self.id.clone(), "popup"))
            .flex_col()
            .tab_group()
            .track_focus(&popup_focus)
            // O Escape de um botão do rodapé fecha; Enter e Espaço são dele.
            .key_context("PopoverContent")
            .on_action(move |_: &Cancel, window, cx| {
                cancel.update(cx, |state, cx| state.close(window, cx));
            })
            .when_some(anchor.get(), |this, anchor| {
                // gpui: `min-w-(--anchor-width)`, a largura medida do `<input>`.
                this.min_w(anchor.size.width - px(2. * border))
            })
            // gpui: `max-w-(--available-width)`, a janela menos o `collisionPadding`.
            .max_w(viewport.width - px(2. * COLLISION_PADDING))
            // gpui: `max-h-[min(var(--available-height),23rem)]` do popup de dentro, mais a borda do `span`.
            .max_h(px(max_height + 2.))
            .on_mouse_down(MouseButton::Left, |_, window, _| window.prevent_default())
            .on_mouse_down_out(move |event, window, cx| {
                let on_anchor = anchor
                    .get()
                    .is_some_and(|anchor| anchor.contains(&event.position));
                if !on_anchor {
                    outside.update(cx, |state, cx| state.close(window, cx));
                }
            })
            .child(measure(popup_bounds))
            .children({
                let key = format!("{}/popup", self.id);
                crate::probe::here(move || key, "combobox-popup", crate::probe::square(), None)
            })
            .children(search)
            .children(std::mem::take(&mut self.before_list))
            .children(empty)
            .children(list)
            .children(std::mem::take(&mut self.after_list))
            .children(footer);
        root.content(popup).into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kit::accesskit;

    #[test]
    fn a_disabled_item_says_so() {
        for disabled in [false, true] {
            let item = ComboboxItem::new("a", "A").disabled(disabled);
            let row = option_access(div().id("row"), &item, true);
            let mut node = accesskit::Node::new(row.a11y_role().expect("sem papel"));
            row.write_a11y_info(&mut node);
            assert_eq!(node.is_disabled(), disabled);
            assert_eq!(node.label(), Some("A"));
            assert_eq!(node.is_selected(), Some(true));
        }
    }
}
