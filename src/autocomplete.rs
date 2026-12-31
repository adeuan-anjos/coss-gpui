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
use std::collections::HashMap;
use std::rc::Rc;

use crate::button::{Button, ButtonSize, ButtonVariant};
use crate::composer::filter;
#[allow(unused_imports)]
use crate::engine::prelude::*;
use crate::icon::{Icon, IconName};
use crate::input::{Input, InputAccess, InputSize};
use crate::kit::base::A11yDisabledExt as _;
use crate::kit::base::input::{
    Enter, Escape, IndentInline, InputEvent, InputState, MoveDown, MoveUp,
};
use crate::kit::{
    AnyElement, App, AppContext as _, AvailableSpace, ClickEvent, Context, Div, ElementId, Entity,
    Focusable as _, FontWeight, InteractiveElement, IntoElement, ListAlignment, ListOffset,
    ListState, MouseButton, ParentElement, Pixels, RenderOnce, Role, ScrollHandle, SharedString,
    Stateful, StatefulInteractiveElement as _, Styled, Subscription, Window, canvas, div,
    prelude::FluentBuilder as _, px, size,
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
/// Acima de tantos filhos (itens, rótulos e separadores), a lista só monta os que
/// aparecem. Com 28 px ou mais cada um, tantos já passam da altura máxima: a caixa
/// tem o mesmo tamanho dos dois jeitos.
const VIRTUAL_FROM: usize = 40;
/// E, já assim, até quantos continua (20 ainda passam dos 420 px do Command).
const VIRTUAL_UNTIL: usize = 20;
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
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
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
    /// `maxlength` do campo, em letras.
    max_length: Option<usize>,
    /// Escolher não muda o texto do campo.
    keep_text: bool,
}

/// Os itens que passaram no filtro e os filhos da lista, na ordem.
#[derive(Default)]
struct Listed {
    rows: Vec<AutocompleteItem>,
    blocks: Vec<Block>,
}

impl Listed {
    /// O filho `ix` daqui é o mesmo que o `at` de `other`, com o mesmo conteúdo.
    fn same(&self, ix: usize, other: &Self, at: usize) -> bool {
        match (&self.blocks[ix], &other.blocks[at]) {
            (Block::Item(ix), Block::Item(at)) => self.rows[*ix] == other.rows[*at],
            (Block::Separator, Block::Separator) => true,
            (
                Block::Label { text, after_group },
                Block::Label {
                    text: other,
                    after_group: after,
                },
            ) => text == other && after_group == after,
            _ => false,
        }
    }

    /// Onde está agora o item `row` de `old`: o de mesmo `value`, contando as
    /// repetições.
    fn follow(&self, old: &Self, row: usize) -> Option<usize> {
        let value = &old.rows.get(row)?.value;
        let before = old.rows[..row].iter().filter(|item| item.value == *value);
        let nth = before.count();
        let rows = self.rows.iter().enumerate();
        rows.filter(|(_, item)| item.value == *value)
            .nth(nth)
            .map(|(ix, _)| ix)
    }

    /// Onde está agora o filho `child` de `old`, com quanto dele já tinha saído
    /// pelo alto. Se ele sumiu, vale o primeiro item seguinte que ficou.
    fn follow_child(&self, old: &Self, child: usize, offset: Pixels) -> Option<ListOffset> {
        let next = old.blocks.iter().enumerate().skip(child).take(FOLLOW);
        let (at, row) = next
            .filter_map(|(at, block)| match block {
                Block::Item(row) => Some((at, *row)),
                _ => None,
            })
            .find_map(|(at, row)| Some((at, self.follow(old, row)?)))?;
        let item = self
            .blocks
            .iter()
            .position(|block| matches!(block, Block::Item(ix) if *ix == row))?;
        // O alto era um rótulo ou um separador que continua antes do item.
        let back = at - child;
        let same = item >= back && self.same(item - back, old, child);
        let moved = at == child;
        Some(ListOffset {
            item_ix: if same { item - back } else { item },
            offset_in_item: if same || moved { offset } else { px(0.) },
        })
    }
}

