//! ChatReplyState e ChatReplyBar — **Não existe no coss ui** (extensão do
//! coss-gpui).
//!
//! Responder a uma mensagem numa conversa ([`crate::ChatHistory`]), como o
//! WhatsApp: a mensagem respondida **fica parada no lugar dela** e uma barra
//! acima do compositor ([`ChatReplyBar`]) mostra a quem se responde e o
//! conteúdo citado, com a miniatura da foto, do vídeo, do mapa ou da prévia
//! do documento, ou o ícone do tipo (áudio, documento sem prévia); o botão
//! de cancelar (ou Esc) a tira. Ao enviar, [`ChatReplyState::sent`] devolve a
//! mensagem respondida para a citação da nova.
//!
//! A demonstração do chat do coss levanta a mensagem do balão para cima do
//! compositor ([`crate::chat::ChatReplyPreview`], portado e usado nas
//! páginas Chat Demo e Chat Drawer). Nas conversas dos aplicativos isso foi
//! trocado pela barra (decisão do usuário de 30/11/2026): a mensagem saía do
//! lugar, um balão recebido andava para o lado (a coluna do avatar da camada
//! sem avatar na linha) e o anexo sumia da camada, que só recebia o texto.
//!
//! Peças portadas usadas, sem superfície própria:
//!
//! | Parte | De onde vem |
//! |---|---|
//! | a barra | [`Item`] `outline`, `sm` (a superfície do FramePanel) |
//! | miniatura | [`ItemMedia::image`] (32 px, `rounded-sm`) |
//! | ícone do tipo | [`ItemMedia::icon`] e [`Icon`] |
//! | "Responder a …" e o conteúdo | [`ItemContent`] (FrameTitle e FrameDescription) |
//! | cancelar | [`Button`] `outline` `icon-xs` redondo com o `X`, a dica num [`Tooltip`] (o botão de cancelar do `ChatReplyPreview`) |
//!
//! Medidas para os roteiros ([`crate::probe`]): `reply-preview` (a barra,
//! valor 1), `reply-content` (valor: 1 texto + 2 miniatura + 4 ícone do
//! tipo) e `reply-cancel`.

use std::hash::Hash;
use std::rc::Rc;

use crate::button::{Button, ButtonSize, ButtonVariant};
use crate::icon::{Icon, IconName};
use crate::item::{Item, ItemContent, ItemMedia, ItemSize, ItemVariant};
use crate::kit::{
    App, ClickEvent, Context, ElementId, Entity, ImageSource, IntoElement, ParentElement as _,
    RenderOnce, SharedString, Styled as _, Window, div, prelude::FluentBuilder as _, px,
};
use crate::theme::ActiveTheme as _;
use crate::tooltip::Tooltip;

/// O que uma citação mostra da mensagem citada: quem mandou, o texto (a
/// mensagem, a legenda ou o nome do tipo: "Foto", "Mensagem de voz", o nome
/// do arquivo), o ícone do tipo do anexo e a miniatura. O mesmo conteúdo na
/// barra de resposta ([`ChatReplyBar`]) e na citação da mensagem enviada
/// ([`crate::chat::ChatReplyReference::quote`]).
#[derive(Clone)]
pub struct ChatQuote {
    pub author: SharedString,
    pub text: SharedString,
    pub icon: Option<IconName>,
    pub thumbnail: Option<ImageSource>,
}

impl ChatQuote {
    pub fn new(author: impl Into<SharedString>, text: impl Into<SharedString>) -> Self {
        Self {
            author: author.into(),
            text: text.into(),
            icon: None,
            thumbnail: None,
        }
    }

    /// O ícone do tipo do anexo (áudio, documento, vídeo).
    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }

    /// A miniatura da mídia (foto, vídeo, figurinha, mapa, prévia do
    /// documento).
    pub fn thumbnail(mut self, image: impl Into<ImageSource>) -> Self {
        self.thumbnail = Some(image.into());
        self
    }

    /// O que a citação mostra, para as medidas: 1 texto, 2 miniatura, 4
    /// ícone.
    pub fn content_mask(&self) -> f32 {
        let mut mask = 0.;
        if !self.text.is_empty() {
            mask += 1.;
        }
        if self.thumbnail.is_some() {
            mask += 2.;
        }
        if self.icon.is_some() {
            mask += 4.;
        }
        mask
    }
}

/// O estado da resposta de uma conversa, pela chave das mensagens.
pub struct ChatReplyState<K: Clone + Eq + Hash + 'static> {
    /// `replyTo`: a mensagem respondida.
    reply_to: Option<K>,
}

impl<K: Clone + Eq + Hash + 'static> Default for ChatReplyState<K> {
    fn default() -> Self {
        Self { reply_to: None }
    }
}

