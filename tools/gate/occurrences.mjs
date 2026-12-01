// Uma entrada só pode consumir uma ocorrência, uma vez na rodada.
import { createHash } from 'node:crypto';

export const digest = (bytes) => createHash('sha256').update(bytes).digest('hex');
const fields = ['page', 'region', 'part', 'state', 'theme', 'property', 'reference'];
const key = (f) => JSON.stringify(fields.map((field) => {
  if (typeof f[field] !== 'string' || !f[field] || f[field] === '*') throw Error('Ocorrência sem ' + field);
  return f[field];
}));

export class Occurrences {
  constructor(approved) {
    this.pending = new Map();
    for (const f of approved) {
      if (!f.reason?.trim() || !Array.isArray(f.limit) || !f.limit.length ||
          !f.limit.every((n) => Number.isFinite(n) && n >= 0)) throw Error('Limite ou motivo inválido');
      const id = key(f);
      if (this.pending.has(id)) throw Error('Ocorrência duplicada: ' + id);
      this.pending.set(id, f);
    }
  }

  take(f) {
    const id = key(f);
    const approved = this.pending.get(id);
    if (!approved) return { status: 'nova' };
    this.pending.delete(id);
    const ok = approved.limit.length === f.limit.length &&
      f.limit.every((v, i) => Number.isFinite(v) && v <= approved.limit[i]);
    return { status: ok ? 'conhecida' : 'piorou', approved };
  }
}

const numbers = (value) => (String(value).match(/-?(?:\d+(?:\.\d+)?|\.\d+)(?:e[+-]?\d+)?/gi) ?? []).map(Number);
export function numericOccurrence(context, f) {
  const property = f.property ?? f.what;
  const expected = numbers(f.coss), actual = numbers(f.ours);
  let limit;
  if (f.limit) limit = f.limit;
  else if (expected.length && expected.length === actual.length &&
      [f.coss, f.ours].every((v) => /^(?:rgb\([\d., -]+\)|[-\d., /×]+)$/.test(String(v)))) {
    limit = actual.map((n, i) => Math.abs(n - expected[i]));
  } else {
    // Valor categórico ou peça sem par: a identidade inclui o valor específico.
    return { ...context, part: f.part, property: JSON.stringify([f.rule, property, f.coss, f.ours]), limit: [1] };
  }
  return { ...context, part: f.part, property: JSON.stringify([f.rule, property]), limit };
}

export function pixelOccurrence(context, f) {
  const { x0, y0, x1, y1 } = f.box;
  const part = [x0, y0, x1, y1].join(',');
  const limit = f.count === undefined ? [f.error] : [f.error, f.count];
  return { ...context, part, property: f.kind, limit };
}