/// O filho no alto da lista curta rolada, e quanto dele já saiu. As linhas da lista
/// do GPUI começam abaixo do `padding`; as da área comum rolam por baixo dele.
fn short_place(scroll: &ScrollHandle, padding: Pixels) -> Option<(usize, Pixels)> {
    let (offset, view) = (scroll.offset().y, scroll.bounds());
    if offset >= px(0.) {
        return None;
    }
    let top = |ix| Some(scroll.bounds_for_item(ix)?.top() + offset - view.top());
    let from = scroll.top_item();
    let child = (from..scroll.children_count())
        .take_while(|ix| top(*ix).is_some_and(|top| top <= padding))
        .last()?;
    Some((child, padding - top(child)?))
}

/// Quantos filhos procurar, a partir do alto da tela, por um que ficou.
const FOLLOW: usize = 60;

/// A lista comprida: só as linhas à vista são montadas.
struct LongList {
    state: ListState,
    /// A altura de uma linha, para as que ainda não apareceram.
    row_height: Pixels,
    /// O filho que tem de ficar à vista, e quantos quadros ainda tentar.
    reveal: Option<(usize, u8)>,
}

impl LongList {
    /// Começa do alto, ou de `place`.
    fn new(count: usize, row_height: Pixels, place: Option<ListOffset>) -> Self {
        let state = ListState::new(0, ListAlignment::Top, px(0.));
        state.reset_with_uniform_height(count, row_height);
        if let Some(place) = place {
            state.scroll_to(place);
        }
        Self {
            state,
            row_height,
            reveal: None,
        }
    }

    fn at_top(&self) -> bool {
        let top = self.state.logical_scroll_top();
        top.item_ix == 0 && top.offset_in_item <= px(0.)
    }

    /// Troca as linhas sem mexer no que está à vista. No alto, continua no alto.
    fn replace(&mut self, old: &Listed, new: &Listed) {
        let (before, count) = (old.blocks.len(), new.blocks.len());
        let shared = before.min(count);
        let start = (0..shared).take_while(|ix| new.same(*ix, old, *ix)).count();
        let end = (0..shared - start)
            .take_while(|back| new.same(count - 1 - back, old, before - 1 - back))
            .count();
        let (gone, entered) = (start..before - end, count - end - start);
        if gone.is_empty() && entered == 0 {
            return;
        }
        let top = self.state.logical_scroll_top();
        let place = match self.at_top() {
            true => Some(top),
            false => new.follow_child(old, top.item_ix, top.offset_in_item),
        };
        self.state.splice(gone, entered);
        // As que entraram ainda não têm altura.
        let _ = self.state.clone().with_uniform_item_height(self.row_height);
        if let Some(place) = place.filter(|place| *place != self.state.logical_scroll_top()) {
            self.state.scroll_to(place);
        }
    }

    /// Antes de desenhar de novo: aprende a altura de uma linha e confere se o
    /// filho pedido chegou à vista. Devolve se precisa de outro quadro.
    fn settle(&mut self, listed: &Listed) -> bool {
        let count = listed.blocks.len();
        // A altura de verdade, vista no primeiro quadro: a barra sai certa sem
        // montar as outras linhas.
        let first = listed
            .blocks
            .iter()
            .position(|block| matches!(block, Block::Item(_)));
        if self.at_top()
            && let Some(row) = first.and_then(|ix| self.state.bounds_for_item(ix))
            && (row.size.height - self.row_height).abs() > px(0.5)
        {
            self.row_height = row.size.height;
            self.state.reset_with_uniform_height(count, self.row_height);
        }
        let Some((ix, tries)) = self.reveal.take() else {
            return false;
        };
        if tries == 0 || ix >= count || self.seen(ix) {
            return false;
        }
        self.bring(ix);
        self.reveal = Some((ix, tries - 1));
        true
    }

    fn seen(&self, ix: usize) -> bool {
        let view = self.state.viewport_bounds();
        // Uma linha mais alta que a área está à vista quando a enche.
        self.state.bounds_for_item(ix).is_some_and(|row| {
            let (top, bottom) = (row.top() >= view.top(), row.bottom() <= view.bottom());
            (top && bottom) || (!top && !bottom) || (top && row.size.height > view.size.height)
        })
    }

    /// Uma tentativa de pôr o filho `ix` à vista. Longe dali, o GPUI oficial não
    /// sabe as alturas do caminho: vai direto a ele, sem contar a distância.
    fn bring(&self, ix: usize) {
        let view = self.state.viewport_bounds();
        match self.state.bounds_for_item(ix) {
            Some(row) if row.bottom() > view.bottom() && row.size.height <= view.size.height => {
                self.state.scroll_by(row.bottom() - view.bottom())
            }
            _ => self.state.scroll_to(ListOffset {
                item_ix: ix,
                offset_in_item: px(0.),
            }),
        }
    }

