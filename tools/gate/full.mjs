// O portão completo (`tools/dev.ps1 full`): todas as etapas, com as que não
// dependem uma da outra ao mesmo tempo.
//
//   estático     reutilização, papéis, fmt
//   clippy       sem e com os motores
//   sem o fork   o app de amostra, os testes e os motores com o GPUI oficial
//   principal    documentação → portão (gate.ps1: janela, pixels e, quando os
//                testes compilam, números e roteiros sem janela)
//                testes → cada binário num processo, todos juntos
//
// Uma etapa barata que falha (estático, clippy, compilação) para tudo na hora;
// as outras terminam, para mostrar todas as falhas de uma vez. O que mede tempo
// real (vídeo) e falha com o computador ocupado roda de novo, sozinho, e vale o
// segundo resultado. O fechamento do vídeo já roda só sozinho. O carimbo que a entrega e o lançamento reaproveitam só é
// gravado aqui, com tudo aprovado e o código igual do começo ao fim.
//
// Os roteiros que medem animação na janela real (`reply`, ~17 s) só rodam antes
// do push e no lançamento (decisão do usuário de 29/12/2026); aqui, os mesmos
// passos rodam sem janela.
//
// Uso: node tools/gate/full.mjs [--recheck | --push]
import { execFile, execFileSync, spawn } from 'node:child_process';
import { createHash } from 'node:crypto';
import { existsSync, mkdirSync, readFileSync, renameSync, rmSync, writeFileSync } from 'node:fs';
import { constants, setPriority } from 'node:os';
import { dirname, join } from 'node:path';
import { mediaKey } from './media-key.mjs';

const root = new URL('../..', import.meta.url).pathname.replace(/^\/([A-Za-z]:)/, '$1').replace(/\/$/, '');
const recheck = process.argv.includes('--recheck');
const timedWindow = recheck || process.argv.includes('--push');
const ENGINES = 'coss-gpui/media-foundation,coss-gpui/pdfium,coss-gpui/wic,coss-gpui/shell';
const DENY = ['--', '-D', 'warnings'];
const started = Date.now();
const seconds = (from) => ((Date.now() - from) / 1000).toFixed(1).replace('.', ',');
const gateDir = join(root, 'target/gate');
const logs = join(gateDir, 'full');
rmSync(logs, { recursive: true, force: true });
mkdirSync(logs, { recursive: true });

const children = new Set();
const failures = [];
let stopped = false;

function stop() {
  stopped = true;
  for (const child of children) {
    try { execFileSync('taskkill', ['/PID', String(child.pid), '/T', '/F'], { stdio: 'ignore' }); } catch { /* já terminou */ }
  }
}

for (const signal of ['SIGINT', 'SIGBREAK', 'SIGTERM', 'SIGHUP']) {
  process.on(signal, () => {
    stop();
    console.log('tools/dev.ps1 full: interrompido');
    process.exit(130);
  });
}

/// Roda um programa até o fim. A saída inteira vai para `target/gate/full/`.
function run(name, file, args, { env = {}, cwd = root, onLine, priority, minutes = 20 } = {}) {
  if (stopped) return Promise.resolve({ code: -1, out: '', stopped: true });
  const from = Date.now();
  return new Promise((resolve) => {
    const child = spawn(file, args, { cwd, env: { ...process.env, ...env }, windowsHide: true, stdio: ['ignore', 'pipe', 'pipe'] });
    children.add(child);
    // O portão inteiro roda abaixo do normal (o usuário continua no PC). Dentro
    // dele, quem mede tempo real passa na frente (`NORMAL`; o
    // vídeo, que quase só espera, `HIGH`) e o que tem folga
    // usa só as sobras (`LOW`), para não atrasar quem segura o fim.
    if (priority && child.pid) try { setPriority(child.pid, constants.priority[`PRIORITY_${priority}`]); } catch { /* já terminou */ }
    const chunks = [];
    let rest = '';
    child.stdout.setEncoding('utf8');
    child.stderr.setEncoding('utf8');
    child.stdout.on('data', (d) => {
      chunks.push(d);
      if (!onLine) return;
      const lines = (rest + d).split(/\r?\n/);
      rest = lines.pop();
      lines.forEach(onLine);
    });
    child.stderr.on('data', (d) => chunks.push(d));
    let error = null;
    child.on('error', (e) => { error = e; });
    // Nada pode prender o portão para sempre.
    const limit = setTimeout(() => {
      error = Error(`FALHOU ${name}: não terminou em ${minutes} min`);
      try { execFileSync('taskkill', ['/PID', String(child.pid), '/T', '/F'], { stdio: 'ignore' }); } catch { /* já terminou */ }
    }, minutes * 60_000);
    child.on('close', (code) => {
      clearTimeout(limit);
      children.delete(child);
      const out = chunks.join('') + (error ? `\n${error}` : '');
      writeFileSync(join(logs, `${name.replace(/[^\p{L}\p{N}]+/gu, '-')}.txt`), out);
      resolve({ code: error ? -1 : code, out, seconds: seconds(from), stopped });
    });
  });
}

