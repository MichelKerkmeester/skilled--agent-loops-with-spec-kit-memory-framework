---
title: "Implementation Plan: Phase 8: record-provenance"
description: "Built in three build waves and a three-wave tail, with at most four Vibe workers at once on Vibe `deepseek-flash` at max: W1 changes the runtime modules, W2 changes `status.ts` and the CLI, W3 changes the contracts and `lib/README.md`, then W4 to W6 review and close."
trigger_phrases:
  - "record provenance plan"
importance_tier: "normal"
contextType: "general"
packet_pointer: "system-skilled-bots/003-openbot-parity-build/018-improvements-build/008-record-provenance"
last_updated_by: "018-plan-writer"
---
<!-- SPECKIT_TEMPLATE_SOURCE: plan-core | v2.4 -->
# Implementation Plan: Phase 8: record-provenance

<!-- SPECKIT_LEVEL: 3 -->

---

<!-- ANCHOR:summary -->
## 1. SUMMARY

### Technical Context

| Aspect | Value |
|--------|-------|
| **Language/Stack** | TypeScript in `.skilled/skills/system-skilled-bots/runtime/lib` and the Node CLI `.skilled/bin/bots.cjs` |
| **Framework** | vitest for the runtime |
| **Storage** | Files under the bots state root: the run records, the memory entry lines and the request queue |
| **Testing** | vitest in `.skilled/skills/system-skilled-bots/runtime/tests` |

### Overview
Records say where they came from, and the runs and lost events an operator reads by hand today get a verb and a line. A stored answer gains an optional `surface`, a memory entry an optional `runId` sixth field and the run record nullable `workflow` and `request.eventKey`. A status row gains `durationMinutes` and lists quarantined requests by reason. `status --unregister` prints the count it hid, and `bots runs` reads `run-history.ts` newest first.
<!-- /ANCHOR:summary -->

---

<!-- ANCHOR:quality-gates -->
## 2. QUALITY GATES

### Definition of Ready
- [ ] Every unit this child waits for by behaviour has merged into `system-skilled-bots`, and each file-order unit has merged before the task that writes its file
- [ ] The Measured Behavior checks in `spec.md` have been re-run on the merged code and still show the gap
- [ ] `Base: <sha>` is written in `implementation-summary.md`

### Definition of Done
- [ ] Each of the seven rows has a named test and the filtered runtime run passes
- [ ] The runtime tests and the type check pass
- [ ] Both write verbs are still refused `child-write-refused` inside a bot run
- [ ] The playbook validator passes with 58 scenarios and no violation
- [ ] The phase review records a Fable medium pass and no open failure
- [ ] Strict validation passes and no acceptance row reads `Unmet`
- [ ] `runs` is not refused inside a bot run
- [ ] Every acceptance row reads `Met`, or `Waived` against a decision record
<!-- /ANCHOR:quality-gates -->

---

<!-- ANCHOR:architecture -->
## 3. ARCHITECTURE

### Pattern
Layered runtime, additive records

### Key Components
- **`runtime/lib/needs-you.ts`**: Returns the stored answer and its optional `surface` on the item read (D1).
- **`runtime/lib/answer.ts`**: Stores the answer and its optional `surface` (D1).
- **`runtime/lib/channel-telegram.ts`, `channel-slack.ts`, `channel-signal.ts`, `channel-whatsapp.ts` and `channel-terminal.ts`**: Each `answerItem` call passes the surface `channel:<name>` (D1).
- **`runtime/lib/run-record.ts`**: Carries nullable `workflow` and `request.eventKey` on the run record (D6).
- **`runtime/lib/status.ts`**: Prints `durationMinutes` on a status row and lists quarantined requests by reason (D3, D5).
- **`runtime/lib/status-index.ts`**: Counts the rows `status --unregister` hid (D7).
- **`runtime/lib/request-queue.ts`**: Holds the quarantined requests and their reason (D3).
- **`runtime/lib/memory.ts`**: Writes the optional `runId` as a sixth field on a memory entry line (D4).
- **`runtime/lib/runner.ts`**: Passes the run id a confirmed proposal stores (REQ-004).
- **`runtime/lib/run-history.ts`**: New. The pure read `bots runs` prints, newest first (D2).
- **`.skilled/bin/bots.cjs`**: Owns the `runs` verb (REQ-002).
- **`runtime/tests/answer`, `run-record`, `status`, `status-index`, `memory`, `request-queue` and new `run-history.vitest.ts`**: Hold one named test per row, each a top-level `describe('<ROW-ID> ...')`.
- **`contracts/records.md` sections 2, 4 and 7**: Name the new fields on the answer object, the run record additions and the memory entry line (D1, D6, D4).
- **`contracts/cli-json.md`**: Names the `runs` verb and the new fields (D2).
- **`runtime/lib/README.md`**: Quotes the new fields and the verb (D2).

