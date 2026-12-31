//! Posicionamento e abertura por hover compartilhados pelo Tooltip, Popover e
//! Menu. Os nomes seguem o `Positioner` do Base UI (`side`, `align`,
//! `sideOffset`); a medição do gatilho, o desenho por cima de tudo e o ajuste à
//! janela vêm do `Popup` do `gpui-base`.

use std::time::Duration;

use std::cell::Cell;
use std::rc::Rc;

use crate::kit::{
    Anchor, AnyElement, App, Bounds, Context, ElementId, Entity, FocusHandle, IntoElement,
    ParentElement, Pixels, RenderOnce, Styled, Task, Window, base, canvas, deferred, div, point,
    prelude::FluentBuilder as _, px,
};

/// O Tab do `Root` a partir do foco atual, dentro do modal que o prende, sem
/// parar no popup que acabou de fechar: a ordem do quadro na tela ainda o tem.
pub(crate) fn tab_past(
    closed: Option<&FocusHandle>,
    back: bool,
    window: &mut Window,
    cx: &mut App,
) {
    let trap = base::active_focus_trap(window, cx);
    let start = window.focused(cx);
    let mut visited = Vec::new();
    loop {
        if back {
            window.focus_prev(cx);
        } else {
            window.focus_next(cx);
        }
        let stale = closed.is_some_and(|popup| popup.contains_focused(window, cx));
        let trapped = (trap.as_ref()).is_none_or(|trap| trap.contains_focused(window, cx));
        if !stale && trapped {
            return;
        }
        let focused = window.focused(cx);
        // Uma volta inteira sem outro lugar: fica onde estava.
        if visited.contains(&focused) {
            if let Some(start) = start {
                window.focus(&start, cx);
            }
            return;
        }
        visited.push(focused);
    }
}

/// Lado do gatilho onde o popup aparece.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Side {
    Top,
    #[default]
    Bottom,
    Left,
    Right,
}

/// Alinhamento do popup ao longo do lado escolhido. Nos lados esquerdo e
/// direito o popup fica sempre centralizado na vertical: o `Popup` do
/// `gpui-base` não tem âncoras de canto nesses lados.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Align {
    Start,
    #[default]
    Center,
    End,
}

/// Canto do popup preso ao gatilho. Nos lados esquerdo e direito o popup fica
/// centralizado na vertical.
pub(crate) fn anchor(side: Side, align: Align) -> Anchor {
    match (side, align) {
        (Side::Bottom, Align::Start) => Anchor::TopLeft,
        (Side::Bottom, Align::Center) => Anchor::TopCenter,
        (Side::Bottom, Align::End) => Anchor::TopRight,
        (Side::Top, Align::Start) => Anchor::BottomLeft,
        (Side::Top, Align::Center) => Anchor::BottomCenter,
        (Side::Top, Align::End) => Anchor::BottomRight,
        (Side::Left, _) => Anchor::RightCenter,
        (Side::Right, _) => Anchor::LeftCenter,
    }
}

/// Tolerância ao sair do gatilho e do popup antes de fechar. O Base UI usa um
/// "polígono seguro" entre os dois; aqui o ponteiro tem esse tempo para
/// atravessar o vão de 4 px até o popup.
pub(crate) const HOVER_GRACE: Duration = Duration::from_millis(100);

/// Um aperto no gatilho até este tempo depois de o hover abrir só fixa o
/// popup (`PATIENT_CLICK_THRESHOLD` do Base UI, o `stickIfOpen`); depois,
/// fecha.
const PATIENT_CLICK: Duration = Duration::from_millis(500);

/// O motivo da abertura (`trigger-hover` e `trigger-press` do Base UI).
#[derive(Clone, Copy)]
enum OpenedBy {
    /// Pelo ponteiro parado no gatilho, neste instante.
    Hover(std::time::Instant),
    /// Pelo aperto (ou Enter/Espaço), ou fixado por ele: fica aberto mesmo
    /// sem o ponteiro.
    Press,
}

/// Abertura por hover com atraso, como `openOnHover`/`delay` do Base UI: abre
/// depois de `delay` com o ponteiro parado no gatilho e fecha
/// [`HOVER_GRACE`] depois que ele sai do gatilho e do popup.
pub(crate) struct HoverOpen {
    trigger: bool,
    content: bool,
    open: bool,
    /// Por que está aberto (o `openChangeReason` do Base UI); `None` fechado
    /// ou aberto de início.
    opened_by: Option<OpenedBy>,
    /// Acabou de fechar por um clique fora; o clique no gatilho que causou
    /// isso não deve reabrir.
    closed_by_outside: bool,
    pending: Option<Task<()>>,
}

