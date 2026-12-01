//! Group — `apps/ui/registry/default/ui/group.tsx` do coss ui.
//!
//! Junta botões, textos e campos numa peça só: os vizinhos perdem o canto e a
//! borda do lado em que se encostam (`rounded-e-none border-e-0`), e um
//! separador de 1 px ([`Group::separator`]) marca a divisa.
//!
//! ```ignore
//! Group::new("file-actions")
//!     .button(Button::new("files").variant(ButtonVariant::Outline).label("Files"))
//!     .separator()
//!     .button(Button::new("media").variant(ButtonVariant::Outline).label("Media"));
//! ```
//!
//! O original muda os filhos com seletores CSS; aqui o grupo conhece cada item
//! e passa a cada um a sua posição ([`Segment`]). Para itens compostos, como um
//! Menu cujo gatilho é um botão do grupo, use [`Group::custom`].

use crate::button::Button;
use crate::hover_group::SiblingHover;
use crate::icon::{Icon, IconName};
use crate::kit::base::StyledExt as _;
use crate::kit::{
    AnyElement, App, ElementId, Hsla, InteractiveElement, IntoElement, ParentElement, RenderOnce,
    Role, SharedString, StatefulInteractiveElement as _, Styled, Window, div,
    prelude::FluentBuilder, px,
};
use crate::separator::{Orientation, Separator};
use crate::style::{edge_highlight, shadow_xs};
use crate::theme::{ActiveTheme, Theme, radius, with_alpha};

/// Lugar de um item no grupo.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Segment {
    pub orientation: Orientation,
    /// Há item antes (perde o canto e a borda do começo).
    pub has_previous: bool,
    /// Há item depois (perde o canto e a borda do fim).
    pub has_next: bool,
}

impl Segment {
    /// Item sozinho: cantos e bordas normais.
    pub const ALONE: Self = Self {
        orientation: Orientation::Horizontal,
        has_previous: false,
        has_next: false,
    };

    /// Tira cantos e bordas dos lados encostados.
    pub fn apply<T: Styled + FluentBuilder>(self, this: T) -> T {
        let this = self.apply_corners(this);
        match self.orientation {
            Orientation::Horizontal => this
                .when(self.has_next, |this| this.border_r_0())
                .when(self.has_previous, |this| this.border_l_0()),
            Orientation::Vertical => this
                .when(self.has_next, |this| this.border_b_0())
                .when(self.has_previous, |this| this.border_t_0()),
        }
    }

    /// O reflexo de 1 px (`::before`) aparece? Num grupo vertical, o coss
    /// esconde o dos itens que têm vizinho depois
    /// (`*:data-slot:not-data-[slot=separator]:has-[~[data-slot]]:before:hidden`)
    /// e, no escuro, o do último (`dark:*:last:before:hidden`). O
    /// `dark:*:first:before:block` não o traz de volta no primeiro: a
    /// especificidade dele (`:is(…>*):first-child`, 0-2-0) perde para a do
    /// `hidden` (`[data-slot]:not(…):has(…)`, 0-4-0), e num item sozinho o
    /// `last:` vem depois na ordem das variantes. No escuro, nenhum item do
    /// grupo vertical tem reflexo (o site mede nenhum `::before` no
    /// group-vertical escuro; no claro, só o do último).
    pub fn shows_highlight(self, dark: bool) -> bool {
        match self.orientation {
            Orientation::Horizontal => true,
            Orientation::Vertical => !dark && !self.has_next,
        }
    }

    /// O `::before` do item (o reflexo, [`crate::style::reflection`]): os
    /// cantos encostados sem raio (`before:rounded-e-none`) e meio pixel além
    /// do lado encostado, até o meio do separador
    /// (`*:data-slot:not-data-[slot=separator]:has-[~[data-slot]]:before:-end-[0.5px]`,
    /// `*:[[data-slot]~[data-slot]:not([data-slot=separator])]:before:-start-[0.5px]`
    /// e `-bottom-[0.5px]`/`-top-[0.5px]` no vertical).
    pub fn apply_before<T: Styled + FluentBuilder>(self, this: T) -> T {
        let half = px(-0.5);
        let this = self.apply_corners(this);
        match self.orientation {
            Orientation::Horizontal => this
                .when(self.has_next, |this| this.right(half))
                .when(self.has_previous, |this| this.left(half)),
            Orientation::Vertical => this
                .when(self.has_next, |this| this.bottom(half))
                .when(self.has_previous, |this| this.top(half)),
        }
    }

