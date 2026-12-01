// Gates 1 e 4 de 28/11/2026: compara, pixel a pixel, cada exemplo da
// documentação com o mesmo trecho do site do coss, **em todos os estados**,
// sem escolher à mão o que medir.
//
//   node tools/parity/inkdiff.mjs chat [--theme dark|light] [--region id] [--rest-only] [--state REGEX] [--jobs N]
//
// Para cada exemplo de `regions.mjs`:
// 1. abre o site num Edge sem janela (`cdp.mjs`, `prefers-reduced-motion`),
//    rola até o elemento e lista **todos** os alvos de interação dentro dele:
//    elementos interativos (botão, link, campo, aba, `tabindex`) e os que têm
//    estilo de hover (`hover:`, `group/…`);
// 2. captura, com uma margem de 96 px em volta (popups que abrem para fora),
//    o repouso, o hover de cada alvo, o foco do teclado e o botão apertado de
//    cada alvo interativo, o clique nos que abrem algo ou recebem foco (popup,
//    aba, campo), o segundo clique neles (fecha o que abriu?) e o hover do
//    que o clique revelou (as opções do seletor);
//    nos trechos com animação em loop, 8 quadros do ciclo com o movimento
//    ligado (`FRAMES`);
// 3. faz o mesmo na documentação (`docs-server.mjs`: uma janela fora da tela
//    por trabalhador, que volta ao estado de abertura com `reset` a cada
//    estado), nas mesmas coordenadas relativas ao exemplo;
// 4. compara cada par (`inkdiff-core.mjs`) e grava em
//    `target/parity/inkdiff/<página>-<tema>/` as folhas (original | nosso |
//    marcado) e `report.md`. Sai com código 1 se houver achado, 2 se nada
//    foi comparado; um roteiro que falha interrompe tudo (sem capturas velhas).
//
// Cada estado roda num estado limpo dos dois lados (página recarregada no
// Edge, `reset` na documentação), então os estados são independentes e
// `--jobs N` (padrão 4) trabalhadores os dividem; o relatório sai na ordem
// de uma execução sequencial.

import { mkdirSync, writeFileSync, existsSync, rmSync, readdirSync, readFileSync } from 'node:fs';
import { join } from 'node:path';
import { setTimeout as sleep } from 'node:timers/promises';
import { launch } from './cdp.mjs';
import { openDocs } from './docs-server.mjs';
import { comparePool } from './compare-pool.mjs';
import { PAGES } from './regions.mjs';

const args = process.argv.slice(2);
const pageKey = args[0];
const option = (name, fallback) => {
  const ix = args.indexOf(name);
  return ix >= 0 ? args[ix + 1] : fallback;
};
const theme = option('--theme', 'dark');
const onlyRegion = option('--region', null);
const restOnly = args.includes('--rest-only');
// `--state REGEX`: só os estados cujo nome casa (o repouso sempre entra; os
// hovers revelados por um clique entram com o clique).
const onlyState = option('--state', null) && new RegExp(option('--state', null));
const wanted = (name) => !onlyState || name === 'rest' || onlyState.test(name);
const config = PAGES[pageKey];
if (!config) {
  console.error(`página desconhecida: ${pageKey} (opções: ${Object.keys(PAGES).join(', ')})`);
  process.exit(2);
}

const root = new URL('../..', import.meta.url).pathname.replace(/^\/([A-Za-z]:)/, '$1');
const parity = join(root, 'target', 'parity');
const outDir = join(parity, 'inkdiff', `${pageKey}-${theme}`);
rmSync(outDir, { recursive: true, force: true });
mkdirSync(outDir, { recursive: true });

/// Nome de arquivo a partir do id do trecho.
const slug = (id) => id.replace(/\s+/g, '_');

const HOVER_WAIT = 900;   // atraso dos tooltips (600 ms no Base UI) e folga
const PRESS_WAIT = 600;

/// O elemento do trecho no site: um seletor CSS, ou `preview:N` (o exemplo
/// dentro do N-ésimo `[data-slot=preview]` da página, das páginas geradas por
/// `pages.mjs`).
const PICK = (sel) => {
  const n = /^preview:(\d+)$/.exec(sel);
  return n
    ? `document.querySelectorAll('[data-slot=preview]')[${n[1]}]?.firstElementChild`
    : `document.querySelector(${JSON.stringify(sel)})`;
};

