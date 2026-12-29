// A comparação numérica de um trecho (`numbers.mjs compare`), numa
// `worker_thread` por núcleo: ler as cenas e casar os itens é CPU pura, e cada
// trecho é independente (a base aprovada também é por trecho).
import { existsSync, readFileSync } from 'node:fs';
import { join } from 'node:path';
import { Worker, isMainThread, parentPort } from 'node:worker_threads';
import { Occurrences, numericOccurrence } from '../gate/occurrences.mjs';
import { readNumbers } from './numbers-store.mjs';
import { compareSample, compareTimeline, siteItems, ourItems, rebase } from './numbers-compare.mjs';

export const ourTimes = (end) => {
  const out = [];
  for (let t = 0; t <= end; t += 16) out.push(t);
  return out;
};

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

/// Compara um trecho. `approved`: as entradas da base dele, cada uma com o
/// índice `ix`. Devolve os achados, os índices usados e os que sobraram.
export function compareRegion({ page, theme, reference, region, names, runDir, approved: entries }) {
  const ledger = new Occurrences(entries);
  const used = [];
  const s = { names };
  const logs = s.names.map((n) => join(runDir, `${n}.out.txt`));
  const log = logs.join(', ');
  const scenes = new Map();
  const failures = [];
  const focusFailures = new Map();
  for (const path of logs) {
    const lines = existsSync(path) ? readFileSync(path, 'utf8').split(/\r?\n/) : [];
    for (const [i, line] of lines.entries()) {
      if (line.startsWith('scene ')) {
        const scene = JSON.parse(line.slice(6));
        if (scenes.has(scene.name)) throw Error('Cena duplicada: ' + scene.name + ' em ' + path);
        scenes.set(scene.name, scene);
      } else if (/FALHOU|panicked/.test(line)) {
        // O foco é um gesto da referência. Só a cena imediatamente seguinte
        // da mesma fatia pode atribuir a ausência ao alvo daquele gesto.
        const match = /^script: FALHOU focus: nada focável em (\d+) (\d+)$/.exec(line);
        if (match && lines[i + 1]?.startsWith('scene ')) {
          const scene = JSON.parse(lines[i + 1].slice(6));
          focusFailures.set(scene.name, { line, x: Number(match[1]), y: Number(match[2]) });
        } else failures.push(line);
      }
    }
  }
  const pageOut = { unknown: [], known: [], failures: [], states: 0 };
  for (const f of failures) {
    pageOut.failures.push(region.id + ': ' + f.trim());
  }
  const rest = region.states.find((st) => st.name === 'rest');
  const pageBg = rest.numbers.page ?? [255, 255, 255, 1];
  const restScene = scenes.get('rest');
  const restSite = siteItems(deflate(rest.numbers, region.inflate), pageBg);
  const restOurs = restScene ? ourItems(restScene, pageBg) : null;
  // Sem o repouso nosso, a margem dos outros estados não se filtra: todo
  // popup viraria "sobra". Falha de execução, não diferença.
  if (!restScene) { pageOut.failures.push(`${region.id}: o repouso não veio (roteiro: ${logs[0]})`); return done(); }
  for (const state of region.states) {
    pageOut.states++;
    const scene = scenes.get(state.name);
    const record = (f) => {
      const full = { page: page, region: region.id, state: state.name, target: state.target, ...f };
      const context = { page: page, region: region.id, state: state.name, theme: theme, reference: reference };
      const occurrence = numericOccurrence(context, f);
      const { status, approved } = ledger.take(occurrence);
      if (status === 'conhecida') {
        used.push(approved.ix);
        pageOut.known.push({ ...full, reason: approved.reason });
      } else {
        const limit = approved ? ' (limite ' + approved.limit.join('/') + ', atual ' + occurrence.limit.join('/') + ')' : '';
        pageOut.unknown.push({ ...full, what: status + ': ' + full.what + limit + ' [' + occurrence.part + ']' });
      }
    };
    if (!scene) { pageOut.failures.push(`${region.id} ${state.name}: a amostra não veio (roteiro: ${log})`); continue; }
    const focus = focusFailures.get(state.name);
    if (focus && state.steps.length === 1 && state.steps[0][0] === 'focus') {
      const { x, y } = state.steps[0][1];
      if (focus.x === scene.region[0] + x - region.inflate && focus.y === scene.region[1] + y - region.inflate) {
        record({ rule: 'foco', type: state.target, part: state.target, property: `focus ${x} ${y}`, what: 'alvo sem foco no ponto da referência', coss: 'focável', ours: 'ausente' });
        focusFailures.delete(state.name);
      }
    }
    const restN = deflate(rest.numbers, region.inflate);
    const result = compareSample(rebase(deflate(state.numbers, region.inflate), restN), scene, pageBg,
      state.name === 'rest' ? null : restSite, state.name === 'rest' ? null : restOurs);
    for (const f of result.findings) record(f);
    if (state.timeline) {
      const samples = [...scenes.values()].filter((x) => x.name.startsWith(`${state.name}~tl@`));
      const expected = ourTimes(state.timeline.end);
      if (samples.length !== expected.length || expected.some((t) => !scenes.has(state.name + '~tl@' + t))) {
        pageOut.failures.push(region.id + ' ' + state.name + ': linha do tempo incompleta');
        continue;
      }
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
  for (const { line } of focusFailures.values()) pageOut.failures.push(region.id + ': ' + line);
  return done();
  function done() {
    return { ...pageOut, used, pending: [...ledger.pending.values()].map((k) => k.ix) };
  }
}

// Os números do site de uma página e tema, lidos uma vez por thread.
let last = null;
if (!isMainThread) {
  parentPort.on('message', ({ ix, job }) => {
    try {
      const key = `${job.page}~${job.theme}`;
      if (last?.key !== key) last = { key, data: readNumbers(job.page, job.theme) };
      parentPort.postMessage({ ix, result: compareRegion({ ...job, region: last.data.regions[job.ri] }) });
    } catch (error) {
      parentPort.postMessage({ ix, error: String(error?.stack ?? error) });
    }
  });
}

/// Compara todos os trechos, os mais pesados primeiro, e devolve os
/// resultados na ordem pedida. Uma thread que cai reprova a comparação.
export async function compareRegions(jobs, threads) {
  const results = Array(jobs.length);
  const queue = jobs.map((job, ix) => ({ ix, job })).sort((a, b) => b.job.weight - a.job.weight);
  const workers = Array.from({ length: Math.min(threads, jobs.length) }, () => new Worker(new URL(import.meta.url)));
  try {
    await Promise.all(workers.map((worker) => new Promise((resolve, reject) => {
      const next = () => { const task = queue.shift(); if (task) worker.postMessage(task); else resolve(); };
      worker.on('error', reject);
      worker.on('exit', (code) => reject(Error(`thread da comparação numérica saiu com código ${code}`)));
      worker.on('message', ({ ix, result, error }) => {
        if (error) { reject(Error(error)); return; }
        results[ix] = result;
        next();
      });
      next();
    })));
  } finally {
    await Promise.all(workers.map((worker) => worker.terminate()));
  }
  for (let ix = 0; ix < jobs.length; ix++) if (!results[ix]) throw Error('Trecho sem comparação: ' + jobs[ix].names[0]);
  return results;
}
