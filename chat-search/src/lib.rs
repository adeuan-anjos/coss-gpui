//! Busca de um app de chat, sem interface: conversas, contatos, usuários e
//! mensagens de todas as conversas (ou de uma só), com filtros, trecho
//! destacado, teto de resultados, cancelamento e resultados aos poucos.
//!
//! Não sabe de GPUI nem de app nenhum. Três peças:
//!
//! - [`SearchSource`]: o app diz onde estão os dados (o banco, a memória, um
//!   servidor). É a única coisa que cada app escreve.
//! - [`Searcher`]: roda a consulta numa thread própria e entrega lotes por um
//!   canal assíncrono ([`SearchUpdate`]); uma consulta nova cancela a
//!   anterior.
//! - [`SearchResults`]: o estado que a tela mostra (seções em ordem, linhas
//!   achatadas, seleção do teclado, o que abrir), montado a partir dos lotes.
//!
//! As regras (comparação, seções, ordem, filtros, trecho) ficam em
//! [`text`] e no motor; os componentes visuais (`coss_gpui::search_results`)
//! só desenham o que recebem.
//!
//! ```
//! use std::ops::ControlFlow;
//! use std::sync::Arc;
//! use chat_search::*;
//!
//! struct Team;
//! impl SearchSource for Team {
//!     fn chats(&self) -> Vec<ChatInfo> {
//!         vec![ChatInfo::new(1, "#general", 10).tags(tag::GROUP)]
//!     }
//!     fn contacts(&self) -> Vec<ContactInfo> { Vec::new() }
//!     fn find_user(&self, _: &str) -> Result<Option<ContactInfo>, String> { Ok(None) }
//!     fn scan(&self, _chat: ChatId, visit: &mut dyn FnMut(MessageRef<'_>) -> ControlFlow<()>) {
//!         let _ = visit(MessageRef::text(7, 10, "Deploy at five"));
//!     }
//! }
//!
//! let searcher = Searcher::new(Arc::new(Team));
//! let mut results = SearchResults::new();
//! let query = Query::text("deploy");
//! let updates = searcher.search(query.clone());
//! results.begin(updates.generation(), query);
//! futures::executor::block_on(async {
//!     while let Ok(update) = updates.recv().await {
//!         results.apply(update);
//!     }
//! });
//! assert_eq!(results.messages().len(), 1);
//! assert_eq!(results.messages()[0].snippet.ranges, vec![0..6]);
//! ```

mod engine;
mod results;
pub mod text;

pub use engine::{
    ChatHit, ContactHit, FLUSH, LIMIT, MessageHit, Rank, SearchUpdate, Searcher, Updates,
};
pub use results::{RowsChange, SearchResults, SearchRow, SearchTarget, Section};
pub use text::username;
pub use text::{Highlighted, Matcher};

use std::ops::ControlFlow;

/// Id de uma conversa (canal, grupo, conversa individual) no app.
pub type ChatId = u64;
/// Id de uma mensagem, único dentro da conversa.
pub type MessageId = u64;
/// Id de um contato ou usuário.
pub type ContactId = u64;

/// Tipos de mensagem: um conjunto de bits. Os nomes abaixo são a convenção
/// que os filtros comuns usam; um app define os seus a partir de
/// [`kind::APP`] (um "tem: arquivo" do Discord, por exemplo). Uma mensagem
/// pode ter vários (um álbum com foto e vídeo). [`kind::LINK`] o motor
/// acrescenta sozinho quando o texto tem um endereço ([`text::has_link`]).
pub mod kind {
    pub const TEXT: u32 = 1 << 0;
    pub const PHOTO: u32 = 1 << 1;
    pub const VIDEO: u32 = 1 << 2;
    pub const GIF: u32 = 1 << 3;
    pub const AUDIO: u32 = 1 << 4;
    pub const DOCUMENT: u32 = 1 << 5;
    pub const STICKER: u32 = 1 << 6;
    pub const POLL: u32 = 1 << 7;
    pub const EVENT: u32 = 1 << 8;
    pub const LOCATION: u32 = 1 << 9;
    pub const LINK: u32 = 1 << 10;
    /// O primeiro bit livre para tipos do app.
    pub const APP: u32 = 1 << 16;
}

/// Marcas de conversa: um conjunto de bits, com a mesma ideia de [`kind`].
pub mod tag {
    pub const GROUP: u64 = 1 << 0;
    pub const UNREAD: u64 = 1 << 1;
    /// Conversa individual com quem não está nos contatos.
    pub const NOT_CONTACT: u64 = 1 << 2;
    pub const ARCHIVED: u64 = 1 << 3;
    pub const FAVORITE: u64 = 1 << 4;
    pub const PINNED: u64 = 1 << 5;
    /// O primeiro bit livre para marcas do app.
    pub const APP: u64 = 1 << 16;
}

