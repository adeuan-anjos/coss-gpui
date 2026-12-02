//! Chat Composer — extensão do coss-gpui.
use crate::page::{Block, Preview};
use coss_gpui::chat_composer::ChatComposer;
use coss_gpui::kit::IntoElement;
use coss_gpui::kit::{ParentElement, SharedString, Styled, div};
use coss_gpui::{ActiveTheme as _, ComposerState, composer_text};
pub const BLOCKS: &[Block] = &[
    Block::Title {
        title: "Chat Composer",
        description: "Not part of coss ui. An adaptive Composer with an end-aligned submit button, accessible labels and a host-provided send handler.",
    },
    Block::H2("Layout rules"),
    Block::Text(
        "The input grows from one to six rows. The bar reserves 16 px at each side and below the composer.",
    ),
    Block::Preview(Preview {
        id: "chat_composer-example",
        width: Some(360.),
        code: "bar.render(&draft, surface, on_submit)",
        render: |_, window, cx| {
            let draft = window.use_keyed_state("draft-demo", cx, ComposerState::new);
            let sent = window.use_keyed_state("sent-demo", cx, |_, _| SharedString::default());
            let target = sent.clone();
            let clear = draft.clone();
            let focused = draft.read(cx).focus_handle(cx).is_focused(window);
            let submitted = sent.read(cx).as_ref() == "Hello";
            div()
                .flex()
                .flex_col()
                .child(
                    ChatComposer {
                        id: "demo-chat".into(),
                        input_label: "Message".into(),
                        placeholder: "Message".into(),
                        submit_label: "Send".into(),
                    }
                    .render(
                        &draft,
                        cx.theme().background,
                        move |value, window, cx| {
                            target.update(cx, |last, cx| {
                                *last = composer_text(value).into();
                                cx.notify();
                            });
                            clear.update(cx, |state, cx| state.clear(window, cx));
                        },
                    ),
                )
                .children(coss_gpui::probe::here(
                    || "composer-submitted".into(),
                    "demo-submit",
                    coss_gpui::probe::square(),
                    Some(if submitted { 1. } else { 0. }),
                ))
                .children(coss_gpui::probe::here(
                    || "composer-focus".into(),
                    "demo-focus",
                    coss_gpui::probe::square(),
                    Some(if focused { 1. } else { 0. }),
                ))
                .child(sent.read(cx).clone())
                .into_any_element()
        },
    }),
];
