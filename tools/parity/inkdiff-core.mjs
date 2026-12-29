// Núcleo da comparação de pixels (gates 1 e 4 de 28/11/2026).
//
// O padrão de erro que ela pega: **a caixa bate, mas o que está desenhado
// dentro dela está em outro lugar ou é outra coisa**. Não sabe o que é texto,
// emoji, ícone ou borda: acha cada mancha desenhada (componente conexo de
// bordas de cor) na captura do original e procura onde a mesma mancha está na
// nossa captura, deslocando-a até ±32 px físicos. Resultado por mancha:
//   - `deslocada`: casa melhor fora do lugar (dx, dy em px lógicos);
//   - `diferente`: não casa em lugar nenhum (forma ou cor diferentes);
//   - `a mais`: mancha nossa sem par no original (passada inversa);
//   - `superfície`: onde não há tinta nos dois lados, a cor lisa é outra
//     (um skeleton que some contra o fundo, uma sombra ou um fundo errado).
//     A tinta só vê bordas com contraste; uma superfície de contraste baixo
//     ficaria de fora;
//   - `detalhe fraco`: pixels vizinhos, fora da tinta, que diferem em pelo
//     menos FAINT níveis de tudo a até 1 px físico no outro lado, num grupo pequeno demais para a média de um bloco
//     (uma linha de 1 px, um canto com outro raio). Foi o que deixou passar
//     a costura clara entre as camadas do brilho do Skeleton e os cantos
//     trocados do bloco no meio da animação (29/11/2026).
// As duas capturas são do mesmo recorte lógico, a 2x.

// Salto de cor que conta como borda (0–255). Baixo o bastante para a borda de
// 8% de preto do tema claro sobre branco (~20) virar mancha.
const EDGE = 16;
const RADIUS = 32;         // busca, em px físicos
const MIN_PIXELS = 6;      // manchas menores são ruído de suavização
const DIFFERENT = 14;      // erro médio por canal acima disso: não casa
const BLOCK = 8;           // bloco da comparação de superfícies, em px físicos
const SURFACE = 4;         // diferença média por canal (0–255) que conta
const SURFACE_BLOCKS = 4;  // área mínima: 4 blocos (8×8 px lógicos)
const INK_MARGIN = 3;      // px físicos em volta da tinta fora da comparação lisa
const FAINT = 4;           // diferença por pixel (0–255) acima do pontilhado dos degradês
const FAINT_PIXELS = 24;   // menor grupo de pixels que conta (12 px lógicos de linha fina)

function edges(img) {
  const { width: w, height: h, data } = img;
  const map = new Uint8Array(w * h);
  for (let y = 0; y < h; y++) {
    for (let x = 0; x < w; x++) {
      const i = (y * w + x) * 4;
      // Vizinhos da mesma cor não são borda (a maior parte da imagem).
      if ((x + 1 === w || (data[i] === data[i + 4] && data[i + 1] === data[i + 5] && data[i + 2] === data[i + 6]))
        && (y + 1 === h || (data[i] === data[i + w * 4] && data[i + 1] === data[i + w * 4 + 1] && data[i + 2] === data[i + w * 4 + 2]))) continue;
      let e = 0;
      if (x + 1 < w) for (let c = 0; c < 3; c++) e = Math.max(e, Math.abs(data[i + c] - data[i + 4 + c]));
      if (y + 1 < h) for (let c = 0; c < 3; c++) e = Math.max(e, Math.abs(data[i + c] - data[i + w * 4 + c]));
      if (e >= EDGE) map[y * w + x] = 1;
    }
  }
  return map;
}

/// Blocos lisos (sem tinta nos dois lados, com margem) cuja cor média difere;
/// devolve uma região por grupo de blocos vizinhos.
/// Pixels com tinta (bordas de cor) num dos lados, com margem.
function inkMask(chrome, ours) {
  const w = Math.min(chrome.width, ours.width), h = Math.min(chrome.height, ours.height);
  const ink = new Uint8Array(w * h);
  for (const img of [chrome, ours]) {
    const map = edges(img);
    for (let y = 0; y < h; y++) for (let x = 0; x < w; x++) {
      if (!map[y * img.width + x]) continue;
      for (let dy = -INK_MARGIN; dy <= INK_MARGIN; dy++) for (let dx = -INK_MARGIN; dx <= INK_MARGIN; dx++) {
        const nx = x + dx, ny = y + dy;
        if (nx >= 0 && ny >= 0 && nx < w && ny < h) ink[ny * w + nx] = 1;
      }
    }
  }
  return ink;
}

