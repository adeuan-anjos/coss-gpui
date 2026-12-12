//! O demo completo da vitrine do chat, numa gaveta: porte de
//! `apps/ui/registry/default/chat-demo/chat-demo.tsx` (`ChatDemo`,
//! `GroupDetails`), `apps/ui/registry/default/chat-demo/chat-demo-message.tsx`
//! (`ChatDemoMessage`, `ChatDemoMessageBody`),
//! `apps/ui/registry/default/chat-demo/chat-demo-message-info.tsx`
//! (`ChatMessageInfo` numa gaveta aninhada),
//! `apps/ui/registry/default/chat-demo/chat-demo-reply-focus.tsx` (a resposta
//! levantada, com [`ChatReplyPreview`]),
//! `apps/ui/registry/default/chat-demo/chat-demo-receipts.ts` (recibos) e dos
//! dados e cenários de `apps/ui/registry/default/chat-demo/chat-demo-state.ts`.
//! Os gatilhos ficam na página Chat: [`scenario_triggers`] (a fileira de
//! `apps/ui/app/chat/chat-showcase.tsx`) e [`layouts`] (porte de
//! `apps/ui/app/chat/chat-layouts.tsx`, com as abas Drawer, Side panel e
//! Full page).
//!
//! A gaveta é a da direita (`useMediaQuery("md") ? "right" : "bottom"`; a
//! janela é de desktop), `variant="inset"` com o botão de fechar.
//!
//! Classes e onde estão:
//!
//! | Classe | Aqui |
//! |---|---|
//! | `block max-w-full truncate text-start hover:text-foreground` (gatilho dos membros) | `group_details`: linha truncada, cor do texto no hover |
//! | `focus-visible:rounded-sm focus-visible:outline-2 focus-visible:outline-ring focus-visible:outline-offset-2` | **a fazer**: o contorno de foco (o coss-gpui só tem o anel `style::focus_ring`) |
//! | `[--drawer-height:92dvh]` (membros e informações, só embaixo) e `pb-[max(var(--drawer-keyboard-inset,0px),env(safe-area-inset-bottom,0px))] [--drawer-height:100dvh]` (só embaixo) | sem efeito: a gaveta é a da direita |
//! | `max-md:[&_[data-slot=drawer-viewport]]:pt-2` | só abaixo de `md` |
//! | `flex items-start gap-2`, `min-w-0 flex-1 flex-col` (cabeçalhos aninhados) | `nested_header` |
//! | `gap-7` (seções de membros) | `members_drawer` |
//! | `size-4` (ícone do menu de membro) | Not ported: o menu de moderação |
//! | `relative min-h-0 overflow-clip p-0 pt-0!` (o painel) e `flex min-h-0 flex-1 flex-col` | `DrawerPanel::scrollable(false)` com o estilo do painel |
//! | `min-h-full`, `justify-center` (estados sem conversa) | `content_style` da conversa |
//! | `not-first:mt-4 gap-4 first:pt-4` (dias) | `mt(16)` a partir do segundo, `pt(16)` no primeiro |
//! | `first:mt-0` (divisória de não lidas no começo do dia) | `my(0)` em cima quando é a primeira |
//! | `pt-3`, `pt-1`, `pt-5` (entre mensagens) | `entry_padding` |
//! | `ps-9` (digitando) | `pl(36)` com `pt(20)` |
//! | `items-center sm:justify-center` (rodapé de quem não entrou), `gap-1.5`, `mt-0.5`, `size-3.5` | `join_footer` |
//! | `h-auto shrink-0 justify-start gap-3 rounded-none border-border/60 border-x-0 border-y bg-muted/72 px-5 py-2.5 sm:h-auto`, `size-3.5 text-muted-foreground`, `gap-0.5`, `font-medium text-[.625rem]`, `font-normal text-xs`, `size-3` | [`ChatPinnedMessage`] (registro de conversão em `src/chat/chat_pinned_message.rs`) |
//! | `size-7 text-[.625rem]` (`ChatMemberAvatar`) | `member_avatar(…, 28., 10., …)` |
//! | `text-xs italic opacity-65` ("Forwarded") | [`ChatForwardedLabel`] |
//! | `flex max-h-48 flex-col overflow-y-auto overscroll-contain`, `items-center gap-2 px-1.5 py-1 leading-5`, `size-5 text-[.5625rem]`, `min-w-0 flex-1 truncate` | [`crate::pages::chat_demo::reactors`] |
//! | `size-2.5` (alfinete do rodapé) | `pin_icon` |
//! | `gap-1 px-1 py-2 text-muted-foreground`, `size-3 opacity-80` | Not ported: a mensagem apagada (apagar pede o AlertDialog) |
//! | `size-3.5`, `text-sky-600 dark:text-sky-400`, `text-muted-foreground`, `text-xs tabular-nums` (informações) | `info_drawer` |
//!
//! Not ported (peças que esses arquivos importam ou usam): AlertDialog
//! (`alert-dialog.tsx`: confirmar apagar mensagem, remover, banir e sair do
//! chat; sem ele, esses itens não aparecem), o menu de moderação dos membros
//! (Mute pede o ícone `mic-off`, que ainda não está no conjunto),
//! `use-media-query.ts` (a janela é de desktop: gaveta à
//! direita), a animação de entrada das mensagens (`animateEntrance`, mola com
//! escala), a rolagem até a mensagem citada (`scrollIntoView`) e o `:emoji:`
//! do compositor (`chat-demo-emoji.ts`).

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;
use std::time::Duration;

use coss_gpui::kit::base::PopupReference;
use coss_gpui::kit::{
    AnyElement, App, AppContext as _, ClipboardItem, Context, ElementId, Entity, EntityId,
    FocusHandle, InteractiveElement as _, IntoElement, ParentElement as _, SharedString,
    StatefulInteractiveElement as _, Styled as _, Window, div, prelude::FluentBuilder as _, px,
    rgb,
};
use coss_gpui::{
    ActiveTheme as _, Badge, BadgeVariant, Button, ButtonSize, ButtonVariant,
    ChatCollapsibleMessage, ChatConversation, ChatDatePill, ChatDeliveryIndicator,
    ChatForwardedLabel, ChatMemberEntry, ChatMemberSection, ChatMessage, ChatMessageActionToolbar,
    ChatMessageBubble, ChatMessageInfo, ChatMessageInfoGroup, ChatMessageText, ChatPinnedMessage,
    ChatReactionChip, ChatReactionPicker, ChatReplyDismissal, ChatReplyPreview, ChatReplyReference,
    ChatReplyTarget, ChatScroll, ChatSide, ChatStatusBar, ChatTypingIndicator, ChatUnreadDivider,
    DeliveryStatus, Drawer, DrawerChangeReason, DrawerClose, DrawerDescription, DrawerFooter,
    DrawerFooterVariant, DrawerHandle, DrawerHeader, DrawerPanel, DrawerPopup, DrawerPosition,
    DrawerTitle, DrawerTrigger, DrawerVariant, Icon, IconName, MenuItem,
};

use crate::app::DocsApp;
use crate::pages::chat_demo::{
    Member, TimelineScenario, chat_emoji, composer_state, demo_composer_notice, member_avatar,
    mention_handles, reactors, timeline_state,
};

/// `onJump(id)`: leva à mensagem citada.
type JumpHandler = Rc<dyn Fn(u64, &mut Window, &mut App)>;

// --------------------------------------------------------------- cenários

/// `ChatScenario` de `chat-demo-state.ts`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scenario {
    Conversation,
    LongMessage,
    Pinned,
    Typing,
    TypingMultiple,
    Empty,
    Loading,
    Error,
    Offline,
    AccessLost,
    Removed,
    Banned,
    Left,
    Unread,
    Receipts,
    Reconnecting,
}

/// `CHAT_SCENARIOS`: valor e rótulo dos gatilhos.
pub const SCENARIOS: [(Scenario, &str); 15] = [
    (Scenario::Conversation, "Conversation"),
    (Scenario::LongMessage, "Long message"),
    (Scenario::Pinned, "Pinned message"),
    (Scenario::Typing, "Someone typing"),
    (Scenario::TypingMultiple, "Multiple people typing"),
    (Scenario::Empty, "First message"),
    (Scenario::Loading, "Loading conversation"),
    (Scenario::Error, "History error"),
    (Scenario::Offline, "Disconnected"),
    (Scenario::AccessLost, "Access lost"),
    (Scenario::Removed, "Removed from chat"),
    (Scenario::Banned, "Banned from chat"),
    (Scenario::Left, "Left chat"),
    (Scenario::Unread, "Unread messages"),
    (Scenario::Receipts, "Delivery & retry"),
];