/// Caixa (na tela) do trecho comparado: a do elemento `root`, ou a de
/// `rect` (expressão JavaScript) quando o trecho junta mais de um elemento.
/// Dá `null` enquanto o elemento ainda não existe (a página monta depois de
/// carregar; com vários Edges ao mesmo tempo, demora mais).
/// Com `inflate`, a caixa cresce tanto em cada lado (o que o exemplo desenha
/// para fora dela, como o polegar do Slider).
const RECT = (region) => `(() => { try { const b = ${region.rect ?? `(() => { const r = ${PICK(region.root)}.getBoundingClientRect();
  return { x: r.x, y: r.y, width: r.width, height: r.height }; })()`}; const i = ${region.inflate ?? 0};
  return { x: b.x - i, y: b.y - i, width: b.width + 2 * i, height: b.height + 2 * i }; } catch { return null; } })()`;

/// `reset` da documentação, com a espera `settle` do trecho (o mesmo estado
/// final dos dois lados para um exemplo que muda sozinho).
const RESET = (region, reveal) => `reset ${reveal}${region.settle ? `; wait ${region.settle}` : ''}`;

/// Alvos de interação no trecho (coordenadas relativas a ele). `margin`
/// amplia a busca para fora do trecho e procura no documento inteiro: os
/// popups (seletor de reação, menus) ficam num portal fora do elemento.
const TARGETS = (region, margin = 0) => `(() => {
  const box = ${RECT(region)};
  const r = { x: box.x - ${margin}, y: box.y - ${margin}, right: box.x + box.width + ${margin}, bottom: box.y + box.height + ${margin} };
  const scope = ${margin} > 0 ? document : ${PICK(region.root)};
  const out = [];
  const seen = new Set();
  for (const el of scope.querySelectorAll('*')) {
    const cls = el.getAttribute('class') || '';
    const tag = el.tagName.toLowerCase();
    const role = el.getAttribute('role');
    const interactive = ['button', 'a', 'input', 'textarea', 'select'].includes(tag)
      || el.isContentEditable
      || ['button', 'tab', 'switch', 'checkbox', 'menuitem', 'menuitemcheckbox', 'menuitemradio', 'link', 'option', 'radio'].includes(role)
      || (el.hasAttribute('tabindex') && el.tabIndex >= 0);
    const hoverish = /(^|\\s)\\S*hover:/.test(cls) || /(^|\\s)group\\/\\S+/.test(cls);
    if (!interactive && !hoverish) continue;
    // O campo nativo escondido do Base UI (clip-path: inset(50%), o
    // input type=range do polegar do Slider) recebe o foco, mas o
    // ponteiro acerta o elemento visível em volta dele: o alvo é esse.
    const hidden = tag === 'input' && /inset\\(50%\\)/.test(getComputedStyle(el).clipPath || '') && el.parentElement;
    const target = hidden ? el.parentElement : el;
    const b = target.getBoundingClientRect();
    if (b.width < 2 || b.height < 2) continue;
    const cs = getComputedStyle(target);
    if (cs.visibility === 'hidden' || cs.display === 'none') continue;
    const x = b.x + b.width / 2, y = b.y + b.height / 2;
    if (x < r.x || y < r.y || x > r.right || y > r.bottom) continue;
    const hit = document.elementFromPoint(x, y);
    if (!hit || !(hit === target || target.contains(hit))) continue;
    const key = Math.round(x / 3) + ':' + Math.round(y / 3);
    if (seen.has(key)) continue;
    seen.add(key);
    const press = interactive && (el.hasAttribute('aria-haspopup') || el.hasAttribute('aria-expanded')
      || role === 'tab' || tag === 'textarea' || tag === 'input' || el.isContentEditable
      || (el.dataset.slot || '').includes('trigger'));
    const label = (el.getAttribute('aria-label') || el.textContent || el.dataset.slot || tag)
      .replace(/\\s+/g, ' ').trim().slice(0, 40);
    out.push({ x: Math.round((x - box.x) * 2) / 2, y: Math.round((y - box.y) * 2) / 2, label, press,
      interactive, slot: el.dataset.slot || tag });
  }
  return out;
})()`;

