---
title: "Acceptance Criteria: Phase 6: declared-workflows"
description: "The criteria this packet must satisfy before it may be closed, each one met, waived by a decision record, or superseded by one."
trigger_phrases:
  - "declared workflows acceptance criteria"
importance_tier: "important"
contextType: "implementation"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/003-openbot-parity-build/018-improvements-build/006-declared-workflows"
    last_updated_at: "2026-11-30T22:30:00Z"
    last_updated_by: "018-006-unit-orchestrator"
    recent_action: "Marked every criterion met at the close"
    next_safe_action: "The merge"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "scaffold-006-declared-workflows"
      parent_session_id: null
    completion_pct: 100
    open_questions: []
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: acceptance-criteria | v2.4 -->
# Acceptance Criteria: Phase 6: declared-workflows

<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->

> This document decides whether the packet may close. A packet is closeable when
> every row below is `Met`, `Waived` or `Superseded`. A `Waived` or `Superseded`
> row MUST name an ADR that exists in `decision-record.md`.

---

<!-- ANCHOR:metadata -->
## 1. METADATA

**Packet:** `system-skilled-bots/003-openbot-parity-build/018-improvements-build/006-declared-workflows`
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
F=$N/006-declared-workflows
```

A Verification cell holds no shell pipe and no alternation group. Inside a table cell a pipe is written `\|`, and `rg` reads `\|` as a literal pipe. A check that needs a pipe sits in a labelled fence under the table.

| AC-ID | REQ | Given / When / Then | Verification | Status | Waiver |
|-------|-----|---------------------|--------------|--------|--------|
| AC-001 | REQ-001 | Given a valid workflow file and a malformed one, When `bots workflow check` runs on each, Then it exits 0 on the valid file and 1 on the malformed one | `vt workflow.vitest.ts WF-03` prints `1` Observed at the close: `1`, pinned by `.skilled/skills/system-skilled-bots/runtime/tests/workflow.vitest.ts:147` and `.skilled/skills/system-skilled-bots/runtime/tests/workflow.vitest.ts:176` | Met | - |
| AC-002 | REQ-002 | Given a two-step fixture whose second step names a precheck its bot does not declare, When `bots workflow check` runs, Then it exits 1 with `workflow.step-precheck-mismatch` and exits 0 once the precheck is declared | `vt workflow.vitest.ts WF-05` prints `1` Observed at the close: `1`, pinned by `.skilled/skills/system-skilled-bots/runtime/tests/workflow.vitest.ts:213` and `.skilled/skills/system-skilled-bots/runtime/tests/workflow.vitest.ts:256` | Met | - |
| AC-003 | REQ-003 | Given a two-step workflow, When the second bot runs with a failing precheck, Then it records `precheck-failed` and starts no run | `vt workflow.vitest.ts "WF-05 precheck gate"` prints `1` Observed at the close: `1`, pinned by `.skilled/skills/system-skilled-bots/runtime/tests/workflow.vitest.ts:264` | Met | - |
| AC-004 | REQ-004 | Given a ClickUp `taskStatusUpdated` event start on `history_items.0.after.status`, When it is parsed, Then it parses and an unknown source is refused by name | `vt definition.vitest.ts WF-07` prints `1` and `vt routine.vitest.ts WF-07` prints `1` Observed at the close: `1` and `1`, pinned by `.skilled/skills/system-skilled-bots/runtime/tests/definition.vitest.ts:255` and `.skilled/skills/system-skilled-bots/runtime/tests/routine.vitest.ts:98` | Met | - |
| AC-005 | REQ-005 | Given a workflow step naming a missing bot, When the definition checker runs, Then it prints a `FAIL` line with `workflow.step-bot-unknown` and exits 1 | `vt bot-check.vitest.ts WF-08` prints `1` Observed at the close: `1`, pinned by `.skilled/skills/system-skilled-bots/runtime/tests/bot-check.vitest.ts:320` | Met | - |
| AC-006 | REQ-006 | Given the seven hard `workflow.*` ids, When the fixtures are listed, Then each id has a fixture | V-006 below prints at least `7` Observed at the close: V-006 prints `8`, the seven defect fixtures and `workflow-clean`, pinned by `.skilled/skills/system-skilled-bots/runtime/tests/bot-check.vitest.ts:149` and `.skilled/skills/system-skilled-bots/runtime/tests/bot-check.vitest.ts:344` | Met | - |
| AC-007 | REQ-007 | Given the doctor presentation, When it is read, Then it has a workflow section | `rg -c -F 'bots workflow check' .skilled/commands/doctor/assets/doctor-bots-presentation.txt` prints at least `1` Observed at the close: `2`, at `.skilled/commands/doctor/assets/doctor-bots-presentation.txt:62` and `:99` | Met | - |
| AC-008 | REQ-008 | Given a bot run marker, When `bots workflow check` runs inside it, Then the read verb stays open | V-008 below prints nothing Observed at the close: nothing printed. The verb returns before the child refusals at `.skilled/bin/bots.cjs:2160`, pinned by `.skilled/skills/system-skilled-bots/runtime/tests/workflow.vitest.ts:169` | Met | - |
| AC-009 | REQ: Gate | Given the rows of this phase, When their tests run, Then each row has a named test and every one passes | V-S1 below prints `1` and no `no test for` line Observed at the close: `1` and no `no test for` line, with 4 files and 33 tests passed. Rows at `.skilled/skills/system-skilled-bots/runtime/tests/workflow.vitest.ts:55`, `.skilled/skills/system-skilled-bots/runtime/tests/workflow.vitest.ts:202`, `.skilled/skills/system-skilled-bots/runtime/tests/definition.vitest.ts:255` and `.skilled/skills/system-skilled-bots/runtime/tests/bot-check.vitest.ts:311` | Met | - |
| AC-010 | REQ: Gate | Given the runtime, When its whole test suite and type check run, Then both pass | `cd $RT && npm test && npm run typecheck` exits 0 Observed at the close: the locked suite ran 60 files and 949 tests with exit 0, and the type check exited 0, on the tree committed as `7573ad2ebd2` | Met | - |
| AC-011 | REQ: Gate | Given a bot run marker, When each write verb runs inside it, Then each is refused `child-write-refused` | V-S4 below prints `2` Observed at the close: `2` | Met | - |
| AC-012 | REQ: Gate | Given the manual testing playbook, When its validator runs, Then it passes with 58 scenarios and no violation | `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-bots` prints `PASS` with `scenarios=58` and `violations=0` Observed at the close: `PASS package=system-skilled-bots tier=FAIL_CLOSED scenarios=58` with `violations=0` | Met | - |
| AC-013 | REQ: Gate | Given the phase diff, When one Fable medium review reads it, Then it records a pass and no open failure | `rg -c '\| fable \| medium \| pass \|$' $F/evidence/review.md` prints at least `1`, and `rg -c '\| fail \|$' $F/evidence/review.md` prints nothing Observed at the close: the first prints `20` and the second nothing, at `specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/006-declared-workflows/evidence/review.md:7` to `:26`, the last row being round two's | Met | - |
| AC-014 | REQ: Gate | Given this folder, When strict validation runs, Then it passes and no acceptance row reads `Unmet` | `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $F --strict` prints `RESULT: PASSED`, and `rg -c '\| Unmet \|' $F/acceptance-criteria.md` prints nothing Observed at the close: `RESULT: PASSED` with 0 errors and 0 warnings, and the `Unmet` count prints nothing | Met | - |

The row checks fail today, because each names code, a test or an evidence file the build has not written yet. The regression gates pass today and must still pass: the full runtime suite, the type check, the crate gate where this child has one, the playbook validator, and any child-write loop that holds only verbs that exist today.

**V-006.** Lists the workflow defect fixtures and counts them, and prints at least `7`.

```bash
ls -d $SK/scripts/fixtures/workflow-*/ | rg -c .
```

**V-008.** Runs the read verb inside a bot run and counts both a refusal and an unknown-verb line, and prints nothing.

```bash
SKILLED_BOT_RUN_ID=x node $B workflow check 2>&1 | rg -c 'child-write-refused'; SKILLED_BOT_RUN_ID=x node $B workflow check 2>&1 | head -1 | rg -c '^bots: unknown verb: workflow'
```

**V-S1.** Checks that each of the four rows has a named test and that the filtered suite passes, and prints `1` with no `no test for` line.

```bash
rows_tested WF-05 WF-07 WF-03 WF-08; (cd $RT && NO_COLOR=1 npx vitest run -t "^(WF-05|WF-07|WF-03|WF-08) " 2>&1 | rg -c 'Tests +[1-9][0-9]* passed')
```

**V-S4.** Runs each write verb inside a bot run and counts the refusals, and prints `2`.

```bash
bash -c 'for v in "run x" drain; do SKILLED_BOT_RUN_ID=x node .skilled/bin/bots.cjs $v 2>&1 | head -1; done' | rg -c '^bots: child-write-refused'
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

Every row reads `Met` with the evidence observed at the close. The narrow r2 re-review adds its row to `evidence/review.md`.
<!-- /ANCHOR:closure -->
