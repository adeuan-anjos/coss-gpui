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
// 4. compara cada par e grava report.md e pixels.json. Com --stored, recebe
//    RGBA em memória e gera PNG de diagnóstico apenas nas divergências da
//    regra escolhida. --exact reprova também por um único nível de um canal
//    e separa os resultados em target/parity/exact. Uma captura ausente falha.
//
// Cada estado roda num estado limpo dos dois lados (página recarregada no
// Edge, `reset` na documentação), então os estados são independentes e
// `--jobs N` (padrão 4) trabalhadores os dividem; o relatório sai na ordem
// de uma execução sequencial.

import { Occurrences, digest, pixelOccurrence } from '../gate/occurrences.mjs';
import { mkdirSync, writeFileSync, existsSync, rmSync, readdirSync, readFileSync, copyFileSync } from 'node:fs';
import { join } from 'node:path';
import { createHash } from 'node:crypto';
import { execFileSync } from 'node:child_process';
import { readNumbers } from './numbers-store.mjs';
import { setTimeout as sleep } from 'node:timers/promises';
import { launch } from './cdp.mjs';
import { openDocs } from './docs-server.mjs';
import { comparePool } from './compare-pool.mjs';
import { PAGES } from './regions.mjs';
import { PICK, RECT, TARGETS, stableRect, chromeRect, FOCUS_AT } from './site-lib.mjs';

const args = process.argv.slice(2);
const pageKey = args[0];
const option = (name, fallback) => {
  const ix = args.indexOf(name);
  return ix >= 0 ? args[ix + 1] : fallback;
};
const theme = option('--theme', 'dark');
const onlyRegion = option('--region', null);
// Pista restrita (decisão do usuário de 01/12/2026): os números já comparam
// caixas, cores, posições e animações; os pixels ficam só com o que número
// não pega — a forma da tinta (suavização, desenho de texto, ícone e caminho)
// e superfícies em halos de sombra e desfoque — contra **imagens guardadas**.
// `--store`: grava as capturas do site (repouso e quadros das animações em
// loop) em `tools/parity/pixels/<página>-<tema>/` (versionadas; só quando a
// chave muda). `--stored`: compara a documentação com elas, sem navegador.
const store = args.includes('--store');
const stored = args.includes('--stored');
const exact = args.includes('--exact');
if (exact && !stored) throw Error('Use --exact com --stored para verificar a referência congelada');
const batch = stored && args.includes('--batch') && !!process.send;
const replies = new Map();
let sequence = 0;
if (batch) {
  process.on('message', ({ id, error, shots }) => {
    const reply = replies.get(id);
    replies.delete(id);
    if (error) reply.reject(Error(error));
    else reply.resolve(shots);
  });
  process.on('disconnect', () => process.exit(1));
}
function batchDocs() {
  return {
    run(script) {
      return new Promise((resolve, reject) => {
        const id = ++sequence;
        replies.set(id, { resolve, reject });
        process.send({ id, script });
      });
    },
    // O processo pai encerra as janelas depois do último comparador.
    close() { return Promise.resolve(); },
  };
}
const restOnly = args.includes('--rest-only') || store || stored;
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
if (!['dark', 'light'].includes(theme)) throw Error('Tema inválido');
const outDir = join(parity, exact ? 'exact' : 'inkdiff', `${pageKey}-${theme}`);
rmSync(outDir, { recursive: true, force: true });
mkdirSync(outDir, { recursive: true });

/// Nome de arquivo a partir do id do trecho.
const slug = (id) => id.replace(/\s+/g, '_');

