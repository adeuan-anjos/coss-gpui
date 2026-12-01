//! Página Composer — mesmo roteiro de coss.com/ui/docs/components/composer.

use std::time::Duration;

use coss_gpui::kit::{
    AnyElement, App, Context, Entity, IntoElement, ParentElement as _, SharedString, Styled as _,
    Task, Window, div, px,
};
use coss_gpui::{
    ActionAlign, ActiveTheme as _, Button, ButtonSize, ButtonVariant, Composer,
    ComposerActionGroup, ComposerActions, ComposerInput, ComposerItem, ComposerItemType,
    ComposerItemValue, ComposerLayout, ComposerList, ComposerPopup, ComposerState, ComposerStatus,
    ComposerSubmit, ComposerToken, ComposerTokenPart, ComposerTokenType, ComposerTokenVariant,
    ComposerTrigger, Icon, IconName, Spinner, TriggerStatus, composer::filter, composer_text,
};

use crate::app::DocsApp;
use crate::page::{Block, Preview};
use crate::pages::util::col;

/// `max-w-xl` dos exemplos (`**:data-[slot=preview]:max-w-xl`).
const WIDTH: Option<f32> = Some(576.);

fn draft(
    id: &'static str,
    window: &mut Window,
    cx: &mut Context<DocsApp>,
) -> Entity<ComposerState> {
    window.use_keyed_state(id, cx, ComposerState::new)
}

fn notice(
    id: &'static str,
    window: &mut Window,
    cx: &mut Context<DocsApp>,
) -> Entity<SharedString> {
    window.use_keyed_state(id, cx, |_, _| SharedString::default())
}

/// `<p className="min-h-5 text-muted-foreground text-sm" role="status">`.
fn notice_line(text: &Entity<SharedString>, cx: &App) -> AnyElement {
    notice_text(text, cx).min_h(px(20.)).into_any_element()
}

/// `<p aria-live="polite" className="text-muted-foreground text-sm">` do
/// exemplo de emoji: sem `min-h-5`, vazio não tem altura.
fn notice_text(text: &Entity<SharedString>, cx: &App) -> coss_gpui::kit::Div {
    use coss_gpui::kit::prelude::FluentBuilder as _;
    let text = text.read(cx).clone();
    div()
        .text_size(px(14.))
        .line_height(px(20.))
        .text_color(cx.theme().muted_foreground)
        .when(!text.is_empty(), |this| this.child(text))
}

fn set_notice(notice: &Entity<SharedString>, text: String, cx: &mut App) {
    notice.update(cx, |notice, cx| {
        *notice = text.into();
        cx.notify();
    });
}

/// `onSubmit`: mostra "Sent: …" e esvazia o rascunho.
fn send_and_clear(
    state: &Entity<ComposerState>,
    notice: &Entity<SharedString>,
) -> impl Fn(&coss_gpui::ComposerValue, &mut Window, &mut App) + 'static {
    let state = state.clone();
    let notice = notice.clone();
    move |value, window, cx| {
        set_notice(&notice, format!("Sent: {}", composer_text(value)), cx);
        state.update(cx, |state, cx| state.clear(window, cx));
    }
}

/// `onSubmit={() => setValue([])}`.
fn clear(
    state: &Entity<ComposerState>,
) -> impl Fn(&coss_gpui::ComposerValue, &mut Window, &mut App) + 'static {
    let state = state.clone();
    move |_, window, cx| state.update(cx, |state, cx| state.clear(window, cx))
}

/// `<ComposerSubmit render={<Button aria-label="Send message" size="icon"><ArrowUpIcon/></Button>} />`.
fn submit(id: &'static str, state: &Entity<ComposerState>) -> ComposerActionGroup {
    ComposerActionGroup::new()
        .align(ActionAlign::End)
        .child(ComposerSubmit::new(
            state,
            Button::new(id)
                .size(ButtonSize::Icon)
                .icon(IconName::ArrowUp)
                .accessibility_label("Send message"),
        ))
}

fn ghost(
    id: &'static str,
    icon: IconName,
    label: &'static str,
    notice: &Entity<SharedString>,
) -> Button {
    let notice = notice.clone();
    Button::new(id)
        .size(ButtonSize::Icon)
        .variant(ButtonVariant::Ghost)
        .icon(icon)
        .accessibility_label(label)
        .on_click(move |_, _, cx| set_notice(&notice, label.to_string(), cx))
}

/// `p-composer-4`/`7`/`8`: o campo, um botão fantasma e o envio.
fn plain_example(
    prefix: &'static str,
    layout: ComposerLayout,
    plain_text: bool,
    icon: IconName,
    label: &'static str,
    window: &mut Window,
    cx: &mut Context<DocsApp>,
) -> AnyElement {
    let ids: [&'static str; 4] = match prefix {
        "hero" => [
            "composer-hero-state",
            "composer-hero-notice",
            "composer-hero-attach",
            "composer-hero-send",
        ],
        "adaptive" => [
            "composer-adaptive-state",
            "composer-adaptive-notice",
            "composer-adaptive-attach",
            "composer-adaptive-send",
        ],
        _ => [
            "composer-textarea-state",
            "composer-textarea-notice",
            "composer-textarea-attach",
            "composer-textarea-send",
        ],
    };
    let state = draft(ids[0], window, cx);
    let notice = notice(ids[1], window, cx);
    let input = ComposerInput::new()
        .placeholder("Write a message…")
        .accessibility_label(if plain_text {
            "Plain message"
        } else {
            "Message"
        })
        .plain_text(plain_text);
    // `gap-3` no p-composer-4, `gap-2` no 7 e no 8.
    col(if layout == ComposerLayout::Stacked {
        12.
    } else {
        8.
    })
    .w_full()
    .child(
        Composer::new(&state)
            .layout(layout)
            .on_submit(send_and_clear(&state, &notice))
            .input(input)
            .actions(
                ComposerActions::new()
                    .group(ComposerActionGroup::new().child(ghost(ids[2], icon, label, &notice)))
                    .group(submit(ids[3], &state)),
            ),
    )
    .child(notice_line(&notice, cx))
    .into_any_element()
}

