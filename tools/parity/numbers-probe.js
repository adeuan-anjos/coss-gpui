// Números de um trecho do site do coss, lidos no próprio navegador
// (`numbers.mjs` injeta este arquivo e chama `__cossNumbers`). Tudo em pixels
// lógicos, relativo ao canto do trecho, numa leitura só (sem escrever no meio:
// nada de reflow forçado entre as medidas).
//
// - `boxes`: todo elemento (e `::before`/`::after`) com fundo, borda, sombra
//   ou contorno visíveis: caixa, fundo, bordas, raios, sombras, opacidade
//   efetiva (produto dos ancestrais, como o GPUI aplica nas cores);
// - `texts`: cada linha de cada nó de texto: a caixa da linha, a tinta
//   (`measureText`, `actualBoundingBox*`, a partir da linha de base), cor,
//   família, tamanho e peso;
// - `icons`: cada `svg`: a caixa (o GPUI rasteriza o ícone na caixa toda) e a
//   cor do traço ou do preenchimento;
// - `images`: cada `img` com a caixa e os raios do recorte;
// - `animations`: as Web Animations em andamento no trecho (transições e
//   animações CSS), para a amostragem no tempo.
//
// Cores: o CSSOM pode devolver `oklch()` ou `color-mix()`; um elemento de
// conversão resolve qualquer cor por `color-mix(in srgb, …)`, que o Chrome
// serializa como `color(srgb r g b / a)` sem perder precisão.
(() => {
  if (window.__cossNumbers) return;
  const probe = document.createElement('div');
  probe.style.cssText = 'position:fixed;left:-99px;top:-99px;width:1px;height:1px;visibility:hidden';
  let probeAttached = false;
  const cache = new Map();
  const rgba = (css) => {
    if (!css || css === 'none' || css === 'transparent') return [0, 0, 0, 0];
    if (cache.has(css)) return cache.get(css);
    if (!probeAttached) { document.documentElement.appendChild(probe); probeAttached = true; }
    probe.style.color = '';
    probe.style.color = `color-mix(in srgb, ${css} 100%, transparent 0%)`;
    const out = getComputedStyle(probe).color;
    let m = /color\(srgb ([-\d.e]+) ([-\d.e]+) ([-\d.e]+)(?: \/ ([-\d.e]+))?\)/.exec(out);
    let v;
    if (m) {
      v = [m[1], m[2], m[3]].map((x) => Math.min(255, Math.max(0, Number(x) * 255)));
      v.push(m[4] === undefined ? 1 : Number(m[4]));
    } else if ((m = /rgba?\(([\d.]+),? ([\d.]+),? ([\d.]+)(?:,? \/? ?([\d.]+))?\)/.exec(out))) {
      v = [Number(m[1]), Number(m[2]), Number(m[3]), m[4] === undefined ? 1 : Number(m[4])];
    } else {
      v = [0, 0, 0, 0];
    }
    v = v.map((x, i) => (i < 3 ? Math.round(x * 100) / 100 : Math.round(x * 1000) / 1000));
    cache.set(css, v);
    return v;
  };
  const px = (s) => parseFloat(s) || 0;
  const r2 = (n) => Math.round(n * 100) / 100;
  const rect = (b, o) => ({ x: r2(b.x - o.x), y: r2(b.y - o.y), w: r2(b.width), h: r2(b.height) });

  /// `box-shadow` em partes: vírgulas de fora dos parênteses; cada sombra
  /// com cor (função ou nome), 2 a 4 medidas e `inset`.
  const shadows = (value) => {
    if (!value || value === 'none') return [];
    const parts = [];
    let depth = 0, start = 0;
    for (let i = 0; i < value.length; i++) {
      const c = value[i];
      if (c === '(') depth++;
      else if (c === ')') depth--;
      else if (c === ',' && depth === 0) { parts.push(value.slice(start, i)); start = i + 1; }
    }
    parts.push(value.slice(start));
    return parts.map((p) => {
      p = p.trim();
      const inset = /\binset\b/.test(p);
      p = p.replace(/\binset\b/, '').trim();
      const fn = /[a-z-]+\([^)]*\)/i.exec(p);
      let color = 'black';
      if (fn) { color = fn[0]; p = p.replace(fn[0], ''); }
      const words = p.trim().split(/\s+/).filter(Boolean);
      const lengths = [];
      for (const w of words) {
        if (/^-?[\d.]+(px)?$/.test(w)) lengths.push(px(w));
        else color = w;
      }
      const [x = 0, y = 0, blur = 0, spread = 0] = lengths;
      return { x, y, blur, spread, inset, color: rgba(color) };
    }).filter((s) => s.color[3] > 0);
  };

  const opacityOf = (el, stop) => {
    let o = 1;
    for (let e = el; e && e !== document.documentElement; e = e.parentElement) {
      o *= Number(getComputedStyle(e).opacity);
      if (e === stop) break;
    }
    return o;
  };

  /// O raio que se vê: um ancestral (ou o próprio elemento, para os
  /// pseudo-elementos) com `overflow` recortando na mesma caixa arredonda os
  /// cantos (o fallback do Avatar dentro do círculo).
  // Por canto: um canto que coincide com o canto do ancestral que recorta
  // (o indicador do Progress no começo do trilho) fica com o raio dele.
  const clipRadius = (start, b, radius) => {
    let out = radius;
    const corners = (r) => [[r.x, r.y], [r.x + r.width, r.y], [r.x + r.width, r.y + r.height], [r.x, r.y + r.height]];
    const mine = corners(b);
    for (let e = start; e && e !== document.body; e = e.parentElement) {
      const ecs = getComputedStyle(e);
      if (ecs.overflow === 'visible' && ecs.overflowX === 'visible') continue;
      const eb = e.getBoundingClientRect();
      const er = [ecs.borderTopLeftRadius, ecs.borderTopRightRadius, ecs.borderBottomRightRadius, ecs.borderBottomLeftRadius]
        .map((r) => Math.min(px(r), eb.width / 2, eb.height / 2, b.width / 2, b.height / 2));
      const theirs = corners(eb);
      out = out.map((r, i) => (Math.abs(mine[i][0] - theirs[i][0]) <= 1 && Math.abs(mine[i][1] - theirs[i][1]) <= 1 ? Math.max(r, er[i]) : r));
    }
    return out;
  };

  /// A caixa pintada de um elemento ou pseudo-elemento, ou `null` sem nada
  /// visível. `b` é a caixa de borda na tela.
  const paint = (cs, b, origin, opacity, path, slot) => {
    const bg = rgba(cs.backgroundColor);
    const bw = [cs.borderTopWidth, cs.borderRightWidth, cs.borderBottomWidth, cs.borderLeftWidth].map(px);
    const styles = [cs.borderTopStyle, cs.borderRightStyle, cs.borderBottomStyle, cs.borderLeftStyle];
    const bc = [cs.borderTopColor, cs.borderRightColor, cs.borderBottomColor, cs.borderLeftColor].map(rgba);
    for (let i = 0; i < 4; i++) if (styles[i] === 'none' || styles[i] === 'hidden' || bc[i][3] === 0) bw[i] = 0;
    const sh = shadows(cs.boxShadow);
    const outline = cs.outlineStyle !== 'none' && px(cs.outlineWidth) > 0 ? {
      width: px(cs.outlineWidth), offset: px(cs.outlineOffset), color: rgba(cs.outlineColor),
    } : null;
    const image = cs.backgroundImage && cs.backgroundImage !== 'none' ? cs.backgroundImage.slice(0, 120) : null;
    if (bg[3] === 0 && !bw.some((w) => w > 0) && !sh.length && !(outline && outline.color[3] > 0) && !image) return null;
    if (b.width <= 0 || b.height <= 0) return null;
    const radius = [cs.borderTopLeftRadius, cs.borderTopRightRadius, cs.borderBottomRightRadius, cs.borderBottomLeftRadius]
      .map((r) => Math.min(px(r), b.width / 2, b.height / 2));
    return {
      path, slot, rect: rect(b, origin), bg, border: bw, borderColor: bc, radius, shadows: sh, outline, image,
      opacity: r2(opacity),
    };
  };

  /// A caixa de um `::before`/`::after` no fluxo (o ponto do Radio:
  /// `before:size-1.5` num `flex items-center justify-center`). O DOM não a
  /// diz; dá para saber quando ele tem tamanho próprio e é o único conteúdo de
  /// um flex em linha. Nos outros casos, fica com os pixels.
  const loneRect = (el, cs, ps) => {
    const other = (which) => {
      const s = getComputedStyle(el, which);
      return s.content && s.content !== 'none' && s.content !== 'normal' && s.display !== 'none' && s.position !== 'absolute';
    };
    if (!/^(static|relative)$/.test(ps.position) || !/flex/.test(cs.display) || !/^row/.test(cs.flexDirection)) return null;
    if (el.childNodes.length || (other('::before') && other('::after')) || (cs.transform && cs.transform !== 'none')) return null;
    const width = px(ps.width), height = px(ps.height);
    if (!(width > 0) || !(height > 0)) return null;
    const b = el.getBoundingClientRect();
    const x = b.x + px(cs.borderLeftWidth) + px(cs.paddingLeft), y = b.y + px(cs.borderTopWidth) + px(cs.paddingTop);
    const freeX = b.right - px(cs.borderRightWidth) - px(cs.paddingRight) - x - width;
    const freeY = b.bottom - px(cs.borderBottomWidth) - px(cs.paddingBottom) - y - height;
    const part = (value) => (value === 'center' ? 0.5 : /end$/.test(value) ? 1 : 0);
    return { x: x + freeX * part(cs.justifyContent), y: y + freeY * part(cs.alignItems), width, height, scale: 1 };
  };

  /// A caixa de `::before`/`::after` posicionado (`absolute inset-*` dentro
  /// de um `relative`): a área de padding do elemento menos os deslocamentos.
  const pseudoRect = (el, cs, ps) => {
    if (ps.position !== 'absolute') return loneRect(el, cs, ps);
    const b = el.getBoundingClientRect();
    // A caixa na tela já vem com o `transform` do elemento (o `scale-120` do
    // polegar do Slider ao arrastar); os valores calculados, não: escalam
    // junto (sem rotação, a escala é a razão entre as duas larguras). A
    // largura do layout é a calculada (`width`, fracionária): `offsetWidth`
    // arredonda para inteiro, e a escala errada (58,45/58) alargava o
    // `::before` do Toggle em 0,9 px.
    const layoutSize = (computed, offset, padA, padB, bA, bB) => {
      const v = px(computed);
      if (!(v > 0)) return offset;
      return cs.boxSizing === 'content-box' ? v + px(padA) + px(padB) + px(bA) + px(bB) : v;
    };
    const lw = layoutSize(cs.width, el.offsetWidth, cs.paddingLeft, cs.paddingRight, cs.borderLeftWidth, cs.borderRightWidth);
    const lh = layoutSize(cs.height, el.offsetHeight, cs.paddingTop, cs.paddingBottom, cs.borderTopWidth, cs.borderBottomWidth);
    const sx = lw ? b.width / lw : 1;
    const sy = lh ? b.height / lh : 1;
    const pad = {
      x: b.x + px(cs.borderLeftWidth) * sx, y: b.y + px(cs.borderTopWidth) * sy,
      w: b.width - (px(cs.borderLeftWidth) + px(cs.borderRightWidth)) * sx,
      h: b.height - (px(cs.borderTopWidth) + px(cs.borderBottomWidth)) * sy,
    };
    const t = ps.top === 'auto' ? null : px(ps.top) * sy;
    const l = ps.left === 'auto' ? null : px(ps.left) * sx;
    const r = ps.right === 'auto' ? null : px(ps.right) * sx;
    const bt = ps.bottom === 'auto' ? null : px(ps.bottom) * sy;
    const w = ps.width === 'auto' ? null : px(ps.width) * sx;
    const h = ps.height === 'auto' ? null : px(ps.height) * sy;
    // Com os dois deslocamentos (`inset-0`), a caixa sai deles e da caixa na
    // tela (o valor resolvido de `right` é o usado, também quando a largura
    // foi dada); a largura calculada só entra com um lado só.
    const x = l !== null ? pad.x + l : r !== null && w !== null ? pad.x + pad.w - r - w : pad.x;
    const width = l !== null && r !== null ? pad.w - l - r : w !== null ? w : pad.w - (l ?? 0) - (r ?? 0);
    const y = t !== null ? pad.y + t : bt !== null && h !== null ? pad.y + pad.h - bt - h : pad.y;
    const height = t !== null && bt !== null ? pad.h - t - bt : h !== null ? h : pad.h - (t ?? 0) - (bt ?? 0);
    return { x, y, width, height, scale: sx };
  };

  // A tinta do texto: o `measureText` do Chrome arredonda a tinta para
  // pixels inteiros (para fora: até ~2 px a mais) e medir numa fonte maior
  // muda o desenho (a Cal Sans tem eixo de tamanho óptico). Então o texto é
  // desenhado no tamanho real num canvas S vezes mais denso e a tinta sai da
  // varredura dos pixels (precisão de 1/S px; o GPUI dá a tinta em pixels do
  // dispositivo, 1/2 px).
  const S = 4;
  const canvas = document.createElement('canvas');
  canvas.width = 4096; canvas.height = 512;
  const ctx = canvas.getContext('2d', { willReadFrequently: true });
  const inkOf = (cs, text) => {
    const size = px(cs.fontSize);
    ctx.setTransform(1, 0, 0, 1, 0, 0);
    ctx.font = `${cs.fontStyle} ${cs.fontWeight} ${size}px ${cs.fontFamily}`;
    ctx.letterSpacing = cs.letterSpacing === 'normal' ? '0px' : cs.letterSpacing;
    const t = cs.textTransform === 'uppercase' ? text.toUpperCase() : cs.textTransform === 'lowercase' ? text.toLowerCase() : text;
    const m = ctx.measureText(t);
    const scale = Math.max(1, Math.min(S, Math.floor(canvas.width / (m.width + 4 * size)), Math.floor(canvas.height / (3 * size))));
    const ox = 2 * size, oy = 2 * size;
    const w = Math.ceil((m.width + 4 * size) * scale), h = Math.ceil(3 * size * scale);
    ctx.clearRect(0, 0, w, h);
    ctx.setTransform(scale, 0, 0, scale, 0, 0);
    ctx.fillStyle = '#000';
    ctx.textBaseline = 'alphabetic';
    ctx.fillText(t, ox, oy);
    const data = ctx.getImageData(0, 0, w, h).data;
    let x0 = w, y0 = h, x1 = -1, y1 = -1;
    for (let y = 0; y < h; y++) {
      for (let x = 0; x < w; x++) {
        if (data[(y * w + x) * 4 + 3] > 0) {
          if (x < x0) x0 = x;
          if (x > x1) x1 = x;
          if (y < y0) y0 = y;
          if (y > y1) y1 = y;
        }
      }
    }
    if (x1 < 0) { x0 = x1 = ox * scale; y0 = y1 = oy * scale; }
    return {
      width: m.width,
      actualBoundingBoxLeft: ox - x0 / scale, actualBoundingBoxRight: (x1 + 1) / scale - ox,
      actualBoundingBoxAscent: oy - y0 / scale, actualBoundingBoxDescent: (y1 + 1) / scale - oy,
      fontBoundingBoxAscent: m.fontBoundingBoxAscent, fontBoundingBoxDescent: m.fontBoundingBoxDescent,
    };
  };

  /// As linhas de um nó de texto: os retângulos do `Range` e, para cada
  /// um, os caracteres que caem nele (um retângulo por caractere, agrupado
  /// pelo topo).
  const lines = (node) => {
    const out = [];
    const range = document.createRange();
    const text = node.data;
    let current = null;
    for (let i = 0; i < text.length; i++) {
      range.setStart(node, i);
      range.setEnd(node, i + 1);
      const r = range.getClientRects()[0];
      if (!r || r.width === 0 && /\s/.test(text[i])) { if (current) current.text += text[i]; continue; }
      if (!current || Math.abs(r.top - current.top) > 1) {
        current = { top: r.top, left: r.left, right: r.right, bottom: r.bottom, text: '' };
        out.push(current);
      }
      current.text += text[i];
      current.left = Math.min(current.left, r.left);
      current.right = Math.max(current.right, r.right);
      current.bottom = Math.max(current.bottom, r.bottom);
    }
    return out;
  };

  // `live`: a caixa do trecho agora (depois do gesto). O tamanho e a margem
  // saem dela: o "Show more" das mensagens longas cresce o trecho de 346 para
  // 498 px, e o site media com a caixa de antes, cortando o que passava de
  // 346 + 96 (pendência (e), 01/12/2026). A origem continua a de antes do
  // gesto (`rebase` acompanha o contêiner).
  window.__cossNumbers = (root, start, live) => {
    const box = live && live.width > 0 ? { x: start.x, y: start.y, width: live.width, height: live.height } : start;
    const origin = { x: box.x, y: box.y };
    const out = { size: { w: r2(box.width), h: r2(box.height) }, container: null, boxes: [], texts: [], icons: [], images: [], animations: [] };
    // O fundo da página (as cores translúcidas se comparam compostas nele).
    // O fundo opaco mais próximo atrás do exemplo (o cartão do preview, branco
    // no claro), não o do `body` (250 no claro): é sobre ele que as cores
    // translúcidas se compõem na tela.
    out.page = [document.body, document.documentElement].map((e) => rgba(getComputedStyle(e).backgroundColor))
      .find((c) => c[3] > 0) ?? [255, 255, 255, 1];
    for (let e = root.parentElement; e && e !== document.body; e = e.parentElement) {
      const c = rgba(getComputedStyle(e).backgroundColor);
      if (c[3] >= 0.99) { out.page = c; break; }
    }
    const preview = root.closest?.('[data-slot=preview]');
    if (preview) out.container = rect(preview.getBoundingClientRect(), origin);
    // A margem dos popups (a mesma do `MARGIN` do nosso lado).
    const M = 96;
    out.origin = { x: r2(box.x), y: r2(box.y) };
    let extra = 0;
    const inside = (b) => b.x + b.width > box.x - M - extra && b.y + b.height > box.y - M - extra
      && b.x < box.x + box.width + M + extra && b.y < box.y + box.height + M + extra;
    const visible = (cs) => cs.display !== 'none' && cs.visibility !== 'hidden' && cs.visibility !== 'collapse';
    let index = 0;
    // O recorte dos ancestrais com `overflow` (a viewport do ScrollArea): o
    // que cai todo fora dele não se vê (o GPUI nem o desenha), e a tinta de
    // um texto cortado é a parte de dentro (a do nosso lado é a visível).
    const cut = (a, c) => {
      if (!c) return a;
      const x0 = Math.max(a.x, c.x), y0 = Math.max(a.y, c.y);
      const x1 = Math.min(a.x + a.width, c.x + c.width), y1 = Math.min(a.y + a.height, c.y + c.height);
      return x1 > x0 && y1 > y0 ? { x: x0, y: y0, width: x1 - x0, height: y1 - y0 } : null;
    };
    const walk = (el, path, fixed = false, clip = null, turned = false) => {
      const cs = getComputedStyle(el);
      if (!fixed && cs.position === 'fixed') {
        const mark = [out.boxes.length, out.texts.length, out.icons.length, out.images.length];
        extra = 240;
        walk(el, path, true);
        extra = 0;
        [out.boxes, out.texts, out.icons, out.images].forEach((list, i) => list.slice(mark[i]).forEach((x) => { x.fixed = true; }));
        return;
      }
      if (!visible(cs) && el.tagName !== 'svg') {
        if (cs.display === 'none') return;
      }
      const slot = el.dataset?.slot || el.tagName.toLowerCase();
      const here = `${path}/${slot}`;
      const b = el.getBoundingClientRect();
      const opacity = opacityOf(el, null);
      if (opacity === 0) return;
      // Girado (o próprio `transform` ou o de um ancestral: os cartões de
      // trás do Empty): a caixa medida é a envolvente; a sombra do `::before`
      // e o reflexo não se medem aqui (ficam com os pixels, como o caminho
      // do nosso lado).
      const m = /^matrix\(([^)]*)\)$/.exec(cs.transform || '');
      const turn = turned || (!!m && m[1].split(',').slice(1, 3).some((v) => Math.abs(Number(v)) > 1e-6));
      // `visuallyHidden` do Base UI (o `<input type=range>` dentro do polegar
      // do Slider): `clip-path: inset(50%)` recorta tudo, até o contorno de
      // foco do navegador.
      if (cs.clipPath === 'inset(50%)') return;
      const seen =(r) => inside(r) && !!cut(r, clip);
      // O recorte para os filhos: a caixa de preenchimento, nos eixos com
      // `overflow` diferente de `visible`.
      let inner = clip;
      if (cs.overflowX !== 'visible' || cs.overflowY !== 'visible') {
        const pad = {
          x: b.x + px(cs.borderLeftWidth), y: b.y + px(cs.borderTopWidth),
          width: b.width - px(cs.borderLeftWidth) - px(cs.borderRightWidth),
          height: b.height - px(cs.borderTopWidth) - px(cs.borderBottomWidth),
        };
        const own = {
          x: cs.overflowX !== 'visible' ? pad.x : -1e6, width: cs.overflowX !== 'visible' ? pad.width : 2e6,
          y: cs.overflowY !== 'visible' ? pad.y : -1e6, height: cs.overflowY !== 'visible' ? pad.height : 2e6,
        };
        inner = cut(own, clip) ?? { x: 0, y: 0, width: 0, height: 0 };
      }
      if (el instanceof SVGSVGElement) {
        if (visible(cs) && seen(b) && b.width > 0) {
          const stroke = cs.stroke && cs.stroke !== 'none' ? rgba(cs.stroke) : null;
          const fill = cs.fill && cs.fill !== 'none' ? rgba(cs.fill) : null;
          const name = /(?:^|\s)lucide-([a-z0-9-]+)/.exec(el.getAttribute('class') || '')?.[1] ?? null;
          out.icons.push({ path: here, slot, name, rect: rect(b, origin), color: stroke ?? fill, opacity: r2(opacity) });
        }
        return;
      }
      if (visible(cs) && seen(b)) {
        const p = paint(cs, b, origin, opacity, here, slot);
        if (p) { p.radius = clipRadius(el.parentElement, b, p.radius); if (turn) p.turned = true; out.boxes.push(p); }
        for (const which of ['::before', '::after']) {
          const ps = getComputedStyle(el, which);
          if (!ps.content || ps.content === 'none' || ps.content === 'normal' || ps.display === 'none') continue;
          const pr = pseudoRect(el, cs, ps);
          if (!pr) continue;
          const pp = paint(ps, pr, origin, opacity * Number(ps.opacity), `${here}${which}`, `${slot}${which}`);
          if (pp) { pp.radius = clipRadius(el, pr, pp.radius.map((v) => v * pr.scale)); if (turn) pp.turned = true; out.boxes.push(pp); }
        }
        if (el.tagName === 'IMG' && b.width > 0) {
          let radius = [cs.borderTopLeftRadius, cs.borderTopRightRadius, cs.borderBottomRightRadius, cs.borderBottomLeftRadius].map((r) => Math.min(px(r), b.width / 2, b.height / 2));
          for (let e = el.parentElement; e && radius.every((r) => r === 0); e = e.parentElement) {
            const ecs = getComputedStyle(e);
            if (ecs.overflow === 'visible') continue;
            const eb = e.getBoundingClientRect();
            if (Math.abs(eb.width - b.width) > 1 || Math.abs(eb.height - b.height) > 1) break;
            radius = [ecs.borderTopLeftRadius, ecs.borderTopRightRadius, ecs.borderBottomRightRadius, ecs.borderBottomLeftRadius]
              .map((r) => Math.min(px(r), b.width / 2));
          }
          out.images.push({ path: here, rect: rect(b, origin), radius, opacity: r2(opacity), loaded: el.complete && el.naturalWidth > 0 });
        }
      }
      // O texto de um campo (o valor, ou o `::placeholder`) não é nó de texto:
      // uma linha a partir da caixa de conteúdo (`input` centrado na altura,
      // `textarea` no alto).
      if ((el.tagName === 'INPUT' || el.tagName === 'TEXTAREA') && visible(cs) && inside(b)
        && !['checkbox', 'radio', 'range', 'hidden'].includes(el.type) && el.getAttribute('aria-hidden') !== 'true') {
        const value = el.value || el.placeholder || '';
        const first = value.split('\n')[0].trim();
        if (first) {
          const ps = el.value ? cs : getComputedStyle(el, '::placeholder');
          const color = rgba(ps.color);
          const m = inkOf(cs, first);
          // O `text-align` do campo (o NumberFieldInput é `text-center`): o
          // que sobra da largura vai para os lados. Texto maior que o campo
          // começa na esquerda.
          const cw = b.width - px(cs.borderLeftWidth) - px(cs.borderRightWidth) - px(cs.paddingLeft) - px(cs.paddingRight);
          const side = cs.textAlign === 'center' ? 0.5 : (cs.textAlign === 'right' || cs.textAlign === 'end') ? 1 : 0;
          const cx = b.x + px(cs.borderLeftWidth) + px(cs.paddingLeft) + Math.max(0, cw - m.width) * side;
          const cy = b.y + px(cs.borderTopWidth) + px(cs.paddingTop);
          const ch = b.height - px(cs.borderTopWidth) - px(cs.borderBottomWidth) - px(cs.paddingTop) - px(cs.paddingBottom);
          const lh = cs.lineHeight === 'normal' ? m.fontBoundingBoxAscent + m.fontBoundingBoxDescent : px(cs.lineHeight);
          const lineTop = el.tagName === 'INPUT' ? cy + (ch - lh) / 2 : cy;
          const baseline = lineTop + (lh - (m.fontBoundingBoxAscent + m.fontBoundingBoxDescent)) / 2 + m.fontBoundingBoxAscent;
          const ink = {
            x: cx - m.actualBoundingBoxLeft, y: baseline - m.actualBoundingBoxAscent,
            width: m.actualBoundingBoxLeft + m.actualBoundingBoxRight, height: m.actualBoundingBoxAscent + m.actualBoundingBoxDescent,
          };
          if (color[3] > 0) {
            out.texts.push({
              path: `${here}#campo`, text: first.slice(0, 60), line: rect({ x: cx, y: lineTop, width: m.width, height: lh }, origin), ink: rect(ink, origin),
              baseline: r2(baseline - origin.y), color, opacity: r2(opacity),
              font: { family: cs.fontFamily.split(',')[0].replace(/"/g, ''), size: px(cs.fontSize), weight: Number(cs.fontWeight) },
              align: cs.textAlign, field: true,
              features: [cs.fontVariantNumeric, cs.fontFeatureSettings].filter((f) => f && f !== 'normal').join(' ') || null,
            });
          }
        }
      }
      // O placeholder de um editor `contenteditable` (o ComposerInput:
      // `data-empty:before:content-[attr(data-placeholder)]`): o texto do
      // `::before`, uma linha no alto da caixa de conteúdo.
      if (el.isContentEditable && el.getAttribute('contenteditable') !== null && visible(cs) && inside(b)) {
        const bs = getComputedStyle(el, '::before');
        const quoted = /^"(.*)"$/s.exec(bs.content ?? '');
        const first = quoted ? quoted[1].replace(/\\"/g, '"').split('\n')[0].trim() : '';
        const color = rgba(bs.color);
        if (first && color[3] > 0 && bs.display !== 'none') {
          const m = inkOf(bs, first);
          const cx = b.x + px(cs.borderLeftWidth) + px(cs.paddingLeft);
          const lineTop = b.y + px(cs.borderTopWidth) + px(cs.paddingTop);
          const lh = bs.lineHeight === 'normal' ? m.fontBoundingBoxAscent + m.fontBoundingBoxDescent : px(bs.lineHeight);
          const baseline = lineTop + (lh - (m.fontBoundingBoxAscent + m.fontBoundingBoxDescent)) / 2 + m.fontBoundingBoxAscent;
          const ink = {
            x: cx - m.actualBoundingBoxLeft, y: baseline - m.actualBoundingBoxAscent,
            width: m.actualBoundingBoxLeft + m.actualBoundingBoxRight, height: m.actualBoundingBoxAscent + m.actualBoundingBoxDescent,
          };
          out.texts.push({
            path: `${here}#placeholder`, text: first.slice(0, 60), line: rect({ x: cx, y: lineTop, width: m.width, height: lh }, origin), ink: rect(ink, origin),
            baseline: r2(baseline - origin.y), color, opacity: r2(opacity),
            font: { family: bs.fontFamily.split(',')[0].replace(/"/g, ''), size: px(bs.fontSize), weight: Number(bs.fontWeight) },
            align: bs.textAlign, field: true, features: null,
          });
        }
      }
      for (const child of el.childNodes) {
        if (child.nodeType === Node.TEXT_NODE) {
          if (!child.data.trim() || !visible(cs)) continue;
          const color = rgba(cs.color);
          if (color[3] === 0) continue;
          for (const line of lines(child)) {
            const lb = { x: line.left, y: line.top, width: line.right - line.left, height: line.bottom - line.top };
            if (!inside(lb) || !cut(lb, inner)) continue;
            const t = line.text.replace(/\s+$/, '').replace(/^\s+/, '');
            if (!t) continue;
            const m = inkOf(cs, t);
            const lead = line.text.length - line.text.replace(/^\s+/, '').length;
            const leadWidth = lead ? inkOf(cs, line.text.slice(0, lead)).width : 0;
            const startX = line.left + leadWidth;
            const baseline = line.top + m.fontBoundingBoxAscent;
            const ink = {
              x: startX - m.actualBoundingBoxLeft, y: baseline - m.actualBoundingBoxAscent,
              width: m.actualBoundingBoxLeft + m.actualBoundingBoxRight,
              height: m.actualBoundingBoxAscent + m.actualBoundingBoxDescent,
            };
            const shown = cut(ink, inner);
            if (!shown) continue;
            out.texts.push({
              path: `${here}#${index++}`, text: t.slice(0, 60), line: rect(lb, origin), ink: rect(shown, origin),
              baseline: r2(baseline - origin.y), color, opacity: r2(opacity),
              font: { family: cs.fontFamily.split(',')[0].replace(/"/g, ''), size: px(cs.fontSize), weight: Number(cs.fontWeight) },
              align: cs.textAlign,
              // `tabular-nums` e afins: o canvas não aplica, a tinta medida é aproximada.
              features: [cs.fontVariantNumeric, cs.fontFeatureSettings].filter((f) => f && f !== 'normal').join(' ') || null,
            });
          }
        } else if (child.nodeType === Node.ELEMENT_NODE) {
          walk(child, here, fixed, inner, turn);
        }
      }
    };
    walk(root, '');
    // Popups num portal (filhos do `body` fora do exemplo) que caem na área.
    for (const el of document.body.children) {
      if (el === probe || el.contains(root) || ['SCRIPT', 'STYLE', 'NEXT-ROUTE-ANNOUNCER'].includes(el.tagName)) continue;
      const b = el.getBoundingClientRect();
      const anyInside = inside(b) || [...el.querySelectorAll('*')].some((c) => inside(c.getBoundingClientRect()) && c.getBoundingClientRect().width > 0);
      if (anyInside) walk(el, '/portal');
    }
    for (const a of document.getAnimations()) {
      const target = a.effect?.target;
      if (!target || !(root === target || root.contains(target))) continue;
      const timing = a.effect.getComputedTiming();
      out.animations.push({
        kind: a.constructor.name, name: a.transitionProperty ?? a.animationName ?? '',
        duration: Number(timing.duration) || 0, delay: Number(timing.delay) || 0,
        easing: a.effect.getTiming().easing, iterations: timing.iterations === Infinity ? 'inf' : timing.iterations,
        slot: target.dataset?.slot || target.tagName.toLowerCase(),
      });
    }
    return out;
  };
})();