/// Onde procurar.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub enum Filter {
    /// Conversas, contatos e mensagens.
    #[default]
    All,
    /// Um nome de usuário exato ([`SearchSource::find_user`]), mesmo fora
    /// dos contatos.
    Users,
    /// Só conversas com **todas** estas marcas ([`tag`]): não lidas, fora
    /// dos contatos, favoritas.
    Chats(u64),
    /// Só mensagens com **algum** destes tipos ([`kind`]), combinadas com o
    /// texto.
    Messages(u32),
    /// Vários filtros escolhidos juntos ([`Filter::combine`]): conversas com
    /// **alguma** destas marcas (`chats`, 0 = todas) e, com `messages`
    /// diferente de 0, só as mensagens de **algum** destes tipos nelas.
    Where { chats: u64, messages: u32 },
}

impl Filter {
    /// O filtro pede uma busca mesmo com o texto vazio (lista tudo daquele
    /// tipo).
    pub fn lists_without_text(self) -> bool {
        matches!(
            self,
            Self::Chats(_) | Self::Messages(_) | Self::Where { .. }
        )
    }

    /// Junta os filtros escolhidos (seleção múltipla): tipos de mensagem
    /// somam entre si ("fotos ou vídeos"), marcas de conversa também ("não
    /// lidas ou fora dos contatos"), e os dois grupos se cruzam ("fotos nas
    /// conversas não lidas"). Um só filtro volta como ele mesmo; nenhum é
    /// [`Filter::All`]. [`Filter::Users`] é outra busca (o servidor): com
    /// ele na lista, vale só ele.
    pub fn combine(filters: &[Filter]) -> Filter {
        if filters.contains(&Filter::Users) {
            return Filter::Users;
        }
        let mut chats = 0;
        let mut messages = 0;
        for filter in filters {
            match *filter {
                Filter::Chats(tags) => chats |= tags,
                Filter::Messages(kinds) => messages |= kinds,
                Filter::Where {
                    chats: c,
                    messages: m,
                } => {
                    chats |= c;
                    messages |= m;
                }
                Filter::All | Filter::Users => {}
            }
        }
        match filters {
            [] => Filter::All,
            [one] => *one,
            _ if chats == 0 && messages == 0 => Filter::All,
            _ if chats == 0 => Filter::Messages(messages),
            _ => Filter::Where { chats, messages },
        }
    }
}

/// Em quais conversas procurar mensagens.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Default)]
pub enum Scope {
    /// Todas, com as seções de conversas e contatos.
    #[default]
    All,
    /// Só estas (a conversa aberta, as favoritas, os canais de um servidor):
    /// só mensagens.
    Chats(Vec<ChatId>),
}

/// Uma consulta: o texto, o filtro e o escopo.
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct Query {
    pub text: String,
    pub filter: Filter,
    pub scope: Scope,
}

impl Query {
    pub fn text(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            ..Self::default()
        }
    }

    pub fn filter(mut self, filter: Filter) -> Self {
        self.filter = filter;
        self
    }

    pub fn scope(mut self, scope: Scope) -> Self {
        self.scope = scope;
        self
    }

    /// Nada a procurar: sem palavras e sem filtro que liste.
    pub fn is_empty(&self) -> bool {
        Matcher::new(&self.text).is_empty() && !self.filter.lists_without_text()
    }
}

/// Uma conversa, como a lista do app a conhece.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChatInfo {
    pub id: ChatId,
    pub title: String,
    /// A segunda informação do lugar (o servidor de um canal), se o app quer.
    pub subtitle: Option<String>,
    /// Marcas ([`tag`]).
    pub tags: u64,
    /// Hora da mensagem mais recente, na unidade de
    /// [`MessageRef::timestamp`]. **Contrato:** nenhuma mensagem da conversa
    /// é mais nova que isto; o motor pula as conversas mais antigas que o
    /// último resultado que ainda cabe no teto.
    pub last_activity: i64,
}

impl ChatInfo {
    pub fn new(id: ChatId, title: impl Into<String>, last_activity: i64) -> Self {
        Self {
            id,
            title: title.into(),
            subtitle: None,
            tags: 0,
            last_activity,
        }
    }

    /// Acrescenta marcas ([`tag`]).
    pub fn tags(mut self, tags: u64) -> Self {
        self.tags |= tags;
        self
    }

    pub fn subtitle(mut self, subtitle: impl Into<String>) -> Self {
        self.subtitle = Some(subtitle.into());
        self
    }

    pub fn has(&self, tags: u64) -> bool {
        self.tags & tags == tags
    }

    /// Tem alguma das marcas (`0`: qualquer conversa).
    pub fn has_any(&self, tags: u64) -> bool {
        tags == 0 || self.tags & tags != 0
    }
}

/// Um contato (ou um usuário achado pelo nome de usuário).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ContactInfo {
    pub id: ContactId,
    pub name: String,
    /// Nome de usuário, sem "@".
    pub username: Option<String>,
    /// A segunda linha (recado, telefone): o app decide.
    pub detail: String,
    /// A conversa individual com ele, se existe (abrir o contato abre
    /// ela).
    pub chat: Option<ChatId>,
}

