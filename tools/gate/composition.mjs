// Contratos entre o TSX local e a montagem efetiva de cada Preview Rust.
// A comparação conta os usos de cada primitiva, não quantas vezes seu nome
// aparece no arquivo. Um mesmo uso não pode satisfazer dois requisitos.
import { existsSync, readFileSync, readdirSync } from 'node:fs';
import { join } from 'node:path';
import { rustModule } from './rust-composition.mjs';
import { rustCode } from './graph.mjs';
import { webReader } from './web-composition.mjs';

const registry = 'apps/ui/registry/default/';
const key = s => s?.replaceAll('-', '').toLowerCase();
const constructors = new Set(['new', 'empty', 'icon', 'horizontal', 'vertical', 'block_start', 'block_end',
  'inline_start', 'inline_end', 'uncontrolled']);
// Além da raiz de cada módulo, estes slots têm construtores próprios no port.
// Wrappers de DOM sem tipo próprio no Rust (ex. MenuTrigger) não são novas peças.
const slots = new Set((
  'AutocompleteItem AutocompleteGroup AutocompleteStatus ComboboxItem ComboboxGroup SelectButton AvatarGroup CommandDialog CommandDialogTrigger ' +
  'KbdGroup CommandDialogPopup CommandGroup CommandItem CommandFooter DialogTrigger DialogPopup DialogHeader ' +
  'DialogTitle DialogDescription DialogPanel DialogFooter DialogClose MenuItem AlertDialogPopup AlertDialogHeader ' +
  'AlertDialogTitle AlertDialogDescription AlertDialogFooter AlertDialogClose ComposerInput ComposerActions ' +
  'ComposerActionGroup ComposerSubmit ComposerPopup ComposerList ComposerItem ComposerToken ComposerStatus ' +
  'CardHeader CardPanel CardFooter DrawerTrigger DrawerPopup DrawerHeader DrawerTitle DrawerDescription ' +
  'DrawerFooter DrawerClose DrawerPanel MenuCheckboxItem MenuRadioGroup MenuRadioItem MenuSub EmptyHeader ' +
  'EmptyMedia EmptyContent FrameHeader FramePanel FrameFooter GroupText PopoverTitle PopoverDescription ' +
  'InputGroupAddon InputGroupText ProgressLabel ProgressValue ProgressTrack ProgressIndicator ' +
  'SegmentedControlItem SliderValue TabsList TabsTab TabsPanel ToggleGroupItem ' +
  'ChatMessageHeader ChatMessageAvatar ChatMessageContent ChatBubbleReactions ChatMessageFooter ChatMemberSection'
).split(' '));
const control = new Map([['InputGroupInput', 'Input'], ['InputGroupTextarea', 'Textarea']]);
const rootPiece = w => key(w.type) === key(w.module);

function rendered(out) {
  const list = [];
  for (const piece of out) {
    if (!constructors.has(piece.factory)) continue;
    list.push({ ...piece, left: piece.times });
    // O método público delega a uma primitiva no módulo, conferida também
    // no sentido inverso (sem o construtor interno o portão reprova).
    const add = id => list.push({ ...piece, id, left: piece.times });
    if (['Button', 'InputGroupAddon'].includes(piece.id) && 'spinner' in piece.props) add('Spinner');
    if (piece.id === 'ToggleGroupItem' && 'tooltip' in piece.props) add('Tooltip');
    if (['Switch', 'Checkbox'].includes(piece.id) && 'label' in piece.props) add('Label');
  }
  return list;
}

function actionPath(names) {
  return names.filter(n => ['Composer', 'ComposerActions', 'ComposerActionGroup', 'ComposerSubmit'].includes(n)).join('/');
}
function compatible(w, r) {
  if (w.type !== 'Button') return true;
  const parents = r.parents.map(p => p.id);
  if (w.internal) {
    if (w.parents.includes('ComposerSubmit') !== parents.includes('ComposerSubmit')) return false;
  } else if (actionPath(w.parents) !== actionPath(parents)) return false;
  const p = r.props;
  if (key(w.props.size ?? 'default') !== key(p.size ?? 'default')) return false;
  if (key(w.props.variant ?? 'default') !== key(p.variant ?? 'default')) return false;
  if (w.icon && w.icon !== (p.icon ?? p.icon_sized)) return false;
  // O controle identificado no TSX deve ser o controle daquela ação. Em
  // outros exemplos o texto acessível é deliberadamente adaptado no port.
  return !w.action || w.action === p.accessibility_label;
}

