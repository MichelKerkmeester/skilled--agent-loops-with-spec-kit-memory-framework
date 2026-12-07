---
title: "Implementation Plan: Phase 13: grants-and-skills"
description: "Built in three build waves and a three-wave tail on Vibe `deepseek-flash` at max, with the IO-31 decision record and the skill install first, the answer verb and the grant store second and the grant verbs, the numbered grant option and the contracts third."
trigger_phrases:
  - "grants and skills plan"
importance_tier: "normal"
contextType: "general"
packet_pointer: "system-skilled-bots/003-openbot-parity-build/018-improvements-build/013-grants-and-skills"
last_updated_by: "018-plan-writer"
---
<!-- SPECKIT_TEMPLATE_SOURCE: plan-core | v2.4 -->
# Implementation Plan: Phase 13: grants-and-skills

<!-- SPECKIT_LEVEL: 3 -->

---

<!-- ANCHOR:summary -->
## 1. SUMMARY

### Technical Context

| Aspect | Value |
|--------|-------|
| **Language/Stack** | TypeScript under `$RT`, the Node CLI `$B` and the Rust crate `$CR` |
| **Framework** | None named in the 018 plan |
| **Storage** | Files under the bots state root, which hold the grant store (D4) |
| **Testing** | vitest in `$RT` through the `vt` helper, and cargo in `$CR` through the `ct` helper |

### Overview
Approvals that stick: an approved skill lands as a skill, and the operator can give one bot a standing grant for one action kind that always expires. On approval `skill-proposal.ts` writes the draft to its skill folder, `skills.ts` reads it and an over-budget draft is refused by name (D1). A grant store under the state root covers one bot and one action kind for any target, every grant carries an expiry under a 24-hour cap, and `bots answer <item-id> <text> --scope always --expires <hours>` gives one while `bots grants list [--json]` and `bots grants revoke <grant-id>` read and revoke it (D3, D4).
<!-- /ANCHOR:summary -->

---

<!-- ANCHOR:quality-gates -->
## 2. QUALITY GATES

### Definition of Ready
- [ ] Every unit this child waits for by behaviour has merged into `system-skilled-bots`, and each file-order unit has merged before the task that writes its file
- [ ] The Measured Behavior checks in spec.md have been re-run on the merged code and still show the gap
- [ ] `Base: <sha>` is written in implementation-summary.md

### Definition of Done
- [ ] Every row of this phase has a named test that passes, and the decision record carries its `**Scope**` row
- [ ] The runtime test suite and the type check pass
- [ ] The screen crate's format check, lint and tests pass
- [ ] Each of the four write verbs is refused `child-write-refused` inside a bot run
- [ ] The manual testing playbook validates with 58 scenarios and no violation
- [ ] The phase review records a Fable medium pass and no open failure
- [ ] Strict validation passes and no acceptance row reads `Unmet`
- [ ] Every acceptance row reads `Met`, or `Waived` against a decision record
<!-- /ANCHOR:quality-gates -->

---

<!-- ANCHOR:architecture -->
## 3. ARCHITECTURE

### Pattern
Approval-owned install and grant

### Key Components
- **`$RT/lib/skill-proposal.ts`**: the draft is written to its skill folder and an over-budget draft is refused by name (D1)
- **`$RT/lib/skills.ts`**: the loader reads the installed skill within 16 KiB (REQ-001)
- **`$RT/lib/answer.ts`**: `--scope always --expires <hours>` gives a grant, and no grant exists without an expiry (D4, REQ-005)
- **`$RT/lib/approval-ladder.ts`**: a ladder rung reads the grant store, so a live grant stops the next item asking (D4, REQ-004)
- **`$RT/lib/needs-you.ts`**: the ladder rung reads the grant store before an item asks (D4)
- **`$RT/lib/runner.ts`**: asks the ladder before it writes a needs-you item, so a live grant stops the item asking (D4)
- **`$RT/lib/state-root.ts`**: a grant store under the state root (D4)
- **`$B`**: `bots grants list [--json]` and `bots grants revoke <grant-id>`, both refused inside a bot run (D4, REQ-007)
- **`$CR/src/keys.rs`**: the confirm mode of the grant row, with no letter key (D4, UI-30)
- **`$CR/src/state.rs`** and **`$CR/src/model.rs`**: the grant an item carries, its confirm line and the row a digit or `Enter` picks (UI-30)
- **`$CR/src/view/overlay.rs`**: the grant row and its confirm line, naming the kind, the bot and the expiry (D4, REQ-008, REQ-009)
- **`$CR/tests/answer_flow.rs`**: the crate tests for the grant row (REQ-008, REQ-009)
- **`$RT/tests/skill-proposal.vitest.ts`, `answer.vitest.ts` and `approval-ladder.vitest.ts`**: the row tests for REQ-001, REQ-002, REQ-004, REQ-005 and REQ-006
- **`$P/contracts/records.md`**: the grant record
- **`$P/contracts/refusals.md`**: `grant-expiry-required` and `grant-expiry-over-cap` (D4)
- **`$F/decision-record.md`**: the IO-31 decision record T001 writes from the recorded answer (D2, REQ-003)

