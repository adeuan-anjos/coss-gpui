//! ChatReplyReference — `apps/ui/registry/default/chat/chat-reply-reference.tsx`
//! do coss ui.
//!
//! Botão `group/reply-reference flex min-w-0 items-start gap-1.5 text-start
//! text-xs transition-colors enabled:hover:text-primary`, com o
//! `CornerDownRight` (`mt-0.5 size-3.5 shrink-0 opacity-64`, 100% no hover e
//! no foco: `group-hover/reply-reference:opacity-100
//! group-focus-visible/reply-reference:opacity-100`, `transition-opacity`), o autor em `font-medium` e a prévia em
//! `line-clamp-2 text-foreground/80`. No foco do teclado
//! (`focus-visible:rounded-sm focus-visible:text-primary focus-visible:ring-2
//! focus-visible:ring-current`): texto na cor primária e anel de 2 px na cor
//! do texto, com raio pequeno.
//!
//! **Extensão (não existe no coss, que só cita texto):** a citação de um
//! anexo ([`ChatReplyReference::quote`], um [`crate::ChatQuote`]) mostra o
//! ícone do tipo antes do texto ("Mensagem de voz", o nome do documento) e
//! a miniatura da mídia no fim (32 px, `rounded-sm`, como a do
//! [`crate::Item`]), como o WhatsApp. A medida `quote` tem o valor do que a
//! citação mostra (1 texto + 2 miniatura + 4 ícone).

use std::rc::Rc;
use std::time::{Duration, Instant};

use crate::icon::{Icon, IconName};
use crate::kit::{
    App, BoxShadow, ClickEvent, ElementId, FontWeight, ImageSource, IntoElement, ObjectFit,
    ParentElement, RenderOnce, SharedString, StatefulInteractiveElement as _, Styled,
    StyledImage as _, Window, div, img, point, prelude::FluentBuilder as _, px,
};
use crate::style::{TRANSITION, Transition, ease};
use crate::theme::{ActiveTheme, lerp_color, radius, with_alpha};

type ClickHandler = Rc<dyn Fn(&mut Window, &mut App)>;

/// ChatReplyReference (`data-slot="chat-reply-reference"`).
#[derive(IntoElement)]
pub struct ChatReplyReference {
    id: ElementId,
    author: SharedString,
    preview: SharedString,
    disabled: bool,
    on_click: Option<ClickHandler>,
    icon: Option<IconName>,
    thumbnail: Option<ImageSource>,
}

impl ChatReplyReference {
    pub fn new(
        id: impl Into<ElementId>,
        author: impl Into<SharedString>,
        preview: impl Into<SharedString>,
    ) -> Self {
        Self {
            id: id.into(),
            author: author.into(),
            preview: preview.into(),
            disabled: false,
            on_click: None,
            icon: None,
            thumbnail: None,
        }
    }

