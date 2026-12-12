//! O motor: roda as consultas numa thread própria, uma por vez, e entrega os
//! resultados aos poucos.
//!
//! - **Cancelamento:** cada [`Searcher::search`] ganha uma geração; a
//!   anterior para na próxima conferência (a cada conversa e a cada 128
//!   mensagens). Consultas que se acumularam na fila enquanto uma rodava são
//!   puladas: só a última vale.
//! - **Ordem e teto:** mensagens da mais nova para a mais antiga (desempate
//!   pelo id e pela conversa), no máximo `limit`. As conversas são varridas
//!   da mais recente para a mais antiga; com o teto cheio, a conversa mais
//!   antiga que o último resultado é pulada (e todas depois dela), e a
//!   varredura dentro de uma conversa para no primeiro mais antigo (o
//!   `ORDER BY ts DESC LIMIT k` de um banco).
//! - **Aos poucos:** o primeiro acerto sai logo; os seguintes, juntos, a cada
//!   [`FLUSH`]. Acertos que o teto tirou antes de sair não saem.
//! - **Usuários:** [`SearchSource::find_user`] pode ir ao servidor: roda numa
//!   thread à parte, sem segurar a fila.

use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashSet};
use std::ops::ControlFlow;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::sync::{Arc, mpsc};
use std::time::{Duration, Instant};

use crate::text::{Highlighted, Matcher, snippet};
use crate::{
    ChatId, ChatInfo, ContactInfo, Filter, MessageId, Query, Scope, SearchSource, message_kinds,
};

/// De quanto em quanto tempo os acertos acumulados saem.
pub const FLUSH: Duration = Duration::from_millis(16);
/// Teto padrão de mensagens.
pub const LIMIT: usize = 500;
/// De quantas em quantas mensagens o cancelamento é conferido.
pub(crate) const CHECK_EVERY: u32 = 128;

/// Uma conversa cujo título casou.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChatHit {
    pub chat: ChatInfo,
    pub title: Highlighted,
}

/// Um contato (ou usuário) cujo nome ou nome de usuário casou.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ContactHit {
    pub contact: ContactInfo,
    pub name: Highlighted,
}

/// Uma mensagem que casou.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MessageHit {
    pub chat: ChatId,
    pub chat_title: String,
    pub chat_subtitle: Option<String>,
    pub id: MessageId,
    pub timestamp: i64,
    pub author: Option<String>,
    pub kinds: u32,
    pub snippet: Highlighted,
}

impl MessageHit {
    /// A posição na ordem: maior vem antes.
    pub fn rank(&self) -> Rank {
        (self.timestamp, self.id, Reverse(self.chat))
    }
}

/// Ordem das mensagens: hora, depois id, depois a conversa (menor antes).
pub type Rank = (i64, MessageId, Reverse<ChatId>);

/// Um lote de resultados de uma consulta.
#[derive(Clone, Debug, Default)]
pub struct SearchUpdate {
    pub generation: u64,
    /// As conversas que casaram (vêm uma vez, no primeiro lote).
    pub chats: Option<Vec<ChatHit>>,
    /// Os contatos que casaram, fora os das conversas acima (uma vez).
    pub contacts: Option<Vec<ContactHit>>,
    /// O usuário achado pelo nome de usuário (uma vez); `Err` se não deu
    /// para perguntar.
    pub users: Option<Result<Vec<ContactHit>, String>>,
    /// Mensagens novas deste lote (sem ordem; [`crate::SearchResults`]
    /// ordena).
    pub messages: Vec<MessageHit>,
    /// A consulta terminou (o último lote).
    pub done: bool,
    /// Mensagens que a fonte entregou ao motor (as que casam: o
    /// [`crate::SearchSource::scan_matching`] filtra antes).
    pub scanned: u64,
    /// Tempo desde o começo da consulta.
    pub elapsed: Duration,
}

/// Os lotes de uma consulta. Termina (`recv` dá erro) depois do lote com
/// `done`.
pub struct Updates {
    generation: u64,
    rx: async_channel::Receiver<SearchUpdate>,
}

impl Updates {
    pub fn generation(&self) -> u64 {
        self.generation
    }

