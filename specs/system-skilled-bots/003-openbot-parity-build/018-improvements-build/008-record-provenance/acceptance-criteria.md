---
title: "Acceptance Criteria: Phase 8: record-provenance"
description: "The criteria this packet must satisfy before it may be closed, each one met, waived by a decision record, or superseded by one."
trigger_phrases:
  - "record provenance acceptance criteria"
importance_tier: "important"
contextType: "implementation"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/003-openbot-parity-build/018-improvements-build/008-record-provenance"
    last_updated_at: "2026-12-01T03:00:00Z"
    last_updated_by: "018-008-unit-orchestrator"
    recent_action: "Marked every criterion met at the close"
    next_safe_action: "Re-review the round one fixes, then merge into system-skilled-bots"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "scaffold-008-record-provenance"
      parent_session_id: null
    completion_pct: 100
    open_questions: []
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: acceptance-criteria | v2.4 -->
# Acceptance Criteria: Phase 8: record-provenance

<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->

> This document decides whether the packet may close. A packet is closeable when
> every row below is `Met`, `Waived` or `Superseded`. A `Waived` or `Superseded`
> row MUST name an ADR that exists in `decision-record.md`.

---

<!-- ANCHOR:metadata -->
## 1. METADATA

**Packet:** `system-skilled-bots/003-openbot-parity-build/018-improvements-build/008-record-provenance`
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
F=$N/008-record-provenance
```

A Verification cell holds no shell pipe and no alternation group. Inside a table cell a pipe is written `\|`, and `rg` reads `\|` as a literal pipe. A check that needs a pipe sits in a labelled fence under the table.

| AC-ID | REQ | Given / When / Then | Verification | Status | Waiver |
|-------|-----|---------------------|--------------|--------|--------|
| AC-001 | REQ-001 | Given a chat answer and a terminal answer, When each is stored, Then they hold different `surface` values and the item read returns them | `vt answer.vitest.ts IO-14` prints `1` Observed at the close: `1`, pinned by `.skilled/skills/system-skilled-bots/runtime/tests/answer.vitest.ts:834` and, for the transports, `.skilled/skills/system-skilled-bots/runtime/tests/channel-conformance.vitest.ts:460` | Met | - |
| AC-002 | REQ-002 | Given stored run records, When `bots runs` runs, Then it prints one line per record, newest first | `vt run-history.vitest.ts IO-15` prints `1` Observed at the close: `1`, pinned by `.skilled/skills/system-skilled-bots/runtime/tests/run-history.vitest.ts:36` | Met | - |
| AC-003 | REQ-003 | Given an enqueue for a paused bot, When it is drained, Then `bots status` prints one quarantined request with reason `paused` | `vt status.vitest.ts WF-11` prints `1` Observed at the close: `1`, pinned by `.skilled/skills/system-skilled-bots/runtime/tests/status.vitest.ts:894`, with the grouping in `.skilled/skills/system-skilled-bots/runtime/tests/request-queue.vitest.ts:98` | Met | - |
| AC-004 | REQ-004 | Given a proposal raised by run R, When it is confirmed, Then the memory entry stores R | `vt memory.vitest.ts IO-22` prints `1` Observed at the close: `1`, pinned by `.skilled/skills/system-skilled-bots/runtime/tests/memory.vitest.ts:365` | Met | - |
| AC-005 | REQ-005 | Given a finished run, When its status row is read, Then the row prints its duration | `vt status.vitest.ts IO-23` prints `1` Observed at the close: `1`, pinned by `.skilled/skills/system-skilled-bots/runtime/tests/status.vitest.ts:858` | Met | - |
| AC-006 | REQ-006 | Given a run drained from `enqueue --event-id`, When its record is read, Then it shows the event key, and a `bots run` run shows null for both | `vt run-record.vitest.ts WF-14` prints `1` Observed at the close: `1`, pinned by `.skilled/skills/system-skilled-bots/runtime/tests/run-record.vitest.ts:258` | Met | - |
| AC-007 | REQ-007 | Given an identity with two rows, When `status --unregister` runs, Then it prints two | `vt status-index.vitest.ts IO-34` prints `1` Observed at the close: `1`, pinned by `.skilled/skills/system-skilled-bots/runtime/tests/status-index.vitest.ts:445`, with the CLI line at `.skilled/skills/system-skilled-bots/runtime/tests/status.vitest.ts:1006` | Met | - |
| AC-008 | REQ-008 | Given a bot run marker, When `runs` runs inside it, Then it is not refused | V-008 below prints nothing Observed at the close: nothing (rg exit 1), because `runs` is absent from the verb set at `.skilled/bin/bots.cjs:235`, pinned by `.skilled/skills/system-skilled-bots/runtime/tests/run-history.vitest.ts:166` | Met | - |
| AC-009 | REQ: Gate | Given the rows of this phase, When their tests run, Then each row has a named test and every one passes | V-S1 below prints `1` and no `no test for` line Observed at the close: no `no test for` line, and the filtered run printed `1` (8 files and 48 tests passed), with the seven describe blocks starting at `.skilled/skills/system-skilled-bots/runtime/tests/answer.vitest.ts:834` | Met | - |
| AC-010 | REQ: Gate | Given the runtime, When its whole test suite and type check run, Then both pass | `cd $RT && npm test && npm run typecheck` exits 0 Observed at the close through `suite-lock.sh`: 61 files and 1080 tests passed, `npm_exit=0`. `npm run typecheck` exit 0, the scripts at `.skilled/skills/system-skilled-bots/runtime/package.json:11` and `.skilled/skills/system-skilled-bots/runtime/package.json:12` | Met | - |
| AC-011 | REQ: Gate | Given a bot run marker, When each write verb runs inside it, Then each is refused `child-write-refused` | V-S4 below prints `2` Observed at the close: `2`, from the verb set at `.skilled/bin/bots.cjs:235` | Met | - |
| AC-012 | REQ: Gate | Given the manual testing playbook, When its validator runs, Then it passes with 58 scenarios and no violation | `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-bots` prints `PASS` with `scenarios=58` and `violations=0` Observed at the close: `PASS package=system-skilled-bots tier=FAIL_CLOSED scenarios=58 ... violations=0 warnings=0`, exit 0, for the index at `.skilled/skills/system-skilled-bots/manual-testing-playbook/manual-testing-playbook.md:14` | Met | - |
| AC-013 | REQ: Gate | Given the phase diff, When one Fable medium review reads it, or under Q049 one Opus high review, Then it records a pass and no open failure | V-S6 below prints at least `1`, and `rg -c '\| fail \|$' $F/evidence/review.md` prints nothing Observed at the close: V-S6 prints `17` and the fail count prints nothing, rows `evidence/review.md:9` to `evidence/review.md:26`. The pre-review rows read `fable \| medium` and the round one rows `opus \| high` under Q049. Row r1-6 reads `deferred`, ruled to the coordinator | Met | - |
| AC-014 | REQ: Gate | Given this folder, When strict validation runs, Then it passes and no acceptance row reads `Unmet` | `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $F --strict` prints `RESULT: PASSED`, and `rg -c '\| Unmet \|' $F/acceptance-criteria.md` prints nothing Observed at the close: `RESULT: PASSED` with 0 errors and 0 warnings, and the `Unmet` count prints nothing over the rows from `specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/008-record-provenance/acceptance-criteria.md:67` | Met | - |

Every row check and regression gate passed at the close, and each row's Verification cell records what was observed.

**V-008.** Checks that `runs` is not refused inside a bot run, and prints nothing.

```bash
SKILLED_BOT_RUN_ID=x node $B runs 2>&1 | head -1 | rg -c -e 'unknown verb' -e 'child-write-refused'
```

**V-S1.** Checks that each row of this phase has a named test and that every one passes, and prints `1` with no `no test for` line.

```bash
rows_tested IO-14 IO-15 WF-11 IO-22 IO-23 WF-14 IO-34; (cd $RT && NO_COLOR=1 npx vitest run -t "^(IO-14|IO-15|WF-11|IO-22|IO-23|WF-14|IO-34) " 2>&1 | rg -c 'Tests +[1-9][0-9]* passed')
```

**V-S4.** Checks that each write verb is refused inside a bot run, and prints `2`.

```bash
bash -c 'for v in "run x" drain; do SKILLED_BOT_RUN_ID=x node .skilled/bin/bots.cjs $v 2>&1 | head -1; done' | rg -c '^bots: child-write-refused'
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

Every row reads `Met` with the evidence observed at the close. Round one on Opus high under Q049 returned 1 P1 and 6 P2. Five were fixed here with their rows in `evidence/review.md`, and the coordinator took the routing finding to the integration branch. The re-review of the round one fixes is still to come.
<!-- /ANCHOR:closure -->
