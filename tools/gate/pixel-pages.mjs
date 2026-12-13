// As páginas da comparação de pixels e a impressão digital de cada uma: o
// hash do arquivo da página, de tudo o que ela usa (grafo de `graph.mjs`), do
// `.mdx` do coss, das ferramentas de pixels (`pixelEngine` em `map.json`) e da
// base aceita. O portão completo só compara de novo as páginas cuja
// impressão mudou desde a última aprovação (`target/gate/pixels-pass.json`).
//
// Uso: node pixel-pages.mjs RAIZ_DO_COSS   (JSON na saída)
import { createHash } from 'node:crypto';
import { execFileSync } from 'node:child_process';
import { existsSync, readFileSync, readdirSync, statSync } from 'node:fs';
import { join } from 'node:path';
import { dependencyGraph } from './graph.mjs';

const root = process.argv[2];
if (!root) {
  console.error('Uso: node tools/gate/pixel-pages.mjs RAIZ_DO_COSS [numbers]');
  process.exit(2);
}
// `numbers`: a mesma impressão para a comparação numérica (motor
// `numbersEngine` do mapa; a base dela entra pelo motor).
const numbers = process.argv[3] === 'numbers';
const map = JSON.parse(readFileSync(join(root, 'tools/gate/map.json'), 'utf8'));
if (numbers) map.pixelEngine = map.numbersEngine;
const baseline = JSON.parse(readFileSync(join(root, 'tools/gate', numbers ? 'numbers-baseline.json' : 'pixels-baseline.json'), 'utf8')).known;
const { PAGES } = await import(new URL('../parity/regions.mjs', import.meta.url));
const refs = readdirSync(join(root, 'tools/parity/numbers')).filter((f) => f.endsWith('-dark.json.gz'));
for (const f of refs) {
  const page = f.slice(0, -'-dark.json.gz'.length);
  if (!PAGES[page]) throw Error('Página obrigatória sem par: ' + page);
}
if (!refs.length) throw Error('Nenhuma referência numérica');
const { closure } = dependencyGraph(root, map);

// Uma pasta em `pixelEngine` conta com tudo o que tem dentro.
function expand(path, out = []) {
  const full = join(root, path);
  if (!existsSync(full)) return out;
  if (statSync(full).isDirectory()) {
    for (const name of readdirSync(full)) expand(`${path}/${name}`, out);
  } else out.push(path);
  return out;
}
const engine = [...new Set([...map.engine, ...map.pixelEngine,
  'tools/parity/numbers-store.mjs', 'target/coss-src/bun.lock', 'src/icons',
  'chat-search/src', 'chat-search/Cargo.toml', 'docs/src/pages/util.rs',
])].sort();
const common = createHash('sha256');
common.update(execFileSync('git', ['-C', join(root, 'target/coss-src'), 'rev-parse', 'HEAD']));
common.update(process.version);
function append(hash, f) {
  const path = join(root, f);
  const data = existsSync(path) ? readFileSync(path) : null;
  hash.update(JSON.stringify([f, data?.length ?? -1]));
  if (data) hash.update(data);
}
for (const f of engine) {
  const paths = expand(f);
  for (const path of paths.length ? paths : [f]) append(common, path);
}

const out = [];
for (const [key, config] of Object.entries(PAGES)) {
  const stored = JSON.parse(readFileSync(join(root, 'tools/parity/pixels', key + '-dark', 'index.json'), 'utf8'));
  for (const id of Object.keys(stored.regions)) {
    if (!config.regions.some((region) => region.id === id)) throw Error(key + ': exemplo obrigatório sem par: ' + id);
  }
  const allowed = map.notPortedExamples?.[key] ?? [];
  for (const id of config.unmatched?.site ?? []) {
    if (!allowed.includes(id)) throw Error(key + ': particle obrigatório sem par: ' + id);
  }
  const files = [...closure([config.module])].sort();
  const hash = common.copy();
  // A própria referência do site: os números guardados ou o índice das imagens guardadas.
  // As imagens guardadas inteiras (índice e PNGs): trocar ou apagar um PNG
  // muda a impressão (Astra, 01/12/2026).
  const own = ['dark', 'light'].flatMap((t) => (numbers ? [`tools/parity/numbers/${key}-${t}.json.gz`]
    : expand(`tools/parity/pixels/${key}-${t}`).concat(existsSync(join(root, `tools/parity/pixels/${key}-${t}`)) ? [] : [`tools/parity/pixels/${key}-${t}/index.json`])));
  // A pista de pixels também usa os números para abrir estados e medir halos.
  if (!numbers) for (const t of ['dark', 'light']) own.push('tools/parity/numbers/' + key + '-' + t + '.json.gz');
  for (const f of [...files, ...own, ...(config.mdx ? [config.mdx] : [])]) append(hash, f);
  hash.update(JSON.stringify(baseline.filter((entry) => entry.page === key)));
  out.push({
    page: key,
    name: config.page,
    hash: hash.digest('hex'),
    unmatched: config.unmatched ?? null,
  });
}
console.log(JSON.stringify(out));
