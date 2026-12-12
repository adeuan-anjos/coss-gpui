//! Página Search Results — extensão do coss-gpui (não existe no coss ui).
//!
//! Prova de que a busca serve a outro app: a mesma lógica (o crate
//! `chat-search`) e os mesmos componentes (`ExpandableSearch`,
//! `SearchResultList`, `ChatHistory::new_at`) que o Zapzap usa, sobre outro
//! conjunto falso: os canais de uma equipe, em inglês, com as conversas de
//! teste da documentação (`mock_chat`). Nada aqui vem do Zapzap.

use std::ops::ControlFlow;
use std::sync::Arc;
use std::time::Duration;

use chat_search::{
    ChatId, ChatInfo, ContactInfo, Filter, MessageRef, Query, SearchResults, SearchRow,
    SearchSource, SearchTarget, Searcher, Section, kind, tag,
};
use coss_gpui::expandable_search::{
    ExpandableSearch, SearchHost, SearchKey, SearchLabels, search_field, search_toggle,
};
use coss_gpui::kit::{
    AppContext as _, Context, Entity, IntoElement, ListAlignment, ListState, ParentElement, Render,
    SharedString, Styled, Task, Window, div, px,
};
use coss_gpui::search_results::{empty_results, reveal};
use coss_gpui::{
    ActiveTheme as _, Avatar, ChatHistory, ConversationRow, HighlightedText, SearchResultList,
    SearchResultRow, Separator,
};

use crate::mock_chat::{self, MockBody, MockSource, PEOPLE};
use crate::page::{Block, Preview};

/// Os canais: nome, servidor, semente da conversa, não lidas.
const CHANNELS: [(&str, &str, u64, bool); 5] = [
    ("#general", "Acme", 11, true),
    ("#design", "Acme", 12, false),
    ("#release", "Acme", 13, true),
    ("#random", "Acme", 14, false),
    ("Maya", "Direct message", 15, false),
];
/// Mensagens por canal.
const MESSAGES: usize = 3_000;
/// Os filtros desta demonstração, na ordem do menu.
const FILTERS: [(&str, Filter); 5] = [
    ("Unread", Filter::Chats(tag::UNREAD)),
    ("Photos", Filter::Messages(kind::PHOTO)),
    ("Links", Filter::Messages(kind::LINK)),
    ("Files", Filter::Messages(kind::DOCUMENT)),
    ("Users", Filter::Users),
];

/// Uma mensagem guardada para a busca (a conversa de teste usa `Rc`, que
/// não vai para a thread da busca).
struct Indexed {
    id: u64,
    timestamp: i64,
    kinds: u32,
    author: &'static str,
    text: String,
}

/// Os canais como a busca os lê.
struct Team {
    channels: Vec<(ChatInfo, Vec<Indexed>)>,
}

/// Hora de uma mensagem: dia e minuto, com o canal adiantando alguns
/// minutos (as últimas atividades diferem).
fn timestamp(channel: usize, day: u32, minute: u32) -> i64 {
    i64::from(day) * 1440 + i64::from(minute) - channel as i64 * 7
}

impl Team {
    fn new() -> Self {
        let channels = CHANNELS
            .iter()
            .enumerate()
            .map(|(c, &(name, server, seed, unread))| {
                let messages: Vec<Indexed> = mock_chat::generate(MESSAGES, seed)
                    .iter()
                    .map(|m| {
                        let (kinds, text) = match &m.body {
                            MockBody::Text(text) => (kind::TEXT, text.to_string()),
                            MockBody::Photo { caption, .. } => (kind::PHOTO, caption.to_string()),
                            MockBody::Video { .. } => (kind::VIDEO, String::new()),
                            MockBody::Sticker { .. } => (kind::STICKER, String::new()),
                            MockBody::Voice { .. } => (kind::AUDIO, String::new()),
                            MockBody::Document { name, .. } => (kind::DOCUMENT, name.to_string()),
                            MockBody::Location { title, .. } => (kind::LOCATION, title.to_string()),
                        };
                        Indexed {
                            id: m.id,
                            timestamp: timestamp(c, m.day, m.minute),
                            kinds,
                            author: PEOPLE[m.author],
                            text,
                        }
                    })
                    .collect();
                let last = messages.last().map_or(0, |m| m.timestamp);
                let info = ChatInfo::new(c as ChatId, name, last)
                    .subtitle(server)
                    .tags(if unread { tag::UNREAD } else { 0 })
                    .tags(if c == 4 { 0 } else { tag::GROUP });
                (info, messages)
            })
            .collect();
        Self { channels }
    }
}

impl SearchSource for Team {
    fn chats(&self) -> Vec<ChatInfo> {
        self.channels.iter().map(|(c, _)| c.clone()).collect()
    }

