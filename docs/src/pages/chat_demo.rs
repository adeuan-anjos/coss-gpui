//! Os exemplos da página Chat UI: portes de `apps/ui/app/chat/*` e das peças
//! de exemplo de `registry/default/chat-demo/` do coss ui (membros, emojis,
//! avatar, compositor, estados), com os mesmos dados sintéticos.
//!
//! | Arquivo do coss | Aqui |
//! |---|---|
//! | `apps/ui/app/chat/chat-showcase.tsx` | [`hero`] (só as abas da vitrine; o resto da página de lançamento está no "Not ported") |
//! | `apps/ui/app/chat/chat-preview.tsx` | [`chat_preview`], `reactors`, `reaction_chips`, `send` |
//! | `apps/ui/app/chat/chat-features.tsx` | [`feature_tile`] e os `*_demo` |
//! | `apps/ui/app/chat/chat-sample.tsx` | [`chat_window`], [`sample_conversation`] |
//! | `apps/ui/app/chat/chat-states-section.tsx` | [`states_section`] |
//! | `apps/ui/registry/default/chat-demo/chat-demo-composer.tsx` | [`demo_composer`] |
//! | `apps/ui/registry/default/chat-demo/chat-demo-scenarios.tsx` | [`timeline_state`] |
//! | `apps/ui/registry/default/chat-demo/chat-demo-state.ts` | [`Member`], [`chat_emoji`] |
//! | `apps/ui/registry/default/chat-demo/chat-demo-message.tsx` | [`member_avatar`] (`ChatMemberAvatar`) |
//! | `apps/ui/registry/default/chat-demo/chat-demo-receipts.ts` | `status_label` |
//!
//! Classes dos arquivos acima que não aparecem escritas no código:
//!
//! | Classe | Aqui |
//! |---|---|
//! | `after:pointer-events-none after:absolute after:-inset-[5px] after:-z-1 after:rounded-[calc(var(--radius-xl)+4px)] after:border after:border-border/64` (`FeatureTile`) | `CardFrame::outline(5., radius::XL + 4., border 0.64)` |
//! | `not-first:mt-4 first:pt-4` (dias da linha do tempo) | `mt(16)` a partir do segundo dia, `pt(16)` no primeiro |
//! | `overflow-clip` (conversa da vitrine) | a conversa já recorta o que passa da caixa |
//! | `[&_[data-slot=composer]]:[--composer-min-rows:1] md:[&_[data-slot=composer]]:[--composer-radius:--spacing(6)]` (compositor da vitrine) | `min_rows(1)`, `radius(24.)` |
//! | `before:rounded-full` (botões redondos) | `radius(f32::INFINITY)`: o reflexo acompanha |
//! | `pb-[max(1rem,env(safe-area-inset-bottom,0px))]` | `pb(16)` (sem área segura no desktop) |
//! | `[--composer-max-rows:4] md:[--composer-max-rows:6] md:[--composer-min-rows:2]` | `max_rows(6)`, `min_rows(2)` (desktop) |
//! | `data-disabled:opacity-50` | `disabled_opacity(0.5)` |
//! | `text-[0.5rem]` (avatar das sugestões, `size-4`) | `member_avatar(…, 16., 8., …)` |
//! | `in-[[data-layout=adaptive]:not([data-multiline])]:me-0` | `ComposerActionGroup::margin(0.)` |
//! | `ms-auto` (dica do teclado) | `ml_auto` |
//! | `max-h-48 overflow-y-auto overscroll-contain leading-5 text-[.5625rem]` (quem reagiu) | `reactors`: `ScrollArea` de até 192 px |
//! | `bg-orange-100 text-orange-800 dark:bg-orange-950 dark:text-orange-200`, `bg-violet-100 text-violet-800 dark:bg-violet-950 dark:text-violet-200`, `bg-sky-100 text-sky-800 dark:bg-sky-950 dark:text-sky-200`, `bg-primary text-primary-foreground` | `Member::colors` |
//! | `italic opacity-65` ("Forwarded"), `size-2.5` | `ChatDemoMessage`, em [`crate::pages::chat_drawer`] |
//! | `opacity-80` (ícone de apagada), `gap-1 py-2 size-3` | Not ported: a mensagem apagada (apagar pede o AlertDialog) |
//! | `flex min-h-0 flex-1 flex-col overflow-y-auto` (vazio, erro, sem acesso) | **a fazer**: sem rolagem própria (o conteúdo cabe nos 512 px) |
//! | `max-w-full overflow-x-auto` (abas dos estados) | **a fazer**: sem rolagem horizontal (as abas cabem) |
//! | `grid md:grid-cols-2 lg:grid-cols-3 lg:gap-8` (grade dos blocos) | a página mostra um bloco por exemplo, na largura que ele tem no site a 1414 px (434 px), e cada bloco fica com a altura da linha dele na grade de três colunas (`FEATURE_ORDER`, o `stretch` da grade); a disposição lado a lado e o `gap-8` não foram portados (a coluna da documentação é estreita demais) |
//! | Página de lançamento de `chat-showcase.tsx`: `container grid items-start md:grid-cols-2 md:gap-14 md:py-20 lg:gap-24 md:grid-cols-[2fr_3fr] sm:grid-cols-2 gap-x-8 mx-auto max-w-sm max-w-xl mb-10 mt-8 flex-wrap bg-muted/24`, o selo `shadow-xs/5`, os títulos `font-bold font-heading text-3xl tracking-tight md:text-4xl lg:text-5xl leading-none lg:text-6xl xl:text-7xl font-normal text-pretty`, os espaços `me-2 mt-3 mb-6 px-2.5 sm:h-7 size-3.5 mt-6 text-lg mt-5 border-t mt-2 gap-y-1` | Not ported: a documentação mostra só as abas da vitrine |
//!
//! A gaveta do demo (`ChatDemo`, `chat-demo.tsx`), os gatilhos abaixo dos
//! estados e `chat-layouts.tsx` estão em [`crate::pages::chat_drawer`].
//!
//! Not ported (peças que esses arquivos importam): `use-copy-to-clipboard.ts`
//! (o botão de copiar o comando de instalação),
//! `use-chat-preview-playback.ts` (a vitrine que se digita sozinha),
//! `chat-demo-emoji.ts` (sugestões `:emoji:`, com o emoji em `text-xl/none`), `use-media-query.ts` (troca
//! para toque e tela estreita; sem efeito no desktop).

use std::collections::HashMap;
use std::rc::Rc;
use std::time::Duration;

use coss_gpui::kit::base::PopupReference;
use coss_gpui::kit::{
    AnyElement, App, BoxShadow, Context, ElementId, Entity, FontWeight, Hsla,
    InteractiveElement as _, IntoElement, ParentElement as _, SharedString, Styled as _, Window,
    canvas, div, point, prelude::FluentBuilder as _, px, rgb,
};
use coss_gpui::theme::{radius, with_alpha};
use coss_gpui::{
    ActionAlign, ActiveTheme as _, Avatar, Badge, BadgeSize, BadgeVariant, Button, ButtonSize,
    ButtonVariant, Card, CardFrame, CardFrameFooter, CardPanel, ChatCollapsibleMessage,
    ChatConversation, ChatDatePill, ChatDeliveryIndicator, ChatEmptyState, ChatLoadingState,
    ChatMessage, ChatMessageActionToolbar, ChatMessageText, ChatReactionChip, ChatReactionPicker,
    ChatReplyDismissal, ChatReplyPreview, ChatReplyReference, ChatReplyTarget, ChatScroll,
    ChatSide, ChatStatusBar, ChatTypingIndicator, ChatUnreadDivider, Composer, ComposerActionGroup,
    ComposerActions, ComposerInput, ComposerItem, ComposerItemValue, ComposerLayout, ComposerList,
    ComposerPopup, ComposerState, ComposerSubmit, ComposerTrigger, DeliveryStatus, IconName,
    ReactionOption, ScrollArea, SubmitOnEnter, Tabs, TabsList, TabsPanel, TabsTab, Tooltip,
    composer_text,
};

use crate::app::DocsApp;

/// Um texto entregue pelo exemplo (emoji, mensagem enviada).
type TextHandler = Rc<dyn Fn(SharedString, &mut Window, &mut App)>;
/// Uma ação de botão do exemplo.
type Action = Rc<dyn Fn(&mut Window, &mut App)>;
/// Um dia da linha do tempo: data, se tem não lidas e as mensagens.
type TimelineDay = (&'static str, bool, &'static [(u64, Member, &'static str)]);

// ------------------------------------------------------------ dados do demo

/// `MemberId` de `chat-demo-state.ts`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Member {
    Maya,
    Jordan,
    Alex,
    You,
}

impl Member {
    pub fn name(self) -> &'static str {
        match self {
            Self::Maya => "Maya Chen",
            Self::Jordan => "Jordan Lee",
            Self::Alex => "Alex Morgan",
            Self::You => "Sam Rivera",
        }
    }

    pub fn handle(self) -> &'static str {
        match self {
            Self::Maya => "Maya",
            Self::Jordan => "Jordan",
            Self::Alex => "Alex",
            Self::You => "You",
        }
    }

    fn initials(self) -> &'static str {
        match self {
            Self::Maya => "MC",
            Self::Jordan => "JL",
            Self::Alex => "AM",
            Self::You => "SR",
        }
    }

    /// `color`: fundo e texto do fallback, claro e escuro
    /// (`bg-orange-100 text-orange-800 dark:bg-orange-950 dark:text-orange-200`…).
    fn colors(self, cx: &App) -> (Hsla, Hsla) {
        let theme = cx.theme();
        let pick = |light: (u32, u32), dark: (u32, u32)| {
            let (bg, fg) = if theme.is_dark { dark } else { light };
            (rgb(bg).into(), rgb(fg).into())
        };
        match self {
            Self::Maya => pick((0xffedd4, 0x9f2d00), (0x441306, 0xffd6a7)), // bg-orange-100 text-orange-800 dark:bg-orange-950 dark:text-orange-200
            Self::Jordan => pick((0xede9fe, 0x5d0ec0), (0x2f0d68, 0xddd6ff)), // bg-violet-100 text-violet-800 dark:bg-violet-950 dark:text-violet-200
            Self::Alex => pick((0xdff2fe, 0x00598a), (0x052f4a, 0xb8e6fe)), // bg-sky-100 text-sky-800 dark:bg-sky-950 dark:text-sky-200
            Self::You => (theme.primary, theme.primary_foreground),
        }
    }
}

