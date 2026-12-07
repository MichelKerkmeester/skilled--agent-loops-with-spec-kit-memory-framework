---
title: "Implementation Plan: Phase 10: event-intake"
description: "Built in three build waves and a four-wave tail on Vibe `deepseek-flash`, at most four workers at once: W1 records the adapter table from the three signing docs and GitHub's redelivery doc, W2 lands the adapters, the listener, the fixtures and tests and the prune with its config key, W3 the CLI verb and the `intake` job, the recipe and the contracts, then Z1, Z5 and Z2 to Z4 sync, keep the map current, review and close."
trigger_phrases:
  - "event intake plan"
importance_tier: "normal"
contextType: "general"
packet_pointer: "system-skilled-bots/003-openbot-parity-build/018-improvements-build/010-event-intake"
last_updated_by: "018-plan-writer"
---
<!-- SPECKIT_TEMPLATE_SOURCE: plan-core | v2.4 -->
# Implementation Plan: Phase 10: event-intake

<!-- SPECKIT_LEVEL: 3 -->

---

<!-- ANCHOR:summary -->
## 1. SUMMARY

### Technical Context

| Aspect | Value |
|--------|-------|
| **Language/Stack** | TypeScript in `.skilled/skills/system-skilled-bots/runtime/lib`, the Node CLI `.skilled/bin/bots.cjs` and the skill asset `.skilled/skills/system-skilled-bots/assets/recipes/clickup-code-review/` |
| **Framework** | vitest for the runtime |
| **Storage** | Files under the bots state root: the seen markers the prune reads (D9) |
| **Testing** | vitest in `.skilled/skills/system-skilled-bots/runtime/tests` |

### Overview
The front half of an event-driven run: an operator-side loopback listener that verifies, dedupes, filters and enqueues. The listener binds 127.0.0.1 only, and one adapter row per provider checks the signature over raw bytes and a signed timestamp where the provider sends one. The seen marker is ClickUp's replay defence, because its event name and id come from the signed body. GitHub's seen marker stops an honest redelivery and nothing more, and Linear's signed timestamp bounds its replay window (D4). The intake is never a bot, so `intake` joins `CHILD_REFUSED_VERBS` and a duplicate, a filtered event or a paused bot is answered 2xx.
<!-- /ANCHOR:summary -->

---

<!-- ANCHOR:quality-gates -->
## 2. QUALITY GATES

### Definition of Ready
- [ ] Every unit this child waits for by behaviour has merged into `system-skilled-bots`, and each file-order unit has merged before the task that writes its file
- [ ] The Measured Behavior checks in `spec.md` have been re-run on the merged code and still show the gap
- [ ] `Base: <sha>` is written in `implementation-summary.md`

### Definition of Done
- [ ] Each of WF-09 and WF-18 has a named test and the filtered runtime run reports passing tests
- [ ] The runtime test suite and the type check pass
- [ ] Each of the three write verbs is refused `child-write-refused` inside a bot run marker
- [ ] The manual testing playbook validator passes with 58 scenarios and no violation
- [ ] One Fable medium review records a pass and no open failure
- [ ] Strict validation passes and no acceptance row reads `Unmet`
- [ ] The intake module binds loopback and never every interface
- [ ] Every acceptance row reads `Met`, or `Waived` against a decision record
<!-- /ANCHOR:quality-gates -->

---

<!-- ANCHOR:architecture -->
## 3. ARCHITECTURE

### Pattern
Loopback listener with adapter table

