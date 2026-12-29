//! Page Tabs — **Não existe no coss ui** (extensão do coss-gpui).
//!
//! As abas das páginas abertas de um app (partidas, documentos), como as de um
//! navegador: só a faixa, sem moldura, e a página fica embaixo, desenhada pelo
//! app na cor do fundo. A aba ativa se junta a ela. Os lados são retos, para
//! encostar numa barra lateral ou na borda da janela.
//!
//! | Parte | Peça portada |
//! |---|---|
//! | faixa, rolagem, setas, desbotado e teclado | a [`crate::FolderTabs`], no modo de páginas |
//! | fechar e "+" | [`crate::Button`] `ghost` |
//!
//! - As abas têm todas a mesma largura, entre [`PageTabs::min_width`] e
//!   [`PageTabs::max_width`]: encolhem juntas e, no mínimo, a faixa rola.
//! - Depois de fechar uma com o mouse, as outras não mudam de largura até o
//!   ponteiro sair da faixa: o próximo fechar fica sob ele.
//! - Uma aba nova já aparece pronta e à vista, sem animação: só fechar e mudar
//!   de lugar deslizam (e nada desliza com movimento reduzido).
//! - A aba abre ao apertar, e o arraste a leva para outro lugar. Esc desfaz.
//! - Com o foco numa aba: Delete fecha, Ctrl+Shift+Page Up e Page Down mudam
//!   de lugar. Ctrl+T, Ctrl+W e Ctrl+Tab são do app, que sabe o que abrir.
//!
//! ```ignore
//! let on = || cx.entity();
//! let (show, close, reorder, add) = (on(), on(), on(), on());
//! PageTabs::new("games")
//!     .value(self.shown.clone())
//!     .tabs(self.games.iter().map(|game| {
//!         PageTab::new(game.id.clone())
//!             .icon(IconName::LayoutGrid)
//!             .label(game.name.clone())
//!             .unsaved(game.changed)
//!     }))
//!     .on_value_change(move |id, _, cx| show.update(cx, |this, cx| this.show(id, cx)))
//!     .on_close(move |id, _, cx| close.update(cx, |this, cx| this.close(id, cx)))
//!     .on_reorder(move |from, to, _, cx| {
//!         reorder.update(cx, |this, cx| {
//!             array_move(&mut this.games, from, to);
//!             cx.notify();
//!         })
//!     })
//!     .on_add(move |_, cx| add.update(cx, |this, cx| this.new_game(cx)));
//! ```

use std::rc::Rc;

use crate::folder_tabs::{FolderTabs, Pages};
use crate::icon::IconName;
use crate::kit::{
    AnyElement, App, ElementId, IntoElement, RenderOnce, SharedString, StyleRefinement, Styled,
    Window, base::StyledExt as _,
};
use crate::tabs::{TabState, TabsSize, TabsTab};

/// Uma página aberta.
pub struct PageTab {
    tab: TabsTab,
    unsaved: bool,
    closable: bool,
}

impl PageTab {
    pub fn new(value: impl Into<SharedString>) -> Self {
        Self {
            tab: TabsTab::new(value),
            unsaved: false,
            closable: true,
        }
    }

    pub fn icon(mut self, icon: IconName) -> Self {
        self.tab = self.tab.icon(icon);
        self
    }

    /// O nome; comprido, termina em reticências.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.tab = self.tab.label(label);
        self
    }

    /// Outro conteúdo, montado com o estado da aba.
    pub fn child_with(mut self, child: impl FnOnce(TabState) -> AnyElement + 'static) -> Self {
        self.tab = self.tab.child_with(child);
        self
    }

    pub fn tooltip(mut self, text: impl Into<SharedString>) -> Self {
        self.tab = self.tab.tooltip(text);
        self
    }

    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.tab = self.tab.accessibility_label(label);
        self
    }

    /// Tem mudanças por salvar: uma bolinha no lugar do fechar, que volta com o
    /// ponteiro na aba.
    pub fn unsaved(mut self, unsaved: bool) -> Self {
        self.unsaved = unsaved;
        self
    }

    /// Se pode ser fechada (padrão: sim).
    pub fn closable(mut self, closable: bool) -> Self {
        self.closable = closable;
        self
    }
}

