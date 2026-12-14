//! Trava das classes (gate genérico de 28/11/2026, depois de o `me-0` do
//! `chat-demo-composer.tsx` ficar de fora do porte do chat e deixar 8 px a
//! mais entre o "+" e o campo; endurecida em 29/11/2026 pela auditoria).
//!
//! O padrão do erro: **uma classe do original não virou código**. Não importa
//! se o arquivo é componente, peça de demo, página de vitrine ou particle de
//! exemplo. Por isso a trava vale para todo arquivo do coss que algum `.rs`
//! cita:
//!
//! 1. cada classe do arquivo citado está nos `.rs` que o citam:
//!    - utilidade com conversão mecânica (espaçamento, tamanho, texto, peso,
//!      raio, opacidade, cor): **o código convertido** (`gap-1` →
//!      `.gap(px(4.))`), nunca só o nome num comentário;
//!    - classe com variante (`hover:`, `dark:`, `data-pressed:`, `in-[...]:`)
//!      ou valor arbitrário: escrita igual no registro de conversão do módulo
//!      (a condição é lógica, não um método);
//!    - o resto: o método do GPUI de mesmo nome (`.items_center(`) ou o
//!      registro;
//! 2. cada peça que o arquivo citado importa do registro (componente, peça
//!    de demo, hook) foi portada (algum `.rs` a cita) ou está nomeada num
//!    trecho "Not ported" de quem a usa;
//! 3. cada página de componente porta todos os exemplos (`p-<nome>-N`) do
//!    `.mdx` original ou os nomeia no "Not ported";
//! 4. o caminho inverso (`extra_styles_are_declared`): cada medida literal
//!    (`.h(px(24.))`, `.icon_sized(…, 18.)`) sai de uma classe **da mesma
//!    propriedade** nos arquivos citados, e cada troca de fonte de uma classe
//!    de fonte; o resto é estilo a mais e precisa de `// gpui: <motivo>` na
//!    linha ou logo acima.
//!
//! O registro é uma declaração: o que ele afirma sem código, só a comparação
//! de pixels (`tools/parity/inkdiff.mjs`) verifica. Por isso ele diz "a
//! fazer"/"Not ported" para o que falta.
//!
//! As classes vêm de `tools/parity/coss-manifest.txt` (só nomes de classe e
//! caminhos, uma lista por literal, gerado por `tools/parity/fetch-coss.ps1`
//! num commit fixo do coss).
//!
//! Classes que só valem fora do desktop (`max-md:`, `pointer-coarse:`) não
//! contam. `sm:`/`md:`/`lg:` contam como a classe base (a janela é de
//! desktop) e substituem a base do mesmo grupo **na mesma lista**.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

struct CossFile {
    /// Uma lista por literal de classes do arquivo.
    lists: Vec<Vec<String>>,
    imports: Vec<String>,
}

impl CossFile {
    fn classes(&self) -> impl Iterator<Item = &String> {
        self.lists.iter().flatten()
    }
}

struct Manifest {
    files: BTreeMap<String, CossFile>,
    pages: BTreeMap<String, Vec<String>>,
}

fn manifest() -> Manifest {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let text = fs::read_to_string(root.join("tools/parity/coss-manifest.txt"))
        .expect("tools/parity/coss-manifest.txt: rode tools/parity/fetch-coss.ps1");
    let mut files = BTreeMap::new();
    let mut pages = BTreeMap::new();
    let mut current: Option<String> = None;
    for line in text.lines() {
        let (kind, rest) = line.split_once(' ').unwrap_or((line, ""));
        match kind {
            "file" => {
                current = Some(rest.to_string());
                files.insert(
                    rest.to_string(),
                    CossFile {
                        lists: Vec::new(),
                        imports: Vec::new(),
                    },
                );
            }
            "classes" => {
                let file = files.get_mut(current.as_ref().unwrap()).unwrap();
                file.lists = rest
                    .split(" | ")
                    .map(|list| list.split_whitespace().map(str::to_string).collect())
                    .filter(|list: &Vec<String>| !list.is_empty())
                    .collect();
            }
            "imports" => {
                let file = files.get_mut(current.as_ref().unwrap()).unwrap();
                file.imports = rest.split_whitespace().map(str::to_string).collect();
            }
            "page" => {
                let mut words = rest.split_whitespace();
                let name = words.next().unwrap().to_string();
                pages.insert(name, words.map(str::to_string).collect());
            }
            _ => {}
        }
    }
    Manifest { files, pages }
}

fn rust_files(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            rust_files(&path, out);
        } else if path.extension().is_some_and(|ext| ext == "rs") {
            out.push(path);
        }
    }
}

/// Os `.rs` do porte (componentes e documentação), com o texto.
fn sources() -> Vec<(String, String)> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut paths = Vec::new();
    rust_files(&root.join("src"), &mut paths);
    rust_files(&root.join("docs/src"), &mut paths);
    paths
        .into_iter()
        .map(|path| {
            let name = path
                .strip_prefix(root)
                .unwrap()
                .to_string_lossy()
                .replace('\\', "/");
            (name, fs::read_to_string(&path).unwrap())
        })
        .collect()
}