### Key Components
- **`.skilled/skills/system-skilled-bots/runtime/lib/event-intake.ts`**: the loopback listener, whose `GET /healthz` answers 200 (D1, D8).
- **`.skilled/skills/system-skilled-bots/runtime/lib/event-adapters.ts`**: one adapter row per provider, with event name, event id, signature header, signed timestamp with tolerance and body limit (D3).
- **`.skilled/skills/system-skilled-bots/runtime/tests/event-intake.vitest.ts` and its fixtures**: the WF-09 tests, REQ-001 to REQ-004 and REQ-008.
- **`.skilled/skills/system-skilled-bots/runtime/lib/request-record.ts`**: the event key and the seen marker (D5).
- **`.skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts`**: a prune removes only markers of sources that sign a timestamp (D9).
- **`.skilled/skills/system-skilled-bots/runtime/lib/repo-config.ts`**: `retention.seenMarkerDays` (D9).
- **`.skilled/skills/system-skilled-bots/runtime/lib/plist-render.ts`**: `bots schedule install intake` reuses 007's kept-alive job (D8).
- **`.skilled/skills/system-skilled-bots/runtime/lib/installer.ts`**: resolves the `intake` job id and writes its kept-alive job (D8).
- **`.skilled/skills/system-skilled-bots/runtime/lib/label.ts`**: The `intake` label kind `parseLabel` accepts (D8).
- **`.skilled/skills/system-skilled-bots/runtime/lib/state-root.ts`**: the seen markers live under the state root (D9).
- **`.skilled/bin/bots.cjs`**: `intake` joins `CHILD_REFUSED_VERBS`, and the bar is checked before the verb's own argument checks (D2).
- **`.skilled/skills/system-skilled-bots/runtime/lib/README.md`**: quotes the new modules and the verb.
- **`.skilled/skills/system-skilled-bots/assets/recipes/clickup-code-review/`**: the worked-case recipe (REQ-007).
- **`.skilled/skills/system-skilled-bots/runtime/tests/request-queue.vitest.ts`**: the WF-18 prune test (REQ-006).
- **`.skilled/skills/system-skilled-bots/runtime/tests/repo-config.vitest.ts`**: the `retention.seenMarkerDays` key (D9).
- **`specs/system-skilled-bots/003-openbot-parity-build/contracts/records.md`**: the event key and the seen marker (D5).
- **`specs/system-skilled-bots/003-openbot-parity-build/contracts/cli-json.md`**: the 2xx answers for a duplicate, a filtered event and a paused bot (D6).
- **`specs/system-skilled-bots/003-openbot-parity-build/contracts/refusals.md`**: `intake-timestamp-stale` (REQ-002).

### Data Flow
An event arrives on the loopback listener in `event-intake.ts`, which binds 127.0.0.1 only (D1) and answers `GET /healthz` with 200 (D8). `event-adapters.ts` supplies the provider row, so the signature is checked over raw bytes and a signed timestamp is checked against its tolerance, 60 seconds for Linear (D3, D4). `request-record.ts` builds the domain-event key, `<webhook_id>:<history_item_id>` for ClickUp, and the seen marker is ClickUp's replay defence, since GitHub's and Linear's delivery id and event name are unsigned headers (D5, D4). A duplicate, a filtered event or a paused bot is answered 2xx and starts nothing (D6), prompt text goes through `renderEventFields` and the untrusted label (D7) and a prune removes only markers of sources that sign a timestamp, older than `retention.seenMarkerDays` (D9).
<!-- /ANCHOR:architecture -->

---

<!-- ANCHOR:affected-surfaces -->
## FIX ADDENDUM: AFFECTED SURFACES

Use this section when `research_intent=fix_bug`, when planning from a deep-review FAIL/CONDITIONAL verdict, or when any finding touches security, path handling, env precedence, schema boundaries, persistence, public responses, or shared policy.

