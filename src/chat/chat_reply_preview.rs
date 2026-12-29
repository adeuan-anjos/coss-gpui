//! ChatReplyPreview — `apps/ui/registry/default/chat/chat-reply-preview.tsx`
//! do coss ui.
//!
//! A mensagem respondida "levantada" acima do compositor, numa camada por
//! cima da conversa ([`super::ChatConversation::overlay`]): um botão que
//! cobre tudo (`bg-popover/32 backdrop-blur-sm`, clicar cancela) e, por
//! cima, a mensagem com o rótulo `replyLabel`, o avatar (recebidas) e o
//! botão de cancelar no canto do balão.
//!
//! | Classe do original | Aqui |
//! |---|---|
//! | `absolute inset-0 z-40 cursor-default touch-none bg-popover/32` (o botão) | camada `absolute inset_0` com `popover` a 32%, que bloqueia o ponteiro e a roda ([`occlude`](crate::kit::InteractiveElement::occlude)) |
//! | `before:absolute before:inset-x-0 before:top-0 before:h-6 before:bg-linear-to-b before:from-popover before:to-transparent` | degradê de 24 px no topo |
//! | `before:pointer-events-none before:content-['']` | o degradê é um filho sem tratadores |
//! | `backdrop-blur-sm` | `backdrop_blur(px(8.))`: a conversa atrás desfocada com desvio padrão de 8 px (GPUI do fork, correção 26). Só o renderer do Windows desenha o desfoque; nas outras plataformas a camada fica só com o `bg-popover/32` (página "Browser vs GPUI") |
//! | `pointer-events-none absolute inset-0 z-50 overflow-clip` | camada `absolute inset_0 overflow_hidden`, sem tratadores |
//! | `ScrollArea` com `**:data-[slot=scroll-area-content]:flex **:data-[slot=scroll-area-content]:min-h-full **:data-[slot=scroll-area-content]:flex-col **:data-[slot=scroll-area-content]:py-4` | [`ScrollArea`] `fill` (o conteúdo já é `flex min-h-full flex-col`) com uma coluna `flex_grow py 16` dentro |
//! | `[&_[data-slot=scroll-area-scrollbar]]:pointer-events-auto` | a barra do [`ScrollArea`] recebe o ponteiro (a camada em volta não tem tratadores) |
//! | `relative mx-4 mt-auto shrink-0` (`chat-reply-focus`) | `relative mx 16 mt_auto flex_shrink_0` |
//! | `absolute -inset-x-4 -top-20 -bottom-4 bg-linear-to-t from-[calc(100%-4rem)] from-popover to-transparent` | `absolute` −16/−80/−16/−16: 64 px de degradê no topo e `popover` cheio abaixo (a mesma conta, sem `calc`) |
//! | `relative grid items-start gap-y-1` (`grid-cols-1` / `grid-cols-[1.75rem_minmax(0,1fr)] gap-x-2`) | coluna `gap 4`; nas recebidas, a segunda linha é `flex gap 8 items_start` com o avatar de 28 px |
//! | `col-start-1 row-start-2 w-7` (avatar) | `w 28` |
//! | `flex h-lh min-w-0 max-w-full items-center gap-2 px-1 font-medium text-muted-foreground text-xs` | `h 16 min_w_0 max_w_full items_center gap 8 px 4`, `MEDIUM`, `muted_foreground`, 12/16 |
//! | `justify-self-end` / `col-start-2 row-start-1` | `self_end` / recuo de 36 px (28 + 8) |
//! | `min-w-0 truncate` (`role="status"`) | `min_w_0 truncate` |
//! | `pointer-events-auto relative row-start-2 max-w-full rounded-2xl bg-popover` com `width: target.width` | `relative max_w_full rounded 16 bg popover`, `w(target.width)` |
//! | `rounded-se-md` / `rounded-ss-md` (`firstInGroup`) | canto superior do lado da mensagem com `radius::MD` (8 px, `--radius` − 2px) |
//! | `absolute -top-2.5 z-10 flex rounded-full bg-popover` com `-start-2.5` / `-end-2.5` | `absolute top −10`, `left −10` / `right −10`, `rounded_full bg popover` |
//! | `Button size="icon-xs" variant="outline"` `size-6 rounded-full before:rounded-full`, `XIcon` | [`Button`] `IconXs` `Outline` 24 px redondo com [`IconName::X`], num [`Tooltip`] |
//! | `onMouseDown={preventDefault}` (botões) | `window.prevent_default()`: o compositor não perde o foco |
//! | `invisible` enquanto mede (`origin === null`) | `invisible` até a caixa da âncora ser medida |
//!
//! Movimento (`motion/react`, desligado com movimento reduzido): a camada e o
//! degradê entram em 220 ms (as opacidades com `ease-out`, a curva que o
//! site aplica); a mensagem sai do lugar do balão original
//! (`translateY(origin)` → 0, 350 ms, `cubic-bezier(0.3, 0.84, 0.24, 1)`);
//! rótulo, avatar e botão de cancelar aparecem em 180 ms. Ao sair
//! ([`ChatReplyPreview::present`] falso), cancelar devolve a mensagem ao
//! lugar de origem e enviar a desce 6 px apagando (300 ms,
//! `cubic-bezier(0.22, 1, 0.36, 1)`); no fim, `on_exit_complete` (o
//! `onExitComplete` do `AnimatePresence` de quem usa).
//!
//! O `translateY` é um deslocamento `relative` (`top`): não muda o layout,
//! como o `transform` do navegador.
//!
//! `useLayoutEffect(…, [isPresent, target])`: a origem é medida de novo ao
//! sair (a rolagem ou o teclado podem ter mexido no balão de origem), pela
//! caixa do balão de origem ([`ChatReplyPreview::source`]); sem ela, fica a
//! origem da entrada.
//!
//! Correções de bugs do original, dentro do mesmo desenho:
//!
//! - **Coluna do avatar só com avatar.** O `.tsx` reserva a coluna
//!   `grid-cols-[1.75rem_minmax(0,1fr)] gap-x-2` em toda recebida, mas o
//!   `ChatMessageLayout` só a tem com o avatar
//!   (`has-[>[data-slot=chat-message-avatar]]:grid-cols-[auto_minmax(0,1fr)]`):
//!   numa conversa sem avatares (a conversa individual) a mensagem levantada
//!   andava 36 px para a direita e, ao cancelar, voltava para a esquerda.
//!   Aqui a coluna (e o recuo do rótulo) segue a regra do layout: só com
//!   [`ChatReplyPreview::avatar`].
//! - **Anexo junto** (extensão [`super::ChatMessage::attachment`]): a
//!   mensagem levantada desenha o mesmo corpo do balão do lugar
//!   ([`ChatReplyPreview::attachment`], `p-1 gap-1` e cantos concêntricos) e
//!   o conteúdo solto da figurinha ([`ChatReplyPreview::bare`]); antes só o
//!   texto subia.