/// A faixa das páginas abertas.
#[derive(IntoElement)]
pub struct PageTabs {
    rail: FolderTabs,
    pages: Pages,
    style: StyleRefinement,
}

impl PageTabs {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            rail: FolderTabs::new(id).size(TabsSize::Sm),
            pages: Pages {
                tabs: Vec::new(),
                min_width: 140.,
                max_width: 200.,
                top_line: true,
                on_close: None,
                on_add: None,
                on_reorder: None,
                close_label: "Close".into(),
                add_label: "New tab".into(),
                unsaved_label: "unsaved".into(),
            },
            style: StyleRefinement::default(),
        }
    }

    pub fn tab(mut self, tab: PageTab) -> Self {
        self.pages.tabs.push((tab.unsaved, tab.closable));
        self.rail = self.rail.tab(tab.tab);
        self
    }

    pub fn tabs(self, tabs: impl IntoIterator<Item = PageTab>) -> Self {
        tabs.into_iter().fold(self, Self::tab)
    }

    /// A página aberta, guardada pelo app.
    pub fn value(mut self, value: impl Into<SharedString>) -> Self {
        self.rail = self.rail.value(value);
        self
    }

    /// A primeira, quando a faixa guarda o próprio estado.
    pub fn default_value(mut self, value: impl Into<SharedString>) -> Self {
        self.rail = self.rail.default_value(value);
        self
    }

    /// A altura (padrão: [`TabsSize::Sm`], 37 px com a linha de baixo).
    pub fn size(mut self, size: TabsSize) -> Self {
        self.rail = self.rail.size(size);
        self
    }

    /// Com abas demais, elas param de encolher aqui, e a faixa rola (padrão:
    /// 140 px).
    pub fn min_width(mut self, width: f32) -> Self {
        self.pages.min_width = width;
        self
    }

    /// A largura de uma aba com lugar de sobra (padrão: 200 px).
    pub fn max_width(mut self, width: f32) -> Self {
        self.pages.max_width = width;
        self
    }

    /// A linha em cima da faixa (padrão: ligada). Desligue se o que está acima
    /// já tem a linha dele.
    pub fn top_line(mut self, line: bool) -> Self {
        self.pages.top_line = line;
        self
    }

    /// As teclas de seta já abrem a página (padrão). Desligado, só movem o foco,
    /// e Enter abre: para páginas pesadas.
    pub fn activate_on_focus(mut self, activate: bool) -> Self {
        self.rail = self.rail.activate_on_focus(activate);
        self
    }

    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.rail = self.rail.accessibility_label(label);
        self
    }

    /// Os textos do leitor de tela: "Close", "New tab" e "unsaved".
    pub fn labels(
        mut self,
        close: impl Into<SharedString>,
        add: impl Into<SharedString>,
        unsaved: impl Into<SharedString>,
    ) -> Self {
        self.pages.close_label = close.into();
        self.pages.add_label = add.into();
        self.pages.unsaved_label = unsaved.into();
        self
    }

    /// E os nomes das setas de rolagem.
    pub fn arrow_labels(
        mut self,
        previous: impl Into<SharedString>,
        next: impl Into<SharedString>,
    ) -> Self {
        self.rail = self.rail.arrow_labels(previous, next);
        self
    }

    /// Recebe o valor da página aberta.
    pub fn on_value_change(
        mut self,
        handler: impl Fn(SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.rail = self.rail.on_value_change(handler);
        self
    }

    /// Pedido para fechar: o botão, o clique do meio ou Delete. O app tira a aba
    /// da lista (ou pergunta antes); sem isto, não há o fechar.
    pub fn on_close(
        mut self,
        handler: impl Fn(SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.pages.on_close = Some(Rc::new(handler));
        self
    }

    /// O "+", depois da última aba e sempre à vista; sem isto, ele não aparece.
    pub fn on_add(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.pages.on_add = Some(Rc::new(handler));
        self
    }

    /// A aba saiu da posição `from` para a `to` ([`crate::dnd::array_move`]); sem
    /// isto, elas não se arrastam.
    pub fn on_reorder(
        mut self,
        handler: impl Fn(usize, usize, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.pages.on_reorder = Some(Rc::new(handler));
        self
    }
}

impl Styled for PageTabs {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for PageTabs {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        self.rail.pages(self.pages).refine_style(&self.style)
    }
}
