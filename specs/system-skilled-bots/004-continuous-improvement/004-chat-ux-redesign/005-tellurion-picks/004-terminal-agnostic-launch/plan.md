---
title: "Implementation Plan: Phase 4: terminal-agnostic-launch"
description: "Make planWindow return in place when --terminal has no value, keep the named-terminal window path, and bring the bots ui help text, docs, playbook leaves and tests in line with the new default."
trigger_phrases:
  - "terminal agnostic launch plan"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: plan-core | v2.4 -->
# Implementation Plan: Phase 4: terminal-agnostic-launch

<!-- SPECKIT_LEVEL: 2 -->

---

<!-- ANCHOR:summary -->
## 1. SUMMARY

### Technical Context

| Aspect | Value |
|--------|-------|
| **Language/Stack** | TypeScript runtime module run through tsx, and the CommonJS CLI `.skilled/bin/bots.cjs` |
| **Framework** | None, Node's own modules only |
| **Storage** | None |
| **Testing** | Vitest (`npx vitest run --no-coverage`), `npm run typecheck`, the playbook package validator |

### Overview
`planWindow` in `.skilled/skills/system-skilled-bots/runtime/lib/ui-window.ts` gains one early rule: with no `--terminal` value it returns in place with the reason `the current terminal`. The named-terminal path stays as it is, so `--terminal ghostty|wezterm|kitty|terminal` opens that window with its font flags and a missing app still reports not-installed. The proof is the window-pick unit tests, a CLI test that `--nerd-font` reaches the screen with no `--terminal`, and the full runtime suite.
<!-- /ANCHOR:summary -->

---

<!-- ANCHOR:quality-gates -->
## 2. QUALITY GATES

### Definition of Ready
- [x] Problem statement clear and scope documented
- [x] Success criteria measurable
- [x] Dependencies identified

### Definition of Done
- [x] All acceptance criteria met
- [x] `npm run typecheck` exits 0 and `npm test` prints a summary with no failed test, run from the runtime folder
- [x] Docs updated (spec/plan/tasks)
<!-- /ANCHOR:quality-gates -->

---

<!-- ANCHOR:architecture -->
## 3. ARCHITECTURE

### Pattern
Pure decision function: `planWindow` reads a request and returns a plan, and `uiVerb` in the CLI carries the plan out.

### Key Components
- **`planWindow` (`runtime/lib/ui-window.ts`)**: decides in place, a window with its argv, or a named terminal that is not installed. It is the one component whose rule changes.
- **`uiVerb` (`.skilled/bin/bots.cjs`)**: calls the pick for every value but `here`, runs a window plan through `uiOpenWindow`, and in place passes `--nerd-font` only when the operator gave it. Only its help text changes.

### Data Flow
`bots ui [--terminal <name>] [--nerd-font]` is parsed by `parseArgs`. `uiVerb` hands `planWindow` the platform, env, TTYs, the `--terminal` value and the inner command. An in-place plan falls through to the screen binary with the operator's flags. A window plan spawns the terminal, whose own `bots ui --terminal here --nerd-font` then runs in place.
<!-- /ANCHOR:architecture -->

---

<!-- ANCHOR:affected-surfaces -->
## FIX ADDENDUM: AFFECTED SURFACES

| Surface | Current Role | Action | Verification |
|---------|--------------|--------|--------------|
| `runtime/lib/ui-window.ts` `planWindow` | Owns the window rule | update | `tests/ui-window.vitest.ts` |
| `.skilled/bin/bots.cjs` `uiVerb` and `HELP` | Calls the pick, passes `--nerd-font`, prints usage | update help only | `tests/cli-ui.vitest.ts` and `bots --help` |
| `runtime/bots-tui/` | Draws the screen, reads `--nerd-font` | not a consumer of the rule | `rg -n "planWindow" runtime/bots-tui` prints nothing |
| Docs and playbook leaves (`USER-GUIDE.md`, BOT-188, BOT-189, the root playbook) | Describe where the screen opens | update | `rg -n -i "first installed"` and the playbook validator |

Required inventories:
- Same-class producers: `rg -n "planWindow|ui-window" .skilled/skills/system-skilled-bots/runtime .skilled/bin/bots.cjs` lists the one caller, `uiVerb`.
- Consumers of changed symbols: `rg -n -i "own window|new window|first installed|--terminal" .skilled/skills/system-skilled-bots --glob '*.md'` lists the docs to update.
- Matrix axes: `--terminal` value (none, `here`, each of four names, unknown) by session (desktop TTY, tmux, SSH, no TTY, inside an opened window) by app installed or not.
- Algorithm invariant: a window opens only when `--terminal` names a terminal and no in-place reason holds.
<!-- /ANCHOR:affected-surfaces -->


---

<!-- ANCHOR:phases -->
## 4. IMPLEMENTATION PHASES

Setup reads `ui-window.ts`, `uiVerb` and the docs that mention a window. Implementation adds the in-place default to `planWindow`, rewrites the `bots ui` help, the comments, the tests and the docs. Verification runs `npm run typecheck`, the three named test files, `npm test` and the playbook package validator. The ordered work and its checkboxes are in `tasks.md`.
<!-- /ANCHOR:phases -->

---

<!-- ANCHOR:testing -->
## 5. TESTING STRATEGY

| Test Type | Scope | Tools |
|-----------|-------|-------|
| Unit | `planWindow`: the default, `here`, each named terminal, not-installed, tmux, SSH, no TTY | Vitest, `tests/ui-window.vitest.ts` |
| Integration | `bots ui` with a stand-in binary: `--nerd-font` with no `--terminal` reaches the screen | Vitest, `tests/cli-ui.vitest.ts` |
| Manual | BOT-188 default turn at a pseudo-terminal exits 7 | The playbook leaf and its package validator |
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:dependencies -->
## 6. DEPENDENCIES

| Dependency | Type | Status | Impact if Blocked |
|------------|------|--------|-------------------|
| Runtime `node_modules` with tsx and Vitest | Internal | Green | No test or typecheck run |
| sk-doc playbook package validator | Internal | Green | No proof the leaves stay valid |
<!-- /ANCHOR:dependencies -->

---

<!-- ANCHOR:rollback -->
## 7. ROLLBACK PLAN

- **Trigger**: the operator wants the window back by default, or a harness that relied on the window breaks.
- **Procedure**: revert the commit that holds this change; the window path is untouched, so `bots ui --terminal ghostty` keeps working meanwhile.
<!-- /ANCHOR:rollback -->

---


---

<!-- ANCHOR:phase-deps -->
## L2: PHASE DEPENDENCIES

```
Setup ──► Implementation ──► Verification
```

| Phase | Depends On | Blocks |
|-------|------------|--------|
| Setup | Nothing | Implementation |
| Implementation | Setup | Verification |
| Verification | Implementation | Closing the packet |
<!-- /ANCHOR:phase-deps -->

---
