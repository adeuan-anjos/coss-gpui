//! Switch — `apps/ui/registry/default/ui/switch.tsx` do coss ui.
//!
//! Trilho `rounded-full p-px` de `--thumb-size × 2 − 2` por `--thumb-size + 2`
//! (16 px no desktop: 30 × 18), `bg-input` desligado e `bg-primary` ligado,
//! com a cor em `transition-[background-color] duration-200`. O polegar
//! `bg-background shadow-sm/5` segue o `[transition:translate_.15s,
//! border-radius_.15s,scale_.1s_.1s,transform-origin_.15s]` do original: anda
//! `--thumb-size − 4` px em 150 ms (`ease`) e, enquanto o switch ou o rótulo
//! estão pressionados (`:active`), estica 10% na horizontal a partir da borda
//! de onde está (`scale-x-110`, 100 ms depois de 100 ms).
//! Foco, teclado (Espaço e Enter) e bloqueio quando desabilitado vêm do
//! `Button` do `gpui-base`, com o papel de interruptor.
//!
//! ```ignore
//! Switch::new("airplane").checked(on).on_change(|on, _, cx| { ... });
//! ```

use std::cell::Cell;
use std::rc::Rc;

use crate::kit::{
    AnyElement, App, Bounds, BoxShadow, ElementId, FocusHandle, FontWeight, Hsla,
    InteractiveElement, IntoElement, ParentElement, Pixels, RenderOnce, Role, SharedString,
    StatefulInteractiveElement, Styled, Window, canvas, div, point, prelude::FluentBuilder as _,
    px,
};
use std::cell::RefCell;
use std::time::{Duration, Instant};

use crate::style::{Transition, css_ease, ease, shadow_sm};
use crate::theme::{ActiveTheme, group_opacity};

/// `sm:[--thumb-size:--spacing(4)]`.
pub const THUMB_SIZE: f32 = 16.;
/// `data-disabled:opacity-64`.
const DISABLED_OPACITY: f32 = 0.64;

type ChangeHandler = Rc<dyn Fn(bool, &mut Window, &mut App)>;

#[derive(IntoElement)]
pub struct Switch {
    id: ElementId,
    checked: Option<bool>,
    default_checked: bool,
    disabled: bool,
    thumb: f32,
    accessibility_label: Option<SharedString>,
    on_change: Option<ChangeHandler>,
    surface: Option<Hsla>,
    label: Option<SharedString>,
    label_layout: Option<LabelLayout>,
}

type LabelLayout = Box<dyn FnOnce(AnyElement, SwitchLabel, bool) -> AnyElement>;
type Toggle = Rc<dyn Fn(&mut Window, &mut App)>;

/// As transições do switch, guardadas entre os quadros.
pub(crate) struct Motion {
    /// `translate-x`: 0 desligado, 1 ligado (`.15s`, `ease`).
    position: Transition,
    /// `transform-origin`: 0 na borda esquerda, 1 na direita (`.15s`).
    origin: Transition,
    /// `scale-x`: 1 solto, 1,1 pressionado (`.1s` depois de `.1s`).
    scale: Transition,
    /// Cor do trilho: 0 `bg-input`, 1 `bg-primary` (`duration-200`).
    track: Transition,
    pressed: bool,
}

impl Motion {
    fn new(checked: bool) -> Self {
        let on = if checked { 1. } else { 0. };
        let short = Duration::from_millis(150);
        Self {
            position: Transition::at(on, short, Duration::ZERO, css_ease),
            origin: Transition::at(on, short, Duration::ZERO, css_ease),
            scale: Transition::at(
                1.,
                Duration::from_millis(100),
                Duration::from_millis(100),
                css_ease,
            ),
            track: Transition::at(on, Duration::from_millis(200), Duration::ZERO, ease),
            pressed: false,
        }
    }
}

pub(crate) type MotionState = Rc<RefCell<Motion>>;

/// `:active`: pressionar o switch (ou o rótulo) estica o polegar; soltar em
/// qualquer lugar desfaz.
pub(crate) fn press<E: InteractiveElement>(element: E, motion: MotionState) -> E {
    let down = motion.clone();
    let up = motion.clone();
    element
        .on_mouse_down(crate::kit::MouseButton::Left, move |_, window, _| {
            down.borrow_mut().pressed = true;
            window.refresh();
        })
        .on_mouse_up(crate::kit::MouseButton::Left, move |_, window, _| {
            up.borrow_mut().pressed = false;
            window.refresh();
        })
        .on_mouse_up_out(crate::kit::MouseButton::Left, move |_, window, _| {
            let mut motion = motion.borrow_mut();
            if motion.pressed {
                motion.pressed = false;
                window.refresh();
            }
        })
}

