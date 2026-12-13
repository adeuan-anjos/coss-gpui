// A comparação de um estado (recorte, máscara fora do trecho, tinta e
// superfícies, folha), separada do orquestrador para rodar em paralelo em
// `worker_threads` (`compare-pool.mjs`): cada estado é independente depois que
// o repouso do trecho foi comparado.

import { readPng, writePng, crop } from './png.mjs';
import { compare, sheet, summarize } from './inkdiff-core.mjs';
import { differenceSheet, inspectPixels } from './pixel-diff.mjs';

/// Recorte com margem `m` em volta de `rect` (px lógicos), a 2x.
export function cropAround(img, rect, m) {
  const x = Math.round((rect.x - m.left) * 2) - (img.x ?? 0);
  const y = Math.round((rect.y - m.top) * 2) - (img.y ?? 0);
  const w = Math.round((rect.width + m.left + m.right) * 2);
  const h = Math.round((rect.height + m.top + m.bottom) * 2);
  if (img.fullWidth && (x < 0 || y < 0 || x + w > img.width || y + h > img.height ||
      img.data.length !== img.width * img.height * 4)) throw Error('Recorte fora do quadro RGBA: ' + img.name);
  return crop(img, x, y, w, h);
}

/// Fora do trecho, apaga o que é igual ao repouso (ou tudo, no repouso).
///
/// O que mudou fica com a caixa inteira de cada região que mudou (pixels
/// vizinhos juntos, até 4 px físicos de distância): o miolo de um popup da
/// mesma cor do fundo da página não muda em relação ao repouso, e apagá-lo
/// só de um lado (os fundos das duas páginas são diferentes) virava achado.
///
/// `halos`: zonas (px lógicos relativos ao trecho) que ficam mesmo fora dele,
/// nos dois lados: os halos de sombra e desfoque que passam da caixa do
/// trecho (a pista restrita os compara; antes, a margem era toda apagada).
export function maskOutside(img, rest, m, inner, halos = []) {
  const out = { width: img.width, height: img.height, data: new Uint8Array(img.data) };
  const { width: w, height: h } = img;
  const x0 = m.left * 2, y0 = m.top * 2, x1 = x0 + inner.width * 2, y1 = y0 + inner.height * 2;
  const zones = halos.map((r) => ({ x0: x0 + r.x * 2, y0: y0 + r.y * 2, x1: x0 + (r.x + r.w) * 2, y1: y0 + (r.y + r.h) * 2 }));
  const inside = (x, y) => (x >= x0 && x < x1 && y >= y0 && y < y1)
    || zones.some((z) => x >= z.x0 && x < z.x1 && y >= z.y0 && y < z.y1);
  const changed = new Uint8Array(w * h);
  if (rest) {
    for (let y = 0; y < h; y++) {
      for (let x = 0; x < w; x++) {
        if (inside(x, y)) continue;
        const i = (y * w + x) * 4;
        if (Math.max(Math.abs(img.data[i] - rest.data[i]), Math.abs(img.data[i + 1] - rest.data[i + 1]),
          Math.abs(img.data[i + 2] - rest.data[i + 2])) >= 10) changed[y * w + x] = 1;
      }
    }
  }
  // Regiões de pixels mudados (vizinhos até 4 px) e a caixa de cada uma.
  const keep = new Uint8Array(w * h);
  const seen = new Uint8Array(w * h);
  const GAP = 4;
  const stack = [];
  for (let start = 0; start < w * h; start++) {
    if (!changed[start] || seen[start]) continue;
    let bx0 = w, by0 = h, bx1 = -1, by1 = -1;
    seen[start] = 1;
    stack.push(start);
    while (stack.length) {
      const p = stack.pop();
      const x = p % w, y = (p - x) / w;
      if (x < bx0) bx0 = x; if (x > bx1) bx1 = x; if (y < by0) by0 = y; if (y > by1) by1 = y;
      for (let dy = -GAP; dy <= GAP; dy++) {
        for (let dx = -GAP; dx <= GAP; dx++) {
          const nx = x + dx, ny = y + dy;
          if (nx < 0 || ny < 0 || nx >= w || ny >= h) continue;
          const q = ny * w + nx;
          if (changed[q] && !seen[q]) { seen[q] = 1; stack.push(q); }
        }
      }
    }
    for (let y = by0; y <= by1; y++) for (let x = bx0; x <= bx1; x++) keep[y * w + x] = 1;
  }
  for (let y = 0; y < h; y++) {
    for (let x = 0; x < w; x++) {
      if (inside(x, y) || keep[y * w + x]) continue;
      const i = (y * w + x) * 4;
      out.data[i] = 0; out.data[i + 1] = 0; out.data[i + 2] = 0;
      out.data[i + 3] = 255;
    }
  }
  out.keep = keep;
  return out;
}

// As regras visuais históricas usam a máscara individual de cada lado.
// Para o RGBA, use a união: se um popup só foi reconhecido de um lado,
// compare-o com a cor original do outro, nunca com o preto da máscara.
function sharePopupArea(chrome, ours, state) {
  const asPixels = img => new Uint32Array(img.data.buffer, img.data.byteOffset, img.width * img.height);
  const a = asPixels(chrome), b = asPixels(ours);
  const rawA = asPixels(state.chrome), rawB = asPixels(state.ours);
  for (let i = 0; i < a.length; i++) {
    if (chrome.keep[i] === ours.keep[i]) continue;
    a[i] = rawA[i];
    b[i] = rawB[i];
  }
}

// As capturas do repouso de cada trecho, lidas uma vez por thread.
const cache = new Map();
function read(path) {
  if (!cache.has(path)) {
    if (cache.size >= 4) cache.delete(cache.keys().next().value);
    cache.set(path, readPng(path));
  }
  return cache.get(path);
}

