//! Trace: a lista do que o agente fez, um passo por linha.
//! **Não existe no coss ui** (extensão, ver [`super`]).
//!
//! É a base do raciocínio, das ferramentas, das fontes, do plano e dos
//! subagentes: todo passo tem a mesma forma. Uma [`TraceLine`] tem um ícone ou
//! o [`StatusSpinner`], um título que se corta com reticências e um detalhe. A
//! [`TraceCollapsible`] é uma linha que abre um conteúdo, com uma linha
//! vertical que sai do meio do ícone.

use std::rc::Rc;
use std::time::Duration;

use crate::collapsible::Collapsible;
use crate::icon::{Icon, IconName};
use crate::kit::{
    AnyElement, App, ElementId, Entity, Hsla, InteractiveElement as _, IntoElement, ParentElement,
    RenderOnce, SharedString, Styled as _, Transformation, Window, div,
    prelude::FluentBuilder as _, px, radians,
};
use crate::separator::Separator;
use crate::style::{TRANSITION, Transition, ease, focus_ring, tabular_nums};
use crate::theme::{ActiveTheme, Theme, radius, with_alpha};

use super::motion::Glide;
use super::{AgentStatus, Appear, Shimmer, StatusSpinner};

/// Entre duas linhas.
const GAP: f32 = 8.;
const TEXT: f32 = 14.;
/// A opacidade do que ainda não começou.
const PENDING: f32 = 0.64;

/// Linhas empilhadas.
#[derive(IntoElement, Default)]
pub struct Trace {
    id: Option<ElementId>,
    children: Vec<AnyElement>,
}

impl Trace {
    pub fn new() -> Self {
        Self::default()
    }

    /// Uma lista que cresce enquanto o agente trabalha: cada passo novo desliza
    /// para dentro, e o que está embaixo não salta. Os que já estavam nela
    /// aparecem prontos. Os passos só entram no fim.
    pub fn growing(id: impl Into<ElementId>) -> Self {
        Self {
            id: Some(id.into()),
            children: Vec::new(),
        }
    }
}

impl ParentElement for Trace {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Trace {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let count = self.children.len();
        let children = match self.id {
            Some(id) => {
                let first = *window
                    .use_keyed_state((id.clone(), "first"), cx, |_, _| count)
                    .read(cx);
                self.children
                    .into_iter()
                    .enumerate()
                    .map(|(ix, child)| {
                        Appear::new((id.clone(), format!("{ix}")))
                            .gap(GAP)
                            .animate(ix >= first)
                            .child(child)
                            .into_any_element()
                    })
                    .collect()
            }
            None => self.children,
        };
        div()
            .flex()
            .flex_col()
            .w_full()
            .min_w_0()
            .gap(px(GAP))
            .children(children)
    }
}

/// Um passo: `ícone  título  detalhe`.
#[derive(IntoElement)]
pub struct TraceLine {
    id: ElementId,
    title: SharedString,
    description: Option<SharedString>,
    icon: Option<IconName>,
    status: Option<AgentStatus>,
    end: Vec<AnyElement>,
    slide: bool,
}

