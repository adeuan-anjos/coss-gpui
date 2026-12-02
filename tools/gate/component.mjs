// O teste de um componente, em menos de 1 minuto com a compilação aquecida
// (sessão 2 do plano de testes, 02/12/2026). Pelo ponto de entrada:
//
//   tools/dev.ps1 component NOME [-Region ID] [-Theme dark|light] [-Known] [-Jobs N]
//
// NOME: a página do coss (`menu`, `chat`), um tipo (`ChatVoice`,
// `ChatDatePill`) ou um módulo (`chat_media`).
//
// 1. Compila uma vez só os alvos de teste (a biblioteca e a documentação com
//    os mesmos recursos; nada de executável à parte).
// 2. Ao mesmo tempo: a comparação numérica só da página dele (e, para um
//    tipo, só dos trechos em que a peça aparece no site), os roteiros dele
//    sem janela (os da página dele, os que o citam e, numa extensão, os
//    contratos das páginas que o desenham) e os testes do módulo e as travas
//    (`classes`, `origin`).
// 3. O relatório (`component-report.mjs`): cada diferença com o componente e
//    a peça, o valor do coss, o nosso, a diferença, o trecho que desenha a
//    peça (candidato à causa) e o comando que repete só aquele exemplo; a
//    caixa maior antes das peças que ela empurra. Extensão (sem original no
//    coss): os contratos no lugar da comparação.
// 4. Mudança em arquivo compartilhado (tema, estilo, Scroll Area): diz quais
//    outros componentes conferir no `tools/dev.ps1 full`.
//
// Relatório completo em target/component/NOME.md. Sai com 1 se houver
// diferença nova, falha de roteiro ou de teste; as conhecidas (base
// congelada) só aparecem.
import { spawn, spawnSync } from 'node:child_process';
import { existsSync, mkdirSync, readFileSync, readdirSync, rmSync, writeFileSync } from 'node:fs';
import { basename, join } from 'node:path';
import { PAGES } from '../parity/regions.mjs';
import { readNumbers } from '../parity/numbers-store.mjs';
import { dependencyGraph } from './graph.mjs';
import { candidates, contractProp, groupFindings, signed, r2 } from './component-report.mjs';

const root = new URL('../..', import.meta.url).pathname.replace(/^\/([A-Za-z]:)/, '$1');
const started = Date.now();
const secs = (t) => Math.round((Date.now() - t) / 100) / 10;
const args = process.argv.slice(2);
const opt = (name) => {
  const i = args.findIndex((a) => a.toLowerCase() === `-${name}` || a.toLowerCase() === `--${name}`);
  return i >= 0 ? args[i + 1] : null;
};
const flag = (name) => args.some((a) => a.toLowerCase() === `-${name}` || a.toLowerCase() === `--${name}`);
const positional = args.filter((a, i) => !a.startsWith('-') && !(i > 0 && /^--?(region|theme|jobs)$/i.test(args[i - 1])));
if (!positional.length) {
  console.log('Uso: tools/dev.ps1 component NOME [-Region ID] [-Theme dark|light] [-Known] [-Jobs N]');
  console.log('  NOME: página do coss (menu, chat), tipo (ChatVoice, ChatDatePill) ou módulo (chat_media).');
  console.log('  -Known mostra as diferenças conhecidas (base congelada) por inteiro no terminal.');
  console.log(`Páginas com original: ${Object.keys(PAGES).join(', ')}`);
  process.exit(2);
}
const name = positional[0];
const onlyRegion = opt('region');
const themes = opt('theme') ? [opt('theme')] : ['dark', 'light'];
const jobs = Number(opt('jobs') ?? 8) || 8;
const showKnown = flag('known');

const map = JSON.parse(readFileSync(join(root, 'tools/gate/map.json'), 'utf8'));
const graph = dependencyGraph(root, map);
const kebab = (s) => s.replace(/([a-z0-9])([A-Z])/g, '$1-$2').toLowerCase();
const fail = (msg) => { console.log(`FALHA ${msg}`); process.exit(2); };

