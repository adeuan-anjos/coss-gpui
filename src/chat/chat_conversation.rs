//! ChatConversation e ChatScroll — `apps/ui/registry/default/chat/chat-conversation.tsx`
//! e `apps/ui/registry/default/chat/hooks/use-chat-scroll.ts` do coss ui.
//!
//! A conversa é `relative isolate flex min-h-0 flex-1 flex-col` com uma
//! [`ScrollArea`] (`role="log"`, conteúdo `px-4 pb-4`), um degradê de 24 px
//! da superfície (`--popover`) no alto e no fim que aparece quando há
//! conteúdo escondido daquele lado (`data-overflow-y-start`/`-end`), o
//! [`ChatJumpToLatestButton`] centrado a 12 px do fundo quando a leitura não
//! está no fim, e uma camada por cima (`overlay`). `inactive` desliga a
//! interação (`inert`) e esconde o botão.
//!
//! | Classe do original | Aqui |
//! |---|---|
//! | `relative isolate flex min-h-0 flex-1 flex-col` | a raiz |
//! | `size-full h-full rounded-[inherit]` (área e viewport) | `ScrollArea` em `size_full` |
//! | `px-4 pb-4` (conteúdo) | `content_style` padrão |
//! | `before:pointer-events-none before:absolute before:inset-x-0 before:top-0 before:z-10 before:h-6 before:bg-linear-to-b before:from-popover before:to-transparent before:opacity-0 before:content-['']` | degradê de 24 px no alto, sem receber ponteiro, da cor de [`ChatConversation::surface`] (padrão `--popover`) |
//! | `after:pointer-events-none after:absolute after:inset-x-0 after:bottom-0 after:z-10 after:h-6 after:bg-linear-to-t after:from-popover after:to-transparent after:opacity-0 after:content-['']` | o mesmo no fim |
//! | `data-overflow-y-start:before:opacity-100 data-overflow-y-end:after:opacity-100` | cada degradê só com conteúdo escondido daquele lado |
//!
//! **Extensões:** [`ChatConversation::surface`] (a cor sobre a qual a
//! conversa fica: um degradê de `--popover` sobre outra cor virava uma faixa
//! clara cortada, o bug do Zapzap de 30/11/2026) e
//! [`ChatConversation::scroll_fade`] (troca os degradês pelo `scrollFade` do
//! próprio [`ScrollArea`], que cresce com a distância escondida; a conversa
//! dos aplicativos, [`crate::ChatHistory`], usa este, decisão do usuário de
//! 30/11/2026).
//! | `pointer-events-none absolute inset-x-0 bottom-3 z-30 justify-center` | camada do botão "ir ao fim" |
//! | `outline-none transition-shadow focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-inset` (viewport) | `ScrollArea::focus_ring(ring_2_inset)`: o anel de 2 px por dentro com o foco do teclado; o `transition-shadow` não foi portado (o anel aparece de uma vez) |
//! | `touch-auto data-has-overflow-y:overscroll-y-contain data-has-overflow-x:overscroll-x-contain` | sem efeito no desktop (rolagem encadeada e toque) |
//!
//! O [`ChatScroll`] segue o fim enquanto a leitura está a menos de 64 px
//! dele: mensagens novas, o "digitando" e textos que abrem mantêm o fim à
//! vista. Rolando para cima, ele para de seguir e mostra o botão; voltar ao
//! fim (ou `scroll_to_latest`, que rola suave) volta a seguir. `paused`
//! congela tudo (a resposta em foco).
//!
//! **Lista virtual (extensão, não existe no coss):** com
//! [`ChatScroll::virtualized`] e [`ChatConversation::rows`], a conversa monta
//! só as mensagens perto da área visível ([`ScrollArea::variable_list`], o
//! `list` do GPUI alinhado pelo fim). No navegador, o coss monta todas; no
//! GPUI isso custa a cada quadro, e uma conversa de verdade tem milhares. O
//! comportamento é o mesmo: seguir o fim a menos de 64 px dele, botão de ir
//! ao fim, degradês. A aplicação avisa as mudanças pelo `ListState`
//! (`splice` ao acrescentar ou tirar mensagens; acrescentar antes da
//! primeira visível não move a tela). O `px-4 pb-4` vai em cada linha (e o
//! `pb-4` na última), e o `content_style` não vale nesse modo. Ir ao fim
//! anima por até três telas; mais longe, a lista salta para perto do fim e
//! anima o último trecho (o leitor sempre vê a rolagem chegar).

