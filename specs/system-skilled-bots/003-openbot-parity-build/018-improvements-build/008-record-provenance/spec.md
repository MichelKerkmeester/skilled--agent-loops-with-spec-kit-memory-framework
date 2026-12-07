---
title: "Feature Specification: Phase 8: record-provenance"
description: "Records name the surface, run, event and workflow they came from, and runs and lost events are listed by a verb."
trigger_phrases:
  - "record provenance"
  - "phase 8 record provenance"
  - "record provenance and run history"
importance_tier: "normal"
contextType: "general"
packet_pointer: "system-skilled-bots/003-openbot-parity-build/018-improvements-build/008-record-provenance"
last_updated_by: "018-plan-writer"
---
<!-- SPECKIT_TEMPLATE_SOURCE: spec-core + level2-verify + level3-arch | v2.4 -->
# Feature Specification: Phase 8: record-provenance

<!-- SPECKIT_LEVEL: 3 -->


---

## EXECUTIVE SUMMARY

A stored answer does not say whether it came from the terminal or a chat, a memory entry does not name the run that wrote it, and no verb lists the run records or the lost events an operator reads by hand today. This child adds an optional `surface` to a stored answer, an optional `runId` to a memory entry, nullable `workflow` and `request.eventKey` to the run record, `durationMinutes` and quarantined requests by reason to a status row, the count `status --unregister` hid, and a `runs` verb that reads `run-history.ts` newest first. The proof is the first goal criterion: every one of the seven rows has a named test and every one passes.

**Key Decisions**:
- D1: Optional `surface` on a stored answer
- D2: `bots runs` reads run history
- D3: Quarantined requests listed by reason
- D4: Optional `runId` sixth memory field
- D5: `durationMinutes` on a status row
- D6: Nullable `workflow` and event key
- D7: Unregister prints the hidden count

**Critical Dependencies**: 018.017, which has merged. 018.004 and 018.007 are file order only. They gate `runner.ts`, `status.ts`, the chat transports and `bots.cjs`, and not this child's start.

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
| **Parent Spec** | ../spec.md |
| **Parent Packet** | `system-skilled-bots/003-openbot-parity-build/018-improvements-build` |
| **Phase** | 8 of 19 |
| **Predecessor** | `007-channel-health` |
| **Successor** | `009-screen-commands` |
| **Handoff Criteria** | Every acceptance row reads `Met`, or `Waived` against a decision record, `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $F --strict` prints `RESULT: PASSED` and this child has merged into `system-skilled-bots`. |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:phase-context -->
## Phase Context

This is **Phase 8** of the 018 improvements build, a phase parent with nineteen themed children.

**Scope Boundary**: Records say where they came from, and the runs and lost events an operator reads by hand today get a verb and a line. The rows are IO-14, IO-15, WF-11, IO-22, IO-23, WF-14 and IO-34.

**Dependencies**:
- 018.017, which merges in wave W19, ahead of this child's wave W25.
- 018.004: file order only, on `runner.ts`, `status.ts`, `.skilled/bin/bots.cjs`, `contracts/cli-json.md` and `contracts/records.md`. This child's edits there wait for its merge, which parks the `runner.ts` brief of T002, T005, T006 and T007. Nothing else waits.
- 018.007: file order only, on the four chat transports, `status.ts`, `.skilled/bin/bots.cjs` and `contracts/cli-json.md`. This child's edits there wait for its merge, which parks the four chat transport briefs of T001, T005, T006 and T007. Nothing else waits.

**Deliverables**:
- `$RT/lib/needs-you.ts`, `answer.ts`, `channel-telegram.ts`, `channel-slack.ts`, `channel-signal.ts`, `channel-whatsapp.ts`, `channel-terminal.ts`, `run-record.ts`, `request-drain.ts`, `status.ts`, `status-index.ts`, `request-queue.ts`, `memory.ts`, `runner.ts` and new `run-history.ts`, the fifteen runtime files the new fields and the `runs` read land in.
- The seven runtime tests `answer`, `run-record`, `status`, `status-index`, `memory`, `request-queue` and new `run-history.vitest.ts`, one named test per row.
- `$B`, which gains the `runs` verb.
- `$P/contracts/records.md` sections 2, 4 and 7, and `cli-json.md`, which name the new fields.
- `$RT/lib/README.md`, which quotes the new fields and the verb.
<!-- /ANCHOR:phase-context -->

---

<!-- ANCHOR:problem -->
## 2. PROBLEM & PURPOSE

### Problem Statement
A stored answer does not say whether it came from the terminal or a chat, and a memory entry does not name the run that wrote it. No verb lists the run records, so an operator reads them by hand, and a status row prints no duration. Quarantined requests are not listed by reason, and `status --unregister` does not say how many rows it hid.