use std::rc::Rc;
use std::time::Instant;

use crate::base_popup::PopupReference;
use crate::button::{Button, ButtonSize, ButtonVariant};
#[allow(unused_imports)]
use crate::engine::prelude::*;
use crate::icon::IconName;
use crate::kit::{
    AnyElement, App, ClickEvent, ElementId, FontWeight, InteractiveElement as _, IntoElement,
    MouseButton, ParentElement, RenderOnce, SharedString, StatefulInteractiveElement as _, Styled,
    Window, div, linear_color_stop, linear_gradient, prelude::FluentBuilder as _, px,
};
use crate::scroll_area::ScrollArea;
use crate::style::cubic_bezier;
use crate::theme::{ActiveTheme, with_alpha};
use crate::tooltip::Tooltip;

use super::chat_bubble::bubble_corners;
use super::chat_message::{ATTACHMENT_INSET, attachment_children};
use super::chat_message_bubble::ChatMessageBubble;
use super::{ChatSide, motion_ease_out};

type Handler = Rc<dyn Fn(&mut Window, &mut App)>;

/// `ChatReplyTarget`: o balão de origem no momento da resposta.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ChatReplyTarget {
    /// `source.getBoundingClientRect().top`, em coordenadas da janela.
    pub top: f32,
    /// `width`: a largura do balão de origem.
    pub width: f32,
    /// `firstInGroup`.
    pub first_in_group: bool,
}

