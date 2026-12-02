//! O estado que a tela da busca mostra, sem interface: as seções na ordem,
//! as linhas achatadas para uma lista virtual, a seleção do teclado e o que
//! abrir.
//!
//! - **Seções:** Conversas, Contatos, Usuários, Mensagens, nesta ordem; uma
//!   seção vazia não aparece. Enquanto a consulta roda, uma linha
//!   [`SearchRow::Loading`] fica no fim.
//! - **Mensagens:** os lotes chegam fora de ordem; aqui elas ficam da mais
//!   nova para a mais antiga e cortadas no teto (o mesmo do motor).
//! - **Seleção:** guarda o **resultado** ([`SearchTarget`]), não a posição: um
//!   lote que entra acima não troca o que Enter abre. Se o resultado sai
//!   (cortado pelo teto), a seleção some.

use std::ops::Range;
use std::time::Duration;

use crate::engine::{ChatHit, ContactHit, LIMIT, MessageHit, SearchUpdate};
use crate::{ChatId, ContactId, MessageId, Query};

/// Uma seção dos resultados.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Section {
    Chats,
    Contacts,
    Users,
    Messages,
}

/// Uma linha da lista de resultados.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SearchRow {
    Header(Section),
    Chat(usize),
    Contact(usize),
    User(usize),
    Message(usize),
    /// A consulta ainda roda.
    Loading,
}

impl SearchRow {
    /// Dá para selecionar e abrir.
    pub fn is_result(self) -> bool {
        !matches!(self, Self::Header(_) | Self::Loading)
    }
}

/// O trecho das linhas que um lote mudou: as linhas antigas em `range`
/// viram `count` linhas novas (para `ListState::splice`). O que ficou igual
/// em cima e embaixo não muda, e a lista não pula para o topo.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RowsChange {
    pub range: Range<usize>,
    pub count: usize,
}

/// A identidade de uma linha, para achar o que mudou.
#[derive(Clone, Debug, PartialEq, Eq)]
enum RowKey {
    Header(Section),
    Target(SearchTarget),
    Loading,
}

/// O que abrir.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SearchTarget {
    Chat(ChatId),
    /// Um contato ou usuário; `chat` é a conversa com ele, se existe.
    Contact {
        id: ContactId,
        chat: Option<ChatId>,
    },
    Message {
        chat: ChatId,
        id: MessageId,
    },
}

/// Os resultados da consulta atual.
#[derive(Debug)]
pub struct SearchResults {
    generation: Option<u64>,
    query: Query,
    chats: Vec<ChatHit>,
    contacts: Vec<ContactHit>,
    users: Vec<ContactHit>,
    user_error: Option<String>,
    messages: Vec<MessageHit>,
    limit: usize,
    loading: bool,
    rows: Vec<SearchRow>,
    selected: Option<SearchTarget>,
    first_result: Option<Duration>,
    elapsed: Option<Duration>,
    scanned: u64,
}

impl Default for SearchResults {
    fn default() -> Self {
        Self::new()
    }
}

impl SearchResults {
    pub fn new() -> Self {
        Self {
            generation: None,
            query: Query::default(),
            chats: Vec::new(),
            contacts: Vec::new(),
            users: Vec::new(),
            user_error: None,
            messages: Vec::new(),
            limit: LIMIT,
            loading: false,
            rows: Vec::new(),
            selected: None,
            first_result: None,
            elapsed: None,
            scanned: 0,
        }
    }

    /// O mesmo teto do [`crate::Searcher`].
    pub fn with_limit(mut self, limit: usize) -> Self {
        self.limit = limit.max(1);
        self
    }

    /// Uma consulta nova começou ([`crate::Updates::generation`]): tudo da
    /// anterior sai.
    pub fn begin(&mut self, generation: u64, query: Query) {
        self.loading = !query.is_empty();
        self.generation = Some(generation);
        self.query = query;
        self.chats.clear();
        self.contacts.clear();
        self.users.clear();
        self.user_error = None;
        self.messages.clear();
        self.selected = None;
        self.first_result = None;
        self.elapsed = None;
        self.scanned = 0;
        self.rebuild();
    }

    /// Sem consulta (a busca fechou).
    pub fn clear(&mut self) {
        self.begin(0, Query::default());
        self.generation = None;
    }

    /// Junta um lote e diz que linhas mudaram. Lote de outra consulta é
    /// ignorado (`None`).
    pub fn apply(&mut self, update: SearchUpdate) -> Option<RowsChange> {
        if self.generation != Some(update.generation) {
            return None;
        }
        let before = self.row_keys();
        let had = self.result_count() > 0;
        if let Some(chats) = update.chats {
            self.chats = chats;
        }
        if let Some(contacts) = update.contacts {
            self.contacts = contacts;
        }
        match update.users {
            Some(Ok(users)) => self.users = users,
            Some(Err(error)) => self.user_error = Some(error),
            None => {}
        }
        if !update.messages.is_empty() {
            self.messages.extend(update.messages);
            self.messages
                .sort_by_key(|hit| std::cmp::Reverse(hit.rank()));
            self.messages.truncate(self.limit);
        }
        self.scanned = self.scanned.max(update.scanned);
        if !had && self.result_count() > 0 {
            self.first_result = Some(update.elapsed);
        }
        if update.done {
            self.loading = false;
            self.elapsed = Some(update.elapsed);
        }
        self.rebuild();
        let after = self.row_keys();
        let prefix = before
            .iter()
            .zip(&after)
            .take_while(|(a, b)| a == b)
            .count();
        let room = before.len().min(after.len()) - prefix;
        let suffix = before
            .iter()
            .rev()
            .zip(after.iter().rev())
            .take(room)
            .take_while(|(a, b)| a == b)
            .count();
        Some(RowsChange {
            range: prefix..before.len() - suffix,
            count: after.len() - suffix - prefix,
        })
    }