#[derive(Clone)]
struct Reaction {
    emoji: SharedString,
    members: Vec<Member>,
}

/// `ChatReceipt`.
#[derive(Clone)]
struct Receipt {
    member: Member,
    delivered_at: Option<SharedString>,
    read_at: Option<SharedString>,
}

/// `ChatMessage` de `chat-demo-state.ts` (sem `deletedReason`: apagar pede o
/// AlertDialog, Not ported).
#[derive(Clone)]
struct DemoMessage {
    id: u64,
    author: Member,
    text: SharedString,
    date: &'static str,
    time: SharedString,
    reply_to: Option<u64>,
    reactions: Vec<Reaction>,
    forwarded: bool,
    receipts: Option<Vec<Receipt>>,
    delivery: Option<DeliveryStatus>,
}

fn message(id: u64, author: Member, text: &str, date: &'static str, time: &str) -> DemoMessage {
    DemoMessage {
        id,
        author,
        text: SharedString::from(text.to_string()),
        date,
        time: SharedString::from(time.to_string()),
        reply_to: None,
        reactions: Vec::new(),
        forwarded: false,
        receipts: None,
        delivery: None,
    }
}

fn reaction(emoji: &str, members: &[Member]) -> Reaction {
    Reaction {
        emoji: SharedString::from(emoji.to_string()),
        members: members.to_vec(),
    }
}

/// `INITIAL_CHAT_MESSAGES`.
fn initial_messages() -> Vec<DemoMessage> {
    use Member::*;
    const THU: &str = "Thursday, September 10";
    const FRI: &str = "Friday, September 11";
    const TODAY: &str = "Today";
    vec![
        DemoMessage {
            forwarded: true,
            ..message(
                1,
                Maya,
                "The new direction is ready for a first look.",
                THU,
                "10:42",
            )
        },
        message(
            2,
            Maya,
            "Would love your eyes on the little details before we share it.",
            FRI,
            "10:42",
        ),
        DemoMessage {
            reactions: vec![reaction("❤️", &[Maya, Alex])],
            ..message(
                3,
                Jordan,
                "Much calmer. The spacing makes all the difference ✨",
                FRI,
                "10:44",
            )
        },
        DemoMessage {
            delivery: Some(DeliveryStatus::Read),
            ..message(
                4,
                You,
                "Agreed. Everything has a little more room to breathe.",
                TODAY,
                "10:46",
            )
        },
        message(
            5,
            Alex,
            "Quick walkthrough at 2? @You would love your take on the final flow.",
            TODAY,
            "10:48",
        ),
        DemoMessage {
            reply_to: Some(5),
            reactions: vec![reaction("👍", &[Jordan])],
            receipts: Some(vec![
                Receipt {
                    member: Maya,
                    delivered_at: Some("10:49".into()),
                    read_at: Some("10:50".into()),
                },
                Receipt {
                    member: Jordan,
                    delivered_at: Some("10:49".into()),
                    read_at: None,
                },
                Receipt {
                    member: Alex,
                    delivered_at: None,
                    read_at: None,
                },
            ]),
            ..message(6, You, "Sounds good — see you then.", TODAY, "10:49")
        },
        message(7, Maya, "Perfect. I’ll bring the coffee ☕", TODAY, "10:50"),
        DemoMessage {
            reply_to: Some(6),
            ..message(
                9,
                Jordan,
                "See you at two. I’ll bring the notes.",
                TODAY,
                "10:51",
            )
        },
    ]
}

/// `LONG_CHAT_MESSAGE`.
const LONG_TEXT: &str = "I wrote down the full walkthrough so everyone can review it before we meet. First, we’ll look at the event page as a guest and make sure the date, location, and group details are easy to find. Then we’ll open the chat and check that the conversation feels useful without taking over the page.\n\nAfter that, let’s try a few everyday situations: catching up on older messages, replying to a specific note, mentioning someone, and finding a pinned update. I’d also like us to check what happens when several people are typing and when a message takes a moment to send.\n\nFinally, we should look at the narrow layout together. The drawer needs to leave enough room for actions beside each bubble, keep the composer comfortable to use, and make long notes like this one easy to skim. If anything feels crowded, we can simplify it before sharing the pattern with other teams.\n\nOne more thing for the review: please try the same conversation with a few messages arriving while the drawer is open. We should check whether the reading position stays predictable, whether the latest message control is easy to find, and whether the date markers still make sense as we move through older parts of the conversation. If you notice any confusing transitions, leave a note so we can refine the behavior before this pattern is reused elsewhere in the app.";

/// `getScenarioMessages`.
fn scenario_messages(scenario: Scenario) -> Vec<DemoMessage> {
    use Scenario::*;
    match scenario {
        Empty | Loading | Error | AccessLost | Removed | Banned | Left => Vec::new(),
        LongMessage => {
            let mut out = initial_messages();
            out.push(message(8, Member::Maya, LONG_TEXT, "Today", "10:52"));
            out
        }
        Receipts => {
            let mut out = initial_messages();
            out.truncate(1);
            let texts = [
                "Sending the latest update…",
                "The notes are on their way.",
                "The group has received the notes.",
                "Ready for our next review.",
                "Shall we meet at two?",
            ];
            let statuses = [
                DeliveryStatus::Sending,
                DeliveryStatus::Sent,
                DeliveryStatus::Delivered,
                DeliveryStatus::Read,
                DeliveryStatus::Failed,
            ];
            for (ix, (text, status)) in texts.iter().zip(statuses).enumerate() {
                out.push(DemoMessage {
                    delivery: Some(status),
                    ..message(20 + ix as u64, Member::You, text, "Today", "10:51")
                });
            }
            out
        }
        _ => initial_messages(),
    }
}

/// `getTypingLabel`.
fn typing_label(members: &[Member]) -> String {
    match members {
        [] => String::new(),
        [one] => format!("{} is typing", one.handle()),
        [one, two] => format!("{} and {} are typing", one.handle(), two.handle()),
        [one, rest @ ..] => format!("{} and {} others are typing", one.handle(), rest.len()),
    }
}

/// `getMessageReceipts`.
fn receipts(message: &DemoMessage, recipients: &[Member]) -> Vec<Receipt> {
    recipients
        .iter()
        .map(|&member| match &message.receipts {
            Some(list) => list
                .iter()
                .find(|r| r.member == member)
                .cloned()
                .unwrap_or(Receipt {
                    member,
                    delivered_at: None,
                    read_at: None,
                }),
            None => {
                let delivered = matches!(
                    message.delivery,
                    Some(DeliveryStatus::Delivered | DeliveryStatus::Read)
                );
                let read = message.delivery == Some(DeliveryStatus::Read);
                Receipt {
                    member,
                    delivered_at: delivered.then(|| message.time.clone()),
                    read_at: read.then(|| message.time.clone()),
                }
            }
        })
        .collect()
}

/// `getMessageDelivery`.
fn delivery(message: &DemoMessage, recipients: &[Member]) -> DeliveryStatus {
    if let Some(status @ (DeliveryStatus::Sending | DeliveryStatus::Failed)) = message.delivery {
        return status;
    }
    let list = receipts(message, recipients);
    if !list.is_empty() && list.iter().all(|r| r.read_at.is_some()) {
        return DeliveryStatus::Read;
    }
    if !list.is_empty()
        && list
            .iter()
            .all(|r| r.delivered_at.is_some() || r.read_at.is_some())
    {
        return DeliveryStatus::Delivered;
    }
    DeliveryStatus::Sent
}

/// `DELIVERY_LABELS`.
fn delivery_label(status: DeliveryStatus) -> &'static str {
    match status {
        DeliveryStatus::Sending => "Sending",
        DeliveryStatus::Sent => "Sent",
        DeliveryStatus::Delivered => "Delivered to everyone",
        DeliveryStatus::Read => "Read by everyone",
        DeliveryStatus::Failed => "Not sent",
    }
}

/// `DEMO_REPLIES`.
const DEMO_REPLIES: [&str; 3] = [
    "Thanks for sharing! I’ll take a look ✨",
    "Love that. Let’s pick it up in the walkthrough.",
    "Noted — I’ll bring this back to the group.",
];

// ------------------------------------------------------------------ estado

#[derive(Clone, Copy)]
struct ReplyFocus {
    message_id: u64,
    target: ChatReplyTarget,
    expanded: bool,
}

