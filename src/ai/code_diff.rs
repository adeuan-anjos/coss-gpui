//! CodeDiff: o que mudou num arquivo, linha por linha, com o que saiu em vermelho e
//! o que entrou em verde.
//! **Não existe no coss ui** (extensão, ver [`super`]).
//!
//! O fundo é o do Frame, como no [`super::CodeBlock`]. A conta é feita aqui, dos dois
//! textos inteiros, e uma vez só. As linhas iguais longe de uma mudança ficam
//! dobradas; numa linha trocada por outra parecida, o pedaço que mudou é mais forte.
//! Só as linhas à vista viram texto: um arquivo de 5 mil custa o mesmo que um de 50.
//!
//! Embaixo de uma linha cabe uma nota do app ([`CodeDiff::note`]), com a altura que ela
//! tiver. As notas vão no layout, e as linhas entre elas continuam pintadas à mão.

use std::cell::RefCell;
use std::collections::{BTreeMap, HashMap};
use std::ops::Range;
use std::rc::Rc;
use std::time::Instant;

use crate::badge::{Badge, BadgeVariant};
use crate::button::{Button, ButtonSize, ButtonVariant};
use crate::frame::frame_background;
use crate::icon::IconName;
use crate::kit::{
    AnyElement, App, Bounds, ContentMask, DispatchPhase, ElementId, Entity, HighlightStyle, Hitbox,
    HitboxBehavior, Hsla, InteractiveElement as _, IntoElement, MouseMoveEvent, ParentElement as _,
    Pixels, RenderOnce, Role, ScrollHandle, SharedString, StatefulInteractiveElement as _,
    Styled as _, TextAlign, TextRun, Window, canvas, combine_highlights, div, fill, point,
    prelude::FluentBuilder as _, px, size,
};
use crate::scroll_area::ScrollArea;
use crate::style::tabular_nums;
use crate::theme::{ActiveTheme, Theme, radius, with_alpha};

use super::AiText;
use super::ansi::Runs;
use super::code_block::{
    CODE_LINE, CODE_SIZE, FONT_MONO, code_header, columns, copy_control, mono, mono_font, runs_in,
};
use super::motion::{Glide, frame_now};

const MAX_HEIGHT: f32 = 320.;
/// Quantas linhas iguais ficam em volta de uma mudança.
const CONTEXT: usize = 3;
/// Dobrar menos que isto esconderia quase nada.
const FOLD: usize = 4;
/// Quantas diferenças a conta procura antes de desistir de alinhar: dois arquivos
/// sem nada em comum são um que saiu e outro que entrou.
const EFFORT: usize = 1000;
/// Uma linha maior que isto, em bytes, aparece cortada: um arquivo minificado é uma
/// linha só, de vários megabytes. Copiar leva tudo.
const LONGEST: usize = 2000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    Same,
    Removed,
    Added,
    /// Linhas iguais dobradas: quantas, e a primeira delas no texto antigo.
    Fold(usize, usize),
}

/// Uma linha da peça.
#[derive(Clone, Debug)]
struct Row {
    kind: Kind,
    /// A linha no texto antigo e no novo, a partir de 0.
    old: Option<usize>,
    new: Option<usize>,
    /// O pedaço que mudou, em bytes da linha.
    mark: Option<Range<usize>>,
}

impl Row {
    fn is(&self, at: DiffLine) -> bool {
        let line = match at.side {
            DiffSide::Old => self.old,
            DiffSide::New => self.new,
        };
        line.is_some_and(|line| line + 1 == at.line)
    }

    /// Como o app a chama: uma linha igual dos dois lados é a do texto novo.
    fn at(&self) -> Option<DiffLine> {
        let (side, line) = match (self.new, self.old) {
            (Some(line), _) => (DiffSide::New, line),
            (None, Some(line)) => (DiffSide::Old, line),
            _ => return None,
        };
        Some(DiffLine {
            side,
            line: line + 1,
        })
    }
}

/// De que texto é uma linha de um [`CodeDiff`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum DiffSide {
    /// O de antes: uma linha que saiu.
    Old,
    /// O de depois: uma linha que entrou, ou que não mudou.
    New,
}

/// Uma linha de um [`CodeDiff`], com o número que aparece ao lado dela (a partir de 1).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct DiffLine {
    pub side: DiffSide,
    pub line: usize,
}

impl DiffLine {
    pub fn old(line: usize) -> Self {
        Self {
            side: DiffSide::Old,
            line,
        }
    }

    pub fn new(line: usize) -> Self {
        Self {
            side: DiffSide::New,
            line,
        }
    }
}

/// As linhas de um texto, sem as quebras. Uma quebra no fim não é mais uma linha.
fn lines(text: &str) -> Vec<Range<usize>> {
    let mut out = Vec::new();
    let mut start = 0;
    for (ix, _) in text.match_indices('\n') {
        let end = if text[start..ix].ends_with('\r') {
            ix - 1
        } else {
            ix
        };
        out.push(start..end);
        start = ix + 1;
    }
    if start < text.len() {
        out.push(start..text.len());
    }
    out
}

/// O caminho mais curto de `a` a `b` (Myers): para cada linha, se ela fica, sai ou
/// entra. `None` se eles diferem demais.
fn shortest(a: &[u32], b: &[u32], effort: usize) -> Option<Vec<Kind>> {
    // Sem um dos lados, não há o que alinhar.
    if a.is_empty() || b.is_empty() {
        let mut out = vec![Kind::Removed; a.len()];
        out.resize(a.len() + b.len(), Kind::Added);
        return Some(out);
    }
    let (n, m) = (a.len() as isize, b.len() as isize);
    let limit = (a.len() + b.len()).min(effort) as isize;
    let offset = limit + 1;
    let mut far = vec![0isize; (2 * limit + 3) as usize];
    let mut trace: Vec<Vec<i32>> = Vec::new();
    let keep = |far: &[isize], d: isize| -> Vec<i32> {
        far[(offset - d) as usize..=(offset + d) as usize]
            .iter()
            .map(|x| *x as i32)
            .collect()
    };
    let mut found = false;
    'search: for d in 0..=limit {
        let mut k = -d;
        while k <= d {
            let at = (k + offset) as usize;
            let mut x = if k == -d || (k != d && far[at - 1] < far[at + 1]) {
                far[at + 1]
            } else {
                far[at - 1] + 1
            };
            while x < n && x - k < m && x - k >= 0 && a[x as usize] == b[(x - k) as usize] {
                x += 1;
            }
            far[at] = x;
            if x >= n && x - k >= m {
                trace.push(keep(&far, d));
                found = true;
                break 'search;
            }
            k += 2;
        }
        // Só a faixa que este passo tocou: a memória cresce com o quadrado das
        // diferenças, não com o tamanho dos arquivos.
        trace.push(keep(&far, d));
    }
    if !found {
        return None;
    }
    let (mut x, mut y) = (n, m);
    let mut out = Vec::new();
    for d in (0..trace.len() as isize).rev() {
        let k = x - y;
        let (from_k, from_x) = if d == 0 {
            (0, 0)
        } else {
            let before = &trace[(d - 1) as usize];
            let get = |k: isize| {
                let ix = k + d - 1;
                (0..before.len() as isize)
                    .contains(&ix)
                    .then(|| before[ix as usize] as isize)
            };
            let (down, right) = (get(k + 1), get(k - 1));
            if k == -d || (k != d && right.unwrap_or(-1) < down.unwrap_or(-1)) {
                (k + 1, down.unwrap_or(0))
            } else {
                (k - 1, right.unwrap_or(0))
            }
        };
        let from_y = from_x - from_k;
        // Onde a diagonal começa, depois do passo.
        let start_x = if d == 0 {
            0
        } else if from_k == k + 1 {
            from_x
        } else {
            from_x + 1
        };
        while x > start_x {
            out.push(Kind::Same);
            x -= 1;
            y -= 1;
        }
        if d > 0 {
            out.push(if from_k == k + 1 {
                Kind::Added
            } else {
                Kind::Removed
            });
            (x, y) = (from_x, from_y);
        }
    }
    out.reverse();
    Some(out)
}

