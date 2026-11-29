// Gera tools/parity/coss-manifest.txt a partir de um clone do coss ui
// (tools/parity/fetch-coss.ps1 deixa um em target/coss-src).
//
// Para cada arquivo .tsx/.ts de `apps/ui/registry/default/{ui,chat,chat-demo,
// particles,hooks,lib}` e `apps/ui/app/chat`, guarda:
//   - `classes`: as classes do Tailwind de cada lista de classes do arquivo
//     (className, cn(), cva(), variantes, ternários), na ordem, sem repetir;
//   - `imports`: os arquivos do próprio registro que ele importa;
// e, para cada página de componente (`content/docs/components/*.mdx`), os
// particles que ela mostra.
//
// O manifesto guarda só nomes de classe e caminhos, nunca código. A trava
// `tests/classes.rs` o lê sem rede.
//
//   node tools/parity/coss-manifest.mjs [pasta-do-clone]

import { readFileSync, readdirSync, statSync, writeFileSync, existsSync } from 'node:fs';
import { join, relative, posix } from 'node:path';
import { execFileSync } from 'node:child_process';

const root = process.argv[2] ?? 'target/coss-src';
if (!existsSync(root)) {
  console.error(`sem clone em ${root}: rode tools/parity/fetch-coss.ps1`);
  process.exit(1);
}
const sha = execFileSync('git', ['-C', root, 'rev-parse', 'HEAD']).toString().trim();

const DIRS = [
  'apps/ui/registry/default/ui',
  'apps/ui/registry/default/chat',
  'apps/ui/registry/default/chat-demo',
  'apps/ui/registry/default/particles',
  'apps/ui/registry/default/hooks',
  'apps/ui/registry/default/lib',
  'apps/ui/app/chat',
];

function walk(dir, out) {
  for (const name of readdirSync(dir)) {
    const path = join(dir, name);
    if (statSync(path).isDirectory()) walk(path, out);
    else if (/\.(tsx?|mts)$/.test(name)) out.push(path);
  }
  return out;
}