impl HoverOpen {
    pub(crate) fn new(open: bool) -> Self {
        Self {
            trigger: false,
            content: false,
            open,
            opened_by: None,
            closed_by_outside: false,
            pending: None,
        }
    }

    /// Aberto por clique (ou Enter/Espaço): o `data-pressed` do gatilho no
    /// Base UI (`isPressOpenedByTrigger`).
    pub(crate) fn opened_by_press(&self) -> bool {
        self.open && matches!(self.opened_by, Some(OpenedBy::Press))
    }

    /// Aberto pelo hover: sem fundo modal nem foco dentro do popup.
    pub(crate) fn opened_by_hover(&self) -> bool {
        self.open && matches!(self.opened_by, Some(OpenedBy::Hover(_)))
    }

    /// Clique no gatilho: fechado, abre fixo; aberto pelo hover há menos de
    /// [`PATIENT_CLICK`], só fixa (`stickIfOpen` do Base UI); senão, fecha.
    pub(crate) fn toggle_pinned(&mut self, cx: &mut Context<Self>) {
        if std::mem::take(&mut self.closed_by_outside) {
            return;
        }
        match self.opened_by {
            _ if !self.open => self.open_by_press(cx),
            Some(OpenedBy::Hover(at)) if crate::clock::since(at) < PATIENT_CLICK => {
                self.open_by_press(cx)
            }
            _ => self.close(cx),
        }
    }

    /// Abre (ou fixa o que o hover abriu) pelo aperto ou pelo teclado.
    pub(crate) fn open_by_press(&mut self, cx: &mut Context<Self>) {
        self.pending = None;
        self.open = true;
        self.opened_by = Some(OpenedBy::Press);
        cx.notify();
    }

    fn open_by_hover(&mut self, cx: &mut Context<Self>) {
        self.pending = None;
        self.open = true;
        self.opened_by = Some(OpenedBy::Hover(crate::clock::instant()));
        cx.notify();
    }

    /// Enter ou Espaço no gatilho: o clique fora anterior não conta, porque
    /// não foi este gesto que o causou.
    pub(crate) fn toggle_pinned_from_keyboard(&mut self, cx: &mut Context<Self>) {
        self.closed_by_outside = false;
        self.toggle_pinned(cx);
    }

    /// Clique fora do popup. Apertar o próprio gatilho não conta (o Base UI
    /// não trata o gatilho como fora): o chip de reação clicado com a lista
    /// aberta pelo hover a deixa aberta.
    pub(crate) fn close_from_outside(&mut self, cx: &mut Context<Self>) {
        if self.open && !self.trigger {
            self.closed_by_outside = true;
            self.close(cx);
        }
    }

    pub(crate) fn is_open(&self) -> bool {
        self.open
    }

    /// Fecha na hora (clique, Escape, perda de foco). O ponteiro só volta a
    /// contar quando entrar de novo no gatilho ou no popup.
    pub(crate) fn close(&mut self, cx: &mut Context<Self>) {
        self.pending = None;
        self.trigger = false;
        self.content = false;
        self.opened_by = None;
        if self.open {
            self.open = false;
            cx.notify();
        }
    }

    fn update(&mut self, delay: Duration, cx: &mut Context<Self>) {
        let wanted = self.trigger || self.content || self.opened_by_press();
        if !wanted {
            if !self.open {
                self.pending = None;
                return;
            }
            self.pending = Some(cx.spawn(async move |this, cx| {
                cx.background_executor().timer(HOVER_GRACE).await;
                this.update(cx, |this, cx| {
                    this.pending = None;
                    if !this.trigger && !this.content && this.open {
                        this.open = false;
                        this.opened_by = None;
                        cx.notify();
                    }
                })
                .ok();
            }));
            return;
        }
        if self.open {
            // Voltou a tempo: cancela o fechamento.
            self.pending = None;
            return;
        }
        if self.pending.is_some() {
            return;
        }
        if delay.is_zero() {
            self.open_by_hover(cx);
            return;
        }
        self.pending = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(delay).await;
            this.update(cx, |this, cx| {
                this.pending = None;
                if this.trigger || this.content {
                    this.open_by_hover(cx);
                }
            })
            .ok();
        }));
    }

    pub(crate) fn hover_trigger(&mut self, hovered: bool, delay: Duration, cx: &mut Context<Self>) {
        self.trigger = hovered;
        if hovered {
            self.closed_by_outside = false;
        }
        self.update(delay, cx);
    }

    pub(crate) fn hover_content(&mut self, hovered: bool, cx: &mut Context<Self>) {
        self.content = hovered;
        self.update(Duration::ZERO, cx);
    }
}

