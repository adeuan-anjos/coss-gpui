//! Toast — `apps/ui/registry/default/ui/toast.tsx` do coss ui (o `Toasts` do
//! `ToastProvider` e o `toastManager`), sobre o comportamento do `Toast` do
//! Base UI.
//!
//! [`ToastManager`] é o `toastManager` (um por aplicação): [`ToastManager::add`]
//! mostra um aviso e [`ToastManager::close`] o fecha. [`ToastViewport`] é o
//! `ToastProvider`: coloque um na raiz de cada janela, por último. Os avisos
//! ficam no canto inferior direito (`position="bottom-right"`, o padrão),
//! fecham sozinhos em 5 s (`timeout` do Base UI; o tempo para com o ponteiro
//! sobre a pilha) e no máximo 3 aparecem (`limit`).
//!
//! Recolhida, a pilha mostra o aviso mais novo inteiro e os de trás espiando
//! 12 px acima dele (`--toast-peek`), cada um 10% menor (`--toast-scale`) e
//! mais escuro, sem o conteúdo. Com o ponteiro sobre ela, os avisos se
//! afastam, cada um com a altura dele e 12 px entre eles (`--toast-gap`).
//!
//! | Classe do original | Aqui |
//! |---|---|
//! | `fixed z-60 mx-auto flex w-[calc(100%-var(--toast-inset)*2)] max-w-90 [--toast-inset:--spacing(4)] sm:[--toast-inset:--spacing(8)]` | camada adiada (por cima dos popups), `right`/`bottom` 32 px (16 px abaixo de 640 px de largura), largura `min(360, janela − 2 × inset)` |
//! | `data-[position*=bottom]:bottom-(--toast-inset) data-[position*=right]:right-(--toast-inset)` | idem |
//! | `absolute z-[calc(9999-var(--toast-index))] h-(--toast-calc-height) w-full select-none rounded-lg border` | aviso `absolute`, o mais novo por cima, raio 10 |
//! | `bg-[color-mix(in_srgb,var(--popover),var(--color-black)_calc(1%*max(0,var(--toast-index,0))))]` / `dark:bg-[color-mix(...6%...)]` | `popover` com preto a 1% (claro) ou 6% (escuro) por posição |
//! | `not-dark:bg-clip-padding text-popover-foreground shadow-lg/5` e o reflexo `before:shadow-[0_1px_--theme(--color-black/4%)]` / `dark:before:shadow-[0_-1px_--theme(--color-white/6%)]` | [`popup_surface`] com `shadow_lg(0.05)` |
//! | `data-expanded:bg-popover dark:data-expanded:bg-popover` | expandida: `popover` sem escurecer |
//! | `[transition:transform_.5s_cubic-bezier(.22,1,.36,1),opacity_.5s,height_.15s,background-color_.5s]` | posição e escala em 500 ms nessa curva; opacidade 500 ms; altura 150 ms |
//! | `data-[position*=bottom]:bottom-0 ...origin-[50%_calc(50%+50%*min(var(--toast-index,0),1))]` | os de trás encolhem presos pela base, centrados |
//! | `[--toast-gap:--spacing(3)] [--toast-peek:--spacing(3)] [--toast-scale:calc(max(0,1-(var(--toast-index)*.1)))]` | 12 px, 12 px, `1 − 0,1 × posição` |
//! | `after:absolute after:left-0 after:h-[calc(var(--toast-gap)+1px)] after:w-full data-[position*=bottom]:after:bottom-full` | a área de hover cobre a pilha inteira, com os espaços |
//! | `data-limited:opacity-0` | além do limite: opacidade 0 |
//! | `motion-safe:data-[position*=bottom]:data-starting-style:transform-[translateY(calc(100%+var(--toast-inset)))]` | entra de baixo da janela |
//! | `data-ending-style:opacity-0` e `motion-safe:...data-ending-style:...transform-[translateY(calc(100%+var(--toast-inset)))]` | sai descendo e apagando |
//! | `motion-reduce:data-starting-style:opacity-0 motion-reduce:[transition:opacity_.5s,height_.15s,background-color_.5s]` | movimento reduzido: só a opacidade |
//! | `pointer-events-auto flex items-center justify-between gap-1.5 overflow-hidden px-3.5 py-3 text-sm` (`Toast.Content`) | conteúdo `flex items_center justify_between gap 6 px 14 py 12`, 14/20 |
//! | `transition-opacity duration-250 data-behind:opacity-0 data-expanded:opacity-100` | o conteúdo dos de trás some (250 ms) até expandir |
//! | `flex gap-2` / `flex flex-col gap-0.5` | `gap 8` / coluna `gap 2` |
//! | `[&>svg]:h-lh [&>svg]:w-4` (ícone) | ícone de 16 px numa caixa da altura da linha (20) |
//! | `in-data-[type=error]:text-destructive` `in-data-[type=info]:text-info` `in-data-[type=success]:text-success` `in-data-[type=warning]:text-warning`, `in-data-[type=loading]:animate-spin in-data-[type=loading]:opacity-80` | cor por tipo; `loading` é o [`Spinner`] a 80% |
//! | `[&_svg]:pointer-events-none [&_svg]:shrink-0` | o ícone não recebe o ponteiro e não encolhe (`flex_shrink_0`) |
//! | `font-medium` (título) / `text-muted-foreground` (descrição) | `MEDIUM` / `muted_foreground` |
//! | `buttonVariants({ size: "xs" })` (ação) | [`Button`] `Xs` |
//! | `max-w-90` | `MAX_WIDTH` (360) |
//! | `before:pointer-events-none before:absolute before:inset-0 before:rounded-[calc(var(--radius-lg)-1px)]` | o reflexo do [`popup_surface`] |
//! | `dark:bg-[color-mix(in_srgb,var(--popover),var(--color-black)_calc(6%*max(0,var(--toast-index,0))))]` | preto a 6% por posição no tema escuro |
//! | `data-[position*=right]:right-0 data-[position*=right]:left-auto` `data-[position*=bottom]:top-auto` `data-[position*=bottom]:origin-[50%_calc(50%+50%*min(var(--toast-index,0),1))]` | presos à direita e à base da pilha, encolhendo pela base |
//! | `[--toast-calc-height:var(--toast-frontmost-height,var(--toast-height))] [--toast-shrink:calc(1-var(--toast-scale))]` | recolhida, todos têm a altura do mais novo; `1 − escala` |
//! | `data-[position*=bottom]:transform-[translateX(var(--toast-swipe-movement-x))_translateY(calc(var(--toast-swipe-movement-y)-(var(--toast-index)*var(--toast-peek))-(var(--toast-shrink)*var(--toast-calc-height))))_scale(var(--toast-scale))]` | recolhida: `posição × 12 + (1 − escala) × altura` acima da base |
//! | `data-[position*=bottom]:[--toast-calc-offset-y:calc(var(--toast-offset-y)*-1+var(--toast-index)*var(--toast-gap)*-1+var(--toast-swipe-movement-y))]` `data-expanded:h-(--toast-height)` `data-position:data-expanded:transform-[translateX(var(--toast-swipe-movement-x))_translateY(var(--toast-calc-offset-y))]` | expandida: a soma das alturas dos mais novos + `posição × 12`, cada um com a altura dele |
//! | `motion-safe:data-[position*=bottom]:data-ending-style:not-data-limited:not-data-swipe-direction:transform-[translateY(calc(100%+var(--toast-inset)))]` | sai descendo (menos os além do limite) |
//! | `data-behind:not-data-expanded:pointer-events-none` | o conteúdo dos de trás não recebe o ponteiro (não tem tratadores) |
//!
//! Not ported: as outras posições (`position`: `top-left` `top-center`
//! `top-right` `bottom-left` `bottom-center`; aqui só `bottom-right`) e as
//! classes delas: `data-[position*=top]:top-(--toast-inset)`
//! `data-[position*=left]:left-(--toast-inset)` `data-[position*=center]:left-1/2`
//! `data-[position*=center]:-translate-x-1/2` `data-[position*=left]:right-auto`
//! `data-[position*=left]:left-0` `data-[position*=center]:right-0`
//! `data-[position*=center]:left-0` `data-[position*=top]:top-0`
//! `data-[position*=top]:bottom-auto` `data-[position*=top]:after:top-full`
//! `data-[position*=top]:origin-[50%_calc(50%-50%*min(var(--toast-index,0),1))]`
//! `motion-safe:data-[position*=top]:data-starting-style:transform-[translateY(calc(-100%-var(--toast-inset)))]`
//! `motion-safe:data-[position*=top]:data-ending-style:not-data-limited:not-data-swipe-direction:transform-[translateY(calc(-100%-var(--toast-inset)))]`
//!
//! Not ported: as posições de cima (continuação):
//! `data-[position*=top]:[--toast-calc-offset-y:calc(var(--toast-offset-y)+var(--toast-index)*var(--toast-gap)+var(--toast-swipe-movement-y))]`
//! `data-[position*=top]:transform-[translateX(var(--toast-swipe-movement-x))_translateY(calc(var(--toast-swipe-movement-y)+(var(--toast-index)*var(--toast-peek))+(var(--toast-shrink)*var(--toast-calc-height))))_scale(var(--toast-scale))]`
//!
//! Not ported: arrastar para dispensar (\`swipeDirection\`, \`--toast-swipe-movement-*\`):
//! `data-ending-style:data-[swipe-direction=left]:transform-[translateX(calc(var(--toast-swipe-movement-x)-100%-var(--toast-inset)))_translateY(var(--toast-calc-offset-y))]`
//! `data-ending-style:data-[swipe-direction=right]:transform-[translateX(calc(var(--toast-swipe-movement-x)+100%+var(--toast-inset)))_translateY(var(--toast-calc-offset-y))]`
//! `data-ending-style:data-[swipe-direction=up]:transform-[translateY(calc(var(--toast-swipe-movement-y)-100%-var(--toast-inset)))]`
//! `data-ending-style:data-[swipe-direction=down]:transform-[translateY(calc(var(--toast-swipe-movement-y)+100%+var(--toast-inset)))]`
//! `data-expanded:data-ending-style:data-[swipe-direction=left]:transform-[translateX(calc(var(--toast-swipe-movement-x)-100%-var(--toast-inset)))_translateY(var(--toast-calc-offset-y))]`
//! `data-expanded:data-ending-style:data-[swipe-direction=right]:transform-[translateX(calc(var(--toast-swipe-movement-x)+100%+var(--toast-inset)))_translateY(var(--toast-calc-offset-y))]`
//! `data-expanded:data-ending-style:data-[swipe-direction=up]:transform-[translateY(calc(var(--toast-swipe-movement-y)-100%-var(--toast-inset)))]`
//! `data-expanded:data-ending-style:data-[swipe-direction=down]:transform-[translateY(calc(var(--toast-swipe-movement-y)+100%+var(--toast-inset)))]`
//!
//! Not ported: a animação de atualização (\`upsertReplayClassName\`):
//! `animate-toast-error-even` `animate-toast-error-odd` `animate-toast-success-even`
//! `animate-toast-success-odd` `motion-reduce:animate-none`.
//!
//! Not ported: o \`AnchoredToastProvider\` (avisos presos a um elemento):
//! `max-w-[min(--spacing(64),var(--available-width))]` `text-balance` `text-xs`
//! `transition-[scale,opacity]` `motion-safe:data-ending-style:scale-98`
//! `motion-safe:data-starting-style:scale-98` `rounded-md` `shadow-md/5`
//! `before:rounded-[calc(var(--radius-md)-1px)]` `px-2` `py-1`.
//!
//! Diferença (página "Browser vs GPUI"): o GPUI não escala elementos; os
//! avisos de trás são caixas menores (a escala aplicada à caixa), sem o
//! conteúdo, que de todo jeito fica invisível ali.

