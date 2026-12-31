// Controles do comparador numérico e da lei do design: casos sintéticos que
// têm de reprovar (e o par deles que tem de passar). Cada caso veio de um
// achado da revisão adversária (Astra, 01/12/2026) que o comparador deixava
// passar; o portão (`tools/gate/gate.ps1`) roda este arquivo antes da
// comparação, e uma regressão no comparador reprova ali.
//
//   node tools/parity/selftest.mjs
import { anchorFixed, compareSample, compareTimeline } from './numbers-compare.mjs';
import { designRules } from './design-rules.mjs';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { sameResult, toolsProof } from './numbers-extract.mjs';
import { frameReader } from './docs-server.mjs';
import { inspectPixels, differenceSheet } from './pixel-diff.mjs';
import { compareState, cropAround } from './compare-state.mjs';
import { readPng } from './png.mjs';
import { rustCode } from '../gate/graph.mjs';
import { Occurrences, numericOccurrence, pixelOccurrence } from '../gate/occurrences.mjs';

const page = [255, 255, 255, 1];
const site = (t, numbers) => ({ t, numbers: { size: { w: 200, h: 120 }, boxes: [], texts: [], icons: [], images: [], ...numbers } });
const scene = (obs, prims) => ({ name: `x~tl@${obs}`, obs, region: [0, 0, 200, 120], prims });
const times = [0, 16, 32, 48, 64];
const cases = [];
const check = (name, findings, expectFail) => cases.push({ name, ok: expectFail ? findings.length > 0 : findings.length === 0, findings, expectFail });

// (1) Animação inteira ausente: a imagem de 8 px anda de 0 a 96 px no site e
// fica parada em 96 aqui. As primeiras amostras não casam (longe demais).
{
  const timeline = { samples: times.map((t, i) => site(t, { images: [{ path: '/img', rect: [i * 24, 10, 8, 8] }] })) };
  const still = times.map((t) => scene(t, [{ k: 'img', b: [96, 10, 8, 8], v: [96, 10, 8, 8], o: 1 }]));
  const moving = times.map((t, i) => scene(t, [{ k: 'img', b: [i * 24, 10, 8, 8], v: [i * 24, 10, 8, 8], o: 1 }]));
  check('animação ausente (imagem parada na posição final) reprova', compareTimeline(timeline, still, page), true);
  check('a mesma animação presente passa', compareTimeline(timeline, moving, page), false);
}

// (2) Escala de ícone SVG: cresce de 8 a 16 px no site mantendo o centro; aqui
// fica em 16 px. O centro é o mesmo; só o tamanho denuncia.
{
  const box = (s) => [50 - s / 2, 50 - s / 2, s, s];
  const sizes = [8, 10, 12, 14, 16];
  const timeline = { samples: times.map((t, i) => site(t, { icons: [{ path: '/svg', name: 'x', rect: box(sizes[i]), color: [0, 0, 0, 1] }] })) };
  const icon = (s) => ({ k: 'i', b: box(s), v: box(s), c: [0, 0, 0, 1], path: 'assets/icons/x.svg', o: 1 });
  check('escala do ícone ausente reprova', compareTimeline(timeline, times.map((t) => scene(t, [icon(16)])), page), true);
  check('a mesma escala presente passa', compareTimeline(timeline, times.map((t, i) => scene(t, [icon(sizes[i])])), page), false);
}