### Data Flow
On approval `skill-proposal.ts` writes the draft to its skill folder and `skills.ts` reads it, while an over-budget draft is refused by name and writes nothing (D1). T001 writes the IO-31 decision record from the recorded answer, so the phase asks the operator nothing (D2). `bots answer <item-id> <text> --scope always --expires <hours>` writes a grant for one bot and one action kind under the state root, and `answer.ts` refuses a grant with no expiry or one over the 24-hour cap (D3, D4). The ladder rung in `approval-ladder.ts` and `needs-you.ts` reads the store so a live grant stops the next item asking, `bots grants list` and `bots grants revoke` read and revoke it, and the numbered grant option names the kind, the bot and the expiry (D4).
<!-- /ANCHOR:architecture -->

---

<!-- ANCHOR:affected-surfaces -->
## FIX ADDENDUM: AFFECTED SURFACES

| Surface | Current Role | Action | Verification |
|---------|--------------|--------|--------------|
| `$RT/lib/skill-proposal.ts` | Owns the draft write to its skill folder and the over-budget refusal (D1) | update | REQ-001 |
| `$RT/lib/skills.ts` | Owns the loader read within 16 KiB (D1) | update | REQ-001 |
| `$RT/lib/state-root.ts` | Owns the grant store under the state root (D4) | update | REQ-004 |
| `$RT/lib/answer.ts` | Owns `--scope always --expires <hours>` and the two expiry refusals (D4) | update | REQ-005 |
| `$RT/lib/approval-ladder.ts` and `$RT/lib/needs-you.ts` | Own the ladder rung that reads the grant store (D4) | update | REQ-004 |
| `$RT/lib/runner.ts` | Asks the ladder before it writes a needs-you item, so a live grant stops the item asking (D4) | update | REQ-004 |
| `$B` | Owns `bots grants list [--json]` and `bots grants revoke <grant-id>` and their refusal inside a bot run (D4) | update | REQ-007 |
| `$CR/src/keys.rs`, `$CR/src/state.rs`, `$CR/src/model.rs`, `$CR/src/cli.rs` and `$CR/src/view/overlay.rs` | Own the grant row and its confirm line (D4, UI-30) | update | REQ-008, REQ-009 |
| `$CR/tests/answer_flow.rs` | Reads the grant row (REQ-008, REQ-009) | update | REQ-008, REQ-009 |
| `$P/contracts/records.md` | Reads the grant record (D4) | update | REQ-006 |
| `$P/contracts/refusals.md` | Reads `grant-expiry-required` and `grant-expiry-over-cap` (D4) | update | REQ-005 |
| `$F/decision-record.md` | Reads the recorded answer, the scope, the cap and the defaults (D2, D3) | update | REQ-003 |

