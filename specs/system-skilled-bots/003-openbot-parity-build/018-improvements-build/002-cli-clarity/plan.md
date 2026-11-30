---
title: "Implementation Plan: Phase 2: cli-clarity"
description: "Built in three build waves on Vibe `deepseek-flash`: the runtime names one checker invariant and remembers the skilled tree, then the CLI carries the failed-read line, the teaching lines and the one `--json` error object, then the contracts follow."
trigger_phrases:
  - "cli clarity plan"
importance_tier: "normal"
contextType: "general"
packet_pointer: "system-skilled-bots/003-openbot-parity-build/018-improvements-build/002-cli-clarity"
last_updated_by: "018-plan-writer"
---
<!-- SPECKIT_TEMPLATE_SOURCE: plan-core | v2.4 -->
# Implementation Plan: Phase 2: cli-clarity

<!-- SPECKIT_LEVEL: 3 -->

---

<!-- ANCHOR:summary -->
## 1. SUMMARY

### Technical Context

| Aspect | Value |
|--------|-------|
| **Language/Stack** | TypeScript runtime under `.skilled/skills/system-skilled-bots/runtime` and the Node CLI `.skilled/bin/bots.cjs` |
| **Framework** | None: plain TypeScript modules and a Node CLI |
| **Storage** | Files under the bots state root, read by `routines`, `inbox`, `status` and `channel list` |
| **Testing** | vitest in the runtime, plus `npm run typecheck` |

### Overview
Refusals that name themselves and reach scripts, a tree the CLI remembers, and reads that tell failure from empty. The runtime names the one invariant a checker failure broke and reads `skilledTree` from `bots/config.json` after the flag, the CLI prints `bots: read failed: <what>` instead of an empty-state line and writes one JSON error object to stderr under `--json`, and each empty state gains one teaching line copied from the screen's pane copy.
<!-- /ANCHOR:summary -->

---

<!-- ANCHOR:quality-gates -->
## 2. QUALITY GATES

### Definition of Ready
- [x] Every unit in "Depends on" has merged into `system-skilled-bots`
- [x] The Measured Behavior checks in `spec.md` have been re-run on the merged code and still show the gap
- [x] `Base: <sha>` is written in `implementation-summary.md`

### Definition of Done
- [x] Each of IO-04, IO-05, IO-17, IO-09, IO-26 and IO-07 has a named test and the filtered run reports passing tests
- [x] The runtime test suite and the type check pass
- [x] Each write verb is refused `child-write-refused` inside a bot run marker
- [x] The manual testing playbook validator passes with 58 scenarios and no violation
- [x] One Fable medium review records a pass and no open failure
- [x] Strict validation passes and no acceptance row reads `Unmet`
- [x] The repository config module names the `skilledTree` key
- [x] Every acceptance row reads `Met`, or `Waived` against a decision record
<!-- /ANCHOR:quality-gates -->

---

<!-- ANCHOR:architecture -->
## 3. ARCHITECTURE

### Pattern
CLI over shared runtime

### Key Components
- **`.skilled/bin/bots.cjs`**: the CLI entry point. It prints `bots: <invariant>` for a named checker refusal, `bots: read failed: <what>` for a failed read, one teaching line per empty state, one JSON error object to stderr under `--json` and the four reads in the `bots ui` refusals (D1, D4, D5, D6, D7).
- **`.skilled/skills/system-skilled-bots/runtime/lib/installer.ts`**: names the one invariant a checker failure broke and checks the skilled tree that `bots.cjs` resolved from the flag, then the key, then today's resolution, with `skilled-tree-refused` and `runner-unresolved` details naming the path tried and the fix (D1, D2, D3).
- **`.skilled/skills/system-skilled-bots/runtime/lib/repo-config.ts`**: accepts `skilledTree` as an optional string in `bots/config.json` and refuses a non-string (D2).
- **`.skilled/skills/system-skilled-bots/runtime/lib/runner.ts`**: already exports the refusal taxonomy `REFUSAL_CAUSES` (`runner.ts:144`) the `--json` error class comes from, and changes only if IO-26 needs a cause it lacks (D6).
- **The runtime tests `installer`, `repo-config`, `cli-run`, `cli-channel`, `cli-ui` and the new `cli-json-error.vitest.ts`**: one named test per row, so each of REQ-001 to REQ-008 has a test whose top-level describe starts with its row id.
- **`specs/system-skilled-bots/003-openbot-parity-build/contracts/cli-json.md` and `refusals.md`**: hold the error object and the refusal details that name the path tried and the fix (REQ-009, D3).

