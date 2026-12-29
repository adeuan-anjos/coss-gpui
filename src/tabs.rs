//! Tabs — `apps/ui/registry/default/ui/tabs.tsx` do coss ui.
//!
//! Abas que alternam painéis da mesma página, sobre o comportamento do
//! `Tabs` do Base UI. O visual é o do Segmented Control (o `.tsx` importa de
//! `segmented-control.tsx` os tamanhos, o layout dos ícones e a superfície do
//! indicador), e estas peças vêm do mesmo lugar aqui:
//! [`SegmentedControlSize::metrics`], `segmented_control::item_icon` e
//! `segmented_control::indicator_surface`.
//!
//! - [`Tabs`] (`Tabs.Root`): `flex flex-col gap-2`, `flex-row` na vertical.
//! - [`TabsList`] (`Tabs.List`): `default` com `rounded-lg bg-muted p-0.5`, ou
//!   `underline` com `py-1` (vertical: `px-1`) e hover `bg-accent` nas abas.
//!   O `Tabs.Indicator` vai até a aba ativa com `transition-[width,translate]
//!   duration-200 ease-in-out` (a altura não anima): superfície do Segmented
//!   Control atrás das abas, ou linha `bg-primary` de 2 px por cima, 1 px
//!   para fora da lista (sobre a borda do contêiner do exemplo).
//! - [`TabsTab`] (`Tabs.Tab`): texto `muted-foreground/72` (`underline`:
//!   `muted-foreground`), cheio no hover e `foreground` na ativa, com
//!   `transition-[color,background-color,box-shadow]`; foco pelo teclado com
//!   `ring-2 ring-ring`.
//! - [`TabsPanel`] (`Tabs.Panel`): só o painel ativo é montado
//!   (`keepMounted={false}`) e ele entra na ordem do Tab (`tabIndex={0}`).
//!
//! Teclado como o `CompositeRoot` do Base UI: a lista é uma parada do Tab (a
//! aba ativa), as setas da orientação movem o foco dando a volta, Home e End
//! vão às pontas, e mover o foco não ativa (`activateOnFocus={false}`); Enter,
//! Espaço ou clique ativam.
//!
//! ```ignore
//! Tabs::new("tabs")
//!     .default_value("tab-1")
//!     .list(
//!         TabsList::new()
//!             .tab(TabsTab::new("tab-1").label("Tab 1"))
//!             .tab(TabsTab::new("tab-2").label("Tab 2")),
//!     )
//!     .panel(TabsPanel::new("tab-1").child("Tab 1 content"))
//!     .panel(TabsPanel::new("tab-2").child("Tab 2 content"));
//! ```

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;
use std::time::Duration;

use crate::composite::{self, Items};
use crate::icon::IconName;
use crate::kit::{
    AnyElement, App, Bounds, ElementId, FocusHandle, FontWeight, InteractiveElement, IntoElement,
    ParentElement, Pixels, RenderOnce, Role, SharedString, StatefulInteractiveElement as _,
    StyleRefinement, Styled, Window, base::StyledExt as _, div, hsla, prelude::FluentBuilder as _,
    px,
};
use crate::segmented_control::{
    ColorTransition, DISABLED_OPACITY, ITEM_GAP, Indicator, SLIDE, SegmentedControlSize,
    indicator_surface, item_icon,
};
use crate::separator::Orientation;
use crate::style::{Transition, ease, ring_2_at};
use crate::theme::{ActiveTheme, over, radius, with_alpha};

/// `TabsSize`: os tamanhos do Segmented Control.
pub type TabsSize = SegmentedControlSize;

/// `variant` do `TabsList`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TabsVariant {
    #[default]
    Default,
    Underline,
}

/// O estado de uma aba, para conteúdo que muda com ele (`in-data-active:`,
/// `not-in-data-active:` dos exemplos).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TabState {
    pub active: bool,
    pub hovered: bool,
    pub disabled: bool,
}

type StateChild = Box<dyn FnOnce(TabState) -> AnyElement>;
type Wrap = Box<dyn FnOnce(AnyElement) -> AnyElement>;

pub(crate) enum Part {
    /// Ícone com a opacidade de `className="opacity-N"`, se houver.
    Icon(IconName, Option<f32>),
    Label(SharedString),
    Child(StateChild),
}

