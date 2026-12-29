// Escolhe os roteiros do portão que a mudança pode afetar (portão rápido).
//
// Entrada (stdin, JSON): { changed: [caminhos relativos à raiz do coss-gpui],
// scenarios: [{ name, files: [caminho | "@shared" | "@suite:NOME"] }] }.
// Saída: um nome por linha, ou `*ALL*` (rodar tudo).
//
// Regras (mapa em `map.json`):
// - um arquivo de `engine` mudou (o motor dos roteiros, as medidas, o tema,
//   os portões, as dependências): tudo;
// - cada roteiro depende dos arquivos dele e de tudo o que eles usam, seguido
//   pelos tipos públicos e módulos citados no código (`ChatReplyPreview`,
//   `chat_media::`); os de `shared` (a base de toda conversa) contam, mas o que
//   eles usam não é seguido (senão tudo dependeria de tudo pela conversa de
//   exemplo); o portão completo no fim cobre o resto;
// - roteiro sem entrada no mapa: roda sempre (não se sabe do que ele depende).
//
// Uso: node select.mjs RAIZ_DO_COSS < entrada.json
import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import { dependencyGraph, norm } from './graph.mjs';

const root = process.argv[2];
const input = JSON.parse(readFileSync(0, 'utf8'));
const map = JSON.parse(readFileSync(join(root, 'tools/gate/map.json'), 'utf8'));
const changed = new Set(input.changed.map(norm));

if ([...changed].some((f) => map.engine.includes(f))) {
  console.log('*ALL*');
  process.exit(0);
}

const { closure } = dependencyGraph(root, map);

const selected = [];
for (const scenario of input.scenarios) {
  if (!scenario.files.length) { selected.push(scenario.name); continue; }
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