impl TraceLine {
    pub fn new(id: impl Into<ElementId>, title: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            description: None,
            icon: None,
            status: None,
            end: Vec::new(),
            slide: false,
        }
    }

    /// O detalhe depois do título (uma contagem, um tempo). Nunca se corta.
    pub fn description(mut self, text: impl Into<SharedString>) -> Self {
        self.description = Some(text.into());
        self
    }

    /// O ícone no começo. Sem ele, quem aparece é o [`StatusSpinner`].
    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Rodando, o título brilha; com erro, a linha fica vermelha; pendente,
    /// mais apagada.
    pub fn status(mut self, status: AgentStatus) -> Self {
        self.status = Some(status);
        self
    }

    /// Um elemento no fim da linha (um [`crate::Badge`]).
    pub fn end(mut self, element: impl IntoElement) -> Self {
        self.end.push(element.into_any_element());
        self
    }

    /// O texto troca durante o trabalho: a largura desliza até a do novo, e o que
    /// vem depois da linha (a seta) não pula.
    pub(super) fn slide(mut self) -> Self {
        self.slide = true;
        self
    }

    /// A largura de agora, enquanto desliza.
    fn width(&self, window: &mut Window, cx: &mut App) -> Option<f32> {
        if !self.slide || cx.reduce_motion() {
            return None;
        }
        let style = window.text_style();
        let measure = |text: &SharedString, features| {
            let mut run = style.to_run(text.len());
            run.font.features = features;
            let system = window.text_system();
            f32::from(system.layout_line(text, px(TEXT), &[run], None).width).ceil()
        };
        let mut natural = 16. + GAP + measure(&self.title, style.font_features.clone());
        if let Some(text) = &self.description {
            natural += GAP + measure(text, tabular_nums());
        }
        let now = super::motion::frame_now(window, cx);
        let glide = window.use_keyed_state((self.id.clone(), "width"), cx, |_, _| {
            Glide::new(natural, now)
        });
        let (width, moving) =
            glide.update(cx, |glide, _| (glide.toward(natural, now), glide.moving()));
        if moving {
            window.request_animation_frame();
        }
        moving.then_some(width)
    }

    fn color(&self, hovered: bool, theme: &Theme) -> Hsla {
        match self.status {
            Some(AgentStatus::Error) => theme.destructive_foreground,
            _ if hovered => theme.foreground,
            Some(AgentStatus::Pending) => with_alpha(theme.muted_foreground, PENDING),
            _ => theme.muted_foreground,
        }
    }

    /// A linha na cor dada (a do hover, dentro de um gatilho).
    fn build(self, color: Hsla, window: &mut Window, cx: &mut App) -> AnyElement {
        let width = self.width(window, cx);
        let running = self.status == Some(AgentStatus::Running);
        div()
            .flex()
            .min_w_0()
            .items_center()
            .gap(px(GAP))
            .when_some(width, |this, width| this.w(px(width)).overflow_x_hidden())
            .text_size(px(TEXT))
            .line_height(px(20.))
            .text_color(color)
            .children(leading(&self.id, self.icon, self.status, color))
            .child(
                div()
                    .min_w_0()
                    .truncate()
                    .child(Shimmer::new(self.title).active(running).color(color)),
            )
            .when_some(self.description, |this, text| {
                this.child(
                    div()
                        .flex_none()
                        .font_features(tabular_nums())
                        .text_color(with_alpha(color, 0.8))
                        .child(text),
                )
            })
            .children(self.end)
            .into_any_element()
    }
}

/// O que vai antes do título: o ícone escolhido ou o estado.
pub(super) fn leading(
    id: &ElementId,
    icon: Option<IconName>,
    status: Option<AgentStatus>,
    color: Hsla,
) -> Option<AnyElement> {
    if let Some(icon) = icon {
        return Some(Icon::new(icon).color(color).into_any_element());
    }
    status.map(|status| {
        StatusSpinner::new((id.clone(), "spinner"), status)
            .color(color)
            .toned(false)
            .into_any_element()
    })
}

impl RenderOnce for TraceLine {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let color = self.color(false, cx.theme());
        self.build(color, window, cx)
    }
}

type OpenChange = Rc<dyn Fn(bool, &mut Window, &mut App)>;

/// Uma [`TraceLine`] que abre um conteúdo. Sem conteúdo, é só a linha.
#[derive(IntoElement)]
pub struct TraceCollapsible {
    id: ElementId,
    line: TraceLine,
    open: Option<bool>,
    default_open: bool,
    on_open_change: Option<OpenChange>,
    flush: bool,
    children: Vec<AnyElement>,
    body: Option<Body>,
}

/// O conteúdo montado só quando se vê.
pub(super) type Body = Box<dyn FnOnce(&mut Window, &mut App) -> Vec<AnyElement>>;

impl TraceCollapsible {
    pub fn new(id: impl Into<ElementId>, line: TraceLine) -> Self {
        Self {
            id: id.into(),
            line,
            open: None,
            default_open: false,
            on_open_change: None,
            flush: false,
            children: Vec::new(),
            body: None,
        }
    }

    /// Controlado: segue este valor.
    pub fn open(mut self, open: bool) -> Self {
        self.open = Some(open);
        self
    }

    pub fn default_open(mut self, open: bool) -> Self {
        self.default_open = open;
        self
    }

    /// O conteúdo, montado só com a linha aberta: numa lista de dezenas de passos
    /// fechados, quase tudo que `child` recebe seria montado para ninguém ver.
    pub fn lazy<E: IntoElement>(
        mut self,
        build: impl FnOnce(&mut Window, &mut App) -> E + 'static,
    ) -> Self {
        self.body = Some(Box::new(move |window, cx| {
            vec![build(window, cx).into_any_element()]
        }));
        self
    }

    /// Como [`Self::lazy`], com vários elementos.
    pub(super) fn body(mut self, body: Option<Body>) -> Self {
        self.body = body;
        self
    }

    /// O conteúdo sem o recuo nem a linha vertical: ele já tem os seus.
    pub fn flush(mut self, flush: bool) -> Self {
        self.flush = flush;
        self
    }

    pub fn on_open_change(
        mut self,
        handler: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_open_change = Some(Rc::new(handler));
        self
    }
}

