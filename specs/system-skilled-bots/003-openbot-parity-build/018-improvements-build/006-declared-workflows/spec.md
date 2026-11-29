---
title: "Feature Specification: Phase 6: declared-workflows"
description: "Declare and check a workflow file, its steps and an event start through the one checker, with no step starting a run."
trigger_phrases:
  - "declared workflows"
  - "phase 6 declared workflows"
  - "workflow file and event start"
importance_tier: "normal"
contextType: "general"
packet_pointer: "system-skilled-bots/003-openbot-parity-build/018-improvements-build/006-declared-workflows"
last_updated_by: "018-plan-writer"
---
<!-- SPECKIT_TEMPLATE_SOURCE: spec-core + level2-verify + level3-arch | v2.4 -->
# Feature Specification: Phase 6: declared-workflows

<!-- SPECKIT_LEVEL: 3 -->


---

## EXECUTIVE SUMMARY

An operator cannot declare a workflow today, because there is no workflow file format, no step that names a bot and its precheck and no event start on a routine, so `bots workflow check` answers `bots: unknown verb: workflow`. This phase adds the workflow file reader, the read-only `bots workflow check` verb through the existing checker, the `event` trigger kind with its ClickUp source, the `workflow.*` invariant family and a `/doctor:bots` workflow section, with no step starting a run. The first goal criterion proves it: every one of the five rows has a named test and the runtime suite passes, so the row scan prints no `no test for` line and the vitest filter prints `1`.

**Key Decisions**: D1 whole workflow shape owned here, D2 one checker and a pure read, D3 no step starts a run, D4 `event` trigger kind fed by the queue, D5 seven hard ids and two advisory, D6 a fixture per hard id.

**Critical Dependencies**: `018.017`, `018.001`, `018.002` and `018.005`.

---
<!-- ANCHOR:metadata -->
## 1. METADATA

| Field | Value |
|-------|-------|
| **Level** | 3 |
| **Priority** | P1 |
| **Status** | Draft |
| **Created** | 2026-11-29 |
| **Branch** | `system-skilled-bots` |
| **Parent Spec** | ../spec.md |
| **Parent Packet** | `system-skilled-bots/003-openbot-parity-build/018-improvements-build` |
| **Phase** | 6 of 19 |
| **Predecessor** | `005-recipe-gallery` |
| **Successor** | `007-channel-health` |
| **Handoff Criteria** | Every acceptance row reads `Met`, or `Waived` against a decision record, `validate.sh --strict` prints `RESULT: PASSED` and this child has merged into `system-skilled-bots`. |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:phase-context -->
## Phase Context

This is **Phase 6** of the 018 improvements build, a phase parent with nineteen themed children.

**Scope Boundary**: Everything that can be declared and checked before any new runtime behaviour: the workflow file, the step with its precheck, the event start, and the `workflow.*` checks. Rows: WF-05, WF-07, WF-03, WF-08, WF-19.

**Dependencies**:
- `018.017`: the architecture map, which builds first and shows every connection this child adds.
- `018.001`: the roster gate and the untrusted-event label, so a `workflow.*` finding names an actor the roster knows.
- `018.002`: the `--json` error object and the named refusals, so a single failed invariant leads the refusal line.
- `018.005`: the recipe gallery and the command, mode and packet folder already named `create`, so `bot-definition.md` is edited at `$SK/bots-create/references/`.

**Deliverables**:
- New `$RT/lib/workflow.ts` and `$RT/tests/workflow.vitest.ts`, the workflow file reader and its tests.
- `$B`, `$RT/lib/definition.ts`, `routine.ts`, `request-record.ts`, `$SK/scripts/bot-check.cjs`, `$SK/scripts/fixtures/workflow-*`, `$RT/tests/bot-check.vitest.ts`, `definition.vitest.ts` and `routine.vitest.ts`, the verb, the event start and the `workflow.*` checks.
- `$SK/assets/bot-template.txt` and `$SK/bots-create/references/bot-definition.md`, the step and its precheck.
- `.skilled/commands/doctor/bots.md` and `assets/doctor-bots-presentation.txt`, the workflow findings block.
- `$P/contracts/records.md`, `cli-json.md` and `refusals.md`, the event start fields, the verb's output and its refusal.
- `$RT/lib/README.md`, the new `workflow.ts`.
<!-- /ANCHOR:phase-context -->

