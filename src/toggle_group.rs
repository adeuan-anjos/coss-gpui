//! Toggle Group — `apps/ui/registry/default/ui/toggle-group.tsx` do coss ui.
//!
//! Vários [`Toggle`] com um estado só (`value`, uma lista de valores). Como o
//! `ToggleGroup` do Base UI: com `multiple` desligado (o padrão), pressionar
//! um item solta os outros, e pressionar o já pressionado deixa o grupo
//! vazio. O teclado segue o `CompositeRoot`: um item só na ordem do Tab, setas
//! da orientação movem o foco (dando a volta), Home e End vão às pontas, e
//! Enter ou Espaço pressionam.
//!
//! Variante `default`: itens separados por 2 px (`gap-0.5`). `outline`: itens
//! colados, sem os cantos e as bordas dos lados encostados, com separadores
//! opcionais ([`ToggleGroup::separator`]).
//!
//! ```ignore
//! ToggleGroup::new("format")
//!     .default_value(["bold"])
//!     .item(ToggleGroupItem::new("bold").icon(IconName::Bold).accessibility_label("Toggle bold"))
//!     .item(ToggleGroupItem::new("italic").icon(IconName::Italic))
//!     .on_change(|value, _, _| println!("{value:?}"));
//! ```

use std::rc::Rc;

use crate::composite::{self, Items};
use crate::group::Segment;
use crate::hover_group::SiblingHover;
use crate::icon::IconName;
use crate::kit::{
    AnyElement, App, ElementId, FocusHandle, InteractiveElement as _, IntoElement, ParentElement,
    RenderOnce, SharedString, Styled, Window, div, prelude::FluentBuilder as _, px,
};
use crate::separator::{Orientation, Separator as SeparatorLine};
use crate::theme::{ActiveTheme, with_alpha};
use crate::toggle::{Toggle, ToggleSize, ToggleVariant};
use crate::tooltip::Tooltip;

type ChangeHandler = Rc<dyn Fn(&[SharedString], &mut Window, &mut App)>;

enum Part {
    Icon(IconName),
    Label(SharedString),
    Element(crate::kit::AnyElement),
}

/// Um botão do grupo (`ToggleGroupItem`), identificado pelo valor.
pub struct ToggleGroupItem {
    value: SharedString,
    parts: Vec<Part>,
    disabled: bool,
    accessibility_label: Option<SharedString>,
    tooltip: Option<SharedString>,
    tooltip_offset: f32,
}

impl ToggleGroupItem {
    pub fn new(value: impl Into<SharedString>) -> Self {
        Self {
            value: value.into(),
            parts: Vec::new(),
            disabled: false,
            accessibility_label: None,
            tooltip: None,
            tooltip_offset: 4.,
        }
    }

    pub fn icon(mut self, icon: IconName) -> Self {
        self.parts.push(Part::Icon(icon));
        self
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.parts.push(Part::Label(label.into()));
        self
    }