// Imagens guardadas do site: a chave muda com o commit do coss, o `bun.lock`,
// a vista e os trechos (como os números; o Edge não entra: a captura é do
// mesmo site local).
const STORE = join(root, 'tools', 'parity', 'pixels', `${pageKey}-${theme}`);
const INDEX = join(STORE, 'index.json');
const COSS_SRC = join(root, 'target', 'coss-src');
function pixelKey() {
  let coss = 'sem-coss';
  try { coss = execFileSync('git', ['-C', COSS_SRC, 'rev-parse', 'HEAD'], { encoding: 'utf8' }).trim(); } catch { /* sem a fonte */ }
  const lockFile = join(COSS_SRC, 'bun.lock');
  const lock = existsSync(lockFile) ? createHash('sha256').update(readFileSync(lockFile)).digest('hex').slice(0, 16) : 'sem-lock';
  const regionsHash = createHash('sha256').update(JSON.stringify([config.url, config.width ?? null,
    config.regions.map((r) => [r.id, r.root, r.rect ?? null, r.inflate ?? 0, r.settle ?? 0])])).digest('hex').slice(0, 16);
  return { coss, lock, theme, regions: regionsHash };
}
const index = stored ? (existsSync(INDEX) ? JSON.parse(readFileSync(INDEX, 'utf8')) : null) : null;
if (stored) {
  const why = !index ? 'não há imagens guardadas' : JSON.stringify(index.key) !== JSON.stringify(pixelKey()) ? 'as imagens guardadas são de outra versão do coss ou de outros trechos' : null;
  if (why) {
    console.log(`FALHA pixels ${pageKey} (${theme}): ${why}. Rode node tools/parity/inkdiff.mjs ${pageKey} --store --theme ${theme} (site local; tools/dev.ps1 site start) e versione tools/parity/pixels/${pageKey}-${theme}/`);
    process.exit(3);
  }
}

/// Zonas onde uma superfície lisa diferente conta na pista restrita (px
/// lógicos relativos ao trecho, como os números do repouso): os halos das
/// sombras com desfoque ou deslocamento, e o que não está no miolo de uma
/// caixa opaca (as cores lisas de dentro já são comparadas pelos números).
///
/// Cada estado usa os números dele (o popup aberto tem a sua sombra e o seu
/// miolo). `backdrop`: as caixas com `backdrop-filter` que o site tinha na
/// captura guardada (a sonda dos números não lê essa propriedade; o
/// desfoque, só os pixels comparam).
const numbersData = readNumbers(pageKey, theme);
function blindOf(regionId, stateName = 'rest', backdrop = []) {
  const rest = numbersData?.regions.find((r) => r.id === regionId)?.states.find((s) => s.name === stateName)?.numbers;
  if (!rest) return null;
  const rectOf = (a) => (Array.isArray(a) ? { x: a[0], y: a[1], w: a[2], h: a[3] } : { x: a.x, y: a.y, w: a.w, h: a.h });
  const halos = backdrop.map((r) => ({ ...r })), interiors = [];
  for (const b of rest.boxes) {
    const r = rectOf(b.rect);
    for (const s of b.shadows ?? []) {
      if (!s.blur && !s.x && !s.y) continue;
      const d = s.blur + Math.max(0, s.spread) + 2;
      halos.push(s.inset ? r : { x: r.x + s.x - d, y: r.y + s.y - d, w: r.w + 2 * d, h: r.h + 2 * d });
    }
    const alpha = (b.bg?.[3] ?? 0) * (b.opacity ?? 1);
    const inset = Math.max(2, ...(b.radius ?? [0]));
    if (alpha >= 0.99 && r.w > 2 * inset && r.h > 2 * inset) {
      interiors.push({ x: r.x + inset, y: r.y + inset, w: r.w - 2 * inset, h: r.h - 2 * inset });
    }
  }
  return { halos, interiors };
}

/// Os estados que abrem algo (popup, gaveta): os cliques e hovers dos números
/// guardados que põem uma caixa nova fora do trecho num portal (`/portal…`)
/// ou presa à janela (o Collapsible que cresce não é popup).
/// A pista restrita compara também esses (Astra, 01/12/2026:
/// menus e popovers abertos ficavam de fora).
function openStatesOf(regionId) {
  const region = numbersData?.regions.find((r) => r.id === regionId);
  const rest = region?.states.find((s) => s.name === 'rest')?.numbers;
  if (!rest) return [];
  const rectOf = (a) => (Array.isArray(a) ? { x: a[0], y: a[1], w: a[2], h: a[3] } : a);
  const out = (n, b) => {
    const r = rectOf(b.rect);
    return b.fixed || r.x < -0.5 || r.y < -0.5 || r.x + r.w > n.size.w + 0.5 || r.y + r.h > n.size.h + 0.5;
  };
  const before = new Set(rest.boxes.filter((b) => out(rest, b)).map((b) => b.path));
  // O hover também abre (Tooltip, com o atraso que o estado já espera).
  // O índice também exige estados já fotografados. O gesto vem da referência
  // numérica atual; se não existir, a validação dos pares reprova.
  const required = stored ? index.regions[regionId]?.open ?? {} : {};
  return region.states.filter((s) => /^(click|hover)-\d+$/.test(s.name)
    && (Object.hasOwn(required, s.name) || s.numbers.boxes.some((b) =>
      out(s.numbers, b) && !before.has(b.path) && (b.fixed || b.path.startsWith('/portal')))))
    .map((s) => ({ name: s.name, steps: s.steps }));
}

