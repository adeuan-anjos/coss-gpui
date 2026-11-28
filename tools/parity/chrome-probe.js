// Cole no console da página do componente em coss.com/ui/docs/components/<nome>
// (ou execute pela ferramenta de JavaScript do navegador). Só lê: não clica nem
// altera nada. Devolve JSON com:
//  - dpr, tema e fontes carregadas;
//  - tokens: cada variável CSS do tema convertida para sRGB #rrggbb[/alfa];
//  - examples: medidas calculadas de cada botão/elemento dos previews.
// Os valores `lab()`/`oklch()` passam por um canvas; espere ±1 por canal.
(() => {
  const ctx = document.createElement('canvas').getContext('2d', { willReadFrequently: true });
  const hex = (col) => {
    ctx.clearRect(0, 0, 1, 1); ctx.fillStyle = '#000'; ctx.fillStyle = col; ctx.fillRect(0, 0, 1, 1);
    const d = ctx.getImageData(0, 0, 1, 1).data;
    return '#' + [d[0], d[1], d[2]].map((v) => v.toString(16).padStart(2, '0')).join('') +
      (d[3] < 255 ? '/' + (d[3] / 255).toFixed(3) : '');
  };
  const probe = document.createElement('div');
  document.body.appendChild(probe);
  const tokens = {};
  for (const n of ['background', 'foreground', 'card', 'popover', 'primary', 'primary-foreground',
    'secondary', 'secondary-foreground', 'muted', 'muted-foreground', 'accent', 'accent-foreground',
    'destructive', 'destructive-foreground', 'border', 'input', 'ring', 'sidebar', 'sidebar-foreground',
    'sidebar-accent', 'sidebar-accent-foreground', 'sidebar-border', 'code']) {
    probe.style.color = `var(--${n})`;
    tokens[n] = hex(getComputedStyle(probe).color);
  }
  probe.remove();

  const describe = (el, i) => {
    const cs = getComputedStyle(el);
    const r = el.getBoundingClientRect();
    const range = document.createRange();
    range.selectNodeContents(el);
    const t = range.getBoundingClientRect();
    const svg = el.querySelector('svg');
    const s = svg && svg.getBoundingClientRect();
    return {
      i, text: el.innerText.trim() || '(sem texto)', slot: el.dataset.slot,
      box: `${r.width.toFixed(2)}x${r.height.toFixed(2)}`,
      textBox: `${t.width.toFixed(2)}x${t.height.toFixed(2)} @${(t.x - r.x).toFixed(2)},${(t.y - r.y).toFixed(2)}`,
      padding: cs.padding, gap: cs.gap, radius: cs.borderRadius,
      border: `${cs.borderTopWidth} ${hex(cs.borderTopColor)}`,
      bg: cs.backgroundColor === 'rgba(0, 0, 0, 0)' ? '-' : hex(cs.backgroundColor),
      color: hex(cs.color),
      font: `${cs.fontSize}/${cs.lineHeight} ${cs.fontWeight} opsz:${cs.fontOpticalSizing} fvs:${cs.fontVariationSettings}`,
      opacity: cs.opacity, shadow: cs.boxShadow,
      svg: svg ? `${s.width}x${s.height} op${getComputedStyle(svg).opacity} ml${getComputedStyle(svg).marginLeft}` : '',
    };
  };
  const examples = [...document.querySelectorAll('[data-slot=preview] [data-slot]')]
    .filter((el) => el.parentElement.closest('[data-slot=preview]') === el.closest('[data-slot=preview]'))
    .map(describe);
  const fonts = [...document.fonts].filter((f) => f.status === 'loaded').map((f) => `${f.family} ${f.weight}`);
  const files = performance.getEntriesByType('resource').filter((e) => /\.(woff2?|ttf)/.test(e.name))
    .map((e) => `${e.name.split('/').pop()} ${e.decodedBodySize}B`);
  return JSON.stringify({
    dpr: devicePixelRatio, dark: document.documentElement.classList.contains('dark'),
    fonts, files, tokens, examples,
  }, null, 1);
})();