// ---- quem é o componente -----------------------------------------------------
function srcFor(key) {
  const stem = key.replace(/-/g, '_');
  if (existsSync(join(root, 'src', stem + '.rs'))) return [`src/${stem}.rs`];
  if (existsSync(join(root, 'src', stem))) return readdirSync(join(root, 'src', stem)).filter((f) => f.endsWith('.rs')).map((f) => `src/${stem}/${f}`);
  return [];
}
function pageModule(title) {
  const p = Object.values(PAGES).find((x) => x.page === title);
  if (p) return p.module;
  const f = `docs/src/pages/${title.toLowerCase().replace(/ /g, '_')}.rs`;
  return existsSync(join(root, f)) ? f : null;
}
const docsPages = readdirSync(join(root, 'docs/src/pages')).filter((f) => f.endsWith('.rs')).map((f) => `docs/src/pages/${f}`);
const slotIn = (page, theme, slot) => {
  const data = readNumbers(page, theme);
  return data ? data.regions.filter((r) => r.states.some((st) => ['boxes', 'texts', 'icons', 'images'].some((k) => (st.numbers[k] ?? []).some((b) => (b.path ?? '').split('/').includes(slot))))).map((r) => r.id) : [];
};

const comp = { name, owner: [], pages: [], regions: null, words: [], draws: [], type: null };
const key = name.toLowerCase().replace(/_/g, '-');
if (PAGES[key]) {
  comp.owner = srcFor(key);
  comp.pages = [key];
  comp.words = [key, PAGES[key].page.toLowerCase()];
  comp.draws = [PAGES[key].module];
} else {
  const def = [...graph.text].find(([f, t]) => f.startsWith('src/') && new RegExp(`^pub\\s+(?:struct|enum|fn)\\s+${name}\\b`, 'm').test(t));
  const mod = graph.files.find((f) => f.startsWith('src/') && basename(f, '.rs') === name);
  if (def) {
    comp.type = name;
    comp.owner = [def[0]];
    const slot = kebab(name);
    const words = slot.split('-');
    // Sem a primeira palavra quando ela é o módulo (`ChatVoice` → `voice`).
    comp.words = [slot, words.slice(1).join('-'), words.slice(1).join(' ')].filter((w) => w.length >= 3);
    comp.draws = docsPages.filter((f) => new RegExp(`\\b${name}\\b`).test(graph.text.get(f) ?? ''));
    for (const [page, conf] of Object.entries(PAGES)) {
      if (!graph.closure([conf.module]).has(def[0])) continue;
      const regions = [...new Set(themes.flatMap((t) => slotIn(page, t, slot)))];
      if (regions.length) { comp.pages.push(page); comp.regions = { ...(comp.regions ?? {}), [page]: regions }; }
    }
  } else if (mod) {
    comp.owner = [mod];
    comp.words = [name.replace(/_/g, '-'), name.replace(/_/g, ' ')];
    // As páginas que citam o módulo ou um tipo público dele (`ChatVoice` no `chat_media`).
    const types = [...graph.text.get(mod).matchAll(/^pub\s+(?:struct|enum)\s+(\w+)/gm)].map((m) => m[1]);
    const cited = new RegExp(`\\b(?:${[name, ...types].join('|')})\\b`);
    comp.draws = docsPages.filter((f) => graph.closure([f]).has(mod) && cited.test(graph.text.get(f) ?? ''));
  } else fail(`componente desconhecido: '${name}'. Use uma página (${Object.keys(PAGES).join(', ')}), um tipo público (ChatVoice) ou um módulo (chat_media).`);
}
if (onlyRegion) {
  const page = comp.pages.find((p) => PAGES[p].regions.some((r) => r.id === onlyRegion));
  if (!page) fail(`trecho '${onlyRegion}' fora de ${comp.pages.join(', ') || 'nenhuma página com original'}`);
  comp.pages = [page];
  comp.regions = { [page]: [onlyRegion] };
}
const extension = comp.pages.length === 0;
console.log(`componente ${name}: ${comp.owner.join(', ')}${extension ? ' (extensão: contratos no lugar da comparação com o coss)' : ` · página(s) do coss: ${comp.pages.map((p) => p + (comp.regions?.[p] ? ` [${comp.regions[p].join(', ')}]` : '')).join(', ')}`}`);

// ---- 1. compilar uma vez -------------------------------------------------------
let t0 = Date.now();
const build = spawnSync('cargo', ['test', '-p', 'coss-gpui-docs', '-p', 'coss-gpui', '--lib', '--bins', '--test', 'classes', '--test', 'origin', '--no-run', '--message-format=json-render-diagnostics'],
  { cwd: root, encoding: 'utf8', windowsHide: true, maxBuffer: 1 << 28 });
