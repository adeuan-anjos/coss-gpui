#!/usr/bin/env node
// Consulta GPT (Codex CLI), Gemini Neon (Antigravity CLI) e Claude (Claude Code CLI) com as assinaturas do usuário.
// Devolve só a resposta final de cada modelo; o resto vai para o log.
// Uso: node consultar.mjs --task <tipo> [-m alias[,alias]] [-f prompt.md | stdin] [opções]
import { spawn } from 'node:child_process';
import { existsSync, mkdirSync, readFileSync, writeFileSync, appendFileSync, rmSync } from 'node:fs';
import { homedir, tmpdir } from 'node:os';
import { join, resolve } from 'node:path';

const MODELOS = {
  'sol-medium': { cli: 'codex', id: 'gpt-6.2-sol', effort: 'medium' },
  'sol-high': { cli: 'codex', id: 'gpt-6.2-sol', effort: 'high' },
  'sol-xhigh': { cli: 'codex', id: 'gpt-6.2-sol', effort: 'xhigh' },
  'astra-medium': { cli: 'codex', id: 'gpt-6.2-astra', effort: 'medium' },
  'astra-high': { cli: 'codex', id: 'gpt-6.2-astra', effort: 'high' },
  'astra-xhigh': { cli: 'codex', id: 'gpt-6.2-astra', effort: 'xhigh' },
  'neon-high': { cli: 'agy', id: 'gemini-4-neon-high' },
  'neon-xhigh': { cli: 'agy', id: 'gemini-4-neon-xhigh' },
  'opus-medium': { cli: 'claude', id: 'claude-opus-5-5', effort: 'medium' },
  'opus-high': { cli: 'claude', id: 'claude-opus-5-5', effort: 'high' },
  'fable-medium': { cli: 'claude', id: 'claude-fable-5-2', effort: 'medium' },
  'fable-high': { cli: 'claude', id: 'claude-fable-5-2', effort: 'high' },
};

// Revisores obrigatórios de auditoria e ajuda por orquestrador. Com o Claude,
// só o Astra é obrigatório; um segundo revisor é opcional (--segundo ALIAS ou
// CONSULTAR_SEGUNDO_REVISOR) e a falha dele não reprova a consulta.
const DUPLAS = {
  claude: ['astra-high'],
  gpt: ['neon-xhigh', 'opus-high'],
};
const AUDITORIA = { modo: 'auditoria' };

const TAREFAS = {
  'pesquisa': { modelos: ['sol-medium'], modo: 'pesquisa' },
  'pesquisa-web': { modelos: ['sol-medium'], modo: 'pesquisa', web: true },
  'pesquisa-codigo': { modelos: ['sol-medium'], modo: 'pesquisa' },
  'seguranca': AUDITORIA,
  'adversaria': AUDITORIA,
  'dificil': AUDITORIA,
  'ajuda': { modo: 'ajuda' },
};

// Sem cota -> mesmo esforço no modelo reserva.
const FALLBACK = { astra: 'sol' };

const REGRAS_INFORMAR = `- Report only what you found. Never propose fixes, never write fix code, never say what should be done.
  Right: "Bug when X and Y happen". Wrong: "Bug, you should change it like this".
- Be concise: no preamble, no summary of what you did. Write locations as plain path:line (no markdown links).
- Quote code only as minimal evidence, at most 3 lines per item.`;

const PREAMBULO = {
  auditoria: `You are an independent auditor consulted by another coding agent, who decides what to do.
Rules:
${REGRAS_INFORMAR}
- For each finding, one short line per field: What | Where (path:line) | When it happens (conditions or repro) | Evidence | Severity (critical/high/medium/low) | Confidence (high/medium/low).
- Order findings by severity. If you find nothing, answer exactly "No findings" and what you checked.`,
  pesquisa: `You are a researcher consulted by another coding agent, who decides what to do.
Rules:
${REGRAS_INFORMAR}
- State facts with their source (URL or file:line). Mark anything uncertain as uncertain.
- Start with the direct answer, then supporting details.`,
  ajuda: `Another coding agent explicitly asks for your help to solve the problem below.
You may propose solutions and code. Be concise: the recommended approach first, then alternatives only if they matter.`,
};

