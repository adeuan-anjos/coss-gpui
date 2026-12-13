// Um conjunto limitado de janelas camufladas para todas as páginas e temas.
// Cada comparador mantém seu relatório e suas verificações de cobertura.
import { fork } from 'node:child_process';
import { openSync, closeSync, readFileSync, mkdirSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { openDocs } from './docs-server.mjs';
import { PAGES } from './regions.mjs';
import { writePixelReport } from './pixel-report.mjs';

const [exe, rawJobs, ...args] = process.argv.slice(2);
const exact = args[0] === '--exact';
const pages = exact ? args.slice(1) : args;
const jobs = Number(rawJobs);
if (!exe || !Number.isInteger(jobs) || jobs < 1 || !pages.length ||
    pages.some(p => !Object.hasOwn(PAGES, p)) || new Set(pages).size !== pages.length) {
  throw Error('Lote de pixels inválido');
}
const root = process.cwd();
const output = join(root, 'target/parity', exact ? 'exact' : 'inkdiff');
mkdirSync(join(root, 'target/gate'), { recursive: true });
mkdirSync(output, { recursive: true });
const summary = [];
const measurements = [];
const pending = pages.sort((a, b) => PAGES[b].regions.length - PAGES[a].regions.length)
  .flatMap(page => ['dark', 'light'].map(theme => ({ page, theme })));
const parallel = Math.min(pending.length, 4, Math.max(1, Math.floor(jobs / 3)));
const slots = Array.from({ length: Math.min(10, jobs) }, () => ({ load: 0 }));
const captures = Math.min(6, Math.ceil(slots.length * 2 / parallel));
const threads = Math.max(1, Math.floor(jobs / parallel));
let opened = 0;

async function capture({ page, theme }, { script }) {
  const slot = slots.reduce((a, b) => a.load <= b.load ? a : b);
  slot.load++;
  try {
    if (!slot.docs) {
      opened++;
      slot.docs = openDocs({ root, exe, page: PAGES[page].page, theme, outDir: join(root, 'target/parity') });
    }
    const docs = await slot.docs;
    return await docs.run(script);
  } finally {
    slot.load--;
  }
}

async function compare(task) {
  const { page, theme } = task;
  const log = join(root, 'target/gate', (exact ? 'exact-' : 'pixels-') + page + '-' + theme + '.txt');
  const fd = openSync(log, 'w');
  let child;
  try {
    child = fork(new URL('./inkdiff.mjs', import.meta.url),
      [page, '--stored', '--theme', theme, '--jobs', String(captures), '--batch', String(threads), ...(exact ? ['--exact'] : [])],
      { stdio: ['ignore', fd, fd, 'ipc'], serialization: 'advanced', windowsHide: true });
  } finally {
    closeSync(fd);
  }
  child.on('message', async request => {
    const reply = { id: request.id };
    try { reply.shots = await capture(task, request); }
    catch (e) { reply.error = String(e); }
    if (child.connected) child.send(reply, () => {});
  });
  const code = await new Promise((resolve, reject) => {
    child.once('error', reject);
    child.once('close', resolve);
  });
  const prefix = 'pixels concluídos ' + page + ' ' + theme + ' ';
  const markers = readFileSync(log, 'utf8').split(/\r?\n/).filter(line => line.startsWith(prefix));
  if (markers.length !== 1 || !/^[1-9]\d*$/.test(markers[0].slice(prefix.length))) {
    console.error('FALHA pixels ' + page + ' (' + theme + '), código ' + code + '. Confira ' + log);
    process.exitCode = 1;
  } else {
    const report = JSON.parse(readFileSync(join(output, page + '-' + theme, 'pixels.json'), 'utf8'));
    if (report.page !== page || report.theme !== theme || report.exact !== exact ||
        report.states.length !== Number(markers[0].slice(prefix.length))) throw Error('Relatório incompleto: ' + log);
    measurements.push(...report.states.map(row => ({ ...row, page, theme })));
    summary.push({ page, theme, code, states: report.states.length, different: report.different,
      changed: report.states.reduce((n, s) => n + s.changed, 0) });
    if (code === 0) console.log(markers[0]);
    else if (exact && code === 4) process.exitCode ||= 4;
    else {
      console.error('FALHA pixels ' + page + ' (' + theme + '), código ' + code + '. Confira ' + log);
      process.exitCode = 1;
    }
  }
}

try {
  const lanes = await Promise.allSettled(Array.from({ length: parallel }, async () => {
    while (pending.length) await compare(pending.shift());
  }));
  const error = lanes.find(lane => lane.status === 'rejected');
  if (error) throw error.reason;
  const sum = key => summary.reduce((n, entry) => n + entry[key], 0);
  const states = sum('states'), different = sum('different'), changed = sum('changed');
  summary.sort((a, b) => a.page.localeCompare(b.page) || a.theme.localeCompare(b.theme));
  const totals = { exact, complete: summary.length === pages.length * 2, states, different, changed, results: summary };
  writeFileSync(join(output, 'summary.json'), JSON.stringify(totals, null, 2));
  writePixelReport(output, totals, measurements);
  console.log('RGBA do lote: ' + states + ' recortes, ' + different + ' diferentes, ' + changed + ' pixels divergentes. ' + output);
} finally {
  await Promise.all(slots.map(async slot => (await slot.docs)?.close()));
  console.log('lote de pixels: ' + opened + ' janelas para ' + pages.length + ' páginas em dois temas');
}
