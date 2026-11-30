---
title: "Implementation Plan: Phase 11: declared-chain"
description: "Built in three build waves and a four-wave tail on Vibe `deepseek-flash` at max, with the chain reader and its approval store first, the drain hook and its tests second and the approve verb with the contract pages third."
trigger_phrases:
  - "declared chain plan"
importance_tier: "normal"
contextType: "general"
packet_pointer: "system-skilled-bots/003-openbot-parity-build/018-improvements-build/011-declared-chain"
last_updated_by: "018-plan-writer"
---
<!-- SPECKIT_TEMPLATE_SOURCE: plan-core | v2.4 -->
# Implementation Plan: Phase 11: declared-chain

<!-- SPECKIT_LEVEL: 3 -->

---

<!-- ANCHOR:summary -->
## 1. SUMMARY

### Technical Context

| Aspect | Value |
|--------|-------|
| **Language/Stack** | TypeScript under `$RT`, and the Node CLI `$B` |
| **Framework** | None named in the 018 plan |
| **Storage** | Files under the bots state root, which hold the approved sha256 of the workflow file (D2) |
| **Testing** | vitest in `$RT`, through the `vt` helper |

### Overview
The drain follows a chain the operator approved, and no bot run touches the queue. `chain.ts` reads the chain and plans each step whose `needs` are complete. `bots workflow approve <workflow-id>` stores the sha256 of the workflow file under the state root, and the drain hook enqueues each ready step with source `chain` and sets the run record's `workflow` group, while a drifted hash enqueues nothing and `drain` and `enqueue` stay in `CHILD_REFUSED_VERBS`.
<!-- /ANCHOR:summary -->

---

<!-- ANCHOR:quality-gates -->
## 2. QUALITY GATES

### Definition of Ready
- [ ] Every unit this child waits for by behaviour has merged into `system-skilled-bots`, and each file-order unit has merged before the task that writes its file
- [ ] The Measured Behavior checks in spec.md have been re-run on the merged code and still show the gap
- [ ] `Base: <sha>` is written in implementation-summary.md

### Definition of Done
- [ ] Every row of this phase has a named test and the filtered `WF-10` run passes
- [ ] The runtime test suite and the type check pass
- [ ] Each of the four write verbs is refused `child-write-refused` inside a bot run
- [ ] The manual testing playbook validates with 58 scenarios and no violation
- [ ] The phase review records a Fable medium pass and no open failure
- [ ] Strict validation passes and no acceptance row reads `Unmet`
- [ ] The chain module holds no enqueue call, so only the drain queues a step
- [ ] Every acceptance row reads `Met`, or `Waived` against a decision record
<!-- /ANCHOR:quality-gates -->

---

<!-- ANCHOR:architecture -->
## 3. ARCHITECTURE

### Pattern
Drain-owned chain planner

### Key Components
- **`$RT/lib/chain.ts`**: reads the chain and plans each step whose `needs` are complete (D1)
- **`$RT/tests/chain.vitest.ts`**: the chain checks for REQ-001, REQ-002, REQ-003, REQ-004 and REQ-006
- **`$RT/lib/request-drain.ts`**: the drain enqueues each ready step with source `chain` (D1)
- **`$RT/lib/installer.ts`**: stores the approved sha256 under the state root (D2)
- **`$RT/lib/state-root.ts`**: the approved hash lives under the state root (D2)
- **`$RT/lib/run-record.ts`**: the run record's `workflow` group (D6)
- **`$SK/scripts/bot-check.cjs` and its chain fixture**: a chain fixture for the `needs` model (D1)
- **`$B`**: `bots workflow approve <workflow-id>` (D2, REQ-005)
- **`$P/contracts/records.md`**: the run record's `workflow` group (D6)
- **`$P/contracts/refusals.md`**: `child-write-refused: workflow runs no write inside a bot run` (D2)
- **`$RT/lib/README.md`**: the chain and the approval store (D1, D2)

### Data Flow
`bots workflow approve <workflow-id>` stores the sha256 of the workflow file under the state root (D2). On a `completed` outcome the drain reads the chain through `chain.ts` and enqueues each step whose `needs` are all complete, with source `chain` (D1). A file whose hash differs from the approved one makes the drain enqueue nothing (D3), and `CHAIN_STEP_CAP` is 8 with a step running at most once per chain run (D4). The drain hook sets the run record's `workflow` group on runs it queued (D6), while `drain` and `enqueue` stay in `CHILD_REFUSED_VERBS` (D5).
<!-- /ANCHOR:architecture -->

