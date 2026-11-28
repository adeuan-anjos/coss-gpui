//! Input Group — `apps/ui/registry/default/ui/input-group.tsx` do coss ui.
//!
//! Um Input ou Textarea com complementos (ícones, textos, botões, badges,
//! teclas) dentro da mesma moldura. O original decide medidas com seletores
//! `has-[...]` sobre o DOM; aqui o grupo conhece o campo e os complementos e
//! aplica as mesmas regras:
//!
//! - complemento no início/fim: `ps`/`pe` de 11 px (9 px no tamanho `sm`);
//! - o texto do campo perde o padding daquele lado para 8 px (6 px no `sm`);
//! - complemento com botão avança 8 px sobre a borda (`-ms-2`/`-me-2`), com
//!   badge 6 px e com tecla 5,6 px, para alinhar opticamente;
//! - complementos acima/abaixo (`block-start`/`block-end`) viram linhas
//!   inteiras e o grupo passa a coluna.
//!
//! ```ignore
//! InputGroup::new("search")
//!     .input(Input::new(&query))
//!     .addon(InputGroupAddon::new().icon(IconName::Search));
//! ```

use crate::button::Button;
use crate::field::{FrameState, frame_with_radius};
use crate::icon::{Icon, IconName};
use crate::input::Input;
use crate::kbd::{INPUT_GROUP_RADIUS, Kbd};
use crate::kit::{
    AnyElement, App, ElementId, FocusHandle, Focusable as _, InteractiveElement, IntoElement,
    MouseButton, ParentElement, RenderOnce, Role, SharedString, StatefulInteractiveElement as _,
    Styled, Window, div, prelude::FluentBuilder as _, px,
};
use crate::spinner::Spinner;
use crate::textarea::Textarea;
use crate::theme::{ActiveTheme, with_alpha};

/// `not-has-[button]:**:[svg:not([class*='opacity-'])]:opacity-80`.
const ICON_OPACITY: f32 = 0.8;
/// `sm:...:size-4`: ícones do complemento.
const ICON_SIZE: f32 = 16.;

/// Posição de um complemento (`align` do original).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AddonAlign {
    /// Antes do texto, na mesma linha.
    #[default]
    InlineStart,
    /// Depois do texto, na mesma linha.
    InlineEnd,
    /// Linha inteira acima do campo.
    BlockStart,
    /// Linha inteira abaixo do campo.
    BlockEnd,
}

impl AddonAlign {
    fn is_block(self) -> bool {
        matches!(self, Self::BlockStart | Self::BlockEnd)
    }
}

/// O que o último item de um complemento é: define o ajuste óptico da margem.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ItemKind {
    Plain,
    Button,
    Badge,
    Kbd,
}

/// InputGroupText: texto auxiliar em `--muted-foreground` (`gap-2 truncate`).
#[derive(IntoElement)]
pub struct InputGroupText {
    icon: Option<IconName>,
    text: SharedString,
}

impl InputGroupText {
    pub fn new(text: impl Into<SharedString>) -> Self {
        Self {
            icon: None,
            text: text.into(),
        }
    }

    /// Ícone antes do texto (`size-4 -mx-0.5`).
    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }
}

impl RenderOnce for InputGroupText {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let color = cx.theme().muted_foreground;
        div()
            .flex()
            .items_center()
            .gap(px(8.))
            .min_w_0()
            .overflow_hidden()
            .whitespace_nowrap()
            .text_ellipsis()
            .text_color(color)
            .when_some(self.icon, |this, icon| {
                this.child(
                    div()
                        .mx(px(-2.))
                        .child(Icon::new(icon).size(ICON_SIZE).color(color)),
                )
            })
            .child(self.text)
    }
}

enum Item {
    Icon(IconName),
    Spinner,
    /// Botões, badges clicáveis, popovers: recebem o clique sem focar o campo.
    Interactive(AnyElement),
    /// Texto, label e outros elementos sem interação.
    Plain(AnyElement),
}

/// InputGroupAddon: um complemento do grupo.
pub struct InputGroupAddon {
    align: AddonAlign,
    items: Vec<Item>,
    last: ItemKind,
    has_button: bool,
    /// `ml-auto` no próximo item (empurra o resto para o fim da linha).
    push_next: bool,
    pushed: Vec<bool>,
    bordered: bool,
    background: Option<crate::kit::Hsla>,
    padding: Option<f32>,
    gap: Option<f32>,
}

impl Default for InputGroupAddon {
    fn default() -> Self {
        Self::new()
    }
}

impl InputGroupAddon {
    /// Complemento no início da linha (`align="inline-start"`).
    pub fn new() -> Self {
        Self {
            align: AddonAlign::InlineStart,
            items: Vec::new(),
            last: ItemKind::Plain,
            has_button: false,
            push_next: false,
            pushed: Vec::new(),
            bordered: false,
            background: None,
            padding: None,
            gap: None,
        }
    }

