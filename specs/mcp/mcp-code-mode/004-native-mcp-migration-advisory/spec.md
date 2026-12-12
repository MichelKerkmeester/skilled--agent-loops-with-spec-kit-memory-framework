---
title: "Feature Specification: Advise the AI at session start to ask the user whether native MCP servers should move into the Code Mode UTCP config"
description: "A native MCP server registered beside code_mode loads every one of its tool schemas into each session, and nothing tells the model or the user it is there. This packet adds one session-start advisory, shared across runtimes, that names those servers and tells the model to ask the user whether to move them into .utcp_config.json."
trigger_phrases:
  - "native mcp migration advisory"
  - "advise the ai at session start to ask"
  - "native mcp server detection"
  - "move mcp to code mode"
importance_tier: "normal"
contextType: "implementation"
---
<!-- SPECKIT_TEMPLATE_SOURCE: spec-core | v2.4 -->
# Feature Specification: Advise the AI at session start to ask the user whether native MCP servers should move into the Code Mode UTCP config

<!-- SPECKIT_LEVEL: 2 -->
---

<!-- ANCHOR:metadata -->
## 1. METADATA

| Field | Value |
|-------|-------|
| **Level** | 2 |
| **Priority** | P1 |
| **Status** | Complete |
| **Created** | 2026-12-11 |
| **Branch** | `worktrees/675-native-mcp-advisory` |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:problem -->
## 2. PROBLEM & PURPOSE

### Problem Statement
Code Mode keeps one native MCP server, `code_mode`, and reaches every other server through `.utcp_config.json` manuals, so their tool schemas stay out of the context window. A server someone adds straight to a runtime's native MCP config bypasses that and loads all its tool schemas into every session, and no hook notices: `mcp-route-guard` only warns per call, after the tokens are spent, and reads no config file.

### Purpose
At session start the model learns which native MCP servers sit beside `code_mode` and is told to ask the user whether to move them into `.utcp_config.json`, and it never moves anything on its own.
<!-- /ANCHOR:problem -->

<!-- ANCHOR:measured-behavior -->
### Measured Behavior
```text
$ python3 native-mcp-baseline.py   # run from the repository root, 2026-12-11
.mcp.json: ['code_mode']
.claude/mcp.json: ['code_mode']
opencode.json mcp: ['code_mode']
.codex/config.toml: ['code_mode']
.cursor/mcp.json: ['code_mode']
.devin/mcp_config.json: ['code_mode']
.pi/mcp.json: ['code_mode']
~/.claude.json mcpServers: ['figma-remote']
~/.codex/config.toml: ['computer-use', 'node_repl']
~/.cursor/mcp.json: absent
~/.pi/agent/mcp.json: absent
~/.config/opencode/opencode.json: absent
exit=0
```
Every project-level config holds only `code_mode`. Three native servers sit at user level today: `figma-remote` for Claude Code and `computer-use` and `node_repl` for Codex. No session-start hook reports any of them.
<!-- /ANCHOR:measured-behavior -->

---

<!-- ANCHOR:scope -->
## 3. SCOPE

### In Scope
- Add one shared scanner that reads the native MCP config files of the current runtime at project and user scope and lists every server other than `code_mode`, labeling each as a duplicate of an existing `.utcp_config.json` manual or a candidate to move.
- Emit one model-facing advisory that names those servers and tells the model to ask the user whether to move them, pointing at `mcp-code-mode` for the steps.
- Deliver that advisory at session start on Claude Code, Codex, Cursor and Devin through `hook-registry.json` bindings, and on Pi and OpenCode through one entry file each, each on the runtime's model-visible channel.
- Keep a per-repository declined list so a server the user said no to is not raised again, and give the concern a hook-flags kill switch.

### Out of Scope
- Moving any server - the user decides, and the move edits config files the hook must never touch.
- Mistral Vibe and DeepSeek Harness - Vibe's config has no MCP section and DSH mounts `code_mode` only through an opt-in patch, so neither has a native server to find.
- Claude.ai connectors (`mcp__claude_ai_*`) - they live in no config file and cannot be moved.

### Files to Change

