// A lei do design do coss (`design-rules.mjs`) sobre cenas já desenhadas.
//
//   node tools/parity/design.mjs pages [PÁGINA…]   o repouso de cada trecho das
//        páginas da documentação (cenas da última `numbers compare`): calibra as
//        regras — o próprio coss tem de passar
//   node tools/parity/design.mjs scenes DIR TEMA [--bg r,g,b]   toda linha
//        `scene {…}` dos `*.out.txt` de DIR (o portão sem janela de outro app)
//
// Relatório em `target/parity/design/<nome>.md`; sai com 1 se houver achado.
import { existsSync, mkdirSync, readFileSync, readdirSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { cossPalette, designRules } from './design-rules.mjs';
import { readNumbers } from './numbers-store.mjs';

const root = new URL('../..', import.meta.url).pathname.replace(/^\/([A-Za-z]:)/, '$1');
const args = process.argv.slice(2);
const command = args[0];
const outDir = join(root, 'target', 'parity', 'design');
mkdirSync(outDir, { recursive: true });

const scenesIn = (file) => (existsSync(file) ? readFileSync(file, 'utf8').split('\n') : [])
  .filter((l) => l.startsWith('scene ')).map((l) => JSON.parse(l.slice(6)));

const palettes = new Map();
const palette = (theme) => { if (!palettes.has(theme)) palettes.set(theme, cossPalette(theme)); return palettes.get(theme); };

const reports = [];
function check(name, theme, scene, bg) {
  const findings = designRules(scene, bg, palette(theme));
  reports.push({ name, theme, findings });
}

if (command === 'pages') {
  const dir = join(root, 'target', 'gate', 'numbers-out');
  const files = existsSync(dir) ? readdirSync(dir).filter((f) => f.endsWith('.out.txt')) : [];
  const wanted = new Set(args.slice(1));
  for (const f of files) {
    const [, page, theme, ri] = f.replace('.out.txt', '').split('~');
    if (wanted.size && !wanted.has(page)) continue;
    const data = readNumbers(page, theme);
    const region = data?.regions[Number(ri)];
    const bg = region?.states.find((s) => s.name === 'rest')?.numbers.page ?? [255, 255, 255, 1];
    for (const scene of scenesIn(join(dir, f)).filter((s) => s.name === 'rest')) check(`${page} ${region?.id ?? ri}`, theme, scene, bg);
  }
} else if (command === 'scenes') {
  const dir = args[1], theme = args[2];
  const bgArg = args.indexOf('--bg');
  const bg = bgArg >= 0 ? [...args[bgArg + 1].split(',').map(Number), 1] : theme === 'light' ? [255, 255, 255, 1] : [10, 10, 10, 1];
  for (const f of readdirSync(dir).filter((x) => x.endsWith('.out.txt'))) {
    for (const scene of scenesIn(join(dir, f))) check(`${f.replace('.out.txt', '')} ${scene.name}`, theme, scene, bg);
  }
} else {
  console.log('Uso: node tools/parity/design.mjs pages [PÁGINA…] | scenes DIR TEMA [--bg r,g,b]');
  process.exit(2);
}

const byRule = {};
const md = ['# Lei do design do coss', ''];
let total = 0;
for (const r of reports.sort((a, b) => a.name.localeCompare(b.name) || a.theme.localeCompare(b.theme))) {
  if (!r.findings.length) continue;
  md.push(`## ${r.name} (${r.theme})`, '');
  for (const f of r.findings) {
    byRule[f.rule] = (byRule[f.rule] ?? 0) + 1;
    md.push(`- [${f.rule}] ${f.item}: ${f.what} — ${f.value} (permitido: ${f.allowed})`);
    total++;
  }
  md.push('');
}
const name = command === 'pages' ? 'coss-pages' : `scenes-${args[2]}`;
// Nenhuma cena não é aprovação (Astra): falta a comparação ou a página não existe.
if (!reports.length) {
  console.log('FALHA lei do design: nenhuma cena (rode tools/dev.ps1 numbers compare antes, ou confira a página/pasta)');
  process.exit(1);
}
writeFileSync(join(outDir, `${name}.md`), md.join('\n'));
console.log(`lei do design: ${reports.length} cena(s), ${total} achado(s)${total ? ` [${Object.entries(byRule).map(([k, n]) => `${k} ${n}`).join(', ')}]` : ''} → target/parity/design/${name}.md`);
process.exit(total ? 1 : 0);
