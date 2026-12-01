// Controles do comparador numérico e da lei do design: casos sintéticos que
// têm de reprovar (e o par deles que tem de passar). Cada caso veio de um
// achado da revisão adversária (Astra, 01/12/2026) que o comparador deixava
// passar; o portão (`tools/gate/gate.ps1`) roda este arquivo antes da
// comparação, e uma regressão no comparador reprova ali.
//
//   node tools/parity/selftest.mjs
import { compareTimeline } from './numbers-compare.mjs';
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

let failed = 0;
for (const c of cases) {
  if (!c.ok) failed++;
  console.log(`${c.ok ? 'ok   ' : 'FALHA'} controle do comparador: ${c.name}${c.ok ? '' : ` (${c.expectFail ? 'passou sem achado' : JSON.stringify(c.findings.slice(0, 2))})`}`);
}
process.exit(failed ? 1 : 0);
