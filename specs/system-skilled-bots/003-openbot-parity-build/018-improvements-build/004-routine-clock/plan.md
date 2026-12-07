---
title: "Implementation Plan: Phase 4: routine-clock"
description: "Built in four build waves and a three-wave tail, with at most four Vibe workers at once on Vibe `deepseek-flash` at max: W1 to W3 change the runtime and the CLI, W4 changes the crate, both `routines.json` copies and the contracts, and W5 to W7 review and close."
trigger_phrases:
  - "routine clock plan"
importance_tier: "normal"
contextType: "general"
packet_pointer: "system-skilled-bots/003-openbot-parity-build/018-improvements-build/004-routine-clock"
last_updated_by: "018-plan-writer"
---
<!-- SPECKIT_TEMPLATE_SOURCE: plan-core | v2.4 -->
# Implementation Plan: Phase 4: routine-clock

<!-- SPECKIT_LEVEL: 3 -->

---

<!-- ANCHOR:summary -->
## 1. SUMMARY

### Technical Context

| Aspect | Value |
|--------|-------|
| **Language/Stack** | TypeScript in `.skilled/skills/system-skilled-bots/runtime/lib`, the Node CLI `.skilled/bin/bots.cjs` and the Rust crate `.skilled/crates/bots-tui` |
| **Framework** | vitest for the runtime, cargo for the crate |
| **Storage** | Files under the bots state root: the routine state file and the records folder |
| **Testing** | vitest in `.skilled/skills/system-skilled-bots/runtime/tests`, cargo test in `.skilled/crates/bots-tui/tests` |

### Overview
A routine shows when it fires and what happened, fails quietly after the first notice, and can be previewed before it is live. The routine state file records the last run id, instant and outcome, a skipped slot is reported as missed and never fired, and `nextFireAt`, `lastRun`, `lastFire` and `missed` are additive on each routines row. `bots schedule preview <id>` is a pure read, `fatigueThreshold` defaults to 10, and the text row prints `what`.
<!-- /ANCHOR:summary -->

---

<!-- ANCHOR:quality-gates -->
## 2. QUALITY GATES

### Definition of Ready
- [ ] Every unit this child waits for by behaviour has merged into `system-skilled-bots`, and each file-order unit has merged before the task that writes its file
- [ ] The Measured Behavior checks in `spec.md` have been re-run on the merged code and still show the gap
- [ ] `Base: <sha>` is written in `implementation-summary.md`

### Definition of Done
- [ ] Each of the six rows has a named test and the filtered runtime run passes
- [ ] The runtime tests and the type check pass
- [ ] The crate's format check, lint and tests pass
- [ ] Each of the three verbs is refused `child-write-refused` inside a bot run marker
- [ ] The playbook validator passes with 58 scenarios and no violation
- [ ] The phase review records a Fable medium pass and no open failure
- [ ] Strict validation passes and no acceptance row reads `Unmet`
- [ ] Every acceptance row reads `Met`, or `Waived` against a decision record
<!-- /ANCHOR:quality-gates -->

---

<!-- ANCHOR:architecture -->
## 3. ARCHITECTURE

### Pattern
Layered runtime, additive payload

