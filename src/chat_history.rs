//! ChatHistory — **Não existe no coss ui** (extensão do coss-gpui).
//!
//! O coss monta todas as mensagens de uma conversa (`ChatConversation` com
//! os filhos). Uma conversa de verdade tem dezenas de milhares e vem de um
//! banco, por páginas: este módulo guarda uma **janela** de mensagens
//! carregadas e liga essa janela à lista virtual da conversa
//! ([`ChatConversation::rows`], [`ChatScroll::from_list`]). A aplicação só
//! diz como buscar ([`ChatHistorySource`]) e como desenhar uma mensagem.
//!
//! - **Mensagens antigas:** com a primeira linha visível a menos de
//!   [`ChatHistory::THRESHOLD`] linhas do começo da janela, busca a página
//!   anterior. Ela entra antes da primeira visível (`splice(0..0, n)`), e a
//!   lista guarda a âncora por índice: a tela não se move.
//! - **Citação:** [`ChatHistory::jump_to`] rola suave até a mensagem citada,
//!   centrada na tela (o `scrollIntoView({ block: "center", behavior:
//!   "smooth" })` do `jumpTo` da demonstração do coss), e a destaca quando a
//!   rolagem termina, por 420 ms. Se ela ainda não foi carregada, carrega uma janela em volta
//!   dela antes de rolar (o que o Stream Chat e o WhatsApp fazem), em vez de
//!   todas as páginas entre a mensagem e o fim (o que o chat do Zed fazia e
//!   não escala). Enquanto a janela não chega ao fim da conversa, a conversa
//!   não segue mensagens novas, o botão de ir ao fim fica à vista e rolar
//!   para baixo busca as páginas seguintes; o botão recarrega o fim.
//! - **Memória:** a janela tem no máximo [`ChatHistory::MAX_LOADED`]
//!   mensagens; passando disso, solta as do lado longe da tela (fora dela,
//!   sem mover o que se vê) e as busca de novo se a leitura voltar.
//! - **Alturas estáveis:** a lista guarda a altura medida de cada linha.
//!   Uma mensagem cuja altura muda (edição, reação, mídia que carregou com
//!   outro tamanho) passa por [`ChatHistory::update`], que mede de novo só
//!   aquela linha. As mídias do coss-gpui (`ChatImage`, `ChatVideo`, …) têm
//!   o tamanho final antes de carregar, pelas dimensões da mensagem.
//!
//! - **Fotos:** a conversa usa um [`MediaImageCache`], com teto de memória
//!   para as imagens decodificadas.
//!
//! Peças portadas usadas: [`ChatConversation`] e [`ChatScroll`] (a conversa,
//! a rolagem e o botão de ir ao fim), [`Spinner`] (carregando páginas).

use std::collections::{HashMap, VecDeque};
use std::hash::Hash;
use std::ops::Range;
use std::rc::Rc;
use std::time::{Duration, Instant};

use crate::chat::{ChatConversation, ChatScroll};
use crate::chat_media::MediaImageCache;
#[allow(unused_imports)]
use crate::engine::prelude::*;
use crate::kit::{
    AnyElement, App, Context, ElementId, Entity, Hsla, IntoElement, ListAlignment, ListOffset,
    ListState, ParentElement, Pixels, RenderOnce, SharedString, Styled, Task, Window, canvas, div,
    prelude::FluentBuilder as _, px,
};
use crate::scroll_area::ListPlace;
use crate::spinner::Spinner;

/// Um pedaço contínuo da conversa, na ordem (mais antiga primeiro).
pub struct ChatSlice<M> {
    pub messages: Vec<M>,
    /// Não há mensagens antes da primeira deste pedaço.
    pub at_start: bool,
    /// Não há mensagens depois da última (é o fim da conversa).
    pub at_end: bool,
}

impl<M> ChatSlice<M> {
    pub fn new(messages: Vec<M>, at_start: bool, at_end: bool) -> Self {
        Self {
            messages,
            at_start,
            at_end,
        }
    }
}

/// De onde vêm as mensagens (o banco da aplicação, um servidor, dados de
/// teste). As buscas são assíncronas; uma fonte síncrona devolve
/// `Task::ready`. Cada busca devolve as mensagens em ordem (mais antiga
/// primeiro).
pub trait ChatHistorySource: 'static {
    /// A mensagem como a aplicação a guarda. É clonada para desenhar cada
    /// linha: use `Rc`/`Arc` para dados grandes.
    type Message: Clone + 'static;
    /// A chave estável da mensagem (o id do banco).
    type Key: Clone + Eq + Hash + 'static;

    fn key(message: &Self::Message) -> Self::Key;

    /// As últimas `limit` mensagens da conversa (`at_end` verdadeiro).
    fn latest(&self, limit: usize, cx: &mut App) -> Task<ChatSlice<Self::Message>>;

    /// Até `limit` mensagens imediatamente antes de `before` (sem ela).
    /// Só `at_start` é lido.
    fn older(
        &self,
        before: &Self::Key,
        limit: usize,
        cx: &mut App,
    ) -> Task<ChatSlice<Self::Message>>;

    /// Até `limit` mensagens imediatamente depois de `after` (sem ela). Só
    /// `at_end` é lido.
    fn newer(
        &self,
        after: &Self::Key,
        limit: usize,
        cx: &mut App,
    ) -> Task<ChatSlice<Self::Message>>;

    /// Uma janela com `target`, até `before` mensagens antes dela e `after`
    /// depois; `None` se a mensagem não existe (apagada).
    fn around(
        &self,
        target: &Self::Key,
        before: usize,
        after: usize,
        cx: &mut App,
    ) -> Task<Option<ChatSlice<Self::Message>>>;
}

/// O que a linha de uma mensagem recebe para se desenhar.
pub struct ChatRow<M> {
    pub message: M,
    /// A mensagem anterior na conversa (agrupar por autor, pílula de data),
    /// também na primeira linha da janela: cada página vem com uma mensagem a
    /// mais de cada lado. `None` só na primeira da conversa.
    pub previous: Option<M>,
    /// A seguinte (`None` só na última da conversa).
    pub next: Option<M>,
    /// A mensagem citada que [`ChatHistory::jump_to`] acabou de trazer à
    /// vista (`ChatMessage::highlighted`).
    pub highlighted: bool,
    /// É a primeira mensagem da conversa (não só da janela).
    pub first_in_conversation: bool,
}

type Arrived<S> = Box<dyn FnOnce(&mut ChatHistory<S>, &mut Context<ChatHistory<S>>)>;

