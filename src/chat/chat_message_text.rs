//! ChatMessageText — `apps/ui/registry/default/chat/chat-message-text.tsx` do
//! coss ui.
//!
//! `m-0 whitespace-pre-wrap break-words text-sm leading-[1.55]`. O texto é
//! dividido por `/(@[\p{L}\p{N}_.-]+)/u`; um pedaço vira menção
//! (`font-medium`) quando o anterior termina em espaço (ou é vazio) e o nome,
//! com ou sem a pontuação final `.`/`-`, está em `mentions`.
//!
//! **Seleção** (o navegador também é fonte: o `<p>` do original se seleciona
//! e se copia sem código nenhum). Ligada pelo cliente com
//! [`ChatMessageText::selectable`]; desligada, o texto é o mesmo
//! `StyledText` de sempre. Ligada, segue o Chrome: arrastar seleciona
//! (também para fora do texto), duplo clique seleciona a palavra (limites
//! de palavra do Unicode, UAX #29: uma sequência de emoji com ZWJ é um
//! pedaço só), clique triplo o parágrafo, Shift+clique estende, Ctrl+C (Cmd+C
//! no macOS) copia e o cursor é a barra de texto. Os índices caem sempre em
//! limites de grafema. O fundo da seleção é o mesmo dos campos
//! (`field::selection_color`: o coss não define `::selection`), pintado
//! por trás das letras, um retângulo por linha quebrada, sem mexer nas
//! corridas do texto; nada muda de tamanho nem de lugar.
//!
//! **Links** — **Não existe no coss ui** (extensão, pedida pelo Zapzap): com
//! [`ChatMessageText::on_link_click`], URLs `http://` e `https://` e
//! endereços sem esquema (`www.exemplo.com`, `exemplo.com.br/x`) viram
//! links com o estilo de link em texto do coss (`[&>a]:underline
//! [&>a]:underline-offset-4 [&>a:hover]:text-primary` da descrição do
//! `empty.tsx`), cursor de mão (`cursor: pointer` do `<a>`) e clique sem
//! arraste chamando o cliente. Arrastar a partir de um link seleciona.
//! `underline-offset-4` não existe no GPUI: o sublinhado fica na posição do
//! GPUI (página "Browser vs GPUI").
//!
//! **Menu de contexto**: [`ChatMessageText::on_context_menu`] avisa, no
//! aperto do botão direito, o link sob o ponteiro e o texto selecionado
//! ([`ChatTextTarget`]), para o [`crate::ContextMenu`] do cliente oferecer
//! "Copiar link" e "Copiar".
//!
//! **Faixas de menção** — **Não existe no coss ui** (extensão, pedida pelo
//! Zapzap): o original só reconhece nomes sem espaço (`@maya`). Com
//! [`ChatMessageText::mention_ranges`], o cliente diz onde as menções estão
//! (`@Ana Souza`, em bytes) e elas ganham o mesmo `font-medium`; `mentions`
//! continua como no original.

use std::ops::Range;
use std::rc::Rc;

use unicode_segmentation::UnicodeSegmentation as _;

use crate::ai::Matches;
use crate::kit::{
    App, Bounds, ClipboardItem, Context, CursorStyle, DispatchPhase, Element, ElementId, Entity,
    FocusHandle, FontWeight, GlobalElementId, HighlightStyle, Hitbox, HitboxBehavior,
    InspectorElementId, InteractiveElement as _, IntoElement, KeyBinding, LayoutId, MouseButton,
    MouseDownEvent, MouseMoveEvent, MouseUpEvent, ParentElement, Pixels, Point, RenderOnce,
    SharedString, Styled, StyledText, TextLayout, UnderlineStyle, Window, div,
    prelude::FluentBuilder as _, px,
};
use crate::theme::ActiveTheme as _;

use super::{MESSAGE_LINE_HEIGHT, chrome_baseline_shift};

pub(crate) const CONTEXT: &str = "CossChatText";

crate::kit::actions!(
    coss_chat_text,
    [
        /// Copia o texto selecionado (Ctrl+C; Cmd+C no macOS).
        CopySelection
    ]
);

/// Atalhos do texto selecionável. Chamado por [`crate::init`].
pub(crate) fn init(cx: &mut App) {
    let copy = if cfg!(target_os = "macos") {
        "cmd-c"
    } else {
        "ctrl-c"
    };
    cx.bind_keys([KeyBinding::new(copy, CopySelection, Some(CONTEXT))]);
}

type LinkHandler = Rc<dyn Fn(&SharedString, &mut Window, &mut App)>;
type ContextHandler = Rc<dyn Fn(&ChatTextTarget, &mut Window, &mut App)>;

/// O que estava sob o ponteiro no clique com o botão direito: o link (a URL)
/// e o texto selecionado, se houver. O cliente monta o menu de contexto com
/// isto ("Copiar link", "Copiar").
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ChatTextTarget {
    /// A URL do link sob o ponteiro (só com links ligados).
    pub link: Option<SharedString>,
    /// O texto selecionado (só com a seleção ligada e algo selecionado).
    pub selection: Option<SharedString>,
}

/// ChatMessageText.
#[derive(IntoElement)]
pub struct ChatMessageText {
    text: SharedString,
    mentions: Vec<SharedString>,
    ranges: Vec<Range<usize>>,
    id: Option<ElementId>,
    selectable: bool,
    on_link_click: Option<LinkHandler>,
    on_context_menu: Option<ContextHandler>,
    matches: Matches,
}

impl ChatMessageText {
    pub fn new(text: impl Into<SharedString>) -> Self {
        Self {
            text: text.into(),
            mentions: Vec::new(),
            ranges: Vec::new(),
            id: None,
            selectable: false,
            on_link_click: None,
            on_context_menu: None,
            matches: Matches::default(),
        }
    }

    /// Extensão: os trechos achados por uma busca, em bytes do texto, com o fundo
    /// marcado; `current` é a posição, em `ranges`, do trecho de agora, que fica mais
    /// forte. Marcar não muda nem quebra o texto.
    pub fn matches(
        mut self,
        ranges: impl IntoIterator<Item = Range<usize>>,
        current: Option<usize>,
    ) -> Self {
        self.matches = Matches::new(ranges, current);
        self
    }