    fn contacts(&self) -> Vec<ContactInfo> {
        vec![
            ContactInfo::new(1, "Maya Chen")
                .username("maya")
                .detail("Product design")
                .chat(4),
            ContactInfo::new(2, "Jordan Lee")
                .username("jordan")
                .detail("Release manager"),
            ContactInfo::new(3, "Alex Kim")
                .username("alex")
                .detail("On call this week"),
        ]
    }

    fn find_user(&self, username: &str) -> Result<Option<ContactInfo>, String> {
        Ok((username == "sam.rivera").then(|| {
            ContactInfo::new(9, "Sam Rivera")
                .username("sam.rivera")
                .detail("Not in your workspace")
        }))
    }

    fn scan(&self, chat: ChatId, visit: &mut dyn FnMut(MessageRef<'_>) -> ControlFlow<()>) {
        let Some((_, messages)) = self.channels.get(chat as usize) else {
            return;
        };
        for m in messages.iter().rev() {
            let message = MessageRef::new(m.id, m.timestamp, m.kinds, &m.text).author(m.author);
            if visit(message).is_break() {
                return;
            }
        }
    }
}

/// A data de um resultado: "Day N · H:MM".
fn when(timestamp: i64, channel: ChatId) -> SharedString {
    let t = timestamp + channel as i64 * 7;
    format!("Day {} · {}:{:02}", t / 1440 + 1, (t % 1440) / 60, t % 60).into()
}

struct Demo {
    search: ExpandableSearch,
    searcher: Searcher,
    results: SearchResults,
    list: ListState,
    /// O canal aberto e o histórico dele.
    open: Option<(ChatId, Entity<ChatHistory<MockSource>>)>,
    task: Option<Task<()>>,
}

impl SearchHost for Demo {
    fn search_mut(&mut self) -> &mut ExpandableSearch {
        &mut self.search
    }

    fn search_changed(&mut self, _: &mut Window, cx: &mut Context<Self>) {
        self.run(cx);
    }

    fn search_key(&mut self, key: SearchKey, _: &mut Window, cx: &mut Context<Self>) -> bool {
        if !self.results.is_active() {
            return false;
        }
        let ix = match key {
            SearchKey::Down => self.results.select_next(),
            SearchKey::Up => self.results.select_prev(),
            SearchKey::Enter => {
                if let Some(target) = self.results.activate() {
                    self.open_target(target, cx);
                }
                self.results.selected_index()
            }
        };
        if let Some(ix) = ix {
            reveal(&self.list, ix);
        }
        cx.notify();
        true
    }
}

impl Demo {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let search = ExpandableSearch::new(
            "team-search",
            SearchLabels {
                search: "Search".into(),
                close: "Close search".into(),
                filter: "Filter".into(),
                options: "Search in".into(),
                clear: "Clear filters".into(),
            },
            FILTERS.iter().map(|(label, _)| (*label).into()).collect(),
            320.,
            6.,
            window,
            cx,
        );
        // "Users" is another search (the server): it only applies alone.
        let mut search = search;
        search.set_exclusive(vec![FILTERS.len() - 1]);
        cx.observe(search.query(), |demo: &mut Demo, _, cx| demo.run(cx))
            .detach();
        Self {
            search,
            searcher: Searcher::new(Arc::new(Team::new())),
            results: SearchResults::new(),
            list: ListState::new(0, ListAlignment::Top, px(200.)),
            open: None,
            task: None,
        }
    }

    /// A consulta do campo e do filtro; uma nova cancela a anterior.
    fn run(&mut self, cx: &mut Context<Self>) {
        let query =
            Query::text(self.search.query().read(cx).value().to_string()).filter(Filter::combine(
                &self
                    .search
                    .filters()
                    .iter()
                    .map(|&ix| FILTERS[ix].1)
                    .collect::<Vec<_>>(),
            ));
        if !self.search.is_open() || query.is_empty() {
            self.searcher.cancel();
            self.task = None;
            self.results.clear();
            self.list.reset(0);
            cx.notify();
            return;
        }
        if self.results.is_active() && *self.results.query() == query {
            return;
        }
        let updates = self.searcher.search(query.clone());
        self.results.begin(updates.generation(), query);
        self.list.reset(self.results.rows().len());
        self.task = Some(cx.spawn(async move |demo, cx| {
            while let Ok(update) = updates.recv().await {
                let alive = demo.update(cx, |demo, cx| {
                    // Só o trecho que mudou: a lista não pula para o topo.
                    if let Some(change) = demo.results.apply(update) {
                        demo.list.splice(change.range, change.count);
                        cx.notify();
                    }
                });
                if alive.is_err() {
                    break;
                }
            }
        }));
        cx.notify();
    }