type RenderMessage<M> = Rc<dyn Fn(ChatRow<M>, &mut Window, &mut App) -> AnyElement>;

/// A rolagem até a mensagem citada ([`ChatHistory::jump_to`]).
#[derive(Clone)]
struct Jump<K> {
    key: K,
    stage: JumpStage,
    /// Sem animar a viagem ([`ChatHistory::reveal`]): a linha vai direto
    /// para o centro.
    instant: bool,
}

#[derive(Clone, Copy)]
enum JumpStage {
    /// Esperando um quadro com a linha medida. `placed`: a lista já foi
    /// posta perto dela (estava longe demais para animar o caminho todo).
    Locate { placed: bool },
    /// Rolando: `applied` de `distance` já andou; `expected` é onde a lista
    /// ficou depois do último passo (outro valor = a pessoa rolou).
    Glide {
        start: Instant,
        distance: Pixels,
        applied: Pixels,
        expected: ListPlace,
    },
}

/// Para onde a janela está crescendo.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Load {
    Older,
    Newer,
    /// Uma janela nova (o fim, ou em volta de uma citação).
    Window,
}

/// O histórico de uma conversa: a janela de mensagens carregadas, a lista
/// virtual e as buscas em curso. Guarde num `Entity` ([`ChatHistory::new`]).
pub struct ChatHistory<S: ChatHistorySource> {
    source: Rc<S>,
    messages: VecDeque<S::Message>,
    /// Chave → posição absoluta; a posição da primeira carregada é `first`.
    positions: HashMap<S::Key, i64>,
    first: i64,
    at_start: bool,
    at_end: bool,
    list: ListState,
    scroll: ChatScroll,
    loading: Option<Load>,
    task: Option<Task<()>>,
    /// A rolagem até uma citação, quadro a quadro.
    jump: Option<Jump<S::Key>>,
    highlight: Option<S::Key>,
    highlight_task: Option<Task<()>>,
    /// Mensagens novas que chegaram com a janela longe do fim.
    unseen: usize,
    /// Mensagens novas que chegaram enquanto uma janela nova vinha: entram
    /// quando ela chegar (ou viram `unseen`, se ela não for o fim).
    pending: Vec<S::Message>,
    /// Uma página que chegou e entra no próximo desenho da lista.
    arrived: Option<Arrived<S>>,
    /// A mensagem logo antes da primeira da janela e a logo depois da
    /// última (buscadas junto com cada página, não desenhadas): a primeira e
    /// a última linha sabem se a vizinha é do mesmo dia e do mesmo autor, e
    /// não mudam de altura quando a página vizinha chega (a tela andava).
    before: Option<S::Message>,
    after: Option<S::Message>,
    page: usize,
    images: Entity<MediaImageCache>,
    /// As linhas que a lista montou neste quadro (à vista e a margem de
    /// pré-medição acima e abaixo): perto da borda da janela, a próxima página.
    rendered: Rc<std::cell::Cell<Option<(usize, usize)>>>,
    /// As do último quadro desenhado.
    last_rows: Option<(usize, usize)>,
    /// A rolagem do último quadro e quando ela mudou pela última vez (a data
    /// flutuante aparece enquanto a conversa rola).
    /// A linha do alto (pela chave) e quanto dela já passou: não muda com
    /// páginas entrando nem com linhas fora da tela sendo medidas, só quando
    /// a conversa rola de fato.
    last_offset: Option<(Option<S::Key>, ListPlace)>,
    scrolled_at: Option<Instant>,
    sticky_wake: Option<Task<()>>,
}

impl<S: ChatHistorySource> ChatHistory<S> {
    /// Primeira linha visível a menos disso do começo (ou do fim) da janela:
    /// busca a página seguinte naquele sentido.
    pub const THRESHOLD: usize = 25;
    /// Mensagens por busca (o Zed usa 50 no chat).
    pub const PAGE: usize = 50;
    // Reserva síncrona para o primeiro layout. O restante é medido entre quadros.
    const OVERDRAW: f32 = 256.;
    /// Teto da janela; passando, solta as mensagens do lado longe da tela.
    pub const MAX_LOADED: usize = 1500;
    /// Quanto tempo a mensagem citada fica destacada depois que a rolagem
    /// termina. O coss pulsa o anel por 420 ms; aqui (decisão do usuário de
    /// 30/11/2026, "durar o suficiente pra pessoa acompanhar") ele entra em
    /// 200 ms, fica e sai nos últimos 500 ms, como o destaque do WhatsApp.
    /// O roteiro `quote` da suíte (`script::CONVERSATION_SUITE`) cobra o tempo
    /// à vista com `dwell … MIN MAX`: mudou aqui, mude os limites lá.
    pub const HIGHLIGHT: Duration = Duration::from_millis(2000);
    /// Duração da rolagem até a citação: [`Self::JUMP_MIN`] mais
    /// [`Self::JUMP_PER_SCREEN`] por tela de distância, até [`Self::JUMP_MAX`]
    /// (o coss usa o `scrollIntoView` suave do navegador, rápido demais para
    /// acompanhar numa conversa longa).
    pub const JUMP_MIN: Duration = Duration::from_millis(450);
    pub const JUMP_PER_SCREEN: Duration = Duration::from_millis(150);
    pub const JUMP_MAX: Duration = Duration::from_millis(900);
    /// Citação longe e abaixo: a lista salta para tantas linhas antes dela.
    const NEAR_ROWS: usize = 12;

    /// A duração da rolagem até a citação para `distance` px numa área de
    /// `view` px.
    pub fn jump_duration(distance: Pixels, view: Pixels) -> Duration {
        let screens = if view > px(0.) {
            (distance.abs() / view).min(3.)
        } else {
            0.
        };
        (Self::JUMP_MIN + Self::JUMP_PER_SCREEN.mul_f32(screens)).min(Self::JUMP_MAX)
    }

    /// Começa pelo fim da conversa.
    pub fn new(source: S, cx: &mut Context<Self>) -> Self {
        let mut history = Self::empty(source, cx);
        history.load_latest(cx);
        history
    }

