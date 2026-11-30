---
title: "Implementation Plan: Phase 14: trigger-extensions"
description: "Three build waves add the cursor, the several cron starts and the reconcile leg on Vibe `deepseek-flash` at max, then the tail waves run the review and the gates."
trigger_phrases:
  - "trigger extensions plan"
importance_tier: "normal"
contextType: "general"
packet_pointer: "system-skilled-bots/003-openbot-parity-build/018-improvements-build/014-trigger-extensions"
last_updated_by: "018-plan-writer"
---
<!-- SPECKIT_TEMPLATE_SOURCE: plan-core | v2.4 -->
# Implementation Plan: Phase 14: trigger-extensions

<!-- SPECKIT_LEVEL: 3 -->

---

<!-- ANCHOR:summary -->
## 1. SUMMARY

### Technical Context

| Aspect | Value |
|--------|-------|
| **Language/Stack** | TypeScript in the runtime under `.skilled/skills/system-skilled-bots/runtime`, tested by vitest |
| **Framework** | The Node CLI `.skilled/bin/bots.cjs`, and the skill files `.skilled/skills/system-skilled-bots/scripts/bot-check.cjs`, `assets/bot-template.txt` and `skilled-bot-creation/references/bot-definition.md` |
| **Storage** | Files under the bots state root, holding the last `[CURSOR] <value>` line of a completed run |
| **Testing** | vitest in the runtime, and the child-write bar through `bots.cjs` |

### Overview
This phase adds more ways to start a run without a new actor: a poll cursor, a reconcile leg that shares the webhook's key, and several cron starts. A cron bot with `cursor: true` gets `SKILLED_BOT_CURSOR`, and its last `[CURSOR] <value>` line is stored only on a completed run. The poller runs inside the operator-side intake, never in a precheck and never in a bot, and the one-start rule lifts for cron beside cron and for one cron beside one event start.
<!-- /ANCHOR:summary -->

---

<!-- ANCHOR:quality-gates -->
## 2. QUALITY GATES

### Definition of Ready
- [ ] Every unit this child waits for by behaviour has merged into `system-skilled-bots`, and each file-order unit has merged before the task that writes its file
- [ ] The Measured Behavior checks in spec.md have been re-run on the merged code and still show the gap
- [ ] `Base: <sha>` is written in implementation-summary.md

### Definition of Done
- [ ] Every row has a named test and the filtered runtime run passes
- [ ] The runtime test suite and the type check pass
- [ ] Each write verb is refused `child-write-refused` inside a bot run marker
- [ ] The manual testing playbook validator passes with 58 scenarios and no violation
- [ ] One Fable medium review records a pass and no open failure
- [ ] Strict validation passes and no acceptance row reads `Unmet`
- [ ] The decision record holds one `**Shared key**` row
- [ ] Every acceptance row reads `Met`, or `Waived` against a decision record
<!-- /ANCHOR:quality-gates -->

---

<!-- ANCHOR:architecture -->
## 3. ARCHITECTURE

### Pattern
Layered runtime library

### Key Components
- **`definition.ts`**: A cron bot with `cursor: true` gets `SKILLED_BOT_CURSOR` (D1).
- **`state-root.ts`**: The stored `[CURSOR] <value>` line (D1).
- **`runner.ts`**: Two consecutive fires read different cursors (REQ-001).
- **`routine.ts`**: Two cron starts whose merged slots fall under 15 minutes are refused `routine-floor-15-minutes` (REQ-005).
- **`cron-translator.ts`**: Calendar entries merge into one job (D4).
- **`slot-lister.ts`**: The merged slots are listed (D4).
- **`slot-accounting.ts`**: The 15-minute floor is measured over the merged slots (D4).
- **`installer.ts`**: The plist holds the entries of both cron starts (REQ-004).
- **`event-intake.ts`**: The reconcile leg yields one request and one duplicate (REQ-003).
- **`bot-check.cjs` and its fixtures**: The checker accepts two cron starts (REQ-004).
- **`bot-template.txt`**: The template carries the `cursor: true` key (D1).
- **`bot-definition.md`**: The definition reference documents `cursor: true` (D1).
- **`records.md`**: The cursor and the shared key in the record contract (D1, D2).
- **`decision-record.md`**: The shared-key decision record T001 writes (D2, REQ-002).

