//! Command — `apps/ui/registry/default/ui/command.tsx` do coss ui: a paleta
//! de comandos, um [`crate::Autocomplete`] sempre aberto com a lista no lugar
//! (`inline`), dentro de um [`crate::Dialog`] no alto da janela.
//!
//! | Parte do coss | Peça portada usada |
//! |---|---|
//! | `CommandDialog`, `CommandDialogTrigger`, `CommandCreateHandle` (`Dialog.Root`, `Dialog.Trigger`, `createHandle`) | [`CommandDialog`] = [`crate::Dialog`], [`CommandDialogTrigger`] = [`crate::DialogTrigger`], [`CommandDialogHandle`] = [`crate::DialogHandle`] |
//! | `CommandDialogBackdrop` (`fixed inset-0 z-50 bg-black/32 backdrop-blur-sm transition-all duration-200 data-ending-style:opacity-0 data-starting-style:opacity-0 supports-[-webkit-touch-callout:none]:absolute`) | o fundo do [`crate::Dialog`] (as mesmas classes) |
//! | `Command` (`Autocomplete autoHighlight="always" inline keepHighlight open`) | [`crate::Autocomplete`] com `AutoHighlight::Always`, `keep_highlight` e a lista no lugar |
//! | `CommandInput` (`AutocompleteInput autoFocus size="lg" startAddon={<SearchIcon />}`) | o campo do Autocomplete, tamanho `Lg`, ícone `Search`; o foco inicial do Dialog cai nele (o primeiro controle) |
//! | `CommandList`, `CommandEmpty`, `CommandItem`, `CommandSeparator`, `CommandGroup`, `CommandGroupLabel`, `CommandCollection` | as partes do Autocomplete com as classes abaixo |
//! | `CommandShortcut` (`ms-auto font-medium font-sans text-muted-foreground/72 text-xs tracking-widest`) | o `MenuShortcut` do [`crate::Menu`] (as mesmas classes) |
//! | `ArrowUpIcon`, `ArrowDownIcon`, `CornerDownLeftIcon` | [`crate::Icon`] num [`crate::Kbd`] |
//!
//! Classes por parte:
//!
//! | Classe | Aqui |
//! |---|---|
//! | viewport `fixed inset-0 z-50 flex flex-col items-center px-4 py-[max(--spacing(4),4vh)] sm:py-[10vh]` | `DialogPopup::top` (coluna no alto, `px` 16, `py` 10 % da altura, 4 % e no mínimo 16 abaixo de 640 px de largura) |
//! | popup `relative row-start-2 flex max-h-105 min-h-0 w-full min-w-0 max-w-xl flex-col rounded-2xl border bg-popover not-dark:bg-clip-padding text-popover-foreground shadow-lg/5` | [`POPUP_MAX_HEIGHT`] 420, [`POPUP_MAX_WIDTH`] 576; cantos, borda, fundo e sombra do [`crate::Dialog`] |
//! | `before:pointer-events-none before:absolute before:inset-0 before:rounded-[calc(var(--radius-2xl)-1px)] before:bg-muted/72 before:shadow-[0_1px_--theme(--color-black/4%)] dark:before:shadow-[0_-1px_--theme(--color-white/6%)]` | o reflexo do Dialog; o `bg-muted/72` em [`muted_overlay`] (veja abaixo) |
//! | `transition-[scale,opacity,translate] duration-200 ease-in-out data-ending-style:opacity-0 data-starting-style:opacity-0` | a opacidade do [`crate::Dialog`] |
//! | `**:data-[slot=scroll-area-viewport]:data-has-overflow-y:pe-1` | [`LIST_GUTTER`] 4 |
//! | `CommandInput` `px-2.5 py-1.5` | invólucro do campo, `px` 10 `py` 6 |
//! | `border-transparent! bg-transparent! shadow-none before:hidden has-focus-visible:ring-0` | o campo sem moldura (`Input::bare`) |
//! | `CommandList` `not-empty:scroll-py-2 not-empty:p-2` | `padding` 8 da lista |
//! | `CommandEmpty` `not-empty:py-6` | `empty_padding_y` 24 |
//! | `CommandItem` `py-1.5` | `item_padding_y` 6 |
//! | `CommandSeparator` `my-2` | `separator_margin` 8 |
//! | `CommandPanel` `relative -mx-px min-h-0 rounded-t-xl border border-b-0 bg-popover bg-clip-padding [clip-path:inset(0_1px)]` | [`panel`]: o fundo dentro da borda, a borda de cima com os cantos de 14 e os lados recortados |
//! | `not-has-[+[data-slot=command-footer]]:-mb-px not-has-[+[data-slot=command-footer]]:rounded-b-2xl not-has-[+[data-slot=command-footer]]:[clip-path:inset(0_1px_1px_1px_round_0_0_calc(var(--radius-2xl)-1px)_calc(var(--radius-2xl)-1px))]` | sem rodapé, o fundo vai até a borda de baixo com cantos de 15 |
//! | `shadow-xs/5` | o `clip-path` corta a sombra inteira (fica fora da caixa) |
//! | `before:pointer-events-none before:absolute before:inset-0 before:rounded-t-[calc(var(--radius-xl)-1px)]` (painel) | sem fundo nem sombra: não desenha |
//! | `**:data-[slot=scroll-area-scrollbar]:mt-2` | `ScrollArea::scrollbar_top(8.)` |
//! | `CommandFooter` `flex items-center justify-between gap-2 rounded-b-[calc(var(--radius-2xl)-1px)] border-t px-5 py-3 text-muted-foreground text-xs` | [`CommandFooter`] |
//!
//! O `bg-muted/72` do `::before` do popup fica por baixo do campo e do
//! painel (os dois têm `relative`: pintam depois do `::before`) e por cima do
//! rodapé (sem `relative`: pinta antes). O GPUI pinta na ordem da árvore, e
//! por isso a coluna é invertida: o rodapé vem primeiro na árvore e fica no pé,
//! depois o véu, depois o campo e o painel. Num grupo de Tab próprio, os botões
//! do rodapé ainda vêm depois do campo. O rodapé cresce com o que há nele; a
//! lista cede o espaço.
//!
//! Extensões: [`CommandDialogPopup::height`] (o `className="h-105"` de quem usa,
//! com o painel enchendo o meio), [`Command::start_button`] e
//! [`CommandFooter::action`].
//!
//! - Not ported: a escala de abrir e fechar (`data-ending-style:scale-98 data-starting-style:scale-98`) e o recuo dos Dialogs aninhados (`-translate-y-[calc(1.25rem*var(--nested-dialogs))] scale-[calc(1-0.1*var(--nested-dialogs))] opacity-[calc(1-0.1*var(--nested-dialogs))] data-nested:data-ending-style:translate-y-8 data-nested:data-starting-style:translate-y-8 data-nested-dialog-open:origin-top`): como no [`crate::Dialog`], só a opacidade anima.
//! - Not ported: `outline-none will-change-transform`: sem efeito no GPUI.
//! - Not ported: `portalProps`, `CommandDialogPortal`, `CommandDialogPrimitive`: o Dialog já pinta numa camada própria.
//! - As partes ficam na ordem do exemplo do coss (campo, painel com o vazio e a lista, rodapé): o Command as monta a partir das listas de itens, como o `Autocomplete`.
//!
//! ```ignore
//! let state = window.use_keyed_state("palette", cx, |window, cx| {
//!     CommandState::new(window, cx, |input| input.placeholder("Search for apps and commands..."))
//! });
//! CommandDialog::new(&handle)
//!     .child(CommandDialogTrigger::new(&handle, button))
//!     .popup(move |_, _, _| {
//!         CommandDialogPopup::new()
//!             .accessibility_label("Command palette")
//!             .child(Command::new("palette", &state).groups(groups).empty("No results found."))
//!     })
//! ```