/// Todos os apelidos que podem ser mencionados.
pub fn mention_handles() -> Vec<SharedString> {
    [Member::Maya, Member::Jordan, Member::Alex, Member::You]
        .iter()
        .map(|m| SharedString::from(m.handle()))
        .collect()
}

/// `CHAT_EMOJI`.
pub fn chat_emoji() -> Vec<ReactionOption> {
    [
        ("👍", "Thumbs up"),
        ("❤️", "Heart"),
        ("😂", "Laugh"),
        ("😮", "Surprised"),
        ("😢", "Sad"),
        ("🙏", "Thanks"),
    ]
    .into_iter()
    .map(|(emoji, label)| ReactionOption::new(emoji, label))
    .collect()
}

/// `ChatMemberAvatar`: `size-7 text-[.625rem]` com as cores do membro.
pub fn member_avatar(member: Member, size: f32, text: f32, cx: &App) -> Avatar {
    let (bg, fg) = member.colors(cx);
    Avatar::new()
        .size(size)
        .text_size(text)
        .fallback(member.initials())
        .fallback_background(bg)
        .fallback_color(fg)
}

#[derive(Clone)]
struct Reaction {
    emoji: SharedString,
    members: Vec<Member>,
}

#[derive(Clone)]
struct PreviewMessage {
    id: u64,
    author: Member,
    text: SharedString,
    reply_to: Option<u64>,
    status: Option<DeliveryStatus>,
    reactions: Vec<Reaction>,
}

fn reaction(emoji: &str, members: &[Member]) -> Reaction {
    Reaction {
        emoji: SharedString::from(emoji.to_string()),
        members: members.to_vec(),
    }
}

fn message(
    id: u64,
    author: Member,
    text: &'static str,
    reply_to: Option<u64>,
    status: Option<DeliveryStatus>,
    reactions: Vec<Reaction>,
) -> PreviewMessage {
    PreviewMessage {
        id,
        author,
        text: text.into(),
        reply_to,
        status,
        reactions,
    }
}

fn group_messages() -> Vec<PreviewMessage> {
    vec![
        message(
            1,
            Member::Maya,
            "Pushed the new onboarding flow. Would love eyes on it before Friday.",
            None,
            None,
            vec![reaction("🙏", &[Member::Jordan])],
        ),
        message(
            2,
            Member::Jordan,
            "Looks great, @Maya. The empty state is my favorite part.",
            Some(1),
            None,
            vec![reaction("❤️", &[Member::Maya, Member::Alex])],
        ),
        message(
            3,
            Member::You,
            "Same here. Let’s ship it 🚀",
            None,
            Some(DeliveryStatus::Read),
            vec![],
        ),
    ]
}

fn direct_messages() -> Vec<PreviewMessage> {
    vec![
        message(
            1,
            Member::Maya,
            "Hey Sam, can you review the onboarding flow?",
            None,
            None,
            vec![],
        ),
        message(
            2,
            Member::You,
            "Just tried it. The empty state looks great!",
            None,
            Some(DeliveryStatus::Read),
            vec![reaction("❤️", &[Member::Maya])],
        ),
        message(
            3,
            Member::Maya,
            "Thanks! Shall we walk through the last details together?",
            None,
            None,
            vec![],
        ),
    ]
}

const REPLIES: [&str; 3] = [
    "Love that. Adding it to the release notes.",
    "Good call, @Jordan will want to see this too.",
    "Perfect. Let’s keep the momentum going.",
];

const DIRECT_REPLIES: [&str; 3] = [
    "Sounds good. I’ll send you the latest version.",
    "Thanks for taking a look. Your feedback helps!",
    "Perfect. Let’s catch up this afternoon.",
];

fn status_label(status: DeliveryStatus) -> &'static str {
    match status {
        DeliveryStatus::Sending => "Sending",
        DeliveryStatus::Sent => "Sent",
        DeliveryStatus::Delivered => "Delivered",
        DeliveryStatus::Read => "Read",
        DeliveryStatus::Failed => "Not sent",
    }
}

// ------------------------------------------------------- estado da prévia

struct PreviewState {
    direct: bool,
    initial: Vec<PreviewMessage>,
    messages: Vec<PreviewMessage>,
    expanded: HashMap<u64, bool>,
    typing: bool,
    highlighted: Option<u64>,
    next_id: u64,
    reply_index: usize,
    reply_to: Option<u64>,
    /// `replyFocus`: a mensagem levantada ([`ChatReplyPreview`]); continua
    /// até a saída animada terminar, depois de `reply_to` voltar a `None`.
    reply_focus: Option<ReplyFocus>,
    /// `dismissalRef`.
    dismissal: ChatReplyDismissal,
    /// Cada citação nova cancela o fim do destaque da anterior.
    highlight_gen: u64,
}

/// `replyFocus`: `ChatReplyTarget & { messageId, expanded }`.
#[derive(Clone, Copy)]
struct ReplyFocus {
    message_id: u64,
    target: ChatReplyTarget,
    expanded: bool,
}

impl PreviewState {
    fn new(direct: bool) -> Self {
        let initial = if direct {
            direct_messages()
        } else {
            group_messages()
        };
        Self {
            direct,
            next_id: initial.len() as u64 + 1,
            messages: initial.clone(),
            initial,
            expanded: HashMap::new(),
            typing: false,
            highlighted: None,
            reply_index: 0,
            reply_to: None,
            reply_focus: None,
            dismissal: ChatReplyDismissal::Cancel,
            highlight_gen: 0,
        }
    }

    fn toggle_reaction(&mut self, id: u64, emoji: &SharedString) {
        let Some(message) = self.messages.iter_mut().find(|m| m.id == id) else {
            return;
        };
        match message.reactions.iter_mut().find(|r| &r.emoji == emoji) {
            None => message.reactions.push(Reaction {
                emoji: emoji.clone(),
                members: vec![Member::You],
            }),
            Some(existing) => {
                if existing.members.contains(&Member::You) {
                    existing.members.retain(|m| *m != Member::You);
                } else {
                    existing.members.push(Member::You);
                }
            }
        }
        message.reactions.retain(|r| !r.members.is_empty());
    }

    fn set_status(&mut self, id: u64, status: DeliveryStatus) {
        if let Some(message) = self.messages.iter_mut().find(|m| m.id == id) {
            message.status = Some(status);
        }
    }
}

/// `later(callback, delay)`.
fn later(
    state: &Entity<PreviewState>,
    delay: u64,
    window: &mut Window,
    cx: &mut App,
    f: impl FnOnce(&mut PreviewState) + 'static,
) {
    let state = state.downgrade();
    window
        .spawn(cx, async move |cx| {
            cx.background_executor()
                .timer(Duration::from_millis(delay))
                .await;
            state
                .update(cx, |state, cx| {
                    f(state);
                    cx.notify();
                })
                .ok();
        })
        .detach();
}

/// `send(text)`: a mensagem enviada, "entregue" em 0,7 s, "lida" e
/// "digitando" em 1,4 s e a resposta da Maya em 3,2 s.
fn send(
    state: &Entity<PreviewState>,
    scroll: &ChatScroll,
    text: SharedString,
    window: &mut Window,
    cx: &mut App,
) {
    let id = state.update(cx, |state, cx| {
        let id = state.next_id;
        state.next_id += 1;
        let reply_to = state.reply_to.take();
        state.dismissal = ChatReplyDismissal::Send;
        state.messages.push(PreviewMessage {
            id,
            author: Member::You,
            text,
            reply_to,
            status: Some(DeliveryStatus::Sending),
            reactions: vec![],
        });
        cx.notify();
        id
    });
    scroll.set_at_bottom(true);
    later(state, 700, window, cx, move |s| {
        s.set_status(id, DeliveryStatus::Delivered)
    });
    later(state, 1400, window, cx, move |s| {
        s.set_status(id, DeliveryStatus::Read);
        s.typing = true;
    });
    later(state, 3200, window, cx, move |s| {
        let replies = if s.direct { DIRECT_REPLIES } else { REPLIES };
        let reply = replies[s.reply_index % replies.len()];
        s.reply_index += 1;
        s.typing = false;
        let next = s.next_id;
        s.next_id += 1;
        s.messages.push(PreviewMessage {
            id: next,
            author: Member::Maya,
            text: reply.into(),
            reply_to: Some(id),
            status: None,
            reactions: vec![],
        });
    });
}

/// A lista de quem reagiu (`ul aria-label="People who reacted"`).
/// `ul className="flex max-h-48 flex-col overflow-y-auto overscroll-contain"`
/// (a rolagem nativa é a [`ScrollArea`]); cada `li` é `flex items-center
/// gap-2 px-1.5 py-1 text-xs leading-5`, com o avatar `size-5 text-[.5625rem]`.
pub fn reactors(members: Vec<Member>, cx: &App) -> AnyElement {
    let id: String = members
        .iter()
        .map(|m| m.handle())
        .collect::<Vec<_>>()
        .join("-");
    ScrollArea::new(ElementId::Name(format!("chat-reactors-{id}").into()))
        .vertical(true)
        .max_height(192.)
        .child(
            div()
                .flex()
                .flex_col()
                .children(members.into_iter().map(|member| {
                    div()
                        .flex()
                        .items_center()
                        .gap(px(8.))
                        .px(px(6.))
                        .py(px(4.))
                        .text_size(px(12.))
                        .line_height(px(20.))
                        .child(member_avatar(member, 20., 9., cx)) // size-5 text-[.5625rem]
                        .child(div().min_w_0().flex_1().truncate().child(member.name()))
                        .when(member == Member::You, |this| {
                            this.child(
                                Badge::new("chat-reactor-you")
                                    .variant(BadgeVariant::Secondary)
                                    .size(BadgeSize::Sm)
                                    .label("You"),
                            )
                        })
                })),
        )
        .into_any_element()
}

