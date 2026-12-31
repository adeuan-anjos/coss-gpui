//! Item List — **Não existe no coss ui** (extensão do coss-gpui): lista
//! rolável de linhas ([`crate::Item`]).
//!
//! A peça dona de "uma lista de linhas que rola": a lista de conversas e os
//! resultados de busca do Zapzap ([`crate::SearchResultList`]) usam esta, e
//! nenhuma tela monta a própria área de rolagem com linhas (a regra anti
//! duplicação do portão reprova). Assim as duas listas têm as mesmas
//! margens, o mesmo espaço entre linhas e o mesmo espaço livre para a barra.
//!
//! O arranjo segue o Sidebar do coss (`sidebar.tsx`: o `SidebarContent` é um
//! `ScrollArea`, o `SidebarGroup` tem `p-2` e o `SidebarMenu` `gap-1`),
//! ainda não portado; os números vêm de lá. Variante documentada: no coss a
//! barra fica por cima das linhas (o `SidebarGroup` tem só 8 px dos lados e a
//! trilha ocupa de 4 a 10 px da borda), e o destaque de hover e da seleção
//! passaria por baixo dela. Aqui os lados têm o espaço da barra mais o
//! `gap-1` ([`ItemList::SIDE`], 14 px, iguais dos dois lados), sem o
//! `scrollbar_gutter` (que deixaria só a direita mais larga). A regra do
//! espaço da barra ([`crate::bar_space`]) confere isso em todo roteiro.
//!
//! | Parte | Componente portado |
//! |---|---|
//! | rolagem e barra | [`crate::ScrollArea::virtualized`] (linhas da mesma altura) e [`crate::ScrollArea::variable_list`] (alturas diferentes) |
//! | linha | [`crate::Item`] (ou o que quem usa passar: um título de seção, "carregando") |
//!
//! ```ignore
//! ItemList::uniform("chats", chats.len(), 62., move |range, window, cx| rows(range))
//!     .track_scroll(&handle);
//! ItemList::variable("results", &list_state, move |ix, window, cx| row(ix));
//! ```

use std::ops::Range;
use std::rc::Rc;

use crate::kit::{
    AnyElement, App, ElementId, InteractiveElement as _, IntoElement, KeyUpEvent, ListOffset,
    ListState, ParentElement as _, RenderOnce, ScrollStrategy, Styled as _,
    UniformListScrollHandle, Window, div, px,
};
use crate::scroll_area::{SCROLLBAR_MARGIN, SCROLLBAR_SIZE, ScrollArea};

type RenderRange = Rc<dyn Fn(Range<usize>, &mut Window, &mut App) -> Vec<AnyElement>>;
type RenderRow = Box<dyn FnMut(usize, &mut Window, &mut App) -> AnyElement>;

enum Body {
    Uniform {
        count: usize,
        item_height: f32,
        render: RenderRange,
        handle: Option<UniformListScrollHandle>,
    },
    Variable {
        state: ListState,
        render: RenderRow,
        known: bool,
    },
}

/// A lista. Quem usa dá as linhas; a lista põe o espaço em volta.
#[derive(IntoElement)]
pub struct ItemList {
    id: ElementId,
    body: Body,
    surface: Option<crate::kit::Hsla>,
    keys: bool,
}

impl ItemList {
    /// Em cima da primeira linha e embaixo da última (`p-2` do
    /// `SidebarGroup`).
    pub const PADDING: f32 = 8.;
    /// Entre as linhas (`gap-1` do `SidebarMenu`).
    pub const GAP: f32 = 4.;
    /// Dos lados, igual nos dois: o espaço da barra (4 px da borda e 6 da
    /// trilha) mais o `GAP` até as linhas.
    pub const SIDE: f32 = SCROLLBAR_MARGIN + SCROLLBAR_SIZE + Self::GAP;

    /// A altura que uma linha de `item_height` ocupa numa lista uniforme
    /// (com o espaço até a próxima).
    pub const fn row_height(item_height: f32) -> f32 {
        item_height + Self::GAP
    }