use crate::autocomplete::{
    AutoHighlight, Autocomplete, AutocompleteFilter, AutocompleteGroup, AutocompleteItem,
    AutocompleteState, InlineList,
};
use crate::dialog::{Dialog, DialogHandle, DialogPopup, DialogTrigger};
use crate::icon::IconName;
use crate::input::InputSize;
use crate::kit::{
    AnyElement, App, ElementId, Entity, InteractiveElement as _, IntoElement, ParentElement,
    RenderOnce, SharedString, Styled, Window, div, prelude::FluentBuilder as _, px,
};
use crate::style::shadow_xs;
use crate::theme::{ActiveTheme, Theme, with_alpha};

/// `CommandDialog` (`Dialog.Root`).
pub type CommandDialog = Dialog;
/// `CommandDialogTrigger` (`Dialog.Trigger`).
pub type CommandDialogTrigger = DialogTrigger;
/// `CommandCreateHandle` (`Dialog.createHandle`).
pub type CommandDialogHandle = DialogHandle;
/// O texto da busca do [`Command`] (o estado do Autocomplete).
pub type CommandState = AutocompleteState;
/// `CommandItem`: `detail` é o atalho ([`CommandShortcut`]).
pub type CommandItem = AutocompleteItem;
/// `CommandGroup` com o `CommandGroupLabel` e a `CommandCollection`.
pub type CommandGroup = AutocompleteGroup;