use std::cell::Cell;
use std::collections::HashMap;
use std::rc::Rc;
use std::time::{Duration, Instant};

use crate::button::{Button, ButtonSize};
use crate::icon::{Icon, IconName};
use crate::kit::{
    AnyElement, App, AppContext as _, ClickEvent, Context, ElementId, Entity, FontWeight, Global,
    Hsla, InteractiveElement as _, IntoElement, ParentElement, RenderOnce, SharedString,
    StatefulInteractiveElement as _, Styled, Window, black, canvas, deferred, div,
    prelude::FluentBuilder as _, px,
};
use crate::spinner::Spinner;
use crate::style::{Transition, css_ease, cubic_bezier, popup_surface, shadow_lg};
use crate::theme::{ActiveTheme, over, radius, with_alpha};

/// `timeout` padrão do `Toast.Provider` do Base UI.
pub const DEFAULT_TIMEOUT: Duration = Duration::from_millis(5000);
/// `limit` padrão do `Toast.Provider` do Base UI.
pub const LIMIT: usize = 3;
const GAP: f32 = 12.;
const PEEK: f32 = 12.;
const MAX_WIDTH: f32 = 360.; // max-w-90
const MOVE: Duration = Duration::from_millis(500);
const FADE: Duration = Duration::from_millis(500);
const RESIZE: Duration = Duration::from_millis(150);
const CONTENT_FADE: Duration = Duration::from_millis(250);

