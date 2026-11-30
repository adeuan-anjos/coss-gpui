//! ChatMessageActionToolbar — `apps/ui/registry/default/chat/chat-message-actions.tsx`
//! do coss ui.
//!
//! Um [`Toolbar`] com `z-10 min-w-max flex-none items-center gap-0
//! self-center rounded-full bg-transparent p-0.5`: o seletor de reação, o
//! botão de responder e o menu "mais". Fica invisível (`opacity-0`) e aparece
//! com `transition-opacity` (150 ms) no hover da mensagem
//! (`group-hover/message`), com o foco do teclado dentro
//! (`has-focus-visible`) ou com um popup aberto (`has-data-popup-open`).
//!
//! Escrito como no original: `opacity-0 transition-opacity
//! group-hover/message:opacity-100 has-focus-visible:opacity-100
//! has-data-popup-open:opacity-100` (aqui o hover do grupo, um popup da
//! barra aberto ou o foco do teclado dentro da barra).
//!
//! Os botões são `Button size="icon-xs" variant="ghost"` redondos
//! (`rounded-full before:rounded-full`), cada um num [`Tooltip`]. O menu abre
//! alinhado ao fim nas recebidas e ao início nas enviadas.
//!
//! Not ported: `use-chat-popup-dismissal.ts` (rolar a conversa fecha o menu e
//! o seletor abertos).

use std::rc::Rc;
use std::time::{Duration, Instant};

use crate::button::{Button, ButtonSize, ButtonVariant};
use crate::hover_group::HoverGroup;
use crate::icon::IconName;
use crate::kit::base::PopupReference;
use crate::kit::{
    App, ClickEvent, ElementId, InteractiveElement as _, IntoElement, ParentElement, RenderOnce,
    SharedString, Styled, Window, div, px, transparent_black,
};
use crate::menu::Menu;
use crate::popup::Align;
use crate::style::{TRANSITION, Transition, ease};
use crate::toolbar::Toolbar;
use crate::tooltip::Tooltip;

use super::ChatSide;
use super::chat_reaction_picker::ChatReactionPicker;

type ReplyHandler = Rc<dyn Fn(&mut Window, &mut App)>;
type PickerBuilder = Box<dyn FnOnce(PopupReference) -> ChatReactionPicker>;
type MenuBuilder = Box<dyn FnOnce(Menu) -> Menu>;

/// ChatMessageActionToolbar (`data-slot="chat-message-action-toolbar"`).
#[derive(IntoElement)]
pub struct ChatMessageActionToolbar {
    id: ElementId,
    side: ChatSide,
    label: SharedString,
    group: Option<HoverGroup>,
    reaction_picker: Option<PickerBuilder>,
    reply: Option<(SharedString, SharedString, ReplyHandler)>,
    menu: Option<(SharedString, SharedString, MenuBuilder)>,
    /// Dono das medidas das partes (a mensagem; `coss_gpui::probe`).
    probe_owner: Option<ElementId>,
}

impl ChatMessageActionToolbar {
    /// `toolbarLabel` é o `aria-label` da barra.
    pub fn new(id: impl Into<ElementId>, toolbar_label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            side: ChatSide::Incoming,
            label: toolbar_label.into(),
            group: None,
            reaction_picker: None,
            reply: None,
            menu: None,
            probe_owner: None,
        }
    }

    /// `side` (o [`super::ChatMessage`] preenche).
    /// As partes medidas da barra ficam com a chave da mensagem (os
    /// roteiros acham a barra da mensagem em que o ponteiro está).
    pub(crate) fn probe_owner(mut self, owner: &ElementId) -> Self {
        self.probe_owner = Some(owner.clone());
        self
    }

    pub fn side(mut self, side: ChatSide) -> Self {
        self.side = side;
        self
    }

    /// O grupo de hover da mensagem (o [`super::ChatMessage`] preenche).
    pub fn group(mut self, group: &HoverGroup) -> Self {
        self.group = Some(group.clone());
        self
    }

    /// `reactionPicker` (com `inToolbar`).
    ///
    /// Como o `reactionPicker(toolbarRef)` do coss: a função recebe a caixa
    /// da barra, para o seletor abrir contra ela (`popupAnchor`).
    pub fn reaction_picker(
        mut self,
        picker: impl FnOnce(PopupReference) -> ChatReactionPicker + 'static,
    ) -> Self {
        self.reaction_picker = Some(Box::new(picker));
        self
    }

    /// `onReply`, `replyLabel` (`aria-label`) e `replyTooltip`.
    pub fn reply(
        mut self,
        label: impl Into<SharedString>,
        tooltip: impl Into<SharedString>,
        on_reply: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Self {
        self.reply = Some((label.into(), tooltip.into(), Rc::new(on_reply)));
        self
    }

    /// `menuChildren`, `moreLabel` e `moreTooltip`: os itens entram no
    /// [`Menu`] recebido.
    pub fn menu(
        mut self,
        label: impl Into<SharedString>,
        tooltip: impl Into<SharedString>,
        items: impl FnOnce(Menu) -> Menu + 'static,
    ) -> Self {
        self.menu = Some((label.into(), tooltip.into(), Box::new(items)));
        self
    }
}

