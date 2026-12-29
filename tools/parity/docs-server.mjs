// Uma janela da documentação aberta durante a comparação inteira
// (`COSS_DOCS_SERVE`, ver docs/src/script.rs), camuflada (nunca aparece na
// tela), que grava as próprias capturas. Cada estado começa com `reset`,
// que volta a página ao estado de quando a janela abriu, em vez de abrir um
// processo novo.
//
//   const docs = await openDocs({ root, page: 'Chat', theme: 'dark', outDir });
//   const shots = await docs.run('reset chat-hero; origin chat-hero; shot rest');
//   // shots: [{ name, path, bounds: Map<id, {x, y, width, height}> }]
//   await docs.close();

import { spawn } from 'node:child_process';
import { join } from 'node:path';
import { existsSync } from 'node:fs';

// Apenas o cabeçalho é UTF-8. O corpo RGBA pode conter qualquer byte, inclusive
// quebras de linha. Um pacote do pipe pode terminar no meio de qualquer campo.
export function frameReader(emit) {
  let prefix = Buffer.alloc(0), frame = null, offset = 0;
  return function receive(chunk) {
    while (chunk.length) {
      if (frame) {
        const n = Math.min(chunk.length, frame.data.length - offset);
        chunk.copy(frame.data, offset, 0, n);
        offset += n;
        chunk = chunk.subarray(n);
        if (offset === frame.data.length) {
          emit(frame);
          frame = null;
        }
        continue;
      }
      const end = chunk.indexOf(10);
      if (prefix.length + (end < 0 ? chunk.length : end) > 65536) throw Error('Linha do GPUI grande demais');
      if (end < 0) { prefix = Buffer.concat([prefix, chunk]); return; }
      const line = Buffer.concat([prefix, chunk.subarray(0, end)]).toString('utf8').replace(/\r$/, '');
      prefix = Buffer.alloc(0);
      chunk = chunk.subarray(end + 1);
      if (!line.startsWith('rgba ')) { emit(line); continue; }
      const fields = line.split(' ');
      const [fullWidth, fullHeight, x, y, width, height] = fields.slice(1, 7).map(Number);
      const name = fields.slice(7).join(' ');
      if (!name || ![fullWidth, fullHeight, x, y, width, height].every(Number.isSafeInteger)
          || fullWidth !== 2880 || fullHeight !== 1800 || x < 0 || y < 0 || width < 1 || height < 1
          || x + width > fullWidth || y + height > fullHeight) throw Error('Cabeçalho RGBA inválido: ' + line);
      frame = { name, fullWidth, fullHeight, x, y, width, height, data: Buffer.allocUnsafe(width * height * 4) };
      offset = 0;
    }
  };
}

/// Fila de respostas de um processo que responde linha a linha. Linhas que
/// chegam antes de alguém pedir ficam guardadas (um pedaço da saída costuma
/// trazer várias).
function responder(child, name) {
  const waiting = [];
  const ready = [];
  let failure = null;
  const fail = (error) => {
    failure ??= error;
    while (waiting.length) waiting.shift().reject(failure);
  };
  const receive = frameReader((line) => {
    const next = waiting.shift();
    if (next) next.resolve(line);
    else ready.push(line);
  });
  child.stdout.on('data', chunk => {
    try { receive(chunk); } catch (error) { fail(error); child.kill(); }
  });
  let stderr = '';
  child.stderr.setEncoding('utf8');
  child.stderr.on('data', (d) => { stderr = (stderr + d).slice(-4000); });
  child.on('exit', (code) => fail(new Error(`${name} terminou (código ${code}): ${stderr.trim()}`)));
  child.on('error', fail);
  return {
    next(timeoutMs = 60_000) {
      if (ready.length) return Promise.resolve(ready.shift());
      if (failure) return Promise.reject(failure);
      return new Promise((resolve, reject) => {
        const entry = { resolve: (v) => { clearTimeout(timer); resolve(v); }, reject: (e) => { clearTimeout(timer); reject(e); } };
        const timer = setTimeout(() => {
          waiting.splice(waiting.indexOf(entry), 1);
          reject(new Error(`${name} não respondeu em ${timeoutMs} ms`));
        }, timeoutMs);
        waiting.push(entry);
      });
    },
    get stderr() { return stderr; },
  };
}