    /// `mentions`: os nomes (sem `@`) que podem ser destacados.
    pub fn mentions(mut self, names: impl IntoIterator<Item = impl Into<SharedString>>) -> Self {
        self.mentions = names.into_iter().map(Into::into).collect();
        self
    }

    /// Extensão: as menções já localizadas pelo cliente (faixas em bytes do
    /// texto, com o `@`), para nomes com espaço ou repetidos. Somam-se às de
    /// [`Self::mentions`]; uma faixa fora do texto ou no meio de um caractere
    /// é ignorada.
    pub fn mention_ranges(mut self, ranges: impl IntoIterator<Item = Range<usize>>) -> Self {
        self.ranges = ranges.into_iter().collect();
        self
    }

    /// O id do texto: guarda a seleção e o link sob o ponteiro entre os
    /// quadros. Obrigatório com [`Self::selectable`] ou
    /// [`Self::on_link_click`] (sem ele, o id vem do próprio texto e dois
    /// textos iguais dividiriam o estado).
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// Liga a seleção do texto (arrastar, duplo e triplo clique, Shift+clique
    /// e Ctrl+C). Padrão: desligada, como antes.
    pub fn selectable(mut self, selectable: bool) -> Self {
        self.selectable = selectable;
        self
    }

    /// Extensão: liga os links ([`link_ranges`]) e recebe a URL clicada, sempre
    /// com o esquema ([`link_url`]; o cliente abre, por exemplo com
    /// `cx.open_url`). Clique sem arraste abre;
    /// arrastar seleciona.
    pub fn on_link_click(
        mut self,
        handler: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_link_click = Some(Rc::new(handler));
        self
    }