function surfaces(chrome, ours, ink) {
  const w = Math.min(chrome.width, ours.width), h = Math.min(chrome.height, ours.height);
  const bw = Math.floor(w / BLOCK), bh = Math.floor(h / BLOCK);
  const diff = new Float32Array(bw * bh);
  for (let by = 0; by < bh; by++) for (let bx = 0; bx < bw; bx++) {
    const sum = [0, 0, 0, 0, 0, 0];
    let flat = true;
    for (let y = by * BLOCK; y < (by + 1) * BLOCK && flat; y++) for (let x = bx * BLOCK; x < (bx + 1) * BLOCK; x++) {
      if (ink[y * w + x]) { flat = false; break; }
      const i = (y * chrome.width + x) * 4, j = (y * ours.width + x) * 4;
      for (let c = 0; c < 3; c++) { sum[c] += chrome.data[i + c]; sum[3 + c] += ours.data[j + c]; }
    }
    if (!flat) continue;
    const n = BLOCK * BLOCK;
    diff[by * bw + bx] = Math.max(...[0, 1, 2].map((c) => Math.abs(sum[c] - sum[3 + c]) / n));
  }
  const seen = new Uint8Array(bw * bh);
  const out = [];
  for (let start = 0; start < bw * bh; start++) {
    if (seen[start] || diff[start] < SURFACE) continue;
    const stack = [start];
    seen[start] = 1;
    let x0 = bw, y0 = bh, x1 = -1, y1 = -1, count = 0, total = 0;
    while (stack.length) {
      const p = stack.pop();
      const x = p % bw, y = (p - x) / bw;
      x0 = Math.min(x0, x); y0 = Math.min(y0, y); x1 = Math.max(x1, x); y1 = Math.max(y1, y);
      count++; total += diff[p];
      for (const [nx, ny] of [[x + 1, y], [x - 1, y], [x, y + 1], [x, y - 1]]) {
        const q = ny * bw + nx;
        if (nx >= 0 && ny >= 0 && nx < bw && ny < bh && !seen[q] && diff[q] >= SURFACE) { seen[q] = 1; stack.push(q); }
      }
    }
    if (count < SURFACE_BLOCKS) continue;
    out.push({
      kind: 'superfície',
      box: { x0: x0 * BLOCK, y0: y0 * BLOCK, x1: (x1 + 1) * BLOCK - 1, y1: (y1 + 1) * BLOCK - 1 },
      error: +(total / count).toFixed(1),
    });
  }
  return out;
}