fn reaction_chips(
    id: &str,
    message: &PreviewMessage,
    initial: &[PreviewMessage],
    own: bool,
    on_toggle: TextHandler,
) -> Vec<AnyElement> {
    message
        .reactions
        .iter()
        .map(|reaction| {
            let selected = reaction.members.contains(&Member::You);
            let count = reaction.members.len();
            let people = if count == 1 { "person" } else { "people" };
            let label = format!(
                "{} {} reaction, {count} {people}",
                if selected { "Remove" } else { "Add" },
                reaction.emoji
            );
            let was_initial = initial
                .iter()
                .find(|m| m.id == message.id)
                .is_some_and(|m| m.reactions.iter().any(|r| r.emoji == reaction.emoji));
            let members = reaction.members.clone();
            let emoji = reaction.emoji.clone();
            let toggle = on_toggle.clone();
            ChatReactionChip::new(
                ElementId::Name(format!("{id}-{}-{}", message.id, reaction.emoji).into()),
                reaction.emoji.clone(),
                count,
                selected,
            )
            .label(label)
            .animate_entrance(!was_initial)
            .popup_align(if own {
                coss_gpui::Align::End
            } else {
                coss_gpui::Align::Start
            })
            .on_click(move |window, cx| toggle(emoji.clone(), window, cx))
            .reactor_content(
                format!(
                    "{count} {}",
                    if count == 1 { "reaction" } else { "reactions" }
                ),
                move |_, cx| reactors(members.clone(), cx),
            )
            .into_any_element()
        })
        .collect()
}