const report = (ok, name, time, detail = '') => console.log(`${ok ? 'ok   ' : 'FALHA'} ${name} (${time} s, aos ${seconds(started)})${detail}`);
const important = (out) => {
  const lines = out.split(/\r?\n/);
  const found = lines.filter((l) => /FALHA|FALHOU|FAILED|panicked|^error|^warning|^\s+-->|^Diff in|^---- /.test(l));
  return (found.length ? found : lines.filter(Boolean).slice(-20)).slice(0, 40);
};

/// Uma etapa: aprova com código 0. `fatal` para o resto na hora.
async function step(name, file, args, { fix = '', fatal = false, ...options } = {}) {
  const result = await run(name, file, args, options);
  if (result.stopped) return result;
  const ok = result.code === 0;
  report(ok, name, result.seconds);
  if (!ok) {
    failures.push(name);
    important(result.out).forEach((l) => console.log(`      ${l}`));
    if (fix) console.log(`      ${fix}`);
    if (fatal) stop();
  }
  return result;
}

const pwsh = (script, ...args) => ['pwsh', ['-NoProfile', '-NonInteractive', '-File', join(root, script), ...args]];

/// Compila com o Cargo e devolve os executáveis que ele informou (nunca
/// procurados por nome ou data: um binário velho passaria por novo).
async function build(name, args, { onExe, ...options } = {}) {
  const exes = [];
  const result = await step(name, 'cargo', [...args, '--message-format=json-render-diagnostics'], {
    ...options,
    fatal: true,
    onLine: (line) => {
      if (!line.startsWith('{"reason":"compiler-artifact"') || !line.includes('"executable":"')) return;
      const item = JSON.parse(line);
      const exe = { name: item.target.name, test: item.profile.test, exe: item.executable, dir: dirname(item.manifest_path) };
      exes.push(exe);
      onExe?.(exe);
    },
  });
  return result.code === 0 && !result.stopped ? exes : null;
}

// O conteúdo de tudo o que o portão testa, no começo e no fim da rodada.
const ignored = (f) => f.endsWith('.md') || f.startsWith('.agents/') || f.startsWith('.claude/');
function snapshot() {
  const list = execFileSync('git', ['-C', root, 'ls-files', '-coz', '--exclude-standard'], { encoding: 'utf8', maxBuffer: 1 << 26 });
  const hash = createHash('sha256');
  for (const f of [...new Set(list.split('\0'))].filter((x) => x && !ignored(x)).sort()) {
    const path = join(root, f);
    if (existsSync(path)) hash.update(`${f}\0`).update(readFileSync(path)).update('\0');
  }
  return hash.digest('hex');
}
/// A chave do carimbo, como o `gate.ps1 -Release` a calcula.
const stampKey = () => new Promise((resolve, reject) => {
  execFile('pwsh', ['-NoProfile', '-Command',
    `. '${join(root, 'tools/gate/lib.ps1')}'; Get-GateInputsHash -Root '${root}' -Exclude @('\\.md$', '^\\.agents/', '^\\.claude/')`],
  { encoding: 'utf8', windowsHide: true }, (error, out) => (error || !/^[0-9A-F]{64}$/.test(out.trim()) ? reject(error ?? Error(`chave do carimbo inválida: ${out}`)) : resolve(out.trim())));
});

async function fixed() {
  const fix = 'Rode tools/dev.ps1 quick (aplica o fmt).';
  await Promise.all([
    step('reutilização', 'node', ['tools/gate/check-reuse.mjs'], { fatal: true, fix: 'Confira a ação no TSX e use o componente compartilhado. Repita com tools/dev.ps1 reuse.' }),
    step('papéis (anti duplicação)', 'node', ['tools/gate/roles.mjs'], { fatal: true, fix: 'Use o componente dono do papel. Repita com tools/dev.ps1 reuse.' }),
    step('fmt', 'cargo', ['fmt', '--all', '--check'], { fatal: true, fix }),
    step('controles do comparador', 'node', ['tools/parity/selftest.mjs'], { fatal: true, fix: 'A régua deixou de pegar um defeito conhecido.' }),
  ]);
}

async function clippy() {
  const fix = 'Corrija os avisos acima (sem #[allow] para calar).';
  await step('clippy', 'cargo', ['clippy', '--workspace', '--all-targets', '-q', ...DENY], { fatal: true, fix, priority: 'LOW' });
  await step('clippy com os motores', 'cargo', ['clippy', '--workspace', '--all-targets', '-q', '--features', ENGINES, ...DENY], { fatal: true, fix, priority: 'LOW' });
}