| File Path | Change Type | Description |
|-----------|-------------|-------------|
| `.skilled/hooks/native-mcp-advisory/lib/native-mcp-advisory.cjs` | Create | Scanner, classifier, declined list and advisory text |
| `.skilled/hooks/native-mcp-advisory/lib/native-mcp-advisory.test.cjs` | Create | Unit tests for every config shape and the declined list |
| `.skilled/hooks/native-mcp-advisory/cli/native-mcp-advisory.cjs` | Create | Runner the shell runtimes call, with `--runtime` and `--decline` |
| `.skilled/hooks/native-mcp-advisory/pi/native-mcp-advisory.ts` | Create | Pi `session_start` handler using `pi.sendMessage` |
| `.pi/extensions/native-mcp-advisory.ts` | Create | Pi entry that re-exports the handler |
| `.opencode/plugins/native-mcp-advisory.js` | Create | OpenCode plugin using the system-prompt transform |
| `.skilled/hooks/native-mcp-advisory/README.md` | Create | Concern doc in the shape of the sibling hook READMEs |
| `.skilled/skills/system-spec-kit/runtime/cli/runtime-mirrors/hook-registry.json` | Modify | One hook entry with SessionStart bindings for four runtimes |
| `.claude/settings.json`, `.codex/hooks.json`, `.cursor/hooks.json`, `.devin/hooks.v1.json` | Modify | Regenerated by `sync-hook-registrations.cjs`, never hand-edited |
| `.skilled/hooks/hook-flags.env.example`, `.env.example` | Modify | Document the kill switch |
| `.skilled/hooks/README.md`, `.skilled/hooks/coverage-rationale.md`, `.pi/extensions/README.md`, `.opencode/plugins/README.md`, `.opencode/plugins/ARCHITECTURE.md`, `.skilled/skills/system-spec-kit/runtime/ENV-REFERENCE.md` | Modify | List the new concern where every sibling concern is listed, added during implementation once these indexes turned up |
<!-- /ANCHOR:scope -->

---

<!-- ANCHOR:requirements -->
## 4. REQUIREMENTS
REQ ids run in one sequence across the P0 and P1 tables. A new requirement takes the highest REQ id plus one. validate.sh does not link ids between files.

### P0 - Blockers (MUST complete)

| ID | Requirement |
|----|-------------|
| REQ-001 | The scanner reads each runtime's native config at project scope (`.mcp.json` and `.claude/mcp.json` for Claude Code, the `mcp` key of `opencode.json`, `[mcp_servers.*]` tables of `.codex/config.toml`, `.cursor/mcp.json`, `.devin/mcp_config.json` and its uncommitted `.devin/mcp_config.local.json`, `.pi/mcp.json`) and returns every server name except `code_mode` and the framework's own servers that `mcp-route-guard`'s `isInternalServerToken` exempts (names starting `system_` or `mk_`), since those are Skilled's own and never move to Code Mode. |
| REQ-002 | The scanner also reads user scope where the path is documented: `~/.claude.json` top-level and current-project `mcpServers`, `~/.codex/config.toml`, `~/.cursor/mcp.json`, `~/.config/devin/mcp_config.json` (the path the Devin CLI names as its user-level config), `~/.pi/agent/mcp.json` and `~/.config/opencode/opencode.json`. Run against the baseline above it reports `figma-remote` for Claude Code and `computer-use` and `node_repl` for Codex. |
| REQ-003 | Each reported server is labeled `duplicate` when `.utcp_config.json` has a manual of the same family, using `mcp-route-guard`'s name normalization, or when its normalized name extends a manual's name past a separator (`figma-remote` beside a `figma` manual), and `candidate` otherwise. A duplicate line names the covering manual and asks the user to confirm it offers the needed tools before the native entry is removed. |
| REQ-004 | The advisory is one block that names each server with its file and label and tells the model to ask the user whether to move the servers into `.utcp_config.json`, and to move nothing without a yes. With no server to report it prints nothing. |
| REQ-005 | The advisory reaches the model on each runtime: Claude Code SessionStart stdout, Codex and Devin `hookSpecificOutput.additionalContext`, Cursor `agent_message`, Pi `pi.sendMessage` with `display: false`, OpenCode the `experimental.chat.system.transform` output. |
| REQ-006 | The hook never writes a native config or `.utcp_config.json`, and every error path exits 0 with no advisory. |

### P1 - Required (complete OR user-approved deferral)

