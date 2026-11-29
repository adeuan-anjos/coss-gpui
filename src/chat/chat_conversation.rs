//! ChatConversation e ChatScroll — `apps/ui/registry/default/chat/chat-conversation.tsx`
//! e `apps/ui/registry/default/chat/hooks/use-chat-scroll.ts` do coss ui.
//!
//! A conversa é `relative isolate flex min-h-0 flex-1 flex-col` com uma
//! [`ScrollArea`] (`role="log"`, conteúdo `px-4 pb-4`), um degradê de
//! `--popover` de 24 px no alto e no fim que aparece quando há conteúdo
//! escondido daquele lado (`data-overflow-y-start`/`-end`), o
//! [`ChatJumpToLatestButton`] centrado a 12 px do fundo quando a leitura não
//! está no fim, e uma camada por cima (`overlay`). `inactive` desliga a
//! interação (`inert`) e esconde o botão.
//!
//! | Classe do original | Aqui |
//! |---|---|
//! | `relative isolate flex min-h-0 flex-1 flex-col` | a raiz |
//! | `size-full h-full rounded-[inherit]` (área e viewport) | `ScrollArea` em `size_full` |
//! | `px-4 pb-4` (conteúdo) | `content_style` padrão |
//! | `before:pointer-events-none before:absolute before:inset-x-0 before:top-0 before:z-10 before:h-6 before:bg-linear-to-b before:from-popover before:to-transparent before:opacity-0 before:content-['']` | degradê de 24 px no alto, sem receber ponteiro |
//! | `after:pointer-events-none after:absolute after:inset-x-0 after:bottom-0 after:z-10 after:h-6 after:bg-linear-to-t after:from-popover after:to-transparent after:opacity-0 after:content-['']` | o mesmo no fim |
//! | `data-overflow-y-start:before:opacity-100 data-overflow-y-end:after:opacity-100` | cada degradê só com conteúdo escondido daquele lado |
//! | `pointer-events-none absolute inset-x-0 bottom-3 z-30 justify-center` | camada do botão "ir ao fim" |
//! | `outline-none transition-shadow focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-inset` (viewport) | `ScrollArea::focus_ring(ring_2_inset)`: o anel de 2 px por dentro com o foco do teclado; o `transition-shadow` não foi portado (o anel aparece de uma vez) |
//! | `touch-auto data-has-overflow-y:overscroll-y-contain data-has-overflow-x:overscroll-x-contain` | sem efeito no desktop (rolagem encadeada e toque) |
//!
//! O [`ChatScroll`] segue o fim enquanto a leitura está a menos de 64 px
//! dele: mensagens novas, o "digitando" e textos que abrem mantêm o fim à
//! vista. Rolando para cima, ele para de seguir e mostra o botão; voltar ao
//! fim (ou `scroll_to_latest`, que rola suave) volta a seguir. `paused`
//! congela tudo (a resposta em foco).

use std::cell::RefCell;
use std::rc::Rc;

use crate::kit::{
    AnyElement, App, ElementId, InteractiveElement as _, IntoElement, ParentElement, Pixels,
    RenderOnce, Role, ScrollAnimationKind, ScrollHandle, SharedString,
    StatefulInteractiveElement as _, StyleRefinement, Styled, Window, canvas, div,
    linear_color_stop, linear_gradient, point, prelude::FluentBuilder as _, px,
};
use crate::scroll_area::ScrollArea;
use crate::theme::{ActiveTheme, with_alpha};

use super::chat_jump_to_latest_button::ChatJumpToLatestButton;

/// Distância do fim que ainda conta como "no fim" (`< 64`).
const AT_BOTTOM: f32 = 64.;

type ReachEnd = Rc<dyn Fn(&mut Window, &mut App)>;

struct ScrollState {
    handle: ScrollHandle,
    at_bottom: bool,
    show_jump: bool,
    paused: bool,
    /// O deslocamento que o próprio controle pôs; outro valor = o leitor rolou.
    expected: Option<Pixels>,
    animating: bool,
    /// `max_offset` do quadro anterior: muda quando o conteúdo ou a área
    /// mudam de tamanho (o `ResizeObserver` e o efeito de `itemCount`).
    last_max: Option<Pixels>,
    /// `set_at_bottom(true)`: monta já o próximo quadro no fim.
    pin_next: bool,
    /// `scroll_to_latest` chegou (ou vai chegar) ao fim: avisar `on_reach_end`.
    reach_pending: bool,
    on_reach_end: Option<ReachEnd>,
}

/// `useChatScroll`: o controle de rolagem de uma conversa. Barato de clonar;
/// o mesmo a cada quadro para o mesmo `id`.
#[derive(Clone)]
pub struct ChatScroll(Rc<RefCell<ScrollState>>);