/// Foco do teclado dentro de um gatilho (`:focus-visible` no navegador): o
/// `FocusHandle` para o invólucro do gatilho (fora da ordem do Tab, só para
/// saber se o foco está dentro dele) e se há foco de teclado ali agora. O
/// Tooltip do Base UI abre assim, sem espera; o chip de reação abre a lista.
pub(crate) fn focus_visible_within(
    id: impl Into<crate::kit::ElementId>,
    window: &mut Window,
    cx: &mut App,
) -> (crate::kit::FocusHandle, bool) {
    let id: crate::kit::ElementId = id.into();
    let handle = window
        .use_keyed_state((id, "focus-within"), cx, |_, cx| {
            cx.focus_handle().tab_stop(false)
        })
        .read(cx)
        .clone();
    let visible = window.last_input_was_keyboard() && handle.contains_focused(window, cx);
    (handle, visible)
}

/// Estado de hover guardado no elemento com o id indicado.
/// `default_open` vale só na criação, como o `defaultOpen` do Base UI.
pub(crate) fn hover_state(
    id: impl Into<crate::kit::ElementId>,
    default_open: bool,
    window: &mut Window,
    cx: &mut App,
) -> Entity<HoverOpen> {
    let id: crate::kit::ElementId = id.into();
    window.use_keyed_state((id, "hover-open"), cx, move |_, _| {
        HoverOpen::new(default_open)
    })
}

/// `collisionPadding` padrão do Base UI: distância mínima da borda da janela.
pub(crate) const COLLISION_PADDING: f32 = 5.;

/// Lado efetivo de um popup, com a virada do Base UI (`collisionAvoidance`):
/// quando o popup não cabe no lado pedido e cabe no oposto, ele vira. Quando
/// não cabe em nenhum, fica no lado pedido com a altura limitada ao espaço que
/// sobra (`--available-height`). O posicionador do `gpui-base` só empurraria o
/// popup para dentro da janela, cobrindo o gatilho.
///
/// A decisão usa a posição medida no quadro anterior (`on_position`) e vale do
/// quadro seguinte em diante; a entrada com fade esconde essa troca.
#[derive(Clone, Default)]
pub(crate) struct Flip {
    flipped: Rc<Cell<bool>>,
    available: Rc<Cell<Option<f32>>>,
    viewport: Rc<Cell<Option<(f32, f32)>>>,
    /// Gatilho usado na última decisão; se ele se mover, decide de novo.
    trigger: Rc<Cell<Option<Bounds<Pixels>>>>,
    /// A decisão mudou e o próximo quadro precisa ser desenhado: sem isso, a
    /// troca só aparecia se a animação de entrada ainda estivesse pedindo
    /// quadros (e nunca com movimento reduzido). Ver [`Flip::probe`].
    redraw: Rc<Cell<bool>>,
    /// O observador já rodou desde que o popup abriu.
    observed: Rc<Cell<bool>>,
}

