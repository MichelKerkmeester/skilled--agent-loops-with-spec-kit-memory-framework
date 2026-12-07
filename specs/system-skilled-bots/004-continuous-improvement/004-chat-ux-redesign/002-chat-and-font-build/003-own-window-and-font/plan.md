---
title: "Implementation Plan: The bots screen in its own window in JetBrainsMono Nerd Font"
description: "Adds a terminal pick and launch to `bots ui`, with in-place rules for every case with no desktop, and a font row with a gated install to the setup check, each test first and each launch argv checked against its terminal's docs."
trigger_phrases:
  - "own window and font plan"
importance_tier: "normal"
contextType: "implementation"
---
<!-- SPECKIT_TEMPLATE_SOURCE: plan-core | v2.4 -->
# Implementation Plan: The bots screen in its own window in JetBrainsMono Nerd Font

<!-- SPECKIT_LEVEL: 2 -->

---

<!-- ANCHOR:summary -->
## 1. SUMMARY

### Technical Context

| Aspect | Value |
|--------|-------|
| **Language/Stack** | TypeScript and Node for the runtime and CLI |
| **Framework** | Node `child_process` and `fs` |
| **Storage** | None |
| **Testing** | `npm test` (node:test) with a fake filesystem and env |

### Overview
The pick and the argv live in one new runtime module, so a test drives them with a fake filesystem and environment and never opens a window. `uiVerb` asks the module whether to open a window and with which argv, spawns it detached and exits, or runs the binary in place as today. The font row joins the setup steps the doctor already reads.
<!-- /ANCHOR:summary -->

---

<!-- ANCHOR:quality-gates -->
## 2. QUALITY GATES

### Definition of Ready
- [x] Problem statement clear and scope documented: `spec.md` sections 2 and 3
- [x] Success criteria measurable: `spec.md` section 5
- [x] Dependencies identified and checked: `ghostty +list-fonts --family='JetBrainsMono NF'` resolves the family (`scratch/terminal-flags.md`)

### Definition of Done
- [x] All acceptance criteria met: 9 of 9 Met
- [x] `npm test` and `npm run typecheck` exit 0: 1926 passed
- [x] Docs updated (spec/plan/tasks)
<!-- /ANCHOR:quality-gates -->

---

<!-- ANCHOR:architecture -->
## 3. ARCHITECTURE

### Pattern
Pure pick, thin launcher.

### Key Components
- **`runtime/lib/ui-window.ts`**: decides in place or window from the platform, the env and the TTYs, picks the first installed terminal, and builds its argv with the font and `--terminal here --nerd-font`.
- **`bots.cjs` `uiVerb`**: parses `--terminal`, calls the module, spawns the window detached with no shell, or runs in place.
- **`runtime/lib/first-run-setup.ts`** (amended from `setup-steps.ts`, which holds only the step engine): the `font` row: looks for a JetBrainsMono Nerd Font file in the two font folders, and an install step gated on a yes.

### Data Flow
`bots ui` reads its flags and env. The module returns in place, or a terminal and an argv. The verb spawns that terminal detached, which runs `bots ui --terminal here --nerd-font` with a marker in its env, so the inner run stays in place. The setup check reads the two font folders and reports the row.
<!-- /ANCHOR:architecture -->

---

<!-- ANCHOR:affected-surfaces -->
## FIX ADDENDUM: AFFECTED SURFACES

| Surface | Current Role | Action | Verification |
|---------|--------------|--------|--------------|
| `bots ui` callers: playbook harness, tests, docs | Run the screen in place | unchanged: tmux, no TTY and `BOTS_UI_BIN` tests stay in place by REQ-003 | The existing ui tests stay green |
| `bots setup --check --json` readers: `/doctor:setup`, `/doctor:bots` | Read the step rows | update `/doctor:bots` to report the font row | The doctor doc names the row |
<!-- /ANCHOR:affected-surfaces -->


---

<!-- ANCHOR:phases -->
## 4. IMPLEMENTATION PHASES

Setup reads each terminal's docs for its launch and font flags and tries Ghostty and Terminal.app for real on this Mac. Implementation adds the module, the verb's launch and flag, the font row and its install step, and the doctor doc line, each with its failing test first. Verification reruns the suite, opens the window on this Mac for the operator to see, and runs the two scenarios on an external executor. `tasks.md` holds the ordered work.
<!-- /ANCHOR:phases -->

---

<!-- ANCHOR:testing -->
## 5. TESTING STRATEGY

| Test Type | Scope | Tools |
|-----------|-------|-------|
| Unit | The pick order, each terminal's argv, every in-place case, the font row on a fake folder with and without the font | `npm test` |
| Integration | `bots ui` with `BOTS_UI_BIN` and no TTY stays in place, as today | node:test |
| Manual | The Ghostty window on this Mac, `--terminal terminal` for Terminal.app, and two scenarios on an external executor | This Mac, the executor CLI |
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:dependencies -->
## 6. DEPENDENCIES

| Dependency | Type | Status | Impact if Blocked |
|------------|------|--------|-------------------|
| Ghostty 1.4.0 at `/Applications/Ghostty.app` | External | Green | The default route falls to Terminal.app |
| Each terminal's docs for its font flag | External | Yellow | An argv stays unverified and its criterion stays Unmet |
| JetBrainsMono NF in `~/Library/Fonts` | External | Green | The font row warns |
<!-- /ANCHOR:dependencies -->

---

<!-- ANCHOR:rollback -->
## 7. ROLLBACK PLAN

- **Trigger**: `bots ui` opens a window where it should run in place, or opens the wrong font.
- **Procedure**: Revert this phase's commits with `git revert`. Until then `bots ui --terminal here` runs the screen as today.
<!-- /ANCHOR:rollback -->

---

<!-- ANCHOR:phase-deps -->
## L2: PHASE DEPENDENCIES

```
Setup ──► Implementation ──► Verification
```

| Phase | Depends On | Blocks |
|-------|------------|--------|
| Setup | Phase 002 closed | Implementation |
| Implementation | The launch flags checked in setup | Verification |
| Verification | Every implementation task | The parent's phase 003 |
<!-- /ANCHOR:phase-deps -->

---

