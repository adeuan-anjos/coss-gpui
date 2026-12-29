// A impressão digital do teste de vídeo (`tests/media_foundation.rs`): tudo o
// que ele usa. Ele toca vídeo em tempo real e mede se fechar segura a interface,
// o que não convive com as janelas do portão; o `full` só o repete quando algo
// daqui muda desde a última aprovação (e sempre com -Recheck, que o lançamento
// exige).
import { createHash } from 'node:crypto';
import { execFileSync } from 'node:child_process';
import { readFileSync, readdirSync, statSync } from 'node:fs';
import { join } from 'node:path';
import { dependencyGraph, rustCode } from './graph.mjs';

export function mediaKey(root) {
  const walk = (path) => (statSync(join(root, path)).isDirectory()
    ? readdirSync(join(root, path)).flatMap((name) => walk(`${path}/${name}`)) : [path]);
  // Sem `engine` nem `shared`: o grafo segue até o fim.
  const { files, closure } = dependencyGraph(root, { engine: [], shared: [] });
  const test = 'tests/media_foundation.rs';
  // Os módulos que o teste cita (`media::mf`, `coss_gpui::init` está no lib.rs).
  const words = new Set([...rustCode(readFileSync(join(root, test), 'utf8')).matchAll(/\b([a-z_]\w*)\s*::/g)].map((m) => m[1]));
  const cited = files.filter((f) => f.startsWith('src/') && words.has(f.split('/').at(-1).replace(/\.rs$/, '')));
  const media = walk('src/media');
  if (!media.includes('src/media/mf.rs') || !cited.includes('src/media/mf.rs')) throw Error('O teste de vídeo não usa mais src/media/mf.rs: confira tools/gate/media-key.mjs');
  const inputs = [...new Set([...closure(cited), ...media,
    test, ...walk('tests/fixtures'), 'src/lib.rs', 'Cargo.toml', 'Cargo.lock', 'tools/gate/full.mjs', 'tools/gate/media-key.mjs', 'tools/gate/graph.mjs'])].sort();
  const hash = createHash('sha256').update(execFileSync('rustc', ['-vV'], { cwd: root }));
  for (const f of inputs) hash.update(`${f}\0`).update(readFileSync(join(root, f))).update('\0');
  return { key: hash.digest('hex'), inputs };
}
