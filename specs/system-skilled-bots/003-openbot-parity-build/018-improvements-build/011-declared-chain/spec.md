---
title: "Feature Specification: Phase 11: declared-chain"
description: "The drain follows an operator-approved chain under a stored hash, a step cap and no re-entry, while no bot run touches the queue."
trigger_phrases:
  - "declared chain"
  - "phase 11 declared chain"
  - "approved chain and step cap"
importance_tier: "normal"
contextType: "general"
packet_pointer: "system-skilled-bots/003-openbot-parity-build/018-improvements-build/011-declared-chain"
last_updated_by: "018-plan-writer"
---
<!-- SPECKIT_TEMPLATE_SOURCE: spec-core + level2-verify + level3-arch | v2.4 -->
# Feature Specification: Phase 11: declared-chain

<!-- SPECKIT_LEVEL: 3 -->


---

## EXECUTIVE SUMMARY

An operator has no declared chain for the drain to follow, nothing stores an approved workflow hash and no step cap or no-re-entry rule bounds a chain run. This phase adds `chain.ts` to read the chain and plan each step whose `needs` are complete, the `bots workflow approve <workflow-id>` verb to store the sha256 of the workflow file under the state root and the drain hook to enqueue each ready step with source `chain` and set the run record's `workflow` group, while `drain` and `enqueue` stay in `CHILD_REFUSED_VERBS`. The first goal criterion proves it: every row of this phase has a named test and the filtered `WF-10` vitest run prints `1`, so the row scan prints no `no test for` line.

**Key Decisions**: D1 the drain enqueues ready steps, D2 approve stores the sha256, D3 a drifted hash enqueues nothing, D4 step cap 8 and no re-entry, D5 drain and enqueue stay refused, D6 run record carries the workflow group.

**Critical Dependencies**: `018.017`, which has merged, and `018.006` and `018.008`, whose `needs` model and `workflow` group this child builds on. `018.010` is file order only. It gates `installer.ts`, `state-root.ts` and `bots.cjs`, and not this child's start.

---
<!-- ANCHOR:metadata -->
## 1. METADATA

| Field | Value |
|-------|-------|
| **Level** | 3 |
| **Priority** | P1 |
| **Status** | Complete |
| **Created** | 2026-11-29 |
| **Branch** | `system-skilled-bots` |
| **Parent Spec** | `../spec.md` |
| **Parent Packet** | `system-skilled-bots/003-openbot-parity-build/018-improvements-build` |
| **Phase** | 11 of 19 |
| **Predecessor** | `010-event-intake` |
| **Successor** | `012-channel-messages` |
| **Handoff Criteria** | Every acceptance row reads `Met`, or `Waived` against a decision record, `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $F --strict` prints `RESULT: PASSED` and this child has merged into `system-skilled-bots`. |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:phase-context -->
## Phase Context

This is **Phase 11** of the 018 improvements build, a phase parent with nineteen themed children.

**Scope Boundary**: The drain follows a chain the operator approved. No bot run touches the queue. Rows: WF-10.

**Dependencies**:
- `018.017` `017-architecture-map`: the architecture map, which builds first and shows every connection this child adds.
- `018.006` `006-declared-workflows`: the workflow file and its `steps[]` `needs` model the chain reads (D1).
- `018.008` `008-record-provenance`: the run record's `workflow` group the drain hook sets (D6).
- `018.010` `010-event-intake`: file order only, on `installer.ts`, `state-root.ts`, `.skilled/bin/bots.cjs`, `contracts/records.md`, `contracts/refusals.md` and `lib/README.md`. This child's edits there wait for its merge, which parks T002, T006 and T007. Nothing else waits.