    /// Leva o filho `ix` à vista, se ele não está inteiro nela. O lugar exato se
    /// acerta nos quadros seguintes ([`Self::settle`]).
    fn reveal(&mut self, ix: usize) {
        self.reveal = None;
        if self.seen(ix) {
            return;
        }
        let near = ix > 0 && self.state.bounds_for_item(ix - 1).is_some();
        if near {
            // Logo abaixo do que se vê: anda só o que falta.
            self.state.scroll_to_reveal_item(ix);
        } else {
            self.bring(ix);
        }
        self.reveal = Some((ix, 3));
    }
}

/// O que o app quer ouvir. O estado só o conhece por [`std::rc::Weak`]: quem o
/// segura é o componente na tela, e os avisos podem guardar o próprio estado sem
/// que os dois se prendam na memória.
struct Listeners {
    select: Option<SelectHandler>,
    value: Option<ValueHandler>,
}

/// O estado do Autocomplete: o campo, se o popup está aberto e o item
/// destacado.
pub struct AutocompleteState {
    input: Entity<InputState>,
    open: bool,
    highlighted: Option<usize>,
    /// O destaque foi posto pela pessoa (setas ou ponteiro): segue o item quando a
    /// lista muda. O automático fica no primeiro.
    chosen: bool,
    /// O item da linha em que o botão do mouse desceu.
    pressed: Option<AutocompleteItem>,
    /// O texto digitado (o filtro); no modo `both`, o campo pode estar
    /// mostrando o item destacado no lugar dele.
    query: SharedString,
    /// O que a lista mostra, na ordem (o último quadro).
    listed: Rc<Listed>,
    /// A busca com que `listed` foi montada.
    listed_query: SharedString,
    /// Qual das listas do componente é esta ([`Picking::scope`]).
    scope: SharedString,
    listed_scope: SharedString,
    /// O item em que a próxima lista abre ([`Self::go_to`]).
    target: Option<SharedString>,
    /// A posição de cada item entre os filhos da lista (rótulos e
    /// separadores contam), para rolar até ele.
    row_children: Vec<usize>,
    config: Config,
    scroll: ScrollHandle,
    long: Option<LongList>,
    /// A largura da linha mais larga e a lista em que foi medida.
    widest: Option<Widest>,
    /// Largura do campo (`--anchor-width`), medida no quadro anterior.
    width: Rc<Cell<Option<f32>>>,
    listeners: std::rc::Weak<Listeners>,
    /// O texto do campo no último quadro, para o corte de `max_length` sem o fork.
    shown: SharedString,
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
            chosen: false,
            pressed: None,
            query: SharedString::default(),
            listed: Rc::default(),
            listed_query: SharedString::default(),
            scope: SharedString::default(),
            listed_scope: SharedString::default(),
            target: None,
            row_children: Vec::new(),
            config: Config::default(),
            scroll: ScrollHandle::new(),
            long: None,
            widest: None,
            width: Rc::new(Cell::new(None)),
            listeners: std::rc::Weak::new(),
            shown: SharedString::default(),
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
        self.highlighted.and_then(|ix| self.listed.rows.get(ix))
    }

    /// Na próxima lista, destaca o item com este `value` e o leva à vista.
    pub(crate) fn go_to(&mut self, value: SharedString, cx: &mut Context<Self>) {
        self.target = Some(value);
        cx.notify();
    }

    /// Os itens mostrados, na ordem.
    pub(crate) fn shown(&self) -> &[AutocompleteItem] {
        &self.listed.rows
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
        if !crate::engine::FIELD_LIMIT && self.cut(window, cx) {
            return;
        }
        let value = self.input.read(cx).value();
        self.shown = value.clone();
        self.chosen = false;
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
        self.tell(value.clone(), None, window, cx);
        cx.notify();
    }

    /// Avisa o app do texto novo e, depois, da escolha: antes do próximo quadro e
    /// com este estado já livre, para quem ouve poder mudá-lo (limpar o campo para
    /// o passo seguinte). Os dois vão juntos: um que feche a janela não cala o
    /// outro.
    fn tell(
        &self,
        value: SharedString,
        selected: Option<AutocompleteItem>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(listeners) = self.listeners.upgrade() else {
            return;
        };
        window.defer(cx, move |window, cx| {
            if let Some(handler) = &listeners.value {
                handler(&value, window, cx);
            }
            if let (Some(handler), Some(item)) = (&listeners.select, &selected) {
                handler(item, window, cx);
            }
        });
    }

    /// `maxlength` sem o campo do fork: do que acabou de entrar fica só o que
    /// cabe, e nada se o app recusar essa parte (`validate`). Compondo uma letra
    /// (acento, IME), espera ela terminar. Diz se o campo voltou ao texto de antes.
    fn cut(&self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let Some(max) = self.config.max_length else {
            return false;
        };
        let input = self.input.read(cx);
        let value = input.value();
        if input.is_composing() {
            return false;
        }
        let Some((cut, mut at)) = fitting(&self.shown, &value, max) else {
            return false;
        };
        self.input.update(cx, |input, cx| {
            input.set_value(cut.clone(), window, cx);
            if input.value() != cut {
                let pairs = self.shown.chars().zip(value.chars());
                let same = pairs.take_while(|(old, new)| old == new);
                at = same.map(|(letter, _)| letter.len_utf8()).sum();
                input.set_value(self.shown.clone(), window, cx);
            }
            let at = at.min(input.value().len());
            input.set_selected_range(at..at, cx);
            input.value() == self.shown
        })
    }

    /// Foco fora do campo fecha o popup (`useDismiss`).
    fn blurred(&mut self, cx: &mut Context<Self>) {
        if !self.config.inline {
            self.set_open(false, cx);
        }
    }

    /// O destaque depois que a lista mudou (`autoHighlight`, itens que sumiram).
    fn settle(&mut self) {
        let len = self.listed.rows.len();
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
        let len = self.listed.rows.len() as isize;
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
        self.chosen = self.highlighted.is_some();
        if let Some(child) = self.highlighted.and_then(|ix| self.row_children.get(ix)) {
            match &mut self.long {
                Some(long) => long.reveal(*child),
                None => self.scroll.scroll_to_item(*child),
            }
        }
        // `mode="both"`: o campo mostra o item destacado pelo teclado; sem
        // destaque, volta ao que foi digitado.
        if self.config.mode == AutocompleteMode::Both {
            let shown = self
                .highlighted
                .and_then(|ix| self.listed.rows.get(ix))
                .map_or_else(|| self.query.clone(), |item| item.label.clone());
            self.input
                .update(cx, |input, cx| input.set_value(shown, window, cx));
        }
        cx.notify();
    }

    /// Escolher um item (`fillInputOnItemPress`): o campo recebe o rótulo e o
    /// popup fecha.
    fn select(&mut self, ix: usize, window: &mut Window, cx: &mut Context<Self>) {
        let Some(item) = self.listed.rows.get(ix).cloned() else {
            return;
        };
        if item.disabled {
            return;
        }
        if self.config.keep_text {
            self.tell(self.query.clone(), Some(item), window, cx);
            return;
        }
        self.query = item.label.clone();
        self.input.update(cx, |input, cx| {
            input.set_value(item.label.clone(), window, cx)
        });
        if !self.config.inline {
            self.open = false;
            self.highlighted = None;
            self.chosen = false;
        }
        self.tell(item.label.clone(), Some(item), window, cx);
        cx.notify();
    }

    fn point_at(&mut self, ix: usize, cx: &mut Context<Self>) {
        if self.highlighted != Some(ix) {
            self.highlighted = Some(ix);
            self.chosen = true;
            cx.notify();
        }
    }

    /// O clique do mouse vale se a linha é a mesma em que o botão desceu: a lista
    /// pode ter mudado debaixo do ponteiro.
    fn click(&mut self, ix: usize, mouse: bool, window: &mut Window, cx: &mut Context<Self>) {
        let pressed = self.pressed.take();
        // O item inteiro: dois podem ter o mesmo `value` e nomes diferentes.
        let item = self.listed.rows.get(ix);
        if !mouse || (item.is_some() && pressed.as_ref() == item) {
            self.select(ix, window, cx);
        }
    }

    /// A lista deste quadro no lugar da anterior: o destaque posto pela pessoa segue
    /// o item, e a rolagem segue a linha que estava no alto. Outra busca começa do
    /// zero. Devolve a lista comprida, se for o caso, e se precisa de outro quadro.
    fn relist(
        &mut self,
        listed: &Rc<Listed>,
        row_height: Pixels,
        padding: Pixels,
    ) -> (Option<ListState>, bool) {
        let old = std::mem::replace(&mut self.listed, listed.clone());
        let same_query = self.listed_query == self.query && self.listed_scope == self.scope;
        self.listed_query = self.query.clone();
        if self.listed_scope != self.scope {
            self.listed_scope = self.scope.clone();
            self.scroll.set_offset(Default::default());
            self.chosen = false;
            self.highlighted = None;
        }
        if self.chosen
            && let Some(ix) = self.highlighted
        {
            self.highlighted = listed.follow(&old, ix);
            self.chosen = self.highlighted.is_some();
        }
        let target = self.target.take().and_then(|value| {
            let row = listed.rows.iter().position(|item| item.value == value)?;
            self.highlighted = Some(row);
            self.chosen = true;
            let block = |block: &Block| matches!(block, Block::Item(ix) if *ix == row);
            listed.blocks.iter().position(block)
        });
        self.settle();

        let count = listed.blocks.len();
        // Já comprida, só deixa de ser bem abaixo do limite: uma linha que sai e
        // volta não troca de modo.
        let long = count > VIRTUAL_FROM || (self.long.is_some() && count > VIRTUAL_UNTIL);
        if !long {
            if let Some(long) = self.long.take()
                && same_query
                && !long.at_top()
            {
                let top = long.state.logical_scroll_top();
                let place = listed.follow_child(&old, top.item_ix, top.offset_in_item);
                if let Some(place) = place {
                    self.scroll.scroll_to_top_of_item(place.item_ix);
                }
            }
            if let Some(child) = target {
                self.scroll.scroll_to_item(child);
            }
            return (None, false);
        }
        match &mut self.long {
            Some(long) if same_query => long.replace(&old, listed),
            long => {
                let row_height = long.as_ref().map_or(row_height, |long| long.row_height);
                // Vinha da lista curta, já rolada.
                let place = (long.is_none() && same_query)
                    .then(|| short_place(&self.scroll, padding))
                    .flatten()
                    .and_then(|(child, offset)| listed.follow_child(&old, child, offset));
                *long = Some(LongList::new(count, row_height, place));
            }
        }
        let long = self.long.as_mut().expect("acabou de entrar");
        if let Some(child) = target {
            long.bring(child);
            long.reveal = Some((child, 3));
        }
        let again = long.settle(listed) || target.is_some();
        (Some(long.state.clone()), again)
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
        self.tell(SharedString::default(), None, window, cx);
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
            self.tell(SharedString::default(), None, window, cx);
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

/// Do que entrou em `old` para dar `new`, só o começo que cabe em `max` letras, e
/// onde o cursor fica. `None` se já cabe, ou se nada entrou.
fn fitting(old: &str, new: &str, max: usize) -> Option<(String, usize)> {
    // Uma letra tem pelo menos um byte: o texto curto nem é contado.
    let total = (new.len() > max).then(|| new.chars().count())?;
    let excess = total.checked_sub(max).filter(|excess| *excess > 0)?;
    let pairs = old.chars().zip(new.chars());
    let start: usize = pairs
        .take_while(|(old, new)| old == new)
        .map(|(letter, _)| letter.len_utf8())
        .sum();
    let pairs = old[start..].chars().rev().zip(new[start..].chars().rev());
    let end: usize = pairs
        .take_while(|(old, new)| old == new)
        .map(|(letter, _)| letter.len_utf8())
        .sum();
    let entered = &new[start..new.len() - end];
    if entered.is_empty() {
        return None;
    }
    let keep = entered.chars().count().saturating_sub(excess);
    let kept: String = entered.chars().take(keep).collect();
    let at = start + kept.len();
    Some(([&new[..start], &kept, &new[new.len() - end..]].concat(), at))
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

/// O que uma linha da lista precisa para se montar, com a lista inteira ou só com
/// a parte à vista.
struct ListParts {
    id: ElementId,
    state: Entity<AutocompleteState>,
    listed: Rc<Listed>,
    content: ContentBuilder,
    highlighted: Option<usize>,
    padding_y: f32,
    separator_margin: f32,
    theme: Theme,
    /// Num seletor, o `value` em uso e o que se ouve de cada item.
    picking: Option<(Option<SharedString>, SpokenItem)>,
}

impl ListParts {
    /// Um item para o leitor de tela (`role="option"`): o nome e, num seletor, se é
    /// o que está em uso; fora dele, se é o destacado.
    fn access(&self, row: Stateful<Div>, ix: usize) -> AnyElement {
        let item = &self.listed.rows[ix];
        let (label, selected) = match &self.picking {
            Some((selected, spoken)) => (spoken(item), selected.as_ref() == Some(&item.value)),
            None => {
                let label = match &item.detail {
                    Some(detail) => format!("{}, {detail}", item.label).into(),
                    None => item.label.clone(),
                };
                (label, self.highlighted == Some(ix))
            }
        };
        row.role(Role::ListBoxOption)
            .aria_label(label)
            .aria_selected(selected)
            .a11y_disabled(item.disabled)
            .into_any_element()
    }

    /// O item destacado como descendente ativo do campo (`aria-activedescendant`),
    /// como no [`crate::Combobox`]: o GPUI só o aceita dentro de quem tem o foco, e
    /// este elemento sem desenho responde pelo campo.
    fn active_option(
        &self,
        label: Option<SharedString>,
        window: &Window,
        cx: &App,
    ) -> Option<AnyElement> {
        let ix = self.highlighted.filter(|_| window.is_a11y_active())?;
        let item = self.listed.rows.get(ix)?;
        let input = self.state.read(cx).input.read(cx);
        let focus = input.focus_handle(cx);
        if !focus.is_focused(window) {
            return None;
        }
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
                // Como o campo: sem nome, vale o placeholder; um texto mascarado não
                // se lê.
                .when_some(
                    label.or_else(|| {
                        let placeholder = input.presentation().placeholder().clone();
                        (!placeholder.is_empty()).then_some(placeholder)
                    }),
                    |this, label| this.aria_label(label),
                )
                .when(!input.presentation().is_masked(), |this| {
                    this.aria_value(input.value())
                })
                .aria_expanded(true)
                .child(self.access(option, ix))
                .into_any_element(),
        )
    }

    /// O filho `ix` da lista: um rótulo, um separador ou um item.
    fn element(&self, ix: usize) -> AnyElement {
        let theme = &self.theme;
        match &self.listed.blocks[ix] {
            Block::Label { text, after_group } => group_label(text.clone(), theme)
                .when(*after_group, |this| this.mt(px(6.)))
                .into_any_element(),
            // `mx-2 my-1 h-px bg-border` (a `Separator`; a margem num
            // invólucro, como no Menu).
            Block::Separator => div()
                .px(px(8.))
                .py(px(self.separator_margin))
                .child(Separator::horizontal())
                .into_any_element(),
            Block::Item(ix) => {
                let ix = *ix;
                let item = &self.listed.rows[ix];
                let is_highlighted = self.highlighted == Some(ix);
                let row = item_row(
                    (self.id.clone(), format!("item-{ix}")).into(),
                    is_highlighted,
                    item.disabled,
                    self.padding_y,
                    theme,
                )
                .child((self.content)(item, is_highlighted, theme));
                let row = row.when(!item.disabled, |this| {
                    let hover = self.state.clone();
                    let click = self.state.clone();
                    let press = self.state.clone();
                    let value = item.clone();
                    this.on_mouse_move(move |_, _, cx| {
                        hover.update(cx, |state, cx| state.point_at(ix, cx));
                    })
                    // O campo continua com o foco.
                    .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                        window.prevent_default();
                        press.update(cx, |state, _| state.pressed = Some(value.clone()));
                    })
                    .on_click(move |event, window, cx| {
                        let mouse = matches!(event, ClickEvent::Mouse(_));
                        click.update(cx, |state, cx| state.click(ix, mouse, window, cx));
                    })
                });
                let row = self.access(row, ix);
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
                    None => row,
                }
            }
        }
    }
}

