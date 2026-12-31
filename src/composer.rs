//! Composer — `apps/ui/registry/default/ui/composer.tsx` do coss ui, com o
//! comportamento de `apps/ui/registry/default/lib/composer-editor.ts`,
//! `apps/ui/registry/default/hooks/use-composer-editor.ts`,
//! `apps/ui/registry/default/lib/composer-document.ts`,
//! `apps/ui/registry/default/lib/composer-query.ts` e
//! `apps/ui/registry/default/lib/composer-clipboard.ts` (copiar e colar com os
//! tokens: o `TextareaState` do `gpui-base`).
//!
//! A edição (texto, cursor, seleção, desfazer, área de transferência e os
//! tokens atômicos das menções) vem do `TextareaState` do `gpui-base`, o mesmo
//! do [`crate::Textarea`]. Este módulo põe por cima a moldura, a rolagem, as
//! ações, o envio e as sugestões do original:
//!
//! | Parte do coss | Peça portada usada |
//! |---|---|
//! | moldura (`border-input`, anel, reflexo, `opacity-64`) | `field::frame_with_radius` |
//! | `ScrollArea` do rascunho e da lista | [`crate::ScrollArea`] |
//! | `ComposerPopup` (`rounded-lg border bg-popover shadow-lg/5`) | `style::popup_surface` + `popup::SidePopup` |
//! | botões das ações e do envio | [`crate::Button`] |
//!
//! Classes por parte (as que o código não traz escritas):
//!
//! | Classe | Aqui |
//! |---|---|
//! | **Layout adaptativo** `data-[layout=adaptive]:grid data-[layout=adaptive]:grid-cols-[auto_minmax(0,1fr)_auto] data-[layout=adaptive]:items-center data-[layout=adaptive]:data-multiline:grid-rows-[minmax(0,1fr)_auto]` | uma linha flex (`compact`): ações do início, campo, ações do fim; com várias linhas, campo em cima e ações embaixo |
//! | `data-[layout=adaptive]:not-data-multiline:px-[calc(--spacing(2)-1px)]` | `adaptive_padding_x` = 7 |
//! | `data-[layout=adaptive]:not-data-multiline:pt-[calc(var(--composer-padding)-1px)]` | `.pt(px(self.padding - 1.))` |
//! | `in-data-[layout=adaptive]:col-start-2 in-data-[layout=adaptive]:row-start-1 in-[[data-layout=adaptive][data-multiline]]:col-span-full in-[[data-layout=adaptive][data-multiline]]:col-start-1 in-[[data-layout=adaptive][data-multiline]]:self-stretch` | posição do campo nas duas formas |
//! | `in-[[data-layout=adaptive]:not([data-multiline])]:rounded-none rounded-t-[inherit]` | a rolagem do rascunho segue o raio de cima da moldura |
//! | `in-[[data-layout=adaptive]:not([data-multiline])]:px-1` | campo de uma linha com 4 px dos lados (`compact`) |
//! | `in-data-[layout=adaptive]:col-span-full in-data-[layout=adaptive]:row-start-2 in-[[data-layout=adaptive]:not([data-multiline])]:contents shrink-0` (ações) | ações embaixo; numa linha, cada grupo vira uma coluna da linha |
//! | `in-[[data-layout=adaptive]:not([data-multiline])]:row-start-1 in-[[data-layout=adaptive]:not([data-multiline])]:col-start-1 in-[[data-layout=adaptive]:not([data-multiline])]:me-2` (grupo do início) | `ActionGroup::render(compact)`: `mr(margin)`, 8 px por padrão |
//! | `in-[[data-layout=adaptive]:not([data-multiline])]:col-start-3 in-[[data-layout=adaptive]:not([data-multiline])]:ms-2` (grupo do fim) | `ml(margin)` |
//! | **Campo** `field-sizing-content resize-none whitespace-pre-wrap wrap-anywhere bg-transparent` | `Textarea` do `gpui-base`: cresce com o texto, sem alça, quebra em qualquer ponto |
//! | `min-h-[calc(var(--composer-min-rows,1)*1lh+--spacing(2))] md:min-h-[calc(var(--composer-min-rows,2)*1lh+--spacing(2))] md:in-data-[layout=adaptive]:min-h-[calc(var(--composer-min-rows,1)*1lh+--spacing(2))]` | `min_rows × LINE_HEIGHT + 2 × INPUT_PADDING_Y` |
//! | `placeholder:text-muted-foreground/72 data-empty:before:pointer-events-none data-empty:before:absolute data-empty:before:text-muted-foreground/72 data-empty:before:content-[attr(data-placeholder)]` | `field::placeholder_color` no placeholder do `Textarea` |
//! | `[--composer-scroll-padding:var(--composer-padding)] in-[[data-layout=adaptive]:not([data-multiline])]:[--composer-scroll-padding:0px]` | `scroll_padding` (0 com `compact`) |
//! | `h-auto! **:data-[slot=scroll-area-viewport]:h-auto! **:data-[slot=scroll-area-viewport]:min-h-0 **:data-[slot=scroll-area-viewport]:pb-0!` | a rolagem do rascunho tem a altura do texto |
//! | `**:data-[slot=scroll-area-viewport]:max-h-[min(var(--composer-max-height,calc(var(--composer-max-rows,8)*var(--composer-line-height,1lh)+var(--composer-input-padding,--spacing(2))+var(--composer-scroll-padding))),50dvh)]` | `max_height`: `max_rows × LINE_HEIGHT + 2 × INPUT_PADDING_Y + scroll_padding`, limitado a metade da janela |
//! | `**:data-[slot=scroll-area-content]:pt-[max(0px,calc(var(--composer-scroll-padding)-1px))]` | `.pt(px((scroll_padding - 1.).max(0.)))` |
//! | `after:content-['206000a0']` | o `Textarea` já mostra a linha vazia do fim |
//! | **Tokens** `wrap-break-word align-baseline data-[variant=default]:font-medium` | menção: texto em `font-medium` na linha do texto |
//! | `data-[variant=chip]:box-decoration-clone data-[variant=chip]:rounded-md data-[variant=chip]:bg-accent data-[variant=chip]:px-1.5 data-[variant=chip]:py-px data-[variant=chip]:text-accent-foreground` | `ComposerToken` `Chip` |
//! | `[&_[data-slot=composer-token-icon]:empty]:hidden [&_[data-slot=composer-token-icon]>svg]:size-3.5 [&>svg]:inline-block [&>svg]:align-[-0.125em]` | ícone do token de 14 px, só quando há ícone |
//! | **Popup** `z-50 w-(--anchor-width) max-h-(--available-height) max-w-(--available-width) text-popover-foreground` | `popup_surface` na largura da moldura (`.w(px(width))`), dentro do posicionador com `Flip` (altura disponível) |
//! | reflexo do popup `before:inset-0 before:rounded-[calc(var(--radius-lg)-1px)] before:shadow-[0_1px_--theme(--color-black/4%)] dark:before:shadow-[0_-1px_--theme(--color-white/6%)]` | `popup_surface` (`edge_highlight`) |
//! | `data-ending-style:invisible` | o popup sai da árvore ao fechar |
//! | **Moldura** (estados, de `field::frame_with_radius`): `has-[[data-slot=composer-input]:focus-visible]:border-ring has-[[data-slot=composer-input]:focus-visible]:ring-[3px] has-[[data-slot=composer-input]:focus-visible]:shadow-none` (foco), `has-aria-invalid:border-destructive/36 aria-invalid:border-destructive/36 has-[[data-slot=composer-input]:focus-visible]:has-aria-invalid:border-destructive/64 has-[[data-slot=composer-input]:focus-visible]:has-aria-invalid:ring-destructive/16 dark:aria-invalid:ring-destructive/24 dark:has-aria-invalid:ring-destructive/24 has-aria-invalid:shadow-none aria-invalid:shadow-none` (inválido), `data-disabled:shadow-none data-disabled:cursor-default` (desabilitado), `dark:bg-input/32`, o reflexo `before:rounded-[calc(var(--composer-radius)-1px)] not-data-disabled:not-has-[[data-slot=composer-input]:focus-visible]:not-has-aria-invalid:before:shadow-[0_1px_--theme(--color-black/4%)] dark:not-data-disabled:not-has-[[data-slot=composer-input]:focus-visible]:not-has-aria-invalid:before:shadow-[0_-1px_--theme(--color-white/6%)]` | `FrameState` (foco, inválido, desabilitado) |
//! | `[--composer-max-rows:4] md:[--composer-max-rows:8]` | `max_rows` padrão 8 (desktop) |
//! | **Lista** `*:data-[slot=scroll-area-viewport]:max-h-64 *:data-[slot=scroll-area-viewport]:min-h-0 not-empty:scroll-py-1 in-data-has-overflow-y:pe-3` | `ScrollArea` com `max_height(256.)`, `content_padding(4.)` e `scrollbar_gutter` |
//! | `data-highlighted:bg-accent data-highlighted:text-accent-foreground data-disabled:pointer-events-none data-disabled:opacity-64` (item) | item destacado e desabilitado |
//! | `empty:m-0 empty:p-0` (rótulo do grupo) | rótulo só aparece com texto |
//! | `[data-slot="composer-token-renderer"]` e `[data-composer-token]` (o editor acha os tokens no DOM) | tokens atômicos do `TextareaState` |
//! | `[data-slot="composer"]` e `min-height` (`composer-editor.ts` lê a altura mínima da moldura) | `min_rows` |
//! | `[data-slot="composer-input"]` | seletor de foco da moldura (`has-[[data-slot=composer-input]:focus-visible]`): o anel acende com o foco do campo |
//!
//! O rascunho é o `ComposerState` (uma entidade): em vez do `value` controlado
//! do React, leia [`ComposerState::value`] e troque com
//! [`ComposerState::set_value`]; [`Composer::on_value_change`] avisa cada
//! edição.
//!
//! ```ignore
//! let draft = window.use_keyed_state("draft", cx, |window, cx| ComposerState::new(window, cx));
//! Composer::new(&draft)
//!     .on_submit(move |value, window, cx| { /* enviar composer_text(value) */ })
//!     .input(ComposerInput::new().placeholder("Write a message…"))
//!     .actions(ComposerActions::new().group(
//!         ComposerActionGroup::new().align(ActionAlign::End).child(ComposerSubmit::new(
//!             &draft,
//!             Button::new("send").size(ButtonSize::Icon).icon(IconName::ArrowUp),
//!         )),
//!     ));
//! ```

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::ops::Range;
use std::rc::Rc;

use crate::button::Button;
#[allow(unused_imports)]
use crate::engine::prelude::*;
use crate::field::{FrameState, frame_with_radius};
use crate::icon::{Icon, IconName};
use crate::input::sync_state;
use crate::kit::base::input::{
    Enter, Escape, IndentInline, InlineToken, InlineTokenContext, InputContent, InputEvent,
    MoveDown, MoveUp, Redo, Textarea as BaseTextarea, TextareaState, Undo,
};
use crate::kit::{
    Animation, AnimationExt as _, AnyElement, App, AppContext as _, Bounds, Context, Div,
    ElementId, Entity, FocusHandle, Focusable as _, FontWeight, InteractiveElement, IntoElement,
    MouseButton, ParentElement, Pixels, RenderOnce, Role, ScrollHandle, SharedString,
    StatefulInteractiveElement as _, Styled, Subscription, Window, canvas, div, point,
    prelude::FluentBuilder as _, px,
};
use crate::popup::{Align, Side, SidePopup};
use crate::scroll_area::ScrollArea;
use crate::style::{TRANSITION, ease, popup_surface, shadow_lg};
use crate::theme::{ActiveTheme, over, radius, with_alpha};

