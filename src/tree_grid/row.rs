//! O desenho de uma linha da árvore.

use std::f32::consts::FRAC_PI_2;
use std::rc::Rc;
use std::time::Instant;

use super::model::Line;
use super::{
    ACTION, GAP, OpenHandler, RowMenu, SLOT, Sides, TreeColumn, TreeGridState, TreeLabels,
};
use crate::badge::{Badge, BadgeSize, BadgeVariant};
use crate::button::{Button, ButtonSize, ButtonVariant, scale_alpha};
use crate::checkbox::{CheckState, CheckboxMark};
use crate::icon::{Icon, IconName};
use crate::kit::{
    AccessibleAction, AnyElement, App, Context, ElementId, Entity, FontWeight, Hsla,
    InteractiveElement as _, IntoElement, MouseButton, ParentElement as _, Role, SharedString,
    StatefulInteractiveElement as _, Styled as _, Transformation, Window, div,
    prelude::FluentBuilder as _, px, radians,
};
use crate::style::{focused_row, tabular_nums};
use crate::table::{TEXT_SIZE, accent_tint, band_tint, chosen_tint, row_tint};
use crate::theme::{ActiveTheme, Theme, radius};

/// `opacity-80`, a do ícone de um [`Button`].
const BUTTON_ICON: f32 = 0.8;

/// O que cada linha precisa para se desenhar.
#[derive(Clone)]
pub(super) struct Painter {
    pub id: ElementId,
    pub state: Entity<TreeGridState>,
    pub columns: Rc<Vec<TreeColumn>>,
    pub menu: RowMenu,
    pub labels: TreeLabels,
    pub surface: Hsla,
    pub on_open: Option<OpenHandler>,
    pub height: f32,
    pub sides: Sides,
    pub bands: bool,
    pub info: bool,
}

impl Painter {
    /// O fundo parado e com o ponteiro. `None`: o da área.
    fn tints(
        &self,
        theme: &Theme,
        branch: bool,
        picked: bool,
        held: bool,
    ) -> (Option<Hsla>, Option<Hsla>) {
        let base = self.surface;
        let band = self.bands && branch;
        if picked && self.info {
            let tint = Some(chosen_tint(theme, base, branch));
            // Na folha o ponteiro aparece; a faixa escolhida fica como está.
            let hover = match branch {
                true => tint,
                false => Some(accent_tint(theme, chosen_tint(theme, base, false))),
            };
            return (if held { hover } else { tint }, hover);
        }
        if self.bands {
            let hover = match band {
                true => band_tint(theme, base, true),
                false => accent_tint(theme, base),
            };
            let still = band.then(|| band_tint(theme, base, false));
            let picked = row_tint(theme, base, false, picked).filter(|_| !band);
            return (held.then_some(hover).or(still).or(picked), Some(hover));
        }
        (
            row_tint(theme, base, held, picked),
            row_tint(theme, base, true, picked),
        )
    }