/// A caixa só vale depois de parar de mudar: fontes carregadas depois da
/// página reorganizam o layout (a vitrine do chat desce 9 px quando a fonte
/// dos títulos chega). Mede até repetir por 600 ms.
async function stableRect(browser, region) {
  let previous = null;
  for (let i = 0; i < 100; i++) {
    const rect = await browser.eval(RECT(region));
    if (rect && rect.width > 0 && previous
      && ['x', 'y', 'width', 'height'].every((k) => Math.abs(rect[k] - previous[k]) < 0.01)) {
      return rect;
    }
    previous = rect && rect.width > 0 ? rect : null;
    await sleep(300);
  }
  throw new Error(`o trecho ${region.id} não apareceu ou não parou de mudar em 30 s no original`);
}

async function chromeRect(browser, region) {
  const rect = await stableRect(browser, region);
  await browser.eval(`window.scrollBy(0, ${rect.y + rect.height / 2 - 450})`);
  await sleep(400);
  return stableRect(browser, region);
}

const report = [`# Comparação de pixels: ${pageKey} (${theme})`, ''];
let total = 0;
/// Quadros de animação que o Edge não deixou congelar (contam como achado).
let uncontrolled = 0;
let compared = 0;

/// Margem capturada em volta do trecho: popups que abrem para fora dele
/// (tooltip acima de um bloco) entram na comparação. Fora do trecho só conta o
/// que mudou em relação ao repouso do mesmo lado (o fundo da página do site e
/// o da documentação são diferentes).
const MARGIN = 96;

// Animações em loop (`animate-skeleton`, pontos de "digitando"): com
// movimento reduzido elas param ou somem, e um quadro no meio do ciclo nunca
// era comparado (o brilho do Skeleton trocava os cantos do bloco e o gate não
// via). O trecho que tem alguma ganha FRAMES estados, em instantes fixos do
// ciclo mais longo, com o movimento ligado dos dois lados: no Edge, cada
// animação em loop é pausada naquele instante (`currentTime`); na
// documentação, o relógio das animações (`coss_gpui::clock`) é congelado no
// mesmo instante (`clock MS`).
const FRAMES = 8;
const LOOPS = (region) => `(() => {
  const root = ${PICK(region.root)};
  let longest = 0;
  for (const a of root ? document.getAnimations() : []) {
    const timing = a.effect?.getComputedTiming?.();
    const target = a.effect?.target;
    if (timing?.iterations === Infinity && target && root.contains(target)) {
      longest = Math.max(longest, Number(timing.duration) || 0);
    }
  }
  return longest;
})()`;
const SEEK = (ms) => `(() => {
  for (const a of document.getAnimations()) {
    if (a.effect?.getComputedTiming?.().iterations !== Infinity) continue;
    a.pause();
    a.currentTime = ${ms};
  }
  return new Promise((done) => requestAnimationFrame(() => requestAnimationFrame(() => done(true))));
})()`;
const VIEW = { width: config.width ?? 1440, height: config.height ?? 900 };
const DOCS = { width: 1440, height: 900 };

function margins(rect, view) {
  return {
    left: Math.max(0, Math.min(MARGIN, Math.floor(rect.x))),
    top: Math.max(0, Math.min(MARGIN, Math.floor(rect.y))),
    right: Math.max(0, Math.min(MARGIN, Math.floor(view.width - rect.x - rect.width))),
    bottom: Math.max(0, Math.min(MARGIN, Math.floor(view.height - rect.y - rect.height))),
  };
}

/// Os passos de um estado no Edge.
async function chromeSteps(browser, state, rect) {
  for (const [kind, t] of state.steps) {
    const at = t && { x: rect.x + t.x, y: rect.y + t.y };
    if (kind === 'move') await browser.mouse(at.x, at.y);
    else if (kind === 'click') { await browser.click(at.x, at.y); await sleep(PRESS_WAIT); }
    else if (kind === 'down') { await browser.mouse(at.x, at.y); await browser.mouse(at.x, at.y, 'mousePressed', 'left'); }
    else if (kind === 'focus') {
      // Foco do teclado no elemento (`:focus-visible`), sem clicar nele. Uma
      // tecla antes põe o Chrome no modo teclado: só `focusVisible: true`
      // não bastava para um botão (o chip de reação não abria a lista).
      await browser.key('Shift');
      await browser.eval(`(() => { const el = document.elementFromPoint(${at.x}, ${at.y});
        // O alvo de um campo nativo escondido (o polegar do Slider) é o elemento
        // visível em volta dele: o foco vai para o campo de dentro.
        const hidden = el && [...el.querySelectorAll('input')].find((i) => /inset\\(50%\\)/.test(getComputedStyle(i).clipPath || ''));
        const f = el && (el.closest('button,a,input,textarea,select,[tabindex],[contenteditable]:not([contenteditable=false])') ?? hidden);
        if (f) f.focus({ focusVisible: true }); })()`);
    }
  }
}

