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
use crate::kit::{
    AnyElement, App, Context, ElementId, Entity, IntoElement, ListAlignment, ListOffset, ListState,
    ParentElement, Pixels, RenderOnce, SharedString, Styled, Task, Window, canvas, div,
    prelude::FluentBuilder as _, px,
};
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
    /// A mensagem anterior na conversa, se carregada (agrupar por autor,
    /// pílula de data). Na primeira linha da janela é `None` mesmo que haja
    /// mensagens antes: elas ainda não foram carregadas.
    pub previous: Option<M>,
    /// A seguinte, se carregada.
    pub next: Option<M>,
    /// A mensagem citada que [`ChatHistory::jump_to`] acabou de trazer à
    /// vista (`ChatMessage::highlighted`).
    pub highlighted: bool,
    /// É a primeira mensagem da conversa (não só da janela).
    pub first_in_conversation: bool,
}

type RenderMessage<M> = Rc<dyn Fn(ChatRow<M>, &mut Window, &mut App) -> AnyElement>;

/// A rolagem até a mensagem citada ([`ChatHistory::jump_to`]).
#[derive(Clone)]
struct Jump<K> {
    key: K,
    stage: JumpStage,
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
        expected: ListOffset,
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
    page: usize,
    images: Entity<MediaImageCache>,
    /// As linhas que a lista montou neste quadro (à vista e a margem de
    /// 1000 px acima e abaixo): perto da borda da janela, a próxima página.
    rendered: Rc<std::cell::Cell<Option<(usize, usize)>>>,
    /// As do último quadro desenhado.
    last_rows: Option<(usize, usize)>,
}

impl<S: ChatHistorySource> ChatHistory<S> {
    /// Primeira linha visível a menos disso do começo (ou do fim) da janela:
    /// busca a página seguinte naquele sentido.
    pub const THRESHOLD: usize = 25;
    /// Mensagens por busca (o Zed usa 50 no chat).
    pub const PAGE: usize = 50;
    /// Teto da janela; passando, solta as mensagens do lado longe da tela.
    pub const MAX_LOADED: usize = 1500;
    /// Quanto tempo a mensagem citada fica destacada depois que a rolagem
    /// termina (o `setTimeout(..., 420)` do coss; o anel dura o mesmo).
    pub const HIGHLIGHT: Duration = Duration::from_millis(420);
    /// Duração da rolagem até a citação (a mesma do botão de ir ao fim).
    pub const JUMP_DURATION: Duration = Duration::from_millis(300);
    /// Citação longe e abaixo: a lista salta para tantas linhas antes dela.
    const NEAR_ROWS: usize = 12;

    /// Começa pelo fim da conversa.
    pub fn new(source: S, cx: &mut Context<Self>) -> Self {
        let list = ListState::new(0, ListAlignment::Bottom, px(crate::chat::LIST_OVERDRAW));
        // As bordas da janela são conferidas a cada quadro desenhado
        // (`after_layout`), não no aviso de rolagem da lista: ele só vem da
        // roda do mouse, e o teclado, a barra e `scroll_to` também rolam.
        let scroll = ChatScroll::from_list(list.clone());
        let mut history = Self {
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
            page: Self::PAGE,
            images: MediaImageCache::new(MediaImageCache::DEFAULT_BUDGET, cx),
            rendered: Rc::default(),
            last_rows: None,
        };
        history.load_latest(cx);
        history
    }

    /// Mensagens por busca (padrão [`Self::PAGE`]).
    pub fn with_page_size(mut self, page: usize) -> Self {
        self.page = page.max(1);
        self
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
        // A busca em curso perde a vez (uma página que entrasse no meio da
        // rolagem mudaria o alvo de lugar).
        self.task = None;
        self.loading = None;
        self.highlight = None;
        self.highlight_task = None;
        // A rolagem até o fim em curso também para.
        self.scroll.stop_glide();
        if self.index_of(&key).is_some() {
            self.jump = Some(Jump {
                key,
                stage: JumpStage::Locate { placed: false },
            });
            cx.notify();
            return true;
        }
        self.jump = None;
        let half = self.page;
        let task = self.source.around(&key, half, half, cx);
        self.loading = Some(Load::Window);
        self.task = Some(cx.spawn(async move |this, cx| {
            let slice = task.await;
            this.update(cx, |history, cx| {
                history.loading = None;
                if let Some(slice) = slice {
                    history.replace(slice);
                    history.take_pending(cx);
                    history.scroll.set_at_bottom(false);
                    if history.index_of(&key).is_some() {
                        history.jump = Some(Jump {
                            key,
                            stage: JumpStage::Locate { placed: false },
                        });
                    }
                }
                cx.notify();
            })
            .ok();
        }));
        cx.notify();
        true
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
        if self.at_end {
            self.scroll.scroll_to_latest(cx);
            cx.notify();
            return;
        }
        self.load_latest(cx);
    }

