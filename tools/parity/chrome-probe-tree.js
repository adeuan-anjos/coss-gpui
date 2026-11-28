// Variante do chrome-probe.js para componentes compostos (Input Group, Menu,
// Scroll Area...). Para cada preview da página, percorre a árvore do exemplo e
// descreve cada elemento com `data-slot`, mais `input`, `textarea`, `svg` e
// `kbd`. Caixas relativas à raiz do exemplo. Só lê a página.
//
// Defina `window.__probeOnly = [índices]` antes de rodar para limitar a alguns
// previews (ordem do documento, começando em 0).
(() => {
  const ctx = document.createElement('canvas').getContext('2d', { willReadFrequently: true });
  const hex = (col) => {
    ctx.clearRect(0, 0, 1, 1); ctx.fillStyle = '#000'; ctx.fillStyle = col; ctx.fillRect(0, 0, 1, 1);
    const d = ctx.getImageData(0, 0, 1, 1).data;
    return '#' + [d[0], d[1], d[2]].map((v) => v.toString(16).padStart(2, '0')).join('') +
      (d[3] < 255 ? '/' + (d[3] / 255).toFixed(3) : '');
  };
  const f = (n) => Number(n.toFixed(2));
  const describe = (el, origin) => {
    const cs = getComputedStyle(el);
    const r = el.getBoundingClientRect();
    const out = {
      tag: el.tagName.toLowerCase(), slot: el.dataset.slot,
      box: [f(r.x - origin.x), f(r.y - origin.y), f(r.width), f(r.height)],
    };
    const text = [...el.childNodes].filter((n) => n.nodeType === 3).map((n) => n.textContent).join('').trim();
    if (text) {
      const range = document.createRange();
      range.selectNodeContents(el);
      const t = range.getBoundingClientRect();
      out.text = text;
      out.textBox = [f(t.x - origin.x), f(t.y - origin.y), f(t.width), f(t.height)];
    }
    if (el.placeholder) out.placeholder = el.placeholder;
    if (el.value) out.value = el.value;
    const pad = cs.padding; if (pad !== '0px') out.padding = pad;
    const margin = cs.margin; if (margin !== '0px') out.margin = margin;
    if (cs.gap !== 'normal') out.gap = cs.gap;
    if (cs.borderRadius !== '0px') out.radius = cs.borderRadius;
    if (cs.borderTopWidth !== '0px' || cs.borderBottomWidth !== '0px') {
      out.border = `${cs.borderTopWidth} ${cs.borderRightWidth} ${cs.borderBottomWidth} ${cs.borderLeftWidth} ${hex(cs.borderTopColor)}`;
    }
    if (cs.backgroundColor !== 'rgba(0, 0, 0, 0)') out.bg = hex(cs.backgroundColor);
    out.color = hex(cs.color);
    out.font = `${cs.fontSize}/${cs.lineHeight} ${cs.fontWeight}`;
    if (cs.opacity !== '1') out.opacity = cs.opacity;
    if (cs.boxShadow !== 'none') out.shadow = cs.boxShadow;
    const before = getComputedStyle(el, '::before');
    if (before.content !== 'none' && before.boxShadow !== 'none') out.before = before.boxShadow;
    if (el.tagName === 'INPUT' || el.tagName === 'TEXTAREA') {
      out.placeholderColor = hex(getComputedStyle(el, '::placeholder').color);
      out.caret = cs.caretColor;
    }
    return out;
  };
  const previews = [...document.querySelectorAll('[data-slot=preview]')];
  const only = window.__probeOnly;
  const result = previews.map((preview, i) => {
    if (only && !only.includes(i)) return null;
    const root = preview.querySelector('[data-slot]') || preview.firstElementChild;
    if (!root) return { i, empty: true };
    const origin = root.getBoundingClientRect();
    const nodes = [root, ...root.querySelectorAll('[data-slot], input, textarea, svg, kbd')];
    return { i, items: nodes.map((n) => describe(n, origin)) };
  }).filter(Boolean);
  return JSON.stringify({
    dpr: devicePixelRatio, dark: document.documentElement.classList.contains('dark'), result,
  });
})();
