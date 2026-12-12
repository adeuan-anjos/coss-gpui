//! O motor e o modelo com uma fonte falsa, sem janela.

use std::ops::ControlFlow;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use chat_search::*;

/// Uma mensagem da fonte falsa: (id, hora, tipos, autor, texto).
type Fake = (u64, i64, u32, Option<&'static str>, &'static str);

struct Source {
    chats: Vec<(ChatInfo, Vec<Fake>)>,
    contacts: Vec<ContactInfo>,
    users: Vec<ContactInfo>,
    /// Mensagens entregues ao motor (para provar a poda).
    visited: AtomicU64,
    /// Atraso por mensagem (para provar o cancelamento).
    slow: Option<Duration>,
    user_delay: Option<Duration>,
    user_fails: bool,
}

impl Source {
    fn new() -> Self {
        Self {
            chats: Vec::new(),
            contacts: Vec::new(),
            users: Vec::new(),
            visited: AtomicU64::new(0),
            slow: None,
            user_delay: None,
            user_fails: false,
        }
    }

    fn chat(mut self, chat: ChatInfo, messages: Vec<Fake>) -> Self {
        self.chats.push((chat, messages));
        self
    }
}

impl SearchSource for Source {
    fn chats(&self) -> Vec<ChatInfo> {
        self.chats.iter().map(|(c, _)| c.clone()).collect()
    }

    fn contacts(&self) -> Vec<ContactInfo> {
        self.contacts.clone()
    }

    fn find_user(&self, username: &str) -> Result<Option<ContactInfo>, String> {
        if let Some(delay) = self.user_delay {
            std::thread::sleep(delay);
        }
        if self.user_fails {
            return Err("sem rede".into());
        }
        Ok(self
            .users
            .iter()
            .find(|u| u.username.as_deref() == Some(username))
            .cloned())
    }