    pub fn align(mut self, align: AddonAlign) -> Self {
        self.align = align;
        self
    }

    pub fn inline_end() -> Self {
        Self::new().align(AddonAlign::InlineEnd)
    }

    pub fn block_start() -> Self {
        Self::new().align(AddonAlign::BlockStart)
    }

    pub fn block_end() -> Self {
        Self::new().align(AddonAlign::BlockEnd)
    }

    fn push(mut self, item: Item, kind: ItemKind) -> Self {
        self.items.push(item);
        self.pushed.push(std::mem::take(&mut self.push_next));
        self.last = kind;
        if kind == ItemKind::Button {
            self.has_button = true;
        }
        self
    }

    /// Ícone de 16 px na cor do texto, a 80% (sem botões no complemento).
    pub fn icon(self, icon: IconName) -> Self {
        self.push(Item::Icon(icon), ItemKind::Plain)
    }

    /// Spinner no tamanho dos ícones.
    pub fn spinner(self) -> Self {
        self.push(Item::Spinner, ItemKind::Plain)
    }

    /// Texto auxiliar ([`InputGroupText`]).
    pub fn text(self, text: InputGroupText) -> Self {
        self.push(Item::Plain(text.into_any_element()), ItemKind::Plain)
    }

    pub fn button(self, button: Button) -> Self {
        self.push(
            Item::Interactive(button.in_input_group().into_any_element()),
            ItemKind::Button,
        )
    }

    pub fn badge(self, badge: crate::badge::Badge) -> Self {
        // Só um badge clicável fica com o clique; os outros deixam o clique
        // focar o campo, como o `closest("button, a, ...")` do original.
        let item = if badge.is_interactive() {
            Item::Interactive(badge.into_any_element())
        } else {
            Item::Plain(badge.into_any_element())
        };
        self.push(item, ItemKind::Badge)
    }

    /// Tecla de atalho, com o raio de 5 px que o grupo dá a ela.
    pub fn kbd(self, mut kbd: Kbd) -> Self {
        kbd.radius = INPUT_GROUP_RADIUS;
        self.push(Item::Plain(kbd.into_any_element()), ItemKind::Kbd)
    }

    /// Elemento interativo qualquer (Popover, Menu, Tooltip com botão...).
    /// Conta como botão para as margens, como no original (`has-[>button]`).
    pub fn trigger(self, element: impl IntoElement) -> Self {
        self.push(
            Item::Interactive(element.into_any_element()),
            ItemKind::Button,
        )
    }

    /// Elemento sem interação (por exemplo, um [`crate::Label`]).
    pub fn child(self, element: impl IntoElement) -> Self {
        self.push(Item::Plain(element.into_any_element()), ItemKind::Plain)
    }

    /// O próximo item vai para o fim da linha (`ml-auto`).
    pub fn push_end(mut self) -> Self {
        self.push_next = true;
        self
    }

    /// Linha de borda entre o complemento e o campo (`border-b` em cima,
    /// `border-t` embaixo), com o padding do lado da borda.
    pub fn bordered(mut self) -> Self {
        self.bordered = true;
        self
    }

    /// Fundo próprio do complemento, como a barra `bg-muted/72` de um editor.
    pub fn background(mut self, color: crate::kit::Hsla) -> Self {
        self.background = Some(color);
        self
    }

    /// Padding igual nos quatro lados (`p-2!`).
    pub fn padding(mut self, padding: f32) -> Self {
        self.padding = Some(padding);
        self
    }

    /// Espaço entre os itens (padrão: `gap-2`).
    pub fn gap(mut self, gap: f32) -> Self {
        self.gap = Some(gap);
        self
    }
}

enum Control {
    Input(Input),
    Textarea(Textarea),
}

/// InputGroup do coss ui.
#[derive(IntoElement)]
pub struct InputGroup {
    id: ElementId,
    control: Option<Control>,
    addons: Vec<InputGroupAddon>,
    accessibility_label: Option<SharedString>,
    segment: Option<crate::group::Segment>,
    radius: Option<f32>,
    fit_content: bool,
}

impl InputGroup {
    /// Foco do campo, para o Group pintar o separador ao lado quando ele está
    /// focado (`[data-slot=input-group]:focus-within`).
    pub(crate) fn focus_handle(&self, cx: &App) -> Option<FocusHandle> {
        match self.control.as_ref()? {
            Control::Input(input) => Some(input.state().read(cx).focus_handle(cx)),
            Control::Textarea(textarea) => Some(textarea.state().read(cx).focus_handle(cx)),
        }
    }
}