type ActionHandler = Rc<dyn Fn(&mut Window, &mut App)>;

/// `type` do aviso (o ícone e a cor dele).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ToastType {
    Error,
    Info,
    Loading,
    Success,
    Warning,
}

/// O que `toastManager.add` recebe.
#[derive(Clone, Default)]
pub struct ToastOptions {
    title: Option<SharedString>,
    description: Option<SharedString>,
    kind: Option<ToastType>,
    timeout: Option<Duration>,
    action: Option<(SharedString, ActionHandler)>,
}

impl ToastOptions {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = Some(title.into());
        self
    }

    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// `type`.
    pub fn kind(mut self, kind: ToastType) -> Self {
        self.kind = Some(kind);
        self
    }

    /// `timeout` (padrão 5 s); `Duration::ZERO` não fecha sozinho.
    pub fn timeout(mut self, timeout: Duration) -> Self {
        self.timeout = Some(timeout);
        self
    }

    /// `actionProps`: o botão de ação e o que ele faz.
    pub fn action(
        mut self,
        label: impl Into<SharedString>,
        on_click: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Self {
        self.action = Some((label.into(), Rc::new(on_click)));
        self
    }
}

struct ToastEntry {
    id: u64,
    options: ToastOptions,
    /// Tempo já contado para o `timeout` (para com o ponteiro sobre a pilha).
    elapsed: Duration,
    closing: Option<Instant>,
    /// A altura do conteúdo, medida a cada quadro (`--toast-height`).
    height: Rc<Cell<Option<f32>>>,
}

