//! **Não existe no coss ui**. Barra de envio adaptável para uma conversa.
//! Entrada → ComposerInput; envio → ComposerSubmit em ComposerActions com Tooltip.
use crate::composer::ComposerValue;
use crate::kit::{
    AnyElement, App, ElementId, Entity, Hsla, IntoElement, ParentElement, SharedString, Styled,
    Window, div, px,
};
use crate::{
    ActionAlign, Button, ButtonSize, Composer, ComposerActionGroup, ComposerActions, ComposerInput,
    ComposerLayout, ComposerState, ComposerSubmit, IconName, SubmitOnEnter, Tooltip,
};
pub struct ChatComposer {
    pub id: SharedString,
    pub input_label: SharedString,
    pub placeholder: SharedString,
    pub submit_label: SharedString,
}
impl ChatComposer {
    pub fn render(
        self,
        state: &Entity<ComposerState>,
        surface: Hsla,
        on_submit: impl Fn(&ComposerValue, &mut Window, &mut App) + 'static,
    ) -> AnyElement {
        let Self {
            id,
            input_label,
            placeholder,
            submit_label,
        } = self;
        let send_button = Tooltip::new(
            ElementId::Name(format!("{id}-send-tooltip").into()),
            ComposerSubmit::new(
                state,
                Button::new(ElementId::Name(format!("{id}-send").into()))
                    .size(ButtonSize::Icon)
                    .radius(f32::INFINITY)
                    .accessibility_label(submit_label.clone())
                    // `size-4 md:size-4.5`.
                    .icon_sized(IconName::ArrowUp, 18.),
            )
            .parent_surface(surface),
        )
        .side(crate::Side::Bottom)
        .content(submit_label);
        let composer = Composer::new(state)
            .layout(ComposerLayout::Adaptive)
            .submit_on_enter(SubmitOnEnter::Desktop)
            .max_rows(6)
            .min_rows(1)
            .on_submit(on_submit)
            .input(
                ComposerInput::new()
                    .accessibility_label(input_label)
                    .placeholder(placeholder),
            )
            .actions(
                ComposerActions::new().group(
                    ComposerActionGroup::new()
                        .align(ActionAlign::End)
                        .child(send_button),
                ),
            );
        // `relative z-20 flex shrink-0 flex-col gap-2.5 px-4 pb-4`
        div()
            .relative()
            .flex()
            .flex_shrink_0()
            .flex_col()
            .gap(px(10.))
            .px(px(16.))
            .pb(px(16.))
            .children(crate::probe::here(
                || format!("{id}-bar"),
                "chat-composer",
                crate::probe::square(),
                None,
            ))
            .child(composer)
            .into_any_element()
    }
}
