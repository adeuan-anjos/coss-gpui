//! As regras de texto da busca: comparação, trecho e links.
//!
//! - **Comparação**: sem diferenciar maiúsculas nem acentos ("joao" acha
//!   "João"); cada palavra da consulta casa com o **começo** de uma palavra
//!   do texto ("mar" acha "Marina", "ina" não), e todas precisam casar, em
//!   qualquer ordem. Palavra é uma sequência de letras e números.
//! - **Trecho**: texto curto vai inteiro; longo é cortado em volta do
//!   primeiro acerto, com "…" nas pontas, para o acerto ficar à vista numa
//!   linha.

use std::ops::Range;

/// Um texto com as faixas (em bytes) a destacar.
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct Highlighted {
    pub text: String,
    pub ranges: Vec<Range<usize>>,
}

impl Highlighted {
    pub fn plain(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            ranges: Vec::new(),
        }
    }
}

/// Uma letra sem acento e minúscula (só a primeira, nas que viram várias).
pub fn fold(c: char) -> char {
    if c.is_ascii() {
        return c.to_ascii_lowercase();
    }
    let lower = c.to_lowercase().next().unwrap_or(c);
    match lower {
        'à' | 'á' | 'â' | 'ã' | 'ä' | 'å' | 'ā' | 'ă' | 'ą' => 'a',
        'ç' | 'ć' | 'č' | 'ĉ' | 'ċ' => 'c',
        'ď' | 'đ' => 'd',
        'è' | 'é' | 'ê' | 'ë' | 'ē' | 'ė' | 'ę' | 'ě' => 'e',
        'ğ' | 'ģ' => 'g',
        'ì' | 'í' | 'î' | 'ï' | 'ī' | 'į' | 'ı' => 'i',
        'ķ' => 'k',
        'ĺ' | 'ļ' | 'ľ' | 'ł' => 'l',
        'ñ' | 'ń' | 'ņ' | 'ň' => 'n',
        'ò' | 'ó' | 'ô' | 'õ' | 'ö' | 'ø' | 'ō' | 'ő' => 'o',
        'ŕ' | 'ř' => 'r',
        'ś' | 'š' | 'ş' | 'ș' => 's',
        'ť' | 'ţ' | 'ț' => 't',
        'ù' | 'ú' | 'û' | 'ü' | 'ū' | 'ů' | 'ű' | 'ų' => 'u',
        'ý' | 'ÿ' => 'y',
        'ź' | 'ż' | 'ž' => 'z',
        other => other,
    }
}

/// Uma marca combinante (o acento separado da letra, como em "a" + U+0303):
/// faz parte da palavra e some na comparação, como o acento pré-composto.
fn is_mark(c: char) -> bool {
    matches!(
        c as u32,
        0x0300..=0x036F | 0x1AB0..=0x1AFF | 0x1DC0..=0x1DFF | 0x20D0..=0x20FF | 0xFE20..=0xFE2F
    )
}

fn is_word(c: char) -> bool {
    c.is_alphanumeric() || is_mark(c)
}

/// O texto dobrado ([`fold`]), para comparar.
pub fn folded(text: &str) -> String {
    text.chars().filter(|&c| !is_mark(c)).map(fold).collect()
}

/// A consulta preparada uma vez e comparada com muitos textos, sem alocar
/// por texto.
#[derive(Clone, Debug)]
pub struct Matcher {
    /// Cada palavra da consulta, dobrada.
    tokens: Vec<Vec<char>>,
}

impl Matcher {
    pub fn new(query: &str) -> Self {
        let mut tokens: Vec<Vec<char>> = Vec::new();
        let mut current = Vec::new();
        for c in query.chars() {
            if is_mark(c) {
                continue;
            }
            if is_word(c) {
                current.push(fold(c));
            } else if !current.is_empty() {
                tokens.push(std::mem::take(&mut current));
            }
        }
        if !current.is_empty() {
            tokens.push(current);
        }
        // Uma palavra que é começo de outra da consulta não pede nada a
        // mais ("ana an" = "ana"); mais longas primeiro destacam a palavra
        // inteira.
        tokens.sort_by(|a, b| b.len().cmp(&a.len()).then_with(|| a.cmp(b)));
        tokens.dedup();
        let mut kept: Vec<Vec<char>> = Vec::with_capacity(tokens.len());
        for token in tokens {
            if !kept.iter().any(|longer| longer.starts_with(&token)) {
                kept.push(token);
            }
        }
        let mut tokens = kept;
        tokens.truncate(64);
        Self { tokens }
    }

    /// Sem palavras: casa com tudo, sem destaque.
    pub fn is_empty(&self) -> bool {
        self.tokens.is_empty()
    }

    /// O texto casa com todas as palavras da consulta.
    pub fn matches(&self, text: &str) -> bool {
        self.find_into(text, None)
    }