impl Flip {
    /// Estado guardado no elemento com o id indicado. Se a janela mudou de
    /// tamanho, a decisão anterior cai aqui, antes de o chamador ler o lado e
    /// a altura deste quadro.
    pub(crate) fn state(
        id: impl Into<crate::kit::ElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> Self {
        let id: crate::kit::ElementId = id.into();
        let flip = window
            .use_keyed_state((id, "flip"), cx, |_, _| Flip::default())
            .read(cx)
            .clone();
        flip.sync_viewport(window.viewport_size());
        flip
    }

    /// O observador já viu o popup aberto e não pediu outra decisão: o lado e
    /// a altura deste quadro são os definitivos.
    pub(crate) fn settled(&self) -> bool {
        self.observed.get() && !self.redraw.get()
    }

    /// O lado a usar agora.
    pub(crate) fn side(&self, side: Side) -> Side {
        if !self.flipped.get() {
            return side;
        }
        match side {
            Side::Top => Side::Bottom,
            Side::Bottom => Side::Top,
            Side::Left => Side::Right,
            Side::Right => Side::Left,
        }
    }

    /// Altura máxima quando o popup não cabe na janela.
    pub(crate) fn available_height(&self) -> Option<f32> {
        self.available.get()
    }

    /// Volta ao lado pedido (ao fechar ou quando a geometria muda).
    pub(crate) fn reset(&self) {
        self.flipped.set(false);
        self.available.set(None);
        self.trigger.set(None);
        self.observed.set(false);
    }

    /// Mudou o tamanho da janela: decide de novo o lado e a altura.
    fn sync_viewport(&self, viewport: crate::kit::Size<Pixels>) {
        let size = (f32::from(viewport.width), f32::from(viewport.height));
        if self.viewport.get() != Some(size) {
            self.viewport.set(Some(size));
            self.reset();
        }
    }

    /// Elemento vazio para pôr no conteúdo do popup: pede o próximo quadro
    /// quando o observador mudou a decisão. O conteúdo é preparado depois do
    /// `on_position`, então ele vê a decisão do quadro atual.
    pub(crate) fn probe(&self) -> impl IntoElement {
        let redraw = self.redraw.clone();
        canvas(
            move |_, window, _| {
                if redraw.take() {
                    window.request_animation_frame();
                }
            },
            |_, _, _, _| {},
        )
        .absolute()
        .size_0()
    }

    /// Observador para `on_position`: decide o lado e a altura do próximo
    /// quadro. `side` é o lado usado neste quadro (já com a virada).
    pub(crate) fn observer(
        &self,
        side: Side,
        offset: f32,
        viewport: crate::kit::Size<Pixels>,
    ) -> impl Fn(crate::kit::base::ResolvedPosition, Bounds<Pixels>) + 'static {
        let flipped = self.flipped.clone();
        let available = self.available.clone();
        let last_trigger = self.trigger.clone();
        let redraw = self.redraw.clone();
        let observed = self.observed.clone();
        move |resolved, trigger| {
            // Primeira medida desde que abriu: o próximo quadro já mostra o
            // popup (ver [`Flip::settled`]).
            if !observed.replace(true) {
                redraw.set(true);
            }
            let set_available = |value: Option<f32>| {
                if available.get() != value {
                    available.set(value);
                    redraw.set(true);
                }
            };
            if last_trigger
                .replace(Some(trigger))
                .is_some_and(|last| last != trigger)
                && (flipped.get() || available.get().is_some())
            {
                // O gatilho andou (rolagem, layout): a altura e o lado de antes
                // não valem mais. O próximo quadro mede o popup inteiro, no
                // lado pedido, e decide de novo.
                flipped.set(false);
                available.set(None);
                last_trigger.set(None);
                redraw.set(true);
                return;
            }
            if available.get().is_some() {
                return;
            }
            let popup = resolved.bounds;
            let gap = offset;
            let pad = COLLISION_PADDING;
            let height = f32::from(popup.size.height);
            let width = f32::from(popup.size.width);
            let (top, bottom) = (f32::from(trigger.top()), f32::from(trigger.bottom()));
            let (left, right) = (f32::from(trigger.left()), f32::from(trigger.right()));
            let (vw, vh) = (f32::from(viewport.width), f32::from(viewport.height));
            let vertical = matches!(side, Side::Top | Side::Bottom);
            // Ao lado do gatilho, a altura disponível é a da janela inteira.
            let window_height = vh - 2. * pad;
            if !vertical && height > window_height + 0.5 {
                set_available(Some(window_height.max(0.)));
            }
            // Espaço no lado atual e no oposto.
            let (here, there, needed) = match side {
                Side::Bottom => (vh - bottom - gap - pad, top - gap - pad, height),
                Side::Top => (top - gap - pad, vh - bottom - gap - pad, height),
                Side::Right => (vw - right - gap - pad, left - gap - pad, width),
                Side::Left => (left - gap - pad, vw - right - gap - pad, width),
            };
            if needed <= here + 0.5 {
                return;
            }
            if flipped.get() {
                // Já trocou de lado e ainda não cabe: limita a altura.
                if vertical {
                    set_available(Some(here.max(0.)));
                }
            } else if needed <= there + 0.5 {
                flipped.set(true);
                redraw.set(true);
            } else if there > here {
                // Não cabe em nenhum lado: fica no que tem mais espaço, como o
                // `flip` do Floating UI ("bestFit") usado pelo Base UI.
                flipped.set(true);
                redraw.set(true);
                if vertical {
                    set_available(Some(there.max(0.)));
                }
            } else if vertical {
                set_available(Some(here.max(0.)));
            }
        }
    }
}