/// `ChatPreview`: a conversa da vitrine (grupo ou mensagem direta).
pub fn chat_preview(
    id: &'static str,
    direct: bool,
    window: &mut Window,
    cx: &mut Context<DocsApp>,
) -> AnyElement {
    let state = window.use_keyed_state(
        ElementId::Name(format!("{id}-state").into()),
        cx,
        move |_, _| PreviewState::new(direct),
    );
    let scroll = ChatScroll::new(ElementId::Name(format!("{id}-scroll").into()), window, cx);
    let theme = *cx.theme();
    let snapshot = state.read(cx);
    let messages = snapshot.messages.clone();
    let initial = snapshot.initial.clone();
    let typing = snapshot.typing;
    let highlighted = snapshot.highlighted;
    let replying = snapshot
        .reply_to
        .and_then(|r| snapshot.messages.iter().find(|m| m.id == r))
        .map(|m| m.author);
    let expanded = snapshot.expanded.clone();
    let reply_focus = snapshot.reply_focus;
    let reply_present = snapshot.reply_to.is_some();
    let dismissal = snapshot.dismissal;
    let handles = mention_handles();
    // `paused: replyFocus !== null`.
    let scroll = scroll.paused(reply_focus.is_some());
    let composer_id = ElementId::Name(format!("{id}-composer").into());
    let composer_state = composer_state(&composer_id, window, cx);
    // `bubbles.current`: a caixa de cada balão, para a resposta sair dele.
    let bubbles: HashMap<u64, PopupReference> = messages
        .iter()
        .map(|m| {
            let reference = window
                .use_keyed_state(
                    ElementId::Name(format!("{id}-bubble-{}", m.id).into()),
                    cx,
                    |_, _| PopupReference::new(),
                )
                .read(cx)
                .clone();
            (m.id, reference)
        })
        .collect();

    // `renderBody(message, focused)`: a citação e o texto; na resposta
    // levantada, a citação não navega e o texto abre como estava.
    let body = {
        let state = state.clone();
        let messages = messages.clone();
        let expanded = expanded.clone();
        let handles = handles.clone();
        move |message: &PreviewMessage, focused: Option<bool>| -> Vec<AnyElement> {
            let message_id = message.id;
            let part = if focused.is_some() { "focus" } else { "row" };
            let key =
                |name: &str| ElementId::Name(format!("{id}-{part}-{name}-{message_id}").into());
            let side = if message.author == Member::You {
                ChatSide::Outgoing
            } else {
                ChatSide::Incoming
            };
            let quoted = message
                .reply_to
                .and_then(|r| messages.iter().find(|m| m.id == r));
            let mut out = Vec::new();
            if let Some(reply_to) = message.reply_to {
                let state = state.clone();
                out.push(
                    ChatReplyReference::new(
                        key("quote"),
                        quoted.map_or("Original message", |q| q.author.name()),
                        quoted.map_or(SharedString::from("Message unavailable"), |q| {
                            q.text.clone()
                        }),
                    )
                    .disabled(quoted.is_none() || focused.is_some())
                    .on_click(move |window, cx| {
                        // `jumpTo`: destaca a mensagem citada por 420 ms.
                        let generation = state.update(cx, |s, cx| {
                            s.highlighted = Some(reply_to);
                            s.highlight_gen += 1;
                            cx.notify();
                            s.highlight_gen
                        });
                        later(&state, 420, window, cx, move |s| {
                            if s.highlight_gen == generation {
                                s.highlighted = None;
                            }
                        });
                    })
                    .into_any_element(),
                );
            }
            let handles = handles.clone();
            let text = ChatCollapsibleMessage::new(
                key("text"),
                message.text.clone(),
                side,
                "Show more",
                "Show less",
            )
            .render_text(move |text| ChatMessageText::new(text).mentions(handles.clone()));
            let text = match focused {
                Some(open) => text.default_open(open),
                None => {
                    let state = state.clone();
                    text.open(expanded.get(&message_id).copied().unwrap_or(false))
                        .on_open_change(move |open, _, cx| {
                            state.update(cx, |s, cx| {
                                s.expanded.insert(message_id, open);
                                cx.notify();
                            })
                        })
                }
            };
            out.push(text.into_any_element());
            out
        }
    };

    let header = div()
        .flex()
        .flex_shrink_0()
        .items_center()
        .justify_between()
        .gap(px(16.))
        .px(px(16.))
        .py(px(14.))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(12.))
                .when(direct, |this| {
                    this.child(
                        div()
                            .relative()
                            .flex()
                            .flex_shrink_0()
                            .child(member_avatar(Member::Maya, 36., 10., cx)) // size-9
                            // `absolute end-0.5 bottom-0.5 size-2 rounded-full
                            // bg-success outline-2 outline-popover`
                            .child(
                                div()
                                    .absolute()
                                    .right(px(2.))
                                    .bottom(px(2.))
                                    .size(px(8.))
                                    .rounded_full()
                                    .bg(theme.success)
                                    .shadow(vec![ring(theme.popover, 2.)]), // outline-2 outline-popover
                            ),
                    )
                })
                .child(
                    div()
                        .child(
                            div()
                                .font_weight(FontWeight::MEDIUM)
                                .text_size(px(14.))
                                .line_height(px(20.))
                                .child(if direct { "Maya Chen" } else { "Launch week" }),
                        )
                        .child(
                            div()
                                .mt(px(2.))
                                .text_color(theme.muted_foreground)
                                .text_size(px(12.))
                                .line_height(px(16.))
                                .child(if direct {
                                    "Online"
                                } else {
                                    "Maya, Jordan, Alex, and you"
                                }),
                        ),
                ),
        )
        .child(if direct {
            Tooltip::new(
                ElementId::Name(format!("{id}-call").into()),
                Button::new(ElementId::Name(format!("{id}-call-btn").into()))
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::IconLg)
                    .icon(IconName::Phone)
                    .accessibility_label("Call Maya")
                    .on_click(|_, _, cx| {
                        coss_gpui::ToastManager::add(
                            coss_gpui::ToastOptions::new()
                                .title("Voice call preview")
                                .description("Calls aren’t connected in this demo."),
                            cx,
                        );
                    }),
            )
            .content("Call Maya")
            .into_any_element()
        } else {
            // `flex -space-x-1.5` de avatares `size-6 ring-2 ring-popover`.
            div()
                .flex()
                .children(
                    [Member::Maya, Member::Jordan, Member::Alex]
                        .into_iter()
                        .enumerate()
                        .map(|(ix, member)| {
                            div()
                                .when(ix > 0, |this| this.ml(px(-6.)))
                                .rounded_full()
                                .shadow(vec![ring(theme.popover, 2.)]) // ring-2 ring-popover
                                // `cn("size-7 text-[.625rem]", "size-6 ring-2 ring-popover")`:
                                // só o tamanho muda; o texto fica em 10 px.
                                .child(member_avatar(member, 24., 10., cx))
                        }),
                )
                .into_any_element()
        });

    let toggle_for = |message_id: u64| -> TextHandler {
        let state = state.clone();
        Rc::new(move |emoji, _, cx| {
            state.update(cx, |state, cx| {
                state.toggle_reaction(message_id, &emoji);
                cx.notify();
            })
        })
    };

    // `tabIndex={-1}` em cada `ChatMessage`: focável (a citação leva o foco
    // até ela), fora da ordem do Tab; o anel é o `focus-visible:ring-2` do
    // `ChatMessageLayout`.
    let focus: HashMap<u64, coss_gpui::kit::FocusHandle> = messages
        .iter()
        .map(|message| {
            let handle = window
                .use_keyed_state(
                    ElementId::Name(format!("{id}-message-focus-{}", message.id).into()),
                    cx,
                    |_, cx| cx.focus_handle().tab_stop(false),
                )
                .read(cx)
                .clone();
            (message.id, handle)
        })
        .collect();
    let rows = messages.iter().enumerate().map(|(index, message)| {
        let own = message.author == Member::You;
        let previous = index.checked_sub(1).and_then(|i| messages.get(i));
        let grouped = previous.is_some_and(|p| p.author == message.author);
        let group_end = messages
            .get(index + 1)
            .is_none_or(|n| n.author != message.author);
        let pt = match previous {
            None => 0.,
            Some(p) if grouped => {
                if p.status.is_some() {
                    12. // pt-3
                } else {
                    4. // pt-1
                }
            }
            Some(_) => 20., // pt-5
        };
        let side = if own {
            ChatSide::Outgoing
        } else {
            ChatSide::Incoming
        };
        let message_id = message.id;
        let key = |part: &str| ElementId::Name(format!("{id}-{part}-{message_id}").into());
        let bubble = bubbles.get(&message_id).cloned().unwrap_or_default();
        let mut chat = ChatMessage::new(key("message"), side)
            .label(format!("{}, at 10:42", message.author.name()))
            .when_some(focus.get(&message_id), |this, handle| this.focus(handle))
            .grouped(grouped)
            .author(message.author.name())
            .avatar(member_avatar(message.author, 28., 10., cx)) // size-7 text-[.625rem]
            .highlighted(highlighted == Some(message_id))
            .lifted(reply_focus.is_some_and(|f| f.message_id == message_id))
            .bubble_reference(bubble.clone())
            .actions(
                ChatMessageActionToolbar::new(key("actions"), "Message actions")
                    .reaction_picker({
                        let picker = ChatReactionPicker::new(key("picker"), chat_emoji())
                            .selected(
                                message
                                    .reactions
                                    .iter()
                                    .filter(|r| r.members.contains(&Member::You))
                                    .map(|r| r.emoji.clone()),
                            )
                            .labels("React to message", "React", "Choose a reaction")
                            .popup_align(if own {
                                coss_gpui::Align::Start
                            } else {
                                coss_gpui::Align::End
                            })
                            .on_select({
                                let toggle = toggle_for(message_id);
                                move |emoji, window, cx| toggle(emoji.clone(), window, cx)
                            });
                        // `popupAnchor={toolbarRef}`.
                        move |toolbar| picker.popup_anchor(toolbar)
                    })
                    .reply(format!("Reply to {}", message.author.name()), "Reply", {
                        let state = state.clone();
                        let scroll = scroll.clone();
                        let composer = composer_state.clone();
                        let first_in_group = !grouped;
                        let expanded_now = expanded.get(&message_id).copied().unwrap_or(false);
                        move |window, cx| {
                            // `onReply`: a resposta sai do balão; o
                            // compositor pega o foco.
                            let Some(target) =
                                ChatReplyTarget::from_reference(&bubble, first_in_group)
                            else {
                                return;
                            };
                            scroll.set_at_bottom(false);
                            state.update(cx, |s, cx| {
                                s.highlighted = None;
                                s.highlight_gen += 1;
                                s.dismissal = ChatReplyDismissal::Cancel;
                                s.reply_focus = Some(ReplyFocus {
                                    message_id,
                                    target,
                                    expanded: expanded_now,
                                });
                                s.reply_to = Some(message_id);
                                cx.notify();
                            });
                            let input = composer.read(cx).input().clone();
                            input.update(cx, |input, cx| input.focus(window, cx));
                        }
                    }),
            );
        chat = chat.children(body(message, None));
        if !message.reactions.is_empty() {
            chat = chat.reactions(reaction_chips(
                id,
                message,
                &initial,
                own,
                toggle_for(message_id),
            ));
        }
        if group_end || message.status.is_some() {
            let mut footer = vec![div().child("10:42").into_any_element()];
            if let Some(status) = message.status {
                footer.push(
                    ChatDeliveryIndicator::new(status, status_label(status)).into_any_element(),
                );
            }
            chat = chat.footer(footer);
        }
        div().pt(px(pt)).child(chat)
    });

    // `cancelReply`.
    let cancel_reply = {
        let state = state.clone();
        move |_: &mut Window, cx: &mut App| {
            state.update(cx, |s, cx| {
                s.dismissal = ChatReplyDismissal::Cancel;
                s.reply_to = None;
                cx.notify();
            })
        }
    };
    let overlay = reply_focus.and_then(|focus| {
        let message = messages.iter().find(|m| m.id == focus.message_id)?;
        let own = message.author == Member::You;
        let clear = state.clone();
        let mut preview = ChatReplyPreview::new(
            ElementId::Name(format!("{id}-reply-{}", message.id).into()),
            focus.target,
            if own {
                ChatSide::Outgoing
            } else {
                ChatSide::Incoming
            },
            message.author.name(),
            if own {
                SharedString::from("Reply to your message")
            } else {
                format!("Reply to {}", message.author.name()).into()
            },
            "Cancel reply",
        )
        .present(reply_present)
        .dismissal(dismissal)
        .on_cancel(cancel_reply.clone())
        // `onExitComplete`: `setReplyFocus(null)`.
        .on_exit_complete(move |_, cx| {
            clear.update(cx, |s, cx| {
                s.reply_focus = None;
                cx.notify();
            })
        })
        .children(body(message, Some(focus.expanded)));
        if !own {
            preview = preview.avatar(member_avatar(message.author, 28., 10., cx));
        }
        Some(preview)
    });

    let conversation = ChatConversation::new(
        ElementId::Name(format!("{id}-conversation").into()),
        &scroll,
        "Preview messages",
        "Jump to latest",
    )
    .inactive(reply_focus.is_some())
    .when_some(overlay, |this, overlay| this.overlay(overlay))
    .child(
        div().flex().flex_col().pt(px(16.)).children(rows).child(
            ChatTypingIndicator::new(
                ElementId::Name(format!("{id}-typing").into()),
                "Maya is typing",
            )
            .visible(typing)
            .pt(px(16.)),
        ),
    );

    let send_state = state.clone();
    let send_scroll = scroll.clone();
    let composer = crate::pages::chat_demo::demo_composer(
        composer_id,
        // `replyAuthor = CHAT_MEMBERS[author].name`, inclusive nas próprias
        // ("Sam Rivera"); "Reply to your message" é só o rótulo da prévia.
        match replying {
            Some(author) => SharedString::from(format!("Reply to {}…", author.name())),
            None if direct => "Message Maya…".into(),
            None => "Message the group…".into(),
        },
        false,
        true,
        // A janela do chat é `bg-popover`.
        cx.theme().popover,
        Rc::new(move |text, window, cx| send(&send_state, &send_scroll, text, window, cx)),
        window,
        cx,
    )
    .into_any_element();

    // `flex h-144 min-w-0 flex-col overflow-hidden rounded-2xl border
    // bg-popover shadow-lg/5`; Escape cancela a resposta.
    let escape_state = state.clone();
    div()
        .id(ElementId::Name(format!("{id}-section").into()))
        .on_key_down(move |event, _, cx| {
            if event.keystroke.key == "escape" && escape_state.read(cx).reply_to.is_some() {
                escape_state.update(cx, |s, cx| {
                    s.dismissal = ChatReplyDismissal::Cancel;
                    s.reply_to = None;
                    cx.notify();
                });
                cx.stop_propagation();
            }
        })
        .flex()
        .h(px(576.))
        .min_w_0()
        .flex_col()
        .overflow_hidden()
        .rounded(px(16.))
        .border_1()
        .border_color(theme.border)
        .bg(theme.popover)
        .shadow(coss_gpui::style::shadow_lg(0.05))
        .child(header)
        .child(conversation)
        .child(composer)
        .into_any_element()
}

fn ring(color: Hsla, width: f32) -> BoxShadow {
    BoxShadow {
        color,
        offset: point(px(0.), px(0.)),
        blur_radius: px(0.),
        spread_radius: px(width),
        inset: false,
    }
}

/// O estado do compositor de [`demo_composer`] com este `id` (quem
/// responde precisa pôr o foco nele).
pub fn composer_state(id: &ElementId, window: &mut Window, cx: &mut App) -> Entity<ComposerState> {
    window.use_keyed_state(
        ElementId::Name(format!("{id}-state").into()),
        cx,
        ComposerState::new,
    )
}

/// `ChatDemoComposer`: o [`Composer`] adaptativo com menções (`@`), o botão
/// redondo de enviar com tooltip e, abaixo, o aviso e a dica do teclado.
///
/// `hero`: a variante da vitrine (`--composer-min-rows:1`,
/// `--composer-radius:--spacing(6)`, botão de anexo e sem dica).
#[allow(clippy::too_many_arguments)]
pub fn demo_composer(
    id: ElementId,
    placeholder: impl Into<SharedString>,
    disabled: bool,
    hero: bool,
    surface: Hsla,
    on_send: TextHandler,
    window: &mut Window,
    cx: &mut Context<DocsApp>,
) -> coss_gpui::kit::Div {
    demo_composer_notice(
        id,
        placeholder,
        disabled,
        hero,
        surface,
        None,
        on_send,
        window,
        cx,
    )
}

