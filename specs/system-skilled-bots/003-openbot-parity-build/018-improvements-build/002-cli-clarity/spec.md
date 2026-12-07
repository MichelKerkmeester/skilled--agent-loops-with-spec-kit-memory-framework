---
title: "Feature Specification: Phase 2: cli-clarity"
description: "A checker refusal names its invariant, a `--json` failure is one object, the Skilled tree is remembered, and the CLI tells a failed read from an empty list."
trigger_phrases:
  - "cli clarity"
  - "phase 2 cli clarity"
  - "named refusals and remembered tree"
importance_tier: "normal"
contextType: "general"
packet_pointer: "system-skilled-bots/003-openbot-parity-build/018-improvements-build/002-cli-clarity"
last_updated_by: "018-plan-writer"
---
<!-- SPECKIT_TEMPLATE_SOURCE: spec-core + level2-verify + level3-arch | v2.4 -->
# Feature Specification: Phase 2: cli-clarity

<!-- SPECKIT_LEVEL: 3 -->


---

## EXECUTIVE SUMMARY

An operator whose bot fails the checker gets `checker-failed`, which names no invariant, the skilled tree is not remembered between runs, a failed read prints the same line as an empty list, and a `--json` failure prints prose a script cannot parse. The checker now names the one invariant that failed, `skilledTree` in `bots/config.json` remembers the tree, a failed read prints its own line, and a `--json` refusal writes one object to stderr. The proof is that each of IO-04, IO-05, IO-17, IO-09, IO-26 and IO-07 has a named test and the filtered run reports passing tests.

**Key Decisions**: D1 one invariant names the refusal, D2 `skilledTree` key with the flag first, D3 refusal details name the path and the fix, D4 a failed read prints its own line, D5 one teaching line per empty state, D6 a `--json` refusal is one object, D7 the `bots ui` refusals name four reads.

**Critical Dependencies**: 018.017 and 017 merged.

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
| **Phase** | 2 of 19 |
| **Predecessor** | `001-trust-gates` |
| **Successor** | `003-screen-fixes` |
| **Handoff Criteria** | Every acceptance row reads `Met`, or `Waived` against a decision record, `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $F --strict` prints `RESULT: PASSED` and this child has merged into `system-skilled-bots`. |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:phase-context -->
## Phase Context

This is **Phase 2** of the 018 improvements build, a phase parent with nineteen themed children.

**Scope Boundary**: Refusals that name themselves and reach scripts, a tree the CLI remembers, and reads that tell failure from empty. Rows: IO-04, IO-05, IO-17, IO-09, IO-26, IO-07.

**Dependencies**:
- 018.017, and 017 merged.

**Deliverables**:
- `.skilled/bin/bots.cjs`, the CLI entry point.
- `.skilled/skills/system-skilled-bots/runtime/lib/installer.ts`, `repo-config.ts` and `runner.ts`.
- The runtime tests `installer`, `repo-config`, `cli-run`, `cli-channel`, `cli-ui` and the new `cli-json-error.vitest.ts`.
- `specs/system-skilled-bots/003-openbot-parity-build/contracts/cli-json.md` and `refusals.md`.
<!-- /ANCHOR:phase-context -->

---

<!-- ANCHOR:problem -->
## 2. PROBLEM & PURPOSE

### Problem Statement
An operator whose bot fails the checker gets `checker-failed`, which names no invariant, so the refusal does not say what to fix. The skilled tree is not remembered between runs, so a linked worktree has to pass the flag again. A failed read prints the same line as an empty list, and a `--json` failure prints prose a script cannot parse.

### Purpose
A checker refusal names its invariant, a `--json` failure is one object, the Skilled tree is remembered, and the CLI tells a failed read from an empty list.
<!-- /ANCHOR:problem -->

<!-- ANCHOR:measured-behavior -->
### Measured Behavior

Captured on 2026-11-29 at `d90d0bcfd1f`, from the repository root, with `RT=.skilled/skills/system-skilled-bots/runtime`, `CR=.skilled/crates/bots-tui`, `B=.skilled/bin/bots.cjs` and `P=specs/system-skilled-bots/003-openbot-parity-build`.

