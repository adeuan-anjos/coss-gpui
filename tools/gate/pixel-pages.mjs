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
import { dirname, join } from 'node:path';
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
// Do motor do portão, o que não muda o desenho nem a medida de uma página: os
// roteiros, a escolha deles e a ajuda do ponto de entrada.
const NOT_DRAWN = new Set(['docs/src/gate.rs', 'src/contracts.rs', 'tools/gate/select.mjs', 'tools/dev.ps1',
  'docs/src/page.rs', 'tools/gate/map.json']);
const engine = [...new Set([...map.engine.filter((f) => !NOT_DRAWN.has(f)), ...map.pixelEngine, 'docs/src/offscreen.rs',
  'tools/parity/numbers-store.mjs', 'target/coss-src/bun.lock', 'src/icons',
  'chat-search/src', 'chat-search/Cargo.toml', 'docs/src/pages/util.rs',
])].sort();
const common = createHash('sha256');
common.update(execFileSync('git', ['-C', join(root, 'target/coss-src'), 'rev-parse', 'HEAD']));
common.update(process.version);
common.update(JSON.stringify([map.shared, map.engine, map.pixelEngine, map.notPortedExamples]));
// O que só registra um componente novo não muda as outras páginas: a linha
// `mod x;`, a reexportação simples (`pub use x::{A, B};`, sem `as` nem `*`; quem
// usa `A` já depende do arquivo que o define), a versão do pacote e os alvos de
// teste do `Cargo.toml`.
function registration(f, data) {
  if (!data) return data;
  const text = () => data.toString('utf8').replace(/\r\n/g, '\n');
  if (f === 'src/lib.rs' || f === 'docs/src/main.rs') {
    return Buffer.from(text().replace(/^(?:pub(?:\([a-z]+\))? )?mod \w+;\n/gm, '')
      .replace(/^pub use [a-z_]+(?:::[a-z_]+)*::(?:\w+|\{[\w\s,]*\});\n/gm, (line) => (/\bas\b/.test(line) ? line : '')));
  }
  if (f === 'Cargo.toml') return Buffer.from(text().replace(/^version = .*\n/m, '').replace(/^\[\[test\]\]\n(?:[^[\n].*\n)*/gm, ''));
  if (f === 'docs/Cargo.toml') return Buffer.from(text().replace(/^version = .*\n/m, ''));
  if (f === 'Cargo.lock') return Buffer.from(text().replace(/(name = "coss-gpui[\w-]*"\nversion = )"[^"]*"/g, '$1'));
  return data;
}
// Do registro das páginas (`page.rs`), só as linhas da própria página.
function pageRegistry(name) {
  const text = readFileSync(join(root, 'docs/src/page.rs'), 'utf8').replace(/\r\n/g, '\n');
  const id = text.match(new RegExp('Self::(\\w+) => "' + name.replace(/[^\w ]/g, '\\$&') + '",'))?.[1];
  if (!id) throw Error('Página fora do registro de docs/src/page.rs: ' + name);
  return text.replace(/^\s*(?:(?:Self|PageId)::)?([A-Z]\w*)(?: => [^{}\n]*)?,\n/gm, (line, other) => (other === id ? line : ''));
}
// Os arquivos embutidos por `include_bytes!`/`include_str!` (as fotos dos exemplos).
function embedded(f) {
  if (!f.endsWith('.rs') || !existsSync(join(root, f))) return [];
  return [...readFileSync(join(root, f), 'utf8').matchAll(/include_(?:bytes|str)!\(\s*"([^"]+)"/g)]
    .map((m) => join(dirname(f), m[1]).replaceAll('\\', '/'));
}
const raw = new Map();
function append(hash, f) {
  if (!raw.has(f)) raw.set(f, registration(f, existsSync(join(root, f)) ? readFileSync(join(root, f)) : null));
  const data = raw.get(f);
  hash.update(JSON.stringify([f, data?.length ?? -1]));
  if (data) hash.update(data);
}
for (const f of engine) {
  const paths = expand(f);
  for (const path of paths.length ? paths : [f]) {
    append(common, path);
    for (const asset of embedded(path)) append(common, asset);
  }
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
  const uses = closure([config.module]);
  const files = [...new Set([...uses, ...[...uses].flatMap(embedded)])].filter((f) => f !== 'docs/src/page.rs').sort();
  const hash = common.copy();
  hash.update(pageRegistry(config.page));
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