const SOMENTE_LEITURA = '- Read-only session: do not try to edit files.';
const IDIOMA = '- Answer in the language of the task.';

const SAIDA = { ok: 0, uso: 2, falhou: 3, parcial: 4 };

function ajuda(orquestrador) {
  return `Uso: node consultar.mjs --task <tipo> [opções] [-f prompt.md]   (sem -f, lê o prompt do stdin)

Tipos: ${Object.entries(TAREFAS).map(([nome, tarefa]) => `${nome} (${(tarefa.modelos ?? DUPLAS[orquestrador]).join(' + ')})`).join(', ')}
Modelos (-m): ${Object.entries(MODELOS).filter(([alias, m]) => m.cli !== 'claude' || alias === 'opus-high').map(([alias]) => alias).join(', ')}

Opções:
  --orquestrador <claude|gpt>  Define os revisores de auditoria e ajuda. Claude: Astra Alto (obrigatório).
  --segundo <alias>   Segundo revisor opcional em auditoria e ajuda (ou CONSULTAR_SEGUNDO_REVISOR); a falha dele não reprova.
  -m, --model a[,b]   Escolhe modelos para pesquisa ou ajuda. Auditorias usam os revisores do orquestrador.
  -f, --file <arq>    Arquivo com o prompt.
  --cwd <dir>         Pasta onde os modelos trabalham (padrão: pasta atual).
  --write             Permite que os modelos editem arquivos (padrão: só leitura).
  --web               Liga a busca na web do GPT (já ligada em pesquisa-web).
  --continue <id>     Continua uma sessão anterior (exige -m com um modelo só).
  --timeout <min>     Limite por modelo (padrão: 10, 20 para xhigh).
  --no-fallback       Não troca Astra por Sol quando a cota acaba.`;
}

function orquestradorDoAmbiente() {
  return process.env.CLAUDECODE === '1' ? 'claude' : 'gpt';
}

function lerArgs(argv) {
  const o = { write: false, web: false, fallback: true, orquestrador: orquestradorDoAmbiente() };
  for (let i = 0; i < argv.length; i++) {
    const a = argv[i];
    const valor = () => {
      if (i + 1 >= argv.length) throw new Error(`${a} precisa de um valor`);
      return argv[++i];
    };
    if (a === '--task' || a === '-t') o.task = valor();
    else if (a === '-m' || a === '--model') o.model = valor();
    else if (a === '-f' || a === '--file') o.file = valor();
    else if (a === '--cwd') o.cwd = valor();
    else if (a === '--write') o.write = true;
    else if (a === '--web') o.web = true;
    else if (a === '--continue') o.continuar = valor();
    else if (a === '--timeout') o.timeout = Number(valor());
    else if (a === '--no-fallback') o.fallback = false;
    else if (a === '--orquestrador') o.orquestrador = valor();
    else if (a === '--segundo') o.segundo = valor();
    else if (a === '-h' || a === '--help') o.help = true;
    else throw new Error(`opção desconhecida: ${a}`);
  }
  return o;
}

async function lerStdin() {
  if (process.stdin.isTTY) return '';
  const partes = [];
  for await (const p of process.stdin) partes.push(p);
  return Buffer.concat(partes).toString('utf8');
}

