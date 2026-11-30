---
title: "Implementation Plan: Phase 6: declared-workflows"
description: "Built in three build waves on Vibe `deepseek-flash`: the workflow reader and the event start, then the checker family and its fixtures, then the verb, the doctor block and the contracts, with the five tail tasks after."
trigger_phrases:
  - "declared workflows plan"
importance_tier: "normal"
contextType: "general"
packet_pointer: "system-skilled-bots/003-openbot-parity-build/018-improvements-build/006-declared-workflows"
last_updated_by: "018-plan-writer"
---
<!-- SPECKIT_TEMPLATE_SOURCE: plan-core | v2.4 -->
# Implementation Plan: Phase 6: declared-workflows

<!-- SPECKIT_LEVEL: 3 -->

---

<!-- ANCHOR:summary -->
## 1. SUMMARY

### Technical Context

| Aspect | Value |
|--------|-------|
| **Language/Stack** | TypeScript runtime under `.skilled/skills/system-skilled-bots/runtime` and the Node CLI `.skilled/bin/bots.cjs` |
| **Framework** | None: plain TypeScript modules and a Node CLI |
| **Storage** | Workflow files at `bots/<workflow-id>.workflow.yaml`, read by the one checker |
| **Testing** | vitest in the runtime, plus `npm run typecheck` |

### Overview
Everything that can be declared and checked before any new runtime behaviour: the workflow file, the step with its precheck, the event start and the `workflow.*` checks. This child owns the whole workflow file shape, `needs` included, and `bots workflow check` is a pure read through the existing checker, so there is no second checker. No step starts a run: a step names a bot and the precheck that bot's `BOT.md` declares, and an event start is the routine's one start, renders no launchd job and is fed by the queue.
<!-- /ANCHOR:summary -->

---

<!-- ANCHOR:quality-gates -->
## 2. QUALITY GATES

### Definition of Ready
- [ ] Every unit this child waits for by behaviour has merged into `system-skilled-bots`, and each file-order unit has merged before the task that writes its file
- [ ] The Measured Behavior checks in `spec.md` have been re-run on the merged code and still show the gap
- [ ] `Base: <sha>` is written in `implementation-summary.md`

### Definition of Done
- [ ] Each of WF-05, WF-07, WF-03 and WF-08 has a named test and the filtered run reports passing tests. WF-19 is checked by REQ-007's text check
- [ ] The runtime test suite and the type check pass
- [ ] Both write verbs are still refused `child-write-refused` inside a bot run marker
- [ ] The manual testing playbook validator passes with 58 scenarios and no violation
- [ ] One Fable medium review records a pass and no open failure
- [ ] Strict validation passes and no acceptance row reads `Unmet`
- [ ] At least seven workflow defect fixtures exist
- [ ] Every acceptance row reads `Met`, or `Waived` against a decision record
<!-- /ANCHOR:quality-gates -->

---

<!-- ANCHOR:architecture -->
## 3. ARCHITECTURE

### Pattern
One checker over declared files

### Key Components
- **`.skilled/skills/system-skilled-bots/runtime/lib/workflow.ts`**: the workflow file reader. It owns the whole shape, `needs` included, so `needs` is parsed and checked here and has no runtime effect until 011 (D1).
- **`.skilled/bin/bots.cjs`**: the CLI entry point. `bots workflow check` is a pure read through the existing checker, so there is no second checker (D2).
- **`.skilled/skills/system-skilled-bots/runtime/lib/definition.ts`**: `TRIGGER_KINDS` gains `event`, so an event start is a declared trigger kind (D4).
- **`.skilled/skills/system-skilled-bots/runtime/lib/routine.ts`**: the event start. It is the routine's one start, renders no launchd job and is fed by the queue (D4).
- **`.skilled/skills/system-skilled-bots/runtime/lib/request-record.ts`**: the event start fields on the request record (D4).
- **`.skilled/skills/system-skilled-bots/scripts/bot-check.cjs`**: the `workflow.*` invariant family, seven hard ids and two advisory ids, beside the nine routine-shape ids (D5).
- **`.skilled/skills/system-skilled-bots/scripts/fixtures/workflow-*`**: one defect fixture per hard id (D6).
- **The runtime tests `workflow`, `bot-check`, `definition` and `routine`**: one named test per row, so each of REQ-001 to REQ-005 has a test whose top-level describe starts with its row id.
- **`.skilled/skills/system-skilled-bots/assets/bot-template.txt` and `.skilled/skills/system-skilled-bots/skilled-bot-creation/references/bot-definition.md`**: the step and its precheck, so a step names a bot and the precheck that bot's `BOT.md` declares (D3).
- **`.skilled/commands/doctor/bots.md` and `.skilled/commands/doctor/assets/doctor-bots-presentation.txt`**: the workflow findings block, printed beside the bot findings (REQ-007).
- **`specs/system-skilled-bots/003-openbot-parity-build/contracts/records.md`, `cli-json.md` and `refusals.md`**: the event start fields, the `bots workflow check` output and `routine-event-source-unknown` (D4, D5).
- **`.skilled/skills/system-skilled-bots/runtime/lib/README.md`**: the new `workflow.ts`.

