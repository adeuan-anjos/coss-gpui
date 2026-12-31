//! Segmented Control — `apps/ui/registry/default/ui/segmented-control.tsx` do
//! coss ui.
//!
//! Uma barra (`bg-muted`, `p-0.5`, `gap-0.5`, `rounded-lg`) com um indicador
//! que desliza até o item ativo (`transition-[width,height,translate]
//! duration-200 ease-in-out`). No coss ele é só o visual: o comportamento
//! vem do elemento passado em `render`. Aqui o comportamento é escolhido com
//! [`SegmentedBehavior`], seguindo a tabela "Choose the right primitive":
//!
//! - [`SegmentedBehavior::ToggleGroup`] (padrão): filtro ou modo exclusivo;
//!   clicar no ativo o solta. Setas movem o foco, Home e End vão às pontas.
//! - [`SegmentedBehavior::RadioGroup`]: valor de formulário, sempre um;
//!   setas movem o foco e escolhem.
//! - [`SegmentedBehavior::Navigation`]: links (`aria-current="page"`); cada
//!   item entra na ordem do Tab, sem setas.
//!
//! Antes de medir os itens (o primeiro quadro), o item ativo pinta a própria
//! pílula, como o coss antes da hidratação.
//!
//! ```ignore
//! SegmentedControl::new("filters")
//!     .default_value("all")
//!     .item(SegmentedControlItem::new("all").label("Todas"))
//!     .item(SegmentedControlItem::new("unread").label("Não lidas"))
//!     .on_change(|value, _, _| println!("{value:?}"));
//! ```

use std::cell::RefCell;
use std::rc::Rc;
use std::time::{Duration, Instant};

use crate::composite::{self, Items};
use crate::icon::{Icon, IconName};
use crate::kit::{
    AnyElement, App, Bounds, ElementId, FocusHandle, FontWeight, Hsla, InteractiveElement,
    IntoElement, ParentElement, Pixels, RenderOnce, SharedString, StatefulInteractiveElement as _,
    StyleRefinement, Styled, Window, base::StyledExt as _, div, prelude::FluentBuilder as _, px,
};
use crate::separator::Orientation;
use crate::style::{TRANSITION, Transition, ease, shadow_sm};
use crate::theme::{ActiveTheme, lerp_color, radius, with_alpha};

/// `duration-200` do indicador.
pub(crate) const SLIDE: Duration = Duration::from_millis(200);
/// `disabled:opacity-64`.
pub(crate) const DISABLED_OPACITY: f32 = 0.64;
/// `outline-2` do item focado pelo teclado.
const OUTLINE_WIDTH: f32 = 2.;
/// `gap-1.5` de `segmentedControlItemLayoutClassName`.
pub(crate) const ITEM_GAP: f32 = 6.;
/// `[&_svg:not([class*='opacity-'])]:opacity-80`.
pub(crate) const ICON_OPACITY: f32 = 0.8;

/// `segmentedControlIndicatorSurfaceClassName` (também usado pelo
/// `Tabs.Indicator`): `rounded-md bg-background shadow-sm/5 dark:bg-input`.
/// `radius` é o `rounded-md` (`--radius` − 2 px).
pub(crate) fn indicator_surface<E: Styled>(this: E, theme: &crate::Theme, radius: f32) -> E {
    let surface = if theme.is_dark {
        theme.input
    } else {
        theme.background
    };
    this.rounded(px(radius)).bg(surface).shadow(shadow_sm(0.05))
}

/// Um ícone dentro do item, como `segmentedControlItemLayoutClassName`:
/// `[&_svg]:-mx-0.5 shrink-0`, `sm:size-4` e 80% de opacidade quando o ícone
/// não diz outra (`opacity`).
pub(crate) fn item_icon(icon: IconName, color: Hsla, opacity: Option<f32>) -> AnyElement {
    div()
        .mx(px(-2.))
        .flex_shrink_0()
        .child(
            Icon::new(icon)
                .size(16.)
                .color(with_alpha(color, opacity.unwrap_or(ICON_OPACITY))),
        )
        .into_any_element()
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SegmentedControlSize {
    Sm,
    #[default]
    Default,
    Lg,
}

impl SegmentedControlSize {
    /// (altura, padding horizontal) de desktop: `sm:h-6.5`, `sm:h-7.5`,
    /// `sm:h-8.5` com `px-[calc(--spacing(2|2.5|3)-1px)]`.
    pub const fn metrics(self) -> (f32, f32) {
        match self {
            Self::Sm => (26., 7.),
            Self::Default => (30., 9.),
            Self::Lg => (34., 11.),
        }
    }
}

/// O comportamento que, no coss, vem do elemento passado em `render`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SegmentedBehavior {
    /// `ToggleGroupPrimitive` com `TogglePrimitive`: filtro exclusivo que pode
    /// ficar vazio.
    #[default]
    ToggleGroup,
    /// `RadioGroupPrimitive` com `RadioPrimitive.Root`: sempre um valor.
    RadioGroup,
    /// `<nav>` com `<a aria-current="page">`.
    Navigation,
}