Required inventories:
- Same-class producers: `rg -n 'grant-expiry-required|grant-expiry-over-cap|--expires|grants list|grants revoke' $RT/lib/answer.ts $RT/lib/state-root.ts $RT/lib/approval-ladder.ts $RT/lib/needs-you.ts $RT/lib/runner.ts $B`.
- Consumers of changed symbols: `rg -n 'grant-expiry-required|grant-expiry-over-cap|grants list|grants revoke|--expires' $RT $B $CR/src $P/contracts --glob '*.ts' --glob '*.cjs' --glob '*.rs' --glob '*.md'`.
- Matrix axes: the expiry flag (absent, 1 hour or 25 hours), the grant state (live, expired or revoked), the run marker (set or unset) and the draft size (within 16 KiB or over). The rows are REQ-005 for the absent and the 25-hour expiry, REQ-004 for a live and an expired grant, REQ-006 for a revoked grant, REQ-007 for the run marker and REQ-002 for the over-budget draft. `rg -n 'grant-expiry-required|grant-expiry-over-cap|SKILLED_BOT_RUN_ID|16' $RT/lib/answer.ts $RT/lib/skill-proposal.ts $RT/tests/answer.vitest.ts $B`.
- Algorithm invariant: a grant exists only with an expiry of 1 to 24 hours for one bot and one action kind, and a refused draft writes nothing. The adversarial cases are `--scope always` with no `--expires`, `--expires 25`, a grant past its expiry, a revoked grant and a draft over 16 KiB. `rg -n 'grant-expiry-required|grant-expiry-over-cap|16' $RT/lib/answer.ts $RT/lib/skill-proposal.ts $RT/lib/approval-ladder.ts`.
<!-- /ANCHOR:affected-surfaces -->


---

<!-- ANCHOR:phases -->
## 4. IMPLEMENTATION PHASES

Follow the ordered tasks in `tasks.md`. It owns the Setup, Implementation and Verification phase checkboxes and task state.

| Wave | Workers | Tasks | Verify |
|---|---|---|---|
| W1 | 2 | T001 write the IO-31 decision record from Q040, with the `**Scope**` row, the cap and the defaults, asking nothing. T002 `skill-proposal.ts`, `skills.ts` and tests | REQ-001, REQ-002, REQ-003 |
| W2 | 2 | T003 `answer.ts` and `bots.cjs` (IO-29). T004 grant store in `state-root.ts` and the ladder rung in `approval-ladder.ts`, `needs-you.ts` and `runner.ts`, with tests | REQ-004 |
| W3 | 3 | T005 `--scope always --expires` and the grant verbs in `bots.cjs` and `answer.ts`, with tests. T006 the grant row of UI-30 with its confirm line, with crate tests. T007 contracts and Z1 | REQ-005 to REQ-009, S3 |
| W4 to W6 | 1 | Z5, Z2, Z3, Z4 | Tail verifies |
<!-- /ANCHOR:phases -->

---

<!-- ANCHOR:testing -->
## 5. TESTING STRATEGY

| REQ | Test file | Test name | Tool |
|-----|-----------|-----------|------|
| REQ-001 | `$RT/tests/skill-proposal.vitest.ts` | `IO-29 ...` | vitest |
| REQ-002 | `$RT/tests/skill-proposal.vitest.ts` | `IO-29 budget ...` | vitest |
| REQ-003 | `$F/decision-record.md` | the `**Scope**` row | `rg` |
| REQ-004 | `$RT/tests/approval-ladder.vitest.ts` | `IO-31 ...` | vitest |
| REQ-005 | `$RT/tests/answer.vitest.ts` | `IO-31 expiry ...` | vitest |
| REQ-006 | `$RT/tests/approval-ladder.vitest.ts` | `IO-31 revoke ...` | vitest |
| REQ-007 | `$B` | `grants list` and `grants revoke x` under `SKILLED_BOT_RUN_ID=x` | the CLI, through the goal's refusal loop |
| REQ-008 | `$CR/tests/answer_flow.rs` | `io_31_...` | cargo |
| REQ-009 | `$CR/tests/answer_flow.rs` | `ui_30_...` | cargo |

Each `vt` check prints `1` and `ct io_31_` and `ct ui_30_` each print at least `1`. The whole-gate checks the goal names:

