---
title: "Feature Specification: Phase 4: routine-clock"
description: "Each routine shows its next fire, last run and missed slots, sends one failure notice per streak and can be previewed before it is live."
trigger_phrases:
  - "routine clock"
  - "phase 4 routine clock"
  - "routine clock and failure notice"
importance_tier: "normal"
contextType: "general"
packet_pointer: "system-skilled-bots/003-openbot-parity-build/018-improvements-build/004-routine-clock"
last_updated_by: "018-plan-writer"
---
<!-- SPECKIT_TEMPLATE_SOURCE: spec-core + level2-verify + level3-arch | v2.4 -->
# Feature Specification: Phase 4: routine-clock

<!-- SPECKIT_LEVEL: 3 -->


---

## EXECUTIVE SUMMARY

An operator cannot see when a routine will fire or what its last run did, because the routines payload carries neither, a skipped slot leaves no trace, and a failing routine sends a notice on every failure. The routine state now records the last run id, instant and outcome, a skipped slot reads as missed, the routines payload and the Routines tab carry next fire and last run, the text row prints the routine's instruction, a read-only preview prints the next five fire times, and the fatigue threshold becomes a repository setting. The first goal criterion proves it: each of the six rows has a named test and the filtered vitest run prints `1`.

**Key Decisions**: D1 one failure notice per streak, D2 state records the last run, D3 additive routine clock fields, D4 preview is a pure read, D5 fatigue threshold defaults to 10 and D6 text row prints `what`.

**Critical Dependencies**: `018.017` and `018.002`, both merged. `018.003` and `018.006` are file order only. Each gates the files it owns and not this child's start.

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
| **Phase** | 4 of 19 |
| **Predecessor** | `003-screen-fixes` |
| **Successor** | `005-recipe-gallery` |
| **Handoff Criteria** | Every acceptance row reads `Met`, or `Waived` against a decision record, `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $F --strict` prints `RESULT: PASSED` and this child has merged into `system-skilled-bots`. |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:phase-context -->
## Phase Context

This is **Phase 4** of the 018 improvements build, a phase parent with nineteen themed children.

**Scope Boundary**: A routine shows when it fires and what happened, fails quietly after the first notice, and can be previewed before it is live. Rows: IO-03, IO-11, IO-08, IO-18, IO-21, IO-24.

**Dependencies**:
- `018.017`, the architecture map, which builds first and shows every connection this child adds.
- `018.002`, in file order.
- `018.003`: file order only, on the crate's `model.rs`, `view/panes.rs` and `tests/panes.rs`. This child's edits there wait for its merge, which parks T008. Nothing else waits.
- `018.006`: file order only, on `routine.ts`, `.skilled/bin/bots.cjs`, `contracts/cli-json.md` and `contracts/records.md`. This child's edits there wait for its merge, which parks T003, T006, T007 and T009. Nothing else waits.

**Deliverables**:
- `.skilled/skills/system-skilled-bots/runtime/lib/delivery.ts`, `runner.ts`, `routine-state.ts`, `routine.ts`, `status.ts`, `slot-accounting.ts`, `slot-lister.ts`, `cron-translator.ts`, `repo-config.ts` and `.skilled/bin/bots.cjs`.
- `.skilled/crates/bots-tui/src/model.rs`, `view/panes.rs` and `tests/panes.rs`.
- `routines.json` in `.skilled/crates/bots-tui/tests/fixtures/payloads/` and its packet copy in `specs/system-skilled-bots/003-openbot-parity-build/003-terminal-screen/002-architecture-and-contracts/design/payloads/`.
- `specs/system-skilled-bots/003-openbot-parity-build/contracts/cli-json.md` and `records.md` section 6.
<!-- /ANCHOR:phase-context -->

---

<!-- ANCHOR:problem -->
## 2. PROBLEM & PURPOSE

### Problem Statement
An operator cannot see when a routine will fire or what its last run did, because the routines payload carries neither. A skipped slot leaves no trace, and a failing routine sends a notice on every failure instead of one per streak. The routine's own instruction is missing from the text row, and there is no way to preview a schedule before it is installed.

### Purpose
Each routine shows its next fire, last run and missed slots, sends one failure notice per streak and can be previewed before it is live.
<!-- /ANCHOR:problem -->