// ---------------------------------------------------------------------------
// Rascunho
// ---------------------------------------------------------------------------

/// `type` de um token do rascunho.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ComposerTokenType {
    #[default]
    Mention,
    Action,
}

/// `ComposerTokenPart`: uma menção ou ação escolhida na lista.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct ComposerTokenPart {
    pub token_type: ComposerTokenType,
    pub id: SharedString,
    pub label: SharedString,
    pub trigger: SharedString,
    pub kind: Option<SharedString>,
    pub data: Option<SharedString>,
    pub text: Option<SharedString>,
}

impl ComposerTokenPart {
    /// O texto do token em `getComposerText`: `text` ou o gatilho e o rótulo
    /// (`@Sam Rivera`).
    pub fn plain_text(&self) -> String {
        match &self.text {
            Some(text) => text.to_string(),
            None => format!("{}{}", self.trigger, self.label),
        }
    }
}

/// `ComposerPart`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ComposerPart {
    Text(SharedString),
    Token(ComposerTokenPart),
}

/// `ComposerValue`: o rascunho estruturado.
pub type ComposerValue = Vec<ComposerPart>;

/// `getComposerText`: o rascunho como texto.
pub fn composer_text(value: &[ComposerPart]) -> String {
    value
        .iter()
        .map(|part| match part {
            ComposerPart::Text(text) => text.to_string(),
            ComposerPart::Token(token) => token.plain_text(),
        })
        .collect()
}

/// `ComposerChangeDetails.reason`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ComposerChangeReason {
    Input,
    /// Escolha de uma sugestão.
    Selection,
    /// Desfazer ou refazer.
    History,
    Reset,
}

// ---------------------------------------------------------------------------
// Sugestões
// ---------------------------------------------------------------------------

/// `type` de um item da lista.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ComposerItemType {
    #[default]
    Mention,
    Action,
    /// Troca a busca pelo `text` do item (ou o rótulo) como texto comum.
    Text,
}

/// `ComposerItemValue`.
#[derive(Clone, Debug, PartialEq)]
pub struct ComposerItemValue {
    pub id: SharedString,
    pub label: SharedString,
    pub disabled: bool,
    pub description: Option<SharedString>,
    pub icon: Option<IconName>,
    pub item_type: ComposerItemType,
    pub kind: Option<SharedString>,
    pub data: Option<SharedString>,
    pub text: Option<SharedString>,
}

impl ComposerItemValue {
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            disabled: false,
            description: None,
            icon: None,
            item_type: ComposerItemType::Mention,
            kind: None,
            data: None,
            text: None,
        }
    }

    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    pub fn kind(mut self, kind: impl Into<SharedString>) -> Self {
        self.kind = Some(kind.into());
        self
    }

    pub fn item_type(mut self, item_type: ComposerItemType) -> Self {
        self.item_type = item_type;
        self
    }

    pub fn text(mut self, text: impl Into<SharedString>) -> Self {
        self.text = Some(text.into());
        self
    }

    pub fn data(mut self, data: impl Into<SharedString>) -> Self {
        self.data = Some(data.into());
        self
    }

    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

/// `status` de um gatilho.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TriggerStatus {
    #[default]
    Ready,
    Loading,
    Error,
}

type ItemFilter = Rc<dyn Fn(&ComposerItemValue, &str) -> bool>;

/// `filter` de um gatilho.
#[derive(Clone, Default)]
pub enum ComposerFilter {
    /// O rótulo contém a busca, sem diferenciar caixa nem acentos.
    #[default]
    Contains,
    /// `filter: null`: os itens já vêm filtrados.
    None,
    Custom(ItemFilter),
}

/// `ComposerTrigger`: uma fonte de sugestões.
#[derive(Clone)]
pub struct ComposerTrigger {
    pub character: SharedString,
    pub items: Vec<ComposerItemValue>,
    pub filter: ComposerFilter,
    pub items_for: Option<SharedString>,
    pub query_key: Option<SharedString>,
    pub show_empty: bool,
    pub max_query_length: Option<usize>,
    pub status: TriggerStatus,
}

impl ComposerTrigger {
    pub fn new(character: impl Into<SharedString>, items: Vec<ComposerItemValue>) -> Self {
        Self {
            character: character.into(),
            items,
            filter: ComposerFilter::Contains,
            items_for: None,
            query_key: None,
            show_empty: false,
            max_query_length: None,
            status: TriggerStatus::Ready,
        }
    }

    /// `filter: null`.
    pub fn prefiltered(mut self) -> Self {
        self.filter = ComposerFilter::None;
        self
    }

    pub fn filter(mut self, filter: impl Fn(&ComposerItemValue, &str) -> bool + 'static) -> Self {
        self.filter = ComposerFilter::Custom(Rc::new(filter));
        self
    }

    pub fn items_for(mut self, query: Option<impl Into<SharedString>>) -> Self {
        self.items_for = query.map(Into::into);
        self
    }

    pub fn query_key(mut self, key: Option<impl Into<SharedString>>) -> Self {
        self.query_key = key.map(Into::into);
        self
    }

    pub fn show_empty(mut self, show: bool) -> Self {
        self.show_empty = show;
        self
    }

    pub fn max_query_length(mut self, length: usize) -> Self {
        self.max_query_length = Some(length);
        self
    }

    pub fn status(mut self, status: TriggerStatus) -> Self {
        self.status = status;
        self
    }
}

/// `ComposerQuery`: a busca ativa depois de um gatilho.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ComposerQuery {
    pub character: SharedString,
    pub text: SharedString,
    /// Identidade opaca da busca (texto e posição); não interprete.
    pub key: SharedString,
}

/// `useComposerFilter`: comparações sem caixa e sem acentos, como o
/// `Intl.Collator` com `sensitivity: "base"` do Base UI.
pub mod filter {
    /// Minúsculas sem os acentos latinos comuns.
    pub fn fold(text: &str) -> String {
        text.chars()
            .flat_map(char::to_lowercase)
            .map(base_letter)
            .collect()
    }

    fn base_letter(c: char) -> char {
        match c {
            'à'..='å' | 'ā' | 'ă' | 'ą' => 'a',
            'ç' | 'ć' | 'ĉ' | 'ċ' | 'č' => 'c',
            'ď' | 'đ' => 'd',
            'è'..='ë' | 'ē' | 'ĕ' | 'ė' | 'ę' | 'ě' => 'e',
            'ĝ' | 'ğ' | 'ġ' | 'ģ' => 'g',
            'ĥ' | 'ħ' => 'h',
            'ì'..='ï' | 'ĩ' | 'ī' | 'ĭ' | 'į' | 'ı' => 'i',
            'ĵ' => 'j',
            'ķ' => 'k',
            'ĺ' | 'ļ' | 'ľ' | 'ŀ' | 'ł' => 'l',
            'ñ' | 'ń' | 'ņ' | 'ň' => 'n',
            'ò'..='ö' | 'ø' | 'ō' | 'ŏ' | 'ő' => 'o',
            'ŕ' | 'ŗ' | 'ř' => 'r',
            'ś' | 'ŝ' | 'ş' | 'š' => 's',
            'ţ' | 'ť' | 'ŧ' => 't',
            'ù'..='ü' | 'ũ' | 'ū' | 'ŭ' | 'ů' | 'ű' | 'ų' => 'u',
            'ŵ' => 'w',
            'ý' | 'ÿ' | 'ŷ' => 'y',
            'ź' | 'ż' | 'ž' => 'z',
            c => c,
        }
    }

    pub fn contains(text: &str, query: &str) -> bool {
        fold(text).contains(&fold(query))
    }

    pub fn starts_with(text: &str, query: &str) -> bool {
        fold(text).starts_with(&fold(query))
    }

    pub fn ends_with(text: &str, query: &str) -> bool {
        fold(text).ends_with(&fold(query))
    }
}

/// Busca ativa com a posição no texto (`ActiveQuery`).
#[derive(Clone, Debug, PartialEq)]
struct ActiveQuery {
    character: SharedString,
    text: SharedString,
    key: SharedString,
    /// Bytes do texto do campo: do gatilho ao fim da palavra no cursor.
    range: Range<usize>,
    space_after: bool,
}

impl ActiveQuery {
    fn public(&self) -> ComposerQuery {
        ComposerQuery {
            character: self.character.clone(),
            text: self.text.clone(),
            key: self.key.clone(),
        }
    }
}

/// `\p{Zs}`.
fn is_space_separator(c: char) -> bool {
    matches!(
        c,
        ' ' | '\u{a0}' | '\u{1680}' | '\u{2000}'
            ..='\u{200a}' | '\u{202f}' | '\u{205f}' | '\u{3000}'
    )
}

/// `[\p{L}\p{M}\p{N}_.’'+-]`.
fn is_query_char(c: char) -> bool {
    c.is_alphanumeric()
        || matches!(
            c,
            '\u{300}'..='\u{36f}' | '_' | '.' | '’' | '\'' | '+' | '-'
        )
}

/// `getComposerQuery` de `lib/composer-query.ts`, sobre um trecho de texto
/// (o nó de texto do original) com o cursor em `caret` (bytes).
fn composer_query(
    text: &str,
    caret: usize,
    triggers: &[SharedString],
) -> Option<(SharedString, String, Range<usize>, bool)> {
    let mut found: Option<(usize, &SharedString)> = None;
    for trigger in triggers {
        if trigger.is_empty() || trigger.len() > caret {
            continue;
        }
        if let Some(index) = text[..caret].rfind(trigger.as_ref())
            && found.is_none_or(|(start, _)| index > start)
        {
            found = Some((index, trigger));
        }
    }
    let (start, character) = found?;
    if start > 0
        && !text[..start]
            .chars()
            .next_back()
            .is_some_and(char::is_whitespace)
    {
        return None;
    }
    let before = &text[start + character.len()..caret];
    if before.starts_with(char::is_whitespace) {
        return None;
    }
    if !before
        .chars()
        .all(|c| is_query_char(c) || is_space_separator(c))
    {
        return None;
    }
    // Completa a palavra no cursor sem avançar no texto seguinte.
    let suffix_len: usize = text[caret..]
        .chars()
        .take_while(|c| is_query_char(*c))
        .map(char::len_utf8)
        .sum();
    let mut query = String::new();
    let mut last_space = false;
    for c in before
        .chars()
        .chain(text[caret..caret + suffix_len].chars())
    {
        if is_space_separator(c) {
            if !last_space {
                query.push(' ');
            }
            last_space = true;
        } else {
            query.push(c);
            last_space = false;
        }
    }
    let space_after = suffix_len == 0 && before.chars().next_back().is_some_and(is_space_separator);
    Some((
        character.clone(),
        query.trim().to_string(),
        start..caret + suffix_len,
        space_after,
    ))
}

/// `continuesPastQuery`: o nome continua depois da palavra digitada.
fn continues_past_query(label: &str, query: &str) -> bool {
    let normalize = |text: &str| {
        let folded = filter::fold(text);
        folded.split_whitespace().collect::<Vec<_>>().join(" ")
    };
    format!(" {}", normalize(label)).contains(&format!(" {} ", normalize(query)))
}