/// Grupos de pixels lisos (fora da tinta dos dois lados) que diferem em pelo
/// menos FAINT níveis; os que já caem numa superfície diferente ficam com ela.
function faint(chrome, ours, ink, known) {
  const w = Math.min(chrome.width, ours.width), h = Math.min(chrome.height, ours.height);
  // O mesmo aceite da tinta, meio pixel lógico: a diferença de um pixel é a
  // menor contra os vizinhos (±1 px físico) do outro lado, nos dois sentidos.
  // Uma borda fraca 1 px físico ao lado não conta; uma linha ou um canto que
  // só existe de um lado continua contando.
  const nearest = (a, b, x, y) => {
    const i = (y * a.width + x) * 4;
    let best = 255;
    for (let dy = -1; dy <= 1; dy++) for (let dx = -1; dx <= 1; dx++) {
      const nx = x + dx, ny = y + dy;
      if (nx < 0 || ny < 0 || nx >= w || ny >= h) continue;
      const j = (ny * b.width + nx) * 4;
      let d = 0;
      for (let c = 0; c < 3; c++) d = Math.max(d, Math.abs(a.data[i + c] - b.data[j + c]));
      best = Math.min(best, d);
    }
    return best;
  };
  const off = new Uint8Array(w * h);
  for (let y = 0; y < h; y++) for (let x = 0; x < w; x++) {
    if (ink[y * w + x]) continue;
    // Pixel igual no lugar: a distância é zero nos dois sentidos.
    const pi = (y * chrome.width + x) * 4, pj = (y * ours.width + x) * 4;
    if (chrome.data[pi] === ours.data[pj] && chrome.data[pi + 1] === ours.data[pj + 1]
      && chrome.data[pi + 2] === ours.data[pj + 2]) continue;
    const d = Math.max(nearest(chrome, ours, x, y), nearest(ours, chrome, x, y));
    if (d >= FAINT) off[y * w + x] = d;
  }
  const inside = (x, y) => known.some((f) => x >= f.box.x0 && x <= f.box.x1 && y >= f.box.y0 && y <= f.box.y1);
  const out = [];
  const stack = [];
  for (let start = 0; start < w * h; start++) {
    if (!off[start]) continue;
    let x0 = w, y0 = h, x1 = -1, y1 = -1, count = 0, top = 0;
    stack.push(start);
    const first = off[start];
    off[start] = 0;
    top = first;
    while (stack.length) {
      const p = stack.pop();
      const x = p % w, y = (p - x) / w;
      x0 = Math.min(x0, x); y0 = Math.min(y0, y); x1 = Math.max(x1, x); y1 = Math.max(y1, y);
      count++;
      for (let dy = -1; dy <= 1; dy++) for (let dx = -1; dx <= 1; dx++) {
        const nx = x + dx, ny = y + dy;
        if (nx < 0 || ny < 0 || nx >= w || ny >= h) continue;
        const q = ny * w + nx;
        if (off[q]) { top = Math.max(top, off[q]); off[q] = 0; stack.push(q); }
      }
    }
    if (count < FAINT_PIXELS || inside((x0 + x1) / 2, (y0 + y1) / 2)) continue;
    out.push({ kind: 'detalhe fraco', box: { x0, y0, x1, y1 }, error: top, count });
  }
  return out;
}

function blobs(img) {
  const { width: w, height: h } = img;
  const map = edges(img);
  // Dilata 1 px: partes da mesma letra (o pingo do i, acentos) ficam juntas.
  const grown = new Uint8Array(w * h);
  for (let y = 0; y < h; y++) {
    for (let x = 0; x < w; x++) {
      if (!map[y * w + x]) continue;
      for (let dy = -1; dy <= 1; dy++) for (let dx = -1; dx <= 1; dx++) {
        const nx = x + dx, ny = y + dy;
        if (nx >= 0 && ny >= 0 && nx < w && ny < h) grown[ny * w + nx] = 1;
      }
    }
  }
  const label = new Int32Array(w * h).fill(-1);
  const out = [];
  const stack = [];
  for (let start = 0; start < w * h; start++) {
    if (!grown[start] || label[start] >= 0) continue;
    const id = out.length;
    let x0 = w, y0 = h, x1 = -1, y1 = -1, count = 0;
    label[start] = id;
    stack.push(start);
    while (stack.length) {
      const p = stack.pop();
      const x = p % w, y = (p - x) / w;
      if (map[p]) count++;
      if (x < x0) x0 = x; if (x > x1) x1 = x; if (y < y0) y0 = y; if (y > y1) y1 = y;
      for (let dy = -1; dy <= 1; dy++) for (let dx = -1; dx <= 1; dx++) {
        const nx = x + dx, ny = y + dy;
        if (nx < 0 || ny < 0 || nx >= w || ny >= h) continue;
        const q = ny * w + nx;
        if (grown[q] && label[q] < 0) { label[q] = id; stack.push(q); }
      }
    }
    if (count >= MIN_PIXELS) out.push({ x0, y0, x1, y1, count });
  }
  return out;
}

/// Erro médio por canal entre o recorte `box` de `a` e o mesmo recorte de `b`
/// deslocado por (dx, dy). `step` pula pixels na busca grossa.
function cost(a, b, box, dx, dy, step = 1) {
  let sum = 0, n = 0;
  for (let y = box.y0; y <= box.y1; y += step) {
    const by = y + dy;
    for (let x = box.x0; x <= box.x1; x += step) {
      const bx = x + dx;
      const i = (y * a.width + x) * 4;
      if (bx < 0 || by < 0 || bx >= b.width || by >= b.height) { sum += 255 * 3; n++; continue; }
      const j = (by * b.width + bx) * 4;
      sum += Math.abs(a.data[i] - b.data[j]) + Math.abs(a.data[i + 1] - b.data[j + 1]) + Math.abs(a.data[i + 2] - b.data[j + 2]);
      n++;
    }
  }
  return sum / (n * 3);
}

