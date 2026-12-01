// Páginas da documentação que têm original no site do coss, com o par de cada
// exemplo, para a comparação de pixels (`inkdiff.mjs`) de todas as páginas
// portadas sem lista à mão.
//
// O par vem da ordem e dos títulos: cada `Block::Preview` da página
// (`docs/src/pages/<módulo>.rs`) pertence ao último `H2`/`H3` antes dele; cada
// `<ComponentPreview>` do `.mdx` do coss (cópia local em `target/coss-src`,
// `tools/dev.ps1 coss -Fetch`) ao último `##`/`###`. O primeiro exemplo antes
// de qualquer título é o do topo nos dois lados. Exemplos com o mesmo título
// pareiam na ordem. No site, o exemplo N é o filho do N-ésimo
// `[data-slot=preview]` da página (`root: 'preview:N'`).
//
// O que não pareia aparece em `unmatched` (extensão nossa, ou exemplo do coss
// ainda não portado, que precisa estar em "Not ported" da página).
import { existsSync, readFileSync } from 'node:fs';
import { join } from 'node:path';

const root = new URL('../..', import.meta.url).pathname.replace(/^\/([A-Za-z]:)/, '$1');
export const COSS_SRC = join(root, 'target', 'coss-src');
/// O site do coss rodando localmente a partir de `target/coss-src`, no commit
/// do manifesto (`tools/dev.ps1 site`; decisão do usuário de 01/12/2026: o
/// coss.com não é mais acessado). Base `/ui` do `next.config.ts` do coss.
export const SITE_PORT = 4100;
export const SITE = `http://127.0.0.1:${SITE_PORT}/ui`;
const MDX = join(COSS_SRC, 'apps', 'ui', 'content', 'docs', 'components');

const norm = (t) => (t ?? '').toLowerCase().replace(/[^a-z0-9]+/g, ' ').trim();

/// Nome de cada página (`PageId::name`) por módulo, de `docs/src/page.rs`.
function pageNames() {
  const src = readFileSync(join(root, 'docs', 'src', 'page.rs'), 'utf8');
  const names = new Map();
  for (const m of src.matchAll(/Self::(\w+) => "([^"]+)"/g)) names.set(m[1], m[2]);
  const modules = new Map();
  for (const m of src.matchAll(/Self::(\w+) => crate::pages::(\w+)::BLOCKS/g)) modules.set(m[2], names.get(m[1]));
  return modules;
}

/// [{ title, id }] na ordem da página Rust.
function ourPreviews(file) {
  const src = readFileSync(file, 'utf8');
  const out = [];
  let title = null;
  for (const m of src.matchAll(/Block::H[23]\("([^"]+)"\)|Block::Preview\(Preview \{\s*id: "([^"]+)"/g)) {
    if (m[1]) title = m[1];
    else out.push({ title, id: m[2] });
  }
  return out;
}

/// [{ title, name, index }] na ordem do `.mdx`.
function sitePreviews(file) {
  const src = readFileSync(file, 'utf8');
  const out = [];
  let title = null;
  for (const m of src.matchAll(/^#{2,3} (.+)$|<ComponentPreview[^>]*name="([^"]+)"/gm)) {
    if (m[1]) title = m[1].trim();
    else out.push({ title, name: m[2], index: out.length });
  }
  return out;
}

/// Pareia por título (o do topo: sem título dos dois lados), na ordem.
export function pairPreviews(ours, site) {
  const pool = new Map();
  for (const s of site) {
    const key = norm(s.title);
    if (!pool.has(key)) pool.set(key, []);
    pool.get(key).push(s);
  }
  const pairs = [];
  const lonely = [];
  for (const o of ours) {
    const hit = pool.get(norm(o.title))?.shift();
    if (hit) pairs.push({ id: o.id, site: hit });
    else lonely.push(o.id);
  }
  const left = [...pool.values()].flat().map((s) => s.name);
  return { pairs, unmatched: { ours: lonely, site: left } };
}

/// `{ chave: { url, page, module, regions, unmatched } }` para toda página com
/// `.mdx` no coss. Sem a cópia local, um erro que diz como buscá-la.
export function generatedPages() {
  if (!existsSync(MDX)) {
    throw new Error('sem a fonte do coss em target/coss-src: rode tools/dev.ps1 coss -Fetch');
  }
  const pages = {};
  for (const [module, page] of pageNames()) {
    const slug = module.replace(/_/g, '-');
    const mdx = join(MDX, `${slug}.mdx`);
    const rs = join(root, 'docs', 'src', 'pages', `${module}.rs`);
    if (!page || !existsSync(mdx) || !existsSync(rs)) continue;
    const site = sitePreviews(mdx);
    const { pairs, unmatched } = pairPreviews(ourPreviews(rs), site);
    if (!pairs.length) continue;
    pages[slug] = {
      url: `${SITE}/docs/components/${slug}`,
      page,
      module: `docs/src/pages/${module}.rs`,
      mdx: `target/coss-src/apps/ui/content/docs/components/${slug}.mdx`,
      regions: pairs.map((p) => ({ id: p.id, root: `preview:${p.site.index}`, particle: p.site.name })),
      unmatched,
      siteCount: site.length,
    };
  }
  return pages;
}

const NAMED = { xs: 320, sm: 384, md: 448, lg: 512, xl: 576, '2xl': 672, '3xl': 768 };

/// Largura do exemplo no site, do `meta.className` do particle no registro
/// (`**:data-[slot=preview]:w-full **:data-[slot=preview]:max-w-64`): o valor
/// de `Preview::width` (`max-w-64` = 256 px; `w-full` sozinho = a largura do
/// conteúdo, `max-w-3xl` = 768 px; sem classe = `None`, o exemplo no tamanho dele).
export function previewWidth(particle) {
  const file = join(COSS_SRC, 'apps', 'ui', 'public', 'r', `${particle}.json`);
  const className = existsSync(file) ? JSON.parse(readFileSync(file, 'utf8')).meta?.className ?? '' : '';
  const desktop = className.split(/\s+/).map((c) => c.replace(/^sm:/, '')).filter((c) => c.startsWith('**:data-[slot=preview]:'))
    .map((c) => c.slice('**:data-[slot=preview]:'.length));
  let width = null;
  for (const c of desktop) {
    const m = /^max-w-(?:\[(\d+)px\]|(\d+(?:\.\d+)?)|(xs|sm|md|lg|xl|2xl|3xl))$/.exec(c);
    if (m) width = m[1] ? Number(m[1]) : m[2] ? Number(m[2]) * 4 : NAMED[m[3]];
  }
  if (width === null && desktop.includes('w-full')) width = 768;
  return { className, width, rust: width === null ? 'None' : `Some(${width}.)` };
}