    /// Só os cantos: para o reflexo (`before:rounded-e-none`) e o anel de
    /// foco, que acompanham a forma do item.
    pub fn apply_corners<T: Styled + FluentBuilder>(self, this: T) -> T {
        let zero = px(0.);
        match self.orientation {
            Orientation::Horizontal => this
                .when(self.has_next, |this| this.rounded_tr(zero).rounded_br(zero))
                .when(self.has_previous, |this| {
                    this.rounded_tl(zero).rounded_bl(zero)
                }),
            Orientation::Vertical => this
                .when(self.has_next, |this| this.rounded_bl(zero).rounded_br(zero))
                .when(self.has_previous, |this| {
                    this.rounded_tl(zero).rounded_tr(zero)
                }),
        }
    }
}

/// GroupText: rótulo fixo dentro do grupo, como um prefixo de campo.
///
/// `rounded-lg border border-input bg-muted px-[calc(--spacing(3)-1px)]
/// text-sm text-muted-foreground shadow-xs/5`, com o reflexo de 1 px a 6%.
#[derive(IntoElement)]
pub struct GroupText {
    icon: Option<IconName>,
    text: Option<SharedString>,
    children: Vec<AnyElement>,
    label: Option<crate::label::Label>,
    segment: Segment,
}

impl GroupText {
    pub fn new(text: impl Into<SharedString>) -> Self {
        Self {
            icon: None,
            text: Some(text.into()),
            children: Vec::new(),
            label: None,
            segment: Segment::ALONE,
        }
    }

    /// GroupText sem texto próprio (por exemplo, com [`GroupText::label`]).
    pub fn empty() -> Self {
        Self {
            icon: None,
            text: None,
            children: Vec::new(),
            label: None,
            segment: Segment::ALONE,
        }
    }

    /// `render={<Label htmlFor=… />}`: o GroupText desenhado como o rótulo.
    /// As classes dos dois se juntam (`tailwind-merge`): fica o
    /// `font-medium` do Label, e a cor e o tamanho são os do GroupText
    /// (`text-muted-foreground`, `sm:text-sm` com a linha de 20 px, no lugar
    /// do `text-foreground sm:text-sm/4` do Label).
    pub fn label(mut self, label: crate::label::Label) -> Self {
        self.label = Some(label);
        self
    }

    /// Ícone de 16 px antes do texto.
    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }

    pub fn segment(mut self, segment: Segment) -> Self {
        self.segment = segment;
        self
    }
}

impl ParentElement for GroupText {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

/// O que o GroupText desenha, aplicado ao elemento que o representa: uma
/// `div` ou, com `render={<Label />}`, o próprio Label (as classes se juntam).
struct GroupTextParts {
    segment: Segment,
    icon: Option<IconName>,
    children: Vec<AnyElement>,
    text: Option<SharedString>,
    bg: Hsla,
    color: Hsla,
}

impl GroupTextParts {
    fn frame<T: Styled + ParentElement + FluentBuilder>(self, this: T, theme: &Theme) -> T {
        let Self {
            segment,
            icon,
            children,
            text,
            bg,
            color,
        } = self;
        segment.apply(
            this.relative()
                .flex()
                .items_center()
                .gap(px(8.))
                .whitespace_nowrap()
                .rounded(px(radius::LG))
                .border_1()
                .border_color(theme.input)
                .bg(bg)
                .px(px(11.))
                .text_size(px(14.))
                .line_height(px(20.))
                .text_color(color)
                .shadow(shadow_xs(0.05))
                .when(segment.shows_highlight(theme.is_dark), |this| {
                    this.child(segment.apply_before(edge_highlight(theme, radius::LG, 0.06)))
                })
                .when_some(icon, |this, icon| {
                    this.child(
                        div()
                            .mx(px(-2.))
                            .child(Icon::new(icon).size(16.).color(color)),
                    )
                })
                .children(children)
                .when_some(text, |this, text| this.child(text)),
        )
    }
}

impl RenderOnce for GroupText {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let bg = if theme.is_dark {
            with_alpha(theme.input, 0.64)
        } else {
            theme.muted
        };
        let color = theme.muted_foreground;
        let parts = GroupTextParts {
            segment: self.segment,
            icon: self.icon,
            children: self.children,
            text: self.text,
            bg,
            color,
        };
        match self.label {
            // `render={<Label htmlFor=… />}`: o GroupText inteiro é o
            // `<label>` (padding incluído), e clicar em qualquer ponto dele
            // foca o campo, como no navegador.
            Some(label) => parts.frame(label.color(color), &theme).into_any_element(),
            None => parts.frame(div(), &theme).into_any_element(),
        }
    }
}