use std::cell::RefCell;
use std::rc::Rc;

use std::time::{Duration, Instant};

#[allow(unused_imports)]
use crate::engine::prelude::*;
use crate::kit::{
    AnyElement, App, ElementId, Hsla, InteractiveElement as _, IntoElement, ListAlignment,
    ListState, ParentElement, Pixels, RenderOnce, Role, ScrollHandle, SharedString,
    StatefulInteractiveElement as _, StyleRefinement, Styled, Window, canvas, div,
    linear_color_stop, linear_gradient, point, prelude::FluentBuilder as _, px,
};
use crate::scroll_area::ScrollArea;
use crate::theme::{ActiveTheme, with_alpha};

use super::chat_jump_to_latest_button::ChatJumpToLatestButton;

/// Distância do fim que ainda conta como "no fim" (`< 64`).
const AT_BOTTOM: f32 = 64.;

/// Lista virtual: quanto montar acima e abaixo da área visível (o Zed usa
/// 1000 px no chat), para a rolagem não mostrar linhas aparecendo.
pub const LIST_OVERDRAW: f32 = 1000.;
/// Lista virtual: duração da rolagem até o fim (`behavior: "smooth"`).
const LIST_SCROLL_DURATION: Duration = Duration::from_millis(300);
/// Lista virtual: acima de tantas telas do fim, ir ao fim salta para perto
/// dele antes de animar.
const LIST_SCROLL_SCREENS: f32 = 3.;
/// Lista virtual: de longe, ir ao fim salta para tantas linhas antes dele
/// (perto de uma tela de mensagens curtas, para sobrar o que animar).
const LIST_GLIDE_ROWS: usize = 24;

/// A rolagem animada da lista virtual até o fim. A distância é refeita a
/// cada quadro (as linhas medidas no caminho mudam o fim): `applied` é o
/// que já andou.
#[derive(Clone, Copy)]
struct ListGlide {
    /// O primeiro quadro da animação (`None` até ele, depois de saltar).
    start: Option<Instant>,
    applied: Pixels,
    /// Onde a lista ficou depois do último passo: outro lugar no quadro
    /// seguinte é o leitor rolando (a animação para e ele fica onde está).
    left_at: Option<crate::scroll_area::ListPlace>,
}

type ReachEnd = Rc<dyn Fn(&mut Window, &mut App)>;

struct ScrollState {
    handle: ScrollHandle,
    at_bottom: bool,
    show_jump: bool,
    paused: bool,
    /// O deslocamento que o próprio controle pôs; outro valor = o leitor rolou.
    expected: Option<Pixels>,
    animating: bool,
    /// `max_offset` do quadro anterior: muda quando o conteúdo ou a área
    /// mudam de tamanho (o `ResizeObserver` e o efeito de `itemCount`).
    last_max: Option<Pixels>,
    /// `set_at_bottom(true)`: monta já o próximo quadro no fim.
    pin_next: bool,
    /// `scroll_to_latest` chegou (ou vai chegar) ao fim: avisar `on_reach_end`.
    reach_pending: bool,
    on_reach_end: Option<ReachEnd>,
    /// Extensão: a lista virtual, quando a conversa usa [`ChatConversation::rows`].
    list: Option<ListState>,
    /// Quantas linhas a lista tinha no quadro anterior.
    last_count: usize,
    glide: Option<ListGlide>,
    /// Lista virtual: a distância até o fim no quadro anterior.
    last_distance: Option<Pixels>,
    /// Extensão: a janela carregada não chega ao fim da conversa; não segue
    /// o fim e mantém o botão de ir ao fim.
    detached: bool,
    /// Extensão: com `paused`, a lista ficou presa pelo alto (nada se move
    /// quando a área muda de altura).
    frozen: bool,
    /// Extensão: subir solta do fim, por pouco que seja.
    release_on_scroll_up: bool,
    /// Lista virtual: onde a leitura estava no quadro anterior.
    last_place: Option<crate::scroll_area::ListPlace>,
}

/// Para onde o leitor foi desde o quadro anterior.
#[derive(Clone, Copy, PartialEq)]
enum Moved {
    Up,
    Down,
    Still,
}

