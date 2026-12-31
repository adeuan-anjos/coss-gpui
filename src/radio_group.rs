//! Radio Group — `apps/ui/registry/default/ui/radio-group.tsx` do coss ui, com
//! o teclado do padrão Radio Group do WAI-ARIA APG.
//!
//! | Parte | Classes do coss | Aqui |
//! |---|---|---|
//! | `RadioGroup` | `flex flex-col gap-3` | coluna, espaço 12; [`RadioGroup::columns`] põe em grade |
//! | `Radio` | `relative inline-flex size-4.5 shrink-0 items-center justify-center rounded-full border border-input bg-background not-dark:bg-clip-padding shadow-xs/5 outline-none sm:size-4 dark:not-data-checked:bg-input/32` | círculo de 16 px, em [`dot`] |
//! | | `before:pointer-events-none before:absolute before:inset-0 before:rounded-full not-data-disabled:not-data-checked:not-aria-invalid:before:shadow-[0_1px_--theme(--color-black/4%)] dark:not-data-disabled:not-data-checked:not-aria-invalid:before:shadow-[0_-1px_--theme(--color-white/6%)]` | o reflexo, só em repouso ([`crate::style::edge_highlight`]) |
//! | | `transition-shadow [[data-disabled],[data-checked],[aria-invalid]]:shadow-none` | a sombra some e volta em 150 ms |
//! | | `focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-offset-1 focus-visible:ring-offset-background` | [`crate::style::focus_ring`] |
//! | | `aria-invalid:border-destructive/36 focus-visible:aria-invalid:border-destructive/64 focus-visible:aria-invalid:ring-destructive/48 dark:aria-invalid:ring-destructive/24` | [`RadioGroup::invalid`] |
//! | | `data-disabled:cursor-not-allowed data-disabled:opacity-64` | [`Radio::disabled`] |
//! | `Indicator` | `absolute -inset-px flex size-4.5 items-center justify-center rounded-full before:size-2 before:rounded-full before:bg-primary-foreground data-unchecked:hidden data-checked:bg-primary sm:size-4 sm:before:size-1.5` | cobre o círculo, com o ponto de 6 px |
//!
//! O cartão ([`RadioGroup::cards`]) é o do `p-radio-group-4`: `flex items-start
//! gap-2 rounded-lg border p-3 hover:bg-accent/50
//! has-data-checked:border-primary/48 has-data-checked:bg-accent/50`, com o
//! texto em `flex-col gap-1` e a descrição `text-muted-foreground text-xs`.
//!
//! O `flex items-start gap-2` com `flex-col gap-1 text-muted-foreground
//! text-xs` do `p-radio-group-3` é o [`Radio::description`]. Sem efeito neste
//! arquivo: `bg-background`, que vem da [`crate::field`].
//!
//! **Extensão (não existe no coss ui): [`Radio::figure`].** Uma figura
//! qualquer em cima do cartão, com o círculo e o nome embaixo. O círculo
//! continua à vista, para a escolha não depender só da cor da borda (WCAG
//! 1.4.1).
//!
//! Teclado: o grupo é uma parada só do Tab, na opção escolhida (sem escolha,
//! na primeira). As setas andam, escolhem e dão a volta, também numa grade, na
//! ordem de leitura; o Espaço escolhe a focada.
//!
//! - Not ported: `readOnly`, `required` e o valor num formulário nativo.

use std::rc::Rc;

use crate::field::{DISABLED_OPACITY, focus_progress};
use crate::kit::base::A11yDisabledExt as _;
use crate::kit::{
    AnyElement, App, ClickEvent, Div, ElementId, FocusHandle, InteractiveElement as _, IntoElement,
    KeyBinding, ParentElement, RenderOnce, Role, SharedString, StatefulInteractiveElement as _,
    Styled, Window, div, prelude::FluentBuilder as _, px, transparent_black,
};
use crate::label::Label;
use crate::style::{edge_highlight, focus_ring, shadow_xs};
use crate::theme::{ActiveTheme, Theme, radius, with_alpha};

crate::kit::actions!(coss_radio_group, [RadioNext, RadioPrevious, RadioCheck]);

const CONTEXT: &str = "CossRadioGroup";

/// As setas são ações: dentro de uma área que rola, as dela viriam antes de um
/// ouvinte de tecla.
pub fn init(cx: &mut App) {
    let context = Some(CONTEXT);
    cx.bind_keys([
        KeyBinding::new("down", RadioNext, context),
        KeyBinding::new("right", RadioNext, context),
        KeyBinding::new("up", RadioPrevious, context),
        KeyBinding::new("left", RadioPrevious, context),
        KeyBinding::new("space", RadioCheck, context),
    ]);
}