const exes = {};
for (const line of build.stdout.split(/\r?\n/)) {
  if (!line.startsWith('{')) continue;
  const j = JSON.parse(line);
  if (j.reason === 'compiler-artifact' && j.executable) exes[`${j.target.name}:${j.target.kind[0]}`] = j.executable;
}
if (build.status !== 0) {
  console.log(build.stderr.split(/\r?\n/).filter((l) => /^(error|warning: unused)|-->/.test(l)).slice(0, 30).join('\n'));
  fail('não compila: corrija o erro acima e rode de novo');
}
const docsExe = exes['coss-gpui-docs:bin'];
const buildSeconds = secs(t0);

// ---- os roteiros dele ---------------------------------------------------------
const listFile = join(root, 'target', 'component', 'scenarios-' + process.pid + '.tsv');
mkdirSync(join(root, 'target', 'component'), { recursive: true });
const listing = spawnSync(docsExe, ['headless::gate_listing', '--exact', '--ignored', '-q'], { cwd: join(root, 'docs'), env: { ...process.env, GATE_LIST_OUT: listFile }, encoding: 'utf8', windowsHide: true });
if (listing.status !== 0 || !/test result: ok\. 1 passed/.test(listing.stdout) || !existsSync(listFile)) fail('a lista de roteiros não saiu (gate_listing)');
const scenarios = readFileSync(listFile, 'utf8').split(/\r?\n/).filter(Boolean).map((l) => {
  const [n, page, theme, anchor, coverage, suite, timed, win, script] = l.split('\t');
  return { name: n, page, theme, anchor, coverage, suite, timed, win, script };
});
rmSync(listFile, { force: true });
if (!scenarios.length || scenarios.some((s) => !s.name || !s.page || !s.script)) fail('lista de roteiros vazia ou incompleta');
const scenarioFiles = (s) => {
  const f = s.suite ? ['docs/src/pages/chat_history.rs', ...(map.suite[s.suite] ?? []), ...map.shared] : (map.docs[s.name] ?? [pageModule(s.page)].filter(Boolean));
  // `@suite:NOME` no mapa: os arquivos daquele roteiro da suíte.
  const files = f.flatMap((x) => (x.startsWith('@suite:') ? map.suite[x.slice(7)] ?? [] : [x]));
  const deps = graph.closure(files.filter((x) => !x.startsWith('@')));
  if (s.suite || (map.docs[s.name] ?? []).includes('@shared') || s.page === 'Chat History') for (const x of map.shared) deps.add(x);
  return deps;
};
const mentions = (s) => comp.words.some((w) => [s.name, s.anchor, s.script].some((x) => (x ?? '').toLowerCase().includes(w)));
const drawsPage = (s) => comp.draws.includes(pageModule(s.page));
const touches = scenarios.filter((s) => comp.owner.some((f) => scenarioFiles(s).has(f)));
const mine = touches.filter((s) => mentions(s) || (drawsPage(s) && (!comp.type || /\bcontracts\b/.test(s.script))));
const others = touches.length - mine.length;