// (3) Lei do design: dois quads a 13 px (fora da escala) dão achado; um
// contêiner de layout sem fundo sobre um só deles não pode apagar o achado
// (Astra). O caso legítimo (o Item do Zapzap: contêiner com borda
// transparente de 1 px e o avatar a 1 + 12 px da lista) continua sem achado.
{
  const quad = (b, bg = [0, 0, 0, 1]) => ({ k: 'q', b, v: b, o: 1, bg, bw: [0, 0, 0, 0], bc: [0, 0, 0, 0], r: [0, 0, 0, 0] });
  const layout = (b, bw = [0, 0, 0, 0]) => ({ k: 'l', b, v: b, o: 1, bw });
  const palette = { colors: [[0, 0, 0, 1], [255, 255, 255, 1]], radii: [] };
  const run = (prims) => designRules({ name: 'x', region: [0, 0, 200, 120], prims }, page, palette).filter((f) => f.rule === 'espaço');
  const pair = [quad([10, 10, 40, 40]), quad([63, 10, 40, 40])];
  check('13 px entre dois quads reprova', run(pair), true);
  const row = (m) => ({ ...layout([10, 4, 40, 52]), m });
  check('contêiner de layout sobre um só dos quads não apaga os 13 px', run([...pair, layout([10, 4, 40, 52])]), true);
  // O véu de um modal (translúcido, da janela inteira) entre os dois: a linha
  // de trás não é vizinha do painel, mas a da mesma camada continua sendo.
  const veil = { ...quad([0, 0, 200, 120], [0, 0, 0, 0.3]), o: 2 };
  const panel = { ...quad([63, 10, 40, 40]), o: 3 };
  check('a linha atrás de um modal não é vizinha do painel dele', run([row(0), veil, panel]), false);
  check('na mesma camada do painel, os 13 px reprovam', run([row(1), veil, panel]), true);
  const list = quad([0, 0, 200, 120], [255, 255, 255, 1]);
  const items = [layout([0, 0, 200, 48], [1, 1, 1, 1]), quad([13, 9, 32, 32]), layout([0, 48, 200, 48], [1, 1, 1, 1]), quad([13, 57, 32, 32])];
  check('Item com borda transparente de 1 px (recuo 1 + 12) passa', run([list, ...items]), false);
  check('sem a caixa de layout, o mesmo recuo (13) reprova', run([list, items[1], items[3]]), true);
}

// Uma mancha substitui outra dentro do mesmo exemplo, mantendo o total.
{
  const context = { page:'avatar', region:'avatar-group', theme:'dark', state:'rest', reference:'fixture-png' };
  const old = pixelOccurrence(context, {kind:'diferente', box:{x0:1,y0:1,x1:4,y1:4},error:10});
  const other = pixelOccurrence(context, {kind:'diferente', box:{x0:8,y0:1,x1:11,y1:4},error:10});
  const ledger = () => new Occurrences([{...old, reason:'controle'}]);
  const moved = ledger();
  if (moved.take(other).status !== 'nova' || moved.pending.size !== 1 ||
      ledger().take(old).status !== 'conhecida' ||
      ledger().take({...old,limit:[11]}).status !== 'piorou' ||
      ledger().take({...old,limit:[9]}).status !== 'conhecida') throw Error('Regressão na base por ocorrência');
  console.log('ok    mesma contagem: uma resolvida e uma nova reprovam; piora reprova');
}

// O mesmo desvio escrito como .5 ou 0.5 precisa manter o limite de meio pixel.
{
  const context = {page:'menu',region:'hero',theme:'dark',state:'rest',reference:'fixture'};
  const observed = (ours) => numericOccurrence(context, {part:'popup',rule:'caixa',what:'x',coss:'0',ours});
  const ledger = new Occurrences([{...observed('.5'), reason:'controle'}]);
  if (ledger.take(observed('5')).status !== 'piorou') throw Error('Limite decimal incorreto');
}

// Palavras em exemplos e comentários não invalidam páginas independentes.
// Uma URL ou aspas no texto não podem esconder o uso real logo depois.
{
  const rust = [
    'fn exemplo<\'a>() { let a = "https://example.com/Space"; Switch::new();',
    'let b = r##"Item "Dialog" Space"##; /* Space /* Dialog */ Item */',
    'let c = \'"\'; Popover::new(); // Space',
    'Button::new(); }',
  ].join('\n');
  const code = rustCode(rust);
  if (/Space|Dialog|Item/.test(code) || !['Switch', 'Button', 'Popover'].every(name => code.includes(name + '::new'))) {
    throw Error('Dependência real perdida ou texto contado como código Rust');
  }
  console.log('ok    seletor distingue texto de referências Rust');
}

// O corpo binário pode conter quebras de linha ou sequências UTF-8 inválidas.
{
  const events = [];
  const receive = frameReader(event => events.push(event));
  const raw = Buffer.from([0, 10, 13, 255, 240, 1, 2, 3]);
  const packet = Buffer.concat([Buffer.from('ready\nrgba 2880 1800 2 4 2 1 botão\n'), raw, Buffer.from('done\n')]);
  for (const byte of packet) receive(Buffer.of(byte));
  assert.equal(events[0], 'ready');
  assert.equal(events[1].name, 'botão');
  assert.deepEqual(events[1].data, raw);
  assert.equal(events[2], 'done');
  assert.throws(() => receive(Buffer.from('rgba 2880 1800 0 0 0 2 erro\n')));
  const none = { left: 0, top: 0, right: 0, bottom: 0 };
  const box = { x: 1, y: 2, width: 1, height: 0.5 };
  assert.deepEqual([...cropAround(events[1], box, none).data], [...raw]);
  assert.throws(() => cropAround(events[1], { ...box, x: 0 }, none));
  console.log('ok    RGBA em fragmentos, canal alfa, origem física e dimensões');
}