/// `sm:size-4`.
const SIZE: f32 = 16.;
/// `sm:before:size-1.5`.
const DOT: f32 = 6.;

type ChangeHandler = Rc<dyn Fn(&SharedString, &mut Window, &mut App)>;
/// Foca e escolhe a opção deste lugar.
type Choose = Rc<dyn Fn(usize, &mut Window, &mut App)>;

/// Uma opção de um [`RadioGroup`]. O valor não se repete num grupo.
pub struct Radio {
    value: SharedString,
    label: Label,
    description: Option<SharedString>,
    /// Um texto apagado ao lado do nome, que não muda a altura.
    note: Option<SharedString>,
    figure: Option<AnyElement>,
    disabled: bool,
}

impl Radio {
    pub fn new(value: impl Into<SharedString>, label: Label) -> Self {
        Self {
            value: value.into(),
            label,
            description: None,
            note: None,
            figure: None,
            disabled: false,
        }
    }

    /// Um texto menor embaixo do nome.
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Extensão: um texto menor ao lado do nome, na mesma linha. O leitor de tela o
    /// ouve depois do nome.
    pub fn note(mut self, note: impl Into<SharedString>) -> Self {
        self.note = Some(note.into());
        self
    }

    /// Extensão: uma figura em cima do nome, num grupo de cartões. É só
    /// desenho: o nome é o que o leitor de tela ouve.
    pub fn figure(mut self, figure: impl IntoElement) -> Self {
        self.figure = Some(figure.into_any_element());
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

/// Escolha de uma opção entre várias, todas à vista.
///
/// ```ignore
/// RadioGroup::new("pieces")
///     .value(Some(pieces))
///     .cards(true)
///     .columns(3)
///     .accessibility_label("Pieces")
///     .radio(Radio::new("merida", Label::new("Merida")).figure(board))
///     .on_change(|value, _, cx| { /* … */ })
/// ```
#[derive(IntoElement)]
pub struct RadioGroup {
    id: ElementId,
    radios: Vec<Radio>,
    controlled: Option<Option<SharedString>>,
    default_value: Option<SharedString>,
    disabled: bool,
    invalid: bool,
    cards: bool,
    columns: u16,
    label: Option<SharedString>,
    on_change: Option<ChangeHandler>,
}

struct State {
    value: Option<SharedString>,
    /// O foco de cada opção, na ordem.
    handles: Vec<FocusHandle>,
}

impl RadioGroup {
    /// Guarda a própria escolha; com [`Self::value`], ela é do app.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            radios: Vec::new(),
            controlled: None,
            default_value: None,
            disabled: false,
            invalid: false,
            cards: false,
            columns: 1,
            label: None,
            on_change: None,
        }
    }

    pub fn radio(mut self, radio: Radio) -> Self {
        self.radios.push(radio);
        self
    }

    pub fn radios(mut self, radios: impl IntoIterator<Item = Radio>) -> Self {
        self.radios.extend(radios);
        self
    }

    /// `value` controlado (`None`: nada escolhido).
    pub fn value(mut self, value: Option<impl Into<SharedString>>) -> Self {
        self.controlled = Some(value.map(Into::into));
        self
    }