| ID | Requirement |
|----|-------------|
| REQ-007 | `native-mcp-advisory.cjs --decline <server>` records the server in a declined list under `.skilled/skills/.state/`, and a declined server is left out of later advisories. The advisory names that command. |
| REQ-008 | `SYSTEM_NATIVE_MCP_ADVISORY_DISABLED=1`, read through hook-flags, and `SYSTEM_HOOKS_DISABLED=1` each turn the advisory off on all six runtimes. |
| REQ-009 | The four shell bindings live in `hook-registry.json` and `sync-hook-registrations.cjs --check` passes after the sync writes them. |
| REQ-010 | A candidate server whose config is a remote URL is labeled with a note that moving it means wrapping the URL in a stdio `mcp-remote` manual, as `mcp-code-mode/references/configuration.md` documents. |

> Acceptance criteria for these requirements live in `acceptance-criteria.md`,
> which is the document that decides whether this packet may close.
<!-- /ANCHOR:requirements -->

---

<!-- ANCHOR:success-criteria -->
## 5. SUCCESS CRITERIA

- **SC-001**: On this machine the Claude Code SessionStart run prints an advisory naming `figma-remote`, and the Codex run names `computer-use` and `node_repl`.
- **SC-002**: With only `code_mode` configured, every runtime adapter emits no advisory.
- **SC-003**: The unit suite for the scanner passes, and `sync-hook-registrations.cjs --check` exits 0.
<!-- /ANCHOR:success-criteria -->

---

<!-- ANCHOR:risks -->
## 6. RISKS & DEPENDENCIES

| Type | Item | Impact | Mitigation |
|------|------|--------|------------|
| Dependency | `mcp-route-guard`'s family normalization in `lib/mcp-route-guard.cjs` | A duplicate is labeled `candidate` if the scanner normalizes names differently | Import the same functions instead of copying them |
| Risk | Reading `~/.claude.json` exposes other projects' settings or secrets in env blocks | High | Read only server names, never `env` or `headers` values, and print no value |
| Risk | The advisory repeats every session and becomes noise | Med | The declined list, and the kill switch |
| Risk | A slow or huge config delays session start | Low | Synchronous reads with a size cap, inside the binding's existing timeout |
<!-- /ANCHOR:risks -->

---

<!-- ANCHOR:nfr -->
## L2: NON-FUNCTIONAL REQUIREMENTS
<!-- /ANCHOR:nfr -->

### Performance
- **NFR-P01**: The shell runner finishes in under 500 ms on this machine, well inside the 5-second binding timeout.
- **NFR-P02**: A config file over 5 MB is skipped rather than parsed.

### Security
- **NFR-S01**: The advisory and every log line carry server names and file paths only, never an `env`, `headers` or token value.
- **NFR-S02**: The declined list stores server names only.

### Reliability
- **NFR-R01**: A missing, unreadable or malformed config file is skipped and the others are still read.
- **NFR-R02**: Every adapter fails open: an exception yields no advisory and never blocks session start.

---

<!-- ANCHOR:edge-cases -->
## L2: EDGE CASES

- Empty input: no native config file exists, or each holds only `code_mode`, and the runner prints nothing and exits 0.
- Maximum input: a config with many servers lists each once, deduplicated across project and user scope, in one advisory block.
- Failure path: malformed JSON or TOML in one file skips that file, and the runner still exits 0.
<!-- /ANCHOR:edge-cases -->

---

<!-- ANCHOR:complexity -->
## L2: COMPLEXITY ASSESSMENT

| Dimension | Score | Notes |
|-----------|-------|-------|
| Scope | 13/25 | About 16 files and 700 lines across six runtimes, most of it thin adapters |
| Risk | 8/25 | Read-only, fail-open, no config is written |
| Research | 6/20 | Output channels are verified per runtime; user-level paths partly documented |
| **Total** | **27/70** | **Level 2** |
<!-- /ANCHOR:complexity -->

---

<!-- ANCHOR:questions -->
## 10. OPEN QUESTIONS

- Does Codex's SessionStart accept `hookSpecificOutput.additionalContext` the way `runtime/hooks/codex/shared.ts` emits it for its own session start? Decision: follow that file's envelope, which the existing Codex session-start hook already uses.
- Should a `duplicate` server read as more urgent than a `candidate`? Decision: yes, the advisory lists duplicates first, since a manual already covers the service. The line still names the manual, because a related name can be a different package with other tools.
<!-- /ANCHOR:questions -->

---