---

<!-- ANCHOR:problem -->
## 2. PROBLEM & PURPOSE

### Problem Statement
An operator cannot declare a workflow today. There is no workflow file format, no step that names a bot and its precheck and no event start on a routine, so `bots workflow check` answers `bots: unknown verb: workflow`. The definition checker has no `workflow.*` family and `/doctor:bots` reports no workflow findings, so a workflow cannot be checked before any new runtime behaviour runs.

### Purpose
Declare and check a workflow file, its steps and an event start through the one checker, with no step starting a run.
<!-- /ANCHOR:problem -->

<!-- ANCHOR:measured-behavior -->
### Measured Behavior

Captured on 2026-11-29 at `d90d0bcfd1f`, from the repository root, with `RT=.skilled/skills/system-skilled-bots/runtime`, `CR=.skilled/crates/bots-tui`, `B=.skilled/bin/bots.cjs` and `P=specs/system-skilled-bots/003-openbot-parity-build`.

```text
$ node $B workflow check 2>&1 | head -1
bots: unknown verb: workflow
$ rg -n "TRIGGER_KINDS" $RT/lib/*.ts | head -3
.skilled/skills/system-skilled-bots/runtime/lib/definition.ts:29:export const TRIGGER_KINDS = ['cron', 'queue', 'git-hook', 'manual'] as const;
.skilled/skills/system-skilled-bots/runtime/lib/definition.ts:32:export type TriggerKind = (typeof TRIGGER_KINDS)[number];
.skilled/skills/system-skilled-bots/runtime/lib/definition.ts:162:  return TRIGGER_KINDS.includes(value as TriggerKind);
```
<!-- /ANCHOR:measured-behavior -->

---

<!-- ANCHOR:scope -->
## 3. SCOPE

### In Scope
- WF-05: A workflow step that names a bot and its precheck, composed from the precheck gate, the skills list and the lease, with every start left to the operator or a schedule
- WF-07: Let a routine declare an event start with a source, a filter of event types and one field path that must equal a value, with ClickUp `taskStatusUpdated` as the first source mapped onto the existing enqueue path
- WF-03: A workflow file format plus a read-only `workflow check` verb that reuses the existing checker
- WF-08: Give the definition checker a `workflow.*` invariant family: workflow shape checks beside the nine routine-shape ids, cross-file checks for workflow steps, chains and event starts, and its first advisory findings
- WF-19: A `/doctor:bots` presentation block that reports workflow findings beside bot findings

### Rows

| Row | Opportunity | Value | Cost | Rank |
|-----|-------------|-------|------|------|
| WF-05 | A workflow step that names a bot and its precheck, composed from the precheck gate, the skills list and the lease, with every start left to the operator or a schedule | High | S | 10 |
| WF-07 | Let a routine declare an event start with a source, a filter of event types and one field path that must equal a value, with ClickUp `taskStatusUpdated` as the first source mapped onto the existing enqueue path | High | M | 14 |
| WF-03 | A workflow file format plus a read-only `workflow check` verb that reuses the existing checker | High | M | 15 |
| WF-08 | Give the definition checker a `workflow.*` invariant family: workflow shape checks beside the nine routine-shape ids, cross-file checks for workflow steps, chains and event starts, and its first advisory findings | High | M | 16 |
| WF-19 | A `/doctor:bots` presentation block that reports workflow findings beside bot findings | Low | S | 49 |

### Decisions

