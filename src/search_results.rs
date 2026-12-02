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
//! | linha | [`crate::Item`] (o mesmo da lista de conversas), foto [`crate::Avatar`] |
//! | linha selecionada (teclado) | `Item::selected` (o destaque do item de menu) |
//! | trecho destacado | [`HighlightedText`]: as cores do `ItemContent` (`foreground` e `muted-foreground`) e o `font-medium` do título |
//! | carregando | [`crate::Spinner`] com o texto em `muted-foreground` |
//! | sem resultado | [`crate::Empty`] |
//! | rolagem | [`crate::ScrollArea::variable_list`] |
//!
//! Partes medidas pelo portão: `search-result` (valor 1 na selecionada),
//! `search-header`, `search-loading`, `search-empty`.

use std::ops::Range;
use std::rc::Rc;

use crate::kit::{
    AnyElement, App, ClickEvent, ElementId, HighlightStyle, InteractiveElement as _, IntoElement,
    ListState, ParentElement, RenderOnce, SharedString, Styled, StyledText, Window, div, px,
};
use crate::theme::ActiveTheme;
use crate::{
    Empty, EmptyHeader, EmptyMedia, IconName, Item, ItemContent, ItemMedia, ScrollArea,
    SidebarGroupLabel, Spinner,
};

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

type ClickHandler = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// Uma linha de resultado: foto, título, um texto à direita do título (a
/// data) e a descrição (um [`HighlightedText`] ou texto simples). Vira um
/// [`Item`], como as linhas da lista de conversas.
pub struct SearchResultItem {
    id: ElementId,
    media: AnyElement,
    title: AnyElement,
    title_end: Option<SharedString>,
    description: Option<AnyElement>,
    selected: bool,
    label: Option<SharedString>,
    on_click: Option<ClickHandler>,
}

impl SearchResultItem {
    pub fn new(id: impl Into<ElementId>, media: impl IntoElement, title: impl IntoElement) -> Self {
        Self {
            id: id.into(),
            media: media.into_any_element(),
            title: title.into_any_element(),
            title_end: None,
            description: None,
            selected: false,
            label: None,
            on_click: None,
        }
    }

    /// O texto pequeno à direita do título (a data).
    pub fn title_end(mut self, text: impl Into<SharedString>) -> Self {
        self.title_end = Some(text.into());
        self
    }

    pub fn description(mut self, description: impl IntoElement) -> Self {
        self.description = Some(description.into_any_element());
        self
    }

    /// A linha da seleção do teclado.
    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }

    /// O `Item` da linha (a cor da data vem do tema de quem chama).
    pub fn item(self, cx: &App) -> Item {
        let muted = cx.theme().muted_foreground;
        let mut content = ItemContent::new().title(self.title);
        if let Some(end) = self.title_end {
            content = content.title_end(
                div()
                    .flex_shrink_0()
                    .text_size(px(12.))
                    .line_height(px(16.))
                    .text_color(muted)
                    .child(end),
            );
        }
        if let Some(description) = self.description {
            content = content.description(description);
        }
        let mut item = Item::new(self.id)
            .media(ItemMedia::new(self.media))
            .content(content)
            .selected(self.selected);
        if let Some(label) = self.label {
            item = item.accessibility_label(label);
        }
        if let Some(handler) = self.on_click {
            item = item.on_click(move |event, window, cx| handler(event, window, cx));
        }
        item
    }
}

/// O que a lista desenha numa posição.
pub enum SearchResultRow {
    /// Título de seção.
    Header(SharedString),
    /// Um resultado (`selected` marca a medida do portão).
    Result { item: Box<Item>, selected: bool },
    /// A busca ainda roda.
    Loading(SharedString),
}

impl SearchResultRow {
    pub fn result(item: SearchResultItem, cx: &App) -> Self {
        let selected = item.selected;
        Self::Result {
            item: Box::new(item.item(cx)),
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
    padding: f32,
    gap: f32,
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
            padding: 8.,
            gap: 4.,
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

    /// Espaço em volta da lista (padrão 8 px, o `p-2` da lista do Command).
    pub fn padding(mut self, padding: f32) -> Self {
        self.padding = padding;
        self
    }

    /// Espaço entre as linhas (padrão 4 px, o `gap-1` do SidebarMenu).
    pub fn gap(mut self, gap: f32) -> Self {
        self.gap = gap;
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
                    .p(px(self.padding))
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
        let (padding, gap) = (self.padding, self.gap);
        let rows = self.state.item_count();
        let list = ScrollArea::new(ElementId::Name(format!("{id}-scroll").into()))
            .variable_list(&self.state, move |ix, window, cx| {
                let row = render(ix, window, cx);
                // O espaço de fora fica dentro da primeira e da última linha.
                let top = if ix == 0 { padding } else { gap / 2. };
                let bottom = if ix + 1 == rows { padding } else { gap / 2. };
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
                    .pt(px(top))
                    .pb(px(bottom))
                    .px(px(padding))
                    .child(div().relative().children(probe).child(body))
                    .into_any_element()
            })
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