/// `getFilteredItems`.
fn filtered_items(
    trigger: Option<&ComposerTrigger>,
    query: Option<&ActiveQuery>,
) -> Vec<ComposerItemValue> {
    let (Some(trigger), Some(query)) = (trigger, query) else {
        return Vec::new();
    };
    if trigger.status != TriggerStatus::Ready
        || trigger
            .items_for
            .as_ref()
            .is_some_and(|items_for| *items_for != query.text)
        || trigger
            .query_key
            .as_ref()
            .is_some_and(|key| *key != query.key)
    {
        return Vec::new();
    }
    match &trigger.filter {
        ComposerFilter::None => trigger.items.clone(),
        ComposerFilter::Contains => trigger
            .items
            .iter()
            .filter(|item| filter::contains(&item.label, &query.text))
            .cloned()
            .collect(),
        ComposerFilter::Custom(filter) => trigger
            .items
            .iter()
            .filter(|item| filter(item, &query.text))
            .cloned()
            .collect(),
    }
}

// ---------------------------------------------------------------------------
// Estado
// ---------------------------------------------------------------------------

/// Quando o Enter envia (`submitOnEnter`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SubmitOnEnter {
    #[default]
    Always,
    /// Só com ponteiro fino (`pointer: fine`); no desktop é sempre.
    Desktop,
    /// O Enter quebra a linha.
    Never,
}

type SubmitHandler = Rc<dyn Fn(&ComposerValue, &mut Window, &mut App)>;
type ValueChangeHandler = Rc<dyn Fn(&ComposerValue, ComposerChangeReason, &mut Window, &mut App)>;
type QueryChangeHandler = Rc<dyn Fn(Option<&ComposerQuery>, &mut Window, &mut App)>;
type ActionHandler = Rc<dyn Fn(&ComposerItemValue, &ComposerQuery, &mut Window, &mut App)>;
type TokenRenderer = Rc<dyn Fn(&ComposerTokenPart, &mut Window, &mut App) -> AnyElement>;

/// Propriedades do [`Composer`] repassadas ao estado a cada quadro.
#[derive(Clone, Default)]
struct Props {
    triggers: Vec<ComposerTrigger>,
    disabled: bool,
    read_only: bool,
    submit_disabled: bool,
    allow_empty: bool,
    submit_on_enter: SubmitOnEnter,
    submit_on_empty_suggestions: bool,
    plain_text: bool,
    on_submit: Option<SubmitHandler>,
    on_value_change: Option<ValueChangeHandler>,
    on_query_change: Option<QueryChangeHandler>,
    on_action: Option<ActionHandler>,
}

/// O rascunho e o editor de um [`Composer`] (o `ComposerEditorProvider` e o
/// `useComposerEditor` do original). Guarde-o com `use_keyed_state` ou num
/// campo da view.
pub struct ComposerState {
    input: Entity<TextareaState>,
    /// Tokens no texto do campo, pela chave do `InlineToken`.
    tokens: Rc<RefCell<HashMap<SharedString, ComposerTokenPart>>>,
    next_token: u64,
    default_value: ComposerValue,
    value: ComposerValue,
    query: Option<ActiveQuery>,
    dismissed: Option<SharedString>,
    highlighted: Option<SharedString>,
    published_query: Option<ComposerQuery>,
    pending_reason: Option<ComposerChangeReason>,
    props: Props,
    list_scroll: ScrollHandle,
    /// Um texto ditado acabou de entrar.
    spoken: Option<Spoken>,
    _subscriptions: Vec<Subscription>,
}