/// Campo vizinho de um separador que está focado.
#[derive(Clone, Copy, PartialEq, Eq)]
enum FocusedSide {
    None,
    /// O item antes (`[data-slot=input-control]:focus-within+&`).
    Previous,
    /// O item depois (`has-[+[data-slot=input-control]:focus-within]`).
    Next,
}

/// GroupSeparator: a divisa de 1 px (`relative z-2 bg-input
/// before:absolute before:inset-0 dark:before:bg-input/32`): duas camadas, a
/// linha e o `::before` por cima dela. Ao lado de um campo focado a linha vira
/// a borda dele: `bg-ring` e 1 px para dentro do campo (`translate-x-px` /
/// `-translate-x-px`), no lugar da borda que o grupo tirou. No escuro, o
/// `::before` fica `input/64` ao lado de um botão com hover (o `groupVariants`:
/// `separator:has(~button:hover)…:before:bg-input/64` e
/// `button:hover~separator…:before:bg-input/64`).
fn group_separator(
    theme: &Theme,
    orientation: Orientation,
    color: Option<Hsla>,
    focused: FocusedSide,
    highlighted: bool,
) -> AnyElement {
    let color: Hsla = if focused != FocusedSide::None {
        theme.ring
    } else {
        color.unwrap_or(theme.input)
    };
    let before = theme.is_dark.then(|| {
        div().absolute().inset_0().bg(with_alpha(
            theme.input,
            if highlighted { 0.64 } else { 0.32 },
        ))
    });
    // O separador fica no meio do caminho: `orientation` é a do grupo, e a
    // linha corre na direção perpendicular. O deslocamento só existe no eixo x
    // do original (grupos horizontais).
    let shift = match (orientation, focused) {
        (Orientation::Horizontal, FocusedSide::Previous) => -1.,
        (Orientation::Horizontal, FocusedSide::Next) => 1.,
        _ => 0.,
    };
    // `<Separator orientation="vertical">` num grupo horizontal (e o
    // contrário num vertical), com as classes do GroupSeparator.
    let line = match orientation {
        Orientation::Horizontal => Separator::vertical(),
        Orientation::Vertical => Separator::horizontal(),
    };
    // `z-2`: por cima do anel do campo focado, que é pintado depois de todos
    // os itens (ver `field::frame_with_radius`); por isso também vai adiado.
    let line = line
        .color(color)
        .relative()
        .left(px(shift))
        .children(before);
    if focused == FocusedSide::None {
        line.into_any_element()
    } else {
        div()
            .flex_shrink_0()
            .flex()
            .map(|this| match orientation {
                Orientation::Horizontal => this.w(px(1.)).flex_col(),
                Orientation::Vertical => this.h(px(1.)),
            })
            .child(
                crate::kit::deferred(line.flex_grow(1.))
                    .with_priority(crate::field::GROUP_RING_PRIORITY + 1),
            )
            .into_any_element()
    }
}

/// Foco de um item, para o separador ao lado saber se ele está focado.
type FocusSource = Box<dyn Fn(&App) -> Option<crate::kit::FocusHandle>>;

