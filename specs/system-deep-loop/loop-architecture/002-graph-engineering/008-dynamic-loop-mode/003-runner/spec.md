---
title: "Feature Specification: Phase 3: runner"
description: "Add the next, record and status subcommands to loop.cjs: ready items with one writer per worktree, orchestrator-verified closure, packet binding and stop decisions."
trigger_phrases:
  - "dynamic loop runner"
  - "phase 3 runner"
importance_tier: "normal"
contextType: "implementation"
---
<!-- SPECKIT_TEMPLATE_SOURCE: spec-core | v2.4 -->
# Feature Specification: Phase 3: runner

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
| **Phase** | 3 of 6 |
| **Predecessor** | 002-contract |
| **Successor** | 004-wiring |
| **Handoff Criteria** | Every completion criterion in this phase's `goal.md` is met |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:phase-context -->
## Phase Context

This is **Phase 3** of the dynamic loop mode build. The research in `../001-research/research/research.md` sets its direction.

**Scope Boundary**: Add the next, record and status subcommands to loop.cjs: ready items with one writer per worktree, orchestrator-verified closure, packet binding and stop decisions.

**Dependencies**:
- Phase 002's `check` subcommand

**Deliverables**:
- Add `next` with ready-item ordering and the one-writer rule
- Add `record` with verify-required closure, repair rows and packet and worktree binding
- Add `status` with the blocked, done, no-progress, capped and continue decisions
- Extend the `node:test` suite to cover each rule
<!-- /ANCHOR:phase-context -->

---

<!-- ANCHOR:problem -->
## 2. PROBLEM & PURPOSE

### Problem Statement
With only a checker, a loop still relies on the orchestrator's memory to know what is ready, what was verified and when to stop. Worker claims close nodes, and state can land in the wrong packet.

### Purpose
`loop.cjs` tells the orchestrator what to run next, records only verified results bound to the packet, and decides when the loop stops.
<!-- /ANCHOR:problem -->

<!-- ANCHOR:measured-behavior -->
### Measured Behavior
```text
$ node .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs next --packet x
(refused before this phase: next is not a subcommand)
```
<!-- /ANCHOR:measured-behavior -->

---

<!-- ANCHOR:scope -->
## 3. SCOPE

### In Scope
- Add `next` with ready-item ordering and the one-writer rule
- Add `record` with verify-required closure, repair rows and packet and worktree binding
- Add `status` with the blocked, done, no-progress, capped and continue decisions
- Extend the `node:test` suite to cover each rule

### Runner Commands

`loop.cjs` gains three subcommands. Each one runs `check` first and exits 1 with its errors when the contract is invalid. Exit 2 is a usage error.

**`next --packet <dir>`** prints one JSON line `{"round":N,"ready":[{"id","area","mutates","executor","evidence_bar","verify"}],"stop":<status stop>}`.
- An item is done when its latest row is `verified`. For a repeat item, done means verified for that area in the current round.
- Non-repeat items are ready when every `after` id is done. Repeat items run area by area in the declared order: the current area is the first area in the current round where some repeat item is not done. Inside one area, the `after` edges between repeat items apply.
- A repeat item can depend on non-repeat items, and it waits for them.
- One writer per worktree: if any ready item has `mutates: yes`, `ready` holds only the first such item in table order. Otherwise it holds every ready item.
- An item whose latest row is `failed` is not ready, and `stop` reports `blocked`.
- When `stop` is anything but `continue`, `ready` is empty.

**`record --packet <dir> --item <id> --status <verified|failed|repaired> [--area A] [--verify-cmd C --exit N] [--diff-read] [--p0 N --p1 N --fixed N] [--old-cmd C --reason R --new-cmd C] [--note T]`** appends one row to `loop-state.jsonl` and prints it. It refuses (exit 1, nothing written) when:
- the item is unknown, or the area is missing or not in the area list for a repeat item, or given for a non-repeat item;
- `--status verified` comes without `--verify-cmd` and `--exit 0`;
- `--status repaired` comes without all of `--old-cmd`, `--reason` and `--new-cmd`;
- existing rows carry a different `packet_path` or `worktree` than this call resolves, which is how state stays bound to the right packet and checkout.

`round` is filled in by the runner: the current round from `status`.

**`status --packet <dir>`** prints `{"shape","cap","round","items_done","items_total","stop","reason"}`. `stop` is one of these, checked in this order:
- `blocked`: the latest row of some item is `failed`.
- `done`: list or graph with every item verified, or rotation where the last completed round's rows sum to `p0 + p1 == 0`.
- `no_progress`: rotation where the last completed round has `fixed == 0` and `p0 + p1 > 0`.
- `capped`: rotation with completed rounds `>= cap`.
- `continue`: otherwise.

A rotation round completes when every repeat item is verified for every area in that round. `round` is completed rounds plus 1.

### Out of Scope
- Dispatching executors - the AI running `/deep:loop` dispatches, and the script never spawns a process
- Hub wiring - phase 004

### Files to Change

| File Path | Change Type | Description |
|-----------|-------------|-------------|
| `.skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs` | Modify | next, record and status |
| `.skilled/skills/system-deep-loop/deep-loop/scripts/tests/loop.test.cjs` | Modify | Runner tests |
| `.skilled/skills/system-deep-loop/deep-loop/references/loop-contract.md` | Modify | Document the three subcommands |
<!-- /ANCHOR:scope -->

---

<!-- ANCHOR:requirements -->
## 4. REQUIREMENTS

### P0 - Blockers (MUST complete)

| ID | Requirement | Acceptance Criteria |
|----|-------------|---------------------|
| REQ-001 | `record --status verified` without `--verify-cmd` and `--exit 0` is refused and writes nothing | A test asserts exit 1 and an unchanged state file |
| REQ-002 | `next` returns at most one mutating item | A test with two ready writers gets one |
| REQ-003 | `record` refuses a packet or worktree that differs from the existing rows | A test asserts exit 1 |

### P1 - Required (complete OR user-approved deferral)

| ID | Requirement | Acceptance Criteria |
|----|-------------|---------------------|
| REQ-004 | `status` reports each stop value | A test per value: blocked, done, no_progress, capped, continue |
<!-- /ANCHOR:requirements -->

---

<!-- ANCHOR:success-criteria -->
## 5. SUCCESS CRITERIA

- **SC-001**: `node --test .skilled/skills/system-deep-loop/deep-loop/scripts/tests/` exits 0.
- **SC-002**: A rotation fixture walked through `next` and `record` reaches `capped` or `done`.
<!-- /ANCHOR:success-criteria -->

---

<!-- ANCHOR:risks -->
## 6. RISKS & DEPENDENCIES

| Type | Item | Impact | Mitigation |
|------|------|--------|------------|
| Dependency | Phase 002's `check` subcommand | No contract to run against | Wait for 002 to pass |
| Risk | Round arithmetic for rotations gets an off-by-one | Med | Test the round number after each completed rotation |
<!-- /ANCHOR:risks -->

---

<!-- ANCHOR:questions -->
## 7. OPEN QUESTIONS

- None blocking.
<!-- /ANCHOR:questions -->

---