/// Como o [`shortest`], sem as linhas que só um dos lados tem: elas saem ou entram de
/// qualquer jeito, e contá-las custaria o quadrado delas.
fn align(a: &[u32], b: &[u32], effort: usize) -> Option<Vec<Kind>> {
    let ids = a.iter().chain(b).max().map_or(0, |id| *id as usize + 1);
    let (mut in_a, mut in_b) = (vec![false; ids], vec![false; ids]);
    a.iter().for_each(|id| in_a[*id as usize] = true);
    b.iter().for_each(|id| in_b[*id as usize] = true);
    let both = |side: &[u32]| -> Vec<u32> {
        side.iter()
            .copied()
            .filter(|id| in_a[*id as usize] && in_b[*id as usize])
            .collect()
    };
    let steps = shortest(&both(a), &both(b), effort)?;
    let mut out = Vec::with_capacity(a.len() + b.len());
    let (mut x, mut y) = (0, 0);
    // Antes de cada passo, as que ficaram de fora.
    let alone = |x: &mut usize, y: &mut usize, out: &mut Vec<Kind>| {
        while a.get(*x).is_some_and(|id| !in_b[*id as usize]) {
            out.push(Kind::Removed);
            *x += 1;
        }
        while b.get(*y).is_some_and(|id| !in_a[*id as usize]) {
            out.push(Kind::Added);
            *y += 1;
        }
    };
    for step in steps {
        alone(&mut x, &mut y, &mut out);
        x += usize::from(step != Kind::Added);
        y += usize::from(step != Kind::Removed);
        out.push(step);
    }
    alone(&mut x, &mut y, &mut out);
    Some(out)
}

/// Que linha nova é cada linha que saiu: na ordem, a primeira parecida que vem. Num
/// bloco grande, uma a uma.
fn pairs(gone: &[&str], came: &[&str]) -> Vec<(usize, usize, Range<usize>, Range<usize>)> {
    const BLOCK: usize = 40;
    let mut out = Vec::new();
    let mut next = 0;
    for (ix, old) in gone.iter().enumerate() {
        // Linhas enormes não valem a comparação.
        let near = |to: usize| {
            let new = came[to];
            (old.len().max(new.len()) <= LONGEST)
                .then(|| changed(old, new))
                .flatten()
                .map(|(a, b)| (ix, to, a, b))
        };
        let found = if gone.len().max(came.len()) > BLOCK {
            (ix < came.len()).then(|| near(ix)).flatten()
        } else {
            (next..came.len()).find_map(near)
        };
        if let Some(pair) = found {
            next = pair.1 + 1;
            out.push(pair);
        }
    }
    out
}

/// O pedaço que mudou entre duas linhas parecidas, em cada uma. Linhas sem muito em
/// comum não têm pedaço: mudaram inteiras.
fn changed(old: &str, new: &str) -> Option<(Range<usize>, Range<usize>)> {
    let head: usize = old
        .chars()
        .zip(new.chars())
        .take_while(|(a, b)| a == b)
        .map(|(c, _)| c.len_utf8())
        .sum();
    let tail: usize = old[head..]
        .chars()
        .rev()
        .zip(new[head..].chars().rev())
        .take_while(|(a, b)| a == b)
        .map(|(c, _)| c.len_utf8())
        .sum();
    // O recuo é igual em qualquer par de linhas: não conta como parecido.
    let shared = old[..head].trim_start().len() + old[old.len() - tail..].trim_end().len();
    let longest = old.trim().len().max(new.trim().len());
    if shared * 3 < longest || (head == old.len() && head == new.len()) {
        return None;
    }
    // Palavras inteiras: "3" virando "31" mostra o número, não um dígito. Só quando o
    // corte cai no meio de uma: um argumento a mais não marca o de antes.
    let word = |c: char| c.is_alphanumeric() || c == '_';
    let first = |text: &str| text.chars().next().is_some_and(word);
    let last = |text: &str| text.chars().next_back().is_some_and(word);
    let (old_end, new_end) = (old.len() - tail, new.len() - tail);
    let run = |chars: &mut dyn Iterator<Item = char>| -> usize {
        chars.take_while(|c| word(*c)).map(char::len_utf8).sum()
    };
    let back = if first(&old[head..]) || first(&new[head..]) {
        run(&mut old[..head].chars().rev())
    } else {
        0
    };
    let on = if last(&old[..old_end]) || last(&new[..new_end]) {
        run(&mut old[old_end..].chars())
    } else {
        0
    };
    Some((head - back..old_end + on, head - back..new_end + on))
}

/// Todas as linhas, sem dobrar.
fn compare(old: &str, new: &str) -> Vec<Row> {
    let (old_lines, new_lines) = (lines(old), lines(new));
    let mut ids: HashMap<&str, u32> = HashMap::new();
    let mut a = Vec::with_capacity(old_lines.len());
    for range in &old_lines {
        let next = ids.len() as u32;
        a.push(*ids.entry(&old[range.clone()]).or_insert(next));
    }
    let mut b = Vec::with_capacity(new_lines.len());
    for range in &new_lines {
        let next = ids.len() as u32;
        b.push(*ids.entry(&new[range.clone()]).or_insert(next));
    }
    // O começo e o fim iguais não entram na conta: quase sempre é quase tudo.
    let shorter = a.len().min(b.len());
    let head = (0..shorter).take_while(|ix| a[*ix] == b[*ix]).count();
    let tail = (0..shorter - head)
        .take_while(|ix| a[a.len() - 1 - ix] == b[b.len() - 1 - ix])
        .count();
    let (left, right) = (&a[head..a.len() - tail], &b[head..b.len() - tail]);
    let middle = align(left, right, EFFORT).unwrap_or_else(|| {
        std::iter::repeat_n(Kind::Removed, left.len())
            .chain(std::iter::repeat_n(Kind::Added, right.len()))
            .collect()
    });
    let kinds = std::iter::repeat_n(Kind::Same, head)
        .chain(middle)
        .chain(std::iter::repeat_n(Kind::Same, tail));

    let (mut at_old, mut at_new) = (0, 0);
    let mut rows: Vec<Row> = Vec::with_capacity(a.len().max(b.len()));
    let (mut gone, mut came): (Vec<usize>, Vec<usize>) = (Vec::new(), Vec::new());
    // Num bloco de mudanças, primeiro tudo o que saiu, depois tudo o que entrou.
    let flush = |gone: &mut Vec<usize>, came: &mut Vec<usize>, rows: &mut Vec<Row>| {
        let olds: Vec<&str> = gone.iter().map(|ix| &old[old_lines[*ix].clone()]).collect();
        let news: Vec<&str> = came.iter().map(|ix| &new[new_lines[*ix].clone()]).collect();
        let mut marks = (vec![None; olds.len()], vec![None; news.len()]);
        for (from, to, old, new) in pairs(&olds, &news) {
            (marks.0[from], marks.1[to]) = (Some(old), Some(new));
        }
        for (line, mark) in gone.drain(..).zip(marks.0) {
            rows.push(Row {
                kind: Kind::Removed,
                old: Some(line),
                new: None,
                mark,
            });
        }
        for (line, mark) in came.drain(..).zip(marks.1) {
            rows.push(Row {
                kind: Kind::Added,
                old: None,
                new: Some(line),
                mark,
            });
        }
    };
    for kind in kinds {
        match kind {
            Kind::Removed => {
                gone.push(at_old);
                at_old += 1;
            }
            Kind::Added => {
                came.push(at_new);
                at_new += 1;
            }
            _ => {
                flush(&mut gone, &mut came, &mut rows);
                rows.push(Row {
                    kind: Kind::Same,
                    old: Some(at_old),
                    new: Some(at_new),
                    mark: None,
                });
                at_old += 1;
                at_new += 1;
            }
        }
    }
    flush(&mut gone, &mut came, &mut rows);
    rows
}

