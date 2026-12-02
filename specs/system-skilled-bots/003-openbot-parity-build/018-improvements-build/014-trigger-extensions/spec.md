---
title: "Feature Specification: Phase 14: trigger-extensions"
description: "A polling bot resumes from its cursor, the intake reconciles by poll under one key, and a routine holds several cron starts."
trigger_phrases:
  - "trigger extensions"
  - "phase 14 trigger extensions"
  - "poll cursor and cron starts"
importance_tier: "normal"
contextType: "general"
packet_pointer: "system-skilled-bots/003-openbot-parity-build/018-improvements-build/014-trigger-extensions"
last_updated_by: "018-plan-writer"
---
<!-- SPECKIT_TEMPLATE_SOURCE: spec-core + level2-verify + level3-arch | v2.4 -->
# Feature Specification: Phase 14: trigger-extensions

<!-- SPECKIT_LEVEL: 3 -->


---

## EXECUTIVE SUMMARY

A polling bot has no cursor on the cron trigger, the intake has no polling reconcile leg beside its event start, and a routine supports one start. This phase adds a `cursor: true` cron cursor stored on a completed run, a reconcile leg inside the operator-side intake that shares the webhook's key, and several cron starts on one routine. The first goal criterion proves it: `WF-15`, `WF-17` and `IO-37` each carry a named test and the filtered runtime run prints `1`.

**Key Decisions**: D1 cursor stored on completed runs, D2 shared key settled before any poller, D3 poller inside the operator-side intake, D4 one-start rule lifts for cron

**Critical Dependencies**: `018.017` `017-architecture-map`, which has merged, and `018.010` `010-event-intake`, whose event key the reconcile leg shares. `018.011` `011-declared-chain` and `018.013` `013-grants-and-skills` are file order only. They gate `bot-check.cjs`, `installer.ts`, `state-root.ts` and `runner.ts`, and not this child's start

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
| **Phase** | 14 of 19 |
| **Predecessor** | `013-grants-and-skills` |
| **Successor** | `015-create-mode-rename` |
| **Handoff Criteria** | Every acceptance row reads `Met`, or `Waived` against a decision record, `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $F --strict` prints `RESULT: PASSED` and this child has merged into `system-skilled-bots`. |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:phase-context -->
## Phase Context

This is **Phase 14** of the 018 improvements build, a phase parent with nineteen themed children.

**Scope Boundary**: More ways to start a run without a new actor: a poll cursor, a reconcile leg that shares the webhook's key, and several cron starts. Rows: WF-15, WF-17, IO-37.

**Dependencies**:
- `018.017` `017-architecture-map`, in wave W19.
- `018.010` `010-event-intake`, in wave W27: the key the poll leg shares (D2).
- `018.011` `011-declared-chain`: file order only, on `bot-check.cjs`, `installer.ts`, `state-root.ts` and `contracts/records.md`. This child's edits there wait for its merge, which parks T002, T004, T005 and the `records.md` brief of T007. Nothing else waits.
- `018.013` `013-grants-and-skills`: file order only, on `runner.ts`, `state-root.ts` and `contracts/records.md`. This child's edits there wait for its merge, which parks T002 and the `records.md` brief of T007. Nothing else waits.

**Deliverables**:
- The runtime library: `.skilled/skills/system-skilled-bots/runtime/lib/definition.ts`, `state-root.ts`, `runner.ts`, `routine.ts`, `cron-translator.ts`, `slot-lister.ts`, `slot-accounting.ts`, `installer.ts` and `event-intake.ts`.
- `.skilled/skills/system-skilled-bots/scripts/bot-check.cjs` and its fixtures.
- `.skilled/skills/system-skilled-bots/assets/bot-template.txt`.
- `.skilled/skills/system-skilled-bots/skilled-bot-creation/references/bot-definition.md`.
- The runtime tests `runner`, `routine`, `cron-translator`, `installer`, `bot-check` and `event-intake`.
- `specs/system-skilled-bots/003-openbot-parity-build/contracts/records.md`.
- The decision record `decision-record.md` in this folder.
<!-- /ANCHOR:phase-context -->

---

<!-- ANCHOR:problem -->
## 2. PROBLEM & PURPOSE

### Problem Statement
A polling bot has no cursor on the cron trigger, so it cannot resume from its last watermark. The intake has no polling reconcile leg beside its event start, so nothing reconciles by poll under the webhook's key. A routine supports one start, so several cron starts on one routine are refused.

