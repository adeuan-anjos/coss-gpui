//! Trava de origem (decisão do usuário de 28/11/2026, depois de o Item
//! copiar à mão as classes do FramePanel antes de o Frame existir).
//!
//! Todo módulo de `src/` declara de onde vem, no comentário do topo:
//!
//! - **porte**: cita `apps/ui/registry/default/ui/<nome>.tsx` (ou `chat/`) de um
//!   componente que existe no coss ui;
//! - **extensão**: diz "**Não existe no coss ui**". Extensão só monta peças
//!   portadas: não pode desenhar superfície própria (sombra, reflexo, cor
//!   literal, borda/fundo de superfície). Precisa de uma? Porte antes o
//!   componente do coss que a tem e chame a função dele;
//! - **infraestrutura**: módulos compartilhados listados em `SHARED`.
//!
//! E a documentação não carrega conteúdo de outra biblioteca (nomes, e-mails,
//! dados de exemplo do shadcn).

use std::fs;
use std::path::Path;

/// Componentes de `apps/ui/registry/default/ui/` do coss ui.
const COSS_UI: &[&str] = &[
    "accordion",
    "alert-dialog",
    "alert",
    "autocomplete",
    "avatar",
    "badge",
    "breadcrumb",
    "button",
    "calendar",
    "card",
    "checkbox-group",
    "checkbox",
    "collapsible",
    "combobox",
    "command",
    "composer",
    "context-menu",
    "dialog",
    "drawer",
    "empty",
    "field",
    "fieldset",
    "form",
    "frame",
    "group",
    "input-group",
    "input",
    "kbd",
    "label",
    "menu",
    "meter",
    "number-field",
    "otp-field",
    "pagination",
    "popover",
    "preview-card",
    "progress",
    "radio-group",
    "scroll-area",
    "segmented-control",
    "select",
    "separator",
    "sheet",
    "sidebar",
    "skeleton",
    "slider",
    "spinner",
    "switch",
    "table",
    "tabs",
    "textarea",
    "toast",
    "toggle-group",
    "toggle",
    "toolbar",
    "tooltip",
];

/// Infraestrutura compartilhada (não é componente).
const SHARED: &[&str] = &[
    "base_popup",
    "engine",
    // A regra do espaço da barra de rolagem (portão).
    "bar_space",
    "scroll_start",
    // A roda animada do Chrome sobre o GPUI oficial.
    "smooth_wheel",
    // A regra do texto equilibrado nas linhas com foto (portão).
    "text_balance",
    "clock",
    "composite",
    // As regras de geometria das extensões, sobre as medidas das partes.
    "contracts",
    // O contexto de desenho das partes (o React.Context do Base UI).
    "context",
    "field",
    // O portão sem janela (os roteiros num `HeadlessAppContext`).
    "headless",
    "hover_group",
    // A cena desenhada em números (comparação numérica com o site do coss).
    "painted",
    "icon",
    "lib",
    "popup",
    // As medidas das partes para os portões de geometria e comportamento.
    "probe",
    // Os roteiros de interação dos portões (documentação e aplicativos).
    "script",
    // O `position: sticky` do CSS (`sticky top-4` da pílula de data do chat).
    "sticky",
    "style",
    "theme",
];

/// O que uma extensão não pode escrever: desenho de superfície.
const FORBIDDEN_IN_EXTENSION: &[&str] = &[
    ".shadow(",
    "shadow_xs(",
    "shadow_sm(",
    "shadow_md(",
    "shadow_lg(",
    "edge_highlight(",
    "reflection(",
    "BoxShadow",
    "rgb(",
    "hsla(",
    "theme.border",
    "theme.card",
    "theme.popover",
    "theme.muted)",
    "theme.muted,",
    "theme.input",
];

/// Conteúdo de outra biblioteca que não pode aparecer nos exemplos.
const FOREIGN_CONTENT: &[&str] = &["shadcn", "vercel", "evilrabbit", "maxleiter", "Evil Rabbit"];

fn module_doc(source: &str) -> String {
    source
        .lines()
        .take_while(|line| line.starts_with("//!"))
        .collect::<Vec<_>>()
        .join("\n")
}

