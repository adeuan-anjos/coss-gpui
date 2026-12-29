// O veredito de uma comparação de pixels já feita, reaproveitado quando TUDO o
// que entra nela é idêntico: os bytes da nossa captura (a janela foi aberta,
// desenhada e lida de novo), os bytes da imagem do site, as medidas, as zonas e
// as regras, o código do comparador e a versão do Node. Nada aqui se baseia em
// nome, página ou data. A base aprovada fica de fora: é aplicada a cada rodada
// sobre os achados.
//
// Não guarda: a auditoria `exact`, comparação que falhou nem a que gravou uma
// folha de diagnóstico (a folha tem de existir na rodada que a cita).
// `COSS_COMPARE_FRESH=1` (o `-Recheck` e o lançamento) ignora o que há guardado.
import { createHash } from 'node:crypto';
import { existsSync, mkdirSync, readFileSync, readdirSync, renameSync, rmSync, statSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { threadId } from 'node:worker_threads';
import { isDeepStrictEqual } from 'node:util';

const here = new URL('.', import.meta.url).pathname.replace(/^\/([A-Za-z]:)/, '$1');
const dir = join(here, '../../target/gate/compare-cache');
const sha = (data) => createHash('sha256').update(data).digest('hex');
let code = null;
const files = new Map();
const fileHash = (path) => {
  if (!files.has(path)) files.set(path, sha(readFileSync(path)));
  return files.get(path);
};

export function keyOf(job) {
  code ??= [process.version, ...['compare-state.mjs', 'inkdiff-core.mjs', 'pixel-diff.mjs', 'png.mjs', 'compare-cache.mjs']
    .map((f) => fileHash(join(here, f)))];
  const hash = createHash('sha256').update(JSON.stringify(code));
  const plain = (value, key) => {
    if (key === 'sheetPath') return Boolean(value);
    if (key === 'chromePath' || key === 'oursPath') return value && fileHash(value);
    if (ArrayBuffer.isView(value)) return `${value.length}:${sha(value)}`;
    if (Array.isArray(value)) return value.map((v) => plain(v));
    if (value && typeof value === 'object') {
      // O nome da captura leva o do exemplo: não muda o que se compara.
      return Object.fromEntries(Object.keys(value).sort().filter((k) => !(k === 'name' && value.data)).map((k) => [k, plain(value[k], k)]));
    }
    return value === undefined ? null : value;
  };
  return hash.update(JSON.stringify(plain(job))).digest('hex');
}

/// O resultado guardado de `job`, ou o de `run()`, guardado se puder.
export function cachedCompare(job, run) {
  if (job.exact || !job.image) return run();
  const file = join(dir, `${keyOf(job)}.json`);
  if (process.env.COSS_COMPARE_FRESH !== '1' && existsSync(file)) {
    try { return JSON.parse(readFileSync(file, 'utf8')); } catch { /* ilegível: compara */ }
  }
  const result = run();
  const text = JSON.stringify(result);
  if (!result.pixels.diagnostic && isDeepStrictEqual(JSON.parse(text), result)) {
    mkdirSync(dir, { recursive: true });
    const part = `${file}.${process.pid}-${threadId}.tmp`;
    writeFileSync(part, text);
    try { renameSync(part, file); } catch { rmSync(part, { force: true }); }
  }
  return result;
}

/// Tira o que não é tocado há duas semanas.
export function pruneCompare(days = 14) {
  if (!existsSync(dir)) return;
  for (const f of readdirSync(dir)) {
    const file = join(dir, f);
    if (Date.now() - statSync(file).mtimeMs > days * 86_400_000) rmSync(file, { force: true });
  }
}
