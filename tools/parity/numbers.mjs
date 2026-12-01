// Comparação numérica do coss-gpui com o site do coss, componente contra
// componente (decisão do usuário de 01/12/2026; plano e revisões em
// `docs/agents/plano-comparacao-numerica.md`).
//
//   node tools/parity/numbers.mjs extract [PÁGINA…] [--theme dark|light|both] [--force]
//   node tools/parity/numbers.mjs compare [PÁGINA…] [--theme …] [--jobs N] [--region ID]
//   node tools/parity/numbers.mjs pages            páginas com original no coss
//
// `extract` lê o site local (`coss-site.mjs`; sobe sozinho) e guarda os
// números em `tools/parity/numbers/` (versionados; só extrai de novo quando
// a chave muda: commit do coss, `bun.lock`, Edge, extrator, trechos).
// `compare` roda a nossa cena sem janela (`numbers_scenes` da documentação,
// relógio simulado), compara e grava `target/parity/numbers/<página>-<tema>.md`.
// Diferenças conhecidas, cada uma com o motivo, em
// `tools/gate/numbers-baseline.json`; sai com 1 se sobrar alguma desconhecida
// (ou faltar número, amostra ou roteiro), 0 sem nenhuma.
import { spawnSync } from 'node:child_process';
import { existsSync, mkdirSync, readFileSync, readdirSync, rmSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { PAGES } from './regions.mjs';
import { cached, extractPage } from './numbers-extract.mjs';
import { readNumbers } from './numbers-store.mjs';
import { compareSample, compareTimeline, siteItems, ourItems } from './numbers-compare.mjs';
import { ensureSite } from './coss-site.mjs';

const root = new URL('../..', import.meta.url).pathname.replace(/^\/([A-Za-z]:)/, '$1');
const args = process.argv.slice(2);
const command = args[0];
const option = (name, fallback) => {
  const ix = args.indexOf(name);
  return ix >= 0 ? args[ix + 1] : fallback;
};
const flags = new Set(['--force', '--no-build', '--stale', '--reuse', '--accept', '--prune']);
// `--reuse`: só para investigar o comparador, usa a última cena nossa (não roda o GPUI).
const reuse = args.includes('--reuse');
const valued = new Set(['--theme', '--jobs', '--region', '--shard']);
const positional = [];
for (let i = 1; i < args.length; i++) {
  if (valued.has(args[i])) i++;
  else if (!flags.has(args[i])) positional.push(args[i]);
}
const themeArg = option('--theme', 'both');
const themes = themeArg === 'both' ? ['dark', 'light'] : [themeArg];
const onlyRegion = option('--region', null);

if (!command || !['extract', 'compare', 'pages'].includes(command)) {
  console.log('Uso: node tools/parity/numbers.mjs extract|compare [PÁGINA…] [--theme dark|light|both] [--force] [--jobs N] [--region ID]');
  console.log('     node tools/parity/numbers.mjs pages');
  process.exit(2);
}
if (command === 'pages') {
  console.log(Object.keys(PAGES).join(' '));
  process.exit(0);
}
const pages = positional.length ? positional : Object.keys(PAGES);
for (const p of pages) {
  if (!PAGES[p]) {
    console.error(`FALHA página desconhecida: ${p} (opções: ${Object.keys(PAGES).join(', ')})`);
    process.exit(2);
  }
}

if (command === 'extract') {
  const force = args.includes('--force');
  const todo = [];
  for (const p of pages) for (const theme of themes) if (force || !cached(p, PAGES[p], theme)) todo.push([p, theme]);
  if (!todo.length) {
    console.log(`números do coss em dia (${pages.length} página(s), ${themes.join('+')}): nada a extrair`);
    process.exit(0);
  }
  const site = await ensureSite((line) => console.log(line));
  const started = Date.now();
  // `--jobs N` navegadores (padrão 4, no máximo 6): o servidor é local, mas não é sobrecarregado.
  const queue = [...todo];
  const failures = [];
  const browsers = Math.min(6, Math.max(1, Number(option('--jobs', 4)) || 4));
  await Promise.all(Array.from({ length: browsers }, () => 0).map(async () => {
    while (queue.length) {
      const [p, theme] = queue.shift();
      try {
        const data = await extractPage(p, PAGES[p], theme, { log: (l) => console.log(`  ${l}`) });
        console.log(`extraído ${p} ${theme} em ${data.seconds} s`);
      } catch (error) {
        failures.push(`${p} ${theme}: ${error.message}`);
        console.log(`FALHA extração ${p} ${theme}: ${error.message}`);
      }
    }
  }));
  await site.stop();
  console.log(`extração em ${Math.round((Date.now() - started) / 1000)} s (${todo.length} página-tema)`);
  process.exit(failures.length ? 1 : 0);
}

// compare
const started = Date.now();
const outDir = join(root, 'target', 'parity', 'numbers');
mkdirSync(outDir, { recursive: true });
const missing = [];
const work = [];
for (const p of pages) {
  for (const theme of themes) {
    // `--stale`: só para investigar, usa os números guardados mesmo com a chave velha.
    const data = cached(p, PAGES[p], theme) ?? (args.includes('--stale') ? readNumbers(p, theme) : null);
    if (!data) { missing.push(`${p} ${theme}`); continue; }
    work.push({ page: p, theme, data });
  }
}
if (missing.length) {
  console.log(`FALHA sem números do coss (ou desatualizados) para: ${missing.join(', ')}. Rode node tools/parity/numbers.mjs extract ${[...new Set(missing.map((m) => m.split(' ')[0]))].join(' ')}`);
}

/// O mesmo gesto do lado da documentação (coordenadas relativas ao exemplo).
const docsStep = ([kind, t], inflate) => {
  const at = `${t.x - inflate} ${t.y - inflate}`;
  if (kind === 'move') return `move ${at}`;
  if (kind === 'down') return `move ${at}; down ${at}`;
  if (kind === 'click') return `click ${at}`;
  return `key shift; focus ${at}`;
};
const ourTimes = (end) => {
  const out = [];
  for (let t = 0; t <= end; t += 16) out.push(t);
  return out;
};

// Cada trecho se divide em fatias de no máximo `SHARD` unidades de trabalho
// (estado parado = 1, linha do tempo = 1 + duração/100 ms), cada fatia um
// roteiro: os estados são independentes (cada um começa do `reset`) e as
// fatias rodam em paralelo. Antes, o trecho principal do Chat (51 estados, 31
// linhas do tempo) era um roteiro só de ~138 s, e o resto esperava por ele.
const SHARD = Number(option('--shard', 8)) || 8;
const cost = (st) => 1 + (st.timeline ? 1 + st.timeline.end / 100 : 0);
const scenarios = [];
const regionShards = new Map();
for (const w of work) {
  w.data.regions.forEach((region, ri) => {
    if (onlyRegion && region.id !== onlyRegion) return;
    // O exemplo que a página põe à vista (`reveal` das regiões à mão, como os blocos do Chat).
    const reveal = PAGES[w.page].regions.find((r) => r.id === region.id)?.reveal ?? region.id;
    const open = `reset ${reveal}; origin ${region.id}${region.settle ? `; wait ${region.settle}` : ''}${region.loops ? '; clock 0' : ''}`;
    const shards = [[]];
    let load = 0;
    for (const state of region.states) {
      if (load + cost(state) > SHARD && shards.at(-1).length) { shards.push([]); load = 0; }
      shards.at(-1).push(state);
      load += cost(state);
    }
    const names = [];
    shards.forEach((states, si) => {
      const name = `num~${w.page}~${w.theme}~${ri}${shards.length > 1 ? `~${si}` : ''}`;
      const steps = ['motion reduce'];
      for (const state of states) {
        steps.push(open);
        steps.push(...state.steps.map((s) => docsStep(s, region.inflate)));
        if (state.wait) steps.push(`wait ${state.wait}`);
        steps.push(`scene ${state.name} ${region.id}`);
      }
      for (const state of states.filter((s) => s.timeline)) {
        steps.push('motion full', open);
        steps.push(...state.steps.map((s) => docsStep(s, region.inflate)));
        steps.push(`sample ${state.name}~tl ${ourTimes(state.timeline.end).join(',')} ${region.id}`, 'motion reduce');
      }
      names.push(name);
      scenarios.push({ name, page: w.data.page, theme: w.theme, script: steps.join('; '), work: w, ri, weight: states.reduce((n, st) => n + cost(st), 0) });
    });
    regionShards.set(`${w.page}~${w.theme}~${ri}`, { work: w, ri, names });
  });
}
// Os mais pesados primeiro: o último a terminar não é um longo que começou tarde.
scenarios.sort((a, b) => b.weight - a.weight);

const runDir = join(root, 'target', 'gate', 'numbers-out');
mkdirSync(runDir, { recursive: true });
// Só as saídas desta rodada saem: as das outras páginas ficam para o `--reuse`.
// Todas as saídas dos trechos desta rodada saem, também as de outro
// fatiamento (`--shard` diferente), senão uma fatia velha se misturaria.
if (!reuse) {
  rmSync(join(runDir, 'summary.tsv'), { force: true });
  const prefixes = [...regionShards.keys()].map((k) => `num~${k}`);
  for (const f of readdirSync(runDir)) {
    if (f.endsWith('.out.txt') && prefixes.some((p) => f === `${p}.out.txt` || f.startsWith(`${p}~`))) rmSync(join(runDir, f), { force: true });
  }
}
const listFile = join(runDir, 'scenarios.tsv');
if (!reuse) writeFileSync(listFile, scenarios.map((s) => [s.name, s.page, s.theme, s.script].join('\t')).join('\n'));
const sceneStart = Date.now();
if (scenarios.length && !reuse) {
  const cargo = spawnSync('cargo', ['test', '-p', 'coss-gpui-docs', 'numbers_scenes', '--', '--ignored', '--nocapture'], {
    cwd: root, encoding: 'utf8', windowsHide: true, maxBuffer: 1 << 28,
    env: { ...process.env, NUMBERS_SCENARIOS: listFile, NUMBERS_OUT: runDir, GATE_JOBS: option('--jobs', '8') },
  });
  if (!existsSync(join(runDir, 'summary.tsv'))) {
    console.log('FALHA a cena sem janela não rodou:');
    console.log((cargo.stdout + cargo.stderr).split('\n').filter((l) => /^error|panicked|could not compile/.test(l)).slice(0, 20).join('\n'));
    process.exit(1);
  }
}
const sceneSeconds = (Date.now() - sceneStart) / 1000;

// Diferenças conhecidas.
const baselineFile = join(root, 'tools', 'gate', 'numbers-baseline.json');
const baseline = existsSync(baselineFile) ? JSON.parse(readFileSync(baselineFile, 'utf8')).known ?? [] : [];
const fits = (pattern, value) => pattern === undefined || pattern === '*' || (pattern.startsWith('/') ? new RegExp(pattern.slice(1, -1)).test(String(value)) : pattern === String(value));
const known = (f) => baseline.find((k) => ['page', 'region', 'state', 'rule', 'type', 'slot', 'what'].every((key) => fits(k[key], f[key])));

/// Tira o `inflate` dos números do site (a caixa crescida do trecho).
const deflate = (n, i) => {
  if (!i) return n;
  const move = (r) => (Array.isArray(r) ? [r[0] - i, r[1] - i, r[2], r[3]] : { ...r, x: r.x - i, y: r.y - i });
  return {
    ...n, size: { w: n.size.w - 2 * i, h: n.size.h - 2 * i },
    container: n.container && move(n.container),
    boxes: n.boxes.map((b) => ({ ...b, rect: move(b.rect) })),
    texts: n.texts.map((t) => ({ ...t, ink: move(t.ink), line: move(t.line) })),
    icons: n.icons.map((x) => ({ ...x, rect: move(x.rect) })),
    images: n.images.map((x) => ({ ...x, rect: move(x.rect) })),
  };
};

/// O site mede cada estado na caixa do trecho tirada antes do gesto; o nosso
/// lado, na caixa depois dele (`scene … região`). Um exemplo centrado no
/// cartão que cresce (o Collapsible aberto) sobe junto com o cartão: os
/// números do site voltam à origem atual pelo deslocamento do contêiner
/// (`[data-slot=preview]`) em relação ao repouso, e, quando o contêiner é o
/// próprio trecho, o tamanho é o atual. Na linha do tempo, o nosso lado mede
/// todas as amostras na caixa do fim (`at`: o estado parado).
const rebase = (n, rest, at = n) => {
  const c = at.container && rectOf(at.container), rc = rest.container && rectOf(rest.container);
  if (!c || !rc) return n;
  const dx = c.x - rc.x, dy = c.y - rc.y;
  const self = Math.abs(rc.x) < 0.5 && Math.abs(rc.y) < 0.5 && Math.abs(rc.w - rest.size.w) < 0.5 && Math.abs(rc.h - rest.size.h) < 0.5;
  if (Math.abs(dx) < 0.01 && Math.abs(dy) < 0.01 && !(self && (Math.abs(c.w - n.size.w) > 0.5 || Math.abs(c.h - n.size.h) > 0.5))) return n;
  const move = (r) => (Array.isArray(r) ? [r[0] - dx, r[1] - dy, r[2], r[3]] : { ...r, x: r.x - dx, y: r.y - dy });
  return {
    ...n, size: self ? { w: c.w, h: c.h } : n.size,
    container: move(n.container),
    boxes: n.boxes.map((b) => ({ ...b, rect: move(b.rect) })),
    texts: n.texts.map((t) => ({ ...t, ink: move(t.ink), line: move(t.line) })),
    icons: n.icons.map((x) => ({ ...x, rect: move(x.rect) })),
    images: n.images.map((x) => ({ ...x, rect: move(x.rect) })),
  };
};
const rectOf = (a) => (Array.isArray(a) ? { x: a[0], y: a[1], w: a[2], h: a[3] } : a);

let unknownTotal = 0, knownTotal = 0, failTotal = 0;
const perPage = new Map();
const usedBaseline = new Set();
const baselineCount = new Map();
const countKnown = (k) => { usedBaseline.add(k); baselineCount.set(k, (baselineCount.get(k) ?? 0) + 1); };
for (const s of regionShards.values()) {
  const logs = s.names.map((n) => join(runDir, `${n}.out.txt`));
  const log = logs.join(', ');
  const lines = logs.flatMap((l) => (existsSync(l) ? readFileSync(l, 'utf8').split('\n') : []));
  const scenes = new Map();
  const failures = lines.filter((l) => /FALHOU|panicked/.test(l));
  for (const l of lines) {
    if (!l.startsWith('scene ')) continue;
    const json = JSON.parse(l.slice(6));
    scenes.set(json.name, json);
  }
  const region = s.work.data.regions[s.ri];
  const key = `${s.work.page}-${s.work.theme}`;
  if (!perPage.has(key)) perPage.set(key, { page: s.work.page, theme: s.work.theme, unknown: [], known: [], failures: [], regions: 0, states: 0 });
  const pageOut = perPage.get(key);
  pageOut.regions++;
  for (const f of failures) {
    // Uma falha de execução também pode ser conhecida (regra `execução`, o texto em `what`).
    const full = { page: s.work.page, region: region.id, state: '*', rule: 'execução', type: 'roteiro', slot: 'roteiro', what: f.trim() };
    const k = known(full);
    if (k) { countKnown(k); pageOut.known.push({ ...full, coss: '—', ours: '—', reason: k.reason }); } else pageOut.failures.push(`${region.id}: ${f.trim()}`);
  }
  const rest = region.states.find((st) => st.name === 'rest');
  const pageBg = rest.numbers.page ?? [255, 255, 255, 1];
  const restScene = scenes.get('rest');
  const restSite = siteItems(deflate(rest.numbers, region.inflate), pageBg);
  const restOurs = restScene ? ourItems(restScene, pageBg) : null;
  // Sem o repouso nosso, a margem dos outros estados não se filtra: todo
  // popup viraria "sobra". Falha de execução, não diferença.
  if (!restScene) { pageOut.failures.push(`${region.id}: o repouso não veio (roteiro: ${logs[0]})`); continue; }
  for (const state of region.states) {
    pageOut.states++;
    const scene = scenes.get(state.name);
    const record = (f) => {
      const full = { page: s.work.page, region: region.id, state: state.name, target: state.target, ...f };
      const k = known(full);
      if (k) { countKnown(k); pageOut.known.push({ ...full, reason: k.reason }); } else pageOut.unknown.push(full);
    };
    if (!scene) { pageOut.failures.push(`${region.id} ${state.name}: a amostra não veio (roteiro: ${log})`); continue; }
    const restN = deflate(rest.numbers, region.inflate);
    const result = compareSample(rebase(deflate(state.numbers, region.inflate), restN), scene, pageBg,
      state.name === 'rest' ? null : restSite, state.name === 'rest' ? null : restOurs);
    for (const f of result.findings) record(f);
    if (state.timeline) {
      const samples = [...scenes.values()].filter((x) => x.name.startsWith(`${state.name}~tl@`));
      if (!samples.length) { pageOut.failures.push(`${region.id} ${state.name}: linha do tempo sem amostra`); continue; }
      // Cada amostra do site guarda só o que se move; o que fica parado (a
      // caixa que contém um ícone, para a cor que se vê) vem do estado parado.
      // Um item que aparece em alguma amostra se move: não entra daqui.
      const moving = new Set(state.timeline.samples.flatMap((x) => ['boxes', 'texts', 'icons', 'images'].flatMap((k) => (x.numbers[k] ?? []).map((i) => i.path))));
      const still = (x) => {
        const n = { ...x };
        for (const kind of ['boxes', 'texts', 'icons', 'images']) {
          // Só de fundo: os parados não são acompanhados (já são comparados no estado parado).
          n[kind] = [...(state.numbers[kind] ?? []).filter((i) => !moving.has(i.path)).map((i) => ({ ...i, still: true })), ...(x[kind] ?? [])];
        }
        return n;
      };
      const timeline = { ...state.timeline, samples: state.timeline.samples.map((x) => ({ t: x.t, numbers: rebase(deflate(still(x.numbers), region.inflate), restN, deflate(state.numbers, region.inflate)) })) };
      for (const f of compareTimeline(timeline, samples, pageBg)) record(f);
    }
  }
}

// `--accept`: as diferenças novas viram diferenças conhecidas na base, uma
// entrada por página, regra, tipo e peça, com o motivo da primeira causa de
// `tools/gate/numbers-causes.json` que casa (sem causa: "a investigar", com
// um exemplo). Use só depois de corrigir o que for erro de porte.
if (args.includes('--accept')) {
  const causesFile = join(root, 'tools', 'gate', 'numbers-causes.json');
  const causes = existsSync(causesFile) ? JSON.parse(readFileSync(causesFile, 'utf8')).causes : [];
  const fitsCause = (c, f) => ['page', 'region', 'rule', 'type', 'slot', 'what', 'state'].every((key) => fits(c[key], f[key]));
  const groups = new Map();
  for (const p of perPage.values()) {
    for (const f of p.unknown) {
      const ci = causes.findIndex((c) => fitsCause(c, f));
      const key = JSON.stringify([f.page, f.rule, f.type, f.slot, ci]);
      if (!groups.has(key)) groups.set(key, { f, ci, count: 0, regions: new Set() });
      const g = groups.get(key);
      g.count++;
      g.regions.add(f.region);
    }
  }
  const data = existsSync(baselineFile) ? JSON.parse(readFileSync(baselineFile, 'utf8')) : { known: [] };
  for (const g of groups.values()) {
    const c = causes[g.ci];
    const entry = { page: g.f.page, rule: g.f.rule, type: g.f.type, slot: g.f.slot };
    // O que a causa restringe vale também na entrada (uma entrada larga casaria
    // diferenças futuras sem relação, Astra 01/12/2026).
    for (const key of ['state', 'what', 'region']) if (c?.[key]) entry[key] = c[key];
    entry.reason = c ? c.reason
      : `a investigar: ${g.f.what} (ex.: ${g.f.region} · ${g.f.state}, coss ${g.f.coss}, aqui ${g.f.ours}; ${g.count} caso(s) em ${g.regions.size} trecho(s))`;
    // O tipo vem da causa (`kind`: "não portado" ou "gpui").
    if (c?.kind) entry.kind = c.kind;
    data.known.push(entry);
  }
  writeFileSync(baselineFile, `${JSON.stringify(data, null, 2)}\n`);
  console.log(`base: ${groups.size} entrada(s) nova(s) em tools/gate/numbers-baseline.json (${[...groups.values()].filter((g) => g.ci < 0).length} a investigar)`);
}

// Relatório por página e tema.
const summary = [];
for (const [key, p] of perPage) {
  unknownTotal += p.unknown.length; knownTotal += p.known.length; failTotal += p.failures.length;
  const md = [`# Comparação numérica: ${p.page} (${p.theme})`, '', `${p.regions} trecho(s), ${p.states} estado(s); ${p.unknown.length} diferença(s) nova(s), ${p.known.length} conhecida(s), ${p.failures.length} falha(s) de execução.`, ''];
  if (p.failures.length) md.push('## Falhas de execução', '', ...p.failures.map((f) => `- ${f}`), '');
  const group = (list, title, withReason) => {
    if (!list.length) return;
    md.push(`## ${title}`, '');
    let last = '';
    for (const f of list) {
      const head = `### ${f.region} · ${f.state}${f.target ? ` (${f.target})` : ''}`;
      if (head !== last) { md.push(head, ''); last = head; }
      md.push(`- [${f.rule}] ${f.slot ?? f.type}: ${f.what} — coss ${f.coss}, aqui ${f.ours}${withReason ? ` (conhecida: ${f.reason})` : ''}`);
    }
    md.push('');
  };
  group(p.unknown, 'Diferenças novas', false);
  group(p.known, 'Diferenças conhecidas', true);
  writeFileSync(join(outDir, `${key}.md`), md.join('\n'));
  const rules = {};
  for (const f of p.unknown) rules[f.rule] = (rules[f.rule] ?? 0) + 1;
  summary.push(`${p.unknown.length || p.failures.length ? 'FALHA' : 'ok   '} números ${p.page} (${p.theme}): ${p.unknown.length} nova(s)${Object.keys(rules).length ? ` [${Object.entries(rules).map(([r, n]) => `${r} ${n}`).join(', ')}]` : ''}, ${p.known.length} conhecida(s)${p.failures.length ? `, ${p.failures.length} falha(s)` : ''} → target/parity/numbers/${key}.md`);
}
for (const line of summary) console.log(line);
// Contagem da base por tipo (decisão do usuário de 01/12/2026: a base só
// guarda componente não portado e limitação comprovada do GPUI). Cada entrada
// diz o tipo em `kind` ("não portado" ou "gpui"); sem ele, é dívida.
const byKind = {};
const tally = [];
for (const [k, n] of baselineCount) {
  const kind = k.kind ?? 'dívida';
  byKind[kind] = (byKind[kind] ?? 0) + n;
  tally.push({ n, kind, page: k.page, region: k.region, state: k.state, rule: k.rule, type: k.type, slot: k.slot, what: k.what, reason: k.reason });
}
tally.sort((a, b) => b.n - a.n);
// O escopo diz de que rodada é a contagem (uma página só não é a base inteira).
const scope = { pages: [...new Set(work.map((w) => w.page))], themes, region: onlyRegion };
writeFileSync(join(outDir, 'tally.json'), `${JSON.stringify({ scope, byKind, entries: tally }, null, 1)}\n`);
console.log(`base por tipo: ${Object.entries(byKind).map(([k, n]) => `${k} ${n}`).join(', ') || 'vazia'} → target/parity/numbers/tally.json`);
const stale = baseline.filter((k) => !usedBaseline.has(k) && pages.includes(k.page) && (!onlyRegion || k.region === onlyRegion));
for (const k of stale) console.log(`aviso diferença conhecida que não apareceu mais (tire da base): ${k.page} ${k.region ?? '*'} ${k.rule ?? '*'} ${k.what ?? ''}`);
// `--prune`: tira da base as entradas que não apareceram — só numa rodada
// completa e sã: a página inteira, os dois temas, sem `--region`, sem falha de
// execução nem número do coss faltando (senão a entrada sumiria por falta de
// amostra, não por ter sido corrigida). Pela posição: duplicatas iguais não
// levam junto a que foi usada.
if (args.includes('--prune') && stale.length) {
  if (onlyRegion || themes.length !== 2 || failTotal || missing.length) {
    console.log('aviso --prune ignorado: só poda numa rodada completa (dois temas, sem --region) sem falhas nem números faltando');
  } else {
    const data = JSON.parse(readFileSync(baselineFile, 'utf8'));
    const drop = new Set(stale.map((k) => baseline.indexOf(k)));
    data.known = data.known.filter((_, i) => !drop.has(i));
    writeFileSync(baselineFile, `${JSON.stringify(data, null, 2)}\n`);
    console.log(`base: ${stale.length} entrada(s) que não apareceram mais saíram de tools/gate/numbers-baseline.json`);
  }
}
console.log(`números: ${regionShards.size} trecho(s) em ${scenarios.length} roteiro(s), cena sem janela ${sceneSeconds.toFixed(1)} s, total ${((Date.now() - started) / 1000).toFixed(1)} s; ${unknownTotal} nova(s), ${knownTotal} conhecida(s), ${failTotal} falha(s)`);
process.exit(unknownTotal || failTotal || missing.length ? 1 : 0);