// Quem instala o coss-gpui usa o GPUI oficial: o app de amostra compila sem o
// patch, com e sem os motores, abre fora da tela e desenha.
async function noFork() {
  const fix = 'Uma chamada só do fork escapou: dê a ela um caminho comum em src/engine.rs.';
  const base = ['--locked', '-q', '--manifest-path', 'tools/gate/no-fork/Cargo.toml', '--target-dir', 'target/no-fork'];
  const tests = ['smooth_wheel', 'sortable', 'data_table', 'disabled_text'];
  // O app e os testes em separado: juntos, o Cargo ligaria no app o
  // `test-support` que só os testes pedem, e ninguém instala o crate assim.
  const find = (exes, name) => {
    const found = exes.filter((e) => e.name === name);
    if (found.length !== 1) throw Error(`sem o fork: ${found.length} executáveis de ${name}`);
    return found[0];
  };
  const app = await build('sem o fork: compilar', ['build', ...base, '--bins'], { fix });
  if (!app) return;
  const window = step('sem o fork: janela', find(app, 'coss-gpui-no-fork').exe, [], { env: { NO_FORK_CHECK: '1' }, fix, minutes: 2 });
  const exes = await build('sem o fork: compilar os testes', ['test', '--no-run', ...base, ...tests.flatMap((t) => ['--test', t])], { fix });
  if (!exes) return;
  await Promise.all([
    window,
    ...tests.map((t) => step(`sem o fork: ${t}`, find(exes, t).exe, [], { cwd: find(exes, t).dir, fix, minutes: 5 })),
    step('sem o fork: motores', 'cargo', ['check', ...base, '--bins', '--features', 'engines'], { fatal: true, fix }),
  ]);
}

// Os testes que esperam o relógio de verdade: com prioridade, e de novo sozinhos
// se falharem com o computador ocupado.
const REAL_TIME = new Set(['media_foundation', 'search']);
// O de vídeo toca ~20 s e mede se fechar segura a interface (com as janelas do
// portão usando a placa, a medida não vale). Em duas partes: a reprodução junto
// das outras etapas e o fechamento sozinho, no fim. Só quando algo do que ele usa
// mudou desde a última aprovação (`media-key.mjs`), ou com --recheck.
const mediaPass = join(gateDir, 'media-pass.json');
const media = mediaKey(root).key;
// Com outro vídeo (`COSS_MF_CLOSE_VIDEO`) o teste sempre roda, e não vale de aprovação.
const otherVideo = Boolean(process.env.COSS_MF_CLOSE_VIDEO);
const mediaApproved = !recheck && !otherVideo && existsSync(mediaPass) && JSON.parse(readFileSync(mediaPass, 'utf8')).key === media;
// Quem vai testar de novo perde a aprovação antes: se reprovar, a próxima repete.
if (!mediaApproved) rmSync(mediaPass, { force: true });
const alone = [];

async function test({ name, exe, dir }) {
  const title = `teste ${name}`;
  const options = { cwd: dir, env: { CARGO_MANIFEST_DIR: dir }, minutes: 5 };
  if (!REAL_TIME.has(name)) {
    await step(title, exe, [], { ...options, fix: 'Corrija o teste e rode tools/dev.ps1 full.' });
    return;
  }
  let proof = 'test result: ok';
  if (name === 'media_foundation') {
    if (mediaApproved) { console.log(`ok    ${title} (reaproveitado: nada do que ele usa mudou desde a última aprovação)`); return; }
    alone.push({ title: `${title} (fechar)`, exe, proof: 'parte: fechar', options: { ...options, env: { ...options.env, COSS_MF_PART: 'fechar' } } });
    options.env.COSS_MF_PART = 'reproducao';
    proof = 'parte: reproducao';
  }
  const result = await run(title, exe, [], { ...options, priority: name === 'media_foundation' ? 'HIGH' : 'NORMAL' });
  if (result.stopped) return;
  // A linha de aprovação tem de aparecer: sem ela, nada foi testado.
  if (result.code === 0 && result.out.includes(proof)) { report(true, title, result.seconds); return; }
  important(result.out).slice(0, 4).forEach((l) => console.log(`      ${title}: ${l}`));
  console.log(`aviso ${title}: falhou com o computador ocupado; vai de novo, sozinho`);
  alone.push({ title, exe, proof, options });
}