    fn row_keys(&self) -> Vec<RowKey> {
        (0..self.rows.len())
            .map(|ix| match self.rows[ix] {
                SearchRow::Header(section) => RowKey::Header(section),
                SearchRow::Loading => RowKey::Loading,
                _ => RowKey::Target(self.target(ix).expect("linha de resultado")),
            })
            .collect()
    }

    fn rebuild(&mut self) {
        let mut rows = Vec::with_capacity(self.result_count() + 5);
        let section =
            |rows: &mut Vec<SearchRow>, len: usize, s: Section, f: fn(usize) -> SearchRow| {
                if len > 0 {
                    rows.push(SearchRow::Header(s));
                    rows.extend((0..len).map(f));
                }
            };
        section(&mut rows, self.chats.len(), Section::Chats, SearchRow::Chat);
        section(
            &mut rows,
            self.contacts.len(),
            Section::Contacts,
            SearchRow::Contact,
        );
        section(&mut rows, self.users.len(), Section::Users, SearchRow::User);
        section(
            &mut rows,
            self.messages.len(),
            Section::Messages,
            SearchRow::Message,
        );
        if self.loading {
            rows.push(SearchRow::Loading);
        }
        self.rows = rows;
        // A seleção some se o resultado saiu.
        if self.selected_index().is_none() {
            self.selected = None;
        }
    }

    pub fn query(&self) -> &Query {
        &self.query
    }

    pub fn generation(&self) -> Option<u64> {
        self.generation
    }

    pub fn rows(&self) -> &[SearchRow] {
        &self.rows
    }

    pub fn chats(&self) -> &[ChatHit] {
        &self.chats
    }

    pub fn contacts(&self) -> &[ContactHit] {
        &self.contacts
    }

    pub fn users(&self) -> &[ContactHit] {
        &self.users
    }

    /// A busca de usuário falhou (o servidor não respondeu).
    pub fn user_error(&self) -> Option<&str> {
        self.user_error.as_deref()
    }

    pub fn messages(&self) -> &[MessageHit] {
        &self.messages
    }

    pub fn is_loading(&self) -> bool {
        self.loading
    }

    /// Há uma consulta (texto ou filtro que liste).
    pub fn is_active(&self) -> bool {
        self.generation.is_some() && !self.query.is_empty()
    }

    /// Terminou sem nada: o estado "sem resultado".
    pub fn is_empty_result(&self) -> bool {
        self.is_active() && !self.loading && self.result_count() == 0
    }

    pub fn result_count(&self) -> usize {
        self.chats.len() + self.contacts.len() + self.users.len() + self.messages.len()
    }

    /// Tempo até o primeiro resultado e até o fim, e mensagens que a fonte
    /// entregou ([`SearchUpdate::scanned`]).
    pub fn timing(&self) -> (Option<Duration>, Option<Duration>, u64) {
        (self.first_result, self.elapsed, self.scanned)
    }

    /// O que a linha `ix` abre.
    pub fn target(&self, ix: usize) -> Option<SearchTarget> {
        let contact = |hit: &ContactHit| SearchTarget::Contact {
            id: hit.contact.id,
            chat: hit.contact.chat,
        };
        match *self.rows.get(ix)? {
            SearchRow::Chat(i) => Some(SearchTarget::Chat(self.chats[i].chat.id)),
            SearchRow::Contact(i) => Some(contact(&self.contacts[i])),
            SearchRow::User(i) => Some(contact(&self.users[i])),
            SearchRow::Message(i) => {
                let hit = &self.messages[i];
                Some(SearchTarget::Message {
                    chat: hit.chat,
                    id: hit.id,
                })
            }
            SearchRow::Header(_) | SearchRow::Loading => None,
        }
    }

    pub fn selected(&self) -> Option<&SearchTarget> {
        self.selected.as_ref()
    }

    /// A linha selecionada agora.
    pub fn selected_index(&self) -> Option<usize> {
        let selected = self.selected.as_ref()?;
        (0..self.rows.len()).find(|&ix| self.target(ix).as_ref() == Some(selected))
    }

    /// Seleciona a linha `ix` (cabeçalho: nada muda).
    pub fn select(&mut self, ix: usize) {
        if let Some(target) = self.target(ix) {
            self.selected = Some(target);
        }
    }

    /// Seleciona o resultado `target` (um clique: a posição pode ter mudado
    /// entre o quadro desenhado e o clique). `false` se ele já saiu.
    pub fn select_target(&mut self, target: &SearchTarget) -> bool {
        let found = (0..self.rows.len()).any(|ix| self.target(ix).as_ref() == Some(target));
        if found {
            self.selected = Some(target.clone());
        }
        found
    }

    /// ↓: o próximo resultado (o primeiro, sem seleção); fica no último.
    pub fn select_next(&mut self) -> Option<usize> {
        let from = self.selected_index().map_or(0, |ix| ix + 1);
        let ix = (from..self.rows.len())
            .find(|&ix| self.rows[ix].is_result())
            .or_else(|| self.selected_index())?;
        self.select(ix);
        Some(ix)
    }

    /// ↑: o resultado anterior; fica no primeiro.
    pub fn select_prev(&mut self) -> Option<usize> {
        let current = self.selected_index()?;
        let ix = (0..current)
            .rev()
            .find(|&ix| self.rows[ix].is_result())
            .unwrap_or(current);
        self.select(ix);
        Some(ix)
    }

    /// Enter: o selecionado, ou o primeiro resultado sem seleção.
    pub fn activate(&mut self) -> Option<SearchTarget> {
        if self.selected.is_none() {
            self.select_next();
        }
        self.selected.clone()
    }
}