/// Os dois recortes de um estado, do mesmo tamanho, com a margem comum.
function cuts(job, side) {
  const { rect, probe, docsMargins, docsWidth } = job;
  const oursFull = side.image ?? (side.cache ? read(side.oursPath) : readPng(side.oursPath));
  if ((oursFull.fullWidth ?? oursFull.width) !== docsWidth * 2) {
    throw new Error(`a captura da documentação tem ${oursFull.width} px de largura: a comparação supõe a janela de ${docsWidth} px a 200%`);
  }
  const m = {};
  for (const k of ['left', 'top', 'right', 'bottom']) m[k] = Math.min(side.shotM[k], docsMargins[k]);
  // O mesmo tamanho nos dois lados (a diferença de tamanho do trecho é
  // relatada à parte, com o aceite de meio pixel).
  const inner = { width: Math.min(rect.width, probe.width), height: Math.min(rect.height, probe.height) };
  const chromeFull = side.cache || side.image ? read(side.chromePath) : readPng(side.chromePath);
  const chrome = crop(chromeFull, (side.shotM.left - m.left) * 2, (side.shotM.top - m.top) * 2,
    (inner.width + m.left + m.right) * 2, (inner.height + m.top + m.bottom) * 2);
  const ours = cropAround(oursFull, { ...probe, ...inner }, m);
  return { chrome, ours, m, inner };
}

const same = (a, b) => a.kind === b.kind && a.dx === b.dx && a.dy === b.dy && a.box && b.box
  && Math.abs(a.box.x0 - b.box.x0) <= 2 && Math.abs(a.box.y0 - b.box.y0) <= 2
  && Math.abs(a.box.x1 - b.box.x1) <= 2 && Math.abs(a.box.y1 - b.box.y1) <= 2;

/// Compara um estado. `job.rest` (as capturas do repouso) e
/// `job.restFindings` faltam no próprio repouso. Grava a folha e devolve os
/// achados e as linhas do relatório.
export function compareState(job) {
  const state = cuts(job, job);
  let chrome, ours;
  const keep = job.keep ?? [];
  if (!job.rest) {
    chrome = maskOutside(state.chrome, null, state.m, state.inner, keep);
    ours = maskOutside(state.ours, null, state.m, state.inner, keep);
  } else {
    const rest = cuts(job, { ...job.rest, cache: true });
    const sameMargins = ['left', 'top', 'right', 'bottom'].every((k) => rest.m[k] === state.m[k]);
    chrome = maskOutside(state.chrome, sameMargins ? rest.chrome : null, state.m, state.inner, keep);
    ours = maskOutside(state.ours, sameMargins ? rest.ours : null, state.m, state.inner, keep);
  }
  let findings = compare(chrome, ours);
  if (job.image && job.rest) sharePopupArea(chrome, ours, state);
  const pixels = inspectPixels(chrome, ours, state.chrome, state.ours);
  pixels.sizeMismatch = ['width', 'height'].some(k => Math.round(job.rect[k] * 2) !== Math.round(job.probe[k] * 2));
  // Verificar antes de descontar o repouso. Uma mancha já explicada no
  // repouso não deve ressurgir como um achado novo em cada hover.
  if (job.image && pixels.block) {
    findings.push({ kind: 'diferente', ...pixels.block });
  }
  if (job.restFindings) findings = findings.filter((f) => !job.restFindings.some((r) => same(f, r)));
  // Pista restrita (`--stored`): só o que os números não pegam. `only`: os
  // tipos de achado; `blind`: as zonas (px lógicos relativos ao trecho) onde
  // uma superfície lisa diferente conta — halos de sombra e desfoque, e o que
  // fica fora das caixas opacas medidas pelos números.
  if (job.only) findings = findings.filter((f) => job.only.includes(f.kind));
  if (job.blind) {
    const ox = state.m.left * 2, oy = state.m.top * 2;
    const hit = (b, r) => b.x0 < (r.x + r.w) * 2 + ox && b.x1 > r.x * 2 + ox && b.y0 < (r.y + r.h) * 2 + oy && b.y1 > r.y * 2 + oy;
    const flat = (k) => k === 'superfície' || k === 'detalhe fraco';
    findings = findings.filter((f) => !flat(f.kind) || !f.box
      || job.blind.halos.some((r) => hit(f.box, r))
      || !job.blind.interiors.some((r) => r.x * 2 + ox <= f.box.x0 && r.y * 2 + oy <= f.box.y0
        && (r.x + r.w) * 2 + ox >= f.box.x1 && (r.y + r.h) * 2 + oy >= f.box.y1));
  }
  if (job.sheetPath && (job.exact ? pixels.changed || pixels.sizeMismatch : findings.length)) {
    writePng(job.sheetPath, job.image ? differenceSheet(chrome, ours) : sheet(chrome, ours, findings));
    pixels.diagnostic = true;
  }
  return { findings, pixels, lines: summarize(findings) };
}

/// Pixels do trecho `probe` que mudaram entre o repouso e a captura feita
/// logo depois de um `reset` da documentação (tem de dar zero).
export function resetDrift({ restPath, checkPath, probe, restImage, checkImage }) {
  const none = { left: 0, top: 0, right: 0, bottom: 0 };
  const rest = cropAround(restImage ?? read(restPath), probe, none);
  const img = cropAround(checkImage ?? readPng(checkPath), probe, none);
  let off = 0;
  for (let i = 0; i < img.data.length; i += 4) {
    if (Math.max(Math.abs(img.data[i] - rest.data[i]), Math.abs(img.data[i + 1] - rest.data[i + 1]),
      Math.abs(img.data[i + 2] - rest.data[i + 2])) > 8) off++;
  }
  return off;
}
