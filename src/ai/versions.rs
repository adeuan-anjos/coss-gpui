//! AnswerVersions: uma resposta que foi gerada mais de uma vez, com setas entre as
//! versões e as ações dela (gerar de novo, copiar).
//! **Não existe no coss ui** (extensão, ver [`super`]).

use std::rc::Rc;

use crate::button::{Button, ButtonSize, ButtonVariant};
use crate::icon::IconName;
use crate::kit::{
    AnyElement, App, ElementId, InteractiveElement as _, IntoElement, ParentElement as _,
    RenderOnce, SharedString, Styled as _, Window, div, prelude::FluentBuilder as _, px,
};
use crate::style::tabular_nums;
use crate::theme::ActiveTheme;

use super::AiText;
use super::code_block::copy_control;
use super::motion::{HeightHandle, frame_now, smooth_height};
use super::slide::{Go, Slider, arrows, slide};

type Draw = Rc<dyn Fn(usize, &mut Window, &mut App) -> AnyElement>;
type Handler = Rc<dyn Fn(&mut Window, &mut App)>;

/// As versões de uma resposta.
#[derive(IntoElement)]
pub struct AnswerVersions {
    id: ElementId,
    count: usize,
    current: usize,
    draw: Draw,
    busy: bool,
    copy: Option<SharedString>,
    actions: Vec<AnyElement>,
    on_change: Option<Go>,
    on_regenerate: Option<Handler>,
}

impl AnswerVersions {
    /// `count` versões (nenhuma, enquanto a primeira não chega: nada se desenha), com a `current` (a partir de 0) à vista. `draw` desenha uma
    /// delas: na troca, a que sai ainda é desenhada por um instante. Dê a cada
    /// versão um id próprio.
    pub fn new<E: IntoElement>(
        id: impl Into<ElementId>,
        count: usize,
        current: usize,
        draw: impl Fn(usize, &mut Window, &mut App) -> E + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            count,
            current: current.min(count.saturating_sub(1)),
            draw: Rc::new(move |ix, window, cx| draw(ix, window, cx).into_any_element()),
            busy: false,
            copy: None,
            actions: Vec::new(),
            on_change: None,
            on_regenerate: None,
        }
    }

    /// Ainda escreve a versão à vista: as ações esperam, no lugar delas.
    pub fn busy(mut self, busy: bool) -> Self {
        self.busy = busy;
        self
    }

    /// Mostra o botão de copiar, com o texto da versão à vista.
    pub fn copy(mut self, text: impl Into<SharedString>) -> Self {
        self.copy = Some(text.into());
        self
    }

    /// Mais uma ação, no fim da linha.
    pub fn action(mut self, action: impl IntoElement) -> Self {
        self.actions.push(action.into_any_element());
        self
    }

    pub fn on_change(mut self, handler: impl Fn(usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }

    /// Mostra o botão de gerar de novo. O app cria a versão e a põe à vista.
    pub fn on_regenerate(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_regenerate = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for AnswerVersions {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let now = frame_now(window, cx);
        let words = AiText::current(cx).clone();
        let reduce = cx.reduce_motion();
        let (id, current, count) = (self.id, self.current, self.count);
        let state = window.use_keyed_state((id.clone(), "versions"), cx, |_, _| {
            (Slider::new(current), HeightHandle::default())
        });
        let (passage, height) = state.update(cx, |(slider, height), _| {
            // A que se via já não existe: a escolhida aparece, sem passar por outra.
            if slider.now() >= count {
                *slider = Slider::new(current);
            }
            slider.keep(count);
            slider.to(current, now);
            (slider.step(now, reduce), height.clone())
        });
        if passage.moving {
            window.request_animation_frame();
        }
        let moving = passage.moving;
        let body = if count == 0 {
            div()
        } else {
            let shown = (self.draw)(current, window, cx);
            let gone = passage.old.map(|old| (self.draw)(old, window, cx));
            slide(passage, shown, gone, window)
        };
        // Escrevendo, a altura já é a do texto, que desliza sozinho.
        let (body, _) = smooth_height(&height, moving, false, body.into_any_element(), window, cx);

        let control = |part: &'static str, button: Button| {
            let key = id.clone();
            crate::probe::wrap(
                button,
                move || crate::probe::key(&key, part),
                "answer-control",
                None,
                true,
            )
        };
        let busy = self.busy;
        let steps = (count > 1).then(|| {
            let on_change = self.on_change;
            let place = div()
                .min_w(px(32.))
                .text_center()
                .child(format!("{} / {count}", current + 1))
                .into_any_element();
            arrows(
                &id,
                (current, count),
                (words.previous_version.clone(), words.next_version.clone()),
                Some(place),
                "answer-control",
                Rc::new(move |to, window: &mut Window, cx: &mut App| {
                    if let Some(on_change) = &on_change {
                        on_change(to, window, cx);
                    }
                }),
            )
        });
        // Escrevendo, o lugar do botão continua dele: os outros não andam.
        let copy = self.copy.map(|text| {
            if busy {
                div().flex_none().size(px(24.)).into_any_element()
            } else {
                copy_control(&id, text, window, cx)
            }
        });
        let regenerate = self.on_regenerate.map(|handler| {
            control(
                "regenerate",
                Button::new((id.clone(), "regenerate"))
                    .size(ButtonSize::IconXs)
                    .variant(ButtonVariant::Ghost)
                    .icon(IconName::RefreshCw)
                    .disabled(busy)
                    .accessibility_label(words.regenerate.clone())
                    .on_click(move |_, window, cx| handler(window, cx)),
            )
        });
        let empty =
            steps.is_none() && copy.is_none() && regenerate.is_none() && self.actions.is_empty();
        let key = id.clone();
        div()
            .id(id)
            .relative()
            .flex()
            .flex_col()
            .w_full()
            .min_w_0()
            .gap(px(8.))
            .children(crate::probe::here(
                || crate::probe::key(&key, "current"),
                "answer-versions",
                crate::probe::square(),
                Some(current as f32),
            ))
            .child(body)
            .when(!empty, |this| {
                this.child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(4.))
                        .h(px(28.))
                        .text_size(px(12.))
                        .line_height(px(16.))
                        .text_color(theme.muted_foreground)
                        .font_features(tabular_nums())
                        .children(copy)
                        .children(regenerate)
                        .children(self.actions)
                        // No fim: elas só aparecem na segunda versão, e não empurram
                        // ninguém.
                        .children(steps),
                )
            })
    }
}