/// Dobra as linhas iguais longe de uma mudança. `open`: as dobras que a pessoa
/// abriu, pelas linhas antigas que cada uma escondia. `noted`: as linhas com uma nota
/// embaixo, que ficam à vista como as que mudaram.
fn fold(rows: &[Row], context: usize, open: &[Range<usize>], noted: &[DiffLine]) -> Vec<Row> {
    let quiet = |row: &Row| row.kind == Kind::Same && !noted.iter().any(|line| row.is(*line));
    let mut out = Vec::with_capacity(rows.len());
    let mut start = 0;
    while start < rows.len() {
        let same = quiet(&rows[start]);
        let end = rows[start..]
            .iter()
            .position(|row| quiet(row) != same)
            .map_or(rows.len(), |length| start + length);
        let run = &rows[start..end];
        // No começo e no fim do arquivo só há mudança de um lado.
        let before = if start == 0 { 0 } else { context };
        let after = if end == rows.len() { 0 } else { context };
        let hidden = run.len().saturating_sub(before + after);
        let first = run.get(before).and_then(|row| row.old).unwrap_or(0);
        let opened = open.iter().any(|lines| lines.contains(&first));
        if same && hidden >= FOLD && !opened {
            out.extend_from_slice(&run[..before]);
            out.push(Row {
                kind: Kind::Fold(hidden, first),
                old: None,
                new: None,
                mark: None,
            });
            out.extend_from_slice(&run[run.len() - after..]);
        } else {
            out.extend_from_slice(run);
        }
        start = end;
    }
    out
}

type OnDecide = Rc<dyn Fn(bool, &mut Window, &mut App)>;
type OnComment = Rc<dyn Fn(DiffLine, &mut Window, &mut App)>;

/// A diferença entre dois textos.
#[derive(IntoElement)]
pub struct CodeDiff {
    id: ElementId,
    old: SharedString,
    new: SharedString,
    title: Option<SharedString>,
    title_end: Vec<AnyElement>,
    context: usize,
    max_height: f32,
    font_family: SharedString,
    highlights: (Rc<Runs>, Rc<Runs>),
    decision: Option<bool>,
    on_decide: Option<OnDecide>,
    on_comment: Option<OnComment>,
    notes: Vec<(DiffLine, AnyElement)>,
}

impl CodeDiff {
    /// O texto de antes e o de depois, inteiros. Um arquivo novo tem o de antes
    /// vazio.
    pub fn new(
        id: impl Into<ElementId>,
        old: impl Into<SharedString>,
        new: impl Into<SharedString>,
    ) -> Self {
        Self {
            id: id.into(),
            old: old.into(),
            new: new.into(),
            title: None,
            title_end: Vec::new(),
            context: CONTEXT,
            max_height: MAX_HEIGHT,
            font_family: FONT_MONO.into(),
            highlights: Default::default(),
            decision: None,
            on_decide: None,
            on_comment: None,
            notes: Vec::new(),
        }
    }

