---
title: "Acceptance Criteria: Phase 11: declared-chain"
description: "The criteria this packet must satisfy before it may be closed, each one met, waived by a decision record, or superseded by one."
trigger_phrases:
  - "declared chain acceptance criteria"
importance_tier: "important"
contextType: "implementation"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/003-openbot-parity-build/018-improvements-build/011-declared-chain"
    last_updated_at: "2026-11-29T18:41:06Z"
    last_updated_by: "018-plan-writer"
    recent_action: "Authored the acceptance criteria for this packet"
    next_safe_action: "Meet, waive or supersede the open criteria"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "scaffold-011-declared-chain"
      parent_session_id: null
    completion_pct: 100
    open_questions: []
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: acceptance-criteria | v2.4 -->
# Acceptance Criteria: Phase 11: declared-chain

<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->

> This document decides whether the packet may close. A packet is closeable when
> every row below is `Met`, `Waived` or `Superseded`. A `Waived` or `Superseded`
> row MUST name an ADR that exists in `decision-record.md`.

---

<!-- ANCHOR:metadata -->
## 1. METADATA

**Packet:** `system-skilled-bots/003-openbot-parity-build/018-improvements-build/011-declared-chain`
**Level:** 3
**Status:** Draft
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
F=$N/011-declared-chain
```

A Verification cell holds no shell pipe and no alternation group. Inside a table cell a pipe is written `\|`, and `rg` reads `\|` as a literal pipe. A check that needs a pipe sits in a labelled fence under the table.

| AC-ID | REQ | Given / When / Then | Verification | Status | Waiver |
|-------|-----|---------------------|--------------|--------|--------|
| AC-001 | REQ-001 | Given a two-step fixture, When step one completes, Then the drain enqueues step two exactly once | `vt chain.vitest.ts "WF-10 follows"` prints `1` Observed at the close: prints `1`, `.skilled/skills/system-skilled-bots/runtime/tests/chain.vitest.ts:246` and `.skilled/skills/system-skilled-bots/runtime/tests/chain.vitest.ts:247` | Met | - |
| AC-002 | REQ-002 | Given an approved chain file, When it is edited after approval, Then the drain enqueues nothing | `vt chain.vitest.ts "WF-10 drift"` prints `1` Observed at the close: prints `1`, `.skilled/skills/system-skilled-bots/runtime/tests/chain.vitest.ts:312` and `.skilled/skills/system-skilled-bots/runtime/tests/chain.vitest.ts:340` | Met | - |
| AC-003 | REQ-003 | Given a chain run, When a step fails, a ninth step is reached or a step repeats, Then nothing is enqueued, the ninth step is refused and no step runs twice | `vt chain.vitest.ts "WF-10 bounds"` prints `1` Observed at the close: prints `1`, `.skilled/skills/system-skilled-bots/runtime/tests/chain.vitest.ts:416`, `.skilled/skills/system-skilled-bots/runtime/tests/chain.vitest.ts:428` and `.skilled/skills/system-skilled-bots/runtime/tests/chain.vitest.ts:460`. Post-merge follow-up: the race case in this group now deletes each round's temp folders and has its own 180 s budget. It passed 5 of 5 under synthetic disk-flush load, with case times of 58.8 to 65.7 s and an afterEach hook of 0 to 1 ms, and 5 of 5 without load, `.skilled/skills/system-skilled-bots/runtime/tests/chain.vitest.ts:501` | Met | - |
| AC-004 | REQ-004 | Given a bot run marker, When `bots enqueue` runs under it, Then it still exits 2 with `child-write-refused` | `vt chain.vitest.ts "WF-10 bar"` prints `1` Observed at the close: prints `1`, `.skilled/skills/system-skilled-bots/runtime/tests/chain.vitest.ts:674` and `.skilled/bin/bots.cjs:260` | Met | - |
| AC-005 | REQ-005 | Given a bot run marker, When `bots workflow approve` runs inside it, Then it is refused | V-005 below prints `2` Observed at the close: prints `2`, `.skilled/bin/bots.cjs:1773` and `.skilled/bin/bots.cjs:2772` | Met | - |
| AC-006 | REQ-006 | Given a run the chain queued, When its record is read, Then it holds its workflow and step | `vt chain.vitest.ts "WF-10 record"` prints `1` Observed at the close: prints `1`, `.skilled/skills/system-skilled-bots/runtime/tests/chain.vitest.ts:700` and `.skilled/skills/system-skilled-bots/runtime/tests/run-record.vitest.ts:194` | Met | - |
| AC-007 | Gate | Given the chain module, When it is searched, Then it holds no enqueue call, so only the drain queues a step | `ls $RT/lib/chain.ts` exits 0, `rg -c 'enqueue' $RT/lib/chain.ts` prints nothing, and `rg -c 'enqueue' $RT/lib/request-drain.ts` prints at least `1` Observed at the close: the ls exits 0, the chain module search prints nothing and the drain search prints `3`, `.skilled/skills/system-skilled-bots/runtime/lib/request-drain.ts:283` | Met | - |
| AC-008 | Gate | Given the rows of this phase, When their tests run, Then each row has a named test and every one passes | V-S1 below prints `1` and no `no test for` line Observed at the close: prints `1` and no `no test for` line, `.skilled/skills/system-skilled-bots/runtime/tests/chain.vitest.ts:246` and `.skilled/skills/system-skilled-bots/runtime/tests/workflow.vitest.ts:335` | Met | - |
| AC-009 | Gate | Given the runtime, When its whole test suite and type check run, Then both pass | `cd $RT && npm test && npm run typecheck` exits 0 Observed at the close: exit 0 through `suite-lock.sh` at `865e1f874f7`, 67 files and 1248 tests passed, and the type check exits 0, `.skilled/skills/system-skilled-bots/runtime/package.json:12` | Met | - |
| AC-010 | Gate | Given a bot run marker, When each write verb runs inside it, Then each is refused `child-write-refused` | V-S4 below prints `5` Observed at the close: prints `5`, `.skilled/bin/bots.cjs:260` and `.skilled/bin/bots.cjs:2772` | Met | - |
| AC-011 | Gate | Given the manual testing playbook, When its validator runs, Then it passes with 58 scenarios and no violation | `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-bots` prints `PASS` with `scenarios=58` and `violations=0` Observed at the close: exit 0, `PASS` with `scenarios=58` and `violations=0`, `.skilled/skills/system-skilled-bots/manual-testing-playbook/manual-testing-playbook.md:20` | Met | - |
| AC-012 | Gate | Given the phase diff, When one Fable medium review reads it, Then it records a pass and no open failure | `rg -c '\| fable \| medium \| pass \|$' $F/evidence/review.md` prints at least `1`, and `rg -c '\| fail \|$' $F/evidence/review.md` prints nothing Observed at the close: prints `6` and nothing, `specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/011-declared-chain/evidence/review.md:30` | Met | - |
| AC-013 | Gate | Given this folder, When strict validation runs, Then it passes and no acceptance row reads `Unmet` | `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $F --strict` prints `RESULT: PASSED`, and `rg -c '\| Unmet \|' $F/acceptance-criteria.md` prints nothing Observed at the close: `RESULT: PASSED` with 0 warnings and no `Unmet` row, `specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/011-declared-chain/acceptance-criteria.md:79` | Met | - |

The row checks fail today, because each names code, a test or an evidence file the build has not written yet. The regression gates pass today and must still pass: the full runtime suite, the type check, the crate gate where this child has one, the playbook validator, and any child-write loop that holds only verbs that exist today.

**V-005.** It checks that `bots workflow approve` is refused inside a bot run before its own argument checks, with and without an id, and prints `2`.

```bash
bash -c 'for v in "workflow approve x" "workflow approve"; do SKILLED_BOT_RUN_ID=x node .skilled/bin/bots.cjs $v 2>&1 | head -1; done' | rg -c '^bots: child-write-refused'
```

**V-S1.** It checks that every row of this phase has a named test and that the WF-10 tests pass, and prints `1` with no `no test for` line.

```bash
rows_tested WF-10; (cd $RT && NO_COLOR=1 npx vitest run -t "^(WF-10) " 2>&1 | rg -c 'Tests +[1-9][0-9]* passed')
```

**V-S4.** It checks that each write verb is refused inside a bot run and prints `5`.

```bash
bash -c 'for v in "run x" drain "workflow approve x" "workflow approve" "enqueue x --source t --key k"; do SKILLED_BOT_RUN_ID=x node .skilled/bin/bots.cjs $v 2>&1 | head -1; done' | rg -c '^bots: child-write-refused'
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

**Closeable:** No

Nothing is built yet, so every `Unmet` row waits on the build.
<!-- /ANCHOR:closure -->