    /// Avisa, a cada aperto do botão direito, o que está sob o ponteiro
    /// antes de o menu de contexto em volta abrir: sobre o texto, o link e o
    /// texto selecionado; fora dele (no resto do balão ou em qualquer outro
    /// lugar), um [`ChatTextTarget`] vazio. Assim o alvo guardado pelo
    /// cliente nunca é o de um clique anterior.
    pub fn on_context_menu(
        mut self,
        handler: impl Fn(&ChatTextTarget, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_context_menu = Some(Rc::new(handler));
        self
    }

    fn interactive(&self) -> bool {
        self.selectable
            || self.on_link_click.is_some()
            || self.on_context_menu.is_some()
            || !self.matches.is_empty()
    }
}

fn is_handle_char(c: char) -> bool {
    c.is_alphanumeric() || matches!(c, '_' | '.' | '-')
}

/// As faixas do cliente ([`ChatMessageText::mention_ranges`]) que cabem no
/// texto: em limites de caractere e com algo dentro.
fn usable_ranges(text: &str, mut ranges: Vec<Range<usize>>) -> Vec<Range<usize>> {
    ranges.retain(|range| {
        text.get(range.clone())
            .is_some_and(|mention| !mention.is_empty())
    });
    ranges
}

/// Faixas (em bytes) das menções, como o `split` + filtro do original.
pub(crate) fn mention_ranges(text: &str, mentions: &[SharedString]) -> Vec<Range<usize>> {
    let mut ranges = Vec::new();
    if mentions.is_empty() {
        return ranges;
    }
    let is_name = |token: &str| {
        token
            .strip_prefix('@')
            .is_some_and(|handle| mentions.iter().any(|name| name.as_ref() == handle))
    };
    // Início do pedaço de texto comum que vem antes de cada `@…`.
    let mut plain_start = 0;
    let mut chars = text.char_indices().peekable();
    while let Some((start, ch)) = chars.next() {
        if ch != '@' {
            continue;
        }
        let mut end = start + 1;
        while let Some(&(ix, c)) = chars.peek() {
            if !is_handle_char(c) {
                break;
            }
            end = ix + c.len_utf8();
            chars.next();
        }
        if end == start + 1 {
            // `@` sozinho não casa com a expressão: segue como texto.
            continue;
        }
        let previous = &text[plain_start..start];
        let boundary = previous.is_empty() || previous.ends_with(char::is_whitespace);
        let part = &text[start..end];
        if boundary {
            let mention = if is_name(part) {
                part
            } else {
                part.trim_end_matches(['.', '-'])
            };
            if is_name(mention) {
                ranges.push(start..start + mention.len());
            }
        }
        plain_start = end;
    }
    ranges
}

/// Terminações que valem sozinhas num endereço sem esquema (`exemplo.com`).
const PLAIN_TLDS: &[&str] = &["com", "net", "org", "br", "io", "dev", "gov", "edu"];
/// Terminações que também são palavras ou siglas comuns depois de um ponto sem
/// espaço ("beleza.ai"): só com um caminho (`youtu.be/x`, `wa.me/5511…`).
const PATH_TLDS: &[&str] = &[
    "ai", "app", "ar", "be", "ca", "cc", "ch", "cl", "co", "de", "es", "eu", "fm", "fr", "gg",
    "gl", "info", "it", "link", "live", "ly", "me", "mx", "nl", "online", "page", "pt", "sh",
    "shop", "site", "store", "tech", "to", "tv", "uk", "us", "uy", "wiki", "xyz",
];

/// Um endereço sem esquema: um domínio, a porta opcional e o resto. O domínio
/// começa com `www.` ou acaba numa terminação conhecida. Um e-mail, um número
/// e um nome de arquivo (`foto.jpg`) não são endereços.
fn is_bare_link(link: &str) -> bool {
    let end = link
        .find(|c: char| !(c.is_ascii_alphanumeric() || matches!(c, '.' | '-')))
        .unwrap_or(link.len());
    let (host, mut rest) = link.split_at(end);
    if let Some(port) = rest.strip_prefix(':') {
        let digits = port.len() - port.trim_start_matches(|c: char| c.is_ascii_digit()).len();
        if digits == 0 {
            return false;
        }
        rest = &port[digits..];
    }
    if !(rest.is_empty() || rest.starts_with(['/', '?', '#'])) {
        return false;
    }
    let labels: Vec<&str> = host.split('.').collect();
    let Some((tld, names)) = labels.split_last() else {
        return false;
    };
    if names.is_empty()
        || labels
            .iter()
            .any(|l| l.is_empty() || l.starts_with('-') || l.ends_with('-'))
        || tld.len() < 2
        || !tld.chars().all(|c| c.is_ascii_alphabetic())
    {
        return false;
    }
    if names[0].eq_ignore_ascii_case("www") {
        return names.len() >= 2;
    }
    // "Fim.Com certeza" é outra frase, não um endereço.
    let shouted = !host.chars().any(|c| c.is_ascii_lowercase());
    if !shouted && tld.chars().any(|c| c.is_ascii_uppercase()) {
        return false;
    }
    let tld = tld.to_ascii_lowercase();
    PLAIN_TLDS.contains(&tld.as_str())
        || (rest.len() > 1 && rest.starts_with('/') && PATH_TLDS.contains(&tld.as_str()))
}

/// O endereço que abre: o do texto, com `https://` na frente se ele veio sem
/// esquema.
pub fn link_url(link: &str) -> SharedString {
    let has = |scheme: &str| {
        link.get(..scheme.len())
            .is_some_and(|start| start.eq_ignore_ascii_case(scheme))
    };
    if has("http://") || has("https://") {
        link.to_string().into()
    } else {
        format!("https://{link}").into()
    }
}

/// O caractere que acaba um endereço no meio do texto.
fn ends_link(c: char) -> bool {
    c.is_whitespace() || matches!(c, '<' | '>' | '"' | '`')
}

/// `end` sem a pontuação de frase nem o `)`/`]` aberto antes do link.
fn trim_link_end(text: &str, start: usize, mut end: usize) -> usize {
    loop {
        let link = &text[start..end];
        let Some(last) = link.chars().next_back() else {
            return end;
        };
        let unbalanced = |open: char, close: char| {
            last == close && link.matches(close).count() > link.matches(open).count()
        };
        if matches!(last, '.' | ',' | ':' | ';' | '!' | '?' | '\'' | '"' | '*')
            || unbalanced('(', ')')
            || unbalanced('[', ']')
        {
            end -= last.len_utf8();
        } else {
            return end;
        }
    }
}

/// Faixas (em bytes) dos links: as URLs `http://` e `https://` e os endereços
/// sem esquema ([`is_bare_link`]), na ordem do texto.
pub fn link_ranges(text: &str) -> Vec<Range<usize>> {
    let mut ranges = url_ranges(text);
    let urls = ranges.len();
    let mut start = 0;
    for piece in text.split_inclusive(ends_link) {
        let from = start;
        start += piece.len();
        // Sem ponto não há domínio (quase todas as palavras param aqui).
        if !piece.contains('.') {
            continue;
        }
        let word = piece.trim_end_matches(ends_link);
        let open = word.trim_start_matches(|c: char| !c.is_alphanumeric() && c != '@');
        let from = from + (word.len() - open.len());
        let end = trim_link_end(text, from, from + open.len());
        if is_bare_link(&text[from..end])
            && !ranges[..urls]
                .iter()
                .any(|url| url.start < end && from < url.end)
        {
            ranges.push(from..end);
        }
    }
    if ranges.len() > urls {
        ranges.sort_by_key(|range| range.start);
    }
    ranges
}

/// Faixas (em bytes) das URLs `http://` e `https://`: do esquema até o
/// primeiro espaço (ou `<`, `>`, `"`, `` ` ``), sem a pontuação final de
/// frase (`.,:;!?'"*`) nem o `)`/`]` que fecha algo aberto antes do link.
/// O esquema não pode vir colado a uma letra (`xhttp://`), e precisa de algo
/// depois de `//`.
fn url_ranges(text: &str) -> Vec<Range<usize>> {
    let lower = text.to_ascii_lowercase();
    let mut ranges = Vec::new();
    let mut from = 0;
    while from < text.len() {
        let next = ["https://", "http://"]
            .iter()
            .filter_map(|scheme| {
                lower[from..]
                    .find(scheme)
                    .map(|ix| (from + ix, scheme.len()))
            })
            .min();
        let Some((start, scheme)) = next else {
            break;
        };
        if text[..start]
            .chars()
            .next_back()
            .is_some_and(char::is_alphanumeric)
        {
            from = start + 1;
            continue;
        }
        let mut end = start;
        for (ix, c) in text[start..].char_indices() {
            if ends_link(c) {
                break;
            }
            end = start + ix + c.len_utf8();
        }
        end = trim_link_end(text, start, end);
        if end > start + scheme {
            ranges.push(start..end);
        }
        from = end.max(start + 1);
    }
    ranges
}

/// O início do grafema que contém `ix` (nunca no meio de um emoji composto).
pub(crate) fn grapheme_floor(text: &str, ix: usize) -> usize {
    // O fim do texto já é um limite (o último grafema fica inteiro).
    if ix >= text.len() {
        return text.len();
    }
    text.grapheme_indices(true)
        .map(|(start, _)| start)
        .take_while(|start| *start <= ix)
        .last()
        .unwrap_or(0)
}

/// O fim do grafema que começa em `ix`.
fn grapheme_next(text: &str, ix: usize) -> usize {
    text[ix..]
        .graphemes(true)
        .next()
        .map_or(text.len(), |g| ix + g.len())
}

/// A palavra (limites do UAX #29) em `ix`: uma corrida de espaços também é
/// um pedaço, como no duplo clique do Chrome.
pub(crate) fn word_range(text: &str, ix: usize) -> Range<usize> {
    if text.is_empty() {
        return 0..0;
    }
    let ix = ix.min(text.len());
    let mut last = 0..0;
    for (start, word) in text.split_word_bound_indices() {
        last = start..start + word.len();
        if ix < last.end {
            return last;
        }
    }
    last
}

/// O parágrafo (entre quebras de linha) em `ix`: o clique triplo.
pub(crate) fn line_range(text: &str, ix: usize) -> Range<usize> {
    let ix = ix.min(text.len());
    let start = text[..ix].rfind('\n').map_or(0, |n| n + 1);
    let end = text[ix..].find('\n').map_or(text.len(), |n| ix + n);
    start..end
}

/// O índice (limite de grafema) mais perto do ponto, como o cursor do Chrome:
/// à direita do meio de uma letra, depois dela.
fn index_at(layout: &TextLayout, text: &str, position: Point<Pixels>) -> usize {
    match layout.index_for_position(position) {
        Ok(ix) => {
            let ix = grapheme_floor(text, ix);
            let next = grapheme_next(text, ix);
            let after = next > ix
                && match (
                    layout.position_for_index(ix),
                    layout.position_for_index(next),
                ) {
                    (Some(a), Some(b)) if a.y == b.y => position.x > (a.x + b.x) / 2.,
                    _ => false,
                };
            if after { next } else { ix }
        }
        Err(ix) => grapheme_floor(text, ix),
    }
}

/// O grafema sob o ponteiro (o início dele), para o duplo e o triplo clique:
/// a palavra é a da letra apertada, não a do cursor arredondado (na metade
/// direita do "á" de "Olá," o cursor já está antes da vírgula).
fn char_at(layout: &TextLayout, text: &str, position: Point<Pixels>) -> usize {
    match layout.index_for_position(position) {
        Ok(ix) => grapheme_floor(text, ix),
        // Fora das letras (depois do fim de uma linha): a última letra antes.
        Err(ix) => {
            let ix = grapheme_floor(text, ix);
            if ix == 0 {
                0
            } else {
                grapheme_floor(text, ix - 1)
            }
        }
    }
}

/// O link na posição exata do ponteiro (sobre a letra, não perto dela).
fn link_under(
    layout: &TextLayout,
    links: &[Range<usize>],
    position: Point<Pixels>,
) -> Option<usize> {
    let ix = layout.index_for_position(position).ok()?;
    links.iter().position(|range| range.contains(&ix))
}

/// As caixas de uma faixa do texto, uma por linha (quebrada ou não): o
/// fundo da seleção e o lugar onde os roteiros clicam num link. Uma quebra
/// de linha (`\n`) selecionada não tem largura.
pub(crate) fn row_spans(
    layout: &TextLayout,
    text: &str,
    range: &Range<usize>,
) -> Vec<Bounds<Pixels>> {
    let mut out = Vec::new();
    let mut ix = range.start;
    while ix < range.end {
        let Some(start) = layout.position_for_index(ix) else {
            break;
        };
        let mut end_x = start.x;
        let mut j = ix;
        while j < range.end {
            let next = grapheme_next(text, j).min(range.end);
            match layout.position_for_index(next) {
                Some(p) if p.y == start.y => {
                    end_x = p.x;
                    j = next;
                }
                _ => {
                    // A faixa quebra (ou a linha acaba): a última letra da
                    // linha mede o que ela avança no layout sem quebra.
                    if &text[j..next] != "\n"
                        && let Some(line) = layout.line_layout_for_index(j)
                        && let Some(at) = layout.position_for_index(j)
                    {
                        let line_start = text[..j].rfind('\n').map_or(0, |n| n + 1);
                        let unwrapped = &line.unwrapped_layout;
                        end_x = at.x + unwrapped.x_for_index(next - line_start)
                            - unwrapped.x_for_index(j - line_start);
                    }
                    j = next;
                    break;
                }
            }
        }
        if end_x > start.x {
            out.push(Bounds::new(
                start,
                crate::kit::size(end_x - start.x, layout.line_height()),
            ));
        }
        ix = j;
    }
    out
}

/// Como a seleção cresce ao arrastar: por letra, por palavra (depois do
/// duplo clique) ou por parágrafo (depois do triplo).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Granularity {
    Char,
    Word,
    Line,
}

