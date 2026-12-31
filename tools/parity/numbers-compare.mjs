// Comparação numérica de uma amostra: os números do site (`numbers-probe.js`)
// contra a cena desenhada pelo GPUI (passo `scene`, `coss_gpui::painted`).
//
// Os dois lados viram a mesma lista de itens, em pixels lógicos relativos ao
// canto do exemplo:
//
// | item | site | nosso |
// |---|---|---|
// | `quad` | elemento ou `::before`/`::after` com fundo ou borda; anel (sombra sem desfoque nem deslocamento) e contorno viram a borda que o GPUI desenha | quad |
// | `shadow` | `box-shadow` com desfoque ou deslocamento | sombra (deslocamento e espalhamento pela forma e pelo elemento) |
// | `text` | tinta de cada linha (`measureText`) | glifos juntados em linhas |
// | `icon` | `svg` (caixa toda: o GPUI rasteriza o ícone nela) | sprite do SVG, com o nome do arquivo |
// | `image` | `img` | sprite de imagem |
//
// Cores comparadas compostas sobre o fundo da página (o que se vê), com a
// opacidade efetiva do site já aplicada. Tolerâncias fixas (`TOL`). Casamento
// por tipo e geometria; um item sem par é "falta" (só no site) ou "sobra"
// (só aqui). Itens fora do exemplo (popups) só contam se não existem no
// repouso do mesmo lado (a página em volta é outra).

export const TOL = {
  box: 0.5,        // tamanho da caixa pintada (px)
  pos: 1,          // posição da caixa: o GPUI arredonda cada origem ao pixel do dispositivo (0,5 px) e as frações do site se acumulam
  radius: 0.5,
  border: 0.01,
  color: 3,        // por canal, 0–255, composto sobre o fundo
  text: 1.5,       // posição da tinta (fonte do DirectWrite × Skia)
  textWidth: 0.015, // largura da tinta, relativa (mínimo 1 px): o peso 400 → 500 da Cal Sans muda ~1,8%
  center: 1,       // resíduo de centralização da tinta na caixa que a contém
  size: 0.5,       // tamanho do exemplo
  frame: 16,       // linha do tempo: um quadro para cada lado
};

const r2 = (n) => Math.round(n * 100) / 100;
const rectOf = (a) => (Array.isArray(a) ? { x: a[0], y: a[1], w: a[2], h: a[3] } : a);
const area = (r) => Math.max(0, r.w) * Math.max(0, r.h);
const inter = (a, b) => {
  const x0 = Math.max(a.x, b.x), y0 = Math.max(a.y, b.y);
  const x1 = Math.min(a.x + a.w, b.x + b.w), y1 = Math.min(a.y + a.h, b.y + b.h);
  return x1 > x0 && y1 > y0 ? { x: x0, y: y0, w: x1 - x0, h: y1 - y0 } : null;
};
const iou = (a, b) => {
  const i = inter(a, b);
  return i ? area(i) / (area(a) + area(b) - area(i)) : 0;
};
const center = (r) => ({ x: r.x + r.w / 2, y: r.y + r.h / 2 });
const dilate = (r, d) => ({ x: r.x - d, y: r.y - d, w: r.w + 2 * d, h: r.h + 2 * d });
const fmtRect = (r) => `${r2(r.x)},${r2(r.y)} ${r2(r.w)}×${r2(r.h)}`;

/// Cor composta sobre o fundo (rgb 0–255).
export const over = (c, bg) => {
  const a = Math.max(0, Math.min(1, c[3]));
  return [0, 1, 2].map((i) => c[i] * a + bg[i] * (1 - a));
};
const fmtColor = (c) => `rgb(${c.map((v) => Math.round(v)).join(',')})`;
const colorDiff = (a, b) => Math.max(...[0, 1, 2].map((i) => Math.abs(a[i] - b[i])));

/// Caixa sem fundo com borda num lado só: uma linha (o reflexo de 1 px, o
/// sublinhado das abas). Linha só casa com linha.
const oneSide = (alpha, bw) => alpha <= 0.004 && bw.filter((w) => w > 0).length === 1;

/// O que fica preso à janela (`position: fixed`: fundo e gaveta) se mede na
/// janela, não no exemplo: a página do site e a documentação põem o exemplo
/// em lugares diferentes da janela. `shift` = origem do exemplo no site −
/// origem do nosso; o que sai da margem depois do ajuste não conta.
///
/// O que está num `positioner` do Base UI não: ele segue o gatilho, também
/// quando usa `position: fixed` (a lista do Select por cima do gatilho).
export function anchorFixed(n, shift, size) {
  const toWindow = (i) => i.fixed && !/-positioner(?:[~/:]|$)/.test(i.path ?? '');
  if (!shift || !n.boxes.concat(n.texts, n.icons, n.images ?? []).some((i) => i.fixed)) return n;
  const M = 96;
  const move = (r) => { const q = rectOf(r); return { x: q.x + shift.x, y: q.y + shift.y, w: q.w, h: q.h }; };
  // Entra na margem pelo menos meio pixel: o GPUI arredonda cada origem ao
  // pixel, e o que no site passa a borda por uma fração (−115,9 + 20) aqui
  // fica rente a ela, fora da captura.
  const keep = (r) => {
    const i = inter(rectOf(r), { x: -M, y: -M, w: size.w + 2 * M, h: size.h + 2 * M });
    return !!i && i.w >= 0.5 && i.h >= 0.5;
  };
  return {
    ...n,
    boxes: n.boxes.map((b) => (toWindow(b) ? { ...b, rect: move(b.rect) } : b)).filter((b) => !b.fixed || keep(b.rect)),
    texts: n.texts.map((t) => (toWindow(t) ? { ...t, ink: move(t.ink), line: move(t.line) } : t)).filter((t) => !t.fixed || keep(t.ink)),
    icons: n.icons.map((i) => (toWindow(i) ? { ...i, rect: move(i.rect) } : i)).filter((i) => !i.fixed || keep(i.rect)),
    images: (n.images ?? []).map((i) => (toWindow(i) ? { ...i, rect: move(i.rect) } : i)).filter((i) => !i.fixed || keep(i.rect)),
  };
}
export const shiftOf = (n, scene) => (n.origin && scene?.region ? { x: n.origin.x - scene.region[0], y: n.origin.y - scene.region[1] } : null);

/// O site mede cada estado na caixa do trecho tirada antes do gesto; o nosso
/// lado, na caixa depois dele (`scene … região`). Um exemplo centrado no
/// cartão que cresce (o Collapsible aberto) sobe junto com o cartão: os
/// números do site voltam à origem atual pelo deslocamento do contêiner
/// (`[data-slot=preview]`) em relação ao repouso, e, quando o contêiner é o
/// próprio trecho, o tamanho é o atual. Na linha do tempo, o nosso lado mede
/// todas as amostras na caixa do fim (`at`: o estado parado).
export const rebase = (n, rest, at = n) => {
  const c = at.container && rectOf(at.container), rc = rest.container && rectOf(rest.container);
  if (!c || !rc) return n;
  const dx = c.x - rc.x, dy = c.y - rc.y;
  const self = Math.abs(rc.x) < 0.5 && Math.abs(rc.y) < 0.5 && Math.abs(rc.w - rest.size.w) < 0.5 && Math.abs(rc.h - rest.size.h) < 0.5;
  if (Math.abs(dx) < 0.01 && Math.abs(dy) < 0.01 && !(self && (Math.abs(c.w - n.size.w) > 0.5 || Math.abs(c.h - n.size.h) > 0.5))) return n;
  const move = (r) => (Array.isArray(r) ? [r[0] - dx, r[1] - dy, r[2], r[3]] : { ...r, x: r.x - dx, y: r.y - dy });
  // O que é preso à janela (`fixed`: a gaveta, o fundo dela) não sobe com o
  // cartão: fica onde está e `anchorFixed` o mede na janela (Astra,
  // 01/12/2026: o `rebase` o deslocava junto).
  const keep = (x, f) => (x.fixed ? x : f(x));
  return {
    ...n, size: self ? { w: c.w, h: c.h } : n.size,
    container: move(n.container),
    boxes: n.boxes.map((b) => keep(b, () => ({ ...b, rect: move(b.rect) }))),
    texts: n.texts.map((t) => keep(t, () => ({ ...t, ink: move(t.ink), line: move(t.line) }))),
    icons: n.icons.map((x) => keep(x, () => ({ ...x, rect: move(x.rect) }))),
    images: n.images.map((x) => keep(x, () => ({ ...x, rect: move(x.rect) }))),
  };
};

/// Uma cor do CSS calculado (`rgb(…)`, `rgba(…)`, `color(srgb r g b [/ a])`).
function cssColor(text) {
  let m = /^rgba?\(\s*([\d.]+)[,\s]+([\d.]+)[,\s]+([\d.]+)(?:[,\s/]+([\d.]+))?\s*\)$/.exec(text);
  if (m) return [+m[1], +m[2], +m[3], m[4] === undefined ? 1 : +m[4]];
  m = /^color\(srgb\s+([\d.]+)\s+([\d.]+)\s+([\d.]+)(?:\s*\/\s*([\d.]+))?\s*\)$/.exec(text);
  if (m) return [+m[1] * 255, +m[2] * 255, +m[3] * 255, m[4] === undefined ? 1 : +m[4]];
  return null;
}

