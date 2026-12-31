//! O estado da árvore: o que está aberto, escolhido e em foco, a rolagem e os ramos
//! que abrem ou fecham neste momento.

use std::rc::Rc;
use std::time::{Duration, Instant};

use super::model::{Line, Metrics, Model, keys};
use super::{ExpandHandler, Keys, SelectHandler, TreeRow};
#[allow(unused_imports)] // só sem o recurso `gpui-anjos`
use crate::engine::prelude::*;
use crate::kit::{App, Context, EventEmitter, FocusHandle, SharedString, Window};
use crate::smooth_wheel::{RowScroll, Running};
use crate::style::{Transition, ease};

/// `duration-350 ease-in-out`.
const FOLD: Duration = Duration::from_millis(350);
/// Quantos ramos de fora ficam presos no alto, um embaixo do outro.
const PINS: usize = 4;

/// O que a pessoa mudou numa árvore com [`TreeGridState`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TreeGridEvent {
    /// [`TreeGridState::selected`] é outra.
    Selected,
    /// [`TreeGridState::expanded`] é outro.
    Expanded,
}

/// Um ramo que abre ou fecha. As linhas de dentro são as que se veem: num ramo enorme,
/// as outras não fazem falta.
pub(super) struct Fold {
    pub node: u32,
    pub opening: bool,
    /// As linhas, e o alto de cada uma contado do começo do ramo.
    pub lines: Rc<Vec<(Line, f64)>>,
    /// Até onde a altura vai enquanto anima.
    extent: f64,
    /// 0 fechado, 1 aberto.
    progress: Transition,
}

/// Um trecho da lista como ela aparece agora.
#[derive(Clone, Copy, Debug)]
pub(super) enum Part {
    /// As linhas de `from` a `to`, deslocadas pelos ramos que se mexem antes delas.
    Lines { from: usize, to: usize, shift: f64 },
    /// O que se vê do ramo que se mexe.
    Fold { ix: usize, top: f64, shown: f64 },
}

/// Uma linha de ramo presa no alto.
#[derive(Clone, Copy, Debug)]
pub(super) struct Pin {
    pub node: u32,
    /// Do alto da área.
    pub at: f64,
}

/// Uma escolha guardada: as folhas da árvore, e as chaves que não estão nela agora.
#[derive(Clone, PartialEq)]
struct Choice {
    picked: Vec<bool>,
    stray: Keys,
}

impl Choice {
    fn of(model: &Model) -> Self {
        Self {
            picked: model.picked.clone(),
            stray: model.stray_picked.clone(),
        }
    }

    fn keys(self, model: &Model) -> Keys {
        let picked = model.nodes.iter().zip(self.picked);
        let picked = picked.filter(|(_, on)| *on);
        let mut keys = self.stray;
        keys.extend(picked.map(|(node, _)| node.row.key.clone()));
        keys
    }

    fn from(keys: Keys, model: &Model) -> Self {
        let (picked, stray) = model.picking(keys);
        Self { picked, stray }
    }
}

struct Anchor {
    node: u32,
    /// A escolha de antes do Shift.
    before: Choice,
    /// Até onde a última extensão foi. Sem isto, ela refaz a escolha inteira.
    to: Option<usize>,
}

/// Como a linha em foco pediu para aparecer.
#[derive(Clone, Copy, PartialEq)]
enum Reveal {
    /// Como está, se já se vê inteira, também presa no alto.
    Seen,
    /// No lugar dela na lista: quem anda pelo teclado segue a lista.
    Place,
    /// Como está, se já se vê; senão, no meio da área, com o que há em volta.
    Middle,
}

/// O que a árvore guarda. Num app com muitas linhas, crie um com
/// `cx.new(TreeGridState::new)`, dê as linhas em [`Self::set_rows`] quando elas mudam
/// e passe em [`crate::TreeGrid::state`]: desenhar, rolar, andar com as setas e marcar
/// uma folha não dependem mais de quantas linhas há. As mudanças da pessoa saem como
/// [`TreeGridEvent`] (`cx.subscribe`).
pub struct TreeGridState {
    pub(super) focus: FocusHandle,
    pub(super) scroll: RowScroll,
    pub(super) wheel: Running,
    pub(super) model: Model,
    pub(super) folds: Vec<Fold>,
    active: Option<u32>,
    /// A chave da linha em foco que as linhas de agora não têm: se voltar, o foco volta.
    away: Option<SharedString>,
    anchor: Option<Anchor>,
    /// O que a última extensão escolheu: com o valor do app, outra escolha vinda dele
    /// solta a âncora.
    extended: Option<Choice>,
    /// O app decide o que está aberto e escolhido.
    pub(super) controlled: (bool, bool),
    pub(super) sticky: bool,
    /// Uma folha escolhida por vez ([`crate::TreeGrid::single`]).
    pub(super) single: bool,
    /// A linha em foco pediu para aparecer.
    reveal: Option<Reveal>,
    pub(super) on_select: Option<SelectHandler>,
    pub(super) on_expand: Option<ExpandHandler>,
}

