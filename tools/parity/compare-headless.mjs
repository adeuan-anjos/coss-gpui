// Compara o portão sem janela com o de janela, roteiro por roteiro (a
// migração "rodando nos dois sistemas até baterem").
//
// Iguais: as verificações (`script: ok …`), os contratos (quantas partes),
// a cobertura (desenhados e exercitados), as falhas (nenhuma), as medidas da
// resposta (`reply-check`) e do ponteiro (`hover-all`). Lado a lado, sem
// exigir igualdade: o que depende do ritmo dos quadros (a janela camuflada
// roda a ~30 quadros por segundo; o relógio simulado, a 60): quadros e
// distâncias de `glide`, tempo de `dwell`, quadros do `rigid`, passos do
// `drag-thumb` e do `fling`.
//
// Uso: node compare-headless.mjs PASTA_JANELA PASTA_SEM_JANELA [nome…]
import { readFileSync, readdirSync, existsSync } from 'node:fs';
import { join } from 'node:path';

const [windowDir, headlessDir, ...only] = process.argv.slice(2);
const read = (dir, name) => {
  const path = join(dir, `${name}.out.txt`);
  if (!existsSync(path)) return null;
  return readFileSync(path, 'utf8').replace(/^﻿/, '').split(/\r?\n/).map((l) => l.trim()).filter(Boolean);
};
// Ids das mensagens enviadas mudam com a ordem dos roteiros; o resto é fixo.
const strict = (line) =>
  /^script: (ok |contratos:|cobertura|reply-check|hover-all)/.test(line) && !/FALHOU/.test(line);
const paced = (line) => /^script: (glide|dwell|rigid:|drag-thumb|fling|thumb)/.test(line);
const names = (only.length ? only : readdirSync(headlessDir).filter((f) => f.endsWith('.out.txt')).map((f) => f.slice(0, -8)));
let mismatches = 0;
for (const name of names) {
  const w = read(windowDir, name);
  const h = read(headlessDir, name);
  if (!w || !h) {
    console.log(`${name}: falta o registro ${!w ? 'da janela' : 'sem janela'}`);
    continue;
  }
  const fw = w.filter((l) => l.includes('FALHOU'));
  const fh = h.filter((l) => l.includes('FALHOU'));
  // Nas verificações `ok`, o valor medido entre parênteses depende do
  // instante (progresso de um download, posição do áudio tocando): a
  // verificação tem que ser a mesma; o valor vai lado a lado.
  const norm = (l) =>
    l.startsWith('script: ok ')
      ? l.replace(/ \([^()]*\)$/, '')
      : // Contratos: as violações iguais; quantas partes havia naquele
        // instante (um download no meio) vai lado a lado.
        l.replace(/contratos: \d+ partes medidas/, 'contratos: N partes medidas');
  const sw = w.filter(strict).map(norm);
  const sh = h.filter(strict).map(norm);
  const same = JSON.stringify(sw) === JSON.stringify(sh) && fw.length === 0 && fh.length === 0;
  if (!same) mismatches++;
  console.log(`${same ? 'igual    ' : 'DIFERENTE'} ${name} (${sw.length} verificações)`);
  if (!same) {
    const onlyW = sw.filter((l) => !sh.includes(l));
    const onlyH = sh.filter((l) => !sw.includes(l));
    for (const l of [...fw, ...onlyW]) console.log(`    janela:     ${l}`);
    for (const l of [...fh, ...onlyH]) console.log(`    sem janela: ${l}`);
  }
  const valued = (l) => (l.startsWith('script: ok ') && / \([^()]*\)$/.test(l)) || l.startsWith('script: contratos:');
  const pw = w.filter((l) => paced(l) || valued(l));
  const ph = h.filter((l) => paced(l) || valued(l));
  for (let i = 0; i < Math.max(pw.length, ph.length); i++) {
    console.log(`    ritmo  janela: ${pw[i] ?? '—'}\n           sem:    ${ph[i] ?? '—'}`);
  }
}
console.log(`${names.length} roteiros, ${mismatches} diferente(s)`);
process.exit(mismatches ? 1 : 0);
