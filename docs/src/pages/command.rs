//! Página Command — mesmo roteiro de coss.com/ui/docs/components/command
//! (`apps/ui/content/docs/components/command.mdx`), com o exemplo portado do
//! particle `p-command-1`.
//!
//! Classes do particle e onde estão:
//!
//! | Classe | Aqui |
//! |---|---|
//! | `flex-1` (rótulo do item) | o conteúdo padrão do `CommandItem` |
//! | `flex items-center gap-4` (os grupos do rodapé à esquerda) | `hint_row` com `gap` 16 |
//! | `flex items-center gap-2` (cada dica do rodapé) | `hint` com `gap` 8 |

use coss_gpui::kit::{
    AnyElement, App, IntoElement, ParentElement as _, Styled as _, Window, div, px,
};
use coss_gpui::{
    Button, ButtonSize, ButtonVariant, Command, CommandDialog, CommandDialogHandle,
    CommandDialogPopup, CommandDialogTrigger, CommandFooter, CommandGroup, CommandItem,
    CommandState, IconName, Kbd, KbdGroup,
};

use crate::page::{Block, Preview};

const SUGGESTIONS: &[(&str, &str, &str)] = &[
    ("linear", "Linear", "⌘L"),
    ("figma", "Figma", "⌘F"),
    ("slack", "Slack", "⌘S"),
    ("youtube", "YouTube", "⌘Y"),
    ("raycast", "Raycast", "⌘R"),
];

const COMMANDS: &[(&str, &str, &str)] = &[
    ("clipboard-history", "Clipboard History", "⌘⇧C"),
    ("import-extension", "Import Extension", "⌘I"),
    ("create-snippet", "Create Snippet", "⌘N"),
    ("system-preferences", "System Preferences", "⌘,"),
    ("window-management", "Window Management", "⌘⇧W"),
];