impl ScrollState {
    fn new(list: Option<ListState>) -> Self {
        Self {
            handle: ScrollHandle::new(),
            at_bottom: true,
            show_jump: false,
            paused: false,
            frozen: false,
            expected: None,
            animating: false,
            last_max: None,
            pin_next: false,
            reach_pending: false,
            on_reach_end: None,
            last_count: list.as_ref().map_or(0, ListState::item_count),
            list,
            glide: None,
            last_distance: None,
            detached: false,
            release_on_scroll_up: false,
            last_place: None,
        }
    }

    /// Para onde a leitura foi, sem contar o que cresceu ou encolheu em volta dela.
    fn moved(&mut self, offset: Pixels, max: Pixels) -> Moved {
        let expected = self.expected;
        let Some(list) = &self.list else {
            let shrank = self.last_max.is_some_and(|last| max < last) && offset >= max;
            return match expected {
                Some(at) if offset < at && !shrank => Moved::Up,
                Some(at) if offset > at => Moved::Down,
                _ => Moved::Still,
            };
        };
        let place = crate::scroll_area::ListPlace::of(list);
        let before = self
            .last_place
            .replace(place)
            .filter(|_| expected.is_some());
        match before {
            Some(before) if !place.same(before) => {
                if place.is_above(before) {
                    Moved::Up
                } else {
                    Moved::Down
                }
            }
            _ => Moved::Still,
        }
    }

    /// O leitor rolou (`onScroll`): se ele ainda está no fim.
    fn read_scroll(&mut self, reader: bool, moved: Moved, distance: Pixels) {
        let near = distance < px(AT_BOTTOM) && !self.detached;
        if !self.release_on_scroll_up {
            if reader {
                self.at_bottom = near;
            }
            return;
        }
        match moved {
            Moved::Up => self.at_bottom = false,
            Moved::Down => self.at_bottom = near,
            Moved::Still => {}
        }
    }

    /// Quanto já rolou e o máximo (px, positivos).
    fn position(&self) -> (Pixels, Pixels) {
        match &self.list {
            Some(list) => (
                -list.scroll_px_offset_for_scrollbar().y,
                list.max_offset_for_scrollbar().y,
            ),
            None => (-self.handle.offset().y, self.handle.max_offset().y),
        }
    }

    /// Vai ao fim de uma vez.
    fn pin_to_end(&mut self) {
        match &self.list {
            Some(list) => list.scroll_to_end(),
            None => {
                let max = self.handle.max_offset().y;
                self.handle.set_offset(point(px(0.), -max));
            }
        }
    }
}

/// `useChatScroll`: o controle de rolagem de uma conversa. Barato de clonar;
/// o mesmo a cada quadro para o mesmo `id`.
#[derive(Clone)]
pub struct ChatScroll(Rc<RefCell<ScrollState>>);

impl ChatScroll {
    pub fn new(id: impl Into<ElementId>, window: &mut Window, cx: &mut App) -> Self {
        let state = window
            .use_keyed_state(id, cx, |_, _| Rc::new(RefCell::new(ScrollState::new(None))))
            .read(cx)
            .clone();
        Self(state)
    }

    /// Extensão: o controle de uma conversa em lista virtual
    /// ([`ChatConversation::rows`]), guardado pelo `id` como [`Self::new`].
    /// A lista começa vazia; acrescente as mensagens com
    /// `list_state().splice(..)`.
    pub fn virtualized(id: impl Into<ElementId>, window: &mut Window, cx: &mut App) -> Self {
        let state = window
            .use_keyed_state(id, cx, |_, _| {
                let list = ListState::new(0, ListAlignment::Bottom, px(LIST_OVERDRAW));
                Rc::new(RefCell::new(ScrollState::new(Some(list))))
            })
            .read(cx)
            .clone();
        Self(state)
    }

    /// Extensão: o controle de uma lista virtual que a aplicação já guarda
    /// (o [`crate::ChatHistory`] guarda o seu). `list` deve ser alinhada pelo
    /// fim (`ListAlignment::Bottom`).
    pub fn from_list(list: ListState) -> Self {
        Self(Rc::new(RefCell::new(ScrollState::new(Some(list)))))
    }