### Data Flow
`workflow.ts` reads `bots/<workflow-id>.workflow.yaml` and owns the whole shape, `needs` included, so a step names a bot and the precheck that bot's `BOT.md` declares. `bots workflow check` passes that file to the existing checker in `bot-check.cjs`, which holds the seven hard `workflow.*` ids and the two advisory ids, and each hard id has a defect fixture under `.skilled/skills/system-skilled-bots/scripts/fixtures/workflow-*`. `definition.ts` gains `event` in `TRIGGER_KINDS`, `routine.ts` and `request-record.ts` carry the event start fields, and an unknown source is refused `routine-event-source-unknown`. The doctor presentation reads the same findings and prints them beside the bot findings.
<!-- /ANCHOR:architecture -->

---

<!-- ANCHOR:affected-surfaces -->
## FIX ADDENDUM: AFFECTED SURFACES

Use this section when `research_intent=fix_bug`, when planning from a deep-review FAIL/CONDITIONAL verdict, or when any finding touches security, path handling, env precedence, schema boundaries, persistence, public responses, or shared policy.

| Surface | Current Role | Action | Verification |
|---------|--------------|--------|--------------|
| `.skilled/skills/system-skilled-bots/runtime/lib/workflow.ts` | Owns the whole workflow file shape, `needs` included | update | REQ-001 and REQ-002: `vt workflow.vitest.ts WF-03` and `vt workflow.vitest.ts WF-05` each print `1` |
| `.skilled/skills/system-skilled-bots/runtime/lib/definition.ts` | Owns `TRIGGER_KINDS`, which gains `event` | update | REQ-004: `vt definition.vitest.ts WF-07` prints `1` |
| `.skilled/skills/system-skilled-bots/runtime/lib/routine.ts` and `request-record.ts` | Own the event start and its fields, fed by the queue | update | REQ-004: `vt routine.vitest.ts WF-07` prints `1` |
| `.skilled/skills/system-skilled-bots/scripts/bot-check.cjs` | Owns the `workflow.*` invariant family, seven hard ids and two advisory ids | update | REQ-005: `vt bot-check.vitest.ts WF-08` prints `1` |
| `.skilled/skills/system-skilled-bots/scripts/fixtures/workflow-*` | Own one defect fixture per hard id | update | REQ-006: V-006 in `acceptance-criteria.md` prints at least `7` |
| `.skilled/bin/bots.cjs` | Reads the checker through `bots workflow check`, a pure read | update | REQ-001 and REQ-008: the verb exits 0 on a valid file and stays open inside a bot run |
| `.skilled/commands/doctor/assets/doctor-bots-presentation.txt` | Reads the findings and prints them beside the bot findings | update | REQ-007: `rg -c -F 'bots workflow check' .skilled/commands/doctor/assets/doctor-bots-presentation.txt` prints at least `1` |
| `specs/system-skilled-bots/003-openbot-parity-build/contracts/records.md` | Reads the event start fields | update | REQ-004 |
| `specs/system-skilled-bots/003-openbot-parity-build/contracts/cli-json.md` | Reads the `bots workflow check` output | update | REQ-001 |
| `specs/system-skilled-bots/003-openbot-parity-build/contracts/refusals.md` | Reads `routine-event-source-unknown` | update | REQ-004 |
| The Rust crate `.skilled/crates/bots-tui` | Does not read the workflow file or the check output | unchanged | No crate file is in this child's Files list |