    /// Sem mensagens e sem busca em curso.
    fn empty(source: S, cx: &mut Context<Self>) -> Self {
        // Só as linhas próximas precisam de layout síncrono ao abrir.
        // A Scroll Area mede o restante aos poucos para estabilizar a barra.
        // A linha cortada pelo alto que muda de altura (a prévia que chega)
        // cresce para fora da tela, sem empurrar o que se lê.
        let list =
            ListState::new(0, ListAlignment::Bottom, px(Self::OVERDRAW)).anchor_cut_item_end();
        // As bordas da janela são conferidas a cada quadro desenhado
        // (`after_layout`), não no aviso de rolagem da lista: ele só vem da
        // roda do mouse, e o teclado, a barra e `scroll_to` também rolam.
        let scroll = ChatScroll::from_list(list.clone());
        Self {
            source: Rc::new(source),
            messages: VecDeque::new(),
            positions: HashMap::new(),
            first: 0,
            at_start: false,
            at_end: true,
            list,
            scroll,
            loading: None,
            task: None,
            jump: None,
            highlight: None,
            highlight_task: None,
            unseen: 0,
            pending: Vec::new(),
            arrived: None,
            before: None,
            after: None,
            page: Self::PAGE,
            images: MediaImageCache::new(MediaImageCache::DEFAULT_BUDGET, cx),
            rendered: Rc::default(),
            last_rows: None,
            last_offset: None,
            scrolled_at: None,
            sticky_wake: None,
        }
    }

    /// Mensagens por busca (padrão [`Self::PAGE`]).
    pub fn with_page_size(mut self, page: usize) -> Self {
        self.page = page.max(1);
        self
    }

    /// A fonte das mensagens (o app acrescenta a que enviou nela antes do
    /// [`Self::push`]).
    pub fn source(&self) -> &S {
        &self.source
    }

    pub fn scroll(&self) -> &ChatScroll {
        &self.scroll
    }

    /// O cache das fotos da conversa (teto de memória, ver [`MediaImageCache`]).
    pub fn image_cache(&self) -> &Entity<MediaImageCache> {
        &self.images
    }

    pub fn list_state(&self) -> &ListState {
        &self.list
    }

    /// Mensagens carregadas.
    pub fn len(&self) -> usize {
        self.messages.len()
    }

    pub fn is_empty(&self) -> bool {
        self.messages.is_empty()
    }

    pub fn get(&self, ix: usize) -> Option<&S::Message> {
        self.messages.get(ix)
    }

    /// Índice na janela de uma mensagem carregada.
    pub fn index_of(&self, key: &S::Key) -> Option<usize> {
        let position = *self.positions.get(key)?;
        usize::try_from(position - self.first).ok()
    }

    /// A janela vai até a primeira mensagem da conversa.
    pub fn at_start(&self) -> bool {
        self.at_start
    }

    /// A janela vai até a última mensagem da conversa.
    pub fn at_end(&self) -> bool {
        self.at_end
    }

    /// Alguma busca em curso.
    pub fn is_loading(&self) -> bool {
        self.loading.is_some()
    }

    /// Mensagens novas que chegaram enquanto a janela estava longe do fim.
    pub fn unseen(&self) -> usize {
        self.unseen
    }

    /// Uma mensagem nova no fim da conversa (recebida ou enviada daqui). Com
    /// a janela longe do fim, ela só é contada ([`Self::unseen`]): entra
    /// quando a leitura chegar lá. Para a enviada daqui, chame
    /// `scroll().set_at_bottom(true)` antes, como no coss.
    pub fn push(&mut self, message: S::Message, cx: &mut Context<Self>) {
        // Uma janela nova está vindo: a mensagem espera por ela (senão a
        // troca da janela a apagaria).
        if self.loading == Some(Load::Window) {
            self.pending.push(message);
            cx.notify();
            return;
        }
        if !self.at_end {
            self.unseen += 1;
            cx.notify();
            return;
        }
        let key = S::key(&message);
        // A mesma mensagem de novo (reenvio, eco do servidor): troca a que
        // está carregada em vez de duplicar a chave.
        if self.index_of(&key).is_some() {
            self.update(&key, move |old| *old = message, cx);
            return;
        }
        let position = self.first + self.messages.len() as i64;
        self.positions.insert(key, position);
        self.messages.push_back(message);
        let len = self.messages.len();
        self.list.splice(len - 1..len - 1, 1);
        // A anterior pode mudar de forma (agrupamento com a nova).
        if len >= 2 {
            self.list.remeasure_items(len - 2..len - 1);
        }
        // O teto protege o que está à vista, não só a mensagem nova: lendo
        // lá em cima, quem sai é o fim (e volta ao descer).
        let visible = self.visible_range(0);
        self.trim(visible, cx);
        cx.notify();
    }

    /// Muda uma mensagem carregada (edição, reação, recibo, mídia baixada) e
    /// mede de novo só a linha dela. Devolve se a mensagem estava carregada.
    pub fn update(
        &mut self,
        key: &S::Key,
        change: impl FnOnce(&mut S::Message),
        cx: &mut Context<Self>,
    ) -> bool {
        let Some(ix) = self.index_of(key) else {
            return false;
        };
        if let Some(message) = self.messages.get_mut(ix) {
            change(message);
        }
        self.list.remeasure_items(ix..ix + 1);
        cx.notify();
        true
    }

    /// Tira uma mensagem carregada (apagada para todos, por exemplo).
    pub fn remove(&mut self, key: &S::Key, cx: &mut Context<Self>) -> bool {
        let Some(ix) = self.index_of(key) else {
            return false;
        };
        self.messages.remove(ix);
        self.reindex();
        self.list.splice(ix..ix + 1, 0);
        // As vizinhas podem mudar de forma (agrupamento).
        let len = self.messages.len();
        let from = ix.saturating_sub(1);
        let to = (ix + 1).min(len);
        if from < to {
            self.list.remeasure_items(from..to);
        }
        cx.notify();
        true
    }

    /// Rola suave até a mensagem `key`, centrada, e a destaca quando chega.
    /// Carregada, começa já (de longe, a lista salta para perto dela e anima
    /// o último trecho); senão, carrega uma janela em volta dela e rola
    /// quando chegar. O último pedido vale: uma busca em curso (página,
    /// outra citação, o fim) é cancelada. Devolve sempre `true`.
    pub fn jump_to(&mut self, key: S::Key, cx: &mut Context<Self>) -> bool {
        self.jump(key, false, cx)
    }

    /// Como [`Self::jump_to`], mas sem animar a viagem: a mensagem `key` (a
    /// milhares de linhas, se for) aparece já no centro e destacada por
    /// [`Self::HIGHLIGHT`]. É o "pular até a mensagem" de um resultado de
    /// busca, de uma favorita ou de uma resposta numa conversa recém-aberta.
    pub fn reveal(&mut self, key: S::Key, cx: &mut Context<Self>) -> bool {
        self.jump(key, true, cx)
    }