impl ContactInfo {
    pub fn new(id: ContactId, name: impl Into<String>) -> Self {
        Self {
            id,
            name: name.into(),
            username: None,
            detail: String::new(),
            chat: None,
        }
    }

    pub fn username(mut self, username: impl Into<String>) -> Self {
        self.username = Some(username.into());
        self
    }

    pub fn detail(mut self, detail: impl Into<String>) -> Self {
        self.detail = detail.into();
        self
    }

    pub fn chat(mut self, chat: ChatId) -> Self {
        self.chat = Some(chat);
        self
    }
}

/// Uma mensagem como a fonte a entrega ao motor: emprestada, sem copiar.
#[derive(Clone, Copy, Debug)]
pub struct MessageRef<'a> {
    pub id: MessageId,
    pub timestamp: i64,
    /// Quem mandou, quando o app quer mostrar (grupos).
    pub author: Option<&'a str>,
    /// Tipos ([`kind`]); [`kind::LINK`] o motor acrescenta.
    pub kinds: u32,
    /// O texto procurável: o texto da mensagem, a legenda, o nome do
    /// arquivo, a pergunta da enquete, o título do evento.
    pub text: &'a str,
}

impl<'a> MessageRef<'a> {
    pub fn new(id: MessageId, timestamp: i64, kinds: u32, text: &'a str) -> Self {
        Self {
            id,
            timestamp,
            author: None,
            kinds,
            text,
        }
    }

    pub fn text(id: MessageId, timestamp: i64, text: &'a str) -> Self {
        Self::new(id, timestamp, kind::TEXT, text)
    }

    pub fn author(mut self, author: &'a str) -> Self {
        self.author = Some(author);
        self
    }
}

/// De onde vêm os dados. Cada app implementa do seu jeito (SQLite, memória,
/// servidor). Chamada na thread do motor: `Send + Sync`.
pub trait SearchSource: Send + Sync + 'static {
    /// As conversas, na ordem em que a lista do app as mostra.
    fn chats(&self) -> Vec<ChatInfo>;

    /// Os contatos.
    fn contacts(&self) -> Vec<ContactInfo>;

    /// O usuário com este nome de usuário **exato** (já sem "@" e em
    /// minúsculas), mesmo fora dos contatos: `Ok(None)` se não existe, `Err`
    /// se não deu para perguntar (o servidor). Roda numa thread própria: pode
    /// demorar sem segurar as outras buscas.
    fn find_user(&self, username: &str) -> Result<Option<ContactInfo>, String>;

    /// O nome de usuário que o texto digitado pede, já normalizado, ou
    /// `None` se não é um (aí [`Self::find_user`] nem é chamado). A regra é
    /// do serviço: o padrão é [`text::username`] (sem "@", minúsculas, 3 a
    /// 35 de `a-z0-9._`, como o WhatsApp).
    fn username(&self, text: &str) -> Option<String> {
        text::username(text)
    }

    /// As mensagens da conversa, da mais nova para a mais antiga, até
    /// `visit` devolver `Break`.
    fn scan(&self, chat: ChatId, visit: &mut dyn FnMut(MessageRef<'_>) -> ControlFlow<()>);

    /// As mensagens da conversa que casam com `matcher` e têm algum dos
    /// tipos de `kinds` (`None`: qualquer um), da mais nova para a mais
    /// antiga. O padrão varre com [`Self::scan`]; uma fonte com índice de
    /// texto (o FTS do SQLite) ou textos repetidos responde direto. Quem
    /// sobrescreve entrega só as que casam (o motor ainda confere e
    /// destaca) e para quando `cancelled()` vira `true`: uma conversa
    /// longa com poucos acertos não pode segurar a consulta seguinte.
    fn scan_matching(
        &self,
        chat: ChatId,
        matcher: &Matcher,
        kinds: Option<u32>,
        cancelled: &dyn Fn() -> bool,
        visit: &mut dyn FnMut(MessageRef<'_>) -> ControlFlow<()>,
    ) {
        let mut seen: u32 = 0;
        self.scan(chat, &mut |message| {
            seen += 1;
            if seen.is_multiple_of(engine::CHECK_EVERY) && cancelled() {
                return ControlFlow::Break(());
            }
            if kinds.is_some_and(|k| message_kinds(&message) & k == 0)
                || !matcher.matches(message.text)
            {
                return ControlFlow::Continue(());
            }
            visit(message)
        });
    }
}

/// Os tipos da mensagem com [`kind::LINK`] quando o texto tem endereço.
pub fn message_kinds(message: &MessageRef<'_>) -> u32 {
    if message.kinds & kind::LINK == 0 && text::has_link(message.text) {
        message.kinds | kind::LINK
    } else {
        message.kinds
    }
}