```text
$ sed -n '590,604p' $RT/lib/installer.ts
  }

  const checked = seams.checker(checkoutRoot, env);
  if (checked.exitCode !== 0) {
    const failures = checked.lines.filter((line) => line.startsWith('FAIL:'));
    // This bot's own floor line decides the refusal, so another bot's floor line in the same
    // checkout does not fold it into checker-failed.
    const floorName = 'FAIL: routine-floor-15-minutes: ';
    const ownFloor = `${floorName}bots/${input.botId}/BOT.md: `;
    const floorLine = failures.find((line) => line.startsWith(ownFloor));
    if (floorLine !== undefined) {
      return { ok: false, reason: 'routine-floor-15-minutes', detail: floorLine.slice(floorName.length) };
    }
    return { ok: false, reason: 'checker-failed', detail: failures.join('; ') || `exit ${checked.exitCode}` };
  }
```
<!-- /ANCHOR:measured-behavior -->

---

<!-- ANCHOR:scope -->
## 3. SCOPE

### In Scope
- IO-04: Name the refusal inside a checker failure, so a routine floor violation reads as `routine-floor-15-minutes` rather than `checker-failed`
- IO-05: Persist the skilled tree as a repository default in `bots/config.json`, and make the skilled-tree and runner refusals name the path tried and the fix
- IO-17: Tell a failed read from an empty list in the CLI, as the screen already does
- IO-09: Give every CLI empty state a second teaching line, copying the screen's routines and inbox copy
- IO-26: Give a failing `--json` call one structured error object with its reason and its failure class, read from the refusal taxonomy the runtime already holds
- IO-07: Add a fallback line to the `bots ui` refusals that names the CLI reads showing the same data

### Rows

| Row | Opportunity | Value | Cost | Rank |
|-----|-------------|-------|------|------|
| IO-04 | Name the refusal inside a checker failure, so a routine floor violation reads as `routine-floor-15-minutes` rather than `checker-failed` | High | S | 4 |
| IO-05 | Persist the skilled tree as a repository default in `bots/config.json`, and make the skilled-tree and runner refusals name the path tried and the fix | High | S | 5 |
| IO-17 | Tell a failed read from an empty list in the CLI, as the screen already does | Medium | S | 23 |
| IO-09 | Give every CLI empty state a second teaching line, copying the screen's routines and inbox copy | Medium | S | 28 |
| IO-26 | Give a failing `--json` call one structured error object with its reason and its failure class, read from the refusal taxonomy the runtime already holds | Medium | M | 38 |
| IO-07 | Add a fallback line to the `bots ui` refusals that names the CLI reads showing the same data | Low | S | 53 |

### Decisions

| D | Decision |
|---|---|
| D1 | When the checker fails this bot's own `BOT.md` on exactly one invariant, that id is the refusal reason. Two or more keep `checker-failed`. Exit codes do not change. The floor case is already named and stays |
| D2 | `skilledTree` is an optional string in `bots/config.json`. Order: the flag, the key, then today's resolution |
| D3 | `skilled-tree-refused` and `runner-unresolved` details name the path tried and the fix |
| D4 | A failed read prints `bots: read failed: <what>` and never the empty-state line. A row built from a damaged file shows `unknown` |
| D5 | Each empty state of `routines`, `inbox`, `status` and `channel list` gains one teaching line, copied from the screen's pane copy |
| D6 | Under `--json` a refusal writes one JSON object to stderr and no prose line. Class comes from the runner's taxonomy |
| D7 | `ui-unavailable` and `ui-not-built` each gain one sentence naming `bots status`, `bots activity`, `bots inbox` and `bots routines` |

### Out of Scope
- Any change that lets a bot run start, queue, schedule or answer a run of any bot, which 018's D3 bars
- Rows the other eighteen 018 children own
- Exit codes do not change (D1)

### Files to Change