    fn scan(&self, chat: ChatId, visit: &mut dyn FnMut(MessageRef<'_>) -> ControlFlow<()>) {
        let Some((_, messages)) = self.chats.iter().find(|(c, _)| c.id == chat) else {
            return;
        };
        let mut sorted: Vec<&Fake> = messages.iter().collect();
        sorted.sort_by_key(|m| std::cmp::Reverse((m.1, m.0)));
        for &&(id, ts, kinds, author, text) in &sorted {
            self.visited.fetch_add(1, Ordering::Relaxed);
            if let Some(slow) = self.slow {
                std::thread::sleep(slow);
            }
            let mut m = MessageRef::new(id, ts, kinds, text);
            if let Some(a) = author {
                m = m.author(a);
            }
            if visit(m).is_break() {
                return;
            }
        }
    }
}

fn run(searcher: &Searcher, results: &mut SearchResults, query: Query) {
    let updates = searcher.search(query.clone());
    results.begin(updates.generation(), query);
    futures::executor::block_on(async {
        while let Ok(update) = updates.recv().await {
            results.apply(update);
        }
    });
}

fn team() -> Source {
    Source::new()
        .chat(
            ChatInfo::new(1, "Marina Costa", 100).tags(tag::UNREAD),
            vec![
                (1, 90, kind::TEXT, None, "Chego em 10 minutos"),
                (2, 95, kind::PHOTO, None, "Olha essa vista"),
                (3, 100, kind::TEXT, None, "veja https://exemplo.com"),
            ],
        )
        .chat(
            ChatInfo::new(2, "Família", 80).tags(tag::GROUP),
            vec![
                (1, 50, kind::TEXT, Some("Ana"), "Almoço domingo?"),
                (2, 70, kind::POLL, Some("Bruno"), "Onde vamos almoçar?"),
                (3, 80, kind::PHOTO | kind::VIDEO, Some("Ana"), ""),
            ],
        )
        .chat(
            ChatInfo::new(3, "+55 11 91234-5678", 60).tags(tag::NOT_CONTACT),
            vec![(1, 60, kind::DOCUMENT, None, "Contrato de aluguel.pdf")],
        )
}

#[test]
fn text_search_fills_sections_in_order() {
    let mut source = team();
    source.contacts = vec![
        ContactInfo::new(10, "Marina Costa").chat(1),
        ContactInfo::new(11, "Marcos Lima").username("marcos"),
    ];
    let searcher = Searcher::new(Arc::new(source));
    let mut results = SearchResults::new();
    run(&searcher, &mut results, Query::text("mar"));
    assert!(!results.is_loading());
    assert_eq!(results.chats().len(), 1);
    assert_eq!(results.chats()[0].title.ranges, vec![0..3]);
    // Marina já está nas conversas; Marcos não tem conversa.
    assert_eq!(results.contacts().len(), 1);
    assert_eq!(results.contacts()[0].contact.name, "Marcos Lima");
    assert_eq!(
        results.rows(),
        &[
            SearchRow::Header(Section::Chats),
            SearchRow::Chat(0),
            SearchRow::Header(Section::Contacts),
            SearchRow::Contact(0),
        ]
    );
}

#[test]
fn messages_are_newest_first_with_chat_and_author() {
    let searcher = Searcher::new(Arc::new(team()));
    let mut results = SearchResults::new();
    run(&searcher, &mut results, Query::text("almo"));
    let ids: Vec<_> = results.messages().iter().map(|m| (m.chat, m.id)).collect();
    assert_eq!(ids, vec![(2, 2), (2, 1)]);
    assert_eq!(results.messages()[0].author.as_deref(), Some("Bruno"));
    assert_eq!(results.messages()[0].chat_title, "Família");
    assert_eq!(results.messages()[0].snippet.ranges, vec![11..15]);
}

#[test]
fn message_filters_list_the_kind_with_and_without_text() {
    let searcher = Searcher::new(Arc::new(team()));
    let mut results = SearchResults::new();
    // Tipo, texto e as mensagens esperadas (conversa, id).
    type Case = (u32, &'static str, &'static [(u64, u64)]);
    let cases: &[Case] = &[
        (kind::PHOTO, "", &[(1, 2), (2, 3)]),
        (kind::VIDEO, "", &[(2, 3)]),
        (kind::LINK, "", &[(1, 3)]),
        (kind::POLL, "", &[(2, 2)]),
        (kind::DOCUMENT, "aluguel", &[(3, 1)]),
        (kind::DOCUMENT, "casa", &[]),
        (kind::EVENT, "", &[]),
    ];
    for &(k, text, want) in cases {
        run(
            &searcher,
            &mut results,
            Query::text(text).filter(Filter::Messages(k)),
        );
        let mut got: Vec<_> = results.messages().iter().map(|m| (m.chat, m.id)).collect();
        got.sort();
        assert_eq!(got, want, "filtro {k} com {text:?}");
        assert!(results.chats().is_empty() && results.contacts().is_empty());
    }
    assert!(results.is_empty_result());
}

#[test]
fn chat_filters_list_only_chats() {
    let searcher = Searcher::new(Arc::new(team()));
    let mut results = SearchResults::new();
    run(
        &searcher,
        &mut results,
        Query::default().filter(Filter::Chats(tag::UNREAD)),
    );
    assert_eq!(results.chats().len(), 1);
    assert_eq!(results.chats()[0].chat.id, 1);
    run(
        &searcher,
        &mut results,
        Query::text("91234").filter(Filter::Chats(tag::NOT_CONTACT)),
    );
    assert_eq!(results.chats()[0].chat.id, 3);
    run(
        &searcher,
        &mut results,
        Query::text("zzz").filter(Filter::Chats(tag::NOT_CONTACT)),
    );
    assert!(results.is_empty_result());
    assert!(results.messages().is_empty());
}

#[test]
fn users_need_the_exact_username() {
    let mut source = team();
    source.users = vec![ContactInfo::new(50, "Rafa Nunes").username("rafa.nunes")];
    source.user_delay = Some(Duration::from_millis(30));
    let searcher = Searcher::new(Arc::new(source));
    let mut results = SearchResults::new();
    run(
        &searcher,
        &mut results,
        Query::text("@Rafa.Nunes").filter(Filter::Users),
    );
    assert_eq!(results.users().len(), 1);
    assert_eq!(results.rows()[0], SearchRow::Header(Section::Users));
    run(
        &searcher,
        &mut results,
        Query::text("rafa").filter(Filter::Users),
    );
    assert!(results.is_empty_result());
    // Nome inválido nem pergunta.
    run(
        &searcher,
        &mut results,
        Query::text("ra fa").filter(Filter::Users),
    );
    assert!(results.is_empty_result());
}

#[test]
fn user_lookup_failure_is_reported_and_does_not_block_the_queue() {
    let mut source = team();
    source.user_fails = true;
    source.user_delay = Some(Duration::from_millis(400));
    let searcher = Searcher::new(Arc::new(source));
    let mut results = SearchResults::new();
    let slow = searcher.search(Query::text("alguem").filter(Filter::Users));
    // A seguinte não espera o "servidor".
    let started = std::time::Instant::now();
    run(&searcher, &mut results, Query::text("almo"));
    assert!(started.elapsed() < Duration::from_millis(300));
    assert_eq!(results.messages().len(), 2);
    drop(slow);
    run(
        &searcher,
        &mut results,
        Query::text("alguem").filter(Filter::Users),
    );
    assert_eq!(results.user_error(), Some("sem rede"));
}

/// Muitas conversas com muitas mensagens: o teto vale, a ordem é a global e
/// as conversas antigas nem são abertas.
fn many(chats: u64, per_chat: u64) -> Source {
    let mut source = Source::new();
    for c in 0..chats {
        // A conversa c termina em 1_000_000 - c * 10; mensagens a cada 1.
        let last = 1_000_000 - c as i64 * 10;
        let messages = (0..per_chat)
            .map(|i| {
                (
                    i + 1,
                    last - (per_chat - 1 - i) as i64,
                    kind::TEXT,
                    None,
                    "bom dia",
                )
            })
            .collect();
        source = source.chat(ChatInfo::new(c, format!("Conversa {c}"), last), messages);
    }
    source
}

#[test]
fn limit_keeps_the_newest_and_prunes_old_chats() {
    let source = Arc::new(many(200, 500));
    let searcher = Searcher::new(source.clone()).with_limit(50);
    let mut results = SearchResults::new().with_limit(50);
    run(&searcher, &mut results, Query::text("bom"));
    assert_eq!(results.messages().len(), 50);
    let ranks: Vec<_> = results.messages().iter().map(|m| m.rank()).collect();
    let mut sorted = ranks.clone();
    sorted.sort_by(|a, b| b.cmp(a));
    assert_eq!(ranks, sorted);
    // As 50 mais novas: as 10 últimas de cada uma das 5 primeiras conversas
    // se intercalam; nenhuma vem de conversa que termina antes do corte.
    let oldest = results.messages().last().unwrap().timestamp;
    assert!(results.messages().iter().all(|m| m.timestamp >= oldest));
    let visited = source.visited.load(Ordering::Relaxed);
    assert!(visited < 2_000, "visitou {visited} de 100000");
}

#[test]
fn a_new_query_cancels_the_running_one() {
    let mut source = many(50, 200);
    source.slow = Some(Duration::from_micros(200));
    let source = Arc::new(source);
    let searcher = Searcher::new(source.clone());
    let first = searcher.search(Query::text("nada"));
    std::thread::sleep(Duration::from_millis(30));
    let mut results = SearchResults::new();
    // A segunda olha só uma conversa (200 mensagens).
    run(
        &searcher,
        &mut results,
        Query::text("bom").scope(Scope::Chats(vec![0])),
    );
    assert_eq!(results.messages().len(), 200);
    // A primeira parou sem `done`, longe das 10 000.
    let mut got_done = false;
    while let Ok(update) = first.receiver().try_recv() {
        got_done |= update.done;
    }
    assert!(!got_done);
    assert!(source.visited.load(Ordering::Relaxed) < 2_000);
}

#[test]
fn closing_cancels_without_a_new_query() {
    let mut source = many(50, 200);
    source.slow = Some(Duration::from_micros(200));
    let source = Arc::new(source);
    let searcher = Searcher::new(source.clone());
    let updates = searcher.search(Query::text("nada"));
    std::thread::sleep(Duration::from_millis(20));
    searcher.cancel();
    // Até a próxima conferência (128 mensagens de 200 µs).
    std::thread::sleep(Duration::from_millis(100));
    let seen = source.visited.load(Ordering::Relaxed);
    std::thread::sleep(Duration::from_millis(50));
    assert_eq!(source.visited.load(Ordering::Relaxed), seen);
    drop(updates);
}

#[test]
fn batches_arrive_progressively_and_merge_in_order() {
    let mut source = many(30, 300);
    source.slow = Some(Duration::from_micros(20));
    let searcher = Searcher::new(Arc::new(source)).with_limit(10_000);
    let mut results = SearchResults::new().with_limit(10_000);
    let query = Query::text("bom");
    let updates = searcher.search(query.clone());
    results.begin(updates.generation(), query);
    let mut batches = 0;
    futures::executor::block_on(async {
        while let Ok(update) = updates.recv().await {
            if !update.messages.is_empty() {
                batches += 1;
            }
            results.apply(update);
        }
    });
    assert!(batches > 1, "um lote só");
    assert_eq!(results.messages().len(), 9_000);
    let (first, total, scanned) = results.timing();
    assert!(first.unwrap() <= total.unwrap());
    assert_eq!(scanned, 9_000);
}

#[test]
fn selection_follows_the_result_not_the_row() {
    let searcher = Searcher::new(Arc::new(team()));
    let mut results = SearchResults::new();
    let query = Query::text("almo");
    let updates = searcher.search(query.clone());
    results.begin(updates.generation(), query);
    futures::executor::block_on(async {
        while let Ok(update) = updates.recv().await {
            results.apply(update);
        }
    });
    // Cabeçalho, (2,2), (2,1): ↓ pula o cabeçalho.
    assert_eq!(results.select_next(), Some(1));
    assert_eq!(results.select_next(), Some(2));
    assert_eq!(results.select_next(), Some(2));
    assert_eq!(results.select_prev(), Some(1));
    assert_eq!(results.select_prev(), Some(1));
    // Um lote mais novo entra acima: a seleção acompanha a mensagem.
    let generation = results.generation().unwrap();
    let mut newer = results.messages()[0].clone();
    newer.id = 99;
    newer.timestamp = 1_000;
    let change = results.apply(SearchUpdate {
        generation,
        messages: vec![newer],
        ..SearchUpdate::default()
    });
    // Só a linha nova entra (logo depois do título): o resto da lista fica.
    assert_eq!(
        change,
        Some(RowsChange {
            range: 1..1,
            count: 1
        })
    );
    assert_eq!(results.selected_index(), Some(2));
    assert_eq!(
        results.activate(),
        Some(SearchTarget::Message { chat: 2, id: 2 })
    );
    // Lote de outra consulta não entra.
    assert!(
        results
            .apply(SearchUpdate {
                generation: generation + 7,
                ..SearchUpdate::default()
            })
            .is_none()
    );
    // O clique seleciona pelo alvo, não pela posição.
    let target = SearchTarget::Message { chat: 2, id: 99 };
    assert!(results.select_target(&target));
    assert_eq!(results.selected(), Some(&target));
    assert!(!results.select_target(&SearchTarget::Chat(404)));
}

/// Uma conversa longa sem acertos não segura a consulta seguinte: a fonte
/// confere o cancelamento enquanto varre.
#[test]
fn cancel_is_checked_inside_a_long_chat_without_hits() {
    struct Slow;
    impl SearchSource for Slow {
        fn chats(&self) -> Vec<ChatInfo> {
            vec![ChatInfo::new(1, "longa", 10)]
        }
        fn contacts(&self) -> Vec<ContactInfo> {
            Vec::new()
        }
        fn find_user(&self, _: &str) -> Result<Option<ContactInfo>, String> {
            Ok(None)
        }
        fn scan(&self, _: ChatId, visit: &mut dyn FnMut(MessageRef<'_>) -> ControlFlow<()>) {
            for id in (1..=20_000u64).rev() {
                std::thread::sleep(Duration::from_micros(200));
                if visit(MessageRef::text(id, id as i64, "nada aqui")).is_break() {
                    return;
                }
            }
        }
    }
    let searcher = Searcher::new(Arc::new(Slow));
    let first = searcher.search(Query::text("zebra"));
    std::thread::sleep(Duration::from_millis(30));
    let start = Instant::now();
    let second = searcher.search(Query::text("longa").filter(Filter::Chats(0)));
    let mut results = SearchResults::new();
    results.begin(second.generation(), Query::text("longa"));
    while let Ok(update) = second.receiver().recv_blocking() {
        let done = update.done;
        results.apply(update);
        if done {
            break;
        }
    }
    // Sem conferir dentro da conversa, a segunda esperaria ~4 s.
    assert!(
        start.elapsed() < Duration::from_millis(500),
        "{:?}",
        start.elapsed()
    );
    assert_eq!(results.chats().len(), 1);
    drop(first);
}

#[test]
fn chat_filter_and_users_respect_the_scope() {
    let searcher = Searcher::new(Arc::new(team()));
    let mut results = SearchResults::new();
    run(
        &searcher,
        &mut results,
        Query::default()
            .filter(Filter::Chats(0))
            .scope(Scope::Chats(vec![2])),
    );
    assert_eq!(results.chats().len(), 1);
    assert_eq!(results.chats()[0].chat.id, 2);
    run(
        &searcher,
        &mut results,
        Query::text("@bia.souza")
            .filter(Filter::Users)
            .scope(Scope::Chats(vec![2])),
    );
    assert!(results.users().is_empty());
}

#[test]
fn enter_without_selection_opens_the_first_result() {
    let searcher = Searcher::new(Arc::new(team()));
    let mut results = SearchResults::new();
    run(&searcher, &mut results, Query::text("fam"));
    assert_eq!(results.activate(), Some(SearchTarget::Chat(2)));
}

#[test]
fn scope_limits_to_some_chats_and_only_messages() {
    let searcher = Searcher::new(Arc::new(team()));
    let mut results = SearchResults::new();
    run(
        &searcher,
        &mut results,
        Query::text("o").scope(Scope::Chats(vec![1])),
    );
    assert!(results.chats().is_empty());
    let ids: Vec<_> = results.messages().iter().map(|m| (m.chat, m.id)).collect();
    assert_eq!(ids, vec![(1, 2)]);
}

#[test]
fn empty_query_finishes_with_nothing() {
    let searcher = Searcher::new(Arc::new(team()));
    let mut results = SearchResults::new();
    run(&searcher, &mut results, Query::text("   "));
    assert!(!results.is_active());
    assert!(!results.is_empty_result());
    assert!(results.rows().is_empty());
}

#[test]
fn a_source_with_its_own_index_is_used() {
    /// Uma fonte que responde só com as que casam (como um FTS).
    struct Indexed(Mutex<u32>);
    impl SearchSource for Indexed {
        fn chats(&self) -> Vec<ChatInfo> {
            vec![ChatInfo::new(1, "a", 10)]
        }
        fn contacts(&self) -> Vec<ContactInfo> {
            Vec::new()
        }
        fn find_user(&self, _: &str) -> Result<Option<ContactInfo>, String> {
            Ok(None)
        }
        fn scan(&self, _: ChatId, _: &mut dyn FnMut(MessageRef<'_>) -> ControlFlow<()>) {
            panic!("a fonte com índice não varre");
        }
        fn scan_matching(
            &self,
            _: ChatId,
            matcher: &Matcher,
            _: Option<u32>,
            _: &dyn Fn() -> bool,
            visit: &mut dyn FnMut(MessageRef<'_>) -> ControlFlow<()>,
        ) {
            *self.0.lock().unwrap() += 1;
            if matcher.matches("indexada") {
                let _ = visit(MessageRef::text(1, 10, "indexada"));
            }
        }
    }
    let searcher = Searcher::new(Arc::new(Indexed(Mutex::new(0))));
    let mut results = SearchResults::new();
    run(&searcher, &mut results, Query::text("inde"));
    assert_eq!(results.messages().len(), 1);
}

#[test]
fn several_filters_combine() {
    // Um só volta como ele mesmo; nenhum é tudo; Usuários vale sozinho.
    assert_eq!(Filter::combine(&[]), Filter::All);
    let photo = Filter::Messages(kind::PHOTO);
    assert_eq!(Filter::combine(&[photo]), photo);
    assert_eq!(Filter::combine(&[photo, Filter::Users]), Filter::Users);
    let searcher = Searcher::new(Arc::new(team()));
    let mut results = SearchResults::new();
    // Fotos ou vídeos: tipos somam.
    let either = Filter::combine(&[photo, Filter::Messages(kind::VIDEO)]);
    run(&searcher, &mut results, Query::default().filter(either));
    let mut got: Vec<_> = results.messages().iter().map(|m| (m.chat, m.id)).collect();
    got.sort();
    assert_eq!(got, [(1, 2), (2, 3)]);
    // Fotos nas não lidas: os dois grupos se cruzam.
    let unread_photos = Filter::combine(&[photo, Filter::Chats(tag::UNREAD)]);
    run(
        &searcher,
        &mut results,
        Query::default().filter(unread_photos),
    );
    let got: Vec<_> = results.messages().iter().map(|m| (m.chat, m.id)).collect();
    assert_eq!(got, [(1, 2)]);
    assert!(results.chats().is_empty());
    // Não lidas ou fora dos contatos: marcas somam.
    let any = Filter::combine(&[Filter::Chats(tag::UNREAD), Filter::Chats(tag::NOT_CONTACT)]);
    run(&searcher, &mut results, Query::default().filter(any));
    let mut ids: Vec<_> = results.chats().iter().map(|hit| hit.chat.id).collect();
    ids.sort();
    assert_eq!(ids, [1, 3]);
}
