// Escolhe os roteiros do portão que a mudança pode afetar (portão rápido).
//
// Entrada (stdin, JSON): { changed: [caminhos relativos à raiz do coss-gpui],
// scenarios: [{ name, files: [caminho | "@shared" | "@suite:NOME"] }] }.
// Saída: um nome por linha, ou `*ALL*` (rodar tudo).
//
// Regras (mapa em `gate-map.json`):
// - um arquivo de `engine` mudou (o motor dos roteiros, as medidas, o tema,
//   os portões, as dependências): tudo;
// - cada roteiro depende dos arquivos dele e de tudo o que eles usam, seguido
//   pelos tipos públicos e módulos citados no código (`ChatReplyPreview`,
//   `chat_media::`); os de `shared` (a base de toda conversa) contam, mas o que
//   eles usam não é seguido (senão tudo dependeria de tudo pela conversa de
//   exemplo); o portão completo no fim cobre o resto;
// - roteiro sem entrada no mapa: tudo (o mapa precisa ser mantido).
//
// Uso: node gate-select.mjs RAIZ_DO_COSS < entrada.json
import { readFileSync, readdirSync, statSync } from 'node:fs';
import { join, relative, basename, sep } from 'node:path';

const root = process.argv[2];
const input = JSON.parse(readFileSync(0, 'utf8'));
const map = JSON.parse(readFileSync(join(root, 'tools/parity/gate-map.json'), 'utf8'));
const norm = (p) => p.split(sep).join('/').replace(/^\.\//, '');
const changed = new Set(input.changed.map(norm));

if ([...changed].some((f) => map.engine.includes(f))) {
  console.log('*ALL*');
  process.exit(0);
}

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
    readFileSync(join(root, f), 'utf8')
      // Comentários não criam dependência.
      .replace(/\/\/.*$/gm, '')
      // Nem `use`/`mod` (o `mod.rs` reexporta tudo): conta o nome usado no
      // código.
      .replace(/^\s*(?:pub(?:\([a-z]+\))?\s+)?(?:use|mod)\s[^;]*;/gms, ''),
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
for (const [file, src] of text) {
  const deps = new Set();
  // A biblioteca (`src/`) não usa a documentação (`docs/`).
  const allowed = (def) => def !== file && (file.startsWith('docs/') || def.startsWith('src/'));
  for (const m of src.matchAll(/\b[A-Za-z_]\w*\b/g)) {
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

const selected = [];
for (const scenario of input.scenarios) {
  const roots = [];
  let shared = false;
  let unknown = false;
  for (const entry of scenario.files) {
    if (entry === '@shared') shared = true;
    else if (entry.startsWith('@suite:')) {
      const list = map.suite[entry.slice(7)];
      if (!list) unknown = true;
      else roots.push(...list);
    } else roots.push(entry);
  }
  if (unknown) {
    console.log('*ALL*');
    process.exit(0);
  }
  const deps = closure(roots);
  if (shared) for (const f of map.shared) deps.add(f);
  if ([...changed].some((f) => deps.has(f))) selected.push(scenario.name);
}
console.log(selected.join('\n'));