| Surface | Current Role | Action | Verification |
|---------|--------------|--------|--------------|
| `.skilled/skills/system-skilled-bots/runtime/lib/event-intake.ts` | Producer: owns the loopback listener and `GET /healthz` | update | REQ-001 to REQ-004: `vt event-intake.vitest.ts "WF-09 clickup"` prints `1` |
| `.skilled/skills/system-skilled-bots/runtime/lib/event-adapters.ts` | Producer: owns the one adapter row per provider | update | REQ-003: `vt event-intake.vitest.ts "WF-09 github"` prints `1` |
| `.skilled/skills/system-skilled-bots/runtime/lib/request-record.ts` | Producer: owns the event key and the seen marker | update | REQ-001: `vt event-intake.vitest.ts "WF-09 clickup"` prints `1` |
| `.skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts` | Producer: owns the prune | update | REQ-006: `vt request-queue.vitest.ts WF-18` prints `1` |
| `.skilled/skills/system-skilled-bots/runtime/lib/repo-config.ts` | Producer: owns `retention.seenMarkerDays` | update | REQ-006: `vt request-queue.vitest.ts WF-18` prints `1` |
| `.skilled/skills/system-skilled-bots/runtime/lib/state-root.ts` | Producer: owns where the seen markers live | update | REQ-006: `vt request-queue.vitest.ts WF-18` prints `1` |
| `.skilled/skills/system-skilled-bots/runtime/lib/plist-render.ts` | Producer: renders the kept-alive job that `installer.ts` resolves and writes for `bots schedule install intake` | update | D8: no REQ row covers the job, it reuses 007's kept-alive job |
| `.skilled/skills/system-skilled-bots/runtime/lib/installer.ts` | Producer: resolves the `intake` job id and writes its kept-alive job | update | D8: no REQ row covers the job, it reuses 007's kept-alive job |
| `.skilled/skills/system-skilled-bots/runtime/lib/label.ts` | Producer: owns the `intake` label kind `parseLabel` accepts | update | D8: no REQ row covers the job, it reuses 007's kept-alive job |
| `.skilled/bin/bots.cjs` | Producer: owns `intake` in `CHILD_REFUSED_VERBS` | update | REQ-005: V-005 in `acceptance-criteria.md` prints `3` |
| `.skilled/skills/system-skilled-bots/assets/recipes/clickup-code-review/` | Producer: the worked-case recipe | update | REQ-007: `vt recipe-gate.vitest.ts WF-13` prints `1`, `ls -d $SK/assets/recipes/clickup-code-review` exits 0 and V-007 in `acceptance-criteria.md` prints `6` |
| `.skilled/skills/system-skilled-bots/runtime/tests/event-intake.vitest.ts` and its fixtures | Consumer: observe the listener answers | update | REQ-001 to REQ-004, REQ-008 |
| `.skilled/skills/system-skilled-bots/runtime/tests/request-queue.vitest.ts` | Consumer: observes the prune | update | REQ-006 |
| `.skilled/skills/system-skilled-bots/runtime/tests/repo-config.vitest.ts` | Consumer: observes the `retention.seenMarkerDays` key | update | REQ-006 |
| `specs/system-skilled-bots/003-openbot-parity-build/contracts/records.md` | Consumer: documents the event key and the seen marker | update | REQ-001 and REQ-006 |
| `specs/system-skilled-bots/003-openbot-parity-build/contracts/cli-json.md` | Consumer: documents the 2xx answers for a duplicate, a filtered event and a paused bot | update | REQ-004 |
| `specs/system-skilled-bots/003-openbot-parity-build/contracts/refusals.md` | Consumer: documents `intake-timestamp-stale` | update | REQ-002 |
| `.skilled/skills/system-skilled-bots/runtime/lib/README.md` | Consumer: quotes the new modules and the verb | update | REQ-005 and REQ-007 |

Required inventories:
- Same-class producers: `rg -n 'CHILD_REFUSED_VERBS|seenMarker|eventKey|renderEventFields|127\.0\.0\.1' .skilled/skills/system-skilled-bots/runtime/lib .skilled/bin/bots.cjs`.
- Consumers of changed symbols: `rg -n 'seenMarkerDays|eventKey|intake-timestamp-stale|renderEventFields' .skilled/skills/system-skilled-bots/runtime/tests specs/system-skilled-bots/003-openbot-parity-build/contracts --glob '*.ts' --glob '*.md'`.
- Matrix axes: the provider (ClickUp, GitHub and Linear), the signature (right, wrong), the signed timestamp (fresh, ten minutes old), the body (within the limit, oversized), the bot state (running, paused or disabled) and the marker source (signs a timestamp, signs none). The required rows are REQ-001 to REQ-008.
- Algorithm invariant: the listener binds 127.0.0.1 only (D1), the signature is checked over raw bytes (D3) and a prune removes only markers of sources that sign a timestamp (D9). The adversarial cases are a replayed ClickUp event, a Linear event stamped ten minutes ago, an oversized body and a public bind.
<!-- /ANCHOR:affected-surfaces -->

---