/// Uma aba (`TabsTab`), identificada pelo valor.
pub struct TabsTab {
    pub(crate) value: SharedString,
    pub(crate) parts: Vec<Part>,
    pub(crate) disabled: bool,
    pub(crate) size: Option<TabsSize>,
    pub(crate) accessibility_label: Option<SharedString>,
    pub(crate) tooltip: Option<SharedString>,
    pub(crate) style: StyleRefinement,
}

impl TabsTab {
    pub fn new(value: impl Into<SharedString>) -> Self {
        Self {
            value: value.into(),
            parts: Vec::new(),
            disabled: false,
            size: None,
            accessibility_label: None,
            tooltip: None,
            style: StyleRefinement::default(),
        }
    }

    /// Ícone de 16 px a 80% (`[&_svg]:size-4 opacity-80 -mx-0.5`).
    pub fn icon(mut self, icon: IconName) -> Self {
        self.parts.push(Part::Icon(icon, None));
        self
    }

    /// Ícone com `className="opacity-N"` no lugar dos 80%.
    pub fn icon_with_opacity(mut self, icon: IconName, opacity: f32) -> Self {
        self.parts.push(Part::Icon(icon, Some(opacity)));
        self
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.parts.push(Part::Label(label.into()));
        self
    }

    /// Outro conteúdo (um `Badge`), montado com o estado da aba.
    pub fn child_with(mut self, child: impl FnOnce(TabState) -> AnyElement + 'static) -> Self {
        self.parts.push(Part::Child(Box::new(child)));
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// `size` da aba, no lugar do da lista.
    pub fn size(mut self, size: TabsSize) -> Self {
        self.size = Some(size);
        self
    }

    /// `aria-label`; obrigatório nas abas só com ícone.
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    /// A aba como gatilho de um [`crate::Tooltip`] (`<TooltipTrigger
    /// render={<TabsTab />}>` com `<TooltipPopup>`), como no
    /// `ToggleGroupItem`.
    pub fn tooltip(mut self, text: impl Into<SharedString>) -> Self {
        self.tooltip = Some(text.into());
        self
    }
}

impl Styled for TabsTab {
    /// `className` da aba (`h-auto! flex-col`, `size-10!`): por último.
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// A lista de abas (`TabsList`) com o indicador.
pub struct TabsList {
    variant: TabsVariant,
    size: TabsSize,
    tabs: Vec<TabsTab>,
    radius: Option<f32>,
    accessibility_label: Option<SharedString>,
    wrap: Option<Wrap>,
    style: StyleRefinement,
}

impl Default for TabsList {
    fn default() -> Self {
        Self::new()
    }
}

impl TabsList {
    pub fn new() -> Self {
        Self {
            variant: TabsVariant::Default,
            size: TabsSize::Default,
            tabs: Vec::new(),
            radius: None,
            accessibility_label: None,
            wrap: None,
            style: StyleRefinement::default(),
        }
    }

    pub fn variant(mut self, variant: TabsVariant) -> Self {
        self.variant = variant;
        self
    }

    pub fn size(mut self, size: TabsSize) -> Self {
        self.size = size;
        self
    }

    pub fn tab(mut self, tab: TabsTab) -> Self {
        self.tabs.push(tab);
        self
    }