function validar(o) {
  if (!o.task || !TAREFAS[o.task]) throw new Error(`--task inválido. Use: ${Object.keys(TAREFAS).join(', ')}`);
  if (!Object.hasOwn(DUPLAS, o.orquestrador)) throw new Error('--orquestrador deve ser claude ou gpt');
  const tarefa = TAREFAS[o.task];
  const dupla = DUPLAS[o.orquestrador];
  const segundo = (o.segundo ?? process.env.CONSULTAR_SEGUNDO_REVISOR ?? '').trim();
  const comRevisores = tarefa === AUDITORIA || o.task === 'ajuda';
  if (o.segundo && !comRevisores) throw new Error('--segundo vale só em auditoria e ajuda');
  if (segundo && !Object.hasOwn(MODELOS, segundo)) throw new Error(`segundo revisor não permitido: ${segundo}`);
  if (segundo && dupla.includes(segundo)) throw new Error(`${segundo} já é revisor obrigatório`);
  const revisores = comRevisores && segundo && !o.continuar ? [...dupla, segundo] : dupla;
  const aliases = o.model ? o.model.split(',').map((s) => s.trim()).filter(Boolean) : (tarefa.modelos ?? revisores);
  for (const a of aliases) if (!Object.hasOwn(MODELOS, a)) throw new Error(`modelo não permitido: ${a}. Use: ${Object.keys(MODELOS).join(', ')}`);
  if (new Set(aliases).size !== aliases.length) throw new Error('modelo repetido em -m');
  if (o.orquestrador === 'claude' && aliases.some((a) => MODELOS[a].cli === 'claude')) {
    throw new Error('Uma sessão conduzida pelo Claude só pode convidar modelos de outros provedores.');
  }
  if (tarefa === AUDITORIA && (aliases.some((a) => !dupla.includes(a) && a !== segundo) || (!o.continuar && !dupla.every((a) => aliases.includes(a))))) {
    throw new Error(`Auditorias com ${o.orquestrador} usam ${dupla.join(' e ')} (segundo revisor opcional: --segundo).`);
  }
  if (aliases.some((a) => MODELOS[a].cli === 'claude' && a !== 'opus-high')) throw new Error('Para Claude, use opus-high.');
  const temNeon = aliases.some((a) => a.startsWith('neon'));
  const temAstra = aliases.some((a) => a.startsWith('astra'));
  if (tarefa !== AUDITORIA && temNeon && !temAstra && !aliases.includes('opus-high') && !o.continuar) throw new Error('Em pesquisa ou ajuda, combine Neon com Opus Alto ou Astra.');
  if (o.continuar && aliases.length !== 1) throw new Error('--continue exige -m com um modelo só');
  if (o.timeout !== undefined && !(o.timeout > 0)) throw new Error('--timeout deve ser um número de minutos > 0');
  return aliases;
}

function montarPrompt(tarefa, texto, write) {
  const p = PREAMBULO[TAREFAS[tarefa].modo];
  const extras = [IDIOMA, write ? '' : SOMENTE_LEITURA].filter(Boolean).join('\n');
  return `${p}\n${extras}\n\n--- TASK ---\n${texto.trim()}\n`;
}

// --- Binários -------------------------------------------------------------

function comandoCodex() {
  if (process.env.CODEX_BIN) return { cmd: process.env.CODEX_BIN, pre: [] };
  if (process.platform === 'win32' && process.env.APPDATA) {
    const js = join(process.env.APPDATA, 'npm', 'node_modules', '@openai', 'codex', 'bin', 'codex.js');
    if (existsSync(js)) return { cmd: process.execPath, pre: [js] };
  }
  return { cmd: 'codex', pre: [] };
}

function comandoAgy() {
  if (process.env.AGY_BIN) return process.env.AGY_BIN;
  if (process.platform === 'win32' && process.env.LOCALAPPDATA) {
    const exe = join(process.env.LOCALAPPDATA, 'agy', 'bin', 'agy.exe');
    if (existsSync(exe)) return exe;
  }
  return 'agy';
}

function rodar(cmd, args, { cwd, entrada, timeoutMs, env }) {
  return new Promise((done) => {
    let out = '';
    let err = '';
    let estourou = false;
    let filho;
    try {
      filho = spawn(cmd, args, { cwd, env: env ?? process.env, windowsHide: true, stdio: ['pipe', 'pipe', 'pipe'] });
    } catch (e) {
      done({ code: -1, out, err: String(e), estourou });
      return;
    }
    const timer = setTimeout(() => { estourou = true; filho.kill(); }, timeoutMs);
    filho.stdout.on('data', (d) => { out += d; });
    filho.stderr.on('data', (d) => { err += d; });
    filho.on('error', (e) => { err += String(e); });
    filho.on('close', (code) => { clearTimeout(timer); done({ code, out, err, estourou }); });
    filho.stdin.on('error', () => {});
    filho.stdin.end(entrada ?? '');
  });
}