impl ComposerState {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let input = cx.new(|cx| {
            TextareaState::new(window, cx)
                .auto_grow(2, crate::textarea::MAX_ROWS)
                .submit_on_enter(true)
        });
        let subscriptions = vec![
            cx.observe_in(&input, window, |this, _, window, cx| this.sync(window, cx)),
            cx.subscribe_in(&input, window, |this, _, event, window, cx| match event {
                InputEvent::PressEnter { shift: false, .. } => {
                    if this.props.submit_on_enter != SubmitOnEnter::Never {
                        this.submit(window, cx);
                    }
                }
                InputEvent::Focus => this.update_query(window, cx),
                InputEvent::Blur => {
                    this.dismissed = None;
                    this.set_query(None, window, cx);
                }
                _ => {}
            }),
        ];
        Self {
            input,
            tokens: Rc::default(),
            next_token: 0,
            default_value: Vec::new(),
            value: Vec::new(),
            query: None,
            dismissed: None,
            highlighted: None,
            published_query: None,
            pending_reason: None,
            props: Props::default(),
            list_scroll: ScrollHandle::new(),
            spoken: None,
            _subscriptions: subscriptions,
        }
    }

    /// `defaultValue`: o rascunho inicial, ao qual [`Self::reset`] volta.
    pub fn default_value(
        mut self,
        value: ComposerValue,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        self.default_value = value.clone();
        self.set_value(value, window, cx);
        self
    }

    /// O estado de texto do `gpui-base` por baixo (foco, cursor, seleção).
    pub fn input(&self) -> &Entity<TextareaState> {
        &self.input
    }

    pub fn focus_handle(&self, cx: &App) -> FocusHandle {
        self.input.read(cx).focus_handle(cx)
    }

    pub fn focus(&self, window: &mut Window, cx: &mut App) {
        self.input.update(cx, |input, cx| input.focus(window, cx));
    }

    /// O rascunho atual (`value`).
    pub fn value(&self) -> &ComposerValue {
        &self.value
    }

    /// `getComposerText(value)`.
    pub fn text(&self) -> String {
        composer_text(&self.value)
    }

    /// `isEmpty`.
    pub fn is_empty(&self) -> bool {
        self.text().is_empty()
    }

    pub fn is_disabled(&self) -> bool {
        self.props.disabled
    }

    pub fn is_read_only(&self) -> bool {
        self.props.read_only
    }

    /// `canSubmit`: a regra de envio, comum ao Enter e ao [`ComposerSubmit`].
    pub fn can_submit(&self) -> bool {
        !self.props.disabled
            && !self.props.read_only
            && !self.props.submit_disabled
            && (self.props.allow_empty || !self.text().trim().is_empty())
    }

    /// `status` do gatilho da busca ativa.
    pub fn status(&self) -> TriggerStatus {
        self.active_trigger()
            .map_or(TriggerStatus::Ready, |trigger| trigger.status)
    }

    /// `suggestions.query`: a busca ativa (`None` sem gatilho no cursor ou
    /// com a lista dispensada). Com [`ComposerTrigger::prefiltered`], o app
    /// filtra por ela no próprio quadro, sem esperar o `on_query_change`.
    pub fn query(&self) -> Option<ComposerQuery> {
        self.query.as_ref().map(ActiveQuery::public)
    }

    /// `dismissSuggestions`: fecha a lista até a busca mudar; `false` se ela
    /// já estava fechada. O campo já faz isto no Esc: é para quem recebe a
    /// tecla antes dele (o `on_cancel` do [`crate::MediaComposer`]).
    pub fn dismiss_suggestions(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        self.key_escape(window, cx)
    }

    /// Troca o rascunho (o `value` controlado). Não chama `on_value_change`,
    /// fecha as sugestões e recomeça o histórico de desfazer.
    pub fn set_value(&mut self, value: ComposerValue, window: &mut Window, cx: &mut Context<Self>) {
        let content = self.content_for(&value);
        self.value = self.read_content(&content);
        self.spoken = None;
        self.input
            .update(cx, |input, cx| input.set_value(content, window, cx));
        self.dismissed = None;
        self.set_query(None, window, cx);
        cx.notify();
    }

    /// Extensão (não existe no coss ui): põe no fim do rascunho o que a pessoa
    /// ditou, separado por um espaço. As palavras entram uma a uma; as que já se
    /// viam pelo [`Composer::speech`] ficam onde estão.
    pub fn insert_spoken(&mut self, text: &str, window: &mut Window, cx: &mut Context<Self>) {
        let text = text.trim();
        if text.is_empty() {
            return;
        }
        let locked = self.props.read_only;
        let before = self.input.read(cx).value().to_string();
        // Uma edição como as outras: o desfazer a tira, e o cursor fica depois dela.
        self.input.update(cx, |input, cx| {
            // Ditando, o campo está travado, e travado ele não guarda o que muda: a
            // edição apagaria o histórico.
            input.set_readonly(false, cx);
            input.set_selected_range(before.len()..before.len(), cx);
            input.insert(format!("{}{text}", speech_gap(&before)), window, cx);
            input.set_readonly(locked, cx);
        });
        let content = self.input.read(cx).content();
        self.value = self.read_content(&content);
        // O texto do `LiveTranscript` não tem as etiquetas das menções: com elas, o
        // que foi ditado aparece de uma vez.
        let plain = !self
            .value
            .iter()
            .any(|part| matches!(part, ComposerPart::Token(_)));
        self.spoken = plain.then(|| Spoken {
            from: before.len(),
            progress: Rc::default(),
        });
        self.notify_change(ComposerChangeReason::Input, window, cx);
        cx.notify();
    }

    /// Esvazia o rascunho (o `setValue([])` dos exemplos depois do envio).
    pub fn clear(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.set_value(Vec::new(), window, cx);
    }

    /// `reset()`: volta ao `defaultValue` e avisa com `reason: Reset`.
    pub fn reset(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let value = self.default_value.clone();
        self.set_value(value, window, cx);
        self.notify_change(ComposerChangeReason::Reset, window, cx);
    }

    /// `submit()`: envia se a regra deixar.
    pub fn submit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.can_submit() {
            return;
        }
        // Ninguém envia o que ainda não viu: com palavras ditadas por aparecer, este
        // gesto mostra todas, e o próximo envia.
        if self
            .spoken
            .take()
            .is_some_and(|spoken| spoken.progress.unseen.get())
        {
            cx.notify();
            return;
        }
        self.dismiss(window, cx);
        if let Some(on_submit) = self.props.on_submit.clone() {
            let value = self.value.clone();
            window.defer(cx, move |window, cx| on_submit(&value, window, cx));
        }
    }

    /// `insertTrigger(character)`: põe o gatilho no cursor, separado do texto
    /// em volta por espaços, e abre as sugestões dele.
    pub fn insert_trigger(&mut self, character: &str, window: &mut Window, cx: &mut Context<Self>) {
        if self.props.disabled
            || self.props.read_only
            || self.props.plain_text
            || !self
                .props
                .triggers
                .iter()
                .any(|trigger| trigger.character.as_ref() == character)
        {
            return;
        }
        let input = self.input.clone();
        input.update(cx, |input, cx| {
            let text = input.value();
            let range = input.selected_range();
            let preceding = &text[..range.start];
            let following = &text[range.end..];
            let prefix = if !preceding.is_empty() && !preceding.ends_with(char::is_whitespace) {
                " "
            } else {
                ""
            };
            let suffix = if !following.is_empty() && !following.starts_with(char::is_whitespace) {
                " "
            } else {
                ""
            };
            input.focus(window, cx);
            input.replace(format!("{prefix}{character}{suffix}"), window, cx);
            if !suffix.is_empty() {
                let caret = range.start + prefix.len() + character.len();
                input.set_selected_range(caret..caret, cx);
            }
        });
    }

    fn active_trigger(&self) -> Option<&ComposerTrigger> {
        let query = self.query.as_ref()?;
        self.props
            .triggers
            .iter()
            .find(|trigger| trigger.character == query.character)
    }

    /// Itens da busca ativa (`suggestions.items`).
    fn options(&self) -> Vec<ComposerItemValue> {
        filtered_items(self.active_trigger(), self.query.as_ref())
    }

    fn enabled_items(&self) -> Vec<ComposerItemValue> {
        self.options()
            .into_iter()
            .filter(|item| !item.disabled)
            .collect()
    }

    /// `open` do `useComposerEditor`.
    fn is_open(&self) -> bool {
        let Some(query) = &self.query else {
            return false;
        };
        if self.props.plain_text || self.props.disabled || self.props.read_only {
            return false;
        }
        let options = self.options();
        if query.space_after {
            return options
                .iter()
                .any(|item| continues_past_query(&item.label, &query.text));
        }
        self.active_trigger().is_some_and(|trigger| {
            !options.is_empty()
                || trigger.show_empty
                || matches!(
                    trigger.status,
                    TriggerStatus::Loading | TriggerStatus::Error
                )
        })
    }

    fn highlighted_id(&self) -> Option<SharedString> {
        let enabled = self.enabled_items();
        enabled
            .iter()
            .find(|item| Some(&item.id) == self.highlighted.as_ref())
            .or_else(|| enabled.first())
            .map(|item| item.id.clone())
    }

    // -- Conversão entre o rascunho e o texto com tokens --------------------

    fn token_key(&mut self, part: &ComposerTokenPart) -> SharedString {
        if let Some((key, _)) = self
            .tokens
            .borrow()
            .iter()
            .find(|(_, registered)| *registered == part)
        {
            return key.clone();
        }
        self.next_token += 1;
        let key: SharedString = format!("composer-token-{}", self.next_token).into();
        self.tokens.borrow_mut().insert(key.clone(), part.clone());
        key
    }

    fn content_for(&mut self, value: &[ComposerPart]) -> InputContent {
        let mut text = String::new();
        let mut spans = Vec::new();
        for part in value {
            match part {
                ComposerPart::Text(chunk) => text.push_str(chunk),
                ComposerPart::Token(token) => {
                    let display = token.plain_text();
                    let start = text.len();
                    text.push_str(&display);
                    let key = self.token_key(token);
                    spans.push((
                        start..text.len(),
                        InlineToken::new(key, display).with_label(token.label.clone()),
                    ));
                }
            }
        }
        let mut content = InputContent::new(text.clone());
        for (range, token) in spans {
            if let Ok(next) = content.clone().with_token(range, token) {
                content = next;
            }
        }
        content
    }

    fn read_content(&self, content: &InputContent) -> ComposerValue {
        let text = content.text();
        let tokens = self.tokens.borrow();
        let mut value = Vec::new();
        let mut cursor = 0;
        let push_text = |value: &mut ComposerValue, chunk: &str| {
            if chunk.is_empty() {
                return;
            }
            if let Some(ComposerPart::Text(previous)) = value.last_mut() {
                *previous = format!("{previous}{chunk}").into();
            } else {
                value.push(ComposerPart::Text(chunk.to_string().into()));
            }
        };
        for span in content.tokens() {
            let range = span.range();
            push_text(&mut value, &text[cursor..range.start]);
            match tokens.get(span.token().id()) {
                Some(part) => value.push(ComposerPart::Token(part.clone())),
                None => push_text(&mut value, &text[range.clone()]),
            }
            cursor = range.end;
        }
        push_text(&mut value, &text[cursor..]);
        value
    }

    // -- Sincronização --------------------------------------------------------

    /// Depois de cada mudança no campo (texto, cursor, foco): publica o
    /// rascunho e recalcula a busca (`publish` + `updateQuery`).
    fn sync(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let content = self.input.read(cx).content();
        let value = self.read_content(&content);
        if value != self.value {
            self.value = value;
            let reason = self
                .pending_reason
                .take()
                .unwrap_or(ComposerChangeReason::Input);
            self.dismissed = None;
            self.notify_change(reason, window, cx);
            cx.notify();
        }
        self.update_query(window, cx);
    }

    fn notify_change(
        &mut self,
        reason: ComposerChangeReason,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let Some(on_change) = self.props.on_value_change.clone() {
            let value = self.value.clone();
            window.defer(cx, move |window, cx| on_change(&value, reason, window, cx));
        }
    }

    /// `updateQuery` (com o `currentQuery` de `composer-document.ts`).
    fn update_query(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let input = self.input.read(cx);
        let focused = input.focus_handle(cx).is_focused(window);
        let next = if focused
            && !self.props.triggers.is_empty()
            && !self.props.disabled
            && !self.props.read_only
            && !self.props.plain_text
        {
            current_query(
                &input.content(),
                input.selected_range(),
                &self.props.triggers,
            )
        } else {
            None
        };
        if next
            .as_ref()
            .is_none_or(|next| Some(&next.key) != self.dismissed.as_ref())
        {
            self.dismissed = None;
        }
        let active = next.filter(|next| Some(&next.key) != self.dismissed.as_ref());
        self.set_query(active, window, cx);
    }

    fn set_query(
        &mut self,
        query: Option<ActiveQuery>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.query.as_ref().map(|query| &query.key) != query.as_ref().map(|query| &query.key) {
            if query.is_none() {
                self.highlighted = None;
            }
            self.query = query;
            cx.notify();
        }
        let public = self.query.as_ref().map(ActiveQuery::public);
        if public != self.published_query {
            self.published_query = public.clone();
            if let Some(on_query) = self.props.on_query_change.clone() {
                window.defer(cx, move |window, cx| on_query(public.as_ref(), window, cx));
            }
        }
    }

    /// `dismissSuggestions`: fecha até a busca mudar.
    fn dismiss(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.dismissed = self.query.as_ref().map(|query| query.key.clone());
        self.set_query(None, window, cx);
    }

    // -- Teclado das sugestões (`ComposerSuggestions.onKeyDown`) -------------

    fn move_highlight(&mut self, direction: isize, cx: &mut Context<Self>) {
        let enabled = self.enabled_items();
        if enabled.is_empty() {
            return;
        }
        let current = self.highlighted_id();
        let index = enabled
            .iter()
            .position(|item| Some(&item.id) == current.as_ref())
            .map_or(-1, |ix| ix as isize);
        let len = enabled.len() as isize;
        let next = ((index + direction + len) % len) as usize;
        self.highlighted = Some(enabled[next].id.clone());
        // `scrollIntoView({ block: "nearest" })`: a posição na lista toda.
        if let Some(ix) = self
            .options()
            .iter()
            .position(|item| item.id == enabled[next].id)
        {
            self.list_scroll.scroll_to_item(ix);
        }
        cx.notify();
    }

    fn highlight(&mut self, id: SharedString, cx: &mut Context<Self>) {
        if self.highlighted.as_ref() != Some(&id) {
            self.highlighted = Some(id);
            cx.notify();
        }
    }

    /// `selectItem`.
    fn select_item(&mut self, id: &SharedString, window: &mut Window, cx: &mut Context<Self>) {
        let Some(query) = self.query.clone() else {
            return;
        };
        if self.props.disabled || self.props.read_only || !self.is_open() {
            return;
        }
        let Some(item) = self.enabled_items().into_iter().find(|item| &item.id == id) else {
            return;
        };
        self.pending_reason = Some(ComposerChangeReason::Selection);
        if item.item_type == ComposerItemType::Action
            && let Some(on_action) = self.props.on_action.clone()
        {
            let range = query.range.clone();
            self.input.update(cx, |input, cx| {
                input.set_selected_range(range, cx);
                input.replace("", window, cx);
            });
            self.set_query(None, window, cx);
            let public = query.public();
            window.defer(cx, move |window, cx| on_action(&item, &public, window, cx));
            return;
        }
        // `insertItem`: o token (ou o texto) no lugar da busca e um espaço
        // depois, se o texto seguinte não começar com um.
        let token = match item.item_type {
            ComposerItemType::Text => None,
            item_type => Some(ComposerTokenPart {
                token_type: if item_type == ComposerItemType::Action {
                    ComposerTokenType::Action
                } else {
                    ComposerTokenType::Mention
                },
                id: item.id.clone(),
                label: item.label.clone(),
                trigger: query.character.clone(),
                kind: item.kind.clone(),
                data: item.data.clone(),
                text: item.text.clone(),
            }),
        };
        let key = token.as_ref().map(|token| self.token_key(token));
        let range = query.range.clone();
        self.input.update(cx, |input, cx| {
            let text = input.value();
            let separator_len = text[range.end..]
                .chars()
                .next()
                .filter(|c| c.is_whitespace())
                .map_or(0, char::len_utf8);
            let has_separator = separator_len > 0;
            match (token, key) {
                (Some(token), Some(key)) => {
                    let display = token.plain_text();
                    let inserted = input
                        .replace_range_with_token(
                            range.clone(),
                            InlineToken::new(key, display.clone()).with_label(token.label.clone()),
                            window,
                            cx,
                        )
                        .is_ok();
                    let end = range.start + display.len();
                    if inserted {
                        input.set_selected_range(end..end, cx);
                        if !has_separator {
                            input.insert(" ", window, cx);
                        } else {
                            let after = end + separator_len;
                            input.set_selected_range(after..after, cx);
                        }
                    }
                }
                _ => {
                    let text = item.text.clone().unwrap_or_else(|| item.label.clone());
                    input.set_selected_range(range.clone(), cx);
                    let separator = if has_separator { "" } else { " " };
                    input.replace(format!("{text}{separator}"), window, cx);
                    if has_separator {
                        let after = range.start + text.len() + separator_len;
                        input.set_selected_range(after..after, cx);
                    }
                }
            }
            input.focus(window, cx);
        });
        self.set_query(None, window, cx);
    }

    /// Ações de teclado que o campo recebe com as sugestões abertas.
    fn key_escape(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        if !self.is_open() {
            return false;
        }
        self.dismiss(window, cx);
        true
    }

    fn key_enter(&mut self, shift: bool, window: &mut Window, cx: &mut Context<Self>) -> bool {
        if !self.is_open() {
            return false;
        }
        if shift {
            // Shift+Enter fecha a lista e quebra a linha.
            self.dismiss(window, cx);
            return false;
        }
        let enabled = self.enabled_items();
        if enabled.is_empty() && self.props.submit_on_empty_suggestions {
            return false;
        }
        if let Some(id) = self.highlighted_id() {
            self.select_item(&id, window, cx);
        }
        true
    }
}

/// `currentQuery`: a busca no trecho de texto entre tokens onde está o
/// cursor (o nó de texto do contenteditable).
fn current_query(
    content: &InputContent,
    selection: Range<usize>,
    triggers: &[ComposerTrigger],
) -> Option<ActiveQuery> {
    if selection.start != selection.end {
        return None;
    }
    let caret = selection.start;
    let text = content.text();
    let mut segment_start = 0;
    let mut segment_end = text.len();
    for span in content.tokens() {
        let range = span.range();
        if range.start < caret && caret < range.end {
            return None;
        }
        if range.end <= caret {
            segment_start = range.end;
        } else if range.start >= caret {
            segment_end = segment_end.min(range.start);
        }
    }
    let segment = &text[segment_start..segment_end];
    let characters: Vec<SharedString> = triggers.iter().map(|t| t.character.clone()).collect();
    let (character, query, range, space_after) =
        composer_query(segment, caret - segment_start, &characters)?;
    let trigger = triggers.iter().find(|t| t.character == character)?;
    if trigger
        .max_query_length
        .is_some_and(|max| query.chars().count() > max)
    {
        return None;
    }
    // Logo depois de um token (`previousSibling` sem espaço no fim).
    if range.start == 0 && segment_start > 0 {
        return None;
    }
    let start = segment_start + range.start;
    let end = segment_start + range.end;
    Some(ActiveQuery {
        key: format!("{segment_start}:{character}:{start}:{caret}:{query}").into(),
        character,
        text: query.into(),
        range: start..end,
        space_after,
    })
}

// ---------------------------------------------------------------------------
// Partes
// ---------------------------------------------------------------------------

/// `layout` do [`Composer`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ComposerLayout {
    /// As ações sempre embaixo do campo.
    #[default]
    Stacked,
    /// As ações ao lado de um rascunho de uma linha; embaixo quando ele quebra.
    Adaptive,
}