#[test]
fn every_module_declares_its_origin() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut problems = Vec::new();
    for entry in fs::read_dir(root.join("src")).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_none_or(|ext| ext != "rs") {
            continue;
        }
        let name = path.file_stem().unwrap().to_string_lossy().to_string();
        let source = fs::read_to_string(&path).unwrap();
        let doc = module_doc(&source);
        if SHARED.contains(&name.as_str()) {
            continue;
        }
        if doc.contains("**Não existe no coss ui**") {
            for token in FORBIDDEN_IN_EXTENSION {
                if source.contains(token) {
                    problems.push(format!(
                        "src/{name}.rs é extensão e desenha superfície própria (`{token}`): \
                         porte o componente do coss que tem essa superfície e chame a função dele"
                    ));
                }
            }
            continue;
        }
        if doc.contains("apps/ui/registry/default/chat/") {
            continue;
        }
        let ported = COSS_UI
            .iter()
            .any(|ui| doc.contains(&format!("apps/ui/registry/default/ui/{ui}.tsx")));
        if !ported {
            problems.push(format!(
                "src/{name}.rs não declara origem: cite o `.tsx` do coss ui que porta \
                 ou marque \"**Não existe no coss ui**\""
            ));
        }
    }
    // A família do chat: um módulo por arquivo de `registry/default/chat/`,
    // cada um citando o seu `.tsx`. Uma peça que o coss só desenha no demo
    // do chat (a barra da mensagem fixada, o "Forwarded") é porte do arquivo
    // de `registry/default/chat-demo/` que a desenha: o módulo cita esse
    // arquivo, que precisa existir no manifesto do coss.
    let manifest = fs::read_to_string(root.join("tools/parity/coss-manifest.txt"))
        .expect("tools/parity/coss-manifest.txt: rode tools/parity/fetch-coss.ps1");
    let demo_files: Vec<&str> = manifest
        .lines()
        .filter_map(|line| line.strip_prefix("file "))
        .filter(|file| file.starts_with("apps/ui/registry/default/chat-demo/"))
        .collect();
    for entry in fs::read_dir(root.join("src/chat")).unwrap() {
        let path = entry.unwrap().path();
        let name = path.file_stem().unwrap().to_string_lossy().to_string();
        if name == "mod" {
            continue;
        }
        let doc = module_doc(&fs::read_to_string(&path).unwrap());
        let file = name.replace('_', "-");
        let demo_piece = doc.contains("chat-demo") && demo_files.iter().any(|f| doc.contains(f));
        if !doc.contains(&format!("apps/ui/registry/default/chat/{file}.tsx")) && !demo_piece {
            problems.push(format!(
                "src/chat/{name}.rs não cita `apps/ui/registry/default/chat/{file}.tsx` \
                 (nem o arquivo de `registry/default/chat-demo/` que porta)"
            ));
        }
    }
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}

/// A família `src/ai/` é toda extensão: vale para ela a mesma regra dos módulos
/// soltos (nenhuma superfície própria), e cada página diz que não é do coss.
#[test]
fn ai_family_is_built_from_ported_parts() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut problems = Vec::new();
    for (name, source) in sources() {
        // A `TreeGrid` é uma extensão em vários arquivos; só o primeiro se apresenta.
        let tree = name.starts_with("tree_grid/");
        if !name.starts_with("ai/") && !tree {
            continue;
        }
        if (!tree || name.ends_with("/mod"))
            && !module_doc(&source).contains("**Não existe no coss ui**")
        {
            problems.push(format!(
                "src/{name}.rs não diz \"**Não existe no coss ui**\""
            ));
        }
        for token in FORBIDDEN_IN_EXTENSION {
            if source.contains(token) {
                problems.push(format!(
                    "src/{name}.rs desenha superfície própria (`{token}`)"
                ));
            }
        }
    }
    for entry in fs::read_dir(root.join("docs/src/pages/ai")).unwrap() {
        let path = entry.unwrap().path();
        let source = fs::read_to_string(&path).unwrap();
        let pages = source.matches("Block::Title {").count();
        if source.matches("Not part of coss ui").count() < pages {
            problems.push(format!(
                "{}: cada página precisa dizer \"Not part of coss ui\"",
                path.display()
            ));
        }
    }
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}