/// A faixa sólida de um degradê vertical cuja primeira parada vai além de 0
/// (`linear-gradient(to top, C calc(100% - 64px), transparente 100%)`): a cor
/// C enche a caixa do começo até a parada. `null` sem faixa.
export function solidStrip(image, rect) {
  const m = /^linear-gradient\((?:(to top|to bottom)(?: in \w+)?,|in \w+,)?\s*(rgba?\([^)]*\)|color\(srgb[^)]*\))\s+(calc\(100% - ([\d.]+)px\)|([\d.]+)%)\s*,/.exec(image ?? '');
  if (!m) return null;
  const color = cssColor(m[2]);
  if (!color) return null;
  const len = m[4] !== undefined ? rect.h - Number(m[4]) : rect.h * Number(m[5]) / 100;
  if (!(len >= 1)) return null;
  const up = m[1] === 'to top';
  return { color, rect: { x: rect.x, y: up ? rect.y + rect.h - len : rect.y, w: rect.w, h: len } };
}

/// Os itens do site numa amostra.
export function siteItems(n, page) {
  // Irmãos com o mesmo caminho (dois campos num exemplo) se distinguem pela
  // ordem das caixas, e não pela ordem entre as que têm sombra naquele
  // instante: a sombra do segundo não vira "a do primeiro" quando o foco tira
  // a do primeiro.
  const twins = new Map();
  n = { ...n, boxes: n.boxes.map((b) => { const k = twins.get(b.path) ?? 0; twins.set(b.path, k + 1); return k ? { ...b, path: `${b.path}~${k}` } : b; }) };
  const items = [];
  for (const b of n.boxes) {
    const rect = rectOf(b.rect);
    // A caixa em volta do trecho (a `section` do chat-states, cuja raiz é um
    // retângulo dentro dela): cobre o exemplo inteiro e passa dele, como o
    // fundo da página que o nosso lado também ignora.
    const { w: sw, h: sh } = n.size ?? { w: 0, h: 0 };
    if (sw && !b.path.slice(1).includes('/') && rect.x <= 0.5 && rect.y <= 0.5 && rect.x + rect.w >= sw - 0.5 && rect.y + rect.h >= sh - 0.5 && (rect.w > sw + 16 || rect.h > sh + 16)) continue;
    const op = b.opacity ?? 1;
    const bg = [...b.bg.slice(0, 3), b.bg[3] * op];
    const hasBorder = b.border.some((w) => w > 0);
    if (bg[3] > 0.004 || hasBorder) {
      const bc = b.borderColor.find((c, i) => b.border[i] > 0) ?? [0, 0, 0, 0];
      items.push({
        type: 'quad', id: b.path, slot: b.slot, rect, still: b.still,
        bg: over(bg, page), bga: bg[3], bw: b.border, bc: hasBorder ? over([...bc.slice(0, 3), bc[3] * op], page) : null, rawBorder: hasBorder ? [...bc.slice(0, 3), bc[3] * op] : null,
        radius: b.radius, raw: b.bg, opacity: op, line: oneSide(bg[3], b.border),
      });
    }
    // O degradê com parada sólida (`bg-linear-to-t from-… from-[calc(100%-4rem)]`
    // da ChatReplyPreview): a sonda guarda só o `background-image` (a caixa
    // ficava sem fundo e não entrava); vira um quad de degradê que casa com o
    // quad de degradê do nosso lado (fundo `null` na cena) pela caixa
    // (pendência (d) das ferramentas, 01/12/2026). Cor e forma do degradê
    // ficam com a pista de pixels.
    const solid = solidStrip(b.image, rect);
    if (solid && solid.color[3] * op > 0.004) {
      items.push({
        type: 'quad', id: `${b.path}:degradê`, slot: `${b.slot}:degradê`, rect, still: b.still, gradient: true,
        bg: over([0, 0, 0, 0], page), bga: 0, bw: [0, 0, 0, 0], bc: null, rawBorder: null, radius: b.radius, raw: [0, 0, 0, 0], opacity: op, line: false,
      });
    }
    let ix = 0;
    // Caixa girada (`turned`, os cartões de trás do Empty): a sombra e o
    // reflexo do `::before` são parte do desenho girado, que o nosso lado
    // pinta como caminho (`pathItems`) e a pista de pixels confere.
    for (const s of b.turned ? [] : b.shadows) {
      const color = [...s.color.slice(0, 3), s.color[3] * op];
      if (!s.inset && s.blur === 0 && s.x === 0 && s.y === 0 && s.spread > 0) {
        items.push({
          type: 'quad', id: `${b.path}:ring${ix++}`, slot: `${b.slot}:anel`, rect: dilate(rect, s.spread),
          bg: over([0, 0, 0, 0], page), bga: 0, bw: [s.spread, s.spread, s.spread, s.spread], bc: over(color, page), rawBorder: color,
          radius: b.radius.map((r) => (r > 0 ? r + s.spread : 0)),
        });
      } else if (s.inset && s.blur === 0 && s.spread === 0 && (s.x === 0) !== (s.y === 0)) {
        // `inset-shadow-[0_1px_…]`: a mesma linha de 1 px por dentro, do lado
        // oposto ao deslocamento (igual à conversão do nosso lado).
        items.push({
          type: 'quad', id: `${b.path}:insetline${ix++}`, slot: `${b.slot}:linha`, rect, line: true,
          bg: over([0, 0, 0, 0], page), bga: 0,
          bw: [Math.max(0, s.y), Math.max(0, -s.x), Math.max(0, -s.y), Math.max(0, s.x)], bc: over(color, page),
          radius: b.radius,
        });
      } else if (s.blur > 0 || s.x !== 0 || s.y !== 0 || s.inset) {
        items.push({ type: 'shadow', id: `${b.path}:shadow${ix++}`, slot: b.slot, rect, x: s.x, y: s.y, blur: s.blur, spread: s.spread, inset: s.inset, color: over(color, page) });
      }
    }
    if (b.outline && b.outline.color[3] > 0) {
      const d = b.outline.offset + b.outline.width;
      items.push({
        type: 'quad', id: `${b.path}:outline`, slot: `${b.slot}:contorno`, rect: dilate(rect, d),
        bg: over([0, 0, 0, 0], page), bga: 0, bw: [b.outline.width, b.outline.width, b.outline.width, b.outline.width],
        bc: over([...b.outline.color.slice(0, 3), b.outline.color[3] * op], page), radius: b.radius.map((r) => (r > 0 ? r + d : 0)),
      });
    }
  }
  // Nós de texto vizinhos na mesma linha, colados e com o mesmo estilo
  // (`Item {i + 1}` no React vira "Item " e "1"; "15k" e o `<span>` filho
  // " followers" do Skeleton): uma linha só, como os glifos do nosso lado
  // (`textLines`, que junta pela folga, sem saber de elementos).
  const texts = [];
  for (const t of n.texts) {
    const prev = texts.at(-1);
    if (prev && !prev.field && !t.field && prev.baseline === t.baseline
      && prev.font.size === t.font.size && prev.font.weight === t.font.weight && prev.font.family === t.font.family
      && JSON.stringify(prev.color) === JSON.stringify(t.color) && (prev.opacity ?? 1) === (t.opacity ?? 1)
      && Math.abs(rectOf(t.line).x - (rectOf(prev.line).x + rectOf(prev.line).w)) <= 1) {
      const a = rectOf(prev.ink), b = rectOf(t.ink), la = rectOf(prev.line), lb = rectOf(t.line);
      const x0 = Math.min(a.x, b.x), y0 = Math.min(a.y, b.y);
      prev.ink = { x: x0, y: y0, w: Math.max(a.x + a.w, b.x + b.w) - x0, h: Math.max(a.y + a.h, b.y + b.h) - y0 };
      prev.line = { x: la.x, y: la.y, w: lb.x + lb.w - la.x, h: Math.max(la.h, lb.h) };
      prev.text = `${prev.text} ${t.text}`;
      continue;
    }
    texts.push({ ...t });
  }
  for (const t of texts) {
    items.push({
      type: 'text', id: t.path, slot: t.text, still: t.still, field: t.field, rect: rectOf(t.ink), lineBox: rectOf(t.line),
      color: over([...t.color.slice(0, 3), t.color[3] * (t.opacity ?? 1)], page), size: t.font.size, weight: t.font.weight, text: t.text, features: t.features ?? null,
      raw: t.color, opacity: t.opacity ?? 1,
    });
  }
  // Um ícone da Lucide tem `viewBox` quadrado: numa caixa que não é
  // (`size-3 h-lh`), o desenho fica no meio dela, no lado menor.
  const drawn = (i) => {
    const r = rectOf(i.rect), side = Math.min(r.w, r.h);
    return i.name && Math.abs(r.w - r.h) > 0.5 ? { x: r.x + (r.w - side) / 2, y: r.y + (r.h - side) / 2, w: side, h: side } : r;
  };
  for (const i of n.icons) {
    if (!i.color) continue;
    items.push({ type: 'icon', id: i.path, slot: i.name ?? i.slot, still: i.still, rect: drawn(i), name: i.name, color: over([...i.color.slice(0, 3), i.color[3] * (i.opacity ?? 1)], page), raw: i.color, opacity: i.opacity ?? 1 });
  }
  stackFills(items, n.size, page);
  visibleInk(items, page, 'site', n.size);
  // As imagens também: três fotos com o mesmo caminho tinham o mesmo id e a
  // linha do tempo lia sempre a primeira.
  for (const i of n.images) items.push({ type: 'image', id: i.path, slot: 'img', rect: rectOf(i.rect), radius: i.radius });
  // O caminho por slots se repete entre irmãos (`/group/button` em cada botão):
  // a ordem de ocorrência o torna único (a mesma em todas as amostras).
  // `caminho~1:shadow0` fica `caminho:shadow0~1`, como nas diferenças aceitas.
  for (const i of items) i.id = i.id.replace(/^(.*?)~(\d+)((?:::?[^/~]+)+)$/, '$1$3~$2');
  const seen = new Map();
  for (const i of items) { const n = seen.get(i.id) ?? 0; seen.set(i.id, n + 1); if (n) i.id = `${i.id}~${n}`; }
  return items;
}