/// `toastManager`: os avisos abertos. Um por aplicação ([`ToastManager::global`]).
pub struct ToastManager {
    toasts: Vec<ToastEntry>,
    next_id: u64,
    hovered: bool,
}

struct GlobalToastManager(Entity<ToastManager>);

impl Global for GlobalToastManager {}

impl ToastManager {
    /// O gerenciador da aplicação (criado no primeiro uso).
    pub fn global(cx: &mut App) -> Entity<ToastManager> {
        if let Some(global) = cx.try_global::<GlobalToastManager>() {
            return global.0.clone();
        }
        let entity = cx.new(|_| ToastManager {
            toasts: Vec::new(),
            next_id: 1,
            hovered: false,
        });
        cx.set_global(GlobalToastManager(entity.clone()));
        entity
    }

    /// `toastManager.add(options)`: mostra o aviso e devolve o id dele.
    pub fn add(options: ToastOptions, cx: &mut App) -> u64 {
        let manager = Self::global(cx);
        let timeout = options.timeout.unwrap_or(DEFAULT_TIMEOUT);
        let id = manager.update(cx, |this, cx| {
            let id = this.next_id;
            this.next_id += 1;
            this.toasts.insert(
                0,
                ToastEntry {
                    id,
                    options,
                    elapsed: Duration::ZERO,
                    closing: None,
                    height: Rc::new(Cell::new(None)),
                },
            );
            cx.notify();
            id
        });
        if !timeout.is_zero() {
            // O relógio do aviso: anda só com o ponteiro fora da pilha.
            let weak = manager.downgrade();
            cx.spawn(async move |cx| {
                const TICK: Duration = Duration::from_millis(100);
                loop {
                    cx.background_executor().timer(TICK).await;
                    let done = weak.update(cx, |this, cx| {
                        let hovered = this.hovered;
                        let Some(entry) = this.toasts.iter_mut().find(|t| t.id == id) else {
                            return true;
                        };
                        if entry.closing.is_some() {
                            return true;
                        }
                        if !hovered {
                            entry.elapsed += TICK;
                        }
                        if entry.elapsed >= timeout {
                            this.start_closing(id, cx);
                            return true;
                        }
                        false
                    });
                    if done.unwrap_or(true) {
                        break;
                    }
                }
            })
            .detach();
        }
        id
    }