enum Item {
    Separator(Option<Hsla>),
    /// Item, o foco dele (campos) e se é um `<button>` habilitado (o hover
    /// que muda o separador vizinho é o de `button:hover`).
    Element(
        Box<dyn FnOnce(Segment) -> AnyElement>,
        Option<FocusSource>,
        bool,
    ),
    Nested(Box<Group>),
    /// Filho sem `data-slot` (um `<div>` em volta): não encosta nos vizinhos.
    Plain(AnyElement),
}

/// Group do coss ui (`role="group"`).
#[derive(IntoElement)]
pub struct Group {
    id: ElementId,
    orientation: Orientation,
    items: Vec<Item>,
    accessibility_label: Option<SharedString>,
    style: crate::kit::StyleRefinement,
}

/// Os métodos de estilo fazem o papel do `className` (`gap-2`, `w-full`).
impl Styled for Group {
    fn style(&mut self) -> &mut crate::kit::StyleRefinement {
        &mut self.style
    }
}

impl Group {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            orientation: Orientation::Horizontal,
            items: Vec::new(),
            accessibility_label: None,
            style: crate::kit::StyleRefinement::default(),
        }
    }

    /// Filho sem `data-slot` (no original, um `<div>` em volta do item): fica
    /// inteiro e não tira canto nem borda dos vizinhos.
    pub fn plain(mut self, element: impl IntoElement) -> Self {
        self.items.push(Item::Plain(element.into_any_element()));
        self
    }

    pub fn orientation(mut self, orientation: Orientation) -> Self {
        self.orientation = orientation;
        self
    }

    pub fn vertical(self) -> Self {
        self.orientation(Orientation::Vertical)
    }

    pub fn button(mut self, button: Button) -> Self {
        // `disabled:pointer-events-none`: o botão desabilitado não tem hover.
        let hoverable = !button.is_disabled();
        self.items.push(Item::Element(
            Box::new(move |segment| button.segment(segment).into_any_element()),
            None,
            hoverable,
        ));
        self
    }

    pub fn text(mut self, text: GroupText) -> Self {
        self.items.push(Item::Element(
            Box::new(move |segment| text.segment(segment).into_any_element()),
            None,
            false,
        ));
        self
    }

    pub fn input(mut self, input: crate::input::Input) -> Self {
        let state = input.state().clone();
        self.items.push(Item::Element(
            Box::new(move |segment| input.fit_content(true).segment(segment).into_any_element()),
            Some(Box::new(move |cx: &App| {
                use crate::kit::Focusable as _;
                Some(state.read(cx).focus_handle(cx))
            })),
            false,
        ));
        self
    }

    pub fn input_group(mut self, group: crate::input_group::InputGroup) -> Self {
        let group = std::rc::Rc::new(std::cell::RefCell::new(Some(group)));
        let source = group.clone();
        self.items.push(Item::Element(
            Box::new(move |segment| {
                let group = group.borrow_mut().take().expect("built once");
                group.fit_content(true).segment(segment).into_any_element()
            }),
            Some(Box::new(move |cx: &App| {
                source
                    .borrow()
                    .as_ref()
                    .and_then(|group| group.focus_handle(cx))
            })),
            false,
        ));
        self
    }

    /// Item montado pela aplicação a partir da sua posição no grupo (conta
    /// como botão para o hover do separador vizinho: os gatilhos de Menu,
    /// Popover e Tooltip).
    pub fn custom<E: IntoElement>(mut self, build: impl FnOnce(Segment) -> E + 'static) -> Self {
        self.items.push(Item::Element(
            Box::new(move |segment| build(segment).into_any_element()),
            None,
            true,
        ));
        self
    }

    /// GroupSeparator entre o item anterior e o próximo.
    pub fn separator(mut self) -> Self {
        self.items.push(Item::Separator(None));
        self
    }

    /// GroupSeparator de outra cor, como `className="bg-primary/72"` entre
    /// botões cheios.
    pub fn separator_with(mut self, color: Hsla) -> Self {
        self.items.push(Item::Separator(Some(color)));
        self
    }

    /// Grupo dentro do grupo: os grupos ficam lado a lado com `gap-2`
    /// (`has-[>[data-slot=group]]:gap-2`), cada um com seus cantos.
    pub fn group(mut self, group: Group) -> Self {
        self.items.push(Item::Nested(Box::new(group)));
        self
    }

    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }
}