/// A cor que se vê de cada texto e ícone: composta sobre a caixa pintada que
/// o contém (não sobre a página). Do lado do site, a opacidade do contêiner
/// é de grupo (`disabled:opacity-64`): o texto se compõe sobre o fundo da
/// caixa e só então o conjunto esmaece sobre a página; a opacidade própria
/// do item (`[&_svg]:opacity-80`) entra na cor dele. Do nosso lado o GPUI
/// não tem grupo: as cores já são as finais, compostas em ordem.
///
/// O que fica atrás do grupo é a caixa pintada embaixo da caixa do texto (já
/// composta por `stackFills`), não a página: o botão de enviar desabilitado
/// fica sobre a moldura do Composer (branco a 2,6% sobre a seção, 35 no
/// escuro), e a seta dele se vê 0,64·79,4 + 0,36·35,1 = 63,5 no navegador;
/// compondo sobre a página (17,4) dava 57 (pendência (c) das ferramentas,
/// 01/12/2026).
function visibleInk(items, page, side, size) {
  for (const t of items) {
    if ((t.type !== 'text' && t.type !== 'icon') || !t.raw) continue;
    const q = container(items, t.rect, true);
    if (!q || !q.raw) continue;
    if (side === 'site') {
      const g = q.opacity ?? 1;
      const own = g > 0 ? Math.min(1, (t.opacity ?? 1) / g) : 1;
      const under = underBox(items, q, size);
      const behind = under ? under.bg : page;
      // Dentro do grupo: o texto sobre o fundo da caixa (alfa pré-multiplicado);
      // o grupo inteiro esmaece `g` sobre o que está atrás.
      const ta = t.raw[3] * own, qa = q.raw[3];
      const A = ta + (1 - ta) * qa;
      t.color = [0, 1, 2].map((i) => g * (ta * t.raw[i] + (1 - ta) * qa * q.raw[i]) + (1 - g * A) * behind[i]);
    } else {
      t.color = over(t.raw, q.bg ?? over(q.raw, page));
    }
  }
}

/// A caixa pintada (com fundo) logo embaixo de `q`: a menor que a contém,
/// dentro do exemplo (a moldura da documentação em volta dele não tem par no
/// site, que só mede o exemplo).
function underBox(items, q, size, accept = () => true) {
  let under = null;
  for (const c of items) {
    if (c.type !== 'quad' || c.line || c === q || c.bga <= 0.004 || !accept(c)) continue;
    if (area(c.rect) <= area(q.rect)) continue;
    const r = q.rect, b = c.rect;
    if (size && (b.x < -0.5 || b.y < -0.5 || b.x + b.w > size.w + 0.5 || b.y + b.h > size.h + 0.5)) continue;
    if (r.x < b.x - 0.5 || r.y < b.y - 0.5 || r.x + r.w > b.x + b.w + 0.5 || r.y + r.h > b.y + b.h + 0.5) continue;
    if (!under || area(c.rect) < area(under.rect)) under = c;
  }
  return under;
}

/// O fundo translúcido que se vê: composto sobre a caixa pintada que o
/// contém (já composta), não sobre a página. O botão de enviar desabilitado
/// (`opacity-64`) fica sobre a moldura (branco a 2,6%), não sobre o fundo da
/// página: 0,64·244,9 + 0,36·23,5 = 165,2 no navegador, e não 163.
function stackFills(items, size, page) {
  // A borda translúcida também (a do botão de enviar desabilitado): sobre a
  // caixa de trás, não sobre a página.
  const quads = items.filter((q) => q.type === 'quad' && !q.line && (q.bga > 0.004 || q.rawBorder))
    .sort((a, b) => area(b.rect) - area(a.rect));
  const underOf = (q, accept = () => true) => {
    let under = null;
    for (const c of quads) {
      if (c.bga <= 0.004 || !accept(c)) continue;
      if (c === q || area(c.rect) <= area(q.rect)) continue;
      const r = q.rect, b = c.rect;
      // Só caixas do próprio exemplo: a moldura da documentação em volta dele
      // (maior que o exemplo) não tem par no site, que só mede o exemplo.
      if (b.x < -0.5 || b.y < -0.5 || b.x + b.w > size.w + 0.5 || b.y + b.h > size.h + 0.5) continue;
      if (r.x < b.x - 0.5 || r.y < b.y - 0.5 || r.x + r.w > b.x + b.w + 0.5 || r.y + r.h > b.y + b.h + 0.5) continue;
      if (!under || area(c.rect) < area(under.rect)) under = c;
    }
    return under;
  };
  for (const q of quads) {
    const translucentBorder = q.rawBorder && q.rawBorder[3] < 0.99;
    if (q.bga >= 0.99 && !translucentBorder) continue;
    if (q.bga <= 0.004 && !translucentBorder) continue;
    const under = underOf(q);
    if (!under) {
      // Sem caixa embaixo (o site mede só o exemplo): a borda translúcida
      // ainda passa por cima do próprio fundo (a pílula de data, `border` a
      // 6% sobre `bg-popover/90`), como do lado que tem a caixa embaixo.
      const op = q.opacity ?? 1;
      if (translucentBorder && q.bga > 0.004 && op >= 0.99) q.bc = over(q.rawBorder, q.bg);
      else if (translucentBorder && q.bga > 0.004) {
        // Com opacidade de grupo (`disabled:opacity-64` do campo): borda sobre
        // o fundo dentro do grupo, e o grupo esmaece sobre a página.
        const ba = q.rawBorder[3] / op, qa = q.raw[3];
        const A = ba + (1 - ba) * qa;
        q.bc = [0, 1, 2].map((i) => op * (ba * q.rawBorder[i] + (1 - ba) * qa * q.raw[i]) + (1 - op * A) * page[i]);
      }
      continue;
    }
    const op = q.opacity ?? 1;
    if (op < 0.99 && Math.abs((under.opacity ?? 1) - op) < 0.001 && q.bga > 0.004) {
      // Os dois no mesmo grupo (`disabled:opacity-64` do Switch: o polegar
      // sobre o trilho). O grupo se compõe primeiro, sem a opacidade, e só
      // então esmaece sobre o que está atrás dele: o polegar opaco esconde
      // o trilho. Compor o polegar esmaecido sobre o trilho esmaecido dava
      // 24 no escuro onde o navegador pinta 20 (Switch desabilitado).
      const behind = underOf(under, (c) => Math.abs((c.opacity ?? 1) - op) >= 0.001);
      const X = behind ? behind.bg : page;
      const qa = q.raw[3], ua = under.raw[3];
      const A = qa + (1 - qa) * ua;
      q.bg = [0, 1, 2].map((i) => op * (qa * q.raw[i] + (1 - qa) * ua * under.raw[i]) + (1 - op * A) * X[i]);
    } else if (q.bga > 0.004 && q.bga < 0.99) q.bg = over([...q.raw.slice(0, 3), q.bga], under.bg);
    // A borda passa por cima do próprio fundo (`background-clip: border-box`).
    // Com opacidade do elemento (`opacity-64`), fundo e borda esmaecem juntos
    // sobre a caixa de trás.
    const group = (q.opacity ?? 1) < 0.99;
    if (translucentBorder) q.bc = over(q.rawBorder, q.bga > 0.004 && !group ? q.bg : under.bg);
  }
}

/// Os glifos (sprites com fonte) juntados em linhas: mesma fonte, tamanho e
/// cor, na mesma faixa vertical e com folga menor que meio em. Um texto coberto
/// (o do gatilho, sob a lista do Select) não se junta ao que o cobre, também
/// quando os dois dizem o mesmo no mesmo lugar.
function textLines(glyphs) {
  // Há um fundo opaco entre os dois, que cobre o de baixo? Um texto coberto só
  // em parte (o menu sobre o fim de "10:42") continua um só.
  const apart = (a, b) => {
    const [low, high] = a.o <= b.o ? [a, b] : [b, a];
    return low.over.some((o) => o < high.o);
  };
  // Pela ordem horizontal: um glifo baixo (o "+" de "+2") entra na linha do
  // vizinho alto, na mesma faixa vertical.
  const sorted = [...glyphs].sort((a, b) => a.v.x - b.v.x || a.v.y - b.v.y);
  const lines = [];
  for (const g of sorted) {
    const cy = g.v.y + g.v.h / 2;
    // A mesma cor inclui o alfa: o placeholder (muted/72) colado no texto
    // (`ps-0`) é outra linha.
    // O emoji colorido sai noutra fonte (Segoe UI Emoji) e sem cor: entra na
    // linha do texto vizinho, como no site (uma linha só, `measureText`). Um
    // glifo alto (a aspa “) não parte a linha: basta sobrepor a faixa dela.
    // Também o emoji colorido de uma fonte de reserva que o sistema de texto
    // não devolve pelo id (fonte "?", sem cor: sprite policromático), e o
    // glifo de reserva monocromático (fonte "?") junta com a mesma cor.
    const emoji = /Emoji/.test(String(g.font)) || g.poly;
    const sameFont = (l) => l.font === g.font || g.font === '?' || l.font === '?';
    const line = lines.find((l) => l.size === g.size && !apart(l, g)
      && (emoji || (!l.poly && sameFont(l) && colorDiff(l.c, g.c) < 1 && Math.abs((l.c[3] ?? 1) - (g.c[3] ?? 1)) < 0.01))
      && (Math.abs(l.cy - cy) < g.size * 0.45 || (g.v.y < l.rect.y + l.rect.h && g.v.y + g.v.h > l.rect.y && Math.abs(l.cy - cy) < g.size * 0.8))
      && g.v.x - (l.rect.x + l.rect.w) < g.size * 0.6);
    if (line) {
      const x1 = Math.max(line.rect.x + line.rect.w, g.v.x + g.v.w), y1 = Math.max(line.rect.y + line.rect.h, g.v.y + g.v.h);
      line.rect.x = Math.min(line.rect.x, g.v.x); line.rect.y = Math.min(line.rect.y, g.v.y);
      line.rect.w = x1 - line.rect.x; line.rect.h = y1 - line.rect.y;
      line.count++;
      line.over.push(...g.over);
      // A linha fica com a fonte e a cor do texto, não as do emoji.
      if ((line.poly || line.font === '?') && !g.poly && g.font !== '?') { line.font = g.font; line.c = g.c; line.poly = false; }
    } else {
      lines.push({ size: g.size, font: g.font, c: g.c, cy, rect: { ...g.v }, count: 1, poly: !!g.poly, o: g.o, over: [...g.over] });
    }
  }
  return lines;
}