### Data Flow
`answer.ts` stores the optional `surface` on the needs-you item, each transport passes `channel:<name>` as the surface on its `answerItem` call, and `needs-you.ts` returns it on the item read. `run-record.ts` carries nullable `workflow` and `request.eventKey`, which `request-drain.ts` passes on from the queued request, and `memory.ts` carries the optional `runId` sixth field. `runner.ts` passes the run id a confirmed proposal stores. `status.ts` prints `durationMinutes` and lists quarantined requests by reason from `request-queue.ts`, and `status-index.ts` counts the rows `status --unregister` hid. `bots.cjs` serves `bots runs` from `run-history.ts`, which reads the run records newest first.
<!-- /ANCHOR:architecture -->

---

<!-- ANCHOR:affected-surfaces -->
## FIX ADDENDUM: AFFECTED SURFACES

Use this section when `research_intent=fix_bug`, when planning from a deep-review FAIL/CONDITIONAL verdict, or when any finding touches security, path handling, env precedence, schema boundaries, persistence, public responses, or shared policy.

| Surface | Current Role | Action | Verification |
|---------|--------------|--------|--------------|
| `runtime/lib/needs-you.ts` | Producer: returns the stored answer and its `surface` | update | REQ-001 |
| `runtime/lib/answer.ts` | Producer: stores the answer and its `surface` | update | REQ-001 |
| `runtime/lib/channel-telegram.ts`, `channel-slack.ts`, `channel-signal.ts`, `channel-whatsapp.ts` and `channel-terminal.ts` | Producer: each passes the surface `channel:<name>` on its `answerItem` call | update | REQ-001 |
| `runtime/lib/run-record.ts` | Producer: builds the run record | update | REQ-006 |
| `runtime/lib/request-drain.ts` | Producer: passes the request's idempotency key on the queued run request | update | REQ-006 |
| `runtime/lib/status.ts` | Producer: assembles the status row | update | REQ-003 and REQ-005 |
| `runtime/lib/status-index.ts` | Producer: hides the unregistered rows | update | REQ-007 |
| `runtime/lib/request-queue.ts` | Producer: holds the quarantined requests | update | REQ-003 |
| `runtime/lib/memory.ts` | Producer: writes the memory entry line | update | REQ-004 |
| `runtime/lib/runner.ts` | Producer: passes the run id a confirmed proposal stores | update | REQ-004 |
| `runtime/lib/run-history.ts` | Producer: reads the run records newest first | update | REQ-002 |
| `.skilled/bin/bots.cjs` | Producer: owns the `runs` verb | update | REQ-002 and REQ-008 |
| `bots runs` text output | Consumer: prints one line per record, newest first | update | REQ-002 |
| `bots status` text output | Consumer: prints the duration and the quarantined requests | update | REQ-003 and REQ-005 |
| `contracts/records.md` sections 2, 4 and 7 | Consumer: documents the answer object, the run record additions and the memory entry line | update | REQ-001, REQ-006 and REQ-004 |
| `contracts/cli-json.md` | Consumer: documents the `runs` verb and the new fields | update | REQ-002 |
| `runtime/lib/README.md` | Consumer: quotes the new fields and the verb | update | REQ-002 |
| `.skilled/crates/bots-tui` | Consumer: deserialises the run record and the status row | unchanged | REQ-006, because 018 D6 keeps the fields additive and `rg deny_unknown_fields .skilled/crates/bots-tui/src` prints nothing. This is a regression guard that passes today and must still pass. |