- `for r in IO-29 IO-31 UI-30; do rg -q -e "describe\\('$r " -e "fn $(printf '%s' "$r" | tr 'A-Z-' 'a-z_')_" .skilled/skills/system-skilled-bots/runtime/tests .skilled/crates/bots-tui/tests .skilled/crates/bots-tui/src || echo "no test for $r"; done` prints nothing, and `cd .skilled/skills/system-skilled-bots/runtime && NO_COLOR=1 npx vitest run -t "^(IO-29|IO-31) " 2>&1 | rg -c 'Tests +[1-9][0-9]* passed'` prints `1`, and `rg -c -i '^\| \*\*Scope\*\* \|' specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/013-grants-and-skills/decision-record.md` prints `1`.
- `cd .skilled/skills/system-skilled-bots/runtime && npm test && npm run typecheck` exits 0.
- `cargo fmt --check --manifest-path .skilled/crates/bots-tui/Cargo.toml && cargo clippy --locked --manifest-path .skilled/crates/bots-tui/Cargo.toml --all-targets -- -D warnings && cargo test --locked --manifest-path .skilled/crates/bots-tui/Cargo.toml` exits 0.
- `bash -c 'for v in "run x" drain "grants list" "grants revoke x" "grants revoke" "answer x yes --scope always"; do SKILLED_BOT_RUN_ID=x node .skilled/bin/bots.cjs $v 2>&1 | head -1; done' | rg -c '^bots: child-write-refused'` prints `6`.
- `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-bots` prints `PASS` with `scenarios=58` and `violations=0`.
- `rg -c '\| fable \| medium \| pass \|$' specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/013-grants-and-skills/evidence/review.md` prints at least `1`, and `rg -c '\| fail \|$' specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/013-grants-and-skills/evidence/review.md` prints nothing.
- `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/013-grants-and-skills --strict` prints `RESULT: PASSED`, and `rg -c '\| Unmet \|' specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/013-grants-and-skills/acceptance-criteria.md` prints nothing.
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:dependencies -->
## 6. DEPENDENCIES

| Dependency | Type | Status | Impact if Blocked |
|------------|------|--------|-------------------|
| `018.001` `001-trust-gates` | Internal | Yellow | The approval overlay and its keys are not there, so the numbered grant option has no surface to join (D4) |
| `018.008` `008-record-provenance` | Internal | Yellow | The answer record's `surface` field is not there, so the grant answer has no record to sit beside (D4) |
| `018.009` `009-screen-commands` | Internal | Yellow | File order only, on the crate's `keys.rs`, `state.rs`, `cli.rs` and `view/overlay.rs`, and `.skilled/bin/bots.cjs`. This child's edits there wait for its merge, which parks T006 and the `bots.cjs` briefs of T003 and T005 |
| `018.012` `012-channel-messages` | Internal | Yellow | File order only, on `.skilled/bin/bots.cjs`, `contracts/records.md` and `contracts/refusals.md`. This child's edits there wait for its merge, which parks the `bots.cjs` briefs of T003 and T005, and T007 |
| `018.017` `017-architecture-map` | Internal | Yellow | The architecture map, which builds first and shows every connection this child adds |
| `016.004` `004-claude-code-ui-parity` | Internal | Green | The approved Claude Code parity key map and interaction spec, which this child's screen work follows. Met: 016.004 merged as `7abc37ddf0d`, and its key map reads Approved by an AUTO-DECISION the operator confirmed on 2026-11-30 ("Confirm as is") |
| `npm` in `$RT` | Internal | Green | The runtime tests and the type check cannot run |
| `cargo` in `$CR` | Internal | Green | The crate test for the numbered grant option cannot run, so REQ-008 has no proof |
<!-- /ANCHOR:dependencies -->

---

<!-- ANCHOR:rollback -->
## 7. ROLLBACK PLAN

- **Trigger**: A grant exists with no expiry or over the 24-hour cap, a live grant does not stop the next item asking, an over-budget draft is written or a grant verb writes inside a bot run.
- **Procedure**: Revert this child's commits in reverse order, newest first. The grant record in `records.md` is an additive JSON field under 018 D6, so a revert leaves `PAYLOAD_CONTRACT` at 1 and `schemaVersion` at `'2'`. Both grant verbs are refused inside a bot run and write nothing, so reverting them leaves no state behind. `decision-record.md` is a new file, so its revert deletes it. The numbered grant option is a new option, so its revert removes the option.
<!-- /ANCHOR:rollback -->

---


---

<!-- ANCHOR:phase-deps -->
## L2: PHASE DEPENDENCIES

```
018.017 ──┐
018.001 ──┤
018.008 ──┤
016.004 ──┤
018.009 ──┼──► 018.013 ──► 018.014 ──► 018.016
018.012 ──┘
```