<!-- ANCHOR:phases -->
## 4. IMPLEMENTATION PHASES

Follow the ordered tasks in `tasks.md`. It owns the Setup, Implementation and Verification phase checkboxes and task state.

| Wave | Workers | Tasks | Verify |
|---|---|---|---|
| W1 | 1 | T001 read the three signing docs and GitHub's redelivery doc, and record the adapter table in `decision-record.md` | T001's verify prints `3` |
| W2 | 4 | T002 `event-adapters.ts`. T003 `event-intake.ts`. T004 fixtures and tests. T005 `request-queue.ts` prune and `repo-config.ts` key | REQ-001 to REQ-004, REQ-006, REQ-008 |
| W3 | 3 | T006 `bots.cjs` verb and the `intake` job. T007 the recipe. T008 contracts and `lib/README.md` | REQ-005, REQ-007 |
| W4 to W7 | 1 | Z1, Z5, Z2, Z3, Z4 | Tail verifies |
<!-- /ANCHOR:phases -->

---

<!-- ANCHOR:testing -->
## 5. TESTING STRATEGY

| REQ | Test file | Test name | Check |
|-----|-----------|-----------|-------|
| REQ-001 | `.skilled/skills/system-skilled-bots/runtime/tests/event-intake.vitest.ts` | A top-level `describe('WF-09 clickup ...')` | `vt event-intake.vitest.ts "WF-09 clickup"` prints `1` |
| REQ-002 | `.skilled/skills/system-skilled-bots/runtime/tests/event-intake.vitest.ts` | A top-level `describe('WF-09 linear ...')` | `vt event-intake.vitest.ts "WF-09 linear"` prints `1` |
| REQ-003 | `.skilled/skills/system-skilled-bots/runtime/tests/event-intake.vitest.ts` | A top-level `describe('WF-09 github ...')` | `vt event-intake.vitest.ts "WF-09 github"` prints `1` |
| REQ-004 | `.skilled/skills/system-skilled-bots/runtime/tests/event-intake.vitest.ts` | A top-level `describe('WF-09 paused ...')` | `vt event-intake.vitest.ts "WF-09 paused"` prints `1` |
| REQ-005 | No test file: the check is the CLI refusal | No test name | V-005 in `acceptance-criteria.md` prints `3` |
| REQ-006 | `.skilled/skills/system-skilled-bots/runtime/tests/request-queue.vitest.ts` | A top-level `describe('WF-18 ...')` | `vt request-queue.vitest.ts WF-18` prints `1` |
| REQ-007 | `.skilled/skills/system-skilled-bots/runtime/tests/recipe-gate.vitest.ts` | A top-level `describe('WF-13 ...')` | `vt recipe-gate.vitest.ts WF-13` prints `1`, `ls -d $SK/assets/recipes/clickup-code-review` exits 0 and V-007 in `acceptance-criteria.md` prints `6` |

Whole-gate checks the goal names:

- `for r in WF-09 WF-18; do rg -q -e "describe\\('$r " -e "fn $(printf '%s' "$r" | tr 'A-Z-' 'a-z_')_" .skilled/skills/system-skilled-bots/runtime/tests .skilled/crates/bots-tui/tests .skilled/crates/bots-tui/src || echo "no test for $r"; done` prints nothing, and `cd .skilled/skills/system-skilled-bots/runtime && NO_COLOR=1 npx vitest run -t "^(WF-09|WF-18) " 2>&1 | rg -c 'Tests +[1-9][0-9]* passed'` prints `1`.
- `cd .skilled/skills/system-skilled-bots/runtime && npm test && npm run typecheck` exits 0.
- `bash -c 'for v in "run x" drain "intake listen clickup" "intake listen" "intake listen --bogus"; do SKILLED_BOT_RUN_ID=x node .skilled/bin/bots.cjs $v 2>&1 | head -1; done' | rg -c '^bots: child-write-refused'` prints `5`.
- `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-bots` prints `PASS` with `scenarios=58` and `violations=0`.
- `rg -c '\| fable \| medium \| pass \|$' specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/010-event-intake/evidence/review.md` prints at least `1`, and `rg -c '\| fail \|$' specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/010-event-intake/evidence/review.md` prints nothing.
- `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/010-event-intake --strict` prints `RESULT: PASSED`, and `rg -c '\| Unmet \|' specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/010-event-intake/acceptance-criteria.md` prints nothing.
- `rg -c "127\.0\.0\.1" .skilled/skills/system-skilled-bots/runtime/lib/event-intake.ts` prints at least `1`, and `rg -c "0\.0\.0\.0" .skilled/skills/system-skilled-bots/runtime/lib/event-intake.ts` prints nothing.
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:dependencies -->
## 6. DEPENDENCIES