    /// Abre a conversa já na mensagem `key` ([`Self::reveal`]), sem
    /// carregar o fim antes. Se ela não existe mais, abre pelo fim.
    pub fn new_at(source: S, key: S::Key, cx: &mut Context<Self>) -> Self {
        let mut history = Self::empty(source, cx);
        history.at_end = false;
        history.jump(key, true, cx);
        history
    }

    /// A mensagem destacada agora (pela citação ou pelo salto).
    pub fn highlighted(&self) -> Option<&S::Key> {
        self.highlight.as_ref()
    }

    fn jump(&mut self, key: S::Key, instant: bool, cx: &mut Context<Self>) -> bool {
        // A busca em curso perde a vez (uma página que entrasse no meio da
        // rolagem mudaria o alvo de lugar).
        self.task = None;
        self.loading = None;
        self.arrived = None;
        self.highlight = None;
        self.highlight_task = None;
        // Mensagens que esperavam a janela cancelada entram agora.
        self.take_pending(cx);
        // A rolagem até o fim em curso também para.
        self.scroll.stop_glide();
        if self.index_of(&key).is_some() {
            self.jump = Some(Jump {
                key,
                stage: JumpStage::Locate { placed: false },
                instant,
            });
            cx.notify();
            return true;
        }
        self.jump = None;
        let half = self.page;
        let task = self.source.around(&key, half + 1, half + 1, cx);
        self.loading = Some(Load::Window);
        self.task = Some(cx.spawn(async move |this, cx| {
            let slice = task.await;
            this.update(cx, |history, cx| {
                history.loading = None;
                // Uma janela sem a pedida (apagada entre a citação e o salto)
                // vale como ausente: trocar a lista por ela deixaria a
                // conversa no fim de um trecho qualquer, longe de tudo.
                let slice = slice.filter(|slice| slice.messages.iter().any(|m| S::key(m) == key));
                if let Some(slice) = slice {
                    history.replace(slice);
                    // A janela em volta da citada, medida de uma vez: a
                    // rolagem até ela precisa da distância (uma vez por
                    // salto; abrir a conversa e as páginas não pagam isso).
                    history.list.measure_unmeasured();
                    history.take_pending(cx);
                    history.scroll.set_at_bottom(false);
                    if history.index_of(&key).is_some() {
                        history.jump = Some(Jump {
                            key,
                            stage: JumpStage::Locate { placed: false },
                            instant,
                        });
                    }
                } else if history.messages.is_empty() {
                    // Abrindo nela e ela não existe mais: abre pelo fim.
                    history.load_latest(cx);
                    return;
                } else {
                    // A citada não existe mais: as que esperavam entram.
                    history.take_pending(cx);
                }
                cx.notify();
            })
            .ok();
        }));
        cx.notify();
        true
    }

    /// Para a rolagem até uma citação em curso e tira o destaque (o
    /// `cancelJumpRef.current?.()` e `setHighlightedId(null)` do `onReply`
    /// da demonstração do coss): responder no meio dela não deixa a lista
    /// andando atrás da mensagem levantada.
    pub fn cancel_jump(&mut self, cx: &mut Context<Self>) {
        if self.loading == Some(Load::Window) {
            self.task = None;
            self.loading = None;
            self.take_pending(cx);
        }
        self.jump = None;
        self.arrived = None;
        self.highlight = None;
        self.highlight_task = None;
        self.scroll.stop_glide();
        cx.notify();
    }

    /// Uma rolagem até citação em curso.
    pub fn is_jumping(&self) -> bool {
        self.jump.is_some()
    }

    /// O botão de ir ao fim: com o fim carregado, rola até ele; senão
    /// carrega o fim de novo (uma janela nova) e vai para lá.
    pub fn scroll_to_latest(&mut self, cx: &mut Context<Self>) {
        // Ir ao fim vale mais que a citação de antes.
        self.jump = None;
        self.highlight = None;
        self.highlight_task = None;
        // Uma busca em curso (a janela de uma citação) perde a vez: chegando
        // depois, ela trocaria o fim pela janela antiga.
        self.task = None;
        self.loading = None;
        self.arrived = None;
        self.take_pending(cx);
        if self.at_end {
            self.scroll.scroll_to_latest(cx);
            cx.notify();
            return;
        }
        self.load_latest(cx);
    }

    /// Troca a janela pelo fim da conversa.
    fn load_latest(&mut self, cx: &mut Context<Self>) {
        let task = self.source.latest(self.page + 1, cx);
        self.loading = Some(Load::Window);
        self.task = Some(cx.spawn(async move |this, cx| {
            let slice = task.await;
            this.update(cx, |history, cx| {
                history.loading = None;
                history.replace(slice);
                history.take_pending(cx);
                history.scroll.reset(true);
                cx.notify();
            })
            .ok();
        }));
        cx.notify();
    }

    /// As mensagens que chegaram enquanto a janela nova vinha: no fim, as que
    /// ela ainda não tem entram; longe dele, viram `unseen`.
    fn take_pending(&mut self, cx: &mut Context<Self>) {
        for message in std::mem::take(&mut self.pending) {
            if self.index_of(&S::key(&message)).is_none() {
                self.push(message, cx);
            }
        }
    }

    /// Uma janela nova no lugar da atual.
    fn replace(&mut self, slice: ChatSlice<S::Message>) {
        let mut messages: VecDeque<S::Message> = slice.messages.into();
        // A mensagem a mais de cada lado é só vizinha (a janela não a desenha).
        self.before = if !slice.at_start && messages.len() > 1 {
            messages.pop_front()
        } else {
            None
        };
        self.after = if !slice.at_end && messages.len() > 1 {
            messages.pop_back()
        } else {
            None
        };
        self.messages = messages;
        self.first = 0;
        self.reindex();
        self.at_start = slice.at_start;
        self.at_end = slice.at_end;
        if self.at_end {
            self.unseen = 0;
        }
        self.list.reset(self.messages.len());
        self.last_rows = None;
        // Longe do fim, a conversa não segue mensagens novas e mostra o
        // botão de ir ao fim.
        self.scroll.set_detached(!self.at_end);
        if !self.at_end {
            self.scroll.set_at_bottom(false);
        }
    }