/// `align` do [`ComposerActionGroup`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ActionAlign {
    #[default]
    Start,
    End,
}

/// Linhas de 20 px do `text-sm` (`md:text-sm`).
const LINE_HEIGHT: f32 = 20.;
/// O que o campo do `gpui-base` deixa livre à direita ao quebrar as linhas: o
/// texto ao vivo quebra no mesmo lugar.
const FIELD_RIGHT_MARGIN: f32 = 10.;
/// `py-1` do campo.
const INPUT_PADDING_Y: f32 = 4.;
/// `--composer-max-rows` de `md:` para cima.
pub const DEFAULT_MAX_ROWS: usize = 8;

/// ComposerInput: o campo do rascunho, com a Scroll Area em volta.
#[derive(Default)]
pub struct ComposerInput {
    placeholder: Option<SharedString>,
    accessibility_label: Option<SharedString>,
    padding_x: Option<f32>,
    plain_text: bool,
    render_token: Option<TokenRenderer>,
}

impl ComposerInput {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.placeholder = Some(placeholder.into());
        self
    }

    /// `aria-label`.
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    /// `className="px-*"`: padding do texto no layout empilhado (padrão
    /// `px-[calc(--spacing(3)-1px)]`, 11 px). Ao lado das ações continua `px-1`.
    pub fn padding_x(mut self, padding: f32) -> Self {
        self.padding_x = Some(padding);
        self
    }

    /// `render={<textarea />}`: texto puro, sem gatilhos nem tokens.
    pub fn plain_text(mut self, plain: bool) -> Self {
        self.plain_text = plain;
        self
    }

    /// `renderToken`: desenha cada token escolhido (padrão: [`ComposerToken`]).
    pub fn render_token<E: IntoElement>(
        mut self,
        render: impl Fn(&ComposerTokenPart, &mut Window, &mut App) -> E + 'static,
    ) -> Self {
        self.render_token = Some(Rc::new(move |token, window, cx| {
            render(token, window, cx).into_any_element()
        }));
        self
    }
}

/// `variant` do [`ComposerToken`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ComposerTokenVariant {
    /// `text-primary font-medium` com o gatilho (`@Sam Rivera`).
    #[default]
    Default,
    /// `rounded-md bg-accent px-1.5`, sem o gatilho, com ícone opcional.
    Chip,
}

/// ComposerToken: a menção ou ação dentro do campo.
#[derive(IntoElement)]
pub struct ComposerToken {
    token: ComposerTokenPart,
    variant: ComposerTokenVariant,
    icon: Option<IconName>,
    label: Option<SharedString>,
    selected: bool,
}

impl ComposerToken {
    pub fn new(token: &ComposerTokenPart) -> Self {
        Self {
            token: token.clone(),
            variant: ComposerTokenVariant::Default,
            icon: None,
            label: None,
            selected: false,
        }
    }

    pub fn variant(mut self, variant: ComposerTokenVariant) -> Self {
        self.variant = variant;
        self
    }

    /// Ícone do chip (`[&>svg]:size-3.5`, `opacity-80`).
    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }

    /// `children`: troca o rótulo visível.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }
}

/// Altura do fundo de um `inline` com `py-px`: a caixa da fonte (ascendente
/// mais descendente, a mesma do cursor) e 1 px em cima e embaixo.
const CHIP_HEIGHT: f32 = crate::field::CARET_HEIGHT + 2.;

impl RenderOnce for ComposerToken {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let label = self.label.unwrap_or_else(|| self.token.label.clone());
        // `font-normal text-primary`; o texto escolhido fica com a cor da
        // seleção por cima, como no navegador.
        let selection = self.selected.then(|| crate::field::selection_color(&theme));
        match self.variant {
            ComposerTokenVariant::Default => div()
                .flex()
                .items_center()
                .h_full()
                .whitespace_nowrap()
                .font_weight(FontWeight::MEDIUM)
                .text_color(theme.primary)
                .when_some(selection, |this, color| this.bg(color))
                .child(format!("{}{}", self.token.trigger, label))
                .into_any_element(),
            ComposerTokenVariant::Chip => {
                let chip = div()
                    .flex()
                    .items_center()
                    .h(px(CHIP_HEIGHT))
                    .px(px(6.))
                    .rounded(px(radius::MD))
                    .bg(match selection {
                        Some(color) => over(color, theme.accent),
                        None => theme.accent,
                    })
                    .text_color(theme.accent_foreground)
                    .whitespace_nowrap()
                    .when_some(self.icon, |this, icon| {
                        // `opacity-80` e o `\2060\00a0` depois do ícone.
                        this.child(
                            Icon::new(icon)
                                .size(14.)
                                .color(with_alpha(theme.accent_foreground, 0.8)),
                        )
                        .child("\u{a0}")
                    })
                    .child(label);
                div()
                    .flex()
                    .items_center()
                    .h_full()
                    .child(chip)
                    .into_any_element()
            }
        }
    }
}

/// ComposerPopup: a lista de sugestões, presa em cima da moldura (`side="top"
/// align="start" sideOffset={4}`, largura da moldura).
pub struct ComposerPopup {
    children: Vec<AnyElement>,
    list: Option<ComposerList>,
}

impl ComposerPopup {
    pub fn new() -> Self {
        Self {
            children: Vec::new(),
            list: None,
        }
    }

    /// Conteúdo antes da lista (um [`ComposerStatus`]).
    pub fn child(mut self, child: impl IntoElement) -> Self {
        self.children.push(child.into_any_element());
        self
    }

    pub fn list(mut self, list: ComposerList) -> Self {
        self.list = Some(list);
        self
    }
}

impl Default for ComposerPopup {
    fn default() -> Self {
        Self::new()
    }
}

type ItemRenderer = Rc<dyn Fn(&ComposerItemValue, usize, &mut Window, &mut App) -> ComposerItem>;

/// ComposerList: os itens da busca ativa, numa Scroll Area de até 256 px.
pub struct ComposerList {
    render: ItemRenderer,
}

impl ComposerList {
    /// `children` como função: monta um [`ComposerItem`] por item.
    pub fn new(
        render: impl Fn(&ComposerItemValue, usize, &mut Window, &mut App) -> ComposerItem + 'static,
    ) -> Self {
        Self {
            render: Rc::new(render),
        }
    }
}

/// ComposerItem: uma sugestão (`min-h-7 rounded-sm px-2 py-1 gap-2`).
#[derive(IntoElement)]
pub struct ComposerItem {
    value: ComposerItemValue,
    children: Vec<AnyElement>,
    disabled: bool,
    highlighted: bool,
    state: Option<Entity<ComposerState>>,
}

impl ComposerItem {
    pub fn new(value: &ComposerItemValue) -> Self {
        Self {
            value: value.clone(),
            children: Vec::new(),
            disabled: value.disabled,
            highlighted: false,
            state: None,
        }
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled || self.value.disabled;
        self
    }
}

impl ParentElement for ComposerItem {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for ComposerItem {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let id = self.value.id.clone();
        let disabled = self.disabled;
        // Medida dos roteiros (`coss_gpui::probe`): valor 1 no destacado; o
        // desabilitado não responde a gesto.
        let probe = {
            let key = format!("composer-item-{id}");
            let value = Some(if self.highlighted { 1. } else { 0. });
            if disabled {
                crate::probe::here(|| key, "composer-item", crate::probe::square(), value)
            } else {
                crate::probe::here_interactive(
                    || key,
                    "composer-item",
                    crate::probe::square(),
                    value,
                )
            }
        };
        div()
            .id(ElementId::Name(format!("composer-item-{id}").into()))
            .relative()
            .flex()
            .w_full()
            .min_h(px(28.))
            .items_center()
            .gap(px(8.))
            .rounded(px(radius::SM))
            .px(px(8.))
            .py(px(4.))
            .text_size(px(14.))
            .line_height(px(20.))
            .cursor_default()
            .when(self.highlighted, |this| {
                this.bg(theme.accent).text_color(theme.accent_foreground)
            })
            .when(disabled, |this| {
                this.opacity(crate::field::DISABLED_OPACITY)
            })
            .when_some(self.state.filter(|_| !disabled), |this, state| {
                let hover = state.clone();
                let hover_id = id.clone();
                this.on_mouse_move(move |_, _, cx| {
                    let id = hover_id.clone();
                    hover.update(cx, |state, cx| state.highlight(id, cx));
                })
                // O campo continua com o foco (`event.preventDefault()`).
                .on_mouse_down(MouseButton::Left, |_, window, _| window.prevent_default())
                .on_click(move |_, window, cx| {
                    state.update(cx, |state, cx| state.select_item(&id, window, cx));
                })
            })
            .children(self.children)
            .children(probe)
    }
}

/// ComposerStatus: aviso dentro do popup (`px-3 py-2 font-medium text-xs
/// text-muted-foreground`).
#[derive(IntoElement, Default)]
pub struct ComposerStatus {
    children: Vec<AnyElement>,
}

impl ComposerStatus {
    pub fn new() -> Self {
        Self::default()
    }
}

impl ParentElement for ComposerStatus {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for ComposerStatus {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        div()
            .px(px(12.))
            .py(px(8.))
            .font_weight(FontWeight::MEDIUM)
            .text_size(px(12.))
            .line_height(px(16.))
            .text_color(theme.muted_foreground)
            .children(self.children)
    }
}

/// ComposerActions: os grupos de ações, fora da rolagem.
#[derive(Default)]
pub struct ComposerActions {
    groups: Vec<ComposerActionGroup>,
    margin_x: Option<f32>,
}

impl ComposerActions {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn group(mut self, group: ComposerActionGroup) -> Self {
        self.groups.push(group);
        self
    }

    /// `className="mx-*"` (padrão `mx-[calc(--spacing(2)-1px)]`, 7 px).
    pub fn margin_x(mut self, margin: f32) -> Self {
        self.margin_x = Some(margin);
        self
    }
}

/// ComposerActionGroup: botões alinhados ao início ou ao fim
/// (`flex flex-wrap items-center gap-1`).
#[derive(Default)]
pub struct ComposerActionGroup {
    align: ActionAlign,
    children: Vec<AnyElement>,
    margin: Option<f32>,
    fill: bool,
}

impl ComposerActionGroup {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn align(mut self, align: ActionAlign) -> Self {
        self.align = align;
        self
    }

    /// Ao lado do campo de uma linha: o `me-2` (início) ou `ms-2` (fim);
    /// `me-0` no chat do coss.
    pub fn margin(mut self, margin: f32) -> Self {
        self.margin = Some(margin);
        self
    }

    /// Extensão (não existe no coss ui): o grupo ocupa a largura que sobra.
    /// É onde a [`crate::ComposerVoice`] fica. Num compositor adaptativo, as ações
    /// ficam sempre embaixo.
    pub fn fill(mut self) -> Self {
        self.fill = true;
        self
    }
}

impl ParentElement for ComposerActionGroup {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl ComposerActionGroup {
    fn render(self, compact: bool) -> Div {
        let margin = self.margin.unwrap_or(ACTIONS_MARGIN);
        div()
            .flex()
            .min_w_0()
            .flex_wrap()
            .items_center()
            .gap(px(4.))
            .when(self.fill, |this| this.flex_1())
            .map(|this| match (self.align, compact) {
                (ActionAlign::Start, true) => this.mr(px(margin)),
                (ActionAlign::End, true) => this.ml(px(margin)).justify_end(),
                (ActionAlign::Start, false) => this,
                // `ms-auto justify-end`.
                (ActionAlign::End, false) => this.ml_auto().justify_end(),
            })
            .children(self.children)
    }
}

/// ComposerSubmit: o botão de envio. Desabilita sozinho com o rascunho vazio
/// (`!canSubmit`) e envia pela regra do [`Composer`]; com o campo focado, o
/// clique não tira o foco dele.
#[derive(IntoElement)]
pub struct ComposerSubmit {
    state: Entity<ComposerState>,
    button: Button,
    disabled: Option<bool>,
    parent_surface: Option<crate::kit::Hsla>,
}

impl ComposerSubmit {
    /// O `render={<Button …/>}`: o botão com o visual escolhido. O `on_click`
    /// dele é trocado pelo envio.
    pub fn new(state: &Entity<ComposerState>, button: Button) -> Self {
        Self {
            state: state.clone(),
            button,
            disabled: None,
            parent_surface: None,
        }
    }

