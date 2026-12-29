// O grafo de dependências entre os arquivos Rust da biblioteca e da
// documentação, usado pelo seletor de roteiros (`select.mjs`) e pelo de
// páginas de pixels (`pixel-pages.mjs`). Regras em `select.mjs`.
import { readFileSync, readdirSync, statSync } from 'node:fs';
import { join, relative, basename, sep } from 'node:path';

export const norm = (p) => p.split(sep).join('/').replace(/^\.\//, '');

// Remove texto, preservando quebras de linha e posições das definições.
// Nomes como "Space" nas legendas não são usos de tipos Rust. Não tratar
// URLs dentro de strings como comentários nem lifetimes como caracteres.
export function rustCode(source, onString) {
  const token = /\/\/[^\n]*|\/\*|\b(?:br|cr|r)(#*)"|'(?:\\(?:x[\da-fA-F]{2}|u\{[\da-fA-F_]+\}|.)|[^'\\\n])'|"(?:\\[\s\S]|[^"\\])*"/gu;
  let code = '', pos = 0, m;
  while ((m = token.exec(source))) {
    code += source.slice(pos, m.index);
    if (m[0] === '/*') {
      let depth = 1;
      const comment = /\/\*|\*\//g;
      comment.lastIndex = token.lastIndex;
      while (depth) {
        const next = comment.exec(source);
        if (!next) throw Error('Comentário Rust incompleto');
        depth += next[0] === '/*' ? 1 : -1;
      }
      token.lastIndex = comment.lastIndex;
    } else if (m[1] !== undefined) {
      const end = '"' + m[1];
      const at = source.indexOf(end, token.lastIndex);
      if (at < 0) throw Error('String Rust incompleta');
      token.lastIndex = at + end.length;
    }
    pos = token.lastIndex;
    if (typeof onString === 'function' && m[0].includes('"') && !m[0].startsWith('/') && !m[0].startsWith("'")) {
      onString(m.index, source.slice(m.index, pos));
    }
    code += source.slice(m.index, pos).replace(/[^\n]/g, ' ');
  }
  return code + source.slice(pos);
}

// Os nomes que não apontam para outro arquivo, apagados antes de procurar
// dependências (sem isso, `IconName::Crop` ligava quase toda página ao editor
// de fotos, que define o tipo `Crop`):
// - o que vem depois de um tipo (`IconName::Crop`, `Self::Label`) é variante ou
//   item associado dele, e o próprio tipo já é a dependência;
// - a declaração das variantes de um `enum` (os tipos que elas guardam ficam).
export function dependencyText(code) {
  let out = code.replace(/\b([A-Z]\w*)(\s*::\s*)([A-Za-z_]\w*)/g, (_, type, sep, name) => type + sep + ' '.repeat(name.length));
  const start = /\benum\s+\w+[^{;]*\{/g;
  let m;
  while ((m = start.exec(out))) {
    let depth = 1, fresh = true, i = start.lastIndex;
    const chars = [...out.slice(0, i)];
    for (; i < out.length && depth; i++) {
      const c = out[i];
      if ('{(['.includes(c)) { depth++; chars.push(c); continue; }
      if ('})]'.includes(c)) { depth--; chars.push(c); continue; }
      if (depth === 1 && c === ',') { fresh = true; chars.push(c); continue; }
      if (depth === 1 && fresh && /[A-Za-z_]/.test(c)) {
        const name = /^\w+/.exec(out.slice(i))[0];
        chars.push(' '.repeat(name.length));
        i += name.length - 1;
        fresh = false;
        continue;
      }
      chars.push(c);
    }
    out = chars.join('') + out.slice(i);
    start.lastIndex = i;
  }
  return out;
}

export function dependencyGraph(root, map) {
  // Os arquivos Rust da biblioteca e da documentação.
  function walk(dir, out = []) {
    for (const name of readdirSync(dir)) {
      const path = join(dir, name);
      if (statSync(path).isDirectory()) walk(path, out);
      else if (name.endsWith('.rs')) out.push(norm(relative(root, path)));
    }
    return out;
  }
  const files = [...walk(join(root, 'src')), ...walk(join(root, 'docs/src'))];
  const text = new Map(
    files.map((f) => [
      f,
      rustCode(readFileSync(join(root, f), 'utf8'))
        // Nem `mod` nem `pub use` (o `mod.rs` reexporta tudo). O `use` privado
        // conta: é o que diz de onde vem uma função de nome curto.
        .replace(/^\s*(?:pub(?:\([a-z]+\))?\s+(?:use|mod)|mod)\s[^;{]*(?:\{[^;]*\})?;/gms, ''),
    ]),
  );

  // Quem define cada nome público (tipos, constantes, funções com nome longo)
  // e cada módulo (o nome do arquivo).
  const defines = new Map();
  const add = (name, file) => {
    if (!defines.has(name)) defines.set(name, new Set());
    defines.get(name).add(file);
  };
  for (const [file, src] of text) {
    // Só o nível do arquivo (coluna 0): métodos (`is_focused`) têm nomes comuns
    // a muitos tipos e criariam dependências falsas.
    for (const m of src.matchAll(/^pub(?:\([a-z]+\))?\s+(?:struct|enum|trait|type|const|static)\s+([A-Za-z_]\w*)/gm)) add(m[1], file);
    for (const m of src.matchAll(/^pub(?:\([a-z]+\))?\s+(?:async\s+)?fn\s+([a-z]\w*_\w+)/gm)) if (m[1].length >= 8) add(m[1], file);
    const stem = basename(file, '.rs');
    if (stem !== 'mod' && stem !== 'lib' && stem !== 'main') add(`mod:${stem}`, file);
  }

  // Um nome definido em mais de um arquivo (o `BLOCKS` de cada página) é
  // ambíguo: não cria dependência.
  for (const [name, set] of defines) if (!name.startsWith('mod:') && set.size > 1) defines.delete(name);

  // As arestas: o arquivo cita um nome ou um módulo de outro.
  const uses = new Map();
  for (const [file, full] of text) {
    const src = dependencyText(full);
    // Um nome que o próprio arquivo define é o dele (a constante privada
    // `ICON_OPACITY` do Button não é a do Segmented Control).
    const own = new Set([...src.matchAll(/^(?:struct|enum|trait|type|const|static|fn)\s+([A-Za-z_]\w*)/gm)].map((m) => m[1]));
    const deps = new Set();
    // A biblioteca (`src/`) não usa a documentação (`docs/`).
    const allowed = (def) => def !== file && (file.startsWith('docs/') || def.startsWith('src/'));
    for (const m of src.matchAll(/\b[A-Za-z_]\w*\b/g)) {
      // O tipo associado de Iterator não é o componente Item.
      if (m[0] === 'Item' && /^\s*=/.test(src.slice(m.index + 4))) continue;
      if (own.has(m[0])) continue;
      for (const def of defines.get(m[0]) ?? []) if (allowed(def)) deps.add(def);
    }
    for (const m of src.matchAll(/\b([a-z_]\w*)::/g)) {
      for (const def of defines.get(`mod:${m[1]}`) ?? []) if (allowed(def)) deps.add(def);
    }
    uses.set(file, deps);
  }

  function closure(roots) {
    const seen = new Set();
    const stack = [...roots];
    while (stack.length) {
      const f = stack.pop();
      if (seen.has(f)) continue;
      seen.add(f);
      // A base compartilhada conta, mas não é seguida (a conversa de exemplo
      // usa tudo).
      if (map.shared.includes(f)) continue;
      // O motor (tema, estilo, roteiros, página da documentação): mudar nele
      // já roda tudo; seguir o que ele usa só alargaria a escolha.
      if (map.engine.includes(f)) continue;
      for (const d of uses.get(f) ?? []) stack.push(d);
    }
    return seen;
  }
  return { files, text, closure, uses };
}
