//! Chat UI do coss ui — `apps/ui/registry/default/chat/*.tsx`
//! (coss.com/ui/chat, documentação em `content/docs/(root)/chat.mdx`).
//!
//! Um módulo por arquivo do original, com o mesmo nome. As peças cuidam da
//! apresentação e da interação local; mensagens, membros, envio e permissões
//! são da aplicação, como no coss.
//!
//! | Área | Peças |
//! | --- | --- |
//! | Conversa | [`ChatConversation`], [`ChatScroll`] |
//! | Mensagem | [`ChatMessage`] |
//! | Superfícies | [`ChatMessageBubble`], [`ChatBubble`], [`ChatMessageLayout`] |
//! | Conteúdo | [`ChatMessageText`], [`ChatCollapsibleMessage`], [`ChatForwardedLabel`], [`ChatReplyReference`], [`ChatReplyPreview`] |
//! | Ações | [`ChatMessageActionToolbar`], [`ChatReactionPicker`], [`ChatReactionChip`] |
//! | Linha do tempo | [`ChatDatePill`], [`ChatUnreadDivider`], [`ChatJumpToLatestButton`] |
//! | Atividade | [`ChatTypingIndicator`], [`ChatDeliveryIndicator`] |
//! | Pessoas | [`ChatMemberList`], [`ChatMemberSection`], [`ChatMessageInfo`] |
//! | Estados | [`ChatEmptyState`], [`ChatLoadingState`], [`ChatStatusBar`], [`ChatPinnedMessage`] |
//!
//! [`ChatPinnedMessage`] e [`ChatForwardedLabel`] são peças do demo do chat
//! (`registry/default/chat-demo/`), não do registro `chat/`.
//!
//! O compositor é o [`crate::Composer`], compartilhado com o resto do coss.

mod chat_bubble;
mod chat_collapsible_message;
mod chat_conversation;
mod chat_date_pill;
mod chat_delivery_indicator;
mod chat_forwarded_label;
mod chat_jump_to_latest_button;
mod chat_members;
mod chat_message;
mod chat_message_actions;
mod chat_message_bubble;
mod chat_message_info;
mod chat_message_layout;
mod chat_message_text;
mod chat_pinned_message;
mod chat_reaction_chip;
mod chat_reaction_picker;
mod chat_reply_preview;
mod chat_reply_reference;
mod chat_states;
mod chat_typing_indicator;
mod chat_unread_divider;

pub use chat_bubble::{
    BUBBLE_RADIUS, ChatBubble, ChatBubbleReactions, ChatBubbleVariant, bubble_corners,
};
pub use chat_collapsible_message::{ChatCollapsibleMessage, split_chat_message_preview};
pub use chat_conversation::{ChatConversation, ChatScroll, LIST_OVERDRAW};
pub use chat_date_pill::ChatDatePill;
pub use chat_delivery_indicator::{ChatDeliveryIndicator, DeliveryStatus};
pub use chat_forwarded_label::ChatForwardedLabel;
pub use chat_jump_to_latest_button::ChatJumpToLatestButton;
pub use chat_members::{ChatMemberEntry, ChatMemberList, ChatMemberSection};
pub use chat_message::{ATTACHMENT_INSET, AttachmentInset, ChatMessage};
pub use chat_message_actions::ChatMessageActionToolbar;
pub use chat_message_bubble::ChatMessageBubble;
pub(crate) use chat_message_bubble::HighlightHold;
pub use chat_message_info::{ChatMessageInfo, ChatMessageInfoGroup};
pub use chat_message_layout::{
    ChatAlign, ChatMessageAvatar, ChatMessageContent, ChatMessageFooter, ChatMessageHeader,
    ChatMessageLayout,
};
pub(crate) use chat_message_text::{
    CONTEXT as COPY_CONTEXT, CopySelection, grapheme_floor, line_range, row_spans, word_range,
};
pub use chat_message_text::{ChatMessageText, ChatTextTarget, link_ranges, link_url};

/// Atalhos das peças do chat (Ctrl+C no texto selecionado). Chamado por
/// [`crate::init`].
pub(crate) fn init(cx: &mut crate::kit::App) {
    chat_message_text::init(cx);
}
pub use chat_pinned_message::ChatPinnedMessage;
pub use chat_reaction_chip::ChatReactionChip;
pub use chat_reaction_picker::{ChatReactionPicker, ReactionOption};
pub use chat_reply_preview::{ChatReplyDismissal, ChatReplyPreview, ChatReplyTarget};
pub use chat_reply_reference::ChatReplyReference;
pub use chat_states::{ChatEmptyState, ChatLoadingState, ChatStatusBar};
pub use chat_typing_indicator::ChatTypingIndicator;
pub use chat_unread_divider::ChatUnreadDivider;

