//! Autocomplete — `apps/ui/registry/default/ui/autocomplete.tsx` do coss ui,
//! com o comportamento do `Autocomplete` do Base UI 1.9 (`AutocompleteRoot`
//! sobre o `AriaCombobox`, `ComboboxInput`, `ComboboxClear` e
//! `ComboboxTrigger`).
//!
//! | Parte do coss | Peça portada usada |
//! |---|---|
//! | `AutocompleteInput` (`render={<Input nativeInput size>}`) | [`crate::Input`] (moldura, tamanhos, foco) |
//! | `AutocompletePopup` (`rounded-lg border bg-popover shadow-lg/5`, reflexo) | `style::popup_surface` + `popup::SidePopup` (`side="bottom" align="start" sideOffset={4}`) |
//! | `AutocompleteList` (`ScrollArea overscrollContain scrollbarGutter scrollFade`) | [`crate::ScrollArea`] |
//! | `AutocompleteSeparator` (`mx-2 my-1 h-px bg-border`) | [`crate::Separator`] |
//! | ícones (`SearchIcon`, `XIcon`, `ChevronsUpDownIcon`) | [`crate::Icon`] |
//! | filtro (`useFilter`: `Intl.Collator`, `sensitivity: "base"`) | `composer::filter` (sem caixa e sem acentos) |
//!
//! Classes por parte (as que o código não traz escritas):
//!
//! | Classe | Aqui |
//! |---|---|
//! | grupo do campo `relative not-has-[>*.w-full]:w-fit w-full text-foreground has-disabled:opacity-64` | invólucro `relative w_full`, opacidade 0,64 desabilitado (por cima da do próprio Input, como no navegador) |
//! | `startAddon`: `pointer-events-none absolute inset-y-0 start-px z-10 flex items-center ps-[calc(--spacing(3)-1px)] opacity-80 has-[+[data-size=sm]]:ps-[calc(--spacing(2.5)-1px)] sm:[&_svg:not([class*='size-'])]:size-4 [&_svg]:-mx-0.5` | [`START_ADDON_LEFT`], ícone de 16 px com `-mx-0.5` |
//! | `*:data-[slot=autocomplete-input]:ps-[calc(--spacing(8)-1px)]` (`sm`: `--spacing(7)-1px`) | [`Input::padding_left`] 31 (27) |
//! | `has-[+[data-slot=autocomplete-trigger],+[data-slot=autocomplete-clear]]:*:data-[slot=autocomplete-input]:pe-7` (`sm`: `pe-6.5`) | [`Input::padding_right`] 28 (26) com gatilho ou limpar à vista |
//! | gatilho e limpar `absolute top-1/2 inline-flex size-8 -translate-y-1/2 items-center justify-center rounded-md border border-transparent opacity-80 hover:opacity-100 sm:size-7 sm:[&_svg]:size-4` `end-0.5` (`sm`: `end-0`) | [`EndButton`] |
//! | `has-[+[data-slot=autocomplete-clear]]:hidden` (gatilho) | o gatilho some com o limpar à vista |
//! | `transition-colors` (gatilho e limpar; o `tailwind-merge` troca o `transition-[…,opacity]` do `AutocompleteClear`) | a opacidade do hover muda sem transição |
//! | popup `min-w-(--anchor-width) max-w-(--available-width) max-h-[min(var(--available-height),23rem)] flex-col text-foreground` | largura mínima do campo medido, [`POPUP_MAX_HEIGHT`] |
//! | `transition-[scale,opacity]` (popup, sem `data-starting-style`) | nada anima: o original não muda escala nem opacidade ao abrir |
//! | item `flex min-h-8 cursor-default items-center rounded-sm px-2 py-1 text-base data-highlighted:bg-accent data-highlighted:text-accent-foreground data-disabled:opacity-64 sm:min-h-7 sm:text-sm` | [`item_row`] |
//! | grupo `[[role=group]+&]:mt-1.5` | rótulo de um grupo logo depois de outro grupo (sem separador) com 6 px em cima |
//! | rótulo `px-2 py-1.5 font-medium text-muted-foreground text-xs` | [`group_label`] |
//! | separador `last:hidden` | o separador no fim da lista não aparece |
//! | vazio `not-empty:p-2 text-center text-base text-muted-foreground sm:text-sm` | [`AutocompleteEmpty`] |
//! | status `px-3 py-2 font-medium text-muted-foreground text-xs empty:m-0 empty:p-0` | [`AutocompleteStatus`] |
//! | lista `not-empty:scroll-py-1 not-empty:p-1 in-data-has-overflow-y:pe-3` | `content_padding(4.)` com `scrollbar_gutter` |
//! | `startAddon` `start-px` | `left` de [`START_ADDON_LEFT`] conta o 1 px |
//! | `data-[size=sm]:*:data-[slot=autocomplete-input]:ps-[calc(--spacing(7.5)-1px)]` e `*:data-[slot=autocomplete-input]:ps-[calc(--spacing(8.5)-1px)]` (telas estreitas) | valem os `sm:` do desktop: `sm:data-[size=sm]:*:data-[slot=autocomplete-input]:ps-[calc(--spacing(7)-1px)]` = 27 e 31 |
//! | `has-[+[data-slot=autocomplete-trigger],+[data-slot=autocomplete-clear]]:*:data-[slot=autocomplete-input]:pe-6.5` (`sm`) | `padding_right(26.)` |
//! | gatilho e limpar `shrink-0 border-transparent sm:size-7 [&_svg]:pointer-events-none [&_svg]:shrink-0` e `end-0.5` | caixa de [`END_BUTTON`] com borda transparente; o ícone não recebe clique |
//! | `transition-[color,background-color,box-shadow,opacity]` (`AutocompleteClear`) | trocada pelo `transition-colors` do `AutocompleteInput` (`tailwind-merge`) |
//! | posicionador `z-50` e `select-none`; popup `max-h-full origin-(--transform-origin) flex-1` | o `SidePopup` desenha por cima (`deferred`); sem escala, a origem não importa |
//! | reflexo `before:pointer-events-none before:absolute before:inset-0 before:rounded-[calc(var(--radius-lg)-1px)] before:shadow-[0_1px_--theme(--color-black/4%)] dark:before:shadow-[0_-1px_--theme(--color-white/6%)]` | `popup_surface` (`edge_highlight`) |
//! | item `py-1` e `data-disabled:pointer-events-none` | `padding_y` 4; item desabilitado sem gestos |
//!
//! O valor é o texto do campo, num [`AutocompleteState`] (uma entidade): leia
//! [`AutocompleteState::value`]; [`Autocomplete::on_value_change`] avisa cada
//! mudança.
//!
//! ```ignore
//! let fruits = window.use_keyed_state("fruits", cx, |window, cx| {
//!     AutocompleteState::new(window, cx, |input| input.placeholder("Search items…"))
//! });
//! Autocomplete::new("fruits", &fruits)
//!     .items(ITEMS.iter().map(|(value, label)| AutocompleteItem::new(*value, *label)))
//!     .empty("No items found.")
//! ```