/// [`demo_composer`] com o aviso (`notice`, `role="status"`) no lugar da
/// dica do teclado (`className={notice ? "sr-only" : …}`).
#[allow(clippy::too_many_arguments)]
pub fn demo_composer_notice(
    id: ElementId,
    placeholder: impl Into<SharedString>,
    disabled: bool,
    hero: bool,
    surface: Hsla,
    notice: Option<SharedString>,
    on_send: TextHandler,
    window: &mut Window,
    cx: &mut App,
) -> coss_gpui::kit::Div {
    let state = composer_state(&id, window, cx);
    let theme = *cx.theme();
    let placeholder: SharedString = placeholder.into();
    let members = if hero && id.to_string().contains("direct") {
        vec![Member::Maya]
    } else {
        vec![Member::Maya, Member::Jordan, Member::Alex]
    };
    let mention = ComposerTrigger::new(
        "@",
        members
            .iter()
            .map(|m| ComposerItemValue::new(m.handle(), m.handle()))
            .collect(),
    )
    .filter(|item, query| coss_gpui::composer::filter::starts_with(&item.label, query));
    let submit_state = state.clone();
    let send_button = Tooltip::new(
        ElementId::Name(format!("{id}-send-tooltip").into()),
        ComposerSubmit::new(
            &state,
            Button::new(ElementId::Name(format!("{id}-send").into()))
                .size(ButtonSize::Icon)
                .radius(f32::INFINITY)
                .accessibility_label("Send message")
                // `size-4 md:size-4.5`.
                .icon_sized(IconName::ArrowUp, 18.),
        )
        .parent_surface(surface),
    )
    .side(coss_gpui::Side::Bottom)
    .content("Send message");
    let mut actions = ComposerActions::new();
    if hero {
        actions = actions.group(
            // `in-[[data-layout=adaptive]:not([data-multiline])]:me-0`: sem a
            // margem `me-2` do grupo ao lado do campo de uma linha.
            ComposerActionGroup::new().margin(0.).child(
                Tooltip::new(
                    ElementId::Name(format!("{id}-attach-tooltip").into()),
                    Button::new(ElementId::Name(format!("{id}-attach").into()))
                        .variant(ButtonVariant::Ghost)
                        .size(ButtonSize::Icon)
                        .radius(f32::INFINITY)
                        .icon(IconName::Plus)
                        .accessibility_label("Add attachment")
                        .on_click(|_, _, cx| {
                            coss_gpui::ToastManager::add(
                                coss_gpui::ToastOptions::new()
                                    .title("Attachment preview")
                                    .description("Attachments aren’t connected in this demo."),
                                cx,
                            );
                        }),
                )
                .content("Add attachment"),
            ),
        );
    }
    actions = actions.group(
        ComposerActionGroup::new()
            .align(ActionAlign::End)
            .child(send_button),
    );
    let mut composer = Composer::new(&state)
        .layout(ComposerLayout::Adaptive)
        .submit_on_enter(SubmitOnEnter::Desktop)
        .disabled(disabled)
        .disabled_opacity(0.5)
        .max_rows(6)
        .min_rows(if hero { 1 } else { 2 })
        .triggers(vec![mention])
        .on_submit(move |value, window, cx| {
            let text = SharedString::from(composer_text(value).trim().to_string());
            if text.is_empty() {
                return;
            }
            on_send(text, window, cx);
            submit_state.update(cx, |state, cx| state.clear(window, cx));
        })
        .input(
            ComposerInput::new()
                .accessibility_label("Message")
                .placeholder(placeholder),
        )
        .popup(
            ComposerPopup::new().list(ComposerList::new(|item, _, _, cx| {
                let member = [Member::Maya, Member::Jordan, Member::Alex, Member::You]
                    .into_iter()
                    .find(|m| m.handle() == item.id.as_ref())
                    .unwrap_or(Member::Maya);
                ComposerItem::new(item)
                    .child(member_avatar(member, 16., 8., cx)) // size-4 text-[0.5rem]
                    .child(div().min_w_0().truncate().child(member.name()))
            })),
        )
        .actions(actions);
    if hero {
        composer = composer.radius(24.);
    }
    let hint = (!hero).then(|| {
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
            .when_some(notice.clone(), |this, notice| {
                this.child(div().child(notice))
            })
            .when(notice.is_none(), |this| {
                this.child(
                    div()
                        .ml_auto()
                        .flex()
                        // `Enter to send <span className="px-1.5 opacity-40">/</span> Shift +`:
                        // o JSX guarda o espaço antes e depois do `<span>`.
                        .child("Enter to send ")
                        .child(div().px(px(6.)).opacity(0.4).child("/"))
                        .child(" Shift + Enter for a new line"),
                )
            })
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
        .child(composer)
        .when_some(hint, |this, hint| this.child(hint))
}

/// A vitrine: abas "Direct message" e "Group chat" (`max-w-md`).
pub fn hero(window: &mut Window, cx: &mut Context<DocsApp>) -> AnyElement {
    let direct = chat_preview("chat-hero-direct", true, window, cx);
    let group = chat_preview("chat-hero-group", false, window, cx);
    Tabs::new("chat-hero-tabs")
        .default_value("direct")
        .gap(px(20.))
        .list(
            TabsList::new()
                .accessibility_label("Conversation type")
                .self_center()
                .tab(TabsTab::new("direct").label("Direct message"))
                .tab(TabsTab::new("group").label("Group chat")),
        )
        .panel(TabsPanel::new("direct").child(direct))
        .panel(TabsPanel::new("group").child(group))
        .w_full()
        .into_any_element()
}

// ---------------------------------------------------------- blocos de recurso

/// Os blocos na ordem da grade do site (`lg:grid-cols-3`, a 1414 px): três
/// por linha.
const FEATURE_ORDER: [&str; 6] = [
    "Replies",
    "Reactions",
    "Mentions",
    "Delivery states",
    "Long messages",
    "Timeline",
];

thread_local! {
    /// Altura natural de cada bloco (sem esticar), pelo título.
    static TILE_HEIGHTS: std::cell::RefCell<HashMap<&'static str, f32>> =
        std::cell::RefCell::new(HashMap::new());
    /// Altura do painel e do conteúdo de cada bloco no último quadro.
    static TILE_PARTS: std::cell::RefCell<HashMap<&'static str, (f32, f32)>> =
        std::cell::RefCell::new(HashMap::new());
    /// As alturas de repouso, congeladas no primeiro quadro em que os seis
    /// blocos foram medidos sem mudar.
    static TILE_REST: std::cell::RefCell<Option<HashMap<&'static str, f32>>> =
        const { std::cell::RefCell::new(None) };
}

/// Esquece as alturas medidas (uma página nova mede tudo de novo).
pub fn reset_tile_heights() {
    TILE_HEIGHTS.with(|map| map.borrow_mut().clear());
    TILE_PARTS.with(|parts| parts.borrow_mut().clear());
    TILE_REST.with(|rest| *rest.borrow_mut() = None);
}

/// A linha da grade de um bloco: a altura do mais alto dela em repouso (o
/// `stretch` da grade do CSS). A página mostra um bloco por exemplo, mas cada
/// um fica com a altura que a linha dele tem no site. Depois que a página
/// assenta, a altura da linha fica congelada: na documentação os blocos são
/// empilhados, e um vizinho que crescesse junto (mensagem longa aberta)
/// empurraria os de baixo, o que lado a lado não acontece.
fn tile_row_height(title: &'static str) -> f32 {
    let Some(ix) = FEATURE_ORDER.iter().position(|t| *t == title) else {
        return 0.;
    };
    let row = &FEATURE_ORDER[ix / 3 * 3..(ix / 3 * 3 + 3).min(FEATURE_ORDER.len())];
    let of = |map: &HashMap<&'static str, f32>| {
        row.iter()
            .filter_map(|t| map.get(t).copied())
            .fold(0., f32::max)
    };
    TILE_REST
        .with(|rest| rest.borrow().as_ref().map(of))
        .unwrap_or_else(|| TILE_HEIGHTS.with(|map| of(&map.borrow())))
}

/// Um canvas que só mede a caixa do elemento pai.
fn measure(on_bounds: impl FnOnce(f32, &mut Window) + 'static) -> impl IntoElement {
    canvas(
        |_, _, _| {},
        move |bounds, _, window, _| on_bounds(f32::from(bounds.size.height), window),
    )
    .absolute()
    .top_0()
    .left_0()
    .size_full()
}

/// `FeatureTile`: CardFrame com o contorno `after:` e o rodapé com título.
pub fn feature_tile(
    title: &'static str,
    description: &'static str,
    content: AnyElement,
    cx: &App,
) -> AnyElement {
    let theme = cx.theme();
    let frame = CardFrame::new()
        .outline(5., radius::XL + 4., with_alpha(theme.border, 0.64))
        // A linha da grade (`grid` estica os itens até a maior altura dela).
        .min_h(px(tile_row_height(title)))
        .card(
            Card::new().flex_1().panel(
                CardPanel::new()
                    .relative()
                    .flex()
                    .flex_col()
                    .justify_center()
                    .min_h(px(288.)) // min-h-72
                    .p(px(20.)) // p-5
                    .child(
                        div()
                            .relative()
                            .flex()
                            .flex_col()
                            .child(crate::script::measured(format!("tile-{title}"), content))
                            .child(measure(move |content, _| {
                                TILE_PARTS.with(|parts| {
                                    parts.borrow_mut().entry(title).or_default().1 = content;
                                });
                            })),
                    )
                    .child(measure(move |panel, _| {
                        TILE_PARTS.with(|parts| {
                            parts.borrow_mut().entry(title).or_default().0 = panel;
                        });
                    })),
            ),
        )
        .footer(
            CardFrameFooter::new()
                .px(px(20.))
                .child(
                    div()
                        .font_weight(FontWeight::MEDIUM)
                        .text_size(px(14.))
                        .line_height(px(20.))
                        .child(title),
                )
                .child(
                    div()
                        .mt(px(4.))
                        .text_color(theme.muted_foreground)
                        .text_size(px(14.))
                        .line_height(px(20.))
                        .child(description),
                ),
        );
    // A altura natural: a do bloco menos o que o painel esticou além do
    // próprio conteúdo (`min-h-72`, `p-5`). Os canvases de dentro rodam antes.
    div()
        .relative()
        .flex()
        .flex_col()
        .child(frame)
        .child(measure(move |frame, window| {
            let Some((panel, content)) =
                TILE_PARTS.with(|parts| parts.borrow().get(title).copied())
            else {
                return;
            };
            let natural = frame - panel + (content + 40.).max(288.);
            let changed = TILE_HEIGHTS.with(|map| {
                let mut map = map.borrow_mut();
                let old = map.insert(title, natural);
                old.is_none_or(|old| (old - natural).abs() > 0.01)
            });
            if changed {
                window.refresh();
            } else {
                // Os seis medidos e nada mudou neste quadro: a página assentou.
                TILE_REST.with(|rest| {
                    let mut rest = rest.borrow_mut();
                    if rest.is_none() {
                        let map = TILE_HEIGHTS.with(|map| map.borrow().clone());
                        if FEATURE_ORDER.iter().all(|t| map.contains_key(t)) {
                            *rest = Some(map);
                        }
                    }
                });
            }
        }))
        .into_any_element()
}

struct RepliesState {
    highlighted: bool,
    generation: u64,
}

/// `RepliesDemo`.
pub fn replies_demo(window: &mut Window, cx: &mut Context<DocsApp>) -> AnyElement {
    let state = window.use_keyed_state("chat-feature-replies", cx, |_, _| RepliesState {
        highlighted: false,
        generation: 0,
    });
    let highlighted = state.read(cx).highlighted;
    let text = "Can we move the launch to Thursday?";
    div()
        .flex()
        .flex_col()
        .gap(px(16.))
        .child(
            ChatMessage::new("chat-feature-replies-original", ChatSide::Incoming)
                .author(Member::Maya.name())
                .avatar(member_avatar(Member::Maya, 28., 10., cx))
                .highlighted(highlighted)
                .label("Maya Chen, original message")
                .text(text),
        )
        .child(
            ChatMessage::new("chat-feature-replies-answer", ChatSide::Outgoing)
                .child(
                    ChatReplyReference::new(
                        "chat-feature-replies-quote",
                        Member::Maya.name(),
                        text,
                    )
                    .on_click(move |window, cx| {
                        state.update(cx, |s, cx| {
                            s.highlighted = true;
                            s.generation += 1;
                            cx.notify();
                        });
                        let generation = state.read(cx).generation;
                        let weak = state.downgrade();
                        window
                            .spawn(cx, async move |cx| {
                                cx.background_executor()
                                    .timer(Duration::from_millis(420))
                                    .await;
                                weak.update(cx, |s, cx| {
                                    if s.generation == generation {
                                        s.highlighted = false;
                                        cx.notify();
                                    }
                                })
                                .ok();
                            })
                            .detach();
                    }),
                )
                .child(ChatMessageText::new(
                    "Thursday works. I’ll update the plan.",
                )),
        )
        .into_any_element()
}

struct ReactionsState {
    reactions: Vec<Reaction>,
}

/// `ReactionsDemo`.
pub fn reactions_demo(window: &mut Window, cx: &mut Context<DocsApp>) -> AnyElement {
    let initial = vec![
        reaction("🎉", &[Member::Maya, Member::Jordan]),
        reaction("❤️", &[Member::Alex]),
    ];
    let start = initial.clone();
    let state = window.use_keyed_state("chat-feature-reactions", cx, move |_, _| ReactionsState {
        reactions: start,
    });
    let toggle: TextHandler = {
        let state = state.clone();
        Rc::new(move |emoji, _, cx| {
            state.update(cx, |s, cx| {
                match s.reactions.iter_mut().find(|r| r.emoji == emoji) {
                    None => s.reactions.push(Reaction {
                        emoji,
                        members: vec![Member::You],
                    }),
                    Some(r) => {
                        if r.members.contains(&Member::You) {
                            r.members.retain(|m| *m != Member::You);
                        } else {
                            r.members.push(Member::You);
                        }
                    }
                }
                s.reactions.retain(|r| !r.members.is_empty());
                cx.notify();
            })
        })
    };
    let reactions = state.read(cx).reactions.clone();
    let as_message = PreviewMessage {
        id: 0,
        author: Member::Jordan,
        text: "".into(),
        reply_to: None,
        status: None,
        reactions: reactions.clone(),
    };
    let initial_message = PreviewMessage {
        reactions: initial,
        ..as_message.clone()
    };
    let selected: Vec<SharedString> = reactions
        .iter()
        .filter(|r| r.members.contains(&Member::You))
        .map(|r| r.emoji.clone())
        .collect();
    let picker_toggle = toggle.clone();
    ChatMessage::new("chat-feature-reactions-message", ChatSide::Incoming)
        .author(Member::Jordan.name())
        .avatar(member_avatar(Member::Jordan, 28., 10., cx))
        .actions(
            ChatMessageActionToolbar::new("chat-feature-reactions-actions", "Message actions")
                .reaction_picker(move |toolbar| {
                    ChatReactionPicker::new("chat-feature-reactions-picker", chat_emoji())
                        .selected(selected)
                        .labels("Add reaction", "React", "Reactions")
                        .popup_align(coss_gpui::Align::End)
                        // `popupAnchor={toolbarRef}`.
                        .popup_anchor(toolbar)
                        .on_select(move |emoji, window, cx| {
                            picker_toggle(emoji.clone(), window, cx)
                        })
                }),
        )
        .reactions(reaction_chips(
            "chat-feature-reactions",
            &as_message,
            &[initial_message],
            false,
            toggle,
        ))
        .text("We just crossed 10,000 signups 🚀")
        .into_any_element()
}

/// `DeliveryDemo`: a terceira mensagem falhou e tenta de novo.
struct DeliveryState {
    failed: DeliveryStatus,
}

pub fn delivery_demo(window: &mut Window, cx: &mut Context<DocsApp>) -> AnyElement {
    let state = window.use_keyed_state("chat-feature-delivery", cx, |_, _| DeliveryState {
        failed: DeliveryStatus::Failed,
    });
    let failed = state.read(cx).failed;
    let theme = *cx.theme();
    let label = |status: DeliveryStatus| match status {
        DeliveryStatus::Sending => "Sending…",
        other => status_label(other),
    };
    let rows = [
        ("read", "Draft is in the doc.", DeliveryStatus::Read),
        ("delivered", "Comments welcome.", DeliveryStatus::Delivered),
        ("retry", "Sharing it with the team now.", failed),
    ];
    div()
        .flex()
        .flex_col()
        .gap(px(12.))
        .children(rows.into_iter().map(|(row, text, status)| {
            let state = state.clone();
            ChatMessage::new(
                ElementId::Name(format!("chat-feature-delivery-{row}").into()),
                ChatSide::Outgoing,
            )
            .grouped(row != "read")
            .footer([div()
                .flex()
                .items_center()
                .gap(px(6.))
                .child(ChatDeliveryIndicator::new(status, label(status)))
                .child(
                    div()
                        .when(status == DeliveryStatus::Failed, |this| {
                            this.text_color(theme.destructive)
                        })
                        .child(label(status)),
                )
                .when(status == DeliveryStatus::Failed, |this| {
                    // `-my-1`
                    this.child(
                        div().my(px(-4.)).child(
                            Button::new("chat-feature-delivery-retry")
                                .size(ButtonSize::Xs)
                                .variant(ButtonVariant::Ghost)
                                .label("Retry")
                                .on_click(move |_, window, cx| {
                                    state.update(cx, |s, cx| {
                                        s.failed = DeliveryStatus::Sending;
                                        cx.notify();
                                    });
                                    let weak = state.downgrade();
                                    window
                                        .spawn(cx, async move |cx| {
                                            cx.background_executor()
                                                .timer(Duration::from_millis(900))
                                                .await;
                                            weak.update(cx, |s, cx| {
                                                s.failed = DeliveryStatus::Delivered;
                                                cx.notify();
                                            })
                                            .ok();
                                            cx.background_executor()
                                                .timer(Duration::from_millis(900))
                                                .await;
                                            weak.update(cx, |s, cx| {
                                                s.failed = DeliveryStatus::Read;
                                                cx.notify();
                                            })
                                            .ok();
                                        })
                                        .detach();
                                }),
                        ),
                    )
                })
                .into_any_element()])
            .text(text)
        }))
        .into_any_element()
}

struct MentionsState {
    sent: SharedString,
}

/// `MentionsDemo`: a última mensagem enviada e o compositor sem margens.
pub fn mentions_demo(window: &mut Window, cx: &mut Context<DocsApp>) -> AnyElement {
    let state = window.use_keyed_state("chat-feature-mentions", cx, |_, _| MentionsState {
        sent: "Thanks @Alex, this is exactly it.".into(),
    });
    let sent = state.read(cx).sent.clone();
    let handles = mention_handles();
    let composer = demo_composer(
        "chat-feature-mentions-composer".into(),
        "Message the group…",
        false,
        false,
        // Direto no cartão do bloco.
        cx.theme().card,
        Rc::new(move |text, _, cx| {
            state.update(cx, |s, cx| {
                s.sent = text;
                cx.notify();
            })
        }),
        window,
        cx,
    )
    .px(px(0.))
    .pb(px(0.));
    div()
        .flex()
        .flex_col()
        .gap(px(16.))
        .child(
            ChatMessage::new("chat-feature-mentions-message", ChatSide::Outgoing).child(
                ChatCollapsibleMessage::new(
                    "chat-feature-mentions-text",
                    sent,
                    ChatSide::Outgoing,
                    "Show more",
                    "Show less",
                )
                .render_text(move |text| ChatMessageText::new(text).mentions(handles.clone())),
            ),
        )
        .child(composer)
        .into_any_element()
}

pub const LONG_MESSAGE: &str = "Quick recap from today’s review.\n\nThe onboarding flow tested well: most people finished it in under two minutes, and nobody got stuck on the workspace step. The empty states got a lot of love.\n\nTwo things to follow up on. The invite screen still feels a little crowded on small phones, and a few people missed the “skip for now” link. I’ll pair with @Jordan on both tomorrow, then we can do one more pass before Friday.\n\nPlease add your feedback to the shared review notes so we can keep the decisions together. We’ll check the updated screens on both desktop and mobile, then confirm the final copy with the team before the launch.";

/// `LongMessageDemo`.
pub fn long_message_demo(_window: &mut Window, cx: &mut Context<DocsApp>) -> AnyElement {
    let handles = mention_handles();
    ChatMessage::new("chat-feature-long", ChatSide::Incoming)
        .author(Member::Alex.name())
        .avatar(member_avatar(Member::Alex, 28., 10., cx))
        .child(
            ChatCollapsibleMessage::new(
                "chat-feature-long-text",
                LONG_MESSAGE,
                ChatSide::Incoming,
                "Show more",
                "Show less",
            )
            // O balão fica sobre o `CardPanel` (`bg-card`).
            .surface(cx.theme().card)
            .render_text(move |text| ChatMessageText::new(text).mentions(handles.clone())),
        )
        .into_any_element()
}

/// `TimelineDemo`: três dias com datas e a divisória de não lidas.
pub fn timeline_demo(window: &mut Window, cx: &mut Context<DocsApp>) -> AnyElement {
    let scroll = ChatScroll::new("chat-feature-timeline-scroll", window, cx);
    let timeline: [TimelineDay; 3] = [
        (
            "Monday",
            false,
            &[
                (1, Member::Maya, "Kickoff notes are in the doc."),
                (2, Member::You, "Thanks, reading now."),
                (3, Member::Jordan, "Added the open questions at the end."),
            ],
        ),
        (
            "Yesterday",
            false,
            &[
                (4, Member::Alex, "Prototype link is ready."),
                (5, Member::You, "Looks good on mobile too."),
            ],
        ),
        (
            "Today",
            true,
            &[
                (6, Member::Maya, "Can we review it at 3?"),
                (7, Member::Jordan, "Works for me."),
            ],
        ),
    ];
    // O bloco de cada dia, onde a pílula de data gruda (`sticky top-4`).
    let groups: Vec<PopupReference> = (0..timeline.len())
        .map(|ix| {
            window
                .use_keyed_state(
                    ElementId::NamedInteger("chat-feature-timeline-group".into(), ix as u64),
                    cx,
                    |_, _| PopupReference::new(),
                )
                .read(cx)
                .clone()
        })
        .collect();
    // `-m-5 flex h-82 flex-col`. A caixa medida para a comparação de pixels é
    // a de dentro da margem negativa (432 × 328), como o elemento no site.
    let inner = div().flex().h(px(328.)).flex_col().child(
        ChatConversation::new(
            "chat-feature-timeline",
            &scroll,
            "Timeline example",
            "Jump to latest",
        )
        .children(timeline.into_iter().enumerate().map(
            |(ix, (date, unread, messages))| {
                div()
                    .relative()
                    .flex()
                    .flex_col()
                    .gap(px(16.))
                    .when(ix > 0, |this| this.mt(px(16.)))
                    .when(ix == 0, |this| this.pt(px(16.)))
                    .child(groups[ix].measure())
                    .child(ChatDatePill::new(date).sticky(&groups[ix]))
                    .when(unread, |this| {
                        this.child(ChatUnreadDivider::new("2 new messages").my(px(0.)))
                    })
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(20.))
                            .children(messages.iter().map(|&(id, author, text)| {
                                ChatMessage::new(
                                    ElementId::NamedInteger(
                                        "chat-feature-timeline-message".into(),
                                        id,
                                    ),
                                    if author == Member::You {
                                        ChatSide::Outgoing
                                    } else {
                                        ChatSide::Incoming
                                    },
                                )
                                .author(author.name())
                                .avatar(member_avatar(author, 28., 10., cx)) // size-7 text-[.625rem]
                                .text(text)
                            })),
                    )
            },
        )),
    );
    div()
        .m(px(-20.))
        .flex()
        .flex_col()
        .child(crate::script::measured(
            "tile-Timeline-inner",
            inner.into_any_element(),
        ))
        .into_any_element()
}

