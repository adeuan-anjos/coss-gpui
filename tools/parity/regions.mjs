// Onde cada exemplo da documentação está no site do coss, para a comparação
// de pixels (`inkdiff.mjs`). Por página: a URL do original, o nome da página
// na documentação (`COSS_DOCS_PAGE`) e os trechos comparados:
//
// - `id`: a caixa do nosso lado (`script::measured`, gravada em `.bounds`);
// - `reveal`: o exemplo que a documentação rola até o topo (padrão: `id`);
// - `root`: o elemento do site (seletor CSS); os alvos de interação são
//   procurados dentro dele;
// - `rect` (opcional): expressão JavaScript com a caixa do trecho, quando ele
//   junta mais de um elemento;
// - `inflate` (opcional): px somados em volta da caixa, nos dois lados, para
//   o que o exemplo desenha para fora dela (o polegar do Slider passa 6 px do
//   trilho de 4 px; fora da caixa, o repouso não é comparado);
// - `settle` (opcional): ms de espera antes de cada estado, nos dois lados,
//   para um exemplo que muda sozinho chegar ao fim (o `p-progress-1` sobe ao
//   acaso a cada segundo até 100).
//
// Páginas sem entrada aqui vêm de `pages.mjs` (par de cada exemplo pela ordem
// e pelos títulos do `.mdx`); uma entrada aqui substitui a gerada.
//
// O site é medido a 1440 × 900, como a janela da documentação (ou na largura
// `width` da página, quando a grade do site daria caixas fracionárias).

const FEATURE = (n) =>
  `section[aria-labelledby=chat-features] article:nth-of-type(${n}) [data-slot=card-panel] > *`;

/// O exemplo (filho do `[data-slot=preview]`) que tem o polegar com o nome dado.
const SLIDER = (label) => `[data-slot=preview] > div:has(input[aria-label="${label}"])`;

import { generatedPages, SITE } from './pages.mjs';

const HAND = {
  progress: {
    url: `${SITE}/docs/components/progress`,
    page: 'Progress',
    module: 'docs/src/pages/progress.rs',
    regions: [
      // 20 + ~12,5 por segundo, ao acaso: em 15 s está em 100 (a soma de 14
      // sorteios passa de 80 com certeza prática) dos dois lados.
      { id: 'progress-hero', root: '[data-slot=progress][aria-label="Loading progress"]', settle: 15000 },
      { id: 'progress-label-value', root: '[data-slot=progress][aria-valuemax="100"]:has([data-slot=progress-label])' },
      { id: 'progress-formatted', root: '[data-slot=progress][aria-valuemax="512"]' },
    ],
  },
  slider: {
    url: `${SITE}/docs/components/slider`,
    page: 'Slider',
    module: 'docs/src/pages/slider.rs',
    regions: [
      { id: 'slider-hero', root: SLIDER('Value'), inflate: 8 },
      { id: 'slider-label-value', root: '[data-slot=preview] > [data-slot=field]', inflate: 8 },
      { id: 'slider-disabled', root: '[data-slot=preview] > [role=group][data-disabled]', inflate: 8 },
      { id: 'slider-reference', root: SLIDER('Storage size in GB'), inflate: 8 },
      { id: 'slider-ticks', root: SLIDER('Value selector'), inflate: 8 },
    ],
  },
  chat: {
    url: `${SITE}/chat`,
    // A 1440 px os blocos da grade têm 434,664 px; o GPUI arredonda medidas
    // escritas ao pixel do dispositivo (434,5) e um texto que cabia por 0,1 px
    // quebra em outro lugar. A 1414 px (grade de 1302 px, abaixo do limite de
    // 1416 px do `container`) cada bloco tem 434 px inteiros (`Preview::width`).
    width: 1414,
    page: 'Chat',
    module: 'docs/src/pages/chat.rs',
    // A prévia do topo digita sozinha (`use-chat-preview-playback`, não
    // portado): focar o campo dela chama `stopPlayback`; sem isso, o que se
    // mede depende do relógio da extração.
    prepare: `(() => {
      const s = document.querySelector('section[aria-label="Live chat preview"]');
      const input = s?.querySelector('[contenteditable], textarea, input');
      if (input) { input.focus(); input.blur(); }
      return !!input;
    })()`,
    regions: [
      { id: 'chat-hero', root: 'div.mx-auto.w-full.max-w-md' },
      { id: 'tile-Replies', reveal: 'chat-feature-replies', root: FEATURE(1) },
      { id: 'tile-Reactions', reveal: 'chat-feature-reactions', root: FEATURE(2) },
      { id: 'tile-Mentions', reveal: 'chat-feature-mentions', root: FEATURE(3) },
      { id: 'tile-Delivery states', reveal: 'chat-feature-delivery', root: FEATURE(4) },
      { id: 'tile-Long messages', reveal: 'chat-feature-long', root: FEATURE(5) },
      {
        // O bloco é `-m-5 flex h-82`: a caixa com a margem negativa, nos dois lados.
        id: 'tile-Timeline-inner', reveal: 'chat-feature-timeline', root: FEATURE(6),
      },
      {
        // As abas (centradas) e a moldura `max-w-md` logo abaixo.
        // Os gatilhos da gaveta (abaixo da moldura) entram nos estados
        // `press-*-hover-*`; a documentação os desenha centrados na moldura,
        // na largura do `container` do site.
        id: 'chat-states', reveal: 'chat-states-section',
        root: 'section[aria-labelledby=chat-states]',
        rect: `(() => {
          const s = document.querySelector('section[aria-labelledby=chat-states]');
          const list = s.querySelector('[data-slot=tabs-list]').getBoundingClientRect();
          const frame = s.querySelector('div.w-full.max-w-md').getBoundingClientRect();
          return { x: frame.x, y: list.y, width: frame.width, height: frame.bottom - list.y };
        })()`,
      },
    ],
  },
};

