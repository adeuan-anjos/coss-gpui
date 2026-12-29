//! ChatReactionPicker — `apps/ui/registry/default/chat/chat-reaction-picker.tsx`
//! do coss ui.
//!
//! O gatilho é um `Button size="icon-xs" variant="ghost"` redondo
//! (`rounded-full before:rounded-full`, `.radius(999.)`) com o `SmilePlus` em
//! `size-3.5`, num [`Tooltip`]. Abre um [`Popover`] em cima (`side="top"`),
//! `rounded-full before:rounded-full` (`.radius(999.)`) e com
//! `**:data-[slot=popover-viewport]:p-1` (`.padding(4.)`), com um
//! `Button size="icon-lg" variant="ghost"` redondo por emoji
//! (`text-lg leading-none`); escolher fecha o popover. `transform-gpu` não
//! tem efeito no GPUI.
//!
//! Not ported: `use-chat-popup-dismissal.ts` (rolar a conversa fecha o
//! seletor).

use std::rc::Rc;

use crate::button::{Button, ButtonSize, ButtonVariant};
use crate::icon::IconName;
use crate::kit::{
    App, ClickEvent, ElementId, IntoElement, ParentElement, RenderOnce, SharedString, Styled,
    Window, div,
};
use crate::popover::Popover;
use crate::popup::{Align, Side};
use crate::tooltip::Tooltip;

/// Uma opção do seletor (`{ emoji, label }`).
#[derive(Clone, Debug)]
pub struct ReactionOption {
    pub emoji: SharedString,
    pub label: SharedString,
}

impl ReactionOption {
    pub fn new(emoji: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            emoji: emoji.into(),
            label: label.into(),
        }
    }
}

type SelectHandler = Rc<dyn Fn(&SharedString, &mut Window, &mut App)>;
type OpenChange = Rc<dyn Fn(bool, &mut Window, &mut App)>;

/// ChatReactionPicker.
#[derive(IntoElement)]
pub struct ChatReactionPicker {
    id: ElementId,
    in_toolbar: bool,
    options: Vec<ReactionOption>,
    selected: Vec<SharedString>,
    trigger_label: SharedString,
    trigger_tooltip: SharedString,
    popup_label: SharedString,
    popup_align: Align,
    on_select: Option<SelectHandler>,
    on_open_change: Vec<OpenChange>,
    popup_anchor: Option<crate::base_popup::PopupReference>,
}

impl ChatReactionPicker {
    pub fn new(
        id: impl Into<ElementId>,
        options: impl IntoIterator<Item = ReactionOption>,
    ) -> Self {
        Self {
            id: id.into(),
            in_toolbar: false,
            options: options.into_iter().collect(),
            selected: Vec::new(),
            trigger_label: SharedString::default(),
            trigger_tooltip: SharedString::default(),
            popup_label: SharedString::default(),
            popup_align: Align::Center,
            on_select: None,
            on_open_change: Vec::new(),
            popup_anchor: None,
        }
    }

    /// `popupAnchor`: a caixa contra a qual o seletor abre (no coss, a barra
    /// de ações inteira: `ChatMessageActionToolbar::reaction_picker` entrega
    /// ela); sem isso, o gatilho.
    pub fn popup_anchor(mut self, anchor: crate::base_popup::PopupReference) -> Self {
        self.popup_anchor = Some(anchor);
        self
    }

    /// `inToolbar` (a [`super::ChatMessageActionToolbar`] liga sozinha).
    pub fn in_toolbar(mut self, in_toolbar: bool) -> Self {
        self.in_toolbar = in_toolbar;
        self
    }

    /// `selectedEmojis` (`aria-pressed` de cada opção).
    pub fn selected(mut self, emojis: impl IntoIterator<Item = impl Into<SharedString>>) -> Self {
        self.selected = emojis.into_iter().map(Into::into).collect();
        self
    }

    /// `triggerLabel`, `triggerTooltip` e `popupLabel`.
    pub fn labels(
        mut self,
        trigger_label: impl Into<SharedString>,
        trigger_tooltip: impl Into<SharedString>,
        popup_label: impl Into<SharedString>,
    ) -> Self {
        self.trigger_label = trigger_label.into();
        self.trigger_tooltip = trigger_tooltip.into();
        self.popup_label = popup_label.into();
        self
    }

    /// `popupAlign`: `End` nas recebidas, `Start` nas enviadas.
    pub fn popup_align(mut self, align: Align) -> Self {
        self.popup_align = align;
        self
    }

    pub fn on_select(
        mut self,
        handler: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_select = Some(Rc::new(handler));
        self
    }

    pub fn on_open_change(
        mut self,
        handler: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_open_change.push(Rc::new(handler));
        self
    }
}

impl RenderOnce for ChatReactionPicker {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let trigger = Button::new((self.id.clone(), "trigger"))
            .size(ButtonSize::IconXs)
            .variant(ButtonVariant::Ghost)
            .radius(999.)
            .accessibility_label(self.trigger_label)
            // `<SmilePlusIcon className="size-3.5" />`.
            .icon_sized(IconName::SmilePlus, 14.);
        let options = Rc::new(self.options);
        // `aria-pressed` não tem visual no coss; o GPUI ainda não o expõe.
        let _selected = self.selected;
        let on_select = self.on_select;
        let id = self.id.clone();
        let popup_label = self.popup_label;
        let mut popover = Popover::new(
            (self.id.clone(), "popover"),
            Tooltip::new((self.id.clone(), "tooltip"), trigger).content(self.trigger_tooltip),
        )
        .side(Side::Top)
        .align(self.popup_align)
        .radius(999.)
        .padding(4.)
        .content(move |control, window, _| {
            let _ = &popup_label;
            div().flex().children(options.iter().map(|option| {
                let on_select = on_select.clone();
                let control = control.clone();
                let emoji = option.emoji.clone();
                let probe_key = format!("{id}/option-{}", option.emoji);
                // Pela chave (o emoji), não pela posição.
                let button = Button::new(ElementId::Name(
                    format!("{id}-option-{}", option.emoji).into(),
                ))
                .size(ButtonSize::IconLg)
                .variant(ButtonVariant::Ghost)
                .radius(999.)
                .accessibility_label(option.label.clone())
                // `text-lg leading-none`: 18 px numa linha de 18 px.
                .child(crate::style::emoji(option.emoji.clone(), 18., 18., window)) // text-lg
                .on_click(move |_: &ClickEvent, window, cx| {
                    if let Some(on_select) = &on_select {
                        on_select(&emoji, window, cx);
                    }
                    control.close(window, cx);
                });
                crate::probe::wrap(button, || probe_key, "reaction-option", None, true)
            }))
        });
        if let Some(anchor) = self.popup_anchor {
            popover = popover.anchor(anchor);
        }
        for listener in self.on_open_change {
            popover = popover.on_open_change(move |open, window, cx| listener(open, window, cx));
        }
        popover
    }
}