export async function openDocs({ root, page, theme, outDir, exe, place, heights }) {
  exe ??= join(process.env.CARGO_TARGET_DIR || join(root, 'target'), 'debug', 'coss-gpui-docs.exe');
  if (!existsSync(exe)) throw new Error(`Compile antes: cargo build -p coss-gpui-docs (${exe})`);

  // `GPUI_WINDOWS_CLOAKED`: a janela nasce camuflada pelo DWM e nunca aparece
  // na tela. A janela usa Window::render_to_image e envia os bytes no
  // pedido @rgba. Os roteiros de captura manual continuam gravando em disco.
  const env = { ...process.env, COSS_DOCS_PAGE: page, COSS_DOCS_THEME: theme, COSS_DOCS_OFFSCREEN: '1',
    COSS_DOCS_BOUNDS: '1', COSS_DOCS_REDUCE_MOTION: '1', COSS_DOCS_SERVE: '1', COSS_DOCS_SHOT_DIR: outDir,
    GPUI_WINDOWS_CLOAKED: '1', GPUI_WINDOWS_SCALE_FACTOR: '2' };
  for (const key of ['COSS_DOCS_SCRIPT', 'COSS_DOCS_ANCHOR', 'COSS_DOCS_REVEAL', 'COSS_DOCS_PLACE']) delete env[key];
  // `place`: o arquivo do `COSS_DOCS_PLACE` (o `reset` relê a cada vez).
  if (place) env.COSS_DOCS_PLACE = place;
  delete env.COSS_DOCS_HEIGHTS;
  if (heights) env.COSS_DOCS_HEIGHTS = heights;
  const child = spawn(exe, [], { cwd: root, env, stdio: ['pipe', 'pipe', 'pipe'], windowsHide: true });
  // Escrever para uma janela que já fechou não pode derrubar o Node.
  child.stdin.on('error', () => {});
  const replies = responder(child, 'a documentação');
  const ready = await replies.next(60_000).catch((error) => { child.kill(); throw error; });
  if (ready !== 'ready') { child.kill(); throw new Error(`a documentação não iniciou: ${ready}`); }

  // Um roteiro por vez. Depois de um erro ou prazo vencido, a janela pode
  // ainda estar no roteiro antigo e mandar linhas dele: ela é fechada e não
  // aceita mais roteiros (a comparação inteira falha, sem resultado misturado).
  let queue = Promise.resolve();
  let broken = null;
  const docs = {
    /// Executa um roteiro (uma linha, passos separados por `;`) e devolve as
    /// capturas que ele pediu, com a caixa de cada exemplo no momento delas.
    run(script, timeoutMs = 180_000) {
      if (/[\r\n]/.test(script)) throw new Error('o roteiro precisa ser uma linha só');
      const job = queue.then(async () => {
        if (broken) throw broken;
        const deadline = Date.now() + timeoutMs;
        const left = () => Math.max(1, deadline - Date.now());
        try {
          child.stdin.write(`${script}\n`);
          const shots = [];
          let bounds = new Map();
          for (;;) {
            const line = await replies.next(left());
            if (typeof line !== 'string') {
              shots.push({ name: line.name, image: line, bounds });
              bounds = new Map();
              continue;
            }
            if (line === 'done') return shots;
            if (line.startsWith('error ')) throw new Error(`roteiro da documentação: ${line.slice(6)} (em: ${script.slice(0, 200)})`);
            if (line.startsWith('bounds ')) {
              const words = line.slice(7).trim().split(' ');
              const [x, y, width, height] = words.slice(-4).map(Number);
              bounds.set(words.slice(0, -4).join(' '), { x, y, width, height });
            } else if (line.startsWith('saved ')) {
              const name = line.slice(6);
              shots.push({ name, path: join(outDir, `${name}.png`), bounds });
              bounds = new Map();
            }
            // Outras linhas (`script: foco ...`) são diagnóstico.
          }
        } catch (error) {
          broken = error;
          child.kill();
          throw error;
        }
      });
      queue = job.catch(() => {});
      return job;
    },
    async close() {
      try { child.stdin.write('quit\n'); } catch {}
      const exited = new Promise((resolve) => (child.exitCode !== null ? resolve() : child.once('exit', resolve)));
      const timeout = setTimeout(() => child.kill(), 5000);
      try { await exited; } finally { clearTimeout(timeout); }
    },
    kill: () => child.kill(),
  };
  return docs;
}