    fn open_target(&mut self, target: SearchTarget, cx: &mut Context<Self>) {
        let (channel, message) = match target {
            SearchTarget::Chat(id) => (id, None),
            SearchTarget::Message { chat, id } => (chat, Some(id)),
            SearchTarget::Contact {
                chat: Some(chat), ..
            } => (chat, None),
            SearchTarget::Contact { chat: None, .. } => return,
        };
        let seed = CHANNELS[channel as usize].2;
        let source = MockSource::with_seed(MESSAGES, seed, Duration::from_millis(60));
        match (&self.open, message) {
            (Some((open, history)), Some(id)) if *open == channel => {
                history.update(cx, |h, cx| {
                    h.reveal(id, cx);
                });
            }
            (Some((open, _)), None) if *open == channel => {}
            (_, Some(id)) => {
                self.open = Some((channel, cx.new(|cx| ChatHistory::new_at(source, id, cx))));
            }
            (_, None) => {
                self.open = Some((channel, cx.new(|cx| ChatHistory::new(source, cx))));
            }
        }
        cx.notify();
    }

    fn row(&mut self, ix: usize, cx: &mut Context<Self>) -> SearchResultRow {
        let selected = self.results.selected_index() == Some(ix);
        let Some(row) = self.results.rows().get(ix).copied() else {
            return SearchResultRow::Header(SharedString::default());
        };
        let entity = cx.entity().downgrade();
        // O alvo desta linha neste quadro: um lote pode mudar as posições
        // antes do clique.
        let target = self.results.target(ix);
        let click = move |_: &_, _: &mut Window, cx: &mut coss_gpui::kit::App| {
            let Some(target) = target.clone() else {
                return;
            };
            entity
                .update(cx, |demo, cx| {
                    if demo.results.select_target(&target) {
                        demo.open_target(target, cx);
                    }
                })
                .ok();
        };
        let id = SharedString::from(format!("team-result-{ix}"));
        let muted = cx.theme().muted_foreground;
        let avatar = |name: &str| Avatar::new().size(40.).fallback(Avatar::initials(name));
        let item = match row {
            SearchRow::Header(section) => {
                return SearchResultRow::Header(
                    match section {
                        Section::Chats => "Channels",
                        Section::Contacts => "People",
                        Section::Users => "Users",
                        Section::Messages => "Messages",
                    }
                    .into(),
                );
            }
            SearchRow::Loading => return SearchResultRow::Loading("Searching messages…".into()),
            SearchRow::Chat(i) => {
                let hit = &self.results.chats()[i];
                ConversationRow::new(
                    id,
                    HighlightedText::new(hit.title.text.clone(), hit.title.ranges.clone()).title(),
                )
                .preview(hit.chat.subtitle.clone().unwrap_or_default())
                .item(avatar(&hit.chat.title), muted)
            }
            SearchRow::Contact(i) | SearchRow::User(i) => {
                let hit = if matches!(row, SearchRow::User(_)) {
                    &self.results.users()[i]
                } else {
                    &self.results.contacts()[i]
                };
                ConversationRow::new(
                    id,
                    HighlightedText::new(hit.name.text.clone(), hit.name.ranges.clone()).title(),
                )
                .preview(hit.contact.detail.clone())
                .item(avatar(&hit.contact.name), muted)
            }
            SearchRow::Message(i) => {
                let hit = &self.results.messages()[i];
                let mut snippet =
                    HighlightedText::new(hit.snippet.text.clone(), hit.snippet.ranges.clone());
                if let Some(author) = &hit.author {
                    snippet = snippet.prefix(format!("{author}: "));
                }
                ConversationRow::new(id, hit.chat_title.clone())
                    .time(when(hit.timestamp, hit.chat))
                    .preview(snippet)
                    .item(avatar(&hit.chat_title), muted)
            }
        };
        SearchResultRow::result(item.on_click(click), selected)
    }
}