// A referência permanece intacta. O segundo lado é alterado só na memória.
{
  const chromePath = fileURLToPath(new URL('./pixels/button-dark/hero-rest.png', import.meta.url));
  const web = readPng(chromePath);
  const data = web.data.slice();
  const image = { ...web, data };
  assert.equal(inspectPixels(web, image).changed, 0);
  for (const channel of [0, 1, 2, 3]) {
    data[channel] ^= 1;
    const diff = inspectPixels(web, image);
    assert.equal(diff.changed, 1);
    assert.equal(diff.maxDelta, 1);
    assert.equal(diff.first.x, 0);
    assert.equal(diff.first.y, 0);
    const panel = differenceSheet(web, image);
    assert.ok(panel.data[3 * (web.width + 8) * 4 + channel % 3] > 0);
    data[channel] ^= 1;
  }
  const probe = { x: 96, y: 96, width: 70, height: 32 };
  const margin = { left: 96, top: 96, right: 96, bottom: 96 };
  const job = { chromePath, image, probe, rect: probe, docsWidth: web.width / 2,
    docsMargins: margin, shotM: margin, only: ['diferente', 'a mais', 'superfície', 'detalhe fraco'] };
  assert.equal(compareState(job).findings.length, 0);
  // O mesmo fundo nos dois lados, mas apenas o GPUI mudou desde o repouso.
  const previous = { ...web, data: web.data.slice() };
  previous.data[0] ^= 255;
  const popup = { ...job, rest: { chromePath, image: previous, shotM: margin } };
  assert.equal(compareState(popup).pixels.changed, 0);
  data[0] ^= 1;
  assert.equal(compareState(popup).pixels.changed, 1);
  data[0] ^= 1;
  console.log('ok    popup detectado de um só lado compara a cor real dos dois fundos');
  for (let y = 205; y < 217; y++) for (let x = 202; x < 212; x++) {
    data.set([0, 0, 0, 255], (y * web.width + x) * 4);
  }
  const result = compareState(job);
  assert.equal(result.pixels.changed, 120);
  assert.deepEqual(result.pixels.block?.box, { x0: 202, y0: 205, x1: 211, y1: 216 });
  assert.ok(result.findings.length, 'Bloco preto de 10 × 12 px não detectado no botão');
  assert.equal(inspectPixels(image, web).block?.error, result.pixels.block.error);
  const maskOnly = inspectPixels(web, image, web, web);
  assert.equal(maskOnly.block, null);
  assert.equal(maskOnly.changed, 120);
  data[(205 * web.width + 202) * 4] = 1;
  const irregular = inspectPixels(web, image);
  assert.equal(irregular.block, null);
  assert.equal(irregular.changed, 120);
  console.log('ok    RGBA igual, um nível por canal e bloco de 10 × 12 px no botão');
}

// O que é `fixed` no site: o Dialog se mede na janela (é deslocado); a lista
// do Select, num `positioner`, segue o gatilho (fica onde está). O defeito
// contrário, tratar tudo como da lista, também tem de aparecer.
{
  const at = (path) => {
    const n = { size: { w: 256, h: 32 }, boxes: [{ path, rect: [10, 5, 100, 40], fixed: true }], texts: [], icons: [{ path: `${path}/svg`, rect: [12, 8, 16, 16], fixed: true }], images: [] };
    const moved = anchorFixed(n, { x: 8, y: 0 }, n.size);
    return [moved.boxes[0].rect, moved.icons[0].rect].map((r) => (Array.isArray(r) ? r[0] : r.x));
  };
  assert.deepEqual(at('/portal/div/dialog-viewport/dialog-popup'), [18, 20]);
  assert.deepEqual(at('/portal/div/select-positioner/select-popup/div'), [10, 12]);
  assert.deepEqual(at('/portal/div/select-positioner'), [10, 12]);
  // Longe do exemplo, os dois saem da medida.
  const far = { size: { w: 256, h: 32 }, boxes: [{ path: '/portal/div/select-positioner/x', rect: [10, 300, 100, 28], fixed: true }], texts: [], icons: [], images: [] };
  assert.equal(anchorFixed(far, { x: 8, y: 0 }, far.size).boxes.length, 0);
  console.log('ok    fixo na janela é deslocado, e num positioner segue o gatilho');
}