/// O estado de `ChatDemo`.
struct DemoState {
    scenario: Scenario,
    joined: bool,
    unread_count: usize,
    unread_from: Option<u64>,
    messages: Vec<DemoMessage>,
    initial_reactions: HashMap<u64, Vec<SharedString>>,
    reply_to: Option<u64>,
    reply_focus: Option<ReplyFocus>,
    dismissal: ChatReplyDismissal,
    pinned: Option<u64>,
    typing: Vec<Member>,
    members: Vec<Member>,
    notice: SharedString,
    highlighted: Option<u64>,
    expanded: HashMap<u64, bool>,
    next_id: u64,
    reply_index: usize,
    info_open: bool,
    info_message: Option<u64>,
    members_open: bool,
    /// Cada mudança de cenário invalida os temporizadores pendentes.
    generation: u64,
    notice_generation: u64,
    highlight_generation: u64,
}

impl DemoState {
    fn new() -> Self {
        let messages = initial_messages();
        Self {
            scenario: Scenario::Conversation,
            joined: false,
            unread_count: 0,
            unread_from: None,
            initial_reactions: initial_reactions(&messages),
            messages,
            reply_to: None,
            reply_focus: None,
            dismissal: ChatReplyDismissal::Cancel,
            pinned: None,
            typing: Vec::new(),
            members: vec![Member::Maya, Member::Jordan, Member::Alex, Member::You],
            notice: SharedString::default(),
            highlighted: None,
            expanded: HashMap::new(),
            next_id: 30,
            reply_index: 0,
            info_open: false,
            info_message: None,
            members_open: false,
            generation: 0,
            notice_generation: 0,
            highlight_generation: 0,
        }
    }

    fn others(&self) -> Vec<Member> {
        self.members
            .iter()
            .copied()
            .filter(|m| *m != Member::You)
            .collect()
    }