fn group(
    label: &'static str,
    items: &[(&'static str, &'static str, &'static str)],
) -> CommandGroup {
    // Um `CommandSeparator` depois de cada grupo (o do fim não aparece).
    CommandGroup::new(
        label,
        items
            .iter()
            .map(|(value, label, shortcut)| CommandItem::new(*value, *label).detail(*shortcut)),
    )
    .separator(true)
}

/// `<div className="flex items-center gap-2">` com a tecla e o texto.
fn hint(key: impl IntoElement, text: &'static str) -> AnyElement {
    div()
        .flex()
        .items_center()
        .gap(px(8.))
        .child(key)
        .child(text)
        .into_any_element()
}

/// `p-command-1`.
fn hero(window: &mut Window, cx: &mut App) -> AnyElement {
    let dialog = CommandDialogHandle::new("command-hero-dialog", window, cx);
    crate::pages::dialog::open_on_start("command-hero-dialog", &dialog, window, cx);
    // `useEffect`: ⌘J (Ctrl+J) abre e fecha, de qualquer lugar.
    let toggle = dialog.clone();
    window.use_keyed_state("command-hero-keys", cx, move |_, cx| {
        cx.observe_keystrokes(move |_, event, window, cx| {
            let keys = &event.keystroke;
            if keys.key == "j" && (keys.modifiers.platform || keys.modifiers.control) {
                if toggle.is_open(cx) {
                    toggle.close(window, cx);
                } else {
                    toggle.open(window, cx);
                }
            }
        })
    });
    CommandDialog::new(&dialog)
        .child(CommandDialogTrigger::new(
            &dialog,
            Button::new("command-hero-trigger")
                .variant(ButtonVariant::Outline)
                .label("Open Command Palette")
                .child(KbdGroup::new().key(Kbd::new("⌘")).key(Kbd::new("J"))),
        ))
        .popup(|dialog, window, cx| {
            let state = window.use_keyed_state("command-hero-state", cx, |window, cx| {
                CommandState::new(window, cx, |input| {
                    input.placeholder("Search for apps and commands...")
                })
            });
            let close = dialog.clone();
            CommandDialogPopup::new()
                .accessibility_label("Command palette")
                .child(
                    Command::new("command-hero", &state)
                        .groups([
                            group("Suggestions", SUGGESTIONS),
                            group("Commands", COMMANDS),
                        ])
                        .empty("No results found.")
                        .on_select(move |_, window, cx| close.close(window, cx))
                        .footer(
                            CommandFooter::new()
                                .child(
                                    // `flex items-center gap-4`
                                    div()
                                        .flex()
                                        .items_center()
                                        .gap(px(16.))
                                        .child(hint(
                                            KbdGroup::new()
                                                .key(Kbd::icon(IconName::ArrowUp))
                                                .key(Kbd::icon(IconName::ArrowDown)),
                                            "Navigate",
                                        ))
                                        .child(hint(Kbd::icon(IconName::CornerDownLeft), "Open")),
                                )
                                .child(hint(Kbd::new("Esc"), "Close")),
                        ),
                )
        })
        .into_any_element()
}

/// Passos na mesma janela, com altura fixa e mil linhas.
fn steps(window: &mut Window, cx: &mut App) -> AnyElement {
    let dialog = CommandDialogHandle::new("command-steps-dialog", window, cx);
    crate::pages::dialog::open_on_start("command-steps-dialog", &dialog, window, cx);
    CommandDialog::new(&dialog)
        .child(CommandDialogTrigger::new(
            &dialog,
            Button::new("command-steps-trigger")
                .variant(ButtonVariant::Outline)
                .label("New Conversation"),
        ))
        .popup(|_, window, cx| {
            let step = window.use_keyed_state("command-steps-step", cx, |_, _| false);
            let state = window.use_keyed_state("command-steps-state", cx, |window, cx| {
                CommandState::new(window, cx, |input| input.placeholder("Type here..."))
            });
            let cloning = *step.read(cx);
            let command = Command::new("command-steps", &state).max_length(300);
            let go = move |cloning: bool, window: &mut Window, cx: &mut App| {
                step.update(cx, |step, _| *step = cloning);
                state.update(cx, |state, cx| {
                    state.set_value("", window, cx);
                    state.focus(window, cx);
                });
            };
            let command = if cloning {
                let back = go.clone();
                command
                    .start_button(IconName::ArrowLeft, "Back", move |window, cx| {
                        back(false, window, cx)
                    })
                    .empty("Type the address of the repository.")
                    .footer(
                        CommandFooter::new()
                            .action(
                                Button::new("command-steps-back")
                                    .size(ButtonSize::Xs)
                                    .variant(ButtonVariant::Ghost)
                                    .label("Back")
                                    .on_click(move |_, window, cx| go(false, window, cx)),
                            )
                            .child(hint(Kbd::icon(IconName::CornerDownLeft), "Clone")),
                    )
            } else {
                command
                    .items((1..=1000).map(|ix| {
                        CommandItem::new(format!("project-{ix}"), format!("Project {ix}"))
                    }))
                    .empty("No projects found.")
                    .on_select(move |_, window, cx| go(true, window, cx))
                    .footer(
                        CommandFooter::new()
                            .child(hint(Kbd::icon(IconName::CornerDownLeft), "Choose")),
                    )
            };
            CommandDialogPopup::new()
                .accessibility_label("New conversation")
                .height(420.) // gpui: h-105, o máximo do popup
                .child(command)
        })
        .into_any_element()
}

pub const BLOCKS: &[Block] = &[
    Block::Title {
        title: "Command",
        description: "A command palette component built with Dialog and Autocomplete for searching and executing commands.",
    },
    Block::Preview(Preview {
        id: "command-hero",
        width: None,
        code: r#"let dialog = CommandDialogHandle::new("command", window, cx);
// ⌘J / Ctrl+J toggles the palette (`useEffect` keydown listener).
CommandDialog::new(&dialog)
    .child(CommandDialogTrigger::new(
        &dialog,
        Button::new("trigger")
            .variant(ButtonVariant::Outline)
            .label("Open Command Palette")
            .child(KbdGroup::new().key(Kbd::new("⌘")).key(Kbd::new("J"))),
    ))
    .popup(|dialog, window, cx| {
        let state = window.use_keyed_state("command-state", cx, |window, cx| {
            CommandState::new(window, cx, |input| {
                input.placeholder("Search for apps and commands...")
            })
        });
        let close = dialog.clone();
        CommandDialogPopup::new()
            .accessibility_label("Command palette")
            .child(
                Command::new("command", &state)
                    .groups([
                        CommandGroup::new("Suggestions", suggestions).separator(true),
                        CommandGroup::new("Commands", commands).separator(true),
                    ])
                    .empty("No results found.")
                    .on_select(move |_, window, cx| close.close(window, cx))
                    .footer(
                        CommandFooter::new()
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap(px(16.))
                                    .child(hint(
                                        KbdGroup::new()
                                            .key(Kbd::icon(IconName::ArrowUp))
                                            .key(Kbd::icon(IconName::ArrowDown)),
                                        "Navigate",
                                    ))
                                    .child(hint(Kbd::icon(IconName::CornerDownLeft), "Open")),
                            )
                            .child(hint(Kbd::new("Esc"), "Close")),
                    ),
            )
    })"#,
        render: |_, window, cx| hero(window, cx),
    }),
    Block::H2("Installation"),
    Block::Text(
        "Part of `coss-gpui`; see the Button page for the dependency. Filtering, the highlighted item and the keyboard are the `Autocomplete` ones.",
    ),
    Block::H2("Usage"),
    Block::Code(
        "use coss_gpui::{Command, CommandDialog, CommandDialogHandle, CommandDialogPopup, CommandDialogTrigger, CommandItem, CommandState};",
    ),
    Block::Code(
        r#"let items = [
    CommandItem::new("linear", "Linear"),
    CommandItem::new("figma", "Figma"),
    CommandItem::new("slack", "Slack"),
];

CommandDialog::new(&dialog)
    .child(CommandDialogTrigger::new(&dialog, Button::new("open").variant(ButtonVariant::Outline).label("Open Command Palette")))
    .popup(move |_, window, cx| {
        let state = window.use_keyed_state("command", cx, |window, cx| {
            CommandState::new(window, cx, |input| input.placeholder("Search..."))
        });
        CommandDialogPopup::new().child(
            Command::new("command", &state).items(items.clone()).empty("No results found."),
        )
    })"#,
    ),
    Block::H2("API Reference"),
    Block::H3("Command"),
    Block::Text(
        "The root: the search input, the panel with the list (or the empty state) and the optional footer. An `Autocomplete` with `auto_highlight(AutoHighlight::Always)`, `keep_highlight(true)` and the list always open in place. `items`/`groups` take `CommandItem`s (`detail` is the `CommandShortcut`); `on_select` runs on click and on Enter with the item highlighted.",
    ),
    Block::H3("CommandDialog"),
    Block::Text("The `Dialog` root (`open`, `on_open_change`)."),
    Block::H3("CommandDialogTrigger"),
    Block::Text("The `DialogTrigger`: opens the command dialog."),
    Block::H3("CommandDialogPopup"),
    Block::Text(
        "The popup near the top of the window (`max-w-xl`, `max-h-105`), without the close button.",
    ),
    Block::H3("CommandFooter"),
    Block::Text("The footer under the panel, with hints."),
    Block::H3("CommandShortcut"),
    Block::Text("A keyboard shortcut, same classes as `MenuShortcut`."),
    Block::H2("Steps in the Same Window"),
    Block::Text(
        "Not in the coss ui examples. `CommandDialogPopup::height` keeps the popup at one height while the rows change, with the footer at the bottom. `start_addon` changes the icon of the field, and `start_button` makes it a button. `CommandFooter::action` takes a small button without making the footer taller. `max_length` limits the text, typed or pasted. Past 40 rows, only the ones on screen are built.",
    ),
    Block::Preview(Preview {
        id: "command-steps",
        width: None,
        code: r#"let step = window.use_keyed_state("step", cx, |_, _| false);
let state = window.use_keyed_state("command-state", cx, |window, cx| {
    CommandState::new(window, cx, |input| input.placeholder("Type here..."))
});
let cloning = *step.read(cx);
let go = move |cloning: bool, window: &mut Window, cx: &mut App| {
    step.update(cx, |step, _| *step = cloning);
    state.update(cx, |state, cx| {
        state.set_value("", window, cx);
        state.focus(window, cx);
    });
};
let command = Command::new("steps", &state).max_length(300);
let command = if cloning {
    command
        .start_button(IconName::ArrowLeft, "Back", back)
        .empty("Type the address of the repository.")
        .footer(
            CommandFooter::new()
                .action(Button::new("back").size(ButtonSize::Xs).variant(ButtonVariant::Ghost).label("Back"))
                .child(hint(Kbd::icon(IconName::CornerDownLeft), "Clone")),
        )
} else {
    command
        .items(projects) // 1,000 of them: only the rows on screen are built
        .empty("No projects found.")
        .on_select(move |_, window, cx| go(true, window, cx))
        .footer(CommandFooter::new().child(hint(Kbd::icon(IconName::CornerDownLeft), "Choose")))
};
CommandDialogPopup::new()
    .height(420.) // gpui: h-105
    .child(command)"#,
        render: |_, window, cx| steps(window, cx),
    }),
    Block::H2("Not ported"),
    Block::Bullets(&[
        "Free composition of the parts (`CommandInput`, `CommandPanel`, `CommandList`, `CommandFooter` as children of `Command`): `Command` lays them out in the order of the example (input, panel with the empty state and the list, footer).",
        "The open and close scale (`data-starting-style:scale-98`) and the nested-dialog offset: only the opacity animates, as in Dialog.",
    ]),
];
