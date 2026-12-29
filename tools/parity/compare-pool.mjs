// Um `worker_thread` por núcleo para a comparação de pixels
// (`compare-state.mjs`): decodificar PNG e procurar manchas é CPU pura, e cada
// estado é independente.
//
//   const pool = comparePool(threads);
//   const { findings, lines } = await pool.run(job);
//   await pool.close();

import { Worker, isMainThread, parentPort } from 'node:worker_threads';
import { availableParallelism } from 'node:os';
import { compareState, resetDrift } from './compare-state.mjs';
import { cachedCompare } from './compare-cache.mjs';

if (!isMainThread) {
  parentPort.on('message', ({ id, job }) => {
    try {
      const result = job.checkPath ? resetDrift(job) : cachedCompare(job, () => compareState(job));
      parentPort.postMessage({ id, result });
    } catch (error) {
      parentPort.postMessage({ id, error: String(error?.stack ?? error) });
    }
  });
}

export function comparePool(threads = Math.max(1, Math.min(16, availableParallelism() - 2))) {
  const workers = Array.from({ length: threads }, () => new Worker(new URL(import.meta.url)));
  const idle = [...workers];
  const waiting = [];
  const pending = new Map();
  let next = 0;
  // Uma thread que cai rejeita o que ela estava fazendo (senão a comparação
  // ficaria esperando para sempre).
  const fail = (worker, error) => {
    for (const [id, entry] of pending) {
      if (entry.worker === worker) { pending.delete(id); entry.reject(error); }
    }
  };
  for (const worker of workers) {
    worker.on('error', (error) => fail(worker, error));
    worker.on('exit', (code) => { if (code !== 0) fail(worker, new Error(`thread de comparação saiu com código ${code}`)); });
    worker.on('message', ({ id, result, error }) => {
      const { resolve, reject } = pending.get(id);
      pending.delete(id);
      idle.push(worker);
      if (waiting.length) waiting.shift()();
      if (error) reject(new Error(error));
      else resolve(result);
    });
  }
  return {
    threads,
    async run(job) {
      if (!idle.length) await new Promise((resolve) => waiting.push(resolve));
      const worker = idle.pop();
      const id = next++;
      return new Promise((resolve, reject) => {
        pending.set(id, { resolve, reject, worker });
        worker.postMessage({ id, job });
      });
    },
    close: () => Promise.all(workers.map((w) => w.terminate())),
  };
}