---

<!-- ANCHOR:affected-surfaces -->
## FIX ADDENDUM: AFFECTED SURFACES

| Surface | Current Role | Action | Verification |
|---------|--------------|--------|--------------|
| `$RT/lib/chain.ts` | Owns the chain read and the step plan (D1) | update | REQ-001 |
| `$RT/lib/request-drain.ts` | Owns the enqueue of each ready step with source `chain` (D1) | update | REQ-001 |
| `$RT/lib/installer.ts` and `$RT/lib/state-root.ts` | Own the approved sha256 under the state root (D2) | update | REQ-002 |
| `$RT/lib/run-record.ts` | Owns the run record's `workflow` group (D6) | update | REQ-006 |
| `$B` | Owns `bots workflow approve <workflow-id>` and its refusal inside a bot run (D2) | update | REQ-005 |
| `$P/contracts/records.md` | Reads the run record's `workflow` group (D6) | update | REQ-006 |
| `$P/contracts/refusals.md` | Reads `child-write-refused: workflow runs no write inside a bot run` (D2) | update | REQ-005 |
| `$RT/lib/README.md` | Reads the chain and the approval store (D1, D2) | update | REQ-002 |
| `$SK/scripts/bot-check.cjs` and its chain fixture | Reads the `needs` model (D1) | update | REQ-001 |
| `$CR` | Reads nothing from the chain, because the Files list names no crate file | unchanged | REQ-003 runs in `$RT` only |

Required inventories:
- Same-class producers: `rg -n 'CHAIN_STEP_CAP|child-write-refused|sha256' $RT/lib/chain.ts $RT/lib/request-drain.ts $RT/lib/installer.ts $RT/lib/state-root.ts $B`.
- Consumers of changed symbols: `rg -n 'CHAIN_STEP_CAP|workflow approve|source: .chain.' $RT $B $P/contracts --glob '*.ts' --glob '*.cjs' --glob '*.md'`.
- Matrix axes: the chain file's hash (approved or drifted), the step's `needs` (complete or not), the step count (8 or 9) and the run marker (set or unset). The rows are REQ-001 for a complete `needs`, REQ-002 for a drifted hash, REQ-003 for the ninth step and the second run of one step, and REQ-004 and REQ-005 for the run marker. `rg -n 'CHAIN_STEP_CAP|needs|SKILLED_BOT_RUN_ID' $RT/lib/chain.ts $RT/tests/chain.vitest.ts $B`.
- Algorithm invariant: the drain enqueues a step only when the chain file's sha256 equals the approved one and every `needs` entry is complete, and a step runs at most once per chain run. The adversarial cases are a chain file edited after approval, a ninth step, a step reached twice and a failed step. `rg -n 'sha256|CHAIN_STEP_CAP|completed' $RT/lib/chain.ts $RT/lib/request-drain.ts`.
<!-- /ANCHOR:affected-surfaces -->


---

<!-- ANCHOR:phases -->
## 4. IMPLEMENTATION PHASES

Follow the ordered tasks in `tasks.md`. It owns the Setup, Implementation and Verification phase checkboxes and task state.

| Wave | Workers | Tasks | Verify |
|---|---|---|---|
| W1 | 3 | T001 `chain.ts` reader and planner. T002 approval store in `installer.ts` and `state-root.ts`. T003 `bot-check.cjs` chain fixture | REQ-002 |
| W2 | 2 | T004 the drain hook and `run-record.ts`. T005 `chain` tests | REQ-001, REQ-003, REQ-004, REQ-006 |
| W3 | 2 | T006 `bots.cjs` approve verb. T007 contracts and `lib/README.md` | REQ-005 |
| W4 to W7 | 1 | Z1, Z5, Z2, Z3, Z4 | Tail verifies |
<!-- /ANCHOR:phases -->

---

<!-- ANCHOR:testing -->
## 5. TESTING STRATEGY