<!-- ANCHOR:measured-behavior -->
### Measured Behavior

Captured on 2026-11-29 at `d90d0bcfd1f`, from the repository root, with `RT=.skilled/skills/system-skilled-bots/runtime`, `CR=.skilled/crates/bots-tui`, `B=.skilled/bin/bots.cjs` and `P=specs/system-skilled-bots/003-openbot-parity-build`.

```text
$ rg -c nextFireAt $RT/lib $B
exit=1
$ rg -n "FATIGUE_THRESHOLD = 10" $RT/lib/routine-state.ts
38:export const FATIGUE_THRESHOLD = 10;
```
<!-- /ANCHOR:measured-behavior -->

---

<!-- ANCHOR:scope -->
## 3. SCOPE

### In Scope
- IO-03: Send one failure message on the first failure after a success, then stay quiet until the fatigue stop
- IO-11: Show each routine's clock: record the last run and its outcome in the routine state, report a skipped slot as missed without replaying it, and put next fire, last run and the missed-slot summary on the routines payload and the Routines tab
- IO-08: Print the routine's own instruction in the `bots routines` text row, which the JSON already carries
- IO-18: Add a read-only schedule preview that prints the phrase, the time zone and the next five fire times before install
- IO-21: Make the fatigue threshold a repository setting and name the dominant failure in the question
- IO-24: Compute the routine failure streak once per call instead of once per bot

### Rows

| Row | Opportunity | Value | Cost | Rank |
|-----|-------------|-------|------|------|
| IO-03 | Send one failure message on the first failure after a success, then stay quiet until the fatigue stop | High | S | 7 |
| IO-11 | Show each routine's clock: record the last run and its outcome in the routine state, report a skipped slot as missed without replaying it, and put next fire, last run and the missed-slot summary on the routines payload and the Routines tab | High | M | 13 |
| IO-08 | Print the routine's own instruction in the `bots routines` text row, which the JSON already carries | Medium | S | 27 |
| IO-18 | Add a read-only schedule preview that prints the phrase, the time zone and the next five fire times before install | Medium | S | 30 |
| IO-21 | Make the fatigue threshold a repository setting and name the dominant failure in the question | Medium | S | 33 |
| IO-24 | Compute the routine failure streak once per call instead of once per bot | Medium | S | 36 |

### Decisions

| D | Decision |
|---|---|
| D1 | A failure message goes out only when the failure streak is one. A local-only bot gets one inbox notice |
| D2 | The routine state file records the last run id, instant and outcome. A skipped slot is reported as missed and never fired |
| D3 | `nextFireAt`, `lastRun`, `lastFire` and `missed` are additive on each routines row |
| D4 | `bots schedule preview <id>` is a pure read. `schedule` stays in `CHILD_REFUSED_VERBS` |
| D5 | `fatigueThreshold` defaults to 10. The fatigue question names the most frequent failure reason |
| D6 | The text row prints `what`. The streak is computed from one records read per call |

### Out of Scope
- Any change that lets a bot run start, queue, schedule or answer a run of any bot, which 018's D3 bars
- Rows the other eighteen 018 children own
- A skipped slot is reported as missed and never fired (D2)
- `schedule` stays in `CHILD_REFUSED_VERBS` (D4)

### Files to Change

