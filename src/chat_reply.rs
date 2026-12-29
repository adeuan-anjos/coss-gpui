//! ChatReplyState — **Não existe no coss ui** (extensão do coss-gpui).
//!
//! O estado da resposta da demonstração do chat do coss
//! (`apps/ui/app/chat/chat-demo-state.ts`: `replyTo`, `replyFocus`,
//! `dismissalRef` e `bubbles.current`), numa peça só, para a documentação e
//! os aplicativos ligarem a resposta do mesmo jeito em cima de uma
//! [`crate::ChatHistory`]:
//!
//! 1. cada linha passa a caixa do balão ([`ChatReplyState::bubble`] no
//!    `ChatMessage::bubble_reference`) e se marca levantada
//!    ([`ChatReplyState::is_lifted`] no `ChatMessage::lifted`);
//! 2. o botão de responder da barra de ações chama
//!    [`ChatReplyState::start`] (a mensagem sai do balão) e foca o
//!    compositor;
//! 3. a conversa recebe a camada ([`ChatReplyState::preview`], um
//!    [`ChatReplyPreview`] com cancelar e o fim da saída ligados), fica
//!    `inactive` e com a rolagem `paused` enquanto há resposta
//!    ([`ChatReplyState::is_focused`]);
//! 4. ao enviar, [`ChatReplyState::sent`] (a mensagem desce e some); Esc ou
//!    o botão de cancelar, [`ChatReplyState::cancel`] (volta ao lugar);
//!    apagada enquanto levantada, [`ChatReplyState::removed`] (não há lugar
//!    para onde voltar: desce e some, o `target.source.isConnected` falso do
//!    original).
//!
//! O que a camada mostra é o corpo inteiro da mensagem, como o
//! `ChatDemoMessageBody` da demonstração: citação, texto e o anexo
//! ([`ChatReplyPreview::attachment`] e [`ChatReplyPreview::bare`]), e o
//! avatar só onde a conversa o desenha (sem avatar, a mensagem não anda para
//! o lado). A origem é medida de novo ao sair ([`ChatReplyPreview::source`]):
//! a mensagem volta exatamente para o balão do lugar.
//!
//! Peças portadas usadas: [`ChatReplyPreview`], [`ChatReplyTarget`],
//! [`ChatReplyDismissal`].

use std::cell::RefCell;
use std::collections::HashMap;
use std::hash::Hash;

use crate::base_popup::PopupReference;
use crate::chat::{ChatReplyDismissal, ChatReplyPreview, ChatReplyTarget, ChatSide};
use crate::kit::{AnyElement, Context, ElementId, Entity, ParentElement as _, SharedString};

/// Quantas caixas de balão ficam guardadas (as linhas que passaram pela
/// tela); passando, as mais antigas saem.
const MAX_BUBBLES: usize = 4096;

/// O estado da resposta de uma conversa, pela chave das mensagens.
pub struct ChatReplyState<K: Clone + Eq + Hash + 'static> {
    /// `replyTo`: a mensagem respondida (o compositor mostra "Responder a…").
    reply_to: Option<K>,
    /// `replyFocus`: a levantada; continua até a saída animada terminar.
    focus: Option<(K, ChatReplyTarget)>,
    /// `dismissalRef`.
    dismissal: ChatReplyDismissal,
    /// A levantada foi apagada (`target.source.isConnected` falso).
    source_gone: bool,
    /// `bubbles.current`: a caixa de cada balão desenhado.
    bubbles: RefCell<HashMap<K, PopupReference>>,
    order: RefCell<Vec<K>>,
}

impl<K: Clone + Eq + Hash + 'static> Default for ChatReplyState<K> {
    fn default() -> Self {
        Self {
            reply_to: None,
            focus: None,
            dismissal: ChatReplyDismissal::Cancel,
            source_gone: false,
            bubbles: RefCell::default(),
            order: RefCell::default(),
        }
    }
}