**Deliverables**:
- `.skilled/skills/system-skilled-bots/runtime/lib/chain.ts` and `tests/chain.vitest.ts`.
- `.skilled/skills/system-skilled-bots/runtime/lib/request-drain.ts`, `installer.ts`, `state-root.ts`, `run-record.ts`, `.skilled/skills/system-skilled-bots/scripts/bot-check.cjs` and a fixture, and `.skilled/bin/bots.cjs`.
- `specs/system-skilled-bots/003-openbot-parity-build/contracts/records.md` and `refusals.md`.
- `.skilled/skills/system-skilled-bots/runtime/lib/README.md`.
<!-- /ANCHOR:phase-context -->

---

<!-- ANCHOR:problem -->
## 2. PROBLEM & PURPOSE

### Problem Statement
An operator has no declared chain for the drain to follow. Nothing stores an approved workflow hash, so a chain file can change after approval, and no step cap or no-re-entry rule bounds a chain run. The drain cannot queue the next step of an approved workflow, and no bot run may touch the queue.

### Purpose
The drain follows an operator-approved chain under a stored hash, a step cap and no re-entry, while no bot run touches the queue.
<!-- /ANCHOR:problem -->

<!-- ANCHOR:measured-behavior -->
### Measured Behavior

Captured on 2026-11-29 at `d90d0bcfd1f`, from the repository root, with `RT=.skilled/skills/system-skilled-bots/runtime`, `CR=.skilled/crates/bots-tui`, `B=.skilled/bin/bots.cjs` and `P=specs/system-skilled-bots/003-openbot-parity-build`.

```text
$ rg -n "const CHILD_REFUSED_VERBS" $B
211:const CHILD_REFUSED_VERBS = new Set(['answer', 'enable', 'skill', 'run', 'disable', 'pause', 'resume', 'enqueue', 'drain', 'schedule']);
$ ls $RT/lib/chain.ts
ls: .skilled/skills/system-skilled-bots/runtime/lib/chain.ts: No such file or directory
$ rg -c 'workflow approve' $B
```
<!-- /ANCHOR:measured-behavior -->

---

<!-- ANCHOR:scope -->
## 3. SCOPE

### In Scope
- WF-10: Add a declared chain the drain follows, on the `needs` model, under the approved hash, with a step cap and no re-entry

### Rows

| Row | Opportunity | Value | Cost | Rank |
|-----|-------------|-------|------|------|
| WF-10 | Add a declared chain the drain follows, on the `needs` model, under the approved hash, with a step cap and no re-entry | High | L | 20 |

### Decisions

| D | Decision |
|---|---|
| D1 | The actor is the drain. On a `completed` outcome it enqueues each step whose `needs` are all complete, with source `chain` |
| D2 | `bots workflow approve <workflow-id>` stores the sha256 of the workflow file under the state root. It is refused inside a bot run with `child-write-refused: workflow runs no write inside a bot run` |
| D3 | A file whose hash differs from the approved one makes the drain enqueue nothing |
| D4 | `CHAIN_STEP_CAP` is 8. A step runs at most once per chain run |
| D5 | `drain` and `enqueue` stay in `CHILD_REFUSED_VERBS` |
| D6 | The drain hook sets the run record's `workflow` group on runs it queued |

### Out of Scope
- Any change that lets a bot run start, queue, schedule or answer a run of any bot, which 018's D3 bars
- Rows the other eighteen 018 children own
- `drain` and `enqueue` stay in `CHILD_REFUSED_VERBS` (D5)

### Files to Change