fn mention_triggers() -> Vec<ComposerTrigger> {
    let people = [("alex", "Alex Morgan"), ("sam", "Sam Rivera")]
        .map(|(id, label)| ComposerItemValue::new(id, label).kind("person"));
    let teams = [
        ("design", "Design team"),
        ("engineering", "Engineering team"),
    ]
    .map(|(id, label)| ComposerItemValue::new(id, label).kind("team"));
    let actions = [("summarize", "Summarize"), ("rewrite", "Rewrite")]
        .map(|(id, label)| ComposerItemValue::new(id, label).item_type(ComposerItemType::Action));
    vec![
        ComposerTrigger::new("@", people.into_iter().chain(teams).collect()),
        ComposerTrigger::new("/", actions.into_iter().collect()),
    ]
}

fn item_icon(item_type: bool, team: bool) -> IconName {
    if item_type {
        IconName::Sparkles
    } else if team {
        IconName::UsersRound
    } else {
        IconName::UserRound
    }
}

/// O item com ícone de `p-composer-1` e `p-composer-6`.
fn icon_item(item: &ComposerItemValue, cx: &App) -> ComposerItem {
    let icon = item_icon(
        item.item_type == ComposerItemType::Action,
        item.kind.as_deref() == Some("team"),
    );
    let color = coss_gpui::theme::with_alpha(cx.theme().popover_foreground, 0.8);
    ComposerItem::new(item)
        .child(Icon::new(icon).size(16.).color(color))
        .child(div().min_w_0().truncate().child(item.label.clone()))
}

/// `p-composer-1` e `p-composer-6`.
fn mention_example(chips: bool, window: &mut Window, cx: &mut Context<DocsApp>) -> AnyElement {
    let (state, notice, send) = if chips {
        (
            draft("composer-chips-state", window, cx),
            notice("composer-chips-notice", window, cx),
            "composer-chips-send",
        )
    } else {
        (
            draft("composer-mentions-state", window, cx),
            notice("composer-mentions-notice", window, cx),
            "composer-mentions-send",
        )
    };
    let input = ComposerInput::new()
        .placeholder("Write a message…")
        .accessibility_label("Message");
    let input = if chips {
        input.render_token(|token: &ComposerTokenPart, _, _| {
            let icon = item_icon(
                token.token_type == ComposerTokenType::Action,
                token.kind.as_deref() == Some("team"),
            );
            ComposerToken::new(token)
                .variant(ComposerTokenVariant::Chip)
                .icon(icon)
        })
    } else {
        input
    };
    col(12.)
        .w_full()
        .child(
            Composer::new(&state)
                .triggers(mention_triggers())
                .on_submit(send_and_clear(&state, &notice))
                .input(input)
                .popup(
                    ComposerPopup::new()
                        .list(ComposerList::new(|item, _, _, cx| icon_item(item, cx))),
                )
                .actions(ComposerActions::new().group(submit(send, &state))),
        )
        .child(notice_line(&notice, cx))
        .into_any_element()
}

/// O item com nome e descrição de `p-composer-5` e `p-composer-2`.
fn person_item(item: &ComposerItemValue, cx: &App) -> ComposerItem {
    ComposerItem::new(item).child(
        div()
            .flex()
            .flex_col()
            .min_w_0()
            .child(div().truncate().child(item.label.clone()))
            .children(item.description.clone().map(|description| {
                div()
                    .truncate()
                    .text_size(px(12.))
                    .line_height(px(16.))
                    .text_color(cx.theme().muted_foreground)
                    .child(description)
            })),
    )
}

const TEAMMATES: &[(&str, &str, &str)] = &[
    ("alex", "Álex Morgan", "Design"),
    ("sam", "Sam Rivera", "Engineering"),
    ("taylor", "Taylor Kim", "Product"),
    ("jordan", "Jordan Lee", "Marketing"),
    ("casey", "Casey Chen", "Support"),
    ("morgan", "Morgan Davis", "Operations"),
    ("jamie", "Jamie Wilson", "Finance"),
    ("riley", "Riley Patel", "Research"),
];

/// Busca de `p-composer-2`: espera 500 ms e filtra por nome ou time.
#[derive(Default)]
struct AsyncPeople {
    query: Option<SharedString>,
    results_for: Option<SharedString>,
    items: Vec<ComposerItemValue>,
    status: TriggerStatus,
    _search: Option<Task<()>>,
}

const PEOPLE: &[(&str, &str, &str)] = &[
    ("alex", "Alex Morgan", "Design"),
    ("sam", "Sam Rivera", "Engineering"),
    ("taylor", "Taylor Kim", "Product"),
];

impl AsyncPeople {
    fn search(&mut self, query: Option<SharedString>, cx: &mut Context<Self>) {
        self.status = if query.is_some() {
            TriggerStatus::Loading
        } else {
            TriggerStatus::Ready
        };
        self.query = query.clone();
        cx.notify();
        let Some(query) = query else {
            return;
        };
        self._search = Some(cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(Duration::from_millis(500))
                .await;
            this.update(cx, |this, cx| {
                this.items = PEOPLE
                    .iter()
                    .filter(|(_, label, team)| {
                        filter::contains(label, &query) || filter::contains(team, &query)
                    })
                    .map(|(id, label, team)| ComposerItemValue::new(*id, *label).description(*team))
                    .collect();
                this.results_for = Some(query.clone());
                this.status = TriggerStatus::Ready;
                cx.notify();
            })
            .ok();
        }));
    }
}

/// `searchEmoji` de `chat-demo-emoji.ts`: prefixos do código primeiro, depois
/// das palavras-chave, depois trechos; até oito, com dois caracteres ou mais.
fn search_emoji(query: &str) -> Vec<ComposerItemValue> {
    let text = query
        .trim()
        .to_lowercase()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join("_");
    if text.chars().count() < 2 {
        return Vec::new();
    }
    let mut ranked: [Vec<&(&str, &str, &[&str])>; 3] = [Vec::new(), Vec::new(), Vec::new()];
    for item in EMOJI {
        let (_, shortcode, keywords) = item;
        if shortcode.starts_with(&text) {
            ranked[0].push(item);
        } else if keywords.iter().any(|keyword| keyword.starts_with(&text)) {
            ranked[1].push(item);
        } else if shortcode.contains(&text)
            || keywords.iter().any(|keyword| keyword.contains(&text))
        {
            ranked[2].push(item);
        }
    }
    ranked
        .into_iter()
        .flatten()
        .take(8)
        .map(|(emoji, shortcode, _)| {
            ComposerItemValue::new(*shortcode, *shortcode)
                .text(*emoji)
                .item_type(ComposerItemType::Text)
        })
        .collect()
}