/// As caixas visíveis com `backdrop-filter` (relativas ao trecho), no Edge.
const BACKDROP = (rect) => `(() => [...document.querySelectorAll('*')].filter((el) => {
  const f = getComputedStyle(el).backdropFilter;
  return f && f !== 'none' && el.checkVisibility({ visibilityProperty: true, opacityProperty: true });
}).map((el) => { const b = el.getBoundingClientRect();
  return { x: b.x - ${rect.x}, y: b.y - ${rect.y}, w: b.width, h: b.height }; }).filter((r) => r.w > 0 && r.h > 0))()`;
// Tipos de achado da pista restrita: posição e tamanho ficam com os números.
const ONLY = ['diferente', 'a mais', 'superfície', 'detalhe fraco'];

const HOVER_WAIT = 900;   // atraso dos tooltips (600 ms no Base UI) e folga
const PRESS_WAIT = 600;

/// `reset` da documentação, com a espera `settle` do trecho (o mesmo estado
/// final dos dois lados para um exemplo que muda sozinho).
const RESET = (region, reveal) => `reset ${reveal}${region.settle && !stored ? `; wait ${region.settle}` : ''}`;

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
      await browser.eval(FOCUS_AT(at.x, at.y));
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
    if (kind === 'click') return stored ? `click ${at(t)}` : `click ${at(t)}; wait ${PRESS_WAIT}`;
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
  if (!stored) for (const name of readdirSync(parity)) {
    if (name.startsWith(`${tag}-`)) rmSync(join(parity, name), { force: true });
  }
  results.set(region.id, { region, tag, states: [], frames: new Map(), shots: new Map(), docsBounds: new Map(), warnings: [] });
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
    // Basta o site ter os exemplos até o último que tem par (o Label: o
    // segundo exemplo do `.mdx`, o checkbox-demo sem par, não aparece como
    // `preview` no site); faltar um antes dele trocaria os pares.
    const used = Math.max(0, ...config.regions.map((r) => Number(/^preview:(\d+)$/.exec(r.root)?.[1] ?? -1) + 1));
    if (count < used || (count !== config.siteCount && used >= config.siteCount)) {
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
    if (stored) {
      if (!shot.image || !shot.name.startsWith(result.tag + '-') || result.frames.has(name)) {
        throw Error('Quadro RGBA inválido ou duplicado: ' + shot.name);
      }
      // O repouso é consultado por várias threads. Compartilhar os bytes
      // evita uma cópia da mesma imagem em cada estado e a cada reset.
      const data = new Uint8Array(new SharedArrayBuffer(shot.image.data.length));
      data.set(shot.image.data);
      result.frames.set(name, { ...shot.image, data });
    }
    if (name.startsWith('check-')) { (result.checks ??= []).push(shot.path ?? shot.name + '.png'); continue; }
    const drawn = shot.bounds.get(result.region.id);
    if (!drawn) throw new Error(`a documentação não desenhou o trecho ${result.region.id} (${name})`);
    const i = result.region.inflate ?? 0;
    const box = { x: drawn.x - i, y: drawn.y - i, width: drawn.width + 2 * i, height: drawn.height + 2 * i };
    result.docsBounds.set(name, box);
  }
}