/// O custo de `cost`, ou `Infinity` assim que a soma parcial mais a multa do
/// deslocamento (`pen`) já não pode vencer `limit`: o mesmo vencedor, sem
/// somar o resto dos que perderam.
function bounded(a, b, box, dx, dy, step, pen, limit) {
  if (pen >= limit) return Infinity;
  const nx = Math.floor((box.x1 - box.x0) / step) + 1, ny = Math.floor((box.y1 - box.y0) / step) + 1;
  const div = nx * ny * 3, A = a.data, B = b.data;
  let sum = 0;
  for (let y = box.y0; y <= box.y1; y += step) {
    const by = y + dy, row = by >= 0 && by < b.height;
    for (let x = box.x0; x <= box.x1; x += step) {
      const bx = x + dx;
      if (!row || bx < 0 || bx >= b.width) { sum += 765; continue; }
      const i = (y * a.width + x) * 4, j = (by * b.width + bx) * 4;
      sum += Math.abs(A[i] - B[j]) + Math.abs(A[i + 1] - B[j + 1]) + Math.abs(A[i + 2] - B[j + 2]);
    }
    if (sum / div + pen >= limit) return Infinity;
  }
  return sum / div;
}

function match(a, b, blob) {
  const pad = 2;
  const box = {
    x0: Math.max(0, blob.x0 - pad), y0: Math.max(0, blob.y0 - pad),
    x1: Math.min(a.width - 1, blob.x1 + pad), y1: Math.min(a.height - 1, blob.y1 + pad),
  };
  const area = (box.x1 - box.x0 + 1) * (box.y1 - box.y0 + 1);
  const step = area > 4000 ? 2 : 1;
  // Penalidade pequena por distância: entre dois casamentos iguais, o mais perto.
  const score = (c, dx, dy) => c + 0.02 * Math.hypot(dx, dy);
  let best = { dx: 0, dy: 0, c: cost(a, b, box, 0, 0, step) };
  best.s = score(best.c, 0, 0);
  // Mancha idêntica no lugar: nenhum deslocamento custa menos que zero.
  if (best.c === 0 && (step === 1 || cost(a, b, box, 0, 0) === 0)) return { box, dx: 0, dy: 0, cost: 0, zero: 0 };
  for (let dy = -RADIUS; dy <= RADIUS; dy += 4) {
    for (let dx = -RADIUS; dx <= RADIUS; dx += 4) {
      const c = bounded(a, b, box, dx, dy, step * 2, 0.02 * Math.hypot(dx, dy), best.s);
      const s = score(c, dx, dy);
      if (s < best.s) best = { dx, dy, c, s };
    }
  }
  const cx = best.dx, cy = best.dy;
  for (let dy = cy - 4; dy <= cy + 4; dy++) {
    for (let dx = cx - 4; dx <= cx + 4; dx++) {
      const c = bounded(a, b, box, dx, dy, 1, 0.02 * Math.hypot(dx, dy), best.s);
      const s = score(c, dx, dy);
      if (s < best.s || (dx === cx && dy === cy)) {
        if (s < best.s || best.c === undefined) best = { dx, dy, c, s };
      }
    }
  }
  // Refaz o custo final em resolução cheia.
  best.c = cost(a, b, box, best.dx, best.dy);
  const zero = cost(a, b, box, 0, 0);
  return { box, dx: best.dx, dy: best.dy, cost: best.c, zero };
}