### Purpose
A polling bot resumes from its cursor, the intake reconciles by poll under one key, and a routine holds several cron starts.
<!-- /ANCHOR:problem -->

<!-- ANCHOR:measured-behavior -->
### Measured Behavior

Captured on 2026-11-29 at `d90d0bcfd1f`, from the repository root, with `RT=.skilled/skills/system-skilled-bots/runtime`, `CR=.skilled/crates/bots-tui`, `B=.skilled/bin/bots.cjs` and `P=specs/system-skilled-bots/003-openbot-parity-build`.

```text
$ rg -c 'routine-starts-multiple-cron' $RT/lib/routine.ts
1
```
<!-- /ANCHOR:measured-behavior -->

---

<!-- ANCHOR:scope -->
## 3. SCOPE

### In Scope
- WF-15: A poll cursor on the cron trigger, so a polling bot resumes from its last watermark
- WF-17: Add a polling reconcile leg to the intake, declared as a cron start beside the event start, sharing one idempotency key with the webhook leg
- IO-37: Allow several cron starts on one routine

### Rows

| Row | Opportunity | Value | Cost | Rank |
|-----|-------------|-------|------|------|
| WF-15 | A poll cursor on the cron trigger, so a polling bot resumes from its last watermark | Medium | M | 43 |
| WF-17 | Add a polling reconcile leg to the intake, declared as a cron start beside the event start, sharing one idempotency key with the webhook leg | Medium | L | 45 |
| IO-37 | Allow several cron starts on one routine | Low | M | 55 |

### Decisions

| D | Decision |
|---|---|
| D1 | A cron bot with `cursor: true` gets `SKILLED_BOT_CURSOR`, and its last `[CURSOR] <value>` line is stored only on a completed run. The polling bot queues nothing |
| D2 | T001 settles the shared key before any poller: which ClickUp field identifies one entry into a status, and whether the poll can rebuild 010's key |
| D3 | The poller runs inside the operator-side intake, never in a precheck and never in a bot. Its ClickUp API credential is a vault name, never a value in a file, argv or plist. |
| D4 | The one-start rule lifts for cron beside cron and for one cron beside one event start. Calendar entries merge into one job, and the 15-minute floor is measured over the merged slots |

### Out of Scope
- Any change that lets a bot run start, queue, schedule or answer a run of any bot, which 018's D3 bars
- Rows the other eighteen 018 children own
- The polling bot queues nothing, which D1 states: its last `[CURSOR] <value>` line is stored only on a completed run
- A poller in a precheck or in a bot, which D3 bars: the poller runs inside the operator-side intake

### Files to Change

