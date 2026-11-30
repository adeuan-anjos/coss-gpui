//! Os roteiros do portão da documentação, num lugar só: o portão sem janela
//! (`headless_gate`, todos) e o de janela (`tools/parity/extension-gate.ps1`,
//! só os que medem pixels) leem daqui. `COSS_DOCS_LIST_SCENARIOS=1` imprime a
//! lista para o portão.

use coss_gpui::script::{CONVERSATION_SUITE, is_timed, needs_window};

/// Um roteiro do portão: a página aberta e os passos.
pub struct DocsScenario {
    pub name: String,
    pub page: &'static str,
    pub theme: &'static str,
    pub anchor: Option<&'static str>,
    /// A página cuja cobertura de gestos ele conta.
    pub coverage: Option<&'static str>,
    /// O roteiro da suíte que ele roda (`history-NOME`).
    pub suite: Option<&'static str>,
    pub script: String,
}

const VOICE: &str = "mock-voice-9000002";
const DOC: &str = "mock-doc-9000004";

fn scenario(
    name: &str,
    page: &'static str,
    theme: &'static str,
    anchor: Option<&'static str>,
    coverage: Option<&'static str>,
    script: String,
) -> DocsScenario {
    DocsScenario {
        name: name.into(),
        page,
        theme,
        anchor,
        coverage,
        suite: None,
        script,
    }
}

/// Todos os roteiros, na ordem do portão.
pub fn scenarios() -> Vec<DocsScenario> {
    let media = Some("Chat Media");
    let mut list = vec![
        // Geometria de tudo o que as páginas desenham, nos dois temas e na
        // coluna estreita dos blocos da página Chat (com a conversa longa).
        scenario(
            "chat-media-dark",
            "Chat Media",
            "dark",
            None,
            media,
            "contracts".into(),
        ),
        scenario(
            "chat-media-light",
            "Chat Media",
            "light",
            None,
            media,
            "contracts".into(),
        ),
        scenario(
            "chat-tiles",
            "Chat",
            "dark",
            Some("Voice and files"),
            None,
            "contracts".into(),
        ),
        scenario(
            "chat-history",
            "Chat History",
            "dark",
            None,
            Some("Chat History"),
            "contracts".into(),
        ),
        // Áudio: tocar, a onda se preencher, arrastar, velocidade 1 → 1,5 →
        // 2 → 1, pausar.
        scenario(
            "voice",
            "Chat Media",
            "dark",
            Some("Voice message"),
            media,
            format!(
                "expect {VOICE}/lead == 0; expect {VOICE}/waveform == 0; click-part {VOICE}/lead; wait 1200; expect {VOICE}/lead == 1; expect {VOICE}/waveform > 0; drag-part {VOICE}/waveform 0.1 0.7; expect {VOICE}/waveform ~ 0.7; click-part {VOICE}/trail; expect {VOICE}/trail == 1.5; click-part {VOICE}/trail; expect {VOICE}/trail == 2; click-part {VOICE}/trail; expect {VOICE}/trail == 1; click-part {VOICE}/lead; expect {VOICE}/lead == 0; contracts"
            ),
        ),
        // Áudio pelo teclado, com a página rolável em volta: a onda fica com
        // as teclas.
        scenario(
            "voice-keys",
            "Chat Media",
            "dark",
            Some("Voice message"),
            media,
            format!(
                "click-part {VOICE}/waveform 0.5 0.5; key home; expect {VOICE}/waveform == 0; key right; expect {VOICE}/waveform > 0; key end; expect {VOICE}/waveform == 1; key home; expect {VOICE}/waveform == 0"
            ),
        ),
        // Documento: o botão baixa (não abre); baixando, o mesmo botão gira e a
        // barra aparece; baixado, o botão some e a linha abre.
        scenario(
            "document",
            "Chat Media",
            "dark",
            Some("Document"),
            media,
            format!(
                "expect {DOC}/action == 0; click-part {DOC}/action; wait 300; expect {DOC}/action == 1; expect {DOC}/progress present; contracts; wait 2800; expect {DOC}/action absent; expect {DOC}/progress absent; expect {DOC}/trail == 2; contracts; click-part {DOC}/row"
            ),
        ),
        // Foto e vídeo não baixados, a foto, o vídeo e o mapa: cada gesto avisa
        // o app.
        scenario(
            "media-photo",
            "Chat Media",
            "dark",
            Some("Photo"),
            media,
            "click-part kind:download:last; click-part kind:media:0".into(),
        ),
        scenario(
            "media-video",
            "Chat Media",
            "dark",
            Some("Video"),
            media,
            "click-part kind:download:last; click-part kind:media:0".into(),
        ),
        scenario(
            "media-more",
            "Chat Media",
            "dark",
            Some("Location"),
            media,
            "click-part kind:media:last".into(),
        ),
        // Responder na página da extensão (a mesma conversa da Chat History).
        scenario(
            "chat-reply",
            "Chat Reply",
            "dark",
            None,
            None,
            "suite reply".into(),
        ),
    ];
    // A suíte de referência da conversa, com a página rolada para a conversa
    // caber inteira na janela.
    for (name, _) in CONVERSATION_SUITE {
        list.push(DocsScenario {
            name: format!("history-{name}"),
            page: "Chat History",
            theme: "dark",
            anchor: None,
            coverage: Some("Chat History"),
            suite: Some(name),
            script: format!("wheel 700 200 -300; wait 300; suite {name}"),
        });
    }
    list
}

/// As variáveis da página de um roteiro ([`coss_gpui::script::var`]).
#[cfg(test)]
pub fn vars(scenario: &DocsScenario) -> Vec<(String, String)> {
    let mut vars = vec![
        ("COSS_DOCS_PAGE".to_string(), scenario.page.to_string()),
        ("COSS_DOCS_THEME".to_string(), scenario.theme.to_string()),
    ];
    if let Some(anchor) = scenario.anchor {
        vars.push(("COSS_DOCS_ANCHOR".into(), anchor.into()));
    }
    vars
}

/// A lista para o portão: uma linha por roteiro, separada por tabulação:
/// nome, página, tema, âncora, cobertura, suíte, `timed|free`,
/// `window|logic`, passos.
pub fn listing() -> String {
    let mut out = String::new();
    for s in scenarios() {
        out.push_str(&format!(
            "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\n",
            s.name,
            s.page,
            s.theme,
            s.anchor.unwrap_or(""),
            s.coverage.unwrap_or(""),
            s.suite.unwrap_or(""),
            if is_timed(&s.script) { "timed" } else { "free" },
            if needs_window(&s.script) {
                "window"
            } else {
                "logic"
            },
            s.script
        ));
    }
    out
}
