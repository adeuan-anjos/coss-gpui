// Regra anti duplicação de componente (decisão do usuário de 02/12/2026).
//
// Cada papel (lista rolável, linha de conversa, botão, menu/popup, campo,
// badge) tem um componente dono em `tools/gate/roles.json`. Montar o papel à
// mão fora do dono reprova. Como se detecta: o código Rust sem comentários e
// sem textos, lido em cadeias de chamadas (`div().on_click(..).hover(..)`,
// `ScrollArea::new(..).variable_list(..)`, `Item::new(..).media(Avatar..)`):
// cada papel tem a assinatura de montagem que só o dono deveria ter.
//
//   node tools/gate/roles.mjs                      o coss-gpui (src/ e docs/src/)
//   node tools/gate/roles.mjs --app DIR [--exceptions ARQ]
//                                                  um aplicativo (o Zapzap): todo
//                                                  o código é de quem usa, nenhum
//                                                  arquivo é dono de papel
//
// Exceção: duplicação de propósito, com o motivo, em `exceptions` (arquivo e
// papel). Exceção que não aparece mais também reprova (sai da lista).
import { existsSync, readFileSync, readdirSync, statSync } from 'node:fs';
import { join, relative } from 'node:path';
import { rustModule } from './rust-composition.mjs';

const here = new URL('.', import.meta.url).pathname.replace(/^\/([A-Za-z]:)/, '$1');
const cossRoot = join(here, '..', '..');
const args = process.argv.slice(2);
const opt = (name) => {
  const i = args.indexOf(name);
  return i >= 0 ? args[i + 1] : undefined;
};
const appDir = opt('--app');
const registry = JSON.parse(readFileSync(join(here, 'roles.json'), 'utf8'));
const exceptionsFile = opt('--exceptions');
const exceptions = appDir
  ? (exceptionsFile && existsSync(exceptionsFile) ? JSON.parse(readFileSync(exceptionsFile, 'utf8')).exceptions ?? [] : [])
  : registry.exceptions;
for (const e of exceptions) {
  if (!e.file || !e.role || !e.reason) {
    console.log(`FALHA exceção sem arquivo, papel ou motivo: ${JSON.stringify(e)}`);
    process.exit(2);
  }
}

function walk(dir, out = []) {
  for (const name of readdirSync(dir)) {
    const p = join(dir, name);
    if (statSync(p).isDirectory()) walk(p, out);
    else if (name.endsWith('.rs')) out.push(p);
  }
  return out;
}

/// O código com comentários, textos e caracteres trocados por espaços (as
/// posições e as linhas continuam as mesmas).
export function blank(src) {
  let out = '';
  let i = 0;
  const n = src.length;
  const keepLines = (s) => s.replace(/[^\n]/g, ' ');
  while (i < n) {
    const c = src[i];
    const next = src[i + 1];
    if (c === '/' && next === '/') {
      const end = src.indexOf('\n', i);
      const stop = end < 0 ? n : end;
      out += keepLines(src.slice(i, stop));
      i = stop;
    } else if (c === '/' && next === '*') {
      let depth = 1;
      let j = i + 2;
      while (j < n && depth > 0) {
        if (src[j] === '/' && src[j + 1] === '*') { depth++; j += 2; }
        else if (src[j] === '*' && src[j + 1] === '/') { depth--; j += 2; }
        else j++;
      }
      out += keepLines(src.slice(i, j));
      i = j;
    } else if (/^[bc]?r#*"/.test(src.slice(i, i + 14)) && !/[\w]/.test(src[i - 1] ?? '')) {
      // Raw string (`r"…"`, `br#"…"#`, `cr"…"`): sem escapes.
      const m = /^([bc]?r)(#*)"/.exec(src.slice(i, i + 14));
      const close = '"' + m[2];
      const end = src.indexOf(close, i + m[0].length);
      const stop = end < 0 ? n : end + close.length;
      out += m[1] + keepLines(src.slice(i + m[1].length, stop));
      i = stop;
    } else if (c === '"') {
      let j = i + 1;
      while (j < n && src[j] !== '"') j += src[j] === '\\' ? 2 : 1;
      out += '"' + keepLines(src.slice(i + 1, j)) + '"';
      i = j + 1;
    } else if (c === "'" && /^'(\\.|[^'\\\n])'/.test(src.slice(i, i + 4))) {
      const m = /^'(\\.|[^'\\\n])'/.exec(src.slice(i, i + 4));
      out += keepLines(m[0]);
      i += m[0].length;
    } else {
      out += c;
      i++;
    }
  }
  return out;
}