/// O código sem comentários: a conversão mecânica precisa estar aqui.
fn code_only(source: &str) -> String {
    source
        .lines()
        .map(|line| match line.find("//") {
            Some(ix) => &line[..ix],
            None => line,
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// Um nome inteiro no texto (`p-card-1` não casa com `p-card-10`).
fn contains_token(text: &str, token: &str) -> bool {
    let is_part = |c: char| c.is_ascii_alphanumeric() || c == '-' || c == '_';
    text.match_indices(token).any(|(ix, _)| {
        let before = text[..ix].chars().next_back();
        let after = text[ix + token.len()..].chars().next();
        !before.is_some_and(is_part) && !after.is_some_and(is_part)
    })
}

/// Arquivos do coss que um `.rs` cita: o caminho completo, ou o nome de um
/// particle (`p-button-3`).
fn citations(source: &str, manifest: &Manifest) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    for (start, _) in source.match_indices("apps/ui/") {
        let rest = &source[start..];
        let end = rest
            .find(|c: char| !(c.is_ascii_alphanumeric() || "/_.-".contains(c)))
            .unwrap_or(rest.len());
        let path = rest[..end].trim_end_matches('.');
        if manifest.files.contains_key(path) {
            out.insert(path.to_string());
        }
    }
    for (start, _) in source.match_indices("p-") {
        let before = source[..start].chars().next_back();
        if before.is_some_and(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_') {
            continue;
        }
        let rest = &source[start..];
        let end = rest
            .find(|c: char| !(c.is_ascii_alphanumeric() || c == '-'))
            .unwrap_or(rest.len());
        let path = format!("apps/ui/registry/default/particles/{}.tsx", &rest[..end]);
        if manifest.files.contains_key(&path) {
            out.insert(path);
        }
    }
    out
}

/// Prefixos que não valem numa janela de desktop em português/inglês: telas
/// estreitas (`max-*`), toque, impressão e escrita da direita para a esquerda.
const NOT_DESKTOP: &[&str] = &[
    "max-sm:",
    "max-md:",
    "max-lg:",
    "max-xl:",
    "pointer-coarse:",
    "[@media(pointer:coarse)]:",
    "touch:",
    "print:",
    "rtl:",
];

/// Classes sem efeito no GPUI, com o motivo. Só entra aqui o que não muda
/// nada na tela nem no comportamento de uma janela GPUI.
const NO_EFFECT: &[(&str, &str)] = &[
    (
        "outline-none",
        "o GPUI não desenha contorno de foco próprio",
    ),
    ("select-none", "texto de div não é selecionável no GPUI"),
    ("cursor-default", "cursor padrão do GPUI"),
    ("will-change-transform", "dica de composição do navegador"),
    ("transform-gpu", "dica de composição do navegador"),
    (
        "bg-clip-padding",
        "o GPUI pinta o fundo por dentro da borda",
    ),
    (
        "not-dark:bg-clip-padding",
        "o GPUI pinta o fundo por dentro da borda",
    ),
    ("antialiased", "suavização ligada por coss_gpui::init"),
    ("[-webkit-touch-callout:none]", "menu de toque do Safari"),
    (
        "[-webkit-tap-highlight-color:transparent]",
        "realce de toque do Safari",
    ),
    ("touch-none", "gesto de toque do navegador"),
    (
        "text-start",
        "o texto do GPUI já começa no início da linha (LTR)",
    ),
    (
        "m-0",
        "zera a margem padrão do navegador (`<p>`, `<ul>`); no GPUI não há",
    ),
    (
        "p-0",
        "zera o padding padrão do navegador (`<ul>`); no GPUI não há",
    ),
    ("touch-manipulation", "gesto de toque do navegador"),
];

/// A utilidade depois das variantes: o último `:` fora de colchetes e
/// parênteses (`md:[--x:8]` → `[--x:8]`).
fn split_variants(token: &str) -> (&str, &str) {
    let mut depth = 0i32;
    let mut cut = None;
    for (ix, c) in token.char_indices() {
        match c {
            '[' | '(' => depth += 1,
            ']' | ')' => depth -= 1,
            ':' if depth == 0 => cut = Some(ix),
            _ => {}
        }
    }
    match cut {
        Some(ix) => (&token[..=ix], &token[ix + 1..]),
        None => ("", token),
    }
}

fn strip_desktop_prefixes(token: &str) -> Option<String> {
    let token = token.trim_start_matches('!');
    if NOT_DESKTOP.iter().any(|prefix| token.contains(prefix)) {
        return None;
    }
    let mut token = token.to_string();
    for prefix in ["sm:", "md:", "lg:", "xl:"] {
        if let Some(rest) = token.strip_prefix(prefix) {
            token = rest.to_string();
        }
    }
    Some(token)
}

/// Grupo da classe (para `sm:h-8` substituir `h-9`): as variantes e o nome
/// sem o valor.
fn group(token: &str) -> String {
    let (variants, utility) = split_variants(token);
    let utility = utility.trim_start_matches('-');
    let key = match utility.rsplit_once('-') {
        Some((key, value))
            if value.starts_with('[')
                || value.starts_with('(')
                || value.chars().next().is_some_and(|c| c.is_ascii_digit())
                || [
                    "px", "full", "auto", "none", "xs", "sm", "base", "lg", "xl", "2xl", "3xl",
                ]
                .contains(&value) =>
        {
            match key {
                "text" if ["xs", "sm", "base", "lg", "xl", "2xl", "3xl"].contains(&value) => {
                    "text-size"
                }
                key => key,
            }
        }
        _ => utility,
    };
    format!("{variants}{key}")
}

/// Classes que valem no desktop, já sem `sm:`/`md:` e sem as bases
/// substituídas por eles na mesma lista.
fn desktop_classes(lists: &[Vec<String>]) -> Vec<(String, String)> {
    let responsive_prefix = |token: &str| {
        ["sm:", "md:", "lg:", "xl:"]
            .iter()
            .any(|p| token.starts_with(p))
    };
    let mut out = Vec::new();
    for list in lists {
        let responsive: BTreeSet<String> = list
            .iter()
            .filter(|token| responsive_prefix(token))
            .filter_map(|token| strip_desktop_prefixes(token))
            .map(|token| group(&token))
            .collect();
        for token in list {
            let Some(stripped) = strip_desktop_prefixes(token) else {
                continue;
            };
            if !responsive_prefix(token) && responsive.contains(&group(&stripped)) {
                continue;
            }
            out.push((token.clone(), stripped));
        }
    }
    out
}

/// Valor em px de um valor de espaçamento do Tailwind (`2.5` → 10).
fn spacing(value: &str) -> Option<f32> {
    if value == "px" {
        return Some(1.);
    }
    if let Ok(n) = value.parse::<f32>() {
        return Some(n * 4.);
    }
    let inner = value.strip_prefix('[')?.strip_suffix(']')?;
    if let Some(n) = inner.strip_suffix("px") {
        return n.parse().ok();
    }
    if let Some(n) = inner.strip_suffix("rem") {
        return n.parse::<f32>().ok().map(|n| n * 16.);
    }
    // `calc(--spacing(A)-Bpx)` e `calc(--spacing(A)+Bpx)`.
    let calc = inner.strip_prefix("calc(--spacing(")?;
    let (a, rest) = calc.split_once(')')?;
    let a: f32 = a.parse().ok()?;
    let rest = rest.strip_suffix(')')?;
    let (sign, b) = if let Some(b) = rest.strip_prefix('-') {
        (-1., b)
    } else {
        (1., rest.strip_prefix('+')?)
    };
    let b: f32 = b.strip_suffix("px")?.parse().ok()?;
    Some(a * 4. + sign * b)
}

fn number(value: f32) -> String {
    if value.fract() == 0. {
        format!("{}.", value as i64)
    } else {
        format!("{value}")
    }
}

/// Propriedade de uma utilidade de medida e os métodos do GPUI que a
/// convertem.
const SPACING: &[(&str, &[&str])] = &[
    ("p", &["p", "padding"]),
    ("px", &["px", "padding_x"]),
    ("py", &["py", "padding_y"]),
    ("pt", &["pt"]),
    ("pb", &["pb"]),
    ("pl", &["pl"]),
    ("pr", &["pr"]),
    ("ps", &["pl"]),
    ("pe", &["pr"]),
    ("m", &["m", "margin"]),
    ("mx", &["mx"]),
    ("my", &["my"]),
    ("mt", &["mt"]),
    ("mb", &["mb", "margin_bottom"]),
    ("ml", &["ml"]),
    ("mr", &["mr"]),
    ("ms", &["ml", "margin"]),
    ("me", &["mr", "margin"]),
    ("gap", &["gap"]),
    ("gap-x", &["gap_x", "gap"]),
    ("gap-y", &["gap_y", "gap"]),
    ("w", &["w", "min_w", "max_w", "width"]),
    ("h", &["h", "min_h", "max_h", "height"]),
    ("size", &["size", "w", "h", "icon_sized"]),
    ("min-w", &["min_w"]),
    ("min-h", &["min_h"]),
    ("max-w", &["max_w", "width"]),
    ("max-h", &["max_h", "max_height"]),
    ("top", &["top"]),
    ("left", &["left"]),
    ("right", &["right"]),
    ("bottom", &["bottom"]),
    ("inset", &["inset", "top"]),
    ("start", &["left"]),
    ("end", &["right"]),
];

/// O raio do Tailwind v4 com o `--radius` de 10 px do coss (o coss redefine
/// `sm`, `md`, `lg` e `xl`; os outros são os do Tailwind).
fn radius_px(size: &str) -> Option<f32> {
    Some(match size {
        "xs" => 2.,
        "sm" => 6.,
        "md" | "" => 8.,
        "lg" => 10.,
        "xl" => 14.,
        "2xl" => 16.,
        "3xl" => 24.,
        "4xl" => 32.,
        "full" => 999.,
        _ => return None,
    })
}

/// O valor em px (ou a fração, na opacidade) de uma utilidade com conversão
/// mecânica, para achar a linha do código que o usa.
fn mechanical_value(utility: &str) -> Option<f32> {
    let negative = utility.starts_with('-');
    let utility = utility.trim_start_matches('-');
    if let Some((key, value)) = utility.rsplit_once('-')
        && SPACING.iter().any(|(k, _)| *k == key)
        && let Some(px) = spacing(value)
    {
        return Some(if negative { -px } else { px });
    }
    if let Some(size) = utility.strip_prefix("text-") {
        return match size.split('/').next().unwrap() {
            "xs" => Some(12.),
            "sm" => Some(14.),
            "base" => Some(16.),
            "lg" => Some(18.),
            "xl" => Some(20.),
            "2xl" => Some(24.),
            _ => None,
        };
    }
    if let Some(radius) = utility.strip_prefix("rounded") {
        let radius = radius.trim_start_matches('-');
        return radius_px(radius.rsplit('-').next().unwrap_or(radius));
    }
    if let Some(opacity) = utility.strip_prefix("opacity-") {
        return opacity.parse::<f32>().ok().map(|n| n / 100.);
    }
    None
}

/// A conversão mecânica de uma utilidade, quando ela tem uma: os trechos de
/// código (sem espaços) que a mostram. `None`: sem conversão mecânica.
fn mechanical(utility: &str) -> Option<Vec<String>> {
    let negative = utility.starts_with('-');
    let utility = utility.trim_start_matches('-');
    let mut out = Vec::new();
    if let Some((key, value)) = utility.rsplit_once('-')
        && let Some((_, methods)) = SPACING.iter().find(|(k, _)| *k == key)
        && let Some(px) = spacing(value)
    {
        let px = if negative { -px } else { px };
        for method in *methods {
            out.push(format!(".{method}(px({}", number(px)));
            out.push(format!(".{method}({}", number(px)));
            out.push(format!(",{})", number(px)));
        }
        if px == 0. {
            out.push(format!(".{}_0(", key.replace('-', "_")));
        }
        out.push(format!(".{}(", utility.replace(['-', '.'], "_")));
        return Some(out);
    }
    if let Some(size) = utility.strip_prefix("text-") {
        let size = size.split('/').next().unwrap();
        // Alinhamento e quebra não são cor nem tamanho.
        if [
            "balance", "pretty", "wrap", "nowrap", "center", "start", "end", "left", "right",
            "justify", "ellipsis", "clip",
        ]
        .contains(&size)
        {
            return None;
        }
        let px = match size {
            "xs" => Some(12.),
            "sm" => Some(14.),
            "base" => Some(16.),
            "lg" => Some(18.),
            "xl" => Some(20.),
            "2xl" => Some(24.),
            _ => size
                .strip_prefix('[')
                .and_then(|s| s.strip_suffix("rem]"))
                .and_then(|s| s.parse::<f32>().ok())
                .map(|rem| rem * 16.),
        };
        if let Some(px) = px {
            out.push(format!("text_size(px({}", number(px)));
            out.push(format!(".text_{size}("));
            return Some(out);
        }
    }
    if let Some(weight) = utility.strip_prefix("font-")
        && ["normal", "medium", "semibold", "bold"].contains(&weight)
    {
        out.push(format!("FontWeight::{}", weight.to_uppercase()));
        return Some(out);
    }
    if let Some(radius) = utility.strip_prefix("rounded")
        && !radius.contains('[')
        && !radius.contains('(')
    {
        let radius = radius.trim_start_matches('-');
        let size = radius.rsplit('-').next().unwrap_or(radius);
        match size {
            "full" => out.extend(
                ["999.", "f32::INFINITY", ".rounded_full(", "radius(9999."].map(String::from),
            ),
            "" => out.push("radius::MD".into()),
            size => out.push(format!("radius::{}", size.to_uppercase())),
        }
        if let Some(px) = radius_px(size) {
            out.push(format!(".rounded(px({}", number(px)));
            out.push(format!(".radius({}", number(px)));
            out.push(format!(".radius(px({}", number(px)));
        }
        out.push(format!(".{}(", utility.replace(['-', '.'], "_")));
        return Some(out);
    }
    if let Some(opacity) = utility.strip_prefix("opacity-")
        && let Ok(n) = opacity.parse::<f32>()
    {
        out.push(format!("opacity({}", number(n / 100.)));
        out.push(number(n / 100.));
        return Some(out);
    }
    // Cores: `bg-primary/12` → o campo `primary` e `0.12`.
    for prefix in [
        "bg-", "text-", "border-", "ring-", "fill-", "stroke-", "outline-",
    ] {
        if let Some(color) = utility.strip_prefix(prefix) {
            let (name, alpha) = match color.split_once('/') {
                Some((name, alpha)) => (name, alpha.parse::<f32>().ok()),
                None => (color, None),
            };
            if name.contains('[') || name.contains('(') {
                return None;
            }
            // `border-y`, `border-2`: lado ou largura, não cor.
            if prefix == "border-"
                && (["t", "b", "l", "r", "x", "y", "s", "e"].contains(&name)
                    || name.parse::<f32>().is_ok())
            {
                return None;
            }
            if name == "transparent" {
                out.push("transparent".into());
                return Some(out);
            }
            let field = format!(".{}", name.replace('-', "_"));
            out.push(match alpha {
                Some(alpha) => format!("{field}\u{0}{}", number(alpha / 100.)),
                None => field,
            });
            return Some(out);
        }
    }
    None
}

/// Uma linha de código com o valor e, no comentário da mesma linha, a classe
/// (`12. // pt-3`): a conversão fica presa ao lugar onde acontece. Sem
/// `value` (cores, `Separator`), basta a linha ter código.
fn annotated(lines: &[(String, String)], token: &str, value: Option<f32>) -> bool {
    lines.iter().any(|(code, comment)| {
        contains_token(comment, token)
            && !code.trim().is_empty()
            && value.is_none_or(|value| {
                // Com números na linha, um deles é o valor da classe; sem
                // número (constante, expressão), vale a linha anotada.
                let value = number(value);
                let numbers: Vec<&str> = code
                    .split(|c: char| !(c.is_ascii_digit() || c == '.' || c == '-'))
                    .filter(|word| word.contains('.') && word.chars().any(|c| c.is_ascii_digit()))
                    .collect();
                numbers.is_empty() || numbers.contains(&value.as_str()) || comment.contains("gpui:")
            })
    })
}

/// A classe declarada como não portada ou sem efeito aqui: escrita num
/// trecho que diz "Not ported", "Not part of" ou "sem efeito".
fn declared_not_ported(text: &str, token: &str) -> bool {
    let lines: Vec<&str> = text.lines().collect();
    lines.iter().enumerate().any(|(ix, line)| {
        (line.contains("Not ported") || line.contains("Not part of") || line.contains("sem efeito"))
            && lines[ix..(ix + 13).min(lines.len())]
                .iter()
                .any(|near| contains_token(near, token))
    })
}

fn accounted(
    token: &str,
    stripped: &str,
    text: &str,
    code: &str,
    lines: &[(String, String)],
) -> bool {
    if NO_EFFECT.iter().any(|(class, _)| *class == stripped) {
        return true;
    }
    if declared_not_ported(text, token) || declared_not_ported(text, stripped) {
        return true;
    }
    let (variants, utility) = split_variants(stripped);
    // Com variante ou valor arbitrário: a condição é lógica; vale o registro.
    if !variants.is_empty() || utility.starts_with('[') || utility.starts_with('*') {
        return text.contains(token) || text.contains(stripped);
    }
    match mechanical(utility) {
        // Conversão mecânica: o código precisa mostrá-la.
        // `h-px`/`w-px` são a linha da `Separator`, não uma medida solta.
        Some(candidates) if utility != "h-px" && utility != "w-px" => {
            candidates
                .iter()
                .any(|candidate| match candidate.split_once('\u{0}') {
                    Some((field, alpha)) => code.contains(field) && code.contains(alpha),
                    None => code.contains(candidate.as_str()),
                })
                || annotated(lines, stripped, mechanical_value(utility))
        }
        // Sem conversão mecânica: o método do mesmo nome ou o registro.
        _ => {
            let method = format!(".{}(", utility.replace(['-', '.'], "_"));
            let synonyms: &[&str] = match utility {
                "flex" | "inline-flex" => &[".flex("],
                "shrink-0" => &[".flex_shrink_0("],
                "grow" => &[".flex_grow("],
                "border" => &[".border_1("],
                "hidden" => &[".hidden(", ".invisible("],
                "sr-only" => &["accessibility_label"],
                "tabular-nums" => &["tabular_nums("],
                "text-balance" => &[".text_balance("],
                "bg-transparent" => &["transparent_black()"],
                "border-y" => &[".border_t_1()"],
                "border-x" => &[".border_l_1()"],
                "h-px" => &["Separator::horizontal("],
                "w-px" => &["Separator::vertical("],
                _ => &[],
            };
            code.contains(&method)
                || synonyms.iter().any(|s| code.contains(s))
                || text.contains(token)
                || text.contains(stripped)
        }
    }
}

/// Quem cita cada arquivo do coss.
fn owners<'a>(
    sources: &'a [(String, String)],
    manifest: &Manifest,
) -> BTreeMap<String, Vec<&'a (String, String)>> {
    let mut out: BTreeMap<String, Vec<&(String, String)>> = BTreeMap::new();
    for source in sources {
        for cited in citations(&source.1, manifest) {
            out.entry(cited).or_default().push(source);
        }
    }
    out
}