impl ChatScroll {
    pub fn new(id: impl Into<ElementId>, window: &mut Window, cx: &mut App) -> Self {
        let state = window
            .use_keyed_state(id, cx, |_, _| {
                Rc::new(RefCell::new(ScrollState {
                    handle: ScrollHandle::new(),
                    at_bottom: true,
                    show_jump: false,
                    paused: false,
                    expected: None,
                    animating: false,
                    last_max: None,
                    pin_next: false,
                    reach_pending: false,
                    on_reach_end: None,
                }))
            })
            .read(cx)
            .clone();
        Self(state)
    }

    /// `paused`: não segue nem atualiza (um painel por cima tem a interação).
    pub fn paused(self, paused: bool) -> Self {
        self.0.borrow_mut().paused = paused;
        self
    }

    /// `onReachEnd`: a leitura chegou perto do fim.
    pub fn on_reach_end(self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.0.borrow_mut().on_reach_end = Some(Rc::new(handler));
        self
    }

    pub fn handle(&self) -> ScrollHandle {
        self.0.borrow().handle.clone()
    }

    /// `atBottomRef.current`: se a conversa segue o fim.
    pub fn at_bottom(&self) -> bool {
        self.0.borrow().at_bottom
    }

    /// `atBottomRef.current = value`, antes de acrescentar uma mensagem
    /// enviada daqui.
    pub fn set_at_bottom(&self, at_bottom: bool) {
        let mut state = self.0.borrow_mut();
        state.at_bottom = at_bottom;
        if at_bottom {
            state.show_jump = false;
            state.pin_next = true;
        }
    }

    /// `showJump`.
    pub fn show_jump(&self) -> bool {
        self.0.borrow().show_jump
    }

    /// `resetScroll`: ao trocar de sala, vai ao fim (ou ao topo).
    pub fn reset(&self, at_bottom: bool) {
        let mut state = self.0.borrow_mut();
        state.at_bottom = at_bottom;
        state.show_jump = !at_bottom;
        state.expected = None;
        if !at_bottom {
            state.handle.set_offset(point(px(0.), px(0.)));
        }
    }

    /// `scrollToLatest`: rola suave até o fim e volta a segui-lo.
    pub fn scroll_to_latest(&self, cx: &App) {
        let mut state = self.0.borrow_mut();
        state.at_bottom = true;
        state.show_jump = false;
        let max = state.handle.max_offset().y;
        let moved = !cx.reduce_motion()
            && state.handle.animate_offset_to(
                point(px(0.), -max),
                ScrollAnimationKind::Keyboard,
                cx,
            );
        state.animating = moved;
        state.reach_pending = true;
        if !moved {
            state.handle.set_offset(point(px(0.), -max));
            state.expected = Some(max);
        }
    }

    /// Antes do layout: depois de `set_at_bottom(true)` (uma mensagem
    /// enviada daqui), pede ao GPUI que já monte este quadro no fim.
    fn before_layout(&self) {
        let mut state = self.0.borrow_mut();
        if state.pin_next && !state.paused && !state.animating {
            state.pin_next = false;
            state.handle.scroll_to_bottom();
            state.expected = None;
        }
    }

    /// Depois do layout: percebe a rolagem do leitor (`onScroll`) e, seguindo
    /// o fim, acompanha o conteúdo que cresceu (`ResizeObserver`). Rolar
    /// dentro dos 64 px do fim não é desfeito: só uma mudança de tamanho volta
    /// ao fim, como no original.
    fn after_layout(&self, window: &mut Window, cx: &mut App) {
        let mut state = self.0.borrow_mut();
        if state.paused {
            return;
        }
        let handle = state.handle.clone();
        let offset = -handle.offset().y;
        let max = handle.max_offset().y;
        let distance = max - offset;
        if state.animating {
            if handle.target_offset() != handle.offset() {
                return;
            }
            state.animating = false;
            state.expected = Some(offset);
        }
        let mut reach_end = None;
        if state.expected.is_some_and(|expected| expected != offset) {
            // O leitor rolou.
            state.at_bottom = distance < px(AT_BOTTOM);
            if state.at_bottom {
                reach_end = state.on_reach_end.clone();
            }
        }
        if std::mem::take(&mut state.reach_pending) {
            reach_end = state.on_reach_end.clone();
        }
        let show = !state.at_bottom;
        if show != state.show_jump {
            state.show_jump = show;
            // `refresh` não vale durante o desenho: pede o próximo quadro.
            window.request_animation_frame();
        }
        let resized = state.last_max != Some(max);
        state.last_max = Some(max);
        if state.at_bottom && (resized || state.expected.is_none()) && distance > px(0.5) {
            handle.set_offset(point(px(0.), -max));
            state.expected = Some(max);
            window.request_animation_frame();
        } else {
            state.expected = Some(offset);
        }
        drop(state);
        if let Some(reach_end) = reach_end {
            window.defer(cx, move |window, cx| reach_end(window, cx));
        }
    }
}

/// ChatConversation (`data-slot="chat-conversation"`).
#[derive(IntoElement)]
pub struct ChatConversation {
    id: ElementId,
    scroll: ChatScroll,
    label: SharedString,
    jump_label: SharedString,
    children: Vec<AnyElement>,
    overlay: Option<AnyElement>,
    inactive: bool,
    content_style: StyleRefinement,
    style: StyleRefinement,
}