### Key Components
- **`runtime/lib/routine-state.ts`**: Records the last run id, instant and outcome in the routine state file, and computes the failure streak from one records read per call (D2, D6).
- **`runtime/lib/slot-accounting.ts`**: Reports a skipped slot as missed and never fires it (D2).
- **`runtime/lib/routine.ts`**: Phrases a start through `describeStart`, which the routines row reads. `routinesVerb` in `bots.cjs` adds `nextFireAt`, `lastRun`, `lastFire` and `missed` to each routines row (D3).
- **`runtime/lib/status.ts`**: Holds the next-fire helpers `nextCalendarFire` and `nextIntervalFire`. `routinesVerb` in `bots.cjs` calls them and puts next fire and last run on the routines payload (REQ-003).
- **`runtime/lib/delivery.ts`**: Sends a failure message only when the failure streak is one, and one inbox notice for a local-only bot (D1).
- **`runtime/lib/runner.ts`**: Runs a routine and records the outcome, so three failed runs with an `onFailure` target queue exactly one failure entry (REQ-001).
- **`runtime/lib/slot-lister.ts`**: Lists the next slots for `bots schedule preview <id>`, which is a pure read (D4).
- **`runtime/lib/cron-translator.ts`**: Turns a cron string into launchd calendar dictionaries, which `slot-lister.ts` turns into fire times, so a preview of `0 9 * * 1-5` prints five weekday slots at 09:00 with the zone (REQ-006).
- **`runtime/lib/repo-config.ts`**: Reads the repository settings, where `fatigueThreshold` defaults to 10 (D5).
- **`.skilled/bin/bots.cjs`**: Owns the CLI verbs and the text row, keeps `schedule` in `CHILD_REFUSED_VERBS` and prints `what` in the text row (D4, D6).
- **`.skilled/crates/bots-tui/src/model.rs`**: Carries `nextFireAt`, `lastRun`, `lastFire` and `missed` on the routines row (D3).
- **`.skilled/crates/bots-tui/src/view/panes.rs`**: Draws next fire and last run on the Routines tab (REQ-004).
- **`.skilled/crates/bots-tui/tests/panes.rs`**: Holds the `io_11_` test that `ct io_11_` runs (REQ-004).
- **`routines.json` in the crate fixtures and its packet copy**: Carry the additive fields, and the two copies change in one commit (D3).
- **`contracts/cli-json.md` and `contracts/records.md` section 6**: Hold the additive routine fields and the last run id, instant and outcome (D3, D2).

### Data Flow
`routine-state.ts` records the last run id, instant and outcome after each fire, and `slot-accounting.ts` reports a skipped slot as missed without firing it. `routinesVerb` in `bots.cjs` adds `nextFireAt`, `lastRun`, `lastFire` and `missed` to each routines row and puts next fire and last run on the routines payload, with the next-fire helpers of `status.ts` and the start phrase of `routine.ts`. `bots.cjs` prints `what` in the text row and serves `bots schedule preview <id>` from `slot-lister.ts` and `cron-translator.ts` as a pure read. The crate's `model.rs` reads the additive fields and `view/panes.rs` draws them on the Routines tab.
<!-- /ANCHOR:architecture -->

---

<!-- ANCHOR:affected-surfaces -->
## FIX ADDENDUM: AFFECTED SURFACES

Use this section when `research_intent=fix_bug`, when planning from a deep-review FAIL/CONDITIONAL verdict, or when any finding touches security, path handling, env precedence, schema boundaries, persistence, public responses, or shared policy.

| Surface | Current Role | Action | Verification |
|---------|--------------|--------|--------------|
| `runtime/lib/routine-state.ts` | Producer: owns the routine state file and the failure streak | update | REQ-002, REQ-007 and REQ-008 |
| `runtime/lib/slot-accounting.ts` | Producer: decides whether a slot fires or is missed | update | REQ-002 |
| `runtime/lib/routine.ts` | Producer: phrases a start through `describeStart`. `routinesVerb` in `bots.cjs` builds each routines row | update | REQ-003 |
| `runtime/lib/status.ts` | Producer: holds the next-fire helpers `nextCalendarFire` and `nextIntervalFire`, which `routinesVerb` in `bots.cjs` must be able to call. `routinesVerb` assembles the routines payload and does not load this module today | update | REQ-003 |
| `runtime/lib/delivery.ts` | Producer: sends the failure message | update | REQ-001 |
| `runtime/lib/runner.ts` | Producer: runs a routine and records the outcome | update | REQ-001 |
| `runtime/lib/slot-lister.ts` | Producer: lists the next slots for the preview | update | REQ-006 |
| `runtime/lib/cron-translator.ts` | Producer: turns a cron string into launchd calendar dictionaries or an interval, which `listSlots` in `slot-lister.ts` turns into fire times | update | REQ-006 |
| `runtime/lib/repo-config.ts` | Producer: reads the repository settings | update | REQ-007 |
| `.skilled/bin/bots.cjs` | Producer: owns the CLI verbs and the text row | update | REQ-005 and REQ-006 |
| `bots routines --json` | Consumer: prints the additive fields the crate reads | update | REQ-003 |
| `.skilled/crates/bots-tui/src/model.rs` | Consumer: deserialises the routines payload | update | REQ-004 |
| `.skilled/crates/bots-tui/src/view/panes.rs` | Consumer: draws the Routines tab | update | REQ-004 |
| `contracts/cli-json.md` | Consumer: documents the routines payload | update | REQ-003 |
| `contracts/records.md` section 6 | Consumer: documents the routine state record | update | REQ-002 |
| `routines.json` in the crate fixtures and its packet copy | Consumer: feed the crate tests | update | REQ-004, and the `diff` of the two copies prints nothing |