/// Quanto o ponteiro anda (em px, em qualquer eixo) até o aperto deixar de
/// ser clique: o limiar de arraste do Chrome (`kDragThreshold`, 4 px).
const CLICK_SLOP: f32 = 4.;

#[derive(Clone, Debug)]
struct Drag {
    granularity: Granularity,
    /// A palavra ou o parágrafo do aperto (o que fica sempre selecionado).
    origin: Range<usize>,
    /// O link apertado (clique sem arraste o abre).
    link: Option<usize>,
    /// Onde o botão desceu.
    start: Point<Pixels>,
    /// O ponteiro passou do limiar: é arraste, não clique (mesmo que volte).
    moved: bool,
}

/// A seleção de um texto, sem janela (testável): o texto a que ela se
/// refere, as pontas, o arraste em curso e o link sob o ponteiro.
#[derive(Clone, Debug, Default)]
struct Selection {
    text: SharedString,
    anchor: usize,
    head: usize,
    drag: Option<Drag>,
    hovered_link: Option<usize>,
}

impl Selection {
    /// O texto deste quadro. Outro texto no mesmo id (uma linha da lista
    /// virtual reaproveitada para outra mensagem): tudo recomeça, para não
    /// pintar nem copiar uma faixa da mensagem anterior.
    fn adopt(&mut self, text: &SharedString) -> bool {
        if self.text == *text {
            return false;
        }
        *self = Self {
            text: text.clone(),
            ..Self::default()
        };
        true
    }

    fn range(&self) -> Range<usize> {
        self.anchor.min(self.head)..self.anchor.max(self.head)
    }

    fn selected_text(&self) -> Option<SharedString> {
        let range = self.range();
        (!range.is_empty())
            .then(|| self.text.get(range))
            .flatten()
            .map(|s| SharedString::from(s.to_string()))
    }

    fn clear(&mut self) -> bool {
        let changed = self.anchor != self.head;
        self.anchor = self.head;
        changed
    }