impl<K: Clone + Eq + Hash + 'static> ChatReplyState<K> {
    pub fn new() -> Self {
        Self::default()
    }

    /// O botão de responder da mensagem `key`: a barra aparece acima do
    /// compositor (a mensagem não sai do lugar).
    pub fn start(&mut self, key: K, cx: &mut Context<Self>) {
        self.reply_to = Some(key);
        cx.notify();
    }

    /// Cancelar (o botão da barra ou Esc).
    pub fn cancel(&mut self, cx: &mut Context<Self>) {
        if self.reply_to.take().is_some() {
            cx.notify();
        }
    }

    /// Enviada: devolve a mensagem respondida, para a citação da nova.
    pub fn sent(&mut self, cx: &mut Context<Self>) -> Option<K> {
        let replied = self.reply_to.take();
        if replied.is_some() {
            cx.notify();
        }
        replied
    }

    /// A mensagem sendo respondida.
    pub fn replying(&self) -> Option<&K> {
        self.reply_to.as_ref()
    }

    /// A barra da resposta em curso, ou nada. `label`: "Responder a Maya"
    /// (ou "Responder à sua mensagem"); `quote`: o conteúdo da respondida.
    pub fn bar(
        entity: &Entity<Self>,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        quote: ChatQuote,
        cancel_label: impl Into<SharedString>,
        cx: &App,
    ) -> Option<ChatReplyBar> {
        entity.read(cx).reply_to.as_ref()?;
        let cancel = entity.clone();
        Some(
            ChatReplyBar::new(id, label, quote, cancel_label)
                .on_cancel(move |_, cx| cancel.update(cx, |state, cx| state.cancel(cx))),
        )
    }
}

type CancelHandler = Rc<dyn Fn(&mut Window, &mut App)>;

/// A barra da resposta acima do compositor.
#[derive(IntoElement)]
pub struct ChatReplyBar {
    id: ElementId,
    label: SharedString,
    quote: ChatQuote,
    cancel_label: SharedString,
    on_cancel: Option<CancelHandler>,
}

impl ChatReplyBar {
    pub fn new(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        quote: ChatQuote,
        cancel_label: impl Into<SharedString>,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            quote,
            cancel_label: cancel_label.into(),
            on_cancel: None,
        }
    }

    pub fn on_cancel(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_cancel = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for ChatReplyBar {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let mask = self.quote.content_mask();
        let media = match (&self.quote.thumbnail, self.quote.icon) {
            (Some(thumbnail), _) => ItemMedia::image(thumbnail.clone()),
            (None, Some(icon)) => ItemMedia::icon(icon),
            // Só texto: o ícone da citação (`CornerDownRight`).
            (None, None) => ItemMedia::icon(IconName::CornerDownRight),
        };
        // A descrição: com miniatura, o ícone do tipo ao lado do texto (como
        // o WhatsApp: "🎥 Vídeo"); o texto numa linha.
        let kind_icon = self.quote.thumbnail.as_ref().and(self.quote.icon);
        let description = div()
            .flex()
            .items_center()
            .gap(px(6.)) // gap-1.5 do ChatReplyReference
            .min_w_0()
            .when_some(kind_icon, |this, icon| {
                this.child(
                    div()
                        .flex_shrink_0()
                        .child(Icon::new(icon).size(14.).color(theme.muted_foreground)),
                )
            })
            .child(div().min_w_0().truncate().child(self.quote.text.clone()));
        let cancel = self.on_cancel;
        let button = Tooltip::new(
            (self.id.clone(), "cancel-tooltip"),
            Button::new((self.id.clone(), "cancel"))
                .size(ButtonSize::IconXs)
                .variant(ButtonVariant::Outline)
                .radius(999.)
                .accessibility_label(self.cancel_label.clone())
                .icon(IconName::X)
                .when_some(cancel.clone(), |this, cancel| {
                    this.on_click(move |_: &ClickEvent, window, cx| cancel(window, cx))
                }),
        )
        .content(self.cancel_label.clone());
        let cancel_key = crate::probe::key(&self.id, "reply-cancel");
        let cancel_probe = if cancel.is_some() {
            crate::probe::here_interactive(
                || cancel_key,
                "reply-cancel",
                crate::probe::square(),
                None,
            )
        } else {
            crate::probe::here(|| cancel_key, "reply-cancel", crate::probe::square(), None)
        };
        let bar_key = crate::probe::key(&self.id, "reply-preview");
        let content_key = crate::probe::key(&self.id, "reply-content");
        div()
            .relative()
            .children(crate::probe::here(
                || bar_key,
                "reply-preview",
                crate::probe::square(),
                Some(1.),
            ))
            .children(crate::probe::here(
                || content_key,
                "reply-content",
                crate::probe::square(),
                Some(mask),
            ))
            .child(
                Item::new(self.id.clone())
                    .variant(ItemVariant::Outline)
                    .size(ItemSize::Sm)
                    .media(media)
                    .content(
                        ItemContent::new()
                            .title(div().min_w_0().truncate().child(self.label))
                            .description(description),
                    )
                    .action_control(div().relative().child(button).children(cancel_probe)),
            )
    }
}

#[cfg(test)]
mod tests {
    use super::ChatQuote;
    use crate::icon::IconName;

    #[test]
    fn the_content_mask_says_what_the_quote_shows() {
        assert_eq!(ChatQuote::new("Maya", "Oi").content_mask(), 1.);
        assert_eq!(
            ChatQuote::new("Maya", "Mensagem de voz")
                .icon(IconName::Mic)
                .content_mask(),
            5.
        );
        assert_eq!(
            ChatQuote::new("Maya", "Foto")
                .thumbnail(std::path::PathBuf::from("a.png"))
                .content_mask(),
            3.
        );
    }
}
