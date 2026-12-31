// Números do site do coss (local, `coss-site.mjs`) para a comparação
// numérica (`numbers.mjs`): por página, tema e trecho, o repouso e cada
// estado de interação (hover, foco do teclado, botão apertado, clique),
// com os alvos achados sozinhos (`site-lib.mjs`), e a linha do tempo das
// animações disparadas pelo gesto.
//
// - Estados parados: `prefers-reduced-motion` (como a comparação de
//   pixels), a espera do inkdiff (900 ms no hover, 600 no clique) e as
//   animações finitas levadas ao fim (`Animation.finish`); animações em loop
//   paradas no instante 0 (`clock 0` do nosso lado).
// - Linha do tempo: movimento ligado; logo depois do gesto, as Web
//   Animations do trecho (transições e animações CSS) são pausadas e postas,
//   a cada 8 ms, no tempo de cada uma desde o início da primeira
//   (`currentTime = t − (início dela − início da primeira)`): o zero é o
//   instante em que o primeiro efeito começou, que do nosso lado é o do
//   gesto (o GPUI de teste desenha no mesmo instante do evento).
//
// Guardado em `tools/parity/numbers/<página>-<tema>.json` com a chave da
// extração (commit do coss, `bun.lock`, Edge, viewport, tema, extrator e
// trechos): só extrai de novo quando ela muda.
import { createHash } from 'node:crypto';
import { existsSync, readFileSync } from 'node:fs';
import { NUMBERS_DIR, numbersFile, readNumbers, writeNumbers } from './numbers-store.mjs';
import { execFileSync } from 'node:child_process';
import { join } from 'node:path';
import { setTimeout as sleep } from 'node:timers/promises';
import { launch } from './cdp.mjs';
import { COSS_SRC } from './pages.mjs';
import { PICK, RECT, TARGETS, chromeRect, FOCUS_AT } from './site-lib.mjs';

const root = new URL('../..', import.meta.url).pathname.replace(/^\/([A-Za-z]:)/, '$1');
export { NUMBERS_DIR };
const PROBE = readFileSync(join(root, 'tools/parity/numbers-probe.js'), 'utf8');

export const HOVER_WAIT = 900;
export const PRESS_WAIT = 600;
/// Passo da linha do tempo no site e limite dela.
export const STEP_MS = 8;
const MAX_MS = 1500;
const VIEW = { width: 1440, height: 900 };

const hash = (...parts) => {
  const h = createHash('sha256');
  for (const p of parts) h.update(typeof p === 'string' ? p : JSON.stringify(p));
  return h.digest('hex').slice(0, 16);
};

/// Tudo o que decide o que se mede.
const EXTRACTOR = ['numbers-probe.js', 'site-lib.mjs', 'numbers-extract.mjs', 'cdp.mjs'];

/// A chave da extração de uma página e tema.
export function extractionKey(pageKey, config, theme, edge = null) {
  const sha = (() => {
    try { return execFileSync('git', ['-C', COSS_SRC, 'rev-parse', 'HEAD'], { encoding: 'utf8' }).trim(); } catch { return 'sem-coss'; }
  })();
  const lock = existsSync(join(COSS_SRC, 'bun.lock')) ? hash(readFileSync(join(COSS_SRC, 'bun.lock'))) : 'sem-lock';
  const tools = EXTRACTOR
    .map((f) => readFileSync(join(root, 'tools/parity', f), 'utf8'));
  return {
    coss: sha, lock, edge, view: { ...VIEW, width: config.width ?? VIEW.width, dpr: 2 }, theme,
    extractor: hash(...tools),
    regions: hash(config.url, config.prepare ?? null, config.regions.map((r) => [r.id, r.root, r.rect ?? null, r.inflate ?? 0, r.settle ?? 0])),
  };
}

export { numbersFile };