/// Popup preso a um lado do gatilho pelo `Positioner::side` do `gpui-base`:
/// troca para o lado oposto quando não cabe (ou fica no lado com mais espaço)
/// e se ajusta à janela, como o `Positioner` do Base UI. Usado pelos submenus
/// (`side="inline-end" align="start"`, `sideOffset` 0).
#[derive(IntoElement)]
pub(crate) struct SidePopup {
    id: ElementId,
    trigger: AnyElement,
    content: Option<AnyElement>,
    side: Side,
    align: Align,
    align_offset: f32,
    side_offset: f32,
    full_width: bool,
}

impl SidePopup {
    pub(crate) fn new(id: impl Into<ElementId>, trigger: impl IntoElement) -> Self {
        Self {
            id: id.into(),
            trigger: trigger.into_any_element(),
            content: None,
            side: Side::Bottom,
            align: Align::Center,
            align_offset: 0.,
            side_offset: 0.,
            full_width: false,
        }
    }

    /// O gatilho ocupa a largura do pai (o grupo do campo do Autocomplete,
    /// `w-full`, que no original não tem invólucro).
    pub(crate) fn full_width(mut self) -> Self {
        self.full_width = true;
        self
    }

    pub(crate) fn side(mut self, side: Side) -> Self {
        self.side = side;
        self
    }

    pub(crate) fn align(mut self, align: Align) -> Self {
        self.align = align;
        self
    }

    /// `alignOffset`: deslocamento ao longo do lado (negativo sobe ou vai
    /// para a esquerda).
    pub(crate) fn align_offset(mut self, offset: f32) -> Self {
        self.align_offset = offset;
        self
    }

    /// `sideOffset`: distância entre o gatilho e o popup (o `ComposerPopup`
    /// usa 4 px).
    pub(crate) fn side_offset(mut self, offset: f32) -> Self {
        self.side_offset = offset;
        self
    }

    pub(crate) fn content(mut self, content: impl IntoElement) -> Self {
        self.content = Some(content.into_any_element());
        self
    }
}

/// Um popup num ponto da janela, sem se ajustar a ela: quem chama já o pôs
/// dentro (a lista do [`crate::Select`] por cima do gatilho).
pub(crate) fn popup_at(
    corner: crate::kit::Point<Pixels>,
    content: impl IntoElement,
) -> impl IntoElement {
    deferred(
        crate::kit::anchored()
            .position_mode(crate::kit::AnchoredPositionMode::Window)
            .position(corner)
            .child(crate::kit::InteractiveElement::occlude(div()).child(content)),
    )
    .with_priority(base::POPUP_PRIORITY)
}

impl RenderOnce for SidePopup {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        // Caixa do gatilho medida no quadro anterior; `None` até a primeira medida.
        let measured = window
            .use_keyed_state((self.id.clone(), "side-popup"), cx, |_, _| {
                Rc::new(Cell::new(None::<Bounds<Pixels>>))
            })
            .read(cx)
            .clone();
        let open = self.content.is_some();
        let root = div()
            .relative()
            .when(self.full_width, |this| this.w_full())
            .child(self.trigger)
            .child(
                canvas(
                    {
                        let measured = measured.clone();
                        move |bounds, window, _| {
                            // O submenu se posiciona com a medida do quadro
                            // anterior; se o gatilho andou (a lista do menu rolou),
                            // mais um quadro o leva junto.
                            let changed = measured.replace(Some(bounds)) != Some(bounds);
                            if changed && open {
                                window.request_animation_frame();
                            }
                        }
                    },
                    |_, _, _, _| {},
                )
                .absolute()
                .top_0()
                .left_0()
                .size_full(),
            );
        let (Some(content), Some(trigger)) = (self.content, measured.get()) else {
            return root;
        };
        // O `alignOffset` desloca a referência ao longo do lado.
        let shift = px(self.align_offset);
        let reference = match self.side {
            Side::Left | Side::Right => {
                Bounds::new(trigger.origin + point(px(0.), shift), trigger.size)
            }
            Side::Top | Side::Bottom => {
                Bounds::new(trigger.origin + point(shift, px(0.)), trigger.size)
            }
        };
        let placement = match self.side {
            Side::Top => base::Placement::Top,
            Side::Bottom => base::Placement::Bottom,
            Side::Left => base::Placement::Left,
            Side::Right => base::Placement::Right,
        };
        let align = match self.align {
            Align::Start => base::Align::Start,
            Align::Center => base::Align::Center,
            Align::End => base::Align::End,
        };
        root.child(
            deferred(
                base::Positioner::side(reference)
                    .placement(placement)
                    .align(align)
                    .offset(px(self.side_offset))
                    .margin(px(COLLISION_PADDING))
                    .occlude()
                    .child(content),
            )
            .with_priority(base::POPUP_PRIORITY),
        )
    }
}