impl InputGroup {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            control: None,
            addons: Vec::new(),
            accessibility_label: None,
            segment: None,
            radius: None,
            fit_content: false,
        }
    }

    /// Raio da moldura no lugar de `--radius-lg`, como o compositor de
    /// mensagens com `[--radius-lg:9999px]` (`radius(f32::INFINITY)`).
    pub fn radius(mut self, radius: f32) -> Self {
        self.radius = Some(radius);
        self
    }

    /// Largura de conteúdo em vez de ocupar a linha toda (ver
    /// [`Input::fit_content`]). O [`crate::Group`] liga isso sozinho.
    pub fn fit_content(mut self, fit: bool) -> Self {
        self.fit_content = fit;
        self
    }

    /// Posição dentro de um [`crate::Group`] (o grupo define sozinho).
    pub fn segment(mut self, segment: crate::group::Segment) -> Self {
        self.segment = Some(segment);
        self
    }

    /// O campo de uma linha (`InputGroupInput`).
    pub fn input(mut self, input: Input) -> Self {
        self.control = Some(Control::Input(input));
        self
    }

    /// O campo de várias linhas (`InputGroupTextarea`).
    pub fn textarea(mut self, textarea: Textarea) -> Self {
        self.control = Some(Control::Textarea(textarea));
        self
    }

    pub fn addon(mut self, addon: InputGroupAddon) -> Self {
        self.addons.push(addon);
        self
    }

    /// Nome do grupo para leitores de tela (`role="group"`).
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }
}

/// Renderiza um complemento. `small` vem do tamanho `sm` do campo.
fn render_addon(
    addon: InputGroupAddon,
    small: bool,
    focus: Option<FocusHandle>,
    foreground: crate::kit::Hsla,
    border: crate::kit::Hsla,
) -> AnyElement {
    let side = if small { 9. } else { 11. };
    let icon_color = if addon.has_button {
        foreground
    } else {
        with_alpha(foreground, ICON_OPACITY)
    };
    // `has-[>button]:-ms-2`, `has-[>:last-child[data-slot=badge]]:-ms-1.5`,
    // `has-[>kbd:last-child]:ms-[-0.35rem]`.
    let nudge = if addon.has_button {
        -8.
    } else {
        match addon.last {
            ItemKind::Badge => -6.,
            ItemKind::Kbd => -5.6,
            _ => 0.,
        }
    };
    let align = addon.align;
    let gap = addon.gap.unwrap_or(8.);
    let children: Vec<AnyElement> = addon
        .items
        .into_iter()
        .zip(addon.pushed)
        .map(|(item, pushed)| {
            let element = match item {
                Item::Icon(icon) => div()
                    .mx(px(-2.))
                    .flex_shrink_0()
                    .child(Icon::new(icon).size(ICON_SIZE).color(icon_color))
                    .into_any_element(),
                Item::Spinner => div()
                    .mx(px(-2.))
                    .flex_shrink_0()
                    .child(Spinner::new().size(ICON_SIZE).color(icon_color))
                    .into_any_element(),
                // O clique fica com o próprio controle, sem focar o campo.
                Item::Interactive(element) => div()
                    .flex()
                    .flex_shrink_0()
                    .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                    .child(element)
                    .into_any_element(),
                Item::Plain(element) => element,
            };
            if pushed {
                div().ml_auto().flex().child(element).into_any_element()
            } else {
                element
            }
        })
        .collect();

    div()
        .flex()
        .items_center()
        .gap(px(gap))
        .when(focus.is_some(), |this| this.cursor_text())
        .when_some(addon.background, |this, bg| {
            // O fundo acompanha o canto arredondado da moldura.
            let inner = px(crate::theme::radius::LG - 1.);
            this.bg(bg)
                .when(align == AddonAlign::BlockStart, |this| {
                    this.rounded_t(inner)
                })
                .when(align == AddonAlign::BlockEnd, |this| this.rounded_b(inner))
        })
        .map(|this| match align {
            AddonAlign::InlineStart => this.justify_center().pl(px(side)).ml(px(nudge)),
            AddonAlign::InlineEnd => this.justify_center().pr(px(side)).mr(px(nudge)),
            AddonAlign::BlockStart => this
                .w_full()
                .justify_start()
                .px(px(side))
                .pt(px(side))
                .when(addon.bordered, |this| this.pb(px(side))),
            AddonAlign::BlockEnd => this
                .w_full()
                .justify_start()
                .px(px(side))
                .pb(px(side))
                .when(addon.bordered, |this| this.pt(px(side))),
        })
        .when(addon.bordered, |this| {
            this.border_color(border)
                .when(align == AddonAlign::BlockStart, |this| this.border_b_1())
                .when(align == AddonAlign::BlockEnd, |this| this.border_t_1())
        })
        .when_some(addon.padding, |this, padding| this.p(px(padding)))
        .when_some(focus, |this, focus| {
            this.on_mouse_down(MouseButton::Left, move |_, window, cx| {
                if !focus.contains_focused(window, cx) {
                    window.prevent_default();
                    focus.focus(window, cx);
                }
            })
        })
        .children(children)
        .into_any_element()
}