impl EventEmitter<TreeGridEvent> for TreeGridState {}

impl TreeGridState {
    pub fn new(cx: &mut Context<Self>) -> Self {
        Self {
            focus: cx.focus_handle(),
            scroll: RowScroll::default(),
            wheel: Running::default(),
            model: Model::default(),
            folds: Vec::new(),
            active: None,
            away: None,
            anchor: None,
            extended: None,
            controlled: (false, false),
            sticky: false,
            single: false,
            reveal: None,
            on_select: None,
            on_expand: None,
        }
    }

    /// As linhas do primeiro nível, com as de dentro. O que está aberto, escolhido e
    /// em foco segue as chaves; as que não estão na árvore de agora ficam guardadas,
    /// e voltam com a linha (uma busca que esconde o resto não perde a escolha).
    pub fn set_rows(&mut self, rows: impl IntoIterator<Item = TreeRow>, cx: &mut Context<Self>) {
        self.load(rows.into_iter().collect());
        cx.notify();
    }

    /// Troca os textos, o ícone e o menu de uma linha, achada pela chave de `row`, sem
    /// refazer a árvore. Os filhos e o que ela é (ramo, folha com caixa) não mudam.
    /// Devolve se a chave existe.
    pub fn update_row(&mut self, row: TreeRow, cx: &mut Context<Self>) -> bool {
        let found = self.model.replace(row);
        if found {
            cx.notify();
        }
        found
    }

    /// As chaves que as linhas de agora trouxeram mais de uma vez. Só a primeira linha de
    /// cada uma aparece: sem isto, um clique numa poderia agir na outra.
    pub fn repeated_keys(&self) -> &[SharedString] {
        self.model.repeated()
    }

    /// Os ramos abertos. Monta a lista: é para guardar, não para cada quadro.
    pub fn expanded(&self) -> Keys {
        self.model.expanded()
    }

    pub fn is_expanded(&self, key: &str) -> bool {
        self.model
            .node(key)
            .is_some_and(|node| self.model.open[node as usize])
    }

    pub fn set_expanded(
        &mut self,
        branches: impl IntoIterator<Item = impl Into<SharedString>>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.open_only(keys(branches), window, cx);
        cx.notify();
    }

    /// As folhas escolhidas. Monta a lista: é para guardar, não para cada quadro.
    pub fn selected(&self) -> Keys {
        self.model.selected()
    }

    pub fn is_selected(&self, key: &str) -> bool {
        match self.model.node(key) {
            Some(node) => self.model.is_picked(node),
            None => self.model.stray_picked.contains(key),
        }
    }

    /// Quantas folhas estão escolhidas, sem montar a lista.
    pub fn selected_count(&self) -> usize {
        self.model.count().0 as usize + self.model.stray_picked.len()
    }

    pub fn set_selected(
        &mut self,
        leaves: impl IntoIterator<Item = impl Into<SharedString>>,
        cx: &mut Context<Self>,
    ) {
        self.choose_only(keys(leaves));
        cx.notify();
    }

    /// Leva a linha desta chave à vista: abre os ramos em volta dela, sem abrir nem fechar
    /// outros, e faz dela a linha ativa do teclado, de onde as setas partem. Já à vista, a
    /// lista não rola; senão, a linha vai ao meio. O foco da
    /// janela e a escolha não mudam, e nenhum [`TreeGridEvent`] sai. Serve antes de a
    /// árvore aparecer: ela já nasce nessa linha. Devolve se a chave existe.
    pub fn reveal(&mut self, key: &str, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let Some(node) = self.model.node(key) else {
            return false;
        };
        let mut open = self.model.open.clone();
        let mut up = self.model.at(node).parent;
        while up != super::model::NONE {
            open[up as usize] = true;
            up = self.model.at(up).parent;
        }
        self.set_open(open, None, window, cx);
        self.anchor = None;
        self.go(node, cx);
        self.reveal = Some(Reveal::Middle);
        true
    }