    /// As faixas (em bytes) dos começos de palavra que casaram, em ordem; `None`
    /// se alguma palavra da consulta não casou.
    pub fn find(&self, text: &str) -> Option<Vec<Range<usize>>> {
        let mut ranges = Vec::new();
        self.find_into(text, Some(&mut ranges)).then_some(ranges)
    }

    fn find_into(&self, text: &str, mut ranges: Option<&mut Vec<Range<usize>>>) -> bool {
        if self.tokens.is_empty() {
            return true;
        }
        let all: u64 = if self.tokens.len() == 64 {
            u64::MAX
        } else {
            (1u64 << self.tokens.len()) - 1
        };
        let mut found = 0u64;
        let mut previous_is_word = false;
        for (start, c) in text.char_indices() {
            let word = is_word(c);
            if word && !previous_is_word {
                // Começo de palavra: confere cada palavra da consulta.
                let first = fold(c);
                for (t, token) in self.tokens.iter().enumerate() {
                    if token[0] != first {
                        continue;
                    }
                    if let Some(end) = prefix_end(text, start, token) {
                        found |= 1 << t;
                        match ranges.as_deref_mut() {
                            Some(ranges) => ranges.push(start..end),
                            None if found == all => return true,
                            None => {}
                        }
                        // A mais longa que casou basta para esta palavra.
                        break;
                    }
                }
            }
            previous_is_word = word;
        }
        found == all
    }
}

/// Onde termina `token` (dobrado) lido a partir de `start` em `text`, se
/// casa.
fn prefix_end(text: &str, start: usize, token: &[char]) -> Option<usize> {
    let mut chars = text[start..].char_indices().peekable();
    for &want in token {
        let c = loop {
            let (_, c) = chars.next()?;
            if !is_mark(c) {
                break c;
            }
        };
        if fold(c) != want {
            return None;
        }
    }
    // As marcas da última letra entram no destaque.
    while chars.peek().is_some_and(|&(_, c)| is_mark(c)) {
        chars.next();
    }
    Some(
        chars
            .peek()
            .map_or(text.len(), |&(offset, _)| start + offset),
    )
}

/// Caracteres que o trecho mostra antes do primeiro acerto.
pub const SNIPPET_BEFORE: usize = 24;
/// Tamanho máximo do trecho, em caracteres.
pub const SNIPPET_MAX: usize = 120;

/// O trecho de `text` para uma linha de resultado: quebras viram espaço;
/// curto vai inteiro; longo começa até [`SNIPPET_BEFORE`] caracteres antes
/// do primeiro acerto (no começo de uma palavra), com "…" nas pontas
/// cortadas. As faixas acompanham o corte.
pub fn snippet(text: &str, ranges: &[Range<usize>]) -> Highlighted {
    // Uma linha: as quebras viram espaço (mesmo tamanho em bytes).
    let line: String = text
        .chars()
        .map(|c| if c == '\n' || c == '\r' { ' ' } else { c })
        .collect();
    let chars = line.chars().count();
    if chars <= SNIPPET_MAX {
        return Highlighted {
            text: line,
            ranges: ranges.to_vec(),
        };
    }
    let first = ranges.first().map_or(0, |r| r.start);
    // Começo: até SNIPPET_BEFORE caracteres antes do acerto, avançado até
    // o começo de uma palavra.
    let before: Vec<(usize, char)> = line[..first].char_indices().collect();
    let mut start = before
        .len()
        .checked_sub(SNIPPET_BEFORE)
        .map_or(0, |ix| before[ix].0);
    if start > 0 {
        let rest = &line[start..first];
        if let Some(space) = rest.find(' ') {
            start += space + 1;
        }
    }
    let end = line[start..]
        .char_indices()
        .nth(SNIPPET_MAX)
        .map_or(line.len(), |(offset, _)| start + offset);
    let lead = if start > 0 { "…" } else { "" };
    let tail = if end < line.len() { "…" } else { "" };
    let shift = lead.len() as isize - start as isize;
    let text = format!("{lead}{}{tail}", line[start..end].trim_end());
    let body_end = text.len() - tail.len();
    let ranges = ranges
        .iter()
        .filter(|r| r.start >= start && r.start < end)
        .map(|r| {
            let s = (r.start as isize + shift) as usize;
            let e = ((r.end.min(end)) as isize + shift) as usize;
            s..e.min(body_end)
        })
        .filter(|r| r.start < r.end)
        .collect();
    Highlighted { text, ranges }
}

/// O texto tem um endereço: `http://`, `https://` ou `www.` (sem
/// diferenciar maiúsculas).
pub fn has_link(text: &str) -> bool {
    let bytes = text.as_bytes();
    bytes.windows(4).enumerate().any(|(ix, w)| {
        let at_word_start = ix == 0 || !bytes[ix - 1].is_ascii_alphanumeric();
        at_word_start
            && (w.eq_ignore_ascii_case(b"www.")
                || (w.eq_ignore_ascii_case(b"http")
                    && (text[ix..]
                        .get(..7)
                        .is_some_and(|s| s.eq_ignore_ascii_case("http://"))
                        || text[ix..]
                            .get(..8)
                            .is_some_and(|s| s.eq_ignore_ascii_case("https://")))))
    })
}