    /// A superfície por baixo do compositor (padrão `--background`): num
    /// cartão, `theme.card`; numa janela de chat `bg-popover`,
    /// `theme.popover`. O botão desabilitado (`disabled:opacity-64`, opacidade
    /// de grupo) é pintado já misturado com o fundo da moldura sobre ela.
    pub fn parent_surface(mut self, surface: crate::kit::Hsla) -> Self {
        self.parent_surface = Some(surface);
        self
    }

    /// Só este botão (o Enter segue [`Composer::submit_disabled`]).
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = Some(disabled);
        self
    }
}

impl RenderOnce for ComposerSubmit {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        crate::style::watch(&self.state, window, cx);
        let composer = self.state.read(cx);
        let disabled = self.disabled.unwrap_or(!composer.can_submit());
        let focus = composer.focus_handle(cx);
        let state = self.state.clone();
        // O botão fica dentro da moldura: a opacidade de grupo do desabilitado
        // mistura com o fundo dela (translúcido no escuro) sobre a superfície
        // de baixo, não com `--background`.
        let theme = *cx.theme();
        let surface = over(
            crate::field::frame_background(&theme),
            self.parent_surface.unwrap_or(theme.background),
        );
        div()
            .flex()
            .capture_any_mouse_down(move |event, window, _| {
                // `preserveInputFocus`.
                if event.button == MouseButton::Left && focus.is_focused(window) {
                    window.prevent_default();
                }
            })
            .child(self.button.surface(surface).disabled(disabled).on_click(
                move |_, window, cx| {
                    state.update(cx, |state, cx| state.submit(window, cx));
                },
            ))
    }
}

// ---------------------------------------------------------------------------
// Composer
// ---------------------------------------------------------------------------

/// O que separa o rascunho do que se dita depois dele.
fn speech_gap(before: &str) -> &'static str {
    if before.is_empty() || before.ends_with(char::is_whitespace) {
        ""
    } else {
        " "
    }
}

/// Um texto ditado que ainda aparece ([`ComposerState::insert_spoken`]).
struct Spoken {
    /// Quantos bytes já estavam no rascunho.
    from: usize,
    progress: Rc<crate::ai::Progress>,
}

/// O que a pessoa diz agora ([`Composer::speech`]).
struct Speech {
    text: SharedString,
    settled: usize,
    level: crate::VoiceLevel,
}

/// Composer: a moldura, o campo, as sugestões e as ações.
#[derive(IntoElement)]
pub struct Composer {
    state: Entity<ComposerState>,
    speech: Option<Speech>,
    layout: ComposerLayout,
    min_rows: Option<usize>,
    max_rows: usize,
    radius: f32,
    padding: f32,
    adaptive_padding_x: f32,
    disabled_opacity: Option<f32>,
    invalid: bool,
    props: Props,
    input: ComposerInput,
    popup: Option<ComposerPopup>,
    actions: Option<ComposerActions>,
}

impl Composer {
    pub fn new(state: &Entity<ComposerState>) -> Self {
        Self {
            state: state.clone(),
            speech: None,
            layout: ComposerLayout::Stacked,
            min_rows: None,
            max_rows: DEFAULT_MAX_ROWS,
            radius: radius::XL,
            padding: 8.,
            adaptive_padding_x: 7.,
            disabled_opacity: None,
            invalid: false,
            props: Props::default(),
            input: ComposerInput::new(),
            popup: None,
            actions: None,
        }
    }

    pub fn layout(mut self, layout: ComposerLayout) -> Self {
        self.layout = layout;
        self
    }

    /// `--composer-min-rows` (padrão: 2 no empilhado, 1 no adaptativo). No
    /// adaptativo, mais de uma linha deixa as ações sempre embaixo.
    pub fn min_rows(mut self, rows: usize) -> Self {
        self.min_rows = Some(rows.max(1));
        self
    }

    /// `--composer-max-rows` (padrão 8); depois disso o rascunho rola.
    pub fn max_rows(mut self, rows: usize) -> Self {
        self.max_rows = rows.max(1);
        self
    }

    /// `--composer-radius`: raio externo da moldura (padrão `radius-xl`, 14 px).
    pub fn radius(mut self, radius: f32) -> Self {
        self.radius = radius;
        self
    }

    /// `--composer-padding` (padrão `--spacing(2)`, 8 px): espaço acima do
    /// texto (rola com ele) e abaixo das ações.
    pub fn padding(mut self, padding: f32) -> Self {
        self.padding = padding;
        self
    }

    /// `data-[layout=adaptive]:not-data-multiline:px-*` (padrão 7 px).
    pub fn adaptive_padding_x(mut self, padding: f32) -> Self {
        self.adaptive_padding_x = padding;
        self
    }

    /// `data-disabled:opacity-*` (padrão 64%; o chat do coss usa 50%).
    pub fn disabled_opacity(mut self, opacity: f32) -> Self {
        self.disabled_opacity = Some(opacity);
        self
    }

    /// `aria-invalid`.
    pub fn invalid(mut self, invalid: bool) -> Self {
        self.invalid = invalid;
        self
    }