    /// `changeScenario`.
    fn change_scenario(&mut self, next: Scenario) {
        self.generation += 1;
        self.info_open = false;
        self.members_open = false;
        self.info_message = None;
        self.scenario = next;
        self.joined = false;
        self.messages = scenario_messages(next);
        self.initial_reactions = initial_reactions(&self.messages);
        let others = self.others();
        self.typing = match next {
            Scenario::Typing => others.into_iter().filter(|m| *m == Member::Maya).collect(),
            Scenario::TypingMultiple => others,
            _ => Vec::new(),
        };
        self.reply_to = None;
        self.reply_focus = None;
        self.highlighted = None;
        self.notice = SharedString::default();
        self.pinned = (next == Scenario::Pinned).then_some(5);
        self.next_id = 30;
        self.unread_count = if next == Scenario::Unread { 3 } else { 0 };
        self.unread_from = (next == Scenario::Unread).then_some(5);
        self.expanded.clear();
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

    /// `composerDisabled`.
    fn composer_disabled(&self) -> bool {
        use Scenario::*;
        matches!(
            self.scenario,
            Loading | Error | Offline | Reconnecting | AccessLost | Removed | Banned | Left
        )
    }
}

fn initial_reactions(messages: &[DemoMessage]) -> HashMap<u64, Vec<SharedString>> {
    messages
        .iter()
        .map(|m| (m.id, m.reactions.iter().map(|r| r.emoji.clone()).collect()))
        .collect()
}

/// `window.setTimeout` que some quando o cenário muda.
fn after(
    state: &Entity<DemoState>,
    ms: u64,
    window: &mut Window,
    cx: &mut App,
    f: impl FnOnce(&mut DemoState) + 'static,
) {
    let generation = state.read(cx).generation;
    let weak = state.downgrade();
    window
        .spawn(cx, async move |cx| {
            cx.background_executor()
                .timer(Duration::from_millis(ms))
                .await;
            weak.update(cx, |state, cx| {
                if state.generation == generation {
                    f(state);
                    cx.notify();
                }
            })
            .ok();
        })
        .detach();
}

/// `announce(text)`: o aviso some em 3 s.
fn announce(state: &Entity<DemoState>, text: &str, window: &mut Window, cx: &mut App) {
    let generation = state.update(cx, |s, cx| {
        s.notice = SharedString::from(text.to_string());
        s.notice_generation += 1;
        cx.notify();
        s.notice_generation
    });
    after(state, 3000, window, cx, move |s| {
        if s.notice_generation == generation {
            s.notice = SharedString::default();
        }
    });
}

// ------------------------------------------------------- estado da página

/// A gaveta, o estado e a rolagem do demo: um por página aberta (a mesma
/// gaveta para os gatilhos dos estados e dos layouts).
#[derive(Clone)]
struct Demo {
    view: EntityId,
    drawer: DrawerHandle,
    state: Entity<DemoState>,
    scroll: ChatScroll,
}

thread_local! {
    static DEMO: RefCell<Option<Demo>> = const { RefCell::new(None) };
}

fn demo(window: &mut Window, cx: &mut Context<DocsApp>) -> Demo {
    let view = cx.entity_id();
    if let Some(demo) = DEMO.with(|d| d.borrow().clone())
        && demo.view == view
    {
        return demo;
    }
    let demo = Demo {
        view,
        drawer: DrawerHandle::create(cx),
        state: cx.new(|_| DemoState::new()),
        // Guardada aqui: os gatilhos de outros blocos da página reiniciam a
        // mesma rolagem que a conversa usa.
        scroll: ChatScroll::new(
            ElementId::NamedInteger("chat-demo-scroll".into(), view.as_u64()),
            window,
            cx,
        ),
    };
    DEMO.with(|d| *d.borrow_mut() = Some(demo.clone()));
    // `COSS_DOCS_OPEN=chat-demo-pinned`: a gaveta já aberta no cenário da
    // mensagem fixada (os roteiros do portão clicam a barra).
    if crate::pages::util::opened("chat-demo-pinned") {
        select(&demo.state, &demo.scroll, Scenario::Pinned, cx);
        let open = demo.drawer.clone();
        window.defer(cx, move |window, cx| open.open(window, cx));
    }
    demo
}

/// `select(scenario)` dos gatilhos.
fn select(state: &Entity<DemoState>, scroll: &ChatScroll, scenario: Scenario, cx: &mut App) {
    state.update(cx, |s, cx| {
        s.change_scenario(scenario);
        cx.notify();
    });
    scroll.reset(scenario != Scenario::Unread);
}

/// `DrawerTrigger` com `onClick={() => select(value)}`.
fn scenario_trigger(
    button: Button,
    scenario: Scenario,
    window: &mut Window,
    cx: &mut Context<DocsApp>,
) -> DrawerTrigger {
    let demo = demo(window, cx);
    let scroll = demo.scroll.clone();
    let state = demo.state.clone();
    DrawerTrigger::new(&demo.drawer, button)
        .on_click(move |_, cx| select(&state, &scroll, scenario, cx))
}

/// Os gatilhos dos cenários abaixo dos estados (`aria-label="Explore drawer
/// states"`, `mt-8 flex flex-wrap justify-center gap-2`): `variant="outline"
/// size="xs"`, todos menos "Conversation".
pub fn scenario_triggers(window: &mut Window, cx: &mut Context<DocsApp>) -> AnyElement {
    let triggers: Vec<AnyElement> = SCENARIOS
        .iter()
        .filter(|(scenario, _)| *scenario != Scenario::Conversation)
        .map(|&(scenario, label)| {
            let id = SharedString::from(format!("chat-demo-trigger-{label}"));
            scenario_trigger(
                Button::new(ElementId::Name(id))
                    .variant(ButtonVariant::Outline)
                    .size(ButtonSize::Xs)
                    .label(label),
                scenario,
                window,
                cx,
            )
            .into_any_element()
        })
        .collect();
    div()
        .mt(px(32.)) // mt-8
        // gpui: a largura do `container` do site a 1414 px (1366 px), centrada
        // na moldura; a documentação recorta o que passa da coluna.
        .w(px(1366.))
        .flex_shrink_0()
        .flex()
        .flex_wrap()
        .justify_center()
        .gap(px(8.))
        .children(triggers)
        .into_any_element()
}

/// O botão "Open a real drawer" de `ChatLayouts` (`onOpenDrawer={() =>
/// select("conversation")}`).
pub fn open_real_drawer(window: &mut Window, cx: &mut Context<DocsApp>) -> AnyElement {
    scenario_trigger(
        Button::new("chat-layouts-open")
            .variant(ButtonVariant::Outline)
            .label("Open a real drawer")
            .icon(IconName::ArrowUpRight),
        Scenario::Conversation,
        window,
        cx,
    )
    .into_any_element()
}

// ------------------------------------------------------------- a gaveta

/// `ChatDemo`: a gaveta com a conversa. Desenhe uma vez na página (a
/// camada aparece por cima de tudo quando algum gatilho a abre).
pub fn chat_demo(window: &mut Window, cx: &mut Context<DocsApp>) -> AnyElement {
    let demo = demo(window, cx);
    let scroll = demo.scroll.clone();
    let state = demo.state.clone();
    let change = state.clone();
    let complete = state.clone();
    Drawer::new(&demo.drawer)
        .position(DrawerPosition::Right)
        .on_open_change(move |open, details, _, cx| {
            // Escape com uma resposta em andamento cancela a resposta.
            if !open
                && details.reason == DrawerChangeReason::EscapeKey
                && change.read(cx).reply_to.is_some()
            {
                details.cancel();
                change.update(cx, |s, cx| {
                    s.dismissal = ChatReplyDismissal::Cancel;
                    s.reply_to = None;
                    cx.notify();
                });
                return;
            }
            if !open {
                change.update(cx, |s, cx| {
                    s.highlighted = None;
                    s.info_open = false;
                    s.members_open = false;
                    cx.notify();
                });
            }
        })
        .on_open_change_complete(move |open, _, cx| {
            if open {
                return;
            }
            complete.update(cx, |s, cx| {
                s.reply_to = None;
                s.reply_focus = None;
                cx.notify();
            });
        })
        .popup(move |_, window, cx| popup(&state, &scroll, window, cx))
        .into_any_element()
}

fn popup(
    state: &Entity<DemoState>,
    scroll: &ChatScroll,
    window: &mut Window,
    cx: &mut App,
) -> DrawerPopup {
    let theme = *cx.theme();
    let s = state.read(cx);
    let scenario = s.scenario;
    let joined = s.joined;
    let notice = (!s.notice.is_empty()).then(|| s.notice.clone());
    let disabled = s.composer_disabled();
    let replying = s
        .reply_to
        .and_then(|r| s.messages.iter().find(|m| m.id == r))
        .map(|m| m.author);
    let pinned = s
        .pinned
        .and_then(|id| s.messages.iter().find(|m| m.id == id))
        .map(|m| (m.id, m.text.clone()));

    let description: AnyElement = match scenario {
        Scenario::Removed => "You were removed from this chat".into_any_element(),
        Scenario::Banned => "You were banned from this chat".into_any_element(),
        Scenario::Left => "You left this chat".into_any_element(),
        _ => group_details(state, window, cx),
    };
    let mut popup = DrawerPopup::new()
        .variant(DrawerVariant::Inset)
        .show_close_button(true)
        .header(
            DrawerHeader::new()
                .child(DrawerTitle::new("The studio"))
                .child(DrawerDescription::new(description)),
        );
    // `pinnedMessage && !pinnedMessage.deletedReason` (apagar: Not ported).
    if let Some((target, text)) = pinned {
        let jump = jump_handler(state);
        popup = popup.child(
            ChatPinnedMessage::new("chat-demo-pinned", text)
                .on_click(move |window, cx| jump(target, window, cx)),
        );
    }
    if matches!(scenario, Scenario::Offline | Scenario::Reconnecting) {
        let reconnect = state.clone();
        let reconnecting = scenario == Scenario::Reconnecting;
        popup = popup.child(
            ChatStatusBar::new(
                if reconnecting {
                    "Reconnecting…"
                } else {
                    "You’re offline"
                },
                "Your draft is saved here. Sending will resume when connected.",
            )
            .action(
                Button::new("chat-demo-reconnect")
                    .variant(ButtonVariant::Outline)
                    .size(ButtonSize::Xs)
                    .loading(reconnecting)
                    .label("Reconnect")
                    .on_click(move |_, window, cx| {
                        reconnect.update(cx, |s, cx| {
                            s.scenario = Scenario::Reconnecting;
                            cx.notify();
                        });
                        let done = reconnect.clone();
                        after(&reconnect, 1200, window, cx, |s| {
                            s.scenario = Scenario::Conversation;
                        });
                        let weak = done.downgrade();
                        window
                            .spawn(cx, async move |cx| {
                                cx.background_executor()
                                    .timer(Duration::from_millis(1200))
                                    .await;
                                cx.update(|window, cx| {
                                    if let Some(state) = weak.upgrade() {
                                        announce(&state, "Connected", window, cx);
                                    }
                                })
                                .ok();
                            })
                            .detach();
                    }),
            ),
        );
    }
    popup = popup.panel(
        DrawerPanel::new("chat-demo-panel")
            .scrollable(false)
            .relative()
            .flex()
            .min_h_0()
            .flex_1()
            .flex_col()
            .overflow_hidden() // overflow-clip
            .p(px(0.)) // p-0
            .pt(px(0.)) // pt-0!
            .child(conversation(state, scroll, window, cx)),
    );
    if scenario == Scenario::Empty && !joined {
        popup = popup.footer(join_footer(cx));
    }
    let hidden = matches!(
        scenario,
        Scenario::Removed
            | Scenario::Banned
            | Scenario::Left
            | Scenario::Error
            | Scenario::AccessLost
    ) || (scenario == Scenario::Empty && !joined);
    if !hidden {
        let send_state = state.clone();
        let send_scroll = scroll.clone();
        popup = popup.child(demo_composer_notice(
            "chat-demo-composer".into(),
            match replying {
                Some(author) => SharedString::from(format!("Reply to {}…", author.name())),
                None => "Message the group…".into(),
            },
            disabled,
            false,
            theme.popover,
            notice,
            Rc::new(move |text, window, cx| send(&send_state, &send_scroll, text, window, cx)),
            window,
            cx,
        ));
    }
    popup.child(info_drawer(state, window, cx))
}

/// O rodapé de quem ainda não entrou (`variant="bare"` com `items-center
/// text-muted-foreground text-xs sm:justify-center`).
fn join_footer(cx: &App) -> DrawerFooter {
    let muted = cx.theme().muted_foreground;
    let line = |icon: IconName, text: &'static str| {
        div()
            .flex()
            .items_start()
            .gap(px(8.))
            .child(
                div()
                    .mt(px(2.)) // mt-0.5
                    .flex_shrink_0()
                    .child(Icon::new(icon).size(14.).color(muted)), // size-3.5
            )
            .child(text)
    };
    DrawerFooter::new()
        .variant(DrawerFooterVariant::Bare)
        .items_center()
        .justify_center()
        .text_color(muted)
        .text_size(px(12.)) // text-xs
        .line_height(px(16.))
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(6.)) // gap-1.5
                .child(line(
                    IconName::Lock,
                    "Only members can see this chat and who’s in it.",
                ))
                .child(line(
                    IconName::LogOut,
                    "Leave any time — your ticket stays valid.",
                )),
        )
}

/// `send`: a mensagem enviada e a resposta da Maya em 1,8 s.
fn send(
    state: &Entity<DemoState>,
    scroll: &ChatScroll,
    text: SharedString,
    window: &mut Window,
    cx: &mut App,
) {
    if state.read(cx).composer_disabled() {
        return;
    }
    let time = {
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        format!("{:02}:{:02}", (now / 3600) % 24, (now / 60) % 60)
    };
    state.update(cx, |s, cx| {
        if matches!(
            s.scenario,
            Scenario::Empty | Scenario::Typing | Scenario::TypingMultiple
        ) {
            s.scenario = Scenario::Conversation;
        }
        let id = s.next_id;
        s.next_id += 1;
        let reply_to = s.reply_to.take();
        s.dismissal = ChatReplyDismissal::Send;
        s.messages.push(DemoMessage {
            reply_to,
            ..message(id, Member::You, &text, "Today", &time)
        });
        s.typing = vec![Member::Maya];
        cx.notify();
    });
    scroll.set_at_bottom(true);
    let at_bottom = scroll.clone();
    after(state, 1800, window, cx, move |s| {
        let id = s.next_id;
        s.next_id += 1;
        let reply = DEMO_REPLIES[s.reply_index % DEMO_REPLIES.len()];
        s.reply_index += 1;
        if !at_bottom.at_bottom() {
            s.unread_count += 1;
            s.unread_from.get_or_insert(id);
        }
        for m in &mut s.messages {
            if m.author == Member::You
                && !matches!(
                    m.delivery,
                    Some(DeliveryStatus::Failed | DeliveryStatus::Sending)
                )
            {
                m.delivery = Some(DeliveryStatus::Read);
                m.receipts = None;
            }
        }
        s.messages
            .push(message(id, Member::Maya, reply, "Today", &time));
        s.typing.clear();
    });
}

