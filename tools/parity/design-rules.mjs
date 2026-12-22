// A lei do design do coss para qualquer tela (decisão do usuário de
// 01/12/2026; plano em `..\zapzap\docs\plano-regras-design.md`): telas sem
// original (as do Zapzap, as extensões do coss-gpui) não passam pela
// comparação numérica, então valem regras que o coss inteiro cumpre:
//
// | regra | permitido | tolerância |
// |---|---|---|
// | `cor` | as cores (RGBA cruas) que aparecem nos números do site do coss no mesmo tema, com e sem a opacidade do elemento | `TOL.color` por canal, `TOL.alpha` |
// | `raio` | os raios que aparecem nos números do coss, ou "cheio" | `TOL.radius` |
// | `espaço` | escala do Tailwind (`SPACING`): o recuo menor de cada eixo de um quad dentro do contêiner, e o vão entre vizinhos (até `GAP_MAX`) | `TOL.space` |
// | `alinhamento` | vizinhos lado a lado (ou um sobre o outro) com topo, centro ou base iguais (esquerda, centro ou direita) | `TOL.align` (texto `TOL.alignText`) |
// | `simetria` | recuos opostos iguais quando os filhos formam uma linha (vertical) ou o contêiner os abraça (horizontal, os dois ≤ `HUG`) | `TOL.align` (texto `TOL.alignText`) |
// | `concêntrico` | filho no canto do pai (d < R nos dois eixos, recuos iguais): r = max(0, R − d) | `TOL.concentric` |
//
// A cena vem de `coss_gpui::painted` (a mesma da comparação numérica) e os
// itens de `ourItems`. Inferência conservadora (pesquisa do Sol, 01/12/2026):
// contêiner = o menor quad com fundo ou borda que contém o item; anéis,
// linhas de 1 px, sombras e glifos não são contêiner; texto só entra no
// alinhamento e na simetria (pela tinta, com folga maior), nunca no espaço.
import { existsSync, readFileSync, readdirSync } from 'node:fs';
import { join } from 'node:path';
import { NUMBERS_DIR, readNumbers } from './numbers-store.mjs';
import { ourFrames, ourItems } from './numbers-compare.mjs';

// A escala do Tailwind (0,25rem = 4 px; meios passos até 16 px) e as
// compensações de borda de 1 px que o coss usa (`px-[calc(--spacing(3)-1px)]`:
// 11; ícone com `-mx-0.5` num botão: 9, 7). Medido nas páginas do coss com
// esta mesma régua (01/12/2026): fora da escala só apareceram 3, 5, 7, 9, 11,
// 15 e 17 — nunca 13.
export const SPACING = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 14, 15, 16, 17, 20, 24];
export const TOL = { space: 0.5, radius: 0.5, align: 0.5, alignText: 1.5, concentric: 1, color: 1.5, alpha: 0.012 };
const GAP_MAX = 16;   // vão maior é espaço livre distribuído (justify-between, grade), não `gap-*`
const INSET_MAX = 24; // recuo maior é espaço livre (conteúdo menor que o contêiner), não padding
const HUG = 24;       // recuos laterais até isso: o contêiner abraça o conteúdo

const r2 = (n) => Math.round(n * 100) / 100;
const rectOf = (a) => (Array.isArray(a) ? { x: a[0], y: a[1], w: a[2], h: a[3] } : a);
const fmt = (r) => `${r2(r.x)},${r2(r.y)} ${r2(r.w)}×${r2(r.h)}`;
const contains = (a, b, eps = 0.01) => b.x >= a.x - eps && b.y >= a.y - eps && b.x + b.w <= a.x + a.w + eps && b.y + b.h <= a.y + a.h + eps;
const area = (r) => r.w * r.h;

