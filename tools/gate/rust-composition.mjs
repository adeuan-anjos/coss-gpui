// Análise estática das expressões de montagem. Cada grupo de delimitadores
// tem seus próprios tokens. Exemplos em strings e comentários nunca são
// tratados como chamadas. As posições referem-se ao arquivo original.
import { rustCode } from './graph.mjs';

function tokens(source) {
  const literals = new Map();
  const code = rustCode(source, (at, s) => literals.set(at, s));
  const root = [], stack = [root];
  const pairs = { '(': ')', '[': ']', '{': '}' };
  const marks = [...literals.keys()];
  let mark = 0, line = 1, start = 0;
  function push(name, at) {
    for (; start < at; start++) if (source[start] === '\n') line++;
    const t = { name, at, line };
    if (name === '"') t.value = literals.get(at).slice(1, -1);
    if (')]}'.includes(name)) {
      if (stack.length === 1 || stack.pop().end !== name) throw Error('Delimitador Rust na linha ' + line);
    } else {
      stack.at(-1).push(t);
      if (Object.hasOwn(pairs, name)) {
        t.body = [];
        t.body.end = pairs[name];
        stack.push(t.body);
      }
    }
  }
  for (const m of code.matchAll(/\w+|::|=>|==|!=|[^\s]/g)) {
    while (marks[mark] < m.index) push('"', marks[mark++]);
    push(m[0], m.index);
  }
  if (stack.length !== 1) throw Error('Grupo Rust incompleto');
  return root;
}

function split(ts, by = ',') {
  const parts = [[]];
  for (const t of ts) {
    if (t.name === by) parts.push([]);
    else parts.at(-1).push(t);
  }
  return parts;
}
const name = (ts, i) => ts[i]?.name;
function* walk(ts) {
  for (const t of ts) {
    yield t;
    if (t.body) yield* walk(t.body);
  }
}
function methods(ts, i) {
  const out = [];
  while (name(ts, i) === '.' && name(ts, i + 2) === '(') {
    out.push({ name: ts[i + 1].name, args: ts[i + 2].body });
    i += 3;
  }
  return out;
}
function scalar(expr, env) {
  const t = expr.at(-1);
  return t?.value ?? env.get(t?.name) ?? t?.name;
}
function bindings(fn, args, env) {
  return new Map(fn.params.map((p, i) => [p, scalar(args[i] ?? [], env)]));
}

// Percorre cada folha de um use agrupado. A origem de kit::Button não
// contamina um Button importado ao lado dele, no mesmo grupo.
function imports(ts, emit, prefix = []) {
  for (const part of split(ts)) {
    const path = [...prefix];
    for (let i = 0; i < part.length; i++) {
      const t = part[i];
      if (t.name === '::') continue;
      if (t.name === '{') { imports(t.body, emit, path); break; }
      if (t.name === 'as') { emit(name(part, i + 1), path); break; }
      path.push(t.name);
      if (i === part.length - 1) emit(t.name, path);
    }
  }
}
function qualifiedPath(ts, i) {
  let start = i;
  while (start >= 2 && name(ts, start - 1) === '::') start -= 2;
  return ts.slice(start, i + 1).filter(t => t.name !== '::').map(t => t.name);
}
function localTypes(ts, table) {
  const types = new Map(table);
  for (let i = 0; i < ts.length; i++) {
    if (name(ts, i) === 'use') {
      const end = ts.findIndex((t, j) => j > i && t.name === ';');
      imports(ts.slice(i + 1, end), (alias, path) => {
        if (alias !== '_') types.set(alias, path);
      });
    } else if (name(ts, i) === 'type' && name(ts, i + 2) === '=') {
      const end = ts.findIndex((t, j) => j > i && t.name === ';');
      const path = qualifiedPath(ts, end - 1);
      types.set(name(ts, i + 1), [...(types.get(path[0]) ?? [path[0]]), ...path.slice(1)]);
    } else if (['struct', 'enum'].includes(name(ts, i))) {
      types.set(name(ts, i + 1), ['local', name(ts, i + 1)]);
    }
  }
  return types;
}

function references(ts, key) {
  return ts.some((t, i) => {
    if (t.name === key && !['.', '::'].includes(name(ts, i - 1))) return true;
    return t.body && name(ts, i - 1) !== 'drop' && references(t.body, key);
  });
}