/// O papel do `<Label htmlFor>` do original: envolve o que, ao ser clicado,
/// alterna o switch. Recebido por [`Switch::label_layout`].
#[derive(Clone)]
pub struct SwitchLabel {
    id: ElementId,
    toggle: Option<Toggle>,
    focus: FocusHandle,
    /// Caixa do controle no último quadro: um clique nele já alternou.
    control: Rc<Cell<Option<Bounds<Pixels>>>>,
    motion: Option<MotionState>,
    count: Rc<Cell<usize>>,
}

impl SwitchLabel {
    /// Torna `content` um rótulo do switch: um clique nele alterna e leva o
    /// foco para o switch, como um `<label>` no navegador.
    pub fn wrap(&self, content: impl IntoElement) -> AnyElement {
        let ix = self.count.get();
        self.count.set(ix + 1);
        let focus = self.focus.clone();
        let control = self.control.clone();
        div()
            .id((self.id.clone(), format!("label-{ix}")))
            .when_some(self.motion.clone(), press)
            .when_some(self.toggle.clone(), |this, toggle| {
                this.on_click(move |event, window, cx| {
                    if event
                        .mouse_position()
                        .is_some_and(|at| control.get().is_some_and(|b| b.contains(&at)))
                    {
                        return;
                    }
                    focus.focus(window, cx);
                    toggle(window, cx);
                })
            })
            .child(content)
            .into_any_element()
    }
}

