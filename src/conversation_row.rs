//! **Não existe no coss ui**. Linha de conversa construída sobre o Item.
//! Avatar → ItemMedia; nome e prévia → ItemContent; horário → texto de 12 px
//! no fim do título; contador → Badge pequeno.
//!
//! A peça dona de "linha com foto, título e descrição": a lista de conversas
//! e os resultados de busca (conversas, contatos e mensagens, com o trecho
//! encontrado num [`crate::HighlightedText`]) usam esta. O título e a prévia
//! aceitam qualquer elemento (texto simples ou o texto com destaque); a
//! altura, os espaços e o hover são os do Item.
//!
//! ```ignore
//! ConversationRow::new("chat-1", "Studio")
//!     .time("10:42")
//!     .preview("Audio export finished")
//!     .status("chat-1-unread", ConversationStatus { unread: Some(3), ..Default::default() })
//!     .item(Avatar::new().size(40.).fallback("ST"), cx.theme().muted_foreground);
//! ```
use crate::kit::{
    AnyElement, ElementId, Hsla, IntoElement, ParentElement, SharedString, Styled, div,
    prelude::FluentBuilder as _, px,
};
use crate::{Badge, BadgeSize, Icon, IconName, Item, ItemContent, ItemMedia};

#[derive(Default)]
pub struct ConversationStatus {
    pub favorite: bool,
    pub muted: bool,
    pub pinned: bool,
    /// None: lida; Some(0): marca sem número.
    pub unread: Option<u32>,
}

pub struct ConversationRow {
    id: ElementId,
    title: AnyElement,
    time: Option<SharedString>,
    preview: Option<AnyElement>,
    status: Option<(SharedString, ConversationStatus)>,
}

impl ConversationRow {
    /// `title`: o nome (texto ou [`crate::HighlightedText::title`]).
    pub fn new(id: impl Into<ElementId>, title: impl IntoElement) -> Self {
        Self {
            id: id.into(),
            title: title.into_any_element(),
            time: None,
            preview: None,
            status: None,
        }
    }

    /// O horário (ou a data) no fim da linha do título.
    pub fn time(mut self, time: impl Into<SharedString>) -> Self {
        self.time = Some(time.into());
        self
    }

    /// A linha de baixo: a prévia da última mensagem, o recado do contato ou
    /// o trecho encontrado.
    pub fn preview(mut self, preview: impl IntoElement) -> Self {
        self.preview = Some(preview.into_any_element());
        self
    }

    /// As marcas no fim da linha de baixo (favorita, silenciada, fixada e o
    /// contador, com o id do Badge).
    pub fn status(mut self, badge_id: impl Into<SharedString>, status: ConversationStatus) -> Self {
        self.status = Some((badge_id.into(), status));
        self
    }

    pub fn item(self, avatar: impl IntoElement, muted: Hsla) -> Item {
        let mut content = ItemContent::new().title(self.title);
        if let Some(time) = self.time {
            content = content.title_end(
                div()
                    .text_size(px(12.))
                    .line_height(px(16.))
                    .text_color(muted)
                    .child(time),
            );
        }
        if let Some(preview) = self.preview {
            content = content.description(preview);
        }
        if let Some((badge_id, marks)) = self.status {
            content = content.description_end(status(marks, muted, badge_id));
        }
        Item::new(self.id)
            .media(ItemMedia::new(avatar))
            .content(content)
    }
}

fn status(status: ConversationStatus, muted: Hsla, badge_id: SharedString) -> impl IntoElement {
    div()
        .flex()
        .items_center()
        .gap(px(4.))
        .when(status.unread.is_some(), |this| {
            this.children(crate::probe::here(
                || badge_id.to_string(),
                "unread-status",
                crate::probe::square(),
                status.unread.map(|n| n as f32),
            ))
        })
        .when(status.favorite, |this| {
            this.child(Icon::new(IconName::Star).size(16.).color(muted))
        })
        .when(status.muted, |this| {
            this.child(Icon::new(IconName::BellOff).size(16.).color(muted))
        })
        .when(status.pinned, |this| {
            this.child(Icon::new(IconName::Pin).size(16.).color(muted))
        })
        .when(status.unread.is_some(), |this| {
            // `size="sm"` (16 px): a altura dos ícones ao lado. Marcada como
            // não lida, sem número: o Badge vazio (16 × 16).
            let badge = Badge::new(badge_id).size(BadgeSize::Sm);
            this.child(
                if let Some(count) = status.unread.filter(|count| *count > 0) {
                    badge.label(count.to_string())
                } else {
                    badge
                },
            )
        })
}