// O texto do gatilho sob a lista do Select, igual ao da opção que o cobre: são
// dois. Sem a opção, falta um; sem a lista opaca entre eles, um só não basta.
{
  const ink = [13, 10, 40, 12];
  const text = (path) => ({ path, text: 'Vite', ink, line: [12, 6, 42, 20], baseline: 20, color: [0, 0, 0, 1], opacity: 1, font: { family: 'Cal Sans', size: 14, weight: 400 } });
  const list = { path: '/list', slot: 'list', rect: [0, 0, 120, 60], bg: [255, 255, 255, 1], border: [0, 0, 0, 0], borderColor: [[0, 0, 0, 0], [0, 0, 0, 0], [0, 0, 0, 0], [0, 0, 0, 0]], radius: [0, 0, 0, 0], shadows: [], opacity: 1 };
  const web = { size: { w: 200, h: 120 }, boxes: [list], texts: [text('/trigger#0'), text('/list/item#1')], icons: [], images: [] };
  const glyph = (o) => ({ k: 'g', b: ink, v: ink, o, size: 14, font: 'Cal Sans/400', c: [0, 0, 0, 1] });
  const cover = { k: 'q', b: [0, 0, 120, 60], v: [0, 0, 120, 60], o: 2, bg: [255, 255, 255, 1], bw: [0, 0, 0, 0], bc: [0, 0, 0, 0], r: [0, 0, 0, 0] };
  const run = (prims) => compareSample(web, { region: [0, 0, 200, 120], prims }, page).findings.filter((f) => f.type === 'text');
  check('texto coberto e o que o cobre, iguais, são dois', run([glyph(1), cover, glyph(3)]), false);
  const half = { ...cover, b: [30, 0, 90, 60], v: [30, 0, 90, 60] };
  const part = (x) => ({ ...glyph(1), b: [x, 10, 20, 12], v: [x, 10, 20, 12] });
  const one = compareSample({ ...web, boxes: [], texts: [text('/time#0')] }, { region: [0, 0, 200, 120], prims: [part(13), part(33), half] }, page);
  check('texto coberto só em parte continua um só', one.findings.filter((f) => f.type === 'text'), false);
  check('opção sem texto sobre o gatilho reprova', run([glyph(1), cover]), true);
}

// O ícone de 12 px numa caixa `h-lh` de 16: o desenho está no meio dela.
{
  const web = { size: { w: 200, h: 120 }, boxes: [], texts: [], images: [], icons: [{ path: '/svg', name: 'x', rect: [25, 20, 12, 16], color: [0, 0, 0, 1] }] };
  const icon = (y) => ({ k: 'i', b: [25, y, 12, 12], v: [25, y, 12, 12], c: [0, 0, 0, 1], path: 'assets/icons/x.svg', o: 1 });
  const run = (y) => compareSample(web, { region: [0, 0, 200, 120], prims: [icon(y)] }, page).findings;
  check('ícone no meio da caixa mais alta passa', run(22), false);
  check('o mesmo ícone no alto da caixa reprova', run(20), true);
}

// Dois campos iguais: o foco tira a sombra do primeiro no meio da animação, e a
// do segundo, parada, não pode tomar a identidade dela.
{
  const shadow = [{ x: 0, y: 1, blur: 2, spread: 0, inset: false, color: [0, 0, 0, 0.5] }];
  const field = (y, on) => ({ path: '/div/field', slot: 'field', rect: [10, y, 100, 32], bg: [200, 200, 200, 1], border: [0, 0, 0, 0], borderColor: [[0, 0, 0, 0], [0, 0, 0, 0], [0, 0, 0, 0], [0, 0, 0, 0]], radius: [0, 0, 0, 0], shadows: on ? shadow : [], opacity: 1 });
  const timeline = { samples: times.map((t, i) => site(t, { boxes: [field(10, i < 2), field(80, true)] })) };
  const quad = (y) => ({ k: 'q', b: [10, y, 100, 32], v: [10, y, 100, 32], o: 1, bg: [200, 200, 200, 1], bw: [0, 0, 0, 0], bc: [0, 0, 0, 0], r: [0, 0, 0, 0] });
  const drop = (y) => ({ k: 's', e: [10, y, 100, 32], sh: [10, y + 1, 100, 32], v: [10, y, 100, 32], o: 1, blur: 2, in: false, c: [0, 0, 0, 0.5] });
  const ours = (second) => times.map((t, i) => scene(t, [quad(10), quad(second), ...(i < 2 ? [drop(10)] : []), drop(second)]));
  check('a sombra do segundo campo não vira a do primeiro', compareTimeline(timeline, ours(80), page), false);
}

