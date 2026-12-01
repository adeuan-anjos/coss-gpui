// Onde ficam os números do coss: `tools/parity/numbers/<página>-<tema>.json.gz`
// (versionados; comprimidos: o JSON das linhas do tempo passa de 50 MB, o gzip
// fica em ~1 MB).
import { existsSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { gunzipSync, gzipSync } from 'node:zlib';

const root = new URL('../..', import.meta.url).pathname.replace(/^\/([A-Za-z]:)/, '$1');
export const NUMBERS_DIR = join(root, 'tools', 'parity', 'numbers');

export const numbersFile = (pageKey, theme) => join(NUMBERS_DIR, `${pageKey}-${theme}.json.gz`);

export function readNumbers(pageKey, theme) {
  const file = numbersFile(pageKey, theme);
  return existsSync(file) ? JSON.parse(gunzipSync(readFileSync(file)).toString('utf8')) : null;
}

export function writeNumbers(pageKey, theme, data) {
  mkdirSync(NUMBERS_DIR, { recursive: true });
  writeFileSync(numbersFile(pageKey, theme), gzipSync(JSON.stringify(data), { level: 9 }));
}
