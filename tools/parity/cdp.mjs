// Edge sem janela (headless), dirigido pelo protocolo DevTools, para medir e
// capturar o coss ui sem tocar no navegador nem no desktop de quem usa o
// computador. Perfil temporário próprio, apagado ao fechar.
//
// Uso como módulo:
//   const browser = await launch({ width: 1440, height: 900, theme: 'dark' });
//   await browser.goto('https://coss.com/ui/chat');
//   const rect = await browser.eval(`...`);
//   await browser.mouse(x, y); await browser.shot('a.png', clip);
//   await browser.close();

import { spawn } from 'node:child_process';
import { mkdtempSync, readFileSync, rmSync, writeFileSync, existsSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { setTimeout as sleep } from 'node:timers/promises';

const EDGE = [
  'C:/Program Files (x86)/Microsoft/Edge/Application/msedge.exe',
  'C:/Program Files/Microsoft/Edge/Application/msedge.exe',
].find((path) => existsSync(path));

// Os Edges abertos, fechados se o Node sair sem `close` (erro no meio).
const children = new Set();
process.on('exit', () => { for (const child of children) { try { child.kill(); } catch {} } });

export async function launch({ width = 1440, height = 900, theme = 'dark', reduceMotion = true } = {}) {
  if (!EDGE) throw new Error('Edge não encontrado');
  const profile = mkdtempSync(join(tmpdir(), 'coss-parity-'));
  const child = spawn(EDGE, [
    '--headless=new',
    '--remote-debugging-port=0',
    `--user-data-dir=${profile}`,
    '--no-first-run',
    '--no-default-browser-check',
    '--disable-extensions',
    '--disable-sync',
    '--hide-scrollbars',
    '--force-device-scale-factor=2',
    `--window-size=${width},${height}`,
    'about:blank',
  ], { stdio: 'ignore', windowsHide: true });
  children.add(child);
  child.on('exit', () => children.delete(child));

  let port;
  for (let i = 0; i < 100 && !port; i++) {
    await sleep(100);
    const file = join(profile, 'DevToolsActivePort');
    // O Edge pode estar escrevendo o arquivo (EBUSY): tenta de novo.
    try { if (existsSync(file)) port = readFileSync(file, 'utf8').split('\n')[0].trim(); } catch {}
  }
  if (!port) { child.kill(); throw new Error('Edge não abriu a porta de depuração'); }
  let targets = [];
  for (let i = 0; i < 50 && !targets.length; i++) {
    targets = (await (await fetch(`http://127.0.0.1:${port}/json/list`)).json()).filter((t) => t.type === 'page');
    if (!targets.length) await sleep(100);
  }
  const ws = new WebSocket(targets[0].webSocketDebuggerUrl);
  await new Promise((resolve, reject) => { ws.onopen = resolve; ws.onerror = reject; });
  let nextId = 1;
  const pending = new Map();
  const listeners = [];
  ws.onmessage = (event) => {
    const message = JSON.parse(event.data);
    if (message.id && pending.has(message.id)) {
      const { resolve, reject } = pending.get(message.id);
      pending.delete(message.id);
      if (message.error) reject(new Error(`${message.error.message}`));
      else resolve(message.result);
    } else if (message.method) {
      for (const listener of listeners) listener(message);
    }
  };
  const send = (method, params = {}) => new Promise((resolve, reject) => {
    const id = nextId++;
    pending.set(id, { resolve, reject });
    ws.send(JSON.stringify({ id, method, params }));
  });

  await send('Page.enable');
  await send('Runtime.enable');
  await send('Emulation.setDeviceMetricsOverride', { width, height, deviceScaleFactor: 2, mobile: false });
  await send('Emulation.setEmulatedMedia', {
    features: [
      { name: 'prefers-color-scheme', value: theme },
      { name: 'prefers-reduced-motion', value: reduceMotion ? 'reduce' : 'no-preference' },
    ],
  });
  // Números e datas no idioma do original, e não no do computador (o `$0.00`
  // do NumberField saía `US$ 0,00`).
  await send('Emulation.setLocaleOverride', { locale: 'en-US' });
  // O site guarda o tema no localStorage (next-themes).
  await send('Page.addScriptToEvaluateOnNewDocument', {
    source: `try { localStorage.setItem('theme', ${JSON.stringify(theme)}); } catch {}`,
  });

  let pointer = { x: 0, y: 0 };
  const browser = {
    send,
    async goto(url, settle = 2500) {
      const loaded = new Promise((resolve) => {
        const listener = (message) => {
          if (message.method === 'Page.loadEventFired') {
            listeners.splice(listeners.indexOf(listener), 1);
            resolve();
          }
        };
        listeners.push(listener);
      });
      await send('Page.navigate', { url });
      await loaded;
      await browser.eval('document.fonts.ready.then(() => true)');
      await sleep(settle);
    },
    async eval(expression) {
      const result = await send('Runtime.evaluate', { expression, awaitPromise: true, returnByValue: true });
      if (result.exceptionDetails) throw new Error(result.exceptionDetails.exception?.description ?? 'erro no script');
      return result.result.value;
    },
    async mouse(x, y, type = 'mouseMoved', button = 'none') {
      pointer = { x, y };
      await send('Input.dispatchMouseEvent', { type, x, y, button, clickCount: type === 'mouseMoved' ? 0 : 1 });
    },
    async click(x, y) {
      await browser.mouse(x, y);
      await browser.mouse(x, y, 'mousePressed', 'left');
      await browser.mouse(x, y, 'mouseReleased', 'left');
    },
    async wheel(x, y, deltaY) {
      await send('Input.dispatchMouseEvent', { type: 'mouseWheel', x, y, deltaX: 0, deltaY });
    },
    async key(key) {
      const KEYS = {
        tab: ['Tab', 'Tab', 9], escape: ['Escape', 'Escape', 27], enter: ['Enter', 'Enter', 13],
        space: [' ', 'Space', 32], up: ['ArrowUp', 'ArrowUp', 38], down: ['ArrowDown', 'ArrowDown', 40],
        left: ['ArrowLeft', 'ArrowLeft', 37], right: ['ArrowRight', 'ArrowRight', 39],
      };
      const [k, code, keyCode] = KEYS[key.toLowerCase()] ?? [key, key, 0];
      const text = key.toLowerCase() === 'enter' ? '\r' : k.length === 1 ? k : undefined;
      await send('Input.dispatchKeyEvent', { type: 'keyDown', key: k, code, windowsVirtualKeyCode: keyCode, text });
      await send('Input.dispatchKeyEvent', { type: 'keyUp', key: k, code, windowsVirtualKeyCode: keyCode });
    },
    async type(text) {
      for (const c of text) await send('Input.insertText', { text: c });
    },
    /// Captura em pixels físicos (2x); `clip` em pixels lógicos da área
    /// visível (`getBoundingClientRect`). O protocolo mede o recorte a partir
    /// do topo do documento: soma a rolagem.
    async shot(path, clip) {
      const params = { format: 'png', captureBeyondViewport: false };
      if (clip) {
        const scroll = await browser.eval('({ x: window.scrollX, y: window.scrollY })');
        params.clip = { x: clip.x + scroll.x, y: clip.y + scroll.y, width: clip.width, height: clip.height, scale: 1 };
      }
      const { data } = await send('Page.captureScreenshot', params);
      writeFileSync(path, Buffer.from(data, 'base64'));
    },
    /// Liga (`true`) ou desliga `prefers-reduced-motion: reduce`.
    async motion(reduce) {
      await send('Emulation.setEmulatedMedia', {
        features: [
          { name: 'prefers-color-scheme', value: theme },
          { name: 'prefers-reduced-motion', value: reduce ? 'reduce' : 'no-preference' },
        ],
      });
    },
    get pointer() { return pointer; },
    async close() {
      try { await send('Browser.close'); } catch {}
      ws.close();
      await sleep(500);
      child.kill();
      for (let i = 0; i < 20; i++) {
        try { rmSync(profile, { recursive: true, force: true }); break; } catch { await sleep(200); }
      }
    },
  };
  return browser;
}