/// `max-h-105`.
pub const POPUP_MAX_HEIGHT: f32 = 420.;
/// `max-w-xl`.
pub const POPUP_MAX_WIDTH: f32 = 576.;
/// `data-has-overflow-y:pe-1` na viewport da lista.
pub const LIST_GUTTER: f32 = 4.;
/// `rounded-2xl` do popup.
const RADIUS: f32 = 16.;
/// `rounded-t-xl` do painel.
const PANEL_RADIUS: f32 = 14.;
/// O `CommandInput`: `py-1.5` + `h-8.5` (`lg`) + `py-1.5`.
const HEADER_HEIGHT: f32 = 6. + 34. + 6.;
/// A linha do `CommandFooter`: o `Kbd` (`h-5`).
const FOOTER_ROW: f32 = 20.;

/// `CommandDialogPopup`: o popup do Dialog no alto, sem o X, com o
/// [`Command`] dentro.
pub struct CommandDialogPopup {
    label: Option<SharedString>,
    command: Option<Command>,
    height: Option<f32>,
}

impl Default for CommandDialogPopup {
    fn default() -> Self {
        Self::new()
    }
}

impl CommandDialogPopup {
    pub fn new() -> Self {
        Self {
            label: None,
            command: None,
            height: None,
        }
    }

    /// `aria-label` do Dialog.
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Altura fixa, em vez de seguir a lista até 420 px: o painel enche o meio e o
    /// rodapé fica no pé. Numa janela mais baixa, ela cede.
    pub fn height(mut self, height: f32) -> Self {
        self.height = Some(height);
        self
    }

    /// O [`Command`] do popup.
    pub fn child(mut self, command: Command) -> Self {
        self.command = Some(command);
        self
    }
}

impl From<CommandDialogPopup> for DialogPopup {
    fn from(popup: CommandDialogPopup) -> Self {
        // O popup do Dialog: rounded-2xl border bg-popover text-popover-foreground min-w-0 shadow-lg/5.
        let mut dialog = DialogPopup::new()
            // Viewport px-4 no alto; o fundo do Dialog (inset-0 bg-black/32).
            .top()
            .show_close_button(false)
            .max_w(px(POPUP_MAX_WIDTH)) // max-w-xl
            .max_h(px(POPUP_MAX_HEIGHT)); // max-h-105
        let height = popup.height;
        if let Some(height) = height {
            dialog = dialog.max_h(px(height));
        }
        if let Some(label) = popup.label {
            dialog = dialog.accessibility_label(label);
        }
        if let Some(mut command) = popup.command {
            command.in_dialog = true;
            command.height = height;
            dialog = dialog.child(command);
        }
        dialog
    }
}

