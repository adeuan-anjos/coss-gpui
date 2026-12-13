// Controles do verificador. Só alteram strings, sem escrever no checkout.
import assert from 'node:assert/strict';
import { rustModule } from './rust-composition.mjs';
import { webReader } from './web-composition.mjs';
import { attachmentControls, checkExample } from './composition.mjs';

export function reuseTests(src) {
  const web = webReader(src)('test.tsx', [
    'import {Button as Action} from "@/registry/default/ui/button";',
    'import {Composer} from "@/registry/default/ui/composer";',
    'const example = <Composer>',
    '  {/* <Action/> */}',
    '  <Action aria-label="Attach" variant="ghost" size="icon"><PaperclipIcon /></Action>',
    '  <Action aria-label="Send" size="icon"><ArrowUpIcon /></Action>',
    '</Composer>;',
  ].join('\n'));
  assert.equal(web.length, 3);
  const source = [
    'use coss_gpui::{Composer, Button as Action};',
    'fn unused() -> Button { Action::new(id).icon(IconName::Paperclip) }',
    'fn attach(icon: IconName, label: &str) -> Button {',
    '    Action::new(id).size(ButtonSize::Icon).variant(ButtonVariant::Ghost).icon(icon).accessibility_label(label)',
    '}',
    'const VIEW: Preview = Preview { id: "sample",',
    '    code: r#"Action::new(id).icon(IconName::Paperclip)"#,',
    '    render: |_, _, _| {',
    '        let send = || Action::new(id).size(ButtonSize::Icon).icon(IconName::ArrowUp).accessibility_label("Send");',
    '        let first = attach(IconName::Paperclip, "Attach");',
    '        Composer::new(state).child(first).child(send())',
    '    },',
    '};',
  ].join('\n');
  const check = code => checkExample({ module: 'example.rs', file: 'source.tsx', id: 'sample', web, rust: rustModule(code) }).errors;
  assert.deepEqual(check(source), []);
  assert.deepEqual(check(source.replace('Action::new(id).size', 'let b = Action::new(id); let b = b.size')
    .replace('.icon(icon)', '; b.icon(icon)')), []);
  const duplicate = source.replace('attach(IconName::Paperclip, "Attach")', 'send()');
  assert.match(check(duplicate).join(), /source.tsx:5 exige Button · Attach/);
  for (const [before, after] of [
    ['ButtonVariant::Ghost', 'ButtonVariant::Outline'],
    ['"Attach"', '"Send"'],
    ['.child(first)', '.child(custom())'],
    ['Action::new(id).size', 'crate::kit::base::Button::new(id).size'],
    ['Action::new(id).size', 'div().size'],
    ['Action::new(id).size', 'CustomButton::new(id).size'],
    ['Button as Action', 'Button as Other'],
    ['use coss_gpui::{Composer, Button as Action};', 'use coss_gpui::Composer; use custom::Button as Action;'],
    ['Action::new(id).size', 'custom::Button::new(id).size'],
  ]) assert.ok(check(source.replace(before, after)).length, after);
  const manual = [
    'fn f(){ div().cursor_pointer().on_click(h) }',
    'fn f(){ let b=div().hover(style); let y=b; y.on_click(h) }',
    'fn f(){ let b=div().on_mouse_down(key,h); let b=b.active(style); }',
    'fn base(){ let b=div().cursor_pointer(); b } fn f(){ base().on_click(h) }',
    'fn bind(b:Div){b.on_click(h)} fn f(){let x=div().cursor_pointer();bind(x)}',
    'fn f(){ let b=h_flex().cursor_pointer(); b.when(ok, |v| v.on_click(h)) }',
  ];
  for (const code of manual) assert.equal(rustModule(code).buttons().length, 1, code);
  for (const code of [
    'fn f(){let b=div().cursor_pointer(); let b=Button::new(id); b.on_click(h)}',
    'fn f(){div().cursor_pointer().child(Button::new(id).on_click(h))}',
    'fn f(){let b=div().cursor_pointer();} fn g(){ b.on_click(h) }',
    '/* div().cursor_pointer().on_click(h) */ const A:&str=r#"div().hover(h).on_click(h)"#;',
  ]) assert.deepEqual(rustModule(code).buttons(), [], code);
  // Remover uma das duas chamadas deve quebrar o contrato, mesmo quando
  // a definição do auxiliar e a outra chamada permanecem intactas.
  const module = 'use crate::button::Button; fn action() -> Button { Button::new(id) } impl View { fn render(){action();action();} }';
  const buttons = s => rustModule(s).pieces().out.filter(p => p.id === 'Button').length;
  assert.equal(buttons(module), 2);
  assert.equal(buttons(module.replace('action();', 'other();')), 1);
  assert.equal(buttons(module.replaceAll('action();', 'other();')), 0);
  const repeated = 'use coss_gpui::Button; const P: Preview = Preview { id: "rows", render: |_| { ' +
    'let actions = [a,b,c]; actions.map(|id| Button::new(id)) } };';
  assert.equal(rustModule(repeated).pieces('rows').out[0].times, 3);
  adversarialTests(src);
}