    /// Uma ação de uma linha, achada pela chave: as linhas podem ter mudado desde que
    /// ela foi desenhada.
    fn act<E: 'static>(
        &self,
        key: &SharedString,
        act: impl Fn(&mut TreeGridState, u32, &E, &mut Window, &mut Context<TreeGridState>) + 'static,
    ) -> impl Fn(&E, &mut Window, &mut App) + 'static {
        let (state, key) = (self.state.clone(), key.clone());
        move |event, window, cx| {
            state.update(cx, |state, cx| {
                let node = state.model.node(&key);
                // Uma linha que ainda se vê, mas que já não está na lista, não age.
                if let Some(node) = node.filter(|node| state.model.line(*node).is_some()) {
                    act(state, node, event, window, cx);
                }
            });
        }
    }

    /// `leaving`: a linha é de um ramo que fecha. Ela só se vê: sem gestos, sem foco e
    /// fora do leitor de tela.
    pub fn row(
        &self,
        line: Line,
        leaving: bool,
        now: Instant,
        window: &Window,
        cx: &App,
    ) -> AnyElement {
        let theme = *cx.theme();
        let own = self.state.read(cx);
        let node = own.model.at(line.node);
        let row = &node.row;
        let level = node.level + u32::from(line.notice);
        let indent = px(self.sides.left + SLOT * (level - 1) as f32);
        let shape = div()
            .flex()
            .items_center()
            .w_full()
            .h(px(self.height))
            .pl(indent)
            .pr(px(self.sides.right))
            .when(!self.bands, |this| this.rounded(px(radius::MD)))
            .text_size(px(TEXT_SIZE))
            .line_height(px(20.));
        if line.notice {
            // Numa escolha só, o ramo não tem o lugar da caixa.
            let slots = if own.single { 0. } else { SLOT };
            return shape
                .pl(indent + px(slots + 4.)) // gpui: onde começam os ícones do ramo
                .text_color(theme.muted_foreground)
                .child(self.labels.empty.clone())
                .into_any_element();
        }
        let part = |name: &str| (self.id.clone(), format!("{name}-{}", row.key));
        let check = own.model.check(line.node);
        let picked = own.model.is_picked(line.node);
        let single = own.single;
        // Numa escolha só, o ramo não tem marca.
        let has_box = node.leaves > 0 && !(single && row.branch);
        let picked = picked && has_box;
        let open = own.model.open[line.node as usize];

        let arrow = row.branch.then(|| {
            // `rotate-90`, no tempo do ramo.
            let turn = own.turned(line.node, now) * FRAC_PI_2;
            let icon = Icon::new(IconName::ChevronRight)
                .size(16.)
                .color(theme.muted_foreground)
                .with_transformation(Transformation::rotate(radians(turn)));
            let slot = div()
                .flex()
                .items_center()
                .justify_center()
                .size_full()
                .child(icon);
            if leaving {
                return slot.into_any_element();
            }
            let toggle = self.act(&row.key, |state, node, _, window, cx| {
                state.toggle_open(node, window, cx)
            });
            slot.id(part("arrow"))
                .on_click(move |event, window, cx| {
                    cx.stop_propagation();
                    toggle(event, window, cx);
                })
                .into_any_element()
        });
        let mark = has_box.then(|| {
            let slot = div()
                .flex()
                .items_center()
                .justify_center()
                .size_full()
                .child(match single {
                    true => crate::radio_group::mark(picked, &theme).into_any_element(),
                    false => CheckboxMark::new(check, self.surface)
                        .element()
                        .into_any_element(),
                });
            if leaving {
                return slot.into_any_element();
            }
            let pick = self.act(
                &row.key,
                |state, node, event: &crate::kit::ClickEvent, window, cx| {
                    if event.modifiers().shift && !state.single {
                        state.extend(node, window, cx);
                    } else {
                        state.go(node, cx);
                        state.check(node, window, cx);
                    }
                },
            );
            slot.id(part("check"))
                .on_click(move |event, window, cx| {
                    cx.stop_propagation();
                    pick(event, window, cx);
                })
                .into_any_element()
        });
        let weight = match row.branch {
            true => FontWeight::MEDIUM,
            false => FontWeight::NORMAL,
        };
        let name = div()
            .flex()
            .flex_1()
            .min_w_0()
            .items_center()
            .gap(px(GAP))
            .pl(px(4.)) // gpui: a folga entre a caixa e o ícone
            .children(row.icon.map(|icon| {
                div()
                    .flex_none()
                    .child(Icon::new(icon).size(16.).color(theme.muted_foreground))
            }))
            .child(
                div()
                    .min_w_0()
                    .truncate()
                    .font_weight(weight)
                    .child(row.name.clone()),
            )
            .children(row.badge.clone().map(|badge| {
                div().flex_none().child(
                    Badge::new(part("badge"))
                        .variant(BadgeVariant::Secondary)
                        .size(BadgeSize::Sm)
                        .label(badge),
                )
            }))
            .children(row.detail.clone().map(|detail| {
                div()
                    .flex_shrink(1.)
                    .min_w_0()
                    .truncate()
                    .text_color(theme.muted_foreground)
                    .child(detail)
            }));
        let name = match leaving {
            true => name.into_any_element(),
            false => name
                .id(part("name"))
                .role(Role::GridCell)
                .aria_label(row.name.clone())
                .aria_column_index(0)
                .into_any_element(),
        };
        let cells = self.columns.iter().enumerate().skip(1).map(|(at, column)| {
            let text = row.cells.get(at - 1).cloned().unwrap_or_default();
            let cell = div()
                .flex_none()
                .w(px(column.width))
                .pl(px(GAP))
                .truncate()
                .text_color(theme.muted_foreground)
                .when(column.right, |this| {
                    this.text_right().font_features(tabular_nums())
                })
                .child(text.clone());
            match leaving {
                true => cell.into_any_element(),
                false => cell
                    .id(part(&format!("cell-{at}")))
                    .role(Role::GridCell)
                    .aria_label(text)
                    .aria_column_index(at)
                    .into_any_element(),
            }
        });
        let action = own.model.has_menu.then(|| {
            div()
                .flex()
                .flex_none()
                .justify_end()
                .w(px(ACTION))
                .children(row.menu.as_ref().map(|_| {
                    if leaving {
                        // Só o desenho: um botão seria ouvido, sem ter o que fazer.
                        let size = ButtonSize::IconXs.metrics();
                        return div()
                            .flex()
                            .items_center()
                            .justify_center()
                            .size(px(size.height))
                            .child(
                                Icon::new(IconName::Ellipsis)
                                    .size(size.icon_size)
                                    .color(scale_alpha(theme.foreground, BUTTON_ICON)),
                            )
                            .into_any_element();
                    }
                    let button = Button::new(part("actions"))
                        .variant(ButtonVariant::Ghost)
                        .size(ButtonSize::IconXs)
                        .icon(IconName::Ellipsis)
                        // O Tab é da lista; pelo teclado, a tecla Menu.
                        .mouse_only()
                        .accessibility_label((self.labels.actions)(&row.name));
                    let (menu, key) = (self.menu.clone(), row.key.clone());
                    let go = self.act(&row.key, |state, node, _, _, cx| state.go(node, cx));
                    button
                        .on_click(move |event, window, cx| {
                            cx.stop_propagation();
                            go(event, window, cx);
                            menu.open(key.clone(), event.position(), window, cx);
                        })
                        .into_any_element()
                }))
        });
        let (still, hover) = {
            let held =
                self.menu.opener.is_open(cx) && self.menu.row.borrow().as_ref() == Some(&row.key);
            self.tints(&theme, row.branch, picked, held)
        };
        let slot = |content| super::slot(content);
        let shape = shape
            .when_some(still, |this, color| this.bg(color))
            // Numa escolha só, a marca da folha fica no lugar da seta do ramo.
            .map(|this| match single {
                true => this.child(slot(arrow.or(mark))),
                false => this.child(slot(arrow)).child(slot(mark)),
            })
            .child(name)
            .children(cells)
            .children(action);
        if leaving {
            return shape.into_any_element();
        }

        let active = own.active_node() == Some(line.node);
        let focused = active && own.focus.is_focused(window);
        // O nome inteiro da linha: é o que se ouve ao chegar nela.
        let spoken = || {
            let mut spoken = vec![row.name.to_string()];
            spoken.extend(row.badge.iter().chain(&row.detail).map(|t| t.to_string()));
            for (column, cell) in self.columns.iter().skip(1).zip(&row.cells) {
                if !cell.is_empty() {
                    spoken.push(format!("{} {cell}", column.title));
                }
            }
            spoken.join(", ")
        };
        let press = self.act(&row.key, |state, _, _, window, cx| {
            window.focus(&state.focus.clone(), cx)
        });
        let branch = row.branch;
        let click = self.act(
            &row.key,
            move |state, node, event: &crate::kit::ClickEvent, window, cx| {
                if event.modifiers().shift && !state.single {
                    return state.extend(node, window, cx);
                }
                state.go(node, cx);
                match branch {
                    true => state.toggle_open(node, window, cx),
                    false => state.check(node, window, cx),
                }
            },
        );
        let speak = self.act(&row.key, |state, node, _: &(), window, cx| {
            state.go(node, cx);
            state.check(node, window, cx);
        });
        let context = row.menu.as_ref().map(|_| {
            let (menu, key) = (self.menu.clone(), row.key.clone());
            let go = self.act(&row.key, |state, node, _, window, cx| {
                window.focus(&state.focus.clone(), cx);
                state.go(node, cx);
            });
            move |event: &crate::kit::MouseDownEvent, window: &mut Window, cx: &mut App| {
                window.prevent_default();
                go(event, window, cx);
                menu.open(key.clone(), event.position, window, cx);
            }
        });
        let on_open = self.on_open.clone().filter(|_| !branch);
        let key = row.key.clone();
        let probe = crate::probe::key(&self.id, &format!("row-{}", row.key));
        let value = match check {
            CheckState::Unchecked => 0.,
            CheckState::Indeterminate => 1.,
            CheckState::Checked => 2.,
        };
        shape
            .relative()
            .children(crate::probe::here_interactive(
                move || probe,
                "tree-row",
                crate::probe::square(),
                Some(if has_box { value } else { 0. }),
            ))
            .id(part("row"))
            .role(Role::Row)
            .when(window.is_a11y_active(), |this| this.aria_label(spoken()))
            .aria_level(node.level as usize)
            .aria_row_index(own.model.line(line.node).unwrap_or_default())
            .aria_position_in_set(node.position as usize)
            .aria_size_of_set(node.siblings as usize)
            .when(branch, |this| this.aria_expanded(open))
            .when(has_box && single, |this| this.aria_selected(picked))
            .when(has_box && !single, |this| {
                this.aria_selected(picked).aria_toggled(match check {
                    CheckState::Unchecked => crate::kit::accesskit::Toggled::False,
                    CheckState::Checked => crate::kit::accesskit::Toggled::True,
                    CheckState::Indeterminate => crate::kit::accesskit::Toggled::Mixed,
                })
            })
            // O foco é da lista; quem o leitor de tela segue é esta linha.
            .when(focused, |this| this.aria_active_descendant())
            .when_some(hover, |this, color| this.hover(move |row| row.bg(color)))
            .when(focused && window.last_input_was_keyboard(), |this| {
                focused_row(this, &theme)
            })
            .on_mouse_down(MouseButton::Left, move |event, window, cx| {
                window.prevent_default();
                press(event, window, cx);
            })
            .when_some(context, |this, open| {
                this.on_mouse_down(MouseButton::Right, open)
            })
            .on_click(move |event, window, cx| {
                click(event, window, cx);
                if let Some(on_open) = on_open.as_ref().filter(|_| event.click_count() == 2) {
                    on_open(&key, window, cx);
                }
            })
            .on_a11y_action(AccessibleAction::Click, move |_, window, cx| {
                speak(&(), window, cx)
            })
            .into_any_element()
    }
}