    /// Troca a janela pelo fim da conversa.
    fn load_latest(&mut self, cx: &mut Context<Self>) {
        let task = self.source.latest(self.page, cx);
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
        self.messages = slice.messages.into();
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
        let task = self.source.older(&first, self.page, cx);
        self.loading = Some(Load::Older);
        self.task = Some(cx.spawn(async move |this, cx| {
            let slice = task.await;
            this.update(cx, |history, cx| {
                history.loading = None;
                // A janela mudou no meio (uma citação, o fim): descarta.
                if history.messages.front().map(S::key).as_ref() != Some(&first) {
                    return;
                }
                let count = slice.messages.len();
                history.at_start = slice.at_start || count == 0;
                for message in slice.messages.into_iter().rev() {
                    history.first -= 1;
                    history.positions.insert(S::key(&message), history.first);
                    history.messages.push_front(message);
                }
                // Antes da primeira visível: a lista mantém a âncora.
                history.list.splice(0..0, count);
                // A antiga primeira agora tem anterior (agrupamento, data).
                if count > 0 {
                    history.list.remeasure_items(count..count + 1);
                }
                let visible = history.visible_range(count);
                history.trim(visible, cx);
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
        let task = self.source.newer(&last, self.page, cx);
        self.loading = Some(Load::Newer);
        self.task = Some(cx.spawn(async move |this, cx| {
            let slice = task.await;
            this.update(cx, |history, cx| {
                history.loading = None;
                if history.messages.back().map(S::key).as_ref() != Some(&last) {
                    return;
                }
                let count = slice.messages.len();
                let old_len = history.messages.len();
                history.at_end = slice.at_end || count == 0;
                for message in slice.messages {
                    let position = history.first + history.messages.len() as i64;
                    history.positions.insert(S::key(&message), position);
                    history.messages.push_back(message);
                }
                history.list.splice(old_len..old_len, count);
                if old_len > 0 {
                    history.list.remeasure_items(old_len - 1..old_len);
                }
                if history.at_end {
                    history.unseen = 0;
                    history.scroll.set_detached(false);
                }
                let visible = history.visible_range(0);
                history.trim(visible, cx);
                cx.notify();
            })
            .ok();
        }));
        cx.notify();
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
        if len <= Self::MAX_LOADED {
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
            }
            self.first += drop as i64;
            self.list.splice(0..drop, 0);
            if drop > 0 {
                self.at_start = false;
                // A nova primeira perdeu a anterior (data, agrupamento).
                if !self.messages.is_empty() {
                    self.list.remeasure_items(0..1);
                }
            }
        } else {
            let drop = extra.min(room_after);
            for message in self.messages.drain(len - drop..) {
                self.positions.remove(&S::key(&message));
            }
            self.list.splice(len - drop..len, 0);
            if drop > 0 {
                self.at_end = false;
                self.scroll.set_detached(true);
                // A nova última perdeu a seguinte (rodapé, fim do grupo).
                let len = self.messages.len();
                if len > 0 {
                    self.list.remeasure_items(len - 1..len);
                }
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
        let rendered = self.rendered.take();
        if rendered.is_some() {
            self.last_rows = rendered;
        }
        if self.loading.is_none()
            && self.jump.is_none()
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
                        if cx.reduce_motion() || delta.abs() < px(0.5) {
                            crate::scroll_area::scroll_list_by(&self.list, delta);
                            self.finish_jump(jump.key, cx);
                        } else {
                            self.jump = Some(Jump {
                                key: jump.key,
                                stage: JumpStage::Glide {
                                    start: Instant::now(),
                                    distance: delta,
                                    applied: px(0.),
                                    expected: self.list.logical_scroll_top(),
                                },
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
                    _ => {
                        // Longe: a lista vai para o lado de onde se vem, com
                        // a linha logo fora da tela (acima, subindo; abaixo,
                        // descendo), e a animação a traz.
                        let above = self.list.logical_scroll_top().item_ix > ix;
                        self.scroll.set_at_bottom(false);
                        self.list.scroll_to(ListOffset {
                            item_ix: if above {
                                ix + 1
                            } else {
                                ix.saturating_sub(Self::NEAR_ROWS)
                            },
                            offset_in_item: px(0.),
                        });
                        self.jump = Some(Jump {
                            key: jump.key,
                            stage: JumpStage::Locate { placed: true },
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
                if !same_offset(self.list.logical_scroll_top(), expected) {
                    self.finish_jump(jump.key, cx);
                    return;
                }
                // As linhas medidas no caminho mudam o alvo: refaz a conta.
                let distance = self
                    .center_delta(ix)
                    .map_or(distance, |remaining| applied + remaining);
                let t = (start.elapsed().as_secs_f32() / Self::JUMP_DURATION.as_secs_f32())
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
                            expected: self.list.logical_scroll_top(),
                        },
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
        }
    }

    fn row(&self, ix: usize) -> Option<ChatRow<S::Message>> {
        let message = self.messages.get(ix)?.clone();
        Some(ChatRow {
            highlighted: self
                .highlight
                .as_ref()
                .is_some_and(|key| *key == S::key(&message)),
            previous: ix
                .checked_sub(1)
                .and_then(|p| self.messages.get(p))
                .cloned(),
            next: self.messages.get(ix + 1).cloned(),
            first_in_conversation: ix == 0 && self.at_start,
            message,
        })
    }
}

/// Duas posições da lista iguais (a meio pixel).
fn same_offset(a: ListOffset, b: ListOffset) -> bool {
    a.item_ix == b.item_ix && (a.offset_in_item - b.offset_in_item).abs() < px(0.5)
}

/// A conversa de um [`ChatHistory`] ([`ChatHistory::conversation`]).
#[derive(IntoElement)]
pub struct ChatHistoryView<S: ChatHistorySource> {
    entity: Entity<ChatHistory<S>>,
    id: ElementId,
    label: SharedString,
    jump_label: SharedString,
    render: RenderMessage<S::Message>,
}

impl<S: ChatHistorySource> RenderOnce for ChatHistoryView<S> {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let history = self.entity.read(cx);
        let scroll = history.scroll.clone();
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
                .child(Spinner::new())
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
                            Some(row) => render(row, window, cx),
                            None => div().into_any_element(),
                        }
                    })
                    .on_jump_to_latest(move |_, cx| {
                        jump.update(cx, |history, cx| history.scroll_to_latest(cx));
                    }),
            )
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