    /// Desabilita a edição, as sugestões e o envio.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.props.disabled = disabled;
        self
    }

    /// Permite selecionar e copiar, sem editar nem enviar.
    pub fn read_only(mut self, read_only: bool) -> Self {
        self.props.read_only = read_only;
        self
    }

    /// Bloqueia o envio (Enter e botão) e deixa editar.
    pub fn submit_disabled(mut self, disabled: bool) -> Self {
        self.props.submit_disabled = disabled;
        self
    }

    /// Permite enviar sem texto (com um anexo, por exemplo).
    pub fn allow_empty(mut self, allow: bool) -> Self {
        self.props.allow_empty = allow;
        self
    }

    pub fn submit_on_enter(mut self, submit: SubmitOnEnter) -> Self {
        self.props.submit_on_enter = submit;
        self
    }

    /// Com a lista aberta e sem itens, o Enter segue a regra de envio.
    pub fn submit_on_empty_suggestions(mut self, submit: bool) -> Self {
        self.props.submit_on_empty_suggestions = submit;
        self
    }

    pub fn triggers(mut self, triggers: Vec<ComposerTrigger>) -> Self {
        self.props.triggers = triggers;
        self
    }

    /// Recebe o rascunho quando o envio é permitido; não o esvazia.
    pub fn on_submit(
        mut self,
        handler: impl Fn(&ComposerValue, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.props.on_submit = Some(Rc::new(handler));
        self
    }

    pub fn on_value_change(
        mut self,
        handler: impl Fn(&ComposerValue, ComposerChangeReason, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.props.on_value_change = Some(Rc::new(handler));
        self
    }

    pub fn on_query_change(
        mut self,
        handler: impl Fn(Option<&ComposerQuery>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.props.on_query_change = Some(Rc::new(handler));
        self
    }

    /// Itens `Action`: tira a busca e chama o handler, sem token nem envio.
    pub fn on_action(
        mut self,
        handler: impl Fn(&ComposerItemValue, &ComposerQuery, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.props.on_action = Some(Rc::new(handler));
        self
    }

    /// Extensão (não existe no coss ui): o que a pessoa dita agora, no próprio
    /// campo, depois do rascunho ([`crate::LiveTranscript`]). `settled`: até que
    /// byte o modelo já tem certeza. Enquanto isso o campo não aceita digitação;
    /// no fim, [`ComposerState::insert_spoken`].
    pub fn speech(
        mut self,
        text: impl Into<SharedString>,
        settled: usize,
        level: &crate::VoiceLevel,
    ) -> Self {
        self.speech = Some(Speech {
            text: text.into(),
            settled,
            level: level.clone(),
        });
        self
    }

    pub fn input(mut self, input: ComposerInput) -> Self {
        self.input = input;
        self
    }

    pub fn popup(mut self, popup: ComposerPopup) -> Self {
        self.popup = Some(popup);
        self
    }

    pub fn actions(mut self, actions: ComposerActions) -> Self {
        self.actions = Some(actions);
        self
    }
}

/// `me-2`/`ms-2`: a margem das ações ao lado do campo.
const ACTIONS_MARGIN: f32 = 8.;
/// `px-1`: o recuo do texto ao lado das ações.
const BESIDE_PADDING_X: f32 = 4.;

/// Medidas do quadro anterior para o layout adaptativo.
#[derive(Default)]
struct Measures {
    frame: Cell<Option<Bounds<Pixels>>>,
    /// As ações do início e do fim, sem as margens que elas só têm ao lado do
    /// campo.
    start: Cell<f32>,
    end: Cell<f32>,
    /// Texto que quebrou ao lado das ações: fica em várias linhas até mudar.
    failed: RefCell<Option<String>>,
    multiline: Cell<bool>,
    /// Última posição do cursor levada à vista.
    caret: RefCell<Option<(Range<usize>, usize)>>,
    /// Quantas vezes a lista abriu (a chave da animação de entrada).
    opened: Cell<(bool, u64)>,
}

fn measure(cell: impl Fn(Bounds<Pixels>) + 'static) -> impl IntoElement {
    canvas(move |bounds, _, _| cell(bounds), |_, _, _, _| {})
        .absolute()
        .top_0()
        .left_0()
        .size_full()
}

impl RenderOnce for Composer {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        crate::style::watch(&self.state, window, cx);
        let theme = *cx.theme();
        let state = self.state.clone();
        let entity = state.entity_id().as_u64();
        let mut props = self.props;
        props.plain_text = self.input.plain_text;
        let disabled = props.disabled;
        props.read_only |= self.speech.is_some();
        let read_only = props.read_only;
        let submit_on_enter = props.submit_on_enter != SubmitOnEnter::Never;
        state.update(cx, |state, _| state.props = props);
        let input = state.read(cx).input.clone();
        let tokens = state.read(cx).tokens.clone();
        let measures = window
            .use_keyed_state(
                ElementId::NamedInteger("coss-composer".into(), entity),
                cx,
                |_, _| Rc::new(Measures::default()),
            )
            .read(cx)
            .clone();

        // `--composer-min-rows`: 1 no adaptativo e abaixo de `md`, 2 no
        // empilhado de `md` para cima.
        let adaptive = self.layout == ComposerLayout::Adaptive;
        let min_rows = self.min_rows.unwrap_or(if adaptive { 1 } else { 2 });
        let has_groups = self
            .actions
            .as_ref()
            .is_some_and(|actions| !actions.groups.is_empty());

        // `data-multiline`: o texto não cabe numa linha na largura estreita
        // (com as ações ao lado), medida mesmo depois de elas descerem.
        let text = input.read(cx).value().to_string();
        let below_padding = self.input.padding_x.unwrap_or(11.);
        let margins = |align: ActionAlign| {
            let groups = self.actions.iter().flat_map(|actions| &actions.groups);
            groups
                .filter(|group| group.align == align)
                .map(|group| group.margin.unwrap_or(ACTIONS_MARGIN))
                .sum::<f32>()
        };
        let (start_margin, end_margin) = (margins(ActionAlign::Start), margins(ActionAlign::End));
        // A largura do texto ao lado das ações e acima delas.
        let widths = measures.frame.get().map(|frame| {
            let inner = f32::from(frame.size.width) - 2.;
            let actions = measures.start.get() + start_margin + measures.end.get() + end_margin;
            (
                inner - 2. * self.adaptive_padding_x - actions - 2. * BESIDE_PADDING_X,
                inner - 2. * below_padding,
            )
        });
        let speaking = self.speech.is_some() || state.read(cx).spoken.is_some();
        let multiline = if !adaptive || !has_groups {
            false
        } else if speaking || self.actions.iter().flat_map(|a| &a.groups).any(|g| g.fill) {
            // Um grupo que ocupa a largura toda (a faixa da voz) precisa da linha dele.
            true
        } else if min_rows > 1 || text.contains('\n') {
            true
        } else if text.is_empty() {
            false
        } else if measures.multiline.get() {
            // Embaixo: quantas linhas o texto teria ao lado, quebrado como o
            // campo o quebra. A conta pela largura do texto esquecia a folga
            // do campo e as margens das ações: numa faixa de 18 px, a cada
            // tecla o texto voltava para o lado, quebrava e descia de novo.
            // O pixel a menos cobre o arredondamento do layout.
            let failed = measures.failed.borrow().as_deref() == Some(text.as_str());
            match widths {
                Some((beside, _)) if !failed => {
                    crate::engine::rows_at(&input, px(beside - 1.), window, cx) > 1
                }
                _ => true,
            }
        } else {
            // Ao lado: o campo quebrou a linha?
            let wraps = input.read(cx).display_map().wrap_row_count() > 1;
            if wraps {
                *measures.failed.borrow_mut() = Some(text.clone());
            }
            wraps
        };
        if !multiline || text.is_empty() {
            measures.failed.borrow_mut().take();
        }
        if measures.multiline.replace(multiline) != multiline
            && let Some((beside, below)) = widths
        {
            // O campo muda de largura neste quadro: as linhas dele (e a
            // altura da caixa) já saem na largura nova, não na antiga.
            let width = if multiline { below } else { beside };
            input.update(cx, |input, cx| input.rewrap(px(width), cx));
        }
        let compact = adaptive && has_groups && !multiline;

        // Texto do campo: o estado do `gpui-base`, com as cores do tema.
        sync_state(
            &input,
            disabled,
            self.input.accessibility_label.clone(),
            Role::MultilineTextInput,
            false,
            cx,
        );
        let placeholder = self.input.placeholder.clone().unwrap_or_default();
        input.update(cx, |input, cx| {
            if input.presentation().placeholder() != &placeholder {
                input.set_placeholder(placeholder.clone(), window, cx);
            }
            input.set_readonly(read_only, cx);
            input.set_submit_on_enter(submit_on_enter, cx);
        });
        let applied_rows = window
            .use_keyed_state(
                ElementId::NamedInteger("coss-composer-rows".into(), entity),
                cx,
                |_, _| Rc::new(Cell::new(0usize)),
            )
            .read(cx)
            .clone();
        if applied_rows.get() != min_rows {
            applied_rows.set(min_rows);
            input.update(cx, |input, cx| {
                input.set_auto_grow(min_rows, crate::textarea::MAX_ROWS, cx)
            });
        }

        let focus = input.read(cx).focus_handle(cx);
        let focused = focus.is_focused(window);
        let ring = crate::field::focus_progress(
            ElementId::NamedInteger("coss-composer-ring".into(), entity),
            focused,
            window,
            cx,
        );

        // `--composer-scroll-padding`: o `--composer-padding` acima do texto,
        // 0 ao lado das ações.
        let scroll_padding = if compact { 0. } else { self.padding };
        let max_height =
            (self.max_rows as f32 * LINE_HEIGHT + 2. * INPUT_PADDING_Y + scroll_padding)
                .min(f32::from(window.viewport_size().height) * 0.5);
        let padding_x = if compact {
            BESIDE_PADDING_X
        } else {
            below_padding
        };

        let render_token = self.input.render_token.clone();
        let editor =
            BaseTextarea::new(&input).token(move |context: &InlineTokenContext, window, cx| {
                // border-0 bg-transparent font-normal
                let part = tokens.borrow().get(context.token().id()).cloned();
                match (part, &render_token) {
                    (Some(part), Some(render)) => render(&part, window, cx),
                    (Some(part), None) => {
                        let mut token = ComposerToken::new(&part);
                        token.selected = context.is_selected();
                        token.into_any_element()
                    }
                    (None, _) => div()
                        .child(context.token().text().clone())
                        .into_any_element(),
                }
            });

        // Leva o cursor à vista quando ele anda (o navegador rola o
        // contenteditable focado sozinho).
        let scroll = window
            .use_keyed_state(
                ElementId::NamedInteger("coss-composer-scroll".into(), entity),
                cx,
                |_, _| ScrollHandle::new(),
            )
            .read(cx)
            .clone();
        let follow = {
            let input = input.clone();
            let scroll = scroll.clone();
            let measures = measures.clone();
            let focus = focus.clone();
            canvas(
                move |_, window, cx| {
                    if !focus.is_focused(window) {
                        return;
                    }
                    let state = input.read(cx);
                    let key = (state.selected_range(), state.text().len());
                    if measures.caret.borrow().as_ref() == Some(&key) {
                        return;
                    }
                    let Some(geometry) = state.prepaint_caret_geometry() else {
                        return;
                    };
                    *measures.caret.borrow_mut() = Some(key);
                    let caret = geometry.cursor_bounds();
                    let viewport = scroll.bounds();
                    let offset = scroll.offset();
                    let shift = if caret.top() < viewport.top() {
                        viewport.top() - caret.top()
                    } else if caret.bottom() > viewport.bottom() {
                        viewport.bottom() - caret.bottom()
                    } else {
                        px(0.)
                    };
                    if shift != px(0.) {
                        scroll.set_offset(point(offset.x, offset.y + shift));
                        window.request_animation_frame();
                    }
                },
                |_, _, _, _| {},
            )
            .absolute()
            .size_0()
        };

        let surface = over(
            if theme.is_dark {
                with_alpha(theme.input, 0.32)
            } else {
                theme.background
            },
            theme.background,
        );
        // O que se dita aparece por cima do campo, com a mesma letra e as mesmas
        // quebras, e some quando a última palavra assenta: embaixo já está o texto
        // de verdade.
        let spoken = state
            .read(cx)
            .spoken
            .as_ref()
            .map(|spoken| (spoken.from, spoken.progress.clone()));
        let live = (self.speech.is_some() || spoken.is_some()).then(|| {
            let id = ElementId::NamedInteger("coss-composer-speech".into(), entity);
            let live = match self.speech {
                Some(speech) => {
                    let gap = if speech.text.is_empty() {
                        ""
                    } else {
                        speech_gap(&text)
                    };
                    let from = text.len() + gap.len();
                    crate::LiveTranscript::new(id, format!("{text}{gap}{}", speech.text))
                        .known(text.len())
                        .settled(from + speech.settled.min(speech.text.len()))
                        .caret(&speech.level)
                }
                None => {
                    let (from, progress) = spoken.clone().unwrap_or_default();
                    crate::LiveTranscript::new(id, text.clone())
                        .known(from)
                        .progress(&progress)
                }
            };
            crate::ai::follow_end(&scroll);
            div()
                .w_full()
                .min_w_0()
                .min_h(px(min_rows as f32 * LINE_HEIGHT))
                .pr(px(FIELD_RIGHT_MARGIN))
                .child(live)
        });
        if let Some((_, progress)) = spoken {
            let (state, text) = (state.clone(), text.clone());
            window.on_next_frame(move |_, cx| {
                state.update(cx, |state, cx| {
                    // Já assentou, ou a pessoa voltou a escrever.
                    // Outro ditado pode ter entrado depois deste quadro: é o dele que
                    // continua.
                    let same = state
                        .spoken
                        .as_ref()
                        .is_some_and(|spoken| Rc::ptr_eq(&spoken.progress, &progress));
                    if same && (!progress.moving.get() || state.input.read(cx).value() != text) {
                        state.spoken = None;
                        cx.notify();
                    }
                })
            });
        }
        let input_state = state.clone();
        let input_el = div()
            .id(ElementId::NamedInteger(
                "coss-composer-input".into(),
                entity,
            ))
            .relative()
            .w_full()
            .min_w_0()
            .px(px(padding_x))
            .py(px(INPUT_PADDING_Y))
            .text_size(px(14.))
            .line_height(px(LINE_HEIGHT))
            .text_color(crate::engine::undimmed(theme.foreground, disabled))
            // O texto foca o campo; a Scroll Area em volta (focável) não
            // toma o foco em seguida.
            .when(!disabled, |this| {
                let input = input.clone();
                this.on_mouse_down(MouseButton::Left, move |_, window, cx| {
                    if !input.read(cx).focus_handle(cx).is_focused(window) {
                        input.update(cx, |input, cx| input.focus(window, cx));
                    }
                    window.prevent_default();
                })
            })
            // Teclado das sugestões abertas, antes do campo.
            .capture_action({
                let state = input_state.clone();
                move |_: &Escape, window, cx| {
                    if state.update(cx, |state, cx| state.key_escape(window, cx)) {
                        cx.stop_propagation();
                    }
                }
            })
            .capture_action({
                let state = input_state.clone();
                move |action: &Enter, window, cx| {
                    if state.update(cx, |state, cx| state.key_enter(action.shift, window, cx)) {
                        cx.stop_propagation();
                    }
                }
            })
            .capture_action({
                let state = input_state.clone();
                move |_: &MoveUp, _, cx| {
                    if state.update(cx, |state, cx| {
                        let open = state.is_open();
                        if open {
                            state.move_highlight(-1, cx);
                        }
                        open
                    }) {
                        cx.stop_propagation();
                    }
                }
            })
            .capture_action({
                let state = input_state.clone();
                move |_: &MoveDown, _, cx| {
                    if state.update(cx, |state, cx| {
                        let open = state.is_open();
                        if open {
                            state.move_highlight(1, cx);
                        }
                        open
                    }) {
                        cx.stop_propagation();
                    }
                }
            })
            .capture_action({
                // Tab fecha a lista e segue para o próximo controle.
                let state = input_state.clone();
                move |_: &IndentInline, window, cx| {
                    state.update(cx, |state, cx| {
                        if state.is_open() {
                            state.dismiss(window, cx);
                        }
                    });
                }
            })
            .capture_action({
                let state = input_state.clone();
                move |_: &Undo, _, cx| {
                    state.update(cx, |state, _| {
                        state.pending_reason = Some(ComposerChangeReason::History)
                    });
                }
            })
            .capture_action({
                let state = input_state.clone();
                move |_: &Redo, _, cx| {
                    state.update(cx, |state, _| {
                        state.pending_reason = Some(ComposerChangeReason::History)
                    });
                }
            })
            .map(|this| match live {
                None => this.child(editor),
                Some(live) => this.child(live).child(
                    // Continua ali, com o foco, sem se ver.
                    div()
                        .absolute()
                        .top(px(INPUT_PADDING_Y))
                        .left(px(padding_x))
                        .right(px(padding_x))
                        .bottom_0()
                        .overflow_hidden()
                        .opacity(0.)
                        .child(editor),
                ),
            })
            .child(follow);

        let scroll_area = ScrollArea::new(ElementId::NamedInteger(
            "coss-composer-scroll-area".into(),
            entity,
        ))
        .track_scroll(&scroll)
        // O campo rola até o cursor enquanto se digita.
        .follows_content()
        .vertical(true)
        .scroll_fade(true)
        .surface(surface)
        .max_height(max_height)
        .w_full()
        .min_w_0()
        .child(
            div()
                .w_full()
                .pt(px((scroll_padding - 1.).max(0.)))
                .child(input_el),
        );

        let mut frame = frame_with_radius(
            // rounded-(--composer-radius) [--composer-radius:var(--radius-xl)] shadow-xs/5 ring-ring/24 transition-shadow min-h-0 [--composer-padding:--spacing(2)] pb-[calc(var(--composer-padding)-1px)]
            &theme,
            FrameState {
                focused,
                invalid: self.invalid,
                disabled,
                ring,
            },
            self.radius,
            None,
        )
        .min_w_0()
        .when_some(
            self.disabled_opacity.filter(|_| disabled),
            |this, opacity| this.opacity(opacity),
        )
        .child({
            // Com a borda de 1 px da moldura: a largura do popup é a da caixa
            // inteira (`--anchor-width`), e o filho absoluto começa por dentro
            // da borda.
            let measures = measures.clone();
            canvas(
                move |bounds, _, _| measures.frame.set(Some(bounds)),
                |_, _, _, _| {},
            )
            .absolute()
            .inset(px(-1.))
        });
        frame = crate::field::blur_on_outside_click(frame, focus.clone());
        if !disabled {
            let state = state.clone();
            frame = frame
                .cursor_text()
                .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                    // `focusComposerInput`: espaço vazio da moldura foca o
                    // campo; um botão já focou a si mesmo.
                    if window.default_prevented() {
                        return;
                    }
                    let input = state.read(cx).input.clone();
                    input.update(cx, |input, cx| input.focus(window, cx));
                    window.prevent_default();
                });
        }

        let groups = self
            .actions
            .as_ref()
            .map(|actions| actions.groups.len())
            .unwrap_or(0);
        let margin_x = self
            .actions
            .as_ref()
            .and_then(|actions| actions.margin_x)
            .unwrap_or(7.);
        let mut start_groups = Vec::new();
        let mut end_groups = Vec::new();
        if let Some(actions) = self.actions {
            for group in actions.groups {
                match group.align {
                    ActionAlign::Start => start_groups.push(group),
                    ActionAlign::End => end_groups.push(group),
                }
            }
        }
        let width_probe = |cell: fn(&Measures) -> &Cell<f32>, margin: f32| {
            let measures = measures.clone();
            measure(move |bounds| cell(&measures).set(f32::from(bounds.size.width) - margin))
        };

        let frame = if compact {
            // `grid-cols-[auto_minmax(0,1fr)_auto] items-center` com o grupo
            // do início, o campo e o grupo do fim numa linha.
            let start = div()
                .relative()
                .flex()
                .flex_none()
                .items_center()
                .children(start_groups.into_iter().map(|group| group.render(true)))
                .child(width_probe(|m| &m.start, start_margin));
            let end = div()
                .relative()
                .flex()
                .flex_none()
                .items_center()
                .children(end_groups.into_iter().map(|group| group.render(true)))
                .child(width_probe(|m| &m.end, end_margin));
            frame
                .flex_row()
                .items_center()
                .px(px(self.adaptive_padding_x))
                .pt(px(self.padding - 1.))
                .pb(px(self.padding - 1.))
                .child(start)
                .child(div().flex_1().min_w_0().child(scroll_area))
                .child(end)
        } else {
            let row = (groups > 0).then(|| {
                div()
                    .flex()
                    .flex_none()
                    .items_center()
                    .justify_between()
                    .gap(px(8.))
                    .mx(px(margin_x))
                    .children(start_groups.into_iter().map(|group| {
                        group
                            .render(false)
                            .child(width_probe(|m| &m.start, 0.))
                            .relative()
                    }))
                    .children(end_groups.into_iter().map(|group| {
                        group
                            .render(false)
                            .child(width_probe(|m| &m.end, 0.))
                            .relative()
                    }))
            });
            frame
                .flex_col()
                .pb(px(self.padding - 1.))
                .child(scroll_area)
                .children(row)
        };

        // Sugestões.
        let composer = state.read(cx);
        let open = composer.is_open() && self.popup.is_some() && !self.input.plain_text;
        let (was_open, mut count) = measures.opened.get();
        if open && !was_open {
            count += 1;
        }
        measures.opened.set((open, count));
        let width = measures
            .frame
            .get()
            .map(|frame| f32::from(frame.size.width));
        let popup = match (open, self.popup, width) {
            (true, Some(popup), Some(width)) => {
                let options = composer.options();
                let highlighted = composer.highlighted_id();
                let list_scroll = composer.list_scroll.clone();
                let items: Vec<AnyElement> = popup
                    .list
                    .map(|list| {
                        options
                            .iter()
                            .enumerate()
                            .map(|(ix, item)| {
                                let mut element = (list.render)(item, ix, window, cx);
                                element.highlighted = Some(&item.id) == highlighted.as_ref();
                                element.state = Some(state.clone());
                                element.into_any_element()
                            })
                            .collect()
                    })
                    .unwrap_or_default();
                let list = (!items.is_empty()).then(|| {
                    // `not-empty:p-1`, `max-h-64`, `scrollbarGutter`, `scrollFade`.
                    ScrollArea::new(ElementId::NamedInteger("coss-composer-list".into(), entity))
                        .track_scroll(&list_scroll)
                        .list(true)
                        .scrollbar_gutter(true)
                        .scroll_fade(true)
                        .content_padding(4.)
                        .max_height(256.)
                        .surface(theme.popover)
                        .children(items)
                });
                Some(
                    popup_surface(&theme, radius::LG, shadow_lg(0.05)) // text-popover-foreground
                        .id(ElementId::NamedInteger(
                            "coss-composer-popup".into(),
                            entity,
                        ))
                        .flex_col()
                        .w(px(width))
                        // Medida do portão: o valor é a largura da caixa
                        // inteira (a regra 12 de `coss_gpui::contracts`).
                        .children(crate::probe::here(
                            || format!("composer-popup-{entity}"),
                            "composer-popup",
                            crate::probe::square(),
                            Some(width),
                        ))
                        .on_mouse_down(MouseButton::Left, |_, window, _| window.prevent_default())
                        .children(popup.children)
                        .children(list)
                        // `transition-opacity` com `data-starting-style:opacity-0`.
                        .with_animation(
                            ElementId::NamedInteger("coss-composer-popup-enter".into(), count),
                            Animation::new(TRANSITION).with_easing(ease),
                            |this, delta| this.opacity(delta),
                        ),
                )
            }
            _ => None,
        };

        let root = SidePopup::new(
            ElementId::NamedInteger("coss-composer-anchor".into(), entity),
            frame,
        )
        .side(Side::Top)
        .align(Align::Start)
        .side_offset(4.);
        match popup {
            Some(popup) => root.content(popup),
            None => root,
        }
    }
}

