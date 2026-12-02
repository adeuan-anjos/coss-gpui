//! Os roteiros do portão da documentação, num lugar só: o portão sem janela
//! (`headless_gate`, todos) e o de janela (`tools/gate/gate.ps1`,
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
    /// O Menu, Popover ou Tooltip aberto de início (`COSS_DOCS_OPEN`); só o
    /// portão sem janela o usa (os roteiros com ele não medem pixels).
    #[cfg_attr(not(test), allow(dead_code))]
    pub open: Option<&'static str>,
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
        open: None,
        script,
    }
}

/// Todos os roteiros, na ordem do portão.
pub fn scenarios() -> Vec<DocsScenario> {
    let media = Some("Chat Media");
    let mut list = vec![
        scenario("expandable-search", "Expandable Search", "dark", None, None, "expect demo-search-toggle == 0; click-part demo-search-toggle; wait 300; expect demo-search-toggle == 1; type test; key escape; wait 300; expect demo-search-toggle == 0; contracts".into()),
        scenario("window-controls", "Window Controls", "dark", None, None, "expect window-minimize present; expect window-maximize present; expect window-close present; contracts".into()),
        scenario("conversation-row", "Conversation Row", "dark", None, None, "expect row-count == 3; contracts".into()),
        scenario("chat-composer", "Chat Composer", "dark", None, None, "expect composer-submitted == 0; click-part demo-chat-bar 0.25 0.3; type Hello; key enter; wait 300; expect composer-submitted == 1; contracts".into()),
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
        // Menu (Base UI, `MenuTrigger` e `onMouseUp` do item): apertar no
        // gatilho e soltar logo sobre um item não o ativa (menos de 200 ms);
        // apertar, arrastar até o item e soltar depois disso o ativa (o
        // último, apagar para mim, tira a mensagem); soltar fora do gatilho
        // e do menu fecha o menu sem ativar nada.
        scenario(
            "menu-drag",
            "Chat History",
            "dark",
            None,
            Some("Chat History"),
            "wheel 700 200 -300; wait 300; park; wait 300; hover-part kind:message:last 0.5 0.5; wait 400; mark history; down-part same:more; up-part kind:menu-item:last; wait 300; expect-any menu-item present; expect-sum history +0; key escape; wait 300; expect-any menu-item absent; park; wait 300; hover-part kind:message:last 0.5 0.5; wait 400; down-part same:more; wait 300; expect-any menu-item present; up-part kind:menu-item:last; wait 800; expect-any menu-item absent; expect-sum history -1; park; wait 300; hover-part kind:message:last 0.5 0.5; wait 400; mark history; down-part same:more; wait 300; expect-any menu-item present; up 5 5; wait 300; expect-any menu-item absent; expect-sum history +0".into(),
        ),
    ];
    // GroupText com `render={<Label/>}`: o rótulo inteiro é o `<label>`, e
    // clicar no padding dele (3 px da borda esquerda) foca o campo.
    list.push(scenario(
        "group-label-padding-focus",
        "Group",
        "dark",
        Some("group-start-text"),
        None,
        "reset group-start-text; wait 300; origin group-start-text; click 3 18; wait 200; expect-focus Input".into(),
    ));
    // Popover aberto de início (`defaultOpen`): o `initialFocus` do Base UI
    // leva o foco ao primeiro focável do popup (o campo), como ao abrir pelo
    // clique.
    list.push(DocsScenario {
        open: Some("popover-hero-popover"),
        ..scenario(
            "popover-default-open-focus",
            "Popover",
            "dark",
            None,
            None,
            "wait 300; expect-focus Input".into(),
        )
    });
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
            open: None,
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
    if let Some(open) = scenario.open {
        vars.push(("COSS_DOCS_OPEN".into(), open.into()));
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