Required inventories:
- Same-class producers: `rg -n 'nextFireAt|lastRun|lastFire|missed' .skilled/skills/system-skilled-bots/runtime/lib .skilled/bin/bots.cjs`. Today `rg -c nextFireAt` over those two paths exits 1, so every hit is new.
- Consumers of changed symbols: `rg -n 'nextFireAt|lastRun|lastFire|missed' .skilled/crates/bots-tui/src .skilled/crates/bots-tui/tests specs/system-skilled-bots/003-openbot-parity-build/contracts --glob '*.rs' --glob '*.json' --glob '*.md'`.
- Matrix axes: failure streak length (0, 1, 3, the threshold), bot kind (local-only or not), slot outcome (fired or skipped), fatigue threshold source (the default 10 or a repository setting) and repository size (one bot or twenty). Required rows: REQ-001, REQ-002, REQ-006, REQ-007 and REQ-008.
- Algorithm invariant: a skipped slot is reported as missed and never fired (D2), and `bots schedule preview <id>` is a pure read (D4). Adversarial cases: a slot skipped while the process was down, which must not replay, and a preview inside a bot run marker, which must be refused `child-write-refused`.
<!-- /ANCHOR:affected-surfaces -->


---

<!-- ANCHOR:phases -->
## 4. IMPLEMENTATION PHASES

Follow the ordered tasks in `tasks.md`. It owns the Setup, Implementation and Verification phase checkboxes and task state.

| Wave | Workers | Tasks | Verify |
|---|---|---|---|
| W1 | 3 | T001 `routine-state.ts` (IO-11, IO-21, IO-24). T002 `slot-lister.ts` and `cron-translator.ts` (IO-18). T003 `status.ts`, `routine.ts`, `slot-accounting.ts` (IO-11) | REQ-002, REQ-007, REQ-008 |
| W2 | 2 | T004 `delivery.ts` and `runner.ts` (IO-03). T005 `repo-config.ts` (IO-21) | REQ-001 |
| W3 | 2 | T006 `bots.cjs`, five briefs. T007 `cli-run` tests | REQ-003, REQ-005, REQ-006 |
| W4 | 4 | T008 crate and both `routines.json` copies. T009 contracts. Z1 | REQ-004, and `diff` of the two `routines.json` copies prints nothing |
| W5 to W7 | 1 | Z5, Z2, Z3, Z4 | Tail verifies |
<!-- /ANCHOR:phases -->

---

<!-- ANCHOR:testing -->
## 5. TESTING STRATEGY

| REQ | Row | Test | Gate |
|-----|-----|------|------|
| REQ-001 | IO-03 | `tests/delivery.vitest.ts`, a top-level `describe('IO-03 ...')` | `vt delivery.vitest.ts IO-03` |
| REQ-002 | IO-11 | `tests/routine-state.vitest.ts`, a top-level `describe('IO-11 ...')` | `vt routine-state.vitest.ts IO-11` |
| REQ-003 | IO-11 | `tests/cli-run.vitest.ts`, a top-level `describe('IO-11 ...')` | `vt cli-run.vitest.ts IO-11` |
| REQ-004 | IO-11 | `.skilled/crates/bots-tui/tests/panes.rs`, a test named `io_11_` | `ct io_11_` prints at least `1` |
| REQ-005 | IO-08 | `tests/cli-run.vitest.ts`, a top-level `describe('IO-08 ...')` | `vt cli-run.vitest.ts IO-08` |
| REQ-006 | IO-18 | `tests/cron-translator.vitest.ts` and `tests/cli-run.vitest.ts`, a top-level `describe('IO-18 ...')` in each | `vt cron-translator.vitest.ts IO-18` and `vt cli-run.vitest.ts IO-18` |
| REQ-007 | IO-21 | `tests/routine-state.vitest.ts` and `tests/repo-config.vitest.ts`, a top-level `describe('IO-21 ...')` in each | `vt routine-state.vitest.ts IO-21` and `vt repo-config.vitest.ts IO-21` |
| REQ-008 | IO-24 | `tests/routine-state.vitest.ts`, a top-level `describe('IO-24 ...')` | `vt routine-state.vitest.ts IO-24` |