/// Os mesmos passos no roteiro da documentação, em coordenadas relativas ao
/// exemplo (`origin ID`, já definido).
function docsSteps(state, id, inflate = 0) {
  // Do lado do Edge as posições partem da caixa crescida por `inflate`.
  const at = (t) => `${t.x - inflate} ${t.y - inflate}`;
  return state.steps.map(([kind, t]) => {
    if (kind === 'move') return `move ${at(t)}`;
    if (kind === 'click') return `click ${at(t)}; wait ${PRESS_WAIT}`;
    if (kind === 'down') return `move ${at(t)}; down ${at(t)}`;
    // Foco do teclado: uma tecla põe a janela no modo teclado
    // (`focus-visible`) e `focus X Y` foca o elemento sem clicar, como o
    // `focus()` do lado do Edge.
    return `key shift; focus ${at(t)}`;
  }).join('; ');
}

// Trabalho dividido em unidades independentes, cada uma num estado limpo: o
// Edge recarrega a página e a documentação volta ao estado de abertura
// (`reset`, sem abrir outro processo). `--jobs N` trabalhadores (um Edge e
// uma janela da documentação cada) executam as unidades em paralelo; o
// relatório sai na mesma ordem de uma execução sequencial.
const JOBS = Math.max(1, Number(option('--jobs', 4)) || 1);
const HOVERS_PER_UNIT = 6;
const started = Date.now();
const elapsed = () => `${((Date.now() - started) / 1000).toFixed(0)} s`;

const regions = config.regions.filter((r) => !onlyRegion || r.id === onlyRegion);
compared = regions.length;
if (!compared) {
  console.error(`nenhum trecho comparado${onlyRegion ? ` (--region ${onlyRegion} não existe em regions.mjs)` : ''}`);
  process.exit(2);
}
const results = new Map();
const queue = [];
let finished = 0;
let scheduled = 0;
const schedule = (unit) => { queue.push(unit); scheduled++; };

for (const region of regions) {
  const tag = `ink-${pageKey}-${slug(region.id)}-${theme}`;
  // Capturas antigas deste trecho não podem ser comparadas por engano.
  for (const name of readdirSync(parity)) {
    if (name.startsWith(`${tag}-`)) rmSync(join(parity, name), { force: true });
  }
  results.set(region.id, { region, tag, states: [], shots: new Map(), docsBounds: new Map(), warnings: [] });
  schedule({ kind: 'base', region });
}

/// O Edge num estado limpo: a página recarregada e o trecho no meio da tela.
async function chromeFresh(worker, region) {
  await worker.browser.goto(config.url, worker.loaded ? 1500 : 2500);
  worker.loaded = true;
  // O CloudFront do coss.com recusa (403 "Request blocked") depois de muitas
  // cargas seguidas: sem isso, cada trecho esperaria 30 s e "não apareceria".
  const blocked = await worker.browser.eval(`/Request blocked|403 ERROR/.test(document.title + ' ' + (document.body?.innerText ?? '').slice(0, 400))`);
  if (blocked) throw new Error('SITE BLOQUEADO: o coss.com recusou o acesso (403, excesso de cargas). Espere ~1 h e rode de novo; não aumente --jobs');
  if (config.siteCount) {
    // O par de cada exemplo vem da ordem do `.mdx`: o site precisa ter os
    // mesmos exemplos (senão os pares estariam trocados).
    await stableRect(worker.browser, region);
    const count = await worker.browser.eval(`document.querySelectorAll('[data-slot=preview]').length`);
    if (count !== config.siteCount) {
      throw new Error(`o site de ${pageKey} tem ${count} exemplos e o .mdx local ${config.siteCount}: atualize a fonte (tools/dev.ps1 coss -Fetch) ou declare a página à mão em regions.mjs`);
    }
  }
  if (region.settle) await sleep(region.settle);
  const rect = await chromeRect(worker.browser, region);
  await worker.browser.eval(ISOLATE(region));
  return rect;
}