/// `GroupDetails`: o gatilho com os nomes e a gaveta dos membros.
fn group_details(state: &Entity<DemoState>, window: &mut Window, cx: &mut App) -> AnyElement {
    let theme = *cx.theme();
    let s = state.read(cx);
    let names: Vec<&str> = s.members.iter().map(|m| m.name()).collect();
    let preview = names.iter().take(3).copied().collect::<Vec<_>>().join(", ");
    let label = format!(
        "{preview}{}",
        if names.len() > 3 { " and others" } else { "" }
    );
    let all = names.join(", ");
    let members_open = s.members_open;
    let members = s.members.clone();
    let handle = DrawerHandle::new("chat-demo-members", window, cx);
    let focus: FocusHandle = window
        .use_keyed_state("chat-demo-members-trigger-focus", cx, |_, cx| {
            cx.focus_handle().tab_stop(true)
        })
        .read(cx)
        .clone();
    let open = state.clone();
    let key_open = state.clone();
    let change = state.clone();
    // O gatilho: `<button>` sem estilo de botão (`block max-w-full truncate
    // text-start hover:text-foreground`).
    let trigger = div()
        .id("chat-demo-members-trigger")
        .track_focus(&focus)
        .aria_label(format!("View group members: {all}"))
        .max_w_full()
        .truncate()
        .cursor_pointer()
        .hover(move |style| style.text_color(theme.foreground))
        .on_click(move |_, _, cx| {
            open.update(cx, |s, cx| {
                s.members_open = true;
                cx.notify();
            })
        })
        .on_key_down(move |event, _, cx| {
            if matches!(event.keystroke.key.as_str(), "enter" | "space") {
                key_open.update(cx, |s, cx| {
                    s.members_open = true;
                    cx.notify();
                });
                cx.stop_propagation();
            }
        })
        .child(label);
    div()
        .flex()
        .min_w_0()
        .child(trigger)
        .child(
            Drawer::new(&handle)
                .position(DrawerPosition::Right)
                .open(members_open)
                .on_open_change(move |open, _, _, cx| {
                    change.update(cx, |s, cx| {
                        s.members_open = open;
                        cx.notify();
                    })
                })
                .popup(move |drawer, _, cx| members_drawer(drawer, &members, cx)),
        )
        .into_any_element()
}

/// O cabeçalho das gavetas aninhadas: voltar, título e descrição (`flex
/// items-start gap-2` e `flex min-w-0 flex-1 flex-col gap-2`).
fn nested_header(
    drawer: &DrawerHandle,
    id: &'static str,
    title: &'static str,
    description: impl Into<SharedString>,
) -> DrawerHeader {
    DrawerHeader::new().child(
        div()
            .flex()
            .items_start()
            .gap(px(8.))
            .child(DrawerClose::new(
                drawer,
                Button::new(id)
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::IconSm)
                    .icon(IconName::ArrowLeft)
                    .accessibility_label("Back to conversation"),
            ))
            .child(
                div()
                    .flex()
                    .min_w_0()
                    .flex_1()
                    .flex_col()
                    .gap(px(8.))
                    .child(DrawerTitle::new(title))
                    .child(DrawerDescription::new(description.into())),
            ),
    )
}

/// A gaveta dos membros de `GroupDetails` (`variant="inset"`).
fn members_drawer(drawer: &DrawerHandle, members: &[Member], cx: &App) -> DrawerPopup {
    let entries = members.iter().map(|&member| {
        let mut entry =
            ChatMemberEntry::new(member.name()).avatar(member_avatar(member, 28., 10., cx));
        if member == Member::You {
            entry = entry.badge(
                Badge::new("chat-demo-member-you")
                    .variant(BadgeVariant::Secondary)
                    .label("You"),
            );
        }
        match member {
            Member::Maya => {
                entry = entry.badge(
                    Badge::new("chat-demo-member-host")
                        .variant(BadgeVariant::Default)
                        .label("Host"),
                )
            }
            Member::Jordan | Member::You => {
                entry = entry.badge(
                    Badge::new(ElementId::Name(
                        format!("chat-demo-member-cohost-{}", member.handle()).into(),
                    ))
                    .variant(BadgeVariant::Default)
                    .label("Co-host"),
                )
            }
            Member::Alex => {}
        }
        entry
    });
    DrawerPopup::new()
        .variant(DrawerVariant::Inset)
        .header(nested_header(
            drawer,
            "chat-demo-members-back",
            "Group members",
            format!("The studio · {} members", members.len()),
        ))
        .panel(
            DrawerPanel::new("chat-demo-members-panel").child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(28.)) // gap-7
                    .child(ChatMemberSection::new(entries)),
            ),
        )
}

/// `ChatMessageInfo` de `chat-demo-message-info.tsx`: a gaveta aninhada com
/// os recibos da mensagem.
fn info_drawer(state: &Entity<DemoState>, window: &mut Window, cx: &mut App) -> AnyElement {
    let s = state.read(cx);
    let open = s.info_open;
    let message = s
        .info_message
        .and_then(|id| s.messages.iter().find(|m| m.id == id))
        .cloned();
    let quoted = message
        .as_ref()
        .and_then(|m| m.reply_to)
        .and_then(|r| s.messages.iter().find(|m| m.id == r))
        .cloned();
    let recipients = s.others();
    let handle = DrawerHandle::new("chat-demo-info", window, cx);
    let change = state.clone();
    Drawer::new(&handle)
        .position(DrawerPosition::Right)
        .open(open && message.is_some())
        .on_open_change(move |open, _, _, cx| {
            change.update(cx, |s, cx| {
                s.info_open = open;
                cx.notify();
            })
        })
        .popup(move |drawer, _, cx| {
            let Some(message) = message.clone() else {
                return DrawerPopup::new();
            };
            let theme = *cx.theme();
            let list = receipts(&message, &recipients);
            let status = delivery(&message, &recipients);
            let sections = [
                ("Read by", IconName::CheckCheck, true),
                ("Delivered to", IconName::CheckCheck, false),
                ("Pending delivery", IconName::Clock, false),
            ];
            let groups = sections
                .iter()
                .enumerate()
                .filter_map(|(ix, &(label, icon, read))| {
                    let members: Vec<ChatMemberEntry> = list
                        .iter()
                        .filter(|r| match ix {
                            0 => r.read_at.is_some(),
                            1 => r.read_at.is_none() && r.delivered_at.is_some(),
                            _ => r.read_at.is_none() && r.delivered_at.is_none(),
                        })
                        .map(|r| {
                            ChatMemberEntry::new(r.member.name())
                                .avatar(member_avatar(r.member, 28., 10., cx))
                                .action(
                                    div()
                                        .text_color(theme.muted_foreground)
                                        .text_size(px(12.)) // text-xs
                                        .line_height(px(16.))
                                        .font_features(coss_gpui::style::tabular_nums())
                                        .child(
                                            r.read_at
                                                .clone()
                                                .or(r.delivered_at.clone())
                                                .unwrap_or("Pending".into()),
                                        ),
                                )
                        })
                        .collect();
                    (!members.is_empty()).then(|| ChatMessageInfoGroup {
                        label: label.into(),
                        // `size-3.5`; `text-sky-600 dark:text-sky-400` em "Read by".
                        icon: Some(
                            Icon::new(icon)
                                .size(14.)
                                .color(if read {
                                    rgb(if theme.is_dark {
                                        coss_gpui::theme::palette::SKY_400
                                    } else {
                                        coss_gpui::theme::palette::SKY_600
                                    })
                                    .into()
                                } else {
                                    theme.muted_foreground
                                })
                                .into_any_element(),
                        ),
                        members,
                    })
                });
            let groups: Vec<ChatMessageInfoGroup> = groups.collect();
            let body = message_body(
                "chat-demo-info",
                &message,
                quoted.as_ref(),
                None,
                Some(false),
            );
            DrawerPopup::new()
                .variant(DrawerVariant::Inset)
                .header(nested_header(
                    drawer,
                    "chat-demo-info-back",
                    "Message info",
                    "The studio",
                ))
                .panel(
                    DrawerPanel::new("chat-demo-info-panel").child(ChatMessageInfo::new(
                        ChatMessageBubble::new("chat-demo-info-bubble", ChatSide::Outgoing)
                            .children(body),
                        [
                            div()
                                .child(format!("{}, {}", message.date, message.time))
                                .into_any_element(),
                            ChatDeliveryIndicator::new(status, delivery_label(status))
                                .into_any_element(),
                        ],
                        groups,
                    )),
                )
        })
        .into_any_element()
}