### Data Flow
T001 settles the shared key before any poller (D2). A cron bot with `cursor: true` then gets `SKILLED_BOT_CURSOR` from `definition.ts`, and `state-root.ts` stores its last `[CURSOR] <value>` line only on a completed run, so `runner.ts` starts the second fire where the first stopped (D1). `routine.ts` lifts the one-start rule for cron beside cron and for one cron beside one event start, `cron-translator.ts` merges the calendar entries into one job, and `slot-accounting.ts` measures the 15-minute floor over the merged slots (D4). The poller runs inside the operator-side intake, where `event-intake.ts` reconciles by poll under the webhook's key (D3).
<!-- /ANCHOR:architecture -->

---

<!-- ANCHOR:affected-surfaces -->
## FIX ADDENDUM: AFFECTED SURFACES

Use this section when `research_intent=fix_bug`, when planning from a deep-review FAIL/CONDITIONAL verdict, or when any finding touches security, path handling, env precedence, schema boundaries, persistence, public responses, or shared policy.

| Surface | Current Role | Action | Verification |
|---------|--------------|--------|--------------|
| `$RT/lib/definition.ts` | Owns the bot definition, so it decides which bot gets `SKILLED_BOT_CURSOR` | update | REQ-001, `vt runner.vitest.ts WF-15` |
| `$RT/lib/state-root.ts` | Owns the state root, so it stores the last `[CURSOR] <value>` line | update | REQ-001, `vt runner.vitest.ts WF-15` |
| `$RT/lib/runner.ts` | Runs the bot, so it reads the cursor and starts the second fire where the first stopped | update | REQ-001, `vt runner.vitest.ts WF-15` |
| `$RT/lib/routine.ts` | Owns the one-start rule and the 15-minute floor | update | REQ-005, `vt routine.vitest.ts IO-37` |
| `$RT/lib/cron-translator.ts` | Translates the cron starts into calendar entries | update | REQ-005, `vt routine.vitest.ts IO-37` |
| `$RT/lib/slot-lister.ts` | Lists the slots of a routine | update | REQ-005, `vt routine.vitest.ts IO-37` |
| `$RT/lib/slot-accounting.ts` | Measures the 15-minute floor | update | REQ-005, `vt routine.vitest.ts IO-37` |
| `$RT/lib/installer.ts` | Writes the plist | update | REQ-004, `vt installer.vitest.ts IO-37` |
| `$RT/lib/event-intake.ts` | Owns the intake legs | update | REQ-003, `vt event-intake.vitest.ts WF-17` |
| `$SK/scripts/bot-check.cjs` and its fixtures | Check a bot definition | update | REQ-004, `vt bot-check.vitest.ts IO-37` |
| `$SK/assets/bot-template.txt` | The template a new bot is copied from | update | REQ-001, `vt runner.vitest.ts WF-15` |
| `$SK/skilled-bot-creation/references/bot-definition.md` | The definition reference page | update | REQ-001, `vt runner.vitest.ts WF-15` |
| `$P/contracts/records.md` | The record contract page that quotes the cursor and the shared key | update | REQ-001 and REQ-002 |
| `$F/decision-record.md` | The decision record T001 writes | update | REQ-002, `rg -c -i '^\| \*\*Shared key\*\* \|' $F/decision-record.md` prints `1` |
| The CLI JSON from `.skilled/bin/bots.cjs` | Reads the run record | unchanged | REQ-001, which proves the cursor through the runner and names no CLI change |
| The Rust crate `.skilled/crates/bots-tui` | Reads the run record | unchanged | Not in this child's Files list, so no crate test runs |

Required inventories:
- Same-class producers: `rg -n 'routine-starts-multiple-cron|routine-starts-cron-not-first|routine-floor-15-minutes' $RT/lib $RT/tests`.
- Consumers of changed symbols: `rg -n 'SKILLED_BOT_CURSOR|\[CURSOR\]|cursor: true' $RT/lib $RT/tests $SK/assets $SK/skilled-bot-creation/references $P/contracts`.
- Matrix axes: the axes are the number of cron starts (one, two) and the start kinds (cron beside cron, one cron beside one event start). The required rows are REQ-004 and REQ-005.
- Algorithm invariant: the invariant is that the 15-minute floor is measured over the merged slots of every cron start on one routine (D4). The adversarial case is two cron starts whose merged slots fall under 15 minutes, which must be refused `routine-floor-15-minutes` (REQ-005).
<!-- /ANCHOR:affected-surfaces -->


---

<!-- ANCHOR:phases -->
## 4. IMPLEMENTATION PHASES

Follow the ordered tasks in `tasks.md`. It owns the Setup, Implementation and Verification phase checkboxes and task state.

