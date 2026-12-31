//! ChatCollapsibleMessage — `apps/ui/registry/default/chat/chat-collapsible-message.tsx`
//! (e `apps/ui/registry/default/chat/lib/split-chat-message-preview.ts`) do coss ui.
//!
//! | Classe do original | Aqui |
//! |---|---|
//! | `whitespace-pre-wrap break-words` | o texto do GPUI mantém quebras de linha e parte palavras longas |
//! | `col-start-1 row-start-1` (prévia e painel na mesma célula) | `.col_start(1).row_start(1)` |
//! | `shrink-0` (chevron) | `flex_shrink_0` |
//! | `motion-reduce:transition-none` | a cor do gatilho não anima com movimento reduzido |
//! | `mask-[linear-gradient(to_bottom,black_calc(100%-3rem),transparent)]` | degradê de 48 px (abaixo) |
//!
//! Texto até `max_preview_length` (500) aparece inteiro, num `min-w-0`.
//! Mais longo, vira um [`Collapsible`] (`flex min-w-0 flex-col`): numa grade
//! de uma célula, a prévia (com o fim desbotado) e o painel com o texto todo
//! ocupam o mesmo lugar, um deles `invisible`; abaixo, o gatilho
//! `mt-2 flex w-fit items-center gap-1 text-xs transition-colors` com o
//! chevron `size-3.5` (`text-foreground/80 hover:text-foreground` nas
//! enviadas, `text-muted-foreground hover:text-foreground` nas recebidas).
//!
//! **Diferente do original**, por decisão do usuário (31/12/2026): no coss, a prévia
//! some no clique e o painel cresce do zero, então o texto que já se lia desaparece e
//! volta. Aqui o texto fica parado: a altura vai da prévia ao texto inteiro (nos mesmos
//! 200 ms do Collapsible), e o desbotado some junto; ao fechar, o inverso. Parado,
//! aberto ou fechado, é igual ao site.
//!
//! O desbotado é um `mask-image` (`black calc(100% - 3rem)` → transparente);
//! sem máscara no GPUI, um degradê de 48 px da cor final do balão (o fundo
//! do balão sobre `--popover`) cobre o fim da prévia (página "Browser vs
//! GPUI").

use std::cell::Cell;
use std::rc::Rc;
use std::time::Duration;

use crate::collapsible::Collapsible;
use crate::icon::{Icon, IconName};
use crate::kit::{
    AnyElement, App, ElementId, IntoElement, ParentElement, RenderOnce, SharedString, Styled,
    Window, canvas, div, linear_color_stop, linear_gradient, prelude::FluentBuilder as _, px,
};
use crate::style::{TRANSITION, Transition, ease};
use crate::theme::{ActiveTheme, lerp_color, over, with_alpha};

use super::chat_bubble::ChatBubbleVariant;
use super::chat_message_text::ChatMessageText;
use super::{ChatSide, MESSAGE_LINE_HEIGHT};

type RenderText = Rc<dyn Fn(SharedString) -> AnyElement>;
/// As alturas da prévia e do texto inteiro no último quadro.
type Heights = Rc<Cell<[f32; 2]>>;
type OpenChange = Rc<dyn Fn(bool, &mut Window, &mut App)>;

/// `splitChatMessagePreview`: corta em `max` caracteres, de preferência num
/// fim de parágrafo depois da metade, senão no último espaço; nunca no meio
/// de um grafema. Devolve a prévia e o resto (sem os espaços da emenda).
pub fn split_chat_message_preview(text: &str, max: usize) -> (String, Option<String>) {
    // O JavaScript conta unidades UTF-16; o caso comum (texto curto) não
    // aloca nada além da cópia devolvida.
    if text.len() <= max || text.encode_utf16().count() <= max {
        return (text.to_string(), None);
    }
    let units: Vec<u16> = text.encode_utf16().collect();
    let limit = max.max(1);
    // `lastIndexOf` do par de quebras de linha a partir de `limit`: o maior
    // índice `i <= limit` com duas quebras começando nele (pares que se
    // sobrepõem contam).
    let paragraph = (0..=limit.min(units.len().saturating_sub(2)))
        .rev()
        .find(|&i| units[i] == 10 && units[i + 1] == 10);
    let mut split_at = limit;
    if let Some(at) = paragraph.filter(|&at| at > limit / 2) {
        split_at = at;
    } else {
        for index in (1..=limit).rev() {
            let unit = units.get(index).copied();
            let is_space = unit
                .and_then(|u| char::from_u32(u as u32))
                .is_some_and(char::is_whitespace);
            if is_space {
                split_at = index;
                break;
            }
        }
    }
    // Grafemas: um índice que cai no meio de um caractere volta ao início dele
    // (pares substitutos e sequências de emoji simples).
    let mut offset = 0;
    let mut cut = 0;
    for ch in text.chars() {
        let len = ch.len_utf16();
        if offset + len > split_at {
            cut = if offset == 0 { ch.len_utf8() } else { cut };
            break;
        }
        offset += len;
        cut += ch.len_utf8();
    }
    let preview = text[..cut].trim_end().to_string();
    let remainder = text[cut..].trim_start();
    (
        preview,
        (!remainder.is_empty()).then(|| remainder.to_string()),
    )
}

