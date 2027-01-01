//! CodeBlock: um trecho de código ou de saída, com copiar.
//! **Não existe no coss ui** (extensão, ver [`super`]).
//!
//! O fundo é o do Frame. O texto rola nas duas direções dentro de uma altura
//! máxima, ou quebra na largura com [`CodeBlock::wrap`]. As cores de sintaxe
//! são do app ([`CodeBlock::highlights`]): a peça não traz um analisador.

use std::ops::Range;
use std::rc::Rc;
use std::time::{Duration, Instant};

use crate::button::{Button, ButtonSize, ButtonVariant};
use crate::frame::frame_background;
use crate::icon::IconName;
use crate::kit::{
    AnyElement, App, ClipboardItem, ElementId, FontFallbacks, HighlightStyle, Hsla,
    InteractiveElement as _, IntoElement, ParentElement as _, RenderOnce, ScrollHandle,
    SharedString, Styled as _, StyledText, Window, canvas, div, point, prelude::FluentBuilder as _,
    px,
};
use crate::scroll_area::ScrollArea;
use crate::theme::{ActiveTheme, over, radius};

use super::AiText;
use super::ansi::Runs;
use super::matches::{self, Matches};
use super::motion::{Glide, follow_end, frame_now};

/// A fonte do código: a Cascadia Mono vem com o Windows 11. Sem ela, valem as
/// de reserva ([`CodeBlock::font_family`] troca).
pub const FONT_MONO: &str = "Cascadia Mono";
const FALLBACKS: [&str; 4] = ["Consolas", "SF Mono", "Menlo", "DejaVu Sans Mono"];

pub(super) const CODE_SIZE: f32 = 13.;
pub(super) const CODE_LINE: f32 = 20.;
const MAX_HEIGHT: f32 = 260.;
/// O ✓ depois de copiar, como o `useCopyToClipboard` do coss.
const COPIED_FOR: Duration = Duration::from_secs(2);

/// Um bloco de código.
#[derive(IntoElement)]
pub struct CodeBlock {
    id: ElementId,
    code: SharedString,
    title: Option<AnyElement>,
    title_end: Vec<AnyElement>,
    highlights: Rc<Runs>,
    destructive: bool,
    wrap: bool,
    copy: bool,
    max_height: f32,
    font_family: SharedString,
    surface: Option<Hsla>,
    /// A rolagem de fora, e se ela acompanha o fim.
    follow: Option<(ScrollHandle, bool)>,
    matches: Matches,
}

impl CodeBlock {
    pub fn new(id: impl Into<ElementId>, code: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            code: code.into(),
            title: None,
            title_end: Vec::new(),
            highlights: Rc::default(),
            destructive: false,
            wrap: false,
            copy: true,
            max_height: MAX_HEIGHT,
            font_family: FONT_MONO.into(),
            surface: None,
            follow: None,
            matches: Matches::default(),
        }
    }

    /// Os trechos achados por uma busca, em bytes do código, com o fundo marcado.
    /// `current` é a posição, em `ranges`, do trecho de agora: fica mais forte, e o
    /// bloco rola até ele quando ele muda.
    pub fn matches(
        mut self,
        ranges: impl IntoIterator<Item = Range<usize>>,
        current: Option<usize>,
    ) -> Self {
        self.matches = Matches::new(ranges, current);
        self
    }

    /// O que vai em cima: o nome do arquivo, a linguagem.
    pub fn title(mut self, title: impl IntoElement) -> Self {
        self.title = Some(title.into_any_element());
        self
    }

    /// Um elemento no fim da linha do título, antes do botão de copiar.
    pub fn title_end(mut self, element: impl IntoElement) -> Self {
        self.title_end.push(element.into_any_element());
        self
    }

    /// As cores de sintaxe: trechos em bytes, em ordem e sem se cruzar.
    pub fn highlights(
        mut self,
        highlights: impl IntoIterator<Item = (Range<usize>, HighlightStyle)>,
    ) -> Self {
        self.highlights = Rc::new(highlights.into_iter().collect());
        self
    }

    /// Um erro: o texto na cor de erro do tema.
    pub fn destructive(mut self, destructive: bool) -> Self {
        self.destructive = destructive;
        self
    }

    /// Quebra as linhas na largura, em vez de rolar para os lados.
    pub fn wrap(mut self, wrap: bool) -> Self {
        self.wrap = wrap;
        self
    }

    /// Mostra o botão de copiar (padrão: sim).
    pub fn copy(mut self, copy: bool) -> Self {
        self.copy = copy;
        self
    }

    /// A altura do código até começar a rolar (padrão: 260 px).
    pub fn max_height(mut self, height: f32) -> Self {
        self.max_height = height;
        self
    }

    pub fn font_family(mut self, family: impl Into<SharedString>) -> Self {
        self.font_family = family.into();
        self
    }

    /// A cor atrás do bloco (padrão: `--background`), para o desbotado das
    /// bordas da rolagem.
    pub fn surface(mut self, color: Hsla) -> Self {
        self.surface = Some(color);
        self
    }

    /// As cores de quem já as guarda (o [`super::Terminal`]).
    pub(super) fn shared_highlights(mut self, highlights: Rc<Runs>) -> Self {
        self.highlights = highlights;
        self
    }

    pub(super) fn shared_matches(mut self, matches: Matches) -> Self {
        self.matches = matches;
        self
    }

    /// Acompanha o fim enquanto `growing` (o [`super::Terminal`]): cada linha nova
    /// desliza para dentro.
    pub(super) fn follow(mut self, scroll: &ScrollHandle, growing: bool) -> Self {
        self.follow = Some((scroll.clone(), growing));
        self
    }
}