    fn reindex(&mut self) {
        self.positions.clear();
        for (ix, message) in self.messages.iter().enumerate() {
            self.positions
                .insert(S::key(message), self.first + ix as i64);
        }
    }

    /// A rolagem mudou: busca a página seguinte perto das bordas da janela.
    fn visible(&mut self, range: Range<usize>, cx: &mut Context<Self>) {
        if self.loading.is_some() || self.messages.is_empty() {
            return;
        }
        if range.start < Self::THRESHOLD && !self.at_start {
            self.load_older(cx);
        } else if !self.at_end && range.end + Self::THRESHOLD >= self.messages.len() {
            self.load_newer(cx);
        }
    }

    fn load_older(&mut self, cx: &mut Context<Self>) {
        let Some(first) = self.messages.front().map(S::key) else {
            return;
        };
        let task = self.source.older(&first, self.page + 1, cx);
        self.loading = Some(Load::Older);
        self.task = Some(cx.spawn(async move |this, cx| {
            let slice = task.await;
            this.update(cx, |history, cx| {
                // A página entra no quadro em que a lista é desenhada, logo
                // antes do layout (`apply_arrived`): entrando aqui, um giro da
                // roda antes do quadro seguinte via as linhas novas sem
                // medida (altura zero) e saltava a página inteira. O layout
                // mede as linhas novas perto da tela (a margem de pré-medição);
                // medir a página toda de uma vez custava 15 ms por página.
                history.arrived = Some(Box::new(move |history, cx| {
                    history.loading = None;
                    // A janela mudou no meio (uma citação, o fim): descarta. Com o
                    // polegar da barra na mão, também (a página voltaria a mudar a
                    // lista debaixo do ponteiro); ao soltar, ela é pedida de novo.
                    if history.messages.front().map(S::key).as_ref() != Some(&first)
                        || history.list.is_scrollbar_dragging()
                    {
                        return;
                    }
                    let mut messages = slice.messages;
                    history.at_start = slice.at_start || messages.is_empty();
                    // A mais antiga da página vira a vizinha de antes; a antiga
                    // primeira já tinha esta vizinha, e não muda de altura.
                    history.before = if !history.at_start && messages.len() > 1 {
                        Some(messages.remove(0))
                    } else {
                        None
                    };
                    let count = messages.len();
                    for message in messages.into_iter().rev() {
                        history.first -= 1;
                        history.positions.insert(S::key(&message), history.first);
                        history.messages.push_front(message);
                    }
                    // Antes da primeira visível: a lista mantém a âncora.
                    history.list.splice(0..0, count);
                    history.scroll.rows_changed_above(count as isize);
                    let visible = history.visible_range(count);
                    history.trim(visible, cx);
                    cx.notify();
                }));
                cx.notify();
            })
            .ok();
        }));
        cx.notify();
    }

    fn load_newer(&mut self, cx: &mut Context<Self>) {
        let Some(last) = self.messages.back().map(S::key) else {
            return;
        };
        let task = self.source.newer(&last, self.page + 1, cx);
        self.loading = Some(Load::Newer);
        self.task = Some(cx.spawn(async move |this, cx| {
            let slice = task.await;
            this.update(cx, |history, cx| {
                history.arrived = Some(Box::new(move |history, cx| {
                    history.loading = None;
                    if history.messages.back().map(S::key).as_ref() != Some(&last)
                        || history.list.is_scrollbar_dragging()
                    {
                        return;
                    }
                    let mut messages = slice.messages;
                    let old_len = history.messages.len();
                    history.at_end = slice.at_end || messages.is_empty();
                    history.after = if !history.at_end && messages.len() > 1 {
                        messages.pop()
                    } else {
                        None
                    };
                    let count = messages.len();
                    for message in messages {
                        let position = history.first + history.messages.len() as i64;
                        history.positions.insert(S::key(&message), position);
                        history.messages.push_back(message);
                    }
                    history.list.splice(old_len..old_len, count);
                    if history.at_end {
                        history.unseen = 0;
                        history.scroll.set_detached(false);
                    }
                    let visible = history.visible_range(0);
                    history.trim(visible, cx);
                    cx.notify();
                }));
                cx.notify();
            })
            .ok();
        }));
        cx.notify();
    }

    /// A página que chegou, aplicada no desenho da lista (antes do layout
    /// dela no mesmo quadro: as linhas novas são medidas antes de qualquer
    /// rolagem chegar).
    fn apply_arrived(&mut self, cx: &mut Context<Self>) {
        if let Some(apply) = self.arrived.take() {
            apply(self, cx);
        }
    }

    /// As linhas perto da tela (a primeira à vista e uma tela de cada lado).
    /// `shift`: linhas que entraram antes delas depois do quadro medido.
    fn visible_range(&self, shift: usize) -> Range<usize> {
        let len = self.messages.len();
        match self.last_rows {
            Some((first, last)) => (first + shift).min(len)..(last + shift + 1).min(len),
            None => len.saturating_sub(Self::PAGE)..len,
        }
    }

    /// Janela maior que o teto: solta mensagens do lado longe de `keep`.
    fn trim(&mut self, keep: Range<usize>, _cx: &mut Context<Self>) {
        let len = self.messages.len();
        // Arrastando a barra: o corte espera (a próxima página o faz).
        if len <= Self::MAX_LOADED || self.list.is_scrollbar_dragging() {
            return;
        }
        let extra = len - Self::MAX_LOADED;
        let room_before = keep.start;
        let room_after = len.saturating_sub(keep.end);
        if room_before >= room_after {
            // Solta do começo; a âncora está depois e anda junto.
            let drop = extra.min(room_before);
            for message in self.messages.drain(..drop) {
                self.positions.remove(&S::key(&message));
                // A última que sai fica de vizinha da nova primeira.
                self.before = Some(message);
            }
            self.first += drop as i64;
            self.list.splice(0..drop, 0);
            self.scroll.rows_changed_above(-(drop as isize));
            if drop > 0 {
                self.at_start = false;
            }
        } else {
            let drop = extra.min(room_after);
            let mut dropped = self.messages.drain(len - drop..);
            if let Some(first) = dropped.next() {
                // A primeira que sai fica de vizinha da nova última.
                self.positions.remove(&S::key(&first));
                self.after = Some(first);
            }
            for message in dropped {
                self.positions.remove(&S::key(&message));
            }
            self.list.splice(len - drop..len, 0);
            if drop > 0 {
                self.at_end = false;
                self.scroll.set_detached(true);
            }
        }
    }