// O exemplo na mesma altura da janela que no site (como em `numbers.mjs`):
// o site o põe no meio da tela (`chromeRect`) e a documentação o punha no
// topo; um popup preso à janela (Dialog, Drawer) abria noutro lugar do
// recorte. A documentação relê `COSS_DOCS_PLACE` a cada `reset`.
const placeFile = join(parity, `place-${pageKey}-${theme}.tsv`);
const placed = new Map();
writeFileSync(placeFile, '');
// Só os trechos que abrem algo preso à janela (`fixed` nos números do site:
// Dialog, Drawer, Toast): é onde o lugar do exemplo na janela muda o recorte.
// Os outros ficam como antes (no topo), com a página em volta.
const opensFixed = (regionId) => (numbersData?.regions.find((r) => r.id === regionId)?.states ?? [])
  .some((s) => s.name !== 'rest' && s.numbers?.boxes?.some((b) => b.fixed));
function place(region, rect) {
  if (!opensFixed(region.id)) return;
  const reveal = region.reveal ?? region.id;
  const key = `${config.page}\t${reveal}`;
  if (placed.has(key)) return;
  placed.set(key, `${key}\t${region.id}\t${rect.y + (region.inflate ?? 0)}\t${rect.x + (region.inflate ?? 0)}`);
  writeFileSync(placeFile, [...placed.values()].join('\n'));
}
// Com as imagens guardadas, todos os lugares já são conhecidos: o arquivo fica
// pronto antes da primeira janela. Reescrito a cada trecho, uma janela às vezes o
// lia no meio da escrita, não achava o lugar e deixava o exemplo no topo: o
// Dialog ou o Drawer saía fora do recorte e reprovava sem defeito.
if (stored) for (const r of regions) if (index.regions[r.id]) place(r, index.regions[r.id].rect);