/// `Command`: o campo de busca, o painel com a lista (ou o vazio) e o
/// rodapé opcional.
#[derive(IntoElement)]
pub struct Command {
    autocomplete: Autocomplete,
    footer: Option<CommandFooter>,
    /// Dentro do [`CommandDialogPopup`]: o `bg-muted/72` do popup.
    in_dialog: bool,
    /// [`CommandDialogPopup::height`].
    height: Option<f32>,
}

impl Command {
    pub fn new(id: impl Into<ElementId>, state: &Entity<CommandState>) -> Self {
        Self {
            autocomplete: Autocomplete::new(id, state)
                .size(InputSize::Lg) // size="lg"
                .start_addon(IconName::Search)
                .auto_highlight(AutoHighlight::Always)
                .keep_highlight(true)
                .item_content(command_content),
            footer: None,
            in_dialog: false,
            height: None,
        }
    }

    /// `items` sem grupos.
    pub fn items(mut self, items: impl IntoIterator<Item = CommandItem>) -> Self {
        self.autocomplete = self.autocomplete.items(items);
        self
    }

    /// `items` em grupos.
    pub fn groups(mut self, groups: impl IntoIterator<Item = CommandGroup>) -> Self {
        self.autocomplete = self.autocomplete.groups(groups);
        self
    }

    /// `startAddon` do `CommandInput`: o ícone do campo (padrão, a lupa).
    pub fn start_addon(mut self, icon: IconName) -> Self {
        self.autocomplete = self.autocomplete.start_addon(icon);
        self
    }

    /// O ícone do campo vira um botão, como a seta de voltar de um passo; `label` é
    /// o nome dele. O campo continua com o foco.
    pub fn start_button(
        mut self,
        icon: IconName,
        label: impl Into<SharedString>,
        on_click: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Self {
        self.autocomplete = self.autocomplete.start_button(icon, label, on_click);
        self
    }

    /// `maxlength` do campo, em letras ([`Autocomplete::max_length`]).
    pub fn max_length(mut self, letters: usize) -> Self {
        self.autocomplete = self.autocomplete.max_length(letters);
        self
    }

    /// `CommandEmpty`.
    pub fn empty(mut self, text: impl Into<SharedString>) -> Self {
        self.autocomplete = self.autocomplete.empty(text);
        self
    }

    /// `autoHighlight` (padrão `"always"`).
    pub fn auto_highlight(mut self, auto: AutoHighlight) -> Self {
        self.autocomplete = self.autocomplete.auto_highlight(auto);
        self
    }

    /// `keepHighlight` (padrão `true`).
    pub fn keep_highlight(mut self, keep: bool) -> Self {
        self.autocomplete = self.autocomplete.keep_highlight(keep);
        self
    }

    /// `filter`.
    pub fn filter(mut self, filter: AutocompleteFilter) -> Self {
        self.autocomplete = self.autocomplete.filter(filter);
        self
    }

    /// `aria-label` do campo.
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.autocomplete = self.autocomplete.accessibility_label(label);
        self
    }

    /// O conteúdo de um `CommandItem`. Padrão: o rótulo (`flex-1`) e o
    /// [`CommandShortcut`] com o `detail`.
    pub fn item_content(
        mut self,
        content: impl Fn(&CommandItem, bool, &Theme) -> AnyElement + 'static,
    ) -> Self {
        self.autocomplete = self.autocomplete.item_content(content);
        self
    }

