---
title: "Acceptance Criteria: Phase 10: event-intake"
description: "The criteria this packet must satisfy before it may be closed, each one met, waived by a decision record, or superseded by one."
trigger_phrases:
  - "event intake acceptance criteria"
importance_tier: "important"
contextType: "implementation"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/003-openbot-parity-build/018-improvements-build/010-event-intake"
    last_updated_at: "2026-11-29T18:41:05Z"
    last_updated_by: "018-plan-writer"
    recent_action: "Authored the acceptance criteria for this packet"
    next_safe_action: "Meet, waive or supersede the open criteria"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "scaffold-010-event-intake"
      parent_session_id: null
    completion_pct: 100
    open_questions: []
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: acceptance-criteria | v2.4 -->
# Acceptance Criteria: Phase 10: event-intake

<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->

> This document decides whether the packet may close. A packet is closeable when
> every row below is `Met`, `Waived` or `Superseded`. A `Waived` or `Superseded`
> row MUST name an ADR that exists in `decision-record.md`.

---

<!-- ANCHOR:metadata -->
## 1. METADATA

**Packet:** `system-skilled-bots/003-openbot-parity-build/018-improvements-build/010-event-intake`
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
F=$N/010-event-intake
```

A Verification cell holds no shell pipe and no alternation group. Inside a table cell a pipe is written `\|`, and `rg` reads `\|` as a literal pipe. A check that needs a pipe sits in a labelled fence under the table.

| AC-ID | REQ | Given / When / Then | Verification | Status | Waiver |
|-------|-----|---------------------|--------------|--------|--------|
| AC-001 | REQ-001 | Given a signed ClickUp fixture, When it is posted twice, Then it yields one request and one duplicate, and a wrong signature yields none | `vt event-intake.vitest.ts "WF-09 clickup"` prints `1` Observed at the close: prints `1`, `.skilled/skills/system-skilled-bots/runtime/tests/event-intake.vitest.ts:187` and `.skilled/skills/system-skilled-bots/runtime/tests/event-intake.vitest.ts:212` | Met | - |
| AC-002 | REQ-002 | Given a correctly signed Linear fixture stamped ten minutes ago, When it is posted, Then it is refused `intake-timestamp-stale` | `vt event-intake.vitest.ts "WF-09 linear"` prints `1` Observed at the close: prints `1`, `.skilled/skills/system-skilled-bots/runtime/tests/event-intake.vitest.ts:280` and `.skilled/skills/system-skilled-bots/runtime/tests/event-intake.vitest.ts:294` | Met | - |
| AC-003 | REQ-003 | Given a GitHub fixture, When it is posted, Then it verifies over raw bytes, and an oversized body is refused | `vt event-intake.vitest.ts "WF-09 github"` prints `1` Observed at the close: prints `1`, `.skilled/skills/system-skilled-bots/runtime/tests/event-intake.vitest.ts:351` and `.skilled/skills/system-skilled-bots/runtime/tests/event-intake.vitest.ts:371` | Met | - |
| AC-004 | REQ-004 | Given an event for a paused bot, When it is posted, Then it is answered 2xx and starts nothing | `vt event-intake.vitest.ts "WF-09 paused"` prints `1` Observed at the close: prints `1`, `.skilled/skills/system-skilled-bots/runtime/tests/event-intake.vitest.ts:399` and `.skilled/skills/system-skilled-bots/runtime/tests/event-intake.vitest.ts:410` | Met | - |
| AC-005 | REQ-005 | Given a bot run marker, When the intake verb runs inside it, Then it is refused `child-write-refused` | V-005 below prints `3` Observed at the close: prints `3`, `.skilled/bin/bots.cjs:1747` and `.skilled/bin/bots.cjs:2707` | Met | - |
| AC-006 | REQ-006 | Given a prune, When it has run, Then a ClickUp event older than the retention age is still a duplicate, and a Linear marker older than it is gone | `vt request-queue.vitest.ts WF-18` prints `1` Observed at the close: prints `1`, `.skilled/skills/system-skilled-bots/runtime/tests/request-queue.vitest.ts:160` | Met | - |
| AC-007 | REQ-007 | Given the worked-case recipe, When the recipe gate runs, Then it passes | `vt recipe-gate.vitest.ts WF-13` prints `1`, `ls -d $SK/assets/recipes/clickup-code-review` exits 0, and V-007 below prints `6` Observed at the close: prints `1`, the ls exits 0 and V-007 prints `6`, `.skilled/skills/system-skilled-bots/runtime/tests/recipe-gate.vitest.ts:40` | Met | - |
| AC-008 | Gate | Given the intake module, When it is searched, Then it binds loopback and never every interface | `rg -c "127\.0\.0\.1" $RT/lib/event-intake.ts` prints at least `1`, and `rg -c "0\.0\.0\.0" $RT/lib/event-intake.ts` prints nothing Observed at the close: prints `2` and nothing, `.skilled/skills/system-skilled-bots/runtime/lib/event-intake.ts:40` and `.skilled/skills/system-skilled-bots/runtime/lib/event-intake.ts:414` | Met | - |
| AC-009 | Gate | Given the rows of this phase, When their tests run, Then each row has a named test and every one passes | V-S1 below prints `1` and no `no test for` line Observed at the close: prints `1` and no `no test for` line, `.skilled/skills/system-skilled-bots/runtime/tests/event-intake.vitest.ts:186` and `.skilled/skills/system-skilled-bots/runtime/tests/request-queue.vitest.ts:160` | Met | - |
| AC-010 | Gate | Given the runtime, When its whole test suite and type check run, Then both pass | `cd $RT && npm test && npm run typecheck` exits 0 Observed at the close: exit 0 through `suite-lock.sh` at `a951160350e`, 66 files and 1206 tests passed, and the type check exits 0. After the per-install port, exit 0 at `c6b15144a8d` with 66 files and 1212 tests. After the round two fixes, exit 0 at `4816bbce270` with 66 files and 1215 tests, and the type check exits 0, `specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/010-event-intake/implementation-summary.md:256` | Met | - |
| AC-011 | Gate | Given a bot run marker, When each write verb runs inside it, Then each is refused `child-write-refused` | V-S4 below prints `5` Observed at the close: prints `5`, `.skilled/bin/bots.cjs:257` | Met | - |
| AC-012 | Gate | Given the manual testing playbook, When its validator runs, Then it passes with 58 scenarios and no violation | `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-bots` prints `PASS` with `scenarios=58` and `violations=0` Observed at the close, after the per-install port and after the round two fixes: exit 0, `PASS` with `scenarios=58` and `violations=0`, `specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/010-event-intake/implementation-summary.md:258` | Met | - |
| AC-013 | Gate | Given the phase diff, When one Fable medium review reads it, Then it records a pass and no open failure | `rg -c '\| fable \| medium \| pass \|$' $F/evidence/review.md` prints at least `1`, and `rg -c '\| fail \|$' $F/evidence/review.md` prints nothing Observed at the close, after the per-install port and after the round two fixes: prints `20` and nothing, `specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/010-event-intake/evidence/review.md:30` | Met | - |
| AC-014 | Gate | Given this folder, When strict validation runs, Then it passes and no acceptance row reads `Unmet` | `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $F --strict` prints `RESULT: PASSED`, and `rg -c '\| Unmet \|' $F/acceptance-criteria.md` prints nothing Observed at the close: `RESULT: PASSED` with 0 warnings and no `Unmet` row, `specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/010-event-intake/acceptance-criteria.md:80` | Met | - |
| AC-015 | REQ-008 | Given a planted signing secret, When the listener starts and its job is installed, Then the value appears in no plist, argv or captured line | `vt event-intake.vitest.ts "WF-09 secret"` prints `1` Observed at the close: prints `1`, `.skilled/skills/system-skilled-bots/runtime/tests/event-intake.vitest.ts:423` and `.skilled/skills/system-skilled-bots/runtime/tests/event-intake.vitest.ts:582` | Met | - |

The row checks fail today, because each names code, a test or an evidence file the build has not written yet. The regression gates pass today and must still pass: the full runtime suite, the type check, the crate gate where this child has one, the playbook validator, and any child-write loop that holds only verbs that exist today.

**V-005.** Checks that the intake verb is refused inside a bot run before its own argument checks, in three shapes, and prints `3`.

```bash
bash -c 'for v in "intake listen clickup" "intake listen" "intake listen --bogus"; do SKILLED_BOT_RUN_ID=x node .skilled/bin/bots.cjs $v 2>&1 | head -1; done' | rg -c '^bots: child-write-refused'
```

**V-007.** Checks that the gallery holds six recipe folders once the worked case is added, and prints `6`.

```bash
ls -d $SK/assets/recipes/*/ | rg -c .
```

**V-S1.** Checks that every row of this phase has a named test and that the filtered run passes, and prints `1` with no `no test for` line.

```bash
rows_tested WF-09 WF-18; (cd $RT && NO_COLOR=1 npx vitest run -t "^(WF-09|WF-18) " 2>&1 | rg -c 'Tests +[1-9][0-9]* passed')
```

**V-S4.** Checks that each write verb is refused inside a bot run, and prints `5`.

```bash
bash -c 'for v in "run x" drain "intake listen clickup" "intake listen" "intake listen --bogus"; do SKILLED_BOT_RUN_ID=x node .skilled/bin/bots.cjs $v 2>&1 | head -1; done' | rg -c '^bots: child-write-refused'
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

Every row reads `Met` with the evidence observed at the close on `a951160350e`. The pre-review and round one review are recorded in `evidence/review.md`, and every finding is fixed with its proof.
<!-- /ANCHOR:closure -->
