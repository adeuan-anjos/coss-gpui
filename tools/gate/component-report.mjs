// O relatório do teste de um componente (`component.mjs`): agrupa as
// diferenças pela caixa que as causa e aponta, para cada uma, o trecho do
// código que desenha a peça (candidato à causa).
//
// Agrupar: numa mesma amostra (trecho, estado, tema), uma caixa com tamanho
// diferente é a raiz; as peças dentro dela, abaixo ou à direita, que só
// andaram o quanto a caixa explica (o deslocamento dela, o crescimento dela
// ou a metade dele), e a animação da própria caixa ou das filhas viram
// detalhe dela. A mesma raiz em outros estados e temas vira uma linha só.
//
// Candidatos à causa (nesta ordem):
// 1. uma constante com o valor da diferença num arquivo que o dono usa
//    (`GUTTER = 10` na Scroll Area), o uso dela numa linha da mesma
//    propriedade (`pr(px(GUTTER))`) e a linha do dono que liga esse uso
//    (`.scrollbar_gutter(true)`, pela palavra em comum);
// 2. um número com o valor da diferença numa linha da mesma propriedade,
//    no trecho do dono que desenha a peça;
// 3. as linhas da mesma propriedade nesse trecho.
import { existsSync, readFileSync } from 'node:fs';
import { join } from 'node:path';

const num = (s) => {
  const m = /-?\d+(?:\.\d+)?/.exec(String(s ?? ''));
  return m ? Number(m[0]) : null;
};
export function parseRect(s) {
  const m = /^\s*(-?[\d.]+),(-?[\d.]+) (-?[\d.]+)×(-?[\d.]+)\s*$/.exec(String(s ?? ''));
  return m ? { x: +m[1], y: +m[2], w: +m[3], h: +m[4] } : null;
}
const r2 = (v) => Math.round(v * 100) / 100;
const signed = (v) => (v > 0 ? '+' : '') + r2(v);

/// A diferença de um achado: caixa (`dx dy dw dh`) ou um valor (`d`), e a
/// propriedade (`w`, `h`, `x`, `y`, `raio`, ...).
export function delta(f) {
  const a = parseRect(f.coss), b = parseRect(f.ours);
  if (a && b) return { rect: true, a, b, dx: b.x - a.x, dy: b.y - a.y, dw: b.w - a.w, dh: b.h - a.h };
  if (f.rule === 'animação') {
    const prop = /^(\w+) fora/.exec(f.what)?.[1] ?? 'valor';
    const c = num(f.coss), o = num(f.ours);
    return { rect: false, prop, d: c != null && o != null ? o - c : null };
  }
  const c = num(f.coss), o = num(f.ours);
  return { rect: false, prop: f.rule, d: c != null && o != null ? o - c : null };
}