    /// Extensão: a lista mostra só parte da conversa, longe do fim (uma
    /// citação antiga). A conversa não segue o fim e o botão de ir ao fim
    /// fica à vista mesmo na última linha carregada.
    pub fn set_detached(&self, detached: bool) {
        let mut state = self.0.borrow_mut();
        state.detached = detached;
        if detached {
            state.at_bottom = false;
            state.show_jump = true;
        }
    }

    /// Extensão: `count` linhas entraram antes da primeira (uma página mais
    /// antiga) ou saíram dali (negativo). Não são mensagem nova: a conversa
    /// parada perto do fim não volta a ele, o que desfazia a rolagem de quem
    /// começava a subir.
    pub fn rows_changed_above(&self, count: isize) {
        let mut state = self.0.borrow_mut();
        state.last_count = state.last_count.saturating_add_signed(count);
    }

    /// A lista virtual, se a conversa usa uma.
    pub fn list_state(&self) -> Option<ListState> {
        self.0.borrow().list.clone()
    }

    /// `paused`: não segue nem atualiza (um painel por cima tem a interação).
    pub fn paused(self, paused: bool) -> Self {
        self.0.borrow_mut().paused = paused;
        self
    }

    /// Extensão: subir, por pouco que seja, solta do fim, e descer até perto dele
    /// volta a segui-lo. Sem isto vale a regra do coss: a menos de 64 px do fim, o
    /// texto que chega leva a leitura de volta.
    pub fn release_on_scroll_up(self, release: bool) -> Self {
        self.0.borrow_mut().release_on_scroll_up = release;
        self
    }

    /// `onReachEnd`: a leitura chegou perto do fim.
    pub fn on_reach_end(self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.0.borrow_mut().on_reach_end = Some(Rc::new(handler));
        self
    }

    pub fn handle(&self) -> ScrollHandle {
        self.0.borrow().handle.clone()
    }

    /// `atBottomRef.current`: se a conversa segue o fim.
    pub fn at_bottom(&self) -> bool {
        self.0.borrow().at_bottom
    }

    /// `atBottomRef.current = value`, antes de acrescentar uma mensagem
    /// enviada daqui.
    pub fn set_at_bottom(&self, at_bottom: bool) {
        let mut state = self.0.borrow_mut();
        state.at_bottom = at_bottom;
        if at_bottom {
            state.show_jump = false;
            state.pin_next = true;
        } else {
            // Sair do fim interrompe a rolagem até ele.
            state.glide = None;
            state.reach_pending = false;
        }
    }

    /// `showJump`.
    pub fn show_jump(&self) -> bool {
        self.0.borrow().show_jump
    }

    /// `resetScroll`: ao trocar de sala, vai ao fim (ou ao topo).
    pub fn reset(&self, at_bottom: bool) {
        let mut state = self.0.borrow_mut();
        state.at_bottom = at_bottom;
        state.show_jump = !at_bottom;
        state.expected = None;
        state.glide = None;
        if !at_bottom {
            match &state.list {
                Some(list) => list.scroll_to(crate::kit::ListOffset::default()),
                None => state.handle.set_offset(point(px(0.), px(0.))),
            }
        } else if let Some(list) = &state.list {
            list.scroll_to_end();
        }
    }

    /// Para a rolagem animada até o fim, onde estiver (outra navegação
    /// começou: uma citação, a roda do mouse).
    pub fn stop_glide(&self) {
        let mut state = self.0.borrow_mut();
        if state.glide.take().is_some() {
            state.at_bottom = false;
            state.reach_pending = false;
            state.expected = None;
        }
    }

    /// `scrollToLatest`: rola suave até o fim e volta a segui-lo.
    pub fn scroll_to_latest(&self, cx: &App) {
        let mut state = self.0.borrow_mut();
        state.at_bottom = true;
        state.show_jump = false;
        if let Some(list) = state.list.clone() {
            // Lista virtual: anima por até três telas; mais longe, salta para
            // perto do fim e anima o resto.
            let (offset, max) = state.position();
            let distance = max - offset;
            let screens = list.viewport_bounds().size.height * LIST_SCROLL_SCREENS;
            state.reach_pending = true;
            if cx.reduce_motion() || distance <= px(0.5) {
                state.glide = None;
                list.scroll_to_end();
                state.expected = None;
            } else {
                if distance > screens {
                    let count = list.item_count();
                    list.scroll_to(crate::kit::ListOffset {
                        item_ix: count.saturating_sub(LIST_GLIDE_ROWS),
                        offset_in_item: px(0.),
                    });
                }
                state.glide = Some(ListGlide {
                    start: None,
                    applied: px(0.),
                    left_at: None,
                });
            }
            return;
        }
        let max = state.handle.max_offset().y;
        let moved = !cx.reduce_motion()
            && state.handle.animate_offset_to(
                point(px(0.), -max),
                ScrollAnimationKind::Keyboard,
                cx,
            );
        state.animating = moved;
        state.reach_pending = true;
        if !moved {
            state.handle.set_offset(point(px(0.), -max));
            state.expected = Some(max);
        }
    }