/// Dívida registrada quando a trava nasceu (28/11/2026) ou endureceu
/// (29/11/2026): componentes portados antes dela, com a **quantidade** de
/// achados de cada um. A trava falha se a quantidade crescer (regressão
/// nova num arquivo endividado) ou cair (a dívida diminuiu: atualize o
/// número). Não acrescente entradas para fazer passar.
const PENDING_CLASSES: &[(&str, usize)] = &[
    ("apps/ui/registry/default/particles/p-card-1.tsx", 7),
    ("apps/ui/registry/default/particles/p-card-10.tsx", 7),
    ("apps/ui/registry/default/particles/p-card-11.tsx", 1),
    ("apps/ui/registry/default/particles/p-card-7.tsx", 8),
    ("apps/ui/registry/default/particles/p-composer-13.tsx", 26),
    ("apps/ui/registry/default/particles/p-composer-3.tsx", 9),
    ("apps/ui/registry/default/particles/p-frame-1.tsx", 0),
    ("apps/ui/registry/default/particles/p-frame-2.tsx", 2),
    ("apps/ui/registry/default/particles/p-frame-3.tsx", 0),
    ("apps/ui/registry/default/particles/p-frame-4.tsx", 0),
    ("apps/ui/registry/default/particles/p-input-group-6.tsx", 1),
    ("apps/ui/registry/default/particles/p-skeleton-1.tsx", 2),
    ("apps/ui/registry/default/particles/p-tabs-9.tsx", 2),
    ("apps/ui/registry/default/particles/p-textarea-6.tsx", 3),
    ("apps/ui/registry/default/ui/avatar.tsx", 32),
    ("apps/ui/registry/default/ui/badge.tsx", 19),
    ("apps/ui/registry/default/ui/button.tsx", 64),
    ("apps/ui/registry/default/ui/card.tsx", 16),
    ("apps/ui/registry/default/ui/frame.tsx", 8),
    ("apps/ui/registry/default/ui/group.tsx", 32),
    ("apps/ui/registry/default/ui/input-group.tsx", 59),
    ("apps/ui/registry/default/ui/input.tsx", 41),
    ("apps/ui/registry/default/ui/kbd.tsx", 2),
    ("apps/ui/registry/default/ui/label.tsx", 1),
    ("apps/ui/registry/default/ui/menu.tsx", 54),
    ("apps/ui/registry/default/ui/popover.tsx", 48),
    ("apps/ui/registry/default/ui/scroll-area.tsx", 22),
    ("apps/ui/registry/default/ui/segmented-control.tsx", 39),
    ("apps/ui/registry/default/ui/separator.tsx", 4),
    ("apps/ui/registry/default/ui/sidebar.tsx", 110),
    ("apps/ui/registry/default/ui/switch.tsx", 23),
    ("apps/ui/registry/default/ui/tabs.tsx", 18),
    ("apps/ui/registry/default/ui/textarea.tsx", 27),
    ("apps/ui/registry/default/ui/toggle-group.tsx", 28),
    ("apps/ui/registry/default/ui/toggle.tsx", 22),
];