| File Path | Change Type | Description |
|-----------|-------------|-------------|
| `.skilled/skills/system-skilled-bots/runtime/lib/delivery.ts` | Modify | A failure message goes out only when the failure streak is one (D1) |
| `.skilled/skills/system-skilled-bots/runtime/tests/delivery.vitest.ts` | Modify | The IO-03 failure-notice test (REQ-001) |
| `.skilled/skills/system-skilled-bots/runtime/lib/runner.ts` | Modify | Three failed runs with an `onFailure` target queue exactly one failure entry (REQ-001) |
| `.skilled/skills/system-skilled-bots/runtime/lib/routine-state.ts` | Modify | The state file records the last run id, instant and outcome (D2) |
| `.skilled/skills/system-skilled-bots/runtime/tests/routine-state.vitest.ts` | Modify | The IO-11, IO-21 and IO-24 tests (REQ-002, REQ-007, REQ-008) |
| `.skilled/skills/system-skilled-bots/runtime/lib/routine.ts` | Modify | The start phrase `describeStart` that the routines row reads (D3) |
| `.skilled/skills/system-skilled-bots/runtime/lib/status.ts` | Modify | The next-fire helper `routineNextFire`, built on `nextCalendarFire`, that `routinesVerb` calls (REQ-003) |
| `.skilled/skills/system-skilled-bots/runtime/lib/slot-accounting.ts` | Modify | A skipped slot is reported as missed and never fired (D2) |
| `.skilled/skills/system-skilled-bots/runtime/lib/slot-lister.ts` | Modify | `bots schedule preview <id>` is a pure read (D4) |
| `.skilled/skills/system-skilled-bots/runtime/lib/cron-translator.ts` | Modify | Preview of `0 9 * * 1-5` prints five weekday slots at 09:00 with the zone (REQ-006) |
| `.skilled/skills/system-skilled-bots/runtime/tests/cron-translator.vitest.ts` | Modify | The IO-18 slot test (REQ-006) |
| `.skilled/skills/system-skilled-bots/runtime/lib/repo-config.ts` | Modify | `fatigueThreshold` defaults to 10 (D5) |
| `.skilled/skills/system-skilled-bots/runtime/tests/repo-config.vitest.ts` | Modify | The IO-21 threshold key test (REQ-007) |
| `.skilled/bin/bots.cjs` | Modify | `routinesVerb` adds `nextFireAt`, `lastRun`, `lastFire` and `missed` to each routines row and puts next fire and last run on the routines payload (D3, REQ-003). `schedule` stays in `CHILD_REFUSED_VERBS` (D4) |
| `.skilled/crates/bots-tui/src/model.rs` | Modify | The routines row carries `nextFireAt`, `lastRun`, `lastFire` and `missed` (D3) |
| `.skilled/crates/bots-tui/src/view/panes.rs` | Modify | The Routines tab draws next fire and last run (REQ-004) |
| `.skilled/crates/bots-tui/tests/panes.rs` | Modify | `ct io_11_` prints at least `1` (REQ-004) |
| `.skilled/crates/bots-tui/tests/fixtures/payloads/routines.json` | Modify | The fixture carries the additive fields (D3) |
| `specs/system-skilled-bots/003-openbot-parity-build/003-terminal-screen/002-architecture-and-contracts/design/payloads/routines.json` | Modify | The packet copy matches the crate fixture (D3) |
| `specs/system-skilled-bots/003-openbot-parity-build/contracts/cli-json.md` | Modify | The contract holds the additive routine fields (D3) |
| `specs/system-skilled-bots/003-openbot-parity-build/contracts/records.md` | Modify | Section 6 records the last run id, instant and outcome (D2) |
| `.skilled/skills/system-skilled-bots/ARCHITECTURE.md` and `assets/architecture-map.html` | Modify | Only when Z5 finds a connection this child changed |
| `.skilled/skills/system-skilled-bots/runtime/lib/needs-you.ts` and `runtime/tests/needs-you.vitest.ts` | Modify | `ITEM_KINDS` gains `failure-notice`, which holds no bot (D1, Q047) |
| `.skilled/skills/system-skilled-bots/runtime/lib/answer.ts` and `runtime/tests/answer.vitest.ts` | Modify | A `failure-notice` is answered by `dismiss` and queues no run (D1, Q047) |
| `.skilled/skills/system-skilled-bots/runtime/tests/cli-run.vitest.ts` | Modify | The IO-11, IO-08, IO-18 and IO-21 routines and preview tests and the updated routines row assertions (REQ-003, REQ-005, REQ-006, REQ-007) |
| The Z1 surface: the hub `README.md` and `SKILL.md`, the scheduling, status and execution mode docs and references, `.skilled/commands/README.txt`, the `/bots:schedule` command and assets, the feature catalog, the playbook, `runtime/lib/README.md` and `runtime/tests/README.md` | Modify | Each page that quotes a changed printed line, flag, key or verb (Z1) |
| `.skilled/skills/system-skilled-bots/command-metadata.json` | Modify | The `/bots:schedule` entry mirrors its frontmatter after `preview` joins it (Z1) |
| `.skilled/skills/system-skilled-bots/runtime/tests/status.vitest.ts` | Modify | The IO-11 test of `routineNextFire` (REQ-003) |
| `specs/system-skilled-bots/003-openbot-parity-build/contracts/fixtures/routine-state.json`, `contracts/refusals.md` and `003-terminal-screen/002-architecture-and-contracts/design/contracts.md` section 7 | Modify | The state sample, the `schedule-not-cron` and `fatigueThreshold-invalid` names and the screen contract's routines keys (D2, D3, D4) |
| `.skilled/crates/bots-tui/tests/panes/routines.rs` | Modify | The one state-line assertion the new next fire and last run change (REQ-004) |
| `.skilled/crates/bots-tui/design/mockups.md` and `specs/system-skilled-bots/003-openbot-parity-build/003-terminal-screen/001-ux-and-component-map/design/mockups.md` | Modify | The Routines frames the fixture now draws, the two copies byte for byte (REQ-004) |
<!-- /ANCHOR:scope -->

