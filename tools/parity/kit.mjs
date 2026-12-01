// Onde está e como é um nome da API do GPUI e do GPUI Kit, nas versões fixadas
// pelo Cargo.lock: definição (assinatura com a documentação logo acima) e onde
// o coss-gpui já o usa. Em vez de ler o código da biblioteca com sed.
//
// Uso: node tools/parity/kit.mjs NOME [--all]   (fn, struct, enum, trait, type, const, macro;
//                                               --all: todas as definições, não só 8)
import { execFileSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import { existsSync, mkdirSync, readFileSync, readdirSync, statSync, writeFileSync } from 'node:fs';
import { dirname, join, relative } from 'node:path';

const name = process.argv[2];
if (!name || name.startsWith('-')) {
  console.log('Uso: tools/dev.ps1 kit NOME [--all]   ex.: tools/dev.ps1 kit with_animation; tools/dev.ps1 kit ScrollHandle');
  process.exit(2);
}
const all = process.argv.includes('--all');
const root = new URL('../..', import.meta.url).pathname.replace(/^\/([A-Za-z]:)/, '$1');

// As pastas dos crates gpui* fixados, em cache pelo hash do Cargo.lock.
const lock = createHash('sha256').update(readFileSync(join(root, 'Cargo.lock'))).digest('hex').slice(0, 16);
const cache = join(root, 'target', 'kit-packages.json');
let dirs = existsSync(cache) ? JSON.parse(readFileSync(cache, 'utf8')) : null;
if (dirs?.lock !== lock) {
  const meta = JSON.parse(execFileSync('cargo', ['metadata', '--format-version', '1', '--offline'], { cwd: root, maxBuffer: 1 << 28 }).toString());
  const list = meta.packages
    .filter((p) => /^gpui/.test(p.name) && !p.manifest_path.startsWith(root)
      && meta.resolve.nodes.some((n) => n.id === p.id) && existsSync(join(dirname(p.manifest_path), 'src')))
    .map((p) => ({ name: `${p.name} ${p.version}`, dir: dirname(p.manifest_path) }));
  dirs = { lock, list };
  mkdirSync(dirname(cache), { recursive: true });
  writeFileSync(cache, JSON.stringify(dirs));
}

function rsFiles(dir, out = []) {
  for (const n of readdirSync(dir)) {
    const p = join(dir, n);
    if (n === 'target' || n === 'tests' || n === 'examples' || n === 'benches') continue;
    if (statSync(p).isDirectory()) rsFiles(p, out);
    else if (n.endsWith('.rs')) out.push(p);
  }
  return out;
}

const def = new RegExp(`^\\s*(pub(\\([^)]*\\))?\\s+)?(async\\s+)?(unsafe\\s+)?(fn|struct|enum|trait|type|const|static|macro_rules!)\\s*${name}\\b`);
const hits = [];
for (const { name: crate, dir } of dirs.list) {
  for (const file of rsFiles(join(dir, 'src'))) {
    const lines = readFileSync(file, 'utf8').split('\n');
    lines.forEach((line, i) => {
      if (!def.test(line)) return;
      let start = i;
      while (start > 0 && /^\s*(\/\/\/|#\[)/.test(lines[start - 1])) start--;
      let end = i;
      while (end < lines.length - 1 && end - i < 12 && !/[{;]\s*$/.test(lines[end])) end++;
      const docs = lines.slice(Math.max(start, i - 8), i).filter((l) => /^\s*\/\/\//.test(l));
      hits.push({ where: `${crate} ${relative(dir, file).replace(/\\/g, '/')}:${i + 1}`, text: [...docs, ...lines.slice(i, end + 1)].map((l) => l.trimEnd()).join('\n') });
    });
  }
}
if (!hits.length) {
  console.log(`'${name}' sem definição nos crates gpui* fixados (${dirs.list.map((d) => d.name).join(', ')}). Método de trait? Procure o tipo (tools/dev.ps1 kit Tipo) ou rode com outro nome.`);
} else {
  for (const h of all ? hits : hits.slice(0, 8)) console.log(`== ${h.where}\n${h.text}`);
  if (!all && hits.length > 8) console.log(`(+${hits.length - 8} definições: --all)`);
}

// Usos no coss-gpui (até 5), para copiar o jeito que já funciona aqui.
const uses = [];
for (const file of [...rsFiles(join(root, 'src')), ...rsFiles(join(root, 'docs', 'src'))]) {
  readFileSync(file, 'utf8').split('\n').forEach((l, i) => {
    if (new RegExp(`\\b${name}\\b`).test(l) && !def.test(l)) uses.push(`${relative(root, file).replace(/\\/g, '/')}:${i + 1}: ${l.trim().slice(0, 110)}`);
  });
}
console.log(uses.length ? `usos no coss-gpui (${uses.length}):\n${uses.slice(0, 5).join('\n')}` : 'sem usos no coss-gpui');