Each unit merges into `system-skilled-bots` before W27, in file order.

| Dependency | Type | Status | Impact if Blocked |
|------------|------|--------|-------------------|
| 018.017 | Internal | Yellow | The architecture map, which builds first and shows every connection this child adds |
| 018.001 | Internal | Yellow | Supplies `renderEventFields` in `request-record.ts` as the only path an event field takes and the untrusted label that D7 routes prompt text through, so the intake cannot label an event field without it |
| 018.006 | Internal | Yellow | Supplies the event start fields in `request-record.ts` and the `event` trigger kind in `definition.ts`, so the intake has no declared event to filter and enqueue against |
| 018.007 | Internal | Yellow | Supplies the kept-alive job that `bots schedule install intake` reuses (D8), so the intake has no job to install |
| 018.008 | Internal | Yellow | Supplies the run record's `workflow` and `request.eventKey` fields, so the event key this child builds has no field to land in |
| 018.009 | Internal | Yellow | File order only, on `.skilled/bin/bots.cjs` and `contracts/cli-json.md`. This child's edits there wait for its merge, which parks the `bots.cjs` brief of T006 and T008 |
| `npm` in `.skilled/skills/system-skilled-bots/runtime` | External | Green | The runtime tests and the type check cannot run |
<!-- /ANCHOR:dependencies -->

---

<!-- ANCHOR:rollback -->
## 7. ROLLBACK PLAN

- **Trigger**: A REQ check that fails after merge, a listener that answers on an interface other than loopback, or an event that starts a bot the filter should have held.
- **Procedure**: Revert this child's commits in reverse order, newest first, so the contracts, the recipe and `lib/README.md` come back before the runtime modules they describe. The revert is safe because `intake` is a refused verb that writes nothing (D2), so no run is left half-started, and the seen markers and `retention.seenMarkerDays` are additive under 018 D6, which keeps `PAYLOAD_CONTRACT` at 1 and `schemaVersion` at `'2'`, with the key defaulting to null so a reverted config still reads. `event-intake.ts` and `event-adapters.ts` are new files, so removing them leaves no caller behind once the verb is reverted with them.
<!-- /ANCHOR:rollback -->

---

<!-- ANCHOR:phase-deps -->
## L2: PHASE DEPENDENCIES

```
018.017 ──┐
018.001 ──┤
018.006 ──┤
018.007 ──┼──► 018.010 ──► 018.011, 018.014, 018.016
018.008 ──┤
018.009 ──┘
```

| Phase | Depends On | Blocks |
|-------|------------|--------|
| 018.001 | 018.017, 017 merged and 016.004 approved | 018.003, 018.006, 018.007, 018.010, 018.013 and 018.018 |
| 018.006 | 018.017, 018.001, 018.002 and 018.005 | 018.004, 018.010, 018.011 and 018.019 |
| 018.007 | 018.017, 018.001, 018.002 and 018.004 | 018.008, 018.009, 018.010, 018.012 and 018.018 |
| 018.008 | 018.017, 018.004 and 018.007 | 018.009, 018.010, 018.011, 018.012 and 018.013 |
| 018.009 | 018.017, 018.007, 018.008 and 016.004 approved | 018.010, 018.013 and 018.019 |
| 018.010 (this child) | 018.017, 018.001, 018.006, 018.007, 018.008 and 018.009 | 018.011 and 018.014 |
<!-- /ANCHOR:phase-deps -->

---

<!-- ANCHOR:dependency-graph -->
## L3: DEPENDENCY GRAPH

