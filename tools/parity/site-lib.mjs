// O que a comparação de pixels (`inkdiff.mjs`) e a numérica (`numbers.mjs`)
// fazem igual no site do coss: achar o trecho, os alvos de interação e
// repetir o mesmo gesto nos dois lados (Edge e roteiro da documentação).
import { setTimeout as sleep } from 'node:timers/promises';

/// O elemento do trecho no site: um seletor CSS, ou `preview:N` (o exemplo
/// dentro do N-ésimo `[data-slot=preview]` da página, das páginas geradas por
/// `pages.mjs`), ou `previews:N` (o próprio `[data-slot=preview]`, para um
/// exemplo de vários elementos soltos; a caixa vem do `rect` do trecho).
export const PICK = (sel) => {
  const all = /^previews:(\d+)$/.exec(sel);
  if (all) return `document.querySelectorAll('[data-slot=preview]')[${all[1]}]`;
  const n = /^preview:(\d+)$/.exec(sel);
  return n
    ? `[...(document.querySelectorAll('[data-slot=preview]')[${n[1]}]?.children ?? [])].find((c) => !c.hasAttribute('data-base-ui-focus-guard'))`
    : `document.querySelector(${JSON.stringify(sel)})`;
};

/// Caixa (na tela) do trecho comparado: a do elemento `root`, ou a de
/// `rect` (expressão JavaScript) quando o trecho junta mais de um elemento.
/// Dá `null` enquanto o elemento ainda não existe. Com `inflate`, a caixa
/// cresce tanto em cada lado (o que o exemplo desenha para fora dela).
export const RECT = (region) => `(() => { try { const b = ${region.rect ?? `(() => { const r = ${PICK(region.root)}.getBoundingClientRect();
  return { x: r.x, y: r.y, width: r.width, height: r.height }; })()`}; const i = ${region.inflate ?? 0};
  return { x: b.x - i, y: b.y - i, width: b.width + 2 * i, height: b.height + 2 * i }; } catch { return null; } })()`;

/// Alvos de interação no trecho (coordenadas relativas a ele), **com a
/// própria raiz** (o Button simples é a raiz do exemplo). `margin` amplia a
/// busca para fora do trecho e procura no documento inteiro: os popups ficam
/// num portal fora do elemento. `press`: o gesto que abre ou alterna algo
/// (popup, aba, campo, interruptor, caixa de seleção).
export const TARGETS = (region, margin = 0) => `(() => {
  const box = ${RECT(region)};
  const r = { x: box.x - ${margin}, y: box.y - ${margin}, right: box.x + box.width + ${margin}, bottom: box.y + box.height + ${margin} };
  const root = ${PICK(region.root)};
  const scope = ${margin} > 0 ? [...document.querySelectorAll('*')] : [root, ...root.querySelectorAll('*')];
  const out = [];
  const seen = new Set();
  for (const el of scope) {
    if (!el) continue;
    const cls = el.getAttribute('class') || '';
    const tag = el.tagName.toLowerCase();
    const role = el.getAttribute('role');
    const interactive = ['button', 'a', 'input', 'textarea', 'select'].includes(tag)
      || el.isContentEditable
      || ['button', 'tab', 'switch', 'checkbox', 'menuitem', 'menuitemcheckbox', 'menuitemradio', 'link', 'option', 'radio'].includes(role)
      || (el.hasAttribute('tabindex') && el.tabIndex >= 0);
    const hoverish = /(^|\\s)\\S*hover:/.test(cls) || /(^|\\s)group\\/\\S+/.test(cls);
    if (!interactive && !hoverish) continue;
    // O campo nativo do Base UI só para formulários (Switch, Checkbox:
    // \`aria-hidden\`, \`tabindex=-1\`) não é alvo: o teclado nunca chega nele.
    if (tag === 'input' && (el.getAttribute('aria-hidden') === 'true' || el.tabIndex < 0)) continue;
    // O campo nativo escondido do Base UI (clip-path: inset(50%)) recebe o
    // foco, mas o ponteiro acerta o elemento visível em volta dele.
    const hidden = tag === 'input' && /inset\\(50%\\)/.test(getComputedStyle(el).clipPath || '') && el.parentElement;
    const target = hidden ? el.parentElement : el;
    const b = target.getBoundingClientRect();
    if (b.width < 2 || b.height < 2) continue;
    const cs = getComputedStyle(target);
    if (cs.visibility === 'hidden' || cs.display === 'none') continue;
    const x = b.x + b.width / 2, y = b.y + b.height / 2;
    if (x < r.x || y < r.y || x > r.right || y > r.bottom) continue;
    const hit = document.elementFromPoint(x, y);
    if (!hit || !(hit === target || target.contains(hit))) continue;
    const key = Math.round(x / 3) + ':' + Math.round(y / 3);
    if (seen.has(key)) continue;
    seen.add(key);
    const press = interactive && (el.hasAttribute('aria-haspopup') || el.hasAttribute('aria-expanded')
      || ['tab', 'switch', 'checkbox', 'radio', 'menuitemcheckbox', 'menuitemradio'].includes(role)
      || tag === 'textarea' || tag === 'input' || el.isContentEditable
      || (el.dataset.slot || '').includes('trigger'));
    const label = (el.getAttribute('aria-label') || el.textContent || el.dataset.slot || tag)
      .replace(/\\s+/g, ' ').trim().slice(0, 40);
    // O teclado alcança? (\`tabindex\` ≥ 0 e não desabilitado; o Switch
    // desabilitado do Base UI fica com \`tabindex=-1\`: \`focus()\` o focaria à força.)
    const focusable = interactive && el.tabIndex >= 0 && !el.disabled && el.getAttribute('aria-disabled') !== 'true';
    out.push({ x: Math.round((x - box.x) * 2) / 2, y: Math.round((y - box.y) * 2) / 2, label, press,
      interactive, focusable, slot: el.dataset.slot || tag });
  }
  return out;
})()`;

/// A caixa só vale depois de parar de mudar (fontes que chegam depois
/// reorganizam o layout). Mede até repetir por 600 ms.
export async function stableRect(browser, region) {
  let previous = null;
  for (let i = 0; i < 100; i++) {
    const rect = await browser.eval(RECT(region));
    if (rect && rect.width > 0 && previous
      && ['x', 'y', 'width', 'height'].every((k) => Math.abs(rect[k] - previous[k]) < 0.01)) {
      return rect;
    }
    previous = rect && rect.width > 0 ? rect : null;
    await sleep(300);
  }
  throw new Error(`o trecho ${region.id} não apareceu ou não parou de mudar em 30 s no original`);
}

/// O trecho no meio da tela, parado.
export async function chromeRect(browser, region) {
  const rect = await stableRect(browser, region);
  await browser.eval(`window.scrollBy(0, ${rect.y + rect.height / 2 - 450})`);
  await sleep(400);
  return stableRect(browser, region);
}

/// Foco do teclado no elemento do ponto (`:focus-visible`), sem clicar: uma
/// tecla antes põe o Chrome no modo teclado.
export const FOCUS_AT = (x, y) => `(() => { const el = document.elementFromPoint(${x}, ${y});
  const hidden = el && [...el.querySelectorAll('input')].find((i) => /inset\\(50%\\)/.test(getComputedStyle(i).clipPath || ''));
  const f = el && (el.closest('button,a,input,textarea,select,[tabindex],[contenteditable]:not([contenteditable=false])') ?? hidden);
  if (f) f.focus({ focusVisible: true }); return !!f; })()`;