use std::cell::Cell;
use std::rc::Rc;

use crate::composer::filter;
use crate::icon::{Icon, IconName};
use crate::input::{Input, InputSize};
use crate::kit::base::input::{
    Enter, Escape, IndentInline, InputEvent, InputState, MoveDown, MoveUp,
};
use crate::kit::{
    AnyElement, App, AppContext as _, Context, ElementId, Entity, Focusable as _, FontWeight,
    InteractiveElement, IntoElement, MouseButton, ParentElement, RenderOnce, ScrollHandle,
    SharedString, StatefulInteractiveElement as _, Styled, Subscription, Window, canvas, div,
    prelude::FluentBuilder as _, px,
};
use crate::popup::{Align, Side, SidePopup};
use crate::scroll_area::ScrollArea;
use crate::separator::Separator;
use crate::style::{popup_surface, shadow_lg};
use crate::theme::{ActiveTheme, Theme, radius};

/// `max-h-[min(var(--available-height),23rem)]` do popup (sem a borda).
pub const POPUP_MAX_HEIGHT: f32 = 368.;
/// `sideOffset={4}` do `AutocompletePopup`.
pub(crate) const SIDE_OFFSET: f32 = 4.;
/// `start-px` + `ps-[calc(--spacing(3)-1px)]` (`sm`: `--spacing(2.5)-1px`).
pub(crate) const START_ADDON_LEFT: (f32, f32) = (1. + 11., 1. + 9.); // start-px
/// `opacity-80` do complemento e dos botões.
pub(crate) const CONTROL_OPACITY: f32 = 0.8;
/// `sm:size-7` dos botões do fim.
const END_BUTTON: f32 = 28.;

/// `mode` do `Autocomplete` do Base UI.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AutocompleteMode {
    /// `"list"`: filtra a lista pelo texto.
    #[default]
    List,
    /// `"both"`: filtra e completa no campo o item destacado pelo teclado.
    Both,
}

/// `autoHighlight` do Base UI.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AutoHighlight {
    /// `false`: nada destacado até as setas.
    #[default]
    Off,
    /// `true`: o primeiro resultado fica destacado enquanto se digita.
    InputChange,
    /// `"always"`: o primeiro item fica destacado sempre que a lista mostra
    /// algum (o `Command`).
    Always,
}

/// `filter` do `Autocomplete`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AutocompleteFilter {
    /// `contains` do `useFilter` (padrão).
    #[default]
    Contains,
    /// `filter={null}`: a lista vem filtrada de fora.
    None,
}

/// Um item da lista (`value` com o `label` que o campo recebe ao escolher).
#[derive(Clone, Debug)]
pub struct AutocompleteItem {
    pub value: SharedString,
    pub label: SharedString,
    /// Texto extra que o conteúdo do item pode mostrar (o ano de um filme,
    /// o atalho de um comando); o filtro não o lê.
    pub detail: Option<SharedString>,
    pub disabled: bool,
}