    /// Extensão: a citação inteira de um [`crate::ChatQuote`] (autor, texto,
    /// ícone do tipo e miniatura).
    pub fn quote(id: impl Into<ElementId>, quote: &crate::ChatQuote) -> Self {
        let mut this = Self::new(id, quote.author.clone(), quote.text.clone());
        this.icon = quote.icon;
        this.thumbnail = quote.thumbnail.clone();
        this
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// A navegação até a mensagem citada fica com quem chama.
    pub fn on_click(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for ChatReplyReference {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let hovered = window.use_keyed_state((self.id.clone(), "hover"), cx, |_, _| false);
        let focus = window
            .use_keyed_state((self.id.clone(), "focus"), cx, |_, cx| cx.focus_handle())
            .read(cx)
            .clone();
        let focus_visible =
            !self.disabled && focus.is_focused(window) && window.last_input_was_keyboard();
        let active = !self.disabled && (*hovered.read(cx) || focus_visible);
        let now = Instant::now();
        let state = window.use_keyed_state((self.id.clone(), "transition"), cx, move |_, _| {
            Transition::at(
                if active { 1. } else { 0. },
                TRANSITION,
                Duration::ZERO,
                ease,
            )
        });
        let reduce = cx.reduce_motion();
        let (t, running) = state.update(cx, |state, _| {
            let target = if active { 1. } else { 0. };
            if reduce {
                // `motion-reduce:transition-none`
                *state = Transition::at(target, TRANSITION, Duration::ZERO, ease);
            }
            state.set(target, now);
            (state.value(now), state.running(now))
        });
        if running {
            window.request_animation_frame();
        }
        // `transition-colors` da cor herdada (`text-primary` no hover) e
        // `transition-opacity` do ícone (0,64 → 1).
        let color = lerp_color(theme.foreground, theme.primary, t);
        // A prévia é sempre `text-foreground/80`; só o autor e o ícone seguem
        // a cor herdada (`text-primary` no hover).
        let preview = with_alpha(theme.foreground, 0.8);
        let ring = BoxShadow {
            color,
            offset: point(px(0.), px(0.)),
            blur_radius: px(0.),
            spread_radius: px(2.),
            inset: false,
        };
        let on_click = self.on_click;
        let quote_key = crate::probe::key(&self.id, "quote");
        let mask = 1.
            + if self.thumbnail.is_some() { 2. } else { 0. }
            + if self.icon.is_some() { 4. } else { 0. };
        let quote_probe = if self.disabled || on_click.is_none() {
            crate::probe::here(|| quote_key, "quote", crate::probe::square(), Some(mask))
        } else {
            crate::probe::here_interactive(
                || quote_key,
                "quote",
                crate::probe::square(),
                Some(mask),
            )
        };
        let kind_icon = self.icon;
        let thumbnail = self.thumbnail;
        let thumb = thumbnail.clone();
        crate::kit::base::Button::new(self.id)
            .relative()
            .children(quote_probe)
            .track_focus(&focus)
            .disabled(self.disabled)
            .flex()
            .min_w_0()
            .items_start()
            .justify_start()
            .gap(px(6.))
            .text_size(px(12.))
            .line_height(px(16.))
            .text_color(color)
            .when(focus_visible, |this| {
                this.rounded(px(radius::SM)).shadow(vec![ring])
            })
            .on_hover(move |hover, _, cx| {
                hovered.update(cx, |value, cx| {
                    *value = *hover;
                    cx.notify();
                })
            })
            .on_click(move |_: &ClickEvent, window, cx| {
                if let Some(on_click) = &on_click {
                    on_click(window, cx);
                }
            })
            .child(
                div()
                    .mt(px(2.))
                    .flex_shrink_0()
                    .opacity(0.64 + 0.36 * t)
                    .child(Icon::new(IconName::CornerDownRight).size(14.).color(color)),
            )
            .child({
                let text = div()
                    .text_color(preview)
                    .line_clamp(2)
                    .text_ellipsis()
                    .child(self.preview);
                let column = div()
                    .flex()
                    .min_w_0()
                    .flex_col()
                    .gap(px(2.))
                    .child(div().font_weight(FontWeight::MEDIUM).child(self.author));
                match kind_icon {
                    // Só texto: exatamente o `<span>` do coss.
                    None => column
                        .when(thumbnail.is_some(), |this| this.flex_1())
                        .child(text),
                    // Extensão: o ícone do tipo antes do texto.
                    Some(icon) => column.flex_1().child(
                        div()
                            .flex()
                            .items_start()
                            .gap(px(4.)) // gpui: extensão (gap-1 entre o ícone do tipo e o texto)
                            .min_w_0()
                            .child(
                                div()
                                    .mt(px(1.)) // gpui: extensão (ícone de 14 px na linha de 16)
                                    .flex_shrink_0()
                                    .child(Icon::new(icon).size(14.).color(preview)),
                            )
                            .child(text.min_w_0()),
                    ),
                }
            })
            .when_some(thumb, |this, source| {
                this.w_full().child(
                    div()
                        .flex_shrink_0()
                        .size(px(32.)) // gpui: extensão (a imagem `sm` do Item)
                        .overflow_hidden()
                        .rounded(px(radius::SM))
                        .child(
                            img(source)
                                .size_full()
                                .rounded(px(radius::SM))
                                .object_fit(ObjectFit::Cover),
                        ),
                )
            })
    }
}
