//! DialogNavigation — **Não existe no coss ui**: o coss tem o `Dialog` e o
//! aninhamento de Dialogs (`p-dialog-3`), mas nenhuma navegação de páginas
//! dentro do mesmo popup. Um app de conversas abre telas de detalhe dentro
//! do mesmo modal (dados da conversa → mídia → uma foto; nova conversa →
//! novo grupo), com voltar, sem empilhar popups.
//!
//! Só monta peças portadas: o [`DialogPopup`] com [`DialogHeader`],
//! [`DialogTitle`], [`DialogDescription`], [`DialogPanel`] e
//! [`DialogFooter`], e o [`Button`] `ghost`/`icon-sm` com a seta para voltar.
//!
//! Comportamento:
//!
//! - [`DialogNavigation::push`] abre uma página por cima; [`DialogNavigation::back`] volta;
//! - Esc numa página volta uma página; na raiz fecha o Dialog (o Esc do
//!   próprio Dialog); clique fora fecha em qualquer página;
//! - trocar de página devolve o foco ao popup (o botão clicado some),
//!   depois que a página nova foi desenhada (antes, o primeiro focável
//!   ainda seria um da página velha, que some com ele);
//! - o Dialog fechado volta à raiz;
//! - cada página guarda a própria rolagem (o id da [`DialogPanel`] leva a
//!   chave da página).

use std::rc::Rc;

use crate::button::{Button, ButtonSize, ButtonVariant};
use crate::dialog::{
    DialogDescription, DialogFooter, DialogHandle, DialogHeader, DialogPanel, DialogPopup,
    DialogTitle,
};
use crate::icon::IconName;
use crate::kit::{
    AnyElement, App, Entity, IntoElement, ParentElement as _, SharedString, Styled as _, Window,
    div, px,
};

/// As páginas abertas por cima da raiz (a raiz não entra).
#[derive(Default)]
pub struct DialogPages {
    pages: Vec<SharedString>,
    /// Quadros até devolver o foco: 2 ao trocar de página, 1 com a página
    /// nova desenhada, 0 sem nada a fazer.
    refocus: u8,
}

/// A navegação de um Dialog: a pilha de páginas, guardada pelo id.
#[derive(Clone)]
pub struct DialogNavigation {
    pages: Entity<DialogPages>,
    dialog: DialogHandle,
}

impl DialogNavigation {
    /// A pilha guardada com este id. Com o Dialog fechado (e a saída
    /// terminada), volta à raiz.
    pub fn new(
        id: impl Into<crate::kit::ElementId>,
        dialog: &DialogHandle,
        window: &mut Window,
        cx: &mut App,
    ) -> Self {
        let id: crate::kit::ElementId = id.into();
        let pages = window.use_keyed_state((id, "dialog-pages"), cx, |_, _| DialogPages::default());
        let (_, running) = dialog.progress(cx);
        if !dialog.is_open(cx) && !running && !pages.read(cx).pages.is_empty() {
            pages.update(cx, |p, _| p.pages.clear());
        }
        match pages.read(cx).refocus {
            2 => {
                pages.update(cx, |p, _| p.refocus = 1);
                window.request_animation_frame();
            }
            1 => {
                pages.update(cx, |p, _| p.refocus = 0);
                dialog.refocus(window, cx);
            }
            _ => {}
        }
        Self {
            pages,
            dialog: dialog.clone(),
        }
    }

    /// A página da frente (`None` na raiz).
    pub fn page(&self, cx: &App) -> Option<SharedString> {
        self.pages.read(cx).pages.last().cloned()
    }

    /// Quantas páginas há por cima da raiz.
    pub fn depth(&self, cx: &App) -> usize {
        self.pages.read(cx).pages.len()
    }

    /// Abre `page` por cima da atual.
    pub fn push(&self, page: impl Into<SharedString>, window: &mut Window, cx: &mut App) {
        let page = page.into();
        self.pages.update(cx, |p, cx| {
            p.pages.push(page);
            p.refocus = 2;
            cx.notify();
        });
        // Até a página nova aparecer, o foco fica no popup (o Esc volta).
        self.dialog.focus_popup(window, cx);
    }

    /// Volta uma página; `false` na raiz.
    pub fn back(&self, window: &mut Window, cx: &mut App) -> bool {
        let popped = self.pages.update(cx, |p, cx| {
            let popped = p.pages.pop().is_some();
            if popped {
                p.refocus = 2;
            }
            cx.notify();
            popped
        });
        if popped {
            self.dialog.focus_popup(window, cx);
        }
        popped
    }