/// Com mais linhas que isto, só as que estão à vista viram texto. Um arquivo de
/// 5 mil linhas custa o mesmo que um de 50.
const WHOLE: usize = 60;
/// Linhas de sobra de cada lado: a rolagem anda depois de o quadro ser montado.
const SPARE: usize = 12;

/// As linhas do código, contadas uma vez por texto.
struct Lines {
    code: SharedString,
    family: SharedString,
    /// Onde cada linha começa.
    starts: Rc<Vec<usize>>,
    /// A linha mais comprida: quantas colunas e onde está.
    longest: (usize, Range<usize>),
    /// A largura dela, só com [`WHOLE`] linhas ou mais (0: por medir).
    width: f32,
    height: Option<Glide>,
    /// A área acompanha o fim: cresce, ou ainda termina de crescer.
    following: bool,
    scroll: ScrollHandle,
    /// O trecho da busca já mostrado, pelo byte em que começa.
    found: Option<usize>,
}

/// Quanto uma linha ocupa, em colunas: letras chinesas e japonesas valem duas, e
/// uma tabulação vai até a próxima casa de quatro.
pub(super) fn columns(line: &str) -> usize {
    line.chars().fold(0, |at, c| match c {
        '\t' => at + 4 - at % 4,
        // Acentos combinantes e marcas sem largura.
        '\u{300}'..='\u{36f}' | '\u{200b}'..='\u{200f}' | '\u{fe00}'..='\u{fe0f}' => at,
        c if (c as u32) < 0x1100 => at + 1,
        _ => at + 2,
    })
}

impl Lines {
    fn read(&mut self, code: &SharedString, family: &SharedString, window: &Window) {
        if self.code == *code && self.family == *family && !self.starts.is_empty() {
            return;
        }
        // Um log só cresce: conta só o que chegou, a partir da última linha.
        let grew = self.family == *family
            && !self.starts.is_empty()
            && code.starts_with(self.code.as_ref());
        let old = if grew { self.code.len() } else { 0 };
        if !grew {
            self.starts = Rc::new(vec![0]);
            self.longest = (0, 0..0);
            self.width = 0.;
        }
        self.code = code.clone();
        self.family = family.clone();
        let starts = Rc::make_mut(&mut self.starts);
        let first = starts.len() - 1;
        starts.extend(code[old..].match_indices('\n').map(|(ix, _)| old + ix + 1));
        for ix in first..starts.len() {
            let end = starts.get(ix + 1).map_or(code.len(), |next| next - 1);
            let columns = columns(&code[starts[ix]..end]);
            if columns > self.longest.0 {
                self.longest = (columns, starts[ix]..end);
                self.width = 0.;
            }
        }
        if starts.len() < WHOLE || self.width > 0. || self.longest.0 == 0 {
            return;
        }
        let line = &code[self.longest.1.clone()];
        let mut run = window.text_style().to_run(line.len());
        run.font = mono_font(family.clone());
        let layout = window
            .text_system()
            .layout_line(line, px(CODE_SIZE), &[run], None);
        self.width = f32::from(layout.width).ceil();
    }
}

/// As linhas à vista com a rolagem em `top`, e a sobra. Nunca vazio nem além do
/// fim: o código pode ter encolhido desde a última rolagem, que o GPUI só acerta
/// depois de o quadro ser montado.
pub(super) fn rows_on_screen(top: f32, height: f32, count: usize) -> Range<usize> {
    let rows = ((height / CODE_LINE).ceil() as usize).min(count);
    let first = (top.max(0.) / CODE_LINE) as usize;
    let first = first.min(count.saturating_sub(rows)).saturating_sub(SPARE);
    first..(first + rows + 2 * SPARE).min(count)
}