    fn set_highlight(&mut self, key: S::Key, cx: &mut Context<Self>) {
        self.highlight = Some(key);
        self.highlight_task = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(Self::HIGHLIGHT).await;
            this.update(cx, |history, cx| {
                history.highlight = None;
                cx.notify();
            })
            .ok();
        }));
    }

    /// Depois do layout: centraliza a mensagem trazida à vista. No quadro em
    /// que ela fica no alto, a lista mede as linhas acima dela; no seguinte,
    /// desce a tela para a mensagem ficar a um terço da altura.
    fn after_layout(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        // Perto de uma borda da janela: a próxima página, depois do quadro
        // (a lista está no meio do desenho).
        // As linhas que estão na tela, pelas posições medidas: as desenhadas
        // neste quadro incluem as de fora dela (a margem de pré-medição e a
        // medida de todas antes do arrasto da barra), e uma linha 0 medida
        // fora da tela pedia a página anterior sem parar.
        let rendered = self.rendered.take().and(self.on_screen_rows());
        if rendered.is_some() {
            self.last_rows = rendered;
        }
        // A data flutuante: a rolagem mudou agora (a pessoa rolando, não
        // uma página entrando, que mantém a distância até o fim).
        let offset = {
            let place = ListPlace::of(&self.list);
            (self.messages.get(place.item_ix).map(S::key), place)
        };
        if self
            .last_offset
            .as_ref()
            .is_some_and(|last| last.0 != offset.0 || !last.1.same_in_row(offset.1))
        {
            let first = self
                .scrolled_at
                .is_none_or(|at| crate::clock::since(at) >= Self::STICKY_DATE);
            self.scrolled_at = Some(crate::clock::instant());
            if first {
                cx.notify();
            }
            // Um despertador por vez: quando a rolagem para, a data some.
            if self.sticky_wake.is_none() {
                self.sticky_wake = Some(cx.spawn(async move |this, cx| {
                    loop {
                        cx.background_executor()
                            .timer(Duration::from_millis(200))
                            .await;
                        let done = this
                            .update(cx, |history, cx| {
                                let done = history
                                    .scrolled_at
                                    .is_none_or(|at| crate::clock::since(at) >= Self::STICKY_DATE);
                                if done {
                                    history.sticky_wake = None;
                                    cx.notify();
                                }
                                done
                            })
                            .unwrap_or(true);
                        if done {
                            break;
                        }
                    }
                }));
            }
        }
        self.last_offset = Some(offset);
        // Com o polegar da barra arrastado, nada entra nem sai da janela: uma
        // página que entrasse no meio mudaria a altura da lista debaixo do
        // ponteiro (o polegar piscava, corria e parava antes do alto). Ao
        // soltar, o quadro seguinte busca o que faltar.
        if self.loading.is_none()
            && self.jump.is_none()
            && !self.list.is_scrollbar_dragging()
            && let Some((first, last)) = rendered
        {
            let rows = first..last + 1;
            let this = cx.entity().downgrade();
            window.defer(cx, move |_, cx| {
                this.update(cx, |history, cx| history.visible(rows, cx))
                    .ok();
            });
        }
        self.step_jump(window, cx);
    }

    /// Quanto a data flutuante fica depois da última rolagem.
    pub const STICKY_DATE: Duration = Duration::from_millis(1200);

    /// A data flutuante a mostrar agora: a da primeira linha na tela, se a
    /// conversa rolou há pouco e a pílula da própria linha não está à vista
    /// (ela já mostra a data).
    fn sticky_date(&self, label: &dyn Fn(&S::Message) -> SharedString) -> Option<SharedString> {
        if self
            .scrolled_at
            .is_none_or(|at| crate::clock::since(at) >= Self::STICKY_DATE)
        {
            return None;
        }
        let (first, _) = self.on_screen_rows()?;
        let message = self.messages.get(first)?;
        let text = label(message);
        let previous = match first.checked_sub(1) {
            Some(p) => self.messages.get(p),
            None => self.before.as_ref(),
        };
        let starts_day = previous.is_none_or(|p| label(p) != text);
        // O começo do dia com a linha descendo da borda: a pílula dela está
        // à vista.
        if starts_day
            && self
                .row_position(first)
                .is_some_and(|(top, _)| top > px(-24.))
        {
            return None;
        }
        Some(text)
    }

    /// A primeira e a última linha com alguma parte na área visível.
    fn on_screen_rows(&self) -> Option<(usize, usize)> {
        let len = self.messages.len();
        if len == 0 {
            return None;
        }
        let first = self.list.logical_scroll_top().item_ix.min(len - 1);
        let bottom =
            -self.list.scroll_px_offset_for_scrollbar().y + self.list.viewport_bounds().size.height;
        let mut last = first;
        // Uma linha ainda sem medida tem altura zero: não está na tela.
        while last + 1 < len
            && let (Some(top), Some(end)) =
                (self.list.item_top(last + 1), self.list.item_top(last + 2))
            && top < bottom
            && end > top
        {
            last += 1;
        }
        Some((first, last))
    }

    /// Onde a linha `ix` está em relação ao alto da área visível e a altura
    /// dela, pelas alturas medidas; `None` se ela ainda não foi medida.
    fn row_position(&self, ix: usize) -> Option<(Pixels, Pixels)> {
        let top = self.list.item_top(ix)?;
        let height = self.list.item_top(ix + 1)? - top;
        if height <= px(0.) {
            return None;
        }
        let scrolled = -self.list.scroll_px_offset_for_scrollbar().y;
        Some((top - scrolled, height))
    }

    /// Quanto rolar (positivo desce) para a linha ficar no centro da área
    /// visível; uma linha mais alta que a área fica com o alto à vista. Perto
    /// das pontas da lista, só o que dá para rolar (a linha fica mais acima
    /// ou mais abaixo do centro, como no navegador).
    fn center_delta(&self, ix: usize) -> Option<Pixels> {
        let (top, height) = self.row_position(ix)?;
        let view = self.list.viewport_bounds().size.height;
        let goal = ((view - height) / 2.).max(px(0.));
        let scrolled = -self.list.scroll_px_offset_for_scrollbar().y;
        let max = self.list.max_offset_for_scrollbar().y;
        Some((top - goal).clamp(-scrolled, (max - scrolled).max(px(0.))))
    }

    /// Um quadro da rolagem até a citação: mede, põe a lista perto se a
    /// linha estiver longe, anima com a curva do coss e, no fim, destaca.
    fn step_jump(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(jump) = self.jump.clone() else {
            return;
        };
        let Some(ix) = self.index_of(&jump.key) else {
            self.jump = None;
            return;
        };
        let view = self.list.viewport_bounds().size.height;
        match jump.stage {
            JumpStage::Locate { placed } => {
                let delta = self.center_delta(ix);
                // Perto (dentro do que a lista mede em volta da tela): anima o
                // caminho todo. Longe ou sem medida: salta para logo depois
                // dela (ela fica logo acima da tela) e anima o último trecho.
                let near = delta.is_some_and(|d| d.abs() <= px(crate::chat::LIST_OVERDRAW) + view);
                match delta {
                    Some(delta) if near || placed => {
                        // Subindo, a conversa deixa de seguir o fim.
                        if delta < px(-0.5) {
                            self.scroll.set_at_bottom(false);
                        }
                        if jump.instant || cx.reduce_motion() || delta.abs() < px(0.5) {
                            crate::scroll_area::scroll_list_by(&self.list, delta);
                            self.finish_jump(jump.key, cx);
                        } else {
                            self.jump = Some(Jump {
                                key: jump.key,
                                stage: JumpStage::Glide {
                                    start: window.frame_time(cx),
                                    distance: delta,
                                    applied: px(0.),
                                    expected: ListPlace::of(&self.list),
                                },
                                instant: false,
                            });
                        }
                    }
                    _ if placed => {
                        // Ainda sem medida depois de posta perto: leva ao alto.
                        self.list.scroll_to(ListOffset {
                            item_ix: ix,
                            offset_in_item: px(0.),
                        });
                        self.finish_jump(jump.key, cx);
                    }
                    _ if jump.instant => {
                        // Sem viagem: a linha no alto; o próximo quadro, com
                        // ela medida, a centra.
                        self.scroll.set_at_bottom(false);
                        self.list.scroll_to(ListOffset {
                            item_ix: ix,
                            offset_in_item: px(0.),
                        });
                        self.jump = Some(Jump {
                            key: jump.key,
                            stage: JumpStage::Locate { placed: true },
                            instant: true,
                        });
                    }
                    _ => {
                        // Longe: a lista vai para o lado de onde se vem, com
                        // a linha logo fora da tela (acima, subindo; abaixo,
                        // descendo), e a animação a traz.
                        let above = self.list.logical_scroll_top().item_ix > ix;
                        self.scroll.set_at_bottom(false);
                        self.list.scroll_to(ListOffset {
                            item_ix: if above {
                                (ix + Self::NEAR_ROWS).min(self.messages.len().saturating_sub(1))
                            } else {
                                ix.saturating_sub(Self::NEAR_ROWS)
                            },
                            offset_in_item: px(0.),
                        });
                        self.jump = Some(Jump {
                            key: jump.key,
                            stage: JumpStage::Locate { placed: true },
                            instant: false,
                        });
                    }
                }
                window.request_animation_frame();
            }
            JumpStage::Glide {
                start,
                distance,
                applied,
                expected,
            } => {
                // A pessoa rolou no meio: fica onde ela deixou e destaca.
                if !ListPlace::of(&self.list).same(expected) {
                    self.finish_jump(jump.key, cx);
                    return;
                }
                // As linhas medidas no caminho mudam o alvo: refaz a conta.
                let distance = self
                    .center_delta(ix)
                    .map_or(distance, |remaining| applied + remaining);
                let view = self.list.viewport_bounds().size.height;
                let elapsed = window.frame_time(cx).saturating_duration_since(start);
                let t = (elapsed.as_secs_f32() / Self::jump_duration(distance, view).as_secs_f32())
                    .clamp(0., 1.);
                let goal = distance * crate::style::ease(t);
                crate::scroll_area::scroll_list_by(&self.list, goal - applied);
                if t >= 1. {
                    self.finish_jump(jump.key, cx);
                } else {
                    self.jump = Some(Jump {
                        key: jump.key,
                        stage: JumpStage::Glide {
                            start,
                            distance,
                            applied: goal,
                            expected: ListPlace::of(&self.list),
                        },
                        instant: false,
                    });
                }
                window.request_animation_frame();
            }
        }
    }

    fn finish_jump(&mut self, key: S::Key, cx: &mut Context<Self>) {
        self.jump = None;
        self.set_highlight(key, cx);
        cx.notify();
    }

    /// A conversa: a [`ChatConversation`] em lista virtual, com `render`
    /// desenhando cada mensagem, e o indicador de busca no alto (ou no fim).
    pub fn conversation(
        entity: &Entity<Self>,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        jump_label: impl Into<SharedString>,
        render: impl Fn(ChatRow<S::Message>, &mut Window, &mut App) -> AnyElement + 'static,
    ) -> ChatHistoryView<S> {
        ChatHistoryView {
            entity: entity.clone(),
            id: id.into(),
            label: label.into(),
            jump_label: jump_label.into(),
            render: Rc::new(render),
            overlay: None,
            inactive: false,
            paused: false,
            empty: None,
            sticky_date: None,
            surface: None,
            over_image: false,
        }
    }

    fn row(&self, ix: usize) -> Option<ChatRow<S::Message>> {
        let message = self.messages.get(ix)?.clone();
        Some(ChatRow {
            highlighted: self
                .highlight
                .as_ref()
                .is_some_and(|key| *key == S::key(&message)),
            previous: match ix.checked_sub(1) {
                Some(p) => self.messages.get(p).cloned(),
                None => self.before.clone(),
            },
            next: match self.messages.get(ix + 1) {
                Some(next) => Some(next.clone()),
                None => self.after.clone(),
            },
            first_in_conversation: ix == 0 && self.at_start,
            message,
        })
    }
}

