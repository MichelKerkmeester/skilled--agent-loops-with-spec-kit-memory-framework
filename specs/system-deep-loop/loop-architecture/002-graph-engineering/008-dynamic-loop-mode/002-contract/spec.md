---
title: "Feature Specification: Phase 2: contract"
description: "Define the dynamic loop contract (a goal.md Loop row, a loop.md item table and loop-state.jsonl) and ship its checker plus the widened goal lint."
trigger_phrases:
  - "dynamic loop contract"
  - "phase 2 contract"
importance_tier: "normal"
contextType: "implementation"
---
<!-- SPECKIT_TEMPLATE_SOURCE: spec-core | v2.4 -->
# Feature Specification: Phase 2: contract

<!-- SPECKIT_LEVEL: 1 -->
---

<!-- ANCHOR:metadata -->
## 1. METADATA

| Field | Value |
|-------|-------|
| **Level** | 1 |
| **Priority** | P1 |
| **Status** | Complete |
| **Created** | 2026-12-10 |
| **Branch** | `worktrees/673-dynamic-loop-mode` |
| **Parent Spec** | ../spec.md |
| **Phase** | 2 of 6 |
| **Predecessor** | 001-research |
| **Successor** | 003-runner |
| **Handoff Criteria** | Every completion criterion in this phase's `goal.md` is met |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:phase-context -->
## Phase Context

This is **Phase 2** of the dynamic loop mode build. The research in `../001-research/research/research.md` sets its direction.

**Scope Boundary**: Define the dynamic loop contract (a goal.md Loop row, a loop.md item table and loop-state.jsonl) and ship its checker plus the widened goal lint.

**Dependencies**:
- cli-codex worker (GPT Luna xhigh, fast tier)

**Deliverables**:
- Widen `lint-goal-criteria.cjs` so a Decisions line with `Loop:` plus a shape is a loop declaration, and add `rotations` to its cap units
- Add `references/loop-contract.md` to a new `deep-loop` packet describing the contract format below
- Add `scripts/loop.cjs` with the `check` subcommand and its `node:test` suite
- Extend `authoring-standards.md` §4 with one paragraph on the `Loop:` row
<!-- /ANCHOR:phase-context -->

---

<!-- ANCHOR:problem -->
## 2. PROBLEM & PURPOSE

### Problem Statement
No contract exists for a loop whose shape is chosen per run, so every hand-rolled loop invents its own record. The goal lint blocks an uncapped loop only when it is phrased as "until clean", so a rotation or graph declared another way passes uncapped.

### Purpose
A packet can declare a list, rotation or graph loop that a checker validates and the goal lint bounds.
<!-- /ANCHOR:problem -->

<!-- ANCHOR:measured-behavior -->
### Measured Behavior
```text
$ rg -c "Loop:" .skilled/skills/sk-doc/sk-create-goal/scripts/lint-goal-criteria.cjs
(no output: the lint has no Loop: declaration rule)
$ ls .skilled/skills/system-deep-loop/deep-loop
ls: .skilled/skills/system-deep-loop/deep-loop: No such file or directory
```
<!-- /ANCHOR:measured-behavior -->

---

<!-- ANCHOR:scope -->
## 3. SCOPE

### In Scope
- Widen `lint-goal-criteria.cjs` so a Decisions line with `Loop:` plus a shape is a loop declaration, and add `rotations` to its cap units
- Add `references/loop-contract.md` to a new `deep-loop` packet describing the contract format below
- Add `scripts/loop.cjs` with the `check` subcommand and its `node:test` suite
- Extend `authoring-standards.md` §4 with one paragraph on the `Loop:` row

### Contract Format

The loop contract has three parts in the packet that owns the loop.

**1. The `Loop:` Decision row in `goal.md`.** A Decisions table row whose text contains `Loop:` followed by `list`, `rotation` or `graph` declares a loop. The row names the shape, a round cap and a no-progress exit, for example `| D3 | Loop: rotation. Round cap: at most 3 rotations. No-progress exit: one full rotation with no fix stops and reports, and open findings are kept as follow-ups. |`. The goal lint treats the row as a loop, so a missing cap or exit is a blocking `loop_cap` finding. The cap's number is the first number word or digit directly before `rounds`, `rotations`, `cycles`, `passes` or `generations` in the row.