impl<K: Clone + Eq + Hash + 'static> ChatReplyState<K> {
    pub fn new() -> Self {
        Self::default()
    }

    /// A caixa do balão da mensagem `key`, para o
    /// `ChatMessage::bubble_reference` da linha.
    pub fn bubble(&self, key: &K) -> PopupReference {
        let mut bubbles = self.bubbles.borrow_mut();
        if let Some(reference) = bubbles.get(key) {
            return reference.clone();
        }
        let reference = PopupReference::new();
        bubbles.insert(key.clone(), reference.clone());
        let mut order = self.order.borrow_mut();
        order.push(key.clone());
        if order.len() > MAX_BUBBLES {
            let old = order.remove(0);
            bubbles.remove(&old);
        }
        reference
    }

    /// `onReply`: a mensagem `key` (primeira do grupo ou não) sai do balão
    /// para a camada. `false` se o balão ainda não foi desenhado.
    pub fn start(&mut self, key: K, first_in_group: bool, cx: &mut Context<Self>) -> bool {
        // Uma levantada ainda saindo: a conversa está coberta e inativa; uma
        // nova começaria com o estado da saída dela (mesma chave).
        if self.focus.is_some() {
            return false;
        }
        let Some(target) = self
            .bubbles
            .borrow()
            .get(&key)
            .and_then(|bubble| ChatReplyTarget::from_reference(bubble, first_in_group))
        else {
            return false;
        };
        self.dismissal = ChatReplyDismissal::Cancel;
        self.source_gone = false;
        self.focus = Some((key.clone(), target));
        self.reply_to = Some(key);
        cx.notify();
        true
    }

    /// `cancelReply`: a mensagem volta ao lugar.
    pub fn cancel(&mut self, cx: &mut Context<Self>) {
        if self.reply_to.take().is_some() {
            self.dismissal = ChatReplyDismissal::Cancel;
            cx.notify();
        }
    }

    /// Enviada: devolve a mensagem respondida (para a citação da nova) e a
    /// levantada desce e some.
    pub fn sent(&mut self, cx: &mut Context<Self>) -> Option<K> {
        let replied = self.reply_to.take();
        if replied.is_some() {
            self.dismissal = ChatReplyDismissal::Send;
            cx.notify();
        }
        replied
    }

    /// A mensagem `key` foi apagada: se era a levantada, a resposta acaba e
    /// a camada sai com ela (não há balão para onde voltar).
    pub fn removed(&mut self, key: &K, cx: &mut Context<Self>) {
        if self.focus.as_ref().is_some_and(|(k, _)| k == key) {
            // Sem a mensagem, quem usa não tem mais o corpo para a camada:
            // ela sai junto, sem animação (a saída nunca terminaria).
            self.reply_to = None;
            self.focus = None;
            self.dismissal = ChatReplyDismissal::Cancel;
            self.source_gone = true;
            cx.notify();
        }
        self.bubbles.borrow_mut().remove(key);
    }

    /// A mensagem sendo respondida.
    pub fn replying(&self) -> Option<&K> {
        self.reply_to.as_ref()
    }

    /// Há uma mensagem levantada (entrando, parada ou saindo): a conversa
    /// fica `inactive` e a rolagem `paused`.
    pub fn is_focused(&self) -> bool {
        self.focus.is_some()
    }

    /// A linha `key` está levantada (o balão some do lugar).
    pub fn is_lifted(&self, key: &K) -> bool {
        self.focus.as_ref().is_some_and(|(k, _)| k == key)
    }

    /// A mensagem levantada.
    pub fn focused(&self) -> Option<&K> {
        self.focus.as_ref().map(|(k, _)| k)
    }

    /// A camada da resposta ([`ChatReplyPreview`]) com o corpo da mensagem
    /// levantada, ou nada sem resposta. `id`: estável por conversa; o
    /// componente acrescenta a mensagem. `avatar`: só se a conversa desenha
    /// avatares. Com anexo, quem usa acrescenta
    /// [`ChatReplyPreview::attachment`] (e os filhos de depois dele, a
    /// legenda) ou [`ChatReplyPreview::bare`] no que voltar.
    #[allow(clippy::too_many_arguments)]
    pub fn preview(
        entity: &Entity<Self>,
        id: impl Into<ElementId>,
        side: ChatSide,
        author: impl Into<SharedString>,
        reply_label: impl Into<SharedString>,
        cancel_label: impl Into<SharedString>,
        avatar: Option<AnyElement>,
        children: Vec<AnyElement>,
        cx: &crate::kit::App,
    ) -> Option<ChatReplyPreview>
    where
        K: std::fmt::Display,
    {
        let state = entity.read(cx);
        let (key, target) = state.focus.clone()?;
        let source = state.bubbles.borrow().get(&key).cloned();
        let cancel = entity.clone();
        let exit = entity.clone();
        let id: ElementId = id.into();
        let mut preview = ChatReplyPreview::new(
            ElementId::Name(format!("{id}-reply-{key}").into()),
            target,
            side,
            author,
            reply_label,
            cancel_label,
        )
        .present(state.reply_to.is_some())
        .dismissal(state.dismissal)
        .source_connected(!state.source_gone)
        .on_cancel(move |_, cx| cancel.update(cx, |state, cx| state.cancel(cx)))
        // `onExitComplete`: `setReplyFocus(null)`.
        .on_exit_complete(move |_, cx| {
            exit.update(cx, |state, cx| {
                if state.reply_to.is_none() {
                    state.focus = None;
                    cx.notify();
                }
            })
        })
        .children(children);
        if let Some(source) = source {
            preview = preview.source(source);
        }
        if let Some(avatar) = avatar {
            preview = preview.avatar(avatar);
        }
        Some(preview)
    }
}