enum Part {
    Icon(IconName),
    Label(SharedString),
}

/// Um segmento (`SegmentedControlItem`), identificado pelo valor.
pub struct SegmentedControlItem {
    value: SharedString,
    parts: Vec<Part>,
    disabled: bool,
    grow: bool,
    accessibility_label: Option<SharedString>,
}

impl SegmentedControlItem {
    pub fn new(value: impl Into<SharedString>) -> Self {
        Self {
            value: value.into(),
            parts: Vec::new(),
            disabled: false,
            grow: false,
            accessibility_label: None,
        }
    }

    /// Ícone de 16 px a 80% (`[&_svg]:size-4 opacity-80 -mx-0.5`).
    pub fn icon(mut self, icon: IconName) -> Self {
        self.parts.push(Part::Icon(icon));
        self
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.parts.push(Part::Label(label.into()));
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// `className="grow"`: divide a largura da barra com os outros.
    pub fn grow(mut self) -> Self {
        self.grow = true;
        self
    }

    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }
}

type ChangeHandler = Rc<dyn Fn(Option<SharedString>, &mut Window, &mut App)>;

#[derive(IntoElement)]
pub struct SegmentedControl {
    id: ElementId,
    size: SegmentedControlSize,
    behavior: SegmentedBehavior,
    value: Option<Option<SharedString>>,
    default_value: Option<SharedString>,
    disabled: bool,
    items: Vec<SegmentedControlItem>,
    on_change: Option<ChangeHandler>,
    style: StyleRefinement,
    accessibility_label: Option<SharedString>,
}