    /// O aperto do botão esquerdo: `caret` é o limite mais perto do ponteiro
    /// (seleção por letra), `under` o grafema sob ele (palavra, parágrafo).
    fn press(
        &mut self,
        caret: usize,
        under: usize,
        clicks: usize,
        extend: bool,
        link: Option<usize>,
        at: Point<Pixels>,
    ) {
        let text = self.text.clone();
        let (granularity, origin) = match clicks {
            0 | 1 => (Granularity::Char, caret..caret),
            2 => (Granularity::Word, word_range(&text, under)),
            _ => (Granularity::Line, line_range(&text, under)),
        };
        if granularity == Granularity::Char {
            if extend {
                self.head = caret;
            } else {
                self.anchor = caret;
                self.head = caret;
            }
        } else {
            self.anchor = origin.start;
            self.head = origin.end;
        }
        self.drag = Some(Drag {
            granularity,
            origin,
            link: link.filter(|_| granularity == Granularity::Char && !extend),
            start: at,
            moved: false,
        });
    }

    /// O ponteiro em `at` com o botão apertado; com a seleção ligada, ela vai
    /// até `ix`. Devolve se a seleção mudou.
    fn drag_to(&mut self, ix: usize, at: Point<Pixels>, selectable: bool) -> bool {
        let Some(drag) = &mut self.drag else {
            return false;
        };
        let d = at - drag.start;
        if f32::from(d.x).abs() > CLICK_SLOP || f32::from(d.y).abs() > CLICK_SLOP {
            drag.moved = true;
        }
        if !selectable {
            return false;
        }
        let drag = drag.clone();
        let text = self.text.clone();
        let (anchor, head) = match drag.granularity {
            Granularity::Char => (self.anchor, ix),
            granularity => {
                let here = if granularity == Granularity::Word {
                    word_range(&text, ix)
                } else {
                    line_range(&text, ix)
                };
                if ix < drag.origin.start {
                    (drag.origin.end, here.start)
                } else {
                    (drag.origin.start, here.end.max(drag.origin.end))
                }
            }
        };
        let changed = (anchor, head) != (self.anchor, self.head);
        self.anchor = anchor;
        self.head = head;
        changed
    }

    /// Soltar o botão com `link_now` sob o ponteiro: o link a abrir, se foi
    /// um clique (o ponteiro não passou do limiar) no mesmo link apertado.
    fn release(&mut self, link_now: Option<usize>) -> Option<usize> {
        let drag = self.drag.take()?;
        let link = drag.link?;
        (!drag.moved && self.anchor == self.head && link_now == Some(link)).then_some(link)
    }
}

/// O estado de um texto selecionável, entre os quadros.
struct TextState {
    focus: FocusHandle,
    sel: Selection,
}

impl TextState {
    fn new(cx: &mut Context<Self>) -> Self {
        Self {
            focus: cx.focus_handle(),
            sel: Selection::default(),
        }
    }
}

/// Junta os estilos das faixas (menções, links, seleção) em pedaços sem
/// sobreposição, na ordem, como o `StyledText` pede.
fn merge_highlights(
    len: usize,
    layers: &[(Range<usize>, HighlightStyle)],
) -> Vec<(Range<usize>, HighlightStyle)> {
    let mut cuts: Vec<usize> = vec![0, len];
    for (range, _) in layers {
        cuts.push(range.start.min(len));
        cuts.push(range.end.min(len));
    }
    cuts.sort_unstable();
    cuts.dedup();
    let mut out: Vec<(Range<usize>, HighlightStyle)> = Vec::new();
    for pair in cuts.windows(2) {
        let piece = pair[0]..pair[1];
        if piece.is_empty() {
            continue;
        }
        let mut style = HighlightStyle::default();
        let mut any = false;
        for (range, layer) in layers {
            if range.start <= piece.start && piece.end <= range.end {
                any = true;
                style.color = layer.color.or(style.color);
                style.font_weight = layer.font_weight.or(style.font_weight);
                style.background_color = layer.background_color.or(style.background_color);
                style.underline = layer.underline.or(style.underline);
            }
        }
        if !any {
            continue;
        }
        match out.last_mut() {
            Some((last, last_style)) if last.end == piece.start && *last_style == style => {
                last.end = piece.end;
            }
            _ => out.push((piece, style)),
        }
    }
    out
}

impl RenderOnce for ChatMessageText {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let shift = chrome_baseline_shift(window, 14., MESSAGE_LINE_HEIGHT);
        let interactive = self.interactive();
        let mut mentions = mention_ranges(&self.text, &self.mentions);
        mentions.extend(usable_ranges(&self.text, self.ranges));
        let links = if self.on_link_click.is_some() {
            link_ranges(&self.text)
        } else {
            Vec::new()
        };
        // Uma menção dentro de um link é parte do link.
        mentions.retain(|m| !links.iter().any(|l| l.start < m.end && m.start < l.end));
        let mut layers: Vec<(Range<usize>, HighlightStyle)> = mentions
            .iter()
            .map(|range| {
                (
                    range.clone(),
                    HighlightStyle {
                        font_weight: Some(FontWeight::MEDIUM),
                        ..Default::default()
                    },
                )
            })
            .collect();
        let outer = div()
            .min_w_0()
            .text_size(px(14.))
            .line_height(px(MESSAGE_LINE_HEIGHT));
        if !interactive {
            let highlights = merge_highlights(self.text.len(), &layers);
            return outer
                // A linha de base onde o Chrome a põe (`chrome_baseline_shift`).
                .child(
                    div()
                        .relative()
                        .top(px(-shift))
                        .child(StyledText::new(self.text).with_highlights(highlights)),
                )
                .into_any_element();
        }