    /// `defaultValue`.
    pub fn default_value(mut self, value: impl Into<SharedString>) -> Self {
        self.default_value = Some(value.into());
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// `aria-invalid`.
    pub fn invalid(mut self, invalid: bool) -> Self {
        self.invalid = invalid;
        self
    }

    /// Cada opção num cartão, clicável inteiro ("Card Style").
    pub fn cards(mut self, cards: bool) -> Self {
        self.cards = cards;
        self
    }

    /// Em quantas colunas de mesma largura (padrão 1).
    pub fn columns(mut self, columns: u16) -> Self {
        self.columns = columns.max(1);
        self
    }

    /// `aria-label`: o nome do grupo.
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// `onValueChange`.
    pub fn on_change(
        mut self,
        handler: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }
}

/// O círculo em repouso, para a peça que tem o gesto dela (a folha da
/// [`crate::TreeGrid`] de uma escolha só).
pub(crate) fn mark(checked: bool, theme: &Theme) -> Div {
    dot(checked, false, false, if checked { 0. } else { 1. }, theme)
}

/// O círculo. `shadow`: quanto da sombra está à vista (`transition-shadow`).
fn dot(checked: bool, focused: bool, invalid: bool, shadow: f32, theme: &Theme) -> Div {
    let border = match (invalid, focused) {
        (false, _) => theme.input,
        (true, false) => with_alpha(theme.destructive, 0.36),
        (true, true) => with_alpha(theme.destructive, 0.64),
    };
    let ring = match invalid {
        false => *theme,
        true => Theme {
            ring: with_alpha(theme.destructive, if theme.is_dark { 0.24 } else { 0.48 }),
            ..*theme
        },
    };
    let mut shadows = Vec::new();
    if focused {
        shadows.extend(focus_ring(&ring));
    }
    if shadow > 0. {
        shadows.extend(shadow_xs(0.05 * shadow));
    }
    let round = px(SIZE / 2.);
    let circle = || {
        div()
            .absolute()
            .top_0()
            .left_0()
            .size(px(SIZE)) // sm:size-4
            .rounded(round) // rounded-full
    };
    // gpui: a borda de um elemento é pintada depois dos filhos dele; o
    // indicador (`-inset-px`, por cima da borda) é irmão, e não filho.
    div()
        .relative()
        .flex_shrink_0()
        .size(px(SIZE)) // sm:size-4
        .child(
            circle()
                .shadow(shadows)
                .border_1()
                .border_color(border)
                .bg(match checked {
                    true => theme.background,
                    false => crate::field::frame_background(theme),
                })
                .when(!checked && shadow == 1., |this| {
                    this.child(edge_highlight(theme, SIZE / 2., 0.04))
                }),
        )
        .when(checked, |this| {
            this.child(
                circle()
                    .flex()
                    .items_center()
                    .justify_center()
                    .bg(theme.primary)
                    .child(
                        div()
                            .size(px(DOT)) // sm:before:size-1.5
                            .rounded(px(DOT / 2.)) // gpui: rounded-full
                            .bg(theme.primary_foreground),
                    ),
            )
        })
}

impl RenderOnce for RadioGroup {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let id = self.id;
        let count = self.radios.len();
        let first = self.default_value;
        let state = window.use_keyed_state((id.clone(), "radio-group"), cx, move |_, _| State {
            value: first,
            handles: Vec::new(),
        });
        let handles = state.update(cx, |state, cx| {
            if let Some(value) = &self.controlled {
                state.value = value.clone();
            }
            while state.handles.len() < count {
                state.handles.push(cx.focus_handle());
            }
            state.handles[..count].to_vec()
        });
        let value = state.read(cx).value.clone();
        let on: Vec<bool> = self
            .radios
            .iter()
            .map(|radio| !self.disabled && !radio.disabled)
            .collect();
        let values: Rc<Vec<SharedString>> = Rc::new(
            self.radios
                .iter()
                .map(|radio| radio.value.clone())
                .collect(),
        );
        let checked = values.iter().position(|own| Some(own) == value.as_ref());
        // Uma parada só: a escolhida ou, se ela não pode ter o foco, a primeira.
        let stop = checked
            .filter(|ix| on[*ix])
            .or_else(|| on.iter().position(|on| *on));

        let choose: Choose = {
            let (state, handles, values) = (state.clone(), handles.clone(), values.clone());
            let (controlled, on_change) = (self.controlled.is_some(), self.on_change);
            Rc::new(move |ix, window, cx| {
                window.focus(&handles[ix], cx);
                let new = values[ix].clone();
                if state.read(cx).value.as_ref() == Some(&new) {
                    return;
                }
                if !controlled {
                    state.update(cx, |state, cx| {
                        state.value = Some(new.clone());
                        cx.notify();
                    });
                }
                if let Some(on_change) = &on_change {
                    on_change(&new, window, cx);
                }
            })
        };
        // A opção seguinte à focada, dando a volta e pulando as desabilitadas.
        let walk = |forward: bool| {
            let (handles, on, choose) = (handles.clone(), on.clone(), choose.clone());
            move |window: &mut Window, cx: &mut App| {
                let Some(at) = handles.iter().position(|own| own.is_focused(window)) else {
                    return;
                };
                let next = (1..=count)
                    .map(|by| if forward { at + by } else { at + count - by } % count)
                    .find(|ix| on[*ix]);
                if let Some(next) = next {
                    choose(next, window, cx);
                }
            }
        };
        let (next, previous) = (walk(true), walk(false));
        let check = {
            let (handles, choose) = (handles.clone(), choose.clone());
            move |window: &mut Window, cx: &mut App| {
                if let Some(at) = handles.iter().position(|own| own.is_focused(window)) {
                    choose(at, window, cx);
                }
            }
        };