### Data Flow
A verb reads `bots/config.json` through `repo-config.ts`, which accepts `skilledTree` as an optional string. `bots.cjs` resolves the tree from the flag, then the key, then today's resolution and passes it to `installer.ts`, and when the checker fails this bot's own `BOT.md` on exactly one invariant it returns that id as the reason, with `skilled-tree-refused` and `runner-unresolved` details naming the path tried and the fix. `bots.cjs` prints the reason, prints `bots: read failed: <what>` instead of an empty-state line when a state file is damaged, and adds one teaching line to each empty state. Under `--json` the refusal becomes one object on stderr whose class comes from the taxonomy `runner.ts` exports, and `contracts/cli-json.md` and `contracts/refusals.md` record both shapes.
<!-- /ANCHOR:architecture -->

---

<!-- ANCHOR:affected-surfaces -->
## FIX ADDENDUM: AFFECTED SURFACES

Use this section when `research_intent=fix_bug`, when planning from a deep-review FAIL/CONDITIONAL verdict, or when any finding touches security, path handling, env precedence, schema boundaries, persistence, public responses, or shared policy.

| Surface | Current Role | Action | Verification |
|---------|--------------|--------|--------------|
| `.skilled/skills/system-skilled-bots/runtime/lib/installer.ts` | Owns the checker refusal reason and the check of the skilled tree that `bots.cjs` resolves and passes in | update | REQ-001 and REQ-004: `vt installer.vitest.ts IO-04` and `vt installer.vitest.ts IO-05` each print `1` |
| `.skilled/skills/system-skilled-bots/runtime/lib/repo-config.ts` | Owns the `skilledTree` key and its type check | update | REQ-003: `vt repo-config.vitest.ts IO-05` prints `1` |
| `.skilled/skills/system-skilled-bots/runtime/lib/runner.ts` | Owns the refusal taxonomy the `--json` class comes from | update | REQ-007: `vt cli-json-error.vitest.ts IO-26` prints `1` |
| `.skilled/bin/bots.cjs` | Owns the printed line, the failed-read line, the teaching lines and the `--json` error object | update | REQ-002, REQ-005, REQ-006, REQ-007 and REQ-008 |
| The runtime tests `installer`, `repo-config`, `cli-run`, `cli-channel`, `cli-ui` and `cli-json-error` | Observe the printed line, the failed-read line, the teaching lines and the error object | update | REQ-001 to REQ-008 |
| `specs/system-skilled-bots/003-openbot-parity-build/contracts/cli-json.md` | Reads the error object shape | update | REQ-009: `rg -c -i '^## .*error object' specs/system-skilled-bots/003-openbot-parity-build/contracts/cli-json.md` prints `1` |
| `specs/system-skilled-bots/003-openbot-parity-build/contracts/refusals.md` | Reads the refusal details | update | D3: the details name the path tried and the fix |
| The Rust crate `.skilled/crates/bots-tui` | Shows the first stderr line of a failed `--json` read (`src/cli.rs:631`), which becomes the JSON error object | unchanged | No crate file is in this child's Files list |