impl Switch {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            checked: None,
            default_checked: false,
            disabled: false,
            thumb: THUMB_SIZE,
            accessibility_label: None,
            on_change: None,
            surface: None,
            label: None,
            label_layout: None,
        }
    }

    /// Estado controlado pela aplicação.
    pub fn checked(mut self, checked: bool) -> Self {
        self.checked = Some(checked);
        self
    }

    /// Estado inicial quando o Switch guarda o próprio estado.
    pub fn default_checked(mut self, checked: bool) -> Self {
        self.default_checked = checked;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Tamanho do polegar (`[--thumb-size:…]`); o trilho acompanha.
    pub fn thumb_size(mut self, size: f32) -> Self {
        self.thumb = size;
        self
    }

    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    /// Rótulo ao lado, clicável como o `<Label><Switch />…</Label>` do
    /// original: um clique no texto também alterna. Vira também o nome
    /// acessível, se `accessibility_label` não for dado.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Monta o switch com rótulos próprios (descrição, cartão): `layout`
    /// recebe o switch, um [`SwitchLabel`] para envolver o que deve alternar
    /// ao ser clicado (o `<Label>` do original) e o estado atual. Dê um
    /// `accessibility_label`, já que o texto fica por conta do conteúdo.
    pub fn label_layout(
        mut self,
        layout: impl FnOnce(AnyElement, SwitchLabel, bool) -> AnyElement + 'static,
    ) -> Self {
        self.label_layout = Some(Box::new(layout));
        self
    }

    /// Cor por trás do switch (padrão: `--background`), usada para calcular
    /// a opacidade de grupo quando desabilitado (ver `theme::group_opacity`).
    pub fn surface(mut self, color: Hsla) -> Self {
        self.surface = Some(color);
        self
    }

    pub fn on_change(mut self, handler: impl Fn(bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }
}

/// Trilho e polegar de um switch, com as transições do original. Usado pelo
/// [`Switch`] e pelo `MenuCheckboxItem variant="switch"` do Menu, que repete
/// as mesmas classes com `--thumb-size` de 12 px.
pub(crate) struct SwitchParts {
    /// Cor do trilho neste quadro (já com a opacidade de desabilitado).
    pub track: Hsla,
    /// O polegar, posto em `absolute` dentro do `p-px` do trilho.
    pub thumb: crate::kit::Div,
    /// Estado de pressionado: passe para [`press`] em quem tem o `:active`.
    pub motion: MotionState,
}

pub(crate) fn switch_parts(
    id: impl Into<ElementId>,
    checked: bool,
    disabled: bool,
    thumb: f32,
    surface: Hsla,
    window: &mut Window,
    cx: &mut App,
) -> SwitchParts {
    let theme = *cx.theme();
    let travel = thumb - 4.;
    let motion = window
        .use_keyed_state(id, cx, move |_, _| {
            Rc::new(RefCell::new(Motion::new(checked)))
        })
        .read(cx)
        .clone();
    let now = Instant::now();
    let (position, origin, scale, track_mix, animating) = {
        let mut m = motion.borrow_mut();
        let on = if checked { 1. } else { 0. };
        m.position.set(on, now);
        m.origin.set(on, now);
        m.track.set(on, now);
        let pressed = m.pressed && !disabled;
        m.scale.set(if pressed { 1.1 } else { 1. }, now);
        let animating = m.position.running(now)
            || m.origin.running(now)
            || m.scale.running(now)
            || m.track.running(now);
        (
            m.position.value(now),
            m.origin.value(now),
            m.scale.value(now),
            m.track.value(now),
            animating,
        )
    };
    if animating {
        window.request_animation_frame();
    }
    // `data-disabled:opacity-64` vale para o switch inteiro; o GPUI aplicaria
    // a opacidade a cada camada e o trilho apareceria através do polegar,
    // então as cores finais saem prontas (`group_opacity`).
    let fade = |color| {
        if disabled {
            group_opacity(color, DISABLED_OPACITY, surface)
        } else {
            color
        }
    };
    let track = fade(crate::theme::lerp_color(
        theme.input,
        theme.primary,
        track_mix,
    ));
    // O polegar é posto à mão dentro do `p-px`: `translate-x` mais o
    // `scale-x` a partir da origem (a largura cresce para dentro do trilho).
    let width = thumb * scale;
    let left = 1. + travel * position - (width - thumb) * origin;
    let thumb = div()
        .absolute()
        .top(px(1.))
        .left(px(left))
        .w(px(width))
        .h(px(thumb))
        .rounded_full()
        .bg(fade(theme.background))
        .shadow(shadow_sm(if disabled {
            0.05 * DISABLED_OPACITY
        } else {
            0.05
        }));
    SwitchParts {
        track,
        thumb,
        motion,
    }
}

impl RenderOnce for Switch {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let default = self.default_checked;
        let own = window.use_keyed_state((self.id.clone(), "checked"), cx, move |_, _| default);
        let checked = self.checked.unwrap_or(*own.read(cx));
        let controlled = self.checked.is_some();
        let thumb = self.thumb;
        let disabled = self.disabled;
        let on_change = self.on_change;
        let focus_ring = vec![
            BoxShadow {
                color: theme.ring,
                offset: point(px(0.), px(0.)),
                blur_radius: px(0.),
                spread_radius: px(3.),
                inset: false,
            },
            BoxShadow {
                color: theme.background,
                offset: point(px(0.), px(0.)),
                blur_radius: px(0.),
                spread_radius: px(1.),
                inset: false,
            },
        ];
        let surface = self.surface.unwrap_or(theme.background);
        let SwitchParts {
            track,
            thumb: thumb_element,
            motion,
        } = switch_parts(
            (self.id.clone(), "motion"),
            checked,
            disabled,
            thumb,
            surface,
            window,
            cx,
        );
        let toggle = Rc::new(move |window: &mut Window, cx: &mut App| {
            // Lido na hora: dois cliques antes de redesenhar alternam duas vezes.
            let next = if controlled {
                !checked
            } else {
                own.update(cx, |value, cx| {
                    *value = !*value;
                    cx.notify();
                    *value
                })
            };
            if let Some(on_change) = &on_change {
                on_change(next, window, cx);
            }
        });
        let label = self.label;
        let id = self.id;
        let focus = window
            .use_keyed_state((id.clone(), "focus"), cx, |_, cx| cx.focus_handle())
            .read(cx)
            .clone();
        let control_bounds: Rc<Cell<Option<Bounds<Pixels>>>> = Rc::default();
        let control = crate::kit::base::Button::new(id.clone())
            .track_focus(&focus)
            .disabled(disabled)
            .role(Role::Switch)
            .aria_toggled(checked.into())
            .when_some(
                self.accessibility_label.or_else(|| label.clone()),
                |this, label| this.accessibility_label(label),
            )
            .relative()
            .flex_shrink_0()
            .h(px(thumb + 2.))
            .w(px(thumb * 2. - 2.))
            .p(px(1.))
            .rounded_full()
            .bg(track)
            .focus_visible(move |s| s.shadow(focus_ring))
            .when(!disabled, |this| {
                let toggle = toggle.clone();
                press(this, motion.clone()).on_click(move |_, window, cx| toggle(window, cx))
            })
            .child(thumb_element)
            .child({
                // O rótulo em volta reconhece por ela o clique que já alternou.
                let bounds = control_bounds.clone();
                canvas(move |b, _, _| bounds.set(Some(b)), |_, _, _, _| {})
                    .absolute()
                    .size_full()
            });
        let wrapper = SwitchLabel {
            id: (id, "label").into(),
            toggle: (!disabled).then_some(toggle as Toggle),
            focus,
            control: control_bounds,
            motion: (!disabled).then(|| motion.clone()),
            count: Rc::default(),
        };
        match (self.label_layout, label) {
            (Some(layout), _) => layout(control.into_any_element(), wrapper, checked),
            // `<Label><Switch />texto</Label>`: `flex items-center gap-2
            // text-sm/4 font-medium`, tudo clicável.
            (None, Some(label)) => wrapper.wrap(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .font_weight(FontWeight::MEDIUM)
                    .text_size(px(14.))
                    .line_height(px(16.))
                    .text_color(theme.foreground)
                    .child(control)
                    .child(label),
            ),
            (None, None) => control.into_any_element(),
        }
    }
}