function describe(w) {
  return [w.type, w.props['aria-label'], w.icon, w.props.size, w.props.variant,
    w.type === 'Button' && actionPath(w.parents)].filter(Boolean).join(' · ');
}

export function checkExample({ module, id, web, file, rust }) {
  const { out, line } = rust.pieces(id);
  const available = rendered(out);
  const expected = web.filter(w => (rootPiece(w) && !['select', 'form', 'field', 'alert-dialog'].includes(w.module))
    || slots.has(w.type) || control.has(w.type)).map(w => ({
      ...w, type: control.get(w.type) ?? w.type, owner: control.get(w.type)?.toLowerCase() ?? w.module.replaceAll('-', '_'),
      action: web.some(e => e.type === 'Composer') && w.type === 'Button' ? w.props['aria-label'] : null,
    }));
  // Consumir as correspondências mais específicas primeiro.
  const specificity = w => Number(!!w.action) * 2 + Number(!!w.icon);
  expected.sort((a, b) => specificity(b) - specificity(a));
  const errors = [];
  let count = 0;
  if (!expected.length) errors.push(module + ':' + line + ' ' + id + ' sem contrato de composição em ' + file);
  for (const w of expected) {
    count += w.times;
    const missing = consume(available, w);
    if (!missing) continue;
    // Uma ação faltante não deve apontar para o botão vizinho que está correto.
    const candidates = available.filter(x => w.action ? x.props.accessibility_label === w.action
      : w.icon ? x.props.icon === w.icon : x.id === w.type && x.left);
    const loc = candidates[0]?.line ?? line;
    const got = candidates.map(x => [x.id, x.props.accessibility_label, x.props.icon, x.props.size, x.props.variant,
      actionPath(x.parents.map(p => p.id))]
      .filter(Boolean).join(' · ')).join(', ') || 'uso correspondente ausente na montagem do exemplo';
    errors.push(module + ':' + loc + ' [' + id + '] ' + file + ':' + w.line + ' exige ' + describe(w) +
      (w.times > 1 ? ' (faltam ' + missing + ' de ' + w.times + ')' : '') +
      '. GPUI: ' + got + '. Reutilize ' + w.type + ' de src/' + w.owner + '.rs');
  }
  return { count, errors };
}

function consume(available, w) {
  let missing = w.times;
  for (const x of available) {
    if (x.id !== w.type || !x.left || !compatible(w, x)) continue;
    const taken = Math.min(x.left, missing);
    missing -= taken;
    x.left -= taken;
    if (!missing) break;
  }
  return missing;
}

// O ChatComposer oferece dois modos de anexo que não constam no demo Web.
// Cada modo tem um alvo distinto. Não aproveitar o mesmo botão nos dois.
export function attachmentControls(available) {
  return [false, true].map(menu => {
    const found = available.find(x => x.id === 'Button' && x.props.icon === 'Paperclip'
      && x.props.variant === 'Ghost' && x.props.size === 'Icon'
      && x.parents.some(p => p.id === 'Menu') === menu && x.parents.some(p => p.id === 'Tooltip')
      && !x.parents.some(p => p.id === 'ComposerSubmit') && (menu || 'on_click' in x.props));
    return { action: menu ? 'menu de anexos' : 'anexar arquivo', found };
  });
}

// O Card de demonstração usa o trecho Usage do MDX, conforme a página Rust.
// O formulário p-card-1 com Field e Select ainda não está portado.
function cardUsage(mdx) {
  const section = mdx.split('## Usage')[1]?.split('###')[0] ?? '';
  const parts = [...section.matchAll(/^\x60{3}tsx\r?\n([\s\S]*?)^\x60{3}/gm)];
  if (parts.length !== 2) throw Error('Rever Usage de Card no MDX');
  return parts.map(m => m[1]).join('\n');
}