/// As cores e os raios que o coss usa num tema: tudo o que aparece nos números
/// do site (`tools/parity/numbers/*-TEMA.json.gz`).
export function cossPalette(theme) {
  const colors = new Map();
  const radii = new Set();
  const add = (c, op = 1) => {
    if (!c || c[3] <= 0.004) return;
    for (const a of new Set([c[3], c[3] * op])) {
      const v = [c[0], c[1], c[2], a];
      colors.set(v.map((x, i) => (i < 3 ? Math.round(x) : Math.round(x * 1000) / 1000)).join(','), v);
    }
  };
  for (const file of readdirSync(NUMBERS_DIR).filter((f) => f.endsWith(`-${theme}.json.gz`))) {
    const data = readNumbers(file.slice(0, -`-${theme}.json.gz`.length), theme);
    for (const region of data?.regions ?? []) {
      for (const state of region.states) {
        const n = state.numbers;
        for (const b of n.boxes) {
          const op = b.opacity ?? 1;
          add(b.bg, op);
          b.border.forEach((w, i) => { if (w > 0) add(b.borderColor[i], op); });
          for (const s of b.shadows ?? []) add(s.color, op);
          if (b.outline) add(b.outline.color, op);
          // Só raios de verdade: metade da altura (pílula, círculo) não entra na
          // lista, senão 9,6 de um polegar de 19,2 valeria para um cartão (Astra).
          const rr = rectOf(b.rect);
          for (const r of b.radius ?? []) if (r > 0 && r < Math.min(rr.w, rr.h) / 2 - 0.5) radii.add(Math.round(r * 4) / 4);
        }
        for (const t of n.texts) add(t.color, t.opacity ?? 1);
        for (const i of n.icons) add(i.color, i.opacity ?? 1);
      }
    }
  }
  // Os tokens do tema do coss-gpui (`tools/parity/theme-tokens.json`, de
  // `tests/theme_tokens.rs`): cores que nenhuma página medida usa (a Sidebar).
  const tokensFile = join(NUMBERS_DIR, '..', 'theme-tokens.json');
  if (existsSync(tokensFile)) {
    const debug = JSON.parse(readFileSync(tokensFile, 'utf8'))[theme] ?? '';
    for (const m of debug.matchAll(/Hsla \{ h: ([-\d.e]+), s: ([-\d.e]+), l: ([-\d.e]+), a: ([-\d.e]+) \}/g)) {
      add(hslaToRgba(...m.slice(1, 5).map(Number)));
    }
  }
  return { colors: [...colors.values()], radii: [...radii].sort((a, b) => a - b) };
}

/// `Hsla` do GPUI (h, s, l, a de 0 a 1) em RGBA (0–255 e alfa 0–1).
function hslaToRgba(h, s, l, a) {
  const k = (n) => (n + h * 12) % 12;
  const f = (n) => l - s * Math.min(l, 1 - l) * Math.max(-1, Math.min(k(n) - 3, 9 - k(n), 1));
  return [f(0) * 255, f(8) * 255, f(4) * 255, a];
}

const near = (list, v, tol) => list.reduce((best, x) => (Math.abs(x - v) < Math.abs(best - v) ? x : best), list[0]);
const inScale = (v) => Math.abs(near(SPACING, v) - v) <= TOL.space;