Required inventories:
- Same-class producers: `rg -n 'checker-failed|routine-floor-15-minutes|skilled-tree-refused|runner-unresolved' .skilled/skills/system-skilled-bots/runtime/lib .skilled/bin/bots.cjs`.
- Consumers of changed symbols: `rg -n 'skilledTree|read failed|ui-unavailable|ui-not-built' .skilled/skills/system-skilled-bots/runtime .skilled/bin/bots.cjs specs/system-skilled-bots/003-openbot-parity-build/contracts --glob '*.ts' --glob '*.js' --glob '*.md'`.
- Matrix axes: the refusal source (one invariant, two or more, the floor case), the tree source (the flag, the key, today's resolution), the read outcome (a row, a damaged file) and the output mode (prose, `--json`). The required rows are REQ-001 to REQ-009.
- Algorithm invariant: a refusal names the path it tried and the fix, and a failed read never prints an empty-state line. The adversarial cases are a second bot's floor line in the same checkout, a non-string `skilledTree`, a flag that disagrees with the key and a damaged state file.
<!-- /ANCHOR:affected-surfaces -->

---

<!-- ANCHOR:phases -->
## 4. IMPLEMENTATION PHASES

Follow the ordered tasks in `tasks.md`. It owns the Setup, Implementation and Verification phase checkboxes and task state.

| Wave | Workers | Tasks | Verify |
|---|---|---|---|
| W1 | 2 | T001 `installer.ts` (IO-04, IO-05) and `repo-config.ts`, with tests. T002 `runner.ts` taxonomy check | REQ-001, REQ-003, REQ-004 |
| W2 | 3 | T003 `bots.cjs`, six sequential briefs. T004 `cli-run` and `cli-ui` tests. T005 `cli-channel` and `cli-json-error` tests | REQ-002, REQ-005 to REQ-008 |
| W3 | 2 | T006 `cli-json.md` and `refusals.md`. Z1 | REQ-009 |
| W4 to W6 | 1 | Z5, Z2, Z3, Z4 | Tail verifies |
<!-- /ANCHOR:phases -->

---

<!-- ANCHOR:testing -->
## 5. TESTING STRATEGY

| REQ | Test file | Test name | Proves |
|-----|-----------|-----------|--------|
| REQ-001 | `.skilled/skills/system-skilled-bots/runtime/tests/installer.vitest.ts` | `describe('IO-04 ...')` | One invariant names the refusal, two or more keep `checker-failed` |
| REQ-002 | `.skilled/skills/system-skilled-bots/runtime/tests/cli-run.vitest.ts` | `describe('IO-04 ...')` | The CLI line starts `bots: apps-unknown-server` and the exit code is unchanged |
| REQ-003 | `.skilled/skills/system-skilled-bots/runtime/tests/repo-config.vitest.ts` | `describe('IO-05 ...')` | The config accepts `skilledTree` and refuses a non-string |
| REQ-004 | `.skilled/skills/system-skilled-bots/runtime/tests/installer.vitest.ts` | `describe('IO-05 ...')` | The key resolves the primary tree from a linked worktree and the flag wins |
| REQ-005 | `.skilled/skills/system-skilled-bots/runtime/tests/cli-run.vitest.ts` | `describe('IO-17 ...')` | A damaged state file prints the failed-read line, not `bots: no routines` |
| REQ-006 | `.skilled/skills/system-skilled-bots/runtime/tests/cli-run.vitest.ts` and `.skilled/skills/system-skilled-bots/runtime/tests/cli-channel.vitest.ts` | `describe('IO-09 ...')` in both | Four empty states print a teaching line |
| REQ-007 | `.skilled/skills/system-skilled-bots/runtime/tests/cli-json-error.vitest.ts` | `describe('IO-26 ...')` | One parseable object whose `reason` equals the prose reason, with the same exit code |
| REQ-008 | `.skilled/skills/system-skilled-bots/runtime/tests/cli-ui.vitest.ts` | `describe('IO-07 ...')` | `bots ui` with no binary prints the build command and the four reads, and exits 4 |
| REQ-009 | `specs/system-skilled-bots/003-openbot-parity-build/contracts/cli-json.md` | No test: `rg -c -i '^## .*error object'` prints `1` | The contract holds the error object |

Whole-gate checks the goal names:

- `cd .skilled/skills/system-skilled-bots/runtime && npm test && npm run typecheck` exits 0.
- `bash -c 'for v in "run x" drain; do SKILLED_BOT_RUN_ID=x node .skilled/bin/bots.cjs $v 2>&1 | head -1; done' | rg -c '^bots: child-write-refused'` prints `2`.
- `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-bots` prints `PASS` with `scenarios=58` and `violations=0`.
- `rg -c '\| fable \| medium \| pass \|$' specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/002-cli-clarity/evidence/review.md` prints at least `1`, and `rg -c '\| fail \|$' specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/002-cli-clarity/evidence/review.md` prints nothing.
- `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/002-cli-clarity --strict` prints `RESULT: PASSED`, and `rg -c '\| Unmet \|' specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/002-cli-clarity/acceptance-criteria.md` prints nothing.
- `rg -c "'skilledTree'" .skilled/skills/system-skilled-bots/runtime/lib/repo-config.ts` prints at least `1`.
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:dependencies -->
## 6. DEPENDENCIES

| Dependency | Type | Status | Impact if Blocked |
|------------|------|--------|-------------------|
| 017 merged into `system-skilled-bots` | Internal | Green | This child cannot start, because W21 starts only after 017 has merged |
| 018.017 merged into `system-skilled-bots` | Internal | Yellow | The architecture map, which builds first and shows every connection this child adds. This child cannot start, because W21 starts only after 018.017 has merged |
| `npm` in `.skilled/skills/system-skilled-bots/runtime` | Internal | Green | The runtime tests and the type check cannot run |
| `node` for `.skilled/bin/bots.cjs` | Internal | Green | The CLI checks cannot run |

`cargo` is not needed: no crate file is in this child's Files list.
<!-- /ANCHOR:dependencies -->

---

<!-- ANCHOR:rollback -->
## 7. ROLLBACK PLAN

- **Trigger**: A REQ check that fails after merge, or a `--json` consumer that breaks on the new error object.
- **Procedure**: Revert this child's commits in reverse order. The revert is safe because the `--json` error object is additive under 018 D6 and `skilledTree` is optional, so an absent key keeps today's resolution. D1 leaves every exit code unchanged.
<!-- /ANCHOR:rollback -->

---

<!-- ANCHOR:phase-deps -->
## L2: PHASE DEPENDENCIES

```
017 merged ──► 018.017 (W19) ──► 018.002 (W21) ──► 018.004, 018.006, 018.007, 018.016
```

| Phase | Depends On | Blocks |
|-------|------------|--------|
| 017 merged | 016, which merged before it | 018.002 |
| 018.017 `017-architecture-map` | 017 merged, and 016.004 merged with its `design/interaction-spec.md` and `design/key-map.md` | Every other 018 child |
| 018.002 (this child) | 018.017 and 017 merged | 018.004, 018.006, 018.007, 018.018 and 018.019 |
<!-- /ANCHOR:phase-deps -->

---

<!-- ANCHOR:dependency-graph -->
## L3: DEPENDENCY GRAPH

```
W1 installer and repo-config
  │
  ▼
W2 bots.cjs and the CLI tests
  │
  ▼
W3 contracts and Z1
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
| Wave 1: `installer.ts` and `repo-config.ts` | 018.017 and 017 merged | The named checker refusal, the `skilledTree` key and the `runner.ts` taxonomy check | Wave 2 |
| Wave 2: `bots.cjs` and the CLI tests | Wave 1 | The printed reason, the failed-read line, the teaching lines, the `--json` error object and the `bots ui` fallback line | Wave 3 |
| Wave 3: the contracts and Z1 | Wave 2 | The `cli-json.md` and `refusals.md` pages, plus the surface sync | Z5 |
| Z5: the map kept current | Wave 3 | `ARCHITECTURE.md` and `assets/architecture-map.html` with this child's connections moved to built | Z2 |
| Z2: the Fable review | Z5 | `evidence/review.md` | Z3 |
| Z3: the fix commits | Z2 | One commit per finding, each with a test that fails when the fix is reverted | Z4 |
| Z4: the gates | Z3 | The acceptance rows, `implementation-summary.md` and the 018 map status | None |
<!-- /ANCHOR:dependency-graph -->

---

<!-- ANCHOR:critical-path -->
## L3: CRITICAL PATH

1. **W1: `installer.ts` and `repo-config.ts`** - one wave - CRITICAL
2. **W2: `bots.cjs` and the CLI tests** - one wave - CRITICAL
3. **W3: the contracts and Z1** - one wave - CRITICAL
4. **W4: Z5 then Z2, the map kept current and the Fable review** - one wave - CRITICAL
5. **W5: Z3, the fix commits** - one wave - CRITICAL
6. **W6: Z4, the gates** - one wave - CRITICAL

**Total Critical Path**: 6 waves

**Parallel Opportunities**:
- T001 and T002 share W1
- T003, T004 and T005 share W2
- T006 and Z1 share W3
<!-- /ANCHOR:critical-path -->

---

<!-- ANCHOR:milestones -->
## L3: MILESTONES

| Milestone | Description | Success Criteria | Target |
|-----------|-------------|------------------|--------|
| M1 | Setup done | `Base: <sha>` is written in `implementation-summary.md` | W1 |
| M2 | The last build wave verified | REQ-009: `rg -c -i '^## .*error object' specs/system-skilled-bots/003-openbot-parity-build/contracts/cli-json.md` prints `1` | W3 |
| M3 | The tail done | S7: `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/002-cli-clarity --strict` prints `RESULT: PASSED` and no acceptance row reads `Unmet` | W6 |
<!-- /ANCHOR:milestones -->

---

## L3: ARCHITECTURE DECISION RECORD

### ADR-001: One invariant names the checker refusal

**Status**: Accepted

**Context**: An operator whose bot fails the checker gets `checker-failed`, which names no invariant, so the refusal does not say what to fix. The floor case is already named and stays.

**Decision**: When the checker fails this bot's own `BOT.md` on exactly one invariant, that id is the refusal reason. Two or more keep `checker-failed`. Exit codes do not change. The floor case is already named and stays.

**Consequences**:
- A refusal names the one invariant to fix, so the operator reads the id rather than `checker-failed`.
- Two or more failing invariants keep `checker-failed`, so a run with several failures names no single invariant.
- Exit codes do not change, so no caller's exit-code check changes.

**Alternatives Considered**:
- None recorded in the 018 plan.

---