    /// `toastManager.close(id)`.
    pub fn close(id: u64, cx: &mut App) {
        let manager = Self::global(cx);
        manager.update(cx, |this, cx| this.start_closing(id, cx));
    }

    fn start_closing(&mut self, id: u64, cx: &mut Context<Self>) {
        let Some(entry) = self.toasts.iter_mut().find(|t| t.id == id) else {
            return;
        };
        if entry.closing.is_some() {
            return;
        }
        entry.closing = Some(crate::clock::instant());
        cx.notify();
        // Depois da saída animada, o aviso deixa a lista.
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(FADE).await;
            this.update(cx, |this, cx| {
                this.toasts.retain(|t| t.id != id);
                if this.toasts.is_empty() {
                    this.hovered = false;
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    /// Quantos avisos estão abertos (os que saem não contam).
    pub fn len(&self) -> usize {
        self.toasts.iter().filter(|t| t.closing.is_none()).count()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

/// Os valores animados de um aviso.
struct Motion {
    bottom: Transition,
    height: Transition,
    scale: Transition,
    opacity: Transition,
    content: Transition,
    darken: Transition,
}

fn toast_curve(t: f32) -> f32 {
    cubic_bezier(0.22, 1., 0.36, 1., t)
}

/// `ToastProvider` (`<Toasts position="bottom-right" />`): a pilha de avisos.
/// Uma por janela, como último filho da raiz.
#[derive(IntoElement, Default)]
pub struct ToastViewport;

impl ToastViewport {
    pub fn new() -> Self {
        Self
    }
}

impl RenderOnce for ToastViewport {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let manager = ToastManager::global(cx);
        let theme = *cx.theme();
        let reduce = cx.reduce_motion();
        let viewport = window.viewport_size();
        let (vw, _) = (f32::from(viewport.width), f32::from(viewport.height));
        // `sm:[--toast-inset:--spacing(8)]` (≥ 640 px), senão 16 px.
        let inset = if vw >= 640. { 32. } else { 16. };
        let width = MAX_WIDTH.min(vw - inset * 2.).max(0.);

        let motions = window
            .use_keyed_state("coss-toast-motions", cx, |_, _| {
                Rc::new(std::cell::RefCell::new(HashMap::<u64, Motion>::new()))
            })
            .read(cx)
            .clone();

        let state = manager.read(cx);
        if state.toasts.is_empty() {
            motions.borrow_mut().clear();
            return div().into_any_element();
        }
        let expanded = state.hovered;
        let now = crate::clock::instant();
        // Os vivos em ordem (o mais novo primeiro); os que saem guardam o
        // lugar que tinham (`--toast-index`).
        let alive: Vec<u64> = state
            .toasts
            .iter()
            .filter(|t| t.closing.is_none())
            .map(|t| t.id)
            .collect();
        let heights: Vec<f32> = state
            .toasts
            .iter()
            .map(|t| t.height.get().unwrap_or(0.))
            .collect();
        let front_height = state
            .toasts
            .iter()
            .find(|t| t.closing.is_none())
            .and_then(|t| t.height.get())
            .unwrap_or(0.);

        let mut animating = false;
        let mut motions = motions.borrow_mut();
        motions.retain(|id, _| state.toasts.iter().any(|t| t.id == *id));
        let mut boxes: Vec<AnyElement> = Vec::new();
        let mut stack_top: f32 = 0.;
        // Do fundo para a frente: o mais novo é desenhado por último.
        for (ix, entry) in state.toasts.iter().enumerate().rev() {
            let index = alive.iter().position(|id| *id == entry.id).unwrap_or(ix) as f32;
            let own_height = heights[ix];
            let closing = entry.closing.is_some();
            let limited = index as usize >= LIMIT;
            let scale = if expanded {
                1.
            } else {
                (1. - index * 0.1).max(0.)
            };
            let height = if expanded || index == 0. {
                if expanded {
                    own_height
                } else {
                    front_height.max(own_height.min(front_height))
                }
            } else {
                front_height
            };
            // Distância da base do aviso até a base da pilha.
            let offset: f32 = if expanded {
                state.toasts[..ix]
                    .iter()
                    .enumerate()
                    .filter(|(_, t)| t.closing.is_none())
                    .map(|(j, _)| heights[j])
                    .sum::<f32>()
                    + index * GAP
            } else {
                index * PEEK + (1. - scale) * height
            };
            let below = -(own_height.max(height) + inset);
            let target_bottom = if closing && !reduce && !limited {
                below
            } else {
                offset
            };
            let target_opacity = if closing || limited { 0. } else { 1. };
            let darken = if expanded {
                0.
            } else if theme.is_dark {
                0.06 * index
            } else {
                0.01 * index
            };
            let content = if expanded || index == 0. { 1. } else { 0. };

            let motion = motions.entry(entry.id).or_insert_with(|| Motion {
                // `data-starting-style`: de baixo da janela; reduzido, apagado.
                bottom: Transition::at(
                    if reduce { offset } else { below },
                    MOVE,
                    Duration::ZERO,
                    toast_curve,
                ),
                height: Transition::at(height, RESIZE, Duration::ZERO, css_ease),
                scale: Transition::at(scale, MOVE, Duration::ZERO, toast_curve),
                opacity: Transition::at(
                    if reduce { 0. } else { 1. },
                    FADE,
                    Duration::ZERO,
                    css_ease,
                ),
                content: Transition::at(content, CONTENT_FADE, Duration::ZERO, css_ease),
                darken: Transition::at(darken, FADE, Duration::ZERO, css_ease),
            });
            if reduce {
                motion.bottom = Transition::at(target_bottom, MOVE, Duration::ZERO, toast_curve);
                motion.scale = Transition::at(scale, MOVE, Duration::ZERO, toast_curve);
            } else {
                motion.bottom.set(target_bottom, now);
                motion.scale.set(scale, now);
            }
            motion.height.set(height, now);
            motion.opacity.set(target_opacity, now);
            motion.content.set(content, now);
            motion.darken.set(darken, now);
            animating |= [
                &motion.bottom,
                &motion.height,
                &motion.scale,
                &motion.opacity,
                &motion.content,
                &motion.darken,
            ]
            .iter()
            .any(|t| t.running(now));

            let bottom = motion.bottom.value(now);
            let box_height = motion.height.value(now);
            let box_scale = motion.scale.value(now);
            // A escala presa pela base e centrada (`origin` 50% 100%).
            let visual_height = box_height * box_scale;
            let visual_width = width * box_scale;
            if !closing {
                stack_top = stack_top.max(bottom + visual_height);
            }
            boxes.push(toast_box(
                entry,
                &theme,
                ToastGeometry {
                    bottom,
                    left: (width - visual_width) / 2.,
                    width: visual_width,
                    height: visual_height,
                    opacity: motion.opacity.value(now),
                    content: motion.content.value(now),
                    darken: motion.darken.value(now),
                },
                manager.clone(),
            ));
        }
        drop(motions);
        if animating {
            window.request_animation_frame();
        }

        // A área de hover: a pilha toda, com os espaços entre os avisos.
        let hover_manager = manager.clone();
        let hover_area = div()
            .id("coss-toast-hover")
            .absolute()
            .left_0()
            .bottom_0()
            .w(px(width))
            .h(px(stack_top.max(0.)))
            .on_hover(move |hovered, _, cx| {
                let hovered = *hovered;
                hover_manager.update(cx, |this, cx| {
                    if this.hovered != hovered {
                        this.hovered = hovered;
                        cx.notify();
                    }
                })
            });

        div()
            .absolute()
            .top_0()
            .left_0()
            .size_full()
            .child(
                deferred(
                    div()
                        .absolute()
                        .right(px(inset))
                        .bottom(px(inset))
                        .w(px(width))
                        .h(px(0.))
                        .child(hover_area)
                        .children(boxes),
                )
                .priority(2),
            )
            .into_any_element()
    }
}

struct ToastGeometry {
    bottom: f32,
    left: f32,
    width: f32,
    height: f32,
    opacity: f32,
    content: f32,
    darken: f32,
}

fn toast_box(
    entry: &ToastEntry,
    theme: &crate::Theme,
    geometry: ToastGeometry,
    manager: Entity<ToastManager>,
) -> AnyElement {
    let options = entry.options.clone();
    let measured = entry.height.clone();
    let color = |kind: ToastType| -> Hsla {
        match kind {
            ToastType::Error => theme.destructive,
            ToastType::Info => theme.info,
            ToastType::Success => theme.success,
            ToastType::Warning => theme.warning,
            ToastType::Loading => theme.popover_foreground,
        }
    };
    let icon = options.kind.map(|kind| {
        let glyph = match kind {
            ToastType::Loading => Spinner::new()
                .size(16.)
                .color(with_alpha(theme.popover_foreground, 0.8))
                .into_any_element(),
            ToastType::Error => Icon::new(IconName::CircleAlert)
                .size(16.)
                .color(color(kind))
                .into_any_element(),
            ToastType::Info => Icon::new(IconName::Info)
                .size(16.)
                .color(color(kind))
                .into_any_element(),
            ToastType::Success => Icon::new(IconName::CircleCheck)
                .size(16.)
                .color(color(kind))
                .into_any_element(),
            ToastType::Warning => Icon::new(IconName::TriangleAlert)
                .size(16.)
                .color(color(kind))
                .into_any_element(),
        };
        // `[&>svg]:h-lh [&>svg]:w-4`.
        // gpui: h-lh, a altura da linha de text-sm (20 px)
        div()
            .flex()
            .h(px(20.))
            .w(px(16.))
            .flex_shrink_0()
            .items_center()
            .child(glyph)
    });
    let text = div()
        .flex()
        .flex_col()
        .gap(px(2.))
        .when_some(options.title.clone(), |this, title| {
            this.child(div().font_weight(FontWeight::MEDIUM).child(title))
        })
        .when_some(options.description.clone(), |this, description| {
            this.child(div().text_color(theme.muted_foreground).child(description))
        });
    let action = options.action.clone().map(|(label, on_click)| {
        Button::new(ElementId::NamedInteger(
            "coss-toast-action".into(),
            entry.id,
        ))
        .size(ButtonSize::Xs)
        .label(label)
        .on_click(move |_: &ClickEvent, window, cx| on_click(window, cx))
    });
    let content = div()
        .relative()
        .flex()
        .items_center()
        .justify_between()
        .gap(px(6.))
        .px(px(14.))
        .py(px(12.))
        .text_size(px(14.))
        .line_height(px(20.))
        .opacity(geometry.content)
        .child(div().flex().gap(px(8.)).children(icon).child(text))
        .children(action)
        // `--toast-height`: a altura natural do conteúdo.
        .child(
            canvas(
                move |bounds, window, _| {
                    let height = f32::from(bounds.size.height);
                    if measured.get() != Some(height) {
                        measured.set(Some(height));
                        window.request_animation_frame();
                    }
                },
                |_, _, _, _| {},
            )
            .absolute()
            .top_0()
            .left_0()
            .size_full(),
        );
    let _ = manager;
    let background = over(with_alpha(black(), geometry.darken), theme.popover);
    popup_surface(theme, radius::LG, shadow_lg(0.05))
        .absolute()
        .bottom(px(geometry.bottom))
        .left(px(geometry.left))
        .w(px(geometry.width))
        .h(px(geometry.height))
        .overflow_hidden()
        .bg(background)
        .opacity(geometry.opacity)
        .child(div().absolute().top_0().left_0().right_0().child(content))
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use super::{ToastOptions, toast_curve};

    #[test]
    fn options_and_curve() {
        let options = ToastOptions::new().title("Saved").description("Done");
        assert_eq!(options.title.as_deref(), Some("Saved"));
        assert!((toast_curve(1.) - 1.).abs() < 1e-4);
        assert!(toast_curve(0.5) > 0.5);
    }
}
