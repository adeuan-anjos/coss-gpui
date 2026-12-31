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
        // Autocomplete (Base UI): digitar abre e filtra; as setas andam e, sem autoHighlight, voltam ao campo depois do último; Enter sem destaque fecha.
        scenario("autocomplete-type", "Autocomplete", "dark", None, None, "expect autocomplete-hero/input == 0; click-part autocomplete-hero/input; type ap; wait 100; expect autocomplete-hero/input == 1; expect-count autocomplete-item ==3; expect autocomplete-hero/highlight == -1; key down; expect autocomplete-hero/highlight == 0; key down; key down; expect autocomplete-hero/highlight == 2; key down; expect autocomplete-hero/highlight == -1; key up; expect autocomplete-hero/highlight == 2; key enter; wait 100; expect autocomplete-hero/input == 0; expect autocomplete-hero/value == 9; contracts".into()),
        // Enter sem destaque só fecha; Esc com o popup aberto fecha, fechado esvazia o campo; apagar tudo fecha.
        scenario("autocomplete-escape", "Autocomplete", "light", None, None, "click-part autocomplete-hero/input; type gr; wait 100; expect autocomplete-hero/input == 1; key escape; wait 100; expect autocomplete-hero/input == 0; expect autocomplete-hero/value == 2; key escape; wait 100; expect autocomplete-hero/value == 0; type k; expect autocomplete-hero/input == 1; key backspace; wait 100; expect autocomplete-hero/input == 0; key down; expect autocomplete-hero/input == 1; expect-count autocomplete-item ==10; key enter; expect autocomplete-hero/input == 0".into()),
        // Clique num item: o campo recebe o rótulo e o popup fecha; o ponteiro destaca e sair da lista tira o destaque.
        scenario("autocomplete-click", "Autocomplete", "dark", None, None, "click-part autocomplete-hero/input; type an; wait 100; expect-count autocomplete-item ==3; hover-part autocomplete-hero/autocomplete-item-1; expect autocomplete-hero/highlight == 1; click-part autocomplete-hero/autocomplete-item-2; wait 100; expect autocomplete-hero/input == 0; expect autocomplete-hero/value == 5".into()),
        // Gatilho abre e fecha com a lista inteira; o X aparece com texto, some o gatilho e esvazia o campo.
        scenario("autocomplete-trigger-clear", "Autocomplete", "dark", Some("With Trigger and Clear Buttons"), None, "expect autocomplete-with-trigger-and-clear-buttons/trigger present; expect autocomplete-with-trigger-and-clear-buttons/clear absent; click-part autocomplete-with-trigger-and-clear-buttons/trigger; wait 100; expect autocomplete-with-trigger-and-clear-buttons/input == 1; expect-count autocomplete-item ==10; click-part autocomplete-with-trigger-and-clear-buttons/trigger; wait 100; expect autocomplete-with-trigger-and-clear-buttons/input == 0; expect autocomplete-with-trigger-and-clear-buttons/focus == 1; type ki; wait 100; expect autocomplete-with-trigger-and-clear-buttons/trigger absent; expect autocomplete-with-trigger-and-clear-buttons/clear present; click-part autocomplete-with-trigger-and-clear-buttons/clear; wait 100; expect autocomplete-with-trigger-and-clear-buttons/value == 0; expect autocomplete-with-trigger-and-clear-buttons/clear absent; contracts".into()),
        // mode="both": as setas põem o item destacado no campo e, sem destaque, volta o que foi digitado; autoHighlight destaca o primeiro ao digitar.
        scenario("autocomplete-inline-highlight", "Autocomplete", "light", Some("Inline Autocomplete"), None, "click-part autocomplete-inline-autocomplete/input; type pe; wait 100; expect-count autocomplete-item ==3; key down; expect autocomplete-inline-autocomplete/value == 5; key down; expect autocomplete-inline-autocomplete/value == 5; key down; expect autocomplete-inline-autocomplete/value == 4; key down; expect autocomplete-inline-autocomplete/highlight == -1; expect autocomplete-inline-autocomplete/value == 2; expect-count autocomplete-item ==3".into()),
        // Limite de 7 itens com o aviso de quantos sobram; grupos com rótulos e separadores filtrados juntos.
        scenario("autocomplete-limit-groups", "Autocomplete", "dark", Some("With Groups"), None, "click-part autocomplete-with-groups/input; type ur; wait 100; expect-count autocomplete-item ==4; contracts".into()),
        // autoHighlight: o primeiro resultado destacado ao digitar; Enter o escolhe.
        scenario("autocomplete-auto-highlight", "Autocomplete", "dark", Some("Auto Highlight"), None, "click-part autocomplete-auto-highlight/input; type an; wait 100; expect autocomplete-auto-highlight/highlight == 0; key enter; wait 100; expect autocomplete-auto-highlight/value == 6; expect autocomplete-auto-highlight/input == 0".into()),
        // limit: no máximo 7 itens, com o aviso de quantos sobram.
        scenario("autocomplete-limit", "Autocomplete", "light", Some("With Limit Results"), None, "click-part autocomplete-with-limit-results/input; type a; wait 100; expect-count autocomplete-item ==7; expect-any autocomplete-status present; key backspace; type sc; wait 100; expect-count autocomplete-item ==3; expect-any autocomplete-status absent".into()),
        // Busca assíncrona: espera, "Searching...", resultados; desabilitado não abre.
        scenario("autocomplete-async", "Autocomplete", "dark", Some("Async Search"), None, "click-part autocomplete-async-search/input; type god; wait 100; expect-count autocomplete-item ==0; wait 900; expect-count autocomplete-item ==2; key down; key enter; wait 100; expect autocomplete-async-search/value == 13".into()),
        // Combobox (Base UI): clicar no campo abre a lista inteira; digitar filtra e tira o destaque; Enter escolhe, fecha e põe o rótulo no campo; reaberta, a lista vem inteira com o escolhido destacado e marcado.
        scenario("combobox-type", "Combobox", "dark", None, None, "expect combobox-hero/input == 0; click-part combobox-hero/input 0.3 0.5; wait 100; expect combobox-hero/input == 1; expect combobox-hero/focus == 1; expect-count combobox-item ==10; expect combobox-hero/highlight == -1; type gr; wait 100; expect-count combobox-item ==1; key down; expect combobox-hero/highlight == 0; key enter; wait 100; expect combobox-hero/input == 0; expect combobox-hero/value == 5; expect combobox-hero/selected == 1; key down; wait 100; expect combobox-hero/input == 1; expect-count combobox-item ==10; expect combobox-hero/highlight == 3; expect combobox-hero/combobox-item-3 == 1; key down; expect combobox-hero/highlight == 4; key enter; wait 100; expect combobox-hero/value == 10; contracts".into()),
        // ↑ num campo vazio abre no último; as setas passam do fim ao campo; Esc fecha e devolve o texto da escolha; fechado, Esc esvazia; apagar o texto tira a escolha.
        scenario("combobox-escape", "Combobox", "light", None, None, "click-part combobox-hero/input 0.3 0.5; wait 100; key escape; wait 100; expect combobox-hero/input == 0; key up; wait 100; expect combobox-hero/highlight == 9; key down; expect combobox-hero/highlight == -1; key down; expect combobox-hero/highlight == 0; key enter; wait 100; expect combobox-hero/value == 5; type x; wait 100; expect combobox-hero/value == 6; expect-count combobox-item ==0; key escape; wait 100; expect combobox-hero/value == 5; expect combobox-hero/selected == 1; key escape; wait 100; expect combobox-hero/value == 0; expect combobox-hero/selected == 0; type kiwi; key down; key enter; wait 100; expect combobox-hero/selected == 1; key ctrl-a; key backspace; wait 100; expect combobox-hero/value == 0; expect combobox-hero/selected == 0".into()),
        // O ponteiro destaca; clicar escolhe; o gatilho abre e fecha com o foco no campo; clicar fora fecha e desfaz o que foi digitado.
        scenario("combobox-click", "Combobox", "dark", None, None, "click-part combobox-hero/trigger; wait 100; expect combobox-hero/input == 1; expect combobox-hero/focus == 1; click-part combobox-hero/trigger; wait 100; expect combobox-hero/input == 0; expect combobox-hero/focus == 1; click-part combobox-hero/trigger; wait 100; hover-part combobox-hero/combobox-item-2; expect combobox-hero/highlight == 2; click-part combobox-hero/combobox-item-2; wait 100; expect combobox-hero/input == 0; expect combobox-hero/value == 6; type zz; wait 100; expect combobox-hero/input == 1; origin combobox-hero; click 128 -60; origin; wait 100; expect combobox-hero/input == 0; expect combobox-hero/value == 6; expect combobox-hero/focus == 0".into()),
        // O X só aparece com uma escolha, no lugar do gatilho, e tira a escolha.
        scenario("combobox-clear", "Combobox", "dark", Some("With Clear Button"), None, "expect combobox-with-clear-button/trigger present; expect combobox-with-clear-button/clear absent; click-part combobox-with-clear-button/input 0.3 0.5; type man; wait 100; expect combobox-with-clear-button/clear absent; key down; key enter; wait 100; expect combobox-with-clear-button/clear present; expect combobox-with-clear-button/trigger absent; click-part combobox-with-clear-button/clear; wait 100; expect combobox-with-clear-button/value == 0; expect combobox-with-clear-button/selected == 0; expect combobox-with-clear-button/input == 0; expect combobox-with-clear-button/focus == 1; expect combobox-with-clear-button/trigger present; contracts".into()),
        // autoHighlight: o primeiro resultado destacado ao digitar; apagar o texto deixa o destaque onde estava, como no site.
        scenario("combobox-auto-highlight", "Combobox", "light", Some("Auto Highlight"), None, "click-part combobox-auto-highlight/input 0.3 0.5; type a; wait 100; expect combobox-auto-highlight/highlight == 0; key down; expect combobox-auto-highlight/highlight == 1; key backspace; wait 100; expect combobox-auto-highlight/highlight == 1; expect-count combobox-item ==10; key enter; wait 100; expect combobox-auto-highlight/value == 6".into()),
        // Grupos com título: a busca filtra todos juntos, e a seta que passa do fim da lista rola até o item.
        scenario("combobox-groups", "Combobox", "dark", Some("With Groups"), None, "click-part combobox-with-groups/input 0.3 0.5; wait 100; key up; expect combobox-with-groups/highlight == 41; key escape; wait 100; type ur; wait 100; expect-count combobox-item ==4; contracts; key down; key enter; wait 100; expect combobox-with-groups/value == 6".into()),
        // Etiquetas: abrir destaca o primeiro escolhido; Enter tira e deixa aberto; com busca, Enter põe, limpa e fecha; Backspace tira a última; o × tira uma sem abrir.
        scenario("combobox-multiple", "Combobox", "dark", Some("With Multiple Selection"), None, "expect combobox-with-multiple-selection/selected == 2; click-part combobox-with-multiple-selection/chip-remove-0; wait 100; expect combobox-with-multiple-selection/selected == 1; expect combobox-with-multiple-selection/input == 0; expect combobox-with-multiple-selection/focus == 1; key down; wait 100; expect combobox-with-multiple-selection/highlight == 4; key enter; wait 100; expect combobox-with-multiple-selection/selected == 0; expect combobox-with-multiple-selection/input == 1; key enter; wait 100; expect combobox-with-multiple-selection/selected == 1; type gr; wait 100; expect-count combobox-item ==1; key down; key enter; wait 100; expect combobox-with-multiple-selection/selected == 2; expect combobox-with-multiple-selection/value == 0; expect combobox-with-multiple-selection/input == 0; key backspace; wait 100; expect combobox-with-multiple-selection/selected == 1; contracts".into()),
        // Teclado nas etiquetas: ← leva à última e fecha a lista; Delete tira a do foco; → depois da última volta ao campo; um texto volta ao campo e entra nele.
        scenario("combobox-chip-keys", "Combobox", "light", Some("With Multiple Selection"), None, "key tab; click-part combobox-with-multiple-selection/input 0.95 0.5; wait 100; expect combobox-with-multiple-selection/input == 1; key left; wait 100; expect combobox-with-multiple-selection/focus == 0; expect combobox-with-multiple-selection/input == 0; key left; key delete; wait 100; expect combobox-with-multiple-selection/selected == 1; expect combobox-with-multiple-selection/focus == 0; key right; wait 100; expect combobox-with-multiple-selection/focus == 1; key left; wait 100; expect combobox-with-multiple-selection/focus == 0; type k; wait 100; expect combobox-with-multiple-selection/focus == 1; expect combobox-with-multiple-selection/value == 1; expect combobox-with-multiple-selection/input == 1; key escape; wait 100; expect combobox-with-multiple-selection/value == 0; expect combobox-with-multiple-selection/selected == 1".into()),
        // Busca dentro do popup: o foco entra nela ao abrir, com o escolhido destacado; escolher fecha, limpa a busca e devolve o foco ao botão; digitar no botão fechado escolhe pelo começo do nome.
        scenario("combobox-inside", "Combobox", "dark", Some("With Input Inside Popup"), None, "expect combobox-with-input-inside-popup/focus == 0; click-part combobox-with-input-inside-popup/input; wait 100; expect combobox-with-input-inside-popup/input == 1; expect combobox-with-input-inside-popup/focus == 1; expect combobox-with-input-inside-popup/highlight == 0; type braz; wait 100; expect-count combobox-item ==1; expect combobox-with-input-inside-popup/highlight == -1; key down; key enter; wait 100; expect combobox-with-input-inside-popup/input == 0; expect combobox-with-input-inside-popup/value == 0; expect combobox-with-input-inside-popup/focus == 0; key down; wait 100; expect combobox-with-input-inside-popup/input == 1; expect combobox-with-input-inside-popup/focus == 1; expect combobox-with-input-inside-popup/highlight == 23; expect combobox-with-input-inside-popup/combobox-item-23 == 1; key escape; wait 100; expect combobox-with-input-inside-popup/input == 0; type can; wait 100; expect combobox-with-input-inside-popup/input == 0; key enter; wait 100; expect combobox-with-input-inside-popup/input == 1; expect combobox-with-input-inside-popup/highlight == 30; click-part combobox-with-input-inside-popup/input; wait 100; expect combobox-with-input-inside-popup/input == 0; contracts".into()),
        // Apertar o botão, arrastar até um item e soltar escolhe; soltar longe desiste; o Tab fecha.
        scenario("combobox-drag", "Combobox", "light", Some("With Select-like Button"), None, "down-part combobox-with-select-like-button/input; wait 100; expect combobox-with-select-like-button/input == 1; up-part combobox-with-select-like-button/combobox-item-3; wait 100; expect combobox-with-select-like-button/input == 0; expect combobox-with-select-like-button/selected == 1; down-part combobox-with-select-like-button/input; wait 100; expect combobox-with-select-like-button/input == 1; origin combobox-with-select-like-button; up 128 -80; origin; wait 100; expect combobox-with-select-like-button/input == 0; expect combobox-with-select-like-button/selected == 1; click-part combobox-with-select-like-button/input; wait 100; expect combobox-with-select-like-button/input == 1; key tab; wait 100; expect combobox-with-select-like-button/input == 0; expect combobox-with-select-like-button/focus == 0".into()),
        // Formulário: enviar vazio mostra o erro e leva o foco ao campo; escolher tira o erro.
        scenario("combobox-form", "Combobox", "dark", Some("Form Integration"), None, "origin combobox-form-integration; click 128 72; origin; wait 100; expect combobox-form-integration/invalid == 1; expect combobox-form-integration/focus == 1; expect combobox-form-integration/input == 0; key enter; wait 100; expect combobox-form-integration/invalid == 1; key down; key enter; wait 100; expect combobox-form-integration/selected == 1; expect combobox-form-integration/invalid == 0; contracts".into()),
        // Extensão: o rodapé fica à vista com a lista rolada; Cancel desfaz e Apply mantém; o Tab da busca vai aos botões; Esc num botão fecha.
        scenario("combobox-footer", "Combobox", "light", Some("With Counts and Footer"), None, "click-part combobox-counts-footer/input; wait 100; expect combobox-counts-footer/focus == 1; expect combobox-counts-footer/highlight == 0; click-part combobox-counts-footer/combobox-item-4; wait 100; expect combobox-counts-footer/selected == 2; expect combobox-counts-footer/input == 1; expect combobox-counts-footer/focus == 1; key tab; wait 100; expect combobox-counts-footer/input == 1; expect combobox-counts-footer/focus == 0; key enter; wait 200; expect combobox-counts-footer/input == 0; expect combobox-counts-footer/selected == 1; key enter; wait 100; expect combobox-counts-footer/input == 1; type pap; wait 100; key down; key enter; wait 100; expect combobox-counts-footer/selected == 2; expect combobox-counts-footer/value == 0; expect combobox-counts-footer/highlight == 5; key tab; key tab; key enter; wait 200; expect combobox-counts-footer/input == 0; expect combobox-counts-footer/selected == 2; key down; wait 100; key tab; key escape; wait 100; expect combobox-counts-footer/input == 0; expect combobox-counts-footer/selected == 2; contracts".into()),
        // O destaque das linhas não entra no espaço da barra de rolagem.
        scenario("bar-combobox", "Combobox", "dark", Some("With Input Inside Popup"), None, "click-part combobox-with-input-inside-popup/input; wait 100; bar-sweep".into()),
        // Command: o botão abre a paleta no campo, com o primeiro item destacado; filtra; Enter escolhe e fecha.
        scenario("command-open-filter", "Command", "dark", None, None, "expect-any modal-popup absent; origin command-hero; click 119 16; origin; wait 300; expect-any modal-popup present; expect command-hero/focus == 1; expect command-hero/highlight == 0; type sl; wait 100; expect-count autocomplete-item ==1; expect command-hero/highlight == 0; contracts; key enter; wait 300; expect-any modal-popup absent".into()),
        // Ctrl+J abre e fecha; setas e ponteiro movem o destaque; sem resultado, o vazio; Esc limpa a busca e fecha; clique num item fecha.
        scenario("command-keyboard", "Command", "light", None, None, "key ctrl-j; wait 300; expect-any modal-popup present; key down; expect command-hero/highlight == 1; key down; expect command-hero/highlight == 2; key up; expect command-hero/highlight == 1; hover-part command-hero/autocomplete-item-4; expect command-hero/highlight == 4; type zzz; wait 100; expect-count autocomplete-item ==0; key escape; wait 300; expect-any modal-popup absent; key ctrl-j; wait 300; expect-any modal-popup present; expect command-hero/value == 0; click-part command-hero/autocomplete-item-1; wait 300; expect-any modal-popup absent; key ctrl-j; wait 300; expect-any modal-popup present; key ctrl-j; wait 300; expect-any modal-popup absent".into()),
        // Passos na mesma janela: escolher vai ao passo seguinte com o foco no campo e o rodapé no lugar; os dois "voltar" funcionam.
        scenario("command-steps", "Command", "dark", Some("Steps in the Same Window"), None, "origin command-steps; click 60 16; origin; wait 300; expect-any modal-popup present; expect command-steps/focus == 1; key up; wait 100; expect command-steps/highlight == 999; key down; expect command-steps/highlight == 0; key enter; wait 100; expect-count autocomplete-item ==0; expect command-steps/focus == 1; contracts; key tab; expect command-steps/focus == 0; key enter; wait 100; expect command-steps/focus == 1; expect command-steps/highlight == 0; key escape; wait 300; expect-any modal-popup absent".into()),
        // Seletor de modelos: abre no modelo em uso, busca em todos, escolhe pelo teclado e fecha quando não há mais o que decidir.
        scenario("model-selector", "Model Selector", "dark", Some("With Providers"), None, "origin model-selector-providers; click 60 14; origin; wait 300; expect-count autocomplete-item ==3; type basalt 240; wait 100; expect-count autocomplete-item ==1; contracts; key enter; wait 100; key escape; wait 300; expect-count autocomplete-item ==0".into()),
        scenario("expandable-search", "Expandable Search", "dark", None, None, "expect demo-search-toggle == 0; click-part demo-search-toggle; wait 300; expect demo-search-toggle == 1; type test; key escape; wait 300; expect demo-search-toggle == 0; contracts".into()),
        // Busca: texto em todos os canais, seleção pelo teclado (pula os
        // títulos de seção), clique num resultado de mensagem antiga abrindo o
        // canal já nela, centrada e destacada; sem resultado; Esc fecha.
        scenario("search-results", "Search Results", "dark", None, None, "click-part team-search-toggle; wait 300; type lunch; wait 300; until search-header; wait 600; expect team-results == 0; expect-any search-header present; expect kind:search-result:0 == 0; key down; expect kind:search-result:0 == 1; key down; key down; expect kind:search-result:2 == 1; key up; expect kind:search-result:1 == 1; click-part kind:search-result:3; wait 300; expect kind:search-result:3 == 1; centered kind:message:=1 kind:conversation 40; dwell kind:message:=1 1200 3000; contracts".into()),
        scenario("search-results-empty", "Search Results", "dark", None, None, "click-part team-search-toggle; wait 300; type zzzq; wait 300; until search-empty; wait 300; expect-any search-empty present; expect-any search-result absent; key escape; wait 300; expect team-search-toggle == 0; expect-any search-empty absent".into()),
        // Usuários: o filtro escolhido pelo teclado vira a ficha no campo; só
        // o nome de usuário exato acha; o X da ficha tira o filtro.
        scenario("search-results-users", "Search Results", "light", None, None, "click-part team-search-toggle; wait 300; type @sam.rivera; key tab; key enter; wait 300; key down; key down; key down; key down; key enter; wait 300; key escape; wait 300; until search-header; wait 300; expect-any search-filter-chip present; expect-any search-header present; expect-count search-result ==1; click-part kind:search-filter-chip:0; wait 300; until search-empty; wait 300; expect-any search-filter-chip absent; expect-any search-result absent; expect-any search-empty present; contracts".into()),
        scenario("window-controls", "Window Controls", "dark", None, None, "expect window-minimize present; expect window-maximize present; expect window-close present; contracts".into()),
        scenario("conversation-row", "Conversation Row", "dark", None, None, "expect row-count == 3; contracts".into()),
        scenario("chat-composer", "Chat Composer", "dark", None, None, "expect composer-submitted == 0; click-part demo-chat-bar 0.25 0.3; type Hello; key enter; wait 300; expect composer-submitted == 1; contracts".into()),
        // O campo cresce uma linha por vez até seis e rola depois: a moldura
        // para de crescer; apagar tudo volta à altura de uma linha.
        scenario("chat-composer-grow", "Chat Composer", "dark", None, None, "click-part demo-chat-frame 0.5 0.5; expect demo-chat-frame == 11; expect-height demo-chat-frame == 48; type a; key shift-enter; type b; expect demo-chat-frame == 21; expect-height demo-chat-frame == 96; key shift-enter; type c; key shift-enter; type d; key shift-enter; type e; key shift-enter; type f; expect demo-chat-frame == 61; expect-height demo-chat-frame == 176; key shift-enter; type g; key shift-enter; type h; key shift-enter; type i; key shift-enter; type j; expect demo-chat-frame == 101; expect-height demo-chat-frame == 177; key ctrl-a; key backspace; expect demo-chat-frame == 11; expect-height demo-chat-frame == 48".into()),
        // Os documentos acima do compositor: tirar um, desistir de todos (o
        // aviso aparece), anexar de novo e enviar sem texto esvazia a bandeja.
        scenario("chat-composer-files", "Chat Composer", "dark", Some("With attachments"), None, "expect demo-files-tray/tray == 4; click-part demo-files-tray/remove-1; expect demo-files-tray/tray == 3; click-part demo-files-tray/cancel; expect demo-files-tray/tray absent; expect demo-files-notice present; click-part demo-files-attach; expect demo-files-tray/tray == 4; expect demo-files-notice absent; click-part demo-files-frame 0.5 0.5; key enter; expect demo-files-tray/tray absent; contracts".into()),
        // Tirar um e desistir de todos (o exemplo enche a lista de novo).
        scenario("chat-attachments", "Chat Attachments", "dark", Some("Default"), Some("Chat Attachments"), "expect attachments-demo/tray == 2; click-part attachments-demo/remove-0; expect attachments-demo/tray == 1; click-part attachments-demo/cancel; expect attachments-demo/tray == 2; contracts".into()),
