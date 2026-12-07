---
title: "Acceptance Criteria: Phase 4: routine-clock"
description: "The criteria this packet must satisfy before it may be closed, each one met, waived by a decision record, or superseded by one."
trigger_phrases:
  - "routine clock acceptance criteria"
importance_tier: "important"
contextType: "implementation"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/003-openbot-parity-build/018-improvements-build/004-routine-clock"
    last_updated_at: "2026-11-30T22:10:00Z"
    last_updated_by: "018-004-unit-orchestrator"
    recent_action: "Marked every criterion met at the close"
    next_safe_action: "Merge into system-skilled-bots"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "scaffold-004-routine-clock"
      parent_session_id: null
    completion_pct: 100
    open_questions: []
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: acceptance-criteria | v2.4 -->
# Acceptance Criteria: Phase 4: routine-clock

<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->

> This document decides whether the packet may close. A packet is closeable when
> every row below is `Met`, `Waived` or `Superseded`. A `Waived` or `Superseded`
> row MUST name an ADR that exists in `decision-record.md`.

---

<!-- ANCHOR:metadata -->
## 1. METADATA

**Packet:** `system-skilled-bots/003-openbot-parity-build/018-improvements-build/004-routine-clock`
**Level:** 3
**Status:** Complete
**Date:** 2026-11-29
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:criteria -->
## 2. CRITERIA

One row per criterion. `AC-ID` is stable once written: supersede a criterion, never renumber it. A new row takes the highest AC-ID plus one.

Every command runs from the repository root and needs no tty. Paste this block once, then run any Verification cell as written:

```bash
P=specs/system-skilled-bots/003-openbot-parity-build; N=$P/018-improvements-build
SK=.skilled/skills/system-skilled-bots; RT=$SK/runtime; CR=.skilled/crates/bots-tui; B=.skilled/bin/bots.cjs
vt() { (cd "$RT" && NO_COLOR=1 npx vitest run "tests/$1" -t "^$2 " 2>&1 | rg -c 'Tests +[1-9][0-9]* passed'); }
ct() { out=$(cargo test --locked --manifest-path "$CR/Cargo.toml" "$1" 2>&1) && printf '%s\n' "$out" | rg -c 'test result: ok\. [1-9][0-9]* passed'; }
rows_tested() { for r in "$@"; do rg -q -e "describe\\('$r " -e "fn $(printf '%s' "$r" | tr 'A-Z-' 'a-z_')_" "$RT/tests" "$CR/tests" "$CR/src" || echo "no test for $r"; done; }
F=$N/004-routine-clock
```

A Verification cell holds no shell pipe and no alternation group. Inside a table cell a pipe is written `\|`, and `rg` reads `\|` as a literal pipe. A check that needs a pipe sits in a labelled fence under the table.