#[test]
fn docs_have_no_foreign_content() {
    let mut problems = Vec::new();
    for path in doc_pages() {
        let source = fs::read_to_string(&path).unwrap();
        for token in FOREIGN_CONTENT {
            if source.contains(token) {
                problems.push(format!("{}: `{token}`", path.display()));
            }
        }
    }
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}

#[test]
fn extension_pages_say_so() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    for entry in fs::read_dir(root.join("src")).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_none_or(|ext| ext != "rs") {
            continue;
        }
        let source = fs::read_to_string(&path).unwrap();
        if !module_doc(&source).contains("**Não existe no coss ui**") {
            continue;
        }
        let name = path.file_stem().unwrap().to_string_lossy().to_string();
        let page =
            fs::read_to_string(root.join(format!("docs/src/pages/{name}.rs"))).unwrap_or_default();
        assert!(
            page.contains("Not part of coss ui"),
            "a página de src/{name}.rs precisa dizer \"Not part of coss ui\""
        );
    }
}

/// Os textos que aparecem ou que o leitor de tela ouve nas peças de agentes saem do
/// `AiText`, para o app os trocar: nenhuma frase fica escrita noutro módulo, e nenhum
/// campo dele fica sem uso.
#[test]
fn ai_words_come_from_ai_text() {
    /// Não são palavras de ninguém: fontes, e o nome que o JavaScript dá.
    const NOT_WORDS: [&str; 5] = [
        "Cascadia Mono",
        "Consolas",
        "SF Mono",
        "Menlo",
        "DejaVu Sans Mono",
    ];
    /// Quem mostra um texto; dele não sai nem uma palavra só, minúscula.
    const SHOWS: [&str; 6] = [
        ".label(\"",
        ".title(\"",
        ".description(\"",
        ".placeholder(\"",
        "aria_label(\"",
        "accessibility_label(\"",
    ];
    let phrase = |text: &str| {
        // O que entra no lugar das chaves não é texto daqui.
        let text: String = text
            .split('{')
            .map(|part| part.split_once('}').map_or(part, |(_, rest)| rest))
            .collect();
        let words = text.split(|c: char| !c.is_alphabetic());
        let capital = text.starts_with(|c: char| c.is_uppercase());
        let spoken = words.filter(|word| word.len() > 1).count();
        spoken > 1 && text.contains(' ') || spoken > 0 && capital
    };
    let mut problems = Vec::new();
    let mut used = String::new();
    let mut fields = Vec::new();
    for (name, source) in sources() {
        if !name.starts_with("ai/") {
            continue;
        }
        let code = source.split("\n#[cfg(test)]\nmod ").next().unwrap();
        if name == "ai/text" {
            let fields_of = code.split("pub struct AiText {").nth(1).unwrap();
            fields = fields_of
                .split("\n}")
                .next()
                .unwrap()
                .lines()
                .filter_map(|line| line.trim().strip_prefix("pub ")?.split(':').next())
                .map(String::from)
                .collect();
            continue;
        }
        used.push_str(code);
        for (ix, line) in code.lines().enumerate() {
            if line.trim_start().starts_with("//") || line.contains("panic") {
                continue;
            }
            // Os pedaços ímpares ficam entre aspas.
            let fixed = line
                .split('"')
                .skip(1)
                .step_by(2)
                .find(|text| phrase(text) && !NOT_WORDS.contains(text));
            if let Some(text) = fixed {
                problems.push(format!("src/{name}.rs:{}: \"{text}\"", ix + 1));
            } else if SHOWS.iter().any(|show| line.contains(show)) {
                problems.push(format!("src/{name}.rs:{}: {}", ix + 1, line.trim()));
            }
        }
    }
    assert!(!fields.is_empty(), "não achei os campos do AiText");
    for field in fields {
        if !used.contains(&format!(".{field}")) {
            problems.push(format!("AiText::{field} não aparece em peça nenhuma"));
        }
    }
    assert!(
        problems.is_empty(),
        "ponha o texto no `AiText` (src/ai/text.rs):\n{}",
        problems.join("\n")
    );
}