| D | Decision |
|---|---|
| D1 | This child owns the whole workflow file shape, `needs` included. `needs` is parsed and checked here and has no runtime effect until 011 |
| D2 | `bots workflow check` is a pure read through the existing checker. There is no second checker |
| D3 | No step starts a run. A step names a bot and the precheck that bot's `BOT.md` declares |
| D4 | `TRIGGER_KINDS` gains `event`. An event start is the routine's one start, renders no launchd job and is fed by the queue. An unknown source is refused `routine-event-source-unknown` |
| D5 | Hard ids: `workflow.file-invalid`, `workflow.duplicate-id`, `workflow.step-bot-unknown`, `workflow.step-precheck-mismatch`, `workflow.needs-unknown`, `workflow.needs-cycle`, `workflow.event-source-unknown`. Advisory ids: `workflow.quarantined-events`, `workflow.seen-folder-large` |
| D6 | Each hard id has a defect fixture |

### Out of Scope
- Any change that lets a bot run start, queue, schedule or answer a run of any bot, which 018's D3 bars
- Rows the other eighteen 018 children own
- `needs` with a runtime effect, because `needs` is parsed and checked here and has no runtime effect until 011
- A second checker, because `bots workflow check` is a pure read through the existing checker and there is no second checker
- A step that starts a run, because no step starts a run
- A launchd job for an event start, because an event start renders no launchd job

### Files to Change

| File Path | Change Type | Description |
|-----------|-------------|-------------|
| `.skilled/skills/system-skilled-bots/runtime/lib/workflow.ts` | Create | The workflow file reader, D1 owns the whole shape |
| `.skilled/skills/system-skilled-bots/runtime/tests/workflow.vitest.ts` | Create | The WF-03 and WF-05 tests |
| `.skilled/bin/bots.cjs` | Modify | `bots workflow check`, a pure read through the existing checker |
| `.skilled/skills/system-skilled-bots/runtime/lib/definition.ts` | Modify | `TRIGGER_KINDS` gains `event` |
| `.skilled/skills/system-skilled-bots/runtime/lib/routine.ts` | Modify | The event start, fed by the queue |
| `.skilled/skills/system-skilled-bots/runtime/lib/request-record.ts` | Modify | The event start fields |
| `.skilled/skills/system-skilled-bots/scripts/bot-check.cjs` | Modify | The `workflow.*` invariant family |
| `.skilled/skills/system-skilled-bots/scripts/fixtures/workflow-*` | Create | One defect fixture per hard id |
| `.skilled/skills/system-skilled-bots/runtime/tests/bot-check.vitest.ts` | Modify | The WF-08 test |
| `.skilled/skills/system-skilled-bots/runtime/tests/definition.vitest.ts` | Modify | The WF-07 test |
| `.skilled/skills/system-skilled-bots/runtime/tests/routine.vitest.ts` | Modify | The WF-07 test |
| `.skilled/skills/system-skilled-bots/assets/bot-template.txt` | Modify | The step and its precheck |
| `.skilled/skills/system-skilled-bots/bots-create/references/bot-definition.md` | Modify | The step and its precheck |
| `.skilled/commands/doctor/bots.md` | Modify | The workflow findings block |
| `.skilled/commands/doctor/assets/doctor-bots-presentation.txt` | Modify | The workflow section |
| `specs/system-skilled-bots/003-openbot-parity-build/contracts/records.md` | Modify | The event start fields |
| `specs/system-skilled-bots/003-openbot-parity-build/contracts/cli-json.md` | Modify | The `bots workflow check` output |
| `specs/system-skilled-bots/003-openbot-parity-build/contracts/refusals.md` | Modify | `routine-event-source-unknown` |
| `.skilled/skills/system-skilled-bots/runtime/lib/README.md` | Modify | The new `workflow.ts` |
| `.skilled/skills/system-skilled-bots/ARCHITECTURE.md` and `assets/architecture-map.html` | Modify | Only when Z5 finds a connection this child changed |
<!-- /ANCHOR:scope -->