    /// Antes do layout: depois de `set_at_bottom(true)` (uma mensagem
    /// enviada daqui), pede ao GPUI que já monte este quadro no fim.
    fn before_layout(&self, window: &mut Window, cx: &App) {
        let mut state = self.0.borrow_mut();
        // `paused` (a resposta em curso): parada no fim, a lista seguia o fim
        // e as mensagens subiam quando a área encolhia. Presa pelo alto da
        // linha de cima, nada se move; ao soltar, volta a seguir o fim se a
        // leitura estiver nele.
        if let Some(list) = state.list.clone() {
            if state.paused && !state.frozen {
                state.frozen = true;
                // Prender a lista não é o leitor subindo.
                state.last_place = None;
                if list.logical_scroll_top().item_ix >= list.item_count() {
                    freeze_top(&list);
                }
            } else if !state.paused && state.frozen {
                // Solta (`useLayoutEffect(…, [paused])`): com `atBottom`
                // (uma mensagem enviada daqui ligou), vai ao fim, mesmo com a
                // enviada abaixo da tela; senão, `updatePosition` (o cancelar
                // da demonstração): no fim se a leitura está a 64 px dele.
                state.frozen = false;
                let (offset, max) = state.position();
                if state.at_bottom {
                    list.scroll_to_end();
                    state.expected = None;
                } else if !state.release_on_scroll_up {
                    state.at_bottom = max - offset < px(AT_BOTTOM) && !state.detached;
                }
            }
        }
        if let Some(list) = state.list.clone() {
            let count = list.item_count();
            let grew = count != state.last_count;
            state.last_count = count;
            if let Some(mut glide) = state.glide {
                // O leitor rolou no meio: para onde ele deixou.
                if let Some(left) = glide.left_at
                    && !crate::scroll_area::ListPlace::of(&list).same(left)
                {
                    state.glide = None;
                    state.at_bottom = false;
                    state.reach_pending = false;
                    state.expected = None;
                    return;
                }
                // O relógio do monitor (`Window::frame_time`): pelo instante
                // em que o quadro começa, os passos saíam desiguais.
                let now = window.frame_time(cx);
                let start = *glide.start.get_or_insert(now);
                let t = (now.saturating_duration_since(start).as_secs_f32()
                    / LIST_SCROLL_DURATION.as_secs_f32())
                .clamp(0., 1.);
                let (offset, max) = state.position();
                let distance = glide.applied + (max - offset);
                let goal = distance * crate::style::ease(t);
                crate::scroll_area::scroll_list_by(&list, goal - glide.applied);
                glide.applied = goal;
                glide.left_at = Some(crate::scroll_area::ListPlace::of(&list));
                if t >= 1. {
                    state.glide = None;
                    list.scroll_to_end();
                    state.expected = None;
                } else {
                    state.glide = Some(glide);
                }
                window.request_animation_frame();
                return;
            }
            // Mensagem nova seguindo o fim: já monta este quadro no fim. Com o
            // polegar da barra na mão do leitor, a posição é dele.
            if !state.paused
                && !state.detached
                && !list.is_scrollbar_dragging()
                && (state.pin_next || (state.at_bottom && grew))
            {
                state.pin_next = false;
                list.scroll_to_end();
                state.expected = None;
            }
            return;
        }
        if state.pin_next && !state.paused && !state.animating {
            state.pin_next = false;
            state.handle.scroll_to_bottom();
            state.expected = None;
        }
    }