/// Borda sem raio (`Window::insert_quad`, `plain_border`): o GPUI troca a
/// borda por faixas de fundo na cor da borda (`background = border_color`,
/// `border_widths = 0`), cada uma com a máscara da faixa. As faixas do mesmo
/// quad voltam a ser a borda dele, com a largura de cada lado pela faixa.
function plainBorders(prims) {
  const out = [];
  const strips = new Map();
  const eq = (a, b) => Math.abs(a - b) < 0.01;
  for (const p of prims) {
    const strip = p.k === 'q' && p.bw.every((w) => w === 0) && (p.bg?.[3] ?? 0) > 0.004
      && JSON.stringify(p.bg) === JSON.stringify(p.bc) && JSON.stringify(p.b) !== JSON.stringify(p.v);
    if (!strip) { out.push(p); continue; }
    const b = rectOf(p.b), v = rectOf(p.v);
    // Faixa é fina (no máximo 8 px e menos da metade da caixa) e encosta num
    // lado só. Um quad de fundo recortado em parte pela máscara (a rolagem)
    // não é faixa (Astra, 01/12/2026: um recorte parcial virava borda), nem
    // uma linha vertical de 2 px cortada embaixo (largura igual à da caixa)
    // é borda de cima. A faixa recortada em parte continua faixa: a
    // espessura não muda com o recorte do comprimento.
    const side = [
      eq(v.y, b.y) && v.h <= 8 && v.h < b.h / 2 && v.w >= v.h ? 0 : -1,
      eq(v.y + v.h, b.y + b.h) && v.h <= 8 && v.h < b.h / 2 && v.w >= v.h ? 2 : -1,
      eq(v.x, b.x) && v.w <= 8 && v.w < b.w / 2 && v.h >= v.w ? 3 : -1,
      eq(v.x + v.w, b.x + b.w) && v.w <= 8 && v.w < b.w / 2 && v.h >= v.w ? 1 : -1,
    ].find((s) => s >= 0);
    if (side === undefined) { out.push(p); continue; }
    const key = JSON.stringify([p.b, p.bc, p.r]);
    let q = strips.get(key);
    if (!q) {
      q = { ...p, v: p.v, bg: [...p.bc.slice(0, 3), 0], bw: [0, 0, 0, 0] };
      strips.set(key, q);
      out.push(q);
    }
    q.bw[side] = Math.max(q.bw[side], side % 2 ? v.w : v.h);
    // O visível é a soma das faixas (recortada como elas).
    const a = rectOf(q.v);
    const x0 = Math.min(a.x, v.x), y0 = Math.min(a.y, v.y);
    q.v = [x0, y0, Math.max(a.x + a.w, v.x + v.w) - x0, Math.max(a.y + a.h, v.y + v.h) - y0];
    q.o = Math.min(q.o, p.o);
  }
  // Lado inteiro fora da máscara (o anel do viewport recortado pela rolagem
  // do Chat): a faixa dele nem entra na cena, e a largura dele não se sabe.
  // Num eixo recortado dos dois lados, vale a largura do outro eixo (o
  // anel tem a mesma em volta); o site mede o anel sem o recorte.
  for (const q of strips.values()) {
    const b = rectOf(q.b), v = rectOf(q.v);
    const cutX = v.x > b.x + 0.01 && v.x + v.w < b.x + b.w - 0.01;
    const cutY = v.y > b.y + 0.01 && v.y + v.h < b.y + b.h - 0.01;
    if (cutX && !q.bw[1] && !q.bw[3] && q.bw[0] && q.bw[0] === q.bw[2]) q.bw[1] = q.bw[3] = q.bw[0];
    if (cutY && !q.bw[0] && !q.bw[2] && q.bw[1] && q.bw[1] === q.bw[3]) q.bw[0] = q.bw[2] = q.bw[1];
  }
  return out;
}

/// O GPUI desenha um quad arredondado em pedaços (o miolo sem raio e as
/// faixas das bordas com o raio, cada um com a sua máscara): os pedaços do
/// mesmo quad (mesma caixa, cores, bordas e ordem) voltam a ser um, com o
/// maior raio de cada canto.
function mergeQuads(prims) {
  const out = [];
  const byKey = new Map();
  for (const p of plainBorders(prims)) {
    if (p.k !== 'q') { out.push(p); continue; }
    // Sem a ordem: as peças do mesmo quad podem cair em camadas diferentes.
    const key = JSON.stringify([p.b, p.bg, p.bw, p.bc]);
    const seen = byKey.get(key);
    // A mesma máscara de novo não é outro pedaço: é outra camada igual por
    // cima (o `::before` do separador na cor da linha, `bg-input` sobre
    // `bg-input`).
    if (!seen || seen.pieces.has(JSON.stringify(p.v))) {
      const copy = { ...p, r: [...p.r], pieces: new Set([JSON.stringify(p.v)]) };
      byKey.set(key, copy); out.push(copy); continue;
    }
    seen.pieces.add(JSON.stringify(p.v));
    seen.r = seen.r.map((r, i) => Math.max(r, p.r[i]));
    const a = rectOf(seen.v), b = rectOf(p.v);
    const x0 = Math.min(a.x, b.x), y0 = Math.min(a.y, b.y);
    seen.v = [x0, y0, Math.max(a.x + a.w, b.x + b.w) - x0, Math.max(a.y + a.h, b.y + b.h) - y0];
  }
  // Fundo e borda do mesmo elemento saem em dois quads (um só com o fundo,
  // outro só com a borda), na mesma caixa e ordem: viram um.
  const merged = [];
  const fill = new Map();
  const hasBg = (q) => (q.bg?.[3] ?? 0) > 0.004;
  const hasBorder = (q) => q.bw.some((w) => w > 0) && q.bc[3] > 0;
  for (const p of out) {
    if (p.k !== 'q') { merged.push(p); continue; }
    const key = JSON.stringify(p.b);
    const other = fill.get(key);
    if (other && hasBg(other) !== hasBg(p) && hasBorder(other) !== hasBorder(p)) {
      const [bgq, bq] = hasBg(other) ? [other, p] : [p, other];
      // Uma borda pintada por baixo do fundo (o anel de foco ainda fino, na
      // mesma caixa do reflexo) é outro elemento.
      if (bq.o < bgq.o) { fill.set(key, p); merged.push(p); continue; }
      other.bg = bgq.bg; other.bw = bq.bw; other.bc = bq.bc;
      other.r = other.r.map((r, i) => Math.max(r, p.r[i]));
      fill.delete(key);
      continue;
    }
    fill.set(key, p);
    merged.push(p);
  }
  // `bg-clip-padding` (o popup do Dialog no claro): o elemento pinta só a
  // borda e um filho pinta o fundo exatamente dentro dela, com o raio de
  // dentro. No site é um elemento só (caixa de fora, fundo e borda).
  const inside = (b, bw) => [b[0] + bw[3], b[1] + bw[0], b[2] - bw[1] - bw[3], b[3] - bw[0] - bw[2]];
  const near = (a, b) => a.every((v, i) => Math.abs(v - b[i]) < 0.01);
  const gone = new Set();
  for (const b of merged) {
    if (b.k !== 'q' || hasBg(b) || !hasBorder(b)) continue;
    const want = inside(b.b, b.bw);
    const f = merged.find((q) => q.k === 'q' && q !== b && !gone.has(q) && hasBg(q) && !hasBorder(q)
      && q.o < b.o && near(q.b, want)
      && q.r.every((r, i) => Math.abs(r - Math.max(0, b.r[i] - Math.max(...b.bw))) < 0.51));
    if (!f) continue;
    b.bg = f.bg;
    gone.add(f);
  }
  return merged.filter((q) => !gone.has(q));
}