        let theme = *cx.theme();
        let id = self
            .id
            .clone()
            .unwrap_or_else(|| ElementId::Name(self.text.clone()));
        let state =
            window.use_keyed_state((id.clone(), "chat-text"), cx, |_, cx| TextState::new(cx));
        // Outra mensagem no mesmo id: a seleção e o link sob o ponteiro
        // recomeçam ([`Selection::adopt`]).
        if state.read(cx).sel.text != self.text {
            state.update(cx, |s, _| s.sel.adopt(&self.text));
        }
        let (selection, hovered, focus) = {
            let s = state.read(cx);
            (s.sel.range(), s.sel.hovered_link, s.focus.clone())
        };
        for (ix, range) in links.iter().enumerate() {
            layers.push((
                range.clone(),
                HighlightStyle {
                    // `[&>a:hover]:text-primary`.
                    color: (hovered == Some(ix)).then_some(theme.primary),
                    // `[&>a]:underline`: a espessura `auto` da fonte a 14 px.
                    underline: Some(UnderlineStyle {
                        thickness: px(1.),
                        color: None,
                        wavy: false,
                    }),
                    ..Default::default()
                },
            ));
        }
        let highlights = merge_highlights(self.text.len(), &layers);
        let host = TextHost {
            styled: StyledText::new(self.text.clone()).with_highlights(highlights),
            text: self.text.clone(),
            state: state.clone(),
            links: links.into(),
            mentions,
            selectable: self.selectable,
            on_link_click: self.on_link_click,
            on_context_menu: self.on_context_menu,
            probe: crate::probe::enabled().then(|| id.to_string()),
            selection: if self.selectable { selection } else { 0..0 },
            hovered,
            matches: self.matches.colors(&self.text, 0..self.text.len(), &theme),
            selection_color: crate::field::selection_color(&theme),
        };
        let copy_state = state.downgrade();
        outer
            .when(self.selectable, |this| {
                this.track_focus(&focus).key_context(CONTEXT).on_action(
                    move |_: &CopySelection, _, cx| {
                        let selected = copy_state
                            .upgrade()
                            .and_then(|s| s.read(cx).sel.selected_text());
                        match selected {
                            Some(text) => {
                                cx.write_to_clipboard(ClipboardItem::new_string(text.to_string()))
                            }
                            None => cx.propagate(),
                        }
                    },
                )
            })
            .child(div().relative().top(px(-shift)).child(host))
            .into_any_element()
    }
}

/// O texto com os gestos: o `StyledText` do original com a área de clique,
/// o cursor e os ouvintes do ponteiro (como o `InteractiveText` do GPUI, que
/// não arrasta).
struct TextHost {
    styled: StyledText,
    text: SharedString,
    state: Entity<TextState>,
    links: Rc<[Range<usize>]>,
    selectable: bool,
    on_link_click: Option<LinkHandler>,
    on_context_menu: Option<ContextHandler>,
    /// As menções destacadas (só para as medidas dos portões).
    mentions: Vec<Range<usize>>,
    /// O id, com as medidas dos portões ligadas.
    probe: Option<String>,
    /// Pintada por trás das letras em [`row_spans`], não como estilo do
    /// texto: um estilo novo no meio de uma palavra corta a corrida de fonte
    /// do GPUI (`shape_text` separa as corridas quando a decoração muda) e o
    /// kerning entre as letras de cada lado mudaria a largura do texto.
    selection: Range<usize>,
    selection_color: crate::kit::Hsla,
    matches: Vec<(Range<usize>, crate::kit::Hsla)>,
    hovered: Option<usize>,
}