    /// Depois do layout: percebe a rolagem do leitor (`onScroll`) e, seguindo
    /// o fim, acompanha o conteúdo que cresceu (`ResizeObserver`). Rolar
    /// dentro dos 64 px do fim não é desfeito: só uma mudança de tamanho volta
    /// ao fim, como no original.
    fn after_layout(&self, window: &mut Window, cx: &mut App) {
        let mut state = self.0.borrow_mut();
        if state.paused {
            // Parada: nada segue o fim, mas o botão de ir ao fim acompanha a
            // leitura do leitor.
            let (offset, max) = state.position();
            let reader = state.expected.is_some_and(|expected| expected != offset);
            let moved = state.moved(offset, max);
            state.read_scroll(reader, moved, max - offset);
            state.expected = Some(offset);
            state.last_distance = Some(max - offset);
            let show = !state.at_bottom || state.detached;
            if show != state.show_jump {
                state.show_jump = show;
                window.request_animation_frame();
            }
            return;
        }
        if state.glide.is_some() {
            return;
        }
        let handle = state.handle.clone();
        let (offset, max) = state.position();
        let distance = max - offset;
        if state.animating {
            if handle.target_offset() != handle.offset() {
                return;
            }
            state.animating = false;
            state.expected = Some(offset);
        }
        let mut reach_end = None;
        // O polegar da barra arrastado também é o leitor rolando (e nada o
        // puxa de volta ao fim enquanto ele segura).
        let dragging = state
            .list
            .as_ref()
            .is_some_and(|list| list.is_scrollbar_dragging());
        let reader = dragging || state.expected.is_some_and(|expected| expected != offset);
        let moved = state.moved(offset, max);
        state.read_scroll(reader, moved, distance);
        if reader && state.at_bottom {
            reach_end = state.on_reach_end.clone();
        }
        if std::mem::take(&mut state.reach_pending) {
            reach_end = state.on_reach_end.clone();
        }
        let show = !state.at_bottom || state.detached;
        if show != state.show_jump {
            state.show_jump = show;
            // `refresh` não vale durante o desenho: pede o próximo quadro.
            window.request_animation_frame();
        }
        // Na lista virtual, medir as linhas acima da tela aumenta a altura
        // total sem nada crescer: o que conta é a distância até o fim mudar
        // sem o leitor rolar (uma mensagem que abriu, uma foto que cresceu).
        let resized = match state.list {
            Some(_) => {
                !reader
                    && state
                        .last_distance
                        .is_some_and(|d| (distance - d).abs() > px(0.5))
            }
            None => state.last_max != Some(max),
        };
        state.last_max = Some(max);
        state.last_distance = Some(distance);
        if !dragging
            && state.at_bottom
            && (resized || state.expected.is_none())
            && distance > px(0.5)
        {
            state.pin_to_end();
            state.expected = Some(max);
            window.request_animation_frame();
        } else {
            state.expected = Some(offset);
        }
        drop(state);
        if let Some(reach_end) = reach_end {
            window.defer(cx, move |window, cx| reach_end(window, cx));
        }
    }
}

/// Prende a lista pelo alto da linha que está no alto da tela (a âncora
/// explícita, em vez de seguir o fim).
fn freeze_top(list: &ListState) {
    let top = -list.scroll_px_offset_for_scrollbar().y;
    let count = list.item_count();
    // O GPUI oficial só informa o lugar das linhas à vista. Parar em cada
    // uma e ler a barra dá o mesmo número; a posição final é gravada abaixo.
    #[cfg(not(feature = "gpui-anjos"))]
    let item_top = |ix: usize| {
        list.scroll_to(crate::kit::ListOffset {
            item_ix: ix,
            offset_in_item: px(0.),
        });
        Some(-list.scroll_px_offset_for_scrollbar().y)
    };
    #[cfg(feature = "gpui-anjos")]
    let item_top = |ix: usize| list.item_top(ix);
    // A última linha que começa no alto da tela ou acima dele.
    let (mut lo, mut hi) = (0usize, count);
    while lo + 1 < hi {
        let mid = (lo + hi) / 2;
        match item_top(mid) {
            Some(at) if at <= top => lo = mid,
            _ => hi = mid,
        }
    }
    let Some(at) = item_top(lo) else {
        return;
    };
    list.scroll_to(crate::kit::ListOffset {
        item_ix: lo,
        offset_in_item: top - at,
    });
}