| File Path | Change Type | Description |
|-----------|-------------|-------------|
| `.skilled/skills/system-skilled-bots/runtime/lib/definition.ts` | Modify | A cron bot with `cursor: true` gets `SKILLED_BOT_CURSOR` (D1) |
| `.skilled/skills/system-skilled-bots/runtime/lib/state-root.ts` | Modify | The stored `[CURSOR] <value>` line (D1) |
| `.skilled/skills/system-skilled-bots/runtime/lib/runner.ts` | Modify | Two consecutive fires read different cursors (REQ-001) |
| `.skilled/skills/system-skilled-bots/runtime/lib/routine.ts` | Modify | Two cron starts whose merged slots fall under 15 minutes are refused `routine-floor-15-minutes` (REQ-005) |
| `.skilled/skills/system-skilled-bots/runtime/lib/cron-translator.ts` | Modify | Calendar entries merge into one job (D4) |
| `.skilled/skills/system-skilled-bots/runtime/lib/slot-lister.ts` | Modify | The merged slots are listed (D4) |
| `.skilled/skills/system-skilled-bots/runtime/lib/slot-accounting.ts` | Modify | The 15-minute floor is measured over the merged slots (D4) |
| `.skilled/skills/system-skilled-bots/runtime/lib/installer.ts` | Modify | The plist holds the entries of both cron starts (REQ-004) |
| `.skilled/skills/system-skilled-bots/runtime/lib/event-intake.ts` | Modify | The reconcile leg yields one request and one duplicate (REQ-003) |
| `.skilled/skills/system-skilled-bots/scripts/bot-check.cjs` and its fixtures | Modify | The checker accepts two cron starts (REQ-004) |
| `.skilled/skills/system-skilled-bots/assets/bot-template.txt` | Modify | The template carries the `cursor: true` key (D1) |
| `.skilled/skills/system-skilled-bots/skilled-bot-creation/references/bot-definition.md` | Modify | The definition reference documents `cursor: true` (D1) |
| `.skilled/skills/system-skilled-bots/runtime/tests/runner.vitest.ts`, `routine.vitest.ts`, `cron-translator.vitest.ts`, `installer.vitest.ts`, `bot-check.vitest.ts` and `event-intake.vitest.ts` | Modify | The row tests for REQ-001, REQ-003, REQ-004 and REQ-005 |
| `specs/system-skilled-bots/003-openbot-parity-build/contracts/records.md` | Modify | The cursor and the shared key in the record contract (D1, D2) |
| `specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/014-trigger-extensions/decision-record.md` | Create | The shared-key decision record T001 writes (D2, REQ-002) |
| `.skilled/skills/system-skilled-bots/ARCHITECTURE.md` and `assets/architecture-map.html` | Modify | Only when Z5 finds a connection this child changed |
| `.skilled/skills/system-skilled-bots/runtime/lib/event-poll-clickup.ts` | Create | The ClickUp poll fetcher behind an injected fetch, with bounded paging, a request timeout, backoff on 429 and a cursor written only after a successful pass (D3, operator decision 2026-12-01) |
| `.skilled/skills/system-skilled-bots/runtime/tests/event-poll-clickup.vitest.ts` | Create | The fetcher's tests on recorded-shape answers, with no network call (operator decision 2026-12-01) |
| The `intake:<provider>` job wiring in `installer.ts` or the `bots intake listen` path, `runner.ts` and `contracts/refusals.md` | Modify | The cron start beside an event start drives the poll inside the intake job, every cron expression reaches slot accounting, and `intake-poll-failed` and `intake-poll-team-invalid` get their refusal rows (operator decision 2026-12-01) |
<!-- /ANCHOR:scope -->

---

<!-- ANCHOR:requirements -->
## 4. REQUIREMENTS

REQ ids run in one sequence across the P0 and P1 tables. A new requirement takes the highest REQ id plus one. validate.sh does not link ids between files.

### P0 - Blockers (MUST complete)

| ID | Row | Requirement | Acceptance check |
|----|-----|-------------|------------------|
| REQ-001 | WF-15 | Two consecutive fires read different cursors and the second starts where the first stopped | `vt runner.vitest.ts WF-15` prints `1` |
| REQ-002 | WF-17 | The shared key is recorded | `rg -c -i '^\| \*\*Shared key\*\* \|' $F/decision-record.md` prints `1` |
| REQ-003 | WF-17 | A status move delivered by the webhook fixture and then found by the poll fixture yields one request and one duplicate | `vt event-intake.vitest.ts WF-17` prints `1` |
| REQ-004 | IO-37 | The checker accepts two cron starts and the plist holds the entries of both | `vt bot-check.vitest.ts IO-37` prints `1` and `vt installer.vitest.ts IO-37` prints `1` |
| REQ-005 | IO-37 | Two cron starts whose merged slots fall under 15 minutes are refused `routine-floor-15-minutes` | `vt routine.vitest.ts IO-37` prints `1` |

### P1 - Required (complete OR user-approved deferral)

None. Every requirement above is P0.

> Acceptance criteria for these requirements live in `acceptance-criteria.md`,
> which is the document that decides whether this packet may close.
<!-- /ANCHOR:requirements -->

---

<!-- ANCHOR:success-criteria -->
## 5. SUCCESS CRITERIA

- **SC-001**: Every row has a named test and the filtered runtime run passes.
- **SC-002**: The runtime tests and the type check pass.
- **SC-003**: Each write verb is refused `child-write-refused` inside a bot run marker.
- **SC-004**: The manual testing playbook validator passes with 58 scenarios and no violation.
- **SC-005**: One Fable medium review records a pass and no open failure.
- **SC-006**: Strict validation passes and no acceptance row reads `Unmet`.
- **SC-007**: The decision record holds one `**Shared key**` row.
<!-- /ANCHOR:success-criteria -->

---

<!-- ANCHOR:risks -->
## 6. RISKS & DEPENDENCIES

