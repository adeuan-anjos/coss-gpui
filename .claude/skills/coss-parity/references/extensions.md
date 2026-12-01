# Extensões e portão de comportamento

Regras da skill `coss-parity` para o que não existe no coss ui e para o
portão de comportamento. Por que cada uma existe: [gates.md](gates.md).

O `pixels` só compara o que tem original no site. Extensão (o que não existe no
coss.com: anexos do chat, `ChatHistory`) e comportamento passam pelo portão
(`docs/src/gate.rs`, `tools/dev.ps1 quick`/`full`). Antes de escrever uma extensão:
regras com números na página ("Layout rules") e em `docs/src/contracts.rs`, cada
parte marcada com `coss_gpui::probe::here`, contrato que reprova o defeito, roteiro
com o gesto e o estado esperado. Downloads (fontes, ferramentas) só com
autorização do usuário: informe arquivo, origem e tamanho.

Regras do portão (decisões de 29 e 30/11/2026; por que cada uma existe em
[gates.md](gates.md)):

1. **Comportamento também se porta do fonte**: cada tratador e efeito do `.tsx`
   (`onClick`, `scrollIntoView`, `setTimeout`, foco) vira código; sem original,
   a regra com números vem antes.
2. **Toda parte com gesto é marcada** (`probe::here_interactive`) junto do
   tratador; sem tratador, nada de aparência clicável (nada de `on_click(|_, _, _| {})`).
3. **O portão decide o que exercitar**: cobertura de todo tipo de parte com gesto,
   gesto sem efeito reprova, rolagem que salta reprova.
4. **Uma suíte só** (`script::CONVERSATION_SUITE`) para a página de referência e
   para o app (`scripts/frontend.ps1` no Zapzap). Integração nova passa na suíte,
   não copia a página de exemplo. Toda peça que o app precisa tem roteiro.
5. **Controle positivo**: ao criar ou mudar uma regra do portão, reintroduza o
   defeito, confira que ela reprova, desfaça.
6. **Auditoria Neon + Astra** (`consultar-modelos`, `--task adversaria`) ao
   terminar uma extensão ou integração; cada achado conferido no código. Sem cota de
   um deles, outro modelo de outra família, dito ao usuário.
7. **Interação de verdade, quadro a quadro**: arrastar a barra até o alto, o meio
   e o fim (`drag-thumb`), rolar rápido (`fling`), soltar sem mexer na tela.
8. **Tempo para a pessoa acompanhar**: duração mínima de animação (`click-glide … MIN`)
   e tempo de destaque (`dwell`).
9. **Dados de exemplo completos**: cada estado do componente aparece neles.
10. **O ponteiro só não muda caixa nenhuma** (`hover-part`, `hover-all`).
11. **Abrir e cancelar não desloca nada** (`rigid`/`end-rigid`).
12. **Cópia tem o conteúdo da origem** (`reply-check`); o corpo vem da mesma função
    nos dois lugares, com ids próprios.
13. **Centralização medida na tinta** (`ink`, `ink-center`), na janela real.
14. **A suíte roda em toda forma** que o app desenha (grupo e conversa individual);
    temporizadores do app de exemplo ficam desligados nos roteiros.
15. **Esperar pela condição, não pelo relógio**; a observação que é a garantia não encolhe.
16. **Toda a lógica roda sem janela** (`coss_gpui::headless`); a janela real fica
    com a tinta e os pixels contra o site. Animação lê a hora por
    `coss_gpui::clock::instant()`/`since()`, nunca `Instant::now()`; configuração
    de página por `coss_gpui::script::var`. Roteiro novo: na lista de `gate.rs` e
    com entrada em `tools/gate/map.json`.