/// Extratores antigos cuja medição continua valendo: o de agora mede o mesmo e
/// só acrescenta o que aquelas páginas não têm. Medir de novo derrubaria as
/// diferenças aceitas, que valem para uma medição exata.
///
/// `9ec09bc2a2e6b9e3` → texto centrado num campo, `::before` no fluxo como único
/// conteúdo de um flex, exemplo de vários elementos (`previews:N`) e idioma
/// fixo. Conferido em 30/12/2026: os 233 trechos das 38 páginas, em repouso, iguais com
/// as duas sondas (menos o Spinner, que gira entre as duas leituras) e o mesmo
/// texto nos dois idiomas; o Avatar medido inteiro, com os estados, igual byte
/// a byte. O Drawer fica de fora (`except`): nele, a alça (`DrawerBar`) passou a
/// entrar.
///
/// A prova vale para o extrator inteiro, este arquivo também (menos a linha da
/// própria prova): mudou a espera, um gesto ou a leitura, a equivalência cai
/// sozinha.
const SAME_RESULT = { extractors: ['9ec09bc2a2e6b9e3'], except: ['drawer'], proof: '95e638ee3fb61a50' };
export const toolsProof = (read = (f) => readFileSync(join(root, 'tools/parity', f), 'utf8')) =>
  hash(...EXTRACTOR.map((f) => read(f).replace(/\r\n/g, '\n').replace(/^const SAME_RESULT = .*$/m, '')));

/// A medição guardada, de um extrator antigo, vale como a de agora?
export const sameResult = (pageKey, extractor, proof = toolsProof()) => SAME_RESULT.extractors.includes(extractor)
  && !SAME_RESULT.except.includes(pageKey) && proof === SAME_RESULT.proof;

/// Os números guardados ainda valem para esta chave? (o Edge só confere se
/// a chave guardada o tem).
export function cached(pageKey, config, theme) {
  const data = readNumbers(pageKey, theme);
  if (!data) return null;
  const key = extractionKey(pageKey, config, theme, data.key?.edge ?? null);
  if (sameResult(pageKey, data.key?.extractor)) key.extractor = data.key.extractor;
  return JSON.stringify(key) === JSON.stringify(data.key) ? data : null;
}

/// Os estados de um trecho, dos alvos: o mesmo gesto dos dois lados.
export function statesOf(targets) {
  const states = [{ name: 'rest', steps: [] }];
  targets.forEach((t, i) => {
    const at = { x: t.x, y: t.y };
    states.push({ name: `hover-${i}`, steps: [['move', at]], wait: HOVER_WAIT, timeline: true, target: t.label });
    if (t.interactive && t.focusable !== false) {
      states.push({ name: `focus-${i}`, steps: [['focus', at]], wait: HOVER_WAIT, target: t.label });
    }
    if (t.interactive) {
      states.push({ name: `press-${i}`, steps: [['down', at]], wait: PRESS_WAIT, timeline: true, target: t.label });
    }
    if (t.press) states.push({ name: `click-${i}`, steps: [['click', at]], wait: PRESS_WAIT, timeline: true, target: t.label });
  });
  return states;
}

async function gesture(browser, steps, rect) {
  for (const [kind, t] of steps) {
    const at = { x: rect.x + t.x, y: rect.y + t.y };
    // O ponteiro chega e aperta no mesmo instante, como os passos `down` e
    // `click` do nosso lado: esperar a resposta de cada evento do CDP punha
    // 45–55 ms entre os dois, e o atraso de hover (300 ms, contado do
    // ponteiro) andava antes no site (pendência (b), 01/12/2026). O CDP
    // entrega os eventos na ordem em que saem.
    if (kind === 'move') await browser.mouse(at.x, at.y);
    else if (kind === 'down') await Promise.all([browser.mouse(at.x, at.y), browser.mouse(at.x, at.y, 'mousePressed', 'left')]);
    else if (kind === 'click') {
      await Promise.all([browser.mouse(at.x, at.y), browser.mouse(at.x, at.y, 'mousePressed', 'left'), browser.mouse(at.x, at.y, 'mouseReleased', 'left')]);
    }
    else if (kind === 'focus') { await browser.key('Shift'); await browser.eval(FOCUS_AT(at.x, at.y)); }
  }
}

const NUMBERS = (region, rect) => `(() => {
  ${PROBE}
  const root = ${PICK(region.root)};
  return window.__cossNumbers(root, ${JSON.stringify({ x: rect.x, y: rect.y, width: rect.width, height: rect.height })}, ${RECT(region)});
})()`;