export function audit(root, pages, src, read = path => readFileSync(join(root, path), 'utf8')) {
  const web = webReader(src);
  const allowed = JSON.parse(read('tools/gate/map.json')).notPortedExamples;
  const errors = [], modules = new Map();
  let examples = 0, uses = 0, links = 0;
  function rust(path) {
    if (!modules.has(path)) modules.set(path, rustModule(read(path)));
    return modules.get(path);
  }
  const pinned = read('tools/parity/coss-manifest.txt').split(/\r?\n/).filter(s => s.startsWith('page '));
  for (const row of pinned) {
    const [, slug, ...names] = row.split(' ');
    const module = 'docs/src/pages/' + slug.replaceAll('-', '_') + '.rs';
    if (!names.length) continue;
    if (!existsSync(join(root, module))) {
      if (existsSync(join(root, 'tools/parity/pixels', slug + '-dark/index.json'))) errors.push(module + ' ausente');
      continue;
    }
    const page = pages[slug];
    if (page && !existsSync(join(root, 'src', slug.replaceAll('-', '_') + '.rs'))) errors.push(slug + ' sem módulo Rust');
    for (const particle of names) {
      if (!page?.regions.some(r => r.particle === particle) && !allowed[slug]?.includes(particle)) {
        errors.push(module + ' sem exemplo mapeado para ' + particle);
      }
    }
  }
  for (const [slug, p] of Object.entries(pages)) {
    for (const region of p.regions) {
      let file = registry + 'particles/' + region.particle + '.tsx';
      let data;
      if (slug === 'card' && region.id === 'card-hero' && region.particle === 'p-card-1') {
        file = p.mdx;
        data = web('card-usage.tsx', cardUsage(read(p.mdx)));
      } else data = web(file);
      const checked = checkExample({ module: p.module, id: region.id, web: data, file, rust: rust(p.module) });
      errors.push(...checked.errors);
      examples++;
      uses += checked.count;
    }
  }
  if (!examples || !uses || !pinned.length) throw Error('Inventário de composição vazio');

  // Dependências internas, mesmo quando o exemplo só instancia a peça externa.
  const sources = [];
  for (const dir of ['ui', 'chat']) {
    for (const f of readdirSync(join(src, registry, dir)).sort()) {
      if (!f.endsWith('.tsx')) continue;
      const path = 'src/' + (dir === 'chat' ? 'chat/' : '') + f.replaceAll('-', '_').replace('.tsx', '.rs');
      if (existsSync(join(root, path))) sources.push([path, registry + dir + '/' + f]);
    }
  }
  sources.push(['src/chat_composer.rs', registry + 'chat-demo/chat-demo-composer.tsx']);
  const pieces = new Map();
  const madePieces = path => {
    if (!pieces.has(path)) pieces.set(path, rust(path).pieces().out);
    return pieces.get(path);
  };
  const made = (path, type) => madePieces(path).some(x => x.id === type && constructors.has(x.factory));
  function requireUse(path, type, origin, ok = made(path, type), details = type) {
    links++;
    if (!ok) errors.push(path + ' exige ' + details + ' (' + origin + '). Reutilize a implementação compartilhada de ' + type);
  }
  for (const [path, file] of sources) {
    const code = rustCode(read(path));
    // Apenas o SidebarMenuAction está portado.
    const parts = web(file, undefined, path === 'src/sidebar.rs' ? 'SidebarMenuAction' : undefined);
    const available = rendered(madePieces(path));
    if (path === 'src/chat_composer.rs') {
      for (const { action, found } of attachmentControls(available)) {
        requireUse(path, 'Button', action, !!found);
        if (found) found.left--;
      }
    }
    for (const item of parts) {
      if (!rootPiece(item) && !(path.startsWith('src/chat/') && slots.has(item.type))) continue;
      const { type } = item;
      let ok = !consume(available, { ...item, internal: true });
      if (path === 'src/dialog.rs' && type === 'ScrollArea') {
        ok ||= /DrawerPanel\s+as\s+DialogPanel/.test(code) && /Panel\s*\(\s*DialogPanel\s*\)/.test(code)
          && made('src/drawer.rs', 'ScrollArea');
      }
      if (path === 'src/input_group.rs' && ['Input', 'Textarea'].includes(type)) {
        ok = rust(path).rendersField(type);
      }
      requireUse(path, type, file + ':' + item.line, ok, describe(item));
    }
  }
  for (const [module, type] of [['switch', 'Label'], ['checkbox', 'Label'], ['input_group', 'Spinner'], ['toggle_group', 'Tooltip']]) {
    requireUse('src/' + module + '.rs', type, 'delegação de método');
  }
  requireUse('src/composer.rs', 'Button', 'ComposerSubmit', rust('src/composer.rs').rendersSubmit());
  return { pages: Object.keys(pages).length, examples, uses, links, errors };
}
