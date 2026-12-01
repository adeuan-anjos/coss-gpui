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

import { generatedPages } from './pages.mjs';

const HAND = {
  progress: {
    url: 'https://coss.com/ui/docs/components/progress',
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
    url: 'https://coss.com/ui/docs/components/slider',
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
    url: 'https://coss.com/ui/chat',
    // A 1440 px os blocos da grade têm 434,664 px; o GPUI arredonda medidas
    // escritas ao pixel do dispositivo (434,5) e um texto que cabia por 0,1 px
    // quebra em outro lugar. A 1414 px (grade de 1302 px, abaixo do limite de
    // 1416 px do `container`) cada bloco tem 434 px inteiros (`Preview::width`).
    width: 1414,
    page: 'Chat',
    module: 'docs/src/pages/chat.rs',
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

export const PAGES = { ...generatedPages(), ...HAND };