---

<!-- ANCHOR:requirements -->
## 4. REQUIREMENTS

REQ ids run in one sequence across the P0 and P1 tables. A new requirement takes the highest REQ id plus one. validate.sh does not link ids between files.

### P0 - Blockers (MUST complete)

| ID | Row | Requirement | Acceptance check |
|----|-----|-------------|------------------|
| REQ-001 | WF-03 | `bots workflow check` exits 0 on a valid file and 1 on a malformed one | `vt workflow.vitest.ts WF-03` prints `1` |
| REQ-002 | WF-05 | A two-step fixture whose second step names a precheck its bot does not declare exits 1 with `workflow.step-precheck-mismatch`, and exits 0 once declared | `vt workflow.vitest.ts WF-05` prints `1` |
| REQ-003 | WF-05 | Running the second bot with a failing precheck records `precheck-failed` and starts no run | `vt workflow.vitest.ts "WF-05 precheck gate"` prints `1` |
| REQ-004 | WF-07 | A ClickUp `taskStatusUpdated` event start on `history_items.0.after.status` parses, and an unknown source is refused by name | `vt definition.vitest.ts WF-07` prints `1` and `vt routine.vitest.ts WF-07` prints `1` |
| REQ-005 | WF-08 | A step naming a missing bot prints a `FAIL` line with `workflow.step-bot-unknown` and exits 1 | `vt bot-check.vitest.ts WF-08` prints `1` |
| REQ-006 | WF-08 | Seven hard ids each have a fixture | `ls -d $SK/scripts/fixtures/workflow-*/ \| rg -c .` prints at least `7` |
| REQ-007 | WF-19 | The doctor presentation has a workflow section | `rg -c -F 'bots workflow check' .skilled/commands/doctor/assets/doctor-bots-presentation.txt` prints at least `1` |
| REQ-008 | WF-03 | The read verb stays open inside a bot run | `SKILLED_BOT_RUN_ID=x node $B workflow check 2>&1 \| rg -c 'child-write-refused'` prints nothing, and its first line is not `bots: unknown verb: workflow` |

### P1 - Required (complete OR user-approved deferral)

None. Every requirement above is P0.

> Acceptance criteria for these requirements live in `acceptance-criteria.md`,
> which is the document that decides whether this packet may close.
<!-- /ANCHOR:requirements -->

---

<!-- ANCHOR:success-criteria -->
## 5. SUCCESS CRITERIA

- **SC-001**: Every one of the five rows has a named test and the runtime suite passes.
- **SC-002**: The runtime tests and the type check pass.
- **SC-003**: Both write verbs are still refused `child-write-refused` inside a bot run.
- **SC-004**: The manual testing playbook validates with 58 scenarios and no violation.
- **SC-005**: The phase review records a Fable medium pass and no open failure.
- **SC-006**: Strict validation passes and no acceptance row reads `Unmet`.
- **SC-007**: At least seven workflow defect fixtures exist.
<!-- /ANCHOR:success-criteria -->

---

<!-- ANCHOR:risks -->
## 6. RISKS & DEPENDENCIES

| Type | Item | Impact | Mitigation |
|------|------|--------|------------|
| Dependency | `018.017` | This phase cannot start until the architecture map is merged, because it builds first and shows every connection this child adds | The phase waits for 018.017 to merge before its first wave starts |
| Dependency | `018.001` | This phase cannot start until 018.001 merges, which supplies the roster gate and the untrusted-event label, so a `workflow.*` finding names an actor the roster knows | The phase waits for 018.001 to merge before its first wave starts |
| Dependency | `018.002` | This phase cannot start until 018.002 merges, which supplies the `--json` error object and the named refusals, so a single failed invariant leads the refusal line | The phase waits for 018.002 to merge before its first wave starts |
| Dependency | `018.005` | This phase cannot start until 018.005 merges, which supplies the recipe gallery and the command, mode and packet folder already named `create`, so `bot-definition.md` is edited at `$SK/bots-create/references/` | The phase waits for 018.005 to merge before its first wave starts |
| Risk | A Vibe worker invents a line or flag | High | Z2 and each child's row tests. Briefs name the exact REQ text |
| Risk | CLI usage checks run before the child bar | Low | A new write verb checks the bar first. This phase adds a read verb only, so REQ-008 checks it stays open inside a bot run |
<!-- /ANCHOR:risks -->

