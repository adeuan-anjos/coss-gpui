//! ChatReactionChip — `apps/ui/registry/default/chat/chat-reaction-chip.tsx`
//! do coss ui.
//!
//! | Classe do original | Aqui |
//! |---|---|
//! | [`Toggle`] `variant="outline" size="sm"` | `ToggleVariant::Outline`, `ToggleSize::Sm` |
//! | `h-6 min-w-0 gap-1 px-2 text-xs` (e `sm:h-6 sm:min-w-0 sm:text-xs`) | `.h(px(24.))`, `.min_w(px(0.))`, `.gap(4.)`, `.px(px(8.))`, 12/16 px |
// rounded-full; gpui: o raio redondo é a metade da altura (24 px); ! | `rounded-full before:rounded-full` | `.radius(12.)` (metade da altura: o reflexo `before:` do Toggle acompanha o raio) |
//! | `shadow-none` | `.shadow(Vec::new())` |
//! | `data-pressed:border-primary/48 data-pressed:bg-primary/12 dark:data-pressed:bg-primary/8` | `pressed_surface(primary 0.48, primary 0.12 ou 0.08)` |
//! | `tabular-nums` na contagem | `style::tabular_nums()` (recurso `tnum` da fonte) |
//! | `transition-transform duration-150 active:scale-95 motion-reduce:scale-100 motion-reduce:transition-none` | **não portado**: o GPUI não escala elementos |
//! | `origin-top` (o pulo do emoji) | **não portado**: escala e giro do emoji |
//! | `[-webkit-touch-callout:none]` | sem efeito no desktop |
//! | `w-52 **:data-[slot=popover-viewport]:p-1.5` (lista de quem reagiu) | `.width(208.)`, `.padding(6.)` |
//!
//! O clique só chama `on_click`: quem chama atualiza as reações.
//!
//! Not ported: `use-chat-popup-dismissal.ts` (rolar a conversa fecha a lista
//! de quem reagiu).
//!
//! Com `reactor_content`, um [`Popover`] abre com o ponteiro parado sobre o
//! chip (300 ms) e mostra quem reagiu; o clique no chip não o abre nem fecha
//! (`trigger-press` cancelado).
//!
//! Entrada (`animate_entrance`): opacidade 0 → 1 em 0,12 s. Diferenças
//! (página "Browser vs GPUI"): a escala da entrada (`scale(0.55)` com mola),
//! o pulo do emoji ao marcar (escala e giro) e o `active:scale-95` não
//! existem no GPUI; o atraso para fechar é o de 100 ms do popover, não
//! 150 ms; o toque longo não existe no desktop.

use std::rc::Rc;
use std::time::Duration;

use crate::kit::{
    Animation, AnimationExt as _, AnyElement, App, ElementId, IntoElement, ParentElement,
    RenderOnce, SharedString, Styled, Window, div, px,
};
use crate::popover::Popover;
use crate::popup::Align;
use crate::theme::{ActiveTheme, with_alpha};
use crate::toggle::{Toggle, ToggleSize, ToggleVariant};

type ClickHandler = Rc<dyn Fn(&mut Window, &mut App)>;
type ReactorContent = Rc<dyn Fn(&mut Window, &mut App) -> AnyElement>;

/// ChatReactionChip (`data-slot="chat-reaction-chip"`).
#[derive(IntoElement)]
pub struct ChatReactionChip {
    id: ElementId,
    emoji: SharedString,
    count: usize,
    selected: bool,
    label: SharedString,
    animate_entrance: bool,
    on_click: Option<ClickHandler>,
    reactor_content: Option<ReactorContent>,
    reactor_label: SharedString,
    popup_align: Align,
}

impl ChatReactionChip {
    pub fn new(
        id: impl Into<ElementId>,
        emoji: impl Into<SharedString>,
        count: usize,
        selected: bool,
    ) -> Self {
        Self {
            id: id.into(),
            emoji: emoji.into(),
            count,
            selected,
            label: SharedString::default(),
            animate_entrance: false,
            on_click: None,
            reactor_content: None,
            reactor_label: SharedString::default(),
            popup_align: Align::Center,
        }
    }

    /// `label`: o que o clique faz e a contagem (`aria-label`).
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
        self
    }

    /// Só para chips recém-adicionados.
    pub fn animate_entrance(mut self, animate: bool) -> Self {
        self.animate_entrance = animate;
        self
    }

    pub fn on_click(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }

    /// `reactorContent` e `reactorLabel`: a lista de quem reagiu.
    pub fn reactor_content<E: IntoElement>(
        mut self,
        label: impl Into<SharedString>,
        content: impl Fn(&mut Window, &mut App) -> E + 'static,
    ) -> Self {
        self.reactor_label = label.into();
        self.reactor_content = Some(Rc::new(move |window, cx| {
            content(window, cx).into_any_element()
        }));
        self
    }

    /// `popupAlign` (padrão `Center`): `Start` nas recebidas, `End` nas
    /// enviadas.
    pub fn popup_align(mut self, align: Align) -> Self {
        self.popup_align = align;
        self
    }
}

impl RenderOnce for ChatReactionChip {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let pressed_bg = with_alpha(theme.primary, if theme.is_dark { 0.08 } else { 0.12 });
        let on_click = self.on_click;
        let chip = Toggle::new((self.id.clone(), "toggle"))
            .variant(ToggleVariant::Outline)
            .size(ToggleSize::Sm)
            .pressed(self.selected)
            .accessibility_label(self.label)
            .radius(12.) // rounded-full; gpui: o raio redondo é a metade da altura (24 px)
            .gap(4.)
            .pressed_surface(with_alpha(theme.primary, 0.48), pressed_bg)
            .h(px(24.))
            .min_w(px(0.))
            .px(px(8.))
            .text_size(px(12.))
            .line_height(px(16.))
            .shadow(Vec::new())
            // `text-xs`: o emoji na linha de base da fonte do texto, como o "1".
            .child(crate::style::emoji(self.emoji, 12., 16., window))
            // `tabular-nums`: algarismos de largura igual (o "1" tem a largura de um "0").
            .child(
                div()
                    .font_features(crate::style::tabular_nums())
                    .child(SharedString::from(self.count.to_string())),
            )
            .on_change(move |_, window, cx| {
                if let Some(on_click) = &on_click {
                    on_click(window, cx);
                }
            });
        let content: AnyElement = match self.reactor_content {
            None => chip.into_any_element(),
            Some(reactor) => {
                let _ = self.reactor_label;
                Popover::new((self.id.clone(), "reactors"), chip)
                    .open_on_hover(true)
                    // `onFocus` com `:focus-visible` abre; `onBlur` fecha.
                    .open_on_focus_visible(true)
                    .delay(Duration::from_millis(300))
                    .pin_on_click(false)
                    .align(self.popup_align)
                    .width(208.)
                    .padding(6.)
                    .content(move |_, window, cx| reactor(window, cx))
                    .into_any_element()
            }
        };
        let chip_key = crate::probe::key(&self.id, "chip");
        let wrapper =
            div()
                .relative()
                .flex()
                .child(content)
                .children(crate::probe::here_interactive(
                    || chip_key,
                    "reaction-chip",
                    crate::probe::square(),
                    Some(self.count as f32),
                ));
        if self.animate_entrance && !cx.reduce_motion() {
            wrapper
                .with_animation(
                    (self.id, "enter"),
                    Animation::new(Duration::from_millis(120)),
                    |this, t| this.opacity(t),
                )
                .into_any_element()
        } else {
            wrapper.into_any_element()
        }
    }
}