/// O nome de usuário digitado como o servidor o compara: sem "@" e espaços
/// nas pontas, em minúsculas; `None` se não pode ser um nome de usuário (3 a
/// 35 caracteres entre letras, números, "." e "_").
pub fn username(text: &str) -> Option<String> {
    let name = text.trim().trim_start_matches('@').to_ascii_lowercase();
    let valid = (3..=35).contains(&name.len())
        && name
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'.' || b == b'_');
    valid.then_some(name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decomposed_accent_matches_like_precomposed() {
        let decomposed = "Joa\u{303}o Silva";
        let ranges = Matcher::new("joao").find(decomposed).unwrap();
        assert_eq!((ranges.len(), ranges[0].start, ranges[0].end), (1, 0, 6));
        assert!(Matcher::new("joa\u{303}o").matches("João"));
        assert_eq!(folded(decomposed), "joao silva");
    }

    #[test]
    fn repeated_words_ask_once() {
        assert!(Matcher::new("ana bia ana").matches("Ana Bia"));
    }

    #[test]
    fn word_that_starts_another_asks_nothing_more() {
        // Digitando "joão j" a caminho de "joão jr": "João Silva" não some.
        assert!(Matcher::new("ana an").matches("Ana"));
        assert!(Matcher::new("joão j").matches("João Silva"));
        assert!(Matcher::new("mar ma").matches("Marina Marcos"));
        assert!(!Matcher::new("ana bia").matches("Ana Souza"));
    }

    #[test]
    fn folds_case_and_accents() {
        assert_eq!(folded("João ÇÃO Ñandú"), "joao cao nandu");
        let m = Matcher::new("joao");
        assert!(m.matches("Falei com o João"));
        assert!(Matcher::new("JOÃO").matches("joao"));
    }

    #[test]
    fn matches_word_starts_only_and_all_words() {
        let m = Matcher::new("mar");
        assert!(m.matches("Marina chegou"));
        assert!(!m.matches("Amar é bom"));
        let m = Matcher::new("chego minutos");
        assert!(m.matches("Chego em 10 minutos"));
        assert!(!m.matches("Chego já"));
        assert!(Matcher::new("minutos chego").matches("Chego em 10 minutos"));
    }

    #[test]
    fn ranges_cover_the_matched_prefixes() {
        let text = "Chego em 10 minutos, Chefe";
        let ranges = Matcher::new("che min").find(text).unwrap();
        assert_eq!(ranges, vec![0..3, 12..15, 21..24]);
        let text = "Ação já";
        assert_eq!(Matcher::new("aca").find(text).unwrap(), vec![0..5]);
    }

    #[test]
    fn empty_query_matches_everything() {
        let m = Matcher::new("  , ");
        assert!(m.is_empty());
        assert_eq!(m.find("qualquer").unwrap(), Vec::<Range<usize>>::new());
    }

    #[test]
    fn longer_token_wins_on_the_same_word() {
        // "a" é começo de "ana": a consulta é só "ana", destacada inteira.
        let ranges = Matcher::new("a ana").find("Ana e Amanda").unwrap();
        assert_eq!(ranges, std::slice::from_ref(&(0..3)));
    }

    #[test]
    fn short_snippet_is_whole_and_one_line() {
        let h = snippet("oi\ntudo bem", std::slice::from_ref(&(3..7)));
        assert_eq!(h.text, "oi tudo bem");
        assert_eq!(h.ranges, vec![3..7]);
    }

    #[test]
    fn long_snippet_is_cut_around_the_first_match() {
        let text = "palavra ".repeat(30) + "alvo " + &"fim ".repeat(40);
        let at = text.find("alvo").unwrap();
        let h = snippet(&text, std::slice::from_ref(&(at..at + 4)));
        assert!(h.text.starts_with('…'));
        assert!(h.text.ends_with('…'));
        assert!(h.text.chars().count() <= SNIPPET_MAX + 2);
        let r = h.ranges[0].clone();
        assert_eq!(&h.text[r], "alvo");
    }

    #[test]
    fn links_are_detected_at_word_starts() {
        assert!(has_link("olha https://exemplo.com"));
        assert!(has_link("WWW.exemplo.com.br"));
        assert!(has_link("http://a"));
        assert!(!has_link("awww.que fofo"));
        assert!(!has_link("http é um protocolo"));
    }

    #[test]
    fn usernames_are_normalized_and_validated() {
        assert_eq!(username(" @Ana.Souza "), Some("ana.souza".into()));
        assert_eq!(username("ab"), None);
        assert_eq!(username("ana souza"), None);
        assert_eq!(username("joão"), None);
    }
}