| File Path | Change Type | Description |
|-----------|-------------|-------------|
| `.skilled/bin/bots.cjs` | Modify | The CLI line starts `bots: apps-unknown-server` and the exit code is unchanged (REQ-002) |
| `.skilled/skills/system-skilled-bots/runtime/lib/installer.ts` | Modify | One invariant id is the refusal reason (D1) |
| `.skilled/skills/system-skilled-bots/runtime/lib/repo-config.ts` | Modify | The config accepts `skilledTree` and refuses a non-string (REQ-003) |
| `.skilled/skills/system-skilled-bots/runtime/lib/runner.ts` | Modify | Class comes from the runner's taxonomy (D6). `REFUSAL_CAUSES` is already exported at `runner.ts:144`, so the file changes only if IO-26 needs a cause it lacks |
| `.skilled/skills/system-skilled-bots/runtime/tests/installer.vitest.ts` | Modify | `vt installer.vitest.ts IO-04` prints `1` (REQ-001) |
| `.skilled/skills/system-skilled-bots/runtime/tests/repo-config.vitest.ts` | Modify | `vt repo-config.vitest.ts IO-05` prints `1` (REQ-003) |
| `.skilled/skills/system-skilled-bots/runtime/tests/cli-run.vitest.ts` | Modify | `vt cli-run.vitest.ts IO-17` prints `1` (REQ-005) |
| `.skilled/skills/system-skilled-bots/runtime/tests/cli-channel.vitest.ts` | Modify | `vt cli-channel.vitest.ts IO-09` prints `1` (REQ-006) |
| `.skilled/skills/system-skilled-bots/runtime/tests/cli-ui.vitest.ts` | Modify | `vt cli-ui.vitest.ts IO-07` prints `1` (REQ-008) |
| `.skilled/skills/system-skilled-bots/runtime/tests/cli-json-error.vitest.ts` | Create | A refusing verb under `--json` leaves one parseable object (REQ-007) |
| `specs/system-skilled-bots/003-openbot-parity-build/contracts/cli-json.md` | Modify | The contract holds the error object (REQ-009) |
| `specs/system-skilled-bots/003-openbot-parity-build/contracts/refusals.md` | Modify | `skilled-tree-refused` and `runner-unresolved` details name the path tried and the fix (D3) |
| `.skilled/skills/system-skilled-bots/ARCHITECTURE.md` and `assets/architecture-map.html` | Modify | Only when Z5 finds a connection this child changed |
<!-- /ANCHOR:scope -->

---

<!-- ANCHOR:requirements -->
## 4. REQUIREMENTS

REQ ids run in one sequence across the P0 and P1 tables. A new requirement takes the highest REQ id plus one. validate.sh does not link ids between files.

### P0 - Blockers (MUST complete)

| ID | Row | Requirement | Acceptance check |
|----|-----|-------------|------------------|
| REQ-001 | IO-04 | A checker stub returning one `FAIL: apps-unknown-server:` line for this bot gives reason `apps-unknown-server`. Two lines give `checker-failed` | `vt installer.vitest.ts IO-04` prints `1` |
| REQ-002 | IO-04 | The CLI line starts `bots: apps-unknown-server` and the exit code is unchanged | `vt cli-run.vitest.ts IO-04` prints `1` |
| REQ-003 | IO-05 | The config accepts `skilledTree` and refuses a non-string | `vt repo-config.vitest.ts IO-05` prints `1` |
| REQ-004 | IO-05 | With the key set, `schedule install <id>` from a linked worktree with no flag resolves the primary tree and exits 0. The flag wins over the key | `vt installer.vitest.ts IO-05` prints `1` |
| REQ-005 | IO-17 | A damaged state file prints the failed-read line, not `bots: no routines` | `vt cli-run.vitest.ts IO-17` prints `1` |
| REQ-006 | IO-09 | Four empty states print a teaching line | `vt cli-run.vitest.ts IO-09` and `vt cli-channel.vitest.ts IO-09` each print `1` |
| REQ-007 | IO-26 | A refusing verb under `--json` leaves one parseable object whose `reason` equals the prose reason, with the same exit code | `vt cli-json-error.vitest.ts IO-26` prints `1` |
| REQ-008 | IO-07 | `bots ui` with no binary prints the build command and the four reads, and exits 4 | `vt cli-ui.vitest.ts IO-07` prints `1` |
| REQ-009 | IO-26 | The contract holds the error object | `rg -c -i '^## .*error object' $P/contracts/cli-json.md` prints `1` |

### P1 - Required (complete OR user-approved deferral)

None. Every requirement above is P0.

> Acceptance criteria for these requirements live in `acceptance-criteria.md`,
> which is the document that decides whether this packet may close.
<!-- /ANCHOR:requirements -->

---

<!-- ANCHOR:success-criteria -->
## 5. SUCCESS CRITERIA