    /// `className="[--radius:N]"`: a lista fica com `rounded-lg` = N e as abas
    /// e o indicador com `rounded-md` = N − 2 (limitados à metade do lado).
    pub fn radius(mut self, radius: f32) -> Self {
        self.radius = Some(radius);
        self
    }

    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    /// Envolve a lista pronta num contêiner do exemplo
    /// (`<div className="border-b"><TabsList …/></div>`).
    pub fn wrap(mut self, wrap: impl FnOnce(AnyElement) -> AnyElement + 'static) -> Self {
        self.wrap = Some(Box::new(wrap));
        self
    }
}

impl Styled for TabsList {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// O painel de uma aba (`TabsPanel`): `flex-1 outline-none`.
pub struct TabsPanel {
    pub(crate) value: SharedString,
    pub(crate) children: Vec<AnyElement>,
    pub(crate) style: StyleRefinement,
}

impl TabsPanel {
    pub fn new(value: impl Into<SharedString>) -> Self {
        Self {
            value: value.into(),
            children: Vec::new(),
            style: StyleRefinement::default(),
        }
    }
}

impl ParentElement for TabsPanel {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl Styled for TabsPanel {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl TabsTab {
    /// O nome para o leitor de tela: o dado, ou o texto da aba (o navegador o
    /// tira do conteúdo do `<button>`; o GPUI, não).
    pub(crate) fn accessible_name(&self) -> Option<SharedString> {
        if self.accessibility_label.is_some() {
            return self.accessibility_label.clone();
        }
        let text: Vec<&str> = self
            .parts
            .iter()
            .filter_map(|part| match part {
                Part::Label(text) => Some(text.as_ref()),
                _ => None,
            })
            .collect();
        (!text.is_empty()).then(|| text.join(" ").into())
    }
}

/// O conteúdo de uma aba, na cor do texto dela.
pub(crate) fn tab_parts(
    parts: Vec<Part>,
    state: TabState,
    color: crate::kit::Hsla,
) -> Vec<AnyElement> {
    parts
        .into_iter()
        .map(|part| match part {
            Part::Icon(icon, opacity) => item_icon(icon, color, opacity),
            Part::Label(text) => div().child(text).into_any_element(),
            Part::Child(child) => child(state),
        })
        .collect()
}

/// As cores do `TabsList` para a [`crate::FolderTabs`], já sobre o fundo da
/// tela: a faixa é o `bg-muted` da lista e o painel, a superfície do indicador
/// (`bg-background dark:bg-input`).
#[derive(Clone, Copy)]
pub(crate) struct FolderColors {
    pub bar: crate::kit::Hsla,
    pub panel: crate::kit::Hsla,
    pub border: crate::kit::Hsla,
}

pub(crate) fn folder_colors(theme: &crate::Theme) -> FolderColors {
    let bar = over(theme.muted, theme.background);
    FolderColors {
        bar,
        panel: if theme.is_dark {
            over(theme.input, bar)
        } else {
            theme.background
        },
        border: theme.border,
    }
}

type ChangeHandler = Rc<dyn Fn(SharedString, &mut Window, &mut App)>;

/// A raiz (`Tabs`).
#[derive(IntoElement)]
pub struct Tabs {
    id: ElementId,
    orientation: Orientation,
    value: Option<SharedString>,
    default_value: Option<SharedString>,
    list: TabsList,
    panels: Vec<TabsPanel>,
    on_value_change: Option<ChangeHandler>,
    style: StyleRefinement,
}

impl Tabs {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            orientation: Orientation::Horizontal,
            value: None,
            default_value: None,
            list: TabsList::new(),
            panels: Vec::new(),
            on_value_change: None,
            style: StyleRefinement::default(),
        }
    }

    /// `orientation`: muda o layout (`data-[orientation=vertical]`) e as setas
    /// (↑ e ↓ na vertical).
    pub fn orientation(mut self, orientation: Orientation) -> Self {
        self.orientation = orientation;
        self
    }

    /// Valor controlado pela aplicação.
    pub fn value(mut self, value: impl Into<SharedString>) -> Self {
        self.value = Some(value.into());
        self
    }

    /// Valor inicial quando as abas guardam o próprio estado. Sem ele (ou se
    /// ele não existe ou está desabilitado), fica a primeira aba habilitada,
    /// como o Base UI.
    pub fn default_value(mut self, value: impl Into<SharedString>) -> Self {
        self.default_value = Some(value.into());
        self
    }

    pub fn list(mut self, list: TabsList) -> Self {
        self.list = list;
        self
    }

    pub fn panel(mut self, panel: TabsPanel) -> Self {
        self.panels.push(panel);
        self
    }