Required inventories:
- Same-class producers: `rg -n 'surface|runId|durationMinutes|eventKey|quarantin' .skilled/skills/system-skilled-bots/runtime/lib .skilled/bin/bots.cjs`. Today `rg -c surface` over `runtime/lib/needs-you.ts` exits 1 and `rg -c quarantin` over `runtime/lib/status.ts` exits 1, so the two producers this child changes hold no hit yet.
- Consumers of changed symbols: `rg -n 'surface|runId|durationMinutes|eventKey|workflow' specs/system-skilled-bots/003-openbot-parity-build/contracts .skilled/crates/bots-tui/src --glob '*.md' --glob '*.rs'`.
- Matrix axes: answer surface (`terminal` or `channel:<name>`), memory line field count (five or six), run origin (`enqueue --event-id` or `bots run`), status row measurement (a duration or none), quarantine reason (`paused` or another) and unregister row count (one or two). Required rows: REQ-001 to REQ-007.
- Algorithm invariant: a five-field memory line still reads after the sixth `runId` field is added (D4), and `bots runs` is a pure read that writes nothing (D2). Adversarial cases: a memory line written before the sixth field, which must still read, and `runs` inside a bot run marker, which must not be refused.
<!-- /ANCHOR:affected-surfaces -->


---

<!-- ANCHOR:phases -->
## 4. IMPLEMENTATION PHASES

Follow the ordered tasks in `tasks.md`. It owns the Setup, Implementation and Verification phase checkboxes and task state.

| Wave | Workers | Tasks | Verify |
|---|---|---|---|
| W1 | 4 | T001 `needs-you.ts`, `answer.ts` and the five transports. T002 `run-record.ts`, `status-index.ts`, `runner.ts`, `request-drain.ts`. T003 `memory.ts`. T004 `run-history.ts` and `request-queue.ts` | REQ-001, REQ-004, REQ-006 |
| W2 | 2 | T005 `status.ts`. T006 `bots.cjs`, five briefs | REQ-002, REQ-003, REQ-005, REQ-007, REQ-008 |
| W3 | 2 | T007 contracts and `lib/README.md`. Z1 | `rg -c -F 'channel:<name>' $P/contracts/records.md` prints at least `1` |
| W4 to W6 | 1 | Z5, Z2, Z3, Z4 | Tail verifies |
<!-- /ANCHOR:phases -->

---

<!-- ANCHOR:testing -->
## 5. TESTING STRATEGY

| REQ | Row | Test | Gate |
|-----|-----|------|------|
| REQ-001 | IO-14 | `tests/answer.vitest.ts`, a top-level `describe('IO-14 ...')` | `vt answer.vitest.ts IO-14` |
| REQ-002 | IO-15 | `tests/run-history.vitest.ts`, a top-level `describe('IO-15 ...')` | `vt run-history.vitest.ts IO-15` |
| REQ-003 | WF-11 | `tests/status.vitest.ts`, a top-level `describe('WF-11 ...')` | `vt status.vitest.ts WF-11` |
| REQ-004 | IO-22 | `tests/memory.vitest.ts`, a top-level `describe('IO-22 ...')` | `vt memory.vitest.ts IO-22` |
| REQ-005 | IO-23 | `tests/status.vitest.ts`, a top-level `describe('IO-23 ...')` | `vt status.vitest.ts IO-23` |
| REQ-006 | WF-14 | `tests/run-record.vitest.ts`, a top-level `describe('WF-14 ...')` | `vt run-record.vitest.ts WF-14` |
| REQ-007 | IO-34 | `tests/status-index.vitest.ts`, a top-level `describe('IO-34 ...')` | `vt status-index.vitest.ts IO-34` |
| REQ-008 | IO-15 | No test file. The check runs the CLI inside a bot run marker | V-008 in `acceptance-criteria.md` prints nothing |