/// Caminhos (`paint_path`, o cartão girado do Empty): no site, um elemento
/// com `transform` (a caixa medida é a envolvente do elemento girado). Os
/// caminhos seguidos que ficam dentro do primeiro (as camadas do mesmo
/// desenho: o fundo, o traço da borda, o reflexo, o fundo de novo) viram um
/// quad: a caixa e a cor do primeiro, e a cor da borda do traço que contorna
/// a mesma caixa (até 1 px de folga). Raio e largura da borda não se medem
/// num desenho girado: ficam com os pixels (`comparePair`, `path`).
function pathItems(prims, page) {
  const out = [];
  let group = null;
  const within = (a, b) => a.x >= b.x - 1 && a.y >= b.y - 1 && a.x + a.w <= b.x + b.w + 1 && a.y + a.h <= b.y + b.h + 1;
  const close = (a, b) => ['x', 'y', 'w', 'h'].every((k) => Math.abs(a[k] - b[k]) <= 1);
  for (const p of prims) {
    if (p.k !== 'p' || !p.c || p.c[3] < 0.004) continue;
    const b = rectOf(p.b);
    if (group && within(b, group.rect)) {
      if (!group.bc && close(b, group.rect) && colorDiff(p.c, group.raw) >= 1) {
        group.bc = over(p.c, page); group.rawBorder = p.c; group.bw = [1, 1, 1, 1];
      }
      continue;
    }
    group = {
      type: 'quad', slot: 'caminho', rect: b, visible: rectOf(p.v), path: true,
      bg: over(p.c, page), bga: p.c[3], raw: p.c, bw: [0, 0, 0, 0], bc: null, radius: [0, 0, 0, 0],
    };
    out.push(group);
  }
  return out;
}

/// Os itens da nossa cena numa amostra.
export function ourItems(scene, page) {
  const items = [];
  let qi = 0, si = 0, ii = 0;
  const glyphs = [];
  const [, , rw, rh] = scene.region;
  // A camada do exemplo: a primeira em que algo dele é desenhado. O que cobre
  // o exemplo numa camada de cima (o fundo de uma gaveta) é do exemplo.
  const own = Math.min(...scene.prims.filter((p) => p.k === 'q' && (() => { const b = rectOf(p.b); return b.x >= -0.5 && b.y >= -0.5 && b.x + b.w <= rw + 0.5 && b.y + b.h <= rh + 0.5; })()).map((p) => p.o), Infinity);
  // Quem está atrás de um fundo opaco pintado depois.
  const opaque = scene.prims.filter((p) => p.k === 'q' && (p.bg?.[3] ?? 0) >= 0.99).map((p) => ({ o: p.o, v: rectOf(p.v) }));
  const hiders = (o, r) => opaque.filter((q) => q.o > o && q.v.x <= r.x + 0.5 && q.v.y <= r.y + 0.5
    && q.v.x + q.v.w >= r.x + r.w - 0.5 && q.v.y + q.v.h >= r.y + r.h - 0.5).map((q) => q.o);
  // As caixas de layout (`k: "l"`, `painted::layout_box`) não pintam: dão só a
  // borda transparente do quad na mesma caixa (`layoutBw`).
  const layoutOf = (b) => scene.prims.find((l) => l.k === 'l' && l.b.every((v, i) => Math.abs(v - b[i]) < 0.01));
  for (const p of mergeQuads(scene.prims.filter((x) => x.k !== 'l'))) {
    // O fundo da página e do cartão do exemplo, atrás dele (o site só
    // mede o exemplo): quad que cobre o exemplo inteiro e passa dele.
    if (p.k === 'q') {
      const b = rectOf(p.b);
      if (p.o <= own && b.x <= 0.5 && b.y <= 0.5 && b.x + b.w >= rw - 0.5 && b.y + b.h >= rh - 0.5 && (b.w > rw + 16 || b.h > rh + 16)) continue;
      // A página em volta do cartão (o bloco seguinte, na margem): fora do
      // cartão do exemplo e mais larga que ele.
      const card = scene.container && rectOf(scene.container);
      if (card && !inter(b, card) && b.w > card.w) continue;
    }
    if (p.k === 'q') {
      const bg = p.bg ?? [0, 0, 0, 0];
      const hasBorder = p.bw.some((w) => w > 0) && p.bc[3] > 0;
      if (p.bg === null && !hasBorder) {
        // Degradê (fundo `null` na cena): casa pela caixa com o do site.
        items.push({
          type: 'quad', id: `q${qi++}`, slot: `degradê#${p.o}`, rect: rectOf(p.b), visible: rectOf(p.v), order: p.o, gradient: true,
          bg: over([0, 0, 0, 0], page), bga: 0, raw: [0, 0, 0, 0], bw: [0, 0, 0, 0], bc: null, rawBorder: null, radius: p.r, line: false,
        });
        continue;
      }
      if (bg[3] <= 0.004 && !hasBorder) continue;
      // Borda de um lado só (`border-b`): o GPUI pinta a caixa inteira na cor
      // da borda, recortada à faixa do lado (`v`), sem `bw`. É a linha do
      // site (caixa sem fundo com borda num lado).
      const b = rectOf(p.b), v = rectOf(p.v);
      const near = (a, c) => Math.abs(a - c) < 0.05;
      const side = !hasBorder && JSON.stringify(p.bg) === JSON.stringify(p.bc) && [
        near(v.y, b.y) && near(v.w, b.w) && v.h <= 2 && v.h < b.h ? [v.h, 0, 0, 0] : null,
        near(v.x + v.w, b.x + b.w) && near(v.h, b.h) && v.w <= 2 && v.w < b.w ? [0, v.w, 0, 0] : null,
        near(v.y + v.h, b.y + b.h) && near(v.w, b.w) && v.h <= 2 && v.h < b.h ? [0, 0, v.h, 0] : null,
        near(v.x, b.x) && near(v.h, b.h) && v.w <= 2 && v.w < b.w ? [0, 0, 0, v.w] : null,
      ].find(Boolean);
      if (side) {
        items.push({
          type: 'quad', id: `q${qi++}`, slot: `quad#${p.o}`, rect: b, visible: v, order: p.o,
          bg: over([0, 0, 0, 0], page), bga: 0, bw: side, bc: over(p.bc, page), radius: p.r, raw: [0, 0, 0, 0], line: true,
        });
        continue;
      }
      items.push({
        type: 'quad', id: `q${qi++}`, slot: `quad#${p.o}`, rect: rectOf(p.b), visible: rectOf(p.v), order: p.o,
        bg: over(bg, page), bga: bg[3], bw: hasBorder ? p.bw : [0, 0, 0, 0], bc: hasBorder ? over(p.bc, page) : null, radius: p.r, raw: bg, line: oneSide(bg[3], hasBorder ? p.bw : [0, 0, 0, 0]),
        rawBorder: hasBorder ? p.bc : null, layoutBw: hasBorder ? p.bw : layoutOf(p.b)?.bw ?? p.bw,
      });
    } else if (p.k === 's' && p.c[3] < 0.004) {
      // Sombra de alfa 0 (a `shadow-xs` que some com o anel): invisível.
      continue;
    } else if (p.k === 's' && (() => {
      // A sombra do cartão da documentação em volta do exemplo (cobre o
      // exemplo inteiro e passa dele), como o fundo da página acima: só a
      // que fica atrás do exemplo (a sombra da gaveta, por cima dele, conta).
      const b = rectOf(p.e);
      return p.o <= own && b.x <= 0.5 && b.y <= 0.5 && b.x + b.w >= rw - 0.5 && b.y + b.h >= rh - 0.5 && (b.w > rw + 16 || b.h > rh + 16);
    })()) {
      continue;
    } else if (p.k === 's') {
      const e = rectOf(p.e), sh = rectOf(p.sh);
      const spread = p.in ? (e.w - sh.w) / 2 : (sh.w - e.w) / 2;
      const ce = center(e), cs = center(sh);
      const x = cs.x - ce.x, y = cs.y - ce.y;
      if (p.in && p.blur === 0 && Math.abs(spread) < 0.01 && (Math.abs(x) < 0.01) !== (Math.abs(y) < 0.01)) {
        // Sombra interna sem desfoque deslocada num eixo: o
        // `inset-shadow-[0_1px_…]` dos botões cheios, a linha de 1 px do lado
        // oposto ao deslocamento, dentro da caixa (como o site, acima). O
        // `before:shadow-[0_±1px_…]` dos contornos é sombra externa dos dois
        // lados e se compara como sombra.
        items.push({
          type: 'quad', id: `s${si++}`, slot: `linha#${p.o}`, rect: e, line: true,
          bg: over([0, 0, 0, 0], page), bga: 0, raw: [0, 0, 0, 0],
          bw: [Math.max(0, y), Math.max(0, -x), Math.max(0, -y), Math.max(0, x)], bc: over(p.c, page), radius: [0, 0, 0, 0],
          rawBorder: p.c,
        });
        continue;
      }
      items.push({ type: 'shadow', id: `s${si++}`, slot: `sombra#${p.o}`, rect: e, x, y, blur: p.blur, spread, inset: p.in, color: over(p.c, page), raw: p.c });
    } else if (p.k === 'g' && (p.c?.[3] ?? 1) < 0.004) {
      // Glifo de alfa 0 (`opacity-0` nos números ímpares do Slider): o GPUI
      // ainda o põe na cena; o site não mede elemento de opacidade 0.
      continue;
    } else if (p.k === 'g') {
      // A parte visível corta na margem da captura (96 px): o site mede a
      // tinta inteira de uma linha que entra na margem, então aqui também.
      const v = rectOf(p.v), M = 96, e = 0.01;
      const atMargin = Math.abs(v.x + M) < e || Math.abs(v.y + M) < e || Math.abs(v.x + v.w - rw - M) < e || Math.abs(v.y + v.h - rh - M) < e;
      glyphs.push({ v: atMargin ? rectOf(p.b) : v, o: p.o, over: hiders(p.o, v), size: p.size, font: p.font, c: p.c ?? [0, 0, 0, 1], poly: !p.c });
    } else if (p.k === 'i' && (p.c?.[3] ?? 1) < 0.004) {
      // Ícone de alfa 0 (a barra de ações escondida, `opacity-0`): invisível, como no site.
      continue;
    } else if (p.k === 'i') {
      // Ícone embutido por bytes (`__binary_svg__…`) não tem nome: o desenho
      // dele fica com os pixels.
      const file = (p.path.split(/[\\/]/).pop() ?? '').replace(/\.svg$/, '');
      const name = p.path.startsWith('__binary') ? null : file;
      // `path`: o desenho (o hash dos bytes, para os números aprovados de um
      // app: trocar o ícone muda o caminho); `visible` e `order`, o recorte e a camada.
      items.push({ type: 'icon', id: `i${ii++}`, slot: name ?? 'ícone', rect: rectOf(p.b), name, color: over(p.c ?? [0, 0, 0, 1], page), raw: p.c ?? [0, 0, 0, 1], path: p.path, visible: p.v && rectOf(p.v), order: p.o });
    } else if (p.k === 'img') {
      items.push({ type: 'image', id: `img${ii++}`, slot: 'img', rect: rectOf(p.b), visible: p.v && rectOf(p.v), order: p.o });
    }
  }
  pathItems(scene.prims, page).forEach((q, i) => items.push({ ...q, id: `p${i}` }));
  textLines(glyphs).forEach((l, i) => {
    const [family, weight] = String(l.font).split('/');
    items.push({ type: 'text', id: `t${i}`, slot: `${family} ${l.size}`, rect: l.rect, color: over(l.c, page), size: l.size, weight: Number(weight) || null, family, raw: l.c });
  });
  stackFills(items, { w: rw, h: rh }, page);
  visibleInk(items, page, 'ours', { w: rw, h: rh });
  return items;
}