/// Compara `chrome` (original) e `ours`. Devolve as manchas com problema.
///
/// Cada mancha deslocada traz também o deslocamento **em relação às
/// vizinhas** (`local`, mediana das manchas a até 40 px lógicos): um bloco
/// inteiro que desceu aparece como um grupo com o mesmo deslocamento, e o
/// que está fora do lugar dentro do bloco (o emoji 1 px abaixo do número ao
/// lado) aparece no `local`.
export function compare(chrome, ours) {
  const findings = [];
  if (chrome.width !== ours.width || chrome.height !== ours.height) {
    findings.push({
      kind: 'tamanho',
      detail: `recorte ${chrome.width / 2}×${chrome.height / 2} no original, ${ours.width / 2}×${ours.height / 2} aqui`,
    });
  }
  const matched = [];
  for (const blob of blobs(chrome)) {
    const m = match(chrome, ours, blob);
    if (m.cost > DIFFERENT && m.zero > DIFFERENT) {
      findings.push({ kind: 'diferente', box: m.box, error: +m.zero.toFixed(1) });
      continue;
    }
    // Sem ganho claro fora do lugar: fica onde está.
    const moved = (m.dx !== 0 || m.dy !== 0) && m.zero - m.cost > Math.max(2, m.cost * 0.3);
    matched.push({ ...m, dx: moved ? m.dx : 0, dy: moved ? m.dy : 0 });
  }
  const center = (b) => [(b.x0 + b.x1) / 2, (b.y0 + b.y1) / 2];
  const median = (values) => {
    const sorted = [...values].sort((a, b) => a - b);
    return sorted.length ? sorted[sorted.length >> 1] : 0;
  };
  for (const m of matched) {
    const [cx, cy] = center(m.box);
    const near = matched.filter((n) => n !== m && Math.hypot(center(n.box)[0] - cx, center(n.box)[1] - cy) < 80);
    const lx = m.dx - median(near.map((n) => n.dx));
    const ly = m.dy - median(near.map((n) => n.dy));
    const absolute = Math.max(Math.abs(m.dx), Math.abs(m.dy)) > 1;
    const local = near.length > 0 && Math.max(Math.abs(lx), Math.abs(ly)) >= 1;
    if (absolute || local) {
      findings.push({
        kind: 'deslocada', box: m.box, dx: m.dx / 2, dy: m.dy / 2,
        local: near.length ? { dx: lx / 2, dy: ly / 2 } : null, error: +m.cost.toFixed(1),
      });
    }
  }
  // Onde cada mancha do original foi parar no nosso: uma mancha nossa fora de
  // todos esses lugares é tinta a mais, mesmo que pareça com alguma do original
  // (uma cópia duplicada de uma letra casaria com a original pelo custo).
  const overlap = (a, b) => !(a.x1 < b.x0 || b.x1 < a.x0 || a.y1 < b.y0 || b.y1 < a.y0);
  const targets = matched.map((m) => ({
    x0: m.box.x0 + m.dx, x1: m.box.x1 + m.dx, y0: m.box.y0 + m.dy, y1: m.box.y1 + m.dy,
  }));
  for (const blob of blobs(ours)) {
    const box = { x0: blob.x0, y0: blob.y0, x1: blob.x1, y1: blob.y1 };
    if (findings.some((f) => f.box && f.kind === 'diferente' && overlap(f.box, box))) continue;
    if (targets.some((t) => overlap(t, box))) continue;
    const m = match(ours, chrome, blob);
    findings.push({ kind: 'a mais', box: m.box, error: +m.zero.toFixed(1) });
  }
  const ink = inkMask(chrome, ours);
  const flat = surfaces(chrome, ours, ink);
  findings.push(...flat, ...faint(chrome, ours, ink, flat));
  return findings;
}