/// Mesma dívida, para as peças importadas.
const PENDING_IMPORTS: &[(&str, usize)] = &[
    ("apps/ui/registry/default/particles/p-radio-group-7.tsx", 1),
    ("apps/ui/registry/default/ui/sidebar.tsx", 2),
];

/// Mesma dívida, para os exemplos das páginas.
const PENDING_EXAMPLES: &[(&str, usize)] = &[
    ("docs/src/pages/avatar.rs", 6),
    ("docs/src/pages/badge.rs", 13),
    ("docs/src/pages/button.rs", 19),
    ("docs/src/pages/composer.rs", 3),
    ("docs/src/pages/group.rs", 14),
    ("docs/src/pages/input.rs", 8),
    ("docs/src/pages/input_group.rs", 16),
    ("docs/src/pages/kbd.rs", 2),
    ("docs/src/pages/label.rs", 1),
    ("docs/src/pages/menu.rs", 10),
    ("docs/src/pages/popover.rs", 4),
    ("docs/src/pages/scroll_area.rs", 5),
    ("docs/src/pages/segmented_control.rs", 5),
    ("docs/src/pages/separator.rs", 1),
    ("docs/src/pages/skeleton.rs", 1),
    ("docs/src/pages/switch.rs", 6),
    ("docs/src/pages/tabs.rs", 4),
    ("docs/src/pages/textarea.rs", 5),
    ("docs/src/pages/toggle.rs", 7),
    ("docs/src/pages/toggle_group.rs", 8),
    ("docs/src/pages/tooltip.rs", 3),
];