/// Lado da mensagem (`side` do original).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ChatSide {
    /// `"incoming"`: recebida, à esquerda.
    #[default]
    Incoming,
    /// `"outgoing"`: enviada, à direita.
    Outgoing,
}

impl ChatSide {
    pub fn is_outgoing(self) -> bool {
        self == Self::Outgoing
    }

    /// `align` do layout e do balão.
    pub fn align(self) -> ChatAlign {
        match self {
            Self::Incoming => ChatAlign::Start,
            Self::Outgoing => ChatAlign::End,
        }
    }
}

/// A fonte colorida de emoji do sistema. O navegador desenha `❤️` (com o
/// seletor de variação U+FE0F) colorido; o GPUI escolhe a fonte de reserva
/// pelo caractere base e pode cair numa fonte de símbolos monocromática, então
/// os emojis de reação pedem esta fonte (página "Browser vs GPUI").
pub const EMOJI_FONT: &str = if cfg!(target_os = "macos") {
    "Apple Color Emoji"
} else if cfg!(target_os = "windows") {
    "Segoe UI Emoji"
} else {
    "Noto Color Emoji"
};

/// `leading-[1.55]` do texto das mensagens, a 14 px.
pub(crate) const MESSAGE_LINE_HEIGHT: f32 = 14. * 1.55;

/// Quanto a linha de base do GPUI fica abaixo da do Chrome numa entrelinha
/// fracionária (`leading-[1.55]` a 14 px: 21,7 px).
///
/// O navegador arredonda a subida e a descida da fonte para pixels do
/// dispositivo e arredonda para baixo a meia-entrelinha
/// (`(line-height − (subida + descida)) / 2`, `FontHeight::AddLeading` do
/// Blink); o GPUI usa os valores exatos (`ShapedLine::paint`: `padding_top`).
/// Com entrelinha inteira os dois coincidem; a 21,7 px o texto do balão descia
/// ~1 px em relação ao do site. O valor sobe o texto (só a pintura; a caixa
/// da linha não muda).
pub(crate) fn chrome_baseline_shift(
    window: &crate::kit::Window,
    font_size: f32,
    line_height: f32,
) -> f32 {
    let font = window.text_style().font();
    let text_system = window.text_system();
    let id = text_system.resolve_font(&font);
    let size = crate::kit::px(font_size);
    let ascent = f32::from(text_system.ascent(id, size)).abs();
    let descent = f32::from(text_system.descent(id, size)).abs();
    let scale = window.scale_factor();
    let gpui = (line_height - ascent - descent) / 2. + ascent;
    let (a, d) = ((ascent * scale).round(), (descent * scale).round());
    let chrome = (((line_height * scale - a - d) / 2.).floor() + a) / scale;
    gpui - chrome
}

/// `easeOut` do Motion: `cubic-bezier(0, 0, 0.58, 1)`.
pub(crate) fn motion_ease_out(t: f32) -> f32 {
    crate::style::cubic_bezier(0., 0., 0.58, 1., t)
}

/// `easeInOut` do Motion: `cubic-bezier(0.42, 0, 0.58, 1)`.
pub(crate) fn motion_ease_in_out(t: f32) -> f32 {
    crate::style::cubic_bezier(0.42, 0., 0.58, 1., t)
}

/// `[0.22, 1, 0.36, 1]`, a curva das entradas do chat.
pub(crate) fn chat_ease(t: f32) -> f32 {
    crate::style::cubic_bezier(0.22, 1., 0.36, 1., t)
}

/// Quadros-chave do Motion: `values` nos tempos `times` (0 a 1), cada trecho
/// com a curva `ease`.
pub(crate) fn keyframes(t: f32, values: &[f32], times: &[f32], ease: fn(f32) -> f32) -> f32 {
    let t = t.clamp(0., 1.);
    for i in 1..times.len() {
        if t <= times[i] {
            let span = (times[i] - times[i - 1]).max(1e-6);
            let local = ease((t - times[i - 1]) / span);
            return values[i - 1] + (values[i] - values[i - 1]) * local;
        }
    }
    *values.last().unwrap_or(&0.)
}
