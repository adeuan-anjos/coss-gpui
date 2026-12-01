// O que portar de um componente do coss, numa resposta só, da cópia local
// `target/coss-src` (commit do `coss-manifest.txt`; `tools/dev.ps1 coss -Fetch`):
// o `.tsx`, os imports locais, as dependências do registro (`public/r/<nome>.json`,
// em árvore e sem repetição), as variáveis de tema e os exemplos do `.mdx` na
// ordem (título, particle, arquivo), com o que já existe no coss-gpui.
//
// Uso: node tools/parity/coss.mjs NOME            índice (caminhos e linhas)
//      node tools/parity/coss.mjs NOME --source   e o código do .tsx e dos particles
//                                                (sem imports nem linhas vazias)
import { existsSync, readFileSync } from 'node:fs';
import { join } from 'node:path';
import { COSS_SRC, previewWidth } from './pages.mjs';

const name = process.argv[2];
const withSource = process.argv.includes('--source');
if (!name || name.startsWith('-')) {
  console.log('Uso: tools/dev.ps1 coss NOME [--source]   (NOME como no coss: badge, input-group, alert-dialog)');
  console.log('     tools/dev.ps1 coss -Fetch            busca a fonte no commit do coss-manifest.txt');
  process.exit(2);
}
const root = new URL('../..', import.meta.url).pathname.replace(/^\/([A-Za-z]:)/, '$1');
const UI = 'apps/ui';
const at = (p) => join(COSS_SRC, p);
if (!existsSync(at(UI))) {
  console.log('FALHA sem a fonte do coss em target/coss-src: rode tools/dev.ps1 coss -Fetch');
  process.exit(1);
}
const lines = (p) => readFileSync(at(p), 'utf8').split('\n').length;
const snake = (n) => n.replace(/-/g, '_');
const json = (n) => {
  const p = at(`${UI}/public/r/${n}.json`);
  return existsSync(p) ? JSON.parse(readFileSync(p, 'utf8')) : null;
};
const ported = (n) => ['src', 'src/chat'].map((d) => `${d}/${snake(n)}.rs`).find((p) => existsSync(join(root, p)))
  ?? (existsSync(join(root, 'src', snake(n), 'mod.rs')) ? `src/${snake(n)}/mod.rs` : null);

const item = json(name);
if (!item) {
  console.log(`FALHA '${name}' não está no registro do coss (target/coss-src/${UI}/public/r). Nomes: ls target/coss-src/${UI}/registry/default/ui`);
  process.exit(1);
}
const sha = readFileSync(join(root, 'tools/parity/coss-manifest.txt'), 'utf8').split('\n')[0].replace('sha ', '').slice(0, 7);
console.log(`coss ${sha} · ${name} · ${item.type}`);

// Arquivos do componente e imports locais (`@/registry/default/...`).
const imports = (file) => [...readFileSync(at(file), 'utf8').matchAll(/from "@\/registry\/default\/([^"]+)"/g)].map((m) => m[1]);
for (const f of item.files) {
  const path = `${UI}/${f.path}`;
  console.log(`arquivo  ${path} (${lines(path)} linhas)`);
  const local = imports(path);
  if (local.length) console.log(`  imports locais: ${local.join(', ')}`);
}
if (item.dependencies?.length) console.log(`npm      ${item.dependencies.join(', ')}`);
if (item.cssVars) console.log(`tema     ${JSON.stringify(item.cssVars)}`);

// Árvore de dependências do registro, sem repetir.
const seen = new Set([name]);
const walk = (deps, depth) => {
  for (const d of deps ?? []) {
    const n = d.replace(/^@coss\//, '');
    if (seen.has(n)) continue;
    seen.add(n);
    const own = ported(n);
    console.log(`${'  '.repeat(depth)}depende de ${n}: ${own ? `portado (${own})` : 'NÃO portado: porte antes (regra 11)'}`);
    walk(json(n)?.registryDependencies, depth + 1);
  }
};
walk(item.registryDependencies, 0);

// Exemplos do .mdx na ordem.
const mdx = `${UI}/content/docs/components/${name}.mdx`;
const particles = [];
if (existsSync(at(mdx))) {
  const src = readFileSync(at(mdx), 'utf8');
  const desc = /^description: (.+)$/m.exec(src)?.[1];
  console.log(`doc      ${mdx}${desc ? ` · "${desc}"` : ''}`);
  let title = '(topo)';
  for (const m of src.matchAll(/^#{2,3} (.+)$|<ComponentPreview[^>]*name="([^"]+)"/gm)) {
    if (m[1]) { title = m[1].trim(); continue; }
    const file = `${UI}/registry/default/particles/${m[2]}.tsx`;
    particles.push(file);
    const w = previewWidth(m[2]);
    console.log(`exemplo  ${title} · ${m[2]} · ${existsSync(at(file)) ? `${lines(file)} linhas` : 'sem arquivo'} · Preview.width ${w.rust}${w.className ? ` (${w.className})` : ''}`);
  }
} else console.log('doc      sem página .mdx (componente sem documentação no site)');

const own = ported(name);
const page = join(root, 'docs/src/pages', `${snake(name)}.rs`);
console.log(`coss-gpui ${own ?? 'não portado'}${existsSync(page) ? ` · docs/src/pages/${snake(name)}.rs` : ''}${own ? '' : ` · esqueleto: tools/dev.ps1 new ${name}`}`);

if (withSource) {
  const strip = (p) => readFileSync(at(p), 'utf8')
    .replace(/^import[^;]*?from\s*"[^"]+";?$/gms, '')
    .replace(/^"use client";?$/gm, '')
    .split('\n').filter((l) => l.trim()).join('\n');
  for (const f of [...item.files.map((f) => `${UI}/${f.path}`), ...particles.filter((p) => existsSync(at(p)))]) {
    console.log(`\n===== ${f}`);
    console.log(strip(f));
  }
}
