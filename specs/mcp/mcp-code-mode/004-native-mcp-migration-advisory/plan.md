---
title: "Implementation Plan: Advise the AI at session start to ask the user whether native MCP servers should move into the Code Mode UTCP config"
description: "One read-only scanner in .skilled/hooks/native-mcp-advisory/lib/ lists native MCP servers beside code_mode, and thin per-runtime adapters put its one advisory on each runtime's model-visible session-start channel. A node --test suite and captured adapter runs prove it."
trigger_phrases:
  - "native mcp migration advisory plan"
importance_tier: "normal"
contextType: "implementation"
---
<!-- SPECKIT_TEMPLATE_SOURCE: plan-core | v2.4 -->
# Implementation Plan: Advise the AI at session start to ask the user whether native MCP servers should move into the Code Mode UTCP config

<!-- SPECKIT_LEVEL: 2 -->

---

<!-- ANCHOR:summary -->
## 1. SUMMARY
<!-- FILL: Fill the stack row and write three sentences: what changes, where, and how you will prove it. GOOD: Change one bash script. Add one `--keep <n>` option. Prove it with an archive count. WEAK: This plan describes the implementation. -->

### Technical Context

| Aspect | Value |
|--------|-------|
| **Language/Stack** | Node.js CommonJS for the core and runner, TypeScript for the Pi entry, ES module JavaScript for the OpenCode plugin |
| **Framework** | Skilled hook platform: `hook-registry.json`, `sync-hook-registrations.cjs`, `hook-flags.cjs` |
| **Storage** | One JSON declined list under `.skilled/skills/.state/native-mcp-advisory/` (gitignored) |
| **Testing** | `node --test`, the runner the sibling `mcp-route-guard` suite uses |

### Overview
A new concern folder, `.skilled/hooks/native-mcp-advisory/`, holds a scanner that reads each runtime's native MCP config at project and user scope and returns every server other than `code_mode`, labeled `duplicate` or `candidate` against `.utcp_config.json`. Each runtime gets a thin adapter that renders the one advisory on its model-visible session-start channel. A `node --test` suite covers the scanner, and captured runs on this machine prove each adapter.
<!-- /ANCHOR:summary -->

---

<!-- ANCHOR:quality-gates -->
## 2. QUALITY GATES
<!-- FILL: Turn each gate into a check a command can answer. Keep the boxes unticked until they pass. GOOD: `ls scripts/rotate-logs.sh` prints the path and `ls logs/archive | wc -l` prints 10 before the task starts. WEAK: The team agrees the plan is ready. -->

### Definition of Ready
- [ ] Problem statement clear and scope documented
- [ ] Success criteria measurable
- [ ] Dependencies identified

### Definition of Done
- [ ] All acceptance criteria met
- [ ] `node --test .skilled/hooks/native-mcp-advisory/lib/native-mcp-advisory.test.cjs` exits 0, and `node .skilled/skills/system-spec-kit/runtime/cli/runtime-mirrors/sync-hook-registrations.cjs --check` exits 0
- [ ] Docs updated (spec/plan/tasks)
<!-- /ANCHOR:quality-gates -->

---

<!-- ANCHOR:architecture -->
## 3. ARCHITECTURE
<!-- FILL: Name the pattern in three words, then list the one component that changes. Name what fails today without each component you add, or drop it. GOOD: Single script branch. The component is `scripts/rotate-logs.sh`. WEAK: Standard architecture. -->

### Pattern
Shared core with adapters, the shape `mcp-route-guard` and `codex-global-hooks-check` already use.

### Key Components
- **`lib/native-mcp-advisory.cjs`**: reads the configs, classifies servers with `mcp-route-guard`'s `normalizeServerToken`, `isInternalServerToken` and `loadManifestFamilies`, filters the declined list and renders the advisory text. Without it each adapter would carry its own parser.
- **`cli/native-mcp-advisory.cjs`**: the runner the four shell runtimes call through `hook-registry.json`. `--runtime` picks the config set and the output envelope, and `--decline <server>` writes the declined list. Without it the registry has no script to bind.
- **Pi and OpenCode entries**: Pi's session-start advisories surface text with `ctx.ui.notify`, which the model never sees, and OpenCode has no shell binding, so each needs its own entry on the model-visible channel.