/// ChatConversation (`data-slot="chat-conversation"`).
#[derive(IntoElement)]
pub struct ChatConversation {
    id: ElementId,
    scroll: ChatScroll,
    label: SharedString,
    jump_label: SharedString,
    children: Vec<AnyElement>,
    overlay: Option<AnyElement>,
    inactive: bool,
    content_style: StyleRefinement,
    style: StyleRefinement,
    rows: Option<RenderRow>,
    on_jump: Option<ReachEnd>,
    surface: Option<Hsla>,
    over_image: bool,
    scroll_fade: bool,
}

type RenderRow = Box<dyn FnMut(usize, &mut Window, &mut App) -> AnyElement>;

impl ChatConversation {
    pub fn new(
        id: impl Into<ElementId>,
        scroll: &ChatScroll,
        label: impl Into<SharedString>,
        jump_label: impl Into<SharedString>,
    ) -> Self {
        Self {
            id: id.into(),
            scroll: scroll.clone(),
            label: label.into(),
            jump_label: jump_label.into(),
            children: Vec::new(),
            overlay: None,
            inactive: false,
            content_style: StyleRefinement::default(),
            style: StyleRefinement::default(),
            rows: None,
            on_jump: None,
            surface: None,
            over_image: false,
            scroll_fade: false,
        }
    }

    /// Extensão: as bordas desbotadas pelo `scrollFade` do [`ScrollArea`]
    /// (`min(--fade-size, distância escondida)`) em vez dos degradês do
    /// `chat-conversation.tsx`.
    pub fn scroll_fade(mut self, scroll_fade: bool) -> Self {
        self.scroll_fade = scroll_fade;
        self
    }

    /// Extensão: a conversa fica sobre uma imagem. As bordas não desbotam (o
    /// degradê é da cor da superfície: seria uma faixa lisa sobre ela).
    pub fn over_image(mut self, over_image: bool) -> Self {
        self.over_image = over_image;
        self
    }

    /// Extensão: a cor sobre a qual a conversa fica (padrão: `--popover`, a
    /// janela do chat do coss). O desbotado das bordas e o fundo do botão
    /// de ir ao fim usam essa cor; numa conversa sobre `--background`, um
    /// desbotado de `--popover` vira uma faixa clara.
    pub fn surface(mut self, color: Hsla) -> Self {
        self.surface = Some(color);
        self
    }

    /// Extensão: o que o botão de ir ao fim faz (padrão:
    /// [`ChatScroll::scroll_to_latest`]). O [`crate::ChatHistory`] recarrega o
    /// fim quando a janela está longe dele.
    pub fn on_jump_to_latest(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_jump = Some(Rc::new(handler));
        self
    }

    /// Extensão (não existe no coss): as mensagens em lista virtual. Exige um
    /// [`ChatScroll::virtualized`] (ou [`ChatScroll::from_list`]); `render`
    /// monta a linha de um índice da lista, só para as linhas perto da área
    /// visível. Os filhos de `child` são ignorados.
    pub fn rows(
        mut self,
        render: impl FnMut(usize, &mut Window, &mut App) -> AnyElement + 'static,
    ) -> Self {
        self.rows = Some(Box::new(render));
        self
    }

    /// Camada por cima da conversa (a resposta em foco).
    pub fn overlay(mut self, overlay: impl IntoElement) -> Self {
        self.overlay = Some(overlay.into_any_element());
        self
    }

    /// `inactive`: sem interação e sem o botão de ir ao fim.
    pub fn inactive(mut self, inactive: bool) -> Self {
        self.inactive = inactive;
        self
    }

    /// `contentClassName`: estilo do conteúdo (padrão `px-4 pb-4`).
    pub fn content_style(mut self, f: impl FnOnce(ContentStyle) -> ContentStyle) -> Self {
        self.content_style = f(ContentStyle(StyleRefinement::default())).0;
        self
    }
}

/// O estilo do conteúdo da conversa (`contentClassName`).
pub struct ContentStyle(StyleRefinement);

impl Styled for ContentStyle {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.0
    }
}