/// Esconde (`visibility: hidden`, sem mudar o layout) o resto da página em
/// volta do exemplo: na margem capturada só entram os popups. Sem isso, um
/// cartão vizinho que estica junto com o exemplo na grade do site (o
/// "Show more" das mensagens longas) virava achado. Os filhos diretos do
/// `body` (portais de tooltips, menus, avisos) continuam visíveis.
const ISOLATE = (region) => `(() => {
  // O cartão inteiro do exemplo (título e descrição embaixo) fica à vista.
  const root = ${PICK(region.root)};
  let el = root && (root.closest('article') ?? root);
  while (el && el.parentElement && el.parentElement !== document.body) {
    for (const sibling of el.parentElement.children) {
      if (sibling !== el) sibling.style.visibility = 'hidden';
    }
    el = el.parentElement;
  }
})()`;

/// Grava a captura do Edge de um estado.
async function chromeShot(worker, result, state, rect) {
  const { region } = result;
  const now = await worker.browser.eval(RECT(region));
  if (Math.abs(now.y - rect.y) > 0.01 || Math.abs(now.x - rect.x) > 0.01) {
    result.warnings.push({ state: state.name, text: `- aviso: ${region.id} ${state.name}: o original mudou de lugar durante o estado` });
  }
  if (result.rect && (Math.abs(rect.x - result.rect.x) > 0.01 || Math.abs(rect.y - result.rect.y) > 0.01)) {
    result.warnings.push({ state: state.name, text: `- aviso: ${region.id} ${state.name}: o original abriu em outro lugar (${rect.x}, ${rect.y}; repouso ${result.rect.x}, ${result.rect.y})` });
  }
  const m = margins(rect, VIEW);
  await worker.browser.shot(join(outDir, `${slug(region.id)}-${state.name}-chrome.png`),
    { x: rect.x - m.left, y: rect.y - m.top, width: rect.width + m.left + m.right, height: rect.height + m.top + m.bottom });
  result.shots.set(state.name, { rect: { ...rect }, m });
}

/// Guarda a caixa do exemplo em cada captura da documentação.
function keepDocs(result, shots) {
  for (const shot of shots) {
    const name = shot.name.slice(result.tag.length + 1);
    if (name.startsWith('check-')) { (result.checks ??= []).push(shot.path); continue; }
    const drawn = shot.bounds.get(result.region.id);
    if (!drawn) throw new Error(`a documentação não desenhou o trecho ${result.region.id} (${name})`);
    const i = result.region.inflate ?? 0;
    const box = { x: drawn.x - i, y: drawn.y - i, width: drawn.width + 2 * i, height: drawn.height + 2 * i };
    result.docsBounds.set(name, box);
  }
}

