//! As cores que os programas de terminal escrevem na saída (`ESC[32m`),
//! viradas em trechos do tema. **Não existe no coss ui** (extensão, ver
//! [`super`]).
//!
//! A saída chega aos poucos e só cresce: o [`Output`] lê só o que é novo. Reler
//! tudo a cada quadro custava 2 ms com 5 mil linhas.

use std::ops::Range;
use std::rc::Rc;

use crate::kit::{FontWeight, HighlightStyle, Hsla, SharedString};
use crate::theme::Theme;

pub(super) type Runs = Vec<(Range<usize>, HighlightStyle)>;

/// Um código maior que isto não é código, chegue ele inteiro ou aos pedaços: segue
/// a leitura.
const LONGEST: usize = 4096;

/// A saída lida até aqui.
#[derive(Default)]
pub(super) struct Output {
    /// O que o app entregou, e até onde já foi lido (um código cortado no meio
    /// espera o resto).
    raw: SharedString,
    read: usize,
    text: String,
    /// O texto como sai: sem o fim em branco.
    shown: SharedString,
    /// Os trechos com estilo. O último pode ainda estar aberto (`open`): cresce
    /// com o que chegar.
    runs: Rc<Runs>,
    open: bool,
    style: HighlightStyle,
    /// Onde começou o trecho com o estilo de agora.
    start: usize,
    theme: Option<Theme>,
}

impl Output {
    /// Lê o que `raw` tem de novo. Devolve se mudou alguma coisa.
    pub(super) fn feed(&mut self, raw: &SharedString, theme: &Theme) -> bool {
        if self.theme == Some(*theme) && self.raw == *raw {
            return false;
        }
        // Outra saída, ou outras cores: do começo.
        if self.theme != Some(*theme) || !raw.starts_with(&self.raw[..self.read]) {
            *self = Self {
                theme: Some(*theme),
                ..Self::default()
            };
        }
        self.raw = raw.clone();
        // Ninguém mais segura a lista entre dois quadros: crescer não a copia.
        if std::mem::take(&mut self.open) {
            Rc::make_mut(&mut self.runs).pop();
        }
        self.read += self.parse(&raw[self.read..], theme);
        if self.text.len() > self.start && self.style != HighlightStyle::default() {
            Rc::make_mut(&mut self.runs).push((self.start..self.text.len(), self.style));
            self.open = true;
        }
        self.shown = self.text.trim_end().to_string().into();
        true
    }

    /// O texto sem os códigos nem o fim em branco.
    pub(super) fn text(&self) -> &SharedString {
        &self.shown
    }

    /// Os trechos com estilo. O que não é cor (mover o cursor, limpar a linha,
    /// trocar o título) some.
    pub(super) fn runs(&self) -> &Rc<Runs> {
        &self.runs
    }

    /// Lê `text` e devolve quantos bytes ficaram lidos.
    fn parse(&mut self, text: &str, theme: &Theme) -> usize {
        let mut at = 0;
        while let Some(c) = text[at..].chars().next() {
            let rest = &text[at..];
            match c {
                '\u{1b}' => match escape(rest) {
                    None if rest.len() < LONGEST => return at,
                    None => at += 1,
                    Some((length, _)) if length + 2 > LONGEST => at += 1,
                    Some((length, colors)) => {
                        if let Some(colors) = colors {
                            self.close_run();
                            apply(colors, &mut self.style, theme);
                        }
                        at += length;
                    }
                },
                // Uma barra de progresso volta ao começo da linha e a reescreve.
                '\r' => {
                    match rest.as_bytes().get(1) {
                        None => return at,
                        Some(b'\n') => {}
                        Some(_) => self.rewind(),
                    }
                    at += 1;
                }
                c if c.is_control() && c != '\n' && c != '\t' => at += c.len_utf8(),
                c => {
                    self.text.push(c);
                    at += c.len_utf8();
                }
            }
        }
        at
    }

    fn close_run(&mut self) {
        if self.text.len() > self.start && self.style != HighlightStyle::default() {
            Rc::make_mut(&mut self.runs).push((self.start..self.text.len(), self.style));
        }
        self.start = self.text.len();
    }

    fn rewind(&mut self) {
        let line = self.text.rfind('\n').map_or(0, |ix| ix + 1);
        self.text.truncate(line);
        let runs = Rc::make_mut(&mut self.runs);
        while let Some((range, _)) = runs.last_mut() {
            range.end = range.end.min(line);
            if range.start < range.end {
                break;
            }
            runs.pop();
        }
        self.start = self.start.min(line);
    }
}

/// O código que começa em `text`: quantos bytes ele tem e, se for de cor, os
/// números dele. `None`: ainda não chegou inteiro.
fn escape(text: &str) -> Option<(usize, Option<&str>)> {
    let bytes = text.as_bytes();
    match bytes.get(1)? {
        b'[' => {
            let end = 2 + bytes[2..].iter().position(|b| (0x40..=0x7e).contains(b))?;
            Some((end + 1, (bytes[end] == b'm').then(|| &text[2..end])))
        }
        // `ESC]…BEL` ou `ESC]…ESC\` (título da janela, link). Outro código no meio
        // interrompe o título, e começa ali.
        b']' => {
            let end = 2 + bytes[2..].iter().position(|b| matches!(b, 0x07 | 0x1b))?;
            Some(match (bytes[end], bytes.get(end + 1)) {
                (0x07, _) => (end + 1, None),
                (_, Some(b'\\')) => (end + 2, None),
                (_, Some(_)) => (end, None),
                (_, None) => return None,
            })
        }
        _ => Some((1 + text[1..].chars().next()?.len_utf8(), None)),
    }
}