// Propaga a demanda da última expressão para as atribuições que a alimentam.
// Uma referência numa segunda variável que também é descartada não basta.
function liveStatements(ts, helpers) {
  if (!ts.some(t => t.name === ';')) return ts;
  const parts = split(ts, ';');
  const live = new Set();
  function collect(tokens) {
    for (const [i, t] of tokens.entries()) {
      if (t.body) {
        if (name(tokens, i - 1) !== 'drop') collect(t.body);
      } else if (!['.', '::'].includes(name(tokens, i - 1))) live.add(t.name);
    }
  }
  collect(parts.at(-1));
  for (let i = parts.length - 2; i >= 0; i--) {
    const part = parts[i];
    const letAt = part.findLastIndex(t => t.name === 'let');
    const key = letAt + (name(part, letAt + 1) === 'mut' ? 2 : 1);
    const eq = part.findIndex((t, j) => j > key && t.name === '=');
    if (letAt >= 0 && eq > key && /^\w+$/.test(name(part, key))) {
      if (!live.has(name(part, key))) {
        parts[i] = part.slice(0, letAt);
      } else {
        live.delete(name(part, key));
        collect(part.slice(eq + 1));
        collect(part.slice(0, letAt));
        continue;
      }
    } else if (name(part, 0) === 'drop' || (name(part, 1) === '(' && helpers.has(name(part, 0))) ||
        (name(part, 1) === '::' && name(part, 2) === 'new')) {
      parts[i] = [];
    }
    collect(parts[i]);
  }
  return parts.flatMap((part, i) => i === parts.length - 1 ? part : [...part, { name: ';' }]);
}
function origin(ts, i, types, preview) {
  const path = qualifiedPath(ts, i);
  const prefix = types.get(path[0]);
  if (prefix) path.splice(0, 1, ...prefix);
  else if (path.length === 1 && types.has('*')) path.unshift(...types.get('*').slice(0, -1));
  const id = path.at(-1);
  const own = path[0] === 'coss_gpui' || (!preview && ['crate', 'super'].includes(path[0]));
  const module = path.at(-2);
  const trusted = own && path.length > 1 && !path.includes('kit') && !path.includes('base')
    && (path.length === 2 || (module === 'chat' && id.startsWith('Chat')) ||
      (module === 'chat_members' && id.startsWith('ChatMember')) ||
      (module === 'chat_message_layout' && id.startsWith('ChatMessage')) ||
      id.toLowerCase().startsWith(module.replaceAll('_', '').toLowerCase()));
  return { id, trusted, path };
}

// Analisa a expressão de saída, seguindo aliases locais, sem aceitar uma
// declaração, um drop ou outro braço do match como prova de renderização.
function follows(expr, statements, matches) {
  while (expr.length === 1 && name(expr, 0) === '(') expr = expr[0].body;
  if (matches(expr, statements)) return true;
  const key = name(expr, 0);
  if (!key || (expr.length > 1 && name(expr, 1) !== '.')) return false;
  for (let i = statements.length - 1; i >= 0; i--) {
    const statement = statements[i];
    const part = statement.slice(Math.max(0, statement.findLastIndex(t => t.name === 'let')));
    const at = name(part, 0) === 'let' ? (name(part, 1) === 'mut' ? 2 : 1) : 0;
    if (name(part, at) !== key || ![':', '='].includes(name(part, at + 1))) continue;
    const eq = part.findIndex(t => t.name === '=');
    if (eq >= 0) return follows(part.slice(eq + 1), statements.slice(0, i), matches);
  }
  return false;
}
function renderBody(top, owner) {
  const start = top.findIndex((t, i) => t.name === 'impl' && name(top, i + 1) === 'RenderOnce'
    && name(top, i + 2) === 'for' && name(top, i + 3) === owner);
  const impl = start < 0 ? [] : top[start + 4]?.body ?? [];
  const method = impl.findIndex((t, i) => t.name === 'fn' && name(impl, i + 1) === 'render');
  return method < 0 ? [] : impl.slice(method).find(t => t.name === '{')?.body ?? [];
}
function childUses(body, matches) {
  const statements = split(body, ';');
  const tail = statements.pop();
  const search = (ts, scope) => ts.some((t, i) => {
    if (t.name !== '(') return false;
    if (name(ts, i - 1) === 'child') {
      const arg = split(t.body)[0];
      if (follows(arg, scope, matches)) return true;
      if (arg.length === 1 && follows(arg, scope, search)) return true;
    }
    return search(t.body, scope);
  });
  return follows(tail, statements, search);
}