/// Acima de tantos itens, só os de texto mais comprido são medidos.
const MEASURED: usize = 1_000;

/// A linha mais larga da lista aberta, e a largura de cada item já medido: outra
/// busca só mede o que ainda não apareceu.
struct Widest {
    listed: Rc<Listed>,
    width: f32,
    rows: HashMap<AutocompleteItem, f32>,
}

/// A largura da linha mais larga, com cada item montado para medir uma vez só
/// enquanto o popup está aberto.
fn widest_row(
    state: &Entity<AutocompleteState>,
    parts: &ListParts,
    window: &mut Window,
    cx: &mut App,
) -> f32 {
    let mut known = state.update(cx, |state, _| state.widest.take());
    if let Some(mut same) = known.take_if(|known| {
        Rc::ptr_eq(&known.listed, &parts.listed) || known.listed.rows == parts.listed.rows
    }) {
        same.listed = parts.listed.clone();
        let width = same.width;
        state.update(cx, |state, _| state.widest = Some(same));
        return width;
    }
    let mut measured = known.map(|known| known.rows).unwrap_or_default();
    // Itens que chegam novos a cada busca não se acumulam.
    if measured.len() > 4 * MEASURED {
        measured.clear();
    }
    let letters = |ix: &usize| {
        let item = &parts.listed.rows[*ix];
        let detail = item.detail.as_ref().map_or(0, |text| text.len());
        std::cmp::Reverse(item.label.len() + detail)
    };
    let mut rows: Vec<usize> = (0..parts.listed.rows.len()).collect();
    if rows.len() > MEASURED {
        rows.sort_by_key(letters);
        rows.truncate(MEASURED);
    }
    let free = size(AvailableSpace::MaxContent, AvailableSpace::MaxContent);
    let widest = rows.into_iter().map(|ix| {
        let item = &parts.listed.rows[ix];
        if let Some(width) = measured.get(item) {
            return *width;
        }
        let id = ElementId::from((parts.id.clone(), "measured"));
        // `w_full` do item não vale numa medida livre.
        let row = item_row(id, false, false, parts.padding_y, &parts.theme)
            .w_auto()
            .child((parts.content)(item, false, &parts.theme));
        let size = row.into_any_element().layout_as_root(free, window, cx);
        let width = size.width.as_f32();
        measured.insert(item.clone(), width);
        width
    });
    let width = widest.fold(0f32, f32::max).ceil();
    let widest = Widest {
        listed: parts.listed.clone(),
        width,
        rows: measured,
    };
    state.update(cx, |state, _| state.widest = Some(widest));
    width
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
    /// O ícone do começo é um botão: o nome e o que ele faz.
    start_press: Option<(SharedString, ClickHandler)>,
    max_length: Option<usize>,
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
    /// O [`crate::ModelSelector`]: a lista escolhe um valor, e o campo só busca.
    pub(crate) picking: Option<Picking>,
}