/// O botão redondo da barra: `size="icon-xs" variant="ghost" rounded-full`.
fn round_button(id: impl Into<ElementId>, icon: IconName, label: SharedString) -> Button {
    Button::new(id)
        .size(ButtonSize::IconXs)
        .variant(ButtonVariant::Ghost)
        .radius(999.)
        .icon(icon)
        .accessibility_label(label)
}

impl RenderOnce for ChatMessageActionToolbar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        if self.reaction_picker.is_none() && self.reply.is_none() && self.menu.is_none() {
            return div().into_any_element();
        }
        let group = self
            .group
            .unwrap_or_else(|| HoverGroup::new((self.id.clone(), "group"), window, cx));
        // `has-focus-visible`: o foco do teclado dentro da própria barra, não
        // em qualquer lugar da mensagem (um chip de reação focado não mostra
        // a barra no original).
        let (focus, focus_visible) =
            crate::popup::focus_visible_within((self.id.clone(), "toolbar"), window, cx);
        let visible = group.hovered() || group.open() || focus_visible;
        let now = Instant::now();
        let fade = window.use_keyed_state((self.id.clone(), "fade"), cx, move |_, _| {
            Transition::at(
                if visible { 1. } else { 0. },
                TRANSITION,
                Duration::ZERO,
                ease,
            )
        });
        let reduce = cx.reduce_motion();
        let (opacity, running) = fade.update(cx, |fade, _| {
            let target = if visible { 1. } else { 0. };
            if reduce {
                // `motion-reduce:transition-none`
                *fade = Transition::at(target, TRANSITION, Duration::ZERO, ease);
            }
            fade.set(target, now);
            (fade.value(now), fade.running(now))
        });
        if running {
            window.request_animation_frame();
        }

        let side = self.side;
        // `toolbarRef`: a caixa da barra, para o seletor e o menu abrirem
        // contra ela (`anchor={toolbarRef}`).
        let toolbar_ref = window
            .use_keyed_state((self.id.clone(), "anchor"), cx, |_, _| {
                PopupReference::new()
            })
            .read(cx)
            .clone();
        let mut toolbar = Toolbar::new(self.id.clone())
            .label(self.label)
            .flex_none()
            .items_center()
            .gap_0()
            .rounded_full()
            .bg(transparent_black()) // bg-transparent
            .p(px(2.))
            .opacity(opacity);
        let owner = self.probe_owner.clone().unwrap_or_else(|| self.id.clone());
        let part = |name: &'static str| {
            let id = owner.clone();
            move || crate::probe::key(&id, name)
        };
        if let Some(picker) = self.reaction_picker {
            toolbar = toolbar.child(crate::probe::wrap(
                picker(toolbar_ref.clone())
                    .in_toolbar(true)
                    .on_open_change(group.on_open_change()),
                part("react"),
                "react",
                None,
                true,
            ));
        }
        if let Some((label, tooltip, on_reply)) = self.reply {
            toolbar = toolbar.child(crate::probe::wrap(
                Tooltip::new(
                    (self.id.clone(), "reply-tooltip"),
                    round_button((self.id.clone(), "reply"), IconName::CornerDownLeft, label)
                        .on_click(move |_: &ClickEvent, window, cx| on_reply(window, cx)),
                )
                .content(tooltip),
                part("reply"),
                "reply",
                None,
                true,
            ));
        }
        if let Some((label, tooltip, items)) = self.menu {
            let trigger = round_button((self.id.clone(), "more"), IconName::Ellipsis, label);
            let menu = Menu::new(
                (self.id.clone(), "menu"),
                Tooltip::new((self.id.clone(), "more-tooltip"), trigger).content(tooltip),
            )
            .align(match side {
                ChatSide::Outgoing => Align::Start,
                ChatSide::Incoming => Align::End,
            })
            .anchor(toolbar_ref.clone())
            .on_open_change(group.on_open_change());
            toolbar = toolbar.child(crate::probe::wrap(
                items(menu),
                part("more"),
                "more",
                None,
                true,
            ));
        }
        // `self-center`: a barra fica no meio da altura do balão.
        // A caixa da barra é medida por fora (com a borda), como o `anchor`
        // do Base UI: um filho absoluto dentro dela mediria só o interior.
        div()
            .relative()
            .flex_none()
            .self_center()
            .min_w(px(0.))
            .track_focus(&focus)
            .child(toolbar)
            .child(toolbar_ref.measure())
            .children(crate::probe::here(
                part("toolbar"),
                "toolbar",
                crate::probe::square(),
                Some(opacity),
            ))
            .into_any_element()
    }
}