/// Anota a altura da caixa em que está.
fn measured(heights: &Heights, ix: usize) -> impl IntoElement {
    let heights = heights.clone();
    canvas(
        move |bounds, _, _| {
            let mut now = heights.get();
            now[ix] = bounds.size.height.as_f32();
            heights.set(now);
        },
        |_, _, _, _| {},
    )
    .absolute()
    .inset_0()
}

/// ChatCollapsibleMessage.
#[derive(IntoElement)]
pub struct ChatCollapsibleMessage {
    id: ElementId,
    text: SharedString,
    side: ChatSide,
    show_more: SharedString,
    show_less: SharedString,
    max_preview_length: usize,
    default_open: bool,
    open: Option<bool>,
    on_open_change: Option<OpenChange>,
    render_text: Option<RenderText>,
    surface: Option<crate::kit::Hsla>,
}

impl ChatCollapsibleMessage {
    pub fn new(
        id: impl Into<ElementId>,
        text: impl Into<SharedString>,
        side: ChatSide,
        show_more_label: impl Into<SharedString>,
        show_less_label: impl Into<SharedString>,
    ) -> Self {
        Self {
            id: id.into(),
            text: text.into(),
            side,
            show_more: show_more_label.into(),
            show_less: show_less_label.into(),
            max_preview_length: 500,
            default_open: false,
            open: None,
            on_open_change: None,
            render_text: None,
            surface: None,
        }
    }

    /// `maxPreviewLength` (padrão 500).
    pub fn max_preview_length(mut self, max: usize) -> Self {
        self.max_preview_length = max;
        self
    }

    pub fn default_open(mut self, open: bool) -> Self {
        self.default_open = open;
        self
    }

    /// Controlado (`open` + `on_open_change`); escolha um modo e mantenha-o.
    pub fn open(mut self, open: bool) -> Self {
        self.open = Some(open);
        self
    }

    pub fn on_open_change(
        mut self,
        handler: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_open_change = Some(Rc::new(handler));
        self
    }

    /// A superfície por trás do balão (padrão `--popover`), para a cor final
    /// do desbotado da prévia (o GPUI não tem `mask-image`).
    pub fn surface(mut self, surface: crate::kit::Hsla) -> Self {
        self.surface = Some(surface);
        self
    }

    /// `renderText`: como desenhar a prévia e o texto todo (menções). Padrão:
    /// texto puro `text-sm leading-[1.55]`.
    pub fn render_text<E: IntoElement>(
        mut self,
        render: impl Fn(SharedString) -> E + 'static,
    ) -> Self {
        self.render_text = Some(Rc::new(move |text| render(text).into_any_element()));
        self
    }
}

impl RenderOnce for ChatCollapsibleMessage {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let render_text: RenderText = self
            .render_text
            .unwrap_or_else(|| Rc::new(|text| ChatMessageText::new(text).into_any_element())); // text-sm
        let (preview, remainder) = split_chat_message_preview(&self.text, self.max_preview_length);
        if remainder.is_none() {
            return div()
                .min_w_0()
                .child(render_text(self.text))
                .into_any_element();
        }