---

<!-- ANCHOR:requirements -->
## 4. REQUIREMENTS

REQ ids run in one sequence across the P0 and P1 tables. A new requirement takes the highest REQ id plus one. validate.sh does not link ids between files.

### P0 - Blockers (MUST complete)

| ID | Row | Requirement | Acceptance check |
|----|-----|-------------|------------------|
| REQ-001 | IO-03 | Three failed runs with an `onFailure` target queue exactly one failure entry | `vt delivery.vitest.ts IO-03` prints `1` |
| REQ-002 | IO-11 | The state file holds the last run after one fire, and a skipped slot reads as missed without a run | `vt routine-state.vitest.ts IO-11` prints `1` |
| REQ-003 | IO-11 | `bots routines --json` prints a parseable `nextFireAt` later than now and the last run id | `vt cli-run.vitest.ts IO-11` prints `1` |
| REQ-004 | IO-11 | The Routines tab draws next fire and last run | `ct io_11_` prints at least `1` |
| REQ-005 | IO-08 | The text row prints `what` | `vt cli-run.vitest.ts IO-08` prints `1` |
| REQ-006 | IO-18 | Preview of `0 9 * * 1-5` prints five weekday slots at 09:00 with the zone, exits 0 and touches no launchd | `vt cron-translator.vitest.ts IO-18` prints `1` and `vt cli-run.vitest.ts IO-18` prints `1` |
| REQ-007 | IO-21 | A threshold of three fatigues on the third failure, and the question names the dominant reason | `vt routine-state.vitest.ts IO-21` prints `1` and `vt repo-config.vitest.ts IO-21` prints `1` |
| REQ-008 | IO-24 | One call on a twenty-bot repository lists the records folder once | `vt routine-state.vitest.ts IO-24` prints `1` |

### P1 - Required (complete OR user-approved deferral)

None. Every requirement above is P0.

> Acceptance criteria for these requirements live in `acceptance-criteria.md`,
> which is the document that decides whether this packet may close.
<!-- /ANCHOR:requirements -->

---

<!-- ANCHOR:success-criteria -->
## 5. SUCCESS CRITERIA

- **SC-001**: Each of the six rows has a named test and the filtered runtime run passes.
- **SC-002**: The runtime tests and the type check pass.
- **SC-003**: The screen crate's format check, lint and tests pass.
- **SC-004**: Each of the three verbs is refused `child-write-refused` inside a bot run marker.
- **SC-005**: The manual testing playbook validator passes with 58 scenarios and no violation.
- **SC-006**: The phase review records a Fable medium pass and no open failure.
- **SC-007**: Strict validation passes and no acceptance row reads `Unmet`.
<!-- /ANCHOR:success-criteria -->

---

<!-- ANCHOR:risks -->
## 6. RISKS & DEPENDENCIES

| Type | Item | Impact | Mitigation |
|------|------|--------|------------|
| Dependency | `018.017` | The architecture map, which builds first and shows every connection this child adds | It merges first, before every other child |
| Dependency | `018.002` | The additive routine fields and `fatigueThreshold` wait on its config and contract work | It merges first, in file order |
| Dependency | `018.003` | File order only, on the crate's `model.rs`, `view/panes.rs` and `tests/panes.rs`. One owner writes at a time | This child opens before it merges and parks T008 until it has |
| Dependency | `018.006` | File order only, on `routine.ts`, `.skilled/bin/bots.cjs`, `contracts/cli-json.md` and `contracts/records.md`. One owner writes at a time | This child opens before it merges and parks T003, T006, T007 and T009 until it has |
| Risk | The CI design guard diffs the crate fixtures against their packet copies | Med | Change both `routines.json` copies in one commit, because `.github/workflows/bots-runtime.yml:180-189` diffs them |
| Risk | Additive JSON without a contract bump | High | Re-run `rg deny_unknown_fields $CR/src`, which prints nothing today, so 018 D6 holds |
| Risk | A Vibe worker invents a line or flag | High | Z2 and each child's row tests, with briefs that name the exact REQ text |
<!-- /ANCHOR:risks -->