async function runUnit(worker, unit) {
  const result = results.get(unit.region.id);
  const { region, tag } = result;
  const id = region.id;
  const reveal = region.reveal ?? region.id;
  const { browser, docs } = worker;

  if (unit.kind === 'base') {
    const chrome = (async () => {
      const rect = await chromeFresh(worker, region);
      const targets = restOnly ? [] : await browser.eval(TARGETS(region));
      result.rect = { ...rect };
      result.targets = targets;
      const rest = { name: 'rest', steps: [], order: 0 };
      await sleep(300);
      await chromeShot(worker, result, rest, rect);
      let loop = 0;
      if (!restOnly) {
        await browser.motion(false);
        await sleep(300);
        loop = await browser.eval(LOOPS(region));
        await browser.motion(true);
      }
      return { rest, targets, loop };
    })();
    const ours = docs.run(`${RESET(region, reveal)}; origin ${id}; shot ${tag}-rest`);
    const [{ rest, targets, loop }, shots] = await Promise.all([chrome, ours]);
    keepDocs(result, shots);
    result.probe = result.docsBounds.get('rest');
    // Os estados, na ordem de uma execução sequencial.
    const states = [rest];
    targets.forEach((t, i) => states.push({ name: `hover-${i}`, target: t, steps: [['move', t]] }));
    targets.forEach((t, i) => { if (t.interactive) states.push({ name: `focus-${i}`, target: t, steps: [['focus', t]], reload: true }); });
    targets.forEach((t, i) => { if (t.interactive) states.push({ name: `down-${i}`, target: t, steps: [['down', t]], reload: true }); });
    targets.forEach((t, i) => { if (t.press) states.push({ name: `press-${i}`, target: t, steps: [['click', t]], reload: true, press: i }); });
    // O segundo clique no que o primeiro abriu (o gatilho de um popover fecha o
    // que está aberto): o seletor de reação fechava e abria de novo, e só um
    // clique por alvo nunca via isso.
    targets.forEach((t, i) => { if (t.press) states.push({ name: `press-${i}-again`, target: t, steps: [['click', t], ['click', t]], reload: true }); });
    // No meio de cada oitavo do ciclo (nenhum instante cai na volta ao começo).
    for (let k = 0; loop > 0 && k < FRAMES; k++) {
      states.push({ name: `frame-${k}`, steps: [], frame: true, at: Math.round((loop * (k + 0.5)) / FRAMES) });
    }
    for (let k = states.length - 1; k >= 0; k--) if (!wanted(states[k].name)) states.splice(k, 1);
    states.forEach((s, k) => { s.order = k; });
    result.states = states;
    const hovers = states.filter((s) => !s.reload && !s.frame && s.name !== 'rest');
    for (let k = 0; k < hovers.length; k += HOVERS_PER_UNIT) {
      schedule({ kind: 'hovers', region, states: hovers.slice(k, k + HOVERS_PER_UNIT) });
    }
    for (const state of states.filter((s) => s.reload)) schedule({ kind: 'state', region, state });
    const frames = states.filter((s) => s.frame);
    if (frames.length) schedule({ kind: 'frames', region, states: frames });
    return;
  }

  if (unit.kind === 'frames') {
    const chrome = (async () => {
      await chromeFresh(worker, region);
      const rect = await stableRect(browser, region);
      await browser.motion(false);
      await sleep(300);
      for (const state of unit.states) {
        await browser.eval(SEEK(state.at));
        await chromeShot(worker, result, state, rect);
        // Animação que o Edge não pausa (feita em JavaScript, sem
        // `getAnimations`): o quadro muda sozinho e a comparação não vale.
        const { m } = result.shots.get(state.name);
        const first = join(outDir, `${slug(region.id)}-${state.name}-chrome.png`);
        const again = join(outDir, `${slug(region.id)}-${state.name}-again.png`);
        await sleep(200);
        await browser.shot(again, { x: rect.x - m.left, y: rect.y - m.top,
          width: rect.width + m.left + m.right, height: rect.height + m.top + m.bottom });
        if (!readFileSync(first).equals(readFileSync(again))) {
          result.warnings.push({ state: state.name, text: `- **animação sem controle**: ${region.id} ${state.name}: o quadro do original muda com a animação pausada (animação em JavaScript); o quadro não foi comparado` });
          result.shots.delete(state.name);
          uncontrolled++;
        }
        rmSync(again, { force: true });
      }
      await browser.motion(true);
    })();
    const script = [`clock 0; ${RESET(region, reveal)}; origin ${id}; shot ${tag}-check-${unit.states[0].name}; motion full`,
      ...unit.states.map((s) => `clock ${s.at}; shot ${tag}-${s.name}`), 'motion reduce; clock off'].join('; ');
    const [, shots] = await Promise.all([chrome, docs.run(script)]);
    keepDocs(result, shots);
    return;
  }

  if (unit.kind === 'hovers') {
    const chrome = (async () => {
      let rect = await chromeFresh(worker, region);
      for (const state of unit.states) {
        rect = await stableRect(browser, region);
        await chromeSteps(browser, state, rect);
        await sleep(HOVER_WAIT);
        await chromeShot(worker, result, state, rect);
        await browser.mouse(1, 1);
        await sleep(300);
      }
    })();
    const script = [`${RESET(region, reveal)}; origin ${id}; shot ${tag}-check-${unit.states[0].name}`, ...unit.states.map((s) =>
      `${docsSteps(s, id, region.inflate)}; wait ${HOVER_WAIT}; shot ${tag}-${s.name}; origin; move 1 1; origin ${id}; wait 300`)].join('; ');
    const [, shots] = await Promise.all([chrome, docs.run(script)]);
    keepDocs(result, shots);
    return;
  }

  // Um estado com efeito (foco, botão apertado, clique).
  const { state } = unit;
  // Todo estado espera o maior atraso de abertura (tooltips e popups de 600 ms
  // do Base UI): com 300 ms, o foco e o botão apertado num chip de reação
  // capturavam a lista às vezes aberta, às vezes não.
  const wait = HOVER_WAIT;
  const chrome = (async () => {
    await chromeFresh(worker, region);
    const rect = await stableRect(browser, region);
    await chromeSteps(browser, state, rect);
    await sleep(wait);
    if (state.press !== undefined) {
      // O que o clique revela (as opções do seletor, o botão Reconectar de
      // uma aba) ganha hover próprio.
      const known = (t) => result.targets.some((r) => r.label === t.label && Math.abs(r.x - t.x) < 3 && Math.abs(r.y - t.y) < 3);
      // A lista do que o clique revelou só vale quando duas leituras seguidas
      // concordam (um popup ainda abrindo daria alvos diferentes por rodada).
      let found = await browser.eval(TARGETS(region, MARGIN));
      for (let i = 0; i < 10; i++) {
        await sleep(200);
        const again = await browser.eval(TARGETS(region, MARGIN));
        if (JSON.stringify(again) === JSON.stringify(found)) break;
        found = again;
      }
      const revealed = found.filter((t) => !known(t)).slice(0, 12);
      revealed.forEach((t, j) => {
        const extra = { name: `${state.name}-hover-${j}`, target: t, steps: [...state.steps, ['move', t]], reload: true,
          order: 100_000 + state.press * 100 + j };
        result.states.push(extra);
        schedule({ kind: 'state', region, state: extra });
      });
    }
    await chromeShot(worker, result, state, rect);
    if (state.steps.some(([k]) => k === 'down')) await browser.mouse(1, 1, 'mouseReleased', 'left');
    await browser.mouse(1, 1);
  })();
  const ours = docs.run(`${RESET(region, reveal)}; origin ${id}; shot ${tag}-check-${state.name}; ${docsSteps(state, id, region.inflate)}; wait ${wait}; shot ${tag}-${state.name}`);
  const [, shots] = await Promise.all([chrome, ours]);
  keepDocs(result, shots);
}