    pub async fn recv(&self) -> Result<SearchUpdate, async_channel::RecvError> {
        self.rx.recv().await
    }

    pub fn receiver(&self) -> &async_channel::Receiver<SearchUpdate> {
        &self.rx
    }
}

struct Job {
    generation: u64,
    query: Query,
    limit: usize,
    tx: async_channel::Sender<SearchUpdate>,
    started: Instant,
}

/// Roda as consultas sobre uma [`SearchSource`] numa thread própria.
/// Soltar o `Searcher` encerra a thread (depois da consulta em curso, que
/// é cancelada).
pub struct Searcher {
    jobs: Option<mpsc::Sender<Job>>,
    current: Arc<AtomicU64>,
    limit: usize,
}

impl Searcher {
    pub fn new(source: Arc<dyn SearchSource>) -> Self {
        let (jobs, rx) = mpsc::channel::<Job>();
        let current = Arc::new(AtomicU64::new(0));
        let worker = Worker {
            source: source.clone(),
            current: current.clone(),
        };
        std::thread::Builder::new()
            .name("chat-search".into())
            .spawn(move || {
                while let Ok(mut job) = rx.recv() {
                    // Só a mais nova da fila vale (pela geração: duas
                    // threads podem enfileirar fora de ordem).
                    while let Ok(newer) = rx.try_recv() {
                        if newer.generation > job.generation {
                            job = newer;
                        }
                    }
                    worker.run(job);
                }
            })
            .expect("thread da busca");
        Self {
            jobs: Some(jobs),
            current,
            limit: LIMIT,
        }
    }

    /// No máximo `limit` mensagens por consulta (padrão [`LIMIT`]).
    pub fn with_limit(mut self, limit: usize) -> Self {
        self.limit = limit.max(1);
        self
    }

    pub fn limit(&self) -> usize {
        self.limit
    }

    /// Começa `query`, cancelando a anterior. Consulta vazia
    /// ([`Query::is_empty`]) termina logo, sem nada.
    pub fn search(&self, query: Query) -> Updates {
        let generation = self.current.fetch_add(1, Ordering::SeqCst) + 1;
        let (tx, rx) = async_channel::unbounded();
        if let Some(jobs) = &self.jobs {
            jobs.send(Job {
                generation,
                query,
                limit: self.limit,
                tx,
                started: Instant::now(),
            })
            .ok();
        }
        Updates { generation, rx }
    }

    /// Cancela a consulta em curso (fechar a busca).
    pub fn cancel(&self) {
        self.current.fetch_add(1, Ordering::SeqCst);
    }
}

impl Drop for Searcher {
    fn drop(&mut self) {
        self.cancel();
        self.jobs.take();
    }
}

struct Worker {
    source: Arc<dyn SearchSource>,
    current: Arc<AtomicU64>,
}

/// Quantas partes de uma consulta ainda rodam (mensagens e usuários): a
/// última a terminar manda `done`.
struct Parts {
    left: AtomicUsize,
}

impl Parts {
    /// Uma parte terminou; `true` se era a última.
    fn finish(&self) -> bool {
        self.left.fetch_sub(1, Ordering::SeqCst) == 1
    }
}