Whole-gate checks the goal names:
- The runtime suite and the type check: `cd .skilled/skills/system-skilled-bots/runtime && npm test && npm run typecheck` exits 0.
- The crate: `cargo fmt --check --manifest-path .skilled/crates/bots-tui/Cargo.toml && cargo clippy --locked --manifest-path .skilled/crates/bots-tui/Cargo.toml --all-targets -- -D warnings && cargo test --locked --manifest-path .skilled/crates/bots-tui/Cargo.toml` exits 0.
- The child-write bar: the loop over `"run x"`, `drain` and `"schedule preview x"` prints `3` lines starting `bots: child-write-refused`.
- The playbook validator: `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-bots` prints `PASS` with `scenarios=58` and `violations=0`.
- The review: `evidence/review.md` holds at least one `fable` `medium` `pass` row and no `fail` row.
- Strict validation: `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $F --strict` prints `RESULT: PASSED` and no acceptance row reads `Unmet`.
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:dependencies -->
## 6. DEPENDENCIES

Each unit merges into `system-skilled-bots` before W23, in file order.

| Dependency | Type | Status | Impact if Blocked |
|------------|------|--------|-------------------|
| 018.017 | Internal | Yellow | The architecture map, which builds first and shows every connection this child adds |
| 018.002 | Internal | Yellow | The additive routine fields and `fatigueThreshold` wait on its config and contract work |
| 018.003 | Internal | Yellow | File order only, on the crate's `model.rs`, `view/panes.rs` and `tests/panes.rs`. This child's edits there wait for its merge, which parks T008 |
| 018.006 | Internal | Yellow | File order only, on `routine.ts`, `.skilled/bin/bots.cjs`, `contracts/cli-json.md` and `contracts/records.md`. This child's edits there wait for its merge, which parks T003, T006, T007 and T009 |
| `npm` in `.skilled/skills/system-skilled-bots/runtime` | External | Green | The runtime tests and the type check cannot run |
| `cargo` | External | Green | The crate's format check, lint and tests cannot run |
<!-- /ANCHOR:dependencies -->

---

<!-- ANCHOR:rollback -->
## 7. ROLLBACK PLAN

- **Trigger**: A row test fails after merge, the crate fixture and its packet copy drift, or `bots routines --json` stops parsing.
- **Procedure**: Revert this child's commits in reverse order, newest first, so the contracts, the crate and both `routines.json` copies come back before the runtime modules they describe. An older runtime refuses the `failure-notice` item and reads a routine state file carrying the three last-run keys as damaged, so the files to remove or strip before a revert are listed in the 018.004 row of `contracts/versioning.md`. `bots schedule preview <id>` is a pure read that writes nothing, and `schedule` stays in `CHILD_REFUSED_VERBS`, so no state is left behind.
<!-- /ANCHOR:rollback -->

---


---

<!-- ANCHOR:phase-deps -->
## L2: PHASE DEPENDENCIES

```
018.017 ──┐
018.002 ──┤
018.003 ──┼──► 018.004 ──► 018.007 ──► 018.008 ──► 018.016
018.006 ──┘
```