// --- Codex ----------------------------------------------------------------

async function chamarCodex(m, prompt, o) {
  const { cmd, pre } = comandoCodex();
  const args = [...pre];
  if (o.web) args.push('--search');
  args.push('exec');
  if (o.continuar) args.push('resume', o.continuar);
  args.push('--json', '--skip-git-repo-check', '-m', m.id,
    '-c', `model_reasoning_effort="${m.effort}"`,
    '-c', `sandbox_mode="${o.write ? 'workspace-write' : 'read-only'}"`,
    '-');
  const r = await rodar(cmd, args, { cwd: o.cwd, entrada: prompt, timeoutMs: o.timeoutMs });
  let resposta = '';
  let sessao = '';
  let uso;
  let erro = '';
  for (const linha of r.out.split(/\r?\n/)) {
    if (!linha.startsWith('{')) continue;
    let ev;
    try { ev = JSON.parse(linha); } catch { continue; }
    if (ev.type === 'thread.started') sessao = ev.thread_id;
    else if (ev.type === 'item.completed' && ev.item?.type === 'agent_message') resposta = ev.item.text;
    else if (ev.type === 'turn.completed') uso = ev.usage;
    else if (ev.type === 'error' || ev.type === 'turn.failed') erro = ev.message || ev.error?.message || JSON.stringify(ev);
  }
  if (o.continuar && !sessao) sessao = o.continuar;
  const tokens = uso ? (uso.input_tokens ?? 0) + (uso.output_tokens ?? 0) : undefined;
  // O Codex pode imprimir a resposta final e sair com 1; a resposta vale, com aviso.
  const ok = !r.estourou && !!resposta;
  const avisos = [];
  if (ok && (r.code !== 0 || erro)) avisos.push(`saiu com código ${r.code}${erro ? `: ${erro.slice(0, 200)}` : ''}`);
  const bloqueios = (r.err.match(/blocked by policy/g) ?? []).length;
  if (bloqueios) avisos.push(`${bloqueios} comando(s) bloqueado(s) pelo sandbox; a resposta pode estar incompleta`);
  return { ok, resposta, sessao, tokens, avisos, erro: ok ? '' : (erro || r.err || `código ${r.code}`), estourou: r.estourou, bruto: r };
}

// --- Antigravity ----------------------------------------------------------

// Comandos de leitura liberados no modo somente leitura. O Neon costuma usar
// `git --no-pager diff`, `git -C <pasta> ...`, `head`, `wc` e afins; fora desta
// lista o modo headless nega o comando e a resposta volta vazia.
const LEITURA = 'command(regex:^(git( --no-pager| -C \\S+| -c \\S+)* (status|log|diff|show|grep|ls-files|blame|rev-parse|branch|cat-file)|rg|grep|ls|dir|cat|type|head|tail|wc|sort|uniq|find|findstr|tree|stat|du|file|pwd|cd|pushd|popd|echo|where(\.exe)?|which|cargo (tree|metadata|search|--version)|Set-Location|Push-Location|Get-Location|Write-Output|Write-Host|Test-Path|Resolve-Path|Join-Path|Split-Path|Get-FileHash|Get-ChildItem|Get-Content|Get-Item|Get-ItemProperty|Select-String|Select-Object|Where-Object|ForEach-Object|Sort-Object|Measure-Object|Format-List|Format-Table|Out-String)( .*)?$)';
// Bloqueio explícito de comandos que escrevem, mesmo encadeados depois de um
// comando de leitura (`git diff; rm ...`).
const ESCRITA = 'command(regex:.*(\\brm\\b|\\bdel\\b|\\bmv\\b|\\bcp\\b|Remove-Item|Move-Item|Copy-Item|Rename-Item|Set-Content|Add-Content|Out-File|New-Item|Clear-Content|>|git (commit|push|reset|checkout|clean|apply|stash|restore|switch|rebase|merge|tag|am|cherry-pick|revert)).*)';