impl Worker {
    fn run(&self, job: Job) {
        let Job {
            generation,
            query,
            limit,
            tx,
            started,
        } = job;
        let current = self.current.clone();
        let cancelled = move || current.load(Ordering::Relaxed) != generation;
        if cancelled() {
            return;
        }
        let update = move |done: bool| SearchUpdate {
            generation,
            done,
            elapsed: started.elapsed(),
            ..SearchUpdate::default()
        };
        if query.is_empty() {
            tx.send_blocking(update(true)).ok();
            return;
        }
        let matcher = Matcher::new(&query.text);
        let scoped = matches!(query.scope, Scope::Chats(_));
        let in_scope = |chat: &ChatInfo| match &query.scope {
            Scope::All => true,
            Scope::Chats(ids) => ids.contains(&chat.id),
        };
        match query.filter {
            // Usuários são de fora das conversas: dentro de um escopo, nada.
            Filter::Users if scoped => {
                tx.send_blocking(update(true)).ok();
            }
            Filter::Users => {
                // Pergunta ao "servidor" numa thread à parte.
                let parts = Arc::new(Parts {
                    left: AtomicUsize::new(1),
                });
                let source = self.source.clone();
                let text = query.text.clone();
                let tx = tx.clone();
                let cancelled = cancelled.clone();
                let failed = tx.clone();
                let spawned = std::thread::Builder::new()
                    .name("chat-search-user".into())
                    .spawn(move || {
                        if cancelled() {
                            return;
                        }
                        let users = match source.username(&text) {
                            None => Ok(Vec::new()),
                            Some(name) => source.find_user(&name).map(|found| {
                                found
                                    .into_iter()
                                    .map(|contact| ContactHit {
                                        name: Highlighted::plain(contact.name.clone()),
                                        contact,
                                    })
                                    .collect()
                            }),
                        };
                        if cancelled() {
                            return;
                        }
                        let mut u = update(parts.finish());
                        u.users = Some(users);
                        tx.send_blocking(u).ok();
                    });
                if spawned.is_err() {
                    let mut u = update(true);
                    u.users = Some(Err("não deu para procurar o usuário".into()));
                    failed.send_blocking(u).ok();
                }
            }
            Filter::Chats(_) | Filter::Where { messages: 0, .. } => {
                let keep = |chat: &ChatInfo| match query.filter {
                    Filter::Chats(tags) => chat.has(tags),
                    Filter::Where { chats, .. } => chat.has_any(chats),
                    _ => true,
                };
                let chats = self
                    .source
                    .chats()
                    .into_iter()
                    .filter(|chat| keep(chat) && in_scope(chat))
                    .filter_map(|chat| chat_hit(&matcher, chat))
                    .collect();
                let mut u = update(true);
                u.chats = Some(chats);
                tx.send_blocking(u).ok();
            }
            Filter::All | Filter::Messages(_) | Filter::Where { .. } => {
                let chats = self.source.chats();
                let mut first = update(false);
                if !scoped && query.filter == Filter::All {
                    let hits: Vec<ChatHit> = chats
                        .iter()
                        .cloned()
                        .filter_map(|chat| chat_hit(&matcher, chat))
                        .collect();
                    let shown: HashSet<ChatId> = hits.iter().map(|hit| hit.chat.id).collect();
                    first.contacts = Some(
                        self.source
                            .contacts()
                            .into_iter()
                            .filter(|c| c.chat.is_none_or(|chat| !shown.contains(&chat)))
                            .filter_map(|c| contact_hit(&matcher, c))
                            .collect(),
                    );
                    first.chats = Some(hits);
                    tx.send_blocking(first).ok();
                }
                let (kinds, tags) = match query.filter {
                    Filter::Messages(kinds) => (Some(kinds), 0),
                    Filter::Where { chats, messages } => (Some(messages), chats),
                    _ => (None, 0),
                };
                let mut chats: Vec<ChatInfo> = chats
                    .into_iter()
                    .filter(|chat| in_scope(chat) && chat.has_any(tags))
                    .collect();
                let scanned = self.scan_messages(
                    &mut chats,
                    &matcher,
                    kinds,
                    limit,
                    &cancelled,
                    &mut |messages, scanned| {
                        let mut u = update(false);
                        u.messages = messages;
                        u.scanned = scanned;
                        tx.send_blocking(u).is_ok()
                    },
                );
                if cancelled() {
                    return;
                }
                let mut u = update(true);
                u.scanned = scanned;
                tx.send_blocking(u).ok();
            }
        }
    }