    /// Lista virtual de `count` linhas da mesma altura (`item_height`, sem o
    /// espaço entre elas). `render` recebe o intervalo à vista e devolve uma
    /// linha por índice.
    pub fn uniform<R: IntoElement>(
        id: impl Into<ElementId>,
        count: usize,
        item_height: f32,
        render: impl Fn(Range<usize>, &mut Window, &mut App) -> Vec<R> + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            body: Body::Uniform {
                count,
                item_height,
                render: Rc::new(move |range, window, cx| {
                    render(range, window, cx)
                        .into_iter()
                        .map(IntoElement::into_any_element)
                        .collect()
                }),
                handle: None,
            },
            surface: None,
            keys: true,
        }
    }

    /// Lista virtual de linhas de alturas diferentes, guiada pelo
    /// `ListState` de quem usa (o número de linhas e a rolagem).
    pub fn variable(
        id: impl Into<ElementId>,
        state: &ListState,
        render: impl FnMut(usize, &mut Window, &mut App) -> AnyElement + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            body: Body::Variable {
                state: state.clone(),
                render: Box::new(render),
                known: false,
            },
            surface: None,
            keys: true,
        }
    }

    /// Cor por trás da lista ([`ScrollArea::surface`]).
    pub(crate) fn surface(mut self, color: crate::kit::Hsla) -> Self {
        self.surface = Some(color);
        self
    }

    /// Sem foco nem teclas de rolagem próprios: quem está em volta cuida do
    /// teclado ([`crate::TreeGrid`]).
    pub(crate) fn no_keys(mut self) -> Self {
        self.keys = false;
        self
    }

    /// Lista variável em que quem usa já deu ao `ListState` a altura das
    /// linhas ([`Self::row_height`] em `reset_with_uniform_height`): as que
    /// estão fora da tela não são montadas em segundo plano para acertar a
    /// barra ([`ScrollArea::known_heights`]).
    pub fn known_heights(mut self) -> Self {
        if let Body::Variable { known, .. } = &mut self.body {
            *known = true;
        }
        self
    }

    /// Lista variável: troca as linhas `range` por `count` novas (os
    /// resultados de uma busca chegando em lotes), mantendo a rolagem do
    /// usuário. A lista no começo continua no começo: o `ListState` do GPUI
    /// guarda a linha do topo e, com linhas entrando acima dela, iria junto
    /// com ela para baixo (a busca abria rolada até "carregando", no fim). É
    /// o que o navegador faz: o *scroll anchoring* do Chrome não ancora com
    /// `scrollTop` 0. Não serve para um histórico que carrega páginas
    /// antigas acima (a `ChatHistory`): lá a linha à vista tem de ficar
    /// parada, e o topo pediria a página seguinte sem parar.
    pub fn splice(state: &ListState, range: Range<usize>, count: usize) {
        let at_start = state.logical_scroll_top() == ListOffset::default();
        state.splice(range, count);
        if at_start {
            state.scroll_to(ListOffset::default());
        }
    }

    /// Lista uniforme: o `UniformListScrollHandle` de quem usa (ler a
    /// posição, levar uma linha à vista).
    pub fn track_scroll(mut self, handle: &UniformListScrollHandle) -> Self {
        if let Body::Uniform { handle: slot, .. } = &mut self.body {
            *slot = Some(handle.clone());
        }
        self
    }
}

impl RenderOnce for ItemList {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        // O espaço até a próxima linha fica dentro de cada uma (metade em
        // cima, metade embaixo) e o resto do `PADDING` no `content_padding`,
        // que também conta dos lados. Nas duas listas: nenhuma linha muda de
        // altura por ser a primeira ou a última (um `splice` que troca a
        // última linha não deixa uma altura medida velha).
        let edge = ItemList::PADDING - ItemList::GAP / 2.;
        let id = self.id.clone();
        let mut area = ScrollArea::new(self.id)
            .content_padding(edge)
            .list(!self.keys);
        if let Some(color) = self.surface {
            area = area.surface(color);
        }
        // O foco que chega pelo Tab a uma linha fora da vista a traz à vista,
        // como o navegador faz com o foco (`focus()` rola até o elemento). A
        // tecla solta já chega pelo caminho do foco novo.
        let row = move |child: AnyElement, reveal: Rc<dyn Fn()>| {
            div()
                .py(px(ItemList::GAP / 2.))
                .px(px(ItemList::SIDE - edge))
                .on_key_up(move |event: &KeyUpEvent, _, _| {
                    if event.keystroke.key == "tab" {
                        reveal();
                    }
                })
                .child(child)
        };
        match self.body {
            Body::Uniform {
                count,
                item_height,
                render,
                handle,
            } => {
                let height = ItemList::row_height(item_height);
                // Sem a alça de quem usa, uma guardada pela lista (para levar
                // a linha focada à vista).
                let handle = handle.unwrap_or_else(|| {
                    window
                        .use_keyed_state(ElementId::from((id.clone(), "scroll")), cx, |_, _| {
                            UniformListScrollHandle::new()
                        })
                        .read(cx)
                        .clone()
                });
                let area = area.track_list_scroll(&handle);
                area.virtualized(count, move |range, window, cx| {
                    let start = range.start;
                    render(range, window, cx)
                        .into_iter()
                        .enumerate()
                        .map(|(i, child)| {
                            let handle = handle.clone();
                            let reveal: Rc<dyn Fn()> = Rc::new(move || {
                                handle.scroll_to_item(start + i, ScrollStrategy::Nearest)
                            });
                            row(child, reveal).h(px(height))
                        })
                        .collect::<Vec<_>>()
                })
            }
            Body::Variable {
                state,
                mut render,
                known,
            } => {
                let list = state.clone();
                let area = if known { area.known_heights() } else { area };
                area.variable_list(&state, move |ix, window, cx| {
                    let list = list.clone();
                    let reveal: Rc<dyn Fn()> = Rc::new(move || list.scroll_to_reveal_item(ix));
                    row(render(ix, window, cx), reveal).into_any_element()
                })
            }
        }
    }
}