pub const BLOCKS: &[Block] = &[
    Block::Title {
        title: "Composer",
        description: "A composer for chat and AI assistant interfaces, with a growing input, persistent actions, and optional mentions or slash commands.",
    },
    Block::Preview(Preview {
        id: "composer-hero",
        width: WIDTH,
        code: r#"let draft = window.use_keyed_state("draft", cx, |window, cx| ComposerState::new(window, cx));
col(12.)
    .child(
        Composer::new(&draft)
            .on_submit(move |value, window, cx| {
                notice.update(cx, |notice, _| *notice = format!("Sent: {}", composer_text(value)).into());
                draft.update(cx, |draft, cx| draft.clear(window, cx));
            })
            .input(ComposerInput::new()
                .plain_text(true)
                .accessibility_label("Plain message")
                .placeholder("Write a message…"))
            .actions(ComposerActions::new()
                .group(ComposerActionGroup::new().child(
                    Button::new("attach").size(ButtonSize::Icon).variant(ButtonVariant::Ghost)
                        .icon(IconName::Paperclip).accessibility_label("Attach a file")))
                .group(ComposerActionGroup::new().align(ActionAlign::End).child(
                    ComposerSubmit::new(&draft, Button::new("send").size(ButtonSize::Icon)
                        .icon(IconName::ArrowUp).accessibility_label("Send message"))))),
    )
    .child(div().min_h(px(20.)).text_sm().text_color(muted_foreground).child(notice))"#,
        render: |_, window, cx| {
            plain_example(
                "hero",
                ComposerLayout::Stacked,
                true,
                IconName::Paperclip,
                "Attach a file",
                window,
                cx,
            )
        },
    }),
    Block::H2("Installation"),
    Block::Text(
        "Part of `coss-gpui`. Editing (caret, selection, undo, clipboard and atomic mention tokens) comes from `TextareaState` in `gpui-base`, the same engine as the Textarea.",
    ),
    Block::H2("Choose an input"),
    Block::Text(
        "`ComposerInput` is the input surface in either case. By default it accepts mentions and actions as inline tokens; give it an accessible name with `accessibility_label`. For a plain-text message, the equivalent of rendering a native textarea, set `plain_text(true)`: triggers and tokens are turned off.",
    ),
    Block::Code(
        r#"ComposerInput::new().accessibility_label("Message")
ComposerInput::new().plain_text(true).accessibility_label("Message").placeholder("Write a message…")"#,
    ),
    Block::Text(
        "Both use the same composition and draft API. The draft lives in a `ComposerState` entity: read it with `value()`, replace it with `set_value` (the controlled `value`), and listen with `Composer::on_value_change`.",
    ),
    Block::H2("Anatomy"),
    Block::Text(
        "`Composer` provides the frame, editing context and visual frame. Clicking empty space inside its border focuses the input. `ComposerInput` contains a ScrollArea. The action row stays outside the scrolling draft.",
    ),
    Block::Code(
        r#"use coss_gpui::{ActionAlign, Button, ButtonSize, Composer, ComposerActionGroup, ComposerActions,
    ComposerInput, ComposerState, ComposerSubmit, IconName};

Composer::new(&draft)
    .on_submit(handle_send)
    .input(ComposerInput::new().accessibility_label("Message"))
    .actions(ComposerActions::new()
        .group(ComposerActionGroup::new() /* optional leading buttons */)
        .group(ComposerActionGroup::new().align(ActionAlign::End).child(
            ComposerSubmit::new(&draft, Button::new("send").size(ButtonSize::Icon)
                .icon(IconName::ArrowUp).accessibility_label("Send message")))))"#,
    ),
    Block::H2("Usage"),
    Block::Text(
        "`Composer` submits on Enter and inserts a line break on Shift+Enter by default. `on_submit` always receives a structured draft, for either input. Use `composer_text` when your application needs a string. The submit button automatically disables for empty drafts.",
    ),
    Block::Code(
        r#"Composer::new(&draft)
    .on_submit({
        let draft = draft.clone();
        move |value, window, cx| {
            on_send(composer_text(value));
            draft.update(cx, |draft, cx| draft.clear(window, cx));
        }
    })
    .input(ComposerInput::new().plain_text(true).accessibility_label("Message").placeholder("Write a message…"))
    .actions(ComposerActions::new().group(ComposerActionGroup::new().align(ActionAlign::End).child(
        ComposerSubmit::new(&draft, Button::new("send").size(ButtonSize::Icon).icon(IconName::ArrowUp)))))"#,
    ),
    Block::Text(
        "Submission does not clear the message automatically. `set_value` replaces the draft without calling `on_value_change` and starts a new undo history.",
    ),
    Block::H3("Submission and custom controls"),
    Block::Text(
        "Set `submit_disabled` on `Composer` while sending or whenever your application cannot accept the message. It blocks both Enter and the submit button while leaving the draft editable. Use `disabled` to disable the input as well, or `read_only` to keep text selectable without allowing edits or submission.",
    ),
    Block::Code(
        r#"Composer::new(&draft).submit_disabled(sending).allow_empty(!attachments.is_empty()).on_submit(handle_send)"#,
    ),
    Block::Text(
        "`allow_empty` lets you send an attachment without text. `ComposerSubmit` takes the `Button` to show; choose its label, icon, size and variant. Its own `disabled` only controls that button. For custom controls, `ComposerState` exposes `value`, `is_empty`, `can_submit`, `submit`, `insert_trigger` and `reset`.",
    ),
    Block::H3("Input size"),
    Block::Text(
        "Set row limits on `Composer`. By default the input starts at two rows and grows to eight; longer drafts scroll while the controls stay visible. The maximum also stays within half the window height. `padding` and `radius` are the `--composer-padding` and `--composer-radius` variables.",
    ),
    Block::Code(r#"Composer::new(&draft).min_rows(3).max_rows(6)"#),
    Block::H3("Controls beside a short message"),
    Block::Text(
        "Set `layout(ComposerLayout::Adaptive)` to place controls beside a one-line draft. When text wraps or you add a line break, the input takes the full width and the controls move below it. The adaptive layout starts at one visible row; `min_rows` above one keeps the controls below.",
    ),
    Block::Preview(Preview {
        id: "composer-adaptive",
        width: WIDTH,
        code: r#"Composer::new(&draft)
    .layout(ComposerLayout::Adaptive)
    .on_submit(send_and_clear)
    .input(ComposerInput::new().accessibility_label("Message").placeholder("Write a message…"))
    .actions(ComposerActions::new()
        .group(ComposerActionGroup::new().child(
            Button::new("attach").size(ButtonSize::Icon).variant(ButtonVariant::Ghost)
                .icon(IconName::Plus).accessibility_label("Add an attachment")))
        .group(ComposerActionGroup::new().align(ActionAlign::End).child(
            ComposerSubmit::new(&draft, Button::new("send").size(ButtonSize::Icon).icon(IconName::ArrowUp)))))"#,
        render: |_, window, cx| {
            plain_example(
                "adaptive",
                ComposerLayout::Adaptive,
                false,
                IconName::Plus,
                "Add an attachment",
                window,
                cx,
            )
        },
    }),
    Block::Text("For plain text, use the same layout with `plain_text(true)`:"),
    Block::Preview(Preview {
        id: "composer-adaptive-textarea",
        width: WIDTH,
        code: r#"Composer::new(&draft)
    .layout(ComposerLayout::Adaptive)
    .input(ComposerInput::new().plain_text(true).accessibility_label("Plain message").placeholder("Write a message…"))
    .actions(/* same as above */)"#,
        render: |_, window, cx| {
            plain_example(
                "textarea",
                ComposerLayout::Adaptive,
                true,
                IconName::Plus,
                "Add an attachment",
                window,
                cx,
            )
        },
    }),
    Block::H2("Mentions and actions"),
    Block::Text("The same `Composer` composition supports mentions and slash actions."),
    Block::Preview(Preview {
        id: "composer-mentions",
        width: WIDTH,
        code: r#"let triggers = vec![
    ComposerTrigger::new("@", vec![
        ComposerItemValue::new("alex", "Alex Morgan").kind("person"),
        ComposerItemValue::new("sam", "Sam Rivera").kind("person"),
        ComposerItemValue::new("design", "Design team").kind("team"),
        ComposerItemValue::new("engineering", "Engineering team").kind("team"),
    ]),
    ComposerTrigger::new("/", vec![
        ComposerItemValue::new("summarize", "Summarize").item_type(ComposerItemType::Action),
        ComposerItemValue::new("rewrite", "Rewrite").item_type(ComposerItemType::Action),
    ]),
];
Composer::new(&draft)
    .triggers(triggers)
    .on_submit(send_and_clear)
    .input(ComposerInput::new().accessibility_label("Message").placeholder("Write a message…"))
    .popup(ComposerPopup::new().list(ComposerList::new(|item, _, _, cx| {
        let icon = if item.item_type == ComposerItemType::Action { IconName::Sparkles }
            else if item.kind.as_deref() == Some("team") { IconName::UsersRound }
            else { IconName::UserRound };
        ComposerItem::new(item)
            .child(Icon::new(icon).size(16.).color(with_alpha(cx.theme().popover_foreground, 0.8)))
            .child(div().min_w_0().truncate().child(item.label.clone()))
    })))
    .actions(ComposerActions::new().group(send))"#,
        render: |_, window, cx| mention_example(false, window, cx),
    }),
    Block::Text(
        "Pass `triggers` to `Composer` and a `popup` with a `ComposerList`; the list renders one `ComposerItem` per matching item.",
    ),
    Block::Code(
        r#".popup(ComposerPopup::new().list(ComposerList::new(|item, _, _, _| {
    ComposerItem::new(item).child(item.label.clone())
})))"#,
    ),
    Block::Text(
        "Configure only the triggers you need. Queries can contain spaces: `@sam r` finds Sam Rivera. A space keeps the suggestions open only while a name continues past the word just typed, so `@sam ` still shows Sam Rivera, while `@sa ` and `@sam rivera ` close them. A space immediately after the trigger closes them too. By default, selecting an item inserts a token into the draft; it does not send the message or execute an action. Supply `on_action` to handle items with `ComposerItemType::Action` as commands: Composer removes the active query and calls your handler without inserting a token or submitting.",
    ),
    Block::Text(
        "To open a trigger from a button inside `ComposerActions`, call `ComposerState::insert_trigger(\"@\")`. The trigger is inserted at the caret and opens the same suggestions as typing it.",
    ),
    Block::H3("Token appearance"),
    Block::Text(
        "By default, selected mentions and actions appear as `text-primary font-medium` text with their trigger (`@Sam Rivera` or `/Summarize`). To change their appearance, render each selected token from `ComposerInput::render_token`. This example uses the same people, teams and actions, but gives them rounded chips with different icons.",
    ),
    Block::Preview(Preview {
        id: "composer-chips",
        width: WIDTH,
        code: r#"ComposerInput::new()
    .accessibility_label("Message")
    .placeholder("Write a message…")
    .render_token(|token, _, _| {
        let icon = if token.token_type == ComposerTokenType::Action { IconName::Sparkles }
            else if token.kind.as_deref() == Some("team") { IconName::UsersRound }
            else { IconName::UserRound };
        ComposerToken::new(token).variant(ComposerTokenVariant::Chip).icon(icon)
    })"#,
        render: |_, window, cx| mention_example(true, window, cx),
    }),
    Block::Text(
        "The selected item's `kind` reaches `render_token`, so a person and a team selected from the same `@` menu can use different icons. The draft keeps `token_type`, `kind`, `id`, `label`, `trigger`, and optional `data` and `text`; `composer_text(value)` returns the explicit `text` or defaults to text such as `@Sam Rivera`, even when a chip hides the trigger.",
    ),
    Block::H3("Custom filtering"),
    Block::Text(
        "The default filter ignores case and accents. Set a trigger's `filter` to customize matching. `coss_gpui::composer::filter` exposes `contains`, `starts_with` and `ends_with`.",
    ),
    Block::Preview(Preview {
        id: "composer-filter",
        width: WIDTH,
        code: r#"Composer::new(&draft)
    .triggers(vec![ComposerTrigger::new("@", people)
        .filter(|item, query| filter::starts_with(&item.label, query))])
    .input(ComposerInput::new().accessibility_label("Team message").placeholder("Mention a teammate…"))
    .popup(ComposerPopup::new().list(ComposerList::new(|item, _, _, cx| {
        ComposerItem::new(item).child(div().flex().flex_col().min_w_0()
            .child(div().truncate().child(item.label.clone()))
            .children(item.description.clone().map(|description| div().truncate()
                .text_xs().text_color(cx.theme().muted_foreground).child(description))))
    })))"#,
        render: |_, window, cx| {
            let state = draft("composer-filter-state", window, cx);
            let people = TEAMMATES
                .iter()
                .map(|(id, label, team)| ComposerItemValue::new(*id, *label).description(*team))
                .collect();
            Composer::new(&state)
                .triggers(vec![
                    ComposerTrigger::new("@", people)
                        .filter(|item, query| filter::starts_with(&item.label, query)),
                ])
                .on_submit(clear(&state))
                .input(
                    ComposerInput::new()
                        .accessibility_label("Team message")
                        .placeholder("Mention a teammate…"),
                )
                .popup(
                    ComposerPopup::new()
                        .list(ComposerList::new(|item, _, _, cx| person_item(item, cx))),
                )
                .actions(ComposerActions::new().group(submit("composer-filter-send", &state)))
                .into_any_element()
        },
    }),
    Block::H3("People and tags"),
    Block::Text("The grouped people-and-tags demo is listed under Not ported."),
    Block::H3("Emoji"),
    Block::Text(
        "Give an item `ComposerItemType::Text` to replace the query with its `text` as ordinary characters, instead of inserting a token. Typing `:thu` suggests 👍, and selecting it replaces `:thu` with the emoji and a space.",
    ),
    Block::Preview(Preview {
        id: "composer-emoji",
        width: WIDTH,
        code: r#"Composer::new(&draft)
    .on_query_change(move |query, _, cx| emoji.update(cx, |emoji, cx| {
        *emoji = match query { Some(query) if query.character == ":" => search_emoji(&query.text), _ => vec![] };
        cx.notify();
    }))
    .triggers(vec![ComposerTrigger::new(":", emoji.read(cx).clone()).prefiltered()])
    .input(ComposerInput::new().accessibility_label("Message").placeholder("Type :thu for 👍"))
    .popup(ComposerPopup::new().list(ComposerList::new(|item, _, _, cx| {
        ComposerItem::new(item)
            .child(div().flex_none().text_xl().line_height(px(20.)).child(item.text.clone().unwrap_or_default()))
            .child(div().truncate().text_color(cx.theme().muted_foreground).child(format!(":{}:", item.label)))
    })))"#,
        render: |_, window, cx| {
            let state = draft("composer-emoji-state", window, cx);
            let notice = notice("composer-emoji-notice", window, cx);
            let emoji: Entity<Vec<ComposerItemValue>> =
                window.use_keyed_state("composer-emoji-items", cx, |_, _| Vec::new());
            let items = emoji.read(cx).clone();
            col(12.)
                .w_full()
                .child(
                    Composer::new(&state)
                        .on_query_change(move |query, _, cx| {
                            let next = match query {
                                Some(query) if query.character.as_ref() == ":" => {
                                    search_emoji(&query.text)
                                }
                                _ => Vec::new(),
                            };
                            emoji.update(cx, |emoji, cx| {
                                *emoji = next;
                                cx.notify();
                            });
                        })
                        .triggers(vec![ComposerTrigger::new(":", items).prefiltered()])
                        .on_submit(send_and_clear(&state, &notice))
                        .input(
                            ComposerInput::new()
                                .accessibility_label("Message")
                                .placeholder("Type :thu for 👍"),
                        )
                        .popup(
                            ComposerPopup::new().list(ComposerList::new(|item, _, _, cx| {
                                ComposerItem::new(item)
                                    .child(
                                        div()
                                            .flex_none()
                                            .text_size(px(20.))
                                            .line_height(px(20.))
                                            .child(item.text.clone().unwrap_or_default()),
                                    )
                                    .child(
                                        div()
                                            .truncate()
                                            .text_color(cx.theme().muted_foreground)
                                            .child(format!(":{}:", item.label)),
                                    )
                            })),
                        )
                        .actions(
                            ComposerActions::new().group(submit("composer-emoji-send", &state)),
                        ),
                )
                .child(notice_text(&notice, cx))
                .into_any_element()
        },
    }),
    Block::Text(
        "The Composer doesn't ship emoji data. The demo passes a curated list of about 140 common emoji and ranks matches in `on_query_change`: shortcode prefixes first, then keyword prefixes, then substrings, up to eight results. Queries shorter than two characters return no items, so the popup stays closed. Because `:` opens only after a space or at the start of the draft, times such as `10:30` and URLs such as `https://` never open it.",
    ),
    Block::H3("Async results"),
    Block::Text(
        "Fetch results in response to `on_query_change`. Use `prefiltered()` for prefiltered results and `items_for` to identify their query text. A completed query with no matches closes the popup by default; `show_empty(true)` keeps it open. While a trigger's `status` is `Loading`, the popup stays open and can show a `ComposerStatus`.",
    ),
    Block::Preview(Preview {
        id: "composer-async",
        width: WIDTH,
        code: r#"Composer::new(&draft)
    .on_query_change(move |query, _, cx| search.update(cx, |search, cx| search.search(query.map(|q| q.text.clone()), cx)))
    .triggers(vec![ComposerTrigger::new("@", items).items_for(results_for).prefiltered().status(status)])
    .input(ComposerInput::new().accessibility_label("Message").placeholder("Mention someone…"))
    .popup(ComposerPopup::new()
        .child(ComposerStatus::new().child(div().flex().items_center().justify_between().gap(px(8.))
            .child("Searching...").child(Spinner::new().size(16.))))   // only while loading
        .list(ComposerList::new(|item, _, _, cx| person_item(item, cx))))"#,
        render: |_, window, cx| {
            let state = draft("composer-async-state", window, cx);
            let search: Entity<AsyncPeople> =
                window.use_keyed_state("composer-async-search", cx, |_, _| AsyncPeople::default());
            let people = search.read(cx);
            let trigger = ComposerTrigger::new("@", people.items.clone())
                .items_for(people.results_for.clone())
                .prefiltered()
                .status(people.status);
            let loading = people.status == TriggerStatus::Loading;
            let muted = cx.theme().muted_foreground;
            let popup = ComposerPopup::new();
            let popup = if loading {
                popup.child(
                    ComposerStatus::new().child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .gap(px(8.))
                            .text_color(muted)
                            .child("Searching...")
                            .child(Spinner::new().size(16.)),
                    ),
                )
            } else {
                popup
            };
            col(12.)
                .w_full()
                .child(
                    Composer::new(&state)
                        .on_query_change(move |query, _, cx| {
                            let text = query.map(|query| query.text.clone());
                            search.update(cx, |search, cx| search.search(text, cx));
                        })
                        .triggers(vec![trigger])
                        .on_submit(clear(&state))
                        .input(
                            ComposerInput::new()
                                .accessibility_label("Message")
                                .placeholder("Mention someone…"),
                        )
                        .popup(
                            popup.list(ComposerList::new(|item, _, _, cx| person_item(item, cx))),
                        )
                        .actions(
                            ComposerActions::new().group(submit("composer-async-send", &state)),
                        ),
                )
                .child(
                    div()
                        .text_size(px(14.))
                        .line_height(px(20.))
                        .text_color(muted)
                        .child("Search by name or team. Try @design, or @zz for no menu."),
                )
                .into_any_element()
        },
    }),
    Block::H3("Keyboard shortcuts"),
    Block::Text(
        "While suggestions are open, ↑ and ↓ navigate, Enter selects, Escape dismisses, and Tab moves focus normally. Shift+Enter dismisses suggestions and inserts a line break. Otherwise, Enter submits and Shift+Enter inserts a line break. Set `submit_on_enter(SubmitOnEnter::Never)` to let Enter insert a line break; `Desktop` behaves like `Always` on desktop.",
    ),
    Block::H2("API Reference"),
    Block::H3("Composer"),
    Block::Table {
        head: &["Method", "Type", "Default", "Description"],
        rows: &[
            &[
                "new",
                "&Entity<ComposerState>",
                "—",
                "The draft and editor; create with `ComposerState::new`",
            ],
            &[
                "on_submit",
                "Fn(&ComposerValue, &mut Window, &mut App)",
                "—",
                "Receives the draft when submission is allowed; does not clear it",
            ],
            &[
                "on_value_change",
                "Fn(&ComposerValue, ComposerChangeReason, …)",
                "—",
                "Called with the next draft and the change reason",
            ],
            &[
                "triggers",
                "Vec<ComposerTrigger>",
                "[]",
                "Suggestion sources; ignored with `plain_text`",
            ],
            &[
                "on_query_change",
                "Fn(Option<&ComposerQuery>, …)",
                "—",
                "Active suggestion query",
            ],
            &[
                "on_action",
                "Fn(&ComposerItemValue, &ComposerQuery, …)",
                "—",
                "Removes the query and reports an action selection",
            ],
            &[
                "submit_on_empty_suggestions",
                "bool",
                "false",
                "Enter follows the submission policy when the open popup has no selectable results",
            ],
            &[
                "submit_on_enter",
                "SubmitOnEnter",
                "Always",
                "Always, Desktop or Never",
            ],
            &["layout", "ComposerLayout", "Stacked", "Stacked or Adaptive"],
            &[
                "disabled",
                "bool",
                "false",
                "Disables editing, suggestions and submission",
            ],
            &[
                "read_only",
                "bool",
                "false",
                "Allows selection and copying, but prevents editing and submission",
            ],
            &[
                "submit_disabled",
                "bool",
                "false",
                "Blocks all submission while allowing editing",
            ],
            &[
                "allow_empty",
                "bool",
                "false",
                "Allows submission without text",
            ],
            &[
                "min_rows / max_rows",
                "usize",
                "2 (1 adaptive) / 8",
                "`--composer-min-rows` and `--composer-max-rows`",
            ],
            &[
                "padding",
                "f32",
                "8",
                "`--composer-padding`: top content and bottom control spacing",
            ],
            &[
                "radius",
                "f32",
                "14",
                "`--composer-radius`: outer radius of the frame",
            ],
            &[
                "adaptive_padding_x",
                "f32",
                "7",
                "Horizontal padding of the one-line adaptive layout",
            ],
            &[
                "disabled_opacity",
                "f32",
                "0.64",
                "`data-disabled:opacity-*`",
            ],
            &[
                "invalid",
                "bool",
                "false",
                "aria-invalid: red border and ring",
            ],
            &[
                "input / popup / actions",
                "ComposerInput / ComposerPopup / ComposerActions",
                "—",
                "The parts",
            ],
        ],
    },
    Block::H3("ComposerState"),
    Block::Table {
        head: &["Method", "Description"],
        rows: &[
            &[
                "value / text / is_empty",
                "Current draft, its text (`getComposerText`) and whether it is empty",
            ],
            &[
                "set_value / clear",
                "Replace the draft (the controlled `value`) without `on_value_change`",
            ],
            &["default_value", "Initial draft, restored by `reset`"],
            &[
                "can_submit / submit",
                "Shared submission policy and request",
            ],
            &[
                "insert_trigger",
                "Inserts a configured trigger at the caret and opens its suggestions",
            ],
            &[
                "reset",
                "Restores the default draft and reports `ComposerChangeReason::Reset`",
            ],
            &[
                "focus / focus_handle / input",
                "Focus and the underlying `TextareaState`",
            ],
            &["status", "Active trigger's loading state"],
        ],
    },
    Block::H3("ComposerInput"),
    Block::Table {
        head: &["Method", "Type", "Default", "Description"],
        rows: &[
            &[
                "placeholder",
                "SharedString",
                "—",
                "Placeholder for the input",
            ],
            &[
                "accessibility_label",
                "SharedString",
                "placeholder",
                "Accessible name",
            ],
            &[
                "plain_text",
                "bool",
                "false",
                "Plain text (the rendered textarea): no triggers or tokens",
            ],
            &[
                "render_token",
                "Fn(&ComposerTokenPart, …) -> impl IntoElement",
                "ComposerToken",
                "Renders each selected token",
            ],
            &[
                "padding_x",
                "f32",
                "11",
                "Horizontal padding of the stacked input",
            ],
        ],
    },
    Block::H3("ComposerToken"),
    Block::Table {
        head: &["Method", "Type", "Default", "Description"],
        rows: &[
            &["new", "&ComposerTokenPart", "required", "Selected token"],
            &[
                "variant",
                "ComposerTokenVariant",
                "Default",
                "Text with trigger, or rounded chip without a visible trigger",
            ],
            &["icon", "IconName", "—", "Optional icon in the chip variant"],
            &[
                "label",
                "SharedString",
                "token label",
                "Overrides the visible label",
            ],
        ],
    },
    Block::H3("ComposerActions and ComposerActionGroup"),
    Block::Table {
        head: &["Method", "Type", "Default", "Description"],
        rows: &[
            &[
                "ComposerActions::group",
                "ComposerActionGroup",
                "—",
                "Leading and trailing groups",
            ],
            &[
                "ComposerActions::margin_x",
                "f32",
                "7",
                "Horizontal margin of the row",
            ],
            &[
                "ComposerActionGroup::align",
                "ActionAlign",
                "Start",
                "Leading or trailing side",
            ],
            &[
                "ComposerActionGroup::margin",
                "f32",
                "8",
                "Gap to the input in the one-line adaptive layout",
            ],
        ],
    },
    Block::H3("ComposerSubmit"),
    Block::Table {
        head: &["Method", "Type", "Default", "Description"],
        rows: &[
            &[
                "new",
                "&Entity<ComposerState>, Button",
                "—",
                "The button to show; its click requests submission",
            ],
            &[
                "disabled",
                "bool",
                "!can_submit",
                "Overrides this button's disabled state only",
            ],
        ],
    },
    Block::H3("ComposerPopup, ComposerList, ComposerItem, ComposerStatus"),
    Block::Table {
        head: &["Part", "Description"],
        rows: &[
            &[
                "ComposerPopup",
                "Above the frame (`side=\"top\" align=\"start\" sideOffset={4}`), frame width; `child` adds content before the list",
            ],
            &[
                "ComposerList::new",
                "Renderer called for each current suggestion; scrolls past 256 px",
            ],
            &[
                "ComposerItem::new",
                "A result row; highlighted by keyboard and pointer, selected by Enter or click",
            ],
            &[
                "ComposerStatus",
                "A status message inside the popup, such as loading feedback",
            ],
        ],
    },
    Block::H2("Not ported"),
    Block::Bullets(&[
        "\"People and tags\" (p-composer-13): grouped lists with headers, tag rows that mention several people, and Shift+Enter or Shift+click to keep the list open need input key handlers that run before the Composer's; the Rust API does not expose them yet.",
        "\"In a drawer\" (p-composer-3): Drawer is not ported yet.",
        "\"Inside another form\": GPUI has no forms; `name`, native validation and form reset do not apply. Use `on_submit` and `reset`.",
        "Structured copy and paste (`application/x-coss-composer`): copying a token gives its plain text only, and pasting never creates tokens.",
        "A chip at the end of a line does not break across lines (`box-decoration-clone`); tokens are atomic inline elements in `gpui-base`.",
        "Inserting a suggestion is two undo steps (the token and the space after it); the original records one.",
        "The screen-reader announcement of the result count (`getSuggestionsAnnouncement`).",
        "`submit_on_enter(Desktop)` cannot detect touch input and behaves like `Always`.",
    ]),
];