impl AutocompleteItem {
    pub fn new(value: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            value: value.into(),
            label: label.into(),
            detail: None,
            disabled: false,
        }
    }

    pub fn detail(mut self, detail: impl Into<SharedString>) -> Self {
        self.detail = Some(detail.into());
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

/// `AutocompleteGroup` com o `AutocompleteGroupLabel` e a `AutocompleteCollection`.
#[derive(Clone, Debug)]
pub struct AutocompleteGroup {
    label: SharedString,
    items: Vec<AutocompleteItem>,
    separator: bool,
}

impl AutocompleteGroup {
    pub fn new(
        label: impl Into<SharedString>,
        items: impl IntoIterator<Item = AutocompleteItem>,
    ) -> Self {
        Self {
            label: label.into(),
            items: items.into_iter().collect(),
            separator: false,
        }
    }

    /// Um `AutocompleteSeparator` depois do grupo (o do fim da lista some,
    /// `last:hidden`).
    pub fn separator(mut self, separator: bool) -> Self {
        self.separator = separator;
        self
    }
}

type SelectHandler = Rc<dyn Fn(&AutocompleteItem, &mut Window, &mut App)>;
type ValueHandler = Rc<dyn Fn(&SharedString, &mut Window, &mut App)>;
pub(crate) type ClickHandler = Rc<dyn Fn(&mut Window, &mut App)>;
type ContentBuilder = Rc<dyn Fn(&AutocompleteItem, bool, &Theme) -> AnyElement>;

/// O que o estado precisa saber do último quadro para o teclado.
#[derive(Clone, Copy, Default)]
struct Config {
    mode: AutocompleteMode,
    auto_highlight: AutoHighlight,
    keep_highlight: bool,
    /// Lista no lugar, sempre aberta (o `Command`): sem popup.
    inline: bool,
    disabled: bool,
}

/// O estado do Autocomplete: o campo, se o popup está aberto e o item
/// destacado.
pub struct AutocompleteState {
    input: Entity<InputState>,
    open: bool,
    highlighted: Option<usize>,
    /// O texto digitado (o filtro); no modo `both`, o campo pode estar
    /// mostrando o item destacado no lugar dele.
    query: SharedString,
    /// Os itens que a lista mostra, na ordem (o último quadro).
    rows: Vec<AutocompleteItem>,
    /// A posição de cada item entre os filhos da lista (rótulos e
    /// separadores contam), para rolar até ele.
    row_children: Vec<usize>,
    config: Config,
    scroll: ScrollHandle,
    /// Largura do campo (`--anchor-width`), medida no quadro anterior.
    width: Rc<Cell<Option<f32>>>,
    on_select: Option<SelectHandler>,
    on_value_change: Option<ValueHandler>,
    _subscription: Subscription,
}

impl AutocompleteState {
    /// `configure` recebe o estado do campo (o placeholder sai dali).
    pub fn new(
        window: &mut Window,
        cx: &mut Context<Self>,
        configure: impl FnOnce(InputState) -> InputState,
    ) -> Self {
        let input = cx.new(|cx| configure(InputState::new(window, cx)));
        let subscription =
            cx.subscribe_in(&input, window, |this, _, event, window, cx| match event {
                InputEvent::Change => this.typed(window, cx),
                InputEvent::Blur => this.blurred(cx),
                _ => {}
            });
        Self {
            input,
            open: false,
            highlighted: None,
            query: SharedString::default(),
            rows: Vec::new(),
            row_children: Vec::new(),
            config: Config::default(),
            scroll: ScrollHandle::new(),
            width: Rc::new(Cell::new(None)),
            on_select: None,
            on_value_change: None,
            _subscription: subscription,
        }
    }

    /// O estado do texto do campo.
    pub fn input(&self) -> &Entity<InputState> {
        &self.input
    }

    /// O texto do campo (`value` do `Autocomplete`).
    pub fn value(&self, cx: &App) -> SharedString {
        self.input.read(cx).value()
    }

    /// O texto digitado, sem a parte completada do modo `both`.
    pub fn query(&self) -> &SharedString {
        &self.query
    }

    /// Troca o texto do campo (e o filtro), como um `value` controlado.
    pub fn set_value(
        &mut self,
        value: impl Into<SharedString>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let value = value.into();
        self.query = value.clone();
        self.input
            .update(cx, |input, cx| input.set_value(value, window, cx));
        cx.notify();
    }

    pub fn is_open(&self) -> bool {
        self.open
    }

    /// O item destacado, se houver.
    pub fn highlighted(&self) -> Option<&AutocompleteItem> {
        self.highlighted.and_then(|ix| self.rows.get(ix))
    }

    /// Põe o foco no campo.
    pub fn focus(&self, window: &mut Window, cx: &mut App) {
        self.input.update(cx, |input, cx| input.focus(window, cx));
    }

    fn set_open(&mut self, open: bool, cx: &mut Context<Self>) {
        if self.open != open {
            self.open = open;
            cx.notify();
        }
    }

    /// `ComboboxInput.onChange`: digitar abre (com texto) ou fecha (vazio) e
    /// tira o destaque, salvo com `autoHighlight`.
    fn typed(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let value = self.input.read(cx).value();
        self.query = value.clone();
        let trimmed = value.trim().is_empty();
        if !self.config.inline && !self.config.disabled {
            self.open = !trimmed;
        }
        self.highlighted = match self.config.auto_highlight {
            AutoHighlight::Off => None,
            AutoHighlight::InputChange if trimmed => None,
            _ => Some(0),
        };
        if let Some(handler) = self.on_value_change.clone() {
            handler(&value, window, cx);
        }
        cx.notify();
    }

    /// Foco fora do campo fecha o popup (`useDismiss`).
    fn blurred(&mut self, cx: &mut Context<Self>) {
        if !self.config.inline {
            self.set_open(false, cx);
        }
    }

    /// O destaque depois que a lista mudou (`autoHighlight`, itens que sumiram).
    fn settle(&mut self) {
        let len = self.rows.len();
        if self.highlighted.is_some_and(|ix| ix >= len) {
            self.highlighted = None;
        }
        let listing = self.open || self.config.inline;
        if self.config.auto_highlight == AutoHighlight::Always
            && self.highlighted.is_none()
            && len > 0
            && listing
        {
            self.highlighted = Some(0);
        }
    }

    /// Setas (`useListNavigation` com `loopFocus`): com `autoHighlight`
    /// desligado, depois do último volta ao campo (nada destacado).
    fn step(&mut self, direction: isize, window: &mut Window, cx: &mut Context<Self>) {
        let len = self.rows.len() as isize;
        if len == 0 {
            return;
        }
        let escape = self.config.auto_highlight == AutoHighlight::Off;
        let next = match self.highlighted {
            None if direction > 0 => Some(0),
            None => Some(len - 1),
            Some(ix) => {
                let next = ix as isize + direction;
                if (0..len).contains(&next) {
                    Some(next)
                } else if escape {
                    None
                } else {
                    Some(next.rem_euclid(len))
                }
            }
        };
        self.highlighted = next.map(|ix| ix as usize);
        if let Some(child) = self.highlighted.and_then(|ix| self.row_children.get(ix)) {
            self.scroll.scroll_to_item(*child);
        }
        // `mode="both"`: o campo mostra o item destacado pelo teclado; sem
        // destaque, volta ao que foi digitado.
        if self.config.mode == AutocompleteMode::Both {
            let shown = self
                .highlighted
                .and_then(|ix| self.rows.get(ix))
                .map_or_else(|| self.query.clone(), |item| item.label.clone());
            self.input
                .update(cx, |input, cx| input.set_value(shown, window, cx));
        }
        cx.notify();
    }

    /// Escolher um item (`fillInputOnItemPress`): o campo recebe o rótulo e o
    /// popup fecha.
    fn select(&mut self, ix: usize, window: &mut Window, cx: &mut Context<Self>) {
        let Some(item) = self.rows.get(ix).cloned() else {
            return;
        };
        if item.disabled {
            return;
        }
        self.query = item.label.clone();
        self.input.update(cx, |input, cx| {
            input.set_value(item.label.clone(), window, cx)
        });
        if !self.config.inline {
            self.open = false;
            self.highlighted = None;
        }
        if let Some(handler) = self.on_value_change.clone() {
            handler(&item.label, window, cx);
        }
        if let Some(handler) = self.on_select.clone() {
            handler(&item, window, cx);
        }
        cx.notify();
    }

    fn point_at(&mut self, ix: usize, cx: &mut Context<Self>) {
        if self.highlighted != Some(ix) {
            self.highlighted = Some(ix);
            cx.notify();
        }
    }

    /// `resetOnPointerLeave` (sem `keepHighlight`).
    fn leave(&mut self, cx: &mut Context<Self>) {
        if !self.config.keep_highlight && self.highlighted.is_some() {
            self.highlighted = None;
            cx.notify();
        }
    }

    /// `ComboboxClear`: esvazia o campo e devolve o foco a ele.
    fn clear(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.query = SharedString::default();
        self.input
            .update(cx, |input, cx| input.set_value("", window, cx));
        self.highlighted = None;
        self.input.update(cx, |input, cx| input.focus(window, cx));
        if let Some(handler) = self.on_value_change.clone() {
            handler(&SharedString::default(), window, cx);
        }
        cx.notify();
    }

    /// Enter: escolhe o destacado; sem destaque, só fecha (o formulário
    /// segue). Diz se o Enter foi usado.
    fn key_enter(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let listing = self.open || self.config.inline;
        match (listing, self.highlighted) {
            (true, Some(ix)) => {
                self.select(ix, window, cx);
                true
            }
            (true, None) if !self.config.inline => {
                self.set_open(false, cx);
                false
            }
            _ => false,
        }
    }

    /// Escape: com o popup aberto, fecha; fechado (ou no lugar), esvazia o
    /// campo e deixa o Escape seguir (um Dialog em volta também fecha). Diz
    /// se o Escape parou aqui.
    fn key_escape(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        if self.open && !self.config.inline {
            self.set_open(false, cx);
            return true;
        }
        if !self.input.read(cx).value().is_empty() {
            self.query = SharedString::default();
            self.input
                .update(cx, |input, cx| input.set_value("", window, cx));
            self.settle_after_clear();
            if let Some(handler) = self.on_value_change.clone() {
                handler(&SharedString::default(), window, cx);
            }
            cx.notify();
        }
        false
    }

    fn settle_after_clear(&mut self) {
        self.highlighted = match self.config.auto_highlight {
            AutoHighlight::Always => Some(0),
            _ => None,
        };
    }

    /// ↑/↓: com o popup fechado, abrem; abertos, andam. Diz se a tecla foi usada.
    fn key_arrow(&mut self, direction: isize, window: &mut Window, cx: &mut Context<Self>) -> bool {
        if self.config.disabled {
            return false;
        }
        if !self.open && !self.config.inline {
            self.open = true;
            cx.notify();
            return true;
        }
        self.step(direction, window, cx);
        true
    }
}

/// Como uma linha da lista se desenha: o conteúdo padrão é o rótulo.
fn default_content(item: &AutocompleteItem, _: bool, _: &Theme) -> AnyElement {
    div().child(item.label.clone()).into_any_element()
}

/// `AutocompleteItem`: `flex min-h-7 items-center rounded-sm px-2 py-1
/// text-sm`, destacado com `bg-accent text-accent-foreground`. `padding_y`
/// troca o `py-1` (o `CommandItem` usa `py-1.5`).
pub(crate) fn item_row(
    id: ElementId,
    highlighted: bool,
    disabled: bool,
    padding_y: f32,
    theme: &Theme,
) -> crate::kit::Stateful<crate::kit::Div> {
    div()
        .id(id)
        .flex()
        .w_full()
        .min_h(px(28.))
        .items_center()
        .rounded(px(radius::SM))
        .px(px(8.))
        .py(px(padding_y)) // py-1 (o `CommandItem`: py-1.5)
        .text_size(px(14.))
        .line_height(px(20.))
        .cursor_default()
        .text_color(if highlighted {
            theme.accent_foreground
        } else {
            theme.foreground
        })
        .when(highlighted, |this| this.bg(theme.accent))
        .when(disabled, |this| {
            this.opacity(crate::field::DISABLED_OPACITY)
        })
}

/// `AutocompleteGroupLabel`: `px-2 py-1.5 font-medium text-muted-foreground text-xs`.
pub(crate) fn group_label(text: SharedString, theme: &Theme) -> crate::kit::Div {
    div()
        .px(px(8.))
        .py(px(6.))
        .font_weight(FontWeight::MEDIUM)
        .text_size(px(12.))
        .line_height(px(16.))
        .text_color(theme.muted_foreground)
        .child(text)
}

/// `AutocompleteEmpty`: `p-2 text-center text-sm text-muted-foreground`
/// (só aparece com a lista vazia: `not-empty:`). `padding_y` troca o `py`
/// (o `CommandEmpty` usa `py-6`).
#[derive(IntoElement)]
pub struct AutocompleteEmpty {
    text: SharedString,
    padding_y: f32,
}

impl AutocompleteEmpty {
    pub fn new(text: impl Into<SharedString>) -> Self {
        Self {
            text: text.into(),
            padding_y: 8.,
        }
    }

    pub(crate) fn padding_y(mut self, padding: f32) -> Self {
        self.padding_y = padding;
        self
    }
}

impl RenderOnce for AutocompleteEmpty {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        div()
            .px(px(8.))
            .py(px(self.padding_y))
            .text_center()
            .text_size(px(14.))
            .line_height(px(20.))
            .text_color(cx.theme().muted_foreground)
            .child(self.text)
    }
}