impl SegmentedControl {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            size: SegmentedControlSize::Default,
            behavior: SegmentedBehavior::ToggleGroup,
            value: None,
            default_value: None,
            disabled: false,
            items: Vec::new(),
            on_change: None,
            style: StyleRefinement::default(),
            accessibility_label: None,
        }
    }

    pub fn size(mut self, size: SegmentedControlSize) -> Self {
        self.size = size;
        self
    }

    /// Nome do grupo para leitores de tela (o `aria-label` do `RadioGroup`
    /// ou do `<nav>` nos exemplos do coss).
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    pub fn behavior(mut self, behavior: SegmentedBehavior) -> Self {
        self.behavior = behavior;
        self
    }

    /// Valor controlado pela aplicação (`None`: nenhum ativo).
    pub fn value(mut self, value: Option<impl Into<SharedString>>) -> Self {
        self.value = Some(value.map(Into::into));
        self
    }

    /// Valor inicial quando a barra guarda o próprio estado.
    pub fn default_value(mut self, value: impl Into<SharedString>) -> Self {
        self.default_value = Some(value.into());
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn item(mut self, item: SegmentedControlItem) -> Self {
        self.items.push(item);
        self
    }

    /// Recebe o valor novo (`None` quando o Toggle Group fica vazio).
    pub fn on_change(
        mut self,
        handler: impl Fn(Option<SharedString>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }
}

impl Styled for SegmentedControl {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// Uma cor com `transition` de 150 ms.
#[derive(Clone, Copy)]
pub(crate) struct ColorTransition {
    from: Hsla,
    to: Hsla,
    start: Instant,
}

impl ColorTransition {
    /// Parada em `color`, sem animar.
    pub(crate) fn at(color: Hsla, now: Instant) -> Self {
        Self {
            from: color,
            to: color,
            start: now,
        }
    }

    pub(crate) fn value(&self, now: Instant) -> Hsla {
        let t = now.saturating_duration_since(self.start).as_secs_f32() / TRANSITION.as_secs_f32();
        if t >= 1. {
            self.to
        } else {
            lerp_color(self.from, self.to, ease(t))
        }
    }

    pub(crate) fn set(&mut self, to: Hsla, now: Instant) {
        if self.to != to {
            self.from = self.value(now);
            self.to = to;
            self.start = now;
        }
    }

    pub(crate) fn running(&self, now: Instant) -> bool {
        self.from != self.to && now.saturating_duration_since(self.start) < TRANSITION
    }
}

/// Posição e tamanho do indicador, cada um com a sua transição.
pub(crate) struct Indicator {
    pub(crate) left: Transition,
    pub(crate) top: Transition,
    pub(crate) width: Transition,
    pub(crate) height: Transition,
}

impl Indicator {
    pub(crate) fn at(rect: Bounds<Pixels>) -> Self {
        let at = |v: Pixels| Transition::at(f32::from(v), SLIDE, Duration::ZERO, ease);
        Self {
            left: at(rect.origin.x),
            top: at(rect.origin.y),
            width: at(rect.size.width),
            height: at(rect.size.height),
        }
    }

    pub(crate) fn set(&mut self, rect: Bounds<Pixels>, now: Instant) {
        self.left.set(f32::from(rect.origin.x), now);
        self.top.set(f32::from(rect.origin.y), now);
        self.width.set(f32::from(rect.size.width), now);
        self.height.set(f32::from(rect.size.height), now);
    }

    pub(crate) fn running(&self, now: Instant) -> bool {
        [&self.left, &self.top, &self.width, &self.height]
            .iter()
            .any(|t| t.running(now))
    }
}

/// Estado entre quadros.
struct ControlState {
    handles: Vec<FocusHandle>,
    highlighted: usize,
    value: Option<SharedString>,
    /// Retângulos dos itens, relativos à caixa de padding da barra (medidos no
    /// quadro anterior).
    rects: Rc<RefCell<Vec<Bounds<Pixels>>>>,
    indicator: Option<Indicator>,
    colors: Vec<Option<ColorTransition>>,
    hovered: Rc<RefCell<Vec<bool>>>,
}

impl RenderOnce for SegmentedControl {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let view = window.current_view();
        let theme = *cx.theme();
        let now = crate::clock::instant();
        let count = self.items.len();
        let default_value = self.default_value.clone();
        let state = window.use_keyed_state((self.id.clone(), "segmented-control"), cx, {
            move |_, _| ControlState {
                handles: Vec::new(),
                highlighted: 0,
                value: default_value,
                rects: Rc::default(),
                indicator: None,
                colors: Vec::new(),
                hovered: Rc::default(),
            }
        });
        state.update(cx, |state, cx| {
            while state.handles.len() < count {
                state.handles.push(cx.focus_handle());
            }
            state.colors.resize(count.max(state.colors.len()), None);
            state.hovered.borrow_mut().resize(count, false);
        });
        let handles = state.read(cx).handles[..count].to_vec();
        let items = Items {
            handles: handles.clone(),
            disabled: self
                .items
                .iter()
                .map(|item| self.disabled || item.disabled)
                .collect(),
        };
        let value = match &self.value {
            Some(value) => value.clone(),
            None => state.read(cx).value.clone(),
        };
        let controlled = self.value.is_some();
        let active = value
            .as_ref()
            .and_then(|value| self.items.iter().position(|item| &item.value == value));
        if let Some(focused) = items.focused_index(window) {
            state.update(cx, |state, _| state.highlighted = focused);
        }
        // O Radio Group põe na ordem do Tab o item marcado.
        let tab_stop = match self.behavior {
            SegmentedBehavior::RadioGroup => match active {
                Some(active) if !items.disabled[active] => Some(active),
                _ => items.tab_stop(state.read(cx).highlighted),
            },
            _ => items.tab_stop(state.read(cx).highlighted),
        };

        // O indicador vai ao retângulo do item ativo medido no quadro anterior.
        let rects = state.read(cx).rects.clone();
        let target = active.and_then(|active| rects.borrow().get(active).copied());
        // `motion-reduce:transition-none`: com movimento reduzido, salta.
        let reduce_motion = cx.reduce_motion();
        let indicator = state.update(cx, |state, _| {
            match (target, state.indicator.as_mut()) {
                (Some(rect), Some(_)) if reduce_motion => {
                    state.indicator = Some(Indicator::at(rect))
                }
                (Some(rect), Some(indicator)) => indicator.set(rect, now),
                (Some(rect), None) => state.indicator = Some(Indicator::at(rect)),
                (None, _) => {}
            }
            let indicator = state.indicator.as_ref().filter(|_| target.is_some())?;
            if indicator.running(now) {
                window.request_animation_frame();
            }
            Some((
                indicator.left.value(now),
                indicator.top.value(now),
                indicator.width.value(now),
                indicator.height.value(now),
            ))
        });
        let measured = indicator.is_some();

        let (height, padding) = self.size.metrics();
        let muted = theme.muted_foreground;
        let hovered = state.read(cx).hovered.clone();
        let behavior = self.behavior;
        let on_change = self.on_change.clone();
        let item_values: Vec<SharedString> = self.items.iter().map(|i| i.value.clone()).collect();

        let mut children: Vec<AnyElement> = Vec::with_capacity(count + 2);
        // Marca fixa no canto da caixa de padding: a origem das medidas.
        children.push(div().absolute().top_0().left_0().into_any_element());
        // `-z-1`: o indicador vai antes dos itens.
        children.push(
            div()
                .absolute()
                .top_0()
                .left_0()
                .when_some(indicator, |this, (left, top, width, height)| {
                    indicator_surface(
                        this.left(px(left)).top(px(top)).w(px(width)).h(px(height)),
                        &theme,
                        radius::MD,
                    )
                })
                .into_any_element(),
        );

        for (i, item) in self.items.into_iter().enumerate() {
            let disabled = self.disabled || item.disabled;
            let is_active = active == Some(i);
            let is_hovered = hovered.borrow().get(i).copied().unwrap_or(false) && !disabled;
            // `text-muted-foreground/72`, `hover:text-muted-foreground` e
            // `text-foreground` no ativo, com `transition-[color]`.
            let target_color = if is_active {
                theme.foreground
            } else if is_hovered {
                muted
            } else {
                with_alpha(muted, 0.72)
            };
            let color = state.update(cx, |state, _| {
                let transition =
                    state.colors[i].get_or_insert(ColorTransition::at(target_color, now));
                transition.set(target_color, now);
                if transition.running(now) {
                    window.request_animation_frame();
                }
                transition.value(now)
            });
            let handle = handles[i].clone();
            // `outline-2 outline-ring` com `transition-[outline-color]`.
            let focus_visible =
                !disabled && handle.is_focused(window) && window.last_input_was_keyboard();
            let ring = crate::field::focus_progress(
                ElementId::NamedInteger(format!("{:?}-ring", self.id).into(), i as u64),
                focus_visible,
                window,
                cx,
            );
            // O nome vem do texto, como no navegador.
            let name = item.accessibility_label.clone().or_else(|| {
                let texts = item.parts.iter().filter_map(|part| match part {
                    Part::Label(text) => Some(text.as_ref()),
                    _ => None,
                });
                let name = texts.collect::<Vec<_>>().join(" ");
                (!name.trim().is_empty()).then(|| name.into())
            });
            let parts: Vec<AnyElement> = item
                .parts
                .into_iter()
                .map(|part| match part {
                    Part::Icon(icon) => item_icon(icon, color, None),
                    Part::Label(text) => div().child(text).into_any_element(),
                })
                .collect();
            let tab = match behavior {
                SegmentedBehavior::Navigation => true,
                _ => tab_stop == Some(i),
            };
            let item_value = item.value.clone();
            let state_for_click = state.clone();
            let on_change = on_change.clone();
            let hovered = hovered.clone();
            children.push(
                crate::kit::base::Button::new(ElementId::NamedInteger(
                    format!("{:?}-item", self.id).into(),
                    i as u64,
                ))
                .track_focus(&handle)
                .tab_stop(tab)
                .disabled(disabled)
                // Papel conforme o `render`: botão de alternar (Toggle Group),
                // rádio marcado (Radio Group) ou link da página atual.
                .map(|this| match behavior {
                    SegmentedBehavior::ToggleGroup => this.aria_toggled(is_active.into()),
                    SegmentedBehavior::RadioGroup => this
                        .role(crate::kit::Role::RadioButton)
                        .aria_toggled(is_active.into()),
                    SegmentedBehavior::Navigation => {
                        this.role(crate::kit::Role::Link).aria_selected(is_active)
                    }
                })
                .when_some(name, |this, label| this.accessibility_label(label))
                .relative()
                .flex()
                .flex_shrink_0()
                .when(item.grow, |this| this.flex_grow(1.))
                .items_center()
                .justify_center()
                .gap(px(ITEM_GAP))
                .h(px(height))
                .px(px(padding))
                .rounded(px(radius::MD))
                .border_1()
                .border_color(crate::kit::hsla(0., 0., 0., 0.))
                .whitespace_nowrap()
                .text_size(px(14.))
                .line_height(px(20.))
                .font_weight(FontWeight::MEDIUM)
                .text_color(color)
                // Sem medida ainda: a pílula estática no próprio item.
                .when(is_active && !measured, |this| {
                    indicator_surface(this, &theme, radius::MD)
                })
                // O contorno: 2 px por fora da borda, afastado pelo
                // `outline-offset` (0 no `<button>`; 1 px no `<a>` da
                // navegação, pela folha do navegador `a:focus-visible`). Uma
                // borda numa caixa crescida, com o miolo e o afastamento
                // transparentes; o raio cresce junto, como o do contorno.
                .when(ring > 0., |this| {
                    let offset = match behavior {
                        SegmentedBehavior::Navigation => 1.,
                        _ => 0.,
                    };
                    let reach = OUTLINE_WIDTH + offset;
                    // As distâncias do `absolute` contam da caixa de
                    // preenchimento: mais a borda de 1 px do item.
                    let inset = px(-reach - 1.);
                    this.child(
                        div()
                            .absolute()
                            .top(inset)
                            .left(inset)
                            .right(inset)
                            .bottom(inset)
                            .rounded(px(radius::MD + reach))
                            .border(px(OUTLINE_WIDTH))
                            .border_color(with_alpha(theme.ring, ring)),
                    )
                })
                .when(disabled, |this| this.opacity(DISABLED_OPACITY))
                .when(!disabled, |this| this.cursor_pointer())
                .on_hover(move |hover, _, cx| {
                    if let Some(slot) = hovered.borrow_mut().get_mut(i) {
                        *slot = *hover;
                    }
                    cx.notify(view);
                })
                .when(!disabled, |this| {
                    this.on_click(move |_, window, cx| {
                        let next = match behavior {
                            SegmentedBehavior::ToggleGroup if is_active => None,
                            _ => Some(item_value.clone()),
                        };
                        state_for_click.update(cx, |state, cx| {
                            state.highlighted = i;
                            if !controlled {
                                state.value = next.clone();
                            }
                            cx.notify();
                        });
                        if let Some(on_change) = &on_change {
                            on_change(next, window, cx);
                        }
                    })
                })
                .children(parts)
                .into_any_element(),
            );
        }

        let rects_for_measure = rects.clone();
        let root = div()
            .relative()
            .flex()
            .w_auto()
            .items_center()
            .justify_center()
            .gap(px(2.))
            .p(px(2.))
            .rounded(px(radius::LG))
            .bg(theme.muted)
            .on_children_prepainted(move |bounds, window, _| {
                let Some(origin) = bounds.first().map(|b| b.origin) else {
                    return;
                };
                let next: Vec<Bounds<Pixels>> = bounds
                    .get(2..)
                    .unwrap_or_default()
                    .iter()
                    .map(|b| Bounds::new(b.origin - origin, b.size))
                    .collect();
                let mut rects = rects_for_measure.borrow_mut();
                if *rects != next {
                    *rects = next;
                    window.refresh();
                }
            })
            .id(self.id.clone())
            // Papel do grupo conforme o `render`: grupo de rádio, navegação
            // ou grupo de botões de alternar.
            .role(match behavior {
                SegmentedBehavior::RadioGroup => crate::kit::Role::RadioGroup,
                SegmentedBehavior::Navigation => crate::kit::Role::Navigation,
                SegmentedBehavior::ToggleGroup => crate::kit::Role::Group,
            })
            .when_some(self.accessibility_label.clone(), |this, label| {
                this.aria_label(label)
            });
        let state_for_move = state.clone();
        let on_change_for_move = self.on_change.clone();
        let root = match behavior {
            SegmentedBehavior::Navigation => root,
            SegmentedBehavior::ToggleGroup => composite::keyboard(
                root,
                items,
                Orientation::Horizontal,
                true,
                true,
                |_, _, _| {},
            ),
            SegmentedBehavior::RadioGroup => {
                let item_values = Rc::new(item_values);
                composite::keyboard(
                    root,
                    items,
                    Orientation::Horizontal,
                    true,
                    false,
                    move |index, window, cx| {
                        let next = item_values.get(index).cloned();
                        state_for_move.update(cx, |state, cx| {
                            if !controlled {
                                state.value = next.clone();
                            }
                            cx.notify();
                        });
                        if let Some(on_change) = &on_change_for_move {
                            on_change(next, window, cx);
                        }
                    },
                )
            }
        };
        root.children(children).refine_style(&self.style)
    }
}