fn apply(args: &str, style: &mut HighlightStyle, theme: &Theme) {
    let mut codes = args
        .split([';', ':'])
        .map(|code| code.parse::<u32>().unwrap_or(0));
    while let Some(code) = codes.next() {
        match code {
            0 => *style = HighlightStyle::default(),
            1 => style.font_weight = Some(FontWeight::BOLD),
            2 => style.color = Some(theme.muted_foreground),
            22 => {
                style.font_weight = None;
                if style.color == Some(theme.muted_foreground) {
                    style.color = None;
                }
            }
            30..=37 => style.color = color(code - 30, theme),
            90..=97 => style.color = color(code - 90, theme),
            39 => style.color = None,
            // `38;5;N` e `38;2;R;G;B`: paleta própria do programa. Os números
            // seguintes são dela, não outros códigos.
            38 | 48 => {
                let skip = if codes.next() == Some(5) { 1 } else { 3 };
                for _ in 0..skip {
                    codes.next();
                }
            }
            _ => {}
        }
    }
}

/// As oito cores do terminal nas do tema, que se leem no claro e no escuro.
fn color(ix: u32, theme: &Theme) -> Option<Hsla> {
    match ix {
        0 => Some(theme.muted_foreground),
        1 => Some(theme.destructive_foreground),
        2 => Some(theme.success_foreground),
        3 => Some(theme.warning_foreground),
        // Azul, magenta e ciano: o tema só tem um tom frio.
        4..=6 => Some(theme.info_foreground),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(text: &str, theme: &Theme) -> (String, Runs) {
        let mut output = Output::default();
        output.feed(&text.to_string().into(), theme);
        (output.text.clone(), output.runs().to_vec())
    }

    #[test]
    fn colors_become_runs_and_the_rest_disappears() {
        let theme = Theme::light();
        let (text, runs) = parse(
            "ok \u{1b}[32mPASS\u{1b}[0m \u{1b}[2Kend\u{1b}]0;t\u{7}!",
            &theme,
        );
        assert_eq!(text, "ok PASS end!");
        assert_eq!(runs.len(), 1);
        assert_eq!(runs[0].0, 3..7);
        assert_eq!(runs[0].1.color, Some(theme.success_foreground));
        // A paleta de 256 cores não vira negrito nem outra cor.
        let (text, runs) = parse("\u{1b}[38;5;1mx\u{1b}[1;31my", &theme);
        assert_eq!(text, "xy");
        assert_eq!(runs.len(), 1);
        assert_eq!(runs[0].0, 1..2);
    }

    #[test]
    fn a_carriage_return_rewrites_the_line() {
        let theme = Theme::light();
        let (text, runs) = parse("a\n\u{1b}[31m10%\r100%\u{1b}[0m\r\nb", &theme);
        assert_eq!(text, "a\n100%\nb");
        assert_eq!(runs, vec![(2..6, runs[0].1)]);
        assert_eq!(parse("cut \u{1b}[3", &theme).0, "cut ");
    }

    /// Chegar aos pedaços, cortado em qualquer lugar, dá o mesmo que chegar
    /// inteiro.
    #[test]
    fn pieces_read_like_the_whole() {
        let theme = Theme::dark();
        let full = "a \u{1b}[1;32mok\u{1b}[0m\r\n10%\r\u{1b}[31mé 90%\u{1b}]0;título\u{1b}\\\n\u{1b}[33mfim";
        let whole = parse(full, &theme);
        for cut in (1..full.len()).filter(|ix| full.is_char_boundary(*ix)) {
            let mut output = Output::default();
            output.feed(&full[..cut].to_string().into(), &theme);
            assert!(output.feed(&full.to_string().into(), &theme));
            assert_eq!(
                (output.text.clone(), output.runs().to_vec()),
                whole,
                "corte em {cut}"
            );
            assert!(!output.feed(&full.to_string().into(), &theme));
        }
        // Um título interrompido por outro código, e um código que nunca acaba.
        assert_eq!(parse("\u{1b}]0;x\u{1b}[31mred", &theme).0, "red");
        let endless = format!("\u{1b}[{}", "1;".repeat(LONGEST));
        assert!(parse(&endless, &theme).0.starts_with('['));
        // Perto do limite, o corte também não muda nada.
        for size in LONGEST - 6..LONGEST + 3 {
            let title = format!("a\u{1b}]{}\u{7}b", "x".repeat(size));
            let mut output = Output::default();
            output.feed(&title[..title.len() - 2].to_string().into(), &theme);
            output.feed(&title.clone().into(), &theme);
            assert_eq!(output.text, parse(&title, &theme).0, "{size}");
        }
        let mut output = Output::default();
        output.feed(&"another one".into(), &theme);
        output.feed(&full.to_string().into(), &theme);
        assert_eq!(output.text, whole.0);
    }
}