/// Rola até a linha que começa em `y` ficar na vista, no meio dela.
fn bring(scroll: &ScrollHandle, y: f32, height: f32) {
    let top = -f32::from(scroll.offset().y);
    if y < top || y + CODE_LINE > top + height {
        let middle = (y - (height - CODE_LINE) / 2.).max(0.);
        scroll.set_offset(point(scroll.offset().x, px(-middle)));
    }
}

/// Os trechos com cor que caem em `part` de `code`, contados a partir do começo
/// dela. Os do app podem cair no meio de uma letra (contados em UTF-16, ou de um
/// texto anterior): encostam no começo dela, em vez de derrubar o quadro.
pub(super) fn runs_in(code: &str, runs: &Runs, part: Range<usize>) -> Runs {
    let first = runs.partition_point(|(range, _)| range.end <= part.start);
    runs[first..]
        .iter()
        .take_while(|(range, _)| range.start < part.end)
        .filter_map(|(range, style)| {
            let start = code.floor_char_boundary(range.start.max(part.start));
            let end = code.floor_char_boundary(range.end.min(part.end));
            (start < end).then(|| (start - part.start..end - part.start, *style))
        })
        .collect()
}

pub(super) fn mono_font(family: SharedString) -> crate::kit::Font {
    let mut font = crate::kit::font(family);
    font.fallbacks = Some(FontFallbacks::from_fonts(
        FALLBACKS.map(String::from).to_vec(),
    ));
    font
}

/// Fonte e medidas do código, para quem o mostra fora de um bloco.
pub(super) fn mono<E: crate::kit::Styled>(this: E, family: SharedString) -> E {
    this.font(mono_font(family))
        .text_size(px(CODE_SIZE))
        .line_height(px(CODE_LINE))
}

/// A linha de cima de um bloco: o título, o que vai no fim e o botão de copiar.
/// `reserve`: guarda o lugar do botão enquanto não há o que copiar.
pub(super) fn code_header(
    title: Option<AnyElement>,
    end: Vec<AnyElement>,
    copy: Option<AnyElement>,
    reserve: bool,
    color: Hsla,
) -> crate::kit::Div {
    div()
        .flex()
        .flex_none()
        .items_center()
        .gap(px(8.))
        .h(px(36.))
        .pl(px(12.))
        .pr(px(6.))
        .text_size(px(12.))
        .line_height(px(16.))
        .text_color(color)
        .child(div().flex_1().min_w_0().truncate().children(title))
        .children(end)
        // Quando ele chega, o que está ao lado não pula.
        .when(reserve && copy.is_none(), |this| {
            this.child(div().flex_none().size(px(24.)))
        })
        .children(copy)
}

/// O botão que copia `text`, medido para os roteiros.
pub(super) fn copy_control(
    id: &ElementId,
    text: SharedString,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let key = id.clone();
    let (button, copied) = copy_button((id.clone(), "copy").into(), text, window, cx);
    crate::probe::wrap(
        button,
        move || crate::probe::key(&key, "copy"),
        "code-copy",
        Some(if copied { 1. } else { 0. }),
        true,
    )
}

/// O botão que copia `text` e mostra ✓ por 2 s.
fn copy_button(
    id: ElementId,
    text: SharedString,
    window: &mut Window,
    cx: &mut App,
) -> (Button, bool) {
    let copied = window.use_keyed_state((id.clone(), "copied"), cx, |_, _| None::<Instant>);
    let is_copied = copied
        .read(cx)
        .is_some_and(|at| crate::clock::since(at) < COPIED_FOR);
    let words = AiText::current(cx);
    let name = if is_copied {
        &words.copied
    } else {
        &words.copy
    }
    .clone();
    let button = Button::new(id)
        .variant(ButtonVariant::Ghost)
        .size(ButtonSize::IconXs)
        .icon(if is_copied {
            IconName::Check
        } else {
            IconName::Copy
        })
        .accessibility_label(name)
        .on_click(move |_, _, cx| {
            cx.write_to_clipboard(ClipboardItem::new_string(text.to_string()));
            copied.update(cx, |at, cx| {
                *at = Some(crate::clock::instant());
                cx.notify();
            });
            let copied = copied.downgrade();
            cx.spawn(async move |cx| {
                cx.background_executor().timer(COPIED_FOR).await;
                copied.update(cx, |_, cx| cx.notify()).ok();
            })
            .detach();
        });
    (button, is_copied)
}