#[test]
fn cited_classes_are_converted() {
    let manifest = manifest();
    let sources = sources();
    let owners = owners(&sources, &manifest);
    let mut problems = BTreeMap::<String, Vec<String>>::new();
    for (file, citing) in &owners {
        let text: String = citing.iter().map(|(_, s)| s.as_str()).collect();
        let code: String = citing
            .iter()
            .map(|(_, s)| code_only(s))
            .collect::<String>()
            .chars()
            .filter(|c| !c.is_whitespace())
            .collect();
        // Código e comentário de cada linha; um comentário sozinho numa linha
        // vale para a linha de código logo abaixo (o rustfmt põe ali o
        // comentário que estava no fim de uma chamada).
        let mut lines: Vec<(String, String)> = Vec::new();
        for (_, source) in citing {
            let mut carried = String::new();
            for line in source.lines() {
                let (code, comment) = match line.find("//") {
                    Some(ix) => (&line[..ix], &line[ix..]),
                    None => (line, ""),
                };
                if code.trim().is_empty() {
                    if comment.starts_with("//!") || comment.starts_with("///") {
                        carried.clear();
                    } else {
                        carried.push_str(comment);
                    }
                    continue;
                }
                lines.push((code.to_string(), format!("{carried} {comment}")));
                carried.clear();
            }
        }
        for (token, stripped) in desktop_classes(&manifest.files[file].lists) {
            if !accounted(&token, &stripped, &text, &code, &lines) {
                problems.entry(file.clone()).or_default().push(token);
            }
        }
    }
    same_debt_as_menu(&mut problems);
    report(
        "classes do original sem conversão",
        problems,
        PENDING_CLASSES,
    );
}