/// A caixa sem a rotação de um exemplo que gira (o Spinner é o próprio `svg`
/// com `animate-spin`): o centro da caixa na tela não muda e o tamanho é o
/// do CSS. Sem isso, a caixa muda a cada quadro e o trecho "não para".
const UNROTATED = (root) => `(() => {
  const el = document.querySelectorAll('[data-slot=preview]')[${Number(root.split(':')[1])}]?.firstElementChild;
  const b = el.getBoundingClientRect();
  const cs = getComputedStyle(el);
  const w = parseFloat(cs.width), h = parseFloat(cs.height);
  return { x: b.x + b.width / 2 - w / 2, y: b.y + b.height / 2 - h / 2, width: w, height: h };
})()`;

const generated = generatedPages();
// O `p-skeleton-1` troca o skeleton pelo cartão depois de 3 a 4 s (ao
// acaso): os dois lados esperam o cartão. Sem isso, o site guardado já tinha
// o cartão e a documentação, logo depois do `reset`, ainda o skeleton.
if (generated.skeleton) {
  generated.skeleton.regions = generated.skeleton.regions.map((r) => (r.id === 'skeleton-hero' ? { ...r, settle: 4500 } : r));
}
/// A caixa que junta os elementos à vista de um exemplo sem um em volta deles.
const UNION = (root) => `(() => {
  const all = [...document.querySelectorAll('[data-slot=preview]')[${Number(root.split(':')[1])}].children]
    .filter((c) => c.getAttribute('aria-hidden') !== 'true' && !c.hasAttribute('data-base-ui-focus-guard'))
    .map((c) => c.getBoundingClientRect()).filter((b) => b.width > 1 && b.height > 1);
  const x = Math.min(...all.map((b) => b.x)), y = Math.min(...all.map((b) => b.y));
  return { x, y, width: Math.max(...all.map((b) => b.right)) - x, height: Math.max(...all.map((b) => b.bottom)) - y };
})()`;
// O `p-select-23` é o `SelectLabel` e o `SelectTrigger` soltos: só o rótulo, o
// primeiro, era medido.
if (generated.select) {
  generated.select.regions = generated.select.regions.map((r) => (r.id === 'select-with-label'
    ? { ...r, root: r.root.replace('preview:', 'previews:'), rect: UNION(r.root) } : r));
}
if (generated.spinner) {
  generated.spinner.regions = generated.spinner.regions.map((r) => ({ ...r, rect: UNROTATED(r.root) }));
}

export const PAGES = { ...generated, ...HAND };