/// Casa os itens do mesmo tipo pela geometria (o par de maior IoU primeiro;
/// para itens pequenos, a distância dos centros). Devolve os pares, as
/// faltas, as sobras e os casamentos ambíguos.
export function match(site, ours) {
  const pairs = [];
  const ambiguous = [];
  const used = new Set();
  const candidates = [];
  site.forEach((s, si) => ours.forEach((o, oi) => {
    if (s.type !== o.type) return;
    // Várias sombras na mesma caixa: só casa a do mesmo tipo (por dentro ou
    // por fora), a de desfoque mais perto primeiro.
    if (s.type === 'shadow' && s.inset !== o.inset) return;
    // Linha de 1 px só casa com linha.
    if (!!s.line !== !!o.line) return;
    const score = iou(s.rect, o.rect) - (s.type === 'shadow' ? Math.abs(s.blur - o.blur) * 0.01 + Math.abs(s.y - o.y) * 0.01 : 0);
    const d = Math.hypot(center(s.rect).x - center(o.rect).x, center(s.rect).y - center(o.rect).y);
    const near = d <= Math.max(3, Math.min(s.rect.w, s.rect.h) / 2);
    if (score >= 0.3 || near) candidates.push({ si, oi, score: score + (near ? 0.01 : 0) - d * 1e-4 });
  }));
  candidates.sort((a, b) => b.score - a.score);
  const siteUsed = new Set();
  for (const c of candidates) {
    if (siteUsed.has(c.si) || used.has(c.oi)) continue;
    // Empate (duas peças nossas na mesma caixa, como o polegar do Switch e
    // a sombra dele): fica a que bate em mais propriedades. Só é ambíguo se
    // as empatadas batem igual e diferem entre si.
    const ties = candidates.filter((x) => x.si === c.si && !used.has(x.oi) && c.score - x.score < 0.02);
    let best = c;
    if (ties.length > 1) {
      const cost = (x) => comparePair(site[x.si], ours[x.oi]).length;
      best = ties.reduce((a, b) => (cost(b) < cost(a) ? b : a));
      const others = ties.filter((x) => x !== best && cost(x) === cost(best) && JSON.stringify(ours[x.oi].bg ?? ours[x.oi].color) !== JSON.stringify(ours[best.oi].bg ?? ours[best.oi].color));
      if (others.length) ambiguous.push([site[c.si], ours[others[0].oi]]);
    }
    siteUsed.add(best.si); used.add(best.oi);
    pairs.push([site[best.si], ours[best.oi]]);
  }
  return {
    pairs,
    missing: site.filter((_, i) => !siteUsed.has(i)),
    extra: ours.filter((_, i) => !used.has(i)),
    ambiguous,
  };
}

/// A faixa visível de uma linha (o lado com borda).
function lineStrip(q) {
  const i = q.bw.findIndex((w) => w > 0);
  const r = q.rect, w = q.bw[i] ?? 0;
  return [{ x: r.x, y: r.y, w: r.w, h: w }, { x: r.x + r.w - w, y: r.y, w, h: r.h }, { x: r.x, y: r.y + r.h - w, w: r.w, h: w }, { x: r.x, y: r.y, w, h: r.h }][i] ?? r;
}

const rectFinding = (s, o, tol) => ['w', 'h'].some((k) => Math.abs(s.rect[k] - o.rect[k]) > tol)
  || ['x', 'y'].some((k) => Math.abs(s.rect[k] - o.rect[k]) > Math.max(tol, TOL.pos));

/// As diferenças de um par (lista de `{ rule, what, coss, ours }`).
export function comparePair(s, o) {
  const out = [];
  const push = (rule, what, coss, ours) => out.push({ rule, type: s.type, slot: s.slot, part: s.id, what, coss, ours });
  if (s.type === 'quad' && s.line) {
    // Linha: o que se vê é a faixa do lado com borda; confere o lado, a
    // largura, a cor e onde a faixa está (as pontas podem diferir 1 px
    // dentro dos cantos arredondados).
    const a = lineStrip(s), b = lineStrip(o);
    if (s.bw.some((w, i) => Math.abs(w - o.bw[i]) > TOL.border)) push('borda', 'lado ou largura da linha', s.bw.join('/'), o.bw.map(r2).join('/'));
    else if (Math.abs(a.x - b.x) > TOL.pos + 1 || Math.abs(a.y - b.y) > TOL.pos || Math.abs(a.w - b.w) > 2.5 || Math.abs(a.h - b.h) > 2.5) push('caixa', 'faixa da linha', fmtRect(a), fmtRect(b));
    if (s.bc && o.bc && colorDiff(s.bc, o.bc) > TOL.color) push('cor', 'cor da linha', fmtColor(s.bc), fmtColor(o.bc));
  } else if (s.type === 'quad' && o.path) {
    // Caminho (desenho girado): a caixa envolvente, o fundo e a cor da borda.
    // O site mede a envolvente da caixa girada (`getBoundingClientRect`, sem
    // o raio); o caminho, a do desenho, cujos cantos arredondados encolhem a
    // envolvente em até 2r(√2 − 1) por eixo. Mesmo centro; o tamanho entre
    // os dois.
    const shrink = 2 * (Math.SQRT2 - 1) * Math.max(0, ...s.radius);
    const off = ['w', 'h'].some((k) => o.rect[k] > s.rect[k] + TOL.box || o.rect[k] < s.rect[k] - shrink - TOL.box)
      || Math.abs(center(s.rect).x - center(o.rect).x) > TOL.pos || Math.abs(center(s.rect).y - center(o.rect).y) > TOL.pos;
    if (off) push('caixa', 'caixa do caminho', fmtRect(s.rect), fmtRect(o.rect));
    if (colorDiff(s.bg, o.bg) > TOL.color) push('cor', 'fundo do caminho', fmtColor(s.bg), fmtColor(o.bg));
    if (!!s.bc !== !!o.bc) push('borda', 'borda do caminho', s.bc ? 'com borda' : 'sem borda', o.bc ? 'com borda' : 'sem borda');
    else if (s.bc && colorDiff(s.bc, o.bc) > TOL.color) push('cor', 'cor da borda do caminho', fmtColor(s.bc), fmtColor(o.bc));
  } else if (s.type === 'quad' && (s.gradient || o.gradient)) {
    // Degradê: a caixa e se é degradê dos dois lados (a cor fica com os pixels).
    if (rectFinding(s, o, TOL.box)) push('caixa', 'caixa do degradê', fmtRect(s.rect), fmtRect(o.rect));
    if (!s.gradient || !o.gradient) push('cor', 'degradê só de um lado', s.gradient ? 'degradê' : 'sólido', o.gradient ? 'degradê' : 'sólido');
  } else if (s.type === 'quad') {
    if (rectFinding(s, o, TOL.box)) push('caixa', 'caixa', fmtRect(s.rect), fmtRect(o.rect));
    if (colorDiff(s.bg, o.bg) > TOL.color) push('cor', 'fundo', fmtColor(s.bg), fmtColor(o.bg));
    if (s.bw.some((w, i) => Math.abs(w - o.bw[i]) > TOL.border)) push('borda', 'larguras da borda', s.bw.join('/'), o.bw.map(r2).join('/'));
    else if (s.bc && o.bc && colorDiff(s.bc, o.bc) > TOL.color) push('cor', 'cor da borda', fmtColor(s.bc), fmtColor(o.bc));
    const sr = s.radius.map((r) => Math.min(r, s.rect.w / 2, s.rect.h / 2));
    const or = o.radius.map((r) => Math.min(r, o.rect.w / 2, o.rect.h / 2));
    if (sr.some((r, i) => Math.abs(r - or[i]) > TOL.radius)) push('raio', 'raios', sr.map(r2).join('/'), or.map(r2).join('/'));
  } else if (s.type === 'shadow') {
    for (const k of ['x', 'y', 'blur', 'spread']) {
      if (Math.abs(s[k] - o[k]) > TOL.box) push('sombra', k, r2(s[k]), r2(o[k]));
    }
    if (s.inset !== o.inset) push('sombra', 'inset', s.inset, o.inset);
    if (colorDiff(s.color, o.color) > TOL.color) push('cor', 'cor da sombra', fmtColor(s.color), fmtColor(o.color));
  } else if (s.type === 'text') {
    if (Math.abs(s.size - o.size) > 0.1) push('fonte', 'tamanho da fonte', s.size, o.size);
    // O peso não se compara direto: o GPUI dá o mesmo id a pesos diferentes da
    // fonte variável; a largura da tinta (1,5%) pega 400 → 500.
    // Emoji colorido: a cor do texto não pinta o glifo (só-emoji não tem cor a comparar).
    // Só emoji colorido (`Emoji_Presentation`, ou com o seletor U+FE0F): `©`
    // e outros símbolos monocromáticos continuam com a cor comparada (Astra).
    const onlyEmoji = /^(?:\p{Emoji_Presentation}|\p{Extended_Pictographic}\u{FE0F}|[\u{FE0F}\u{200D}\s])+$/u.test(s.text ?? '');
    if (!onlyEmoji && colorDiff(s.color, o.color) > TOL.color) push('cor', 'cor do texto', fmtColor(s.color), fmtColor(o.color));
    if (Math.abs(s.rect.x - o.rect.x) > TOL.text || Math.abs(center(s.rect).y - center(o.rect).y) > TOL.text) {
      push('texto', 'posição da tinta', fmtRect(s.rect), fmtRect(o.rect));
    }
    // Com `tabular-nums` e afins a tinta do site é medida sem o recurso (o canvas não o aplica).
    if (!s.features && Math.abs(s.rect.w - o.rect.w) > Math.max(1, s.rect.w * TOL.textWidth)) push('texto', 'largura da tinta', r2(s.rect.w), r2(o.rect.w));
  } else if (s.type === 'icon') {
    if (rectFinding(s, o, TOL.box)) push('caixa', 'caixa do ícone', fmtRect(s.rect), fmtRect(o.rect));
    if (s.name && o.name && s.name !== o.name) push('ícone', 'ícone', s.name, o.name);
    if (colorDiff(s.color, o.color) > TOL.color) push('cor', 'cor do ícone', fmtColor(s.color), fmtColor(o.color));
  } else if (s.type === 'image') {
    if (rectFinding(s, o, TOL.box)) push('caixa', 'caixa da imagem', fmtRect(s.rect), fmtRect(o.rect));
  }
  return out;
}