/// O `context-menu.tsx` tem as classes do `menu.tsx` (com `context-menu-` no
/// lugar de `menu-` nos `data-slot`), convertidas pelo mesmo código
/// (`src/menu.rs`): os achados dele que são, token a token, achados da
/// dívida do `menu.tsx` não contam de novo. Qualquer outro (uma classe
/// trocada, uma que só o `context-menu.tsx` tem) reprova.
fn same_debt_as_menu(problems: &mut BTreeMap<String, Vec<String>>) {
    const CONTEXT: &str = "apps/ui/registry/default/ui/context-menu.tsx";
    const MENU: &str = "apps/ui/registry/default/ui/menu.tsx";
    let Some(context) = problems.remove(CONTEXT) else {
        return;
    };
    let menu: BTreeSet<&String> = problems.get(MENU).into_iter().flatten().collect();
    let own: Vec<String> = context
        .into_iter()
        .filter(|token| !menu.contains(&token.replace("context-menu-", "menu-")))
        .collect();
    if !own.is_empty() {
        problems.insert(CONTEXT.to_string(), own);
    }
}

/// Nome de componente a partir do arquivo (`alert-dialog.tsx` → "AlertDialog").
fn component_names(path: &str) -> Vec<String> {
    let file = path.rsplit('/').next().unwrap();
    let stem = file.split('.').next().unwrap();
    let capitalize = |word: &str| {
        let mut chars = word.chars();
        chars
            .next()
            .map(|c| c.to_uppercase().chain(chars).collect::<String>())
            .unwrap_or_default()
    };
    let pascal: String = stem.split('-').map(capitalize).collect();
    let spaced = stem
        .split('-')
        .map(capitalize)
        .collect::<Vec<_>>()
        .join(" ");
    vec![pascal, spaced, file.to_string()]
}

/// O nome aparece num trecho "Not ported" (na mesma linha ou até 12 linhas
/// depois de uma linha que diz "Not ported"/"Not part of").
fn listed_as_not_ported(text: &str, names: &[String]) -> bool {
    let lines: Vec<&str> = text.lines().collect();
    lines.iter().enumerate().any(|(ix, line)| {
        (line.contains("Not ported") || line.contains("Not part of"))
            && lines[ix..(ix + 13).min(lines.len())]
                .iter()
                .any(|near| names.iter().any(|name| contains_token(near, name)))
    })
}

#[test]
fn imported_pieces_are_ported_or_listed() {
    let manifest = manifest();
    let sources = sources();
    let owners = owners(&sources, &manifest);
    let mut problems = BTreeMap::<String, Vec<String>>::new();
    for (file, citing) in &owners {
        let text: String = citing
            .iter()
            .map(|(_, s)| s.as_str())
            .collect::<Vec<_>>()
            .join("\n");
        for import in &manifest.files[file].imports {
            if import.ends_with("/lib/utils.ts") || owners.contains_key(import) {
                continue;
            }
            if !listed_as_not_ported(&text, &component_names(import)) {
                problems
                    .entry(file.clone())
                    .or_default()
                    .push(import.clone());
            }
        }
    }
    report(
        "peças importadas que não foram portadas nem estão no \"Not ported\"",
        problems,
        PENDING_IMPORTS,
    );
}