| File Path | Change Type | Description |
|-----------|-------------|-------------|
| `.skilled/skills/system-skilled-bots/runtime/lib/chain.ts` | Create | Reads the chain and plans each step whose `needs` are complete (D1) |
| `.skilled/skills/system-skilled-bots/runtime/tests/chain.vitest.ts` | Create | The chain checks (REQ-001, REQ-002, REQ-003, REQ-004, REQ-006) |
| `.skilled/skills/system-skilled-bots/runtime/lib/request-drain.ts` | Modify | The drain enqueues each ready step with source `chain` (D1) |
| `.skilled/skills/system-skilled-bots/runtime/lib/installer.ts` | Modify | Stores the approved sha256 under the state root (D2) |
| `.skilled/skills/system-skilled-bots/runtime/lib/state-root.ts` | Modify | The approved hash lives under the state root (D2) |
| `.skilled/skills/system-skilled-bots/runtime/lib/run-record.ts` | Modify | The run record's `workflow` group (D6) |
| `.skilled/skills/system-skilled-bots/scripts/bot-check.cjs` and its chain fixture | Modify | A chain fixture for the `needs` model (D1) |
| `.skilled/bin/bots.cjs` | Modify | `bots workflow approve <workflow-id>` (D2, REQ-005) |
| `specs/system-skilled-bots/003-openbot-parity-build/contracts/records.md` | Modify | The run record's `workflow` group (D6) |
| `specs/system-skilled-bots/003-openbot-parity-build/contracts/refusals.md` | Modify | `child-write-refused: workflow runs no write inside a bot run` (D2) |
| `.skilled/skills/system-skilled-bots/runtime/lib/README.md` | Modify | The chain and the approval store (D1, D2) |
| `.skilled/skills/system-skilled-bots/ARCHITECTURE.md` and `assets/architecture-map.html` | Modify | Only when Z5 finds a connection this child changed |
<!-- /ANCHOR:scope -->

---

<!-- ANCHOR:requirements -->
## 4. REQUIREMENTS

REQ ids run in one sequence across the P0 and P1 tables. A new requirement takes the highest REQ id plus one. validate.sh does not link ids between files.

### P0 - Blockers (MUST complete)

| ID | Row | Requirement | Acceptance check |
|----|-----|-------------|------------------|
| REQ-001 | WF-10 | In a two-step fixture the drain enqueues step two exactly once after step one completes | `vt chain.vitest.ts "WF-10 follows"` prints `1` |
| REQ-002 | WF-10 | A chain file edited after approval makes the drain enqueue nothing | `vt chain.vitest.ts "WF-10 drift"` prints `1` |
| REQ-003 | WF-10 | A failed step enqueues nothing, a ninth step is refused and no step runs twice | `vt chain.vitest.ts "WF-10 bounds"` prints `1` |
| REQ-004 | WF-10 | `bots enqueue` under the run marker still exits 2 with `child-write-refused` | `vt chain.vitest.ts "WF-10 bar"` prints `1` |
| REQ-005 | WF-10 | Approve is refused inside a bot run before its own argument checks, with and without an id | V-005 in `acceptance-criteria.md` prints `2` |
| REQ-006 | WF-10 | A chain-queued run records its workflow and step | `vt chain.vitest.ts "WF-10 record"` prints `1` |

Each `vt` check prints `1`.

### P1 - Required (complete OR user-approved deferral)

None. Every requirement above is P0.

> Acceptance criteria for these requirements live in `acceptance-criteria.md`,
> which is the document that decides whether this packet may close.
<!-- /ANCHOR:requirements -->

---

<!-- ANCHOR:success-criteria -->
## 5. SUCCESS CRITERIA

- **SC-001**: Every row of this phase has a named test and the filtered `WF-10` run passes.
- **SC-002**: The runtime tests and the type check pass.
- **SC-003**: Each of the four write verbs is refused `child-write-refused` inside a bot run.
- **SC-004**: The manual testing playbook validates with 58 scenarios and no violation.
- **SC-005**: The phase review records a Fable medium pass and no open failure.
- **SC-006**: Strict validation passes and no acceptance row reads `Unmet`.
- **SC-007**: The chain module holds no enqueue call, so only the drain queues a step.
<!-- /ANCHOR:success-criteria -->

---

<!-- ANCHOR:risks -->
## 6. RISKS & DEPENDENCIES

