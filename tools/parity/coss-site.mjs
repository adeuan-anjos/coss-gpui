// O site do coss rodando localmente a partir da cópia `target/coss-src`, no
// commit do `coss-manifest.txt` (decisão do usuário de 01/12/2026: o coss.com
// não é mais acessado pelas comparações).
//
//   node tools/parity/coss-site.mjs start|stop|status|build
//
// - O bun na versão do `packageManager` do coss, instalado só em
//   `target/coss-tools` (npm), nunca no sistema;
// - `bun install` pelo `bun.lock` do coss (de novo só se o lock mudar);
// - `next build` do `apps/ui` uma vez por commit (marca em
//   `target/coss-site/`);
// - `next start` em 127.0.0.1 (`SITE_PORT`), sem telemetria, numa janela
//   escondida. `ensureSite` (usado pela extração) sobe e desce sozinho; um
//   site já de pé é reaproveitado e fica de pé.
import { execFileSync, spawn, spawnSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import { existsSync, mkdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { setTimeout as sleep } from 'node:timers/promises';
import { COSS_SRC, SITE, SITE_PORT } from './pages.mjs';

const root = new URL('../..', import.meta.url).pathname.replace(/^\/([A-Za-z]:)/, '$1');
const TOOLS = join(root, 'target', 'coss-tools');
const STATE = join(root, 'target', 'coss-site');
const APP = join(COSS_SRC, 'apps', 'ui');
const PID = join(STATE, 'server.pid');
const env = { ...process.env, NEXT_TELEMETRY_DISABLED: '1', HUSKY: '0' };

const up = async () => {
  try {
    const res = await fetch(`${SITE}/docs/components/button`, { signal: AbortSignal.timeout(3000) });
    return res.ok;
  } catch {
    return false;
  }
};

function bunPath(log) {
  const pkg = JSON.parse(readFileSync(join(COSS_SRC, 'package.json'), 'utf8'));
  const version = /^bun@(.+)$/.exec(pkg.packageManager ?? '')?.[1] ?? '1.3.1';
  const bin = join(TOOLS, 'node_modules', '.bin', process.platform === 'win32' ? 'bun.cmd' : 'bun');
  const have = existsSync(bin) ? spawnSync(bin, ['-v'], { encoding: 'utf8', shell: true, windowsHide: true }).stdout.trim() : '';
  if (have !== version) {
    log(`site: instalando o bun ${version} em target/coss-tools (só ali)`);
    mkdirSync(TOOLS, { recursive: true });
    const r = spawnSync('npm', ['install', '--prefix', TOOLS, '--no-audit', '--no-fund', `bun@${version}`], { stdio: 'inherit', shell: true, windowsHide: true });
    if (r.status) throw new Error('npm install do bun falhou');
  }
  return bin;
}

const sha = () => execFileSync('git', ['-C', COSS_SRC, 'rev-parse', 'HEAD'], { encoding: 'utf8' }).trim();

/// Dependências e build do commit atual (nada se já estão em dia).
export function buildSite(log = console.log) {
  if (!existsSync(join(APP, 'package.json'))) {
    throw new Error('sem o app do site em target/coss-src: rode tools/dev.ps1 coss -Fetch (a cópia ganha apps/ui e packages/)');
  }
  const bun = bunPath(log);
  mkdirSync(STATE, { recursive: true });
  const lock = createHash('sha256').update(readFileSync(join(COSS_SRC, 'bun.lock'))).digest('hex').slice(0, 12);
  const installed = join(STATE, `installed-${lock}`);
  if (!existsSync(installed) || !existsSync(join(COSS_SRC, 'node_modules'))) {
    log('site: bun install (pelo bun.lock do coss)');
    const r = spawnSync(bun, ['install'], { cwd: COSS_SRC, stdio: 'inherit', shell: true, windowsHide: true, env });
    if (r.status) throw new Error('bun install falhou');
    // O bun reescreve o lock sem os workspaces fora da cópia parcial: a
    // marca é do lock depois da instalação.
    const after = createHash('sha256').update(readFileSync(join(COSS_SRC, 'bun.lock'))).digest('hex').slice(0, 12);
    writeFileSync(join(STATE, `installed-${after}`), new Date().toISOString());
  }
  const built = join(STATE, `built-${sha()}`);
  if (!existsSync(built) || !existsSync(join(APP, '.next', 'BUILD_ID'))) {
    log('site: next build (uma vez por commit do coss)');
    const r = spawnSync(bun, ['run', 'build'], { cwd: APP, stdio: 'inherit', shell: true, windowsHide: true, env });
    if (r.status) throw new Error('next build do site do coss falhou');
    writeFileSync(built, new Date().toISOString());
  }
  return bun;
}

/// Sobe o site (se não está de pé). `stop` só derruba o que esta chamada subiu.
export async function ensureSite(log = console.log) {
  if (await up()) return { stop: async () => {} };
  const bun = buildSite(log);
  log(`site: next start em ${SITE}`);
  const child = spawn(bun, ['x', 'next', 'start', '--port', String(SITE_PORT), '--hostname', '127.0.0.1'], {
    cwd: APP, shell: true, windowsHide: true, stdio: 'ignore', env, detached: false,
  });
  writeFileSync(PID, String(child.pid));
  for (let i = 0; i < 120; i++) {
    if (await up()) break;
    await sleep(500);
  }
  if (!(await up())) throw new Error(`o site local não respondeu em ${SITE}`);
  const stop = async () => {
    if (process.platform === 'win32') spawnSync('taskkill', ['/pid', String(child.pid), '/T', '/F'], { windowsHide: true, stdio: 'ignore' });
    else child.kill();
    rmSync(PID, { force: true });
  };
  process.on('exit', () => { try { if (process.platform === 'win32') spawnSync('taskkill', ['/pid', String(child.pid), '/T', '/F'], { windowsHide: true, stdio: 'ignore' }); } catch {} });
  return { stop };
}

if (process.argv[1] && process.argv[1].endsWith('coss-site.mjs')) {
  const command = process.argv[2];
  if (command === 'status') {
    console.log((await up()) ? `site de pé em ${SITE}` : 'site parado');
  } else if (command === 'build') {
    buildSite();
  } else if (command === 'start') {
    if (await up()) { console.log(`site já de pé em ${SITE}`); process.exit(0); }
    const bun = buildSite();
    const child = spawn(bun, ['x', 'next', 'start', '--port', String(SITE_PORT), '--hostname', '127.0.0.1'], {
      cwd: APP, shell: true, windowsHide: true, stdio: 'ignore', env, detached: true,
    });
    child.unref();
    mkdirSync(STATE, { recursive: true });
    writeFileSync(PID, String(child.pid));
    for (let i = 0; i < 120 && !(await up()); i++) await sleep(500);
    console.log((await up()) ? `site de pé em ${SITE} (tools/dev.ps1 site stop para parar)` : 'FALHA o site não respondeu');
  } else if (command === 'stop') {
    if (existsSync(PID)) {
      spawnSync('taskkill', ['/pid', readFileSync(PID, 'utf8').trim(), '/T', '/F'], { windowsHide: true, stdio: 'ignore' });
      rmSync(PID, { force: true });
    }
    console.log((await up()) ? 'o site continua de pé (subido por fora: pare o processo next start)' : 'site parado');
  } else {
    console.log('Uso: node tools/parity/coss-site.mjs start|stop|status|build');
    process.exit(2);
  }
}