| Type | Item | Impact | Mitigation |
|------|------|--------|------------|
| Dependency | `018.017` `017-architecture-map`, in wave W19 | The map shows no connection this child adds | The architecture map builds first and shows every connection this child adds |
| Dependency | `018.010` `010-event-intake`, in wave W27: the key the poll leg shares (D2) | The reconcile leg has no key to share | D2's T001 settles the key before any poller, and 014 adds a second marker if 010's key cannot be rebuilt |
| Dependency | `018.011` `011-declared-chain` | File order only, on `bot-check.cjs`, `installer.ts`, `state-root.ts` and `contracts/records.md`. One owner writes at a time | This child opens before it merges and parks T002, T004, T005 and the `records.md` brief of T007 until it has |
| Dependency | `018.013` `013-grants-and-skills` | File order only, on `runner.ts`, `state-root.ts` and `contracts/records.md`. One owner writes at a time | This child opens before it merges and parks T002 and the `records.md` brief of T007 until it has |
| Risk | A Vibe worker invents a line or flag | High | Z2 and each child's row tests. Briefs name the exact REQ text |
| Risk | `bots.cjs` has twelve owners across W21 to W33 | Med | One wave each. A held runtime unit holds every later one |
| Risk | CLI usage checks run before the child bar | Low | `SKILLED_BOT_RUN_ID=x node .skilled/bin/bots.cjs enqueue x` prints `bots: enqueue needs --source` first today, so a new write verb checks the bar first |
| Risk | The ClickUp shared key may not be rebuildable from a poll | High | 014 T001 decides before any poller. If it cannot be rebuilt, 014 adds a second marker and 010's key stays |
<!-- /ANCHOR:risks -->

---


## 7. NON-FUNCTIONAL REQUIREMENTS

### Performance
- **NFR-P01**: The 15-minute floor is measured over the merged slots of every cron start on one routine (D4).

### Security
- **NFR-S01**: N/A: the poller runs inside the operator-side intake (D3), so the child opens no new listener.

### Reliability
- **NFR-R01**: The last `[CURSOR] <value>` line is stored only on a completed run (D1).

---

## 8. EDGE CASES

- Empty input: A first fire with no stored `[CURSOR] <value>` line runs, and the second fire starts where the first stopped (REQ-001).
- Maximum input: Two cron starts are accepted and the plist holds the entries of both (REQ-004).
- Failure path: Two cron starts whose merged slots fall under 15 minutes are refused `routine-floor-15-minutes` (REQ-005).

---

## 9. COMPLEXITY ASSESSMENT

| Dimension | Score | Triggers |
|-----------|-------|----------|
| Scope | 22/25 | Files: 16, LOC: about 1400, Systems: 3, plus `ARCHITECTURE.md` and `assets/architecture-map.html` when Z5 updates them |
| Risk | 18/25 | Auth: N, API: Y, Breaking: Y |
| Research | 8/20 | T001 settles the shared key from ClickUp's status field before any poller (D2) |
| Multi-Agent | 12/15 | Workstreams: 3 |
| Coordination | 12/15 | Dependencies: 3 |
| **Total** | **72/100** | **Level 3** |

---

## 10. RISK MATRIX

| Risk ID | Description | Impact | Likelihood | Mitigation |
|---------|-------------|--------|------------|------------|
| R-001 | A Vibe worker invents a line or flag | H | M | Z2 and each child's row tests. Briefs name the exact REQ text |
| R-002 | `bots.cjs` has twelve owners across W21 to W33 | M | M | One wave each. A held runtime unit holds every later one |
| R-003 | CLI usage checks run before the child bar | L | L | `SKILLED_BOT_RUN_ID=x node .skilled/bin/bots.cjs enqueue x` prints `bots: enqueue needs --source` first today, so a new write verb checks the bar first |
| R-004 | The ClickUp shared key may not be rebuildable from a poll | H | M | 014 T001 decides before any poller. If it cannot be rebuilt, 014 adds a second marker and 010's key stays |

---

## 11. USER STORIES

### US-001: Poll cursor on the cron trigger (Priority: P1)

**As an** operator, **I want** a polling bot to resume from its last watermark, **so that** there are more ways to start a run without a new actor.

**Acceptance criteria:** see `acceptance-criteria.md` (rows referencing this story).

---

### US-002: Polling reconcile leg on one key (Priority: P1)

**As an** operator, **I want** the intake to reconcile by poll under the webhook's key, **so that** there are more ways to start a run without a new actor.

**Acceptance criteria:** see `acceptance-criteria.md` (rows referencing this story).

---

### US-003: Several cron starts on one routine (Priority: P2)

**As an** operator, **I want** a routine to hold several cron starts, **so that** there are more ways to start a run without a new actor.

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