/// A conversa de um [`ChatHistory`] ([`ChatHistory::conversation`]).
#[derive(IntoElement)]
pub struct ChatHistoryView<S: ChatHistorySource> {
    entity: Entity<ChatHistory<S>>,
    id: ElementId,
    label: SharedString,
    jump_label: SharedString,
    render: RenderMessage<S::Message>,
    overlay: Option<AnyElement>,
    inactive: bool,
    paused: bool,
    empty: Option<AnyElement>,
    sticky_date: Option<Rc<StickyLabel<S::Message>>>,
    surface: Option<Hsla>,
    over_image: bool,
}

type StickyLabel<M> = dyn Fn(&M) -> SharedString;

impl<S: ChatHistorySource> ChatHistoryView<S> {
    /// [`ChatConversation::overlay`]: a camada por cima da conversa (a
    /// resposta levantada, [`crate::chat::ChatReplyPreview`]).
    pub fn overlay(mut self, overlay: impl IntoElement) -> Self {
        self.overlay = Some(overlay.into_any_element());
        self
    }

    /// [`ChatConversation::inactive`]: a conversa por trás da resposta
    /// levantada (sem foco nem leitores de tela).
    pub fn inactive(mut self, inactive: bool) -> Self {
        self.inactive = inactive;
        self
    }