    /// O popup da página: o cabeçalho (com voltar fora da raiz), o corpo e
    /// o rodapé.
    pub fn popup(&self, page: DialogPage, cx: &App) -> DialogPopup {
        let depth = self.depth(cx);
        let back = (depth > 0).then(|| {
            let nav = self.clone();
            // gpui: o botão de 28 px (`icon-sm`: `sm:size-7`) centrado na
            // linha de 20 do título sem aumentar o cabeçalho, e o ícone de 16
            // (6 px dentro do botão) alinhado à margem do texto (`p-6`).
            div().my(px(-4.)).ml(px(-6.)).child(
                Button::new(("coss-dialog-back", self.dialog.entity_id()))
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::IconSm)
                    .icon(IconName::ChevronLeft)
                    .accessibility_label(page.back_label.clone())
                    .on_click(move |_, window, cx| {
                        nav.back(window, cx);
                    }),
            )
        });
        let title = div()
            .flex()
            .items_center()
            .gap(px(8.)) // gpui: entre o voltar e o título, o `gap-2` do cabeçalho
            .children(back)
            .child(DialogTitle::new(page.title));
        let description = page.description.map(DialogDescription::new);
        let header = match page.action {
            None => DialogHeader::new().child(title).children(description),
            // O título e a descrição numa coluna (o `gap-2` do cabeçalho) e a
            // ação à direita; com o X, a ação para antes dele (o botão de 36
            // a 8 px da borda, mais o `gap-2`).
            Some(action) => DialogHeader::new()
                .flex_row()
                .items_center()
                .gap(px(12.)) // gpui: entre o título e a ação (extensão)
                .pr(px(if page.close_button { 52. } else { 24. })) // gpui: a ação para antes do X (8 + 36 + gap-2) ou no p-6
                // Com o X, a linha do título e da ação fica no centro dele:
                // medido na tela, a ação de 32 começa a 8 (o ícone do X vai de
                // 18 a 34 da borda do cabeçalho).
                .pt(px(if page.close_button { 8. } else { 24. })) // gpui: centro da linha = centro do X
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .flex_1()
                        .min_w_0()
                        .gap(px(8.)) // gpui: o gap-2 do cabeçalho, agora na coluna dos títulos
                        .child(title)
                        .children(description),
                )
                .child(action),
        };
        let nav = self.clone();
        let mut popup = DialogPopup::new()
            .show_close_button(page.close_button)
            .close_label(page.close_label)
            .header(header)
            .on_escape(Rc::new(move |window, cx| nav.back(window, cx)));
        for part in page.body {
            popup = match part {
                Body::Panel(panel) => popup.panel(*panel),
                Body::Element(element) => popup.child(element),
            };
        }
        match page.footer {
            Some(footer) => popup.footer(footer),
            None => popup,
        }
    }
}

enum Body {
    Panel(Box<DialogPanel>),
    Element(AnyElement),
}

/// Uma página: título, descrição, corpo e rodapé.
pub struct DialogPage {
    title: SharedString,
    description: Option<SharedString>,
    back_label: SharedString,
    close_button: bool,
    close_label: SharedString,
    action: Option<AnyElement>,
    body: Vec<Body>,
    footer: Option<DialogFooter>,
}

impl DialogPage {
    pub fn new(title: impl Into<SharedString>) -> Self {
        Self {
            title: title.into(),
            description: None,
            back_label: "Back".into(),
            close_button: true,
            close_label: "Close".into(),
            action: None,
            body: Vec::new(),
            footer: None,
        }
    }

    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// O nome acessível do botão de voltar (padrão "Back").
    pub fn back_label(mut self, label: impl Into<SharedString>) -> Self {
        self.back_label = label.into();
        self
    }

    /// O X do Dialog (padrão `true`).
    pub fn close_button(mut self, show: bool) -> Self {
        self.close_button = show;
        self
    }

    /// O nome acessível do X (padrão "Close").
    pub fn close_label(mut self, label: impl Into<SharedString>) -> Self {
        self.close_label = label.into();
        self
    }

    /// Uma peça à direita do título, no mesmo cabeçalho (um campo de busca,
    /// um botão), antes do X: o `DialogHeader` em linha
    /// (`flex-row items-center`), com o título e a descrição numa coluna
    /// que ocupa o resto.
    pub fn action(mut self, action: impl IntoElement) -> Self {
        self.action = Some(action.into_any_element());
        self
    }

    /// O corpo rolável (use a chave da página no id para guardar a rolagem).
    pub fn panel(mut self, panel: DialogPanel) -> Self {
        self.body.push(Body::Panel(Box::new(panel)));
        self
    }

    /// Outro corpo (uma [`crate::ItemList`] virtual, abas).
    pub fn child(mut self, child: impl IntoElement) -> Self {
        self.body.push(Body::Element(child.into_any_element()));
        self
    }

    pub fn footer(mut self, footer: DialogFooter) -> Self {
        self.footer = Some(footer);
        self
    }
}