const workers = [];
let failure = null;
try {
  // Os trabalhadores abrem juntos; cada um pega a próxima unidade da fila
  // até ela esvaziar e ninguém mais poder acrescentar unidades.
  let active = 0;
  await Promise.all(Array.from({ length: JOBS }, async () => {
    const opened = await Promise.allSettled([
      launch({ theme, width: VIEW.width, height: VIEW.height }),
      openDocs({ root, page: config.page, theme, outDir: parity }),
    ]);
    const [browser, docs] = opened.map((o) => (o.status === 'fulfilled' ? o.value : null));
    const worker = { browser, docs, loaded: false };
    workers.push(worker);
    const failed = opened.find((o) => o.status === 'rejected');
    if (failed) { failure ??= failed.reason; return; }
    for (;;) {
      if (failure) return;
      const unit = queue.shift();
      if (!unit) {
        if (!active) return;
        await sleep(100);
        continue;
      }
      active++;
      const t0 = Date.now();
      try {
        await runUnit(worker, unit);
      } catch (error) {
        failure ??= error;
        return;
      } finally {
        active--;
      }
      finished++;
      const what = unit.kind === 'base' ? 'repouso' : unit.kind === 'hovers' || unit.kind === 'frames'
        ? unit.states.map((s) => s.name).join(', ') : unit.state.name;
      console.error(`[${finished}/${scheduled}] ${unit.region.id}: ${what} (${((Date.now() - t0) / 1000).toFixed(1)} s; ${elapsed()})`);
    }
  }));
} finally {
  await Promise.all(workers.map(async (w) => { await w.docs?.close(); await w.browser?.close(); }));
}
if (failure) throw failure;
console.error(`capturas em ${elapsed()}`);

// Comparação: o repouso de cada trecho primeiro (os estados descontam os
// achados dele), depois todos os estados de todos os trechos juntos, num
// `worker_thread` por núcleo.
const pool = comparePool();
const docsMarginsOf = (probe) => margins(probe, DOCS);
const jobOf = (result, state, extra) => ({
  oursPath: join(parity, `${result.tag}-${state.name}.png`),
  chromePath: join(outDir, `${slug(result.region.id)}-${state.name}-chrome.png`),
  shotM: result.shots.get(state.name)?.m,
  docsMargins: docsMarginsOf(result.probe),
  docsWidth: DOCS.width,
  rect: result.rect,
  probe: result.probe,
  sheetPath: join(outDir, `${slug(result.region.id)}-${state.name}.png`),
  ...extra,
});
const captured = (result, state) => existsSync(join(parity, `${result.tag}-${state.name}.png`))
  && existsSync(join(outDir, `${slug(result.region.id)}-${state.name}-chrome.png`)) && result.shots.has(state.name);