// O número de um campo, que o JavaScript troca enquanto o extrator espera: a
// largura dele não entra na linha do tempo, mas errada no estado final
// reprova. O resto do campo, e todo outro texto, se confere nas duas (Codex,
// 30/12/2026: o campo inteiro ficava de fora, também no Dialog e no Command).
{
  const text = (w, field, value = '-20', y = 10, color = [0, 0, 0, 1]) => ({ path: '/input#campo', text: value, ink: [80, y, w, 11], line: [80, y - 4, w, 20], baseline: y + 10, color, opacity: 1, field, font: { family: 'Cal Sans', size: 14, weight: 400 } });
  const glyph = (w, y = 10, color = [0, 0, 0, 1]) => ({ k: 'g', b: [80, y, w, 11], v: [80, y, w, 11], o: 1, size: 14, font: 'Cal Sans/400', c: color });
  for (const value of ['Margaret Welsh', '-20']) {
    const down = (i) => 10 + i * 20;
    const fade = (i) => [i * 50, i * 50, i * 50, 1];
    const moving = { samples: times.map((t, i) => site(t, { texts: [text(22, true, value, down(i))] })) };
    const fading = { samples: times.map((t, i) => site(t, { texts: [text(22, true, value, 10, fade(i))] })) };
    const ours = (prims) => times.map((t, i) => scene(t, prims(i)));
    check(`campo "${value}" parado numa animação reprova`, compareTimeline(moving, ours(() => [glyph(22, down(4))]), page), true);
    check(`campo "${value}" ausente numa animação reprova`, compareTimeline(moving, ours(() => []), page), true);
    check(`campo "${value}" sem a troca de cor reprova`, compareTimeline(fading, ours(() => [glyph(22, 10, fade(4))]), page), true);
    check(`campo "${value}" com a mesma animação passa`, compareTimeline(moving, ours((i) => [glyph(22, down(i))]), page), false);
  }
  check('nome num campo com outra largura reprova', compareTimeline({ samples: times.map((t) => site(t, { texts: [text(22, true, 'Ana')] })) }, times.map((t) => scene(t, [glyph(26)])), page), true);
  const line = (field) => compareTimeline({ samples: times.map((t) => site(t, { texts: [text(22, field)] })) }, times.map((t) => scene(t, [glyph(26)])), page);
  check('largura do número de um campo fora da linha do tempo', line(true), false);
  check('texto comum na linha do tempo reprova', line(false), true);
  check('valor de campo errado no estado final reprova', compareSample(site(0, { texts: [text(22, true)] }).numbers, scene(0, [glyph(26)]), page).findings, true);
}

// As medições guardadas de um extrator antigo valem enquanto o extrator inteiro
// é o que se provou equivalente: a espera e os gestos moram no próprio
// `numbers-extract.mjs` (Codex, 30/12/2026: mudar este arquivo não as derrubava).
{
  const read = (f) => readFileSync(new URL(f, import.meta.url), 'utf8');
  const old = '9ec09bc2a2e6b9e3';
  assert.ok(sameResult('dialog', old), 'a prova está em dia');
  assert.ok(!sameResult('drawer', old), 'o Drawer mede a alça');
  assert.ok(!sameResult('dialog', 'outro'), 'só o extrator conferido');
  for (const file of ['numbers-extract.mjs', 'numbers-probe.js', 'site-lib.mjs', 'cdp.mjs']) {
    const changed = toolsProof((f) => read(f) + (f === file ? '\n// mudou' : ''));
    assert.ok(!sameResult('dialog', old, changed), `mudar ${file} derruba a equivalência`);
  }
  console.log('ok    mudar o extrator derruba as medições antigas');
}

let failed = 0;
for (const c of cases) {
  if (!c.ok) failed++;
  console.log(`${c.ok ? 'ok   ' : 'FALHA'} controle do comparador: ${c.name}${c.ok ? '' : ` (${c.expectFail ? 'passou sem achado' : JSON.stringify(c.findings.slice(0, 2))})`}`);
}
process.exit(failed ? 1 : 0);