// Muitos arquivos: a lista rola dentro da bandeja (o polegar até o
        // fim e de volta ao alto), a moldura não cresce.
        scenario("chat-attachments-many", "Chat Attachments", "dark", Some("Many files"), Some("Chat Attachments"), "expect attachments-many/tray == 6; pin attachments-many/tray; drag-thumb attachments-many/tray 1 400; drag-thumb attachments-many/tray 0 400; expect-pinned; contracts".into()),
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
        // Salto para uma mensagem apagada depois de citada: a janela em
        // volta dela vem sem ela; a conversa não é trocada nem vai para longe
        // do fim (antes, a lista era reiniciada na janela nova e parava no fim
        // dela).
        scenario(
            "history-jump-deleted",
            "Chat History",
            "dark",
            None,
            Some("Chat History"),
            "expect history-status/at-end == 1; expect history-status/loaded == 50; click-part chat-history-jump-deleted; wait 800; expect history-status/at-end == 1; expect history-status/loaded == 50".into(),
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
    // Visualizador de mídia (extensão): o motor falso anda pelo relógio do
    // portão. `stage` = item × 10 + tipo (1 foto, 2 vídeo, 3 música, 4 PDF,
    // 5 arquivo); `content` = a posição em segundos no player.
    let viewer = Some("Media Viewer");
    let v = |steps: &str| steps.replace("@", "media-viewer-demo/");
    list.extend([
        // Foto: zoom e volta; PDF: páginas; arquivo e erro: os botões avisam.
        scenario("viewer-photo-pdf", "Media Viewer", "dark", Some("Demo"), viewer, v(
            "expect @stage == 1; click-part @zoom-in; expect @zoom-in == 1.25; click-part @zoom-in; expect @zoom-out ~ 1.5625; click-part @zoom-out; click-part @zoom-out; expect @zoom-out == 1; click-part @save; click-part @open-external; click-part @thumb-3; expect @stage == 34; expect @page == 0; click-part @page-next; expect @page == 1; click-part @page-previous; expect @page == 0; click-part @thumb-4; expect @stage == 45; click-part @document-open; contracts",
        )),
        // Vídeo: abre tocando, pausa, busca pelo slider, som e volume, fim.
        scenario("viewer-video", "Media Viewer", "dark", Some("Demo"), viewer, v(
            "click-part @next; expect @stage == 12; wait 500; expect @play == 1; wait 1000; expect @content > 0.9; click-part @play; expect @play == 0; drag-part @seek 0.1 0.5; wait 300; expect @seek ~ 0.5; expect @content ~ 6; click-part @mute; expect @mute == 1; click-part @mute; expect @mute == 0; drag-part @volume 0.9 0.2; expect @volume < 0.5; drag-part @seek 0.5 0.95; click-part @play; wait 1500; expect @play == 0; expect @content == 12; contracts",
        )),
        // Teclado com o foco no visualizador.
        scenario("viewer-keys", "Media Viewer", "dark", Some("Demo"), viewer, v(
            "key =; expect @zoom-in == 1.25; key 0; expect @zoom-in == 1; key right; expect @stage == 12; wait 500; key space; expect @play == 0; key l; expect @content > 5; key j; expect @content < 1; key m; expect @mute == 1; key k; expect @play == 1; key left; expect @stage == 1; key escape; expect @stage absent; click-part media-viewer-reopen; expect @stage == 1; key right; expect @stage == 12",
        )),
        // Música, codec sem decodificador e o download que falha e volta.
        scenario("viewer-states", "Media Viewer", "dark", Some("Demo"), viewer, v(
            "click-part @thumb-2; expect @stage == 23; wait 500; expect @play == 1; click-part @thumb-5; wait 500; expect @fallback-open present; click-part @fallback-open; click-part @thumb-6; expect @progress present; wait 1200; expect @progress absent; expect @retry present; click-part @retry; wait 2200; expect @retry absent; expect @stage == 61; contracts",
        )),
        // Troca rápida: cada troca fecha o player anterior; o último abre tocando.
        scenario("viewer-fast-switch", "Media Viewer", "dark", Some("Demo"), viewer, v(
            "key right; key right; key right; key left; key left; expect @stage == 12; wait 500; expect @play == 1; key right; key right; key left; expect @stage == 23; wait 500; expect @play == 1",
        )),
        // Controle focado: o Slider fica com as setas; num botão, as setas
        // ainda trocam de item. Volume em zero mostra o mudo, e o clique
        // devolve o som.
        scenario("viewer-focus", "Media Viewer", "dark", Some("Demo"), viewer, v(
            "click-part @thumb-2; expect @stage == 23; wait 500; drag-part @volume 0.5 0; expect @volume == 0; expect @mute == 1; click-part @mute; expect @mute == 0; expect @volume == 1; click-part @volume; key right; expect @stage == 23; key left; expect @stage == 23; click-part @mute; key right; expect @stage == 34",
        )),
        // Ampliada, a foto anda pelo arraste até a borda; o zoom de volta a
        // 1 a recentra.
        scenario("viewer-pan", "Media Viewer", "dark", Some("Demo"), viewer, v(
            "expect @stage == 1; expect @pan == 0; click-part @zoom-in; click-part @zoom-in; click-part @zoom-in; click-part @zoom-in; drag-part @pan 0.5 0.45 y; expect @pan > 0; click-part @zoom-out; click-part @zoom-out; click-part @zoom-out; click-part @zoom-out; expect @zoom-out == 1; expect @pan == 0",
        )),
        // Roda (`wheel_zoom`): cada entalhe é um degrau de 1,25× com o ponto
        // sob o cursor parado; Ctrl + roda, a rolagem precisa com Ctrl (60 px
        // = um degrau) e a pinça ampliam igual; ampliada, a rolagem precisa
        // sem Ctrl e o arraste andam com a foto; de volta a 1×, recentra. A
        // foto é retrato e cabe na largura do palco até 3×: fica centrada na
        // horizontal (o arraste para na borda dela), e a âncora vale na
        // vertical (`expect-anchor y`); o vídeo prova os dois eixos.
        scenario("viewer-wheel-zoom", "Media Viewer", "dark", Some("Demo"), viewer, v(
            "expect @stage == 1; expect @zoom-area == 1; notch-part @zoom-area 0.5 0.5 1; expect @zoom-in == 1.25; notch-part @zoom-area 0.5 0.5 -1; expect @zoom-in == 1; anchor @pan @pan 0.3 0.4; notch-part @pan 0.3 0.4 1; expect @zoom-in == 1.25; expect-anchor y; anchor @pan @pan 0.3 0.4; notch-part @pan 0.3 0.4 1; expect @zoom-in ~ 1.5625; expect-anchor y; anchor @pan @pan 0.3 0.4; notch-part @pan 0.3 0.4 1 ctrl; expect @zoom-in ~ 1.953125; expect-anchor y; anchor @pan @pan 0.3 0.4; notch-part @pan 0.3 0.4 -1; expect @zoom-in ~ 1.5625; expect-anchor y; anchor @pan @pan 0.7 0.6; notch-part @pan 0.7 0.6 1; expect @zoom-in ~ 1.953125; expect-anchor y; anchor @pan @pan 0.7 0.6; pixels-part @pan 0.7 0.6 -60 ctrl; expect @zoom-in ~ 1.5625; expect-anchor y; anchor @pan @pan 0.7 0.6; pinch-part @pan 0.7 0.6 0.25; expect @zoom-in ~ 1.953125; expect-anchor y; notch-part @zoom-area 0.5 0.5 2; expect @zoom-in ~ 3.0517578; pixels-part @zoom-area 0.5 0.5 -40; drag-part @pan 0.5 0.45 y; notch-part @zoom-area 0.5 0.5 -10; expect @zoom-in == 1; expect @pan == 0; click-part @thumb-3; expect @stage == 34; notch-part @zoom-area 0.5 0.5 1; expect @zoom-in == 1.25; contracts",
        )),
        // Vídeo ampliado pela roda (pausado e tocando), arrastável, com os
        // controles do player funcionando (a busca chega ao ponto pedido e o
        // vídeo anda dali); trocar de item volta a 1×.
        scenario("viewer-video-zoom", "Media Viewer", "dark", Some("Demo"), viewer, v(
            "click-part @next; expect @stage == 12; wait 500; click-part @play; expect @play == 0; anchor @pan @pan 0.3 0.4; notch-part @pan 0.3 0.4 1; expect @zoom-area == 1.25; expect-anchor; anchor @pan @pan 0.3 0.4; notch-part @pan 0.3 0.4 1; expect @zoom-area ~ 1.5625; expect-anchor; drag-part @pan 0.5 0.3; drag-part @seek 0.5 0.25; expect @seek ~ 0.25; expect @content > 2.5; expect @content < 3.2; click-part @play; expect @play == 1; wait 500; notch-part @zoom-area 0.6 0.6 1; expect @zoom-area ~ 1.953125; expect @content > 3.2; click-part @mute; expect @mute == 1; key 0; expect @zoom-area == 1; expect @pan == 0; key =; expect @zoom-area == 1.25; click-part @next; expect @stage == 23; wait 500; click-part @previous; expect @stage == 12; wait 500; expect @zoom-area == 1; contracts",
        )),
        scenario("viewer-light", "Media Viewer", "light", Some("Demo"), viewer, v("click-part @next; wait 500; contracts; click-part @thumb-3; contracts")),
        // Layout estável: cabeçalho, palco, setas, fechar, área de controles
        // e faixa no mesmo lugar e tamanho em toda troca entre foto, vídeo,
        // música, PDF, arquivo, erro e download; o zoom no mesmo lugar na
        // foto e no PDF, e o cabeçalho não anda com ele.
        scenario("viewer-stable", "Media Viewer", "dark", Some("Demo"), viewer, v(
            "expect @stage == 1; pin @header @stage @controls @strip @previous @next @close; click-part @thumb-1; wait 500; expect-pinned; click-part @thumb-3; expect-pinned; click-part @thumb-4; expect-pinned; click-part @thumb-2; wait 500; expect-pinned; click-part @thumb-0; expect-pinned; click-part @thumb-4; expect-pinned; click-part @thumb-1; wait 500; expect-pinned; click-part @thumb-3; expect-pinned; click-part @thumb-2; wait 500; expect-pinned; click-part @thumb-5; wait 500; expect-pinned; click-part @thumb-6; expect-pinned; wait 2500; click-part @thumb-0; pin @zoom-out @zoom-in @zoom-reset @close @header; click-part @zoom-in; expect-pinned; click-part @thumb-3; expect-pinned; click-part @zoom-in; click-part @zoom-in; expect-pinned",
        )),
        // PDF: as setas de baixo trocam de página (para cima e para baixo,
        // também pelo teclado); as laterais, de anexo.
        scenario("viewer-pdf-nav", "Media Viewer", "dark", Some("Demo"), viewer, v(
            "click-part @thumb-3; expect @stage == 34; expect @page == 0; click-part @page-next; expect @page == 1; key down; expect @page == 2; key up; expect @page == 1; expect @stage == 34; click-part @next; expect @stage == 45; click-part @previous; expect @stage == 34; expect @page == 0",
        )),
    ]);
    // Peças do visualizador, cada uma na sua página.
    list.extend([
        // A área de clique do Slider (hit_slop): 10 px acima e abaixo do
        // trilho, fora do polegar, o clique e o arraste mexem o valor.
        scenario("player-controls", "Media Player Controls", "dark", Some("Ready"), Some("Media Player Controls"),
            "expect media-controls-demo/play == 0; click-part media-controls-demo/play; expect media-controls-demo/play == 1; origin-part media-controls-demo/seek; click 250 12; expect media-controls-demo/seek > 0.4; click 20 -8; expect media-controls-demo/seek < 0.1; down 20 12; move 120 -8; move 250 -8; up 250 -8; expect media-controls-demo/seek > 0.4; origin-part media-controls-demo/volume; click 10 12; expect media-controls-demo/volume < 0.2; click 166 -8; expect media-controls-demo/volume > 0.8; click-part media-controls-demo/mute; expect media-controls-demo/mute == 1; origin; contracts".into()),
        scenario("zoom-controls", "Zoom Controls", "dark", Some("Default"), Some("Zoom Controls"),
            "expect zoom-controls-demo/zoom-in == 1; click-part zoom-controls-demo/zoom-in; expect zoom-controls-demo/zoom-in == 1.25; pin zoom-controls-demo/zoom-out zoom-controls-demo/zoom-in; click-part zoom-controls-demo/zoom-in; click-part zoom-controls-demo/zoom-in; click-part zoom-controls-demo/zoom-in; expect-pinned; click-part zoom-controls-demo/zoom-reset; expect zoom-controls-demo/zoom-in == 1; contracts".into()),
        scenario("page-navigator", "Page Navigator", "dark", Some("Default"), Some("Page Navigator"),
            "expect page-navigator-demo/page == 0; pin page-navigator-demo/page-previous page-navigator-demo/page-next; click-part page-navigator-demo/page-next; expect page-navigator-demo/page == 1; click-part page-navigator-demo/page-next; click-part page-navigator-demo/page-next; click-part page-navigator-demo/page-next; click-part page-navigator-demo/page-next; click-part page-navigator-demo/page-next; click-part page-navigator-demo/page-next; click-part page-navigator-demo/page-next; click-part page-navigator-demo/page-next; expect page-navigator-demo/page == 9; expect-pinned; click-part page-navigator-demo/page-previous; expect page-navigator-demo/page == 8; contracts".into()),
        // Faixa: cabendo, centrada; não cabendo, a primeira e a última
        // inteiras na margem, e a selecionada sempre inteira.
        scenario("thumbnail-strip", "Thumbnail Strip", "dark", Some("Fits"), Some("Thumbnail Strip"),
            "expect thumbnail-strip-few/strip == 1; click-part thumbnail-strip-few/thumb-3; expect thumbnail-strip-few/thumb-3 == 1; expect thumbnail-strip-many/strip == 0; contracts".into()),
        scenario("media-header", "Media Viewer Header", "dark", Some("Default"), Some("Media Viewer Header"),
            "expect media-header-demo/header == 56; expect media-header-compact/header == 40; click-part media-header-demo/save; click-part media-header-demo/open-external; click-part media-header-demo/close; contracts".into()),
        scenario("media-stage", "Media Stage", "dark", Some("Photos"), Some("Media Stage"),
            "expect media-stage-demo/stage == 1; pin media-stage-demo/previous media-stage-demo/next; click-part media-stage-demo/next; expect media-stage-demo/stage == 2; click-part media-stage-demo/next; expect media-stage-demo/stage == 3; expect-pinned; click-part media-stage-demo/previous; expect media-stage-demo/stage == 2; contracts".into()),
        // Tirar a miniatura escolhida e acrescentar uma no fim (que fica
        // escolhida).
        scenario("thumbnail-strip-edit", "Thumbnail Strip", "dark", Some("Remove and add"), Some("Thumbnail Strip"),
            "expect thumbnail-strip-edit/thumb-0 == 1; expect thumbnail-strip-edit/thumb-3 present; click-part thumbnail-strip-edit/remove; expect thumbnail-strip-edit/thumb-3 absent; click-part thumbnail-strip-edit/add; expect thumbnail-strip-edit/thumb-3 == 1; contracts".into()),
        // O clipe abre o menu para cima; cada escolha chama o seu tratador e
        // fecha o menu.
        scenario("chat-composer-attach-menu", "Chat Composer", "dark", Some("Attach menu"), None,
            "expect composer-picked == 0; click-part demo-attach-menu-attach; wait 300; expect-any menu-item present; click-part demo-attach-menu-attach-menu/menu-item-1; wait 300; expect-any menu-item absent; expect composer-picked == 2; click-part demo-attach-menu-attach; wait 300; click-part demo-attach-menu-attach-menu/menu-item-0; wait 300; expect composer-picked == 1; contracts".into()),
        // `@` abre a lista com o primeiro destacado; digitar filtra sem
        // acentos; a seta anda; Enter escolhe sem enviar, e o seguinte envia
        // com a menção no lugar certo do texto.
        scenario("chat-composer-mentions", "Chat Composer", "dark", Some("Mentions"), None,
            "expect composer-mentions == 0; expect composer-query == -1; click-part demo-mentions-frame 0.5 0.5; type hi @; wait 200; expect-count composer-item ==12; expect composer-item-ana == 1; expect composer-query == 0; type an; wait 100; expect-count composer-item ==5; expect composer-query == 2; key down; expect composer-item-ana == 0; expect composer-item-anderson == 1; contracts; key enter; wait 200; expect-any composer-item absent; expect composer-query == -1; expect composer-mentions == 0; key enter; wait 100; expect composer-mentions == 1; expect demo-mentions-text/mention-0 == 14; contracts".into()),
        // Esc fecha a lista e deixa o texto (o Enter envia o `@mar` como
        // texto comum); o clique escolhe a pessoa.
        scenario("chat-composer-mentions-click", "Chat Composer", "light", Some("Mentions"), None,
            "click-part demo-mentions-frame 0.5 0.5; type @mar; wait 200; expect-count composer-item ==2; key escape; wait 100; expect-any composer-item absent; expect demo-mentions-frame == 11; key enter; wait 100; expect demo-mentions-text/chat-text present; expect-any chat-mention absent; expect composer-mentions == 0; type @joao; wait 200; expect-count composer-item ==1; click-part composer-item-joao; wait 200; expect-any composer-item absent; expect composer-mentions == 0; key enter; wait 100; expect composer-mentions == 1; expect demo-mentions-text/mention-0 == 18".into()),
        // ContextMenu: o botão direito abre no ponto do clique, nada
        // destacado; ↓ destaca o primeiro e anda; Enter ativa e fecha; Esc
        // fecha; clique fora só fecha.
        scenario("context-menu", "Context Menu", "dark", None, Some("Context Menu"),
            "expect-any menu-item absent; right-click-part context-menu-hero-menu/context-trigger 0.3 0.3; wait 100; expect-count menu-item ==3; expect-near context-menu-hero-menu/menu-item-0 12; expect-inside kind:menu-item:last; expect context-menu-hero-menu/context-trigger == 1; expect context-menu-hero-menu/highlight == -1; key down; expect context-menu-hero-menu/highlight == 0; key down; expect context-menu-hero-menu/highlight == 1; key up; expect context-menu-hero-menu/highlight == 0; key end; expect context-menu-hero-menu/highlight == 2; key enter; wait 100; expect-any menu-item absent; right-click-part context-menu-hero-menu/context-trigger 0.7 0.6; wait 100; expect-count menu-item ==3; key escape; wait 100; expect-any menu-item absent; right-click-part context-menu-hero-menu/context-trigger 0.4 0.5; wait 100; click-part context-menu-hero-menu/menu-item-1; wait 100; expect-any menu-item absent; right-click-part context-menu-hero-menu/context-trigger 0.5 0.5; wait 100; expect-any menu-item present; down 2 2; up 2 2; wait 100; expect-any menu-item absent; contracts".into()),
        // Clique direito na borda de baixo da janela: o menu vira para cima,
        // fica inteiro na janela e colado ao ponteiro.
        scenario("context-menu-edge", "Context Menu", "dark", None, Some("Context Menu"),
            "wheel 600 400 -1286; wait 300; right-click-part context-menu-with-link-menu/context-trigger 0.97 0.97; wait 100; expect-any menu-item present; expect-inside kind:menu-item:last; expect-inside kind:menu-item:0; expect-near kind:menu-item:last 16; key escape; wait 100; expect-any menu-item absent".into()),
        // O submenu do ContextMenu abre pela seta para a direita.
        scenario("context-menu-nested", "Context Menu", "light", Some("Nested Menu"), Some("Context Menu"),
            "right-click-part context-menu-nested-menu-menu/context-trigger 0.5 0.5; wait 100; expect-count menu-item ==3; key end; key right; wait 200; expect-count menu-item ==6; key escape; wait 100; expect-count menu-item ==3; key escape; wait 100; expect-any menu-item absent".into()),
        // O menu do clique direito numa linha de lista (`Item::context_menu`):
        // abre no ponto do clique; Esc fecha e devolve o foco à linha, em que
        // Enter não o reabre; escolher Archive tira a linha da lista.
        scenario("item-context-menu", "Item", "dark", Some("Conversation list"), None,
            "expect-any menu-item absent; right-click-part item-chats-context-ana/context-trigger 0.4 0.5; wait 100; expect-count menu-item ==5; expect-near item-chats-context-ana/menu-item-0 16; expect item-chats-context-ana/context-trigger == 1; key escape; wait 100; expect-any menu-item absent; key enter; wait 100; expect-any menu-item absent; right-click-part item-chats-context-family/context-trigger 0.4 0.5; wait 100; click-part item-chats-context-family/menu-item-0; wait 100; expect-any menu-item absent; expect item-chats-context-family/context-trigger absent; contracts".into()),
        // Texto selecionável: arrastar seleciona; duplo clique pega a palavra
        // (com acento); triplo, o parágrafo (emoji com ZWJ, grego e japonês
        // inteiros); Ctrl+C copia exatamente o selecionado; clicar fora tira a
        // seleção.
        scenario("chat-text-select", "Chat Text", "light", Some("Selection"), Some("Chat Text"),
            "expect chat-text-select-text/chat-text == 0; drag-part chat-text-select-text/chat-text 0.05 0.6; expect chat-text-select-text/chat-text > 0; double-click-part chat-text-select-text/chat-text 0.02 0.1; expect chat-text-select-text/chat-text == 4; key ctrl-c; expect-clipboard Olá; triple-click-part chat-text-select-text/chat-text 0.4 0.1; key ctrl-c; expect-clipboard Olá, ação às 15h! A família 👩\u{200d}👩\u{200d}👧 chega às 16h 🎉 — café ☕ depois?; triple-click-part chat-text-select-text/chat-text 0.2 0.95; key ctrl-c; expect-clipboard Segunda linha: naïve façade, Ελληνικά, 日本語.; click-part chat-text-links-text/chat-text 0.01 0.1; expect chat-text-select-text/chat-text == 0".into()),
        // Link: clique sem arraste abre (uma vez); arrastar sobre o link
        // seleciona e não abre, nem quando o ponteiro volta ao ponto de
        // partida; com e sem a seleção ligada.
        scenario("chat-text-links", "Chat Text", "dark", Some("Links"), Some("Chat Text"),
            "expect chat-text-opened/opened == 0; click-part chat-text-links-text/link-0 0.5 0.5; expect chat-text-opened/opened == 1; expect chat-text-links-text/chat-text == 0; drag-part chat-text-links-text/link-0 0.1 0.9; expect chat-text-links-text/chat-text > 0; expect chat-text-opened/opened == 1; click-part chat-text-links-text/link-1 0.5 0.5; expect chat-text-opened/opened == 2; down-part chat-text-links-text/link-0 0.3 0.5; hover-part chat-text-links-text/link-0 0.95 0.5; hover-part chat-text-links-text/link-0 0.3 0.5; up-part chat-text-links-text/link-0 0.3 0.5; expect chat-text-opened/opened == 2; click-part chat-text-links-plain-text/link-0 0.5 0.5; expect chat-text-opened/opened == 3; down-part chat-text-links-plain-text/link-0 0.3 0.5; hover-part chat-text-links-plain-text/chat-text 0.03 0.1; expect chat-text-links-plain-text/link-0 == 0; hover-part chat-text-links-plain-text/link-0 0.3 0.5; up-part chat-text-links-plain-text/link-0 0.3 0.5; expect chat-text-opened/opened == 3".into()),
        // Menções localizadas pelo aplicativo: nome com espaço e acento (o
        // valor da parte são os bytes da menção).
        scenario("chat-text-mentions", "Chat Text", "dark", Some("Mention ranges"), Some("Chat Text"),
            "expect chat-text-mentions-text/mention-0 == 17; expect chat-text-mentions-text/mention-1 == 18; expect chat-text-select-text/mention-0 absent; contracts".into()),
        // Menu de contexto da mensagem: sobre o link, "Copy link" copia a URL
        // (pelo teclado); sobre uma palavra selecionada, "Copy" copia a
        // seleção (pelo clique); Esc fecha. Depois de um clique direito no
        // link, outro fora do texto não traz o link de volta; com o menu
        // aberto, o clique fora só fecha (o cartão embaixo não abre). Enter e
        // Espaço com o foco dentro do gatilho não abrem o menu (no Base UI ele
        // só abre pelo clique direito).
        scenario("chat-text-menu", "Chat Text", "dark", Some("Context menu"), Some("Chat Text"),
            "expect-any menu-item absent; triple-click-part chat-text-menu-text/chat-text 0.03 0.1; key enter; wait 100; expect-any menu-item absent; key space; wait 100; expect-any menu-item absent; right-click-part chat-text-menu-text/link-0 0.5 0.5; wait 100; expect-count menu-item ==4; expect chat-text-menu/highlight == -1; key down; key down; expect chat-text-menu/highlight == 1; key enter; wait 100; expect-any menu-item absent; expect-clipboard https://coss.com/ui/docs/components/context-menu; double-click-part chat-text-menu-text/chat-text 0.03 0.1; expect chat-text-menu-text/chat-text == 5; right-click-part chat-text-menu-text/chat-text 0.03 0.1; wait 100; expect-count menu-item ==2; click-part chat-text-menu/menu-item-0; wait 100; expect-any menu-item absent; expect-clipboard Right; right-click-part chat-text-menu-text/link-0 0.5 0.5; wait 100; expect-count menu-item ==4; key escape; wait 100; right-click-part chat-text-menu/context-trigger 0.5 0.97; wait 100; expect-count menu-item ==2; expect chat-text-opened/opened == 0; click-part chat-text-preview-card/media; wait 100; expect-any menu-item absent; expect chat-text-opened/opened == 0".into()),
        // Prévia de link: a miniatura e o texto do cartão abrem o link.
        scenario("chat-text-preview", "Chat Text", "light", Some("Link preview"), Some("Chat Text"),
            "expect chat-text-opened/opened == 0; click-part chat-text-preview-card/media; expect chat-text-opened/opened == 1; click-part chat-text-preview-plain-card/link-preview; expect chat-text-opened/opened == 2; contracts".into()),
        // DialogPage::action: o campo no cabeçalho recebe o texto digitado.
        scenario("dialog-navigation-action", "Dialog Navigation", "dark", Some("Header action"), None,
            "expect-any modal-popup absent; click-part dialog-navigation-action-open; wait 300; expect-any modal-popup present; contracts; key escape; wait 300; expect-any modal-popup absent".into()),
        // Sidebar recolhível: o botão e o Ctrl+B a levam a 48 px e de volta; o
        // botão escolhido continua ativo recolhida, e o menu do usuário abre
        // nos dois estados.
        scenario("sidebar-collapse", "Sidebar", "dark", None, None,
            "expect sidebar-app/sidebar == 256; click-part sidebar-app/sidebar-trigger; wait 100; expect sidebar-app/sidebar < 250; expect sidebar-app/sidebar > 60; wait 400; expect sidebar-app/sidebar == 48; click-part sidebar-app-screen-3/sidebar-menu-button; expect sidebar-app-screen-3/sidebar-menu-button == 1; expect sidebar-app-screen-0/sidebar-menu-button == 0; expect-height sidebar-app-user/sidebar-menu-button == 32; click-part sidebar-app-user/sidebar-menu-button 0.99 0.5; wait 300; expect-any menu-item present; key escape; wait 300; expect-any menu-item absent; key ctrl-b; wait 400; expect sidebar-app/sidebar == 256; expect-height sidebar-app-user/sidebar-menu-button == 48; key ctrl-b; wait 400; expect sidebar-app/sidebar == 48".into()),
        scenario("sidebar-offcanvas", "Sidebar", "light", Some("Off canvas, on the right"), None,
            "expect sidebar-offcanvas/sidebar == 256; click-part sidebar-offcanvas/sidebar-trigger; wait 400; expect sidebar-offcanvas/sidebar == 0; click-part sidebar-offcanvas/sidebar-trigger; wait 400; expect sidebar-offcanvas/sidebar == 256".into()),
        // Sidebar: o botão escolhido fica ativo e o anterior deixa de ser.
        scenario("sidebar-menu", "Sidebar", "dark", Some("Menu"), None,
            "expect sidebar-menu-0/sidebar-menu-button == 1; expect sidebar-menu-1/sidebar-menu-button == 0; click-part sidebar-menu-1/sidebar-menu-button; expect sidebar-menu-1/sidebar-menu-button == 1; expect sidebar-menu-0/sidebar-menu-button == 0; contracts".into()),
        // Dialog com Sidebar (extensão): abre, troca de seção pela coluna da esquerda, Esc fecha.
        scenario("sidebar-dialog", "Sidebar", "light", Some("In a Dialog"), None,
            "expect-any modal-popup absent; click-part sidebar-dialog-open; wait 300; expect-any modal-popup present; expect sidebar-dialog-section-1/sidebar-menu-button == 1; click-part sidebar-dialog-section-2/sidebar-menu-button; expect sidebar-dialog-section-2/sidebar-menu-button == 1; expect sidebar-dialog-section-1/sidebar-menu-button == 0; contracts; key escape; wait 300; expect-any modal-popup absent".into()),
        // Álbuns de duas, três, quatro e nove peças; cada peça abre a sua.
        scenario("chat-album", "Chat Album", "dark", Some("Two"), Some("Chat Album"),
            "expect album-two-album/album == 2; expect album-three-album/album == 3; expect album-four-album/album == 4; expect album-many-album/album == 9; expect album-many-album/more == 5; expect-height album-two-album/item-0/media == 186; expect-height album-three-album/item-0/media == 139; click-part album-two-album/item-1/media; click-part album-three-album/item-0/media; contracts".into()),
        // A prévia: trocar de item pela seta e pela faixa, tirar, acrescentar,
        // editar, enviar a legenda e cancelar com Esc.
        scenario("media-composer", "Media Composer", "dark", Some("Default"), Some("Media Composer"),
            "expect media-composer-count == 5; expect media-composer-strip/thumb-0 == 1; click-part media-composer-demo/next; expect media-composer-strip/thumb-1 == 1; click-part media-composer-strip/thumb-3; expect media-composer-strip/thumb-3 == 1; click-part media-composer-strip/remove; expect media-composer-count == 4; click-part media-composer-strip/add; expect media-composer-count == 5; expect media-composer-strip/thumb-4 == 1; wait 300; click-part media-composer-demo/edit; expect media-composer-last == 3; click-part media-composer-caption-frame 0.5 0.5; type Trip; key enter; wait 300; expect media-composer-last == 1; key escape; wait 300; expect media-composer-last == 2; contracts".into()),
        // O zoom da prévia: a roda e os botões ampliam a foto no lugar (o
        // palco, a legenda e a faixa não andam), a porcentagem volta ao
        // ajuste e trocar de foto também; ampliada, ela anda pelo arraste.
        // `contracts` confere a foto inteira no palco (regra 11).
        scenario("media-composer-zoom", "Media Composer", "light", Some("Default"), Some("Media Composer"),
            "expect media-composer-demo/zoom-in == 1; contracts; pin media-composer-demo/stage media-composer-demo/controls media-composer-caption-frame media-composer-strip/thumb-0; notch-part media-composer-demo/zoom-area 0.5 0.5 1; expect media-composer-demo/zoom-in == 1.25; click-part media-composer-demo/zoom-in; expect media-composer-demo/zoom-in ~ 1.5625; notch-part media-composer-demo/zoom-area 0.5 0.5 3; drag-part media-composer-demo/pan 0.5 0.45 y; expect media-composer-demo/pan > 5; expect-pinned; click-part media-composer-demo/zoom-reset; expect media-composer-demo/zoom-in == 1; expect media-composer-demo/pan == 0; click-part media-composer-demo/zoom-in; expect media-composer-demo/zoom-in == 1.25; click-part media-composer-demo/next; expect media-composer-strip/thumb-1 == 1; expect media-composer-demo/zoom-in == 1; contracts".into()),
        // O editor: girar muda o tamanho gerado (640 × 400 vira 400 × 640),
        // arrastar a alça encolhe o corte e arrastar o corte o move, a proporção 1:1 deixa lados
        // iguais, desfazer volta um passo, e o teclado faz o mesmo.
        scenario("photo-editor", "Photo Editor", "dark", Some("Default"), Some("Photo Editor"),
            "expect photo-editor-demo/out-w == 640; expect photo-editor-demo/out-h == 400; expect photo-editor-demo/crop == 0; click-part photo-editor-demo/rotate-left; wait 300; expect photo-editor-demo/crop == 1; expect photo-editor-demo/out-w == 400; expect photo-editor-demo/out-h == 640; click-part photo-editor-demo/rotate-right; wait 300; expect photo-editor-demo/crop == 0; expect photo-editor-demo/out-w == 640; drag-part photo-editor-demo/handle-se 0.5 -4; wait 200; expect photo-editor-demo/out-w < 640; expect photo-editor-demo/out-h == 400; drag-part photo-editor-demo/crop 0.3 0.6; wait 200; expect photo-editor-demo/out-w < 640; click-part photo-editor-demo/undo; click-part photo-editor-demo/undo; expect photo-editor-demo/out-w == 640; click-part photo-editor-demo/ratios 0.4 0.5; wait 200; expect photo-editor-demo/ratios == 2; expect photo-editor-demo/out-w == 400; expect photo-editor-demo/out-h == 400; key ctrl-z; expect photo-editor-demo/out-w == 640; key r; wait 300; expect photo-editor-demo/crop == 1; key enter; wait 200; expect photo-editor-outcome == 1; key escape; wait 200; expect photo-editor-outcome == 2; contracts".into()),
    ]);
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
    // Popover com `openOnHover` (Base UI, `PopoverPopup`): o gerenciador de
    // foco só fica desligado aberto pelo hover. Aberto de início ou pelo
    // aperto, o foco entra no popup (nele mesmo, sem focável dentro) e volta
    // ao gatilho quando fecha.
    list.push(DocsScenario {
        open: Some("popover-tooltip-style-popover"),
        ..scenario(
            "popover-hover-default-open-focus",
            "Popover",
            "dark",
            None,
            None,
            "wait 300; expect-focus Popover".into(),
        )
    });
    // Menu com `openOnHover` (Base UI, `MenuTrigger.onMouseDown`): o aperto
    // antes de o hover abrir abre na hora e arma o gesto; segurar mais de
    // 200 ms e soltar sobre um item o ativa (o menu fecha).
    list.push(scenario(
        "menu-hover-drag",
        "Menu",
        "dark",
        Some("menu-hover"),
        None,
        "reset menu-hover; park; wait 300; origin menu-hover; down 10 10; wait 50; expect-any menu-item present; wait 300; up-part kind:menu-item:0; wait 400; expect-any menu-item absent".into(),
    ));
    // O mesmo menu: aberto pelo hover, o aperto até 500 ms depois só o fixa
    // (`stickIfOpen`; sair com o ponteiro não fecha mais) e o aperto seguinte
    // o fecha, sem reabrir com o ponteiro parado ali; depois dos 500 ms, o
    // primeiro aperto já fecha.
    list.push(scenario(
        "menu-hover-press",
        "Menu",
        "dark",
        Some("menu-hover"),
        None,
        "reset menu-hover; park; wait 300; origin menu-hover; move 10 10; wait 200; expect-any menu-item present; click 10 10; wait 300; expect-any menu-item present; park; wait 400; expect-any menu-item present; click 10 10; wait 400; expect-any menu-item absent; park; wait 300; move 10 10; wait 900; expect-any menu-item present; click 10 10; wait 400; expect-any menu-item absent; park; wait 300; move 10 10; wait 900; expect-any menu-item present; park; wait 400; expect-any menu-item absent".into(),
    ));
    // A barra da mensagem fixada (`ChatPinnedMessage`) na gaveta do demo do
    // chat, aberta de início no cenário "Pinned message": o clique destaca a
    // mensagem fixada (o `onJump`, 420 ms) e o destaque sai sozinho; o
    // "Forwarded" (`ChatForwardedLabel`) é desenhado na mesma conversa.
    list.push(DocsScenario {
        open: Some("chat-demo-pinned"),
        ..scenario(
            "chat-demo-pinned-jump",
            "Chat",
            "dark",
            None,
            None,
            "wait 900; expect chat-demo-pinned present; park; wait 300; expect kind:message:=1 absent; click-part chat-demo-pinned; expect-any message == 1; wait 1200; expect kind:message:=1 absent".into(),
        )
    });
    // Sortable List: a linha entra no grupo vazio pela alça; o clique no
    // título fecha e abre o grupo; o teclado pega, move, solta e desiste.
    let sortable = Some("Sortable List");
    list.push(scenario(
        "sortable-groups", "Sortable List", "dark", None, sortable,
        "expect mine/empty present; expect articles/row == 2; down-part articles/handle; up-part mine/empty; wait 600; expect mine/empty absent; expect articles/row == 5; expect photos/row == 2; contracts; click-part system/toggle; expect system/toggle == 0; expect archive/row absent; expect articles/row == 2; click-part system/toggle; expect archive/row == 1; contracts".into(),
    ));
    // O menu do título: o botão direito abre o do grupo certo, com as bolinhas no
    // submenu, e não fecha o grupo; com o foco no título, abre pelo teclado.
    list.push(scenario(
        "sortable-group-menu", "Sortable List", "light", None, sortable,
        "expect-any menu-item absent; right-click-part mine-menu/context-trigger 0.4 0.5; wait 100; expect-count menu-item ==2; expect-near mine-menu/menu-item-0 16; expect mine-menu/context-trigger == 1; expect system-menu/context-trigger == 0; key end; key right; wait 200; expect-count menu-swatch ==6; key escape; wait 100; key escape; wait 100; expect-any menu-item absent; expect mine/toggle == 1; click-part system/toggle; expect system/toggle == 0; key shift-f10; wait 100; expect system-menu/context-trigger == 1; expect-count menu-item ==2; click-part system-menu/menu-item-1; wait 100; expect-any menu-item absent; expect system/toggle == 0; contracts".into(),
    ));
    // Dez mil linhas: a barra vai ao fim e volta, e a linha solta mais abaixo
    // fica lá.
    list.push(scenario(
        "sortable-long",
        "Sortable List",
        "dark",
        Some("Ten thousand rows"),
        sortable,
        "drag-thumb sortable-long/scroll-viewport 1 400; drag-thumb sortable-long/scroll-viewport 0 400; expect 1/row == 1; down-part 1/handle; up-part 3/row 0.5 0.6; wait 600; expect 1/row == 3; expect 2/row == 1; contracts".into(),
    ));
    list.push(scenario(
        "sortable-keys", "Sortable List", "light", None, sortable,
        "click-part archive/handle; wait 600; key space; wait 100; key down; wait 400; expect archive/row == 2; key down; wait 400; expect archive/row == 3; key space; wait 600; expect archive/row == 3; key space; wait 100; key up; wait 400; expect archive/row == 2; key escape; wait 600; expect archive/row == 3; contracts".into(),
    ));
    list.push(scenario(
        "drag-and-drop", "Drag and Drop", "dark", None, None,
        "expect brief/item == 0; expect review/item == 0; down-part brief/item; up-part review/item 0.5 0.9; wait 600; expect brief/item == 1; expect feedback/item == 0; drag-part feedback/item 0.5 1.7 y; wait 600; expect feedback/item == 1; expect plan/item == 0; contracts".into(),
    ));
    // Data Table: clique, teclado, marcas com Shift, a barra até o fim de dez
    // milhões de linhas e a caixa de todas.
    let table = Some("Data Table");
    list.push(scenario(
        "data-table-rows", "Data Table", "dark", None, table,
        "click-part data-table/row-3 0.6 0.5; expect data-table/active == 3; key down; key down; expect data-table/active == 5; key home; expect data-table/active == 0; click-part data-table/check-1; expect data-table/check-0 == 1; expect data-table/check-1 == 1; expect data-table/active == 0; key space; expect data-table/check-0 == 0; key shift-down; key shift-down; expect data-table/check-2 == 1; expect data-table/check-3 == 0; click-part data-table/all; expect data-table/check-4 == 1; click-part data-table/all; expect data-table/check-4 == 0; contracts".into(),
    ));
    list.push(scenario(
        "data-table-end", "Data Table", "light", None, table,
        "expect data-table/fade-top == 0; expect data-table/fade-bottom == 24; drag-thumb data-table-area/scroll-viewport 1 400; expect data-table/row-9999999 present; expect data-table/fade-top == 24; expect data-table/fade-bottom == 0; click-part data-table/row-9999998 0.6 0.5; expect data-table/active present; drag-thumb data-table-area/scroll-viewport 0 400; expect data-table/row-0 present; contracts".into(),
    ));
    // O anel do foco só sem linha ativa: com ela, o contorno já o mostra.
    list.push(scenario(
        "data-table-focus", "Data Table", "light", None, table,
        "origin-part data-table/row-0; focus 300 17; key ctrl-a; expect data-table/check-3 == 1; expect data-table/focus-ring present; key down; expect data-table/active == 0; expect data-table/focus-ring absent; key ctrl-a; expect data-table/check-3 == 1; expect data-table/focus-ring absent; contracts".into(),
    ));
    // As colunas: ordenar, mudar a largura e o lugar, e rolar para os lados.
    list.push(scenario(
        "data-table-columns", "Data Table", "dark", Some("Sorting and arranging columns"), table,
        "expect data-table-options/title-1 == 0; click-part data-table-options/title-1; expect data-table-options/title-1 == 1; click-part data-table-options/title-1; expect data-table-options/title-1 == 2; click-part data-table-options/title-1; expect data-table-options/title-1 == 0; expect data-table-options/grip-0 == 90; drag-part data-table-options/grip-0 0.5 4.5; expect data-table-options/grip-0 == 130; expect data-table-options/title-0 == 0; expect 1/item == 1; down-part 1/item 0.5 0.5; up-part 3/item 0.5 0.5; wait 400; expect 1/item == 3; expect data-table-options/title-1 == 0; expect data-table-options/fade-left == 0; expect data-table-options/fade-right == 0; expect data-table-options/fade-bottom == 24; contracts".into(),
    ));
    // A tabela cruzada com tons: rolar até o último jogador, dos dois lados.
    list.push(scenario(
        "data-table-tones", "Data Table", "dark", Some("Cell tones"), table,
        "expect data-table-tones/fade-left == 0; expect data-table-tones/fade-right == 24; click-part data-table-tones/row-3 0.6 0.5; expect data-table-tones/active == 3; key right; key right; wait 400; expect data-table-tones/fade-left == 24; key end; wait 400; expect data-table-tones/row-1999 present; expect data-table-tones/fade-bottom == 0; contracts".into(),
    ));
    // Os gráficos: a dica segue o ponteiro, a legenda liga e desliga, o clique
    // numa barra e as setas.
    list.push(scenario(
        "chart-pointer", "Chart", "light", None, None,
        "wait 600; expect chart-lines/plot == -1; hover-part chart-lines/plot 0.6 0.5; expect chart-lines/plot > 0; click-part chart-lines/legend-1; expect chart-lines/legend-1 == 0; click-part chart-lines/legend-1; expect chart-lines/legend-1 == 1; expect chart-lines/plot == -1; contracts".into(),
    ));
    list.push(scenario(
        "chart-bars", "Chart", "dark", Some("Stacked bars"), None,
        "wait 600; expect chart-stacked/picked == -1; click-part chart-stacked/plot 0.56 0.6; expect chart-stacked/picked == 4; key right; expect chart-stacked/plot == 5; key enter; expect chart-stacked/picked == 5; key home; expect chart-stacked/plot == 0; key end; expect chart-stacked/plot == 7; key escape; expect chart-stacked/plot == -1; contracts".into(),
    ));
    list.push(scenario(
        "chart-pie", "Chart", "dark", Some("Donut"), None,
        "wait 600; hover-part chart-donut/plot 0.6 0.2; expect chart-donut/plot == 0; hover-part chart-donut/plot 0.5 0.5; expect chart-donut/plot == -1; click-part chart-donut/legend-0; expect chart-donut/legend-0 == 0; contracts".into(),
    ));
    // O calendário de atividade: a dica, o clique num dia e as setas; estreito,
    // ele rola até o dia.
    list.push(scenario(
        "activity-days", "Activity Calendar", "light", None, None,
        "wait 600; expect activity/plot == -1; expect activity/picked == 0; hover-part activity/plot 0.5 0.5; expect activity/plot > 150; click-part activity/plot 0.5 0.5; expect activity/picked > 600; key home; expect activity/plot == 0; key right; key down; expect activity/plot == 8; key enter; expect activity/picked == 109; key end; expect activity/plot == 364; key escape; expect activity/plot == -1; contracts".into(),
    ));
    list.push(scenario(
        "activity-scroll", "Activity Calendar", "dark", Some("Little room"), None,
        "wait 600; origin-part activity-narrow/plot; focus 60 60; key end; expect activity-narrow/plot == 364; key pageup; expect activity-narrow/plot == 333; key home; expect activity-narrow/plot == 0; contracts".into(),
    ));
    // A roda de opções: clicar e clicar, remover pelo meio, segurar e soltar,
    // e o teclado.
    list.push(scenario(
        "radial-click", "Radial Menu", "light", None, None,
        "expect radial-slot-1/slot == -1; click-part radial-slot-1/radial-trigger; wait 250; expect radial-slot-1/remove absent; hover-part radial-slot-1/option-2; expect radial-slot-1/option-2 == 1; click-part radial-slot-1/option-2; wait 250; expect radial-slot-1/wheel absent; expect radial-slot-1/slot == 2; click-part radial-slot-1/radial-trigger; wait 250; click-part radial-slot-1/remove; wait 250; expect radial-slot-1/slot == -1; expect radial-slot-0/slot == 0; contracts".into(),
    ));
    list.push(scenario(
        "radial-hold", "Radial Menu", "dark", None, None,
        "down-part radial-slot-1/radial-trigger; wait 250; up-part radial-slot-1/option-3; wait 250; expect radial-slot-1/wheel absent; expect radial-slot-1/slot == 3; down-part radial-slot-1/radial-trigger; wait 250; up-part radial-slot-1/radial-trigger; wait 100; expect radial-slot-1/wheel present; key escape; expect radial-slot-1/wheel absent; expect radial-slot-1/slot == 3; contracts".into(),
    ));
    list.push(scenario(
        "radial-keys", "Radial Menu", "dark", Some("Current option"), None,
        "click-part radial-status/radial-trigger; wait 250; expect radial-status/option-0 == 1; key right; expect radial-status/option-1 == 1; expect radial-status/option-0 == 0; key end; key right; expect radial-status/option-0 == 1; key left; key enter; wait 250; expect radial-status/wheel absent; click-part radial-status/radial-trigger; wait 250; expect radial-status/option-3 == 1; key escape; contracts".into(),
    ));
    // O leque: escolher, fechar pelo botão e abrir de novo no meio do caminho.
    list.push(scenario(
        "fan-click", "Fan Menu", "dark", None, None,
        "click-part fan/fan-trigger; wait 500; click-part fan/action-1; wait 300; expect fan/picked == 1; expect fan/action-1 absent; click-part fan/fan-trigger; wait 500; click-part fan/fan-close; wait 60; click-part fan/fan-trigger; wait 500; key right; expect fan/action-0 == 1; key end; key enter; wait 300; expect fan/picked == 2; contracts".into(),
    ));
    // As células com barras: ordenar por elas, e ir até o fim.
    list.push(scenario(
        "data-table-bars", "Data Table", "light", Some("Cell bars"), table,
        "click-part data-table-bars/row-3 0.6 0.5; expect data-table-bars/active == 3; click-part data-table-bars/title-2; expect data-table-bars/title-2 == 1; click-part data-table-bars/title-1; expect data-table-bars/title-1 == 1; click-part data-table-bars/row-1 0.6 0.5; key end; wait 400; expect data-table-bars/row-99999 present; contracts".into(),
    ));
    // O menu da linha: seleciona antes de abrir, guarda as selecionadas, e a
    // tecla abre na linha ativa.
    list.push(scenario(
        "data-table-menu", "Data Table", "light", Some("Row menu"), table,
        "expect-any menu-item absent; right-click-part data-table-menu/row-2 0.6 0.5; wait 100; expect-count menu-item ==3; expect data-table-menu/active == 2; expect data-table-menu/check-2 == 1; click-part data-table-menu-row-menu/menu-item-0; wait 100; expect-any menu-item absent; expect data-table-menu/done == 1; click-part data-table-menu/check-4; expect data-table-menu/check-4 == 1; right-click-part data-table-menu/check-4 0.5 0.5; wait 100; expect data-table-menu/check-2 == 1; expect data-table-menu/check-4 == 1; key escape; wait 100; expect-any menu-item absent; key shift-f10; wait 100; expect-count menu-item ==3; key end; key enter; wait 100; expect data-table-menu/done == 2; contracts".into(),
    ));
    // A árvore grande: marcar, prender o ramo no alto ao rolar e fechá-lo dali.
    list.push(scenario(
        "tree-grid-many", "Tree Grid", "dark", Some("Many rows"), None,
        "expect tree-grid-many/row-big == 0; click-part tree-grid-many/row-big-1; expect tree-grid-many/row-big-1 == 2; expect tree-grid-many/row-big == 1; click-part tree-grid-many/row-big-1; expect tree-grid-many/row-big == 0; click-part tree-grid-many/row-big; wait 500; expect tree-grid-many/row-big-1 absent; expect tree-grid-many/row-other == 0; click-part tree-grid-many/row-other; wait 500; expect tree-grid-many/row-other-3 == 0; contracts".into(),
    ));
    // Um trecho clicável no meio do texto: ele chega sem tranco, o clique vale, e
    // só um fica aceso.
    list.push(scenario(
        "ai-streaming-links", "Streaming Text", "light", Some("Links, bold and lists"), None,
        "wait 3000; expect streaming-marks-text/link-81 == 0; smooth streaming-text 8000 8; click-part streaming-marks-text/link-81; expect streaming-marks-text/link-81 == 1; click-part streaming-marks-text/link-232; expect streaming-marks-text/link-232 == 1; expect streaming-marks-text/link-81 == 0; contracts".into(),
    ));
    // O cartão que saiu da tela volta com o que já tinha.
    list.push(scenario(
        "ai-questions-draft", "Agent Questions", "dark", Some("Keeping the draft"), None,
        "click-part questions-draft/option-0-1; down-part questions-draft/note-0; up-part questions-draft/note-0; type for the team; click-part questions-draft/toggle; expect questions-draft/card absent; click-part questions-draft/toggle; expect questions-draft/option-0-1 == 1; expect questions-draft/note-0 == 12; contracts".into(),
    ));
    // Os componentes de agentes de IA: o movimento chega ao fim, e quem clica
    // manda.
    // O giro fecha em ✓ e em ✕, e recomeça.
    list.push(scenario(
        "ai-status", "Status Spinner", "light", None, None,
        "expect status-ok/status == 1; wait 2700; expect status-ok/status == 2; expect status-bad/status == 3; wait 1800; expect status-ok/status == 1; contracts".into(),
    ));
    // O texto chega aos poucos e chega inteiro.
    list.push(scenario(
        "ai-streaming", "Streaming Text", "dark", None, None,
        "wait 2500; expect streaming-hero-text/text > 20; expect streaming-hero-text/text < 250; wait 7000; expect streaming-hero-text/text > 250; contracts".into(),
    ));
    list.push(scenario(
        "ai-thinking", "Thinking States", "light", None, None,
        "expect thinking-hero-line/status == 0; expect thinking-hero-line-spinner/status == 1; wait 9500; expect thinking-hero-line/status == 1; expect thinking-hero-line-spinner/status == 2; contracts".into(),
    ));
    list.push(scenario(
        "ai-trace", "Trace", "dark", None, None,
        "expect trace-thought/trigger == 1; click-part trace-thought/trigger; wait 300; expect trace-thought/trigger == 0; key enter; wait 300; expect trace-thought/trigger == 1; contracts".into(),
    ));
    // Abre enquanto pensa, fecha sozinho e obedece a quem o abre.
    list.push(scenario(
        "ai-reasoning", "Reasoning", "light", None, None,
        "wait 1500; expect reasoning-hero-block/trigger == 1; wait 11000; expect reasoning-hero-block/trigger == 0; click-part reasoning-hero-block/trigger; wait 1500; expect reasoning-hero-block/trigger == 1; contracts".into(),
    ));
    // Fechado à mão no meio, não abre de novo.
    list.push(scenario(
        "ai-reasoning-choice", "Reasoning", "dark", None, None,
        "wait 1500; down-part reasoning-hero-block/trigger; up-part reasoning-hero-block/trigger; wait 1000; expect reasoning-hero-block/trigger == 0; wait 3000; expect reasoning-hero-block/trigger == 0; contracts".into(),
    ));
    list.push(scenario(
        "ai-tool", "Tool Call", "light", Some("Card"), None,
        "expect tool-card-open/trigger == 1; click-part tool-card-open/trigger; wait 300; expect tool-card-open/trigger == 0; contracts".into(),
    ));
    list.push(scenario(
        "ai-code", "Code Block", "dark", Some("Without a title, and an error"), None,
        "click-part code-block-install/copy; expect-clipboard git switch -c settings-page; contracts".into(),
    ));
    // Escolher, avançar, voltar e achar a resposta lá, escrever a própria, pular; no
    // fim, uma linha. A troca de pergunta não dá tranco no que está embaixo.
    list.push(scenario(
        "ai-questions", "Agent Questions", "light", None, None,
        "expect questions-hero-0/card == 0; click-part questions-hero-0/option-0-1; expect questions-hero-0/option-0-1 == 1; click-part questions-hero-0/option-0-0; expect questions-hero-0/option-0-1 == 0; expect questions-hero-0/option-0-0 == 1; down-part questions-hero-0/next; up-part questions-hero-0/next; smooth question-control 700 8; expect questions-hero-0/card == 1; click-part questions-hero-0/option-1-0; click-part questions-hero-0/option-1-2; expect questions-hero-0/option-1-0 == 1; expect questions-hero-0/option-1-2 == 1; click-part questions-hero-0/back; wait 400; expect questions-hero-0/option-0-0 == 1; click-part questions-hero-0/forward; wait 400; click-part questions-hero-0/skip; wait 400; expect questions-hero-0/card == 2; expect questions-hero-0/next == 1; key 2; expect questions-hero-0/option-2-1 == 1; key left; wait 400; expect questions-hero-0/option-1-0 == 0; key right; wait 400; down-part questions-hero-0/note-2; up-part questions-hero-0/note-2; type ask me first; expect questions-hero-0/note-2 == 12; key enter; wait 400; expect questions-hero-0/card absent; expect questions-hero-0-answers/trigger == 0; contracts".into(),
    ));
    // Na conversa: o agente pergunta, e só responde com as respostas.
    list.push(scenario(
        "ai-agent-questions", "AI Agent", "dark", None, None,
        "click-part agent-start/item-1; wait 3500; expect agent-0-questions/card == 0; down-part agent-0-questions/note-0; up-part agent-0-questions/note-0; type only the login page and the way back from it; key enter; wait 400; expect agent-0-questions/card == 1; type and errors; expect agent-0-questions/note-1 == 10; expect agent-0-questions/note-0 absent; key enter; wait 400; wait 400; click-part agent-0-questions/skip; wait 4000; expect agent-0-questions/card absent; expect agent-0-text/text > 120; contracts".into(),
    ));
    // Gerar de novo cria outra versão; as setas voltam à primeira, inteira.
    list.push(scenario(
        "ai-versions", "Answer Versions", "light", None, None,
        "expect answer-versions-hero/current == 0; expect answer-versions-hero/back absent; click-part answer-versions-hero/regenerate; smooth answer-control 3000 8; expect answer-versions-hero/current == 1; expect answer-version-1/text > 100; click-part answer-versions-hero/back; wait 400; expect answer-versions-hero/current == 0; expect answer-version-0/text > 60; click-part answer-versions-hero/forward; wait 400; expect answer-versions-hero/current == 1; click-part answer-versions-hero/copy; contracts".into(),
    ));
    // Abrir uma dobra mostra as linhas; aceitar tira os botões.
    list.push(scenario(
        "ai-diff", "Code Diff", "dark", None, None,
        "expect code-diff-hero/diff > 10; expect code-diff-hero/fold-7 == 4; expect code-diff-hero/diff == 32; click-part code-diff-hero/fold-7; wait 500; expect code-diff-hero/fold-7 absent; expect code-diff-hero/diff == 35; click-part code-diff-hero/copy; contracts".into(),
    ));
    list.push(scenario(
        "ai-diff-decide",
        "Code Diff",
        "light",
        Some("Accept or reject"),
        None,
        "click-part code-diff-decide/accept; expect code-diff-decide/reject absent; expect code-diff-decide/decided == 1; contracts"
            .into(),
    ));
    // O cartão abre o painel e o fecha, a vista troca, e a conversa cede o lugar sem
    // salto.
    list.push(scenario(
        "ai-artifact", "Artifact", "light", None, None,
        "expect artifact-hero/split == 0; expect artifact-hero-panel/panel absent; down-part artifact-hero-card/card; up-part artifact-hero-card/card; expect artifact-hero/split < 1; wait 600; expect artifact-hero/split == 1; expect artifact-hero-card/card == 1; click-part artifact-hero-panel/close; wait 600; expect artifact-hero/split == 0; expect artifact-hero-panel/panel absent; contracts".into(),
    ));
    // Na conversa: o documento pronto se abre sozinho; e a resposta gerada de novo.
    list.push(scenario(
        "ai-agent-artifact", "AI Agent", "dark", None, None,
        "click-part agent-start/item-2; wait 6000; expect agent-split/split == 1; expect agent-0-overview/card == 1; click-part agent-overview/close; wait 600; expect agent-split/split == 0; contracts".into(),
    ));
    list.push(scenario(
        "ai-agent-again", "AI Agent", "light", None, None,
        "click-part agent-start/item-0; wait 12000; click-part agent-0-confirm/approve; wait 9000; expect agent-0-changes/diff == 5; click-part agent-0-versions/regenerate; wait 3000; expect agent-0-versions/current == 1; click-part agent-0-versions/back; wait 400; expect agent-0-versions/current == 0; expect agent-0-text/text > 200; contracts".into(),
    ));
    // Respondido, o pedido vira uma linha.
    list.push(scenario(
        "ai-confirmation", "Confirmation", "light", None, None,
        "click-part confirmation-hero/always; wait 100; expect confirmation-hero/approve absent; expect confirmation-hero/deny absent; contracts".into(),
    ));
    list.push(scenario(
        "ai-confirmation-drop",
        "Confirmation",
        "dark",
        Some("Destructive"),
        None,
        "click-part confirmation-drop/deny; click-part confirmation-drop/approve; contracts".into(),
    ));
    list.push(scenario(
        "ai-suggestions",
        "Suggestions",
        "dark",
        None,
        None,
        "click-part suggestions-hero/item-1; contracts".into(),
    ));
    list.push(scenario(
        "ai-checkpoint",
        "Checkpoint",
        "light",
        None,
        None,
        "click-part checkpoint-before/restore; expect checkpoint-now/restore absent; contracts"
            .into(),
    ));
    list.push(scenario(
        "ai-file-tree", "File Tree", "dark", None, None,
        "expect file-tree-hero/src == 1; click-part file-tree-hero/src/app.rs; click-part file-tree-hero/src; wait 300; expect file-tree-hero/src == 0; expect file-tree-hero/src/app.rs absent; click-part file-tree-hero/tests; wait 300; expect file-tree-hero/tests == 1; expect file-tree-hero/tests/settings.rs present; contracts".into(),
    ));
    // A fluidez: em todo quadro, nada do que cresce ou é empurrado dá tranco (a 60
    // quadros por segundo). Antes, cada linha nova saltava 22 a 48 px, e responder
    // ao pedido, 71. O fechar do coss (155 px em 200 ms) muda até 12 por quadro.
    list.push(scenario(
        "ai-smooth-text",
        "Streaming Text",
        "light",
        None,
        None,
        "smooth streaming-text 8000 8; contracts".into(),
    ));
    list.push(scenario(
        "ai-smooth-reasoning",
        "Reasoning",
        "dark",
        None,
        None,
        "smooth streaming-text,trace-trigger 8000 8; contracts".into(),
    ));
    list.push(scenario(
        "ai-smooth-terminal",
        "Terminal",
        "light",
        None,
        None,
        "smooth code-block 6000 8; expect terminal-hero-block/code == 0; wheel-part terminal-hero-block/code 60; wait 400; expect terminal-hero-block/code > 20; contracts".into(),
    ));
    // Rolar para cima enquanto a saída chega: um entalhe da roda basta para parar de
    // acompanhar, e ela não puxa a pessoa de volta.
    list.push(scenario(
        "ai-follow", "Terminal", "dark", None, None,
        "wait 3800; expect terminal-hero-block/code == 0; notch-part terminal-hero-block/code 0.5 0.6 1; wait 300; expect terminal-hero-block/code > 20; wait 3000; expect terminal-hero-block/code > 40; contracts".into(),
    ));
    // A conversa começa a rolar quando o que já desliza encosta embaixo: o que está
    // em cima sai do zero para o passo dele, até 10 px.
    list.push(scenario(
        "ai-smooth-agent", "AI Agent", "dark", None, None,
        "click-part agent-start/item-0; smooth streaming-text,trace-trigger,code-block,confirmation-card,confirmation-button,suggestion,agent-status 12000 13; click-part agent-0-confirm/approve; smooth streaming-text,trace-trigger,code-block,confirmation-card,confirmation-button,suggestion,agent-status 9000 12; contracts".into(),
    ));
    // O conjunto com falha nasce aberto.
    list.push(scenario(
        "ai-tests", "Test Results", "light", None, None,
        "expect test-results-hero-suite-0/trigger == 1; expect test-results-hero-suite-1/trigger == 0; click-part test-results-hero-suite-1/trigger; wait 300; expect test-results-hero-suite-1/trigger == 1; contracts".into(),
    ));
    list.push(scenario(
        "ai-stack", "Stack Trace", "dark", None, None,
        "expect stack-trace-hero/toggle == 0; click-part stack-trace-hero/toggle; expect stack-trace-hero/toggle == 1; contracts".into(),
    ));
    // A conversa inteira: pedir, pensar, perguntar, rodar e responder.
    list.push(scenario(
        "ai-agent", "AI Agent", "light", None, None,
        "click-part agent-start/item-0; wait 300; expect agent-start/item-0 absent; wait 1500; expect agent-0-reasoning/trigger == 1; wait 10000; expect agent-0-reasoning/trigger == 0; expect agent-0-confirm/approve present; click-part agent-0-confirm/approve; wait 1000; expect agent-0-confirm/approve absent; expect agent-0-terminal/code present; wait 8000; expect agent-0-text/text > 200; expect agent-0-sources/trigger == 0; expect agent-next-1/item-0 present; contracts".into(),
    ));
    list.push(scenario(
        "ai-agent-deny", "AI Agent", "dark", None, None,
        "click-part agent-start/item-0; wait 12000; click-part agent-0-confirm/deny; wait 5000; expect agent-0-terminal/code absent; expect agent-0-text/text > 100; contracts".into(),
    ));
    // O rosto muda de humor quando pedem (as voltas e os saltos, nos testes do
    // módulo).
    list.push(scenario(
        "ai-bot",
        "Agent Bot",
        "light",
        None,
        None,
        "expect agent-bot-hero/bot == 0; click-part agent-bot-mood/thinking; expect agent-bot-hero/bot == 2; click-part agent-bot-mood/happy; expect agent-bot-hero/bot == 5; expect agent-bot-mood/thinking == 0; wait 1500; click-part agent-bot-mood/asleep; expect agent-bot-hero/bot == 9; contracts"
            .into(),
    ));
    // Ditar ao vivo: o texto aparece enquanto se fala, a linha se abre e se fecha
    // sem trocar de lugar, e nada dá tranco, nem quando o campo ganha uma linha.
    list.push(scenario(
        "ai-dictation", "Dictation", "dark", None, None,
        "expect dictation-start/toggle == 0; expect dictation-bar/bar == 0; click-part dictation-start/toggle; smooth composer-voice,live-transcript 4600 6; expect dictation-bar/bar == 1; expect-any live-transcript > 60; click-part dictation-bar/done; smooth composer-voice,live-transcript 1500 6; expect dictation-bar/bar == 0; expect kind:live-transcript:0 absent; expect dictation-start/toggle == 0; contracts".into(),
    ));
    // Cancelar logo depois de abrir; sem texto ao vivo, as palavras entram depois da
    // espera; e Esc e Enter com o foco na faixa.
    list.push(scenario(
        "ai-dictation-after", "Dictation", "light", Some("Without live text"), None,
        "click-part after-start/toggle; wait 200; expect after-bar/bar < 1; click-part after-bar/cancel; wait 500; expect after-bar/bar == 0; click-part after-start/toggle; wait 3000; expect kind:live-transcript:0 absent; click-part after-bar/done; wait 1400; expect kind:live-transcript:0 present; expect after-bar/done absent; smooth composer-voice,live-transcript 1500 6; expect kind:live-transcript:0 absent; expect after-bar/bar == 0; click-part after-start/toggle; wait 600; key escape; wait 500; expect after-bar/bar == 0; click-part after-start/toggle; wait 1500; key enter; wait 300; expect after-bar/done absent; expect after-bar/bar == 1; contracts".into(),
    ));
    // Falar com a conversa: a fala vira mensagem, o agente responde, desligar
    // devolve os botões.
    list.push(scenario(
        "ai-thread-call", "AI Agent", "dark", None, None,
        "expect agent-voice/bar == 0; click-part agent-talk/button; wait 500; expect agent-voice/bar == 1; click-part agent-voice/mute; expect agent-voice/mute == 1; click-part agent-voice/mute; smooth voice-caption,composer-voice 3000 2; expect agent-caption/caption > 5; expect agent-0-text/text > 20; wait 2200; expect agent-1-said/text > 5; expect agent-caption/caption == 0; smooth live-transcript,composer-voice 2500 14; expect agent-1-said/text > 50; wait 3500; expect agent-1-start/text > 20; expect agent-caption/caption > 5; expect agent-1-reasoning/trigger absent; wait 5500; expect agent-1-reasoning/trigger present; down-part agent-voice/end; up-part agent-voice/end; smooth composer-voice 700 2; expect agent-voice/bar == 0; expect agent-1-said/text > 50; contracts".into(),
    ));
    // O pedido no meio da chamada: o agente pergunta, a pessoa diz que sim, e ele faz.
    list.push(scenario(
        "ai-call-yes", "AI Agent", "light", None, None,
        "click-part agent-talk/button; wait 27000; expect agent-1-confirm/approve present; wait 4500; expect agent-1-yes-said/text > 10; expect agent-1-confirm/approve absent; expect agent-1-terminal/code present; wait 14000; expect agent-1-text/text > 90; expect agent-2-said/text > 20; wait 6000; expect agent-2-text/text > 20; contracts".into(),
    ));
    // A chamada anda sozinha; os botões não saem do lugar com a legenda; desligar e
    // ligar de novo.
    list.push(scenario(
        "ai-call", "Voice Call", "light", Some("On a screen of its own"), None,
        "expect voice-call-hero-orb/orb == 0; wait 2500; expect voice-call-hero-orb/orb == 3; smooth voice-control,voice-orb 9000 0.5; expect voice-call-hero/mute == 0; click-part voice-call-hero/mute; expect voice-call-hero/mute == 1; click-part voice-call-hero/end; wait 300; expect voice-call-hero-orb/orb == 5; expect voice-call-hero/mute absent; click-part voice-call-hero/restart; wait 300; expect voice-call-hero-orb/orb == 0; expect voice-call-hero/mute present; contracts".into(),
    ));
    list.push(scenario(
        "ai-call-bar", "Voice Call", "dark", Some("In one line"), None,
        "wait 2500; expect voice-call-bar-wave/wave == 1; click-part voice-call-bar/mute; expect voice-call-bar/mute == 1; down-part voice-call-bar/end; up-part voice-call-bar/end; wait 100; expect voice-call-bar/end absent; expect voice-call-bar/mute absent; down-part voice-call-bar/restart; up-part voice-call-bar/restart; expect voice-call-bar/end present; contracts".into(),
    ));
    // Ouvir uma voz não a escolhe.
    list.push(scenario(
        "ai-voices", "Voice Selector", "light", None, None,
        "expect voice-selector-hero-iris-preview/button == 0; click-part voice-selector-hero-iris-preview/button; wait 100; expect voice-selector-hero-iris-preview/button == 1; expect voice-selector-hero-iris-face/bot == 4; expect voice-selector-hero-nova/chosen == 1; expect voice-selector-hero-iris/chosen == 0; click-part voice-selector-hero-iris-preview/button; wait 100; expect voice-selector-hero-iris-preview/button == 0; contracts".into(),
    ));
    list.push(scenario(
        "ai-transcript",
        "Transcript",
        "dark",
        None,
        None,
        "wait 500; expect transcript-hero/seek-2 == 0; click-part transcript-hero/seek-2; wait 100; expect transcript-hero/seek-2 == 1; expect transcript-hero/seek-3 == 0; contracts".into(),
    ));
    // Painéis redimensionáveis: arrastar até os limites, desfazer com Esc, dois
    // cliques, o teclado, recolher e abrir, e um grupo dentro do outro.
    list.push(scenario(
        "resizable-drag", "Resizable", "light", Some("Fixed and elastic"), None,
        "expect resizable-fixed/panel-0 == 160; drag-part resizable-fixed/handle-0 0.5 5.5; expect resizable-fixed/panel-0 == 205; expect resizable-fixed/panel-2 == 140; drag-part resizable-fixed/handle-0 0.5 20.5; expect resizable-fixed/panel-0 == 240; down-part resizable-fixed/handle-0; origin-part resizable-fixed/panel-0; move 170 100; expect resizable-fixed/panel-0 < 200; key escape; expect resizable-fixed/panel-0 == 240; up 170 100; expect resizable-fixed/panel-0 == 240; drag-part resizable-fixed/handle-0 0.5 -40; expect resizable-fixed/panel-0 == 120; key right; expect resizable-fixed/panel-0 == 130; key shift-right; expect resizable-fixed/panel-0 == 180; key end; expect resizable-fixed/panel-0 == 240; key home; expect resizable-fixed/panel-0 == 120; drag-part resizable-fixed/handle-1 0.5 -4.5; expect resizable-fixed/panel-2 == 185; expect resizable-fixed/panel-0 == 120; double-click-part resizable-fixed/handle-0; expect resizable-fixed/panel-0 == 160; expect resizable-fixed/panel-2 == 185; contracts".into(),
    ));
    list.push(scenario(
        "resizable-collapse", "Resizable", "dark", Some("Collapsible"), None,
        "expect resizable-collapse/panel-0 == 180; drag-part resizable-collapse/handle-0 0.5 -6; expect resizable-collapse/panel-0 == 140; drag-part resizable-collapse/handle-0 0.5 -8; expect resizable-collapse/panel-0 == 48; drag-part resizable-collapse/handle-0 0.5 12.5; expect resizable-collapse/panel-0 == 156; key enter; expect resizable-collapse/panel-0 == 48; key enter; expect resizable-collapse/panel-0 == 156; contracts".into(),
    ));
    list.push(scenario(
        "resizable-nested", "Resizable", "dark", None, None,
        "drag-part resizable-inner/handle-0 0.5 5.5 y; expect resizable-inner/panel-0 > 145; key down; expect resizable-inner/panel-0 > 155; drag-part resizable-outer/handle-0 0.5 -4.5; expect resizable-outer/panel-0 < 310; expect resizable-inner/panel-0 > 155; contracts".into(),
    ));
    // As abas em pasta: a seta anda e some na ponta, também sob o ponteiro; o
    // teclado leva a aba para fora do desbotado.
    list.push(scenario(
        "folder-tabs-arrows", "Folder Tabs", "dark", None, None,
        "expect folder-tabs/previous absent; expect folder-tabs/next == 1; click-part folder-tabs/next; wait 500; expect folder-tabs/list > 200; expect folder-tabs/previous == 1; click-part folder-tabs/previous; wait 500; expect folder-tabs/list == 0; expect folder-tabs/previous absent; expect folder-tabs/tab-0 == 1; click-part folder-tabs/tab-3; wait 200; expect folder-tabs/tab-3 == 1; contracts".into(),
    ));
    list.push(scenario(
        "folder-tabs-keys", "Folder Tabs", "light", None, None,
        "click-part folder-tabs/tab-3; key right; wait 500; expect folder-tabs/tab-4 == 1; expect folder-tabs/list > 20; key end; wait 500; expect folder-tabs/tab-8 == 1; expect folder-tabs/next absent; key right; wait 500; expect folder-tabs/tab-0 == 1; expect folder-tabs/list == 0; contracts".into(),
    ));
    // Arrastar: na faixa, pelo teclado e para a outra faixa.
    list.push(scenario(
        "folder-tabs-reorder", "Folder Tabs", "dark", Some("Reorder"), None,
        "expect folder-tabs-reorder/tab-0 == 1; drag-part folder-tabs-reorder/tab-0 0.2 1.2; wait 400; expect folder-tabs-reorder/tab-1 == 1; key ctrl-shift-pagedown; wait 400; expect folder-tabs-reorder/tab-2 == 1; key ctrl-shift-pageup; key ctrl-shift-pageup; wait 400; expect folder-tabs-reorder/tab-0 == 1; contracts".into(),
    ));
    list.push(scenario(
        "folder-tabs-between", "Folder Tabs", "light", Some("Drag out and between tabs"), None,
        "expect folder-tabs-second/tab-2 absent; down-part folder-tabs-first/tab-1 0.5 0.5; up-part folder-tabs-second/tab-1 0.9 0.5; wait 500; expect folder-tabs-second/tab-2 present; expect folder-tabs-first/tab-3 absent; expect folder-tabs-first/card absent; contracts".into(),
    ));
    // As abas de páginas: abrir, fechar, abrir outra e arrastar.
    list.push(scenario(
        "page-tabs", "Page Tabs", "dark", None, None,
        "expect page-tabs/tab-0 == 1; click-part page-tabs/tab-1 0.4 0.5; expect page-tabs/tab-1 == 1; drag-part page-tabs/tab-1 0.4 1.2; wait 300; expect page-tabs/tab-2 == 1; click-part page-tabs/tab-2 0.91 0.5; wait 200; expect page-tabs/tab-2 absent; expect page-tabs/tab-1 == 1; contracts".into(),
    ));
    list.push(scenario(
        "page-tabs-many", "Page Tabs", "light", Some("Many pages"), None,
        "click-part page-tabs-many/next; wait 500; expect page-tabs-many/list > 100; click-part page-tabs-many/tab-5 0.3 0.5; key right; wait 500; expect page-tabs-many/tab-6 == 1; contracts".into(),
    ));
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
    // Regra do espaço da barra (`coss_gpui::bar_space`): o ponteiro passa
    // por cada linha de cada lista rolável e nenhum destaque (hover, seleção,
    // foco) entra no espaço da barra. A regra também roda depois de todo
    // passo de todo roteiro; estes garantem o hover em cada linha.
    for (name, page, anchor, script) in [
        (
            "bar-item-list",
            "Item List",
            None,
            "bar-sweep item-list-uniform/scroll-viewport",
        ),
        (
            "bar-sortable-list",
            "Sortable List",
            Some("Ten thousand rows"),
            "bar-sweep sortable-long/scroll-viewport",
        ),
        (
            "bar-data-table",
            "Data Table",
            None,
            "bar-sweep data-table-area/scroll-viewport",
        ),
        (
            "bar-item-list-variable",
            "Item List",
            Some("Rows of different heights"),
            "bar-sweep item-list-sections/scroll-viewport",
        ),
        (
            "bar-search-results",
            "Search Results",
            None,
            "click-part team-search-toggle; wait 300; type lunch; wait 300; until search-header; wait 600; expect team-results == 0; bar-sweep kind:search-list; key down; key down; wait 200",
        ),
        (
            "bar-chat-attachments",
            "Chat Attachments",
            Some("Many files"),
            "bar-sweep attachments-many-scroll/scroll-viewport",
        ),
        (
            "bar-composer-mentions",
            "Chat Composer",
            Some("Mentions"),
            "click-part demo-mentions-frame 0.5 0.5; type @; wait 300; bar-sweep kind:composer-item:0; key down; key down; wait 200",
        ),
        (
            "bar-scroll-area",
            "Scroll Area",
            None,
            "bar-sweep scroll-hero-area/scroll-viewport",
        ),
        (
            "bar-chat-history",
            "Chat History",
            None,
            "wheel 700 200 -300; wait 300; bar-sweep kind:conversation",
        ),
    ] {
        list.push(scenario(name, page, "dark", anchor, None, script.into()));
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