### Purpose
Records name the surface, run, event and workflow they came from, and runs and lost events are listed by a verb.
<!-- /ANCHOR:problem -->

<!-- ANCHOR:measured-behavior -->
### Measured Behavior

Captured on 2026-11-29 at `d90d0bcfd1f`, from the repository root, with `RT=.skilled/skills/system-skilled-bots/runtime`, `CR=.skilled/crates/bots-tui`, `B=.skilled/bin/bots.cjs` and `P=specs/system-skilled-bots/003-openbot-parity-build`.

```text
$ rg -c quarantin $RT/lib/status.ts
exit=1
$ rg -c surface $RT/lib/needs-you.ts
exit=1
```
<!-- /ANCHOR:measured-behavior -->

---

<!-- ANCHOR:scope -->
## 3. SCOPE

### In Scope
- IO-14: Record the surface an answer came from on the needs-you item and the run record, so a chat answer and a terminal answer differ
- IO-15: Add a verb that lists run records newest first, with bot, exit, duration and cost
- WF-11: Show lost events: list quarantined requests by reason in status, and have the intake answer 2xx for a paused or disabled bot
- IO-22: Record the run that wrote each memory entry, so a stored fact traces back to its run
- IO-23: Print a duration on the status row, from the dispatch instant and the measured elapsed minutes
- WF-14: A `workflow` field group on the run record, so a run names the workflow and step that produced it, with the event key of the request that started it
- IO-34: Print how many rows `status --unregister` hid

### Rows

| Row | Opportunity | Value | Cost | Rank |
|-----|-------------|-------|------|------|
| IO-14 | Record the surface an answer came from on the needs-you item and the run record, so a chat answer and a terminal answer differ | High | M | 12 |
| IO-15 | Add a verb that lists run records newest first, with bot, exit, duration and cost | High | M | 17 |
| WF-11 | Show lost events: list quarantined requests by reason in status, and have the intake answer 2xx for a paused or disabled bot | Medium | S | 22 |
| IO-22 | Record the run that wrote each memory entry, so a stored fact traces back to its run | Medium | S | 32 |
| IO-23 | Print a duration on the status row, from the dispatch instant and the measured elapsed minutes | Medium | S | 34 |
| WF-14 | A `workflow` field group on the run record, so a run names the workflow and step that produced it, with the event key of the request that started it | Medium | S | 35 |
| IO-34 | Print how many rows `status --unregister` hid | Low | S | 51 |

### Decisions

| D | Decision |
|---|---|
| D1 | A stored answer gains optional `surface`: `terminal` or `channel:<name>`. The screen answers through the CLI and reads `terminal` |
| D2 | `bots runs` is a pure read over `run-history.ts`, newest first |
| D3 | `status` lists quarantined requests by reason. The intake's 2xx half is 010's |
| D4 | A memory entry gains optional `runId` as a sixth field. A five-field line still reads |
| D5 | A status row gains `durationMinutes`, null when none was measured |
| D6 | The run record gains nullable `workflow` and `request.eventKey`. `workflow` stays null until 011 sets it |
| D7 | `status --unregister` prints the count of rows it hid |

### Out of Scope
- Any change that lets a bot run start, queue, schedule or answer a run of any bot, which 018's D3 bars
- Rows the other eighteen 018 children own
- The intake's 2xx half, which is 010's
- Setting `workflow` on the run record, because `workflow` stays null until 011 sets it

### Files to Change