impl RenderOnce for CodeBlock {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let background = frame_background(&theme);
        let surface = over(background, self.surface.unwrap_or(theme.background));
        let color = if self.destructive {
            theme.destructive_foreground
        } else {
            theme.foreground
        };
        let copy = (self.copy && !self.code.is_empty())
            .then(|| copy_control(&self.id, self.code.clone(), window, cx));
        let header = self.title.is_some() || !self.title_end.is_empty();
        let has_copy = copy.is_some();
        let key = self.id.clone();
        let lines = window.use_keyed_state((self.id.clone(), "lines"), cx, |_, _| Lines {
            code: SharedString::default(),
            family: SharedString::default(),
            starts: Rc::default(),
            longest: (0, 0..0),
            width: 0.,
            height: None,
            following: false,
            scroll: ScrollHandle::default(),
            found: None,
        });
        let (scroll, growing) = match self.follow {
            Some((scroll, growing)) => (scroll, growing),
            None => (lines.read(cx).scroll.clone(), false),
        };
        let now = frame_now(window, cx);
        let reduce = cx.reduce_motion();
        let (starts, width, height, following) = lines.update(cx, |lines, _| {
            lines.read(&self.code, &self.font_family, window);
            let full = lines.starts.len() as f32 * CODE_LINE;
            // O último bloco costuma chegar junto com o fim: a área ainda o
            // acompanha, até ele acabar de entrar.
            let following = growing || lines.following;
            // Só quem cresce desliza; um código trocado por outro, ou uma saída que
            // recomeçou, aparece.
            let shrank = lines.height.is_some_and(|glide| glide.is_past(full));
            if !following || reduce || shrank {
                lines.height = Some(Glide::new(full, now));
            }
            let glide = lines.height.get_or_insert(Glide::new(full, now));
            let shown = glide.toward(full, now);
            lines.following = growing || glide.moving();
            if glide.moving() || (following && !growing) {
                window.request_animation_frame();
            }
            (lines.starts.clone(), lines.width, shown, following)
        });
        // A busca foi a outro trecho: a linha dele entra na vista já neste quadro.
        let current = self.matches.current();
        let start = current.as_ref().map(|range| range.start);
        let reveal = lines.update(cx, |lines, _| {
            let before = std::mem::replace(&mut lines.found, start);
            current.filter(|_| before != start)
        });
        if let Some(range) = reveal.as_ref().filter(|_| !self.wrap) {
            let line = starts.partition_point(|start| *start <= range.start);
            bring(
                &scroll,
                line.saturating_sub(1) as f32 * CODE_LINE,
                self.max_height,
            );
        }
        let at_end = following && follow_end(&scroll);
        let left = f32::from(scroll.max_offset().y + scroll.offset().y);
        let count = starts.len();
        let shown = if self.wrap || count < WHOLE {
            0..count
        } else {
            // A última posição da rolagem, ou o fim, quando ela vai para lá
            // neste quadro.
            let top = if at_end {
                height - self.max_height
            } else {
                -f32::from(scroll.offset().y)
            };
            rows_on_screen(top, self.max_height, count)
        };
        let part = starts.get(shown.start).copied().unwrap_or(0)
            ..starts
                .get(shown.end)
                .map_or(self.code.len(), |start| start - 1);
        let whole = shown.len() == count;
        let highlights = runs_in(&self.code, &self.highlights, part.clone());
        let marked = self.matches.colors(&self.code, part.clone(), &theme);
        let reveal = reveal
            .filter(|range| range.start >= part.start && range.end <= part.end)
            .map(|range| range.start - part.start..range.end - part.start);
        let visible = if whole {
            self.code
        } else {
            self.code[part].to_string().into()
        };
        let content = StyledText::new(visible.clone()).with_highlights(highlights);
        let content = if marked.is_empty() {
            content.into_any_element()
        } else {
            let (layout, scroll) = (content.layout().clone(), scroll.clone());
            let behind = canvas(
                |_, _, _| {},
                move |_, _, window, _| {
                    matches::paint(&layout, &visible, &marked, window);
                    let found = reveal.as_ref().and_then(|range| {
                        let rows = crate::chat::row_spans(&layout, &visible, range);
                        rows.first().copied()
                    });
                    let Some(found) = found else {
                        return;
                    };
                    // Nas duas direções, também numa linha comprida ou quebrada.
                    let view = scroll.bounds();
                    let away = |from, to, low: crate::kit::Pixels, high: crate::kit::Pixels| {
                        if from < low {
                            low - from + px(CODE_LINE)
                        } else if to > high {
                            high - to - px(CODE_LINE)
                        } else {
                            px(0.)
                        }
                    };
                    let by = point(
                        away(found.left(), found.right(), view.left(), view.right()),
                        away(found.top(), found.bottom(), view.top(), view.bottom()),
                    );
                    if by != point(px(0.), px(0.)) {
                        scroll.set_offset(scroll.offset() + by);
                        window.request_animation_frame();
                    }
                },
            );
            div()
                .child(behind.absolute().size_0())
                .child(content)
                .into_any_element()
        };
        let text = mono(div(), self.font_family)
            .w_full()
            .min_w_0()
            .px(px(12.))
            // Sem título, o botão fica por cima do canto: a primeira linha
            // que quebra não passa por baixo dele.
            .when(self.wrap && has_copy && !header, |this| this.pr(px(40.)))
            .text_color(color)
            .when(!self.wrap, |this| {
                let scale = window.scale_factor();
                this.whitespace_nowrap()
                    .h(px((height * scale).round() / scale))
                    .overflow_y_hidden()
            })
            .map(|this| {
                if whole {
                    this.child(content)
                } else {
                    this.relative().min_w(px(width + 24.)).child(
                        div()
                            .absolute()
                            .left(px(12.))
                            .top(px(shown.start as f32 * CODE_LINE))
                            .child(content),
                    )
                }
            });
        div()
            .id(self.id.clone())
            .relative()
            .flex()
            .flex_col()
            .w_full()
            .min_w_0()
            .rounded(px(radius::LG))
            .bg(background)
            // Fora da rolagem: o desbotado das bordas é reto e taparia os
            // cantos redondos.
            .pb(px(10.))
            .when(!header, |this| this.pt(px(10.)))
            .children(crate::probe::here(
                || crate::probe::key(&key, "code"),
                "code-block",
                crate::kit::Corners::all(px(radius::LG)),
                // Quanto falta rolar até o fim.
                Some(left),
            ))
            .map(|this| {
                if header {
                    this.child(code_header(
                        self.title,
                        self.title_end,
                        copy,
                        self.copy,
                        theme.muted_foreground,
                    ))
                } else {
                    this.children(
                        copy.map(|copy| div().absolute().top(px(8.)).right(px(6.)).child(copy)),
                    )
                }
            })
            .child(
                ScrollArea::new((self.id, "scroll"))
                    .max_height(self.max_height)
                    .scroll_fade(true)
                    .fade_y_only()
                    .surface(surface)
                    .vertical(self.wrap)
                    .clamp_content_min_width(self.wrap)
                    .track_scroll(&scroll)
                    .when(following, |this| this.follows_content())
                    .child(text),
            )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_screen_of_rows_whatever_the_scroll_says() {
        assert_eq!(rows_on_screen(0., 200., 5000), 0..34);
        assert_eq!(rows_on_screen(99_800., 200., 5000), 4978..5000);
        // A rolagem de um texto que já não é este, ou uma conta impossível.
        for top in [100_000., 9e9, -50., f32::NAN] {
            let rows = rows_on_screen(top, 200., 4000);
            assert!(!rows.is_empty() && rows.len() <= 34 && rows.end <= 4000);
        }
        assert_eq!(rows_on_screen(500., 200., 3), 0..3);
        assert_eq!(rows_on_screen(0., f32::MAX, 100), 0..100);
    }

    #[test]
    fn runs_are_cut_to_the_lines_on_screen() {
        let style = HighlightStyle::default();
        let runs: Runs = [0..4, 6..12, 20..30, 40..50].map(|r| (r, style)).into();
        let cut = |part: Range<usize>| -> Vec<Range<usize>> {
            let code = "x".repeat(60);
            runs_in(&code, &runs, part)
                .into_iter()
                .map(|(r, _)| r)
                .collect()
        };
        assert_eq!(cut(0..60), [0..4, 6..12, 20..30, 40..50]);
        assert_eq!(cut(10..25), [0..2, 10..15]);
        assert_eq!(cut(12..20), Vec::<Range<usize>>::new());
        assert_eq!(columns("ab你\t"), 8);
        assert_eq!(columns("abc\tabc\t"), 8);
        assert_eq!(columns("e\u{301}e\u{301}"), 2);
        // No meio do `é`: encosta no começo dele.
        assert_eq!(runs_in("é", &vec![(0..1, style)], 0..2), Vec::new());
        assert_eq!(runs_in("aé", &vec![(0..2, style)], 0..3)[0].0, 0..1);
    }
}