| REQ | Test file | Test name | Tool |
|-----|-----------|-----------|------|
| REQ-001 | `$RT/tests/chain.vitest.ts` | `WF-10 follows` | vitest |
| REQ-002 | `$RT/tests/chain.vitest.ts` | `WF-10 drift` | vitest |
| REQ-003 | `$RT/tests/chain.vitest.ts` | `WF-10 bounds` | vitest |
| REQ-004 | `$RT/tests/chain.vitest.ts` | `WF-10 bar` | vitest |
| REQ-005 | `$B` | `workflow approve x` under `SKILLED_BOT_RUN_ID=x` | the CLI, through the goal's refusal loop |
| REQ-006 | `$RT/tests/chain.vitest.ts` | `WF-10 record` | vitest |

Each `vt` check prints `1`. The whole-gate checks the goal names:

- `for r in WF-10; do rg -q -e "describe\\('$r " -e "fn $(printf '%s' "$r" | tr 'A-Z-' 'a-z_')_" .skilled/skills/system-skilled-bots/runtime/tests .skilled/crates/bots-tui/tests .skilled/crates/bots-tui/src || echo "no test for $r"; done` prints nothing, and `cd .skilled/skills/system-skilled-bots/runtime && NO_COLOR=1 npx vitest run -t "^(WF-10) " 2>&1 | rg -c 'Tests +[1-9][0-9]* passed'` prints `1`.
- `cd .skilled/skills/system-skilled-bots/runtime && npm test && npm run typecheck` exits 0.
- `bash -c 'for v in "run x" drain "workflow approve x" "workflow approve" "enqueue x --source t --key k"; do SKILLED_BOT_RUN_ID=x node .skilled/bin/bots.cjs $v 2>&1 | head -1; done' | rg -c '^bots: child-write-refused'` prints `5`.
- `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-bots` prints `PASS` with `scenarios=58` and `violations=0`.
- `rg -c '\| fable \| medium \| pass \|$' specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/011-declared-chain/evidence/review.md` prints at least `1`, and `rg -c '\| fail \|$' specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/011-declared-chain/evidence/review.md` prints nothing.
- `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/011-declared-chain --strict` prints `RESULT: PASSED`, and `rg -c '\| Unmet \|' specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/011-declared-chain/acceptance-criteria.md` prints nothing.
- `rg -c 'enqueue' .skilled/skills/system-skilled-bots/runtime/lib/chain.ts` prints nothing, so only `request-drain.ts` holds the enqueue call.
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:dependencies -->
## 6. DEPENDENCIES

| Dependency | Type | Status | Impact if Blocked |
|------------|------|--------|-------------------|
| 018.017 | Internal | Yellow | The architecture map, which builds first and shows every connection this child adds |
| `018.006` `006-declared-workflows` | Internal | Yellow | The chain has no `needs` model to read, so D1 cannot be built |
| `018.008` `008-record-provenance` | Internal | Yellow | The drain hook has no `workflow` group to set, so D6 cannot be built |
| `018.010` `010-event-intake` | Internal | Yellow | File order only, on `installer.ts`, `state-root.ts`, `.skilled/bin/bots.cjs`, `contracts/records.md`, `contracts/refusals.md` and `lib/README.md`. This child's edits there wait for its merge, which parks T002, T006 and T007 |
| `npm` in `$RT` | Internal | Green | The runtime tests and the type check cannot run |

`cargo` is not in scope, because the Files list names no crate file.
<!-- /ANCHOR:dependencies -->

---

<!-- ANCHOR:rollback -->
## 7. ROLLBACK PLAN

- **Trigger**: A chain run enqueues a step whose `needs` are not complete, a step runs twice in one chain run, or `bots workflow approve` writes inside a bot run.
- **Procedure**: Revert this child's commits in reverse order, newest first. The `workflow` group is an additive JSON field under 018 D6, so a revert leaves `PAYLOAD_CONTRACT` at 1 and `schemaVersion` at `'2'`. A refused verb writes nothing, so reverting the approve verb leaves no state behind. `chain.ts` and `tests/chain.vitest.ts` are new files, so their revert deletes them.
<!-- /ANCHOR:rollback -->

---


---

<!-- ANCHOR:phase-deps -->
## L2: PHASE DEPENDENCIES

```
018.017 ──┐
018.006 ──┤
018.008 ──┼──► 018.011 ──► 018.012 ──► 018.013 ──► 018.014 ──► 018.016
018.010 ──┘
```