    /// Varre as conversas atrás das mensagens. `emit` recebe cada lote (e
    /// devolve `false` se ninguém mais escuta). Devolve quantas mensagens
    /// foram vistas.
    fn scan_messages(
        &self,
        chats: &mut [ChatInfo],
        matcher: &Matcher,
        kinds: Option<u32>,
        limit: usize,
        cancelled: &dyn Fn() -> bool,
        emit: &mut dyn FnMut(Vec<MessageHit>, u64) -> bool,
    ) -> u64 {
        chats.sort_by_key(|chat| Reverse(chat.last_activity));
        let mut heap: BinaryHeap<Reverse<Rank>> = BinaryHeap::new();
        let mut pending: Vec<MessageHit> = Vec::new();
        let mut scanned: u64 = 0;
        let mut sent_any = false;
        let mut last_flush = Instant::now();
        let mut stop = false;
        let mut counter: u32 = 0;
        for chat in chats.iter() {
            if stop || cancelled() {
                break;
            }
            if heap.len() == limit
                && heap
                    .peek()
                    .is_some_and(|Reverse(min)| chat.last_activity < min.0)
            {
                // Esta e as seguintes são mais antigas que tudo o que cabe.
                break;
            }
            self.source
                .scan_matching(chat.id, matcher, kinds, cancelled, &mut |message| {
                    scanned += 1;
                    counter += 1;
                    if counter >= CHECK_EVERY {
                        counter = 0;
                        if cancelled() {
                            stop = true;
                            return ControlFlow::Break(());
                        }
                    }
                    let full = heap.len() == limit;
                    let min = heap.peek().map(|Reverse(min)| *min);
                    if full && min.is_some_and(|min| message.timestamp < min.0) {
                        return ControlFlow::Break(());
                    }
                    let all = message_kinds(&message);
                    if kinds.is_some_and(|k| all & k == 0) {
                        return ControlFlow::Continue(());
                    }
                    let Some(ranges) = matcher.find(message.text) else {
                        return ControlFlow::Continue(());
                    };
                    let rank: Rank = (message.timestamp, message.id, Reverse(chat.id));
                    if full && min.is_some_and(|min| rank <= min) {
                        return ControlFlow::Continue(());
                    }
                    heap.push(Reverse(rank));
                    if heap.len() > limit {
                        heap.pop();
                    }
                    pending.push(MessageHit {
                        chat: chat.id,
                        chat_title: chat.title.clone(),
                        chat_subtitle: chat.subtitle.clone(),
                        id: message.id,
                        timestamp: message.timestamp,
                        author: message.author.map(str::to_owned),
                        kinds: all,
                        snippet: snippet(message.text, &ranges),
                    });
                    // O primeiro acerto e depois um lote a cada `FLUSH`,
                    // mesmo no meio de uma conversa longa.
                    if !sent_any || last_flush.elapsed() >= FLUSH {
                        if !emit(flush(&mut pending, &heap, limit), scanned) {
                            stop = true;
                            return ControlFlow::Break(());
                        }
                        sent_any = true;
                        last_flush = Instant::now();
                    }
                    ControlFlow::Continue(())
                });
            if stop {
                return scanned;
            }
        }
        if !pending.is_empty() && !cancelled() {
            emit(flush(&mut pending, &heap, limit), scanned);
        }
        scanned
    }
}

/// Os acertos acumulados que ainda cabem no teto.
fn flush(
    pending: &mut Vec<MessageHit>,
    heap: &BinaryHeap<Reverse<Rank>>,
    limit: usize,
) -> Vec<MessageHit> {
    let min = (heap.len() == limit)
        .then(|| heap.peek().map(|Reverse(min)| *min))
        .flatten();
    let mut out = std::mem::take(pending);
    if let Some(min) = min {
        out.retain(|hit| hit.rank() >= min);
    }
    out
}

fn chat_hit(matcher: &Matcher, chat: ChatInfo) -> Option<ChatHit> {
    let ranges = matcher.find(&chat.title)?;
    Some(ChatHit {
        title: Highlighted {
            text: chat.title.clone(),
            ranges,
        },
        chat,
    })
}

fn contact_hit(matcher: &Matcher, contact: ContactInfo) -> Option<ContactHit> {
    if matcher.is_empty() {
        return None;
    }
    let name = match matcher.find(&contact.name) {
        Some(ranges) => Highlighted {
            text: contact.name.clone(),
            ranges,
        },
        None if contact
            .username
            .as_deref()
            .is_some_and(|u| matcher.matches(u)) =>
        {
            Highlighted::plain(contact.name.clone())
        }
        None => return None,
    };
    Some(ContactHit { contact, name })
}