#[test]
fn pages_port_every_example() {
    let manifest = manifest();
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut problems = BTreeMap::<String, Vec<String>>::new();
    for (component, particles) in &manifest.pages {
        let page = root.join(format!("docs/src/pages/{}.rs", component.replace('-', "_")));
        let Ok(text) = fs::read_to_string(&page) else {
            continue;
        };
        for particle in particles {
            if !contains_token(&text, particle) {
                problems
                    .entry(format!("docs/src/pages/{}.rs", component.replace('-', "_")))
                    .or_default()
                    .push(particle.clone());
            }
        }
    }
    report(
        "exemplos do .mdx sem porte (cite o `p-<nome>-N` no exemplo ou no \"Not ported\")",
        problems,
        PENDING_EXAMPLES,
    );
}

fn report(title: &str, mut problems: BTreeMap<String, Vec<String>>, pending: &[(&str, usize)]) {
    let mut wrong_count = Vec::new();
    for (entry, count) in pending {
        let found = problems.remove(*entry).map_or(0, |items| items.len());
        if found != *count {
            wrong_count.push(format!("(\"{entry}\", {found})"));
        }
    }
    let mut message = String::new();
    let total: usize = problems.values().map(Vec::len).sum();
    if total > 0 {
        message.push_str(&format!("{title} ({total}):\n"));
        for (file, items) in &problems {
            message.push_str(&format!("  {file}: {}\n", items.join(" ")));
        }
    }
    if !wrong_count.is_empty() {
        message.push_str(&format!(
            "dívida mudou de tamanho (cresceu: corrija; caiu: atualize a lista): {}\n",
            wrong_count.join(", ")
        ));
    }
    assert!(message.is_empty(), "\n{message}");
}

/// Medidas em px que as classes dos arquivos citados produzem, por
/// propriedade: espaçamento, tamanho, texto, altura de linha, raio, borda.
fn class_values(classes: &[String]) -> BTreeMap<&'static str, BTreeSet<String>> {
    let mut out: BTreeMap<&'static str, BTreeSet<String>> = BTreeMap::new();
    let mut add = |family: &'static str, value: f32| {
        out.entry(family).or_default().insert(number(value));
    };
    for family in ["spacing", "size", "text", "leading", "radius", "border"] {
        add(family, 0.);
    }
    for token in classes {
        let Some(stripped) = strip_desktop_prefixes(token) else {
            continue;
        };
        let (_, utility) = split_variants(&stripped);
        let utility = utility.trim_start_matches('-');
        if let Some((key, value)) = utility.rsplit_once('-')
            && let Some(px) = spacing(value)
        {
            let family = match key {
                "w" | "h" | "size" | "min-w" | "min-h" | "max-w" | "max-h" => "size",
                "leading" => "leading",
                _ => "spacing",
            };
            add(family, px);
        }
        if let Some(size) = utility.strip_prefix("text-") {
            let (size, leading) = size.split_once('/').unwrap_or((size, ""));
            let pair = match size {
                "xs" => Some((12., 16.)),
                "sm" => Some((14., 20.)),
                "base" => Some((16., 24.)),
                "lg" => Some((18., 28.)),
                "xl" => Some((20., 28.)),
                "2xl" => Some((24., 32.)),
                _ => None,
            };
            let arbitrary = size
                .strip_prefix('[')
                .and_then(|s| s.strip_suffix(']'))
                .and_then(|s| {
                    s.strip_suffix("rem")
                        .and_then(|n| n.parse::<f32>().ok().map(|n| n * 16.))
                        .or_else(|| s.strip_suffix("px").and_then(|n| n.parse().ok()))
                });
            if let Some(font) = arbitrary {
                add("text", font);
            }
            if let Some((font, line)) = pair {
                add("text", font);
                match leading {
                    "none" => add("leading", font),
                    "" => add("leading", line),
                    n => {
                        if let Some(px) = spacing(n) {
                            add("leading", px);
                        }
                    }
                }
            }
        }
        if let Some(size) = utility
            .strip_prefix("max-w-")
            .or_else(|| utility.strip_prefix("w-"))
        {
            let px = match size {
                "3xs" => Some(256.),
                "2xs" => Some(288.),
                "xs" => Some(320.),
                "sm" => Some(384.),
                "md" => Some(448.),
                "lg" => Some(512.),
                "xl" => Some(576.),
                "2xl" => Some(672.),
                "3xl" => Some(768.),
                "4xl" => Some(896.),
                _ => None,
            };
            if let Some(px) = px {
                add("size", px);
            }
        }
        if let Some(radius) = utility.strip_prefix("rounded") {
            let radius = radius.trim_start_matches('-');
            if let Some(px) = radius_px(radius.rsplit('-').next().unwrap_or(radius)) {
                add("radius", px);
            }
        }
        // Variável com espaçamento (`[--viewport-inline-padding:--spacing(2)]`,
        // `[--composer-radius:--spacing(6)]`): o valor vale para qualquer
        // propriedade que a use.
        if let Some(inner) = utility.strip_prefix("[--")
            && let Some((_, value)) = inner.split_once(":--spacing(")
            && let Some(n) = value.strip_suffix(")]").and_then(|n| n.parse::<f32>().ok())
        {
            for family in ["spacing", "size", "text", "leading", "radius", "border"] {
                add(family, n * 4.);
            }
        }
        for prefix in ["border-", "ring-", "outline-", "ring-offset-"] {
            if let Some(n) = utility.strip_prefix(prefix)
                && let Ok(n) = n.parse::<f32>()
            {
                add("border", n);
            }
        }
        if [
            "border", "border-t", "border-b", "border-l", "border-r", "border-x", "border-y",
        ]
        .contains(&utility)
        {
            add("border", 1.);
        }
    }
    out
}