/// Todas as amostras da linha do tempo numa avaliação só, sem devolver o
/// controle à página: entre uma amostra e outra nenhum temporizador nem
/// quadro do site roda. Uma por chamada levava segundos de relógio de
/// verdade, e o que a página faz sozinha nesse tempo (a conversa do Chat
/// rolando 10 px depois de ~5 s) aparecia como animação nas últimas.
const SAMPLES = (region, rect, end) => `(() => {
  ${PROBE}
  const out = [];
  for (let t = 0; t <= ${end}; t += ${STEP_MS}) {
    for (const { a, offset } of window.__cossTimeline ?? []) a.currentTime = Math.max(0, t - offset);
    const root = ${PICK(region.root)};
    out.push({ t, numbers: window.__cossNumbers(root, ${JSON.stringify({ x: rect.x, y: rect.y, width: rect.width, height: rect.height })}, ${RECT(region)}) });
  }
  return out;
})()`;

/// Leva as animações finitas ao fim e para as em loop no instante 0.
const SETTLE = `(() => {
  for (const a of document.getAnimations()) {
    const t = a.effect?.getComputedTiming?.();
    if (t?.iterations === Infinity) { a.pause(); a.currentTime = 0; }
    else { try { a.finish(); } catch {} }
  }
  return new Promise((done) => requestAnimationFrame(() => requestAnimationFrame(() => done(true))));
})()`;

/// Há animação em loop no trecho? (do nosso lado, `clock 0`).
const LOOPS = (region) => `(() => {
  const root = ${PICK(region.root)};
  return !!root && document.getAnimations().some((a) => a.effect?.getComputedTiming?.().iterations === Infinity
    && a.effect?.target && root.contains(a.effect.target));
})()`;

/// As animações finitas que o gesto disparou dentro da área do trecho (mais
/// a margem: popups num portal), pausadas, com o deslocamento de cada uma em
/// relação à primeira. Fica em `window.__cossTimeline`.
///
/// As que nascem depois (o popover de hover abre 300 ms depois do ponteiro,
/// por um temporizador do Base UI; a transição da gaveta começa quando ela
/// monta) entram também: o extrator espera `LATE_MS` com as primeiras
/// pausadas e pausa as novas com o deslocamento real de quando nasceram. Sem
/// isso, a busca no tempo não as alcançava e elas corriam no relógio de verdade
/// enquanto as amostras eram lidas (pendência (b) das ferramentas, 01/12/2026).
const LATE_MS = 450;
const TIMELINE = (rect, margin) => `(() => new Promise((done) => requestAnimationFrame(() => requestAnimationFrame(() => {
  const area = { x: ${rect.x - margin}, y: ${rect.y - margin}, r: ${rect.x + rect.width + margin}, b: ${rect.y + rect.height + margin} };
  const inside = (el) => { const b = el.getBoundingClientRect(); return b.right > area.x && b.bottom > area.y && b.x < area.r && b.y < area.b; };
  const finite = (a) => { const t = a.effect?.getComputedTiming?.(); return t && t.iterations !== Infinity && a.effect.target instanceof Element && inside(a.effect.target); };
  const loops = () => { for (const a of document.getAnimations()) if (a.effect?.getComputedTiming?.().iterations === Infinity) { a.pause(); a.currentTime = 0; } };
  const now0 = document.timeline.currentTime;
  const list = document.getAnimations().filter(finite);
  loops();
  const starts = list.map((a) => a.startTime ?? now0);
  list.forEach((a) => a.pause());
  setTimeout(() => {
    const late = document.getAnimations().filter((a) => !list.includes(a) && a.playState !== 'finished' && finite(a));
    loops();
    const now = document.timeline.currentTime;
    for (const a of late) { list.push(a); starts.push(a.startTime ?? now); a.pause(); }
    const base = Math.min(now0, ...starts);
    window.__cossTimeline = list.map((a, i) => ({ a, offset: starts[i] - base }));
    const end = Math.max(0, ...list.map((a, i) => {
      const t = a.effect.getComputedTiming();
      return starts[i] - base + (Number(t.delay) || 0) + (Number(t.activeDuration) || 0);
    }));
    done({ count: list.length, end, effects: list.map((a, i) => ({
      kind: a.constructor.name, name: a.transitionProperty ?? a.animationName ?? '',
      slot: a.effect.target.dataset?.slot || a.effect.target.tagName.toLowerCase(),
      offset: Math.round(starts[i] - base), duration: Number(a.effect.getComputedTiming().duration) || 0,
      delay: Number(a.effect.getComputedTiming().delay) || 0, easing: a.effect.getTiming().easing })) });
  }, ${LATE_MS});
}))))()`;