impl RenderOnce for InputGroup {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let Some(control) = self.control else {
            return div().id(self.id).into_any_element();
        };
        let has = |align: AddonAlign| self.addons.iter().any(|addon| addon.align == align);
        let has_start = has(AddonAlign::InlineStart);
        let has_end = has(AddonAlign::InlineEnd);
        let has_block_start = has(AddonAlign::BlockStart);
        let has_block_end = has(AddonAlign::BlockEnd);
        let column = self.addons.iter().any(|addon| addon.align.is_block())
            || matches!(control, Control::Textarea(_));

        // Altura da moldura numa linha só, para limitar o raio como o CSS.
        let mut frame_height = 32.;
        let (focus, disabled, invalid, small, control): (_, _, _, _, AnyElement) = match control {
            Control::Input(mut input) => {
                let metrics = input.current_size().metrics();
                let small = input.current_size() == crate::input::InputSize::Sm;
                // `has-data-[align=inline-start]:**:[input]:ps-2` (`ps-1.5` no `sm`).
                let inner = if small { 6. } else { 8. };
                let (default_left, default_right) = input.padding.unwrap_or((
                    if has_start { inner } else { metrics.padding_x },
                    if has_end { inner } else { metrics.padding_x },
                ));
                input.padding = Some((
                    input.padding_left.unwrap_or(default_left),
                    input.padding_right.unwrap_or(default_right),
                ));
                // `has-data-[align=block-start]:**:[input]:pb-1.5` e `block-end:pt-1.5`.
                input.padding_y = (
                    if has_block_end { 6. } else { 0. },
                    if has_block_start { 6. } else { 0. },
                );
                input.unstyled = true;
                input.fit_content |= self.fit_content;
                frame_height = metrics.height + 2. + input.padding_y.0 + input.padding_y.1;
                let focus = input.state().read(cx).focus_handle(cx);
                (
                    focus,
                    input.is_disabled(),
                    input.is_invalid(),
                    small,
                    input.into_any_element(),
                )
            }
            Control::Textarea(mut textarea) => {
                textarea.unstyled = true;
                let small = textarea.current_size() == crate::textarea::TextareaSize::Sm;
                let focus = textarea.state().read(cx).focus_handle(cx);
                (
                    focus,
                    textarea.is_disabled(),
                    textarea.is_invalid(),
                    small,
                    textarea.into_any_element(),
                )
            }
        };
        let focused = focus.is_focused(window);

        let mut start = Vec::new();
        let mut end = Vec::new();
        let mut top = Vec::new();
        let mut bottom = Vec::new();
        for addon in self.addons {
            let align = addon.align;
            let element = render_addon(
                addon,
                small,
                (!disabled).then(|| focus.clone()),
                theme.foreground,
                theme.border,
            );
            match align {
                AddonAlign::InlineStart => start.push(element),
                AddonAlign::InlineEnd => end.push(element),
                AddonAlign::BlockStart => top.push(element),
                AddonAlign::BlockEnd => bottom.push(element),
            }
        }

        let row = div()
            .flex()
            .items_center()
            .w_full()
            .min_w_0()
            .children(start)
            .child(
                div()
                    .when(!self.fit_content, |this| this.flex_1().min_w_0())
                    .when(self.fit_content, |this| this.flex_none())
                    .child(control),
            )
            .children(end);

        // A moldura tem altura fixa numa linha só: o raio "infinito" vira
        // metade da altura, como o navegador limita `border-radius`.
        let corner = self.radius.map(|r| r.min(frame_height / 2.));
        frame_with_radius(
            &theme,
            FrameState {
                focused,
                invalid,
                disabled,
                ring: crate::field::focus_progress((self.id.clone(), "ring"), focused, window, cx),
            },
            corner.unwrap_or(crate::theme::radius::LG),
            self.segment,
        )
        .when(self.fit_content, |this| this.w_auto())
        // Um clique no padding do campo também foca o texto.
        .map(|this| crate::field::blur_on_outside_click(this, focus.clone()))
        .when(!disabled, |this| {
            let focus = focus.clone();
            this.cursor_text()
                .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                    if !focus.contains_focused(window, cx) {
                        focus.focus(window, cx);
                    }
                    // Um contêiner focável em volta (a Scroll Area) não toma
                    // o foco em seguida.
                    window.prevent_default();
                })
        })
        .id(self.id)
        .role(Role::Group)
        .when_some(self.accessibility_label, |this, label| {
            this.aria_label(label)
        })
        .when(!column, |this| this.items_center())
        .when(column, |this| this.flex_col())
        .children(top)
        .child(row)
        .children(bottom)
        .into_any_element()
    }
}