/// O ditado no rascunho, sem janela.
#[cfg(all(test, feature = "headless"))]
mod spoken_tests {
    use std::cell::RefCell;
    use std::rc::Rc;

    use super::{Composer, ComposerState, composer_text};
    use crate::kit::{
        AppContext as _, Context, Entity, IntoElement, Render, Window, base::input::Undo,
    };

    struct Page {
        draft: Entity<ComposerState>,
        speaking: bool,
        sent: Rc<RefCell<Vec<String>>>,
    }

    impl Render for Page {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let sent = self.sent.clone();
            let composer = Composer::new(&self.draft).on_submit(move |value, _, _| {
                sent.borrow_mut().push(composer_text(value));
            });
            if self.speaking {
                composer.speech("one two", 0, &crate::VoiceLevel::new())
            } else {
                composer
            }
        }
    }

    /// Ditar é uma edição como as outras: o cursor fica depois dela, o desfazer a
    /// tira, e o Enter não envia palavras que ainda não apareceram.
    #[gpui::test]
    fn dictation_is_an_edit(cx: &mut gpui::TestAppContext) {
        cx.update(crate::init);
        let sent = Rc::new(RefCell::new(Vec::new()));
        let (page, cx) = cx.add_window_view({
            let sent = sent.clone();
            move |window, cx| Page {
                draft: cx.new(|cx| ComposerState::new(window, cx)),
                speaking: false,
                sent,
            }
        });
        let draft = page.read_with(cx, |page, _| page.draft.clone());
        let text = |cx: &mut gpui::VisualTestContext| draft.read_with(cx, |draft, _| draft.text());
        cx.update(|window, cx| {
            draft.update(cx, |draft, cx| draft.focus(window, cx));
            window.draw(cx).clear(cx);
        });
        cx.simulate_input("Hi");
        // Ditando, o campo está travado.
        page.update(cx, |page, cx| {
            page.speaking = true;
            cx.notify();
        });
        cx.update(|window, cx| window.draw(cx).clear(cx));
        // O texto entra com ele ainda travado, no mesmo passo em que o ditado acaba.
        page.update_in(cx, |page, window, cx| {
            page.speaking = false;
            page.draft.update(cx, |draft, cx| {
                draft.insert_spoken(" one two three four ", window, cx);
                draft.props.read_only = false;
                // Antes de qualquer desenho, também não envia.
                draft.submit(window, cx);
            });
            cx.notify();
        });
        cx.run_until_parked();
        assert!(sent.borrow().is_empty());
        cx.update(|window, cx| window.draw(cx).clear(cx));
        assert_eq!(text(cx), "Hi one two three four");

        // O primeiro Enter mostrou tudo; o segundo envia.
        draft.update_in(cx, |draft, window, cx| draft.submit(window, cx));
        cx.run_until_parked();
        assert_eq!(*sent.borrow(), ["Hi one two three four"]);

        cx.simulate_input("!");
        assert_eq!(text(cx), "Hi one two three four!");
        cx.dispatch_action(Undo);
        cx.dispatch_action(Undo);
        assert_eq!(text(cx), "Hi");
    }
}

#[cfg(test)]
mod tests {
    use super::{composer_query, continues_past_query, filter};
    use crate::kit::SharedString;

    fn triggers() -> Vec<SharedString> {
        vec!["@".into(), "/".into()]
    }

    #[test]
    fn query_after_trigger_and_space_rules() {
        let q = composer_query("hi @sam", 7, &triggers()).unwrap();
        assert_eq!(q.0.as_ref(), "@");
        assert_eq!(q.1, "sam");
        assert_eq!(q.2, 3..7);
        // Gatilho colado numa palavra não abre (`a@b`).
        assert!(composer_query("a@b", 3, &triggers()).is_none());
        // Espaço logo depois do gatilho fecha.
        assert!(composer_query("@ s", 3, &triggers()).is_none());
        // `@sam r` continua; `space_after` em `@sam `.
        let q = composer_query("@sam r", 6, &triggers()).unwrap();
        assert_eq!(q.1, "sam r");
        let q = composer_query("@sam ", 5, &triggers()).unwrap();
        assert!(q.3);
        // A palavra no cursor é completada.
        let q = composer_query("@samuel x", 2, &triggers()).unwrap();
        assert_eq!(q.1, "samuel");
        assert_eq!(q.2, 0..7);
    }

    #[test]
    fn continues_and_filters_ignore_case_and_accents() {
        assert!(continues_past_query("Sam Rivera", "sam"));
        assert!(!continues_past_query("Sam Rivera", "sa"));
        assert!(!continues_past_query("Sam Rivera", "sam rivera"));
        assert!(filter::starts_with("Álex Morgan", "al"));
        assert!(filter::contains("Sam Rivera", "RIV"));
    }
}