| Phase | Depends On | Blocks |
|-------|------------|--------|
| 018.002 | 018.017 and 017 merged | 018.004, 018.006, 018.007, 018.018 and 018.019 |
| 018.003 | 018.017, 018.001 and 016.004 approved | 018.004 |
| 018.006 | 018.017, 018.001, 018.002 and 018.005 | 018.004, 018.010, 018.011 and 018.019 |
| 018.004 | 018.017, 018.002, 018.003 and 018.006 | 018.007 and 018.008 |
<!-- /ANCHOR:phase-deps -->

---


---

<!-- ANCHOR:dependency-graph -->
## L3: DEPENDENCY GRAPH

```
┌────┐   ┌────┐   ┌────┐   ┌────────────┐   ┌───────┐   ┌────┐   ┌────┐
│ W1 │──►│ W2 │──►│ W3 │──►│ W4 with Z1 │──►│ Z5 Z2 │──►│ Z3 │──►│ Z4 │
└────┘   └────┘   └────┘   └────────────┘   └───────┘   └────┘   └────┘
```

### Dependency Matrix

| Component | Depends On | Produces | Blocks |
|-----------|------------|----------|--------|
| T001 `routine-state.ts` | 018.017, 018.002, 018.003 and 018.006 merged | The last run in the state file and the once-per-call streak | T004, T005, T006 and T007 |
| T002 `slot-lister.ts` and `cron-translator.ts` | 018.017, 018.002, 018.003 and 018.006 merged | The next five fire times for the preview | T006 and T007 |
| T003 `status.ts`, `routine.ts` and `slot-accounting.ts` | 018.017, 018.002, 018.003 and 018.006 merged | The additive routines row and the missed slot | T006, T007 and T008 |
| T004 `delivery.ts` and `runner.ts` | T001 to T003 | One failure entry per streak | T007 |
| T005 `repo-config.ts` | T001 to T003 | `fatigueThreshold` as a repository setting | T007 |
| T006 `bots.cjs` and five briefs | T001 to T005 | The preview verb and the text row | T008 and T009 |
| T007 `cli-run` tests | T001 to T005 | The REQ-003, REQ-005 and REQ-006 tests | T008 and Z5 |
| T008 crate and both `routines.json` copies | T006 and T007 | The Routines tab and matching fixtures | Z5 |
| T009 contracts | T006 and T007 | `cli-json.md` and `records.md` section 6 | Z5 |
| Z1 surface sync | T006 and T007 | Updated catalog, playbook and README pages | Z5 |
| Z5 map kept current | T008, T009 and Z1 | `ARCHITECTURE.md` and `assets/architecture-map.html` with this child's connections moved to built | Z2 |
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
4. **W4** - one wave - CRITICAL
5. **Z5 then Z2** - one wave - CRITICAL
6. **Z3** - one wave - CRITICAL
7. **Z4** - one wave - CRITICAL

**Total Critical Path**: 7 waves

**Parallel Opportunities**:
- T001, T002 and T003 share W1
- T004 and T005 share W2
- T006 and T007 share W3
- T008, T009 and Z1 share W4
<!-- /ANCHOR:critical-path -->

---

<!-- ANCHOR:milestones -->
## L3: MILESTONES

| Milestone | Description | Success Criteria | Target |
|-----------|-------------|------------------|--------|
| M1 | Setup done | `Base: <sha>` is written in `implementation-summary.md` | W1 |
| M2 | The last build wave verified | REQ-004 passes and the `diff` of the two `routines.json` copies prints nothing | W4 |
| M3 | The tail done | S7: `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $F --strict` prints `RESULT: PASSED` and no acceptance row reads `Unmet` | W7 |
<!-- /ANCHOR:milestones -->

---

## L3: ARCHITECTURE DECISION RECORD

### ADR-001: One failure notice per streak

**Status**: Accepted

**Context**: A failing routine sends a notice on every failure instead of one per streak, so an operator cannot tell a new failure from a continuing one.

**Decision**: A failure message goes out only when the failure streak is one. A local-only bot gets one inbox notice.

**Consequences**:
- A failure message goes out only when the failure streak is one
- A local-only bot gets one inbox notice
- Rules out a notice on every failure, and rules out a second notice before the fatigue stop

**Alternatives Rejected**:
- None recorded in the 018 plan

---