/// `ChatDemoMessageBody`: "Forwarded", a citação e o texto.
fn message_body(
    prefix: &str,
    message: &DemoMessage,
    quoted: Option<&DemoMessage>,
    on_jump: Option<JumpHandler>,
    focused: Option<bool>,
) -> Vec<AnyElement> {
    let id = message.id;
    let key = |name: &str| ElementId::Name(format!("{prefix}-{name}-{id}").into());
    let side = if message.author == Member::You {
        ChatSide::Outgoing
    } else {
        ChatSide::Incoming
    };
    let mut out = Vec::new();
    if message.forwarded {
        out.push(ChatForwardedLabel::new("Forwarded").into_any_element());
    }
    if let Some(reply_to) = message.reply_to {
        let disabled = quoted.is_none() || on_jump.is_none();
        let jump = on_jump.clone();
        out.push(
            ChatReplyReference::new(
                key("quote"),
                quoted.map_or("Original message", |q| q.author.name()),
                quoted.map_or(SharedString::from("Message unavailable"), |q| {
                    q.text.clone()
                }),
            )
            .disabled(disabled)
            .on_click(move |window, cx| {
                if let Some(jump) = &jump {
                    jump(reply_to, window, cx);
                }
            })
            .into_any_element(),
        );
    }
    let handles = mention_handles();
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
        None => text,
    };
    out.push(text.into_any_element());
    out
}

/// `onJump`: destaca a mensagem citada (ou a fixada) por 420 ms.
fn jump_handler(state: &Entity<DemoState>) -> JumpHandler {
    let state = state.clone();
    Rc::new(move |target, window, cx| {
        let generation = state.update(cx, |s, cx| {
            s.highlighted = Some(target);
            s.highlight_generation += 1;
            cx.notify();
            s.highlight_generation
        });
        after(&state, 420, window, cx, move |s| {
            if s.highlight_generation == generation {
                s.highlighted = None;
            }
        });
    })
}

