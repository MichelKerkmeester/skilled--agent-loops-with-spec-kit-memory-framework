---
title: "Implementation Plan: Alignment remediation for the bots work"
description: "Check each finding from the doc and skilled alignment runs against the code, fix the docs, command assets, routing vocabulary and comments the true ones name, and record a reason for the rest. The proof is the doc validator, the Rust and vitest suites, the routing probes and canaries, and the compiled-route tests compared with HEAD."
trigger_phrases:
  - "bots alignment remediation plan"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: plan-core | v2.4 -->
# Implementation Plan: Alignment remediation for the bots work

<!-- SPECKIT_LEVEL: 2 -->

---

<!-- ANCHOR:summary -->
## 1. SUMMARY

### Technical Context

| Aspect | Value |
|--------|-------|
| **Language/Stack** | Markdown docs, YAML command assets, JSON routing files, Rust doc comments |
| **Framework** | None added |
| **Storage** | None |
| **Testing** | `validate_document.py`, `cargo test --locked`, `cargo fmt --check`, `cargo clippy`, the bots runtime vitest suite, `run-probes.cjs`, the compiled router and `.skilled/bin/tests/compiled-route-*.test.cjs` |

### Overview
Two alignment runs produced 87 findings, plus four battery failures and two upheld routing probes. Each finding is treated as a claim: it is checked against the code before anything changes. The true ones are fixed at their source: the doc text, the command asset, the router vocabulary or the comment. A finding that needs no change gets a recorded reason. No runtime behaviour changes.
<!-- /ANCHOR:summary -->

---

<!-- ANCHOR:quality-gates -->
## 2. QUALITY GATES

### Definition of Ready
- [x] Both alignment runs aggregated, with critic verdicts
- [x] Each finding to fix checked against the code
- [x] Dependencies identified

### Definition of Done
- [x] All acceptance criteria met
- [x] The Rust crate, the vitest suite and the doc validator pass, and the compiled-route tests fail no more cases than at HEAD
- [x] Docs updated (spec/plan/tasks)
<!-- /ANCHOR:quality-gates -->

---

<!-- ANCHOR:architecture -->
## 3. ARCHITECTURE

### Pattern
Other: two-stage routing. The advisor picks the hub from `graph-metadata.json` intent signals, then the hub's compiled router picks a mode from `hub-router.json`.

### Key Components
- **`ROUTER.md` and `hub-router.json`**: the hub's declared vocabulary per mode. `generate-router-intent-signals.cjs` carries `ROUTER.md`'s multi-word phrases up into `graph-metadata.json`.
- **The bots canary fixture and activation manifest** under `.skilled/bin/lib/compiled-routing/`: the canaries pin routes, and the manifest names the policy hash the hub serves. A hash that no longer matches the sources drops the hub back to legacy routing.
- **The docs and command assets** under `.skilled/skills/system-skilled-bots/` and `.skilled/commands/bots/`.

### Data Flow
A prompt reaches the advisor, which scores intent signals to choose `system-skilled-bots`. The hub's compiled router then scores the mode keywords and returns one mode. A new phrase therefore needs both stages: the router keyword and the regenerated intent signal.
<!-- /ANCHOR:architecture -->

---

<!-- ANCHOR:affected-surfaces -->
## FIX ADDENDUM: AFFECTED SURFACES

| Surface | Current Role | Action | Verification |
|---------|--------------|--------|--------------|
| `hub-router.json`, `ROUTER.md` | Mode vocabulary, stage two | update | The compiled router sends the five new canary prompts to their modes |
| `graph-metadata.json` | Advisor intent signals, stage one | update (generated) | `generate-router-intent-signals.cjs --check --hub system-skilled-bots` passes |
| Activation manifest | Names the served policy hash | update | `compiled-route-status.cjs --hub system-skilled-bots` reads `compiled-serving` |
| Bots docs and command assets | Describe the screen, the CLI and the routes | update | `validate_document.py`, `rg "accent chip"`, command-assets suite |
| `look.rs`, two test files | Doc comments on the tab chip | update (comments only) | `cargo test`, `cargo fmt --check` |
| Bots runtime code | Behaviour | unchanged | Lane A's five findings are recorded with reasons |

Required inventories:
- Same-class producers: `rg -n "accent chip" .skilled/skills/system-skilled-bots` found every instance of the stale chip wording, 11 doc lines and 6 comments.
- Consumers of changed symbols: no symbol changes. The routing phrases are consumed by the advisor and the compiled router, and both are re-scored.
- Matrix axes: routing stage (advisor, compiled router) by mode (execution, scheduling, status). Each new phrase is scored at both stages.
- Algorithm invariant: N/A, no parser, path or security code changes.
<!-- /ANCHOR:affected-surfaces -->

---

<!-- ANCHOR:phases -->
## 4. IMPLEMENTATION PHASES

Setup aggregates both runs and checks each finding against the code. Implementation fixes the docs, command assets, routing vocabulary and comments. Verification runs every gate and compares the compiled-route tests with HEAD.

Follow the ordered tasks in `tasks.md`. It owns the Setup, Implementation and Verification phase checkboxes and task state.
<!-- /ANCHOR:phases -->

---

<!-- ANCHOR:testing -->
## 5. TESTING STRATEGY

| Test Type | Scope | Tools |
|-----------|-------|-------|
| Unit | The Rust crate after the comment edits | `cargo test --locked`, `cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings` |
| Integration | Command assets parsed through the CLI, the hub routing suite, the compiled-route tests | `npx vitest run --no-coverage`, `node --test .skilled/bin/tests/compiled-route-*.test.cjs` |
| Manual | The thirteen routing probes and the five new canary prompts | `run-probes.cjs`, the hub's `evaluateRoute` |
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:dependencies -->
## 6. DEPENDENCIES

| Dependency | Type | Status | Impact if Blocked |
|------------|------|--------|-------------------|
| The two alignment run folders under `~/.local/state/` | Internal | Green | The findings could not be traced |
| Rust toolchain | External | Green | The crate gates could not run |
| The skill advisor daemon | Internal | Green | The probes could not be scored |
<!-- /ANCHOR:dependencies -->

---

<!-- ANCHOR:rollback -->
## 7. ROLLBACK PLAN

- **Trigger**: a canary routes to the wrong mode, a gate fails, or the compiled-route tests fail more cases than at HEAD.
- **Procedure**: `git revert <commit>` undoes the change. The routing part can be reverted alone by restoring `hub-router.json`, `ROUTER.md`, `graph-metadata.json`, the canary fixture and both activation manifests together, since the manifest hash must match the router sources.
<!-- /ANCHOR:rollback -->

---

<!-- ANCHOR:phase-deps -->
## L2: PHASE DEPENDENCIES

```
Setup ──► Implementation ──► Verification
```

| Phase | Depends On | Blocks |
|-------|------------|--------|
| Setup | None | Implementation |
| Implementation | Setup | Verification |
| Verification | Implementation | Packet close |
<!-- /ANCHOR:phase-deps -->

---