/// `AutocompleteStatus`: `px-3 py-2 font-medium text-muted-foreground text-xs`.
#[derive(IntoElement, Default)]
pub struct AutocompleteStatus {
    children: Vec<AnyElement>,
}

impl AutocompleteStatus {
    pub fn new() -> Self {
        Self::default()
    }
}

impl ParentElement for AutocompleteStatus {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for AutocompleteStatus {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        div()
            .px(px(12.))
            .py(px(8.))
            .font_weight(FontWeight::MEDIUM)
            .text_size(px(12.))
            .line_height(px(16.))
            .text_color(cx.theme().muted_foreground)
            .relative()
            .children(self.children)
            .children(crate::probe::here(
                || "autocomplete-status".to_string(),
                "autocomplete-status",
                crate::probe::square(),
                None,
            ))
    }
}

/// O que a lista mostra: itens soltos ou grupos.
pub(crate) enum Entries {
    Items(Vec<AutocompleteItem>),
    Groups(Vec<AutocompleteGroup>),
}

/// Um filho da lista, na ordem.
pub(crate) enum Block {
    Label {
        text: SharedString,
        after_group: bool,
    },
    Item(usize),
    Separator,
}

/// Campo de texto que sugere opções enquanto se digita.
#[derive(IntoElement)]
pub struct Autocomplete {
    id: ElementId,
    state: Entity<AutocompleteState>,
    entries: Entries,
    size: InputSize,
    disabled: bool,
    show_clear: bool,
    show_trigger: bool,
    start_addon: Option<IconName>,
    accessibility_label: Option<SharedString>,
    mode: AutocompleteMode,
    auto_highlight: AutoHighlight,
    keep_highlight: bool,
    filter: AutocompleteFilter,
    limit: Option<usize>,
    empty: Option<SharedString>,
    before_list: Vec<AnyElement>,
    after_list: Vec<AnyElement>,
    content: ContentBuilder,
    on_select: Option<SelectHandler>,
    on_value_change: Option<ValueHandler>,
    /// O `Command`: a lista fica no lugar e sempre aberta.
    pub(crate) inline: Option<InlineList>,
}