async function runUnit(worker, unit) {
  const result = results.get(unit.region.id);
  const { region, tag } = result;
  const id = region.id;
  const reveal = region.reveal ?? region.id;
  const { browser } = worker;
  const docs = !stored ? worker.docs : {
    run(script) {
      const pad = Math.ceil(MARGIN + (region.inflate ?? 0)) + 2;
      return worker.docs.run(['@rgba', config.page, theme, placeFile, region.settle ?? 0, pad, id, script].join('\t'));
    },
  };

  if (unit.kind === 'base') {
    // O `reset` da documentação lê o `COSS_DOCS_PLACE`: só depois de o site
    // dizer onde o exemplo está. Antes, o repouso saía no topo da coluna
    // (o Dialog do herói em y 320, não 434) e o recorte dos estados abertos
    // herdava essa caixa: o popup preso à janela ficava ~110 px fora.
    let placedNow;
    const placedReady = new Promise((resolve) => { placedNow = resolve; });
    const chrome = stored ? (async () => {
      // A captura guardada no lugar do Edge.
      const saved = index.regions[region.id];
      if (!saved) throw new Error(`o trecho ${region.id} não tem imagem guardada: rode inkdiff.mjs ${pageKey} --store --theme ${theme}`);
      result.rect = { ...saved.rect };
      place(region, saved.rect);
      placedNow();
      result.targets = [];
      result.shots.set('rest', { rect: { ...saved.rect }, m: saved.m });
      // Imagens guardadas antes das zonas de `backdrop-filter`: o desfoque
      // ficaria sem zona (passaria calado). Regravar.
      if (!saved.backdrop) throw new Error(`as imagens guardadas de ${pageKey} (${theme}) não têm as zonas de backdrop-filter: rode inkdiff.mjs ${pageKey} --store --theme ${theme} (site local)`);
      result.backdrop = saved.backdrop;
      return { rest: { name: 'rest', steps: [], order: 0 }, targets: [], loop: saved.loop };
    })() : (async () => {
      const rect = await chromeFresh(worker, region);
      const targets = restOnly ? [] : await browser.eval(TARGETS(region));
      result.rect = { ...rect };
      place(region, rect);
      placedNow();
      result.targets = targets;
      const rest = { name: 'rest', steps: [], order: 0 };
      await sleep(300);
      await chromeShot(worker, result, rest, rect);
      result.backdrop = { rest: await browser.eval(BACKDROP(rect)) };
      let loop = 0;
      if (!restOnly || store) {
        await browser.motion(false);
        await sleep(300);
        loop = await browser.eval(LOOPS(region));
        await browser.motion(true);
      }
      return { rest, targets, loop };
    })();
    // Trecho com animação em loop (o Spinner): o repouso com o relógio parado
    // em 0, o mesmo instante da conferência do `reset` (`clock 0; reset`),
    // senão o ângulo do repouso depende de quando a captura saiu.
    const loops = stored && (index.regions[region.id]?.loop ?? 0) > 0;
    const ours = placedReady.then(() => docs.run(`${loops ? 'clock 0; ' : ''}${RESET(region, reveal)}; origin ${id}; shot ${tag}-rest${loops ? '; clock off' : ''}`));
    const [{ rest, targets, loop }, shots] = await Promise.all([chrome, ours]);
    result.loop = loop;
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
    // Pista restrita: os estados abertos (o mesmo clique dos números).
    if (stored || store) for (const s of openStatesOf(region.id)) states.push({ ...s, open: true });
    for (let k = states.length - 1; k >= 0; k--) if (!wanted(states[k].name)) states.splice(k, 1);
    states.forEach((s, k) => { s.order = k; });
    if (stored) {
      const saved = index.regions[region.id];
      for (const name of [...Object.keys(saved.frames), ...Object.keys(saved.open ?? {})]) {
        if (wanted(name) && !states.some((st) => st.name === name)) throw Error('Estado obrigatório sem par: ' + region.id + ' ' + name);
      }
    }
    result.states = states;
    for (const state of states.filter((s) => s.open)) schedule({ kind: 'open', region, state });
    const hovers = states.filter((s) => !s.reload && !s.frame && !s.open && s.name !== 'rest');
    for (let k = 0; k < hovers.length; k += HOVERS_PER_UNIT) {
      schedule({ kind: 'hovers', region, states: hovers.slice(k, k + HOVERS_PER_UNIT) });
    }
    for (const state of states.filter((s) => s.reload)) schedule({ kind: 'state', region, state });
    const frames = states.filter((s) => s.frame);
    if (frames.length) schedule({ kind: 'frames', region, states: frames });
    return;
  }

  if (unit.kind === 'open') {
    // Um estado aberto da pista restrita: o clique dos números nos dois
    // lados (o `click` do roteiro na janela fora da tela da documentação),
    // e a captura depois de a entrada terminar.
    const { state } = unit;
    const chrome = stored ? (async () => {
      const saved = index.regions[region.id]?.open?.[state.name];
      if (!saved) throw new Error(`o estado aberto ${region.id} ${state.name} não tem imagem guardada: rode inkdiff.mjs ${pageKey} --store --theme ${theme} (site local)`);
      result.shots.set(state.name, { rect: { ...index.regions[region.id].rect }, m: saved.m });
    })() : (async () => {
      await chromeFresh(worker, region);
      const rect = await stableRect(browser, region);
      await chromeSteps(browser, state, rect);
      await sleep(HOVER_WAIT);
      await chromeShot(worker, result, state, rect);
      result.backdrop[state.name] = await browser.eval(BACKDROP(rect));
      await browser.mouse(1, 1);
    })();
    // O clique também deixa o ponteiro no gatilho. A lista de reações,
    // por exemplo, só começa a abrir aos 300 ms. Espere o hover como na
    // captura da referência, inclusive em monitores de alta frequência.
    const settle = HOVER_WAIT;
    const ours = docs.run(`${RESET(region, reveal)}; origin ${id}; shot ${tag}-check-${state.name}; ${docsSteps(state, id, region.inflate)}; wait ${settle}; shot ${tag}-${state.name}`);
    const [, shots] = await Promise.all([chrome, ours]);
    keepDocs(result, shots);
    return;
  }

  if (unit.kind === 'frames') {
    const chrome = stored ? (async () => {
      const saved = index.regions[region.id];
      for (const state of unit.states) {
        const frame = saved.frames?.[state.name];
        // Quadro que o Edge não deixou congelar não foi guardado.
        if (!frame) throw Error('Quadro obrigatório ausente: ' + region.id + ' ' + state.name);
        result.shots.set(state.name, { rect: { ...saved.rect }, m: frame.m });
      }
    })() : (async () => {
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
      stored ? Promise.resolve(null) : launch({ theme, width: VIEW.width, height: VIEW.height }),
      batch ? batchDocs() : openDocs({ root, page: config.page, theme, outDir: parity, place: placeFile }),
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

if (store) {
  // As capturas do site viram as imagens guardadas (as velhas saem antes).
  // Com `--region`, só aquele trecho muda: os outros ficam (Astra, 01/12/2026).
  const previous = onlyRegion && existsSync(INDEX) ? JSON.parse(readFileSync(INDEX, 'utf8')) : null;
  if (!previous) rmSync(STORE, { recursive: true, force: true });
  else for (const f of readdirSync(STORE)) if (f.startsWith(`${slug(onlyRegion)}-`)) rmSync(join(STORE, f), { force: true });
  mkdirSync(STORE, { recursive: true });
  const saved = { _comment: 'Capturas do site do coss (repouso e quadros das animações em loop) para a pista restrita de pixels: inkdiff.mjs --store grava, --stored compara. Não edite.', key: pixelKey(), regions: { ...(previous?.regions ?? {}) } };
  for (const r of regions) {
    const result = results.get(r.id);
    const rest = result.shots.get('rest');
    if (!rest) throw new Error(`sem captura do repouso de ${r.id}`);
    copyFileSync(join(outDir, `${slug(r.id)}-rest-chrome.png`), join(STORE, `${slug(r.id)}-rest.png`));
    const frames = {};
    for (const st of result.states.filter((s) => s.frame && result.shots.has(s.name))) {
      copyFileSync(join(outDir, `${slug(r.id)}-${st.name}-chrome.png`), join(STORE, `${slug(r.id)}-${st.name}.png`));
      frames[st.name] = { m: result.shots.get(st.name).m, at: st.at };
    }
    const open = {};
    for (const st of result.states.filter((s) => s.open && result.shots.has(s.name))) {
      copyFileSync(join(outDir, `${slug(r.id)}-${st.name}-chrome.png`), join(STORE, `${slug(r.id)}-${st.name}.png`));
      open[st.name] = { m: result.shots.get(st.name).m };
    }
    saved.regions[r.id] = { rect: result.rect, m: rest.m, loop: result.loop ?? 0, frames, open, backdrop: result.backdrop ?? { rest: [] } };
  }
  writeFileSync(INDEX, `${JSON.stringify(saved, null, 1)}\n`);
  console.error(`imagens guardadas em tools/parity/pixels/${pageKey}-${theme}/`);
}

// Comparação: o repouso de cada trecho primeiro (os estados descontam os
// achados dele), depois todos os estados de todos os trechos juntos, num
// `worker_thread` por núcleo.
const pool = comparePool(batch ? Number(option('--batch')) : undefined);
const docsMarginsOf = (probe) => margins(probe, DOCS);
function images(result, name) {
  const base = slug(result.region.id) + '-' + name;
  if (stored) {
    const image = result.frames.get(name);
    if (!image) throw Error('Quadro obrigatório ausente: ' + base);
    return { image, chromePath: join(STORE, base + '.png') };
  }
  return { oursPath: join(parity, result.tag + '-' + name + '.png'), chromePath: join(outDir, base + '-chrome.png') };
}
const jobOf = (result, state, extra) => ({
  ...images(result, state.name),
  exact,
  shotM: result.shots.get(state.name)?.m,
  docsMargins: docsMarginsOf(result.probe),
  docsWidth: DOCS.width,
  rect: result.rect,
  probe: result.probe,
  sheetPath: join(outDir, `${slug(result.region.id)}-${state.name}.png`),
  // Pista restrita: os quadros das animações em loop comparam a superfície
  // inteira (o brilho do Skeleton é um degradê que os números não veem).
  // Os halos (sombra com desfoque, `backdrop-filter`) que passam da caixa do
  // trecho também se comparam na margem: antes, ali tudo era apagado.
  ...(restricted ? { only: ONLY, blind: state.frame ? null : blindFor(result, state), keep: blindFor(result, state)?.halos ?? [] } : {}),
  ...extra,
});
const restricted = stored || store;
const ledger = stored ? new Occurrences(JSON.parse(readFileSync(join(root, 'tools/gate/pixels-baseline.json'), 'utf8')).known
  .filter((f) => f.page === pageKey && f.theme === theme && (!onlyRegion || f.region === onlyRegion) && wanted(f.state))) : null;
if (!regions.length) throw Error('Nenhuma região de pixels selecionada');
const blindFor = (result, state) => blindOf(result.region.id, state.open ? state.name : 'rest',
  result.backdrop?.[state.open ? state.name : 'rest'] ?? []);
const captured = (result, state) => {
  if (!result.docsBounds.has(state.name) || !result.shots.has(state.name)) return false;
  const side = images(result, state.name);
  return (stored || existsSync(side.oursPath)) && existsSync(side.chromePath);
};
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
        rest: rest && { ...images(result, 'rest'), shotM: result.shots.get('rest').m },
        restFindings: restOutcome?.findings ?? [],
      })));
    });
  }));
  // As conferências do `reset`.
  await Promise.all(ordered.flatMap((result) => (result.checks ?? []).map(async (checkPath) => {
    const memory = stored ? {
      restImage: images(result, 'rest').image,
      checkImage: images(result, checkPath.slice(result.tag.length + 1, -4)).image,
    } : {};
    const off = await pool.run({ ...memory, restPath: join(parity, `${result.tag}-rest.png`), checkPath, probe: result.probe });
    if (off) (result.drift ??= []).push({ checkPath, off, state: checkPath.match(/-check-(.+)\.png$/)?.[1] });
  })));
} finally {
  await pool.close();
}