| Phase | Depends On | Blocks |
|-------|------------|--------|
| 018.001 | 018.017, 017 merged and 016.004 approved | 018.003, 018.006, 018.007, 018.010, 018.013 and 018.018 |
| 018.008 | 018.017, 018.004 and 018.007 | 018.009, 018.010, 018.011, 018.012 and 018.013 |
| 018.009 | 018.017, 018.003, 018.007, 018.008 and 016.004 approved | 018.010, 018.013 and 018.019 |
| 018.012 | 018.017, 018.007, 018.008 and 018.011 | 018.013 and 018.018 |
| 018.013 | 018.017, 018.001, 018.008, 018.009, 018.012 and 016.004 approved | 018.014 and 018.018 |
| 018.014 | 018.017, 018.010, 018.011 and 018.013 | 018.018 |
| 018.016 | 018.001 to 018.015 and 018.017 to 018.019, each merged, and 017 | None |
<!-- /ANCHOR:phase-deps -->

---


---

<!-- ANCHOR:dependency-graph -->
## L3: DEPENDENCY GRAPH

```
┌──────────────┐     ┌──────────────┐     ┌──────────────┐
│      W1      │────►│      W2      │────►│      W3      │
│ record, skill│     │ answer, store│     │ verbs, option│
└──────────────┘     └──────────────┘     └──────┬───────┘
                                                 │
                                          ┌──────▼───────┐
                                          │  W4 to W6    │
                                          │ Z5 Z2 Z3 Z4  │
                                          └──────────────┘
```

### Dependency Matrix

| Component | Depends On | Produces | Blocks |
|-----------|------------|----------|--------|
| Wave 1 | None | The IO-31 decision record with its `**Scope**` row, `skill-proposal.ts`, `skills.ts` and their tests | Wave 2, Wave 3 |
| Wave 2 | Wave 1 | `answer.ts` and `bots.cjs` for IO-29, the grant store in `state-root.ts`, the ladder rung in `approval-ladder.ts`, `needs-you.ts` and `runner.ts` with their tests | Wave 3 |
| Wave 3 | Wave 2 | `--scope always --expires` and the grant verbs in `bots.cjs` and `answer.ts`, the numbered grant option in `keys.rs` and `view/overlay.rs` with a crate test, the contracts and Z1 | Wave 4 to 6 |
| Wave 4 to 6 | Wave 3 | Z5 the map kept current, Z2 review, Z3 fix commits, Z4 the gates and `implementation-summary.md` | None |
<!-- /ANCHOR:dependency-graph -->

---

<!-- ANCHOR:critical-path -->
## L3: CRITICAL PATH

1. **W1 the IO-31 decision record, `skill-proposal.ts` and `skills.ts`** - one wave - CRITICAL
2. **W2 `answer.ts`, the grant store and the ladder rung** - one wave - CRITICAL
3. **W3 the grant verbs, the numbered grant option and the contracts** - one wave - CRITICAL
4. **W4 to W6 the tail, Z5, Z2, Z3 and Z4** - three waves - CRITICAL

**Total Critical Path**: 6 waves

**Parallel Opportunities**:
- T001 and T002 share W1, at 2 workers
- T003 and T004 share W2, at 2 workers
- T005, T006 and T007 share W3, at 3 workers
<!-- /ANCHOR:critical-path -->

---

<!-- ANCHOR:milestones -->
## L3: MILESTONES

| Milestone | Description | Success Criteria | Target |
|-----------|-------------|------------------|--------|
| M1 | Setup done | `Base: <sha>` is written in `implementation-summary.md` | W1 |
| M2 | The last build wave verified | REQ-005 to REQ-009 print their expected output | W3 |
| M3 | The tail done | S7 prints `RESULT: PASSED` and no acceptance row reads `Unmet` | W4 to W6 |
<!-- /ANCHOR:milestones -->

---

## L3: ARCHITECTURE DECISION RECORD

### ADR-001: An approved draft lands as a skill

**Status**: Accepted

**Context**: An approved skill proposal does not land as a skill. The confirmed draft is not installed under the skills folder, nothing checks that it loads inside the byte budget, and the draft is seeded with a stub line instead of the run's steps. The theme is that approvals stick.

**Decision**: On approval the draft is written to its skill folder, the loader reads it, and an over-budget draft is refused by name. The draft body holds the run's recorded steps.

**Consequences**:
- The draft body holds the run's recorded steps, so a stub line is ruled out.
- An over-budget draft is refused by name and writes nothing, so a failed install leaves no partial skill file.
- The loader reads the installed skill within 16 KiB, so a draft over that budget never loads.

**Alternatives Rejected**:
- None recorded in the 018 plan.

---