const ordered = regions.map((r) => results.get(r.id));
for (const result of ordered) result.states.sort((a, b) => a.order - b.order);
const outcomes = new Map();
try {
  await Promise.all(ordered.map(async (result) => {
    const rest = result.states.find((st) => st.name === 'rest');
    if (rest && captured(result, rest)) outcomes.set(`${result.region.id}\u0000rest`, await pool.run(jobOf(result, rest)));
  }));
  await Promise.all(ordered.flatMap((result) => {
    const restOutcome = outcomes.get(`${result.region.id}\u0000rest`);
    const rest = result.states.find((st) => st.name === 'rest');
    return result.states.filter((st) => st.name !== 'rest' && captured(result, st)).map(async (state) => {
      outcomes.set(`${result.region.id}\u0000${state.name}`, await pool.run(jobOf(result, state, {
        rest: rest && { oursPath: join(parity, `${result.tag}-rest.png`),
          chromePath: join(outDir, `${slug(result.region.id)}-rest-chrome.png`), shotM: result.shots.get('rest').m },
        restFindings: restOutcome?.findings ?? [],
      })));
    });
  }));
  // As conferências do `reset`.
  await Promise.all(ordered.flatMap((result) => (result.checks ?? []).map(async (checkPath) => {
    const off = await pool.run({ restPath: join(parity, `${result.tag}-rest.png`), checkPath, probe: result.probe });
    if (off) (result.drift ??= []).push({ checkPath, off, state: checkPath.match(/-check-(.+)\.png$/)?.[1] });
  })));
} finally {
  await pool.close();
}

for (const { region, states, docsBounds, warnings, rect, probe, drift } of ordered) {
  const orderOf = new Map(states.map((st) => [st.name, st.order]));
  const byState = (a, b) => (orderOf.get(a.state) ?? 0) - (orderOf.get(b.state) ?? 0) || a.text.localeCompare(b.text);
  report.push(...[...warnings].sort(byState).map((w) => w.text));
  for (const state of states) {
    const box = docsBounds.get(state.name);
    if (box && ['x', 'y', 'width', 'height'].some((k) => Math.abs(box[k] - probe[k]) > 0.01)) {
      report.push(`- aviso: ${region.id} ${state.name}: a documentação desenhou o trecho em outro lugar (${box.x}, ${box.y}, ${box.width}×${box.height}; repouso ${probe.x}, ${probe.y}, ${probe.width}×${probe.height})`);
    }
  }
  // `reset` tem de devolver exatamente o repouso: senão os estados não
  // partem do mesmo lugar que partiriam numa janela nova.
  for (const { checkPath, off } of [...(drift ?? [])].sort((a, b) => (orderOf.get(a.state) ?? 0) - (orderOf.get(b.state) ?? 0))) {
    report.push(`- **reset**: ${region.id}: a documentação não voltou ao repouso (${off} px diferentes em ${checkPath})`);
    total++;
  }
  report.push(`## ${region.id}`, '', `Original ${rect.width}×${rect.height} em ${config.url}; aqui ${probe.width}×${probe.height}.`, '');
  if (Math.abs(rect.width - probe.width) > 0.5 || Math.abs(rect.height - probe.height) > 0.5) {
    report.push(`- **tamanho do exemplo diferente**: original ${rect.width}×${rect.height}, aqui ${probe.width}×${probe.height}`, '');
    total++;
  }
  for (const state of states) {
    const outcome = outcomes.get(`${region.id}\u0000${state.name}`);
    if (!outcome) {
      report.push(`### ${state.name}`, '', '- sem captura', '');
      total++;
      continue;
    }
    const what = state.target ? ` — ${state.target.slot} "${state.target.label}" (${state.target.x}, ${state.target.y})` : '';
    const empty = state.name === 'rest' ? '- igual' : '- nada além do repouso';
    report.push(`### ${state.name}${what}`, '', ...(outcome.lines.length ? outcome.lines : [empty]), '');
    total += outcome.lines.length;
  }
}
total += uncontrolled;
console.error(`capturas e comparação em ${elapsed()} com ${JOBS} trabalhador(es) e ${pool.threads} threads de comparação`);
writeFileSync(join(outDir, 'report.md'), report.join('\n'));
console.log(report.join('\n'));
console.log(`\n${total} achado(s). Folhas em ${outDir}`);
process.exit(total ? 1 : 0);
