//! Resultados de busca — **Não existe no coss ui** (extensão do coss-gpui).
//!
//! A lista que uma busca mostra: seções com título, linhas de resultado com
//! o trecho encontrado destacado, "carregando" no fim e o estado vazio. É
//! **controlada**: não sabe de onde vêm os dados nem a regra da busca (o crate
//! `chat-search` cuida disso); recebe quantas linhas há e monta cada uma por
//! índice, só as perto da tela, e devolve os gestos pelos tratadores das
//! linhas. Os textos vêm de quem usa.
//!
//! O equivalente mais próximo no coss é o `Command` (`command.tsx`), um
//! `Autocomplete` do Base UI aberto em popup, com a filtragem dentro dele e
//! itens de uma linha. Aqui a filtragem é de fora e as linhas têm foto e duas
//! linhas, numa lista virtual de alturas diferentes: por isso a extensão.
//!
//! | Parte | Componente portado |
//! |---|---|
//! | título da seção | [`crate::SidebarGroupLabel`] |
//! | linha (conversa, contato, mensagem) | [`crate::ConversationRow`], a mesma da lista de conversas (foto, título, data e descrição num [`crate::Item`]) |
//! | linha selecionada (teclado) | `Item::selected` (o destaque do item de menu) |
//! | trecho destacado | [`HighlightedText`] no título ou na descrição da linha: as cores do `ItemContent` (`foreground` e `muted-foreground`) e o `font-medium` do título |
//! | carregando | [`crate::Spinner`] com o texto em `muted-foreground` |
//! | sem resultado | [`crate::Empty`] |
//! | lista, rolagem e espaço da barra | [`crate::ItemList::variable`], a mesma lista das conversas |
//!
//! A linha de mensagem é a única variação: a mesma `ConversationRow`, com o
//! nome da conversa no título, a data e o trecho destacado (com o autor) na
//! descrição.
//!
//! Partes medidas pelo portão: `search-result` (valor 1 na selecionada),
//! `search-header`, `search-loading`, `search-empty`.

use std::ops::Range;

use crate::kit::{
    AnyElement, App, ElementId, HighlightStyle, InteractiveElement as _, IntoElement, ListState,
    ParentElement, RenderOnce, SharedString, Styled, StyledText, Window, div, px,
};
use crate::theme::ActiveTheme;
use crate::{Empty, EmptyHeader, EmptyMedia, IconName, Item, ItemList, SidebarGroupLabel, Spinner};

/// Um texto numa linha com faixas (em bytes) destacadas: o trecho encontrado.
/// O resto fica na cor de descrição; as faixas, na cor e no peso do título.
#[derive(IntoElement, Clone)]
pub struct HighlightedText {
    text: SharedString,
    ranges: Vec<Range<usize>>,
    /// Começo fixo antes do texto ("Ana: "), na cor de descrição.
    prefix: Option<SharedString>,
    /// Num título: herda a cor e o peso dele, e o trecho fica em negrito.
    title: bool,
}

impl HighlightedText {
    /// `ranges` fora do texto ou no meio de um caractere são ignoradas.
    pub fn new(text: impl Into<SharedString>, ranges: Vec<Range<usize>>) -> Self {
        Self {
            text: text.into(),
            ranges,
            prefix: None,
            title: false,
        }
    }

    /// Para o título da linha (o nome da conversa): a cor e o peso do título,
    /// com o trecho em `font-semibold`.
    pub fn title(mut self) -> Self {
        self.title = true;
        self
    }

    pub fn prefix(mut self, prefix: impl Into<SharedString>) -> Self {
        self.prefix = Some(prefix.into());
        self
    }

    /// O texto todo (com o começo) e as faixas já deslocadas por ele.
    pub fn parts(&self) -> (SharedString, Vec<Range<usize>>) {
        let prefix = self.prefix.as_deref().unwrap_or("");
        let text = self.text.as_ref();
        let shift = prefix.len();
        let mut ranges: Vec<Range<usize>> = self
            .ranges
            .iter()
            .filter(|r| {
                r.start < r.end
                    && r.end <= text.len()
                    && text.is_char_boundary(r.start)
                    && text.is_char_boundary(r.end)
            })
            .map(|r| r.start + shift..r.end + shift)
            .collect();
        ranges.sort_by_key(|r| r.start);
        // Faixas que se cruzam viram uma.
        let mut merged: Vec<Range<usize>> = Vec::with_capacity(ranges.len());
        for r in ranges {
            match merged.last_mut() {
                Some(last) if r.start <= last.end => last.end = last.end.max(r.end),
                _ => merged.push(r),
            }
        }
        let full: SharedString = if shift == 0 {
            self.text.clone()
        } else {
            format!("{prefix}{text}").into()
        };
        (full, merged)
    }
}

impl RenderOnce for HighlightedText {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let (text, ranges) = self.parts();
        let strong = HighlightStyle {
            color: Some(theme.foreground),
            font_weight: Some(if self.title {
                crate::kit::FontWeight::SEMIBOLD
            } else {
                crate::kit::FontWeight::MEDIUM
            }),
            ..HighlightStyle::default()
        };
        let styled = StyledText::new(text).with_highlights(ranges.into_iter().map(|r| (r, strong)));
        let line = div().min_w_0().truncate();
        if self.title {
            line.child(styled)
        } else {
            line.text_color(theme.muted_foreground).child(styled)
        }
    }
}