- **SC-001**: Each of IO-04, IO-05, IO-17, IO-09, IO-26 and IO-07 has a named test and the filtered run reports passing tests.
- **SC-002**: The runtime tests and the type check pass.
- **SC-003**: Each write verb is refused `child-write-refused` inside a bot run marker.
- **SC-004**: The manual testing playbook validator passes with 58 scenarios and no violation.
- **SC-005**: One Fable medium review records a pass and no open failure.
- **SC-006**: Strict validation passes and no acceptance row reads `Unmet`.
- **SC-007**: The repository config module names the `skilledTree` key.
<!-- /ANCHOR:success-criteria -->

---

<!-- ANCHOR:risks -->
## 6. RISKS & DEPENDENCIES

| Type | Item | Impact | Mitigation |
|------|------|--------|------------|
| Dependency | 018.017 and 017 merged | This child cannot start | W21 starts only after 018.017 and 017 have merged |
| Risk | A Vibe worker invents a line or flag | High | Z2 and each child's row tests. Briefs name the exact REQ text |
| Risk | `bots.cjs` has twelve owners across W21 to W33 | High | One wave each. A held runtime unit holds every later one |
<!-- /ANCHOR:risks -->

---


## 7. NON-FUNCTIONAL REQUIREMENTS

### Performance
- **NFR-P01**: N/A: the 018 plan holds no timing limit for this child.

### Security
- **NFR-S01**: N/A: the 018 plan holds no auth or secret requirement for this child.

### Reliability
- **NFR-R01**: A failed read prints `bots: read failed: <what>` and never the empty-state line, and a row built from a damaged file shows `unknown` (D4).

---

## 8. EDGE CASES

- Empty input: An empty `routines`, `inbox`, `status` or `channel list` prints its teaching line (REQ-006).
- Maximum input: Two or more failing invariants keep `checker-failed` rather than naming one (REQ-001).
- Failure path: A damaged state file prints `bots: read failed: <what>` and not `bots: no routines` (REQ-005).

---

## 9. COMPLEXITY ASSESSMENT

| Dimension | Score | Triggers |
|-----------|-------|----------|
| Scope | 25/25 | Files: 12, LOC: about 750, Systems: 3, plus `ARCHITECTURE.md` and `assets/architecture-map.html` when Z5 updates them |
| Risk | 20/25 | Auth: N, API: N, Breaking: N, Decisions: 7 |
| Research | 4/20 | No task reads outside the repository docs |
| Multi-Agent | 12/15 | Workstreams: 3, Waves: 6 |
| Coordination | 10/15 | Dependencies: 1, Sequential briefs on `bots.cjs`: 6 |
| **Total** | **71/100** | **Level 3** |

---

## 10. RISK MATRIX

| Risk ID | Description | Impact | Likelihood | Mitigation |
|---------|-------------|--------|------------|------------|
| R-001 | A Vibe worker invents a line or flag | H | M | Z2 and each child's row tests. Briefs name the exact REQ text |
| R-002 | `bots.cjs` has twelve owners across W21 to W33 | H | M | One wave each. A held runtime unit holds every later one |

---

## 11. USER STORIES

### US-001: Named checker refusal (Priority: P0)

**As an** operator, **I want** a checker failure to name the invariant that failed, **so that** the refusal names itself.

**Acceptance criteria:** see `acceptance-criteria.md` (rows referencing this story).

---

### US-002: Remembered skilled tree (Priority: P0)

**As an** operator, **I want** the skilled tree remembered as a repository default in `bots/config.json`, **so that** the CLI remembers the tree.

**Acceptance criteria:** see `acceptance-criteria.md` (rows referencing this story).

---

### US-003: Failed read from empty list (Priority: P1)

**As an** operator, **I want** a failed read told apart from an empty list, **so that** the reads tell failure from empty.

**Acceptance criteria:** see `acceptance-criteria.md` (rows referencing this story).

---

### US-004: Teaching line on empty state (Priority: P1)

**As an** operator, **I want** every CLI empty state to carry a second teaching line, **so that** an empty list reads as empty rather than as a failure.

**Acceptance criteria:** see `acceptance-criteria.md` (rows referencing this story).

---

### US-005: One JSON error object (Priority: P1)

**As an** operator, **I want** a failing `--json` call to write one structured error object with its reason and its failure class, **so that** the refusal reaches a script.

**Acceptance criteria:** see `acceptance-criteria.md` (rows referencing this story).

---

### US-006: Fallback line for ui refusals (Priority: P2)

**As an** operator, **I want** the `bots ui` refusals to name the CLI reads showing the same data, **so that** the refusal names itself.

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


