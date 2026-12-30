//! FileTree: os arquivos em que o agente mexeu, em pastas.
//! **Não existe no coss ui** (extensão, ver [`super`]). Cada linha é um
//! [`crate::Button`] `ghost`; as pastas abrem com a [`crate::Collapsible`].

use std::rc::Rc;

use crate::button::{Button, ButtonSize, ButtonVariant};
use crate::collapsible::Collapsible;
use crate::icon::IconName;
use crate::kit::{
    AnyElement, App, ElementId, IntoElement, ParentElement as _, RenderOnce, SharedString,
    Styled as _, Window, div, prelude::FluentBuilder as _, px,
};
use crate::separator::Separator;
use crate::style::tabular_nums;
use crate::theme::ActiveTheme;

/// Um arquivo ou uma pasta.
#[derive(Clone, Debug)]
pub struct FileTreeNode {
    name: SharedString,
    children: Option<Vec<FileTreeNode>>,
    added: u32,
    removed: u32,
    closed: bool,
}

impl FileTreeNode {
    pub fn file(name: impl Into<SharedString>) -> Self {
        Self {
            name: name.into(),
            children: None,
            added: 0,
            removed: 0,
            closed: false,
        }
    }

    pub fn folder(
        name: impl Into<SharedString>,
        children: impl IntoIterator<Item = FileTreeNode>,
    ) -> Self {
        Self {
            children: Some(children.into_iter().collect()),
            ..Self::file(name)
        }
    }

    /// Linhas postas e tiradas.
    pub fn changes(mut self, added: u32, removed: u32) -> Self {
        self.added = added;
        self.removed = removed;
        self
    }

    /// A pasta nasce fechada (padrão: aberta).
    pub fn closed(mut self, closed: bool) -> Self {
        self.closed = closed;
        self
    }
}

type OnSelect = Rc<dyn Fn(&SharedString, &mut Window, &mut App)>;

/// A árvore.
#[derive(IntoElement)]
pub struct FileTree {
    id: ElementId,
    nodes: Vec<FileTreeNode>,
    selected: Option<SharedString>,
    on_select: Option<OnSelect>,
}

impl FileTree {
    pub fn new(id: impl Into<ElementId>, nodes: impl IntoIterator<Item = FileTreeNode>) -> Self {
        Self {
            id: id.into(),
            nodes: nodes.into_iter().collect(),
            selected: None,
            on_select: None,
        }
    }

    /// O caminho do arquivo aberto (`src/main.rs`).
    pub fn selected(mut self, path: impl Into<SharedString>) -> Self {
        self.selected = Some(path.into());
        self
    }

    /// Recebe o caminho do arquivo clicado.
    pub fn on_select(
        mut self,
        handler: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_select = Some(Rc::new(handler));
        self
    }
}

struct Tree {
    id: ElementId,
    selected: Option<SharedString>,
    on_select: Option<OnSelect>,
}

impl Tree {
    fn row(&self, path: &SharedString, name: SharedString, icon: IconName) -> Button {
        Button::new((self.id.clone(), path.clone()))
            .variant(if self.selected.as_ref() == Some(path) {
                ButtonVariant::Secondary
            } else {
                ButtonVariant::Ghost
            })
            .size(ButtonSize::Sm)
            .full_width()
            .justify_start()
            .icon(icon)
            .label(name)
    }

    fn probed(&self, row: Button, path: &SharedString, value: Option<f32>) -> AnyElement {
        let (id, path) = (self.id.clone(), path.clone());
        if !crate::probe::enabled() {
            return row.into_any_element();
        }
        // O invólucro das medidas não estica com a linha: aqui ele precisa.
        div()
            .relative()
            .w_full()
            .child(row)
            .children(crate::probe::here_interactive(
                move || crate::probe::key(&id, &path),
                "file-tree-row",
                crate::probe::square(),
                value,
            ))
            .into_any_element()
    }

    fn node(self: &Rc<Self>, node: FileTreeNode, parent: &str, cx: &App) -> AnyElement {
        let theme = *cx.theme();
        let path = SharedString::from(if parent.is_empty() {
            node.name.to_string()
        } else {
            format!("{parent}/{}", node.name)
        });
        let Some(children) = node.children else {
            let count = |sign: &str, value: u32, color| {
                (value > 0).then(|| {
                    div()
                        .flex_none()
                        .text_size(px(12.))
                        .font_features(tabular_nums())
                        .text_color(color)
                        .child(format!("{sign}{value}"))
                })
            };
            let on_select = self.on_select.clone();
            let target = path.clone();
            let row = self
                .row(&path, node.name, IconName::File)
                .child(div().flex_1())
                .when_some(
                    count("+", node.added, theme.success_foreground),
                    |this, count| this.child(count),
                )
                .when_some(
                    count("−", node.removed, theme.destructive_foreground),
                    |this, count| this.child(count),
                )
                .on_click(move |_, window, cx| {
                    if let Some(on_select) = &on_select {
                        on_select(&target, window, cx);
                    }
                });
            let selected = self.selected.as_ref() == Some(&path);
            return self.probed(row, &path, Some(if selected { 1. } else { 0. }));
        };
        let tree = self.clone();
        Collapsible::new((self.id.clone(), format!("folder-{path}")))
            .default_open(!node.closed)
            .w_full()
            .content(move |state, _, cx| {
                let open = state.is_open();
                let toggle = state.clone();
                let icon = if open {
                    IconName::FolderOpen
                } else {
                    IconName::Folder
                };
                let row = tree
                    .row(&path, node.name, icon)
                    .on_click(move |_, window, cx| toggle.toggle(window, cx));
                // Fechada, a pasta não monta o que tem dentro.
                let children: Vec<_> = children
                    .into_iter()
                    .filter(|_| state.is_mounted())
                    .map(|child| tree.node(child, &path, cx))
                    .collect();
                div()
                    .flex()
                    .flex_col()
                    .w_full()
                    .child(tree.probed(row, &path, Some(if open { 1. } else { 0. })))
                    .child(
                        state.panel().child(
                            div()
                                .flex()
                                .w_full()
                                .min_w_0()
                                .pt(px(2.))
                                // O meio do ícone da pasta: borda e padding do
                                // botão, meio ícone, meia linha.
                                .pl(px(17.))
                                .child(Separator::vertical())
                                .child(
                                    div()
                                        .flex()
                                        .flex_col()
                                        .flex_1()
                                        .min_w_0()
                                        .gap(px(2.))
                                        .pl(px(6.))
                                        .children(children),
                                ),
                        ),
                    )
            })
            .into_any_element()
    }
}

impl RenderOnce for FileTree {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let tree = Rc::new(Tree {
            id: self.id,
            selected: self.selected,
            on_select: self.on_select,
        });
        div()
            .flex()
            .flex_col()
            .w_full()
            .min_w_0()
            .gap(px(2.))
            .children(
                self.nodes
                    .into_iter()
                    .map(|node| tree.node(node, "", cx))
                    .collect::<Vec<_>>(),
            )
    }
}
