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
import { spawn, spawnSync } from 'node:child_process';
import { existsSync, mkdirSync, mkdtempSync, readFileSync, readdirSync, renameSync, rmSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { PAGES } from './regions.mjs';
import { cached, extractPage } from './numbers-extract.mjs';
import { Occurrences, digest } from '../gate/occurrences.mjs';
import { numbersFile } from './numbers-store.mjs';
import { readNumbers } from './numbers-store.mjs';
import { compareRegions, ourTimes } from './numbers-region.mjs';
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
// `--region A,B`: só esses trechos (o teste de um componente pede os trechos em que a peça aparece).
const onlyRegion = option('--region', null);
const regionSet = onlyRegion ? new Set(onlyRegion.split(',')) : null;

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
    const expected = PAGES[p].regions.filter((r) => !regionSet || regionSet.has(r.id));
    // Todo trecho pedido existe (um nome errado na lista não some calado).
    if (regionSet && expected.length !== regionSet.size) throw Error('Trecho desconhecido em --region ' + onlyRegion + ' (' + p + ')');
    if (!expected.length || expected.some((r) => data.regions.filter((x) => x.id === r.id).length !== 1)) {
      throw Error('Referência sem a região obrigatória: ' + p + '/' + (onlyRegion ?? '*'));
    }
    work.push({ page: p, theme, data, reference: digest(readFileSync(numbersFile(p, theme))) });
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
    if (regionSet && !regionSet.has(region.id)) return;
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
// O exemplo na mesma altura da janela que no site: o extrator o põe no meio
// da tela (`chromeRect`, limitado pelas pontas da página) e a documentação o
// punha no topo; os popups abriam com outro espaço até a borda (a altura do
// menu, os gatilhos do chat fora da janela). A documentação lê
// `COSS_DOCS_PLACE` (página, exemplo do `reset`, trecho, y no site) e rola até
// o trecho ficar no mesmo y.
// Com o número do processo: outra comparação pode rodar ao mesmo tempo.
const placeFile = join(runDir, `place-${process.pid}.tsv`);
const placed = new Map();
for (const w of work) {
  for (const region of w.data.regions) {
    const o = region.states.find((st) => st.name === 'rest')?.numbers.origin;
    const reveal = PAGES[w.page].regions.find((r) => r.id === region.id)?.reveal ?? region.id;
    const key = `${w.data.page}\t${reveal}`;
    if (o && !placed.has(key)) placed.set(key, `${key}\t${region.id}\t${o.y + (region.inflate ?? 0)}`);
  }
}
if (!reuse) writeFileSync(placeFile, [...placed.values()].join('\n'));
let sceneSummary = '';
let sceneStart = Date.now();
if (scenarios.length && !reuse) {
  // `NUMBERS_TEST_EXE`: o binário de teste já compilado (o teste de um
  // componente, `tools/gate/component.mjs`, compila tudo de uma vez antes).
  let exe = process.env.NUMBERS_TEST_EXE || null;
  // `NUMBERS_TEST_EXE_FILE`: o portão completo abre a comparação enquanto o
  // binário ainda compila (ler as referências leva segundos) e escreve o
  // caminho dele aqui quando fica pronto.
  const exeFile = process.env.NUMBERS_TEST_EXE_FILE;
  if (exeFile) {
    const deadline = Date.now() + 20 * 60_000;
    while (!existsSync(exeFile)) {
      if (Date.now() > deadline) throw Error('O binário de testes não ficou pronto em 20 minutos');
      Atomics.wait(new Int32Array(new SharedArrayBuffer(4)), 0, 0, 50);
    }
    exe = readFileSync(exeFile, 'utf8').trim();
    if (!existsSync(exe)) throw Error('Binário de testes ausente: ' + exe);
  }
  sceneStart = Date.now();
  // Vários processos, cada um com uma linha de execução: a fábrica de texto do
  // Windows (DirectWrite) é uma por processo e, com roteiros ao mesmo tempo
  // nela, às vezes escolhia outra fonte de reserva para o `⌘`, e a comparação
  // reprovava sem defeito (~1% das vezes, medido em 29/12/2026).
  if (!exe) {
    const cargo = spawnSync('cargo', ['test', '-p', 'coss-gpui-docs', '--no-run', '--message-format=json-render-diagnostics'], { cwd: root, encoding: 'utf8', windowsHide: true, maxBuffer: 1 << 28 });
    const built = (cargo.stdout ?? '').split('\n').filter((l) => l.startsWith('{"reason":"compiler-artifact"')).map((l) => JSON.parse(l))
      .filter((item) => item.target.name === 'coss-gpui-docs' && item.profile.test && item.executable);
    if (cargo.status !== 0 || built.length !== 1) {
      console.log('FALHA o teste da documentação não compila:');
      console.log(`${cargo.stderr}`.split('\n').filter((l) => /^error|-->/.test(l)).slice(0, 20).join('\n'));
      process.exit(1);
    }
    exe = built[0].executable;
    sceneStart = Date.now();
  }
  const processes = Math.max(1, Number(option('--jobs', '8')) || 8);
  // Um lote: fatias do mesmo trecho juntas (a primeira mede a página, as outras
  // reaproveitam), até um terço da parte de cada processo. O Chat pesa mais.
  const heavy = (x) => x.weight * (x.page === 'Chat' ? 4 : 1);
  const target = scenarios.reduce((n, x) => n + heavy(x), 0) / processes / 3;
  const batches = [];
  const regionOf = (x) => `${x.page}~${x.theme}~${x.ri}`;
  for (const x of [...scenarios].sort((a, b) => (regionOf(a) < regionOf(b) ? -1 : regionOf(a) > regionOf(b) ? 1 : b.weight - a.weight))) {
    const last = batches.at(-1);
    if (last && last.weight + heavy(x) <= target) { last.items.push(x); last.weight += heavy(x); } else batches.push({ items: [x], weight: heavy(x) });
  }
  batches.sort((a, b) => b.weight - a.weight);
  const summaries = [];
  // As alturas das páginas, divididas entre os processos desta rodada.
  const heights = mkdtempSync(join(runDir, 'heights-'));
  const errors = [];
  let nextBatch = 0;
  await Promise.all(Array.from({ length: Math.min(processes, batches.length) }, async () => {
    while (nextBatch < batches.length && !errors.length) {
      const ix = nextBatch++;
      const dir = join(runDir, `lote-${process.pid}-${ix}`);
      rmSync(dir, { recursive: true, force: true });
      mkdirSync(dir, { recursive: true });
      const list = join(dir, 'scenarios.tsv');
      writeFileSync(list, batches[ix].items.map((s) => [s.name, s.page, s.theme, s.script].join('\t')).join('\n'));
      const { code, out } = await new Promise((resolve) => {
        const child = spawn(exe, ['headless::numbers_scenes', '--exact', '--ignored', '--nocapture'], {
          cwd: join(root, 'docs'), windowsHide: true, stdio: ['ignore', 'pipe', 'pipe'],
          env: { ...process.env, NUMBERS_SCENARIOS: list, NUMBERS_OUT: dir, GATE_JOBS: '1', COSS_DOCS_PLACE: placeFile, COSS_DOCS_HEIGHTS: heights },
        });
        let out = '';
        for (const stream of [child.stdout, child.stderr]) { stream.setEncoding('utf8'); stream.on('data', (d) => { out = (out + d).slice(-20_000); }); }
        // O laço simulado tem prazo; isto é para o processo que não termina.
        const limit = setTimeout(() => { out += '\npanicked: o lote não terminou em 5 min'; child.kill(); }, 5 * 60_000);
        child.on('error', (e) => { clearTimeout(limit); resolve({ code: -1, out: String(e) }); });
        child.on('close', (code) => { clearTimeout(limit); resolve({ code: code ?? -1, out }); });
      });
      if (code !== 0 || !existsSync(join(dir, 'summary.tsv'))) { errors.push(`lote ${ix} (código ${code}): ${out.split('\n').filter((l) => /^error|panicked|FAILED/.test(l)).slice(0, 10).join('\n')}`); return; }
      summaries.push(readFileSync(join(dir, 'summary.tsv'), 'utf8').trimEnd());
      for (const s of batches[ix].items) renameSync(join(dir, `${s.name}.out.txt`), join(runDir, `${s.name}.out.txt`));
      rmSync(dir, { recursive: true, force: true });
    }
  }));
  rmSync(heights, { recursive: true, force: true });
  rmSync(placeFile, { force: true });
  if (errors.length) {
    console.log('FALHA a cena sem janela não rodou:');
    console.log(errors.join('\n'));
    process.exit(1);
  }
  sceneSummary = summaries.join('\n');
  writeFileSync(join(runDir, 'summary.tsv'), `${sceneSummary}\n`);
}
if (!reuse) {
  const pending = new Set(scenarios.map((s) => s.name));
  for (const line of sceneSummary.split(/\r?\n/)) {
    const [name, , , , timeout] = line.split('\t');
    if (!pending.delete(name) || timeout !== 'false') throw Error('Resumo inválido ou timeout: ' + name);
  }
  if (pending.size) throw Error('Roteiro ausente: ' + [...pending].join(', '));
}
const sceneSeconds = (Date.now() - sceneStart) / 1000;
const compareStart = Date.now();

// O portão só lê ocorrências já aprovadas em uma sessão da régua.
if (args.includes('--accept') || args.includes('--prune')) throw Error('A régua é congelada durante o port.');
const baselineFile = join(root, 'tools', 'gate', 'numbers-baseline.json');
const baseline = JSON.parse(readFileSync(baselineFile, 'utf8')).known;
const inScope = (k) => pages.includes(k.page) && themes.includes(k.theme) && (!regionSet || regionSet.has(k.region));
const scoped = baseline.filter(inScope);
const entriesOf = new Map();
// Entrada de um trecho que não existe mais também sobra (`resolvida`).
const leftover = new Set();
scoped.forEach((k, ix) => {
  const key = `${k.page}~${k.theme}~${k.region}`;
  if (!entriesOf.has(key)) entriesOf.set(key, []);
  entriesOf.get(key).push({ ...k, ix });
});
new Occurrences(scoped); // confere a base inteira: chave repetida, limite ou motivo inválido
{
  const known = new Set(work.flatMap((w) => w.data.regions.map((region) => `${w.page}~${w.theme}~${region.id}`)));
  scoped.forEach((k, ix) => { if (!known.has(`${k.page}~${k.theme}~${k.region}`)) leftover.add(ix); });
}



let unknownTotal = 0, knownTotal = 0, failTotal = 0;
const perPage = new Map();
const baselineCount = new Map();
const countKnown = (k) => { baselineCount.set(k, (baselineCount.get(k) ?? 0) + 1); };
const shards = [...regionShards.values()];
const jobs = shards.map(({ work: w, ri, names }) => ({
  page: w.page, theme: w.theme, reference: w.reference, ri, names, runDir,
  weight: scenarios.filter((x) => x.work === w && x.ri === ri).reduce((n, x) => n + x.weight, 0),
  approved: entriesOf.get(`${w.page}~${w.theme}~${w.data.regions[ri].id}`) ?? [],
}));
const threads = Math.max(1, Math.min(16, Number(option('--jobs', '8')) || 8));
const compared = await compareRegions(jobs, threads);
compared.forEach((result, i) => {
  const { page, theme } = jobs[i];
  const key = `${page}-${theme}`;
  if (!perPage.has(key)) perPage.set(key, { page, theme, unknown: [], known: [], failures: [], regions: 0, states: 0 });
  const pageOut = perPage.get(key);
  pageOut.regions++;
  pageOut.states += result.states;
  for (const kind of ['unknown', 'known', 'failures']) pageOut[kind].push(...result[kind]);
  for (const ix of result.used) countKnown(scoped[ix]);
  for (const ix of result.pending) leftover.add(ix);
});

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
  // Os mesmos achados, estruturados, para o relatório por componente (`tools/gate/component.mjs`).
  writeFileSync(join(outDir, `${key}.json`), JSON.stringify(p));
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
  tally.push({ n, ...k });
}
tally.sort((a, b) => b.n - a.n);
// O escopo diz de que rodada é a contagem (uma página só não é a base inteira).
const scope = { pages: [...new Set(work.map((w) => w.page))], themes, region: onlyRegion };
writeFileSync(join(outDir, 'tally.json'), `${JSON.stringify({ scope, byKind, entries: tally }, null, 1)}\n`);
console.log(`base por tipo: ${Object.entries(byKind).map(([k, n]) => `${k} ${n}`).join(', ') || 'vazia'} → target/parity/numbers/tally.json`);
for (const k of [...leftover].sort((x, y) => x - y).map((ix) => scoped[ix])) {
  const result = perPage.get(k.page + '-' + k.theme);
  if (!result || result.failures.length) continue;
  console.log('resolvida: ' + [k.page, k.region, k.state, k.theme, k.part, k.property].join(' / '));
}
console.log(`tempo dos números: cenas ${sceneSeconds.toFixed(1)} s, comparação ${((Date.now() - compareStart) / 1000).toFixed(1)} s`);
console.log(`números: ${regionShards.size} trecho(s), ${unknownTotal} nova(s), ${knownTotal} conhecida(s), ${failTotal} falha(s)`);
process.exit(unknownTotal || failTotal || missing.length ? 1 : 0);