/// Resumo legível: blocos inteiros deslocados (o mesmo deslocamento em várias
/// manchas) primeiro, depois cada mancha fora do lugar em relação às vizinhas,
/// as diferentes e as a mais. Coordenadas em px lógicos do recorte.
export function summarize(findings) {
  const lines = [];
  const fmt = (b) => `x ${b.x0 / 2}–${b.x1 / 2}, y ${b.y0 / 2}–${b.y1 / 2}`;
  const size = findings.find((f) => f.kind === 'tamanho');
  if (size) lines.push(`- tamanho: ${size.detail}`);
  const groups = new Map();
  for (const f of findings.filter((f) => f.kind === 'deslocada')) {
    const key = `${f.dx},${f.dy}`;
    if (!groups.has(key)) groups.set(key, []);
    groups.get(key).push(f);
  }
  for (const [key, items] of [...groups].sort((a, b) => b[1].length - a[1].length)) {
    // Aceite: até 0,5 px lógico (um pixel físico) não é achado.
    if (items.length < 3 || Math.max(Math.abs(items[0].dx), Math.abs(items[0].dy)) <= 0.5) continue;
    const top = items.reduce((a, b) => (b.box.y0 < a.box.y0 ? b : a));
    lines.push(`- bloco deslocado (${key.replace(',', ', ')}) em ${items.length} manchas; a primeira em ${fmt(top.box)}`);
  }
  const printed = new Set();
  for (const f of findings.filter((f) => f.kind === 'deslocada' && f.local
    && Math.max(Math.abs(f.local.dx), Math.abs(f.local.dy)) > 0.5)) {
    printed.add(f);
    lines.push(`- fora do lugar em relação às vizinhas (${f.local.dx}, ${f.local.dy}) em ${fmt(f.box)}`);
  }
  // Manchas deslocadas sozinhas ou em dupla (fora de um bloco de três ou mais):
  // um ícone que andou 2 px junto com o vizinho não pode sumir do relatório.
  for (const [key, items] of groups) {
    if (items.length >= 3) continue;
    for (const f of items) {
      if (printed.has(f) || Math.max(Math.abs(f.dx), Math.abs(f.dy)) <= 0.5) continue;
      lines.push(`- deslocada (${key.replace(',', ', ')}) em ${fmt(f.box)}`);
    }
  }
  for (const f of findings.filter((f) => f.kind === 'diferente')) {
    lines.push(`- diferente (erro ${f.error}) em ${fmt(f.box)}`);
  }
  for (const f of findings.filter((f) => f.kind === 'a mais')) {
    lines.push(`- a mais no nosso (erro ${f.error}) em ${fmt(f.box)}`);
  }
  for (const f of findings.filter((f) => f.kind === 'superfície')) {
    lines.push(`- superfície diferente (${f.error} níveis por canal) em ${fmt(f.box)}`);
  }
  for (const f of findings.filter((f) => f.kind === 'detalhe fraco')) {
    lines.push(`- detalhe fraco diferente (${f.count} px, até ${f.error} níveis) em ${fmt(f.box)}`);
  }
  return lines;
}

/// Imagem lado a lado: original | nosso | nosso com as manchas marcadas.
export function sheet(chrome, ours, findings) {
  const w = Math.max(chrome.width, ours.width), h = Math.max(chrome.height, ours.height);
  const gap = 8;
  const out = { width: w * 3 + gap * 2, height: h, data: new Uint8Array((w * 3 + gap * 2) * h * 4) };
  const blit = (img, ox) => {
    for (let y = 0; y < img.height; y++) {
      for (let x = 0; x < img.width; x++) {
        const s = (y * img.width + x) * 4, d = (y * out.width + ox + x) * 4;
        out.data[d] = img.data[s]; out.data[d + 1] = img.data[s + 1]; out.data[d + 2] = img.data[s + 2]; out.data[d + 3] = 255;
      }
    }
  };
  blit(chrome, 0);
  blit(ours, w + gap);
  blit(ours, (w + gap) * 2);
  const colors = { deslocada: [255, 64, 64], diferente: [255, 200, 0], 'a mais': [64, 160, 255], 'superfície': [64, 255, 160], 'detalhe fraco': [255, 128, 255] };
  for (const f of findings) {
    if (!f.box) continue;
    const [r, g, b] = colors[f.kind];
    const ox = (w + gap) * 2;
    for (let x = f.box.x0; x <= f.box.x1; x++) for (const y of [f.box.y0, f.box.y1]) put(x, y);
    for (let y = f.box.y0; y <= f.box.y1; y++) for (const x of [f.box.x0, f.box.x1]) put(x, y);
    function put(x, y) {
      if (x < 0 || y < 0 || x >= w || y >= h) return;
      const d = (y * out.width + ox + x) * 4;
      out.data[d] = r; out.data[d + 1] = g; out.data[d + 2] = b; out.data[d + 3] = 255;
    }
  }
  for (let y = 0; y < h; y++) for (const gx of [w, (w + gap) * 2 - gap]) {
    for (let x = gx; x < gx + gap; x++) { const d = (y * out.width + x) * 4; out.data[d] = 255; out.data[d + 1] = 0; out.data[d + 2] = 255; out.data[d + 3] = 255; }
  }
  return out;
}