    /// Outro elemento no item (um logo). Dê o nome com
    /// [`Self::accessibility_label`].
    pub fn child(mut self, element: impl IntoElement) -> Self {
        self.parts.push(Part::Element(element.into_any_element()));
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Nome lido por leitores de tela (o `aria-label` dos itens só com ícone).
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    /// Dica ao passar o mouse, com o [`Tooltip`] do coss-gpui.
    pub fn tooltip(mut self, text: impl Into<SharedString>) -> Self {
        self.tooltip = Some(text.into());
        self
    }

    /// `sideOffset` do `TooltipPopup` do item (padrão 4 px).
    pub fn tooltip_side_offset(mut self, offset: f32) -> Self {
        self.tooltip_offset = offset;
        self
    }
}

enum Entry {
    Item(ToggleGroupItem),
    Separator,
}

#[derive(IntoElement)]
pub struct ToggleGroup {
    id: ElementId,
    variant: ToggleVariant,
    size: ToggleSize,
    orientation: Orientation,
    multiple: bool,
    disabled: bool,
    loop_focus: bool,
    value: Option<Vec<SharedString>>,
    default_value: Vec<SharedString>,
    entries: Vec<Entry>,
    on_change: Option<ChangeHandler>,
}

/// Estado entre quadros: o foco de cada item, o destacado e o valor próprio.
struct GroupState {
    handles: Vec<FocusHandle>,
    highlighted: usize,
    value: Vec<SharedString>,
}

impl ToggleGroup {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            variant: ToggleVariant::Default,
            size: ToggleSize::Default,
            orientation: Orientation::Horizontal,
            multiple: false,
            disabled: false,
            loop_focus: true,
            value: None,
            default_value: Vec::new(),
            entries: Vec::new(),
            on_change: None,
        }
    }

    pub fn variant(mut self, variant: ToggleVariant) -> Self {
        self.variant = variant;
        self
    }

    pub fn size(mut self, size: ToggleSize) -> Self {
        self.size = size;
        self
    }

    pub fn orientation(mut self, orientation: Orientation) -> Self {
        self.orientation = orientation;
        self
    }

    pub fn vertical(self) -> Self {
        self.orientation(Orientation::Vertical)
    }

    /// Vários itens pressionados ao mesmo tempo.
    pub fn multiple(mut self, multiple: bool) -> Self {
        self.multiple = multiple;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// `loopFocus`: as setas dão a volta nas pontas (ligado por padrão).
    pub fn loop_focus(mut self, looping: bool) -> Self {
        self.loop_focus = looping;
        self
    }

    /// Valor controlado pela aplicação.
    pub fn value<I, S>(mut self, value: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<SharedString>,
    {
        self.value = Some(value.into_iter().map(Into::into).collect());
        self
    }

    /// Valor inicial quando o grupo guarda o próprio estado.
    pub fn default_value<I, S>(mut self, value: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<SharedString>,
    {
        self.default_value = value.into_iter().map(Into::into).collect();
        self
    }

    pub fn item(mut self, item: ToggleGroupItem) -> Self {
        self.entries.push(Entry::Item(item));
        self
    }

    /// `ToggleGroupSeparator`: linha entre itens (na variante `outline`).
    pub fn separator(mut self) -> Self {
        self.entries.push(Entry::Separator);
        self
    }

    /// Recebe o valor novo (`onValueChange`).
    pub fn on_change(
        mut self,
        handler: impl Fn(&[SharedString], &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }
}

/// O valor depois de `item` mudar para `pressed` (a regra do Base UI).
pub(crate) fn next_value(
    current: &[SharedString],
    item: &SharedString,
    pressed: bool,
    multiple: bool,
) -> Vec<SharedString> {
    if multiple {
        let mut next = current.to_vec();
        if pressed {
            if !next.contains(item) {
                next.push(item.clone());
            }
        } else {
            next.retain(|value| value != item);
        }
        next
    } else if pressed {
        vec![item.clone()]
    } else {
        Vec::new()
    }
}

impl RenderOnce for ToggleGroup {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let item_count = self
            .entries
            .iter()
            .filter(|entry| matches!(entry, Entry::Item(_)))
            .count();
        let default_value = self.default_value.clone();
        let state = window.use_keyed_state((self.id.clone(), "toggle-group"), cx, move |_, _| {
            GroupState {
                handles: Vec::new(),
                highlighted: 0,
                value: default_value,
            }
        });
        state.update(cx, |state, cx| {
            while state.handles.len() < item_count {
                state.handles.push(cx.focus_handle());
            }
        });
        let handles = state.read(cx).handles[..item_count].to_vec();
        let disabled_items: Vec<bool> = self
            .entries
            .iter()
            .filter_map(|entry| match entry {
                Entry::Item(item) => Some(self.disabled || item.disabled),
                Entry::Separator => None,
            })
            .collect();
        let items = Items {
            handles: handles.clone(),
            disabled: disabled_items,
        };
        // O item focado vira o destacado (o `onFocus` do `CompositeItem`).
        if let Some(focused) = items.focused_index(window) {
            state.update(cx, |state, _| state.highlighted = focused);
        }
        let tab_stop = items.tab_stop(state.read(cx).highlighted);
        let value = self
            .value
            .clone()
            .unwrap_or_else(|| state.read(cx).value.clone());
        let controlled = self.value.is_some();
        let outline = self.variant == ToggleVariant::Outline;
        let vertical = self.orientation == Orientation::Vertical;
        let entry_count = self.entries.len();
        // Hover do item vizinho de cada separador (`separator:has(+toggle:hover)`,
        // `toggle:hover+separator`), só no escuro.
        let targets: Vec<bool> = self
            .entries
            .iter()
            .map(|entry| match entry {
                Entry::Item(item) => !(self.disabled || item.disabled),
                Entry::Separator => false,
            })
            .collect();
        let hover = (theme.is_dark
            && self
                .entries
                .iter()
                .any(|entry| matches!(entry, Entry::Separator)))
        .then(|| SiblingHover::new((self.id.clone(), "hover"), window, cx));
        let hovered = hover.as_ref().and_then(SiblingHover::hovered);
        // Pressionado de cada entrada, para a cor dos separadores vizinhos.
        let pressed_at: Vec<Option<bool>> = self
            .entries
            .iter()
            .map(|entry| match entry {
                Entry::Item(item) => Some(value.contains(&item.value)),
                Entry::Separator => None,
            })
            .collect();

        let mut children: Vec<AnyElement> = Vec::with_capacity(entry_count);
        let mut item_index = 0;
        for (index, entry) in self.entries.into_iter().enumerate() {
            let segment = outline.then_some(Segment {
                orientation: self.orientation,
                has_previous: index > 0,
                has_next: index + 1 < entry_count,
            });
            match entry {
                Entry::Separator => {
                    // `bg-input` com o `before:` por cima: no escuro,
                    // `input/32`, `input/64` ao lado de um item com hover e
                    // `input` ao lado de um pressionado.
                    let neighbor_pressed = [index.wrapping_sub(1), index + 1]
                        .iter()
                        .any(|&n| pressed_at.get(n).copied().flatten() == Some(true));
                    let overlay = if neighbor_pressed {
                        theme.input
                    } else {
                        with_alpha(theme.input, 0.32)
                    };
                    let neighbor_hovered =
                        hovered.is_some_and(|h| h + 1 == index || h == index + 1);
                    let overlay = if !neighbor_pressed && neighbor_hovered {
                        with_alpha(theme.input, 0.64)
                    } else {
                        overlay
                    };
                    let before = div()
                        .absolute()
                        .inset_0()
                        .when(theme.is_dark, |this| this.bg(overlay));
                    // `<Separator className="pointer-events-none relative bg-input …">`,
                    // perpendicular ao grupo.
                    let separator = if vertical {
                        SeparatorLine::horizontal()
                    } else {
                        SeparatorLine::vertical()
                    };
                    children.push(
                        separator
                            .color(theme.input)
                            .relative()
                            .child(before)
                            .into_any_element(),
                    );
                }
                Entry::Item(item) => {
                    let i = item_index;
                    item_index += 1;
                    let pressed = value.contains(&item.value);
                    let mut toggle = Toggle::new(ElementId::NamedInteger(
                        format!("{:?}-item", self.id).into(),
                        i as u64,
                    ))
                    .variant(self.variant)
                    .size(self.size)
                    .pressed(pressed)
                    .disabled(self.disabled || item.disabled);
                    for part in item.parts {
                        toggle = match part {
                            Part::Icon(icon) => toggle.icon(icon),
                            Part::Label(label) => toggle.label(label),
                            Part::Element(element) => toggle.child(element),
                        };
                    }
                    if let Some(label) = item.accessibility_label {
                        toggle = toggle.accessibility_label(label);
                    }
                    toggle.segment = segment;
                    toggle.focus = Some(handles[i].clone());
                    toggle.tab_stop = tab_stop == Some(i);
                    let toggle = toggle.on_change({
                        let state = state.clone();
                        let value = value.clone();
                        let item_value = item.value.clone();
                        let on_change = self.on_change.clone();
                        let multiple = self.multiple;
                        move |pressed, window, cx| {
                            let next = next_value(&value, &item_value, pressed, multiple);
                            state.update(cx, |state, cx| {
                                state.highlighted = i;
                                if !controlled {
                                    state.value = next.clone();
                                }
                                cx.notify();
                            });
                            if let Some(on_change) = &on_change {
                                on_change(&next, window, cx);
                            }
                        }
                    });
                    let element: AnyElement = match item.tooltip {
                        Some(text) => Tooltip::new(
                            ElementId::NamedInteger(
                                format!("{:?}-tooltip", self.id).into(),
                                i as u64,
                            ),
                            toggle,
                        )
                        .content(text)
                        .side_offset(item.tooltip_offset)
                        .into_any_element(),
                        None => toggle.into_any_element(),
                    };
                    children.push(
                        div()
                            .flex()
                            .when(vertical, |this| this.flex_col())
                            .child(element)
                            .into_any_element(),
                    );
                }
            }
        }

        let root = match hover {
            Some(hover) => hover.attach(div(), self.id.clone(), targets),
            None => div().id(self.id.clone()),
        };
        let root = root
            .flex()
            .when(vertical, |this| this.flex_col())
            .when(!outline, |this| this.gap(px(2.)));
        composite::keyboard(
            root,
            items,
            self.orientation,
            self.loop_focus,
            true,
            |_, _, _| {},
        )
        .children(children)
    }
}

#[cfg(test)]
mod tests {
    use super::next_value;
    use crate::kit::SharedString;

    fn values(list: &[&str]) -> Vec<SharedString> {
        list.iter()
            .map(|v| SharedString::from(v.to_string()))
            .collect()
    }

    #[test]
    fn single_selection_replaces_and_clears() {
        let bold: SharedString = "bold".into();
        let italic: SharedString = "italic".into();
        assert_eq!(
            next_value(&values(&["bold"]), &italic, true, false),
            values(&["italic"])
        );
        assert_eq!(
            next_value(&values(&["bold"]), &bold, false, false),
            values(&[])
        );
    }

    #[test]
    fn multiple_selection_adds_and_removes() {
        let bold: SharedString = "bold".into();
        let italic: SharedString = "italic".into();
        assert_eq!(
            next_value(&values(&["bold"]), &italic, true, true),
            values(&["bold", "italic"])
        );
        assert_eq!(
            next_value(&values(&["bold", "italic"]), &bold, false, true),
            values(&["italic"])
        );
    }
}