const near = (v, list, tol = 1.5) => list.some((x) => Math.abs(v - x) <= tol);
const inside = (a, r, tol = 2) => a.x >= r.x - tol && a.y >= r.y - tol && a.x + a.w <= r.x + r.w + tol && a.y + a.h <= r.y + r.h + tol;
// Filha (`/`), pseudo (`::before`), sombra (`:shadow0`), ocorrência (`#1`, `~1`).
const descends = (part, root) => part === root || /^[/:#~]/.test(part.slice(root.length)) && part.startsWith(root);

/// A raiz explica o achado (empurrado pela caixa, ou a animação dela).
function explains(root, f) {
  const R = root.delta;
  if (descends(f.part ?? '', root.part ?? '') && f.rule === 'animação') return true;
  const D = f.delta;
  if (!D.rect) return false;
  // Uma peça que também mudou de tamanho é raiz própria, salvo o pseudo da
  // caixa (`::before`) com o mesmo crescimento.
  const pseudo = (f.part ?? '').startsWith((root.part ?? '') + '::');
  if ((Math.abs(D.dw) > 1.5 || Math.abs(D.dh) > 1.5) && !(pseudo && near(D.dw, [R.dw]) && near(D.dh, [R.dh]))) return false;
  const xs = [0, R.dx, R.dx + R.dw, R.dx + R.dw / 2];
  const ys = [0, R.dy, R.dy + R.dh, R.dy + R.dh / 2];
  if (!near(D.dx, xs) || !near(D.dy, ys)) return false;
  if (Math.abs(D.dx) < 0.75 && Math.abs(D.dy) < 0.75 && !pseudo) return false;
  const a = D.a, r = R.a;
  const below = a.y >= r.y + r.h - 1 && near(D.dy, [R.dy + R.dh]);
  const right = a.x >= r.x + r.w - 1 && near(D.dx, [R.dx + R.dw]);
  return inside(a, r) || below || right || pseudo;
}

/// Agrupa os achados: `[{ root, pushed: [...], where: ['estado · tema', ...] }]`.
export function groupFindings(findings) {
  const buckets = new Map();
  for (const f of findings) {
    f.delta = delta(f);
    const k = `${f.region}|${f.state}|${f.theme}`;
    if (!buckets.has(k)) buckets.set(k, []);
    buckets.get(k).push(f);
  }
  const groups = new Map();
  for (const list of buckets.values()) {
    const roots = list.filter((f) => f.delta.rect && f.rule !== 'animação' && (Math.abs(f.delta.dw) > 1 || Math.abs(f.delta.dh) > 1))
      .sort((a, b) => b.delta.a.w * b.delta.a.h - a.delta.a.w * a.delta.a.h);
    const owned = new Map(roots.map((r) => [r, []]));
    const loose = [];
    for (const f of list) {
      if (owned.has(f)) continue;
      const r = roots.find((x) => explains(x, f));
      if (r) owned.get(r).push(f); else loose.push(f);
    }
    for (const [root, pushed] of [...owned, ...loose.map((f) => [f, []])]) {
      const sig = [root.known ? 'k' : 'n', root.region, root.part, root.what, root.coss, root.ours].join('|');
      if (!groups.has(sig)) groups.set(sig, { root, pushed, where: [] });
      else groups.get(sig).pushed.push(...pushed.filter((p) => !p.known));
      groups.get(sig).where.push(`${root.state} · ${root.theme}`);
    }
  }
  const size = (g) => (g.root.delta.rect ? Math.max(Math.abs(g.root.delta.dw), Math.abs(g.root.delta.dh), Math.abs(g.root.delta.dx), Math.abs(g.root.delta.dy)) : Math.abs(g.root.delta.d ?? 0));
  // Novas antes das conhecidas; dentro, as que empurram mais peças e as maiores primeiro.
  return [...groups.values()].sort((a, b) => (a.root.known - b.root.known) || (b.pushed.length - a.pushed.length) || (size(b) - size(a)));
}

// ---- candidatos à causa ---------------------------------------------------

const PROP = {
  w: /\.(w|min_w|max_w|w_full|size|size_full|px|pl|pr|p|gap|gap_x|content_padding|scrollbar_gutter)\(|width/,
  h: /\.(h|min_h|max_h|max_height|h_full|size|size_full|py|pt|pb|p|gap|gap_y|line_height|content_padding)\(|height/,
  x: /\.(left|right|ml|mr|mx|px|pl|pr|p|justify_\w+|items_\w+)\(|align|side_offset|offset/,
  y: /\.(top|bottom|mt|mb|my|py|pt|pb|p|items_\w+)\(|align|side_offset|offset/,
  raio: /rounded|radius|corner/, borda: /border/, fonte: /text_(xs|sm|base|lg|xl|\dxl)|font|line_height/,
  sombra: /shadow/, cor: /theme\.|rgb|hsla|with_alpha|color/, centro: /items_center|justify_center|align|center/,
  // Contratos das extensões: o respiro (padding, gap, margem) e qualquer medida.
  respiro: /\.(p|px|py|pl|pr|pt|pb|gap|gap_x|gap_y|m|mx|my|ml|mr|mt|mb)\(|INSET|GAP/, medida: /px\(|size|\.(w|h)\(/,
};

/// A propriedade de uma violação de contrato pelo texto da regra.
export function contractProp(text) {
  if (/respiro|distância|a \d+ px|centrad|mesma altura/.test(text)) return 'respiro';
  if (/raio|canto/.test(text)) return 'raio';
  return 'medida';
}
const COMMON = new Set(['this', 'self', 'when', 'theme', 'window', 'some', 'none', 'true', 'false', 'into', 'clone', 'options', 'unwrap_or', 'max', 'min', 'child', 'children']);
const isCode = (line) => !/^\s*(\/\/|\*|\/\*|(pub(\([a-z]+\))?\s+)?use\s)/.test(line);
const PASCAL = (slot) => slot.split('-').map((w) => w[0].toUpperCase() + w.slice(1)).join('');

/// O arquivo do dono de uma peça pelo nome dela (`menu-popup` → `src/menu.rs`;
/// `chat-message-bubble` → `src/chat/chat_message_bubble.rs`).
export function slotFile(root, slot) {
  const parts = String(slot ?? '').replace(/::.*$/, '').split('-').filter(Boolean);
  for (let i = parts.length; i >= 1; i--) {
    const name = parts.slice(0, i).join('_');
    for (const dir of ['src', 'src/chat']) if (existsSync(join(root, dir, name + '.rs'))) return `${dir}/${name}.rs`;
  }
  return null;
}

const files = new Map();
function lines(root, file) {
  if (!files.has(file)) files.set(file, readFileSync(join(root, file), 'utf8').split(/\r?\n/));
  return files.get(file);
}

/// O trecho do dono que desenha a peça: do primeiro lugar que a cita
/// (`MenuPopup`, a parte do `probe`) até o fim daquele item; sem citação,
/// o arquivo inteiro.
function window(root, file, slot, kind) {
  const ls = lines(root, file);
  const names = [slot && PASCAL(slot), kind && `"${kind}"`].filter(Boolean);
  const ranges = [];
  for (const [i, l] of ls.entries()) {
    if (!names.some((n) => l.includes(n))) continue;
    // Até o fim do item em que a citação está (ou que ela documenta): o
    // próximo item no nível do arquivo depois do cabeçalho dele.
    const top = /^(pub(\([a-z]+\))? )?(fn|struct|impl|enum|mod)\b/;
    let end = i;
    while (end < ls.length && end < i + 6 && !top.test(ls[end])) end++;
    end++;
    while (end < ls.length && end < i + 260 && !top.test(ls[end])) end++;
    ranges.push([i, end]);
  }
  return ranges.length ? ranges : [[0, ls.length]];
}
const inRanges = (i, ranges) => ranges.some(([a, b]) => i >= a && i < b);

const LITERAL = /(?:px\(\s*|[-+*]\s*|\(\s*)(\d+(?:\.\d+)?)\.?(?!\d)/g;
/// O número bate com a diferença: valor de pelo menos 1 px, a 0,3 px ou 4%.
const same = (c, v) => c >= 1 && Math.abs(c - Math.abs(v)) <= Math.max(0.3, Math.abs(v) * 0.04);
const matchesValue = (line, v) => {
  for (const m of line.matchAll(LITERAL)) if (same(Number(m[1]), v)) return true;
  return false;
};

/// Os candidatos de um achado: `[{ file, line, text, why }]`, no máximo `max`.
/// `changed`: as linhas mudadas desde o último commit (`Map` arquivo → `Set`
/// de linhas, base 1); uma delas que mexe na propriedade vem primeiro.
/// `type`: o componente testado (`ChatVoice`), cujo trecho também conta.
export function candidates({ root, closure, owner, finding, kind = null, type = null, changed = new Map(), max = 4 }) {
  const D = finding.delta ?? delta(finding);
  const file = slotFile(root, finding.slot) ?? owner;
  if (!file) return [];
  const ranges = window(root, file, finding.slot, kind);
  if (type) ranges.push(...window(root, file, type.replace(/([a-z0-9])([A-Z])/g, '$1-$2').toLowerCase(), null).filter((r) => r[0] > 0 || r[1] < lines(root, file).length));
  // As dimensões a explicar: o tamanho primeiro; a posição só se não for
  // consequência dele (metade ou todo o crescimento).
  const dims = [];
  if (D.rect) {
    if (Math.abs(D.dw) >= 1) dims.push(['w', D.dw]);
    if (Math.abs(D.dh) >= 1) dims.push(['h', D.dh]);
    if (Math.abs(D.dx) >= 1 && !near(D.dx, [-D.dw / 2, -D.dw, D.dw / 2], 1)) dims.push(['x', D.dx]);
    if (Math.abs(D.dy) >= 1 && !near(D.dy, [-D.dh / 2, -D.dh, D.dh / 2], 1)) dims.push(['y', D.dy]);
  } else dims.push([D.prop in PROP ? D.prop : (finding.rule in PROP ? finding.rule : 'cor'), D.d]);
  const out = [];
  const seen = new Set();
  const add = (f, i, why, score) => {
    const key = `${f}:${i}`;
    if (seen.has(key)) return;
    seen.add(key);
    out.push({ file: f, line: i + 1, text: lines(root, f)[i].trim(), why, score });
  };
  const own = lines(root, file);
  const deps = [file, ...[...closure([file])].filter((f) => f !== file && f.startsWith('src/'))];
  for (const [dim, v] of dims) {
    const prop = PROP[dim] ?? PROP.cor;
    const label = v == null ? dim : `${dim} ${signed(v)}`;
    // 0. Uma linha mudada desde o último commit que mexe na propriedade.
    for (const dep of deps) {
      for (const n of changed.get(dep) ?? []) {
        const l = lines(root, dep)[n - 1];
        if (l != null && isCode(l) && prop.test(l)) add(dep, n - 1, `mudou desde o último commit e mexe em ${dim}${v != null && matchesValue(l, v) ? ` com o valor da diferença (${label})` : ` (${label})`}`, v != null && matchesValue(l, v) ? 120 : 95);
      }
    }
    if (v != null && Math.abs(v) >= 1) {
      // 1. Constante com o valor, o uso dela na propriedade e o que a liga no dono.
      for (const dep of deps) {
        const ls = lines(root, dep);
        for (const [ci, l] of ls.entries()) {
          const m = /^\s*(?:pub(?:\([a-z]+\))?\s+)?const\s+([A-Z_][A-Z0-9_]*)\s*:\s*f32\s*=\s*(-?[\d.]+)/.exec(l);
          if (!m || !same(Number(m[2]), v)) continue;
          const uses = ls.map((u, ui) => [u, ui]).filter(([u, ui]) => ui !== ci && isCode(u) && new RegExp(`\\b${m[1]}\\b`).test(u) && prop.test(u));
          if (!uses.length) continue;
          for (const [u, ui] of uses.slice(0, 1)) {
            const words = [...u.matchAll(/\b([a-z][a-z0-9]*(?:_[a-z0-9]+)*)\b/g)].map((x) => x[1]).filter((w) => w.length >= 4 && !COMMON.has(w));
            const pieces = new Set(words.flatMap((w) => w.split('_')).filter((w) => w.length >= 5 && !COMMON.has(w)));
            // A palavra mais rara no trecho decide (`gutter`, não `overflow`).
            const hits = [...pieces].map((p) => own.map((o, oi) => oi).filter((oi) => inRanges(oi, ranges) && isCode(own[oi]) && new RegExp(`\\.\\w*${p}\\w*\\(`).test(own[oi])))
              .filter((h) => h.length).sort((a, b) => a.length - b.length);
            const link = hits.length ? hits[0][0] : -1;
            if (link >= 0) add(file, link, `liga ${m[1]} = ${m[2]} (${dep}:${ci + 1}), que entra em ${dep}:${ui + 1} — bate com ${label}`, 100);
            if (dep === file) add(dep, ui, `usa ${m[1]} = ${m[2]} — bate com ${label}`, 90);
            else add(dep, ui, `${m[1]} = ${m[2]} (${dep}:${ci + 1}) entra aqui — bate com ${label}`, link >= 0 ? 80 : 60);
          }
        }
      }
      // 2. Número com o valor numa linha da propriedade, no trecho da peça.
      for (const [i, l] of own.entries()) {
        if (inRanges(i, ranges) && isCode(l) && prop.test(l) && matchesValue(l, v)) add(file, i, `${dim}: número igual à diferença (${label})`, 70);
      }
    }
    // 3. As linhas da propriedade no trecho da peça.
    let n = 0;
    for (const [i, l] of own.entries()) {
      if (n >= 2) break;
      if (inRanges(i, ranges) && isCode(l) && prop.test(l)) { add(file, i, `${dim}: linha que define a propriedade no trecho da peça`, 30); n++; }
    }
  }
  out.sort((a, b) => b.score - a.score);
  // Com uma suspeita forte (linha mudada, constante ligada, número igual),
  // as fracas (constante de outro arquivo sem ligação) só fariam ruído.
  const best = out[0]?.score ?? 0;
  return out.filter((c) => best < 90 || c.score >= 70 || c.score === 30).slice(0, max);
}

export { signed, r2 };
