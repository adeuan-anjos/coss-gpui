---
name: consultar-modelos
description: Consult GPT-6.2 (Codex CLI), Gemini 4 Neon (Antigravity CLI), or Claude Opus 5.5 High (Claude Code CLI) through the user's subscriptions for web or codebase research, security audits, adversarial reviews, hard bugs or explicit help. Use for a second opinion from another model family; skip for trivial tasks.
---

# Consult other models

One script runs every call and prints only each model's final answer:

```
node .agents/skills/consultar-modelos/scripts/consultar.mjs --task <type> -f <prompt.md>
```

Write the prompt to a scratch file (or pipe it via stdin). Never pass it as an argument. Run from the repo root, or pass `--cwd`. Use `-h` for all options.

- From Codex, always request escalated permissions for the command. The sandbox blocks the network the CLIs need. `CODEX_SANDBOX_NETWORK_DISABLED=1` stays set even in escalated commands, so it doesn't tell you whether the network is blocked. Only a `[falhou: rede]` result means that.

## Pick the task; the script picks the models

| `--task` | Use for | Default model |
|---|---|---|
| `pesquisa-web` | Internet research with web search | `sol-medium` |
| `pesquisa-codigo` | Codebase research | `sol-medium` |
| `pesquisa` | Other research or a simple second opinion | `sol-medium` |
| `seguranca`, `adversaria`, `dificil` | Security audits, adversarial reviews and hard bugs | Orchestrator pair |
| `ajuda` | Explicit help after trying to solve a problem | Orchestrator pair |

- In a Claude-led session, pass `--orquestrador claude`. Audits and planning require only GPT-6.2 Astra High (`astra-high`). A second reviewer is optional (`--segundo <alias>` or `CONSULTAR_SEGUNDO_REVISOR`, e.g. `neon-xhigh` or `sol-high`); its failure never makes the call partial. The CLI rejects Claude invitees for every task under this orchestrator. Claude Code is detected when `CLAUDECODE=1`. The explicit option takes precedence.
- With the GPT orchestrator (the default outside Claude Code), the pair is Neon Xhigh and Opus 5.5 High. Each fresh audit requires both designated reviewers. A missing audit stays pending, including when Astra reaches quota. A follow-up resumes one reviewer.
- For research or help, use `-m` to override the default. For solution planning, use `--task ajuda` to get proposals from both reviewers. For research, pair Neon with Opus High or Astra. For research and help, Astra can retry with Sol at the same effort on quota errors; `--no-fallback` keeps the selected models.

## Contract with the models

- Every mode except `ajuda` tells them to report findings only, never fixes or instructions. Findings come as What / Where / When / Evidence / Severity / Confidence.
- The orchestrator decides. Verify each finding in the code before acting.
- Use `--task ajuda` for solution planning or help after an attempt. Both models may propose alternatives and experiments.

## Writing the prompt (cheap and precise)

- Give paths, not content. The models run inside the repo and read files themselves: "Audit `src/menu.rs` and what it imports directly".
- State scope and what done means: which files, which kind of problem, what to skip.
- Don't ask for their reasoning or point them at unrelated docs.
- Follow-ups: `--continue <session id from the header> -m <same alias>` keeps their context, so don't resend it.

## Output and failures

- Each block starts with `=== alias (model effort) · time · sessão <id> ===`.
- `[aviso]` lines mean an action was blocked or the CLI exited oddly: the answer may be incomplete.
- `[falhou: cota|login|rede|timeout|cli-ausente|erro]` comes with the path of the raw log. Exit 4 means only part of the required audit or help pair responded. Exit 3 means all failed, 2 means invalid usage, and 0 means success.
- On `login`, ask the user to run `codex login` or `agy` once in a terminal. Raw logs and `uso.jsonl` live in `~/.claude/consultar-modelos/`.

## Write mode

Read-only is the default for every model:

| CLI | Read-only setting |
|---|---|
| Codex | `sandbox_mode=read-only` |
| Claude | read, glob, grep |
| Neon | deny rules for file writes, plus an allowlist of read commands |

Add `--write` only when the task needs a model to edit files. Then run it in a separate `git worktree` via `--cwd`, never in a checkout with someone's uncommitted work, and review the diff yourself.

The prompts and the code the models read go to the selected provider (Google for Neon, Anthropic for Claude, OpenAI for GPT) under the user's own subscriptions.