const measurements = [];
let exactFailures = 0;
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
  if (!restricted && (Math.abs(rect.width - probe.width) > 0.5 || Math.abs(rect.height - probe.height) > 0.5)) {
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
    const empty = state.name === 'rest' ? '- sem achado pelas regras visuais' : '- nada além do repouso';
    report.push(`### ${state.name}${what}`, '', ...(outcome.lines.length ? outcome.lines : [empty]), '');
    const pixels = outcome.pixels;
    const diagnostic = pixels.diagnostic ? slug(region.id) + '-' + state.name + '.png' : null;
    const identical = pixels.changed === 0 && !pixels.sizeMismatch;
    measurements.push({ region: region.id, state: state.name, identical, ...pixels, diagnostic,
      web: [rect.width, rect.height], gpui: [probe.width, probe.height] });
    report.push('- ' + pixels.changed + ' pixels RGBA diferentes no recorte comum. Diferença máxima por canal de ' + pixels.maxDelta + '.',
      ...(pixels.sizeMismatch ? ['- Dimensões físicas diferentes.'] : []),
      ...(diagnostic ? ['- [Diagnóstico](' + diagnostic + ')'] : []), '');
    if (exact && !identical) exactFailures++;
    if (ledger) {
      const reference = digest(readFileSync(join(STORE, slug(region.id) + '-' + state.name + '.png')));
      const context = { page: pageKey, theme, region: region.id, state: state.name, reference };
      for (const finding of outcome.findings) {
        const f = pixelOccurrence(context, finding);
        const result = ledger.take(f);
        if (result.status !== 'conhecida') {
          report.push('- ' + result.status + ': ' + JSON.stringify(f));
          total++;
        }
      }
    } else total += outcome.lines.length;
  }
}
total += uncontrolled;
if (ledger && !uncontrolled && ordered.every((r) => r.states.every((st) => captured(r, st)))) for (const f of ledger.pending.values()) report.push('- resolvida: ' + JSON.stringify(f));
const different = measurements.filter(m => !m.identical).length;
writeFileSync(join(outDir, 'pixels.json'), JSON.stringify({ page: pageKey, theme, exact, different,
  states: measurements, failures: total }, null, 2));
console.log('RGBA ' + pageKey + ' ' + theme + ': ' + different + ' de ' + measurements.length + ' recortes diferentes');
if (stored) console.log('pixels concluídos ' + pageKey + ' ' + theme + ' ' + outcomes.size);
console.error(`capturas e comparação em ${elapsed()} com ${JOBS} trabalhador(es) e ${pool.threads} threads de comparação`);
writeFileSync(join(outDir, 'report.md'), report.join('\n'));
console.log(report.join('\n'));
console.log(`\n${total} achado(s) pelas regras visuais. Relatório em ${outDir}`);
process.exit(total ? 1 : exactFailures ? 4 : 0);