Required inventories:
- Same-class producers: `rg -n 'workflow\.file-invalid|workflow\.duplicate-id|workflow\.step-bot-unknown|workflow\.step-precheck-mismatch|workflow\.needs-unknown|workflow\.needs-cycle|workflow\.event-source-unknown' .skilled/skills/system-skilled-bots/scripts/bot-check.cjs .skilled/skills/system-skilled-bots/runtime/lib/workflow.ts`.
- Consumers of changed symbols: `rg -n 'TRIGGER_KINDS|routine-event-source-unknown|workflow check' .skilled/skills/system-skilled-bots/runtime .skilled/bin/bots.cjs .skilled/commands/doctor specs/system-skilled-bots/003-openbot-parity-build/contracts --glob '*.ts' --glob '*.js' --glob '*.md' --glob '*.txt'`.
- Matrix axes: the workflow file (a valid file, a malformed file, a duplicate id), the step (a known bot, an unknown bot, a precheck the bot does not declare), `needs` (an unknown id, a cycle) and the event start (a listed source, an unknown source). The required rows are REQ-001 to REQ-008.
- Algorithm invariant: `bots workflow check` is a pure read through the existing checker and no step starts a run. The adversarial cases are a step naming a missing bot, a precheck the bot does not declare, a `needs` cycle, an unknown event source and a malformed file.
<!-- /ANCHOR:affected-surfaces -->

---

<!-- ANCHOR:phases -->
## 4. IMPLEMENTATION PHASES

Follow the ordered tasks in `tasks.md`. It owns the Setup, Implementation and Verification phase checkboxes and task state.

| Wave | Workers | Tasks | Verify |
|---|---|---|---|
| W1 | 3 | T001 `workflow.ts` reader and tests. T002 `definition.ts`, `routine.ts`, `request-record.ts` event start and tests. T003 `bot-template.txt` and `bot-definition.md` | REQ-004 |
| W2 | 2 | T004 `bot-check.cjs`, three briefs: workflow scan, step and needs checks, event checks. T005 fixtures and `bot-check` tests | REQ-005, REQ-006 |
| W3 | 3 | T006 `bots.cjs` verb. T007 doctor presentation and router line. T008 contracts and `lib/README.md` | REQ-001 to REQ-003, REQ-007, REQ-008 |
| W4 to W7 | 1 | Z1, Z5, Z2, Z3, Z4 | Tail verifies |
<!-- /ANCHOR:phases -->

---

<!-- ANCHOR:testing -->
## 5. TESTING STRATEGY

| REQ | Test file | Test name | Proves |
|-----|-----------|-----------|--------|
| REQ-001 | `.skilled/skills/system-skilled-bots/runtime/tests/workflow.vitest.ts` | `describe('WF-03 ...')` | `bots workflow check` exits 0 on a valid file and 1 on a malformed one |
| REQ-002 | `.skilled/skills/system-skilled-bots/runtime/tests/workflow.vitest.ts` | `describe('WF-05 ...')` | A step naming a precheck its bot does not declare exits 1 with `workflow.step-precheck-mismatch`, and exits 0 once declared |
| REQ-003 | `.skilled/skills/system-skilled-bots/runtime/tests/workflow.vitest.ts` | `describe('WF-05 precheck gate ...')` | Running the second bot with a failing precheck records `precheck-failed` and starts no run |
| REQ-004 | `.skilled/skills/system-skilled-bots/runtime/tests/definition.vitest.ts` and `.skilled/skills/system-skilled-bots/runtime/tests/routine.vitest.ts` | `describe('WF-07 ...')` in both | A ClickUp `taskStatusUpdated` event start on `history_items.0.after.status` parses, and an unknown source is refused by name |
| REQ-005 | `.skilled/skills/system-skilled-bots/runtime/tests/bot-check.vitest.ts` | `describe('WF-08 ...')` | A step naming a missing bot prints a `FAIL` line with `workflow.step-bot-unknown` and exits 1 |
| REQ-006 | `.skilled/skills/system-skilled-bots/scripts/fixtures/workflow-*` | No test: V-006 in `acceptance-criteria.md` prints at least `7` | Seven hard ids each have a fixture |
| REQ-007 | `.skilled/commands/doctor/assets/doctor-bots-presentation.txt` | No test: `rg -c -F 'bots workflow check' .skilled/commands/doctor/assets/doctor-bots-presentation.txt` prints at least `1` | The doctor presentation has a workflow section |
| REQ-008 | `.skilled/bin/bots.cjs` | No test: V-008 in `acceptance-criteria.md` prints nothing | The read verb stays open inside a bot run |