    /// [`ChatScroll::paused`]: a rolagem não segue o fim (`paused:
    /// replyFocus !== null` da demonstração do coss).
    pub fn paused(mut self, paused: bool) -> Self {
        self.paused = paused;
        self
    }

    /// A data flutuante no alto da conversa enquanto ela rola (a do dia da
    /// primeira mensagem na tela, numa [`crate::chat::ChatDatePill`]), como
    /// o WhatsApp. `label` dá o texto do dia de uma mensagem (o mesmo da
    /// pílula da linha); mensagens com o mesmo texto são do mesmo dia.
    pub fn sticky_date(mut self, label: impl Fn(&S::Message) -> SharedString + 'static) -> Self {
        self.sticky_date = Some(Rc::new(label));
        self
    }

    /// [`ChatConversation::surface`]: a cor sobre a qual a conversa fica
    /// (o desbotado das bordas e o botão de ir ao fim).
    pub fn surface(mut self, color: Hsla) -> Self {
        self.surface = Some(color);
        self
    }

    /// [`ChatConversation::over_image`]: a conversa fica sobre uma imagem.
    pub fn over_image(mut self, over_image: bool) -> Self {
        self.over_image = over_image;
        self
    }

    /// O que mostrar numa conversa sem nenhuma mensagem (o
    /// [`crate::chat::ChatEmptyState`]), depois de a busca terminar.
    pub fn empty(mut self, empty: impl IntoElement) -> Self {
        self.empty = Some(empty.into_any_element());
        self
    }
}

impl<S: ChatHistorySource> RenderOnce for ChatHistoryView<S> {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        crate::style::watch(&self.entity, window, cx);
        self.entity
            .update(cx, |history, cx| history.apply_arrived(cx));
        let history = self.entity.read(cx);
        let scroll = history.scroll.clone().paused(self.paused);
        let empty = (history.messages.is_empty() && history.loading.is_none())
            .then_some(self.empty)
            .flatten();
        let overlay = self.overlay;
        let inactive = self.inactive;
        let sticky = self
            .sticky_date
            .as_ref()
            .and_then(|label| history.sticky_date(label.as_ref()));
        let sticky_probe = self.id.clone();
        let loading = history.loading;
        let images = history.images.clone();
        let entity = self.entity.clone();
        let render = self.render.clone();
        let jump = self.entity.clone();
        let after = self.entity.clone();
        // A conversa medida para os portões: rolar é um gesto; o valor é a
        // distância até o fim (px), que não muda quando as linhas de cima
        // são medidas ou entram. `history`: quantas carregadas.
        let scrolled = f32::from(
            history.list.max_offset_for_scrollbar().y
                + history.list.scroll_px_offset_for_scrollbar().y,
        );
        let loaded = history.messages.len() as f32;
        let probe_id = self.id.clone();
        let probes = [
            crate::probe::here_interactive(
                || crate::probe::key(&probe_id, "conversation"),
                "conversation",
                crate::probe::square(),
                Some(scrolled),
            ),
            crate::probe::here(
                || crate::probe::key(&probe_id, "history"),
                "history",
                crate::probe::square(),
                Some(loaded),
            ),
        ];
        let spinner = |top: bool| {
            div()
                .absolute()
                .left_0()
                .right_0()
                .when(top, |this| this.top(px(8.)))
                .when(!top, |this| this.bottom(px(8.)))
                .flex()
                .justify_center()
                .child(Spinner::new().size(16.))
        };
        div()
            .relative()
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0()
            .size_full()
            .image_cache(images)
            .children(probes.into_iter().flatten())
            .child(
                ChatConversation::new(self.id, &scroll, self.label, self.jump_label)
                    .rows(move |ix, window, cx| {
                        let history = entity.read(cx);
                        let seen = history.rendered.get();
                        history.rendered.set(Some(match seen {
                            Some((first, last)) => (first.min(ix), last.max(ix)),
                            None => (ix, ix),
                        }));
                        let row = history.row(ix);
                        match row {
                            // O destaque de uma citação fica o tempo da
                            // lista (o ChatMessage lê de um contexto).
                            Some(row) => crate::context::Provider::new(
                                crate::chat::HighlightHold(ChatHistory::<S>::HIGHLIGHT),
                                render(row, window, cx),
                            )
                            .into_any_element(),
                            None => div().into_any_element(),
                        }
                    })
                    .on_jump_to_latest(move |_, cx| {
                        jump.update(cx, |history, cx| history.scroll_to_latest(cx));
                    })
                    .inactive(inactive)
                    .when_some(self.surface, |this, surface| this.surface(surface))
                    // As bordas desbotadas pelo `scrollFade` do ScrollArea
                    // (decisão do usuário de 30/11/2026).
                    .scroll_fade(true)
                    .over_image(self.over_image)
                    .when_some(overlay, |this, overlay| this.overlay(overlay)),
            )
            .when_some(sticky, |this, label| {
                this.child(
                    div()
                        .absolute()
                        .top(px(8.))
                        .left_0()
                        .right_0()
                        .flex()
                        .justify_center()
                        .child(
                            div()
                                .relative()
                                .child(crate::chat::ChatDatePill::new(label))
                                .children(crate::probe::here(
                                    || crate::probe::key(&sticky_probe, "sticky-date"),
                                    "sticky-date",
                                    crate::probe::square(),
                                    None,
                                )),
                        ),
                )
            })
            .when_some(empty, |this, empty| {
                this.child(
                    div()
                        .absolute()
                        .inset_0()
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(empty),
                )
            })
            .when(
                matches!(loading, Some(Load::Older) | Some(Load::Window)),
                |this| this.child(spinner(true)),
            )
            .when(loading == Some(Load::Newer), |this| {
                this.child(spinner(false))
            })
            .child(
                canvas(
                    move |_, window, cx| {
                        after.update(cx, |history, cx| history.after_layout(window, cx));
                    },
                    |_, _, _, _| {},
                )
                .absolute()
                .size_0(),
            )
    }
}