    /// O clique num item, ou Enter com ele destacado.
    pub fn on_select(
        mut self,
        handler: impl Fn(&CommandItem, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.autocomplete = self.autocomplete.on_select(handler);
        self
    }

    /// Cada mudança do texto da busca.
    pub fn on_value_change(
        mut self,
        handler: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.autocomplete = self.autocomplete.on_value_change(handler);
        self
    }

    /// `CommandFooter`.
    pub fn footer(mut self, footer: CommandFooter) -> Self {
        self.footer = Some(footer);
        self
    }
}

/// O item padrão: `<span className="flex-1">` e o atalho.
fn command_content(item: &CommandItem, _: bool, theme: &Theme) -> AnyElement {
    div()
        .flex()
        .flex_1()
        .items_center()
        .child(div().flex_1().child(item.label.clone())) // flex-1
        .children(
            item.detail
                .as_ref()
                .map(|shortcut| crate::menu::shortcut(shortcut, theme)),
        )
        .into_any_element()
}

impl RenderOnce for Command {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let in_dialog = self.in_dialog;
        let has_footer = self.footer.is_some();
        // A altura do popup (420, ou a pedida) até a da viewport, menos a borda. A
        // lista fica com o que sobra do campo, da borda do painel e do rodapé.
        let viewport = window.viewport_size();
        let height = self.height.unwrap_or(POPUP_MAX_HEIGHT);
        let room = if in_dialog {
            let screen = f32::from(viewport.height);
            let padding = if f32::from(viewport.width) >= 640. {
                screen * 0.1
            } else {
                (screen * 0.04).max(16.)
            };
            height.min(screen - padding * 2.)
        } else {
            height
        };
        let room = (room - 2.).max(0.);
        let fixed = self.height.is_some();
        let list_max = (room - HEADER_HEIGHT - if has_footer { 1. } else { 0. }).max(0.);
        let footer = self.footer.map(|footer| footer.into_element(&theme));
        let mut autocomplete = self.autocomplete;
        // O campo do `CommandInput` sem moldura (`Input::bare`): border-transparent! bg-transparent!.
        autocomplete.inline = Some(InlineList {
            padding: 8.,          // p-2
            item_padding_y: 6.,   // py-1.5
            empty_padding_y: 24., // py-6
            separator_margin: 8., // my-2
            max_height: list_max,
            surface: Some(theme.popover),
            gutter: LIST_GUTTER,
            scrollbar_top: 8., // mt-2
            layout: Box::new(move |field, body| {
                let header = div().px(px(10.)).py(px(6.)).child(field); // px-2.5 py-1.5
                // Ordem de pintura do CSS: o rodapé (sem `relative`) antes do
                // `::before` do popup; o campo e o painel (`relative`) depois.
                div()
                    .relative()
                    .flex()
                    .flex_col_reverse()
                    .min_h_0()
                    .w_full()
                    .map(|this| match fixed {
                        true => this.h(px(room)),
                        false => this.max_h(px(room)),
                    })
                    .children(footer.map(|footer| {
                        div()
                            .flex_shrink_0()
                            .w_full()
                            .tab_group()
                            .tab_index(1)
                            .child(footer)
                    }))
                    .when(in_dialog, |this| this.child(muted_overlay(&theme)))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .min_h_0()
                            .w_full()
                            .when(fixed, |this| this.flex_1())
                            .child(div().relative().flex_shrink_0().child(header))
                            .child(panel(body, has_footer, fixed, &theme)),
                    )
                    .into_any_element()
            }),
        });
        div()
            .flex()
            .flex_col()
            .min_h_0()
            .w_full()
            .child(autocomplete)
    }
}

/// O `before:absolute before:inset-0 before:rounded-[calc(var(--radius-2xl)-1px)] before:bg-muted/72` do popup.
fn muted_overlay(theme: &Theme) -> AnyElement {
    div()
        .absolute()
        .inset_0() // before:inset-0
        // gpui: o `before:rounded-[calc(var(--radius-2xl)-1px)]` do popup, raio 16 − 1.
        .rounded(px(15.))
        .bg(with_alpha(theme.muted, 0.72)) // before:bg-muted/72
        .into_any_element()
}