Whole-gate checks the goal names:

- `cd .skilled/skills/system-skilled-bots/runtime && npm test && npm run typecheck` exits 0.
- `bash -c 'for v in "run x" drain; do SKILLED_BOT_RUN_ID=x node .skilled/bin/bots.cjs $v 2>&1 | head -1; done' | rg -c '^bots: child-write-refused'` prints `2`.
- `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-bots` prints `PASS` with `scenarios=58` and `violations=0`.
- `rg -c '\| fable \| medium \| pass \|$' specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/006-declared-workflows/evidence/review.md` prints at least `1`, and `rg -c '\| fail \|$' specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/006-declared-workflows/evidence/review.md` prints nothing.
- `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/006-declared-workflows --strict` prints `RESULT: PASSED`, and `rg -c '\| Unmet \|' specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/006-declared-workflows/acceptance-criteria.md` prints nothing.
- `ls -d .skilled/skills/system-skilled-bots/scripts/fixtures/workflow-*/ | rg -c .` prints at least `7`.
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:dependencies -->
## 6. DEPENDENCIES

| Dependency | Type | Status | Impact if Blocked |
|------------|------|--------|-------------------|
| 018.017 | Internal | Yellow | This child cannot start, because 018.017 is the architecture map, which builds first and shows every connection this child adds |
| 018.001 | Internal | Yellow | This child cannot start, because 018.001 supplies the roster gate and the untrusted-event label, so a `workflow.*` finding names an actor the roster knows. W22 starts only after it has merged |
| 018.002 | Internal | Yellow | This child cannot start, because 018.002 supplies the `--json` error object and the named refusals, so a single failed invariant leads the refusal line. W22 starts only after it has merged |
| 018.005 | Internal | Yellow | File order only, on `skilled-bot-creation/references/bot-definition.md`. This child's edits there wait for its merge, which parks the brief of T003 that writes it |
| `npm` in `.skilled/skills/system-skilled-bots/runtime` | Internal | Green | The runtime tests and the type check cannot run |
| `node` for `.skilled/bin/bots.cjs` | Internal | Green | The CLI checks cannot run |

`cargo` is not needed: no crate file is in this child's Files list.
<!-- /ANCHOR:dependencies -->

---

<!-- ANCHOR:rollback -->
## 7. ROLLBACK PLAN

- **Trigger**: A REQ check that fails after merge, or a workflow file the checker refuses after the change.
- **Procedure**: Revert this child's commits in reverse order. The revert is safe because `bots workflow check` is a pure read through the existing checker and writes nothing (D2), no step starts a run (D3) and `needs` is parsed and checked with no runtime effect until 011 (D1). An event start renders no launchd job (D4). The fixtures are new files, so reverting them removes nothing else.
<!-- /ANCHOR:rollback -->

---

<!-- ANCHOR:phase-deps -->
## L2: PHASE DEPENDENCIES

```
018.017, 018.001, 018.002, 018.005 ──► 018.006 ──► 018.004, 018.010, 018.011, 018.016
```

| Phase | Depends On | Blocks |
|-------|------------|--------|
| 018.017 | 017 merged, and 016.004 merged with its `design/interaction-spec.md` and `design/key-map.md` | Every other 018 child |
| 018.001 | 018.017, 017 merged and 016.004 approved | 018.003, 018.006, 018.007, 018.010, 018.013 and 018.018 |
| 018.002 | 018.017 and 017 merged | 018.004, 018.006, 018.007, 018.018 and 018.019 |
| 018.005 | 018.017, 017 merged and 018.015 | 018.006 and 018.019 |
| 018.006 (this child) | 018.017, 018.001, 018.002 and 018.005 | 018.004, 018.010, 018.011 and 018.019 |
<!-- /ANCHOR:phase-deps -->

---

<!-- ANCHOR:dependency-graph -->
## L3: DEPENDENCY GRAPH