    /// `onValueChange`: recebe o valor da aba ativada.
    pub fn on_value_change(
        mut self,
        handler: impl Fn(SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_value_change = Some(Rc::new(handler));
        self
    }
}

impl Styled for Tabs {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// Transições de uma aba: cor do texto e fundo (`hover:bg-accent`).
#[derive(Clone, Copy)]
struct TabColors {
    text: ColorTransition,
    bg: ColorTransition,
}

/// Estado entre quadros, por valor da aba (a chave do dado, não a posição).
struct TabsState {
    value: Option<SharedString>,
    handles: HashMap<SharedString, FocusHandle>,
    panel_handles: HashMap<SharedString, FocusHandle>,
    highlighted: Option<SharedString>,
    colors: HashMap<SharedString, TabColors>,
    hovered: Rc<RefCell<HashMap<SharedString, bool>>>,
    /// Retângulos das abas, relativos à caixa de padding da lista (medidos no
    /// quadro anterior).
    rects: Rc<RefCell<Vec<Bounds<Pixels>>>>,
    indicator: Option<Indicator>,
}

impl RenderOnce for Tabs {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let now = crate::clock::instant();
        let id = self.id.clone();
        let list = self.list;
        let variant = list.variant;
        let vertical = self.orientation == Orientation::Vertical;
        let count = list.tabs.len();
        let default_value = self.default_value.clone();
        let state = window.use_keyed_state((id.clone(), "tabs"), cx, move |_, _| TabsState {
            value: default_value,
            handles: HashMap::new(),
            panel_handles: HashMap::new(),
            highlighted: None,
            colors: HashMap::new(),
            hovered: Rc::default(),
            rects: Rc::default(),
            indicator: None,
        });
        let values: Vec<SharedString> = list.tabs.iter().map(|tab| tab.value.clone()).collect();
        let disabled: Vec<bool> = list.tabs.iter().map(|tab| tab.disabled).collect();
        let handles: Vec<FocusHandle> = state.update(cx, |state, cx| {
            values
                .iter()
                .map(|value| {
                    state
                        .handles
                        .entry(value.clone())
                        .or_insert_with(|| cx.focus_handle())
                        .clone()
                })
                .collect()
        });
        let items = Items {
            handles: handles.clone(),
            disabled: disabled.clone(),
        };

        // O valor: controlado, ou o guardado; sem aba habilitada com ele, a
        // primeira habilitada (o fallback do `TabsRoot`).
        let controlled = self.value.is_some();
        let stored = self.value.clone().or_else(|| state.read(cx).value.clone());
        let enabled_with =
            |value: &SharedString| values.iter().zip(&disabled).any(|(v, d)| v == value && !*d);
        let value = match stored {
            Some(value) if controlled || enabled_with(&value) => Some(value),
            _ => values
                .iter()
                .zip(&disabled)
                .find(|(_, d)| !**d)
                .map(|(v, _)| v.clone()),
        };
        let active = value
            .as_ref()
            .and_then(|value| values.iter().position(|v| v == value));

        // O destacado (a parada do Tab): a aba focada; com o foco fora da
        // lista, a ativa.
        let highlighted = match items.focused_index(window) {
            Some(focused) => {
                let value = values[focused].clone();
                state.update(cx, |state, _| state.highlighted = Some(value));
                Some(focused)
            }
            None => active,
        };
        let tab_stop = items.tab_stop(highlighted.unwrap_or(0));