function configAgy(write) {
  return JSON.stringify({
    agentMode: write ? 'accept-edits' : '',
    toolPermission: 'request-review',
    permissions: {
      deny: write ? ['execute_url(*)'] : ['write_file(*)', 'execute_url(*)', ESCRITA],
      allow: ['read_file(*)', 'read_url(*)', LEITURA, ...(write ? ['write_file(*)'] : [])],
    },
  });
}

async function chamarAgy(m, prompt, o) {
  // Prompts longos passam por arquivo para não estourar o limite da linha de comando.
  let texto = prompt;
  let temp;
  const extra = [];
  if (prompt.length > 24000) {
    const dir = join(tmpdir(), 'consultar-modelos');
    mkdirSync(dir, { recursive: true });
    temp = join(dir, `prompt-${process.pid}-${Date.now()}.md`);
    writeFileSync(temp, prompt);
    texto = `Read the file ${temp} and follow the task it contains.`;
    extra.push('--add-dir', dir);
  }
  const segundos = Math.round(o.timeoutMs / 1000) - 5;
  const args = ['-p', texto, '--model', m.id, '--settings', configAgy(o.write),
    '--output-format', 'json', '--print-timeout', `${segundos}s`, '--disable-slash-commands', ...extra];
  if (o.continuar) args.push('--conversation', o.continuar);
  const r = await rodar(comandoAgy(), args, { cwd: o.cwd, timeoutMs: o.timeoutMs });
  if (temp) rmSync(temp, { force: true });
  let j;
  const inicio = r.out.indexOf('{');
  try { j = JSON.parse(r.out.slice(inicio)); } catch { /* sem JSON */ }
  const ok = !r.estourou && j?.status === 'SUCCESS' && !!j.response;
  return {
    ok,
    resposta: j?.response ?? '',
    sessao: j?.conversation_id ?? o.continuar ?? '',
    tokens: j?.usage?.total_tokens,
    avisos: j?.denied_actions?.length
      ? [`ações bloqueadas pelo modo somente leitura (${j.denied_actions.map((d) => d.display_name || d.action).join(', ')}); a resposta pode estar incompleta`]
      : [],
    erro: ok ? '' : erroAgy(j, r),
    estourou: r.estourou,
    bruto: r,
  };
}

// "SUCCESS" com resposta vazia quase sempre é um comando negado pelo modo
// headless: diga isso em vez de repetir o status.
function erroAgy(j, r) {
  if (j?.error) return j.error;
  if (j?.status === 'SUCCESS' && !j.response) {
    const negadas = (j.denied_actions ?? []).map((d) => d.display_name || d.action).join(', ');
    return negadas
      ? `resposta vazia: o modo somente leitura negou ${negadas}. Peça ao modelo para ler arquivos com read_file ou use só comandos da lista LEITURA; para continuar, use --continue com a sessão.`
      : 'resposta vazia';
  }
  return j?.status || r.err || r.out || `código ${r.code}`;
}

// --- Claude Code ----------------------------------------------------------

// Variáveis de uma sessão Claude Code em andamento confundem o CLI filho.
function ambienteClaude() {
  const env = { ...process.env };
  for (const k of Object.keys(env)) if (/^(CLAUDECODE|CLAUDE_CODE_|CLAUDE_AGENT_SDK_|CLAUDE_PID)/.test(k)) delete env[k];
  return env;
}