```
W1 workflow.ts, the event start and the template
  │
  ▼
W2 bot-check.cjs and the fixtures
  │
  ▼
W3 bots.cjs, the doctor block and the contracts
  │
  ▼
Z1 surface sync
  │
  ▼
Z5 the map kept current, then Z2 review
  │
  ▼
Z3 fix commits
  │
  ▼
Z4 gates
```

### Dependency Matrix

| Component | Depends On | Produces | Blocks |
|-----------|------------|----------|--------|
| Wave 1: `workflow.ts`, the event start and the template | 018.017, 018.001, 018.002 and 018.005 merged | The workflow file reader, `event` in `TRIGGER_KINDS`, the event start fields and the step in the template and the reference page | Wave 2 |
| Wave 2: `bot-check.cjs` and the fixtures | Wave 1 | The `workflow.*` invariant family, seven hard ids with a fixture each and two advisory ids | Wave 3 |
| Wave 3: `bots.cjs`, the doctor block and the contracts | Wave 2 | `bots workflow check`, the doctor workflow section and the three contract pages | Z1 |
| Z1: the surface sync | Wave 3 | Every page that quotes a changed line, flag or key | Z5 |
| Z5: the map kept current | Z1 | `ARCHITECTURE.md` and `assets/architecture-map.html` with this child's connections moved to built | Z2 |
| Z2: the Fable review | Z5 | `evidence/review.md` | Z3 |
| Z3: the fix commits | Z2 | One commit per finding, each with a test that fails when the fix is reverted | Z4 |
| Z4: the gates | Z3 | The acceptance rows, `implementation-summary.md` and the 018 map status | None |
<!-- /ANCHOR:dependency-graph -->

---

<!-- ANCHOR:critical-path -->
## L3: CRITICAL PATH

1. **W1: `workflow.ts`, the event start and the template** - one wave - CRITICAL
2. **W2: `bot-check.cjs` and the fixtures** - one wave - CRITICAL
3. **W3: `bots.cjs`, the doctor block and the contracts** - one wave - CRITICAL
4. **W4: Z1, the surface sync** - one wave - CRITICAL
5. **W5: Z5 then Z2, the map kept current and the Fable review** - one wave - CRITICAL
6. **W6: Z3, the fix commits** - one wave - CRITICAL
7. **W7: Z4, the gates** - one wave - CRITICAL

**Total Critical Path**: 7 waves

**Parallel Opportunities**:
- T001, T002 and T003 share W1
- T004 and T005 share W2
- T006, T007 and T008 share W3
<!-- /ANCHOR:critical-path -->

---

<!-- ANCHOR:milestones -->
## L3: MILESTONES

| Milestone | Description | Success Criteria | Target |
|-----------|-------------|------------------|--------|
| M1 | Setup done | `Base: <sha>` is written in `implementation-summary.md` | W1 |
| M2 | The last build wave verified | REQ-001 to REQ-003, REQ-007 and REQ-008: `vt workflow.vitest.ts WF-03`, `vt workflow.vitest.ts WF-05` and `vt workflow.vitest.ts "WF-05 precheck gate"` each print `1`, `rg -c -F 'bots workflow check' .skilled/commands/doctor/assets/doctor-bots-presentation.txt` prints at least `1` and V-008 in `acceptance-criteria.md` prints nothing | W3 |
| M3 | The tail done | S7: `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/006-declared-workflows --strict` prints `RESULT: PASSED` and no acceptance row reads `Unmet` | W7 |
<!-- /ANCHOR:milestones -->

---

## L3: ARCHITECTURE DECISION RECORD

### ADR-001: This child owns the whole workflow file shape

**Status**: Accepted

**Context**: There is no workflow file format today, so nothing about a workflow can be declared or checked before any new runtime behaviour runs. The theme is everything that can be declared and checked first: the workflow file, the step with its precheck, the event start and the `workflow.*` checks. `needs` is part of the file, so the shape is read in one place.

**Decision**: This child owns the whole workflow file shape, `needs` included. `needs` is parsed and checked here and has no runtime effect until 011.

**Consequences**:
- The whole shape, `needs` included, is parsed and checked here, so 011 adds the runtime effect and not the shape.
- `needs` has no runtime effect until 011, so a `needs` cycle is refused by the checker and nothing else acts on it.
- No other child owns a part of the workflow file shape.

**Alternatives Considered**:
- None recorded in the 018 plan.

---