        // O indicador vai ao retângulo da aba ativa medido no quadro anterior.
        let rects = state.read(cx).rects.clone();
        let target = active.and_then(|active| rects.borrow().get(active).copied());
        // `motion-reduce:transition-none`: com movimento reduzido, salta.
        let reduce_motion = cx.reduce_motion();
        let indicator = state.update(cx, |state, _| {
            match (target, state.indicator.as_mut()) {
                (Some(rect), Some(_)) if reduce_motion => {
                    state.indicator = Some(Indicator::at(rect))
                }
                (Some(rect), Some(indicator)) => {
                    indicator.set(rect, now);
                    // `transition-[width,translate]`: a altura não anima.
                    indicator.height =
                        Transition::at(f32::from(rect.size.height), SLIDE, Duration::ZERO, ease);
                }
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

        // `--radius` da lista: `rounded-lg` na lista, `rounded-md` nas abas.
        let list_radius = list.radius.unwrap_or(radius::LG);
        let tab_radius = list_radius - (radius::LG - radius::MD);
        let list_size = list.size;
        let underline = variant == TabsVariant::Underline;
        let muted = theme.muted_foreground;
        let transparent = hsla(0., 0., 0., 0.);
        let hovered = state.read(cx).hovered.clone();
        let on_change = self.on_value_change.clone();

        let mut tab_elements: Vec<AnyElement> = Vec::with_capacity(count);
        for (i, tab) in list.tabs.into_iter().enumerate() {
            let tab_disabled = tab.disabled;
            let is_active = active == Some(i);
            let is_hovered =
                !tab_disabled && hovered.borrow().get(&tab.value).copied().unwrap_or(false);
            // `text-muted-foreground/72` (`underline`: `text-muted-foreground`),
            // `hover:text-muted-foreground` e `data-active:text-foreground`.
            let target_text = if is_active {
                theme.foreground
            } else if is_hovered || underline {
                muted
            } else {
                with_alpha(muted, 0.72)
            };
            // `*:data-[slot=tabs-tab]:hover:bg-accent` da lista `underline`.
            let target_bg = if underline && is_hovered {
                theme.accent
            } else {
                with_alpha(theme.accent, 0.)
            };
            let colors = state.update(cx, |state, _| {
                let colors = state.colors.entry(tab.value.clone()).or_insert(TabColors {
                    text: ColorTransition::at(target_text, now),
                    bg: ColorTransition::at(target_bg, now),
                });
                colors.text.set(target_text, now);
                colors.bg.set(target_bg, now);
                if colors.text.running(now) || colors.bg.running(now) {
                    window.request_animation_frame();
                }
                (colors.text.value(now), colors.bg.value(now))
            });
            let (color, bg) = colors;
            let handle = handles[i].clone();
            // `focus-visible:ring-2 focus-visible:ring-ring` com
            // `transition-[box-shadow]`.
            let focus_visible =
                !tab_disabled && handle.is_focused(window) && window.last_input_was_keyboard();
            let ring = crate::field::focus_progress(
                (
                    id.clone(),
                    SharedString::from(format!("ring-{}", tab.value)),
                ),
                focus_visible,
                window,
                cx,
            );
            let tab_state = TabState {
                active: is_active,
                hovered: is_hovered,
                disabled: tab_disabled,
            };
            let name = tab.accessible_name();
            let parts = tab_parts(tab.parts, tab_state, color);
            let (height, padding) = tab.size.unwrap_or(list_size).metrics();
            let value = tab.value.clone();
            let state_for_click = state.clone();
            let on_change = on_change.clone();
            let hovered = hovered.clone();
            let hover_value = tab.value.clone();
            let element = crate::kit::base::Button::new((id.clone(), tab.value.clone()))
                .track_focus(&handle)
                .tab_stop(tab_stop == Some(i))
                .disabled(tab_disabled)
                .role(Role::Tab)
                .aria_selected(is_active)
                .when_some(name, |this, label| this.accessibility_label(label))
                .relative()
                .flex()
                .flex_shrink_0()
                .flex_grow(1.)
                .items_center()
                .justify_center()
                .when(vertical, |this| this.w_full().justify_start())
                .gap(px(ITEM_GAP))
                .h(px(height))
                .px(px(padding))
                .rounded(px(tab_radius.min(height / 2.)))
                .border_1()
                .border_color(transparent)
                .whitespace_nowrap()
                .text_size(px(14.))
                .line_height(px(20.))
                .font_weight(FontWeight::MEDIUM)
                .text_color(color)
                .bg(bg)
                .when(ring > 0., |this| this.shadow(ring_2_at(theme.ring, ring)))
                .when(tab_disabled, |this| this.opacity(DISABLED_OPACITY))
                .when(!tab_disabled, |this| this.cursor_pointer())
                .on_hover(move |hover, window, _| {
                    hovered.borrow_mut().insert(hover_value.clone(), *hover);
                    window.refresh();
                })
                .when(!tab_disabled && !is_active, |this| {
                    this.on_click(move |_, window, cx| {
                        state_for_click.update(cx, |state, cx| {
                            state.highlighted = Some(value.clone());
                            if !controlled {
                                state.value = Some(value.clone());
                            }
                            cx.notify();
                        });
                        if let Some(on_change) = &on_change {
                            on_change(value.clone(), window, cx);
                        }
                    })
                })
                .children(parts)
                .refine_style(&tab.style)
                .into_any_element();
            tab_elements.push(match tab.tooltip {
                Some(text) => crate::tooltip::Tooltip::new(
                    (
                        id.clone(),
                        SharedString::from(format!("tooltip-{}", tab.value)),
                    ),
                    element,
                )
                .content(text)
                .into_any_element(),
                None => element,
            });
        }

        // `Tabs.Indicator`.
        let indicator_element =
            div()
                .absolute()
                .when_some(indicator, |this, (left, top, width, height)| {
                    match (variant, vertical) {
                        // `-z-1` com a superfície do Segmented Control.
                        (TabsVariant::Default, _) => indicator_surface(
                            this.left(px(left)).top(px(top)).w(px(width)).h(px(height)),
                            &theme,
                            tab_radius.min(height.min(width) / 2.),
                        ),
                        // `z-10 bg-primary h-0.5 translate-y-px`, do fundo da lista.
                        (TabsVariant::Underline, false) => this
                            .bottom(px(-1.))
                            .left(px(left))
                            .w(px(width))
                            .h(px(2.))
                            .bg(theme.primary),
                        // `w-0.5 -translate-x-px`, da borda esquerda da lista.
                        (TabsVariant::Underline, true) => this
                            .left(px(-1.))
                            .top(px(top))
                            .w(px(2.))
                            .h(px(height))
                            .bg(theme.primary),
                    }
                });

        let mut children: Vec<AnyElement> = Vec::with_capacity(count + 2);
        // Marca fixa no canto da caixa de padding: a origem das medidas.
        children.push(div().absolute().top_0().left_0().into_any_element());
        let first_tab = if underline { 1 } else { 2 };
        if !underline {
            children.push(indicator_element.into_any_element());
            children.extend(tab_elements);
        } else {
            children.extend(tab_elements);
            children.push(indicator_element.into_any_element());
        }

        let rects_for_measure = rects.clone();
        let list_height = list_size.metrics().0 + 4.;
        let list_element = div()
            .relative()
            .flex()
            .when(vertical, |this| this.flex_col())
            .w_auto()
            .items_center()
            .justify_center()
            .when(!vertical, |this| this.gap_x(px(2.)))
            .text_color(if underline {
                muted
            } else {
                with_alpha(muted, 0.72)
            })
            .map(|this| match (variant, vertical) {
                (TabsVariant::Default, _) => this
                    .p(px(2.))
                    .rounded(px(list_radius.min(list_height / 2.)))
                    .bg(theme.muted),
                (TabsVariant::Underline, false) => this.py(px(4.)),
                (TabsVariant::Underline, true) => this.px(px(4.)),
            })
            .on_children_prepainted(move |bounds, window, _| {
                let Some(origin) = bounds.first().map(|b| b.origin) else {
                    return;
                };
                let next: Vec<Bounds<Pixels>> = bounds
                    .get(first_tab..first_tab + count)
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
            .id((id.clone(), "list"))
            .role(Role::TabList)
            .aria_orientation(if vertical {
                crate::kit::Orientation::Vertical
            } else {
                crate::kit::Orientation::Horizontal
            })
            .when_some(list.accessibility_label, |this, label| {
                this.aria_label(label)
            });
        let list_element = composite::keyboard(
            list_element,
            items,
            self.orientation,
            true,
            true,
            |_, _, _| {},
        )
        .children(children)
        .refine_style(&list.style)
        .into_any_element();
        let list_element = match list.wrap {
            Some(wrap) => wrap(list_element),
            None => list_element,
        };

        // Só o painel ativo é montado; ele entra na ordem do Tab.
        let panel = value.as_ref().and_then(|value| {
            let index = self.panels.iter().position(|p| &p.value == value)?;
            self.panels.into_iter().nth(index)
        });
        let panel = panel.map(|panel| {
            let handle = state.update(cx, |state, cx| {
                state
                    .panel_handles
                    .entry(panel.value.clone())
                    .or_insert_with(|| cx.focus_handle().tab_stop(true))
                    .clone()
            });
            div()
                .id((
                    id.clone(),
                    SharedString::from(format!("panel-{}", panel.value)),
                ))
                .track_focus(&handle)
                .role(Role::TabPanel)
                .flex_1()
                .children(panel.children)
                .refine_style(&panel.style)
        });

        div()
            .id(id)
            .flex()
            .when(vertical, |this| this.flex_row())
            .when(!vertical, |this| this.flex_col())
            .gap(px(8.))
            .child(list_element)
            .children(panel)
            .refine_style(&self.style)
    }
}