| AC-ID | REQ | Given / When / Then | Verification | Status | Waiver |
|-------|-----|---------------------|--------------|--------|--------|
| AC-001 | REQ-001 | Given a routine with an `onFailure` target, When three runs fail, Then exactly one failure entry is queued | `vt delivery.vitest.ts IO-03` prints `1` Observed at the close: `1`, pinned by `.skilled/skills/system-skilled-bots/runtime/tests/delivery.vitest.ts:89`, with the queued chat notice at `.skilled/skills/system-skilled-bots/runtime/tests/delivery.vitest.ts:169` and the uncertain send right after it | Met | - |
| AC-002 | REQ-002 | Given one fire, When the state file is read, Then it holds the last run, and a skipped slot reads as missed without a run | `vt routine-state.vitest.ts IO-11` prints `1` Observed at the close: `1`, pinned by `.skilled/skills/system-skilled-bots/runtime/tests/routine-state.vitest.ts:377` | Met | - |
| AC-003 | REQ-003 | Given a routine, When `bots routines --json` runs, Then it prints a parseable `nextFireAt` later than now and the last run id | `vt cli-run.vitest.ts IO-11` prints `1` Observed at the close: `1`, pinned by `.skilled/skills/system-skilled-bots/runtime/tests/cli-run.vitest.ts:443`, with the partial last run read as null at `.skilled/skills/system-skilled-bots/runtime/tests/cli-run.vitest.ts:512` | Met | - |
| AC-004 | REQ-004 | Given the Routines tab, When it draws a routine, Then it shows next fire and last run | `ct io_11_` prints at least `1` Observed at the close: `1`, pinned by `.skilled/crates/bots-tui/tests/panes.rs:362` and `.skilled/crates/bots-tui/tests/panes.rs:386` | Met | - |
| AC-005 | REQ-005 | Given a routine with a `what`, When the text row prints, Then it prints `what` | `vt cli-run.vitest.ts IO-08` prints `1` Observed at the close: `1`, pinned by `.skilled/skills/system-skilled-bots/runtime/tests/cli-run.vitest.ts:528` | Met | - |
| AC-006 | REQ-006 | Given the schedule `0 9 * * 1-5`, When its preview runs, Then it prints five weekday slots at 09:00 with the zone, exits 0 and touches no launchd | `vt cron-translator.vitest.ts IO-18` prints `1` and `vt cli-run.vitest.ts IO-18` prints `1` Observed at the close: `1` and `1`, pinned by `.skilled/skills/system-skilled-bots/runtime/tests/cron-translator.vitest.ts:143` and `.skilled/skills/system-skilled-bots/runtime/tests/cli-run.vitest.ts:567` | Met | - |
| AC-007 | REQ-007 | Given a threshold of three, When the third failure arrives, Then the routine fatigues, and the question names the dominant reason | `vt routine-state.vitest.ts IO-21` prints `1` and `vt repo-config.vitest.ts IO-21` prints `1` Observed at the close: `1` and `1`, pinned by `.skilled/skills/system-skilled-bots/runtime/tests/routine-state.vitest.ts:525`, with the tie at `.skilled/skills/system-skilled-bots/runtime/tests/routine-state.vitest.ts:544`, and `.skilled/skills/system-skilled-bots/runtime/tests/repo-config.vitest.ts:158` | Met | - |
| AC-008 | REQ-008 | Given a twenty-bot repository, When one call runs, Then it lists the records folder once | `vt routine-state.vitest.ts IO-24` prints `1` Observed at the close: `1`, pinned by `.skilled/skills/system-skilled-bots/runtime/tests/routine-state.vitest.ts:597` | Met | - |
| AC-009 | Gate | Given the rows of this phase, When their tests run, Then each row has a named test and every one passes | V-S1 below prints `1` and no `no test for` line Observed at the close: no `no test for` line and `1`, the filtered run reporting 50 passed and 949 skipped of 999, recorded at `implementation-summary.md:141` | Met | - |
| AC-010 | Gate | Given the runtime, When its whole test suite and type check run, Then both pass | `cd $RT && npm test && npm run typecheck` exits 0 Observed at the close: `suite-lock.sh` `npm test` reports `Test Files 60 passed (60)` and `Tests 999 passed (999)`, exit 0, and `npm run typecheck` exits 0, recorded at `implementation-summary.md:140` | Met | - |
| AC-011 | Gate | Given the screen crate, When format, lint and tests run, Then all three pass | `cargo fmt --check --manifest-path $CR/Cargo.toml && cargo clippy --locked --manifest-path $CR/Cargo.toml --all-targets -- -D warnings && cargo test --locked --manifest-path $CR/Cargo.toml` exits 0 Observed at the close: `cargo fmt --check` and `cargo clippy` exit 0, and `suite-lock.sh` `cargo test --locked` exits 0 with 10 `test result: ok` lines, recorded at `implementation-summary.md:140` | Met | - |
| AC-012 | Gate | Given a bot run marker, When each write verb runs inside it, Then each is refused `child-write-refused` | V-S4 below prints `3` Observed at the close: `3`, and `schedule` stays in `CHILD_REFUSED_VERBS` at `.skilled/bin/bots.cjs:228`, pinned by `.skilled/skills/system-skilled-bots/runtime/tests/cli-run.vitest.ts:800` | Met | - |
| AC-013 | Gate | Given the manual testing playbook, When its validator runs, Then it passes with 58 scenarios and no violation | `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-bots` prints `PASS` with `scenarios=58` and `violations=0` Observed at the close: `PASS package=system-skilled-bots` with `scenarios=58` and `violations=0`, exit 0, recorded at `implementation-summary.md:140` | Met | - |
| AC-014 | Gate | Given the phase diff, When one Fable medium review reads it, or under Q049 one Opus high review, Then it records a pass and no open failure | V-S6 below prints at least `1`, and `rg -c '\| fail \|$' $F/evidence/review.md` prints nothing Observed at the close: V-S6 prints `19` and the fail count prints nothing, rows `evidence/review.md:7` to `evidence/review.md:25`. The pre-review rows read `fable \| medium` and the round one and round two rows `opus \| high` under Q049 | Met | - |
| AC-015 | Gate | Given this folder, When strict validation runs, Then it passes and no acceptance row reads `Unmet` | `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $F --strict` prints `RESULT: PASSED`, and `rg -c '\| Unmet \|' $F/acceptance-criteria.md` prints nothing Observed at the close: `RESULT: PASSED` with 0 errors and 0 warnings, and the `Unmet` count prints nothing, recorded at `implementation-summary.md:124` | Met | - |