// ---- 2. ao mesmo tempo: números, roteiros, testes ---------------------------
function run(cmd, argv, opts = {}) {
  return new Promise((resolve) => {
    const t = Date.now();
    const p = spawn(cmd, argv, { windowsHide: true, ...opts });
    let out = '';
    p.stdout.on('data', (d) => { out += d; });
    p.stderr.on('data', (d) => { out += d; });
    p.on('close', (code) => resolve({ code, out, seconds: secs(t) }));
  });
}
const headlessDir = join(root, 'target', 'gate', 'headless-docs');
// Nada de outra rodada: o resumo e as saídas dos roteiros escolhidos saem antes.
rmSync(join(headlessDir, 'summary.tsv'), { force: true });
for (const s of mine) rmSync(join(headlessDir, `${s.name}.out.txt`), { force: true });
const tasks = {};
if (!extension) {
  const regionArgs = [];
  if (onlyRegion) regionArgs.push('--region', onlyRegion);
  // Um tipo: só os trechos em que a peça aparece no site.
  // Uma página por vez: o comparador usa uma pasta só (`target/gate/numbers-out`).
  // O resultado de outra rodada sai antes: só vale o que esta gravar.
  tasks.numbers = (async () => {
    const out = [];
    for (const page of comp.pages) {
      for (const t of themes) rmSync(join(root, 'target', 'parity', 'numbers', `${page}-${t}.json`), { force: true });
      const regions = comp.regions?.[page];
      const x = await run('node', [join(root, 'tools/parity/numbers.mjs'), 'compare', page, '--theme', themes.length > 1 ? 'both' : themes[0], '--jobs', String(jobs), ...(regions ? ['--region', regions.join(',')] : regionArgs)],
        { cwd: root, env: { ...process.env, NUMBERS_TEST_EXE: docsExe } });
      out.push({ ...x, page, region: regions?.join(',') });
    }
    return out;
  })();
}
if (mine.length) {
  tasks.scenarios = run(docsExe, ['headless::headless_gate', '--exact', '--ignored', '--nocapture'],
    { cwd: join(root, 'docs'), env: { ...process.env, GATE_SCENARIOS: mine.map((s) => s.name).join(','), GATE_JOBS: '6' } });
}
const modPath = (f) => f.replace(/^src\//, '').replace(/(\/mod)?\.rs$/, '').replace(/\//g, '::') + '::';
tasks.tests = Promise.all([
  ...[...new Set(comp.owner.map(modPath))].map((m) => run(exes['coss_gpui:lib'], [m, '-q'], { cwd: root }).then((x) => ({ ...x, what: `testes de ${m.slice(0, -2)}` }))),
  run(exes['classes:test'], ['-q'], { cwd: root }).then((x) => ({ ...x, what: 'trava classes' })),
  run(exes['origin:test'], ['-q'], { cwd: root }).then((x) => ({ ...x, what: 'trava origin' })),
]);
const names = Object.keys(tasks);
const results = Object.fromEntries((await Promise.all(Object.values(tasks))).map((r, i) => [names[i], r]));

// ---- 3. relatório ------------------------------------------------------------
const md = [`# Teste do componente ${name}`, ''];
const tail = [];
const say = (line = '', both = true) => { console.log(line); if (both) md.push(line); };
let failures = 0;
const closure = (roots) => graph.closure(roots);
// As linhas mudadas desde o último commit (a edição em curso é a primeira suspeita).
const changedLines = new Map();
{
  let file = null;
  for (const l of spawnSync('git', ['diff', '-U0', 'HEAD', '--', 'src', 'docs/src'], { cwd: root, encoding: 'utf8', maxBuffer: 1 << 26 }).stdout.split(/\r?\n/)) {
    if (l.startsWith('+++ ')) { file = l.startsWith('+++ b/') ? l.slice(6) : null; continue; }
    const m = /^@@ -\S+ \+(\d+)(?:,(\d+))? @@/.exec(l);
    if (m && file) {
      if (!changedLines.has(file)) changedLines.set(file, new Set());
      for (let i = 0; i < Number(m[2] ?? 1); i++) changedLines.get(file).add(Number(m[1]) + i);
    }
  }
}
const suspects = { closure, owner: comp.owner[0], type: comp.type, changed: changedLines };
const repeat = (region, theme) => `tools/dev.ps1 component ${name}${region ? ` -Region ${region}` : ''}${theme ? ` -Theme ${theme}` : ''}`;
const fmtGroup = (g, full) => {
  const f = g.root;
  const D = f.delta;
  const diff = D.rect ? ['w', 'h', 'x', 'y'].map((k) => [k, D['d' + k]]).filter(([, v]) => Math.abs(v) >= 0.5).map(([k, v]) => `${k} ${signed(v)}`).join(', ') : (D.d == null ? '—' : signed(D.d));
  const out = [];
  const themesSeen = [...new Set(g.where.map((w) => w.split(' · ')[1]))];
  const statesSeen = [...new Set(g.where.map((w) => w.split(' · ')[0]))];
  out.push(`${f.known ? 'conhecida' : 'NOVA'} · ${comp.pages.length > 1 || comp.type ? f.page + ' · ' : ''}${f.region} · peça ${f.slot ?? f.type} (${f.rule}: ${f.what.replace(/ \[.*\]$/, '')})`);
  out.push(`    coss ${f.coss} · aqui ${f.ours} · diferença ${diff}`);
  out.push(`    em: ${statesSeen.slice(0, 6).join(', ')}${statesSeen.length > 6 ? ` (+${statesSeen.length - 6})` : ''} · ${themesSeen.join('+')}${f.known && full ? ` · motivo: ${String(f.reason).slice(0, 220)}` : ''}`);
  const cands = candidates({ root, ...suspects, finding: f });
  for (const c of cands.slice(0, full ? 4 : 2)) out.push(`    causa candidata ${c.file}:${c.line}  ${c.text.slice(0, 90)}  ← ${c.why}`);
  if (!cands.length) out.push('    causa candidata: nenhuma linha achada (confira o dono da peça)');
  if (g.pushed.length) {
    const shown = [...g.pushed].sort((a, b) => a.known - b.known).slice(0, full ? 8 : 3).map((p) => `${p.known ? "" : "NOVA "}${p.slot ?? p.type}${p.rule === 'animação' ? ' (animação)' : ''} ${p.delta.rect ? `x ${signed(p.delta.dx)} y ${signed(p.delta.dy)}` : p.what.replace(/ \[.*\]$/, '').slice(0, 40)}`);
    out.push(`    empurradas por ela (${g.pushed.length}): ${shown.join('; ')}${g.pushed.length > shown.length ? '; …' : ''}`);
  }
  out.push(`    repetir: ${repeat(f.region, themesSeen.length === 1 ? themesSeen[0] : null)}`);
  return out;
};

if (!extension) {
  const numOut = results.numbers;
  let all = [];
  let runFailures = [];
  for (const r of numOut) {
    if (r.code !== 0 && !/^números: /m.test(r.out)) { failures++; say(`FALHA números ${r.page}${r.region ? ' ' + r.region : ''}: o comparador não terminou (código ${r.code})`); say(r.out.split(/\r?\n/).slice(-8).join('\n')); continue; }
    // Código 1 sem diferença nova nos resultados (referência faltando ou
    // velha) também reprova: o comparador diz o motivo.
    if (r.code !== 0) { failures++; for (const l of r.out.split(/\r?\n/).filter((l) => /^FALHA/.test(l))) say(l); }
    for (const theme of themes) {
      const file = join(root, 'target', 'parity', 'numbers', `${r.page}-${theme}.json`);
      if (!existsSync(file)) { failures++; say(`FALHA números ${r.page} ${theme}: sem o resultado (${file})`); continue; }
      const p = JSON.parse(readFileSync(file, 'utf8'));
      const tag = (known) => (f) => ({ ...f, page: r.page, theme, known });
      all.push(...p.unknown.map(tag(false)), ...p.known.map(tag(true)));
      runFailures.push(...p.failures.map((x) => `${r.page} ${theme}: ${x}`));
    }
  }
  // Um tipo: as diferenças da peça dele (e das filhas) no detalhe; as das
  // outras peças do mesmo trecho só contadas, salvo as novas (nunca escondidas).
  const slot = comp.type ? kebab(comp.type) : null;
  const ofMine = (f) => !slot || (f.part ?? '').split(/[/:#~]/).includes(slot);
  const groups = groupFindings(all);
  // Uma diferença nova empurrada por uma raiz conhecida põe o grupo entre as novas.
  const isNew = (g) => !g.root.known || g.pushed.some((p) => !p.known);
  const fresh = groups.filter(isNew);
  const known = groups.filter((g) => !isNew(g) && ofMine(g.root));
  const elsewhere = groups.filter((g) => !isNew(g) && !ofMine(g.root));
  const nNew = all.filter((f) => !f.known).length;
  failures += nNew ? 1 : 0;
  failures += runFailures.length;
  say(`números (${Math.max(...numOut.map((r) => r.seconds))} s): ${nNew} diferença(s) nova(s) em ${fresh.length} causa(s); ${all.length - nNew} conhecida(s) em ${known.length + elsewhere.length} causa(s); ${runFailures.length} falha(s) de execução`);
  if (slot) say(`peça ${slot}: ${known.length} causa(s) conhecida(s) dela; ${elsewhere.length} de outras peças dos mesmos trechos (no fim do relatório)`);
  for (const x of runFailures) say(`FALHA ${x}`);
  for (const g of fresh) for (const l of fmtGroup(g, true)) say(l);
  const shown = showKnown ? known : known.slice(0, 3);
  // No terminal, curtas (salvo -Known); no relatório, inteiras.
  for (const g of shown) { for (const l of fmtGroup(g, showKnown)) console.log(l); md.push(...fmtGroup(g, true)); }
  if (known.length > shown.length) say(`  … mais ${known.length - shown.length} causa(s) conhecida(s) em target/component/${name}.md (-Known mostra todas aqui)`);
  for (const g of known.slice(shown.length)) for (const l of fmtGroup(g, true)) md.push(l);
  if (elsewhere.length) tail.push('', `## Outras peças dos mesmos trechos (${elsewhere.length} causa(s) conhecida(s))`, '', ...elsewhere.flatMap((g) => fmtGroup(g, true)));
}

// Roteiros e contratos.
if (mine.length) {
  const r = results.scenarios;
  const summary = join(headlessDir, 'summary.tsv');
  const rows = existsSync(summary) ? readFileSync(summary, 'utf8').split(/\r?\n/).filter(Boolean).map((l) => l.split('\t')) : [];
  say(`roteiros (${r.seconds} s): ${mine.map((s) => s.name).join(', ')}${others ? ` · mais ${others} roteiro(s) usam ${comp.owner.join(', ')} e ficam com o full` : ''}`);
  // O teste sai com código 1 quando um roteiro falha; sem falha achada nas saídas, o código manda.
  const before = failures;
  if (!rows.length) { failures++; say('FALHA os roteiros não rodaram:'); say(r.out.split(/\r?\n/).filter((l) => /error|panicked/.test(l)).slice(0, 10).join('\n')); }
  // A mesma falha em várias peças e roteiros vira uma entrada só: o texto
  // sem a peça é a chave; a primeira peça (a de fora, `row`, antes da
  // `lead` que ela empurra) e o primeiro roteiro ficam no detalhe.
  const entries = new Map();
  for (const s of mine) {
    const row = rows.find((x) => x[0] === s.name);
    const log = join(headlessDir, `${s.name}.out.txt`);
    const lines = existsSync(log) ? readFileSync(log, 'utf8').split(/\r?\n/).filter(Boolean) : [];
    const bad = lines.filter((l) => /FALHOU|panicked|passo desconhecido/.test(l));
    if (!row) bad.push('FALHOU sem resultado');
    else if (row.length !== 5) bad.push('FALHOU linha do resumo inválida');
    else if (row[4] !== 'false') bad.push('FALHOU o roteiro estourou o prazo');
    if (row && !lines.some((l) => /script: cobertura/.test(l))) bad.push('FALHOU o roteiro não terminou (sem a linha de cobertura)');
    if (lines.some((l) => /contratos: 0 partes/.test(l))) bad.push('FALHOU nenhuma parte medida');
    if (lines.some((l) => /script: pulado/.test(l))) bad.push('FALHOU pulado: a página não tem o que ele exercita');
    const contracts = lines.find((l) => /contratos: \d+ partes/.test(l));
    if (!bad.length) { say(`ok    ${s.name}${contracts ? ` (${/contratos: (.*)$/.exec(contracts)[1]})` : ''} - ${row[1]} s`); continue; }
    failures++;
    say(`FALHA ${s.name} - ${row?.[1] ?? '?'} s (${bad.length} falha(s))`);
    for (const b of new Set(bad)) {
      const m = /FALHOU contrato ([^:]+\/([\w-]+)): (.*)$/.exec(b) ?? /FALHOU \w+ ([^\s:]+\/([\w-]+))\b(.*)$/.exec(b);
      const text = m ? m[3].replace(/[\w-]+\/[\w-]+/g, 'PEÇA') : b;
      const sig = m ? text : b;
      if (!entries.has(sig)) entries.set(sig, { line: b, m, parts: new Set(), scenarios: new Set() });
      const e = entries.get(sig);
      if (m) {
        e.parts.add(m[1]);
        // A peça de fora (`row`) fica como a principal.
        if (m[2] === 'row' && e.m[2] !== 'row') { e.m = m; e.line = b; }
      }
      e.scenarios.add(s.name);
    }
  }
  if (r.code !== 0 && failures === before) { failures++; say(`FALHA os roteiros terminaram com código ${r.code} sem falha nas saídas: ${r.out.split(/\r?\n/).filter((l) => /panicked|error/.test(l)).slice(0, 3).join(' | ')}`); }
  for (const e of entries.values()) {
    say(`  ${e.line.replace(/^script: /, '')}`);
    if (e.parts.size > 1 || e.scenarios.size > 1) say(`    também: ${e.parts.size > 1 ? `peças ${[...e.parts].join(', ')}` : ''}${e.parts.size > 1 && e.scenarios.size > 1 ? ' · ' : ''}${e.scenarios.size > 1 ? `roteiros ${[...e.scenarios].join(', ')}` : ''}`);
    if (!e.m) continue;
    // Contrato: a peça, o valor, a regra e o trecho que a desenha.
    const [, part, kind, text] = e.m;
    const cur = /(-?\d+(?:\.\d+)?)/.exec(text)?.[1];
    const rule = /regra: (-?\d+(?:\.\d+)?)/.exec(text)?.[1];
    const d = cur != null && rule != null ? Number(cur) - Number(rule) : null;
    if (d != null) say(`    peça ${part} (${kind}): regra ${rule} · aqui ${r2(Number(cur))} · diferença ${signed(d)}`);
    const finding = { slot: null, rule: contractProp(text), what: text, delta: { rect: false, prop: contractProp(text), d } };
    for (const c of candidates({ root, ...suspects, finding, kind })) say(`    causa candidata ${c.file}:${c.line}  ${c.text.slice(0, 90)}  ← ${c.why}`);
    say(`    repetir: tools/dev.ps1 gate -Only ${[...e.scenarios][0]}`);
  }
} else say(`roteiros: nenhum roteiro do portão é deste componente${others ? ` (${others} usam ${comp.owner.join(', ')} e ficam com o full)` : ''}`);

// Testes e travas.
for (const t of results.tests) {
  const passed = /test result: ok\. (\d+) passed/.exec(t.out)?.[1] ?? '0';
  if (t.code === 0) say(`ok    ${t.what}: ${passed} teste(s) - ${t.seconds} s`);
  else { failures++; say(`FALHA ${t.what} - ${t.seconds} s`); say(t.out.split(/\r?\n/).filter((l) => /panicked|FAILED|assert|^----/.test(l)).slice(0, 10).map((l) => '    ' + l).join('\n')); }
}

// ---- 4. peças compartilhadas mudadas ---------------------------------------
const changed = [...new Set([...spawnSync('git', ['diff', '--name-only', 'HEAD'], { cwd: root, encoding: 'utf8' }).stdout.split(/\r?\n/),
  ...spawnSync('git', ['ls-files', '-o', '--exclude-standard'], { cwd: root, encoding: 'utf8' }).stdout.split(/\r?\n/)])]
  .filter((f) => /^(src|docs\/src)\/.*\.rs$/.test(f));
// O componente de cada página pelo código dele na biblioteca (a página da
// documentação usa a Scroll Area em volta de tudo e listaria todas).
// Direto: o código do componente cita a peça (`ScrollArea`, `scroll_area::`);
// por tabela, pelo grafo inteiro (que aproxima por nomes e alarga).
const pageSrc = Object.entries(PAGES).map(([k, c]) => [k, srcFor(k).length ? srcFor(k) : [c.module]]);
for (const f of changed) {
  const others = (list) => list.filter(([k]) => !comp.pages.includes(k)).map(([k]) => k);
  const direct = others(pageSrc.filter(([, src]) => src.some((s) => s === f || graph.uses.get(s)?.has(f))));
  const indirect = others(pageSrc.filter(([k, src]) => !direct.includes(k) && graph.closure(src).has(f)));
  const extUsers = scenarios.filter((s) => !mine.includes(s) && scenarioFiles(s).has(f)).map((s) => s.name);
  if (!direct.length && !indirect.length && !extUsers.length) continue;
  const engine = map.engine.includes(f) ? ' (motor: o full roda tudo)' : '';
  say(`aviso ${f} mudou e é compartilhado${engine}: confira no tools/dev.ps1 full${direct.length ? ` os componentes que o usam direto: ${direct.join(', ')}` : ''}${indirect.length ? `; por tabela, mais ${indirect.length} página(s)` : ''}${extUsers.length ? `; e ${extUsers.length} roteiro(s) de extensões e da conversa (${extUsers.slice(0, 4).join(', ')}${extUsers.length > 4 ? ', …' : ''})` : ''}`);
}

const total = secs(started);
say(`tempo: compilação ${buildSeconds} s, números ${results.numbers ? Math.max(...results.numbers.map((r) => r.seconds)) : 0} s, roteiros ${results.scenarios?.seconds ?? 0} s, testes ${Math.max(...results.tests.map((t) => t.seconds))} s, total ${total} s`);
writeFileSync(join(root, 'target', 'component', `${name}.md`), [...md, ...tail].join('\n') + '\n');
say(`${failures ? `FALHA ${failures}` : 'ok'} componente ${name} em ${total} s → target/component/${name}.md`, false);
process.exit(failures ? 1 : 0);