/// As páginas da documentação, também as da pasta `ai/`.
fn doc_pages() -> Vec<std::path::PathBuf> {
    let docs = Path::new(env!("CARGO_MANIFEST_DIR")).join("docs/src/pages");
    [docs.clone(), docs.join("ai")]
        .iter()
        .flat_map(|dir| fs::read_dir(dir).unwrap())
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "rs"))
        .collect()
}

/// Todos os módulos de `src/` e da família `src/chat/` (o nome dos do chat
/// leva o prefixo `chat/`).
fn sources() -> Vec<(String, String)> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut files = Vec::new();
    for (dir, prefix) in [
        ("src", ""),
        ("src/chat", "chat/"),
        ("src/ai", "ai/"),
        ("src/tree_grid", "tree_grid/"),
    ] {
        for entry in fs::read_dir(root.join(dir)).unwrap() {
            let path = entry.unwrap().path();
            if path.extension().is_none_or(|ext| ext != "rs") {
                continue;
            }
            let name = path.file_stem().unwrap().to_string_lossy().to_string();
            files.push((
                format!("{prefix}{name}"),
                // O fim de linha do Windows (`core.autocrlf`) não muda a conta.
                fs::read_to_string(&path).unwrap().replace("\r\n", "\n"),
            ));
        }
    }
    files
}

/// `with_alpha` já multiplica a opacidade da cor: `with_alpha(x, x.a * f)`
/// aplica a opacidade duas vezes (achado da auditoria de 28/11/2026 no
/// ToggleGroup, Toggle e Segmented Control).
#[test]
fn no_double_alpha() {
    let mut problems = Vec::new();
    for (name, source) in sources() {
        // A chamada pode quebrar em várias linhas: junta o arquivo numa só.
        let joined = source.split_whitespace().collect::<Vec<_>>().join(" ");
        for (line_ix, line) in [joined.as_str()].into_iter().enumerate() {
            let mut rest = line;
            while let Some(start) = rest.find("with_alpha(") {
                let args = &rest[start + "with_alpha(".len()..];
                if let Some(comma) = args.find(',') {
                    let first = args[..comma].trim();
                    let second = args[comma + 1..].trim_start();
                    if !first.is_empty() && second.starts_with(&format!("{first}.a")) {
                        let _ = line_ix;
                        problems.push(format!(
                            "src/{name}.rs: with_alpha({first}, {}",
                            &second[..second.len().min(40)]
                        ));
                    }
                }
                rest = &rest[start + 1..];
            }
        }
    }
    assert!(
        problems.is_empty(),
        "opacidade aplicada duas vezes:\n{}",
        problems.join("\n")
    );
}

/// O anel de foco do coss (`ring-2 ring-ring ring-offset-1`) só existe em
/// `style::focus_ring`/`focus_ring_at`. O contorno `outline-2 outline-ring`
/// do Segmented Control é outra peça (do próprio `.tsx`).
#[test]
fn focus_ring_lives_in_style() {
    const OWN_RING: &[&str] = &["style", "segmented_control"];
    let mut problems = Vec::new();
    for (name, source) in sources() {
        if OWN_RING.contains(&name.as_str()) {
            continue;
        }
        for (ix, block) in source.split("BoxShadow {").enumerate().skip(1) {
            let body = block.split('}').next().unwrap_or("");
            if body.contains("theme.ring") {
                problems.push(format!(
                    "src/{name}.rs (BoxShadow #{ix}) monta o anel de foco: use style::focus_ring"
                ));
            }
        }
    }
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}

/// Linha de 1 px com cor própria é a Separator. Exceções só onde o `.tsx`
/// original também desenha a linha sem `<Separator>`.
#[test]
fn lines_are_separators() {
    const OWN_LINE: &[(&str, &str)] = &[
        ("separator", "o próprio componente"),
        (
            "chat",
            "ChatUnreadDivider: <span className=\"h-px flex-1 bg-input\">",
        ),
    ];
    let mut problems = Vec::new();
    for (name, source) in sources() {
        if OWN_LINE.iter().any(|(own, _)| *own == name) {
            continue;
        }
        // A mesma cadeia de métodos costuma ocupar várias linhas: procura o
        // `.bg(` até 6 linhas antes ou depois da medida de 1 px.
        let lines: Vec<&str> = source.lines().collect();
        for (line_ix, line) in lines.iter().enumerate() {
            let one_px = [".h(px(1.", ".w(px(1."]
                .iter()
                .any(|pattern| line.contains(pattern));
            if !one_px {
                continue;
            }
            let from = line_ix.saturating_sub(6);
            let to = (line_ix + 7).min(lines.len());
            if lines[from..to].iter().any(|near| near.contains(".bg(")) {
                problems.push(format!("src/{name}.rs:{}: use Separator", line_ix + 1));
            }
        }
    }
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}