export function rustModule(source) {
  const top = tokens(source);
  const types = localTypes(top);
  const functions = new Map(), previews = new Map(), arrays = new Map();
  const definitions = new Set();
  const length = t => t?.name === '[' ? split(t.body).filter(p => p.length).length : 0;
  for (let i = 0; i < top.length; i++) {
    if (name(top, i) === 'const') {
      const value = top.slice(i).findIndex(t => t.name === '=');
      const n = length(top[i + value + 1]);
      if (n) arrays.set(name(top, i + 1), n);
    }
    if (name(top, i) !== 'fn') continue;
    const params = top.slice(i + 2).find(t => t.name === '(');
    const block = top.slice(i + 2).find(t => t.name === '{');
    if (!params || !block) continue;
    definitions.add(block);
    functions.set(top[i + 1].name, {
      params: split(params.body).map(p => name(p, p[0]?.name === 'mut' ? 1 : 0)),
      body: block.body,
    });
  }
  for (const t of walk(top)) {
    if (t.name !== '{' || name(t.body, 0) !== 'id' || !t.body[2]?.value) continue;
    const k = t.body.findIndex(v => v.name === 'render');
    if (k < 0 || name(t.body, k + 1) !== ':') continue;
    const expr = t.body.slice(k + 2);
    if (expr.at(-1)?.name === ',') expr.pop();
    previews.set(t.body[2].value, { expr, line: t.line });
  }

  // Une as operações no mesmo elemento, inclusive ao separar em variáveis,
  // encadear sombreamentos ou devolver a base por uma função auxiliar.
  function buttons() {
    const found = new Map();
    const scan = (ts, outer, active, helpers = functions) => {
      const vars = new Map(outer);
      helpers = new Map(helpers);
      let result;
      for (const part of split(ts, ';')) {
        const assign = part.findIndex(t => t.name === '=');
        const local = name(part, 0) === 'let';
        const key = name(part, local ? (name(part, 1) === 'mut' ? 2 : 1) : 0);
        const bind = assign > 0 && (local || assign === 1);
        const expr = bind ? part.slice(assign + 1) : part;
        const begin = name(expr, 0) === 'move' ? 1 : 0;
        if (bind && name(expr, begin) === '|') {
          const bar = expr.findIndex((t, j) => j > begin && t.name === '|');
          if (bar > begin) helpers.set(key, {
            params: split(expr.slice(begin + 1, bar)).map(p => p[0]?.name), body: expr.slice(bar + 1),
          });
        }
        result = undefined;
        for (let i = 0; i < expr.length; i++) {
          const t = expr[i];
          if (t.body) {
            const nested = scan(t.body, vars, active, helpers);
            if (i === 0 && nested) result = nested;
            continue;
          }
          if (name(expr, i - 1) === '.') continue;
          const call = name(expr, i + 1) === '(';
          const id = types.get(t.name)?.at(-1) ?? t.name;
          let base = vars.get(t.name);
          if (call && ['div', 'h_flex', 'v_flex'].includes(id)) base = { line: t.line };
          else if (call && helpers.has(id) && !active.has(id) && name(expr, i - 1) !== '::') {
            const fn = helpers.get(id), args = split(expr[i + 1].body);
            const scope = new Map(fn.params.map((p, j) => [p, vars.get(name(args[j] ?? [], 0))]));
            base = scan(fn.body, scope, new Set([...active, id]), helpers);
          }
          if (!base) continue;
          const m = methods(expr, i + (call ? 2 : 1));
          const has = (...names) => m.some(v => names.includes(v.name) ||
            (['when', 'when_some', 'when_else', 'map'].includes(v.name) &&
              v.args.some((a, j) => a.name === '.' && names.includes(name(v.args, j + 1)))));
          const state = { line: base.line,
            click: base.click || has('on_click', 'on_mouse_down', 'on_mouse_up'),
            look: base.look || has('cursor_pointer', 'active', 'hover') ||
              m.some(v => v.name === 'cursor' && v.args.some(a => a.name === 'PointingHand')) };
          if (state.click && state.look) found.set(state.line, { line: state.line,
            what: 'elemento clicável com aparência de botão feito com div' });
          if (i === 0 || name(expr, i - 1) === '::' || name(expr, i - 1) === 'return') result = state;
        }
        if (bind) vars.set(key, result);
      }
      return result;
    };
    scan(top, new Map(), new Set());
    return [...found.values()];
  }

  // Uma chamada de auxiliar por uso real. Duas chamadas ao mesmo helper
  // podem construir dois botões diferentes. Não percorre funções sem uso.
  function pieces(preview) {
    const out = [];
    const visit = (ts, env, active, helpers = functions, counts = arrays, times = 1, assigned = new Map(),
      parents = [], scope = types) => {
      if (ts !== top && ts.some(t => ['type', 'use', 'struct', 'enum'].includes(t.name))) scope = localTypes(ts, scope);
      helpers = new Map(helpers);
      counts = new Map(counts);
      assigned = new Map(assigned);
      if (preview) ts = liveStatements(ts, helpers);
      const propsOf = calls => Object.fromEntries(calls.map(m => [m.name, scalar(split(m.args)[0], env)]));
      const repetitions = new Map();
      const contexts = new Map();
      const descend = (expr, chain = parents, repeat = 1) =>
        visit(expr, new Map(env), active, helpers, counts, times * repeat, assigned, chain, scope);
      function rememberChildren(i, value) {
        while (name(ts, i) === '.' && name(ts, i + 2) === '(') {
          if (['child', 'children', 'group', 'actions', 'input', 'popup', 'list', 'item', 'addon'].includes(name(ts, i + 1))) {
            contexts.set(ts[i + 2], [...parents, value]);
          }
          i += 3;
        }
      }
      for (let i = 0; i < ts.length; i++) {
        const t = ts[i];
        // Funções livres entram pela chamada, inclusive dentro do RenderOnce.
        if (!preview && definitions.has(t)) continue;
        if (t.name === 'drop' && name(ts, i + 1) === '(') { i++; continue; }
        // Uma escolha booleana resolve o ramo antes de contar ações. Se a
        // condição é desconhecida, um botão só é garantido nos dois ramos.
        const branch = t.name === 'if' ? ts.findIndex((x, j) => j > i && x.name === '{') : -1;
        if (branch > i && name(ts, branch + 1) === 'else' && name(ts, branch + 2) === '{') {
          const condition = ts.slice(i + 1, branch);
          const negated = name(condition, 0) === '!';
          const value = condition.length === (negated ? 2 : 1) ? scalar(condition, env) : undefined;
          if (value === 'true' || value === 'false') {
            descend(ts[branch + ((value === 'true') !== negated ? 0 : 2)].body);
          } else {
            const start = out.length;
            descend(ts[branch].body);
            const left = out.splice(start);
            descend(ts[branch + 2].body);
            const right = out.splice(start);
            const signature = x => JSON.stringify([x.id, x.props.icon, x.props.accessibility_label, x.props.size,
              x.props.variant, x.parents.map(v => v.id)]);
            const other = right.filter(x => x.id === 'Button');
            for (const x of left) {
              if (x.id !== 'Button') { out.push(x); continue; }
              const index = other.findIndex(y => signature(x) === signature(y));
              if (index >= 0) out.push({ ...x, times: Math.min(x.times, other.splice(index, 1)[0].times) });
            }
            out.push(...right.filter(x => x.id !== 'Button'));
          }
          i = branch + 2;
          continue;
        }
        const n = length(t) || counts.get(t.name);
        if (n && name(ts, i + 1) === '.') {
          let j = i + 2;
          while (['into_iter', 'iter', 'copied', 'enumerate'].includes(name(ts, j)) && name(ts, j + 2) === '.') j += 3;
          if (name(ts, j) === 'map') repetitions.set(j + 1, n);
        }
        if (n && name(ts, i - 1) === 'in') {
          repetitions.set(ts.findIndex((x, j) => j > i && x.name === '{'), n);
        }
        if (t.body) {
          descend(t.body, contexts.get(t) ?? parents, repetitions.get(i) ?? 1);
          continue;
        }
        const local = i + (name(ts, i + 1) === 'mut' ? 2 : 1);
        if (t.name === 'let' && ['=', ':'].includes(name(ts, local + 1))) {
          const end = ts.findIndex((v, j) => j > i && v.name === ';');
          const eq = ts.findIndex((v, j) => j > local && v.name === '=');
          if (end > i && eq > local && eq < end) {
            const key = name(ts, local);
            const rhs = ts.slice(eq + 1, end);
            if (length(rhs[0])) counts.set(key, length(rhs[0]));
            const used = references(ts.slice(end + 1), key);
            if (!used && (preview || key.startsWith('_'))) {
              i = end;
              continue;
            }
            const start = name(rhs, 0) === 'move' ? 1 : 0;
            if (name(rhs, start) === '|') {
              const bar = rhs.findIndex((v, j) => j > start && v.name === '|');
              if (bar > start && used) {
                helpers.set(key, { params: split(rhs.slice(start + 1, bar)).map(p => p[0]?.name), body: rhs.slice(bar + 1) });
                i = end;
                continue;
              }
            }
            if (rhs.length <= 3) env.set(key, scalar(rhs, env));
            if (preview || (used && name(ts, i + 1) !== 'mut')) {
              const first = out.length;
              descend(rhs);
              const values = out.slice(first);
              const previous = assigned.get(name(rhs, 0));
              if (previous && name(rhs, 1) !== '::') values.unshift(...previous);
              assigned.set(key, values);
              i = end;
              continue;
            }
          }
        }
        const bound = assigned.get(t.name);
        if (bound?.length && !['.', '::'].includes(name(ts, i - 1))) {
          if (parents.length) for (const item of bound) {
            if (!item.parents.length && !parents.includes(item)) item.parents = parents;
          }
          if (name(ts, i + 1) === '.') {
            Object.assign(bound[0].props, propsOf(methods(ts, i + 1)));
            rememberChildren(i + 1, bound[0]);
          }
        }
        const id = t.name;
        if (name(ts, i + 1) === '::' && name(ts, i + 3) === '(') {
          const type = origin(ts, i, scope, preview);
          if (!/^[A-Z]/.test(type.id)) continue;
          const props = propsOf(methods(ts, i + 4));
          const piece = { id: type.trusted ? type.id : 'externo_' + type.id, line: t.line,
            factory: name(ts, i + 2), props, times, parents };
          out.push(piece);
          contexts.set(ts[i + 3], [...parents, piece]);
          rememberChildren(i + 4, piece);
        }
        if (helpers.has(id) && !active.has(id) && !['.', 'fn'].includes(name(ts, i - 1)) &&
            name(ts, i - 1) !== '::' && (name(ts, i + 1) === '(' || ts.length === 1)) {
          const fn = helpers.get(id);
          visit(fn.body, bindings(fn, split(ts[i + 1]?.body ?? []), env), new Set([...active, id]), helpers, counts,
            times, new Map(), parents, types);
        }
      }
    };
    const entry = preview ? previews.get(preview) : { expr: top, line: 1 };
    if (!entry) throw Error('Sem render para ' + preview);
    visit(entry.expr, new Map(), new Set());
    return { line: entry.line, out };
  }
  function rendersSubmit() {
    const start = top.findIndex((t, i) => t.name === 'struct' && name(top, i + 1) === 'ComposerSubmit');
    const fields = start < 0 ? [] : top[start + 2]?.body ?? [];
    const button = split(fields).find(f => f.some(t => t.name === 'button'));
    if (!button) return false;
    const type = origin(button, button.length - 1, types, false);
    if (type.id !== 'Button' || !type.trusted) return false;
    return childUses(renderBody(top, 'ComposerSubmit'), expr => name(expr, 0) === 'self'
      && name(expr, 1) === '.' && name(expr, 2) === 'button');
  }

  function rendersField(type) {
    const control = top.findIndex((t, i) => t.name === 'enum' && name(top, i + 1) === 'Control');
    const variants = control < 0 ? [] : top[control + 2]?.body ?? [];
    const field = split(variants).find(f => name(f, 0) === type)?.[1]?.body;
    if (!field?.length) return false;
    const source = origin(field, field.length - 1, types, false);
    if (!source.trusted || source.id !== type) return false;
    const body = renderBody(top, 'InputGroup');
    const m = body.findIndex((t, i) => t.name === 'match' && name(body, i + 1) === 'control');
    const arms = m < 0 ? [] : body[m + 2]?.body ?? [];
    const i = arms.findIndex((t, j) => t.name === type && name(arms, j - 2) === 'Control' && name(arms, j + 2) === '=>');
    if (i < 0) return false;
    const value = arms[i + 1].body?.at(-1)?.name;
    const parts = split(arms[i + 3].body ?? [], ';');
    const tuple = parts.pop().at(-1);
    if (tuple?.name !== '(') return false;
    const output = split(tuple.body).filter(p => p.length).at(-1);
    if (!output || !follows(output, parts, expr => name(expr, 0) === value && name(expr, 1) === '.'
      && name(expr, 2) === 'into_any_element')) return false;
    return childUses(body.slice(m + 3), expr => name(expr, 0) === 'control');
  }
  return { pieces, buttons, previews, rendersSubmit, rendersField };
}