| Type | Item | Impact | Mitigation |
|------|------|--------|------------|
| Dependency | `018.017` | The architecture map, which builds first and shows every connection this child adds | The phase waits for 018.017 to merge before its first wave starts |
| Dependency | `018.006` | The chain has no `needs` model to read, so D1 cannot be built | The phase waits for 018.006 to merge before its first wave starts |
| Dependency | `018.008` | The drain hook has no `workflow` group to set, so D6 cannot be built | The phase waits for 018.008 to merge before its first wave starts |
| Dependency | `018.010` | File order only, on `installer.ts`, `state-root.ts`, `.skilled/bin/bots.cjs`, `contracts/records.md`, `contracts/refusals.md` and `lib/README.md`. One owner writes at a time | This child opens before it merges and parks T002, T006 and T007 until it has |
| Risk | A Vibe worker invents a line or flag | High | Z2 and each child's row tests. Briefs name the exact REQ text |
| Risk | `bots.cjs` has twelve owners across W21 to W33 | High | One wave each. A held runtime unit holds every later one |
| Risk | CLI usage checks run before the child bar | Med | `SKILLED_BOT_RUN_ID=x node .skilled/bin/bots.cjs enqueue x` prints `bots: enqueue needs --source` first today, so a new write verb checks the bar first |
<!-- /ANCHOR:risks -->

---


## 7. NON-FUNCTIONAL REQUIREMENTS

### Performance
- **NFR-P01**: A chain run enqueues at most 8 steps and each step runs at most once per chain run (D4).

### Security
- **NFR-S01**: No bot run writes to the queue, because `drain` and `enqueue` stay in `CHILD_REFUSED_VERBS` and `bots workflow approve` is refused inside a bot run (D2, D5).

### Reliability
- **NFR-R01**: The drain enqueues nothing when the chain file's hash differs from the approved one, so a drifted file never queues a step (D3).

---

## 8. EDGE CASES

- Empty input: A chain whose steps have unmet `needs` enqueues nothing until the step they need completes (REQ-001).
- Maximum input: A ninth step is refused, because `CHAIN_STEP_CAP` is 8 (REQ-003).
- Failure path: A failed step enqueues nothing and a chain file edited after approval makes the drain enqueue nothing (REQ-003, REQ-002).

---

## 9. COMPLEXITY ASSESSMENT

| Dimension | Score | Triggers |
|-----------|-------|----------|
| Scope | 23/25 | Files: 11, LOC: about 800, Systems: 4, plus `ARCHITECTURE.md` and `assets/architecture-map.html` when Z5 updates them |
| Risk | 21/25 | Auth: N, API: N, Breaking: N, D rows: 6 |
| Research | 4/20 | Reads the drain, the installer, the state root and the run record first |
| Multi-Agent | 12/15 | Workstreams: 3 |
| Coordination | 12/15 | Dependencies: 3 |
| **Total** | **72/100** | **Level 3** |

---

## 10. RISK MATRIX

| Risk ID | Description | Impact | Likelihood | Mitigation |
|---------|-------------|--------|------------|------------|
| R-001 | A Vibe worker invents a line or flag | H | M | Z2 and each child's row tests. Briefs name the exact REQ text |
| R-002 | `bots.cjs` has twelve owners across W21 to W33 | H | M | One wave each. A held runtime unit holds every later one |
| R-003 | CLI usage checks run before the child bar | M | M | `SKILLED_BOT_RUN_ID=x node .skilled/bin/bots.cjs enqueue x` prints `bots: enqueue needs --source` first today, so a new write verb checks the bar first |

---

## 11. USER STORIES

### US-001: Declared chain the drain follows (Priority: P0)

**As an** operator, **I want** the drain to follow a declared chain on the `needs` model under the approved hash, with a step cap and no re-entry, **so that** no bot run touches the queue.

**Acceptance criteria:** see `acceptance-criteria.md` (rows referencing this story).

---

<!-- ANCHOR:questions -->
## 12. OPEN QUESTIONS

None block the plan.
<!-- /ANCHOR:questions -->

---

## RELATED DOCUMENTS

- **Implementation Plan**: See `plan.md`
- **Task Breakdown**: See `tasks.md`
- **Verification Checklist**: See `tasks.md`
- **Parent Spec**: See `../spec.md`
- **Goal**: See `goal.md`

---