impl RenderOnce for Group {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let orientation = self.orientation;
        // Quais itens são campos focados (`:focus-within`).
        let focused: Vec<bool> = self
            .items
            .iter()
            .map(|item| match item {
                Item::Element(_, Some(source), _) => {
                    source(cx).is_some_and(|focus| focus.contains_focused(window, cx))
                }
                _ => false,
            })
            .collect();
        let count = self.items.len();
        let nested = self
            .items
            .iter()
            .any(|item| matches!(item, Item::Nested(_)));
        // Vizinho que encosta: um item ou separador, não um grupo aninhado
        // (os grupos aninhados ficam afastados por `gap-2`).
        let joins: Vec<bool> = self
            .items
            .iter()
            .map(|item| !matches!(item, Item::Nested(_) | Item::Plain(_)))
            .collect();
        // Botões que acendem o separador vizinho no hover, e o item sob o
        // ponteiro no último movimento.
        let hoverable: Vec<bool> = self
            .items
            .iter()
            .map(|item| matches!(item, Item::Element(_, _, true)))
            .collect();
        let separators: Vec<bool> = self
            .items
            .iter()
            .map(|item| matches!(item, Item::Separator(_)))
            .collect();
        // Só o escuro muda o separador no hover (`dark:*:[…]:before:bg-input/64`).
        let track_hover = theme.is_dark && separators.iter().any(|&s| s);
        let hover = track_hover.then(|| SiblingHover::new((self.id.clone(), "hover"), window, cx));
        // O separador mais perto antes e depois do botão com hover
        // (`:not(:has(~[data-slot=separator]~[data-slot]:hover))` e
        // `:not(…button:hover~[data-slot=separator]~[data-slot=separator])`)
        // e do item com `data-pressed` (o gatilho de um Menu aberto).
        let pressed = hover
            .as_ref()
            .map(|hover| hover.pressed(count))
            .unwrap_or_default();
        let lit: Vec<bool> = {
            let hovered = hover.as_ref().and_then(SiblingHover::hovered);
            let mut lit = vec![false; count];
            let sources = (0..count)
                .filter(|&ix| hovered == Some(ix) || pressed.get(ix).copied().unwrap_or(false));
            for h in sources {
                if let Some(before) = (0..h).rev().find(|&ix| separators[ix]) {
                    lit[before] = true;
                }
                if let Some(after) = (h + 1..count).find(|&ix| separators[ix]) {
                    lit[after] = true;
                }
            }
            lit
        };
        let mut children = Vec::with_capacity(count);
        for (ix, item) in self.items.into_iter().enumerate() {
            match item {
                Item::Separator(color) => {
                    let side = if ix > 0 && focused[ix - 1] {
                        FocusedSide::Previous
                    } else if ix + 1 < count && focused[ix + 1] {
                        FocusedSide::Next
                    } else {
                        FocusedSide::None
                    };
                    children.push(group_separator(&theme, orientation, color, side, lit[ix]))
                }
                Item::Nested(group) => children.push((*group).into_any_element()),
                Item::Plain(element) => children.push(element),
                Item::Element(build, _, _) => {
                    let element = build(Segment {
                        orientation,
                        has_previous: ix > 0 && joins[ix - 1],
                        has_next: ix + 1 < count && joins[ix + 1],
                    });
                    children.push(match &hover {
                        Some(hover) => hover.probe(ix, element),
                        None => element,
                    });
                }
            }
        }
        let root = match hover {
            Some(hover) => hover.attach(div(), self.id, hoverable),
            None => div().id(self.id),
        };
        root.role(Role::Group)
            .when_some(self.accessibility_label, |this, label| {
                this.aria_label(label)
            })
            .flex()
            .when(orientation == Orientation::Vertical, |this| this.flex_col())
            .when(nested, |this| this.gap(px(8.)))
            .refine_style(&self.style)
            .children(children)
    }
}
