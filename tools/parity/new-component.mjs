// Esqueleto de um componente do coss ainda não portado: o mecânico do porte,
// para o agente só escrever a conversão. Cria `src/<nome>.rs` (cita o `.tsx`,
// compila, desenha nada), `docs/src/pages/<nome>.rs` (título e descrição do
// `.mdx`, um exemplo pendente por particle, na ordem e sob os mesmos títulos do
// site, para os pares de pixels saírem sozinhos, e "Not ported" com todos) e
// registra em `src/lib.rs`, `docs/src/pages/mod.rs`, `docs/src/page.rs`
// (PageId, NAV, name, blocks), docs/components.md e CHANGELOG. Não sobrescreve nada: o que
// já existe fica como está.
//
// Uso: node tools/parity/new-component.mjs NOME   (NOME como no coss: alert, input-group)
import { existsSync, readFileSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { COSS_SRC, previewWidth } from './pages.mjs';

const name = process.argv[2];
if (!name || name.startsWith('-')) {
  console.log('Uso: tools/dev.ps1 new NOME   (NOME como no coss: alert, input-group; veja tools/dev.ps1 coss NOME antes)');
  process.exit(2);
}
const root = new URL('../..', import.meta.url).pathname.replace(/^\/([A-Za-z]:)/, '$1');
const mdxPath = join(COSS_SRC, 'apps/ui/content/docs/components', `${name}.mdx`);
const tsx = `apps/ui/registry/default/ui/${name}.tsx`;
if (!existsSync(join(COSS_SRC, tsx))) {
  console.log(`FALHA ${tsx} não existe na fonte local. Rode tools/dev.ps1 coss -Fetch; nomes em target/coss-src/apps/ui/registry/default/ui`);
  process.exit(1);
}
const snake = name.replace(/-/g, '_');
const pascal = name.split('-').map((w) => w[0].toUpperCase() + w.slice(1)).join('');
const rs = (p) => join(root, p);
const read = (p) => readFileSync(rs(p), 'utf8');
const done = [];
const skipped = [];
const write = (p, text) => {
  if (existsSync(rs(p))) { skipped.push(p); return; }
  writeFileSync(rs(p), text);
  done.push(p);
};
const edit = (p, test, change) => {
  // As expressões abaixo contam com `\n`; o arquivo volta com o fim de linha dele.
  const raw = read(p);
  const crlf = raw.includes('\r\n');
  const before = raw.replace(/\r\n/g, '\n');
  if (test(before)) { skipped.push(p); return; }
  const after = change(before);
  if (after === before) throw new Error(`não achei onde registrar em ${p}`);
  writeFileSync(rs(p), crlf ? after.replace(/\n/g, '\r\n') : after);
  done.push(p);
};
const rust = (s) => JSON.stringify(s);

// O .mdx: título, descrição e exemplos sob o último título.
const mdx = existsSync(mdxPath) ? readFileSync(mdxPath, 'utf8') : '';
const title = /^title: (.+)$/m.exec(mdx)?.[1]?.trim() ?? pascal;
const description = /^description: (.+)$/m.exec(mdx)?.[1]?.trim() ?? '';
const examples = [];
let heading = null;
for (const m of mdx.matchAll(/^(#{2,3}) (.+)$|<ComponentPreview[^>]*name="([^"]+)"/gm)) {
  if (m[1]) {
    const h = { level: m[1].length, text: m[2].trim() };
    h.parent = h.level === 3 ? (heading?.level === 2 ? heading : heading?.parent) : null;
    heading = h;
  }
  else examples.push({ heading, particle: m[3] });
}
const slugify = (t) => t.toLowerCase().replace(/[^a-z0-9]+/g, '-').replace(/^-|-$/g, '');

// 1. O componente.
write(`src/${snake}.rs`, `//! ${title} — \`${tsx}\` do coss ui.
//!
//! Esqueleto de \`tools/dev.ps1 new ${name}\`: converta o \`.tsx\` classe por
//! classe (\`tools/dev.ps1 coss ${name} --source\`) e troque esta nota pelo
//! resumo do porte.

use crate::kit::{App, ElementId, InteractiveElement, IntoElement, RenderOnce, Window, div};

/// \`${pascal}\` do coss ui (porte pendente).
#[derive(IntoElement)]
pub struct ${pascal} {
    id: ElementId,
}

impl ${pascal} {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self { id: id.into() }
    }
}

impl RenderOnce for ${pascal} {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div().id(self.id)
    }
}
`);

// 2. A página: um exemplo pendente por particle, sob os títulos do site.
const ids = new Set();
const blocks = [`    Block::Title {\n        title: ${rust(title)},\n        description: ${rust(description)},\n    },`];
let last = null;
let intro = false;
const emitted = new Set();
for (const [i, ex] of examples.entries()) {
  if (ex.heading && ex.heading !== last) {
    if (!intro) {
      blocks.push(`    Block::H2("Installation"),\n    Block::Text("Part of \`coss-gpui\`; see the Button page for the dependency."),\n    Block::H2("Usage"),\n    Block::Code(${rust(`use coss_gpui::${pascal};`)}),`);
      intro = true;
    }
    const parent = ex.heading.parent;
    if (parent && !emitted.has(parent)) { blocks.push(`    Block::H2(${rust(parent.text)}),`); emitted.add(parent); }
    blocks.push(`    Block::H${ex.heading.level}(${rust(ex.heading.text)}),`);
    emitted.add(ex.heading);
    last = ex.heading;
  }
  let id = i === 0 && !ex.heading ? `${name}-hero` : `${name}-${slugify(ex.heading?.text ?? ex.particle)}`;
  while (ids.has(id)) id += '-2';
  ids.add(id);
  blocks.push(`    Block::Preview(Preview {\n        id: ${rust(id)},\n        width: ${previewWidth(ex.particle).rust},\n        code: ${rust(`// ${ex.particle}: not ported yet`)},\n        render: |_, _, _| pending(${rust(ex.particle)}),\n    }),`);
}
const notPorted = examples.map((e) => `        ${rust(`\`${e.particle}\`: not ported yet.`)},`);
write(`docs/src/pages/${snake}.rs`, `//! Página ${title} — mesmo roteiro de coss.com/ui/docs/components/${name}.
//!
//! Esqueleto de \`tools/dev.ps1 new ${name}\`: porte cada particle no lugar do
//! \`pending\` (com o \`code\` igual ao desenho) e tire-o de "Not ported".

use crate::page::{Block, Preview};
use crate::pages::util::pending;

pub const BLOCKS: &[Block] = &[
${blocks.join('\n')}
    Block::H2("Not ported"),
    Block::Bullets(&[
${notPorted.join('\n')}
    ]),
];
`);

// 3. Registros (as páginas de Overview ficam no topo das listas).
const OVERVIEW = ['Introduction', 'Rendering'];
const insertSorted = (text, re, line, key, skip = []) => {
  // Linhas que casam com `re` (em ordem alfabética pela captura 1): entra antes
  // da primeira maior que `key`, ou depois da última.
  const matches = [...text.matchAll(re)].filter((m) => !skip.includes(m[1]));
  const after = matches.find((m) => m[1] > key);
  if (!matches.length) return text;
  const at = after ? after.index : matches.at(-1).index + matches.at(-1)[0].length;
  return text.slice(0, at) + line + text.slice(at);
};
edit('src/lib.rs', (t) => t.includes(`pub mod ${snake};`), (t) => {
  t = insertSorted(t, /^pub mod (\w+);\n/gm, `pub mod ${snake};\n`, snake);
  return insertSorted(t, /^pub use (\w+)::.*\n/gm, `pub use ${snake}::${pascal};\n`, snake);
});
edit('docs/src/pages/mod.rs', (t) => t.includes(`pub mod ${snake};`), (t) => insertSorted(t, /^pub mod (\w+);\n/gm, `pub mod ${snake};\n`, snake));
edit('docs/src/page.rs', (t) => t.includes(`PageId::${pascal}`), (t) => {
  const enumStart = t.indexOf('pub enum PageId {');
  const body = t.slice(enumStart);
  const variant = [...body.matchAll(/^    (\w+),\n/gm)].filter((m) => !OVERVIEW.includes(m[1]));
  const next = variant.find((m) => m[1] > pascal);
  const at = enumStart + (next ? next.index : variant.at(-1).index + variant.at(-1)[0].length);
  t = t.slice(0, at) + `    ${pascal},\n` + t.slice(at);
  t = insertSorted(t, /^            PageId::(\w+),\n/gm, `            PageId::${pascal},\n`, pascal);
  t = insertSorted(t, /^            Self::(\w+) => "[^"]*",\n/gm, `            Self::${pascal} => ${rust(title)},\n`, pascal, OVERVIEW);
  return insertSorted(t, /^            Self::(\w+) => crate::pages::\w+::BLOCKS,\n/gm, `            Self::${pascal} => crate::pages::${snake}::BLOCKS,\n`, pascal, OVERVIEW);
});
edit('docs/components.md', (t) => t.includes(`\`ui/${name}.tsx\``), (t) => insertSorted(t, /^\| ([A-Z][^|]*?) \| `ui\/[^`]+` \|.*\n/gm, `| ${pascal} | \`ui/${name}.tsx\` | em porte |\n`, pascal));
edit('CHANGELOG.md', (t) => t.includes(`- ${pascal}:`), (t) => t.replace('## Não lançado\n\n', `## Não lançado\n\n- ${pascal}: porte do \`${tsx}\` (em andamento).\n`));

console.log(`esqueleto de ${name}: ${examples.length} exemplos pendentes`);
if (done.length) console.log(`criado/registrado: ${done.join(', ')}`);
if (skipped.length) console.log(`já existia (intocado): ${skipped.join(', ')}`);
console.log(`próximo: tools/dev.ps1 coss ${name} --source; converta em src/${snake}.rs e troque cada pending da página (Preview.width já vem do registro); tools/dev.ps1 quick`);
console.log('os arquivos já existem: mude por trechos com Edit, sem reescrever o arquivo inteiro');