---


## 7. NON-FUNCTIONAL REQUIREMENTS

### Performance
- **NFR-P01**: One call on a twenty-bot repository lists the records folder once, so the streak costs one records read per call (D6, REQ-008).

### Security
- **NFR-S01**: `bots schedule preview <id>` is a pure read and `schedule` stays in `CHILD_REFUSED_VERBS`, so a bot run marker still refuses it (D4).

### Reliability
- **NFR-R01**: A skipped slot is reported as missed and never fired, so a missed slot never replays (D2).

---

## 8. EDGE CASES

- Empty input: A routine that has never fired has no last run, and a skipped slot reads as missed without a run (REQ-002).
- Maximum input: A twenty-bot repository still lists the records folder once per call (REQ-008).
- Failure path: Three failed runs with an `onFailure` target queue exactly one failure entry (REQ-001).

---

## 9. COMPLEXITY ASSESSMENT

| Dimension | Score | Triggers |
|-----------|-------|----------|
| Scope | 24/25 | Files: 17, LOC: ~750, Systems: 4, plus `ARCHITECTURE.md` and `assets/architecture-map.html` when Z5 updates them |
| Risk | 20/25 | Auth: N, API: Y, Breaking: N |
| Research | 4/20 | No task reads outside docs first |
| Multi-Agent | 12/15 | Workstreams: 4 |
| Coordination | 12/15 | Dependencies: 3 |
| **Total** | **72/100** | **Level 3** |

---

## 10. RISK MATRIX

| Risk ID | Description | Impact | Likelihood | Mitigation |
|---------|-------------|--------|------------|------------|
| R-001 | The CI design guard diffs the crate fixtures against their packet copies | M | M | Change both `routines.json` copies in one commit, because `.github/workflows/bots-runtime.yml:180-189` diffs them |
| R-002 | Additive JSON without a contract bump | H | L | Re-run `rg deny_unknown_fields $CR/src`, which prints nothing today, so 018 D6 holds |
| R-003 | A Vibe worker invents a line or flag | H | M | Z2 and each child's row tests, with briefs that name the exact REQ text |

---

## 11. USER STORIES

### US-001: One failure notice per streak (Priority: P0)

**As an** operator, **I want** one failure message on the first failure after a success and quiet until the fatigue stop, **so that** a failing routine fails quietly after the first notice.

**Acceptance criteria:** see `acceptance-criteria.md` (rows referencing this story).

---

### US-002: Show each routine's clock (Priority: P0)

**As an** operator, **I want** each routine to show its next fire, last run and missed slots, **so that** a routine shows when it fires and what happened.

**Acceptance criteria:** see `acceptance-criteria.md` (rows referencing this story).

---

### US-003: Print the routine instruction (Priority: P1)

**As an** operator, **I want** the routine's own instruction in the `bots routines` text row, **so that** the text row shows what the routine does.

**Acceptance criteria:** see `acceptance-criteria.md` (rows referencing this story).

---

### US-004: Preview a schedule before install (Priority: P1)

**As an** operator, **I want** a read-only preview that prints the phrase, the time zone and the next five fire times, **so that** a routine can be previewed before it is live.

**Acceptance criteria:** see `acceptance-criteria.md` (rows referencing this story).

---

### US-005: Fatigue threshold as a setting (Priority: P1)

**As an** operator, **I want** the fatigue threshold to be a repository setting and the question to name the dominant failure, **so that** a failing routine fails quietly after the first notice.

**Acceptance criteria:** see `acceptance-criteria.md` (rows referencing this story).

---

### US-006: Compute the streak once per call (Priority: P1)

**As an** operator, **I want** the routine failure streak computed once per call instead of once per bot, **so that** a routine shows when it fires and what happened without a records read per bot.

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