/// `.hover()` e `.group_hover()` só redesenham com id no elemento: sem ele, o
/// GPUI não guarda o estado de hover nem avisa a tela quando ele muda (achado
/// de 28/11/2026 no Label e no separador do ToggleGroup).
#[test]
fn hover_needs_id() {
    let mut problems = Vec::new();
    for (name, source) in sources() {
        let lines: Vec<&str> = source.lines().collect();
        for (ix, line) in lines.iter().enumerate() {
            let is_hover = line.contains(".group_hover(")
                || (line.contains(".hover(") && !line.contains("fn hover"));
            if !is_hover {
                continue;
            }
            // Volta até o começo da cadeia (`div()`) e procura um `.id(`.
            let mut start = None;
            for back in (ix.saturating_sub(20)..=ix).rev() {
                if lines[back].contains("div()") {
                    start = Some(back);
                    break;
                }
            }
            if let Some(start) = start
                && !lines[start..=ix].iter().any(|line| line.contains(".id("))
            {
                problems.push(format!("src/{name}.rs:{}: hover sem id", ix + 1));
            }
        }
    }
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}

/// Ícone dentro de `Button` entra por `Button::icon`/`icon_sized`: só assim
/// ganha os 80% de opacidade e o tamanho do botão
/// (`[&_svg:not([class*='opacity-'])]:opacity-80`). Um `Icon` solto como filho
/// do botão saía claro demais (achado da comparação de pixels de 29/11/2026
/// no seletor de reação e no botão de enviar do chat).
#[test]
fn icons_in_buttons_use_button_icon() {
    let mut problems = Vec::new();
    for (name, source) in sources() {
        let lines: Vec<&str> = source.lines().collect();
        for (ix, line) in lines.iter().enumerate() {
            // `.child(Icon::new(` na mesma linha ou com o ícone na linha de baixo.
            let previous = ix.checked_sub(1).map_or("", |p| lines[p]);
            let as_child = line.contains(".child(") || previous.trim_end().ends_with(".child(");
            if !(as_child && line.contains("Icon::new(")) {
                continue;
            }
            // Volta pela cadeia até o começo: `Button::new(` sem `;`, `div()`
            // ou outro elemento no meio.
            for back in (ix.saturating_sub(12)..ix).rev() {
                let previous = lines[back];
                if previous.trim_end().ends_with(';')
                    || previous.contains("div()")
                    || previous.contains("Icon::new(")
                {
                    break;
                }
                if previous.contains("Button::new(") {
                    problems.push(format!(
                        "{name}.rs:{}: ícone solto num Button; use Button::icon/icon_sized",
                        ix + 1
                    ));
                    break;
                }
            }
        }
    }
    for path in doc_pages() {
        let source = fs::read_to_string(&path).unwrap();
        let lines: Vec<&str> = source.lines().collect();
        for (ix, line) in lines.iter().enumerate() {
            // `.child(Icon::new(` na mesma linha ou com o ícone na linha de baixo.
            let previous = ix.checked_sub(1).map_or("", |p| lines[p]);
            let as_child = line.contains(".child(") || previous.trim_end().ends_with(".child(");
            if !(as_child && line.contains("Icon::new(")) {
                continue;
            }
            for back in (ix.saturating_sub(12)..ix).rev() {
                let previous = lines[back];
                if previous.trim_end().ends_with(';')
                    || previous.contains("div()")
                    || previous.contains("Icon::new(")
                {
                    break;
                }
                if previous.contains("Button::new(") {
                    problems.push(format!(
                        "{}:{}: ícone solto num Button; use Button::icon/icon_sized",
                        path.display(),
                        ix + 1
                    ));
                    break;
                }
            }
        }
    }
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}