/// Métodos de estilo com medida em px e a propriedade de cada um.
const MEASURE_METHODS: &[(&str, &str)] = &[
    ("p", "spacing"),
    ("px", "spacing"),
    ("py", "spacing"),
    ("pt", "spacing"),
    ("pb", "spacing"),
    ("pl", "spacing"),
    ("pr", "spacing"),
    ("m", "spacing"),
    ("mx", "spacing"),
    ("my", "spacing"),
    ("mt", "spacing"),
    ("mb", "spacing"),
    ("ml", "spacing"),
    ("mr", "spacing"),
    ("gap", "spacing"),
    ("gap_x", "spacing"),
    ("gap_y", "spacing"),
    ("top", "spacing"),
    ("left", "spacing"),
    ("right", "spacing"),
    ("bottom", "spacing"),
    ("inset", "spacing"),
    ("margin", "spacing"),
    ("margin_bottom", "spacing"),
    ("padding", "spacing"),
    ("padding_x", "spacing"),
    ("w", "size"),
    ("h", "size"),
    ("size", "size"),
    ("min_w", "size"),
    ("min_h", "size"),
    ("max_w", "size"),
    ("max_h", "size"),
    ("width", "size"),
    ("height", "size"),
    ("max_height", "size"),
    ("icon_sized", "size"),
    ("text_size", "text"),
    ("line_height", "leading"),
    ("radius", "radius"),
    ("rounded", "radius"),
];

/// `// gpui: <motivo>` (ou `; gpui:` depois da classe anotada) na linha ou
/// até 4 linhas acima.
fn declared(lines: &[&str], ix: usize) -> bool {
    (ix.saturating_sub(4)..=ix).any(|line| {
        lines[line]
            .find("//")
            .is_some_and(|start| lines[line][start..].contains("gpui:"))
    })
}

/// Os números literais dos argumentos de uma chamada (`px(24.)`, `18.`), até
/// o parêntese que a fecha.
fn literal_args(args: &str) -> Vec<f32> {
    let mut depth = 1;
    let mut end = args.len();
    for (ix, c) in args.char_indices() {
        match c {
            '(' => depth += 1,
            ')' => {
                depth -= 1;
                if depth == 0 {
                    end = ix;
                    break;
                }
            }
            _ => {}
        }
    }
    let inner = &args[..end];
    let mut out = Vec::new();
    for part in inner.split(|c: char| c == ',' || c == '(' || c == ')' || c.is_whitespace()) {
        let part = part.trim();
        if part.is_empty()
            || !part
                .chars()
                .next()
                .is_some_and(|c| c.is_ascii_digit() || c == '-')
        {
            continue;
        }
        let number: String = part
            .chars()
            .take_while(|c| c.is_ascii_digit() || *c == '.' || *c == '-')
            .collect();
        // Só números escritos como medida (`24.`, `0.5`): `1` inteiro é
        // índice ou contagem, não px.
        if number.contains('.')
            && let Ok(value) = number.parse::<f32>()
        {
            out.push(value);
        }
    }
    out
}

#[test]
fn extra_styles_are_declared() {
    let manifest = manifest();
    let mut problems = BTreeMap::<String, Vec<String>>::new();
    for (name, source) in sources() {
        let cited = citations(&source, &manifest);
        if cited.is_empty() {
            continue;
        }
        let classes: Vec<String> = cited
            .iter()
            .flat_map(|file| manifest.files[file].classes().cloned())
            .collect();
        let values = class_values(&classes);
        let has_font_class = classes.iter().any(|class| {
            class.contains("font-mono")
                || class.contains("font-sans")
                || class.contains("font-heading")
        });
        let lines: Vec<&str> = source.lines().collect();
        for (ix, line) in lines.iter().enumerate() {
            let code = line.split("//").next().unwrap_or("");
            if code.contains(".font_family(") && !has_font_class && !declared(&lines, ix) {
                problems
                    .entry(name.clone())
                    .or_default()
                    .push(format!("{}:font_family", ix + 1));
            }
            for (method, family) in MEASURE_METHODS {
                let pattern = format!(".{method}(");
                let mut rest = code;
                while let Some(start) = rest.find(&pattern) {
                    let args = &rest[start + pattern.len()..];
                    rest = args;
                    // `relative(0.83)` é fração da caixa, não px.
                    if args.split(')').next().unwrap_or("").contains("relative(") {
                        continue;
                    }
                    for value in literal_args(args) {
                        let allowed = values
                            .get(family)
                            .is_some_and(|set| set.contains(&number(value.abs())));
                        if allowed || declared(&lines, ix) {
                            continue;
                        }
                        problems
                            .entry(name.clone())
                            .or_default()
                            .push(format!("{}:{method}({value})", ix + 1));
                    }
                }
            }
        }
    }
    report(
        "estilo sem classe de origem (converta a classe ou declare `// gpui: <motivo>`)",
        problems,
        PENDING_EXTRA,
    );
}

/// Mesma dívida, para o estilo a mais.
const PENDING_EXTRA: &[(&str, usize)] = &[
    ("docs/src/pages/card.rs", 10),
    ("docs/src/pages/input_group.rs", 2),
    ("docs/src/pages/tabs.rs", 7),
    ("docs/src/pages/textarea.rs", 1),
    ("src/avatar.rs", 5),
    ("src/card.rs", 4),
    ("src/group.rs", 3),
    ("src/menu.rs", 4),
    ("src/popover.rs", 1),
    ("src/switch.rs", 3),
    ("src/tabs.rs", 2),
];