impl ChatReplyTarget {
    /// O alvo a partir da caixa medida do balão (ver
    /// [`super::ChatMessage::bubble_reference`]).
    pub fn from_reference(reference: &PopupReference, first_in_group: bool) -> Option<Self> {
        reference.bounds().map(|bounds| Self {
            top: f32::from(bounds.origin.y),
            width: f32::from(bounds.size.width),
            first_in_group,
        })
    }
}

/// `dismissalRef`: como a resposta saiu.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ChatReplyDismissal {
    /// Cancelada: a mensagem volta ao lugar de origem.
    #[default]
    Cancel,
    /// Enviada: a mensagem desce 6 px e some.
    Send,
}

const OVERLAY_FADE: f32 = 0.22;
const PART_FADE: f32 = 0.18;
const ENTER: f32 = 0.35;
const LEAVE: f32 = 0.3;

/// Estado guardado entre quadros: quando entrou e quando começou a sair.
#[derive(Default)]
struct Presence {
    shown_at: Option<Instant>,
    origin: Option<f32>,
    leaving_at: Option<Instant>,
    /// Onde a mensagem estava quando a saída começou (o `animate` do
    /// `motion` parte do valor atual, mesmo no meio da entrada).
    leave_from: Option<f32>,
    exit_reported: bool,
}

/// ChatReplyPreview.
#[derive(IntoElement)]
pub struct ChatReplyPreview {
    id: ElementId,
    target: ChatReplyTarget,
    side: ChatSide,
    avatar: Option<AnyElement>,
    author: SharedString,
    reply_label: SharedString,
    cancel_label: SharedString,
    children: Vec<AnyElement>,
    present: bool,
    dismissal: ChatReplyDismissal,
    source_connected: bool,
    on_cancel: Option<Handler>,
    on_exit_complete: Option<Handler>,
    surface: Option<crate::kit::Hsla>,
    /// O anexo e quantos filhos vieram antes dele.
    attachment: Option<(AnyElement, usize)>,
    bare: bool,
    source: Option<PopupReference>,
}

impl ChatReplyPreview {
    /// `id` estável por mensagem (o `key={replyMessage.id}` do original).
    pub fn new(
        id: impl Into<ElementId>,
        target: ChatReplyTarget,
        side: ChatSide,
        author: impl Into<SharedString>,
        reply_label: impl Into<SharedString>,
        cancel_label: impl Into<SharedString>,
    ) -> Self {
        Self {
            id: id.into(),
            target,
            side,
            avatar: None,
            author: author.into(),
            reply_label: reply_label.into(),
            cancel_label: cancel_label.into(),
            children: Vec::new(),
            present: true,
            dismissal: ChatReplyDismissal::Cancel,
            source_connected: true,
            on_cancel: None,
            on_exit_complete: None,
            surface: None,
            attachment: None,
            bare: false,
            source: None,
        }
    }

    /// Extensão do coss-gpui: a cor da superfície em que a conversa está (o
    /// coss usa `popover`, a cor da janela do chat dele). Num app em que a
    /// conversa fica sobre `background`, o fundo atrás da mensagem levantada
    /// ficava num bloco mais claro.
    pub fn surface(mut self, surface: crate::kit::Hsla) -> Self {
        self.surface = Some(surface);
        self
    }

    /// Extensão ([`super::ChatMessage::attachment`]): o anexo da mensagem
    /// levantada, com o mesmo corpo do balão do lugar. Os filhos dados antes
    /// desta chamada ficam acima dele; os dados depois, abaixo.
    pub fn attachment(mut self, attachment: impl IntoElement) -> Self {
        self.attachment = Some((attachment.into_any_element(), self.children.len()));
        self
    }

    /// Extensão ([`super::ChatMessage::bare`]): o conteúdo solto, sem balão
    /// (a figurinha), como no lugar.
    pub fn bare(mut self, bare: bool) -> Self {
        self.bare = bare;
        self
    }

    /// `target.source`: a caixa do balão de origem (a mesma do
    /// `ChatMessage::bubble_reference`), medida de novo ao sair.
    pub fn source(mut self, source: PopupReference) -> Self {
        self.source = Some(source);
        self
    }