The row checks fail today, because each names code, a test or an evidence file the build has not written yet. The regression gates pass today and must still pass: the full runtime suite, the type check, the crate gate where this child has one, the playbook validator, and any child-write loop that holds only verbs that exist today.

**V-S1.** Checks that each of the six rows has a named test and that the filtered vitest run passes, and prints `1` with no `no test for` line.

```bash
rows_tested IO-03 IO-11 IO-08 IO-18 IO-21 IO-24; (cd $RT && NO_COLOR=1 npx vitest run -t "^(IO-03|IO-11|IO-08|IO-18|IO-21|IO-24) " 2>&1 | rg -c 'Tests +[1-9][0-9]* passed')
```

**V-S4.** Checks that each of the three write verbs is refused inside a bot run marker, and prints `3`.

```bash
bash -c 'for v in "run x" drain "schedule preview x"; do SKILLED_BOT_RUN_ID=x node .skilled/bin/bots.cjs $v 2>&1 | head -1; done' | rg -c '^bots: child-write-refused'
```

**V-S6.** Checks that `evidence/review.md` holds at least one pass row from a Fable medium review or, under operator decision Q049, an Opus high review, and prints at least `1`.

```bash
rg -c '\| (fable \| medium|opus \| high) \| pass \|$' $F/evidence/review.md
```

### Status values

| Value | Meaning |
|-------|---------|
| `Met` | Verified. The Verification cell names evidence that was actually observed. |
| `Unmet` | Not yet satisfied. Blocks closure. |
| `Waived` | Deliberately not pursued. Requires an ADR in the Waiver cell. |
| `Superseded` | Replaced by a different criterion or decision. Requires an ADR in the Waiver cell. |

### Waiver cell

Write `-` when the row is `Met` or `Unmet`. Write `ADR-NNN` when the row is
`Waived` or `Superseded`, naming a decision record that exists in
`decision-record.md`. A waiver naming an ADR that is not there fails validation:
the point of a waiver is that someone recorded the reasoning, so an unbacked
waiver is treated as an unmet criterion rather than as a pass.
<!-- /ANCHOR:criteria -->

---

<!-- ANCHOR:closure -->
## 3. CLOSURE STATEMENT

**Closeable:** Yes

Every row reads `Met` with the evidence observed at the close. The narrow round two re-review on Opus high passed with 1 P2, fixed in `14e291702ae`, and its row is in `evidence/review.md`.
<!-- /ANCHOR:closure -->
