//! **Não existe no coss ui**. Barra de envio adaptável para uma conversa: o
//! `ChatDemoComposer` da demonstração de chat do coss
//! (`apps/ui/registry/default/chat-demo/chat-demo-composer.tsx`), sem os
//! emojis; as menções são opcionais ([`ChatComposer::triggers`]).
//!
//! | Parte do coss | Peça portada usada |
//! |---|---|
//! | `Composer layout="adaptive" submitOnEnter="desktop"` | [`crate::Composer`] |
//! | `ComposerActionGroup align="start" className="in-[[data-layout=adaptive]:not([data-multiline])]:me-0"` (o `startAction`) | [`crate::ComposerActionGroup`] com `margin(0.)` |
//! | o anexo (`p-composer-4`: `Button size="icon" variant="ghost"` com `PaperclipIcon`) | [`crate::Button`] com [`crate::Tooltip`] |
//! | o anexo com escolhas ([`ChatComposer::attach_menu`]: Documento, Fotos e vídeos) | o mesmo botão como gatilho de um [`crate::Menu`] (`side="top"`, `align="start"`) |
//! | `ComposerSubmit` com `Button size="icon" className="rounded-full"` e `Tooltip side="bottom"` | [`crate::ComposerSubmit`], [`crate::Button`], [`crate::Tooltip`] |
//! | `triggers`, `onQueryChange` e o `ComposerPopup` das sugestões | [`ChatComposer::triggers`], [`ChatComposer::on_query_change`] e [`ChatComposer::popup`], repassados ao [`crate::Composer`] |
//! | `data-disabled:opacity-50` | `Composer::disabled_opacity(0.5)` |
//! | o aviso (`flex min-h-4 items-center justify-between px-1 text-muted-foreground text-xs`, `opacity-50` desabilitado) | `notice` |
//! | a barra (`relative z-20 flex shrink-0 flex-col gap-2.5 px-4 pb-4`) | o `div` da barra |
//!
//! A dica do teclado ("Enter to send / Shift + Enter for a new line") não foi
//! portada: o aviso só aparece com texto. Acima do compositor, dentro da
//! barra, o app pode pôr a [`crate::ChatAttachmentTray`] (`above`).
use std::rc::Rc;

use crate::composer::{ComposerPopup, ComposerQuery, ComposerTrigger, ComposerValue};
use crate::kit::{
    AnyElement, App, ElementId, Entity, Hsla, IntoElement, ParentElement, SharedString, Styled,
    Window, div, prelude::FluentBuilder as _, px,
};
use crate::menu::{Menu, MenuItem};
use crate::popup::{Align, Side};
use crate::theme::ActiveTheme as _;
use crate::{
    ActionAlign, Button, ButtonSize, ButtonVariant, Composer, ComposerActionGroup, ComposerActions,
    ComposerInput, ComposerLayout, ComposerState, ComposerSubmit, IconName, SubmitOnEnter, Tooltip,
};

/// `md:[--composer-max-rows:6]`: depois de seis linhas o rascunho rola.
pub const MAX_ROWS: usize = 6;

type OnClick = Rc<dyn Fn(&mut Window, &mut App)>;
type OnQueryChange = Rc<dyn Fn(Option<&ComposerQuery>, &mut Window, &mut App)>;

pub struct ChatComposer {
    id: SharedString,
    input_label: SharedString,
    placeholder: SharedString,
    submit_label: SharedString,
    attach: Option<(SharedString, OnClick)>,
    attach_menu: Option<(SharedString, Vec<MenuItem>)>,
    start_action: Option<AnyElement>,
    above: Option<AnyElement>,
    notice: Option<SharedString>,
    disabled: bool,
    allow_empty: bool,
    triggers: Vec<ComposerTrigger>,
    popup: Option<ComposerPopup>,
    on_query_change: Option<OnQueryChange>,
    submit_on_empty_suggestions: bool,
}

impl crate::kit::prelude::FluentBuilder for ChatComposer {}