| Phase | Depends On | Blocks |
|-------|------------|--------|
| 018.006 | 018.017, 018.001, 018.002 and 018.005 | 018.004, 018.010, 018.011 and 018.019 |
| 018.008 | 018.017, 018.004 and 018.007 | 018.009, 018.010, 018.011, 018.012 and 018.013 |
| 018.010 | 018.017, 018.001, 018.006, 018.007, 018.008 and 018.009 | 018.011 and 018.014 |
| 018.011 | 018.017, 018.006, 018.008 and 018.010 | 018.012 and 018.014 |
| 018.012 | 018.017, 018.007, 018.008 and 018.011 | 018.013 and 018.018 |
| 018.014 | 018.017, 018.010, 018.011 and 018.013 | 018.018 |
| 018.016 | 018.001 to 018.015 and 018.017 to 018.019, each merged, and 017 | None |
<!-- /ANCHOR:phase-deps -->

---


---

<!-- ANCHOR:dependency-graph -->
## L3: DEPENDENCY GRAPH

```
┌──────────────┐     ┌──────────────┐     ┌──────────────┐
│      W1      │────►│      W2      │────►│      W3      │
│ chain, store │     │ drain, tests │     │ verb, docs   │
└──────────────┘     └──────────────┘     └──────┬───────┘
                                                 │
                                          ┌──────▼───────┐
                                          │  W4 to W7    │
                                          │ Z1 Z5 Z2 Z3  │
                                          │ Z4           │
                                          └──────────────┘
```

### Dependency Matrix

| Component | Depends On | Produces | Blocks |
|-----------|------------|----------|--------|
| Wave 1 | 018.017, 018.006, 018.008 and 018.010 merged | `chain.ts` reader and planner, the approval store in `installer.ts` and `state-root.ts`, the `bot-check.cjs` chain fixture | Wave 2, Wave 3 |
| Wave 2 | Wave 1 | The drain hook in `request-drain.ts`, the `workflow` group in `run-record.ts`, the `chain` tests | Wave 3 |
| Wave 3 | Wave 2 | The `bots workflow approve <workflow-id>` verb in `$B`, the contract pages and `lib/README.md` | Wave 4 to 7 |
| Wave 4 to 7 | Wave 3 | Z1 surface sync, Z5 the map kept current, Z2 review, Z3 fix commits, Z4 the gates and `implementation-summary.md` | None |
<!-- /ANCHOR:dependency-graph -->

---

<!-- ANCHOR:critical-path -->
## L3: CRITICAL PATH

1. **W1 chain reader, approval store and chain fixture** - one wave - CRITICAL
2. **W2 drain hook, run record and chain tests** - one wave - CRITICAL
3. **W3 approve verb, contracts and `lib/README.md`** - one wave - CRITICAL
4. **W4 to W7 the tail, Z1, Z5, Z2, Z3 and Z4** - four waves - CRITICAL

**Total Critical Path**: 7 waves

**Parallel Opportunities**:
- T001, T002 and T003 share W1, at 3 workers
- T004 and T005 share W2, at 2 workers
- T006 and T007 share W3, at 2 workers
<!-- /ANCHOR:critical-path -->

---

<!-- ANCHOR:milestones -->
## L3: MILESTONES

| Milestone | Description | Success Criteria | Target |
|-----------|-------------|------------------|--------|
| M1 | Setup done | `Base: <sha>` is written in `implementation-summary.md` | W1 |
| M2 | The last build wave verified | REQ-005 prints `1` | W3 |
| M3 | The tail done | S7 prints `RESULT: PASSED` and no acceptance row reads `Unmet` | W4 to W7 |
<!-- /ANCHOR:milestones -->

---

## L3: ARCHITECTURE DECISION RECORD

### ADR-001: The drain owns the chain

**Status**: Accepted

**Context**: An operator has no declared chain for the drain to follow, and the drain cannot queue the next step of an approved workflow. The theme is that the drain follows a chain the operator approved, and no bot run touches the queue.

**Decision**: The actor is the drain. On a `completed` outcome it enqueues each step whose `needs` are all complete, with source `chain`.

**Consequences**:
- The drain is the only actor that enqueues a chain step, so `chain.ts` holds no enqueue call and only `request-drain.ts` does.
- A bot run cannot queue a step, because `drain` and `enqueue` stay in `CHILD_REFUSED_VERBS` (D5).
- A step is enqueued only when every `needs` entry is complete, so a chain whose steps have unmet `needs` enqueues nothing.

**Alternatives Rejected**:
- None recorded in the 018 plan.

---