Whole-gate checks the goal names:
- The runtime suite and the type check: `cd .skilled/skills/system-skilled-bots/runtime && npm test && npm run typecheck` exits 0.
- The child-write bar: the loop over `"run x"` and `drain` prints `2` lines starting `bots: child-write-refused`.
- The playbook validator: `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-bots` prints `PASS` with `scenarios=58` and `violations=0`.
- The review: `evidence/review.md` holds at least one `fable` `medium` `pass` row and no `fail` row.
- Strict validation: `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $F --strict` prints `RESULT: PASSED` and no acceptance row reads `Unmet`.
- The `runs` bar: `SKILLED_BOT_RUN_ID=x node .skilled/bin/bots.cjs runs 2>&1 | head -1 | rg -c -e 'unknown verb' -e 'child-write-refused'` prints nothing.
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:dependencies -->
## 6. DEPENDENCIES

Each unit merges into `system-skilled-bots` before W25, in file order.

| Dependency | Type | Status | Impact if Blocked |
|------------|------|--------|-------------------|
| 018.017 | Internal | Yellow | The architecture map, which builds first and shows every connection this child adds |
| 018.004 | Internal | Yellow | File order only, on `runner.ts`, `status.ts`, `.skilled/bin/bots.cjs`, `contracts/cli-json.md` and `contracts/records.md`. This child's edits there wait for its merge, which parks the `runner.ts` brief of T002, T005, T006 and T007 |
| 018.007 | Internal | Yellow | File order only, on the four chat transports, `status.ts`, `.skilled/bin/bots.cjs` and `contracts/cli-json.md`. This child's edits there wait for its merge, which parks the four chat transport briefs of T001, T005, T006 and T007 |
| `npm` in `.skilled/skills/system-skilled-bots/runtime` | External | Green | The runtime tests and the type check cannot run |
<!-- /ANCHOR:dependencies -->

---

<!-- ANCHOR:rollback -->
## 7. ROLLBACK PLAN

- **Trigger**: A row test fails after merge, a five-field memory line stops reading or `bots runs` stops printing newest first.
- **Procedure**: Revert this child's commits in reverse order, newest first, so the contracts and `lib/README.md` come back before the runtime modules they describe. The new fields are additive under 018 D6, which keeps `PAYLOAD_CONTRACT` at 1 and `schemaVersion` at `'2'`, so a reader that ignores them loses nothing and a five-field memory line still reads. `bots runs` is a pure read that writes nothing, so no state is left behind.
<!-- /ANCHOR:rollback -->

---


---

<!-- ANCHOR:phase-deps -->
## L2: PHASE DEPENDENCIES

```
018.017 ──┐
018.004 ──┼──► 018.008 ──► 018.009, 018.010, 018.011, 018.012, 018.013 ──► 018.016
018.007 ──┘
```

| Phase | Depends On | Blocks |
|-------|------------|--------|
| 018.004 | 018.017, 018.002, 018.003 and 018.006 | 018.007 and 018.008 |
| 018.007 | 018.017, 018.001, 018.002 and 018.004 | 018.008, 018.009, 018.010, 018.012 and 018.018 |
| 018.008 | 018.017, 018.004 and 018.007 | 018.009, 018.010, 018.011, 018.012 and 018.013 |
<!-- /ANCHOR:phase-deps -->

---


---

<!-- ANCHOR:dependency-graph -->
## L3: DEPENDENCY GRAPH

```
┌────┐   ┌────┐   ┌────────────┐   ┌───────┐   ┌────┐   ┌────┐
│ W1 │──►│ W2 │──►│ W3 with Z1 │──►│ Z5 Z2 │──►│ Z3 │──►│ Z4 │
└────┘   └────┘   └────────────┘   └───────┘   └────┘   └────┘
```