/// `CommandPanel`: a caixa com `-mx-px`, `border border-b-0` e
/// `rounded-t-xl`, num invólucro que recorta os lados
/// (`[clip-path:inset(0_1px)]`). Sem rodapé, desce 1 px (`-mb-px`) com os
/// cantos de baixo do popup; o fundo vira uma peça dentro da borda com os
/// cantos do recorte (`round 0 0 15 15`), que o GPUI não faz num retângulo.
/// `fill`: enche a altura que sobra (um popup de altura fixa).
fn panel(body: AnyElement, has_footer: bool, fill: bool, theme: &Theme) -> AnyElement {
    let inner = div()
        .relative()
        .flex()
        .flex_col()
        .min_h_0()
        .when(fill, |this| this.flex_1())
        .child(body);
    let boxed = div()
        .relative()
        .flex()
        .flex_col()
        .min_h_0()
        .when(fill, |this| this.flex_1())
        .mx(px(-1.)) // -mx-px
        .border_t_1() // border border-b-0
        .border_l_1()
        .border_r_1()
        .border_color(theme.border)
        .rounded_tl(px(PANEL_RADIUS)) // rounded-t-xl
        .rounded_tr(px(PANEL_RADIUS))
        .shadow(shadow_xs(0.05)); // shadow-xs/5
    let boxed = if has_footer {
        boxed.bg(theme.popover).child(inner) // bg-popover bg-clip-padding
    } else {
        boxed
            .mb(px(-1.)) // -mb-px
            .rounded_bl(px(RADIUS)) // rounded-b-2xl
            .rounded_br(px(RADIUS))
            .child(
                // gpui: o fundo dentro do recorte `inset(0 1px 1px 1px round 0 0 15 15)`.
                div()
                    .absolute()
                    .top_0()
                    .left_0()
                    .right_0()
                    .bottom(px(1.))
                    .rounded_tl(px(PANEL_RADIUS - 1.))
                    .rounded_tr(px(PANEL_RADIUS - 1.))
                    .rounded_bl(px(RADIUS - 1.))
                    .rounded_br(px(RADIUS - 1.))
                    .bg(theme.popover),
            )
            .child(inner)
    };
    div()
        .relative()
        .flex()
        .flex_col()
        .min_h_0()
        .w_full()
        .when(fill, |this| this.flex_1())
        .overflow_hidden() // [clip-path:inset(0_1px)]
        .child(boxed)
        .into_any_element()
}

/// `CommandFooter`.
pub struct CommandFooter {
    children: Vec<AnyElement>,
}

impl Default for CommandFooter {
    fn default() -> Self {
        Self::new()
    }
}

impl CommandFooter {
    pub fn new() -> Self {
        Self {
            children: Vec::new(),
        }
    }

    /// Um controle mais alto que a linha das dicas (um [`crate::Button`] `Xs` de
    /// "Voltar", ou até 44 px), que não aumenta o rodapé: o que passa da linha
    /// entra no respiro de cima e de baixo. Na ordem dos filhos.
    pub fn action(mut self, action: impl IntoElement) -> Self {
        self.children.push(
            div()
                .flex()
                .flex_shrink_0()
                .items_center()
                .h(px(FOOTER_ROW)) // h-5
                .child(action)
                .into_any_element(),
        );
        self
    }

    fn into_element(self, theme: &Theme) -> AnyElement {
        div()
            .w_full()
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap(px(8.))
                    .rounded_bl(px(RADIUS - 1.))
                    .rounded_br(px(RADIUS - 1.))
                    .border_t_1()
                    .border_color(theme.border)
                    .px(px(20.))
                    .py(px(12.))
                    .text_color(theme.muted_foreground)
                    .text_size(px(12.))
                    .line_height(px(16.))
                    .children(self.children),
            )
            .into_any_element()
    }
}

impl ParentElement for CommandFooter {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

/// `CommandShortcut`: o `MenuShortcut` (as mesmas classes).
#[derive(IntoElement)]
pub struct CommandShortcut {
    text: SharedString,
}

impl CommandShortcut {
    pub fn new(text: impl Into<SharedString>) -> Self {
        Self { text: text.into() }
    }
}

impl RenderOnce for CommandShortcut {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        // ms-auto font-medium font-sans text-muted-foreground/72 text-xs tracking-widest
        crate::menu::shortcut(&self.text, cx.theme())
    }
}