### Data Flow
Session start fires the adapter, which calls the core with the runtime and repository root. The core reads the config files, drops `code_mode`, internal servers and declined names, labels the rest and returns one block of text or nothing. The adapter wraps that text in its runtime's envelope and exits 0 on every path.
<!-- /ANCHOR:architecture -->

---

<!-- ANCHOR:affected-surfaces -->
## FIX ADDENDUM: AFFECTED SURFACES

N/A: this is a new feature (`research_intent=add_feature`), not a fix, and it changes no existing behavior. The one shared surface it reads, `mcp-route-guard`'s exported normalization functions, is imported unchanged.
<!-- /ANCHOR:affected-surfaces -->


---

<!-- ANCHOR:phases -->
## 4. IMPLEMENTATION PHASES
<!-- FILL: Point to `tasks.md` and name the three phases in one line. GOOD: Setup reads `scripts/rotate-logs.sh` and counts the archives. Implementation adds `--keep` to `scripts/rotate-logs.sh`. Verification runs `scripts/rotate-logs.sh --keep 3` and counts 3. WEAK: See tasks. -->

Setup reads `mcp-route-guard`'s exports, the four runtimes' session-start output helpers and the registry entry shape. Implementation adds the core, runner, Pi and OpenCode entries, registry entry and docs in `.skilled/hooks/native-mcp-advisory/`. Verification runs the unit suite, the registry `--check` and one captured run per runtime. `tasks.md` owns the ordered tasks.
<!-- /ANCHOR:phases -->

---

<!-- ANCHOR:testing -->
## 5. TESTING STRATEGY
<!-- FILL: Name the one command you will run and the output it must print. GOOD: `ls logs/archive | wc -l` prints 3 after `--keep 3` and 10 after a plain run. WEAK: Test it manually. -->

| Test Type | Scope | Tools |
|-----------|-------|-------|
| Unit | Config parsing per runtime shape, labeling, declined list, kill switches, malformed input, URL servers | `node --test` against temp directories with a fake `HOME` |
| Integration | The shell runner per `--runtime`, and the registry sync | `node .../cli/native-mcp-advisory.cjs --runtime <rt>`, `sync-hook-registrations.cjs --check` |
| Manual | The advisory on this machine names `figma-remote` for Claude Code and `computer-use` and `node_repl` for Codex | Terminal capture |
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:dependencies -->
## 6. DEPENDENCIES
<!-- FILL: List each tool the change needs, or write `None`. GOOD: `bash` and `awk`. No new package. WEAK: Usual dependencies. -->

| Dependency | Type | Status | Impact if Blocked |
|------------|------|--------|-------------------|
| `mcp-route-guard/lib/mcp-route-guard.cjs` exports | Internal | Green | Duplicates would be mislabeled if the normalization were copied instead |
| `sync-hook-registrations.cjs` | Internal | Green | The four shell runtimes would get no binding |
| A TOML reader for `config.toml` | Internal | Yellow | Node has no built-in TOML parser, so the scanner reads `[mcp_servers.<name>]` headers with a line pattern and adds no package |
<!-- /ANCHOR:dependencies -->

---

<!-- ANCHOR:rollback -->
## 7. ROLLBACK PLAN
<!-- FILL: Name the trigger and the one command that reverts the change. GOOD: Trigger: `--keep 3` removes an archive newer than the three kept. Revert the one commit. WEAK: Roll back if needed. -->

- **Trigger**: the advisory blocks or slows session start, or names a server that is not in any native config.
- **Procedure**: set `SYSTEM_NATIVE_MCP_ADVISORY_DISABLED=1` at once, then revert the packet's commit and rerun `sync-hook-registrations.cjs` to drop the bindings.
<!-- /ANCHOR:rollback -->

---


---

<!-- ANCHOR:phase-deps -->
## L2: PHASE DEPENDENCIES
<!-- FILL: Draw the phase order in the fence, then fill the table with depends-on and blocks. Write `N/A` with one reason, or delete the whole section. GOOD: Setup to Implementation to Verification. Verification blocks close. WEAK: Phases depend on each other. -->

```
Setup ──► Implementation ──► Verification
```

| Phase | Depends On | Blocks |
|-------|------------|--------|
| Setup | Nothing | Implementation |
| Implementation | Setup | Verification |
| Verification | Implementation | Closure |
<!-- /ANCHOR:phase-deps -->

---