async function chamarClaude(m, prompt, o) {
  const ferramentas = o.write ? ['Read', 'Grep', 'Glob', 'Edit', 'Write'] : ['Read', 'Grep', 'Glob'];
  const args = ['-p', '--model', m.id, '--effort', m.effort, '--output-format', 'json',
    '--strict-mcp-config', '--tools', ...ferramentas];
  if (o.write) args.push('--permission-mode', 'acceptEdits');
  if (o.continuar) args.push('--resume', o.continuar);
  const r = await rodar(process.env.CLAUDE_BIN || 'claude', args, { cwd: o.cwd, entrada: prompt, timeoutMs: o.timeoutMs, env: ambienteClaude() });
  let j;
  try { j = JSON.parse(r.out.slice(r.out.indexOf('{'))); } catch { /* sem JSON */ }
  const ok = !r.estourou && !!j && !j.is_error && j.subtype === 'success' && !!j.result;
  const negadas = j?.permission_denials ?? [];
  return {
    ok,
    resposta: j?.result ?? '',
    sessao: j?.session_id ?? o.continuar ?? '',
    tokens: j?.usage ? (j.usage.input_tokens ?? 0) + (j.usage.cache_read_input_tokens ?? 0) + (j.usage.cache_creation_input_tokens ?? 0) + (j.usage.output_tokens ?? 0) : undefined,
    avisos: negadas.length ? [`${negadas.length} ação(ões) negada(s) pelo modo somente leitura; a resposta pode estar incompleta`] : [],
    erro: ok ? '' : (j?.result || j?.api_error_status || j?.subtype || r.err || r.out || `código ${r.code}`),
    estourou: r.estourou,
    bruto: r,
  };
}

// --- Execução -------------------------------------------------------------

function classificar(res) {
  if (res.estourou) return 'timeout';
  const t = String(res.erro);
  if (/rate.?limit|quota|429|usage limit|exceeded|capacity|spend.?cap|cota/i.test(t)) return 'cota';
  if (/auth|login|401|403|unauthori[sz]ed|credential/i.test(t)) return 'login';
  if (/ENOENT|not recognized|não é reconhecido/i.test(t)) return 'cli-ausente';
  if (/ENOTFOUND|EAI_AGAIN|ECONNREFUSED|ECONNRESET|ENETUNREACH|EACCES.*connect|network|fetch failed|error sending request|stream disconnected|dns/i.test(t)) return 'rede';
  if (/timed? ?out|deadline/i.test(t)) return 'timeout';
  return 'erro';
}

// O Codex repassa CODEX_SANDBOX_NETWORK_DISABLED até para comandos com permissão elevada,
// então a variável só serve de dica depois de uma falha de rede, nunca para bloquear antes.
const DICA_REDE = process.env.CODEX_SANDBOX_NETWORK_DISABLED === '1'
  ? ' (rodando sob o Codex: se o comando não teve permissão elevada, o sandbox bloqueou a rede)'
  : '';

const DIR_LOG = join(homedir(), '.claude', 'consultar-modelos');

function registrar(alias, tarefa, res, ms) {
  try {
    mkdirSync(DIR_LOG, { recursive: true });
    const quando = new Date().toISOString();
    const nome = `${quando.replace(/[:.]/g, '-')}-${tarefa}-${alias}.log`;
    writeFileSync(join(DIR_LOG, nome), `exit=${res.bruto?.code}\n--- stdout ---\n${res.bruto?.out ?? ''}\n--- stderr ---\n${res.bruto?.err ?? ''}`);
    appendFileSync(join(DIR_LOG, 'uso.jsonl'), JSON.stringify({ quando, tarefa, alias, ok: res.ok, motivo: res.ok ? undefined : classificar(res), segundos: Math.round(ms / 1000), tokens: res.tokens, sessao: res.sessao }) + '\n');
    return join(DIR_LOG, nome);
  } catch {
    return '';
  }
}

async function consultar(alias, prompt, o) {
  const m = MODELOS[alias];
  const inicio = Date.now();
  const chamar = { codex: chamarCodex, agy: chamarAgy, claude: chamarClaude }[m.cli];
  let res = await chamar(m, prompt, o);
  // Falha transitória do backend ao abrir a conversa: uma nova tentativa costuma passar.
  if (!res.ok && !res.estourou && /failed to start conversation|empty conversation id/i.test(String(res.erro))) {
    registrar(alias, o.task, res, Date.now() - inicio);
    res = await chamar(m, prompt, o);
    if (res.ok) (res.avisos ??= []).push('a primeira tentativa falhou ao abrir a conversa; esta é a segunda');
  }
  const ms = Date.now() - inicio;
  const log = registrar(alias, o.task, res, ms);
  return { alias, ...res, ms, log };
}