impl ParentElement for TraceCollapsible {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

/// O que a linha guarda entre os quadros: o ponteiro em cima e a seta.
pub(super) struct Row {
    hovered: bool,
    arrow: Transition,
}

impl Row {
    pub(super) fn of(
        id: &ElementId,
        open: bool,
        window: &mut Window,
        cx: &mut App,
    ) -> Entity<Self> {
        let turn = if open { 1. } else { 0. };
        window.use_keyed_state((id.clone(), "row"), cx, |_, _| Self {
            hovered: false,
            arrow: Transition::at(turn, TRANSITION, Duration::ZERO, ease),
        })
    }

    /// O `on_hover` do gatilho.
    fn hover(row: &Entity<Self>) -> impl Fn(&bool, &mut Window, &mut App) + 'static {
        let row = row.clone();
        move |over, _, cx| {
            let over = *over;
            row.update(cx, |row, cx| {
                if row.hovered != over {
                    row.hovered = over;
                    cx.notify();
                }
            })
        }
    }
}

/// A seta que gira ao abrir (`transition-transform`, 90°).
pub(super) fn chevron(
    row: &Entity<Row>,
    open: bool,
    color: Hsla,
    window: &mut Window,
    cx: &mut App,
) -> Icon {
    let target = if open { 1. } else { 0. };
    let now = super::motion::frame_now(window, cx);
    let reduce = cx.reduce_motion();
    let (turn, running) = row.update(cx, |row, _| {
        row.arrow.set_motion(target, now, reduce);
        (row.arrow.value(now), row.arrow.running(now))
    });
    if running {
        window.request_animation_frame();
    }
    let icon = Icon::new(IconName::ChevronRight).color(color);
    if turn == 0. {
        return icon;
    }
    icon.with_transformation(Transformation::rotate(radians(
        turn * std::f32::consts::FRAC_PI_2,
    )))
}

impl RenderOnce for TraceCollapsible {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        if self.children.is_empty() && self.body.is_none() {
            // No mesmo caminho de ids do gatilho: quando o conteúdo chega (a saída da
            // ferramenta, junto com o fim), o giro continua o mesmo e vira ✓.
            let id = ElementId::Name(format!("{}-trigger", self.id).into());
            let color = self.line.color(false, &theme);
            let line = self.line.build(color, window, cx);
            return div()
                .w_full()
                .min_w_0()
                .child(div().id(id).child(line))
                .into_any_element();
        }
        let row = Row::of(&self.id, self.open.unwrap_or(self.default_open), window, cx);
        let color = self.line.color(row.read(cx).hovered, &theme);
        let (id, line, mut children, body) = (self.id.clone(), self.line, self.children, self.body);
        let flush = self.flush;
        Collapsible::new(self.id)
            .default_open(self.default_open)
            .when_some(self.open, |this, open| this.open(open))
            .when_some(self.on_open_change, |this, handler| {
                this.on_open_change(move |open, window, cx| handler(open, window, cx))
            })
            .w_full()
            .min_w_0()
            .content(move |state, window, cx| {
                let open = state.is_open();
                let line = line.build(color, window, cx);
                let chevron = chevron(&row, open, color, window, cx);
                if let Some(body) = body.filter(|_| state.is_mounted()) {
                    children.extend(body(window, cx));
                }
                div()
                    .flex()
                    .flex_col()
                    .w_full()
                    .min_w_0()
                    .child(
                        // A linha de fora só tira o esticar do flex: o gatilho
                        // tem a largura do que mostra, não a da coluna.
                        div().flex().w_full().min_w_0().child(
                            state
                                .trigger("trigger")
                                .relative()
                                .flex()
                                .items_center()
                                .gap(px(4.))
                                .min_w_0()
                                .max_w_full()
                                .rounded(px(radius::SM))
                                .cursor_pointer()
                                .focus_visible_ring(focus_ring(&theme))
                                .on_hover(Row::hover(&row))
                                .children(crate::probe::here_interactive(
                                    || crate::probe::key(&id, "trigger"),
                                    "trace-trigger",
                                    crate::probe::square(),
                                    Some(if open { 1. } else { 0. }),
                                ))
                                .child(line)
                                .child(chevron),
                        ),
                    )
                    .child(state.panel().child(branch(children, flush, &theme)))
            })
            .into_any_element()
    }
}

/// O conteúdo de um passo: recuado, com a linha vertical na altura do ícone.
fn branch(children: Vec<AnyElement>, flush: bool, theme: &Theme) -> impl IntoElement + use<> {
    let content = div()
        .flex()
        .flex_col()
        .flex_1()
        .min_w_0()
        .gap(px(GAP))
        .text_size(px(14.))
        .line_height(px(22.))
        .text_color(theme.muted_foreground)
        .children(children);
    div()
        .flex()
        .w_full()
        .min_w_0()
        .pt(px(8.))
        .pb(px(4.))
        .map(|this| {
            if flush {
                this.child(content)
            } else {
                // O meio do ícone de 16 px, menos meia linha.
                this.pl(px(7.))
                    .child(Separator::vertical())
                    .child(content.pl(px(16.)))
            }
        })
}