// O código igual no começo e no fim é o mesmo que a chave lê no meio.
const before = snapshot();
const inputs = stampKey();
inputs.catch(() => {});
const stamp = join(gateDir, 'extension-pass.json');
rmSync(stamp, { force: true });
// O portão começa junto da compilação e lê aqui os caminhos dos binários.
const testExe = join(gateDir, 'full-test-exe.txt');
const docsExe = join(gateDir, 'full-docs-exe.txt');
for (const f of [testExe, docsExe]) rmSync(f, { force: true });
const tell = (file, text) => { writeFileSync(`${file}.tmp`, text); renameSync(`${file}.tmp`, file); };

// Cada parte só espera o que precisa: a janela e os pixels, da documentação; os
// números e os roteiros sem janela, do binário de testes dela; e cada binário
// de teste roda assim que fica pronto. O clippy vem por último, para não
// disputar o processador com a compilação que segura as outras.
async function main() {
  await step('pdfium (DLL fixada dos testes)', ...pwsh('tools/media/fetch-pdfium.ps1'), { fatal: true, fix: 'Sem rede: copie a pdfium.dll fixada para target/pdfium ou defina COSS_PDFIUM.' });
  await Promise.all([
    windows(),
    testBinaries(),
    step('comparação com o coss e roteiros', ...pwsh('tools/gate/gate.ps1', '-Full', '-ExeFile', docsExe, '-TestExeFile', testExe, ...(timedWindow ? [] : ['-NoTimedWindow']),
      ...(recheck ? ['-NumbersAll', '-PixelsAll'] : [])), { fix: 'Leia o FALHA de cada linha; a saída completa está em target/gate/full/.' }),
  ]);
}

// A documentação tem a própria pasta de compilação: na dos testes, um Cargo
// esperaria o outro.
async function windows() {
  const docs = await build('compilar a documentação', ['build', '-q', '-p', 'coss-gpui-docs', '--target-dir', 'target/janela'], { fix: 'Corrija o erro de compilação.' });
  if (!docs) return;
  const app = docs.filter((e) => e.name === 'coss-gpui-docs' && !e.test);
  if (app.length !== 1) throw Error('O Cargo não informou um único executável da documentação.');
  tell(docsExe, app[0].exe);
}

async function testBinaries() {
  const running = [];
  const exes = await build('compilar os testes', ['test', '--no-run', '--workspace', '-q', '--features', ENGINES], {
    fix: 'Corrija o erro de compilação.',
    onExe: (exe) => {
      if (!exe.test) return;
      running.push(test(exe));
      if (exe.name === 'coss-gpui-docs') tell(testExe, exe.exe);
    },
  });
  if (!exes) return;
  const bins = exes.filter((e) => e.test);
  if (!bins.length || running.length !== bins.length) throw Error(`${bins.length} binários de teste compilados e ${running.length} executados`);
  const docsTest = bins.filter((e) => e.name === 'coss-gpui-docs');
  if (docsTest.length !== 1) throw Error('O Cargo não informou um único executável de testes da documentação.');
  await Promise.all([
    ...running,
    clippy(),
    step('testes da documentação do código', 'cargo', ['test', '--doc', '--workspace', '-q', '--features', ENGINES], { priority: 'LOW' }),
  ]);
}

try {
  await Promise.all([fixed(), noFork(), main()]);
  for (const { title, exe, proof, options } of alone) {
    const result = await step(title, exe, [], { ...options, fix: 'Rodou sozinho: é defeito, não carga.' });
    if (!result.stopped && result.code === 0 && !result.out.includes(proof)) throw Error(`${title}: saiu sem testar`);
  }
} catch (error) {
  failures.push(String(error?.message ?? error));
  console.log(`FALHA ${error?.stack ?? error}`);
} finally {
  if (children.size) stop();
}

// Também numa rodada reprovada: as páginas aprovadas nela ficam guardadas.
if (snapshot() !== before) {
  failures.push('código mudou');
  // As páginas aprovadas nesta rodada podem ser do código de antes da edição.
  for (const f of ['numbers-engines-pass.json', 'pixels-pass.json', 'media-pass.json']) rmSync(join(gateDir, f), { force: true });
  console.log('FALHA o código mudou durante a rodada: o que foi testado não é o que está no disco. Rode de novo sem editar.');
}
if (failures.length) {
  console.log(`tools/dev.ps1 full: ${failures.length} falha(s) em ${seconds(started)} s: ${failures.join('; ')}. Saídas completas em target/gate/full/.`);
  process.exit(1);
}
const partial = JSON.parse(readFileSync(join(gateDir, 'gate-result.json'), 'utf8'));
writeFileSync(stamp, JSON.stringify({ inputs: await inputs, exe: partial.exe, scenarios: partial.scenarios, seconds: Math.round((Date.now() - started) / 1000), recheck, timedWindow, at: new Date().toISOString() }, null, 2));
if (!mediaApproved && !otherVideo) writeFileSync(mediaPass, JSON.stringify({ key: media, at: new Date().toISOString() }));