    /// `avatar` (só nas recebidas). Sem avatar, a mensagem não reserva a
    /// coluna dele (a regra do `ChatMessageLayout`).
    pub fn avatar(mut self, avatar: impl IntoElement) -> Self {
        self.avatar = Some(avatar.into_any_element());
        self
    }

    /// `isPresent` do `AnimatePresence`: falso, a prévia anima a saída e
    /// chama [`Self::on_exit_complete`]; quem usa a tira depois disso.
    pub fn present(mut self, present: bool) -> Self {
        self.present = present;
        self
    }

    /// `dismissalRef.current`.
    pub fn dismissal(mut self, dismissal: ChatReplyDismissal) -> Self {
        self.dismissal = dismissal;
        self
    }

    /// `target.source.isConnected`: o balão de origem ainda existe (senão a
    /// saída por cancelamento não volta para ele).
    pub fn source_connected(mut self, connected: bool) -> Self {
        self.source_connected = connected;
        self
    }

    /// `onCancel`: o fundo ou o botão de cancelar.
    pub fn on_cancel(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_cancel = Some(Rc::new(handler));
        self
    }

    /// `onExitComplete` do `AnimatePresence` em volta.
    pub fn on_exit_complete(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_exit_complete = Some(Rc::new(handler));
        self
    }
}

impl ParentElement for ChatReplyPreview {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

/// Progresso de 0 a 1 de uma animação de `duration` segundos desde `start`.
fn progress(start: Option<Instant>, now: Instant, duration: f32) -> f32 {
    match start {
        Some(start) if duration > 0. => {
            (now.saturating_duration_since(start).as_secs_f32() / duration).clamp(0., 1.)
        }
        _ => 1.,
    }
}

/// Opacidade de uma parte da prévia. Entra de `initial` até 1; ao sair, o
/// alvo vira `rest` na hora e a saída parte do valor do instante em que
/// saiu (o `animate` do motion interrompe a entrada, não a soma à saída).
fn part_opacity(
    shown_at: Option<Instant>,
    leaving_at: Option<Instant>,
    now: Instant,
    duration: f32,
    initial: f32,
    rest: f32,
) -> f32 {
    let entered =
        |at: Instant| initial + (1. - initial) * motion_ease_out(progress(shown_at, at, duration));
    match leaving_at {
        Some(at) => {
            let from = entered(at);
            from + (rest - from) * motion_ease_out(progress(Some(at), now, duration))
        }
        None => entered(now),
    }
}

impl RenderOnce for ChatReplyPreview {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        // `popover` do coss, ou a superfície de quem usa (extensão).
        let surface = self.surface.unwrap_or(theme.popover);
        let own = self.side.is_outgoing();
        // A coluna do avatar, como no `ChatMessageLayout`: só com avatar.
        let column = !own && self.avatar.is_some();
        let first = self.target.first_in_group;
        let reduce = cx.reduce_motion();
        let anchor = window
            .use_keyed_state((self.id.clone(), "anchor"), cx, |_, _| {
                PopupReference::new()
            })
            .read(cx)
            .clone();
        let presence = window.use_keyed_state((self.id.clone(), "presence"), cx, |_, _| {
            Presence::default()
        });
        let now = crate::clock::instant();

        // `useLayoutEffect`: com a âncora medida, a origem é a distância do
        // balão de origem até o lugar final do balão (rótulo 16 + espaço 4).
        let measured = anchor.bounds();
        presence.update(cx, |p, _| {
            if p.origin.is_none()
                && let Some(bounds) = measured
            {
                p.origin = Some(self.target.top - f32::from(bounds.origin.y) - 20.);
                p.shown_at = Some(now);
            }
            if !self.present && p.leaving_at.is_none() {
                p.leaving_at = Some(now);
                p.leave_from = Some(match (p.origin, reduce) {
                    (Some(origin), false) => {
                        let t = progress(p.shown_at, now, ENTER);
                        origin * (1. - cubic_bezier(0.3, 0.84, 0.24, 1., t))
                    }
                    _ => 0.,
                });
                // `useLayoutEffect(…, [isPresent])`: a origem de novo, da
                // caixa atual do balão de origem.
                if let (Some(source), Some(bounds)) = (
                    self.source.as_ref().and_then(PopupReference::bounds),
                    measured,
                ) {
                    p.origin = Some(f32::from(source.origin.y) - f32::from(bounds.origin.y) - 20.);
                }
            }
        });
        let state = presence.read(cx);
        let origin = state.origin;
        let shown_at = state.shown_at;
        let leaving_at = state.leaving_at;
        let leave_from = state.leave_from;
        let exit_reported = state.exit_reported;