const EMOJI: &[(&str, &str, &[&str])] = &[
    ("👍", "thumbsup", &["+1", "like", "yes"]),
    ("👎", "thumbsdown", &["-1", "dislike", "no"]),
    ("❤️", "heart", &["love", "like", "red"]),
    ("😂", "joy", &["laugh", "lol", "tears"]),
    ("😮", "open_mouth", &["wow", "surprise"]),
    ("👏", "clap", &["applause", "bravo"]),
    ("🎉", "tada", &["party", "celebrate"]),
    ("😀", "grinning", &["smile", "happy"]),
    ("😃", "smiley", &["smile", "happy", "joy"]),
    ("😄", "smile", &["happy", "joy", "laugh"]),
    ("😁", "grin", &["smile", "teeth"]),
    ("😆", "laughing", &["lol", "happy"]),
    ("😅", "sweat_smile", &["relief", "phew"]),
    ("🤣", "rofl", &["laugh", "lol", "floor"]),
    ("🙂", "slightly_smiling_face", &["smile"]),
    ("🙃", "upside_down_face", &["silly"]),
    ("😉", "wink", &["flirt", "joke"]),
    ("😊", "blush", &["smile", "shy", "happy"]),
    ("😇", "innocent", &["angel", "halo"]),
    ("🥰", "smiling_face_with_hearts", &["love"]),
    ("😍", "heart_eyes", &["love", "crush"]),
    ("🤩", "star_struck", &["wow", "amazing"]),
    ("😘", "kissing_heart", &["kiss", "love"]),
    ("😋", "yum", &["tasty", "delicious"]),
    ("😛", "stuck_out_tongue", &["tongue"]),
    ("🤪", "zany_face", &["crazy", "goofy"]),
    ("🤗", "hugs", &["hug", "embrace"]),
    ("🤫", "shushing_face", &["quiet", "shh"]),
    ("🤔", "thinking", &["hmm", "think"]),
    ("🤨", "raised_eyebrow", &["suspicious"]),
    ("😐", "neutral_face", &["meh"]),
    ("😏", "smirk", &["smug", "sly"]),
    ("😒", "unamused", &["meh", "annoyed"]),
    ("🙄", "roll_eyes", &["eyeroll", "whatever"]),
    ("😬", "grimacing", &["awkward", "eek"]),
    ("😌", "relieved", &["calm", "peace"]),
    ("😔", "pensive", &["sad", "thoughtful"]),
    ("😴", "sleeping", &["zzz", "tired"]),
    ("😷", "mask", &["sick", "ill"]),
    ("🤯", "exploding_head", &["mind_blown"]),
    ("🥳", "partying_face", &["party", "birthday"]),
    ("😎", "sunglasses", &["cool"]),
    ("🤓", "nerd_face", &["geek", "glasses"]),
    ("😕", "confused", &["unsure"]),
    ("😟", "worried", &["nervous", "concern"]),
    ("😲", "astonished", &["shocked", "wow"]),
    ("😳", "flushed", &["embarrassed"]),
    ("🥺", "pleading_face", &["please", "puppy"]),
    ("😢", "cry", &["sad", "tear"]),
    ("😭", "sob", &["cry", "sad", "tears"]),
    ("😱", "scream", &["fear", "shocked"]),
    ("😤", "triumph", &["huff", "proud"]),
    ("😡", "rage", &["angry", "mad"]),
    ("😠", "angry", &["mad", "annoyed"]),
    ("💀", "skull", &["dead", "lol"]),
    ("💩", "poop", &["poo", "crap"]),
    ("👻", "ghost", &["boo", "halloween"]),
    ("🤖", "robot", &["bot", "ai"]),
    ("👋", "wave", &["hello", "hi", "bye"]),
    ("✋", "raised_hand", &["high_five", "stop"]),
    ("👌", "ok_hand", &["ok", "perfect"]),
    ("✌️", "v", &["peace", "victory"]),
    ("🤞", "crossed_fingers", &["luck", "hope"]),
    ("🤘", "metal", &["rock", "horns"]),
    ("👈", "point_left", &["left"]),
    ("👉", "point_right", &["right"]),
    ("👆", "point_up_2", &["up", "this"]),
    ("👇", "point_down", &["down"]),
    ("✊", "fist", &["power", "solidarity"]),
    ("👊", "punch", &["fist_bump", "bro"]),
    ("🙌", "raised_hands", &["hooray", "yay"]),
    ("🤝", "handshake", &["deal", "agree"]),
    ("🙏", "pray", &["please", "thanks"]),
    ("💪", "muscle", &["strong", "flex"]),
    ("👀", "eyes", &["look", "see", "watch"]),
    ("🧠", "brain", &["smart", "think"]),
    ("🫡", "saluting_face", &["salute", "yes"]),
    ("🫶", "heart_hands", &["love", "thanks"]),
    ("💛", "yellow_heart", &["love"]),
    ("💚", "green_heart", &["love"]),
    ("💙", "blue_heart", &["love"]),
    ("💜", "purple_heart", &["love"]),
    ("💔", "broken_heart", &["sad", "heartbreak"]),
    ("💕", "two_hearts", &["love"]),
    ("💯", "100", &["hundred", "perfect", "score"]),
    ("🔥", "fire", &["lit", "hot", "flame"]),
    ("✨", "sparkles", &["shiny", "new", "magic"]),
    ("⭐", "star", &["favorite"]),
    ("⚡", "zap", &["lightning", "fast"]),
    ("💥", "boom", &["explode", "collision"]),
    ("💬", "speech_balloon", &["comment", "chat"]),
    ("💡", "bulb", &["idea", "light"]),
    ("🚀", "rocket", &["ship", "launch"]),
    ("🎯", "dart", &["target", "goal"]),
    ("🏆", "trophy", &["win", "award"]),
    ("🎁", "gift", &["present", "birthday"]),
    ("🎂", "birthday", &["cake", "party"]),
    ("🍕", "pizza", &["food"]),
    ("🍔", "hamburger", &["burger", "food"]),
    ("🍿", "popcorn", &["movie", "snack"]),
    ("🍪", "cookie", &["sweet", "snack"]),
    ("☕", "coffee", &["cafe", "espresso"]),
    ("🍺", "beer", &["drink", "cheers"]),
    ("🥂", "clinking_glasses", &["cheers"]),
    ("🐶", "dog", &["puppy", "pet"]),
    ("🐱", "cat", &["kitten", "pet"]),
    ("🦄", "unicorn", &["magic"]),
    ("🐛", "bug", &["insect", "issue"]),
    ("🙈", "see_no_evil", &["monkey", "oops"]),
    ("🌈", "rainbow", &["pride"]),
    ("☀️", "sunny", &["sun", "weather"]),
    ("❄️", "snowflake", &["cold", "winter"]),
    ("🌱", "seedling", &["plant", "grow"]),
    ("✅", "white_check_mark", &["done", "yes"]),
    ("❌", "x", &["no", "cross", "wrong"]),
    ("⚠️", "warning", &["caution", "alert"]),
    ("❓", "question", &["what", "help"]),
    ("❗", "exclamation", &["important"]),
    ("🚧", "construction", &["wip", "work"]),
    ("🚨", "rotating_light", &["alert", "siren"]),
    ("📌", "pushpin", &["pin", "location"]),
    ("📅", "date", &["calendar", "schedule"]),
    ("📝", "memo", &["note", "write"]),
    ("📈", "chart_with_upwards_trend", &["up"]),
    ("📉", "chart_with_downwards_trend", &["down"]),
    ("💻", "computer", &["laptop", "code"]),
    ("📱", "iphone", &["phone", "mobile"]),
    ("🔒", "lock", &["secure", "private"]),
    ("🔑", "key", &["password", "access"]),
    ("🔗", "link", &["url", "chain"]),
    ("🔔", "bell", &["notification"]),
    ("📣", "mega", &["announcement"]),
    ("🏠", "house", &["home"]),
    ("✈️", "airplane", &["travel", "flight"]),
    ("👑", "crown", &["king", "queen"]),
    ("🎵", "musical_note", &["music", "song"]),
    ("🎮", "video_game", &["game", "play"]),
];