impl Render for Demo {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = *cx.theme();
        let progress = self.search.progress(window);
        let mut bar = div().relative().w(px(320.)).h(px(40.)).flex_shrink_0();
        if progress > 0. {
            bar = bar.child(search_field(&self.search, progress, cx));
        }
        bar = bar.child(search_toggle(&self.search, cx));
        let left = if self.results.is_active() {
            let rows = cx.processor(|demo: &mut Demo, ix, _, cx| demo.row(ix, cx));
            SearchResultList::new("team-results", &self.list, rows)
                .busy(self.results.is_loading())
                .empty(empty_results(
                    "No results",
                    "No channel, person or message matches your search.",
                ))
                .into_any_element()
        } else {
            let entity = cx.entity().downgrade();
            div()
                .p(px(8.))
                .flex()
                .flex_col()
                .gap(px(4.))
                .children(CHANNELS.iter().enumerate().map(|(c, (name, server, ..))| {
                    let entity = entity.clone();
                    ConversationRow::new(SharedString::from(format!("team-channel-{c}")), *name)
                        .preview(*server)
                        .item(
                            Avatar::new().size(40.).fallback(Avatar::initials(name)),
                            theme.muted_foreground,
                        )
                        .selected(
                            self.open
                                .as_ref()
                                .is_some_and(|(open, _)| *open == c as u64),
                        )
                        .on_click(move |_, _, cx| {
                            entity
                                .update(cx, |demo, cx| {
                                    demo.open_target(SearchTarget::Chat(c as u64), cx)
                                })
                                .ok();
                        })
                }))
                .into_any_element()
        };
        let right = self.open.as_ref().map(|(channel, history)| {
            let rows = history.clone();
            ChatHistory::conversation(
                history,
                "team-history",
                CHANNELS[*channel as usize].0,
                "Jump to latest",
                move |row, window, cx| mock_chat::render_row(&rows, None, row, window, cx),
            )
        });
        div()
            .h(px(420.))
            .w_full()
            .flex()
            .border_1()
            .border_color(theme.border)
            .rounded(px(12.))
            .overflow_hidden()
            .child(
                div()
                    .w(px(320.))
                    .h_full()
                    .flex_shrink_0()
                    .flex()
                    .flex_col()
                    .child(bar)
                    .child(Separator::horizontal())
                    .child(div().flex_1().min_h_0().child(left)),
            )
            .child(Separator::vertical())
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .h_full()
                    .flex()
                    .flex_col()
                    .children(right),
            )
    }
}

const USAGE: &str = r#"// 1. The app says where its data is (SQLite, memory, a server).
impl SearchSource for Workspace {
    fn chats(&self) -> Vec<ChatInfo> { … }            // in list order
    fn contacts(&self) -> Vec<ContactInfo> { … }
    fn find_user(&self, username: &str) -> Result<Option<ContactInfo>, String> { … }
    fn scan(&self, chat: ChatId, visit: &mut dyn FnMut(MessageRef) -> ControlFlow<()>) { … } // newest first
}

// 2. One Searcher (its own thread) and the results the screen shows.
let searcher = Searcher::new(Arc::new(workspace));
let updates = searcher.search(Query::text("deploy").filter(Filter::Messages(kind::LINK)));
results.begin(updates.generation(), query);
while let Ok(update) = updates.recv().await {
    if let Some(change) = results.apply(update) { list.splice(change.range, change.count); }
}

// 3. The list asks for each visible row.
SearchResultList::new("results", &list_state, |ix, _, cx| /* row for results.rows()[ix] */)
    .empty(empty_results("No results", "Nothing matches your search."))

// 4. Open a message thousands of rows away, centered and highlighted.
cx.new(|cx| ChatHistory::new_at(source, message_id, cx));"#;

pub const BLOCKS: &[Block] = &[
    Block::Title {
        title: "Search Results",
        description: "Not part of coss ui. A searchable list of channels, people and messages, with the match highlighted, built from SidebarGroupLabel, Item, Avatar, Empty, Spinner and ScrollArea. The rules live in the `chat-search` crate.",
    },
    Block::Preview(Preview {
        id: "search-results-team",
        width: None,
        code: "SearchResultList::new(\"results\", &list, |ix, _, cx| row(ix, cx))",
        render: |_, window, cx| {
            window
                .use_keyed_state("search-results-team", cx, Demo::new)
                .into_any_element()
        },
    }),
    Block::H2("Usage"),
    Block::Code(USAGE),
    Block::H2("Layout rules"),
    Block::Bullets(&[
        "Section titles are SidebarGroupLabel (32 px, `text-xs font-medium`); rows are the Item of the conversation list (40 px avatar, two 20 px lines) with 4 px between rows and 8 px around the list.",
        "The matched words keep the description size and switch to `font-medium` in the foreground color; the rest of the line stays muted and is cut with an ellipsis.",
        "While the search runs, a Spinner row stays at the end; with nothing found, the Empty state replaces the list.",
        "The keyboard selection is the Item's selected state; Up and Down skip section titles and bring the row into view.",
    ]),
    Block::H2("Behavior"),
    Block::Bullets(&[
        "Typing compares without case or accents and matches the start of words; every word must match.",
        "Messages come newest first, at most 500, and arrive in batches from a background thread; a new query cancels the running one.",
        "One filter at a time, shown as a Badge in the field: click its X or press Backspace in the empty field to remove it.",
        "Users looks up an exact username (here `@sam.rivera`), even outside the workspace.",
        "Clicking a message opens the channel centered on it with the 2 s highlight (`ChatHistory::new_at`, or `reveal` in the open channel).",
    ]),
];