// Palavras soltas que são classes mesmo sem hífen.
const SINGLE = new Set([
  'flex', 'grid', 'block', 'inline', 'contents', 'hidden', 'truncate', 'relative',
  'absolute', 'fixed', 'sticky', 'static', 'border', 'rounded', 'shadow', 'underline',
  'italic', 'uppercase', 'lowercase', 'capitalize', 'grow', 'shrink', 'transition',
  'outline', 'ring', 'invisible', 'visible', 'isolate', 'container', 'group', 'peer',
  'antialiased', 'table', 'collapse', 'transform-gpu', 'blur', 'filter', 'resize',
]);
const CLASS_TOKEN = /^!?-?[a-z0-9@\[*&][^\s]*$/;
// `(` só dentro de colchetes (`px-[calc(...)]`) ou como variável do Tailwind
// v4 (`h-(--positioner-height)`): `scale(1.55)` é valor de animação, não
// classe.
const PAREN_OUTSIDE_BRACKETS = /^[^\[]*\((?!--)/;
// Atributos cujo valor é lista de classes.
const CLASS_ATTR = /(^|[^A-Za-z])(className|class|[A-Za-z]+ClassName)$/;

// Fora de `className`, um literal só é lista de classes se algum token for
// uma utilidade conhecida do Tailwind (`"co-host"`, `"10:44"` são dados).
const UTILITY = /^-?(bg|text|font|leading|tracking|p[xytrblse]?|m[xytrblse]?|gap|space|w|h|size|min|max|inset|top|left|right|bottom|start|end|z|flex|inline|grid|col|row|order|items|justify|self|content|place|basis|grow|shrink|rounded|border|outline|ring|shadow|opacity|transition|duration|ease|delay|animate|scale|rotate|translate|origin|overflow|overscroll|truncate|whitespace|break|wrap|line|italic|not|underline|decoration|align|object|aspect|cursor|pointer|select|resize|scroll|snap|touch|fill|stroke|sr|hidden|block|contents|relative|absolute|fixed|sticky|static|visible|invisible|isolate|mix|blur|backdrop|filter|tabular|lining|uppercase|lowercase|capitalize|list|table|caret|accent|will|transform|mask|field|wrap|hyphens|from|via|to|divide|antialiased|container|group|peer|appearance|columns|indent|underline)(-|$|\/)/;
/// A utilidade de um token, depois das variantes: o último `:` fora de
/// colchetes e parênteses (`md:[--composer-max-rows:8]` é a utilidade
/// `[--composer-max-rows:8]`, não `8]`).
export function utilityOf(token) {
  let depth = 0, cut = -1;
  for (let i = 0; i < token.length; i++) {
    const c = token[i];
    if (c === '[' || c === '(') depth++;
    else if (c === ']' || c === ')') depth--;
    else if (c === ':' && depth === 0) cut = i;
  }
  return token.slice(cut + 1);
}

function isUtility(token) {
  const utility = utilityOf(token.replace(/^!/, ''));
  return token.startsWith('[') || utility.startsWith('[') || UTILITY.test(utility);
}

function isClassList(text, strict) {
  const tokens = text.trim().split(/\s+/).filter(Boolean);
  if (!tokens.length) return null;
  if (!tokens.every((t) => CLASS_TOKEN.test(t) && !PAREN_OUTSIDE_BRACKETS.test(t))) return null;
  if (text.includes('/') && /^(@\/|\.\.?\/|https?:)/.test(text.trim())) return null;
  if (strict && !tokens.some((t) => /[-:\[]/.test(t) || SINGLE.has(t))) return null;
  if (strict && !tokens.every(isUtility)) return null;
  // Um só token sem variante nem hífen fora de className: valor de prop.
  if (strict && tokens.length === 1 && !/[-:\[]/.test(tokens[0]) && !SINGLE.has(tokens[0])) return null;
  return tokens;
}

// Literais de string com o que vem antes deles.
function literals(src) {
  const out = [];
  let i = 0;
  while (i < src.length) {
    const c = src[i];
    // Comentários.
    if (c === '/' && src[i + 1] === '/') { i = src.indexOf('\n', i); if (i < 0) break; continue; }
    if (c === '/' && src[i + 1] === '*') { i = src.indexOf('*/', i + 2); if (i < 0) break; i += 2; continue; }
    if (c === '"' || c === "'" || c === '`') {
      let j = i + 1;
      let text = '';
      const parts = [];
      while (j < src.length && src[j] !== c) {
        if (src[j] === '\\') { text += src[j + 1]; j += 2; continue; }
        if (c === '`' && src[j] === '$' && src[j + 1] === '{') {
          parts.push(text); text = '';
          let depth = 1; j += 2;
          while (j < src.length && depth) { if (src[j] === '{') depth++; else if (src[j] === '}') depth--; j++; }
          continue;
        }
        text += src[j]; j++;
      }
      parts.push(text);
      out.push({ start: i, end: j + 1, parts });
      i = j + 1;
      continue;
    }
    i++;
  }
  return out;
}

/// As listas de classes do arquivo, cada uma com as classes de um literal
/// (as variantes responsivas `sm:`/`md:` só substituem a base da mesma lista).
function classesOf(src) {
  const seen = new Set();
  const lists = [];
  for (const { start, end, parts } of literals(src)) {
    // Chave de objeto (`"data-align": align`).
    // (Um ternário `cond ? "a" : "b"` também tem `:` depois do literal.)
    if (/^\s*:/.test(src.slice(end, end + 4)) && !/\?\s*$/.test(src.slice(Math.max(0, start - 40), start))) continue;
    const before = src.slice(Math.max(0, start - 80), start);
    // Valor de atributo em objeto (`"data-slot": "chat-bubble"`, `id: "x-y"`).
    if (/["']?(data-[a-z-]+|aria-[a-z-]+|slot|id|key|name|type|role)["']?\s*:\s*$/.test(before)) continue;
    // Importações e diretivas.
    if (/(from|import)\s*$/.test(before) || parts[0] === 'use client') continue;
    // Comparações (`reason === "trigger-press"`).
    if (/(===|!==|==|!=|case)\s*$/.test(before)) continue;
    const attr = before.match(/([A-Za-z-]+)\s*=\s*\{?\s*$/);
    let strict = true;
    if (attr) {
      if (!CLASS_ATTR.test(attr[1])) continue;
      strict = false;
    }
    // Chaves de objeto que não são classes (`side: "top"`).
    for (const part of parts) {
      const tokens = isClassList(part, strict);
      if (!tokens) continue;
      const list = tokens.filter((t) => !seen.has(t));
      for (const t of list) seen.add(t);
      if (list.length) lists.push(list);
    }
  }
  return lists;
}

function importsOf(src, file) {
  const out = new Set();
  for (const m of src.matchAll(/from\s+["']([^"']+)["']/g)) {
    let target = m[1];
    if (target.startsWith('@/')) target = 'apps/ui/' + target.slice(2);
    else if (target.startsWith('.')) target = posix.join(posix.dirname(file), target);
    else continue;
    for (const ext of ['.tsx', '.ts', '/index.tsx', '/index.ts', '']) {
      if (existsSync(join(root, target + ext)) && statSync(join(root, target + ext)).isFile()) {
        out.add(target + ext);
        break;
      }
    }
  }
  return [...out].sort();
}

const files = {};
for (const dir of DIRS) {
  if (!existsSync(join(root, dir))) continue;
  for (const path of walk(join(root, dir), []).sort()) {
    const rel = relative(root, path).split('\\').join('/');
    const src = readFileSync(path, 'utf8');
    files[rel] = { classes: classesOf(src).map((list) => list.join(' ')).join(' | '), imports: importsOf(src, rel) };
  }
}

const pages = {};
const docs = join(root, 'apps/ui/content/docs/components');
if (existsSync(docs)) {
  for (const name of readdirSync(docs).sort()) {
    if (!name.endsWith('.mdx')) continue;
    const src = readFileSync(join(docs, name), 'utf8');
    const particles = [...new Set([...src.matchAll(/name="(p-[a-z0-9-]+)"/g)].map((m) => m[1]))];
    pages[name.replace(/\.mdx$/, '')] = particles;
  }
}

// Texto simples (a trava em Rust lê sem dependência de JSON):
//   sha <commit>
//   file <caminho>
//   classes <classe> <classe> ...
//   imports <caminho> <caminho> ...
//   page <componente> <particle> <particle> ...
const lines = [`sha ${sha}`];
for (const [path, { classes, imports }] of Object.entries(files)) {
  lines.push(`file ${path}`, `classes ${classes}`, `imports ${imports.join(' ')}`);
}
for (const [name, particles] of Object.entries(pages)) {
  lines.push(`page ${name} ${particles.join(' ')}`);
}
writeFileSync('tools/parity/coss-manifest.txt', lines.join('\n') + '\n');
console.log(`coss ${sha.slice(0, 7)}: ${Object.keys(files).length} arquivos, ${Object.keys(pages).length} páginas`);