    /// O foco das linhas, que é um só. Quem o move é a árvore.
    pub fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }

    pub(super) fn load(&mut self, rows: Vec<TreeRow>) {
        let key = |model: &Model, node: u32| model.at(node).row.key.clone();
        let active = self.active.map(|node| key(&self.model, node));
        let active = active.or(self.away.take());
        let anchor = self.anchor.as_ref().map(|a| key(&self.model, a.node));
        // Quem está no alto da área continua lá.
        let now = crate::clock::instant();
        let first = self
            .first_shown(now)
            .map(|(node, at)| (key(&self.model, node), at));
        let before = self.anchor.as_ref();
        let before = before.map(|anchor| anchor.before.clone().keys(&self.model));
        let extended = self.extended.take();
        let extended = extended.map(|choice| choice.keys(&self.model));
        let changed = self.model.load(rows);
        self.extended = extended.map(|keys| Choice::from(keys, &self.model));
        if !changed {
            self.away = active.filter(|_| self.active.is_none());
            return;
        }
        self.folds.clear();
        self.active = active.as_ref().and_then(|key| self.model.node(key));
        self.away = active.filter(|_| self.active.is_none());
        self.anchor = anchor
            .and_then(|key| self.model.node(&key))
            .zip(before)
            .map(|(node, before)| Anchor {
                node,
                before: Choice::from(before, &self.model),
                to: None,
            });
        if let Some((key, at)) = first
            && let Some(node) = self.model.node(&key)
        {
            self.hold(node, at, now);
        }
    }

    // -------------------------------------------------------- o que aparece agora

    /// A lista em trechos, com os ramos que se mexem, e a altura dela.
    pub(super) fn parts(&self, now: Instant) -> (Vec<Part>, f64) {
        let mut parts = Vec::with_capacity(self.folds.len() * 2 + 1);
        let (mut from, mut shift) = (0, 0.);
        for (ix, fold) in self.folds.iter().enumerate() {
            let Some(line) = self.model.line(fold.node) else {
                continue;
            };
            parts.push(Part::Lines {
                from,
                to: line + 1,
                shift,
            });
            let start = self.model.bottom(line);
            let shown = fold.extent * f64::from(fold.progress.value(now));
            parts.push(Part::Fold {
                ix,
                top: start + shift,
                shown,
            });
            from = line + 1;
            if fold.opening {
                from = self.model.after(fold.node);
                shift -= self.model.bottom(from - 1) - start;
            }
            shift += shown;
        }
        let to = self.model.lines.len();
        parts.push(Part::Lines { from, to, shift });
        (parts, self.model.height() + shift)
    }

    /// O alto de uma linha como ela aparece agora. Dentro de um ramo que abre, o do
    /// lugar final.
    fn drawn_top(&self, line: usize, parts: &[Part]) -> f64 {
        let own = self.model.top(line);
        let mut before = 0.;
        for part in parts {
            if let Part::Lines { from, to, shift } = part {
                if line < *from {
                    return own + before;
                }
                if line < *to {
                    return own + shift;
                }
                before = *shift;
            }
        }
        own + before
    }

    /// O nó que está na altura `y`; num ramo que se mexe, o próprio ramo.
    fn node_at(&self, y: f64, parts: &[Part]) -> Option<u32> {
        let mut found = None;
        for part in parts {
            match part {
                Part::Lines { from, to, shift } if from < to => {
                    if found.is_some() && self.model.top(*from) + shift > y {
                        break;
                    }
                    let line = self.model.line_at(y - shift, *from..*to);
                    found = Some(self.model.lines[line].node);
                }
                Part::Fold { ix, top, .. } if *top <= y => found = Some(self.folds[*ix].node),
                _ => {}
            }
        }
        found
    }

    fn is_unfolded(&self, node: u32) -> bool {
        self.model.open[node as usize] || self.folds.iter().any(|fold| fold.node == node)
    }

    /// Onde acaba o que `node` mostra agora.
    fn drawn_end(&self, node: u32, parts: &[Part]) -> f64 {
        for part in parts {
            if let Part::Fold { ix, top, shown } = part
                && self.folds[*ix].node == node
            {
                return top + shown;
            }
        }
        let last = self.model.after(node) - 1;
        // A última linha pode ser um ramo que se mexe.
        let inner = self.model.lines[last].node;
        if inner != node && self.folds.iter().any(|fold| fold.node == inner) {
            return self.drawn_end(inner, parts);
        }
        self.drawn_top(last, parts) + self.model.metrics().slot
    }

    /// Os ramos presos no alto: os que contêm a linha que aparece logo embaixo deles.
    pub(super) fn pins(&self, parts: &[Part]) -> Vec<Pin> {
        let mut pins: Vec<Pin> = Vec::new();
        if !self.sticky || self.model.lines.is_empty() {
            return pins;
        }
        let (top, slot) = (self.scroll.top(), self.model.metrics().slot);
        let view = f64::from(f32::from(self.scroll.view().height));
        while pins.len() < PINS && (pins.len() as f64 + 1.) * slot <= view / 2. {
            let depth = pins.len() as f64 * slot;
            let node = self
                .node_at(top + depth, parts)
                .and_then(|node| self.model.ancestor(node, pins.len() as u32 + 1))
                .filter(|node| self.is_unfolded(*node));
            let Some((node, line)) = node.and_then(|node| Some((node, self.model.line(node)?)))
            else {
                break;
            };
            if self.drawn_top(line, parts) >= top + depth {
                break;
            }
            // O ramo seguinte empurra este para fora.
            let at = depth.min(self.drawn_end(node, parts) - top - slot);
            pins.push(Pin { node, at });
            if at < depth {
                break;
            }
        }
        pins
    }

    /// Onde `node` está na área, preso ou no lugar dele.
    pub(super) fn screen_top(&self, node: u32, parts: &[Part]) -> Option<f64> {
        if let Some(pin) = self.pins(parts).iter().find(|pin| pin.node == node) {
            return Some(pin.at);
        }
        let line = self.model.line(node)?;
        Some(self.drawn_top(line, parts) - self.scroll.top())
    }

    /// A primeira linha que se vê, e onde.
    fn first_shown(&self, now: Instant) -> Option<(u32, f64)> {
        if self.scroll.top() <= 0. {
            return None;
        }
        let (parts, _) = self.parts(now);
        let node = self.node_at(self.scroll.top(), &parts)?;
        Some((node, self.screen_top(node, &parts)?))
    }

    /// Rola para `node` ficar em `at`, sem a pessoa ver a lista andar.
    fn hold(&mut self, node: u32, at: f64, now: Instant) {
        let Some(node) = self.model.shown(node) else {
            return;
        };
        let (parts, height) = self.parts(now);
        let line = self.model.line(node).unwrap_or_default();
        self.scroll.measure(height, 0., self.scroll.view());
        self.scroll.scroll_to(self.drawn_top(line, &parts) - at);
        self.wheel.stop();
    }

    /// A cada quadro: os ramos que já chegaram saem da conta. Devolve se ainda há algum.
    pub(super) fn settle(&mut self, now: Instant) -> bool {
        let (parts, _) = self.parts(now);
        let bottom = self.scroll.top() + f64::from(f32::from(self.scroll.view().height));
        // Quem rolou até o fim do pedaço que anima vê o resto na hora.
        let passed: Vec<u32> = parts
            .iter()
            .filter_map(|part| match part {
                Part::Fold { ix, top, .. } => {
                    let fold = &self.folds[*ix];
                    let line = self.model.line(fold.node)?;
                    let after = self.model.after(fold.node);
                    let whole = self.model.bottom(after - 1) - self.model.bottom(line);
                    let cut = fold.opening && fold.extent < whole;
                    (cut && top + fold.extent < bottom).then_some(fold.node)
                }
                Part::Lines { .. } => None,
            })
            .collect();
        self.folds
            .retain(|fold| fold.progress.running(now) && !passed.contains(&fold.node));
        !self.folds.is_empty()
    }

    /// Quanto o ramo já abriu, para a seta dele.
    pub(super) fn turned(&self, node: u32, now: Instant) -> f32 {
        match self.folds.iter().find(|fold| fold.node == node) {
            Some(fold) => fold.progress.value(now),
            None if self.model.open[node as usize] => 1.,
            None => 0.,
        }
    }

    pub(super) fn fold_shown(&self, ix: usize, now: Instant) -> f32 {
        self.folds[ix].progress.value(now)
    }

    /// As medidas da lista mudaram.
    pub(super) fn measure(&mut self, metrics: Metrics) {
        if self.model.metrics() != metrics {
            self.folds.clear();
            self.model.lay_out(metrics);
        }
    }

    // ------------------------------------------------------------- abrir e fechar

    /// Deixa abertos só estes ramos.
    pub(super) fn open_only(&mut self, keys: Keys, window: &Window, cx: &App) {
        let (open, stray) = self.model.opening(keys);
        self.model.set_stray_open(stray);
        self.set_open(open, None, window, cx);
    }

    /// `held`: o ramo em que a pessoa mexeu, que fica onde está.
    fn set_open(&mut self, open: Vec<bool>, held: Option<u32>, window: &Window, cx: &App) {
        if open == self.model.open {
            return;
        }
        let now = window.frame_time(cx);
        let slot = self.model.metrics().slot;
        let view = f64::from(f32::from(self.scroll.view().height));
        let (parts, _) = self.parts(now);
        let held = held
            .and_then(|node| Some((node, self.screen_top(node, &parts)?)))
            .or_else(|| self.first_shown(now));
        // Só se mexe o que se vê, e de um ramo dentro de outro, só o de fora.
        let mut moving: Vec<(u32, f64)> = Vec::new();
        if view > 0. && slot > 0. && !cx.reduce_motion() {
            let mut seen: Vec<u32> = self.pins(&parts).iter().map(|pin| pin.node).collect();
            for part in &parts {
                if let Part::Lines { from, to, shift } = part
                    && from < to
                {
                    let top = self.scroll.top() - shift;
                    let first = self.model.line_at(top, *from..*to);
                    let last = self.model.line_at(top + view, *from..*to);
                    seen.extend(self.model.lines[first..=last].iter().map(|line| line.node));
                }
            }
            seen.sort_unstable();
            seen.dedup();
            for node in seen {
                let inside = moving
                    .last()
                    .is_some_and(|(outer, _)| self.model.under(*outer).contains(&(node as usize)));
                let changed = open[node as usize] != self.model.open[node as usize];
                if changed
                    && !inside
                    && let Some(at) = self.screen_top(node, &parts)
                    && at > -slot
                    && at < view
                {
                    moving.push((node, at));
                }
            }
        }
        // O que os ramos que fecham mostravam, no lugar em que estava.
        let mut folds: Vec<Fold> = Vec::new();
        for (node, at) in &moving {
            if open[*node as usize] {
                continue;
            }
            let running = self.folds.iter().find(|fold| fold.node == *node);
            let (lines, extent, from) = match running {
                Some(fold) => (fold.lines.clone(), fold.extent, fold.progress.value(now)),
                None => {
                    let start = self.scroll.top() + at + slot;
                    let end = self.drawn_end(*node, &parts) - start;
                    let extent = end.min(view - at - slot).max(0.);
                    (self.captured(*node, start, extent, &parts), extent, 1.)
                }
            };
            folds.push(Fold {
                node: *node,
                opening: false,
                lines,
                extent,
                progress: turning(from, 0., now),
            });
        }
        let old = std::mem::take(&mut self.folds);
        // Num ramo que ainda abre, o que mudou lá dentro muda as linhas que ele mostra.
        for fold in old
            .iter()
            .filter(|fold| fold.opening && open[fold.node as usize])
        {
            let inside = self.model.under(fold.node);
            let changed = inside.clone().any(|ix| open[ix] != self.model.open[ix]);
            let known = moving
                .iter()
                .any(|(node, _)| self.model.under(*node).contains(&(fold.node as usize)));
            if changed && !known {
                moving.retain(|(node, _)| !inside.contains(&(*node as usize)));
                moving.push((fold.node, 0.));
            }
        }
        self.model.open_as(open);
        self.model.lay_out(self.model.metrics());
        for (node, _) in &moving {
            let Some(line) = self
                .model
                .line(*node)
                .filter(|_| self.model.open[*node as usize])
            else {
                continue;
            };
            let start = self.model.bottom(line);
            let after = self.model.after(*node);
            let extent = (self.model.bottom(after - 1) - start).min(view);
            let lines = (line + 1..after)
                .map(|line| (self.model.lines[line], self.model.top(line) - start))
                .take_while(|(_, top)| *top < extent)
                .collect();
            // Um que ainda fechava volta de onde estava.
            let from = old
                .iter()
                .find(|fold| fold.node == *node)
                .map_or(0., |fold| {
                    let shown = fold.extent * f64::from(fold.progress.value(now));
                    (shown / extent.max(1.)).min(1.) as f32
                });
            folds.push(Fold {
                node: *node,
                opening: true,
                lines: Rc::new(lines),
                extent,
                progress: turning(from, 1., now),
            });
        }
        // Os outros seguem, se nada mudou em volta deles.
        for fold in old {
            let node = fold.node;
            let kept = self.model.line(node).is_some()
                && self.model.open[node as usize] == fold.opening
                && !folds.iter().any(|new| {
                    let (a, b) = (self.model.under(new.node), self.model.under(node));
                    a.start < b.end && b.start < a.end
                });
            if kept && fold.progress.running(now) {
                folds.push(fold);
            }
        }
        folds.retain(|fold| self.model.line(fold.node).is_some() && !fold.lines.is_empty());
        folds.sort_by_key(|fold| fold.node);
        self.folds = folds;
        if let Some(anchor) = &mut self.anchor {
            anchor.to = None;
        }
        if let Some((node, at)) = held {
            self.hold(node, at, now);
        }
    }

    /// As linhas de `node` que se veem, contadas de `start`.
    fn captured(&self, node: u32, start: f64, extent: f64, parts: &[Part]) -> Rc<Vec<(Line, f64)>> {
        let slot = self.model.metrics().slot;
        let Some(own) = self.model.line(node) else {
            return Rc::default();
        };
        let after = self.model.after(node);
        let mut lines = Vec::new();
        for part in parts {
            match part {
                Part::Lines { from, to, shift } => {
                    let (from, to) = ((*from).max(own + 1), (*to).min(after));
                    if from >= to {
                        continue;
                    }
                    let first = self.model.line_at(start - shift, from..to);
                    for line in first..to {
                        let top = self.model.top(line) + shift - start;
                        if top >= extent {
                            break;
                        }
                        if top > -slot {
                            lines.push((self.model.lines[line], top));
                        }
                    }
                }
                Part::Fold { ix, top, shown } if self.folds[*ix].node != node => {
                    let fold = &self.folds[*ix];
                    if !self.model.under(node).contains(&(fold.node as usize)) {
                        continue;
                    }
                    let inner = fold.lines.iter().filter(|(_, at)| at < shown);
                    lines.extend(
                        inner
                            .map(|(line, at)| (*line, top + at - start))
                            .filter(|(_, at)| *at > -slot && *at < extent),
                    );
                }
                Part::Fold { .. } => {}
            }
        }
        Rc::new(lines)
    }

    /// A pessoa abriu ou fechou ramos.
    fn expand(
        &mut self,
        open: Vec<bool>,
        held: Option<u32>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if open == self.model.open {
            return;
        }
        let handler = self.on_expand.clone();
        let send = |keys: Keys, window: &mut Window, cx: &mut App| {
            if let Some(handler) = handler {
                window.defer(cx, move |window, cx| handler(&keys, window, cx));
            }
        };
        if self.controlled.0 {
            let own = std::mem::replace(&mut self.model.open, open);
            let keys = self.model.expanded();
            self.model.open = own;
            send(keys, window, cx);
        } else {
            self.set_open(open, held, window, cx);
            cx.emit(TreeGridEvent::Expanded);
            if self.on_expand.is_some() {
                send(self.model.expanded(), window, cx);
            }
        }
        cx.notify();
    }

    pub(super) fn toggle_open(&mut self, node: u32, window: &mut Window, cx: &mut Context<Self>) {
        if !self.model.at(node).row.branch {
            return;
        }
        let mut open = self.model.open.clone();
        open[node as usize] = !open[node as usize];
        self.expand(open, Some(node), window, cx);
    }

    pub(super) fn open_all(&mut self, on: bool, window: &mut Window, cx: &mut Context<Self>) {
        let nodes = self.model.nodes.iter();
        let open = nodes.map(|node| on && node.row.branch).collect();
        self.expand(open, None, window, cx);
    }

    // --------------------------------------------------------------------- o foco

    /// A linha em foco. Escondida num ramo que fechou, o ramo; sem ela, a primeira.
    pub(super) fn active(&self) -> Option<usize> {
        self.active
            .and_then(|node| self.model.shown(node))
            .and_then(|node| self.model.line(node))
            .or((!self.model.lines.is_empty()).then_some(0))
    }

    pub(super) fn active_node(&self) -> Option<u32> {
        Some(self.model.lines[self.active()?].node)
    }

    pub(super) fn go(&mut self, node: u32, cx: &mut Context<Self>) {
        self.active = Some(node);
        self.away = None;
        self.reveal = Some(Reveal::Seen);
        cx.notify();
    }

    fn go_line(&mut self, line: usize, cx: &mut Context<Self>) {
        self.go(self.model.lines[line].node, cx);
        self.reveal = Some(Reveal::Place);
    }

    /// A pessoa rolou: a linha em foco não puxa mais a lista de volta.
    pub(super) fn stop_reveal(&mut self) {
        self.reveal = None;
    }

    /// Leva a linha em foco à vista, se ela pediu: embaixo dos ramos presos, e com o
    /// respiro da ponta na primeira e na última.
    pub(super) fn reveal_now(&mut self, parts: &[Part]) {
        let Some(reveal) = self.reveal else { return };
        if self.folds.is_empty() {
            self.reveal = None;
        }
        // Com um ramo que ainda se mexe, o lugar da linha muda: o pedido vale até ele
        // parar.
        let Some(line) = self.active() else { return };
        let Metrics { slot, .. } = self.model.metrics();
        let level = self.model.at(self.model.lines[line].node).level as usize;
        let above = match self.sticky {
            true => slot * (level - 1).min(PINS) as f64,
            false => 0.,
        };
        let (top, view) = (
            self.drawn_top(line, parts),
            f64::from(f32::from(self.scroll.view().height)),
        );
        let last = Some(line) == self.model.last();
        let node = self.model.lines[line].node;
        let seen = reveal != Reveal::Place
            && (self
                .pins(parts)
                .iter()
                .any(|pin| pin.node == node && pin.at >= 0.)
                || top - above >= self.scroll.top() && top + slot <= self.scroll.top() + view);
        let moved = if seen {
            false
        } else if reveal == Reveal::Middle {
            self.scroll
                .scroll_to(top - above - (view - above - slot).max(0.) / 2.)
        } else if line == 0 {
            self.scroll.scroll_to(0.)
        } else if top - above < self.scroll.top() {
            self.scroll.scroll_to(top - above)
        } else if last && top + slot > self.scroll.top() + view - self.model.metrics().padding {
            self.scroll.scroll_to(f64::INFINITY)
        } else if top + slot > self.scroll.top() + view {
            self.scroll.scroll_to(top + slot - view)
        } else {
            false
        };
        if moved {
            self.wheel.stop();
        }
    }

    /// Quantas linhas o Page Up e o Page Down andam.
    pub(super) fn page(&self) -> isize {
        let view = f64::from(f32::from(self.scroll.view().height));
        ((view / self.model.metrics().slot) as isize - 1).max(1)
    }

    pub(super) fn walk(&mut self, by: isize, cx: &mut Context<Self>) {
        self.anchor = None;
        if let Some(line) = self.active() {
            self.scroll.moved_by_key();
            self.go_line(self.model.beside(line, by), cx);
        }
    }

    pub(super) fn edge(&mut self, last: bool, cx: &mut Context<Self>) {
        self.anchor = None;
        let line = match last {
            true => self.model.last(),
            false => (!self.model.lines.is_empty()).then_some(0),
        };
        if let Some(line) = line {
            self.scroll.moved_by_key();
            self.go_line(line, cx);
        }
    }

    /// →: abre, ou desce ao primeiro filho.
    pub(super) fn go_in(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(node) = self.active_node() else {
            return;
        };
        let branch = self.model.at(node).row.branch;
        if branch && !self.model.open[node as usize] {
            self.go(node, cx);
            self.toggle_open(node, window, cx);
        } else if branch && self.model.under(node).len() > 1 {
            self.walk(1, cx);
        }
    }

    /// ←: fecha, ou sobe ao pai.
    pub(super) fn go_out(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(node) = self.active_node() else {
            return;
        };
        let parent = self.model.at(node).parent;
        if self.model.open[node as usize] {
            self.toggle_open(node, window, cx);
        } else if parent != super::model::NONE {
            self.anchor = None;
            self.go(parent, cx);
        }
    }

    // ------------------------------------------------------------------- a escolha

    /// A escolha que veio do app.
    pub(super) fn choose_only(&mut self, keys: Keys) {
        let choice = Choice::from(keys, &self.model);
        let same = choice.picked == self.model.picked;
        let known = same && choice.stray == self.model.stray_picked;
        if !known && self.extended.as_ref() != Some(&choice) {
            self.anchor = None;
        }
        self.model.stray_picked = choice.stray;
        if !same {
            self.model.restore(choice.picked);
        }
    }

    /// Uma mudança da pessoa: `change` mexe na escolha e diz se algo mudou. Com o valor
    /// do app, ela só vale quando ele a devolver.
    fn choose(
        &mut self,
        change: impl FnOnce(&mut Self) -> bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let own = self.controlled.1.then(|| {
            let model = &self.model;
            (model.picked.clone(), model.stray_picked.clone())
        });
        let changed = change(self);
        if changed && let Some(handler) = self.on_select.clone() {
            let keys = self.model.selected();
            window.defer(cx, move |window, cx| handler(&keys, window, cx));
        }
        match own {
            Some((picked, stray)) if changed => {
                self.model.stray_picked = stray;
                self.model.restore(picked);
            }
            None if changed => cx.emit(TreeGridEvent::Selected),
            _ => {}
        }
        cx.notify();
    }

    /// Marca ou desmarca a linha; um ramo, tudo o que há nele. Numa escolha só, a folha
    /// fica no lugar da de antes, e o ramo abre ou fecha.
    pub(super) fn check(&mut self, node: u32, window: &mut Window, cx: &mut Context<Self>) {
        self.anchor = None;
        if self.single {
            return match self.model.at(node).row.branch {
                true => self.toggle_open(node, window, cx),
                false => self.choose(|state| state.model.pick_only(node), window, cx),
            };
        }
        let on = !self.model.is_picked(node);
        self.choose(|state| state.model.pick_under(node, on), window, cx);
    }

    /// `keep`: as folhas escolhidas que não estão na árvore de agora continuam.
    pub(super) fn check_all(
        &mut self,
        on: bool,
        keep: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.single {
            return;
        }
        self.anchor = None;
        self.choose(
            |state| {
                let mut changed = false;
                if !keep {
                    changed = !std::mem::take(&mut state.model.stray_picked).is_empty();
                }
                let mut ix = 0;
                while let Some(node) = state.model.nodes.get(ix) {
                    let end = node.end as usize;
                    changed |= state.model.pick_under(ix as u32, on);
                    ix = end;
                }
                changed
            },
            window,
            cx,
        );
    }

    /// Estende a escolha da âncora até a linha de `node`, somada à de antes do Shift.
    /// Um ramo fechado no caminho entra inteiro; de um aberto, só as folhas dele que
    /// estão no caminho.
    pub(super) fn extend(&mut self, node: u32, window: &mut Window, cx: &mut Context<Self>) {
        // A âncora que sumiu da vista não vale: recomeça da linha ativa.
        let anchor = self.anchor.take();
        let anchor = anchor.filter(|anchor| self.model.line(anchor.node).is_some());
        let mut anchor = match anchor.or_else(|| {
            Some(Anchor {
                node: self.active_node()?,
                before: Choice::of(&self.model),
                to: None,
            })
        }) {
            Some(anchor) => anchor,
            None => return,
        };
        let (Some(at), Some(to)) = (self.model.line(anchor.node), self.model.line(node)) else {
            return;
        };
        let was = anchor.to.filter(|_| !self.controlled.1);
        self.go(node, cx);
        let before = &anchor.before;
        self.choose(
            |state| {
                let model = &mut state.model;
                let goal = at.min(to)..at.max(to) + 1;
                let done = match was {
                    Some(was) => at.min(was)..at.max(was) + 1,
                    None => goal.start..goal.start,
                };
                let mut changed = false;
                if was.is_none() && Choice::of(model) != *before {
                    model.stray_picked = before.stray.clone();
                    model.restore(before.picked.clone());
                    changed = true;
                }
                let line = |model: &Model, ix: usize| {
                    let line = model.lines[ix];
                    (!line.notice && !model.open[line.node as usize]).then_some(line.node)
                };
                for ix in done.clone().filter(|ix| !goal.contains(ix)) {
                    if let Some(node) = line(model, ix) {
                        for leaf in model.under(node) {
                            changed |= model.pick(leaf as u32, before.picked[leaf]);
                        }
                    }
                }
                for ix in goal.filter(|ix| !done.contains(ix)) {
                    if let Some(node) = line(model, ix) {
                        changed |= model.pick_under(node, true);
                    }
                }
                if state.controlled.1 {
                    state.extended = Some(Choice::of(&state.model));
                }
                changed
            },
            window,
            cx,
        );
        anchor.to = Some(to);
        self.anchor = Some(anchor);
    }

    pub(super) fn extend_by(&mut self, by: isize, window: &mut Window, cx: &mut Context<Self>) {
        if self.single {
            return self.walk(by, cx);
        }
        if let Some(line) = self.active() {
            self.scroll.moved_by_key();
            let to = self.model.beside(line, by);
            self.extend(self.model.lines[to].node, window, cx);
        }
    }
}

fn turning(from: f32, to: f32, now: Instant) -> Transition {
    let mut turn = Transition::at(from, FOLD, Duration::ZERO, ease);
    turn.set(to, now);
    turn
}