// Os passos de opacidade do Tailwind que o coss usa (`opacity-64`, `/72`…).
const OPACITY = [0.04, 0.05, 0.06, 0.08, 0.1, 0.12, 0.16, 0.2, 0.24, 0.25, 0.3, 0.32, 0.4, 0.48, 0.5, 0.56, 0.6, 0.64, 0.7, 0.72, 0.75, 0.8, 0.9, 0.95];
// Por paleta (tema): a mesma cor pode valer num tema e não no outro.
const blendedBy = new WeakMap();
function colorAllowed(c, palette) {
  const same = (p, q) => Math.abs(p[3] - q[3]) <= TOL.alpha && [0, 1, 2].every((i) => Math.abs(p[i] - q[i]) <= TOL.color);
  if (palette.colors.some((p) => same(p, c))) return true;
  if (c[3] < 0.99) return false;
  // Opaca pré-composta: uma cor do tema com um passo de opacidade sobre outra
  // cor opaca do tema (o GPUI não tem opacidade de grupo: o coss-gpui pinta
  // `disabled:opacity-64` já composto sobre a superfície).
  const key = c.slice(0, 3).map((v) => v.toFixed(2)).join(',');
  if (!blendedBy.has(palette)) blendedBy.set(palette, new Map());
  const blended = blendedBy.get(palette);
  if (!blended.has(key)) {
    const opaque = palette.colors.filter((p) => p[3] >= 0.99);
    blended.set(key, opaque.some((top) => opaque.some((under) => OPACITY.some((o) =>
      [0, 1, 2].every((i) => Math.abs(top[i] * o + under[i] * (1 - o) - c[i]) <= TOL.color)))));
  }
  return blended.get(key);
}
const fmtColor = (c) => `rgba(${c.slice(0, 3).map((v) => Math.round(v)).join(',')},${r2(c[3])})`;

/// Um nome estável para o item no relatório.
const label = (i) => `${i.type}${i.slot ? ` ${i.slot}` : ''} em ${fmt(i.rect)}`;