// ------------------------------------------------------------------ estados

/// `ChatWindow`: `flex min-h-0 min-w-0 flex-col overflow-hidden bg-popover`
/// com o título "Design review".
pub fn chat_window(content: Vec<AnyElement>, cx: &App) -> coss_gpui::kit::Div {
    let theme = cx.theme();
    div()
        .flex()
        .min_h_0()
        .min_w_0()
        .flex_col()
        .overflow_hidden()
        .bg(theme.popover)
        .child(
            div()
                .flex_shrink_0()
                .px(px(16.))
                .py(px(12.))
                .child(
                    div()
                        .font_weight(FontWeight::MEDIUM)
                        .text_size(px(14.))
                        .line_height(px(20.))
                        .child("Design review"),
                )
                .child(
                    div()
                        .mt(px(2.))
                        .text_color(theme.muted_foreground)
                        .text_size(px(12.))
                        .line_height(px(16.))
                        .child("Maya, Jordan, Alex, and you"),
                ),
        )
        .children(content)
}

/// `SampleConversation`: as três mensagens de "Design review".
pub fn sample_conversation(
    id: &str,
    banner: Option<AnyElement>,
    disabled: bool,
    empty: bool,
    window: &mut Window,
    cx: &mut Context<DocsApp>,
) -> Vec<AnyElement> {
    let scroll = ChatScroll::new(ElementId::Name(format!("{id}-scroll").into()), window, cx);
    let state = window.use_keyed_state(
        ElementId::Name(format!("{id}-messages").into()),
        cx,
        move |_, _| {
            if empty {
                Vec::new()
            } else {
                vec![
                    (
                        1u64,
                        Member::Maya,
                        SharedString::from("The new onboarding flow is up for review."),
                    ),
                    (
                        2,
                        Member::Jordan,
                        SharedString::from("Looks great. The empty state is lovely."),
                    ),
                    (
                        3,
                        Member::You,
                        SharedString::from("Agreed. Let’s ship it on Friday."),
                    ),
                ]
            }
        },
    );
    let messages = state.read(cx).clone();
    let handles = mention_handles();
    let mut out = Vec::new();
    out.extend(banner);
    let conversation = ChatConversation::new(
        ElementId::Name(format!("{id}-conversation").into()),
        &scroll,
        "Messages",
        "Jump to latest",
    );
    let conversation = if messages.is_empty() {
        conversation
            .content_style(|s| s.flex().min_h_full().flex_col())
            .child(timeline_state(TimelineScenario::Empty, true, None, 3, cx))
    } else {
        conversation.child(
            div()
                .flex()
                .flex_col()
                .pt(px(16.))
                .children(
                    messages
                        .iter()
                        .enumerate()
                        .map(|(ix, (mid, author, text))| {
                            let previous = ix.checked_sub(1).map(|i| messages[i].1);
                            let grouped = previous == Some(*author);
                            let group_end = messages.get(ix + 1).is_none_or(|n| n.1 != *author);
                            let own = *author == Member::You;
                            let pt = match previous {
                                None => 0.,
                                Some(p) if grouped => {
                                    if p == Member::You {
                                        12. // pt-3
                                    } else {
                                        4. // pt-1
                                    }
                                }
                                Some(_) => 20., // pt-5
                            };
                            let handles = handles.clone();
                            let side = if own {
                                ChatSide::Outgoing
                            } else {
                                ChatSide::Incoming
                            };
                            let mut message = ChatMessage::new(
                                ElementId::Name(format!("{id}-m-{mid}").into()),
                                side,
                            )
                            .author(author.name())
                            .avatar(member_avatar(*author, 28., 10., cx))
                            .grouped(grouped)
                            .child(
                                ChatCollapsibleMessage::new(
                                    ElementId::Name(format!("{id}-t-{mid}").into()),
                                    text.clone(),
                                    side,
                                    "Show more",
                                    "Show less",
                                )
                                .render_text(move |text| {
                                    ChatMessageText::new(text).mentions(handles.clone())
                                }),
                            );
                            if group_end || own {
                                let mut footer = vec![div().child("10:42").into_any_element()];
                                if own {
                                    footer.push(
                                        ChatDeliveryIndicator::new(DeliveryStatus::Read, "Read")
                                            .into_any_element(),
                                    );
                                }
                                message = message.footer(footer);
                            }
                            div().pt(px(pt)).child(message)
                        }),
                ),
        )
    };
    out.push(conversation.into_any_element());
    let send_state = state.clone();
    let send_scroll = scroll.clone();
    out.push(
        demo_composer(
            ElementId::Name(format!("{id}-composer").into()),
            "Message the group…",
            disabled,
            false,
            cx.theme().popover,
            Rc::new(move |text, _, cx| {
                send_scroll.set_at_bottom(true);
                send_state.update(cx, |m, cx| {
                    let next = m.len() as u64 + 1;
                    m.push((next, Member::You, text));
                    cx.notify();
                })
            }),
            window,
            cx,
        )
        .into_any_element(),
    );
    out
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum TimelineScenario {
    Empty,
    Loading,
    Error,
    AccessLost,
    Removed,
    Banned,
    Left,
}

/// `ChatTimelineState`: o estado no lugar da conversa. `on_action` é o
/// `onRecover` (ou o `onJoin` em `Empty`); `member_count`, as pessoas que já
/// estão no chat.
pub fn timeline_state(
    scenario: TimelineScenario,
    joined: bool,
    on_action: Option<Action>,
    member_count: usize,
    cx: &App,
) -> AnyElement {
    let muted = cx.theme().muted_foreground;
    let action =
        move |id: &'static str, label: &'static str, variant: ButtonVariant, size: ButtonSize| {
            let on_action = on_action.clone();
            Button::new(id)
                .variant(variant)
                .size(size)
                .label(label)
                .on_click(move |_, window, cx| {
                    if let Some(f) = &on_action {
                        f(window, cx);
                    }
                })
        };
    if scenario == TimelineScenario::Loading {
        return ChatLoadingState::new("Loading conversation")
            // Filho direto da coluna (`flex flex-col`): o botão estica na
            // largura, como no original.
            .child(action(
                "chat-state-finish-loading",
                "Finish loading preview",
                ButtonVariant::Outline,
                ButtonSize::Sm,
            ))
            .into_any_element();
    }
    let (icon, title, description) = match scenario {
        TimelineScenario::Empty if joined => (
            IconName::MessageCircle,
            "A little hello goes a long way",
            "Start the conversation. Everyone in the group can join in.",
        ),
        TimelineScenario::Empty => (
            IconName::MessageCircle,
            "Join the event chat",
            "Talk with the host and other guests who are going. Only people who join can read or send messages.",
        ),
        TimelineScenario::Error => (
            IconName::CircleAlert,
            "Couldn’t load the conversation",
            "Your draft is safe. Try loading the messages again.",
        ),
        TimelineScenario::AccessLost => (
            IconName::Lock,
            "This conversation is no longer available",
            "You no longer have access. Contact the group admin if this seems wrong.",
        ),
        TimelineScenario::Removed => (
            IconName::UserX,
            "You were removed from this chat",
            "A host removed you. You can rejoin through your ticket invitation. Your ticket for the event is still valid.",
        ),
        TimelineScenario::Banned => (
            IconName::Ban,
            "You were banned from this chat",
            "You can’t rejoin unless a host lifts the ban. Your ticket for the event is still valid.",
        ),
        TimelineScenario::Left | TimelineScenario::Loading => (
            IconName::LogOut,
            "You left this chat",
            "You’ll no longer receive messages from this group. Your ticket for the event is still valid.",
        ),
    };
    let state = ChatEmptyState::new(icon, title, description);
    match scenario {
        TimelineScenario::Empty if !joined => state
            .child(
                div()
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap(px(8.))
                    .child(action(
                        "chat-state-join",
                        "Join chat",
                        ButtonVariant::Default,
                        ButtonSize::Default,
                    ))
                    .child(
                        div()
                            .text_color(muted)
                            .text_size(px(12.))
                            .line_height(px(16.))
                            .child(format!(
                                "{member_count} {} already in the chat",
                                if member_count == 1 {
                                    "person is"
                                } else {
                                    "people are"
                                }
                            )),
                    ),
            )
            .into_any_element(),
        TimelineScenario::Error => state
            .child(div().flex().child(action(
                "chat-state-retry",
                "Try again",
                ButtonVariant::Outline,
                ButtonSize::Sm,
            )))
            .into_any_element(),
        TimelineScenario::Removed | TimelineScenario::Left => state
            .child(action(
                "chat-state-rejoin",
                "Rejoin chat",
                ButtonVariant::Default,
                ButtonSize::Default,
            ))
            .into_any_element(),
        _ => state.into_any_element(),
    }
}

/// O que cada aba de estado já fez (carregou, entrou, reconectou…).
#[derive(Default)]
struct StatesProgress {
    loaded: bool,
    joined: bool,
    online: bool,
    reconnecting: bool,
    restored_error: bool,
    retrying: bool,
    restored_access: bool,
}

/// `ChatStatesSection`: as abas Loading, Empty, Reconnecting, Error e No access.
pub fn states_section(window: &mut Window, cx: &mut Context<DocsApp>) -> AnyElement {
    let progress =
        window.use_keyed_state("chat-states-progress", cx, |_, _| StatesProgress::default());
    let p = progress.read(cx);
    let (loaded, joined, online, reconnecting, restored_error, retrying, restored_access) = (
        p.loaded,
        p.joined,
        p.online,
        p.reconnecting,
        p.restored_error,
        p.retrying,
        p.restored_access,
    );
    let set = |f: fn(&mut StatesProgress)| {
        let progress = progress.clone();
        Rc::new(move |_: &mut Window, cx: &mut App| {
            progress.update(cx, |p, cx| {
                f(p);
                cx.notify();
            })
        }) as Action
    };
    let frame = |content: Vec<AnyElement>, cx: &App| {
        let theme = cx.theme();
        chat_window(content, cx)
            .h(px(512.))
            .rounded(px(16.))
            .border_1()
            .border_color(theme.border)
            .shadow(coss_gpui::style::shadow_lg(0.05))
            .into_any_element()
    };

    let loading = if loaded {
        sample_conversation("chat-state-loaded", None, false, false, window, cx)
    } else {
        let finish = set(|p| p.loaded = true);
        vec![
            div()
                .flex()
                .flex_col()
                .min_h_0()
                .flex_1()
                .child(
                    ScrollArea::new("chat-state-loading-scroll")
                        .vertical(true)
                        .flex_1()
                        .min_h_0()
                        .child(
                            div().px(px(16.)).child(
                                // Filho direto da coluna: o botão estica na largura.
                                ChatLoadingState::new("Loading conversation").child(
                                    Button::new("chat-state-finish")
                                        .variant(ButtonVariant::Outline)
                                        .size(ButtonSize::Sm)
                                        .label("Finish loading preview")
                                        .on_click(move |_, window, cx| finish(window, cx)),
                                ),
                            ),
                        ),
                )
                .into_any_element(),
            demo_composer(
                "chat-state-loading-composer".into(),
                "Message the group…",
                true,
                false,
                cx.theme().popover,
                Rc::new(|_, _, _| {}),
                window,
                cx,
            )
            .into_any_element(),
        ]
    };
    let empty = if joined {
        sample_conversation("chat-state-joined", None, false, true, window, cx)
    } else {
        vec![
            div()
                .flex()
                .min_h_0()
                .flex_1()
                .flex_col()
                .child(timeline_state(
                    TimelineScenario::Empty,
                    false,
                    Some(set(|p| p.joined = true)),
                    3,
                    cx,
                ))
                .into_any_element(),
        ]
    };
    let banner = (!online).then(|| {
        let reconnect = progress.clone();
        ChatStatusBar::new(
            if reconnecting {
                "Reconnecting…"
            } else {
                "You’re offline"
            },
            "Your draft is saved here. Sending will resume when connected.",
        )
        .action(
            Button::new("chat-state-reconnect")
                .variant(ButtonVariant::Outline)
                .size(ButtonSize::Xs)
                .loading(reconnecting)
                .label("Reconnect")
                .on_click(move |_, window, cx| {
                    reconnect.update(cx, |p, cx| {
                        p.reconnecting = true;
                        cx.notify();
                    });
                    let weak = reconnect.downgrade();
                    window
                        .spawn(cx, async move |cx| {
                            cx.background_executor()
                                .timer(Duration::from_millis(1200))
                                .await;
                            weak.update(cx, |p, cx| {
                                p.online = true;
                                cx.notify();
                            })
                            .ok();
                        })
                        .detach();
                }),
        )
        .into_any_element()
    });
    let reconnecting_view = sample_conversation(
        "chat-state-reconnecting",
        banner,
        !online,
        false,
        window,
        cx,
    );
    let error = if restored_error {
        sample_conversation("chat-state-error-loaded", None, false, false, window, cx)
    } else {
        let retry = progress.clone();
        vec![
            div()
                .flex()
                .min_h_0()
                .flex_1()
                .flex_col()
                .child(
                    ChatEmptyState::new(
                        IconName::CircleAlert,
                        "Couldn’t load the conversation",
                        "Your draft is safe. Try loading the messages again.",
                    )
                    .child(
                        Button::new("chat-state-error-retry")
                            .variant(ButtonVariant::Outline)
                            .size(ButtonSize::Sm)
                            .loading(retrying)
                            .label("Try again")
                            .on_click(move |_, window, cx| {
                                retry.update(cx, |p, cx| {
                                    p.retrying = true;
                                    cx.notify();
                                });
                                let weak = retry.downgrade();
                                window
                                    .spawn(cx, async move |cx| {
                                        cx.background_executor()
                                            .timer(Duration::from_millis(1000))
                                            .await;
                                        weak.update(cx, |p, cx| {
                                            p.restored_error = true;
                                            cx.notify();
                                        })
                                        .ok();
                                    })
                                    .detach();
                            }),
                    ),
                )
                .into_any_element(),
        ]
    };
    let no_access = if restored_access {
        sample_conversation("chat-state-restored", None, false, false, window, cx)
    } else {
        vec![
            div()
                .flex()
                .min_h_0()
                .flex_1()
                .flex_col()
                .child(timeline_state(
                    TimelineScenario::Removed,
                    false,
                    Some(set(|p| p.restored_access = true)),
                    3,
                    cx,
                ))
                .into_any_element(),
        ]
    };

    let tabs = [
        ("loading", "Loading", loading),
        ("empty", "Empty", empty),
        ("reconnecting", "Reconnecting", reconnecting_view),
        ("error", "Error", error),
        ("no-access", "No access", no_access),
    ];
    let mut list = TabsList::new().accessibility_label("Conversation states");
    for (value, label, _) in &tabs {
        list = list.tab(TabsTab::new(*value).label(*label));
    }
    let mut root = Tabs::new("chat-states-tabs")
        .default_value("loading")
        .w_full()
        .items_center()
        .gap(px(24.))
        .list(list);
    for (value, _, content) in tabs {
        root = root.panel(
            TabsPanel::new(value)
                .w_full()
                .max_w(px(448.))
                .child(frame(content, cx)),
        );
    }
    // As abas e a moldura são o trecho medido (`chat-states`); abaixo, os
    // gatilhos da gaveta do demo (`ChatDemo`, em `chat_drawer`).
    div()
        .flex()
        .flex_col()
        .w_full()
        .child(crate::script::measured(
            "chat-states",
            root.into_any_element(),
        ))
        .child(crate::pages::chat_drawer::states_triggers(window, cx))
        .into_any_element()
}