---


## 7. NON-FUNCTIONAL REQUIREMENTS

### Performance
- **NFR-P01**: N/A: the phase adds a read-only check and no timed path, so the plan holds no latency limit.

### Security
- **NFR-S01**: An unknown event source is refused `routine-event-source-unknown`, so only a listed source is accepted.

### Reliability
- **NFR-R01**: The check is a pure read through the existing checker, so it stays open inside a bot run.

---

## 8. EDGE CASES

- Empty input: A valid workflow file with no defect exits 0 (REQ-001).
- Maximum input: The hard family holds seven ids, each with its own defect fixture (REQ-006).
- Failure path: A step naming a missing bot prints a `FAIL` line with `workflow.step-bot-unknown` and exits 1 (REQ-005).

---

## 9. COMPLEXITY ASSESSMENT

| Dimension | Score | Triggers |
|-----------|-------|----------|
| Scope | 25/25 | Files: 19, LOC: ~1080, Systems: 5 |
| Risk | 18/25 | Auth: N, API: N, Breaking: N, D rows: 6 |
| Research | 4/20 | Reads the existing checker, the routine shape and the doctor presentation first |
| Multi-Agent | 12/15 | Workstreams: 3 |
| Coordination | 12/15 | Dependencies: 3 |
| **Total** | **71/100** | **Level 3** |

---

## 10. RISK MATRIX

| Risk ID | Description | Impact | Likelihood | Mitigation |
|---------|-------------|--------|------------|------------|
| R-001 | A Vibe worker invents a line or flag | H | M | Z2 and each child's row tests. Briefs name the exact REQ text |
| R-002 | CLI usage checks run before the child bar | L | L | A new write verb checks the bar first. This phase adds a read verb only, so REQ-008 checks it stays open inside a bot run |

---

## 11. USER STORIES

### US-001: Step names bot and precheck (Priority: P0)

**As an** operator, **I want** a workflow step that names a bot and its precheck, **so that** the step can be declared and checked before any new runtime behaviour runs.

**Acceptance criteria:** see `acceptance-criteria.md` (rows referencing this story).

---

### US-002: Routine declares an event start (Priority: P0)

**As an** operator, **I want** a routine to declare an event start with a source, a filter of event types and one field path that must equal a value, **so that** the start can be declared and checked before any new runtime behaviour runs.

**Acceptance criteria:** see `acceptance-criteria.md` (rows referencing this story).

---

### US-003: Workflow file and check verb (Priority: P0)

**As an** operator, **I want** a workflow file format and a read-only `workflow check` verb that reuses the existing checker, **so that** a workflow can be checked before any new runtime behaviour runs.

**Acceptance criteria:** see `acceptance-criteria.md` (rows referencing this story).

---

### US-004: Workflow invariant family in checker (Priority: P0)

**As an** operator, **I want** the definition checker to hold a `workflow.*` invariant family with cross-file checks and advisory findings, **so that** workflow findings sit beside bot findings before any new runtime behaviour runs.

**Acceptance criteria:** see `acceptance-criteria.md` (rows referencing this story).

---

### US-005: Doctor reports workflow findings (Priority: P2)

**As an** operator, **I want** a `/doctor:bots` presentation block that reports workflow findings beside bot findings, **so that** workflow findings are declared and checked before any new runtime behaviour runs.

**Acceptance criteria:** see `acceptance-criteria.md` (rows referencing this story).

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