/// O que a lista desenha numa posição.
pub enum SearchResultRow {
    /// Título de seção.
    Header(SharedString),
    /// Um resultado: a linha de uma conversa, de um contato ou de uma
    /// mensagem, montada com [`crate::ConversationRow`] (`selected` marca a
    /// medida do portão; a linha já vem com o `Item::selected`).
    Result { item: Box<Item>, selected: bool },
    /// A busca ainda roda.
    Loading(SharedString),
}

impl SearchResultRow {
    /// Um resultado. `selected` é a linha da seleção do teclado: vai para o
    /// [`Item::selected`] e para a medida do portão.
    pub fn result(item: Item, selected: bool) -> Self {
        Self::Result {
            item: Box::new(item.selected(selected)),
            selected,
        }
    }
}

type RenderRow = Box<dyn FnMut(usize, &mut Window, &mut App) -> SearchResultRow>;

/// A lista de resultados. Quem usa guarda o [`ListState`] (o número de
/// linhas e a rolagem): a cada mudança de resultados, `reset(n)`; para levar
/// a selecionada à vista, [`reveal`].
#[derive(IntoElement)]
pub struct SearchResultList {
    id: SharedString,
    state: ListState,
    render: Option<RenderRow>,
    empty: Option<Empty>,
    busy: bool,
}

impl SearchResultList {
    pub fn new(
        id: impl Into<SharedString>,
        state: &ListState,
        render: impl FnMut(usize, &mut Window, &mut App) -> SearchResultRow + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            state: state.clone(),
            render: Some(Box::new(render)),
            empty: None,
            busy: false,
        }
    }

    /// No lugar da lista quando não há linhas (o estado "sem resultado").
    pub fn empty(mut self, empty: Empty) -> Self {
        self.empty = Some(empty);
        self
    }

    /// A consulta ainda roda. Não muda o desenho (a linha
    /// [`SearchResultRow::Loading`] mostra isso): a medida `search-list` da
    /// lista vale 1, para um roteiro saber que acabou mesmo com a linha
    /// fora da vista.
    pub fn busy(mut self, busy: bool) -> Self {
        self.busy = busy;
        self
    }
}

/// O estado vazio de uma busca: lupa, título e descrição vindos de fora.
pub fn empty_results(
    title: impl Into<SharedString>,
    description: impl Into<SharedString>,
) -> Empty {
    Empty::new().header(
        EmptyHeader::new()
            .media(EmptyMedia::icon(IconName::Search))
            .title(title.into())
            .description(description.into()),
    )
}

/// Leva a linha `ix` à vista, se não está (seleção do teclado).
pub fn reveal(state: &ListState, ix: usize) {
    state.scroll_to_reveal_item(ix);
}

impl RenderOnce for SearchResultList {
    fn render(mut self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let id = self.id.clone();
        let state = crate::probe::here(
            || id.to_string(),
            "search-list",
            crate::probe::square(),
            Some(if self.busy { 1. } else { 0. }),
        );
        let frame = |body: AnyElement| {
            div()
                .relative()
                .size_full()
                .children(state)
                .child(body)
                .into_any_element()
        };
        if self.state.item_count() == 0 {
            return frame(
                div()
                    .id(ElementId::Name(format!("{id}-empty").into()))
                    .relative()
                    .size_full()
                    .flex()
                    .items_center()
                    .justify_center()
                    .p(px(ItemList::PADDING))
                    .children(self.empty.take().map(|empty| {
                        div()
                            .relative()
                            .w_full()
                            .children(crate::probe::here(
                                || format!("{id}-empty"),
                                "search-empty",
                                crate::probe::square(),
                                None,
                            ))
                            .child(empty)
                    }))
                    .into_any_element(),
            );
        }
        let mut render = self.render.take().expect("render");
        // A mesma lista da lista de conversas: margens, espaço entre linhas
        // e o espaço livre da barra vêm do ItemList.
        let list = ItemList::variable(
            ElementId::Name(format!("{id}-scroll").into()),
            &self.state,
            move |ix, window, cx| {
                let row = render(ix, window, cx);
                let (kind, value, interactive, body): (
                    &'static str,
                    Option<f32>,
                    bool,
                    AnyElement,
                ) = match row {
                    SearchResultRow::Header(text) => (
                        "search-header",
                        None,
                        false,
                        SidebarGroupLabel::new(text).into_any_element(),
                    ),
                    SearchResultRow::Result { item, selected } => (
                        "search-result",
                        Some(if selected { 1. } else { 0. }),
                        true,
                        (*item).into_any_element(),
                    ),
                    SearchResultRow::Loading(text) => {
                        ("search-loading", None, false, loading_row(text, cx))
                    }
                };
                let key = || format!("{id}-row-{ix}");
                let probe = if interactive {
                    crate::probe::here_interactive(key, kind, crate::probe::square(), value)
                } else {
                    crate::probe::here(key, kind, crate::probe::square(), value)
                };
                div()
                    .relative()
                    .children(probe)
                    .child(body)
                    .into_any_element()
            },
        )
        .into_any_element();
        frame(list)
    }
}

/// "Carregando": o Spinner e o texto, na altura de um título de seção.
fn loading_row(text: SharedString, cx: &App) -> AnyElement {
    div()
        .h(px(SidebarGroupLabel::HEIGHT))
        .px(px(8.))
        .flex()
        .items_center()
        .gap(px(8.))
        .text_size(px(12.))
        .line_height(px(16.))
        .text_color(cx.theme().muted_foreground)
        .child(Spinner::new().size(16.))
        .child(text)
        .into_any_element()
}