/// A conversa: estados, dias, mensagens e o "digitando".
fn conversation(
    state: &Entity<DemoState>,
    scroll: &ChatScroll,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let s = state.read(cx);
    let scenario = s.scenario;
    let messages = s.messages.clone();
    let recipients = s.others();
    let typing = s.typing.clone();
    let unread_from = s.unread_from;
    let unread_count = s.unread_count;
    let reply_focus = s.reply_focus;
    let reply_present = s.reply_to.is_some();
    let dismissal = s.dismissal;
    let joined = s.joined;
    let expanded = s.expanded.clone();
    let pinned = s.pinned;
    let highlighted = s.highlighted;
    let initial = s.initial_reactions.clone();
    let reach = state.clone();
    let scroll = scroll
        .clone()
        .paused(reply_focus.is_some())
        .on_reach_end(move |_, cx| {
            reach.update(cx, |s, cx| {
                if s.unread_count != 0 {
                    s.unread_count = 0;
                    cx.notify();
                }
            })
        });
    let composer = composer_state(&"chat-demo-composer".into(), window, cx);
    let bubbles: HashMap<u64, PopupReference> = messages
        .iter()
        .map(|m| {
            let reference = window
                .use_keyed_state(
                    ElementId::NamedInteger("chat-demo-bubble".into(), m.id),
                    cx,
                    |_, _| PopupReference::new(),
                )
                .read(cx)
                .clone();
            (m.id, reference)
        })
        .collect();

    let jump = jump_handler(state);

    // Os dias (`dateGroups`).
    let mut days: Vec<(&'static str, Vec<usize>)> = Vec::new();
    for (ix, m) in messages.iter().enumerate() {
        match days.last_mut() {
            Some((date, entries)) if *date == m.date => entries.push(ix),
            _ => days.push((m.date, vec![ix])),
        }
    }
    let groups: Vec<PopupReference> = days
        .iter()
        .map(|(date, _)| {
            window
                .use_keyed_state(
                    ElementId::Name(format!("chat-demo-day-{date}").into()),
                    cx,
                    |_, _| PopupReference::new(),
                )
                .read(cx)
                .clone()
        })
        .collect();
    let mut day_elements = Vec::new();
    for (day_ix, (date, entries)) in days.iter().enumerate() {
        let mut rows = Vec::new();
        for (entry_ix, &index) in entries.iter().enumerate() {
            let m = &messages[index];
            let previous = index.checked_sub(1).map(|i| &messages[i]);
            let next = messages.get(index + 1);
            let grouped = previous.is_some_and(|p| p.author == m.author && p.date == m.date);
            let group_end = next.is_none_or(|n| n.author != m.author || n.date != m.date);
            let follows_separator = entry_ix == 0 || Some(m.id) == unread_from;
            if Some(m.id) == unread_from {
                rows.push(
                    ChatUnreadDivider::new("New messages")
                        .when(entry_ix == 0, |this| this.mt(px(0.))) // first:mt-0
                        .into_any_element(),
                );
            }
            // `pt-3`, `pt-1`, `pt-5`.
            let pt = if follows_separator {
                0.
            } else if grouped {
                if previous.is_some_and(|p| p.delivery.is_some()) {
                    12.
                } else {
                    4.
                }
            } else {
                20.
            };
            let quoted = m.reply_to.and_then(|r| messages.iter().find(|q| q.id == r));
            rows.push(
                div()
                    .pt(px(pt))
                    .child(demo_message(
                        state,
                        &scroll,
                        &composer,
                        m,
                        quoted,
                        &recipients,
                        grouped,
                        group_end,
                        pinned == Some(m.id),
                        highlighted == Some(m.id),
                        reply_focus.is_some_and(|f| f.message_id == m.id),
                        expanded.get(&m.id).copied().unwrap_or(false),
                        initial.get(&m.id).cloned().unwrap_or_default(),
                        bubbles.get(&m.id).cloned().unwrap_or_default(),
                        jump.clone(),
                        cx,
                    ))
                    .into_any_element(),
            );
        }
        day_elements.push(
            div()
                .relative()
                .flex()
                .flex_col()
                .gap(px(16.)) // gap-4
                .when(day_ix > 0, |this| this.mt(px(16.))) // not-first:mt-4
                .when(day_ix == 0, |this| this.pt(px(16.))) // first:pt-4
                .child(groups[day_ix].measure())
                .child(ChatDatePill::new(*date).sticky(&groups[day_ix]))
                .child(div().flex().flex_col().children(rows))
                .into_any_element(),
        );
    }

    let timeline = match scenario {
        Scenario::Loading => Some(TimelineScenario::Loading),
        Scenario::Empty => Some(TimelineScenario::Empty),
        Scenario::Error => Some(TimelineScenario::Error),
        Scenario::AccessLost => Some(TimelineScenario::AccessLost),
        Scenario::Removed => Some(TimelineScenario::Removed),
        Scenario::Banned => Some(TimelineScenario::Banned),
        Scenario::Left => Some(TimelineScenario::Left),
        _ => None,
    };
    let recover = {
        let state = state.clone();
        let scroll = scroll.clone();
        let composer = composer.clone();
        Rc::new(move |window: &mut Window, cx: &mut App| {
            let scenario = state.read(cx).scenario;
            if scenario == Scenario::Empty {
                // `onJoin`.
                state.update(cx, |s, cx| {
                    s.joined = true;
                    cx.notify();
                });
            } else {
                select(&state, &scroll, Scenario::Conversation, cx);
            }
            if matches!(
                scenario,
                Scenario::Empty | Scenario::Left | Scenario::Removed
            ) {
                let composer = composer.clone();
                window.defer(cx, move |window, cx| {
                    let input = composer.read(cx).input().clone();
                    input.update(cx, |input, cx| input.focus(window, cx));
                });
            }
        }) as Rc<dyn Fn(&mut Window, &mut App)>
    };
    let state_element =
        timeline.map(|t| timeline_state(t, joined, Some(recover), recipients.len(), cx));

    // `cancelReply` e a resposta levantada.
    let overlay = reply_focus.and_then(|focus| {
        let m = messages.iter().find(|m| m.id == focus.message_id)?;
        let own = m.author == Member::You;
        let clear = state.clone();
        let cancel = state.clone();
        let quoted = m.reply_to.and_then(|r| messages.iter().find(|q| q.id == r));
        let mut preview = ChatReplyPreview::new(
            ElementId::NamedInteger("chat-demo-reply".into(), m.id),
            focus.target,
            if own {
                ChatSide::Outgoing
            } else {
                ChatSide::Incoming
            },
            m.author.name(),
            if own {
                SharedString::from("Reply to your message")
            } else {
                format!("Reply to {}", m.author.name()).into()
            },
            "Cancel reply",
        )
        .present(reply_present)
        .dismissal(dismissal)
        .on_cancel(move |_, cx| {
            cancel.update(cx, |s, cx| {
                s.dismissal = ChatReplyDismissal::Cancel;
                s.reply_to = None;
                cx.notify();
            })
        })
        .on_exit_complete(move |_, cx| {
            clear.update(cx, |s, cx| {
                s.reply_focus = None;
                cx.notify();
            })
        })
        .children(message_body(
            "chat-demo-focus",
            m,
            quoted,
            None,
            Some(focus.expanded),
        ));
        if !own {
            preview = preview.avatar(member_avatar(m.author, 28., 10., cx));
        }
        Some(preview)
    });

    let centered = matches!(
        scenario,
        Scenario::Removed | Scenario::Banned | Scenario::Left
    );
    let full = timeline.is_some() && scenario != Scenario::Loading;
    let jump_label = if unread_count > 0 {
        format!(
            "{unread_count} new {}",
            if unread_count == 1 {
                "message"
            } else {
                "messages"
            }
        )
    } else {
        "Jump to latest".to_string()
    };
    ChatConversation::new(
        "chat-demo-conversation",
        &scroll,
        "Conversation messages",
        jump_label,
    )
    .inactive(reply_focus.is_some())
    .when(full, |this| {
        this.content_style(move |style| {
            // flex min-h-full flex-col; com a área cheia (`fill` da
            // ScrollArea), o `min-h-full` é crescer até a altura dela.
            let style = style.flex().min_h_full().flex_col().flex_grow(1.);
            if centered {
                style.justify_center()
            } else {
                style
            }
        })
    })
    .when_some(overlay, |this, overlay| this.overlay(overlay))
    .children(state_element)
    .child(div().children(day_elements))
    .child(
        ChatTypingIndicator::new("chat-demo-typing", typing_label(&typing))
            .visible(!typing.is_empty())
            .pl(px(36.)) // ps-9
            .pt(px(20.)), // pt-5
    )
    .into_any_element()
}

/// `ChatDemoMessage`.
#[allow(clippy::too_many_arguments)]
fn demo_message(
    state: &Entity<DemoState>,
    scroll: &ChatScroll,
    composer: &Entity<coss_gpui::ComposerState>,
    m: &DemoMessage,
    quoted: Option<&DemoMessage>,
    recipients: &[Member],
    grouped: bool,
    group_end: bool,
    pinned: bool,
    highlighted: bool,
    lifted: bool,
    expanded: bool,
    initial_reactions: Vec<SharedString>,
    bubble: PopupReference,
    jump: JumpHandler,
    cx: &App,
) -> ChatMessage {
    let theme = *cx.theme();
    let own = m.author == Member::You;
    let side = if own {
        ChatSide::Outgoing
    } else {
        ChatSide::Incoming
    };
    let id = m.id;
    let key = |part: &str| ElementId::Name(format!("chat-demo-{part}-{id}").into());
    let name = m.author.name();
    let toggle = {
        let state = state.clone();
        Rc::new(move |emoji: SharedString, cx: &mut App| {
            state.update(cx, |s, cx| {
                s.toggle_reaction(id, &emoji);
                cx.notify();
            })
        })
    };
    let picker_toggle = toggle.clone();
    let picker = ChatReactionPicker::new(key("picker"), chat_emoji())
        .selected(
            m.reactions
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
        .on_select(move |emoji, _, cx| picker_toggle(emoji.clone(), cx));
    let reply = {
        let state = state.clone();
        let scroll = scroll.clone();
        let composer = composer.clone();
        let bubble = bubble.clone();
        move |window: &mut Window, cx: &mut App| {
            let Some(target) = ChatReplyTarget::from_reference(&bubble, !grouped) else {
                return;
            };
            scroll.set_at_bottom(false);
            state.update(cx, |s, cx| {
                s.highlighted = None;
                s.dismissal = ChatReplyDismissal::Cancel;
                s.reply_focus = Some(ReplyFocus {
                    message_id: id,
                    target,
                    expanded,
                });
                s.reply_to = Some(id);
                cx.notify();
            });
            let input = composer.read(cx).input().clone();
            input.update(cx, |input, cx| input.focus(window, cx));
        }
    };
    let text = m.text.clone();
    let menu_state = state.clone();
    let toolbar = ChatMessageActionToolbar::new(key("actions"), "Message actions")
        .reaction_picker(move |toolbar| picker.popup_anchor(toolbar))
        .reply(format!("Reply to {name}"), "Reply", reply)
        .menu(
            format!("More actions for {name}'s message"),
            "More actions",
            move |menu| {
                let copy_state = menu_state.clone();
                let pin_state = menu_state.clone();
                let info_state = menu_state.clone();
                let text = text.clone();
                let menu = menu
                    .item(MenuItem::new("Copy text").icon(IconName::Copy).on_click(
                        move |window, cx| {
                            cx.write_to_clipboard(ClipboardItem::new_string(text.to_string()));
                            announce(&copy_state, "Message copied", window, cx);
                        },
                    ))
                    .item(
                        MenuItem::new(if pinned {
                            "Unpin message"
                        } else {
                            "Pin message"
                        })
                        .icon(IconName::Pin)
                        .on_click(move |window, cx| {
                            let was = pin_state.read(cx).pinned == Some(id);
                            pin_state.update(cx, |s, cx| {
                                s.pinned = if was { None } else { Some(id) };
                                cx.notify();
                            });
                            announce(
                                &pin_state,
                                if was {
                                    "Message unpinned"
                                } else {
                                    "Message pinned"
                                },
                                window,
                                cx,
                            );
                        }),
                    );
                if own {
                    menu.item(MenuItem::new("Message info").icon(IconName::Info).on_click(
                        move |_, cx| {
                            info_state.update(cx, |s, cx| {
                                s.info_message = Some(id);
                                s.info_open = true;
                                cx.notify();
                            })
                        },
                    ))
                } else {
                    menu
                }
            },
        );
    let expand_state = state.clone();
    let mut body = message_body("chat-demo-row", m, quoted, Some(jump), None);
    // `open={expanded} onOpenChange={setExpanded}`: o texto é o último item.
    if body.pop().is_some() {
        let handles = mention_handles();
        body.push(
            ChatCollapsibleMessage::new(
                key("row-text"),
                m.text.clone(),
                side,
                "Show more",
                "Show less",
            )
            .render_text(move |text| ChatMessageText::new(text).mentions(handles.clone()))
            .open(expanded)
            .on_open_change(move |open, _, cx| {
                expand_state.update(cx, |s, cx| {
                    s.expanded.insert(id, open);
                    cx.notify();
                })
            })
            .into_any_element(),
        );
    }
    let mut chat = ChatMessage::new(key("message"), side)
        .label(format!("{name}, {} at {}", m.date, m.time))
        .author(name)
        .avatar(member_avatar(m.author, 28., 10., cx)) // size-7 text-[.625rem]
        .grouped(grouped)
        .lifted(lifted)
        .highlighted(highlighted)
        .bubble_reference(bubble)
        .actions(toolbar)
        .children(body);
    if !m.reactions.is_empty() {
        chat = chat.reactions(m.reactions.iter().map(|r| {
            let selected = r.members.contains(&Member::You);
            let count = r.members.len();
            let members = r.members.clone();
            let emoji = r.emoji.clone();
            let toggle = toggle.clone();
            ChatReactionChip::new(
                ElementId::Name(format!("chat-demo-chip-{id}-{}", r.emoji).into()),
                r.emoji.clone(),
                count,
                selected,
            )
            .label(format!(
                "{} {} reaction, {count} {}",
                if selected { "Remove" } else { "Add" },
                r.emoji,
                if count == 1 { "person" } else { "people" }
            ))
            .animate_entrance(!initial_reactions.contains(&r.emoji))
            .popup_align(if own {
                coss_gpui::Align::End
            } else {
                coss_gpui::Align::Start
            })
            .on_click(move |_, cx| toggle(emoji.clone(), cx))
            .reactor_content(
                format!(
                    "{count} {}",
                    if count == 1 { "reaction" } else { "reactions" }
                ),
                move |_, cx| reactors(members.clone(), cx),
            )
            .into_any_element()
        }));
    }
    if group_end || m.delivery.is_some() {
        let mut footer = Vec::new();
        if pinned {
            // `<PinIcon className="size-2.5" aria-label="Pinned" />`.
            footer.push(
                Icon::new(IconName::Pin)
                    .size(10.)
                    .color(theme.muted_foreground)
                    .into_any_element(),
            );
        }
        footer.push(div().child(m.time.clone()).into_any_element());
        if own {
            let status = delivery(m, recipients);
            footer.push(
                ChatDeliveryIndicator::new(status, delivery_label(status)).into_any_element(),
            );
            if m.delivery == Some(DeliveryStatus::Failed) {
                let retry = state.clone();
                footer.push(
                    Button::new(key("retry"))
                        .variant(ButtonVariant::Ghost)
                        .size(ButtonSize::Xs)
                        .label("Retry")
                        .on_click(move |_, window, cx| {
                            retry.update(cx, |s, cx| {
                                if let Some(m) = s.messages.iter_mut().find(|m| m.id == id) {
                                    m.delivery = Some(DeliveryStatus::Sending);
                                }
                                cx.notify();
                            });
                            let done = retry.clone();
                            after(&retry, 1200, window, cx, move |s| {
                                if let Some(m) = s.messages.iter_mut().find(|m| m.id == id) {
                                    m.delivery = Some(DeliveryStatus::Delivered);
                                    m.receipts = None;
                                }
                            });
                            let weak = done.downgrade();
                            window
                                .spawn(cx, async move |cx| {
                                    cx.background_executor()
                                        .timer(Duration::from_millis(1200))
                                        .await;
                                    cx.update(|window, cx| {
                                        if let Some(state) = weak.upgrade() {
                                            announce(&state, "Message delivered", window, cx);
                                        }
                                    })
                                    .ok();
                                })
                                .detach();
                        })
                        .into_any_element(),
                );
            }
        }
        chat = chat.footer(footer);
    }
    chat
}

/// O demo e os gatilhos dos cenários abaixo dos estados.
pub fn states_triggers(window: &mut Window, cx: &mut Context<DocsApp>) -> AnyElement {
    div()
        .flex()
        .justify_center()
        .child(scenario_triggers(window, cx))
        .child(chat_demo(window, cx))
        .into_any_element()
}

/// `AppSidebar` de `chat-layouts.tsx` (`hidden w-40 shrink-0 flex-col
/// gap-3 border-e p-4 sm:flex`).
fn app_sidebar(cx: &App) -> AnyElement {
    let theme = cx.theme();
    let bar = |width: f32| {
        div()
            .h(px(8.)) // h-2
            .w(px(width))
            .rounded_full()
            .bg(theme.muted)
    };
    div()
        .flex()
        .w(px(160.)) // w-40
        .flex_shrink_0()
        .flex_col()
        .gap(px(12.)) // gap-3
        .border_r_1() // border-e
        .border_color(theme.border)
        .p(px(16.)) // p-4
        .child(
            div()
                .mb(px(12.)) // mb-3
                .h(px(10.)) // h-2.5
                .w(px(64.)) // w-16
                .rounded_full()
                .bg(coss_gpui::theme::with_alpha(theme.foreground, 0.16)), // bg-foreground/16
        )
        // w-24, w-20, w-28, w-16, w-22
        .children([96., 80., 112., 64., 88.].map(bar))
        .into_any_element()
}

/// `AppContent` (`flex min-w-0 flex-1 flex-col gap-4 p-6`).
fn app_content(cx: &App) -> AnyElement {
    let theme = cx.theme();
    let tile = || {
        div()
            .rounded(px(14.)) // rounded-xl
            .bg(coss_gpui::theme::with_alpha(theme.muted, 0.72)) // bg-muted/72
    };
    div()
        .flex()
        .min_w_0()
        .flex_1()
        .flex_col()
        .gap(px(16.)) // gap-4
        .p(px(24.)) // p-6
        .child(
            div()
                .h(px(12.)) // h-3
                .w(px(160.)) // w-40
                .rounded_full()
                .bg(coss_gpui::theme::with_alpha(theme.foreground, 0.16)),
        )
        .child(
            div()
                .h(px(8.))
                .w(px(256.)) // w-64
                .max_w_full()
                .rounded_full()
                .bg(theme.muted),
        )
        .child(
            div()
                .mt(px(8.)) // mt-2
                .grid()
                .flex_1()
                .grid_cols(2) // grid-cols-2
                .gap(px(12.)) // gap-3
                .child(tile())
                .child(tile())
                .child(tile().col_span(2)), // col-span-2
        )
        .into_any_element()
}

/// `AppFrame` (`relative flex h-128 overflow-hidden rounded-2xl border
/// bg-background shadow-lg/5`).
fn app_frame(children: Vec<AnyElement>, cx: &App) -> AnyElement {
    let theme = cx.theme();
    div()
        .relative()
        .flex()
        .h(px(512.)) // h-128
        .overflow_hidden()
        .rounded(px(16.)) // rounded-2xl
        .border_1()
        .border_color(theme.border)
        .bg(theme.background)
        .shadow(coss_gpui::style::shadow_lg(0.05))
        .children(children)
        .into_any_element()
}

/// `ChatLayouts`: as abas Drawer, Side panel e Full page e o botão que abre a
/// gaveta de verdade.
pub fn layouts(window: &mut Window, cx: &mut Context<DocsApp>) -> AnyElement {
    use crate::pages::chat_demo::{chat_window, sample_conversation};
    use coss_gpui::{Tabs, TabsList, TabsPanel, TabsTab};
    let theme = *cx.theme();
    let drawer_sample = sample_conversation("chat-layout-drawer", None, false, false, window, cx);
    let panel_sample = sample_conversation("chat-layout-panel", None, false, false, window, cx);
    let page_sample = sample_conversation("chat-layout-page", None, false, false, window, cx);
    let open = open_real_drawer(window, cx);
    let drawer = app_frame(
        vec![
            app_sidebar(cx),
            app_content(cx),
            div()
                .absolute()
                .inset_0()
                .bg(coss_gpui::theme::with_alpha(theme.foreground, 0.04)) // bg-foreground/4
                .into_any_element(),
            // `absolute inset-3 rounded-xl border shadow-lg sm:start-auto sm:w-80`.
            chat_window(drawer_sample, cx)
                .absolute()
                .top(px(12.))
                .bottom(px(12.))
                .right(px(12.))
                .w(px(320.)) // sm:w-80
                .rounded(px(14.))
                .border_1()
                .border_color(theme.border)
                .shadow(coss_gpui::style::shadow_lg(0.1))
                .into_any_element(),
        ],
        cx,
    );
    let panel = app_frame(
        vec![
            app_sidebar(cx),
            // `hidden min-w-0 flex-1 md:flex`.
            div()
                .flex()
                .min_w_0()
                .flex_1()
                .child(app_content(cx))
                .into_any_element(),
            // `w-full border-s md:w-80`.
            chat_window(panel_sample, cx)
                .w(px(320.))
                .border_l_1()
                .border_color(theme.border)
                .into_any_element(),
        ],
        cx,
    );
    let page = app_frame(
        vec![
            app_sidebar(cx),
            chat_window(
                vec![
                    // `mx-auto flex min-h-0 w-full max-w-xl flex-1 flex-col`.
                    div()
                        .mx_auto()
                        .flex()
                        .min_h_0()
                        .w_full()
                        .max_w(px(576.))
                        .flex_1()
                        .flex_col()
                        .children(page_sample)
                        .into_any_element(),
                ],
                cx,
            )
            .flex_1()
            .into_any_element(),
        ],
        cx,
    );
    Tabs::new("chat-layouts-tabs")
        .default_value("drawer")
        .w_full()
        .gap(px(24.)) // gap-6
        .list(
            TabsList::new()
                .accessibility_label("Layouts")
                .tab(TabsTab::new("drawer").label("Drawer"))
                .tab(TabsTab::new("panel").label("Side panel"))
                .tab(TabsTab::new("page").label("Full page"))
                // `flex flex-wrap items-center justify-between gap-4`, com o
                // botão "Open a real drawer".
                .wrap(move |list| {
                    div()
                        .flex()
                        .flex_wrap()
                        .items_center()
                        .justify_between()
                        .gap(px(16.))
                        .child(list)
                        .child(open)
                        .into_any_element()
                }),
        )
        .panel(TabsPanel::new("drawer").child(drawer))
        .panel(TabsPanel::new("panel").child(panel))
        .panel(TabsPanel::new("page").child(page))
        .into_any_element()
}