        let returning = self.dismissal == ChatReplyDismissal::Cancel && self.source_connected;
        let speed = |seconds: f32| if reduce { 0. } else { seconds };
        // Opacidade de uma parte: entra até 1; ao sair, vai a `rest` (o
        // valor de quem não está presente). `transition={{ duration }}` sem
        // `ease`: a opacidade vai acelerada (WAAPI) com `ease-out`
        // (`cubic-bezier(0, 0, 0.58, 1)`, medido nos efeitos do site), não
        // uma reta.
        let fade = |seconds: f32, initial: f32, rest: f32| {
            part_opacity(shown_at, leaving_at, now, speed(seconds), initial, rest)
        };
        let overlay_opacity = fade(OVERLAY_FADE, 0., 0.);
        let label_initial = if !own && first { 1. } else { 0. };
        let label_opacity = fade(PART_FADE, label_initial, label_initial);
        let avatar_initial = if first { 1. } else { 0. };
        let avatar_opacity = fade(PART_FADE, avatar_initial, avatar_initial);
        let cancel_opacity = fade(PART_FADE, 0., 0.);

        // Deslocamento e opacidade da mensagem.
        let origin_y = origin.unwrap_or(0.);
        let enter = cubic_bezier(0.3, 0.84, 0.24, 1., progress(shown_at, now, speed(ENTER)));
        let mut offset = if reduce { 0. } else { origin_y * (1. - enter) };
        let mut message_opacity = 1.;
        let exit_duration = if returning { ENTER } else { LEAVE };
        let exit_t = leaving_at.map(|at| progress(Some(at), now, speed(exit_duration)));
        if let Some(t) = exit_t {
            let eased = if returning {
                cubic_bezier(0.3, 0.84, 0.24, 1., t)
            } else {
                cubic_bezier(0.22, 1., 0.36, 1., t)
            };
            let goal = if returning { origin_y } else { 6. };
            let from = leave_from.unwrap_or(offset);
            offset = from + (goal - from) * eased;
            if !returning {
                message_opacity = 1. - eased;
            }
        }

        let entering = shown_at.is_some_and(|at| progress(Some(at), now, speed(ENTER)) < 1.);
        let exiting = exit_t.is_some_and(|t| t < 1.);
        if entering || exiting || origin.is_none() {
            window.request_animation_frame();
        }
        if exit_t == Some(1.) && !exit_reported {
            presence.update(cx, |p, _| p.exit_reported = true);
            if let Some(handler) = self.on_exit_complete.clone() {
                window.defer(cx, move |window, cx| handler(window, cx));
            }
        }

        let cancel = self.on_cancel.clone();
        let prevent = |_: &crate::kit::MouseDownEvent, window: &mut Window, _: &mut App| {
            window.prevent_default()
        };

        // O botão que cobre a conversa.
        let backdrop = div()
            .id((self.id.clone(), "backdrop"))
            .absolute()
            .inset_0()
            .opacity(overlay_opacity)
            // Sem o desfoque, a conversa nítida atrás disputaria com a
            // resposta: o fundo cobre mais.
            .bg(with_alpha(
                surface,
                if crate::engine::BLUR { 0.32 } else { 0.8 },
            ))
            .backdrop_blur(px(8.)) // backdrop-blur-sm
            .occlude()
            .on_mouse_down(MouseButton::Left, prevent)
            .when_some(cancel.clone(), |this, cancel| {
                this.on_click(move |_: &ClickEvent, window, cx| cancel(window, cx))
            })
            .child(
                div()
                    .absolute()
                    .top_0()
                    .left_0()
                    .right_0()
                    .h(px(24.))
                    .bg(linear_gradient(
                        180.,
                        linear_color_stop(surface, 0.),
                        linear_color_stop(with_alpha(surface, 0.), 1.),
                    )),
            );

