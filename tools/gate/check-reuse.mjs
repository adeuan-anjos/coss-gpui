import { readFileSync } from 'node:fs';
import { execFileSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';
import { COSS_SRC, generatedPages } from '../parity/pages.mjs';
import { audit } from './composition.mjs';
import { reuseTests } from './reuse-test.mjs';

const root = fileURLToPath(new URL('../../', import.meta.url));
try {
  const pages = generatedPages();
  const sha = readFileSync(new URL('../parity/coss-manifest.txt', import.meta.url), 'utf8').match(/^sha ([a-f0-9]{40})/);
  const head = execFileSync('git', ['-C', COSS_SRC, 'rev-parse', 'HEAD'], { encoding: 'utf8' }).trim();
  if (!sha || sha[1] !== head) throw Error('Referência Web diferente do manifesto. Rode tools/dev.ps1 coss -Fetch.');
  const dirty = execFileSync('git', ['-C', COSS_SRC, 'status', '--porcelain', '--untracked-files=all', '--',
    'apps/ui/registry/default', 'apps/ui/content/docs/components'], { encoding: 'utf8' });
  if (dirty.trim()) throw Error('Fonte local do Coss alterada. Confira o checkout de referência antes de comparar.\n' + dirty);
  reuseTests(COSS_SRC);
  console.log('ok    controles de reutilização, hierarquia das ações, campos e repetições');
  const { errors, pages: n, examples, uses, links } = audit(root, pages, COSS_SRC);
  for (const error of errors) console.error('FALHA de reutilização em ' + error);
  console.log('Composição: ' + n + ' páginas, ' + examples + ' exemplos, ' + uses + ' usos esperados, ' +
    links + ' dependências internas, ' + errors.length + ' falha(s).');
  if (errors.length) process.exitCode = 1;
} catch (e) {
  console.error('FALHA ao verificar reutilização:', e);
  process.exitCode = 1;
}