        let keyboard = window.last_input_was_keyboard();
        let mut children = Vec::with_capacity(count);
        for (ix, radio) in self.radios.into_iter().enumerate() {
            let (enabled, checked) = (on[ix], checked == Some(ix));
            let focused = enabled && keyboard && handles[ix].is_focused(window);
            let key: ElementId = (id.clone(), format!("radio-{ix}")).into();
            let resting = enabled && !checked && !self.invalid;
            let shadow = focus_progress((key.clone(), "shadow"), resting, window, cx);
            let name = radio.label.text();
            let described = radio.description.is_some();
            let text = div()
                .flex()
                .flex_col()
                .min_w_0()
                .gap(px(4.)) // gap-1
                .map(|this| match radio.note.clone() {
                    // gpui: extensão; os tamanhos da descrição, na linha do nome.
                    Some(note) => this.child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(8.))
                            .child(radio.label)
                            .child(
                                div()
                                    .text_size(px(12.))
                                    .line_height(px(16.))
                                    .text_color(theme.muted_foreground)
                                    .child(note),
                            ),
                    ),
                    None => this.child(radio.label),
                })
                .children(radio.description.clone().map(|description| {
                    div()
                        .text_size(px(12.)) // text-xs
                        .line_height(px(16.))
                        .text_color(theme.muted_foreground)
                        // Dentro do `Label` do cartão, o peso é o dele.
                        .when(self.cards, |this| {
                            this.font_weight(crate::kit::FontWeight::MEDIUM)
                        })
                        .child(description)
                }));
            let line = div()
                .flex()
                .map(|this| match described || self.cards {
                    true => this.items_start(),
                    false => this.items_center(),
                })
                .gap(px(8.)) // gap-2
                .child(
                    dot(checked, focused, self.invalid, shadow, &theme)
                        .when(!enabled, |this| this.opacity(DISABLED_OPACITY)),
                )
                .child(text);
            let border = match checked {
                true => with_alpha(theme.primary, 0.48),
                false => theme.border,
            };
            let shade = theme.accent.opacity(0.5); // bg-accent/50
            let row = div()
                .id(key)
                .role(Role::RadioButton)
                .aria_toggled(checked.into())
                .aria_position_in_set(ix + 1)
                .aria_size_of_set(count)
                .when_some(name, |this, name| this.aria_label(name))
                .when_some(radio.description.or(radio.note), |this, text| {
                    this.aria_description(text)
                })
                // O GPUI não tem `aria-invalid`: o leitor de tela ouve a descrição.
                .when(self.invalid && !described, |this| {
                    this.aria_description("Invalid")
                })
                .when(self.cards, |this| {
                    this.min_w_0()
                        .rounded(px(radius::LG))
                        .border_1()
                        .border_color(border)
                        .bg(if checked { shade } else { transparent_black() })
                        .p(px(12.)) // p-3
                        .when(enabled && !checked, |this| {
                            this.hover(move |style| style.bg(shade))
                        })
                })
                .map(|this| match radio.figure {
                    Some(figure) => this
                        .flex()
                        .flex_col()
                        .gap(px(8.)) // extensão: o gap-2 do cartão, agora na vertical
                        .child(figure)
                        .child(line),
                    None => this.child(line),
                });
            children.push(if enabled {
                let choose = choose.clone();
                row.track_focus(&handles[ix].clone().tab_stop(stop == Some(ix)))
                    // Só o ponteiro: o Espaço é uma ação, e o Enter, que o GPUI
                    // também faz virar clique, não escolhe um rádio.
                    .on_click(move |event, window, cx| {
                        if !matches!(event, ClickEvent::Keyboard(_)) {
                            choose(ix, window, cx);
                        }
                    })
                    .into_any_element()
            } else {
                row.cursor_not_allowed()
                    .a11y_disabled(true)
                    .into_any_element()
            });
        }
        div()
            .id(id)
            .role(Role::RadioGroup)
            .when_some(self.label, |this, label| this.aria_label(label))
            .key_context(CONTEXT)
            .on_action(move |_: &RadioNext, window, cx| next(window, cx))
            .on_action(move |_: &RadioPrevious, window, cx| previous(window, cx))
            .on_action(move |_: &RadioCheck, window, cx| check(window, cx))
            .gap(px(12.)) // gap-3
            .map(|this| match self.columns {
                1 => this.flex().flex_col(),
                columns => this.w_full().grid().grid_cols(columns),
            })
            .children(children)
    }
}
