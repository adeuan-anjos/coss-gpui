// Comparação sem limiar na região registrada. O recorte pode incluir
// margem de sombra e popup. A geometria é verificada separadamente.
export function inspectPixels(a, b, rawA = a, rawB = b) {
  const { width, height } = a;
  if (!Number.isSafeInteger(width) || !Number.isSafeInteger(height) || width <= 0 || height <= 0 ||
      b.width !== width || b.height !== height || a.data.length !== width * height * 4 || b.data.length !== a.data.length) {
    throw Error('Recortes RGBA ausentes, incompletos ou com dimensões incompatíveis');
  }
  let changed = 0, maxDelta = 0, first = null, solid = null;
  const left = a.data, right = b.data;
  // Um bloco contrastante pode acabar fundido com uma letra
  // vizinha pela busca de manchas. Verifique-o também na posição absoluta.
  const runs = new Uint32Array(width);
  for (let y = 0, i = 0; y < height; y++) {
    let span = 0;
    for (let x = 0; x < width; x++, i += 4) {
      const rgb = Math.max(Math.abs(left[i] - right[i]), Math.abs(left[i + 1] - right[i + 1]),
        Math.abs(left[i + 2] - right[i + 2]));
      const delta = Math.max(rgb, Math.abs(left[i + 3] - right[i + 3]));
      if (delta) {
        if (!first) first = { x, y, web: [...left.subarray(i, i + 4)], gpui: [...right.subarray(i, i + 4)] };
        changed++;
        maxDelta = Math.max(maxDelta, delta);
      }
      if (!solid) {
        runs[x] = rgb >= 128 ? runs[x] + 1 : 0;
        span = runs[x] >= 8 ? span + 1 : 0;
        if (span >= 8) solid = { x0: x - 7, y0: y - 7, x1: x, y1: y };
      }
    }
  }
  const block = solid && (insertedBlock(a, b, rawA, rawB) ?? insertedBlock(b, a, rawB, rawA));
  return { width, height, changed, maxDelta, first, solid, block };
}

// Detecta uma primitiva retangular sobre fundo liso mesmo quando a busca de
// tinta a funde com outra mancha. A moldura de um pixel precisa voltar ao
// fundo nos quatro lados. Uma foto ou o limite da máscara também pode ter
// alto contraste, mas isso por si só não identifica uma primitiva inserida.
function insertedBlock(reference, candidate, rawReference, rawCandidate) {
  const { width: w, height: h } = reference;
  const colors = img => new Uint32Array(img.data.buffer, img.data.byteOffset, w * h);
  const a = colors(reference), b = colors(candidate);
  const originalA = colors(rawReference), originalB = colors(rawCandidate);
  for (let y = 1; y + 8 < h; y++) {
    for (let x = 1; x + 8 < w; x++) {
      const i = y * w + x;
      if (a[i] === b[i] || b[i - 1] === b[i] || b[i - w] === b[i]) continue;
      const off = i * 4;
      const error = Math.max(...[0, 1, 2].map(c => Math.abs(reference.data[off + c] - candidate.data[off + c])));
      if (error < 128) continue;
      let right = x + 1, bottom = y + 1;
      while (right < w && b[y * w + right] === b[i]) right++;
      if (right - x < 8 || right === w) continue;
      while (bottom < h && b[bottom * w + x] === b[i]) bottom++;
      if (bottom - y < 8 || bottom === h) continue;
      let isolated = true;
      for (let v = y - 1; v <= bottom && isolated; v++) {
        for (let u = x - 1; u <= right; u++) {
          const border = v === y - 1 || v === bottom || u === x - 1 || u === right;
          const j = v * w + u;
          // A máscara externa também forma retângulos. Exigir a mesma
          // figura e a mesma moldura nos pixels anteriores à máscara.
          if (a[j] !== a[i] || b[j] !== (border ? a[i] : b[i]) ||
              a[j] !== originalA[j] || b[j] !== originalB[j]) { isolated = false; break; }
        }
      }
      if (isolated) return { box: { x0: x, y0: y, x1: right - 1, y1: bottom - 1 }, error };
    }
  }
  return null;
}

// Da esquerda para a direita: Web, GPUI, diferença absoluta e diferença
// ampliada. O último painel acende até para um único nível de um canal.
export function differenceSheet(a, b) {
  const gap = 8, stride = a.width + gap, width = stride * 4 - gap, height = a.height;
  const data = new Uint8Array(width * height * 4);
  for (let y = 0; y < height; y++) {
    const src = y * a.width * 4, dst = y * width * 4;
    for (const [panel, img] of [a, b].entries()) {
      data.set(img.data.subarray(src, src + a.width * 4), dst + panel * stride * 4);
    }
    for (let x = 0; x < a.width; x++) {
      const i = src + x * 4, d = dst + (2 * stride + x) * 4, e = d + stride * 4;
      const alpha = Math.abs(a.data[i + 3] - b.data[i + 3]);
      for (let c = 0; c < 3; c++) {
        const delta = Math.max(alpha, Math.abs(a.data[i + c] - b.data[i + c]));
        data[d + c] = delta;
        data[e + c] = delta ? Math.min(255, 48 + delta * 8) : 0;
      }
      data[d + 3] = data[e + 3] = 255;
    }
  }
  return { width, height, data };
}