/// A menor caixa pintada que contém o centro de `r` (o espaço de alinhamento).
function container(items, r, filled = false) {
  const c = center(r);
  let best = null;
  for (const q of items) {
    if (q.type !== 'quad' || q.slot?.includes(':anel') || q.slot?.includes(':contorno')) continue;
    // Para a cor que se vê, só caixa com fundo: o anel do foco do nosso lado
    // (sem fundo, só borda) contém o ícone, mas não fica atrás dele.
    if (filled && !(q.bga > 0.004)) continue;
    if (c.x < q.rect.x || c.y < q.rect.y || c.x > q.rect.x + q.rect.w || c.y > q.rect.y + q.rect.h) continue;
    if (q.rect.w < r.w || q.rect.h < r.h) continue;
    if (!best || area(q.rect) < area(best.rect)) best = q;
  }
  return best;
}

/// Regra de centralização: a tinta (texto ou ícone) no espaço da caixa que
/// a contém tem o mesmo resíduo (centro da tinta − centro da caixa) nos dois
/// lados, quando as duas caixas são o mesmo par.
export function centering(pairs, siteAll, oursAll) {
  const out = [];
  const pairOf = new Map(pairs.map(([s, o]) => [s, o]));
  for (const [s, o] of pairs) {
    if (s.type !== 'text' && s.type !== 'icon') continue;
    const sc = container(siteAll, s.rect);
    const oc = container(oursAll, o.rect);
    if (!sc || !oc || pairOf.get(sc) !== oc) continue;
    const rs = { x: center(s.rect).x - center(sc.rect).x, y: center(s.rect).y - center(sc.rect).y };
    const ro = { x: center(o.rect).x - center(oc.rect).x, y: center(o.rect).y - center(oc.rect).y };
    for (const axis of ['x', 'y']) {
      // Só onde o site centra (resíduo pequeno): texto alinhado à esquerda
      // tem resíduo grande e já entra na posição da tinta.
      if (Math.abs(rs[axis]) > 2) continue;
      if (Math.abs(rs[axis] - ro[axis]) > TOL.center) {
        out.push({ rule: 'centro', type: s.type, slot: s.slot, part: s.id, what: `centralização em ${axis} na caixa ${sc.slot}`, coss: r2(rs[axis]), ours: r2(ro[axis]) });
      }
    }
  }
  return out;
}

/// Itens fora do exemplo (na margem) só contam se não estão no repouso do
/// mesmo lado.
function inRegion(item, size) {
  return !!inter(item.rect, { x: 0, y: 0, w: size.w, h: size.h });
}
const sameItem = (a, b) => a.type === b.type && iou(a.rect, b.rect) > 0.9;
export function filterMargin(items, size, rest) {
  return items.filter((i) => inRegion(i, size) || !rest || !rest.some((r) => sameItem(r, i)));
}

/// Compara uma amostra parada. `restSite`/`restOurs`: os itens do repouso
/// (para a margem). Devolve as diferenças.
export function compareSample(siteN, scene, page, restSite = null, restOurs = null) {
  const findings = [];
  const size = siteN.size;
  const [rx, ry, rw, rh] = scene.region;
  if (Math.abs(size.w - rw) > TOL.size || Math.abs(size.h - rh) > TOL.size) {
    findings.push({ rule: 'tamanho', type: 'exemplo', slot: 'exemplo', part: 'exemplo', what: 'tamanho do exemplo', coss: `${size.w}×${size.h}`, ours: `${r2(rw)}×${r2(rh)}` });
  }
  if (siteN.container && scene.container) {
    const sc = rectOf(siteN.container), oc = rectOf(scene.container);
    const rs = size.w / 2 - (sc.x + sc.w / 2);
    const ro = rw / 2 - (oc.x + oc.w / 2);
    if (Math.abs(rs - ro) > TOL.center) findings.push({ rule: 'tamanho', type: 'exemplo', slot: 'exemplo', part: 'exemplo', what: 'posição do exemplo no contêiner (x)', coss: r2(rs), ours: r2(ro) });
  }
  const site = filterMargin(siteItems(anchorFixed(siteN, shiftOf(siteN, scene), size), page), size, restSite);
  // A alça de redimensionar do `<textarea>` (`resize: vertical` do preflight)
  // o Chrome desenha fora do DOM: a sonda não a mede. A nossa (caminhos no
  // canto de baixo à direita do controle) fica com os pixels.
  const grips = site.filter((s) => s.type === 'quad' && /^textarea-control$/.test(s.slot ?? ''))
    .map((s) => ({ x: s.rect.x + s.rect.w - 16, y: s.rect.y + s.rect.h - 16, w: 16, h: 16 }));
  const ours = filterMargin(ourItems(scene, page), size, restOurs)
    .filter((o) => !o.path || !grips.some((g) => o.rect.x >= g.x && o.rect.y >= g.y && o.rect.x + o.rect.w <= g.x + g.w && o.rect.y + o.rect.h <= g.y + g.h));
  const { pairs, missing, extra, ambiguous } = match(site, ours);
  for (const [s, o] of pairs) findings.push(...comparePair(s, o));
  findings.push(...centering(pairs, site, ours));
  for (const s of missing) findings.push({ rule: 'falta', type: s.type, slot: s.slot, part: s.id, what: `${s.type} só no site`, coss: fmtRect(s.rect), ours: '—' });
  // Degradê do nosso lado sem par: só os de parada sólida se medem no site
  // (`solidStrip`); os outros (o brilho do Skeleton, as bordas da conversa)
  // ficam com a pista de pixels.
  for (const o of extra) if (!o.gradient) findings.push({ rule: 'sobra', type: o.type, slot: o.slot, part: o.id, what: `${o.type} só aqui`, coss: '—', ours: fmtRect(o.rect) });
  for (const [s, o] of ambiguous) findings.push({ rule: 'ambíguo', type: s.type, slot: s.slot, part: s.id, what: 'casamento ambíguo', coss: fmtRect(s.rect), ours: fmtRect(o.rect) });
  return { findings, site, ours, pairs };
}