| File Path | Change Type | Description |
|-----------|-------------|-------------|
| `.skilled/skills/system-skilled-bots/runtime/lib/needs-you.ts` | Modify | The optional `surface` on a stored answer (D1) |
| `.skilled/skills/system-skilled-bots/runtime/lib/answer.ts` | Modify | The optional `surface` on a stored answer (D1) |
| `.skilled/skills/system-skilled-bots/runtime/lib/channel-telegram.ts`, `channel-slack.ts`, `channel-signal.ts`, `channel-whatsapp.ts` and `channel-terminal.ts` | Modify | Each `answerItem` call passes the surface `channel:<name>` (D1) |
| `.skilled/skills/system-skilled-bots/runtime/lib/run-record.ts` | Modify | Nullable `workflow` and `request.eventKey` (D6) |
| `.skilled/skills/system-skilled-bots/runtime/lib/request-drain.ts` | Modify | Passes the request's idempotency key on the queued run request, so the runner can record it (D6) |
| `.skilled/skills/system-skilled-bots/runtime/lib/status.ts` | Modify | Quarantined requests by reason and `durationMinutes` (D3, D5) |
| `.skilled/skills/system-skilled-bots/runtime/lib/status-index.ts` | Modify | The count `status --unregister` hid (D7) |
| `.skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts` | Modify | Quarantined requests by reason (D3) |
| `.skilled/skills/system-skilled-bots/runtime/lib/memory.ts` | Modify | The optional `runId` sixth field (D4) |
| `.skilled/skills/system-skilled-bots/runtime/lib/runner.ts` | Modify | The run id a confirmed proposal stores (REQ-004) |
| `.skilled/skills/system-skilled-bots/runtime/lib/run-history.ts` | Create | The pure read `bots runs` prints (D2) |
| `.skilled/bin/bots.cjs` | Modify | The `runs` verb (REQ-002) |
| `.skilled/skills/system-skilled-bots/runtime/tests/answer.vitest.ts` | Modify | The IO-14 surface test |
| `.skilled/skills/system-skilled-bots/runtime/tests/run-record.vitest.ts` | Modify | The WF-14 event key test |
| `.skilled/skills/system-skilled-bots/runtime/tests/status.vitest.ts` | Modify | The WF-11 and IO-23 tests |
| `.skilled/skills/system-skilled-bots/runtime/tests/status-index.vitest.ts` | Modify | The IO-34 count test |
| `.skilled/skills/system-skilled-bots/runtime/tests/memory.vitest.ts` | Modify | The IO-22 run id test |
| `.skilled/skills/system-skilled-bots/runtime/tests/request-queue.vitest.ts` | Modify | The D3 quarantine reason test |
| `.skilled/skills/system-skilled-bots/runtime/tests/run-history.vitest.ts` | Create | The IO-15 newest-first test |
| `specs/system-skilled-bots/003-openbot-parity-build/contracts/records.md` | Modify | Sections 2, 4 and 7 name the new fields |
| `specs/system-skilled-bots/003-openbot-parity-build/contracts/cli-json.md` | Modify | The `runs` verb and the new fields |
| `.skilled/skills/system-skilled-bots/runtime/lib/README.md` | Modify | Quotes the new fields and the verb |
| `.skilled/skills/system-skilled-bots/ARCHITECTURE.md` and `assets/architecture-map.html` | Modify | Only when Z5 finds a connection this child changed |
<!-- /ANCHOR:scope -->

---

<!-- ANCHOR:requirements -->
## 4. REQUIREMENTS

REQ ids run in one sequence across the P0 and P1 tables. A new requirement takes the highest REQ id plus one. validate.sh does not link ids between files.

### P0 - Blockers (MUST complete)

| ID | Row | Requirement | Acceptance check |
|----|-----|-------------|------------------|
| REQ-001 | IO-14 | A chat answer and a terminal answer store different `surface` values, and the item read returns them | `vt answer.vitest.ts IO-14` prints `1` |
| REQ-002 | IO-15 | `bots runs` prints one line per record, newest first | `vt run-history.vitest.ts IO-15` prints `1` |
| REQ-003 | WF-11 | After an enqueue for a paused bot is drained, `bots status` prints one quarantined request with reason `paused` | `vt status.vitest.ts WF-11` prints `1` |
| REQ-004 | IO-22 | A confirmed proposal raised by run R stores R | `vt memory.vitest.ts IO-22` prints `1` |
| REQ-005 | IO-23 | A finished run row prints its duration | `vt status.vitest.ts IO-23` prints `1` |
| REQ-006 | WF-14 | A run drained from `enqueue --event-id` shows the event key. A `bots run` run shows null for both | `vt run-record.vitest.ts WF-14` prints `1` |
| REQ-007 | IO-34 | Unregistering an identity with two rows prints two | `vt status-index.vitest.ts IO-34` prints `1` |
| REQ-008 | IO-15 | `runs` is not refused inside a bot run | V-008 in `acceptance-criteria.md` prints nothing |

### P1 - Required (complete OR user-approved deferral)

None. Every requirement above is P0.

> Acceptance criteria for these requirements live in `acceptance-criteria.md`,
> which is the document that decides whether this packet may close.
<!-- /ANCHOR:requirements -->

---

<!-- ANCHOR:success-criteria -->
## 5. SUCCESS CRITERIA

- **SC-001**: Every one of the seven rows has a named test and every one passes.
- **SC-002**: The runtime tests and the type check pass.
- **SC-003**: The two write verbs are still refused inside a bot run.
- **SC-004**: The manual testing playbook validator passes with 58 scenarios and no violation.
- **SC-005**: The phase review records a Fable medium pass and no open failure.
- **SC-006**: Strict validation passes and no acceptance row reads `Unmet`.
- **SC-007**: `runs` is not refused inside a bot run.
<!-- /ANCHOR:success-criteria -->

---

<!-- ANCHOR:risks -->
## 6. RISKS & DEPENDENCIES