/// A lista no lugar do `Command` (`CommandList`, `CommandEmpty`, `CommandItem`).
pub(crate) struct InlineList {
    /// `not-empty:p-2` da `CommandList`.
    pub padding: f32,
    /// `py-1.5` do `CommandItem`.
    pub item_padding_y: f32,
    /// `not-empty:py-6` do `CommandEmpty`.
    pub empty_padding_y: f32,
    /// `my-2` do `CommandSeparator`.
    pub separator_margin: f32,
    /// Altura máxima da lista (o que sobra do popup do Command).
    pub max_height: f32,
    /// A superfície por trás da lista (o desbotado da rolagem).
    pub surface: crate::kit::Hsla,
    /// O espaço da barra com rolagem (`data-has-overflow-y:pe-1` do popup
    /// do Command).
    pub gutter: f32,
    /// A margem de cima da barra (`mt-2` do `CommandPanel`).
    pub scrollbar_top: f32,
    /// Monta o campo e a lista (com o vazio) nas partes do Command.
    pub layout: InlineLayout,
}

/// O campo e a lista (com o vazio) postos nas partes do Command.
pub(crate) type InlineLayout = Box<dyn FnOnce(AnyElement, AnyElement) -> AnyElement>;

impl Autocomplete {
    pub fn new(id: impl Into<ElementId>, state: &Entity<AutocompleteState>) -> Self {
        Self {
            id: id.into(),
            state: state.clone(),
            entries: Entries::Items(Vec::new()),
            size: InputSize::Default,
            disabled: false,
            show_clear: false,
            show_trigger: false,
            start_addon: None,
            accessibility_label: None,
            mode: AutocompleteMode::List,
            auto_highlight: AutoHighlight::Off,
            keep_highlight: false,
            filter: AutocompleteFilter::Contains,
            limit: None,
            empty: None,
            before_list: Vec::new(),
            after_list: Vec::new(),
            content: Rc::new(default_content),
            on_select: None,
            on_value_change: None,
            inline: None,
        }
    }

    /// `items` sem grupos.
    pub fn items(mut self, items: impl IntoIterator<Item = AutocompleteItem>) -> Self {
        self.entries = Entries::Items(items.into_iter().collect());
        self
    }

    /// `items` em grupos (`AutocompleteGroup`).
    pub fn groups(mut self, groups: impl IntoIterator<Item = AutocompleteGroup>) -> Self {
        self.entries = Entries::Groups(groups.into_iter().collect());
        self
    }

