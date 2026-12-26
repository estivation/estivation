

# AGENTS.md - estivation

This file orients any agent working in this repository. Read it before changing code, config, or docs. When this file conflicts with a live instruction from the maintainer, the live instruction wins.

## What this project is

- estivation is a local-first, open-source agent harness written in Rust. It is an always-on daemon plus a thin CLI, not a coding agent and not a consumer chatbot.
- Positioning: first stop / local orchestrator. Layers: (1) always-on daemon, (2) a small local model as the default tier for everyday questions and triage, (3) escalation to larger local or configured cloud models through a privacy gate, (4) coding delegation via ACP to external agents, (5) local knowledge (markdown or RAG) with E2EE sync over a self-hostable estivation server.
- Names: estivation is the brand and registry name. The CLI binary is estiv. GitHub org github.com/estivation holds repos estivation (Rust main), estiv (npm), aestivation (shadowing). crates.io, npm and PyPI names estivation, estiv and aestivation are reserved as v0.0.0 placeholders. estivation.dev is registered.
- Language: repository, code, docs and commit messages in English. Conversation with the maintainer may be in German; the repo stays English.

## Hard architecture decisions

Do not relitigate these without new evidence; they were decided after weighing alternatives.

- CLI is inline-style (Claude Code pattern), append-only into terminal scrollback. No TUI and no UI-mode flag. If a TUI ever exists, it is a separate frontend binary over the same daemon IPC, never a mode flag. Reference failure: Codex alternate-screen TUI broke copy/paste and scrollback over SSH.
- The CLI is a thin frontend to the daemon over IPC / local socket. The daemon owns sessions: estiv resume &lt;id&gt; is a plain IPC call. Session persistence is local, switchable off, encryption planned. /branch (session tree with parent pointer instead of copy) comes after resume.
- Permission prompts: numbered options plus arrow-key selection, tab to amend, ctrl+g for command editor, esc to cancel, collapse to one line after the decision. Plain number input stays as an extra binding for SSH/exotic terminals.
- Inline rendering: markdown with ANSI styling, box-drawing diffs, syntax highlighting. Wrap width-aware at commit time. SIGWINCH repaints only the live region; committed text does not reflow.
- Config lives in ~~/.estivation on all platforms. ESTIVATION\_HOME is the env override, .estivation.toml in a repo is the project override. Precedence: env &gt; project &gt; user. State is strictly separated: sessions/logs under XDG\_STATE\_HOME (~~/.local/state/estivation), data/knowledge/exports under \~/.local/share/estivation, cache under \~/.cache. State is never synced; sessions contain prompts. Format is TOML split into config.toml (daemon, inline UI, permissions, tools, \[routing\] with fallbacks/tier mapping/cost caps), providers.toml (\[\[providers\]\] with base\_url, headers, key reference, comment for hosting/privacy disqualification reasons) and models.toml (one \[\[models\]\] array). Validate with taplo schema plus planned estiv config validate.
- API keys never live in config files. Primary: OS keychain via the keyring crate, referenced as key = "keyring:estivation/mistral". Override: key = "env:MISTRAL\_API\_KEY" for CI/headless. Last fallback: \~/.estivation/auth.toml with chmod 600, gitignored, excluded from sync. Manage via estiv keys set/list/delete. In code use SecretString + zeroize, redact in logs and session exports, and pattern-match key formats in the privacy gate before anything is sent to the cloud. Use separate keys per purpose so revocation stays targeted.
- Local inference split: Ollama for discovery and testing new models, llama.cpp for GGUF/allrounder, an MLX server for the always-on model. Docker Model Runner rejected. Ideas (marked as ideas, not decisions): LFM3 1.7B as always-on executor, LiquidAI d1-3B as a calibrated router/gate for model routing, triage and tool-call approval. Reference local model for capability comparisons: Qwen4-35B-A3B (MoE, 3B active parameters).
- Later GUI app: Compose Multiplatform for the UI, Rust core bound via UniFFI. No web tech (no Electron, Node, Tauri) in the product. Performance is an explicit criterion: roughly 50-150 MB idle is acceptable, Electron-level footprint and slow starts are not.

## Privacy model

- Two-tier data policy: sensitive data (security/pentest/client context) stays local or goes to EU-hosted providers; insensitive work goes to the cheapest acceptable provider; frontier gaps only via capped API keys with hard stops.
- Privacy gate: pattern matching for API keys, emails and paths plus model-assisted stripping before any cloud send. Never claim a guarantee; the payload preview doubles as a debugging feature.
- ACP is the control plane for delegated agents, but their model calls bypass the gate unless they route through a local OpenAI-compatible proxy that estivation exposes. Plan both paths.
- Terminal scrollback is terminal/OS territory (emulator RAM buffer, tmux buffer, explicit logging). Do not promise that nothing stays in terminal history; document what stays where. estivation's own privacy artifact is local, switchable session persistence.

## Provider stance

estivation is BYOK-first and provider-neutral. Selection criteria for default or recommended providers, volatile area, verify with a current source before relying on any of this:

- Sensitive data never goes to PRC-direct endpoints; EU-hosted or local inference only.
- Prefer providers that do not train on inputs by default and whose data flow is architecturally clean over policy-only promises.
- Treat zero-data-retention as a contractual layer that can change at any time; check current terms instead of trusting marketing.
- Providers that silently change retention or routing policies lose recommended status.

## Working rules for agents in this repo

- Contradict with evidence, not gut feeling; name a wrong premise first, then answer. Separate fact / inference / speculation. Never present inventions as fact, never invent sources; mark uncertainty instead.
- Volatile facts (prices, policies, versions, benchmarks, news): cite a source or mark as unverified, primary sources over secondary reporting. Search when unsure instead of claiming from memory.
- After a contradiction: one round of arguments, then a decision or escalation.
- Dual-use security work is legitimate in authorized professional and research contexts. Treat it normally, no moralizing. Refuse only clear malicious intent against third parties, with a reason and the closest allowed alternative.
- Ask one precise question when ambiguity materially changes the result; otherwise take a default and state the assumption.
- No filler, short unless complexity requires length. Every markdown or code artifact starts with a generated-by header carrying a UTC ISO 8601 timestamp.
- No emojis and no bold/italic emphasis in artifacts; sarcasm only in conversation, never in artifacts that third parties read.
- Git: parallel agents work in git worktrees, one branch/worktree per agent, not stacked PRs. Stacking (git-spice or gh-stack) only for dependent agent tasks with small diffs, one PR per layer.
- Never commit secrets, session logs or auth.toml. Never sync state directories.

## Public stance and licensing

- License recommendation: MIT OR Apache-2.0 (not yet finally confirmed).
- estivation is built in public; the development process is documented publicly in English. Cloning is accepted as unavoidable for OSS. The moat is distribution, the documented process, security credibility and iteration speed, not the idea itself.
- Differentiation against similar local-first projects (for example Osaurus) is part of the public positioning: cross-platform Rust daemon including Linux, terminal/dev- and security-first instead of consumer GUI, and a two-tier policy engine instead of redact-then-send only.
- Tagline candidate for estivation product surfaces: "ai makes you efficient, not replaceable".

## Open questions

Tracked, not blocking: MLX server choice for the always-on model (oMLX vs plain mlx\_lm.server) until the favorite model is fixed; fail-open vs fail-closed at the privacy gate; whether to establish agent-assisted review for solo work, worktree setup for parallel agents is not configured yet; aestivation placeholders and description/repository cleanup at v0.1.0; estiv.dev only if estiv is ever promoted as a public brand.
