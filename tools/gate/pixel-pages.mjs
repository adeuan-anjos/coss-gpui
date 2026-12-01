// As páginas da comparação de pixels e a impressão digital de cada uma: o
// hash do arquivo da página, de tudo o que ela usa (grafo de `graph.mjs`), do
// `.mdx` do coss, das ferramentas de pixels (`pixelEngine` em `map.json`) e da
// base aceita. O portão completo só compara de novo as páginas cuja
// impressão mudou desde a última aprovação (`target/gate/pixels-pass.json`).
//
// Uso: node pixel-pages.mjs RAIZ_DO_COSS   (JSON na saída)
import { createHash } from 'node:crypto';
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
const baseline = numbers ? {} : JSON.parse(readFileSync(join(root, 'tools/gate/pixels-baseline.json'), 'utf8'));
const { closure } = dependencyGraph(root, map);
const { PAGES } = await import(new URL('../parity/regions.mjs', import.meta.url));

// Uma pasta em `pixelEngine` conta com tudo o que tem dentro.
function expand(path, out = []) {
  const full = join(root, path);
  if (!existsSync(full)) return out;
  if (statSync(full).isDirectory()) {
    for (const name of readdirSync(full)) expand(`${path}/${name}`, out);
  } else out.push(path);
  return out;
}
const engine = map.pixelEngine.flatMap((p) => expand(p)).sort();

const out = [];
for (const [key, config] of Object.entries(PAGES)) {
  const files = [...closure([config.module])].sort();
  const hash = createHash('sha256');
  // A própria referência do site: os números guardados ou o índice das imagens guardadas.
  // As imagens guardadas inteiras (índice e PNGs): trocar ou apagar um PNG
  // muda a impressão (Astra, 01/12/2026).
  const own = ['dark', 'light'].flatMap((t) => (numbers ? [`tools/parity/numbers/${key}-${t}.json.gz`]
    : expand(`tools/parity/pixels/${key}-${t}`).concat(existsSync(join(root, `tools/parity/pixels/${key}-${t}`)) ? [] : [`tools/parity/pixels/${key}-${t}/index.json`])));
  for (const f of [...files, ...engine, ...own, ...(config.mdx ? [config.mdx] : [])]) {
    hash.update(f);
    hash.update(existsSync(join(root, f)) ? readFileSync(join(root, f)) : 'ausente');
  }
  // A base de cada página: `{ count, reason }` (ou só o número, formato antigo).
  const base = baseline[key] === undefined ? null : (baseline[key].count ?? baseline[key]);
  hash.update(String(base ?? 'sem base'));
  out.push({
    page: key,
    name: config.page,
    hash: hash.digest('hex'),
    base,
    unmatched: config.unmatched ?? null,
  });
}
console.log(JSON.stringify(out));