impl Element for TextHost {
    type RequestLayoutState = ();
    type PrepaintState = Hitbox;

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        inspector_id: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        self.styled.request_layout(None, inspector_id, window, cx)
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        inspector_id: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        state: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) -> Hitbox {
        self.styled
            .prepaint(None, inspector_id, bounds, state, window, cx);
        if let Some(id) = &self.probe {
            // O texto (valor: quantos bytes estão selecionados) e cada link.
            crate::probe::record(
                format!("{id}/chat-text"),
                "chat-text",
                bounds,
                Some(self.selection.len() as f32),
                self.selectable,
                window,
            );
            let layout = self.styled.layout();
            for (ix, range) in self.links.iter().enumerate() {
                if let Some(link) = row_spans(layout, &self.text, range).first().copied() {
                    // Valor: 1 com o ponteiro sobre o link (a cor do hover).
                    crate::probe::record(
                        format!("{id}/link-{ix}"),
                        "chat-link",
                        link,
                        Some(if self.hovered == Some(ix) { 1. } else { 0. }),
                        true,
                        window,
                    );
                }
            }
            for (ix, range) in self.mentions.iter().enumerate() {
                if let Some(mention) = row_spans(layout, &self.text, range).first().copied() {
                    // Valor: quantos bytes a menção tem.
                    crate::probe::record(
                        format!("{id}/mention-{ix}"),
                        "chat-mention",
                        mention,
                        Some(range.len() as f32),
                        false,
                        window,
                    );
                }
            }
        }
        window.insert_hitbox(bounds, HitboxBehavior::Normal)
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        inspector_id: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        state: &mut (),
        hitbox: &mut Hitbox,
        window: &mut Window,
        cx: &mut App,
    ) {
        let layout = self.styled.layout().clone();
        let text = self.text.clone();
        let links = self.links.clone();
        let links_on = self.on_link_click.is_some();
        let dragging = {
            let sel = &self.state.read(cx).sel;
            sel.drag.is_some() && sel.anchor != sel.head
        };

        if hitbox.is_hovered(window) {
            let over_link = links_on
                && !dragging
                && link_under(&layout, &links, window.mouse_position()).is_some();
            if over_link {
                window.set_cursor_style(CursorStyle::PointingHand, hitbox);
            } else if self.selectable {
                window.set_cursor_style(CursorStyle::IBeam, hitbox);
            }
        }

        // Aperto sobre o texto: começa a seleção ou o clique num link; com o
        // botão direito, guarda o que está sob o ponteiro para o menu.
        window.on_mouse_event({
            let hitbox = hitbox.clone();
            let layout = layout.clone();
            let text = text.clone();
            let links = links.clone();
            let state = self.state.clone();
            let selectable = self.selectable;
            let on_context = self.on_context_menu.clone();
            move |event: &MouseDownEvent, phase, window, cx| {
                if phase != DispatchPhase::Bubble || !hitbox.is_hovered(window) {
                    return;
                }
                let link = links_on
                    .then(|| link_under(&layout, &links, event.position))
                    .flatten();
                match event.button {
                    MouseButton::Left => {
                        let caret = index_at(&layout, &text, event.position);
                        let under = char_at(&layout, &text, event.position);
                        let extend = selectable && event.modifiers.shift;
                        let clicks = if selectable { event.click_count } else { 1 };
                        state.update(cx, |s, cx| {
                            s.sel
                                .press(caret, under, clicks, extend, link, event.position);
                            cx.notify();
                        });
                        if selectable {
                            let focus = state.read(cx).focus.clone();
                            focus.focus(window, cx);
                        }
                    }
                    MouseButton::Right => {
                        let target = ChatTextTarget {
                            link: link.map(|ix| link_url(&text[links[ix].clone()])),
                            selection: selectable
                                .then(|| state.read(cx).sel.selected_text())
                                .flatten(),
                        };
                        if let Some(handler) = &on_context {
                            handler(&target, window, cx);
                        }
                    }
                    _ => {}
                }
            }
        });

        // Arraste (também fora do texto) e o link sob o ponteiro.
        window.on_mouse_event({
            let hitbox = hitbox.clone();
            let layout = layout.clone();
            let text = text.clone();
            let links = links.clone();
            let state = self.state.clone();
            let selectable = self.selectable;
            move |event: &MouseMoveEvent, phase, window, cx| {
                if phase != DispatchPhase::Bubble {
                    return;
                }
                if state.read(cx).sel.drag.is_some() {
                    if event.pressed_button == Some(MouseButton::Left) {
                        let ix = index_at(&layout, &text, event.position);
                        state.update(cx, |s, cx| {
                            if s.sel.drag_to(ix, event.position, selectable) {
                                cx.notify();
                            }
                        });
                    } else {
                        // O botão foi solto fora da janela.
                        state.update(cx, |s, _| s.sel.drag = None);
                    }
                }
                let hovered = (links_on && hitbox.is_hovered(window))
                    .then(|| link_under(&layout, &links, event.position))
                    .flatten();
                if state.read(cx).sel.hovered_link != hovered {
                    state.update(cx, |s, cx| {
                        s.sel.hovered_link = hovered;
                        cx.notify();
                    });
                }
            }
        });

        // Soltar: fim do arraste; sem nada selecionado e sobre o mesmo link
        // apertado, o clique abre o link.
        window.on_mouse_event({
            let hitbox = hitbox.clone();
            let layout = layout.clone();
            let links = links.clone();
            let text = text.clone();
            let state = self.state.clone();
            let on_link = self.on_link_click.clone();
            move |event: &MouseUpEvent, phase, window, cx| {
                if phase != DispatchPhase::Bubble || event.button != MouseButton::Left {
                    return;
                }
                let link_now = hitbox
                    .is_hovered(window)
                    .then(|| link_under(&layout, &links, event.position))
                    .flatten();
                let open = state.update(cx, |s, _| s.sel.release(link_now));
                if let (Some(link), Some(handler)) = (open, &on_link) {
                    let url = link_url(&text[links[link].clone()]);
                    handler(&url, window, cx);
                }
            }
        });

        // Botão direito fora do texto: o alvo é vazio (o cliente não fica com
        // o link de um clique anterior). Na captura, antes de qualquer menu.
        if let Some(handler) = self.on_context_menu.clone() {
            let hitbox = hitbox.clone();
            window.on_mouse_event(move |event: &MouseDownEvent, phase, window, cx| {
                if phase == DispatchPhase::Capture
                    && event.button == MouseButton::Right
                    && !hitbox.is_hovered(window)
                {
                    handler(&ChatTextTarget::default(), window, cx);
                }
            });
        }

        // Aperto fora do texto: a seleção some (como no navegador).
        if self.selectable {
            let state = self.state.clone();
            window.on_mouse_event(move |event: &MouseDownEvent, phase, _, cx| {
                if phase == DispatchPhase::Capture
                    && event.button == MouseButton::Left
                    && !bounds.contains(&event.position)
                {
                    state.update(cx, |s, cx| {
                        if s.sel.clear() {
                            cx.notify();
                        }
                    });
                }
            });
        }

        crate::ai::paint_matches(&layout, &self.text, &self.matches, window);
        if !self.selection.is_empty() {
            for row in row_spans(&layout, &self.text, &self.selection) {
                window.paint_quad(crate::kit::fill(row, self.selection_color));
            }
        }
        self.styled
            .paint(None, inspector_id, bounds, state, &mut (), window, cx);
    }
}

#[cfg(test)]
mod tests {
    use super::{
        Selection, grapheme_floor, line_range, link_ranges, link_url, mention_ranges,
        merge_highlights, usable_ranges, word_range,
    };
    use crate::kit::{FontWeight, HighlightStyle, SharedString, point, px};

    fn names() -> Vec<SharedString> {
        vec!["Maya".into(), "Jordan".into(), "Alex".into()]
    }

    #[test]
    fn mentions_need_a_boundary_and_a_known_name() {
        let text = "Looks great, @Maya. The empty state";
        assert_eq!(mention_ranges(text, &names()), vec![13..18]);
        assert!(mention_ranges("mail@Maya", &names()).is_empty());
        assert!(mention_ranges("@Sam hi", &names()).is_empty());
        assert_eq!(mention_ranges("@Alex", &names()), vec![0..5]);
    }

    #[test]
    fn adjacent_mentions_follow_the_split() {
        // `"@Maya@Alex".split(...)` = ["", "@Maya", "", "@Alex", ""]: o
        // pedaço vazio antes de `@Alex` conta como limite.
        assert_eq!(mention_ranges("@Maya@Alex", &names()), vec![0..5, 5..10]);
    }

    #[test]
    fn client_ranges_outside_the_text_are_ignored() {
        // "é" ocupa os bytes 4 e 5: uma faixa que o corta não vale.
        let text = "@José Lima, veja";
        let past_the_end = text.len()..text.len() + 3;
        let ranges = vec![0..11, 0..5, 3..3, past_the_end];
        assert_eq!(usable_ranges(text, ranges), vec![0..11]);
        assert_eq!(&text[0..11], "@José Lima");
    }

    fn found(text: &str) -> Vec<&str> {
        link_ranges(text).into_iter().map(|r| &text[r]).collect()
    }