| Type | Item | Impact | Mitigation |
|------|------|--------|------------|
| Dependency | 018.017 | The child cannot start, because its wave W25 follows 018.017's wave W19 | The architecture map, which builds first and shows every connection this child adds |
| Dependency | 018.004 | File order only, on `runner.ts`, `status.ts`, `.skilled/bin/bots.cjs`, `contracts/cli-json.md` and `contracts/records.md`. One owner writes at a time | This child opens before it merges and parks the `runner.ts` brief of T002, T005, T006 and T007 until it has |
| Dependency | 018.007 | File order only, on the four chat transports, `status.ts`, `.skilled/bin/bots.cjs` and `contracts/cli-json.md`. One owner writes at a time | This child opens before it merges and parks the four chat transport briefs of T001, T005, T006 and T007 until it has |
| Risk | Additive JSON without a contract bump | High | 018 D6 rests on `rg deny_unknown_fields $CR/src` printing nothing, which it does today. Re-run it |
| Risk | A Vibe worker invents a line or flag | Med | Z2 and each child's row tests. Briefs name the exact REQ text |
| Risk | `bots.cjs` has twelve owners across W21 to W33 | High | One wave each. A held runtime unit holds every later one |
<!-- /ANCHOR:risks -->

---


## 7. NON-FUNCTIONAL REQUIREMENTS

### Performance
- **NFR-P01**: N/A: the plan holds no latency limit for the `runs` read.

### Security
- **NFR-S01**: N/A: the child adds no endpoint, credential or bind, and the plan holds no auth requirement for it.

### Reliability
- **NFR-R01**: A memory line with five fields still reads after the sixth `runId` field is added (D4).

---

## 8. EDGE CASES

- Empty input: A `bots run` run carries no event, so `workflow` and `request.eventKey` both read null (REQ-006).
- Maximum input: A run history prints one line per record, newest first, so the whole history is listed (REQ-002).
- Failure path: `runs` inside a bot run is not refused, so its first line is neither `unknown verb` nor `child-write-refused` (REQ-008).

---

## 9. COMPLEXITY ASSESSMENT

| Dimension | Score | Triggers |
|-----------|-------|----------|
| Scope | 24/25 | Files: 21, LOC: about 1050, Systems: 4 |
| Risk | 21/25 | Auth: N, API: Y, Breaking: N |
| Research | 4/20 | Nine runtime files and two contracts read before the first edit |
| Multi-Agent | 12/15 | Workstreams: 4 |
| Coordination | 10/15 | Dependencies: 2 |
| **Total** | **71/100** | **Level 3** |

---

## 10. RISK MATRIX

| Risk ID | Description | Impact | Likelihood | Mitigation |
|---------|-------------|--------|------------|------------|
| R-001 | Additive JSON without a contract bump | H | M | 018 D6 rests on `rg deny_unknown_fields $CR/src` printing nothing, which it does today. Re-run it |
| R-002 | A Vibe worker invents a line or flag | M | M | Z2 and each child's row tests. Briefs name the exact REQ text |
| R-003 | `bots.cjs` has twelve owners across W21 to W33 | H | M | One wave each. A held runtime unit holds every later one |

---

## 11. USER STORIES

### US-001: Record the answer surface (Priority: P0)

**As an** operator, **I want** a stored answer to name its surface, **so that** a record says where it came from.

**Acceptance criteria:** see `acceptance-criteria.md` (rows referencing this story).

---

### US-002: List run records newest first (Priority: P0)

**As an** operator, **I want** a verb that lists run records newest first, with bot, exit, duration and cost, **so that** the runs I read by hand today get a verb and a line.

**Acceptance criteria:** see `acceptance-criteria.md` (rows referencing this story).

---

### US-003: Show lost events by reason (Priority: P1)

**As an** operator, **I want** quarantined requests listed by reason in status, **so that** the lost events I read by hand today get a line.

**Acceptance criteria:** see `acceptance-criteria.md` (rows referencing this story).

---

### US-004: Record the memory entry run (Priority: P1)

**As an** operator, **I want** a memory entry to name the run that wrote it, **so that** a record says where it came from.

**Acceptance criteria:** see `acceptance-criteria.md` (rows referencing this story).

---

### US-005: Print a duration on status (Priority: P1)

**As an** operator, **I want** a finished run row to print its duration, **so that** the runs I read by hand today get a line.

**Acceptance criteria:** see `acceptance-criteria.md` (rows referencing this story).

---

### US-006: Name the workflow on a run (Priority: P1)

**As an** operator, **I want** a run to name the workflow and step that produced it, with the event key of the request that started it, **so that** a record says where it came from.

**Acceptance criteria:** see `acceptance-criteria.md` (rows referencing this story).

---

### US-007: Print the unregister hidden count (Priority: P2)

**As an** operator, **I want** `status --unregister` to print how many rows it hid, **so that** a status line says what it hid.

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