/// Extrai uma página num tema: `{ key, regions: [{ id, targets, loops, states }] }`.
export async function extractPage(pageKey, config, theme, { log = () => {} } = {}) {
  const view = { width: config.width ?? VIEW.width, height: config.height ?? VIEW.height };
  const browser = await launch({ ...view, theme, reduceMotion: true });
  const version = (await browser.send('Browser.getVersion')).product;
  const out = { key: extractionKey(pageKey, config, theme, version), page: config.page, url: config.url, regions: [] };
  const started = Date.now();
  try {
    const fresh = async (region, settle = 1200) => {
      await browser.goto(config.url, settle);
      // Preparo da página (`prepare` em regions.mjs): o Chat para a
      // demonstração que digita sozinha, senão o estado depende do relógio.
      if (config.prepare) { await browser.eval(config.prepare); await sleep(200); }
      if (region.settle) await sleep(region.settle);
      return chromeRect(browser, region);
    };
    for (const region of config.regions) {
      await browser.motion(true);
      let rect = await fresh(region);
      const targets = await browser.eval(TARGETS(region));
      const loops = await browser.eval(LOOPS(region));
      const states = statesOf(targets);
      const entry = { id: region.id, root: region.root, inflate: region.inflate ?? 0, settle: region.settle ?? 0, loops, targets, states: [] };
      let dirty = false;
      for (const state of states) {
        // Hover não muda nada que fique: só tira o ponteiro. O resto recarrega.
        if (dirty || state.steps.some(([k]) => k !== 'move')) { rect = await fresh(region); dirty = false; }
        await browser.mouse(1, 1);
        await gesture(browser, state.steps, rect);
        if (state.wait) await sleep(state.wait);
        await browser.eval(SETTLE);
        const numbers = await browser.eval(NUMBERS(region, rect));
        entry.states.push({ name: state.name, steps: state.steps, wait: state.wait ?? 0, target: state.target ?? null, numbers });
        dirty = state.steps.some(([k]) => k !== 'move');
      }
      // Linha do tempo com o movimento ligado, para cada gesto que anima.
      await browser.motion(false);
      for (const state of states.filter((s) => s.timeline)) {
        rect = await fresh(region);
        await browser.mouse(1, 1);
        await sleep(50);
        await gesture(browser, state.steps, rect);
        const info = await browser.eval(TIMELINE(rect, 96));
        if (!info.count) continue;
        const end = Math.min(MAX_MS, Math.ceil((info.end + 32) / STEP_MS) * STEP_MS);
        const samples = [];
        samples.push(...await browser.eval(SAMPLES(region, rect, end)));
        // Só o que muda ao longo da animação fica em cada amostra (o resto
        // está no estado parado): os arquivos versionados não incham.
        const moving = new Set();
        for (const kind of ['boxes', 'texts', 'icons', 'images']) {
          const first = new Map(samples[0].numbers[kind].map((i) => [i.path, JSON.stringify(i)]));
          for (const s of samples) for (const i of s.numbers[kind]) if (first.get(i.path) !== JSON.stringify(i)) moving.add(i.path);
          for (const s of samples) for (const i of samples[0].numbers[kind]) if (!s.numbers[kind].some((x) => x.path === i.path)) moving.add(i.path);
        }
        if (!moving.size) continue;
        for (const s of samples) {
          for (const kind of ['boxes', 'texts', 'icons', 'images']) s.numbers[kind] = s.numbers[kind].filter((i) => moving.has(i.path));
          delete s.numbers.animations;
        }
        const target = entry.states.find((s) => s.name === state.name);
        target.timeline = { end, effects: info.effects, samples };
      }
      out.regions.push(entry);
      log(`${pageKey} ${theme} ${region.id}: ${entry.states.length} estados, ${entry.states.filter((s) => s.timeline).length} com animação`);
    }
  } finally {
    await browser.close();
  }
  out.seconds = Math.round((Date.now() - started) / 1000);
  writeNumbers(pageKey, theme, out);
  return out;
}

export { RECT };