impl ChatComposer {
    /// `id` dá nome às partes (`{id}-bar`, `{id}-frame`, `{id}-attach`,
    /// `{id}-send`); os textos padrão são os do coss, em inglês.
    pub fn new(id: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            input_label: "Message".into(),
            placeholder: "Message the group…".into(),
            submit_label: "Send message".into(),
            attach: None,
            attach_menu: None,
            start_action: None,
            above: None,
            notice: None,
            disabled: false,
            allow_empty: false,
            triggers: Vec::new(),
            popup: None,
            on_query_change: None,
            submit_on_empty_suggestions: false,
        }
    }

    /// O `aria-label` do campo.
    pub fn input_label(mut self, label: impl Into<SharedString>) -> Self {
        self.input_label = label.into();
        self
    }

    pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    /// O rótulo e a dica do botão de enviar.
    pub fn submit_label(mut self, label: impl Into<SharedString>) -> Self {
        self.submit_label = label.into();
        self
    }

    /// O botão de anexar no começo (o `ghost` `icon` com o clipe do
    /// `p-composer-4`), com o rótulo e a dica.
    pub fn attach(
        mut self,
        label: impl Into<SharedString>,
        on_click: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Self {
        self.attach = Some((label.into(), Rc::new(on_click)));
        self
    }

    /// O mesmo botão de anexar abrindo um [`Menu`] para cima, com as
    /// escolhas (o "+" do WhatsApp: documento, fotos e vídeos); no lugar de
    /// [`ChatComposer::attach`]. O menu é `{id}-attach-menu`.
    pub fn attach_menu(mut self, label: impl Into<SharedString>, items: Vec<MenuItem>) -> Self {
        self.attach_menu = Some((label.into(), items));
        self
    }

    /// Outra ação no começo (o `startAction` do coss), depois do anexo.
    pub fn start_action(mut self, action: impl IntoElement) -> Self {
        self.start_action = Some(action.into_any_element());
        self
    }

    /// O que fica acima do compositor, na barra (a bandeja de anexos).
    pub fn above(mut self, element: impl IntoElement) -> Self {
        self.above = Some(element.into_any_element());
        self
    }

    /// O aviso embaixo (`role="status"`); vazio, a linha some.
    pub fn notice(mut self, notice: Option<SharedString>) -> Self {
        self.notice = notice.filter(|notice| !notice.is_empty());
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Enviar sem texto (há anexos prontos).
    pub fn allow_empty(mut self, allow: bool) -> Self {
        self.allow_empty = allow;
        self
    }

    /// Os gatilhos das sugestões (`@` para mencionar). O item escolhido vira
    /// um token no rascunho; sem [`ChatComposer::popup`], a lista não abre.
    pub fn triggers(mut self, triggers: Vec<ComposerTrigger>) -> Self {
        self.triggers = triggers;
        self
    }

    /// A lista das sugestões, em cima da moldura.
    pub fn popup(mut self, popup: ComposerPopup) -> Self {
        self.popup = Some(popup);
        self
    }

    /// Avisa quando a busca depois do gatilho começa, muda ou acaba.
    pub fn on_query_change(
        mut self,
        handler: impl Fn(Option<&ComposerQuery>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_query_change = Some(Rc::new(handler));
        self
    }

    /// Com a lista aberta e sem itens (carregando), o Enter envia
    /// ([`crate::Composer::submit_on_empty_suggestions`]).
    pub fn submit_on_empty_suggestions(mut self, submit: bool) -> Self {
        self.submit_on_empty_suggestions = submit;
        self
    }

    pub fn render(
        self,
        state: &Entity<ComposerState>,
        surface: Hsla,
        window: &mut Window,
        cx: &mut App,
        on_submit: impl Fn(&ComposerValue, &mut Window, &mut App) + 'static,
    ) -> AnyElement {
        let Self {
            id,
            input_label,
            placeholder,
            submit_label,
            attach,
            attach_menu,
            start_action,
            above,
            notice,
            disabled,
            allow_empty,
            triggers,
            popup,
            on_query_change,
            submit_on_empty_suggestions,
        } = self;
        let send_button = Tooltip::new(
            ElementId::Name(format!("{id}-send-tooltip").into()),
            ComposerSubmit::new(
                state,
                Button::new(ElementId::Name(format!("{id}-send").into()))
                    .size(ButtonSize::Icon)
                    .radius(f32::INFINITY)
                    .accessibility_label(submit_label.clone())
                    // `size-4 md:size-4.5`.
                    .icon_sized(IconName::ArrowUp, 18.),
            )
            .parent_surface(surface),
        )
        .side(crate::Side::Bottom)
        .content(submit_label);
        let attach = attach.map(|(label, on_click)| {
            let button = Button::new(ElementId::Name(format!("{id}-attach").into()))
                .variant(ButtonVariant::Ghost)
                .size(ButtonSize::Icon)
                .icon(IconName::Paperclip)
                .disabled(disabled)
                .accessibility_label(label.clone())
                .on_click(move |_, window, cx| on_click(window, cx));
            let key = format!("{id}-attach");
            Tooltip::new(
                ElementId::Name(format!("{id}-attach-tooltip").into()),
                crate::probe::wrap(button, || key, "composer-attach", None, !disabled),
            )
            .content(label)
            .into_any_element()
        });
        let attach = attach.or_else(|| {
            let (label, items) = attach_menu?;
            let button = Button::new(ElementId::Name(format!("{id}-attach").into()))
                .variant(ButtonVariant::Ghost)
                .size(ButtonSize::Icon)
                .icon(IconName::Paperclip)
                .disabled(disabled)
                .accessibility_label(label.clone());
            let key = format!("{id}-attach");
            let menu = items.into_iter().fold(
                Menu::new(
                    ElementId::Name(format!("{id}-attach-menu").into()),
                    Tooltip::new(
                        ElementId::Name(format!("{id}-attach-tooltip").into()),
                        button,
                    )
                    .content(label),
                )
                .side(Side::Top)
                .align(Align::Start),
                Menu::item,
            );
            Some(crate::probe::wrap(
                menu,
                || key,
                "composer-attach",
                None,
                !disabled,
            ))
        });
        let start: Vec<AnyElement> = attach.into_iter().chain(start_action).collect();
        let mut actions = ComposerActions::new();
        if !start.is_empty() {
            let mut group = ComposerActionGroup::new()
                .align(ActionAlign::Start)
                // `in-[[data-layout=adaptive]:not([data-multiline])]:me-0`.
                .margin(0.);
            group.extend(start);
            actions = actions.group(group);
        }
        let actions = actions.group(
            ComposerActionGroup::new()
                .align(ActionAlign::End)
                .child(send_button),
        );
        // A lista só abre com o popup: sem ele, um `@` engoliria o Enter e o
        // Esc de uma lista que ninguém vê.
        let triggers = if popup.is_some() {
            triggers
        } else {
            Vec::new()
        };
        let composer = Composer::new(state)
            .layout(ComposerLayout::Adaptive)
            .submit_on_enter(SubmitOnEnter::Desktop)
            .max_rows(MAX_ROWS)
            .min_rows(1)
            .disabled(disabled)
            .disabled_opacity(0.5)
            .allow_empty(allow_empty)
            .triggers(triggers)
            .submit_on_empty_suggestions(submit_on_empty_suggestions)
            .when_some(popup, Composer::popup)
            .when_some(on_query_change, |this, on_query| {
                this.on_query_change(move |query, window, cx| on_query(query, window, cx))
            })
            .on_submit(on_submit)
            .input(
                ComposerInput::new()
                    .accessibility_label(input_label)
                    .placeholder(placeholder),
            )
            .actions(actions);
        let focused = state.read(cx).focus_handle(cx).contains_focused(window, cx);
        let rows = state.read(cx).text().matches('\n').count() + 1;
        let theme = cx.theme();
        // `flex min-h-4 items-center justify-between px-1 text-muted-foreground text-xs`.
        let notice = notice.map(|notice| {
            div()
                .flex()
                .min_h(px(16.))
                .items_center()
                .justify_between()
                .px(px(4.))
                .text_color(theme.muted_foreground)
                .text_size(px(12.))
                .line_height(px(16.))
                .when(disabled, |this| this.opacity(0.5))
                .child(notice)
                .children(crate::probe::here(
                    || format!("{id}-notice"),
                    "composer-notice",
                    crate::probe::square(),
                    None,
                ))
        });
        // `relative z-20 flex shrink-0 flex-col gap-2.5 px-4 pb-4`
        div()
            .relative()
            .flex()
            .flex_shrink_0()
            .flex_col()
            .gap(px(10.))
            .px(px(16.))
            .pb(px(16.))
            .children(crate::probe::here(
                || format!("{id}-bar"),
                "chat-composer",
                crate::probe::square(),
                None,
            ))
            .children(above)
            .child(
                // A moldura medida: o valor é o foco (1) e as linhas do
                // rascunho (o resto), para os roteiros.
                div()
                    .relative()
                    .child(composer)
                    .children(crate::probe::here(
                        || format!("{id}-frame"),
                        "composer-frame",
                        crate::probe::square(),
                        Some(if focused { 1. } else { 0. } + rows as f32 * 10.),
                    )),
            )
            .children(notice)
            .into_any_element()
    }
}