### Dependency Matrix

| Component | Depends On | Produces | Blocks |
|-----------|------------|----------|--------|
| T001 `needs-you.ts`, `answer.ts` and the five transports | 018.017, 018.004 and 018.007 merged | The optional `surface` on a stored answer | T006, T007 and Z5 |
| T002 `run-record.ts`, `status-index.ts` and `runner.ts` | 018.017, 018.004 and 018.007 merged | Nullable `workflow` and `request.eventKey`, the hidden count and the stored run id | T005, T006, T007 and Z5 |
| T003 `memory.ts` | 018.017, 018.004 and 018.007 merged | The optional `runId` sixth field | T007 and Z5 |
| T004 `run-history.ts` and `request-queue.ts` | 018.017, 018.004 and 018.007 merged | The newest-first read and the quarantine reason | T005, T006, T007 and Z5 |
| T005 `status.ts` | T001 to T004 | `durationMinutes` and the quarantined requests by reason | T006, T007 and Z5 |
| T006 `bots.cjs` and five briefs | T001 to T005 | The `runs` verb | T007 and Z5 |
| T007 contracts and `lib/README.md` | T001 to T006 | `records.md` sections 2, 4 and 7, `cli-json.md` and `lib/README.md` | Z5 |
| Z1 surface sync | T006 | Updated catalog, playbook and README pages | Z5 |
| Z5 map kept current | T007 and Z1 | `ARCHITECTURE.md` and `assets/architecture-map.html` with this child's connections moved to built | Z2 |
| Z2 review | Z5 | `evidence/review.md` | Z3 |
| Z3 fixes | Z2 | One commit per finding with its regression test | Z4 |
| Z4 close | Z3 | `implementation-summary.md` and the marked acceptance rows | None |
<!-- /ANCHOR:dependency-graph -->

---

<!-- ANCHOR:critical-path -->
## L3: CRITICAL PATH

1. **W1** - one wave - CRITICAL
2. **W2** - one wave - CRITICAL
3. **W3** - one wave - CRITICAL
4. **Z5 then Z2** - one wave - CRITICAL
5. **Z3** - one wave - CRITICAL
6. **Z4** - one wave - CRITICAL

**Total Critical Path**: 6 waves

**Parallel Opportunities**:
- T001, T002, T003 and T004 share W1
- T005 and T006 share W2
- T007 and Z1 share W3
<!-- /ANCHOR:critical-path -->

---

<!-- ANCHOR:milestones -->
## L3: MILESTONES

| Milestone | Description | Success Criteria | Target |
|-----------|-------------|------------------|--------|
| M1 | Setup done | `Base: <sha>` is written in `implementation-summary.md` | W1 |
| M2 | The last build wave verified | REQ-002, REQ-003, REQ-005, REQ-007 and REQ-008 pass and `rg -c -F 'channel:<name>' $P/contracts/records.md` prints at least `1` | W3 |
| M3 | The tail done | S7: `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $F --strict` prints `RESULT: PASSED` and no acceptance row reads `Unmet` | W6 |
<!-- /ANCHOR:milestones -->

---

## L3: ARCHITECTURE DECISION RECORD

### ADR-001: Optional `surface` on a stored answer

**Status**: Accepted

**Context**: A stored answer does not say whether it came from the terminal or a chat, so a record does not say where it came from.

**Decision**: A stored answer gains optional `surface`: `terminal` or `channel:<name>`. The screen answers through the CLI and reads `terminal`.

**Consequences**:
- A chat answer and a terminal answer store different `surface` values, and the item read returns them
- The field is optional, so a stored answer written before it still reads
- Rules out a required field, and rules out a free-form surface string, because the value is `terminal` or `channel:<name>`

**Alternatives Rejected**:
- None recorded in the 018 plan

---