        let label = div()
            .flex()
            .h(px(16.)) // gpui: h-lh = a altura de linha de text-xs (16 px)
            .min_w_0()
            .max_w_full()
            .items_center()
            .gap(px(8.))
            .px(px(4.))
            .font_weight(FontWeight::MEDIUM)
            .text_color(theme.muted_foreground)
            .text_size(px(12.))
            .line_height(px(16.))
            .opacity(label_opacity)
            .when(own, |this| this.self_end())
            // gpui: col-start-2 da grade `grid-cols-[1.75rem_minmax(0,1fr)] gap-x-2` (28 + 8)
            .when(column, |this| this.ml(px(36.)))
            .child(div().min_w_0().truncate().child(if self.present {
                self.reply_label
            } else {
                self.author
            }));

        let cancel_button = div()
            .absolute()
            .top(px(-10.))
            .when(own, |this| this.left(px(-10.)))
            .when(!own, |this| this.right(px(-10.)))
            .flex()
            .rounded_full()
            .bg(surface)
            .opacity(cancel_opacity)
            // : na captura, antes de o botão
            // pegar o foco do compositor.
            .capture_any_mouse_down(|_, window, _| window.prevent_default())
            .child(
                Tooltip::new(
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
                .content(self.cancel_label.clone()),
            )
            // Medidas para os roteiros (`coss_gpui::probe`): cancelar.
            .children(
                cancel
                    .is_some()
                    .then(|| {
                        crate::probe::here_interactive(
                            || crate::probe::key(&self.id, "reply-cancel"),
                            "reply-cancel",
                            // O botão é redondo (`size-6 rounded-full`): as
                            // quinas da caixa mostram o balão por trás, que não
                            // é tinta do botão.
                            crate::kit::Corners::all(px(12.)),
                            None,
                        )
                    })
                    .flatten(),
            );

        // `rounded-se-md` / `rounded-ss-md`: o mesmo canto do balão do lugar.
        let corner = if first { crate::theme::radius::MD } else { 16. };
        // O corpo do balão: com anexo, o mesmo do balão do lugar (extensão).
        let mut children = self.children;
        let attached = self.attachment.is_some();
        if let Some((attachment, split)) = self.attachment {
            children =
                attachment_children(&self.id, self.side, !first, children, attachment, split);
        }
        let content = if self.bare {
            // Extensão `bare`: o conteúdo solto (a figurinha), sem balão.
            div()
                .flex()
                .flex_col()
                .children(children)
                .into_any_element()
        } else {
            ChatMessageBubble::new((self.id.clone(), "bubble"), self.side)
                .first_in_group(first)
                .when(attached, |this| {
                    this.p(px(ATTACHMENT_INSET)) // gpui: extensão (p-1 com anexo)
                        .gap(px(ATTACHMENT_INSET)) // gpui: extensão (gap-1 com anexo)
                })
                .children(children)
                // O balão levantado medido como o do lugar (as regras dos
                // anexos valem nele também).
                .children(crate::probe::here(
                    || crate::probe::key(&self.id, "bubble"),
                    "bubble",
                    bubble_corners(self.side.align(), !first),
                    Some(0.),
                ))
                .into_any_element()
        };
        let bubble = div()
            .relative()
            .max_w_full()
            .w(px(self.target.width))
            .rounded(px(16.))
            .when(own, |this| this.rounded_tr(px(corner))) // rounded-se-md
            .when(!own, |this| this.rounded_tl(px(corner))) // rounded-ss-md
            // gpui: extensão `bare`: a figurinha solta não ganha fundo (no
            // lugar ela também não tem).
            .when(!self.bare, |this| this.bg(surface))
            // `pointer-events-auto`: o balão recebe o ponteiro; um clique
            // nele não chega ao fundo (que cancela).
            .occlude()
            .child(content)
            // A mensagem levantada medida: os roteiros a comparam com a do
            // lugar (mesma caixa, mesmo conteúdo, de volta ao lugar ao
            // cancelar). Valor 1 enquanto `present`.
            .children(crate::probe::here(
                || crate::probe::key(&self.id, "reply-bubble"),
                "reply-bubble",
                crate::probe::square(),
                Some(if self.present { 1. } else { 0. }),
            ))
            .child(cancel_button);

        let message = div()
            .relative()
            .top(px(offset))
            .opacity(message_opacity)
            .when(origin.is_none(), |this| this.invisible())
            .flex()
            .flex_col()
            .items_start()
            .gap(px(4.))
            .when(own, |this| this.items_end())
            .child(label)
            .child(if !column {
                bubble.into_any_element()
            } else {
                div()
                    .flex()
                    .items_start()
                    .gap(px(8.))
                    .min_w_0()
                    .max_w_full()
                    .child(
                        div()
                            .w(px(28.))
                            .flex_shrink_0()
                            .opacity(avatar_opacity)
                            .children(self.avatar),
                    )
                    .child(div().min_w_0().flex_1().child(bubble))
                    .into_any_element()
            });

        // `bg-linear-to-t from-[calc(100%-4rem)] from-popover to-transparent`:
        // os 64 px de cima desbotam, o resto é `popover` cheio. Uma caixa só,
        // como no original: a parada `calc(100%-4rem)` vira a fração da
        // altura (a do foco medido, mais `-top-20` e `-bottom-4`).
        let fade_height = measured.map_or(0., |b| f32::from(b.size.height) + 96.);
        let solid_until = if fade_height > 64. {
            (fade_height - 64.) / fade_height
        } else {
            0.
        };
        let fade_backdrop = div()
            .absolute()
            .left(px(-16.))
            .right(px(-16.))
            .top(px(-80.))
            .bottom(px(-16.))
            .opacity(overlay_opacity)
            .bg(linear_gradient(
                0.,
                linear_color_stop(surface, solid_until),
                linear_color_stop(with_alpha(surface, 0.), 1.),
            ));

        let focus = div()
            .relative()
            .mx(px(16.))
            .mt_auto()
            .flex_shrink_0()
            .child(anchor.measure())
            // A resposta levantada medida (`reply-preview`; valor 1 enquanto
            // `present`, 0 saindo).
            .children(crate::probe::here(
                || crate::probe::key(&self.id, "reply-preview"),
                "reply-preview",
                crate::probe::square(),
                Some(if self.present { 1. } else { 0. }),
            ))
            .child(fade_backdrop)
            .child(message);

        div().absolute().inset_0().child(backdrop).child(
            div().absolute().inset_0().overflow_hidden().child(
                ScrollArea::new((self.id.clone(), "scroll"))
                    .fill(true)
                    .vertical(true)
                    .surface(surface)
                    .size_full()
                    // O conteúdo da área já é `flex min-h-full flex-col` (`fill`);
                    // esta coluna cresce até ele para o `mt-auto` descer.
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .flex_grow(1.)
                            .py(px(16.))
                            .child(focus),
                    ),
            ),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::{part_opacity, progress};
    use std::time::Duration;

    #[test]
    fn progress_is_clamped_and_instant_without_duration() {
        let start = crate::clock::instant() - Duration::from_millis(100);
        let now = crate::clock::instant();
        assert_eq!(progress(Some(start), now, 0.), 1.);
        assert_eq!(progress(None, now, 0.3), 1.);
        let mid = progress(Some(start), now, 0.2);
        assert!(mid > 0.4 && mid < 0.7, "{mid}");
        assert_eq!(progress(Some(start), now, 0.05), 1.);
    }

    #[test]
    fn cancel_during_enter_never_raises_opacity() {
        // Achado do Astra: cancelar 16 ms depois de abrir; a opacidade só
        // pode cair a partir do valor do cancelamento.
        let shown = crate::clock::instant();
        let left = shown + Duration::from_millis(16);
        let at_cancel = part_opacity(Some(shown), None, left, 0.2, 0., 0.);
        assert_eq!(
            part_opacity(Some(shown), Some(left), left, 0.2, 0., 0.),
            at_cancel
        );
        let mut last = at_cancel;
        for ms in [32, 48, 80, 120, 200, 260] {
            let now = shown + Duration::from_millis(ms);
            let value = part_opacity(Some(shown), Some(left), now, 0.2, 0., 0.);
            assert!(value <= last + 1e-6, "{ms} ms: {value} > {last}");
            last = value;
        }
        assert!(last.abs() < 1e-6, "{last}");
        // Sem saída, a entrada segue até 1.
        let end = shown + Duration::from_millis(400);
        assert_eq!(part_opacity(Some(shown), None, end, 0.2, 0., 0.), 1.);
    }
}