    /// `size` do `AutocompleteInput`.
    pub fn size(mut self, size: InputSize) -> Self {
        self.size = size;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// `showClear`: o X que esvazia o campo, à vista com texto.
    pub fn show_clear(mut self, show: bool) -> Self {
        self.show_clear = show;
        self
    }

    /// `showTrigger`: o botão que abre e fecha a lista (some com o X à vista).
    pub fn show_trigger(mut self, show: bool) -> Self {
        self.show_trigger = show;
        self
    }

    /// `startAddon`: ícone antes do texto.
    pub fn start_addon(mut self, icon: IconName) -> Self {
        self.start_addon = Some(icon);
        self
    }

    /// `aria-label` do campo.
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    pub fn mode(mut self, mode: AutocompleteMode) -> Self {
        self.mode = mode;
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

    pub fn filter(mut self, filter: AutocompleteFilter) -> Self {
        self.filter = filter;
        self
    }

    /// `limit`: no máximo tantos itens na lista.
    pub fn limit(mut self, limit: usize) -> Self {
        self.limit = Some(limit);
        self
    }

    /// `AutocompleteEmpty`: o texto da lista sem resultados.
    pub fn empty(mut self, text: impl Into<SharedString>) -> Self {
        self.empty = Some(text.into());
        self
    }

    /// Partes do popup antes da lista (um `AutocompleteStatus`).
    pub fn before_list(mut self, element: impl IntoElement) -> Self {
        self.before_list.push(element.into_any_element());
        self
    }

    /// Partes do popup depois da lista (um `AutocompleteStatus`).
    pub fn after_list(mut self, element: impl IntoElement) -> Self {
        self.after_list.push(element.into_any_element());
        self
    }

    /// O conteúdo de cada item (padrão: o rótulo). Recebe o item, se está
    /// destacado e o tema.
    pub fn item_content(
        mut self,
        content: impl Fn(&AutocompleteItem, bool, &Theme) -> AnyElement + 'static,
    ) -> Self {
        self.content = Rc::new(content);
        self
    }

    /// Clique ou Enter num item (`onClick` do `AutocompleteItem`).
    pub fn on_select(
        mut self,
        handler: impl Fn(&AutocompleteItem, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_select = Some(Rc::new(handler));
        self
    }

    /// `onValueChange`: o texto do campo mudou (digitado, escolhido ou limpo).
    pub fn on_value_change(
        mut self,
        handler: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_value_change = Some(Rc::new(handler));
        self
    }

    /// Os itens que passam no filtro, na ordem, e os filhos da lista.
    fn filtered(&self, query: &str) -> (Vec<AutocompleteItem>, Vec<Block>) {
        filter_entries(&self.entries, query, self.filter, self.limit)
    }
}

/// Os itens que passam no filtro, na ordem, e os filhos da lista (a mesma
/// conta no Autocomplete e no Combobox).
pub(crate) fn filter_entries(
    entries: &Entries,
    query: &str,
    filter_by: AutocompleteFilter,
    limit: Option<usize>,
) -> (Vec<AutocompleteItem>, Vec<Block>) {
    let query = query.trim();
    let passes = |item: &AutocompleteItem| match filter_by {
        AutocompleteFilter::Contains => filter::contains(&item.label, query),
        AutocompleteFilter::None => true,
    };
    let limit = limit.unwrap_or(usize::MAX);
    let mut rows = Vec::new();
    let mut blocks = Vec::new();
    match entries {
        Entries::Items(items) => {
            for item in items.iter().filter(|item| passes(item)) {
                if rows.len() >= limit {
                    break;
                }
                blocks.push(Block::Item(rows.len()));
                rows.push(item.clone());
            }
        }
        Entries::Groups(groups) => {
            let mut last_was_group = false;
            for group in groups {
                let kept: Vec<&AutocompleteItem> = group
                    .items
                    .iter()
                    .filter(|item| passes(item))
                    .take(limit.saturating_sub(rows.len()))
                    .collect();
                if kept.is_empty() {
                    continue;
                }
                blocks.push(Block::Label {
                    text: group.label.clone(),
                    after_group: last_was_group,
                });
                for item in kept {
                    blocks.push(Block::Item(rows.len()));
                    rows.push(item.clone());
                }
                last_was_group = !group.separator;
                if group.separator {
                    blocks.push(Block::Separator);
                }
            }
        }
    }
    // `last:hidden`: o separador do fim não aparece.
    if matches!(blocks.last(), Some(Block::Separator)) {
        blocks.pop();
    }
    (rows, blocks)
}

impl RenderOnce for Autocomplete {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        crate::style::watch(&self.state, window, cx);
        let theme = *cx.theme();
        let state = self.state.clone();
        let query = state.read(cx).query.clone();
        let (rows, blocks) = self.filtered(&query);
        let inline = self.inline.is_some();
        let config = Config {
            mode: self.mode,
            auto_highlight: self.auto_highlight,
            keep_highlight: self.keep_highlight,
            inline,
            disabled: self.disabled,
        };
        let row_children: Vec<usize> = blocks
            .iter()
            .enumerate()
            .filter_map(|(child, block)| matches!(block, Block::Item(_)).then_some(child))
            .collect();
        let (on_select, on_value_change) = (self.on_select.clone(), self.on_value_change.clone());
        state.update(cx, |state, _| {
            state.rows = rows.clone();
            state.row_children = row_children;
            state.config = config;
            state.on_select = on_select;
            state.on_value_change = on_value_change;
            if config.disabled {
                state.open = false;
            }
            state.settle();
        });
        let (open, highlighted, scroll, width) = {
            let state = state.read(cx);
            (
                state.open,
                state.highlighted,
                state.scroll.clone(),
                state.width.clone(),
            )
        };
        let listing = open || inline;

        // A lista.
        let padding_y = self.inline.as_ref().map_or(4., |list| list.item_padding_y);
        let separator_margin = self
            .inline
            .as_ref()
            .map_or(4., |list| list.separator_margin);
        let content = self.content.clone();
        let children: Vec<AnyElement> = blocks
            .into_iter()
            .map(|block| match block {
                Block::Label { text, after_group } => group_label(text, &theme)
                    .when(after_group, |this| this.mt(px(6.)))
                    .into_any_element(),
                // `mx-2 my-1 h-px bg-border` (a `Separator`; a margem num
                // invólucro, como no Menu).
                Block::Separator => div()
                    .px(px(8.))
                    .py(px(separator_margin))
                    .child(Separator::horizontal())
                    .into_any_element(),
                Block::Item(ix) => {
                    let item = &rows[ix];
                    let is_highlighted = highlighted == Some(ix);
                    let row = item_row(
                        (self.id.clone(), format!("item-{ix}")).into(),
                        is_highlighted,
                        item.disabled,
                        padding_y,
                        &theme,
                    )
                    .child(content(item, is_highlighted, &theme))
                    .when(!item.disabled, |this| {
                        let hover = state.clone();
                        let click = state.clone();
                        this.on_mouse_move(move |_, _, cx| {
                            hover.update(cx, |state, cx| state.point_at(ix, cx));
                        })
                        // O campo continua com o foco.
                        .on_mouse_down(MouseButton::Left, |_, window, _| window.prevent_default())
                        .on_click(move |_, window, cx| {
                            click.update(cx, |state, cx| state.select(ix, window, cx));
                        })
                    });
                    let key = format!("{}/autocomplete-item-{ix}", self.id);
                    let probe = if item.disabled {
                        crate::probe::here(
                            move || key,
                            "autocomplete-item",
                            crate::probe::square(),
                            Some(ix as f32),
                        )
                    } else {
                        crate::probe::here_interactive(
                            move || key,
                            "autocomplete-item",
                            crate::probe::square(),
                            Some(ix as f32),
                        )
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
            })
            .collect();
        let has_rows = !children.is_empty();
        let (list_padding, list_max, surface, gutter, bar_top) = match &self.inline {
            Some(list) => (
                list.padding,
                list.max_height,
                list.surface,
                list.gutter,
                list.scrollbar_top,
            ),
            None => (
                4.,
                POPUP_MAX_HEIGHT,
                theme.popover,
                crate::scroll_area::GUTTER,
                crate::scroll_area::SCROLLBAR_MARGIN,
            ),
        };
        let leave = state.clone();
        // O desbotado segue os cantos de dentro do popup onde a lista encosta.
        let corner = |touches: bool| px(if touches { radius::LG - 1. } else { 0. });
        let top = corner(!inline && self.before_list.is_empty());
        let bottom = corner(!inline && self.after_list.is_empty());
        let list = has_rows.then(|| {
            div()
                .id((self.id.clone(), "list"))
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
                        .rounded_t(top)
                        .rounded_b(bottom)
                        .track_scroll(&scroll)
                        .list(true)
                        .scrollbar_gutter(true)
                        .gutter_size(gutter)
                        .scrollbar_top(bar_top)
                        .scroll_fade(true)
                        .content_padding(list_padding)
                        .max_height(list_max)
                        .surface(surface)
                        .children(children)
                        .into_any_element(),
                ))
        });
        let empty_padding = self.inline.as_ref().map_or(8., |list| list.empty_padding_y);
        let empty = (!has_rows)
            .then_some(self.empty.clone())
            .flatten()
            .map(|text| AutocompleteEmpty::new(text).padding_y(empty_padding));

        // O campo.
        let input_state = state.read(cx).input.clone();
        let has_text = !input_state.read(cx).value().is_empty();
        let show_clear = self.show_clear && has_text;
        let show_trigger = self.show_trigger && !show_clear;
        let sm = self.size == InputSize::Sm;
        let mut input = Input::new(&input_state)
            .size(self.size)
            .disabled(self.disabled);
        if let Some(label) = self.accessibility_label.clone() {
            input = input.accessibility_label(label);
        }
        if self.start_addon.is_some() {
            input = input.padding_left(if sm { 27. } else { 31. });
        }
        if show_clear || show_trigger {
            input = input.padding_right(if sm { 26. } else { 28. });
        }
        if inline {
            input = input.bare(true);
        }
        let addon = self.start_addon.map(|icon| {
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
        let end = if show_clear {
            let clear = state.clone();
            Some(EndButton {
                id: (self.id.clone(), "clear").into(),
                key: format!("{}/clear", self.id),
                on_press: false,
                icon: IconName::X,
                right: if sm { 0. } else { 2. }, // end-0.5 (`sm`: end-0)
                label: "Clear",
                on_click: (!self.disabled).then(|| {
                    Rc::new(move |window: &mut Window, cx: &mut App| {
                        clear.update(cx, |state, cx| state.clear(window, cx));
                    }) as ClickHandler
                }),
                fade: false,
                pressed: None,
            })
        } else if show_trigger {
            let toggle = state.clone();
            Some(EndButton {
                id: (self.id.clone(), "trigger").into(),
                key: format!("{}/trigger", self.id),
                // `ComboboxTrigger`: abre e fecha no aperto (`mousedown`).
                on_press: true,
                icon: IconName::ChevronsUpDown,
                right: if sm { 0. } else { 2. }, // end-0.5 (`sm`: end-0)
                label: "Open",
                on_click: (!self.disabled).then(|| {
                    Rc::new(move |window: &mut Window, cx: &mut App| {
                        toggle.update(cx, |state, cx| {
                            state.open = !state.open;
                            state.focus(window, cx);
                            cx.notify();
                        });
                    }) as ClickHandler
                }),
                fade: false,
                pressed: None,
            })
        } else {
            None
        };
        let measure = width.clone();
        let keys = |this: crate::kit::Stateful<crate::kit::Div>| {
            let (down, up, enter, escape, tab) = (
                state.clone(),
                state.clone(),
                state.clone(),
                state.clone(),
                state.clone(),
            );
            this.capture_action(move |_: &MoveDown, window, cx| {
                if down.update(cx, |state, cx| state.key_arrow(1, window, cx)) {
                    cx.stop_propagation();
                }
            })
            .capture_action(move |_: &MoveUp, window, cx| {
                if up.update(cx, |state, cx| state.key_arrow(-1, window, cx)) {
                    cx.stop_propagation();
                }
            })
            .capture_action(move |_: &Enter, window, cx| {
                if enter.update(cx, |state, cx| state.key_enter(window, cx)) {
                    cx.stop_propagation();
                }
            })
            .capture_action(move |_: &Escape, window, cx| {
                if escape.update(cx, |state, cx| state.key_escape(window, cx)) {
                    cx.stop_propagation();
                }
            })
            // Tab fecha a lista e segue para o próximo controle.
            .capture_action(move |_: &IndentInline, _, cx| {
                tab.update(cx, |state, cx| {
                    if !state.config.inline {
                        state.set_open(false, cx);
                    }
                });
            })
        };
        let field = keys(
            div()
                .id((self.id.clone(), "group"))
                .relative()
                .w_full()
                .text_color(theme.foreground)
                .when(self.disabled, |this| {
                    this.opacity(crate::field::DISABLED_OPACITY)
                }),
        )
        .child(input)
        .children({
            let key = format!("{}/input", self.id);
            crate::probe::here_interactive(
                move || key,
                "autocomplete-input",
                crate::probe::square(),
                Some(if open { 1. } else { 0. }),
            )
        })
        // Para os roteiros: o foco no campo (1 com o foco).
        .children({
            let key = format!("{}/focus", self.id);
            let focused = input_state.read(cx).focus_handle(cx).is_focused(window);
            crate::probe::here(
                move || key,
                "autocomplete-focus",
                crate::probe::square(),
                Some(if focused { 1. } else { 0. }),
            )
        })
        // Para os roteiros: o item destacado (−1 sem destaque) e o tamanho do
        // texto do campo.
        .children({
            let key = format!("{}/highlight", self.id);
            crate::probe::here(
                move || key,
                "autocomplete-highlight",
                crate::probe::square(),
                Some(highlighted.map_or(-1., |ix| ix as f32)),
            )
        })
        .children({
            let key = format!("{}/value", self.id);
            crate::probe::here(
                move || key,
                "autocomplete-value",
                crate::probe::square(),
                Some(input_state.read(cx).value().chars().count() as f32),
            )
        })
        .children(addon)
        .children(end)
        .child(
            canvas(
                move |bounds, _, _| measure.set(Some(f32::from(bounds.size.width))),
                |_, _, _, _| {},
            )
            .absolute()
            .top_0()
            .left_0()
            .size_full(),
        );

        if let Some(inline) = self.inline {
            let body = div()
                .flex()
                .flex_col()
                .min_h_0()
                .children(empty)
                .children(list)
                .into_any_element();
            return (inline.layout)(field.into_any_element(), body);
        }

        let popup = (listing && !self.disabled).then(|| {
            popup_surface(&theme, radius::LG, shadow_lg(0.05))
                .id((self.id.clone(), "popup"))
                .flex_col()
                .when_some(width.get(), |this, width| this.min_w(px(width)))
                // gpui: `max-h-[min(var(--available-height),23rem)]` do popup de dentro, mais a borda do `span`.
                .max_h(px(POPUP_MAX_HEIGHT + 2.))
                .on_mouse_down(MouseButton::Left, |_, window, _| window.prevent_default())
                .children(self.before_list)
                .children(empty)
                .children(list)
                .children(self.after_list)
        });
        let root = SidePopup::new((self.id.clone(), "anchor"), field)
            .side(Side::Bottom)
            .align(Align::Start)
            .side_offset(SIDE_OFFSET)
            .full_width();
        match popup {
            Some(popup) => root.content(popup).into_any_element(),
            None => root.into_any_element(),
        }
    }
}

/// `AutocompleteTrigger` e `AutocompleteClear`: botão de 28 px no fim do campo.
#[derive(IntoElement)]
pub(crate) struct EndButton {
    pub id: ElementId,
    /// A parte medida nos roteiros (`<id>/clear`, `<id>/trigger`).
    pub key: String,
    pub icon: IconName,
    /// `end-0.5` (`sm`: `end-0`).
    pub right: f32,
    pub label: &'static str,
    /// Sem ação com o campo desabilitado.
    pub on_click: Option<ClickHandler>,
    /// Age no aperto do botão em vez de no clique.
    pub on_press: bool,
    /// `transition-opacity` (o Combobox): a opacidade do hover anda 150 ms.
    pub fade: bool,
    /// Marcado no aperto, para o grupo em volta saber que não foi nele.
    pub pressed: Option<Rc<Cell<bool>>>,
}

impl RenderOnce for EndButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let on_click = self.on_click;
        // O ícone com a cor cheia: a opacidade 80 % é a do botão (`opacity-80`),
        // não a do `Button` do coss (este é o `<button>` do Base UI).
        let glyph = Icon::new(self.icon).size(16.).color(theme.foreground);
        let key = self.key;
        let hovered = window.use_keyed_state((self.id.clone(), "hover"), cx, |_, _| false);
        let opacity = if self.fade {
            let over = *hovered.read(cx);
            let t = crate::field::focus_progress((self.id.clone(), "fade"), over, window, cx);
            CONTROL_OPACITY + (1. - CONTROL_OPACITY) * t
        } else {
            CONTROL_OPACITY
        };
        let fade = self.fade;
        let pressed = self.pressed;
        div()
            .absolute()
            .top_0()
            .bottom_0()
            .right(px(self.right))
            .flex()
            .items_center()
            .child(
                // O `<button>` do Base UI, fora da ordem do Tab
                // (`tabIndex={-1}`): o campo faz o mesmo pelo teclado.
                crate::kit::base::Button::new(self.id)
                    .disabled(on_click.is_none())
                    .accessibility_label(self.label)
                    .tab_stop(false)
                    .relative()
                    .size(px(END_BUTTON)) // sm:size-7
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded(px(radius::MD))
                    .border_1()
                    .border_color(crate::kit::transparent_black()) // border-transparent
                    .opacity(opacity)
                    .child(glyph)
                    // `hover:opacity-100` vale também desabilitado, como no site.
                    .when(fade, |this| {
                        this.on_hover(move |over, _, cx| {
                            hovered.update(cx, |hovered, cx| {
                                *hovered = *over;
                                cx.notify();
                            });
                        })
                    })
                    .when_some(on_click, |this, on_click| {
                        let press = on_click.clone();
                        let on_press = self.on_press;
                        this.cursor_pointer()
                            .when(!fade, |this| this.hover(|this| this.opacity(1.)))
                            // O campo fica com o foco; o gatilho age no aperto.
                            .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                                window.prevent_default();
                                if let Some(pressed) = &pressed {
                                    pressed.set(true);
                                }
                                if on_press {
                                    press(window, cx);
                                }
                            })
                            .on_click(move |event, window, cx| {
                                if !on_press || event.is_keyboard() {
                                    on_click(window, cx);
                                }
                            })
                            .children(crate::probe::here_interactive(
                                move || key,
                                "autocomplete-button",
                                crate::probe::square(),
                                None,
                            ))
                    }),
            )
    }
}