    /// Deixa comentar uma linha: com o ponteiro nela, um botão "+" no começo do código.
    /// Pelo teclado, o Tab chega a ele, e as setas para cima e para baixo o levam de
    /// linha em linha.
    pub fn on_comment(
        mut self,
        handler: impl Fn(DiffLine, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_comment = Some(Rc::new(handler));
        self
    }

    /// Uma peça embaixo de uma linha, na largura do que se vê e com a altura que ela
    /// tiver: o campo de comentar, ou o comentário pronto. A linha dela não fica
    /// dobrada. Duas na mesma linha ficam uma embaixo da outra; uma linha que não existe
    /// não mostra nada.
    pub fn note(mut self, at: DiffLine, element: impl IntoElement) -> Self {
        self.notes.push((at, element.into_any_element()));
        self
    }

    /// O nome do arquivo.
    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// Um elemento no fim da linha do título, antes do botão de copiar.
    pub fn title_end(mut self, element: impl IntoElement) -> Self {
        self.title_end.push(element.into_any_element());
        self
    }

    /// Quantas linhas iguais ficam em volta de cada mudança (padrão: 3).
    pub fn context(mut self, lines: usize) -> Self {
        // Mais que isto é o arquivo inteiro.
        self.context = lines.min(1 << 20);
        self
    }

    /// A altura até começar a rolar (padrão: 320 px).
    pub fn max_height(mut self, height: f32) -> Self {
        self.max_height = height;
        self
    }

    /// Outra fonte. Monoespaçada: as colunas contam com isso.
    pub fn font_family(mut self, family: impl Into<SharedString>) -> Self {
        self.font_family = family.into();
        self
    }

    /// As cores de sintaxe do texto de antes e do de depois: trechos em bytes, em
    /// ordem e sem se cruzar.
    pub fn highlights(
        mut self,
        old: impl IntoIterator<Item = (Range<usize>, HighlightStyle)>,
        new: impl IntoIterator<Item = (Range<usize>, HighlightStyle)>,
    ) -> Self {
        self.highlights = (
            Rc::new(old.into_iter().collect()),
            Rc::new(new.into_iter().collect()),
        );
        self
    }

    /// O que a pessoa já decidiu: `true`, ficou com a mudança.
    pub fn decision(mut self, decision: Option<bool>) -> Self {
        self.decision = decision;
        self
    }

    /// Oferece aceitar ou rejeitar a mudança, enquanto não há decisão.
    pub fn on_decide(mut self, handler: impl Fn(bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_decide = Some(Rc::new(handler));
        self
    }
}

/// Onde cada linha começa e acaba, no texto de antes e no de depois.
type BothLines = (Vec<Range<usize>>, Vec<Range<usize>>);

/// Uma dobra que se abre: as linhas a partir de `end` descem aos poucos, e as novas
/// aparecem atrás delas.
#[derive(Clone, Debug)]
struct Opening {
    end: usize,
    /// Quanto já desceram, de quanto.
    glide: Glide,
    full: f32,
}

/// Quanto a linha `ix` ainda está acima do lugar dela.
fn lag(opening: &[Opening], ix: usize) -> f32 {
    opening
        .iter()
        .filter(|one| ix >= one.end)
        .map(|one| one.full - one.glide.value())
        .sum()
}

/// As notas: embaixo de que linha da peça, em ordem, e a altura de cada uma.
type Heights = Vec<(usize, f32)>;

/// Quanto as notas empurram a linha `ix` para baixo.
fn pushed(notes: &[(usize, f32)], ix: usize) -> f32 {
    let above = notes.iter().take_while(|(row, _)| *row < ix);
    above.map(|(_, height)| height).sum()
}

/// As linhas entre `top` e `top + tall` (em px do conteúdo), com o lugar de cada uma em
/// relação a `top`. Só percorre as que se veem, por maior que seja a dobra que se abre.
fn on_screen(
    count: usize,
    opening: &[Opening],
    notes: &[(usize, f32)],
    top: f32,
    tall: f32,
) -> Vec<(usize, f32)> {
    let mut out = Vec::new();
    let above = (top - pushed(notes, count)).max(0.);
    let mut ix = (above / CODE_LINE) as usize;
    let place = |ix: usize| ix as f32 * CODE_LINE - lag(opening, ix) + pushed(notes, ix) - top;
    while ix < count {
        let y = place(ix);
        if y >= tall {
            break;
        }
        // As que a dobra revela ficam atrás das de depois, até elas descerem.
        let behind = opening.iter().find(|one| {
            let edge = place(one.end);
            ix < one.end && y + CODE_LINE > edge + 0.5
        });
        if let Some(one) = behind {
            ix = one.end;
        } else if y + CODE_LINE <= 0. {
            // Acima do que se vê: direto à primeira que aparece.
            // Uma nota no caminho pode ser alta: a conta para nela.
            let next = notes.iter().find(|(row, _)| *row >= ix);
            let free = next.map_or(usize::MAX, |(row, _)| row + 1 - ix);
            ix += ((-y / CODE_LINE) as usize).min(free).max(1);
        } else {
            out.push((ix, y));
            ix += 1;
        }
    }
    out
}

/// A conta, guardada entre os quadros.
struct State {
    old: SharedString,
    new: SharedString,
    context: usize,
    family: SharedString,
    all: Vec<Row>,
    rows: Rc<Vec<Row>>,
    /// Onde cada linha começa em cada texto.
    lines: Rc<BothLines>,
    counts: (usize, usize),
    /// As dobras abertas, pelas linhas antigas que cada uma escondia.
    open: Vec<Range<usize>>,
    /// As linhas com nota, e a altura da nota de cada uma no último quadro.
    noted: Vec<DiffLine>,
    tall: HashMap<DiffLine, f32>,
    /// A linha do botão de comentar, e se o ponteiro está nela.
    active: Option<usize>,
    hovered: bool,
    /// A largura da linha mais comprida e a de um algarismo.
    width: f32,
    digit: f32,
    /// As dobras que ainda se abrem.
    opening: Vec<Opening>,
    scroll: ScrollHandle,
    ready: bool,
}

impl State {
    fn read(&mut self, diff: &CodeDiff, window: &Window) {
        let same_text = self.ready && self.old == diff.old && self.new == diff.new;
        let noted: Vec<DiffLine> = diff.notes.iter().map(|(at, _)| *at).collect();
        if same_text
            && self.context == diff.context
            && self.family == diff.font_family
            && self.noted == noted
        {
            return;
        }
        self.tall.retain(|at, _| noted.contains(at));
        self.noted = noted;
        let active = self.active.and_then(|ix| self.rows.get(ix)?.at());
        if !same_text {
            self.all = compare(&diff.old, &diff.new);
            self.lines = Rc::new((lines(&diff.old), lines(&diff.new)));
            let count = |kind| self.all.iter().filter(|row| row.kind == kind).count();
            self.counts = (count(Kind::Added), count(Kind::Removed));
            // Com o texto de antes igual, as dobras abertas continuam abertas: o que
            // chega é mais do texto novo.
            if self.old != diff.old {
                self.open.clear();
            }
        }
        // Uma dobra que ainda se abre segue se abrindo se a linha depois dela é a mesma,
        // no mesmo lugar. Com outro contexto ela já não existe.
        let after =
            |rows: &[Row], end: usize| rows.get(end).map(|row| (row.kind, row.old, row.new));
        let ends: Vec<_> = self
            .opening
            .iter()
            .map(|one| after(&self.rows, one.end))
            .collect();
        self.old = diff.old.clone();
        self.new = diff.new.clone();
        self.context = diff.context;
        self.family = diff.font_family.clone();
        self.ready = true;
        self.fold();
        self.active = active.and_then(|at| self.rows.iter().position(|row| row.is(at)));
        let rows = self.rows.clone();
        let mut ends = ends.into_iter();
        self.opening
            .retain(|one| ends.next() == Some(after(&rows, one.end)));

        let font = mono_font(self.family.clone());
        let measure = |text: &str| {
            let mut run = window.text_style().to_run(text.len());
            run.font = font.clone();
            f32::from(
                window
                    .text_system()
                    .layout_line(text, px(CODE_SIZE), &[run], None)
                    .width,
            )
        };
        self.digit = measure("0");
        let longest = self
            .all
            .iter()
            .map(|row| self.line(row))
            .max_by_key(|line| columns(line))
            .unwrap_or_default();
        self.width = measure(longest).ceil();
    }

    /// Abre a dobra que começa na linha antiga `first`.
    fn unfold(&mut self, first: usize, now: Instant, reduce: bool) {
        let place = self
            .rows
            .iter()
            .enumerate()
            .find_map(|(at, row)| match row.kind {
                Kind::Fold(count, start) if start == first => Some((at, count)),
                _ => None,
            });
        let Some((at, count)) = place else {
            return;
        };
        self.open.push(first..first + count);
        self.fold();
        self.active = None;
        let more = count.saturating_sub(1);
        for one in &mut self.opening {
            if one.end > at {
                one.end += more;
            }
        }
        if !reduce {
            self.opening.push(Opening {
                end: at + count,
                glide: Glide::new(0., now),
                full: more as f32 * CODE_LINE,
            });
        }
    }

    fn fold(&mut self) {
        self.rows = Rc::new(fold(&self.all, self.context, &self.open, &self.noted));
    }

    fn line(&self, row: &Row) -> &str {
        line_of(row, &self.old, &self.new, &self.lines)
    }
}

fn line_of<'a>(row: &Row, old: &'a str, new: &'a str, lines: &BothLines) -> &'a str {
    match (row.new, row.old) {
        (Some(ix), _) => short(&new[lines.1[ix].clone()]),
        (None, Some(ix)) => short(&old[lines.0[ix].clone()]),
        _ => "",
    }
}

/// O que se mostra de uma linha.
fn short(line: &str) -> &str {
    &line[..line.floor_char_boundary(LONGEST)]
}

/// A cor de uma linha que saiu ou entrou.
fn tone(kind: Kind, theme: &Theme) -> Option<(Hsla, Hsla)> {
    match kind {
        Kind::Added => Some((theme.success, theme.success_foreground)),
        Kind::Removed => Some((theme.destructive, theme.destructive_foreground)),
        _ => None,
    }
}

/// O fundo de uma linha que mudou e o do pedaço que mudou nela.
const BAND: f32 = 0.12;
const MARK: f32 = 0.24;
/// O espaço da barra de rolagem: as faixas param antes dele, quando há o que rolar.
const BAR: f32 = 10.;
/// Em volta dos números.
const PAD: f32 = 10.;

/// A coluna dos números: quantos algarismos cabem e a largura dela.
fn gutter(digits: usize, digit: f32) -> f32 {
    let number = digits as f32 * digit;
    (PAD + number + PAD + number + PAD + digit + PAD).ceil()
}

/// O que as camadas pintadas à mão precisam saber.
#[derive(Clone)]
struct Paint {
    rows: Rc<Vec<Row>>,
    scroll: ScrollHandle,
    family: SharedString,
    digits: usize,
    digit: f32,
    gutter: f32,
    opening: Rc<Vec<Opening>>,
    /// Medidas neste quadro, antes de pintar.
    notes: Rc<RefCell<Heights>>,
    old: SharedString,
    new: SharedString,
    lines: Rc<BothLines>,
    highlights: (Rc<Runs>, Rc<Runs>),
    theme: Theme,
}

impl Paint {
    /// As linhas à vista em `bounds`, com o topo de cada uma. A rolagem é a deste
    /// quadro: lida ao pintar, e não ao montar, nada fica um quadro atrás, nem numa
    /// rolagem que pula milhares de linhas.
    fn visible(&self, bounds: Bounds<Pixels>) -> Vec<(Pixels, &Row)> {
        self.seen(bounds)
            .into_iter()
            .map(|(ix, y)| (bounds.top() + px(y), &self.rows[ix]))
            .collect()
    }

    fn seen(&self, bounds: Bounds<Pixels>) -> Vec<(usize, f32)> {
        let top = -f32::from(self.scroll.offset().y);
        let tall = f32::from(bounds.size.height);
        let notes = self.notes.borrow();
        on_screen(self.rows.len(), &self.opening, &notes, top, tall)
    }

    /// A linha de código em que `y` cai.
    fn row_at(&self, bounds: Bounds<Pixels>, y: Pixels) -> Option<usize> {
        let y = f32::from(y - bounds.top());
        let mut seen = self.seen(bounds).into_iter();
        let (ix, _) = seen.find(|(_, top)| (*top..top + CODE_LINE).contains(&y))?;
        self.rows[ix].at().map(|_| ix)
    }

    /// As cores de uma linha: as do app e o pedaço que mudou.
    fn runs(&self, row: &Row, text: &str, base: &TextRun) -> Vec<TextRun> {
        let (source, runs, range) = match (row.new, row.old) {
            (Some(line), _) => (&self.new, &self.highlights.1, self.lines.1[line].clone()),
            (None, Some(line)) => (&self.old, &self.highlights.0, self.lines.0[line].clone()),
            _ => return Vec::new(),
        };
        let range = range.start..range.start + text.len();
        let colors = runs_in(source, runs, range);
        let mark = row
            .mark
            .as_ref()
            .zip(tone(row.kind, &self.theme))
            .map(|(mark, (color, _))| {
                let style = HighlightStyle {
                    background_color: Some(with_alpha(color, MARK)),
                    ..HighlightStyle::default()
                };
                (mark.start.min(text.len())..mark.end.min(text.len()), style)
            })
            .filter(|(mark, _)| !mark.is_empty());
        let mut out: Vec<TextRun> = Vec::new();
        let mut at = 0;
        let mut push = |to: usize, style: HighlightStyle| {
            if to > at {
                out.push(TextRun {
                    len: to - at,
                    color: style.color.unwrap_or(base.color),
                    background_color: style.background_color,
                    underline: style.underline,
                    strikethrough: style.strikethrough,
                    font: crate::kit::Font {
                        weight: style.font_weight.unwrap_or(base.font.weight),
                        style: style.font_style.unwrap_or(base.font.style),
                        ..base.font.clone()
                    },
                });
                at = to;
            }
        };
        for (range, style) in combine_highlights(colors, mark) {
            push(range.start, HighlightStyle::default());
            push(range.end, style);
        }
        push(text.len(), HighlightStyle::default());
        out
    }

    fn paint(&self, bounds: Bounds<Pixels>, window: &mut Window, cx: &mut App) {
        let base = TextRun {
            font: mono_font(self.family.clone()),
            color: self.theme.foreground,
            ..window.text_style().to_run(0)
        };
        // As faixas e o código param antes da barra de rolagem.
        let bar = if self.scroll.max_offset().y > px(0.) {
            px(BAR)
        } else {
            px(0.)
        };
        let visible = self.visible(bounds);
        for (top, row) in &visible {
            let top = *top;
            if let Some((color, _)) = tone(row.kind, &self.theme) {
                window.paint_quad(fill(
                    Bounds::new(
                        point(bounds.left(), top),
                        size(bounds.size.width - bar, px(CODE_LINE)),
                    ),
                    with_alpha(color, BAND),
                ));
            }
        }
        self.numbers(bounds, &visible, &base, window, cx);
        // O código anda para os lados atrás da coluna dos números, que não anda.
        let left = bounds.left() + px(self.gutter - PAD);
        let area = Bounds::from_corners(
            point(left, bounds.top()),
            point((bounds.right() - bar).max(left), bounds.bottom()),
        );
        let x = bounds.left() + px(self.gutter) + self.scroll.offset().x;
        window.with_content_mask(Some(ContentMask { bounds: area }), |window| {
            for (top, row) in &visible {
                let top = *top;
                let text = line_of(row, &self.old, &self.new, &self.lines);
                if text.is_empty() {
                    continue;
                }
                let runs = self.runs(row, text, &base);
                let line = window.text_system().shape_line(
                    text.to_string().into(),
                    px(CODE_SIZE),
                    &runs,
                    None,
                );
                let at = point(x, top);
                line.paint_background(at, px(CODE_LINE), TextAlign::Left, None, window, cx)
                    .ok();
                line.paint(at, px(CODE_LINE), TextAlign::Left, None, window, cx)
                    .ok();
            }
        });
    }

    fn numbers(
        &self,
        bounds: Bounds<Pixels>,
        visible: &[(Pixels, &Row)],
        base: &TextRun,
        window: &mut Window,
        cx: &mut App,
    ) {
        let number = self.digits as f32 * self.digit;
        let mut write = |text: String, right: f32, top: Pixels, color: Hsla| {
            let run = TextRun {
                len: text.len(),
                color,
                ..base.clone()
            };
            let line = window
                .text_system()
                .shape_line(text.into(), px(CODE_SIZE), &[run], None);
            let at = point(bounds.left() + px(right) - line.width, top);
            line.paint(at, px(CODE_LINE), TextAlign::Left, None, window, cx)
                .ok();
        };
        for (top, row) in visible {
            let top = *top;
            let color =
                tone(row.kind, &self.theme).map_or(self.theme.muted_foreground, |(_, color)| color);
            if let Some(ix) = row.old {
                write((ix + 1).to_string(), PAD + number, top, color);
            }
            if let Some(ix) = row.new {
                write((ix + 1).to_string(), 2. * (PAD + number), top, color);
            }
            // Também para quem não distingue as cores.
            let sign = match row.kind {
                Kind::Added => "+",
                Kind::Removed => "−",
                _ => continue,
            };
            let right = 3. * PAD + 2. * number + self.digit;
            write(sign.into(), right, top, color);
        }
    }
}

/// Guarda a linha embaixo do ponteiro, também quando é o código que anda e o ponteiro
/// fica parado.
fn track_row(
    paint: &Paint,
    state: &Entity<State>,
    bounds: Bounds<Pixels>,
    hitbox: Hitbox,
    window: &mut Window,
    cx: &mut App,
) {
    let update = {
        let (paint, state) = (paint.clone(), state.clone());
        move |window: &mut Window, cx: &mut App| {
            let y = window.mouse_position().y;
            let row = hitbox
                .is_hovered(window)
                .then(|| paint.row_at(bounds, y))
                .flatten();
            let now = state.read(cx);
            if now.hovered != row.is_some() || row.is_some() && now.active != row {
                state.update(cx, |state, cx| {
                    state.hovered = row.is_some();
                    state.active = row.or(state.active);
                    cx.notify();
                });
            }
        }
    };
    let later = update.clone();
    window.defer(cx, move |window, cx| {
        // Com o teclado, a linha é a que as setas escolheram.
        if !window.last_input_was_keyboard() {
            later(window, cx);
        }
    });
    window.on_mouse_event(move |_: &MouseMoveEvent, phase, window, cx| {
        if phase == DispatchPhase::Bubble {
            update(window, cx);
        }
    });
}

/// O botão que comenta uma linha. É um só, que muda de linha: o foco não se perde.
struct Comment {
    id: ElementId,
    state: Entity<State>,
    row: usize,
    at: DiffLine,
    label: SharedString,
    hovered: bool,
    top: f32,
    left: f32,
    max_height: f32,
    paint: Paint,
    on_comment: OnComment,
}

impl Comment {
    /// Cabe na linha.
    const SIZE: f32 = 18.;

    fn render(self, window: &mut Window, cx: &mut App) -> AnyElement {
        let (focus, focused) =
            crate::popup::focus_visible_within((self.id.clone(), "comment"), window, cx);
        let visible = self.hovered || focused;
        let (key, line) = (self.id.clone(), self.at.line);
        let (on_comment, at) = (self.on_comment.clone(), self.at);
        let button = Button::new((self.id.clone(), "comment-button"))
            .size(ButtonSize::Xs)
            .icon_sized(IconName::Plus, 12.)
            // 12 px do ícone, 2 de folga e 1 de borda de cada lado.
            .h_auto()
            .padding_x(2.)
            .padding_y(2.)
            .radius(radius::SM)
            .accessibility_label(self.label.clone())
            .on_click(move |_, window, cx| on_comment(at, window, cx));
        div()
            .absolute()
            .top(px(self.top + (CODE_LINE - Self::SIZE) / 2.))
            .left(px(self.left - Self::SIZE / 2.))
            .size(px(Self::SIZE))
            .track_focus(&focus)
            .when(!visible, |this| this.opacity(0.))
            .on_key_down(move |event, _, cx| {
                let down = match event.keystroke.key.as_str() {
                    "up" => false,
                    "down" => true,
                    _ => return,
                };
                cx.stop_propagation();
                self.step(down, cx);
            })
            .child(crate::probe::wrap(
                button,
                move || crate::probe::key(&key, "comment"),
                "diff-comment",
                Some(if visible { line as f32 } else { 0. }),
                true,
            ))
            .into_any_element()
    }

    /// Leva o botão à linha de código seguinte, ou à anterior, e a põe na vista.
    fn step(&self, down: bool, cx: &mut App) {
        let rows = &self.paint.rows;
        let is_code = |ix: &usize| rows[*ix].at().is_some();
        let next = if down {
            (self.row + 1..rows.len()).find(is_code)
        } else {
            (0..self.row).rev().find(is_code)
        };
        let Some(row) = next else {
            return;
        };
        let top = row as f32 * CODE_LINE - lag(&self.paint.opening, row)
            + pushed(&self.paint.notes.borrow(), row);
        let scroll = &self.paint.scroll;
        let from = -f32::from(scroll.offset().y);
        let tall = f32::from(scroll.bounds().size.height).min(self.max_height);
        let to = from.min(top).max(top + CODE_LINE - tall);
        if to != from {
            scroll.set_offset(point(scroll.offset().x, px(-to)));
        }
        self.state.update(cx, |state, cx| {
            state.active = Some(row);
            cx.notify();
        });
    }
}

impl RenderOnce for CodeDiff {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let background = frame_background(&theme);
        let state = window.use_keyed_state((self.id.clone(), "diff"), cx, |_, _| State {
            old: SharedString::default(),
            new: SharedString::default(),
            context: 0,
            family: SharedString::default(),
            all: Vec::new(),
            rows: Rc::default(),
            lines: Rc::default(),
            counts: (0, 0),
            open: Vec::new(),
            noted: Vec::new(),
            tall: HashMap::new(),
            active: None,
            hovered: false,
            width: 0.,
            digit: 0.,
            opening: Vec::new(),
            scroll: ScrollHandle::default(),
            ready: false,
        });
        let now = frame_now(window, cx);
        let reduce = cx.reduce_motion();
        let opening = state.update(cx, |state, _| {
            state.read(&self, window);
            for one in &mut state.opening {
                one.glide.toward(one.full, now);
            }
            state.opening.retain(|one| one.glide.moving() && !reduce);
            state.opening.clone()
        });
        if !opening.is_empty() {
            window.request_animation_frame();
        }
        let read = state.read(cx);
        let (rows, lines, scroll) = (read.rows.clone(), read.lines.clone(), read.scroll.clone());
        let (added, removed) = read.counts;
        let digits = lines.0.len().max(lines.1.len()).to_string().len();
        let gutter = gutter(digits, read.digit);
        let width = read.width;
        // As notas de cada linha, e a altura que tinham no último quadro.
        let mut notes: BTreeMap<usize, (DiffLine, Vec<AnyElement>)> = BTreeMap::new();
        for (at, element) in std::mem::take(&mut self.notes) {
            if let Some(ix) = rows.iter().position(|row| row.is(at)) {
                let same = notes.entry(ix).or_insert_with(|| (at, Vec::new()));
                same.1.push(element);
            }
        }
        let heights: Heights = notes
            .iter()
            .map(|(ix, (at, _))| (*ix, read.tall.get(at).copied().unwrap_or(0.)))
            .collect();
        let (active, hovered, digit) = (read.active, read.hovered, read.digit);
        let paint = Paint {
            rows: rows.clone(),
            scroll: scroll.clone(),
            family: self.font_family.clone(),
            digits,
            digit: read.digit,
            gutter,
            opening: Rc::new(opening.clone()),
            notes: Rc::new(RefCell::new(heights.clone())),
            old: self.old.clone(),
            new: self.new.clone(),
            lines: lines.clone(),
            highlights: self.highlights.clone(),
            theme,
        };

        let words = AiText::current(cx).clone();
        let top = -f32::from(scroll.offset().y);
        // Com sobra dos dois lados: a rolagem ainda anda depois de o quadro ser montado.
        const SPARE: f32 = 12. * CODE_LINE;
        let shown: Vec<(usize, f32)> = on_screen(
            rows.len(),
            &opening,
            &heights,
            top - SPARE,
            self.max_height + 2. * SPARE,
        )
        .into_iter()
        .map(|(ix, y)| (ix, y + top - SPARE))
        .collect();
        let first_seen = shown
            .iter()
            .find(|(ix, y)| *y >= top && rows[*ix].at().is_some());
        let first_seen = first_seen.map(|(ix, _)| *ix);
        // As linhas entre duas notas são um bloco do layout. O lugar de uma linha é
        // contado a partir do bloco dela.
        let place = |ix: usize| ix as f32 * CODE_LINE - lag(&opening, ix);
        let block = |ix: usize| heights.partition_point(|(row, _)| *row < ix);
        let start = |block: usize| block.checked_sub(1).map_or(0, |last| heights[last].0 + 1);
        let within = |ix: usize| place(ix) - place(start(block(ix)));
        let folds: Vec<(usize, f32, usize, usize)> = shown
            .iter()
            .filter_map(|(ix, _)| match rows[*ix].kind {
                Kind::Fold(count, first) => Some((block(*ix), within(*ix), count, first)),
                _ => None,
            })
            .collect();
        // O código é pintado à mão: o leitor de tela lê daqui, linha por linha.
        let spoken: Vec<_> = if window.is_a11y_active() {
            shown
                .into_iter()
                .filter(|(ix, _)| !matches!(rows[*ix].kind, Kind::Fold(..)))
                .map(|(ix, _)| {
                    let row = &rows[ix];
                    let text = line_of(row, &self.old, &self.new, &lines);
                    let label = match (row.kind, row.new, row.old) {
                        (Kind::Added, Some(line), _) => (words.diff_added)(line + 1, text),
                        (Kind::Removed, _, Some(line)) => (words.diff_removed)(line + 1, text),
                        (_, Some(line), _) => (words.diff_line)(line + 1, text),
                        _ => text.to_string().into(),
                    };
                    let line = div()
                        .id(("line", ix))
                        .role(Role::Paragraph)
                        .aria_label(label)
                        .absolute()
                        .top(px(within(ix)))
                        .left_0()
                        .w_full()
                        .h(px(CODE_LINE));
                    (block(ix), line.into_any_element())
                })
                .collect()
        } else {
            Vec::new()
        };
        let unfold = |(block, y, count, first): (usize, f32, usize, usize)| {
            let state = state.clone();
            let part = format!("fold-{first}");
            let key = crate::probe::key(&self.id, &part);
            let label = (words.diff_unchanged)(count);
            let line = div()
                .absolute()
                .top(px(y))
                .left(px(gutter - PAD))
                .h(px(CODE_LINE))
                // Não é código: a letra é a da interface.
                .font_family(crate::FONT_SANS)
                .flex()
                .items_center()
                .child(crate::probe::wrap(
                    Button::new((self.id.clone(), SharedString::from(part)))
                        .variant(ButtonVariant::Ghost)
                        .size(ButtonSize::Xs)
                        .h_auto()
                        .padding_y(0.)
                        .accessibility_label((words.diff_show_unchanged)(count))
                        .icon_sized(IconName::ChevronsUpDown, 12.)
                        .icon_color(theme.muted_foreground)
                        .child(div().text_color(theme.muted_foreground).child(label))
                        .on_click(move |_, window, cx| {
                            let (now, reduce) = (frame_now(window, cx), cx.reduce_motion());
                            state.update(cx, |state, cx| {
                                state.unfold(first, now, reduce);
                                cx.notify();
                            })
                        }),
                    move || key,
                    "diff-fold",
                    Some(count as f32),
                    true,
                ));
            (block, line.into_any_element())
        };
        let mut over: Vec<(usize, AnyElement)> = spoken;
        over.extend(folds.into_iter().map(unfold));
        if let Some(on_comment) = self.on_comment.clone() {
            let shown = active.filter(|ix| rows[*ix].at().is_some());
            let on = shown.or(first_seen);
            over.extend(on.and_then(|ix| {
                let button = Comment {
                    id: self.id.clone(),
                    state: state.clone(),
                    row: ix,
                    at: rows[ix].at()?,
                    label: (words.diff_comment)(rows[ix].at()?),
                    hovered: hovered && shown.is_some(),
                    top: within(ix),
                    // A coluna dos sinais, que não anda para os lados.
                    left: gutter - PAD - digit / 2. - f32::from(scroll.offset().x),
                    max_height: self.max_height,
                    paint: paint.clone(),
                    on_comment,
                };
                Some((block(ix), button.render(window, cx)))
            }));
        }
        let scale = window.scale_factor();
        // Só o tamanho do código, para a rolagem, e o que se clica.
        let mut blocks: Vec<Vec<AnyElement>> = Vec::new();
        blocks.resize_with(heights.len() + 1, Vec::new);
        for (block, element) in over {
            blocks[block].push(element);
        }
        let end = |block: usize| match heights.get(block) {
            Some((row, _)) => place(row + 1),
            None => rows.len() as f32 * CODE_LINE - lag(&opening, usize::MAX),
        };
        let code = |(ix, children): (usize, Vec<AnyElement>)| {
            let height = (end(ix) - place(start(ix))).max(0.);
            mono(div(), self.font_family.clone())
                .relative()
                .w_full()
                .min_w(px(gutter + width + 24.))
                .h(px((height * scale).round() / scale))
                .overflow_y_hidden()
                .children(children)
        };
        let mut codes = blocks.into_iter().enumerate().map(code);
        let content = if notes.is_empty() {
            div().children(codes).into_any_element()
        } else {
            let mut content = div()
                .flex()
                .flex_col()
                .w_full()
                .children(codes.next().map(|code| code.flex_none()));
            let view = scroll.bounds().size.width;
            for (ix, (at, elements)) in notes.into_values().enumerate() {
                let (state, heights) = (state.clone(), paint.notes.clone());
                let handle = scroll.clone();
                let measure = canvas(
                    move |bounds, window, cx| {
                        let height = f32::from(bounds.size.height);
                        heights.borrow_mut()[ix].1 = height;
                        let before = state.update(cx, |state, _| state.tall.insert(at, height));
                        // A largura da área só se sabe depois do layout.
                        if before != Some(height) || handle.bounds().size.width != view {
                            window.request_animation_frame();
                        }
                    },
                    |_, _, _, _| {},
                );
                let note = div()
                    .relative()
                    // Na largura do que se vê, e parada quando o código anda para os lados.
                    .left(-scroll.offset().x)
                    .flex_none()
                    .flex()
                    .flex_col()
                    .gap(px(6.))
                    .px(px(10.))
                    .py(px(6.))
                    .map(|this| match view > px(0.) {
                        true => this.w(view),
                        false => this.w(px(0.)).min_w_full(),
                    })
                    .children(elements)
                    .child(measure.absolute().inset_0());
                content = content
                    .child(note)
                    .children(codes.next().map(|code| code.flex_none()));
            }
            content.into_any_element()
        };

        let name = self
            .title
            .clone()
            .unwrap_or_else(|| words.diff_changes.clone());
        let summary = if added + removed == 0 && self.old != self.new {
            format!("{name}: {}", words.diff_endings).into()
        } else {
            (words.diff_summary)(&name, added, removed)
        };
        let count = |value: usize, sign: &str, color: Hsla| {
            (value > 0).then(|| div().text_color(color).child(format!("{sign}{value}")))
        };
        // Só o fim das linhas mudou, ou a quebra do fim: sem dizer, pareceria que não há
        // diferença nenhuma.
        let endings = added + removed == 0 && self.old != self.new;
        let mut end = vec![
            div()
                .flex()
                .flex_none()
                .gap(px(6.))
                .font_features(tabular_nums())
                .when(endings, |this| this.child(words.diff_endings.clone()))
                .children(count(added, "+", theme.success_foreground))
                .children(count(removed, "−", theme.destructive_foreground))
                .into_any_element(),
        ];
        end.extend(self.decision.map(|accepted| {
            Badge::new((self.id.clone(), "decision"))
                .variant(if accepted {
                    BadgeVariant::Success
                } else {
                    BadgeVariant::Outline
                })
                .label(if accepted {
                    words.diff_accepted.clone()
                } else {
                    words.diff_rejected.clone()
                })
                .into_any_element()
        }));
        end.extend(self.title_end);
        let copy = copy_control(&self.id, self.new.clone(), window, cx);
        let header = code_header(
            Some(name.into_any_element()),
            end,
            Some(copy),
            false,
            theme.muted_foreground,
        );
        let decide = self
            .on_decide
            .filter(|_| self.decision.is_none())
            .map(|handler| {
                let button = |part: &'static str, label: SharedString, variant, accepted| {
                    let handler = handler.clone();
                    let key = self.id.clone();
                    crate::probe::wrap(
                        Button::new((self.id.clone(), part))
                            .size(ButtonSize::Sm)
                            .variant(variant)
                            .label(label)
                            .on_click(move |_, window, cx| handler(accepted, window, cx)),
                        move || crate::probe::key(&key, part),
                        "diff-decision",
                        None,
                        true,
                    )
                };
                div()
                    .flex()
                    .justify_end()
                    .gap(px(8.))
                    .px(px(10.))
                    .pt(px(10.))
                    .child(button(
                        "reject",
                        words.diff_reject.clone(),
                        ButtonVariant::Ghost,
                        false,
                    ))
                    .child(button(
                        "accept",
                        words.diff_accept.clone(),
                        ButtonVariant::Default,
                        true,
                    ))
            });
        let key = self.id.clone();
        let comments = self.on_comment.is_some();
        div()
            .id(self.id.clone())
            .role(Role::Region)
            .aria_label(summary)
            .relative()
            .flex()
            .flex_col()
            .w_full()
            .min_w_0()
            .rounded(px(radius::LG))
            .bg(background)
            .pb(px(10.))
            .children(crate::probe::here(
                || crate::probe::key(&key, "diff"),
                "code-diff",
                crate::kit::Corners::all(px(radius::LG)),
                Some(rows.len() as f32),
            ))
            .children(self.decision.and_then(|accepted| {
                crate::probe::here(
                    || crate::probe::key(&key, "decided"),
                    "diff-decided",
                    crate::probe::square(),
                    Some(if accepted { 1. } else { 0. }),
                )
            }))
            .child(header)
            .child(
                div()
                    .relative()
                    .w_full()
                    .min_w_0()
                    .overflow_hidden()
                    .child(
                        // Embaixo da rolagem: as barras dela ficam por cima.
                        canvas(
                            move |bounds, window, _| {
                                comments
                                    .then(|| window.insert_hitbox(bounds, HitboxBehavior::Normal))
                            },
                            move |bounds: Bounds<Pixels>, hitbox, window, cx| {
                                if let Some(hitbox) = hitbox {
                                    track_row(&paint, &state, bounds, hitbox, window, cx);
                                }
                                window.with_content_mask(Some(ContentMask { bounds }), |window| {
                                    paint.paint(bounds, window, cx)
                                });
                            },
                        )
                        .absolute()
                        .size_full(),
                    )
                    .child(
                        ScrollArea::new((self.id, "scroll"))
                            .max_height(self.max_height)
                            .track_scroll(&scroll)
                            .child(content),
                    ),
            )
            .children(decide)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Refaz os dois textos a partir das linhas: a prova de que a conta está certa.
    fn check(old: &str, new: &str) -> Vec<Row> {
        let rows = compare(old, new);
        let (a, b) = (lines(old), lines(new));
        let olds: Vec<_> = rows.iter().filter_map(|row| row.old).collect();
        let news: Vec<_> = rows.iter().filter_map(|row| row.new).collect();
        assert_eq!(olds, (0..a.len()).collect::<Vec<_>>(), "{old:?} → {new:?}");
        assert_eq!(news, (0..b.len()).collect::<Vec<_>>(), "{old:?} → {new:?}");
        for row in &rows {
            match row.kind {
                Kind::Same => assert_eq!(
                    old[a[row.old.unwrap()].clone()],
                    new[b[row.new.unwrap()].clone()]
                ),
                Kind::Removed => assert!(row.new.is_none()),
                Kind::Added => assert!(row.old.is_none()),
                Kind::Fold(..) => panic!(),
            }
            if let Some(mark) = &row.mark {
                let line = line_of(row, old, new, &(a.clone(), b.clone()));
                assert!(line.is_char_boundary(mark.start) && line.is_char_boundary(mark.end));
            }
        }
        rows
    }

    #[test]
    fn both_files_come_back_from_the_diff() {
        for (old, new) in [
            ("", ""),
            ("", "a\nb\n"),
            ("a\nb\n", ""),
            ("a\nb\nc", "a\nx\nc"),
            ("a\nb\nc\nd\ne", "b\nc\nx\ne\nf"),
            ("a\r\nb\r\n", "a\nb"),
            ("a\n\n\nb", "\na\n\nb\n\n"),
            ("não é\nção", "não é\nções"),
        ] {
            check(old, new);
        }
        // Textos sorteados, sempre os mesmos.
        let mut seed = 7u32;
        let mut next = |n: u32| {
            seed = seed.wrapping_mul(1_103_515_245).wrapping_add(12_345);
            (seed >> 16) % n
        };
        for _ in 0..400 {
            let mut text = || -> String {
                let count = next(14);
                (0..count).map(|_| format!("{}\n", next(5))).collect()
            };
            let (old, new) = (text(), text());
            check(&old, &new);
        }
    }

    #[test]
    fn the_diff_is_short() {
        let old: String = (0..5000).map(|ix| format!("line {ix}\n")).collect();
        let new = old
            .replace("line 40\n", "line forty\n")
            .replace("line 4900\n", "");
        let rows = check(&old, &new);
        let changed = rows.iter().filter(|row| row.kind != Kind::Same).count();
        assert_eq!(changed, 3);
        // Dois arquivos sem nada em comum: sai um, entra o outro, sem travar.
        let other: String = (0..5000).map(|ix| format!("other {ix}\n")).collect();
        assert_eq!(check(&old, &other).len(), 10_000);
    }

    #[test]
    fn a_new_file_costs_nothing_to_compare() {
        let new: String = (0..200_000).map(|ix| format!("line {ix}\n")).collect();
        let start = Instant::now();
        assert_eq!(compare("", &new).len(), 200_000);
        // Linhas só de um lado não entram na busca, por mais que sejam.
        let old: String = (0..100_000).map(|ix| format!("old {ix}\n")).collect();
        let mixed = format!("{old}line 7\nline 9\n");
        let rows = compare(&mixed, &new);
        let same = rows.iter().filter(|row| row.kind == Kind::Same).count();
        assert_eq!(same, 2);
        // Folgado: sem otimização, num computador ocupado. A busca inteira levava mais.
        assert!(start.elapsed().as_secs() < 5);
    }

    #[test]
    fn a_line_finds_its_pair_past_a_neighbor() {
        let rows = check("obsolete();\nlet count = 10;", "let count = 11;");
        let marks: Vec<_> = rows.iter().map(|row| row.mark.clone()).collect();
        assert_eq!(marks, [None, Some(12..14), Some(12..14)]);
    }

    #[test]
    fn any_context_is_fine() {
        let old: String = (0..30).map(|ix| format!("{ix}\n")).collect();
        let new = old.replace("\n3\n", "\nx\n").replace("\n20\n", "\ny\n");
        let rows = check(&old, &new);
        let diff = CodeDiff::new("x", "", "").context(usize::MAX);
        assert_eq!(fold(&rows, diff.context, &[], &[]).len(), rows.len());
        for context in 0..12 {
            let folded = fold(&rows, context, &[], &[]);
            let hidden: usize = folded
                .iter()
                .map(|row| match row.kind {
                    Kind::Fold(count, _) => count - 1,
                    _ => 0,
                })
                .sum();
            assert_eq!(folded.len() + hidden, rows.len());
        }
    }

    #[test]
    fn opening_a_fold_moves_the_rest_little_by_little() {
        let start = Instant::now();
        let mut opening = vec![Opening {
            end: 10,
            glide: Glide::new(0., start),
            full: 180.,
        }];
        // No primeiro quadro, as de depois estão onde estavam.
        assert_eq!((lag(&opening, 9), lag(&opening, 10)), (0., 180.));
        let mut before = 180.;
        for ms in 1..=1500u64 {
            let full = opening[0].full;
            opening[0]
                .glide
                .toward(full, start + std::time::Duration::from_millis(ms));
            let now = lag(&opening, 10);
            assert!(before - now >= 0. && before - now < 2.);
            before = now;
        }
        assert_eq!(before, 0.);
    }

    #[test]
    fn only_what_is_seen_is_walked() {
        let start = Instant::now();
        let mut opening = vec![Opening {
            end: 100_010,
            glide: Glide::new(0., start),
            full: 100_000. * CODE_LINE,
        }];
        // A dobra de cem mil linhas acaba de se abrir: antes dela 10 linhas, e logo depois
        // as que já estavam ali.
        let seen: Vec<_> = on_screen(200_000, &opening, &[], 0., 320.)
            .into_iter()
            .map(|(ix, _)| ix)
            .collect();
        assert_eq!(seen, (0..10).chain(100_010..100_016).collect::<Vec<_>>());
        // No meio do caminho, e rolado: contíguas na tela, sem buraco nem repetição.
        for ms in [20, 60, 150, 300] {
            let full = opening[0].full;
            opening[0]
                .glide
                .toward(full, start + std::time::Duration::from_millis(ms));
            for top in [0., 137., 90_000., 1_999_000.] {
                let seen = on_screen(200_000, &opening, &[], top, 320.);
                assert!(seen.len() <= 19, "{} linhas", seen.len());
                assert!(
                    seen.windows(2)
                        .all(|w| w[0].0 < w[1].0 && w[1].1 - w[0].1 <= CODE_LINE + 0.6)
                );
            }
        }
    }

    #[test]
    fn many_alike_lines_do_not_stall() {
        let text = |end: &str| -> String {
            (0..40_000)
                .map(|ix| format!("let name_{ix} = call({ix}, {end});\n"))
                .collect()
        };
        let start = Instant::now();
        let rows = compare(&text("old"), &text("new"));
        assert!(rows.iter().all(|row| row.mark.is_some()));
        assert!(start.elapsed().as_secs() < 4);
    }

    #[test]
    fn a_huge_line_is_shown_cut() {
        let line = "é".repeat(1_000_000);
        assert!(short(&line).len() <= LONGEST && !short(&line).is_empty());
        check(&line, &format!("{line}x"));
    }

    #[test]
    fn the_part_that_changed_is_a_whole_word() {
        let cut = |old: &str, new: &str| {
            changed(old, new).map(|(a, b)| (old[a].to_string(), new[b].to_string()))
        };
        let pair = |a: &str, b: &str| Some((a.to_string(), b.to_string()));
        assert_eq!(cut("let a = 3;", "let a = 31;"), pair("3", "31"));
        assert_eq!(
            cut("\"react\": \"19.1.0\"", "\"react\": \"19.2.0\""),
            pair("1", "2")
        );
        assert_eq!(cut("foo(bar)", "foo(bar, baz)"), pair("", ", baz"));
        assert_eq!(cut("    return a;", "    while (true) {}"), None);
        assert_eq!(cut("não é", "não há").map(|_| ()), Some(()));
    }

    #[test]
    fn far_lines_fold_and_open() {
        let old: String = (0..100).map(|ix| format!("{ix}\n")).collect();
        let new = old.replace("\n50\n", "\nfifty\n");
        let rows = check(&old, &new);
        let folded = fold(&rows, 3, &[], &[]);
        let folds: Vec<_> = folded
            .iter()
            .filter_map(|row| match row.kind {
                Kind::Fold(count, first) => Some((count, first)),
                _ => None,
            })
            .collect();
        // 3 linhas de cada lado de uma troca, e as duas pontas dobradas.
        assert_eq!(folds, [(47, 0), (46, 54)]);
        assert_eq!(folded.len(), 2 + 3 + 2 + 3);
        let opened = fold(&rows, 3, std::slice::from_ref(&(0..47)), &[]);
        assert_eq!(opened.len(), 47 + 3 + 2 + 3 + 1);
        // Iguais: uma dobra só, e nenhuma se são poucas linhas.
        assert_eq!(fold(&check(&old, &old), 3, &[], &[]).len(), 1);
        assert_eq!(fold(&check("a\nb", "a\nb"), 3, &[], &[]).len(), 2);
    }
}