    #[test]
    fn links_are_http_urls_without_trailing_punctuation() {
        assert_eq!(
            found("Veja https://coss.com/ui/docs."),
            vec!["https://coss.com/ui/docs"]
        );
        assert_eq!(
            found("(see http://a.io/x_(y)) and HTTPS://B.io/?q=1&r=2!"),
            vec!["http://a.io/x_(y)", "HTTPS://B.io/?q=1&r=2"]
        );
        assert_eq!(found("<https://a.io/b>"), vec!["https://a.io/b"]);
        assert!(found("xhttps://a.io ftp://a.io https:// http://").is_empty());
        assert_eq!(
            found("🎉https://a.io/ç?é=1 e www.b.io"),
            vec!["https://a.io/ç?é=1", "www.b.io"]
        );
    }

    #[test]
    fn addresses_without_a_scheme_are_links_too() {
        assert_eq!(
            found("(www.coss.com), exemplo.com.br/a?b=1. *Youtu.be/x_1* EXEMPLO.COM"),
            vec![
                "www.coss.com",
                "exemplo.com.br/a?b=1",
                "Youtu.be/x_1",
                "EXEMPLO.COM"
            ]
        );
        assert_eq!(
            found("exemplo.com:8080/x https://a.io www.site.museum wa.me/5511"),
            vec![
                "exemplo.com:8080/x",
                "https://a.io",
                "www.site.museum",
                "wa.me/5511"
            ]
        );
        for plain in [
            "ana@exemplo.com",
            "foto.jpg e nota.pdf",
            "beleza.ai vou",
            "Fim.Com certeza",
            "R$ 1.200.50",
            "www.que fofo",
            "ok...com",
            "a.com,b.com",
            "exemplo.com:x",
            ".com",
            "ftp://a.com",
        ] {
            assert!(found(plain).is_empty(), "{plain}: {:?}", found(plain));
        }
    }

    #[test]
    fn the_opened_address_always_has_a_scheme() {
        assert_eq!(link_url("www.a.io").as_ref(), "https://www.a.io");
        assert_eq!(link_url("HTTP://a.io").as_ref(), "HTTP://a.io");
        assert_eq!(link_url("ção.com").as_ref(), "https://ção.com");
    }

    #[test]
    fn words_and_lines_follow_unicode() {
        let text = "Olá, mundo 👩‍👩‍👧 fim";
        let family = text.find('👩').unwrap();
        assert_eq!(&text[word_range(text, 1)], "Olá");
        assert_eq!(&text[word_range(text, family + 4)], "👩‍👩‍👧");
        assert_eq!(&text[word_range(text, text.find(' ').unwrap())], " ");
        assert_eq!(grapheme_floor(text, family + 5), family);
        let lines = "um\ndois tres\nquatro";
        assert_eq!(&lines[line_range(lines, 5)], "dois tres");
        assert_eq!(&lines[line_range(lines, 0)], "um");
    }

    fn at(x: f32) -> crate::kit::Point<crate::kit::Pixels> {
        point(px(x), px(10.))
    }

    #[test]
    fn another_text_in_the_same_id_starts_over() {
        let mut sel = Selection::default();
        sel.adopt(&"Maria saiu".into());
        sel.press(0, 0, 1, false, None, at(0.));
        sel.drag_to(5, at(50.), true);
        assert_eq!(sel.selected_text().as_deref(), Some("Maria"));
        assert!(sel.adopt(&"Pedro veio".into()));
        assert_eq!(sel.selected_text(), None);
        assert_eq!(sel.range(), 0..0);
        assert!(!sel.adopt(&"Pedro veio".into()));
    }

    #[test]
    fn a_link_opens_only_on_a_click() {
        for selectable in [true, false] {
            let mut sel = Selection::default();
            sel.adopt(&"ver https://a.io agora".into());
            // Clique parado (tremida abaixo do limiar): abre.
            sel.press(6, 6, 1, false, Some(0), at(40.));
            sel.drag_to(6, at(42.), selectable);
            assert_eq!(sel.release(Some(0)), Some(0));
            // Arraste que volta ao ponto de partida: não abre.
            sel.press(6, 6, 1, false, Some(0), at(40.));
            sel.drag_to(12, at(90.), selectable);
            sel.drag_to(6, at(40.), selectable);
            assert_eq!(sel.release(Some(0)), None, "selectable={selectable}");
            // Solto fora do link: não abre.
            sel.press(6, 6, 1, false, Some(0), at(40.));
            assert_eq!(sel.release(None), None);
        }
    }

    #[test]
    fn dragging_past_the_end_keeps_the_last_grapheme() {
        let text = "abc🎉";
        assert_eq!(grapheme_floor(text, text.len()), text.len());
        let mut sel = Selection::default();
        sel.adopt(&text.into());
        sel.press(0, 0, 1, false, None, at(0.));
        sel.drag_to(grapheme_floor(text, text.len()), at(200.), true);
        assert_eq!(sel.selected_text().as_deref(), Some("abc🎉"));
    }

    #[test]
    fn double_click_takes_the_word_of_the_letter_under_the_pointer() {
        // Na metade direita do "á": o cursor (caret) já está antes da
        // vírgula, mas a letra apertada é o "á".
        let text = "Olá, ação";
        let a = text.find('á').unwrap();
        let mut sel = Selection::default();
        sel.adopt(&text.into());
        sel.press(a + 'á'.len_utf8(), a, 2, false, None, at(20.));
        assert_eq!(sel.selected_text().as_deref(), Some("Olá"));
    }

    #[test]
    fn highlights_merge_without_overlap() {
        let bold = HighlightStyle {
            font_weight: Some(FontWeight::MEDIUM),
            ..Default::default()
        };
        let bg = HighlightStyle {
            background_color: Some(gpui_red()),
            ..Default::default()
        };
        let merged = merge_highlights(10, &[(2..6, bold), (4..8, bg)]);
        let ranges: Vec<_> = merged.iter().map(|(r, _)| r.clone()).collect();
        assert_eq!(ranges, vec![2..4, 4..6, 6..8]);
        assert_eq!(merged[1].1.font_weight, Some(FontWeight::MEDIUM));
        assert!(merged[1].1.background_color.is_some());
    }

    fn gpui_red() -> crate::kit::Hsla {
        crate::kit::hsla(0., 1., 0.5, 1.)
    }
}