impl ChatConversation {
    pub fn new(
        id: impl Into<ElementId>,
        scroll: &ChatScroll,
        label: impl Into<SharedString>,
        jump_label: impl Into<SharedString>,
    ) -> Self {
        Self {
            id: id.into(),
            scroll: scroll.clone(),
            label: label.into(),
            jump_label: jump_label.into(),
            children: Vec::new(),
            overlay: None,
            inactive: false,
            content_style: StyleRefinement::default(),
            style: StyleRefinement::default(),
        }
    }

    /// Camada por cima da conversa (a resposta em foco).
    pub fn overlay(mut self, overlay: impl IntoElement) -> Self {
        self.overlay = Some(overlay.into_any_element());
        self
    }

    /// `inactive`: sem interação e sem o botão de ir ao fim.
    pub fn inactive(mut self, inactive: bool) -> Self {
        self.inactive = inactive;
        self
    }

    /// `contentClassName`: estilo do conteúdo (padrão `px-4 pb-4`).
    pub fn content_style(mut self, f: impl FnOnce(ContentStyle) -> ContentStyle) -> Self {
        self.content_style = f(ContentStyle(StyleRefinement::default())).0;
        self
    }
}

/// O estilo do conteúdo da conversa (`contentClassName`).
pub struct ContentStyle(StyleRefinement);

impl Styled for ContentStyle {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.0
    }
}

impl ParentElement for ChatConversation {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl Styled for ChatConversation {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for ChatConversation {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        use crate::kit::base::StyledExt as _;
        let popover = cx.theme().popover;
        let ring = cx.theme().ring;
        self.scroll.before_layout();
        let handle = self.scroll.handle();
        let offset = -handle.offset().y;
        let max = handle.max_offset().y;
        let fade_top = offset > px(0.5);
        let fade_bottom = max - offset > px(0.5);
        let fade = |top: bool| {
            let (from, to) = if top {
                (popover, with_alpha(popover, 0.))
            } else {
                (with_alpha(popover, 0.), popover)
            };
            div()
                .absolute()
                .left_0()
                .right_0()
                .h(px(24.))
                .when(top, |this| this.top_0())
                .when(!top, |this| this.bottom_0())
                .bg(linear_gradient(
                    180.,
                    linear_color_stop(from, 0.),
                    linear_color_stop(to, 1.),
                ))
        };
        let scroll = self.scroll.clone();
        let show_jump = self.scroll.show_jump() && !self.inactive;
        let jump_scroll = self.scroll.clone();
        div()
            .relative()
            .flex()
            .min_h_0()
            .flex_1()
            .flex_col()
            .refine_style(&self.style)
            .child(
                // `role="log"` com o nome da conversa.
                div()
                    .id(ElementId::Name(format!("{}-log", self.id).into()))
                    .role(Role::Log)
                    .aria_label(self.label)
                    .flex()
                    .flex_col()
                    .size_full()
                    .min_h_0()
                    .child(
                        ScrollArea::new((self.id.clone(), "viewport"))
                            // focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-inset
                            .focus_ring(crate::style::ring_2_inset(ring))
                            .track_scroll(&handle)
                            .vertical(true)
                            // O conteúdo tem pelo menos a altura da área: o
                            // `contentClassName="flex min-h-full flex-col"`
                            // dos estados sem conversa ocupa a altura toda.
                            .fill(true)
                            .size_full()
                            .min_h_0()
                            .child(
                                div()
                                    .px(px(16.))
                                    .pb(px(16.))
                                    .min_w_0()
                                    .refine_style(&self.content_style)
                                    .children(self.children),
                            ),
                    ),
            )
            .when(fade_top, |this| this.child(fade(true)))
            .when(fade_bottom, |this| this.child(fade(false)))
            .child(
                canvas(
                    move |_, window, cx| scroll.after_layout(window, cx),
                    |_, _, _, _| {},
                )
                .absolute()
                .size_0(),
            )
            .when(show_jump, |this| {
                this.child(
                    div()
                        .absolute()
                        .left_0()
                        .right_0()
                        .bottom(px(12.))
                        .flex()
                        .justify_center()
                        .child(
                            ChatJumpToLatestButton::new((self.id.clone(), "jump"), self.jump_label)
                                .on_click(move |window, cx| {
                                    jump_scroll.scroll_to_latest(cx);
                                    window.refresh();
                                }),
                        ),
                )
            })
            // `inert` vale só para a conversa: o bloqueio fica por baixo da
            // camada de cima, que continua interativa.
            .when(self.inactive, |this| {
                this.child(
                    div()
                        .id(ElementId::Name(format!("{}-inert", self.id).into()))
                        .absolute()
                        .inset_0()
                        .occlude(),
                )
            })
            .when_some(self.overlay, |this, overlay| this.child(overlay))
    }
}