/// O fim dos parênteses que abrem em `open` (o índice depois do `)`).
function closeOf(code, open) {
  let depth = 0;
  for (let j = open; j < code.length; j++) {
    const c = code[j];
    if (c === '(' || c === '[' || c === '{') depth++;
    else if (c === ')' || c === ']' || c === '}') {
      depth--;
      if (depth === 0) return j + 1;
    }
  }
  return code.length;
}

/// As cadeias que começam em cada `root` achado: os métodos chamados nela,
/// com o texto dos argumentos.
function chains(code, root) {
  const out = [];
  for (const m of code.matchAll(root)) {
    const open = code.indexOf('(', m.index + m[0].length - 1);
    if (open < 0) continue;
    let at = closeOf(code, open);
    const methods = [];
    // Pegajosa a partir do fim do passo anterior: comentários longos entre
    // os métodos (já em branco) não cortam a cadeia.
    const step = /\s*\.\s*([A-Za-z_]\w*)\s*(::\s*<[^()]*>)?\s*\(/y;
    for (;;) {
      step.lastIndex = at;
      const rest = step.exec(code);
      if (!rest) break;
      const paren = at + rest[0].length - 1;
      const end = closeOf(code, paren);
      methods.push({ name: rest[1], args: code.slice(paren + 1, end - 1) });
      at = end;
    }
    out.push({ index: m.index, methods });
  }
  return out;
}

/// O método está na cadeia, ou dentro de um fecho dela (`.when(c, |this|
/// this.on_click(..))`, `.map(..)`).
const has = (chain, ...names) =>
  chain.methods.some(
    (m) =>
      names.includes(m.name) ||
      // Só o fecho que continua o mesmo elemento (`|this| this.on_click(`),
      // não um filho montado dentro do argumento.
      (/^(when|when_some|when_none|when_else|map)$/.test(m.name) &&
        names.some((n) => new RegExp(`\\|[^|]*\\|\\s*\\w+\\s*\\.\\s*${n}\\s*\\(`).test(m.args))),
  );
const lineOf = (code, index) => code.slice(0, index).split('\n').length;

/// Os nomes importados do GPUI (`use crate::kit::{...}`, `use gpui::{...}`).
function gpuiImports(code) {
  const names = new Set();
  for (const m of code.matchAll(/\buse\s+(?:crate::kit|coss_gpui::kit|gpui|gpui_kit)\s*::\s*\{([^;]*)\}\s*;/g)) {
    for (const item of m[1].split(/[,{}]+/)) {
      const t = item.trim();
      if (!t) continue;
      // `list as gl`: a chamada é `gl(`.
      const alias = /^(\w+)\s+as\s+(\w+)$/.exec(t);
      names.add(alias ? `${alias[1]}=${alias[2]}` : t);
    }
  }
  for (const m of code.matchAll(/\buse\s+(?:crate::kit|coss_gpui::kit|gpui|gpui_kit)\s*::\s*(\w+|\*)\s*(?:as\s+(\w+)\s*)?;/g)) {
    names.add(m[2] ? `${m[1]}=${m[2]}` : m[1]);
  }
  return names;
}

/// Os detectores: `id` → achados `{ line, what }` no código limpo.
const DETECT = {
  'gpui-list': (code) => {
    const names = gpuiImports(code);
    const found = [];
    for (const fn of ['uniform_list', 'list']) {
      // Importado direto, com outro nome (`as`) ou por `*`.
      const alias = [...names].find((n) => n.startsWith(`${fn}=`))?.split('=')[1];
      const local = alias ?? (names.has(fn) || names.has('*') ? fn : null);
      const direct = local ? `(?<![\\w.:])${local}` : `\\b(?:gpui|kit)::${fn}`;
      for (const m of code.matchAll(new RegExp(`${direct}\\s*\\(`, 'g'))) {
        found.push({ line: lineOf(code, m.index), what: `lista virtual direto do GPUI (${fn})` });
      }
    }
    return found;
  },
  'own-scroll': (code) =>
    [...code.matchAll(/\.overflow_(?:x_|y_)?scroll\s*\(\s*\)/g)].map((m) => ({
      line: lineOf(code, m.index),
      what: 'rolagem própria (overflow_*_scroll)',
    })),
  'row-list': (code) =>
    chains(code, /(?<![\w])ScrollArea::new\s*\(/g)
      .filter((c) => has(c, 'virtualized', 'variable_list'))
      .map((c) => ({ line: lineOf(code, c.index), what: 'lista de linhas num ScrollArea virtual montada à mão' })),
  'avatar-row': (code) =>
    chains(code, /(?<![\w])(?:\w+::)*Item::new\s*\(/g)
      // A foto (Avatar) ou uma mídia qualquer passada por fora (um campo
      // `self.` repassado ao Item: a linha genérica que recria a
      // ConversationRow, como o `SearchResultItem` fazia).
      .filter(
        (c) =>
          c.methods.some(
            (m) =>
              m.name === 'media' &&
              (/\bAvatar\b/.test(m.args) ||
                /\bavatar\w*\s*\(/.test(m.args) ||
                /^\s*ItemMedia::new\s*\(\s*(?:self\.)?\w+\s*\)\s*$/.test(m.args)),
          ) && has(c, 'content'),
      )
      .map((c) => ({ line: lineOf(code, c.index), what: 'linha com foto, título e descrição montada num Item à mão' })),
  'clickable-div': (code, source) => {
    // Preserva a regra original para cadeias diretas (inclusive turbofish).
    const hits = rustModule(source).buttons();
    for (const c of chains(code, /(?<![\w.])(?:(?:\w+::)+)?(?:div|h_flex|v_flex)\s*\(/g)) {
      if (!has(c, 'on_click', 'on_mouse_up', 'on_mouse_down') ||
          !(has(c, 'hover', 'cursor_pointer', 'active') ||
          c.methods.some(m => m.name === 'cursor' && /PointingHand/.test(m.args)))) continue;
      const line = lineOf(code, c.index);
      if (!hits.some(h => h.line === line)) hits.push({ line, what: 'elemento clicável com aparência de botão feito com div' });
    }
    return hits;
  },
  'own-overlay': (code) =>
    [...code.matchAll(/(?<![\w.:])(deferred|anchored)\s*\(/g)].map((m) => ({
      line: lineOf(code, m.index),
      what: `camada por cima própria (${m[1]})`,
    })),
  'own-input': (code) =>
    [...code.matchAll(/\bimpl\b[^{;]*\b(EntityInputHandler|InputHandler)\b/g)].map((m) => ({
      line: lineOf(code, m.index),
      what: 'campo de texto próprio (InputHandler)',
    })),
  pill: (code) =>
    chains(code, /(?<![\w.:])(?:div|h_flex|v_flex)\s*\(/g)
      .filter(
        (c) =>
          has(c, 'rounded_full') &&
          has(c, 'bg') &&
          c.methods.some((m) => m.name === 'text_xs' || (m.name === 'text_size' && /px\(\s*1[0-2](\.0*)?\s*\)/.test(m.args))),
      )
      .map((c) => ({ line: lineOf(code, c.index), what: 'selo arredondado com fundo e texto pequeno feito com div' })),
};

// `--file ARQ`: só um arquivo (controle positivo da regra).
const only = opt('--file');
const roots = only ? [only] : appDir ? [appDir] : [join(cossRoot, 'src'), join(cossRoot, 'docs', 'src')];
const base = appDir ? process.cwd() : cossRoot;
const files = roots.filter(existsSync).flatMap((d) => (statSync(d).isDirectory() ? walk(d) : [d]));
const rel = (p) => relative(base, p).replace(/\\/g, '/');

const findings = [];
const used = new Set();
for (const file of files) {
  const name = rel(file);
  const source = readFileSync(file, 'utf8');
  const code = blank(source);
  for (const role of registry.roles) {
    if (!appDir && role.files.includes(name)) continue;
    const hits = role.detect.flatMap((id) => DETECT[id](code, source));
    if (!hits.length) continue;
    const ex = exceptions.find((e) => e.file === name && e.role === role.role);
    if (ex) {
      used.add(exceptions.indexOf(ex));
      continue;
    }
    for (const hit of hits) findings.push({ file: name, role, ...hit });
  }
}

for (const f of findings) {
  console.log(`FALHA papel ${f.role.role} em ${f.file}:${f.line}: ${f.what}; use ${f.role.owner}`);
}
const stale = exceptions.filter((_, i) => !used.has(i));
for (const e of stale) {
  console.log(`FALHA exceção que não aparece mais (tire da lista): ${e.file} (${e.role})`);
}
console.log(
  `papéis: ${files.length} arquivos, ${registry.roles.length} papéis, ${findings.length} montagem(ns) à mão, ${exceptions.length - stale.length} exceção(ões) com motivo`,
);
process.exit(findings.length || stale.length ? 1 : 0);