        let theme = *cx.theme();
        let outgoing = self.side.is_outgoing();
        let variant = if outgoing {
            ChatBubbleVariant::Default
        } else {
            ChatBubbleVariant::Muted
        };
        let fade_to = over(
            variant.background(&theme),
            self.surface.unwrap_or(theme.popover),
        );
        let (rest, hover) = if outgoing {
            (with_alpha(theme.foreground, 0.8), theme.foreground)
        } else {
            (theme.muted_foreground, theme.foreground)
        };
        let id = self.id.clone();
        let text = self.text.clone();
        let (show_more, show_less) = (self.show_more, self.show_less);
        let on_open_change = self.on_open_change;
        let mut root = Collapsible::new(self.id).default_open(self.default_open);
        if let Some(open) = self.open {
            root = root.open(open);
        }
        if let Some(handler) = on_open_change {
            root = root.on_open_change(move |open, window, cx| handler(open, window, cx));
        }
        let hovered = window.use_keyed_state((id.clone(), "trigger-hover"), cx, |_, _| false);
        let is_hovered = *hovered.read(cx);
        let now = crate::clock::instant();
        let color = window.use_keyed_state((id.clone(), "trigger-color"), cx, move |_, _| {
            Transition::at(0., TRANSITION, Duration::ZERO, ease)
        });
        let (t, running) = color.update(cx, |state, _| {
            state.set(if is_hovered { 1. } else { 0. }, now);
            (state.value(now), state.running(now))
        });
        if running {
            window.request_animation_frame();
        }
        let trigger_color = lerp_color(rest, hover, t);
        let heights = window.use_keyed_state((id, "heights"), cx, |_, _| Heights::default());
        let heights = heights.read(cx).clone();
        root.flex()
            .min_w_0()
            .flex_col()
            .content(move |state, _, _| {
                let open = state.is_open();
                let progress = state.progress();
                let moving = state.is_mounted() && !(open && progress >= 1.);
                let fade = |opacity: f32| {
                    div()
                        .absolute()
                        .left_0()
                        .right_0()
                        .bottom_0()
                        // gpui: sem `mask-image`; degradê dos 3rem finais.
                        .h(px(48.))
                        .bg(linear_gradient(
                            180.,
                            linear_color_stop(with_alpha(fade_to, 0.), 0.),
                            linear_color_stop(with_alpha(fade_to, opacity), 1.),
                        ))
                };
                let [preview_height, full_height] = heights.get();
                let preview_el = div()
                    .col_start(1)
                    .row_start(1)
                    .self_start()
                    .relative()
                    .when(state.is_mounted(), |this| this.invisible())
                    .child(render_text(preview.into()))
                    .child(measured(&heights, 0))
                    .when(!state.is_mounted(), |this| this.child(fade(1.)));
                let full = state.is_mounted().then(|| {
                    let full = div()
                        .relative()
                        .w_full()
                        .min_w_0()
                        .child(render_text(text.clone()))
                        .child(measured(&heights, 1));
                    match moving {
                        // Por cima da célula, que tem a altura do momento.
                        true => div()
                            .absolute()
                            .inset_0()
                            .overflow_hidden()
                            .child(full.absolute().top_0().left_0())
                            .child(fade(1. - progress)),
                        false => full.col_start(1).row_start(1),
                    }
                });
                // Sem a medida do texto inteiro (o primeiro quadro), a da prévia.
                let height = (moving && full_height > 0.)
                    .then_some(preview_height + (full_height - preview_height) * progress);
                div()
                    .flex()
                    .min_w_0()
                    .flex_col()
                    .child(
                        div()
                            .grid()
                            .grid_cols(1)
                            .relative()
                            .min_h(px(MESSAGE_LINE_HEIGHT))
                            .when_some(height, |this, height| this.h(px(height)))
                            .child(preview_el)
                            .children(full),
                    )
                    .child(
                        state
                            .trigger("trigger")
                            // `w-fit`
                            .self_start()
                            .mt(px(8.))
                            .items_center()
                            .gap(px(4.))
                            .text_size(px(12.))
                            .line_height(px(16.))
                            .text_color(trigger_color)
                            // `outline-none focus-visible:ring-2 focus-visible:ring-ring`
                            .focus_visible_ring(crate::style::ring_2(theme.ring))
                            .on_hover(move |hover, _, cx| {
                                hovered.update(cx, |value, cx| {
                                    *value = *hover;
                                    cx.notify();
                                })
                            })
                            .child(if open {
                                show_less.clone()
                            } else {
                                show_more.clone()
                            })
                            .child(
                                Icon::new(if open {
                                    IconName::ChevronUp
                                } else {
                                    IconName::ChevronDown
                                })
                                .size(14.)
                                .color(trigger_color),
                            ),
                    )
            })
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::split_chat_message_preview;

    #[test]
    fn short_text_has_no_remainder() {
        assert_eq!(
            split_chat_message_preview("hello", 500),
            ("hello".into(), None)
        );
    }

    #[test]
    fn splits_at_a_paragraph_after_half() {
        let text = format!("{}\n\n{}", "a".repeat(300), "b".repeat(300));
        let (preview, rest) = split_chat_message_preview(&text, 500);
        assert_eq!(preview, "a".repeat(300));
        assert_eq!(rest.unwrap(), "b".repeat(300));
    }

    #[test]
    fn otherwise_splits_at_the_last_space() {
        let text = format!("{} {}", "a".repeat(10), "b".repeat(10));
        let (preview, rest) = split_chat_message_preview(&text, 15);
        assert_eq!(preview, "a".repeat(10));
        assert_eq!(rest.unwrap(), "b".repeat(10));
    }
}