function adversarialTests(src) {
  const parse = webReader(src);
  const buttons = 'import * as UI from "@/registry/default/ui/button";';
  const composer = 'import {Composer, ComposerActions, ComposerActionGroup, ComposerSubmit} from "@/registry/default/ui/composer";';
  const example = [
    buttons, composer,
    'function Unused(){ return <UI.Button/> }',
    'export default function Demo(){ return <Composer><ComposerActions>',
    '<ComposerActionGroup><UI.Button aria-label="Attach" size="icon"><PaperclipIcon/></UI.Button></ComposerActionGroup>',
    '<ComposerActionGroup><ComposerSubmit render={<UI.Button aria-label="Send" size="icon"><ArrowUpIcon/></UI.Button>} /></ComposerActionGroup>',
    '</ComposerActions></Composer> }',
  ].join('\n');
  const web = parse('demo.tsx', example);
  assert.equal(web.filter(x => x.type === 'Button').length, 2);
  const build = (body, extra = '') => [
    'use coss_gpui::{kit, Button, Composer, ComposerActions, ComposerActionGroup, ComposerSubmit};',
    'type SharedButton = Button;',
    'fn attach() -> Button { SharedButton::new(id).icon(IconName::Paperclip).size(ButtonSize::Icon).accessibility_label("Attach") }',
    'fn send() -> Button { Button::new(id).icon(IconName::ArrowUp).size(ButtonSize::Icon).accessibility_label("Send") }',
    'const VIEW: Preview = Preview { id:"demo", render: |_| {', extra, body, '} };',
  ].join('\n');
  const check = (code, items = web) => checkExample({
    module: 'demo.rs', id: 'demo', file: 'demo.tsx', web: items, rust: rustModule(code),
  }).errors;
  const actions = (a, b) => 'Composer::new(s).actions(ComposerActions::new()' +
    '.group(ComposerActionGroup::new().child(' + a + '))' +
    '.group(ComposerActionGroup::new().child(ComposerSubmit::new(s, ' + b + '))))';
  assert.deepEqual(check(build(actions('attach()', 'send()'))), []);
  assert.deepEqual(check(build(actions('first', 'second'), 'let first: Button = attach(); let second = send();')), []);
  for (const code of [
    build(actions('send()', 'attach()')),
    build(actions('div()', 'send()'), 'let first = attach(); drop(first);'),
    build(actions('div()', 'send()'), 'let _unused: Button = attach();'),
    build(actions('{ attach(); div() }', 'send()')),
    build(actions('div()', 'send()'), 'let x = attach(); let y = x;'),
    build(actions('div()', 'send()'), 'let mut unused = attach();'),
    build(actions('if !plain { attach() } else { custom() }', 'send()'), 'let plain = true;'),
    build(actions('if cx.cond() { attach() } else { custom() }', 'send()')),
    build(actions('if plain { custom() } else { attach() }', 'send()'), 'let plain = true;'),
    build(actions('if dynamic { custom() } else { attach() }', 'send()')),
    build(actions('attach()', 'send()')).replace('SharedButton = Button', 'SharedButton = custom::Button'),
  ]) assert.ok(check(code).length, code);
  const closure = 'fn f(){let base = || div().id(id).cursor_pointer().child(icon); base().on_click(handler)}';
  assert.equal(rustModule(closure).buttons().length, 1);

  const many = parse('list.tsx', buttons + 'export default function List(){return <>{[1,2,3].map(id => <UI.Button key={id}/>)}</>}');
  assert.equal(many[0].times, 3);
  assert.ok(check(build('Button::new(id)'), many).length);
  assert.deepEqual(check(build('[1,2,3].map(|id| Button::new(id))'), many), []);
  const sibling = parse('siblings.tsx', buttons + 'const preview = <><UI.Button/><SearchIcon/></>;');
  assert.equal(sibling[0].icon, undefined);
  assert.deepEqual(check(build('Button::new(id)'), sibling), []);

  const submit = 'use crate::button::Button; struct ComposerSubmit { button: Button } ' +
    'impl RenderOnce for ComposerSubmit { fn render(self){let b = self.button; div().child(b.on_click(send))} }';
  assert.ok(rustModule(submit).rendersSubmit());
  assert.ok(!rustModule(submit.replace('b.on_click(send)', 'div()')).rendersSubmit());
  for (const type of ['Input', 'Textarea']) {
    const field = 'use crate::' + type.toLowerCase() + '::' + type + '; enum Control {' + type + '(' + type + ')} ' +
      'impl RenderOnce for InputGroup { fn render(self){let (focus,control) = match control { Control::' +
      type + '(mut inner) => { (focus,inner.into_any_element()) } }; let row = div().child(control); div().child(row) } }';
    assert.ok(rustModule(field).rendersField(type));
    for (const [a, b] of [['inner.into_any_element()', 'div().into_any_element()'], ['child(control)', 'child(div())'],
      ['child(row)', 'child(div())']]) assert.ok(!rustModule(field.replace(a, b)).rendersField(type));
  }
  const local = 'impl RenderOnce for Drawer { fn render(self){ div().child(custom::Button::new(id)) } }';
  assert.ok(!rustModule(local).pieces().out.some(p => p.id === 'Button'));
  const clip = 'Button::new(id).icon(IconName::Paperclip).size(ButtonSize::Icon).variant(ButtonVariant::Ghost)';
  const chat = 'use crate::{Button, Menu, Tooltip}; impl RenderOnce for ChatComposer { fn render(self){' +
    'div().child(Tooltip::new(id,' + clip + '.on_click(h))).child(Menu::new(id,Tooltip::new(id,' + clip + '))) }}';
  const attachments = s => attachmentControls(rustModule(s).pieces().out).map(x => !!x.found);
  assert.deepEqual(attachments(chat), [true, true]);
  assert.deepEqual(attachments(chat.replace(clip, 'CustomIconButton::new(id)')), [false, true]);
  assert.deepEqual(attachments(chat.replaceAll(clip, 'custom::' + clip)), [false, false]);
  assert.deepEqual(attachments(chat.replace('Menu::new', 'Tooltip::new')), [true, false]);
}