/// A lista de um seletor.
pub(crate) struct Picking {
    /// Outra lista (outro provedor): começa do alto.
    pub scope: SharedString,
    /// O `value` em uso.
    pub selected: Option<SharedString>,
    /// O que o leitor de tela ouve de cada item.
    pub spoken: SpokenItem,
}

pub(crate) type SpokenItem = Rc<dyn Fn(&AutocompleteItem) -> SharedString>;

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
    /// A superfície por trás da lista (o desbotado da rolagem); sem ela, a dos
    /// popups.
    pub surface: Option<crate::kit::Hsla>,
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
            start_press: None,
            max_length: None,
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
            picking: None,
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

    /// **Extensão**: o ícone do começo é um botão (a seta de voltar de um passo);
    /// `label` é o nome dele. O campo continua com o foco, ou o recebe de volta.
    pub fn start_button(
        mut self,
        icon: IconName,
        label: impl Into<SharedString>,
        on_click: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Self {
        self.start_addon = Some(icon);
        self.start_press = Some((label.into(), Rc::new(on_click)));
        self
    }

    /// `maxlength` do campo, em letras: do texto digitado ou colado, só entra o
    /// que cabe. Cortar recomeça o desfazer. [`AutocompleteState::set_value`]
    /// passa do limite, como o `value` no navegador.
    pub fn max_length(mut self, letters: usize) -> Self {
        self.max_length = Some(letters);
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
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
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
            max_length: self.max_length,
            keep_text: self.picking.is_some(),
        };
        let row_children: Vec<usize> = blocks
            .iter()
            .enumerate()
            .filter_map(|(child, block)| matches!(block, Block::Item(_)).then_some(child))
            .collect();
        let listeners = Rc::new(Listeners {
            select: self.on_select.take(),
            value: self.on_value_change.take(),
        });
        // Quem segura os avisos é o elemento: fora da tela, eles se vão.
        window
            .use_keyed_state((self.id.clone(), "listeners"), cx, |_, _| None)
            .update(cx, |kept, _| *kept = Some(listeners.clone()));
        if config.max_length.is_some() || state.read(cx).config.max_length.is_some() {
            let input = state.read(cx).input.clone();
            // Compondo, vale o texto de antes: é a ele que o corte compara.
            let shown = input.update(cx, |input, _| {
                input.set_max_length(config.max_length);
                (!input.is_composing()).then(|| input.value())
            });
            if let Some(shown) = shown {
                state.update(cx, |state, _| state.shown = shown);
            }
        }
        let listed = Rc::new(Listed { rows, blocks });
        let scope = self.picking.as_ref().map(|picking| picking.scope.clone());
        let scope = scope.unwrap_or_default();
        let padding = self.inline.as_ref().map_or(4., |list| list.padding);
        let padding_y = self.inline.as_ref().map_or(4., |list| list.item_padding_y);
        let (long, again) = state.update(cx, |state, _| {
            state.row_children = row_children;
            state.config = config;
            state.scope = scope;
            state.listeners = Rc::downgrade(&listeners);
            if config.disabled {
                state.open = false;
            }
            state.relist(&listed, px((20. + 2. * padding_y).max(28.)), px(padding))
        });
        if again {
            window.request_animation_frame();
        }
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
        let separator_margin = self
            .inline
            .as_ref()
            .map_or(4., |list| list.separator_margin);
        let parts = ListParts {
            id: self.id.clone(),
            state: state.clone(),
            listed: listed.clone(),
            content: self.content.clone(),
            highlighted,
            padding_y,
            separator_margin,
            theme,
            picking: (self.picking.as_ref())
                .map(|picking| (picking.selected.clone(), picking.spoken.clone())),
        };
        let active = (listing && !self.disabled)
            .then(|| parts.active_option(self.accessibility_label.clone(), window, cx))
            .flatten();
        let has_rows = !listed.blocks.is_empty();
        let (list_padding, list_max, surface, gutter, bar_top) = match &self.inline {
            Some(list) => (
                list.padding,
                list.max_height,
                list.surface.unwrap_or(theme.popover),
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
        // A largura do popup acompanha a linha mais larga, que na lista comprida pode
        // não estar montada: uma peça sem altura a ocupa.
        // Só com o popup aberto: fechado, a próxima abertura mede de novo.
        let measures = open && !inline && !self.disabled;
        if !measures && state.read(cx).widest.is_some() {
            state.update(cx, |state, _| state.widest = None);
        }
        let widest = (long.is_some() && measures).then(|| {
            let widest = widest_row(&state, &parts, window, cx);
            div()
                .h_0()
                .flex_shrink_0()
                .w(px(widest + 2. * list_padding + gutter)) // gpui: a linha mais larga, o respiro da lista e a barra
        });
        let list = has_rows.then(|| {
            div()
                .id((self.id.clone(), "list"))
                .role(Role::ListBox)
                .flex()
                .flex_col()
                .min_h_0()
                .when(long.is_some(), |this| this.h(px(list_max)))
                .children(widest)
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
                        .surface(surface)
                        .map(|area| match &long {
                            // A caixa tem altura própria; a lista a ocupa.
                            Some(long) => area
                                .variable_list(long, move |ix, _, _| parts.element(ix))
                                .known_heights(),
                            None => area
                                .max_height(list_max)
                                .children((0..listed.blocks.len()).map(|ix| parts.element(ix))),
                        })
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
            .access(InputAccess {
                role: active.is_none().then_some(Role::EditableComboBox),
                expanded: Some(listing),
            })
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
        let press = self.start_press.take();
        let addon = self.start_addon.map(|icon| {
            if let Some((label, on_click)) = press {
                let focus = state.clone();
                // O botão de 28 px centrado onde estaria o ícone. O campo não perde
                // o foco no aperto, nem com o que o clique troca.
                let left = if sm {
                    START_ADDON_LEFT.1
                } else {
                    START_ADDON_LEFT.0
                };
                return div()
                    .absolute()
                    .top_0()
                    .bottom_0()
                    .left(px(left - 2. + 8. - 14.)) // gpui: o centro do ícone menos meio botão
                    .flex()
                    .items_center()
                    .capture_any_mouse_down(|_, window, _| window.prevent_default())
                    .child(
                        Button::new((self.id.clone(), "start"))
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::IconSm)
                            .icon(icon)
                            .accessibility_label(label)
                            .disabled(self.disabled)
                            .on_click(move |_, window, cx| {
                                // Pelo teclado, o foco estava no botão, que pode sumir.
                                focus.update(cx, |state, cx| state.focus(window, cx));
                                on_click(window, cx);
                            }),
                    );
            }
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
        .children(active)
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