function cabecalho(r, nota) {
  const m = MODELOS[r.alias];
  const partes = [`${r.alias} (${m.id}${m.effort ? ` ${m.effort}` : ''})`, `${Math.round(r.ms / 1000)}s`];
  if (r.sessao) partes.push(`sessão ${r.sessao}`);
  if (nota) partes.push(nota);
  return `=== ${partes.join(' · ')} ===`;
}

async function principal() {
  let o;
  try {
    o = lerArgs(process.argv.slice(2));
  } catch (e) {
    console.error(`[erro] ${e.message}\n\n${ajuda(orquestradorDoAmbiente())}`);
    return SAIDA.uso;
  }
  if (o.help) { console.log(ajuda(Object.hasOwn(DUPLAS, o.orquestrador) ? o.orquestrador : orquestradorDoAmbiente())); return SAIDA.ok; }

  let aliases;
  let texto;
  try {
    aliases = validar(o);
    texto = o.file ? readFileSync(resolve(o.file), 'utf8') : await lerStdin();
    if (!texto.trim()) throw new Error('prompt vazio: use -f <arquivo> ou envie pelo stdin');
  } catch (e) {
    console.error(`[erro] ${e.message}`);
    return SAIDA.uso;
  }

  o.cwd = resolve(o.cwd ?? process.cwd());
  o.web = o.web || !!TAREFAS[o.task].web;
  const prompt = montarPrompt(o.task, texto, o.write);

  const resultados = await Promise.all(aliases.map(async (alias) => {
    const opcoes = { ...o, timeoutMs: (o.timeout ?? (MODELOS[alias].effort === 'xhigh' || alias.endsWith('xhigh') ? 20 : 10)) * 60000 };
    let r = await consultar(alias, prompt, opcoes);
    if (!r.ok && TAREFAS[o.task] !== AUDITORIA && o.fallback && !o.continuar && classificar(r) === 'cota') {
      const familia = alias.split('-')[0];
      const reserva = FALLBACK[familia] && `${FALLBACK[familia]}-${MODELOS[alias].effort}`;
      if (reserva && MODELOS[reserva] && !aliases.includes(reserva)) {
        const r2 = await consultar(reserva, prompt, opcoes);
        r2.nota = `no lugar de ${alias} (cota esgotada)`;
        return r2;
      }
    }
    return r;
  }));

  const blocos = [];
  for (const r of resultados) {
    if (r.ok) {
      let corpo = r.resposta.trim();
      for (const aviso of r.avisos ?? []) corpo += `\n[aviso] ${aviso}`;
      blocos.push(`${cabecalho(r, r.nota)}\n${corpo}`);
    } else {
      const resumo = r.estourou ? `passou de ${Math.round(r.ms / 1000)}s; aumente --timeout (minutos)` : String(r.erro).trim().split(/\r?\n/).filter(Boolean).slice(-3).join(' | ').slice(0, 400);
      const motivo = classificar(r);
      const dica = motivo === 'rede' ? DICA_REDE : '';
      blocos.push(`${cabecalho(r, r.nota)}\n[falhou: ${motivo}] ${resumo}${dica}\n[log] ${r.log}`);
    }
  }
  console.log(blocos.join('\n\n'));
  if (!resultados.some((r) => r.ok)) return SAIDA.falhou;
  const obrigatorios = DUPLAS[o.orquestrador];
  const duplaObrigatoria = (TAREFAS[o.task] === AUDITORIA || o.task === 'ajuda') && obrigatorios.every((a) => aliases.includes(a));
  return duplaObrigatoria && resultados.some((r) => !r.ok && obrigatorios.includes(r.alias)) ? SAIDA.parcial : SAIDA.ok;
}

process.exitCode = await principal();