| Wave | Workers | Tasks | Verify |
|---|---|---|---|
| W1 | 2 | T001 the shared-key decision. T002 `definition.ts`, `state-root.ts`, `runner.ts` cursor and tests | REQ-001, REQ-002 |
| W2 | 3 | T003 `routine.ts`, `cron-translator.ts`, `slot-lister.ts`, `slot-accounting.ts`. T004 `installer.ts`. T005 `bot-check.cjs`, fixtures and template | REQ-004, REQ-005 |
| W3 | 2 | T006 the reconcile leg in `event-intake.ts`. T007 its tests and contracts | REQ-003 |
| W4 to W7 | 1 | Z1, Z5, Z2, Z3, Z4 | Tail verifies |
<!-- /ANCHOR:phases -->

---

<!-- ANCHOR:testing -->
## 5. TESTING STRATEGY

| REQ | Row | Test file | Test name | Tool |
|-----|-----|-----------|-----------|------|
| REQ-001 | WF-15 | `$RT/tests/runner.vitest.ts` | A top-level `describe('WF-15 ...')` | vitest |
| REQ-002 | WF-17 | `$F/decision-record.md` | The `**Shared key**` row | `rg` |
| REQ-003 | WF-17 | `$RT/tests/event-intake.vitest.ts` | A top-level `describe('WF-17 ...')` | vitest |
| REQ-004 | IO-37 | `$RT/tests/bot-check.vitest.ts` and `$RT/tests/installer.vitest.ts` | A top-level `describe('IO-37 ...')` in each | vitest |
| REQ-005 | IO-37 | `$RT/tests/routine.vitest.ts` | A top-level `describe('IO-37 ...')` | vitest |

The whole-gate checks the goal names:

| Gate | Check |
|------|-------|
| S1 | `rows_tested WF-15 WF-17 IO-37` prints nothing, and the filtered vitest run prints `1` |
| S2 | `cd $RT && npm test && npm run typecheck` exits 0 |
| S4 | The child-write bar prints `2` |
| S5 | The playbook validator prints `PASS` with `scenarios=58` and `violations=0` |
| S6 | The Fable medium review row prints at least `1` and no `fail` row |
| S7 | `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $F --strict` prints `RESULT: PASSED` and no acceptance row reads `Unmet` |
| REQ-002 | `rg -c -i '^\| \*\*Shared key\*\* \|' $F/decision-record.md` prints `1` |
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:dependencies -->
## 6. DEPENDENCIES

| Dependency | Type | Status | Impact if Blocked |
|------------|------|--------|-------------------|
| `018.017` `017-architecture-map` | Internal | Yellow | The architecture map, which builds first and shows every connection this child adds |
| `018.010` `010-event-intake` | Internal | Yellow | The reconcile leg has no key to share, so REQ-002 and REQ-003 wait |
| `018.011` `011-declared-chain` | Internal | Yellow | File order only, on `bot-check.cjs`, `installer.ts`, `state-root.ts` and `contracts/records.md`. This child's edits there wait for its merge, which parks T002, T004, T005 and the `records.md` brief of T007 |
| `018.013` `013-grants-and-skills` | Internal | Yellow | File order only, on `runner.ts`, `state-root.ts` and `contracts/records.md`. This child's edits there wait for its merge, which parks T002 and the `records.md` brief of T007 |
| `npm` in `$RT` | Internal | Green | The runtime tests and the type check cannot run |
| `cargo` | Not in scope | N/A | The crate is not in this child's Files list, so no crate gate runs |
<!-- /ANCHOR:dependencies -->

---

<!-- ANCHOR:rollback -->
## 7. ROLLBACK PLAN

- **Trigger**: A cron bot reads a stale cursor, the reconcile leg yields a second request for one status move, or two cron starts whose merged slots fall under 15 minutes are accepted.
- **Procedure**: Revert this child's commits in reverse order, newest first. The cursor line is stored only on a completed run (D1), so a revert leaves no half-written cursor. The poller runs inside the operator-side intake (D3), so the child opens no new listener to close. Reverting `routine.ts` restores the one-start rule.
<!-- /ANCHOR:rollback -->

---


---

<!-- ANCHOR:phase-deps -->
## L2: PHASE DEPENDENCIES

```
018.010 ─┐
018.011 ─┼──► 018.014 ──► 018.016
018.013 ─┘
```