**2. `loop.md` beside `goal.md`.** It holds one markdown table with exactly these six columns, in this order: `id`, `after`, `executor`, `mutates`, `evidence bar`, `verify`. Rules:
- `id` is unique kebab-case (`^[a-z0-9][a-z0-9-]*$`).
- `after` is empty or a comma-separated list of ids from the same table. The edges must not form a cycle.
- `mutates` is `yes` or `no`.
- `executor`, `evidence bar` and `verify` are non-empty.
- An optional single line `repeat: <id>, <id> over <area>, <area>` names the items that repeat per area and the ordered area list. Every named id exists and the area list is non-empty.
- Shape agreement with the `Loop:` row: `rotation` requires a `repeat:` line. `list` allows no `after` edges and no `repeat:` line. `graph` requires at least one `after` edge and no `repeat:` line.

**3. `loop-state.jsonl` beside `goal.md`.** It is append-only and written only by `loop.cjs record`. One JSON object per line: `ts`, `packet_path` (repository-relative), `worktree` (absolute repository top level), `round`, `item`, `area` (or null), `status` (`verified`, `failed` or `repaired`), `verify` (`{cmd, exit, diff_read}`), `findings` (`{p0, p1, fixed}` or null), `repair` (`{old_cmd, reason, new_cmd}` or null) and `note` (or null).

**`loop.cjs check --packet <dir>`** reads `goal.md` and `loop.md`, prints one JSON line (`{"ok":true,"shape":...,"cap":N,"items":[...],"repeat":{...}|null}` or `{"ok":false,"errors":[...]}`) and exits 0 when valid, 1 when the contract breaks a rule above, and 2 on a usage error.

### Out of Scope
- Runner subcommands next, record and status - phase 003 owns them
- Hub registration and the command - phase 004 owns them

### Files to Change

| File Path | Change Type | Description |
|-----------|-------------|-------------|
| `.skilled/skills/sk-doc/sk-create-goal/scripts/lint-goal-criteria.cjs` | Modify | Loop: declaration rule and rotations unit |
| `.skilled/skills/sk-doc/sk-create-goal/scripts/tests/lint-goal-criteria.test.cjs` | Modify | Tests for the new rule |
| `.skilled/skills/sk-doc/sk-create-goal/references/authoring-standards.md` | Modify | Loop row paragraph in §4 |
| `.skilled/skills/system-deep-loop/deep-loop/references/loop-contract.md` | Create | Contract format |
| `.skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs` | Create | check subcommand |
| `.skilled/skills/system-deep-loop/deep-loop/scripts/tests/loop.test.cjs` | Create | check tests |
<!-- /ANCHOR:scope -->

---

<!-- ANCHOR:requirements -->
## 4. REQUIREMENTS

### P0 - Blockers (MUST complete)

| ID | Requirement | Acceptance Criteria |
|----|-------------|---------------------|
| REQ-001 | A goal whose Decisions row says `Loop: rotation` with no cap and no exit is a `loop_cap` finding | `node --test .skilled/skills/sk-doc/sk-create-goal/scripts/tests/` passes with a new test for it |
| REQ-002 | `loop.cjs check` accepts a valid contract and refuses each rule break | `node --test .skilled/skills/system-deep-loop/deep-loop/scripts/tests/` passes, covering every rule in the Contract Format |

### P1 - Required (complete OR user-approved deferral)

| ID | Requirement | Acceptance Criteria |
|----|-------------|---------------------|
| REQ-003 | `loop-contract.md` documents the format | `rg -n 'repeat:' .skilled/skills/system-deep-loop/deep-loop/references/loop-contract.md` prints a line |
<!-- /ANCHOR:requirements -->

---

<!-- ANCHOR:success-criteria -->
## 5. SUCCESS CRITERIA

- **SC-001**: `node --test .skilled/skills/sk-doc/sk-create-goal/scripts/tests/` exits 0.
- **SC-002**: `node --test .skilled/skills/system-deep-loop/deep-loop/scripts/tests/` exits 0.
<!-- /ANCHOR:success-criteria -->

---

<!-- ANCHOR:risks -->
## 6. RISKS & DEPENDENCIES

| Type | Item | Impact | Mitigation |
|------|------|--------|------------|
| Dependency | cli-codex worker (GPT Luna xhigh, fast tier) | No build if the dispatch fails | The orchestrator writes the change directly |
| Risk | Widening the lint flags existing goals that mention `Loop:` | Med | Run the lint over the whole workspace before and after and compare `loop_cap_violations` |
<!-- /ANCHOR:risks -->

---

<!-- ANCHOR:questions -->
## 7. OPEN QUESTIONS

- None blocking.
<!-- /ANCHOR:questions -->

---