impl ParentElement for ChatConversation {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl Styled for ChatConversation {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for ChatConversation {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let view = window.current_view();
        use crate::kit::base::StyledExt as _;
        let surface = self.surface.unwrap_or(cx.theme().popover);
        let ring = cx.theme().ring;
        self.scroll.before_layout(window, cx);
        let handle = self.scroll.handle();
        let list = self.scroll.list_state();
        let scroll_fade = self.scroll_fade && !self.over_image;
        let (offset, max) = self.scroll.0.borrow().position();
        let fade_top = !scroll_fade && !self.over_image && offset > px(0.5);
        let fade_bottom = !scroll_fade && !self.over_image && max - offset > px(0.5);
        let fade = |top: bool| {
            let (from, to) = if top {
                (surface, with_alpha(surface, 0.))
            } else {
                (with_alpha(surface, 0.), surface)
            };
            div()
                .absolute()
                .left_0()
                .right_0()
                .h(px(24.))
                .when(top, |this| this.top_0())
                .when(!top, |this| this.bottom_0())
                .bg(linear_gradient(
                    180.,
                    linear_color_stop(from, 0.),
                    linear_color_stop(to, 1.),
                ))
        };
        let scroll = self.scroll.clone();
        let show_jump = self.scroll.show_jump() && !self.inactive;
        let jump_scroll = self.scroll.clone();
        let on_jump = self.on_jump.clone();
        div()
            .relative()
            .flex()
            .min_h_0()
            .flex_1()
            .flex_col()
            .refine_style(&self.style)
            .child(
                // `role="log"` com o nome da conversa.
                div()
                    .id(ElementId::Name(format!("{}-log", self.id).into()))
                    .role(Role::Log)
                    .aria_label(self.label)
                    .flex()
                    .flex_col()
                    .size_full()
                    .min_h_0()
                    .when_some(list.clone().zip(self.rows), |this, (list, mut rows)| {
                        // Lido antes do desenho: dentro dele a lista está emprestada.
                        let total = list.item_count();
                        this.child(
                            ScrollArea::new((self.id.clone(), "viewport"))
                                .follows_content()
                                // focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-inset
                                .focus_ring(crate::style::ring_2_inset(ring))
                                .scroll_fade(scroll_fade)
                                .surface(surface)
                                .variable_list(&list, move |ix, window, cx| {
                                    let last = ix + 1 == total;
                                    div()
                                        // px-4 pb-4, em cada linha
                                        .px(px(16.))
                                        .when(last, |this| this.pb(px(16.)))
                                        .min_w_0()
                                        .child(rows(ix, window, cx))
                                        .into_any_element()
                                })
                                .size_full()
                                .min_h_0(),
                        )
                    })
                    .when(list.is_none(), |this| {
                        this.child(
                            ScrollArea::new((self.id.clone(), "viewport"))
                                .follows_content()
                                // focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-inset
                                .focus_ring(crate::style::ring_2_inset(ring))
                                .scroll_fade(scroll_fade)
                                .surface(surface)
                                .track_scroll(&handle)
                                .vertical(true)
                                // O conteúdo tem pelo menos a altura da área: o
                                // `contentClassName="flex min-h-full flex-col"`
                                // dos estados sem conversa ocupa a altura toda.
                                .fill(true)
                                .size_full()
                                .min_h_0()
                                .child(
                                    div()
                                        .px(px(16.))
                                        .pb(px(16.))
                                        .min_w_0()
                                        .refine_style(&self.content_style)
                                        .children(self.children),
                                ),
                        )
                    }),
            )
            .when(fade_top, |this| this.child(fade(true)))
            .when(fade_bottom, |this| this.child(fade(false)))
            .child(
                canvas(
                    move |_, window, cx| scroll.after_layout(window, cx),
                    |_, _, _, _| {},
                )
                .absolute()
                .size_0(),
            )
            .when(show_jump, |this| {
                this.child(
                    div()
                        .absolute()
                        .left_0()
                        .right_0()
                        .bottom(px(12.))
                        .flex()
                        .justify_center()
                        .child(
                            ChatJumpToLatestButton::new((self.id.clone(), "jump"), self.jump_label)
                                .surface(surface)
                                .on_click(move |window, cx| {
                                    match &on_jump {
                                        Some(on_jump) => on_jump(window, cx),
                                        None => jump_scroll.scroll_to_latest(cx),
                                    }
                                    cx.notify(view);
                                }),
                        ),
                )
            })
            // `inert` vale só para a conversa: o bloqueio fica por baixo da
            // camada de cima, que continua interativa.
            .when(self.inactive, |this| {
                this.child(
                    div()
                        .id(ElementId::Name(format!("{}-inert", self.id).into()))
                        .absolute()
                        .inset_0()
                        .occlude(),
                )
            })
            .when_some(self.overlay, |this, overlay| this.child(overlay))
    }
}