| Phase | Depends On | Blocks |
|-------|------------|--------|
| `018.010` `010-event-intake` | `018.017`, `018.001`, `018.006`, `018.007`, `018.008` and `018.009` | `018.011` and `018.014` |
| `018.011` `011-declared-chain` | `018.017`, `018.006`, `018.008` and `018.010` | `018.012` and `018.014` |
| `018.013` `013-grants-and-skills` | `018.017`, `018.001`, `018.008`, `018.009`, `018.012` and `016.004` approved | `018.014` and `018.018` |
| `018.014` `014-trigger-extensions` | `018.017`, `018.010`, `018.011` and `018.013` | `018.018` |
| `018.016` `016-guide-refresh` | `018.001` to `018.015` and `018.017` to `018.019`, each merged, and 017 | None |

The table lists the edges that reach this child. The 018 plan holds the full map.
<!-- /ANCHOR:phase-deps -->

---


---

<!-- ANCHOR:dependency-graph -->
## L3: DEPENDENCY GRAPH

```
W1 cursor ──► W2 cron starts ──► W3 reconcile leg ──► W4 Z1 ──► W5 Z5 Z2 ──► W6 Z3 ──► W7 Z4
```

### Dependency Matrix

| Component | Depends On | Produces | Blocks |
|-----------|------------|----------|--------|
| Wave 1: T001 the shared-key decision and T002 the cursor | `018.017`, `018.010`, `018.011` and `018.013` merged | The shared key in `decision-record.md`, and the cursor in `definition.ts`, `state-root.ts` and `runner.ts` | Wave 2, Wave 3 |
| Wave 2: T003 the cron starts, T004 the installer and T005 the checker | Wave 1 | The merged slots in `routine.ts`, `cron-translator.ts`, `slot-lister.ts` and `slot-accounting.ts`, the plist in `installer.ts`, and the checker in `bot-check.cjs` | Wave 3 |
| Wave 3: T006 the reconcile leg and T007 its tests and contracts | Wave 1 and Wave 2 | The reconcile leg in `event-intake.ts`, its tests and `records.md` | Wave 4 |
| Wave 4 to Wave 7: Z1, Z5 and Z2 to Z4 | Wave 3 | The surface sync, the map kept current, the review, the fix commits and the closed packet | None |
<!-- /ANCHOR:dependency-graph -->

---

<!-- ANCHOR:critical-path -->
## L3: CRITICAL PATH

1. **Wave 1: the shared key and the cursor** - one wave - CRITICAL
2. **Wave 2: the cron starts, the installer and the checker** - one wave - CRITICAL
3. **Wave 3: the reconcile leg** - one wave - CRITICAL
4. **Wave 4: Z1 the surface sync** - one wave - CRITICAL
5. **Wave 5: Z5 then Z2, the map kept current and the review** - one wave - CRITICAL
6. **Wave 6: Z3 the fix commits** - one wave - CRITICAL
7. **Wave 7: Z4 the gates** - one wave - CRITICAL

**Total Critical Path**: 7 waves

**Parallel Opportunities**:
- In Wave 1, T001 the shared-key decision and T002 the cursor share the wave
- In Wave 2, T003 the cron starts, T004 the installer and T005 the checker share the wave
- In Wave 3, T006 the reconcile leg and T007 its tests and contracts share the wave
<!-- /ANCHOR:critical-path -->

---

<!-- ANCHOR:milestones -->
## L3: MILESTONES

| Milestone | Description | Success Criteria | Target |
|-----------|-------------|------------------|--------|
| M1 | Setup done | `Base: <sha>` is written in `implementation-summary.md` | W1 |
| M2 | The last build wave verified | REQ-003's check prints `1` | W3 |
| M3 | The tail done | S7 prints `RESULT: PASSED` and no acceptance row reads `Unmet` | W7 |
<!-- /ANCHOR:milestones -->

---

## L3: ARCHITECTURE DECISION RECORD

### ADR-001: A cursor stored only on a completed run

**Status**: Accepted

**Context**: A polling bot has no cursor on the cron trigger, so it cannot resume from its last watermark. The theme is more ways to start a run without a new actor.

**Decision**: A cron bot with `cursor: true` gets `SKILLED_BOT_CURSOR`, and its last `[CURSOR] <value>` line is stored only on a completed run. The polling bot queues nothing.

**Consequences**:
- A polling bot resumes from its last watermark, so two consecutive fires read different cursors (REQ-001).
- A run that does not complete stores no cursor, so the next fire starts from the last completed one.
- The polling bot queues nothing, so it starts no run of any bot, which 018's D3 bars.

**Alternatives Rejected**:
- None recorded in the 018 plan.

---