/// Os achados da lei do coss numa cena (`painted::to_json`). `page`: a cor
/// do fundo da página (para a composição); `palette`: `cossPalette(tema)`.
export function designRules(scene, page, palette) {
  const items = ourItems(scene, page);
  const out = [];
  const push = (rule, item, what, value, allowed) => out.push({ rule, item: label(item), what, value, allowed });
  const quads = items.filter((i) => i.type === 'quad' && !i.line);
  // Contêineres de layout sem fundo (`painted::layout_box`, o `px-0.5` das
  // reações): o recuo se mede contra eles também, e o deles contra o pai
  // (decisão de 01/12/2026: o 18 das reações era px-4 + px-0.5 de dois
  // contêineres, e o próprio coss reprovava; só conta o que o componente
  // declara, então gap, cor e alinhamento continuam iguais).
  const frames = ourFrames(scene);
  // A caixa de layout não é pintada e não tem ordem própria: fica na da
  // superfície pintada mais de cima que a contém, dentro da camada modal
  // em que foi desenhada (`m`, de `probe::layer`: a caixa atrás de um
  // modal fica atrás dele mesmo cabendo no popup). As camadas se separam
  // pelos véus (quad translúcido da tela inteira), que não são superfície
  // de caixa; o anel (só borda) também não.
  const region = scene.region ?? [0, 0, 0, 0];
  const isVeil = (q) => region[2] > 0 && q.type === 'quad' && q.bga > 0.004 && q.bga < 0.99 && !q.bw?.some((w) => w > 0)
    && q.rect.w >= region[2] - 1 && q.rect.h >= region[3] - 1;
  const veils = items.filter((q) => isVeil(q) && q.order !== undefined).map((q) => q.order).sort((a, b) => a - b);
  for (const f of frames) {
    const low = f.layer > 0 ? veils[f.layer - 1] ?? -Infinity : -Infinity;
    const high = f.layer !== undefined ? veils[f.layer] ?? Infinity : Infinity;
    const under = items.filter((q) => q.type === 'quad' && !q.line && q.bga >= 0.3 && !isVeil(q)
      && q.order !== undefined && q.order > low && q.order < high && contains(q.rect, f.rect));
    f.order = under.length ? Math.max(...under.map((q) => q.order)) : (low > -Infinity ? low : undefined);
  }

  // Cor: toda cor crua pintada.
  for (const i of items) {
    const raws = [];
    if (i.type === 'quad') { if (i.raw?.[3] > 0.004) raws.push(['fundo', i.raw]); if (i.rawBorder) raws.push(['borda', i.rawBorder]); }
    else if (i.type === 'shadow' && i.raw) raws.push(['sombra', i.raw]);
    // Emoji (fonte colorida) e glifo sem fonte conhecida: a cor do sprite não é a do desenho.
    else if (i.type === 'text' && i.raw && !/Emoji|^\?/.test(i.slot)) raws.push(['texto', i.raw]);
    else if (i.type === 'icon' && i.raw) raws.push(['ícone', i.raw]);
    for (const [what, c] of raws) if (c[3] > 0.004 && !colorAllowed(c, palette)) push('cor', i, `cor ${what} fora do tema`, fmtColor(c), 'uma cor do tema do coss');
  }

  // Anel (`ring-*`, o contorno do avatar no grupo, o foco): quad sem fundo
  // cuja borda abraça outro item com o mesmo recuo nos quatro lados, igual à
  // largura da borda. É decoração por fora da caixa: sai da geometria.
  const ringAround = (c, q) => {
    const d = [q.rect.x - c.rect.x, q.rect.y - c.rect.y, c.rect.x + c.rect.w - q.rect.x - q.rect.w, c.rect.y + c.rect.h - q.rect.y - q.rect.h];
    return Math.max(...d) - Math.min(...d) <= 0.5 && Math.abs(Math.min(...d) - Math.max(...c.bw)) <= 0.5;
  };
  const ringOf = new Map();
  for (const c of quads) {
    if (c.bga > 0.004 || !c.bw.some((w) => w > 0)) continue;
    const inside = items.find((q) => q !== c && q.type !== 'shadow' && ringAround(c, q));
    if (inside) ringOf.set(c, inside);
  }
  const rings = new Set(ringOf.keys());

  // Superfícies que escondem o que está embaixo (o fundo de um modal, o popup).
  const covers = quads.filter((q) => q.order !== undefined && q.bga >= 0.3);
  // Contêiner: o menor quad com fundo ou borda que contém o item.
  const containerOf = (it) => {
    let best = null;
    for (const c of [...quads, ...frames]) {
      // Pela área visível do contêiner (uma caixa recortada não contém o que
      // fica fora do recorte).
      if (c === it || rings.has(c) || !contains(c.visible ?? c.rect, it.rect) || area(c.rect) <= area(it.rect) + 0.01) continue;
      // Desenhado por baixo do contêiner não está nele (o conteúdo atrás de
      // um modal, coberto pela linha do popup): no GPUI, o que se sobrepõe
      // e vem depois tem ordem maior.
      if (it.order !== undefined && c.order !== undefined && it.order < c.order) continue;
      // E o contrário: o item que está numa superfície pintada depois do
      // contêiner, e que não é parte dele (o véu e o popup de um modal, um
      // menu por cima da linha), não está no contêiner.
      if (it.order !== undefined && c.order !== undefined
        && covers.some((m) => m.order > c.order && m.order <= it.order && contains(m.rect, it.rect) && !contains(c.rect, m.rect))) continue;
      if (!best || area(c.rect) < area(best.rect)) best = c;
    }
    return best;
  };
  const boxed = items.filter((i) => ['quad', 'icon', 'image', 'text'].includes(i.type) && !(i.type === 'quad' && (i.line || rings.has(i))));
  const parent = new Map([...boxed, ...frames].map((i) => [i, containerOf(i)]));
  /// O raio concêntrico ao pai no canto `k` (R − recuo), se o quad está no
  /// canto dele (recuos iguais nos dois eixos, menores que R).
  const concentricAt = (q, k) => {
    const c = parent.get(q);
    if (!c) return null;
    const d = { l: q.rect.x - c.rect.x, t: q.rect.y - c.rect.y, r: c.rect.x + c.rect.w - q.rect.x - q.rect.w, b: c.rect.y + c.rect.h - q.rect.y - q.rect.h };
    const [dx, dy] = [[d.l, d.t], [d.r, d.t], [d.r, d.b], [d.l, d.b]][k];
    const R = Math.min(c.radius[k], c.rect.w / 2, c.rect.h / 2);
    if (R <= 0 || dx >= R || dy >= R || dx < 1 || dy < 1 || Math.abs(dx - dy) > 1) return null;
    return R - Math.max(dx, dy);
  };

  // Raio: cada canto de quad. Dois raios fora da lista do coss seguem o
  // desenho e valem (pedido do Zapzap, 01/12/2026): o do anel, que é o raio
  // de dentro mais a largura (`ring-3` de 3 px num raio 14 dá 17), e o
  // concêntrico ao pai (R − recuo: o selo de raio 12 a 4 px do canto de um
  // balão de raio 16). O concêntrico tem de bater com o arco paralelo
  // (`TOL.concentric`); o que não bate continua achado aqui e no `concêntrico`.
  for (const q of quads) {
    const full = Math.min(q.rect.w, q.rect.h) / 2;
    const inside = ringOf.get(q);
    q.radius.forEach((r, k) => {
      if (r <= 0 || r >= full - TOL.radius) return;
      if (q.radius.indexOf(r) !== k) return;
      const best = near(palette.radii, r);
      if (Math.abs(best - r) <= TOL.radius) return;
      if (inside?.radius) {
        const ir = Math.min(inside.radius[k] ?? 0, inside.rect.w / 2, inside.rect.h / 2);
        if (Math.abs(ir + Math.max(...q.bw) - r) <= TOL.radius) return;
      }
      // O raio é um só para os cantos iguais (`rounded-[…]`): vale se algum
      // canto com ele está no canto do pai e segue o arco.
      if (q.radius.some((rk, j) => rk === r && (() => { const cr = concentricAt(q, j); return cr !== null && Math.abs(cr - r) <= TOL.concentric; })())) return;
      push('raio', q, 'raio fora do tema', r2(r), `${best} (o mais perto do coss)`);
    });
  }
  // A caixa de dentro desconta a borda inteira, também a transparente
  // (`border border-transparent` ocupa o espaço no coss).
  const inner = (c) => { const bw = c.layoutBw ?? c.bw; return { x: c.rect.x + bw[3], y: c.rect.y + bw[0], w: c.rect.w - bw[1] - bw[3], h: c.rect.h - bw[0] - bw[2] }; };
  const insets = (c, r) => { const b = inner(c); return { l: r.x - b.x, t: r.y - b.y, r: b.x + b.w - r.x - r.w, b: b.y + b.h - r.y - r.h }; };

  // Espaço: o recuo menor de cada eixo de um quad (ou ícone, imagem) no contêiner.
  // Peças menores que 8 px (as barras da forma de onda, um ponto) são desenho,
  // não blocos com padding.
  for (const it of [...boxed, ...frames].filter((i) => i.type !== 'text' && Math.min(i.rect.w, i.rect.h) >= 8)) {
    const c = parent.get(it);
    if (!c) continue;
    const d = insets(c, it.rect);
    for (const [axis, a, b] of [['x', d.l, d.r], ['y', d.t, d.b]]) {
      // Centrado (recuos iguais): o recuo sai dos tamanhos (ícone de 16 num
      // botão de 30), não é um espaçamento escolhido.
      if (Math.abs(a - b) <= TOL.space) continue;
      const v = Math.min(a, b);
      if (v >= -0.01 && v <= INSET_MAX && !inScale(v)) push('espaço', it, `recuo ${axis === 'x' ? 'horizontal' : 'vertical'} em ${c.slot}`, r2(v), `${near(SPACING, v)} (escala)`);
    }
  }

  // Vizinhos: mesmo contêiner, sem nada entre eles, na mesma linha ou coluna.
  // O contêiner de layout (`frames`) leva para dentro dele só o que contém;
  // no grupo do pai, ele mesmo é o vizinho (a caixa dele, com o padding).
  // Sem isso, um contêiner sobre um só de dois quads a 13 px os punha em
  // grupos diferentes e o vão sumia. A caixa de layout só é vizinha do que
  // está na mesma camada: a linha da lista atrás de um modal não é vizinha
  // do painel dele. Entre duas peças pintadas, nada muda.
  const layerOf = (i) => i.layer ?? veils.filter((order) => order <= (i.order ?? -Infinity)).length;
  const sameLayer = (a, b) => (a.type !== 'frame' && b.type !== 'frame') || layerOf(a) === layerOf(b);
  const groups = new Map();
  for (const it of [...boxed, ...frames]) { const c = parent.get(it) ?? null; if (!groups.has(c)) groups.set(c, []); groups.get(c).push(it); }
  const overlapY = (a, b) => Math.min(a.rect.y + a.rect.h, b.rect.y + b.rect.h) - Math.max(a.rect.y, b.rect.y);
  const overlapX = (a, b) => Math.min(a.rect.x + a.rect.w, b.rect.x + b.rect.w) - Math.max(a.rect.x, b.rect.x);
  for (const [c, all] of groups) {
    // Texto fica de fora do espaço, do alinhamento e da simetria: a caixa da
    // tinta não é a da linha (maiúsculas, descendentes, recuo lateral do glifo).
    const kids = all.filter((k) => k.type !== 'text');
    for (const [axis, overlap, pos, size] of [['x', overlapY, 'x', 'w'], ['y', overlapX, 'y', 'h']]) {
      const cross = axis === 'x' ? ['y', 'h'] : ['x', 'w'];
      for (const a of kids) {
        // O vizinho seguinte no eixo, que divide a faixa do outro eixo. Vários
        // começando no mesmo lugar (uma coluna de linhas ao lado de um avatar,
        // sem contêiner pintado) viram um só, pela união.
        const after = kids.filter((b) => b !== a && sameLayer(a, b) && overlap(a, b) > 0 && b.rect[pos] >= a.rect[pos] + a.rect[size] - 0.01);
        if (!after.length) continue;
        const first = Math.min(...after.map((b) => b.rect[pos]));
        const column = after.filter((b) => b.rect[pos] - first <= 0.5);
        const next = column.length === 1 ? column[0] : (() => {
          const x0 = Math.min(...column.map((b) => b.rect.x)), y0 = Math.min(...column.map((b) => b.rect.y));
          const rect = { x: x0, y: y0, w: Math.max(...column.map((b) => b.rect.x + b.rect.w)) - x0, h: Math.max(...column.map((b) => b.rect.y + b.rect.h)) - y0 };
          return { type: 'grupo', slot: `${column.length} itens`, rect };
        })();
        const gap = next.rect[pos] - (a.rect[pos] + a.rect[size]);
        if (gap >= 0 && gap <= GAP_MAX && !inScale(gap)) {
          push('espaço', a, `vão até o vizinho (${label(next)})`, r2(gap), `${near(SPACING, gap)} (escala)`);
        }
        // Alinhamento só lado a lado (numa coluna, larguras diferentes
        // alinhadas por recuos diferentes são o comum).
        // E só entre elementos (até 64 px de altura): painéis e colunas lado a
        // lado não são "elementos alinhados" (a tela de resposta, com o fundo
        // escurecido por cima de tudo, virava ruído).
        if (gap > 32 || axis !== 'x' || a.rect.h > 64 || next.rect.h > 64) continue;
        if (Math.min(a.rect.w, a.rect.h, next.rect.w, next.rect.h) < 8) continue;
        const tol = TOL.align;
        const [p, s] = cross;
        const top = Math.abs(a.rect[p] - next.rect[p]);
        const mid = Math.abs(a.rect[p] + a.rect[s] / 2 - next.rect[p] - next.rect[s] / 2);
        const end = Math.abs(a.rect[p] + a.rect[s] - next.rect[p] - next.rect[s]);
        if (Math.min(top, mid, end) > tol) {
          push('alinhamento', a, `${axis === 'x' ? 'lado a lado' : 'um sobre o outro'} com ${label(next)}: ${axis === 'x' ? 'topo, centro e base' : 'esquerda, centro e direita'} diferentes`, `${r2(top)} / ${r2(mid)} / ${r2(end)}`, `≤ ${tol} em um deles`);
        }
      }
    }
    // Simetria do recuo dos filhos (só os que o contêiner abraça).
    const held = c ? kids.filter((k) => sameLayer(k, c)) : [];
    if (!held.length) continue;
    const u = held.reduce((acc, k) => {
      const x0 = Math.min(acc.x, k.rect.x), y0 = Math.min(acc.y, k.rect.y);
      return { x: x0, y: y0, w: Math.max(acc.x + acc.w, k.rect.x + k.rect.w) - x0, h: Math.max(acc.y + acc.h, k.rect.y + k.rect.h) - y0 };
    }, { ...held[0].rect });
    const d = insets(c, u);
    const tol = TOL.align;
    const oneRow = held.every((k) => held.every((j) => overlapY(k, j) > 0));
    // Só quando os filhos ocupam a maior parte do contêiner (ele os abraça): o
    // polegar do Switch num canto do trilho é posição, não padding.
    const box = inner(c);
    if (oneRow && u.h >= box.h / 2 && d.t >= 0 && d.b >= 0 && d.t <= HUG && d.b <= HUG && Math.abs(d.t - d.b) > tol) push('simetria', c, 'recuo de cima ≠ de baixo', `${r2(d.t)} / ${r2(d.b)}`, `iguais (±${tol})`);
    // Na horizontal, só a assimetria pequena (até 4 px) é engano: o coss usa
    // lados diferentes de propósito (o compositor: 15 à esquerda, 7 à direita).
    if (u.w >= box.w / 2 && d.l >= 0 && d.r >= 0 && d.l <= HUG && d.r <= HUG && Math.abs(d.l - d.r) > tol && Math.abs(d.l - d.r) <= 4) push('simetria', c, 'recuo da esquerda ≠ da direita', `${r2(d.l)} / ${r2(d.r)}`, `iguais (±${tol})`);
  }

  // Concêntrico: filho no canto do pai.
  for (const q of quads) {
    const c = parent.get(q);
    if (!c) continue;
    // O recuo do canto conta da borda de fora do pai (borda + padding), como
    // o `corner shaping` do CSS: R − d com d até a caixa do filho.
    const d = { l: q.rect.x - c.rect.x, t: q.rect.y - c.rect.y, r: c.rect.x + c.rect.w - q.rect.x - q.rect.w, b: c.rect.y + c.rect.h - q.rect.y - q.rect.h };
    const corners = [[d.l, d.t], [d.r, d.t], [d.r, d.b], [d.l, d.b]];
    corners.forEach(([dx, dy], k) => {
      const R = Math.min(c.radius[k], c.rect.w / 2, c.rect.h / 2);
      // Filho encostado (recuo < 1) fica recortado pelo pai: não conta.
      if (R <= 0 || dx >= R || dy >= R || dx < 1 || dy < 1 || Math.abs(dx - dy) > 1) return;
      // O coss desconta a borda (`calc(var(--radius-xl) - 1px)`), não o
      // recuo inteiro: concêntrico é r entre R − d (o arco paralelo) e R.
      const lo = Math.max(0, R - Math.max(dx, dy));
      const r = Math.min(q.radius[k], q.rect.w / 2, q.rect.h / 2);
      // Filho redondo (círculo ou pílula, o botão de enviar no compositor do
      // Chat do coss) não segue o arco do pai.
      if (r >= Math.min(q.rect.w, q.rect.h) / 2 - 0.5) return;
      if (r < lo - TOL.concentric || r > R + TOL.concentric) push('concêntrico', q, `canto ${['sup. esq.', 'sup. dir.', 'inf. dir.', 'inf. esq.'][k]} dentro de ${c.slot} (R ${r2(R)}, recuo ${r2(Math.max(dx, dy))})`, r2(r), `${r2(lo)} a ${r2(R)}`);
    });
  }
  return out;
}