/// Os valores numéricos de um item que a linha do tempo acompanha.
function track(item, mid = false) {
  // Linha: o que se vê é a faixa do lado com borda (a caixa de cada lado é
  // outra: a do `::before` no site, a da borda aqui), como em `comparePair`.
  const r = item.line ? lineStrip(item) : item.rect;
  // Caminho (desenho girado, `pathItems`): só o centro (as envolventes de
  // cada lado são outras).
  const v = mid ? { cx: r.x + r.w / 2, cy: r.y + r.h / 2 } : { x: r.x, y: r.y, w: r.w, h: r.h };
  // O centro do SVG já tem limites aprovados. A escala acrescenta largura e altura.
  if (mid && item.type === 'icon') { v.w = r.w; v.h = r.h; }
  // O lado da linha também é acompanhado (a espessura fica em w ou h).
  if (item.line) v.side = item.bw.findIndex((w) => w > 0);
  const color = item.type === 'quad' ? item.bg : item.color;
  if (color) { v.r = color[0]; v.g = color[1]; v.b = color[2]; }
  if (item.type === 'quad' && item.bc) { v.br = item.bc[0]; v.bg = item.bc[1]; v.bb = item.bc[2]; }
  return v;
}
const TRACK_TOL = { x: TOL.pos, y: TOL.pos, w: TOL.box, h: TOL.box, cx: TOL.pos, cy: TOL.pos, r: TOL.color, g: TOL.color, b: TOL.color, br: TOL.color, bg: TOL.color, bb: TOL.color };
/// Linha: folga só no comprimento (as pontas dentro dos cantos, como em
/// `comparePair`); a espessura e a posição perpendicular ficam justas, e o
/// lado tem de ser o mesmo.
/// Um campo com um número (`$0.00`, `-20`): o valor é do JavaScript, e a linha
/// do tempo do site só volta as animações de CSS. Enquanto o extrator espera as
/// atrasadas com o botão apertado, o NumberField já repetiu um passo, e o texto
/// centrado muda de largura e de começo. Só isso não se acompanha; a altura, a
/// cor, a opacidade e a presença, sim, e o valor se confere no estado final.
const numberInField = (s) => Boolean(s.field) && /\d/.test(s.slot ?? '') && !/\p{L}/u.test(s.slot);
const { x: _x, w: _w, ...NUMBER_TOL } = TRACK_TOL;
const trackTols = (s) => (numberInField(s) ? NUMBER_TOL : !s.line ? TRACK_TOL : (s.bw[0] > 0 || s.bw[2] > 0)
  ? { ...TRACK_TOL, x: TOL.pos + 1, w: 2.5, side: 0 }
  : { ...TRACK_TOL, y: TOL.pos + 1, h: 2.5, side: 0 });

/// Linha do tempo: cada amostra nossa (instante observado `obs`) contra as
/// do site em `obs ± TOL.frame`: o valor nosso de cada item casado tem de
/// estar entre o menor e o maior do site nessa janela (mais a tolerância).
export function compareTimeline(timeline, scenes, page) {
  const findings = [];
  const worst = new Map();
  const siteByT = timeline.samples.map((s) => ({ t: s.t, items: siteItems(anchorFixed(s.numbers, shiftOf(s.numbers, scenes[0]), s.numbers.size), page) }));
  // Os valores nossos de cada item do site casado, em todas as amostras: uma
  // animação que some inteira aqui (nada muda) casa só nas amostras em que o
  // site já está perto do fim, e cada uma, sozinha, passa (Astra, 01/12/2026).
  const oursById = new Map();
  const oursOf = new Map();
  for (const scene of scenes) {
    const t = scene.obs;
    const window = siteByT.filter((s) => Math.abs(s.t - t) <= TOL.frame);
    if (!window.length) continue;
    const nearest = window.reduce((a, b) => (Math.abs(b.t - t) < Math.abs(a.t - t) ? b : a));
    const ours = ourItems(scene, page);
    oursOf.set(scene, ours);
    const { pairs } = match(nearest.items, ours);
    for (const [s, o] of pairs) {
      // Item parado posto só de fundo (`numbers.mjs`): não se acompanha.
      if (s.still) continue;
      const mid = Boolean(o.path);
      const ov = track(o, mid);
      if (!oursById.has(s.id)) oursById.set(s.id, { s, mid, values: [], scenes: new Set() });
      oursById.get(s.id).values.push(ov);
      oursById.get(s.id).scenes.add(scene);
      const tols = trackTols(s);
      for (const [k, tol] of Object.entries(tols)) {
        if (ov[k] === undefined) continue;
        const values = window.map((w) => w.items.find((i) => i.id === s.id)).filter(Boolean).map((i) => track(i, mid)[k]).filter((v) => v !== undefined);
        if (!values.length) continue;
        const lo = Math.min(...values) - tol, hi = Math.max(...values) + tol;
        if (ov[k] < lo || ov[k] > hi) {
          // Uma diferença por item e propriedade: quantas amostras saíram e a pior.
          const key = `${s.id}|${k}`;
          const dev = Math.max(lo - ov[k], ov[k] - hi);
          const prev = worst.get(key);
          if (!prev) worst.set(key, { s, k, dev, t, lo: lo + tol, hi: hi - tol, v: ov[k], count: 1, first: t, last: t });
          else {
            prev.count++; prev.first = Math.min(prev.first, t); prev.last = Math.max(prev.last, t);
            if (dev > prev.dev) Object.assign(prev, { dev, t, lo: lo + tol, hi: hi - tol, v: ov[k] });
          }
        }
      }
    }
  }
  // Animação ausente: o valor anda no site (mais que 3 tolerâncias entre as
  // amostras do mesmo intervalo) e fica parado em todas as nossas amostras
  // casadas. A janela de ±1 quadro, sozinha, aceitava: o nosso valor final
  // casa com as amostras finais do site e as do começo não casam.
  const end = Math.max(...scenes.map((x) => x.obs)) + TOL.frame;
  const unmatched = new Map();
  for (const frame of siteByT) {
    if (frame.t > end) continue;
    for (const item of frame.items) {
      if (item.still || oursById.has(item.id)) continue;
      if (!unmatched.has(item.id)) unmatched.set(item.id, []);
      unmatched.get(item.id).push(item);
    }
  }
  for (const items of unmatched.values()) {
    const first = items[0];
    for (const [k, tol] of Object.entries(trackTols(first))) {
      const values = items.map((item) => track(item, false)[k]).filter(Number.isFinite);
      if (values.length && Math.max(...values) - Math.min(...values) > 3 * tol) {
        findings.push({ rule: 'animação', type: first.type, slot: first.slot, part: first.id,
          property: k + ' sem par', what: k + ': animação obrigatória sem par',
          coss: 'presente', ours: 'ausente' });
      }
    }
  }
  for (const { s, mid, values: paired, scenes: seen } of oursById.values()) {
    const site = siteByT.filter((x) => x.t <= end).map((x) => x.items.find((i) => i.id === s.id)).filter(Boolean).map((i) => track(i, mid));
    if (site.length < 2) continue;
    const tols = trackTols(s);
    // Amostras sem par: o site estava longe do nosso item (a animação que
    // falta inteira só casa no fim). Se o mesmo item nosso está lá, parado
    // no mesmo lugar (todos os valores dentro da tolerância), ele conta como
    // parado nessa amostra; faltar par não absolve (Astra, 01/12/2026: uma
    // imagem de 8 px indo de 0 a 96 px no site e parada em 96 aqui passava).
    // Um item que some ou muda nas amostras sem par (a linha do "Show more"
    // recortada pela caixa que cresce: `v` parcial, sem par nas primeiras)
    // mudou: continua fora desta regra.
    const ref = paired[paired.length - 1];
    const same = (v) => Object.entries(tols).every(([k, tol]) => ref[k] === undefined || (v[k] !== undefined && Math.abs(v[k] - ref[k]) <= tol));
    let values = paired;
    for (const sc of scenes) {
      if (seen.has(sc) || !values) continue;
      const ours = oursOf.get(sc) ?? ourItems(sc, page);
      const hit = ours.find((i) => i.type === s.type && !!i.line === !!s.line && Boolean(i.path) === mid && same(track(i, mid)));
      values = hit ? [...values, track(hit, mid)] : null;
    }
    if (!values) continue;
    for (const [k, tol] of Object.entries(tols)) {
      if (k === 'side') continue;
      const sv = site.map((v) => v[k]).filter((v) => v !== undefined);
      const ov = values.map((v) => v[k]).filter((v) => v !== undefined);
      if (sv.length < 2 || !ov.length) continue;
      // Parado é parado em todas as nossas amostras.
      if (ov.length < scenes.length) continue;
      const span = (list) => Math.max(...list) - Math.min(...list);
      if (span(sv) > 3 * tol && span(ov) <= tol && !worst.has(`${s.id}|${k}`)) {
        findings.push({
          rule: 'animação', type: s.type, slot: s.slot, part: s.id, property: `${k} parado`, limit: [span(sv)],
          what: `${k} fora: anima no site e fica parado aqui (${paired.length} de ${scenes.length} amostras casadas)`,
          coss: `${r2(Math.min(...sv))}…${r2(Math.max(...sv))}`, ours: r2(ov[0]),
        });
      }
    }
  }
  for (const w of worst.values()) {
    findings.push({
      rule: 'animação', type: w.s.type, slot: w.s.slot, part: w.s.id, property: w.k, limit: [r2(w.dev), w.count],
      what: `${w.k} fora em ${w.count} de ${scenes.length} amostras (${Math.round(w.first)}–${Math.round(w.last)} ms; pior em ${Math.round(w.t)} ms)`,
      coss: `${r2(w.lo)}…${r2(w.hi)}`, ours: r2(w.v),
    });
  }
  return findings;
}

/// As caixas de layout da cena (`painted::layout_box`) que não têm quad
/// pintado na mesma caixa: contêineres sem fundo (a lei do design mede o
/// recuo contra eles) e a borda transparente deles.
export function ourFrames(scene) {
  const painted = scene.prims.filter((p) => p.k === 'q');
  return scene.prims.filter((p) => p.k === 'l' && !painted.some((q) => q.b.every((v, i) => Math.abs(v - p.b[i]) < 0.01)))
    .map((p, i) => ({ type: 'frame', id: `l${i}`, slot: 'layout', rect: rectOf(p.b), layer: p.m, bw: [0, 0, 0, 0], layoutBw: p.bw, radius: [0, 0, 0, 0], bga: 0 }));
}