```
┌────┐   ┌────┐   ┌────────────────────┐   ┌────┐   ┌───────┐   ┌────┐   ┌────┐
│ W1 │──►│ W2 │──►│ W3                 │──►│ Z1 │──►│ Z5 Z2 │──►│ Z3 │──►│ Z4 │
└────┘   └────┘   └────────────────────┘   └────┘   └───────┘   └────┘   └────┘
```

### Dependency Matrix

| Component | Depends On | Produces | Blocks |
|-----------|------------|----------|--------|
| Wave 1: T001 | 018.017, 018.001, 018.006, 018.007, 018.008 and 018.009 merged | The adapter table in `decision-record.md` | Wave 2 |
| Wave 2: T002 to T005 | Wave 1 | `event-adapters.ts`, `event-intake.ts`, the fixtures and tests, the prune and `retention.seenMarkerDays` | Wave 3 |
| Wave 3: T006 to T008 | Wave 2 | The `bots.cjs` verb and the `intake` job, the recipe, the contracts and `lib/README.md` | Z1 |
| Z1: the surface sync | Wave 3 | The edited catalog, playbook, reference and contract pages | Z5 |
| Z5: the map kept current | Z1 | `ARCHITECTURE.md` and `assets/architecture-map.html` with this child's connections moved to built | Z2 |
| Z2: the Fable review | Z5 | `evidence/review.md` | Z3 |
| Z3: the fix commits | Z2 | One commit per finding, each with a test that fails when the fix is reverted | Z4 |
| Z4: the gates | Z3 | The acceptance rows, `implementation-summary.md` and the 018 map status | None |
<!-- /ANCHOR:dependency-graph -->

---

<!-- ANCHOR:critical-path -->
## L3: CRITICAL PATH

1. **W1: the adapter table from the three signing docs and GitHub's redelivery doc** - one wave - CRITICAL
2. **W2: the adapters, the listener, the fixtures and tests and the prune with its config key** - one wave - CRITICAL
3. **W3: the CLI verb and the `intake` job, the recipe and the contracts** - one wave - CRITICAL
4. **Z1: the surface sync** - one wave - CRITICAL
5. **Z5 then Z2: the map kept current and the Fable review** - one wave - CRITICAL
6. **Z3: the fix commits** - one wave - CRITICAL
7. **Z4: the gates** - one wave - CRITICAL

**Total Critical Path**: 7 waves

**Parallel Opportunities**:
- T002, T003, T004 and T005 share W2
- T006, T007 and T008 share W3
<!-- /ANCHOR:critical-path -->

---

<!-- ANCHOR:milestones -->
## L3: MILESTONES

| Milestone | Description | Success Criteria | Target |
|-----------|-------------|------------------|--------|
| M1 | Setup done | `Base: <sha>` is written in `implementation-summary.md` | W1 |
| M2 | The last build wave verified | REQ-005 and REQ-007: V-005 in `acceptance-criteria.md` prints `3`, `vt recipe-gate.vitest.ts WF-13` prints `1`, `ls -d $SK/assets/recipes/clickup-code-review` exits 0 and V-007 there prints `6` | W3 |
| M3 | The tail done | S7: `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/010-event-intake --strict` prints `RESULT: PASSED` and no acceptance row reads `Unmet` | W7 |
<!-- /ANCHOR:milestones -->

---

## L3: ARCHITECTURE DECISION RECORD

### ADR-001: A loopback-only listener

**Status**: Accepted

**Context**: An operator has no way to turn a ClickUp, GitHub or Linear event into a bot run, and nothing verifies a provider signature over raw bytes. The theme is the front half of an event-driven run: an operator-side loopback listener that verifies, dedupes, filters and enqueues.

**Decision**: The listener binds 127.0.0.1 only. A public bind is out.

**Consequences**:
- The listener answers on loopback only, so no event arrives from another host (REQ-001 to REQ-004)
- Rules out a public bind, so the module never binds every interface, which the gate check proves: `rg -c "0\.0\.0\.0" .skilled/skills/system-skilled-bots/runtime/lib/event-intake.ts` prints nothing

**Alternatives Considered**:
- None recorded in the 018 plan.

---
