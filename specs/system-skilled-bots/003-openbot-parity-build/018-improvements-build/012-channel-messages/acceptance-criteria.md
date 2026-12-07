---
title: "Acceptance Criteria: Phase 12: channel-messages"
description: "The criteria this packet must satisfy before it may be closed, each one met, waived by a decision record, or superseded by one."
trigger_phrases:
  - "channel messages acceptance criteria"
importance_tier: "important"
contextType: "implementation"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/003-openbot-parity-build/018-improvements-build/012-channel-messages"
    last_updated_at: "2026-11-29T18:41:07Z"
    last_updated_by: "018-plan-writer"
    recent_action: "Authored the acceptance criteria for this packet"
    next_safe_action: "Meet, waive or supersede the open criteria"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "scaffold-012-channel-messages"
      parent_session_id: null
    completion_pct: 100
    open_questions: []
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: acceptance-criteria | v2.4 -->
# Acceptance Criteria: Phase 12: channel-messages

<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->

> This document decides whether the packet may close. A packet is closeable when
> every row below is `Met`, `Waived` or `Superseded`. A `Waived` or `Superseded`
> row MUST name an ADR that exists in `decision-record.md`.

---

<!-- ANCHOR:metadata -->
## 1. METADATA

**Packet:** `system-skilled-bots/003-openbot-parity-build/018-improvements-build/012-channel-messages`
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
F=$N/012-channel-messages
```

A Verification cell holds no shell pipe and no alternation group. Inside a table cell a pipe is written `\|`, and `rg` reads `\|` as a literal pipe. A check that needs a pipe sits in a labelled fence under the table.

| AC-ID | REQ | Given / When / Then | Verification | Status | Waiver |
|-------|-----|---------------------|--------------|--------|--------|
| AC-001 | REQ-001 | Given the last inbound 25 hours ago, When the entry is sent, Then it ends `failed` with `whatsapp-window-closed` and no fetch call | `vt channel-transports.vitest.ts IO-28` prints `1` Observed at the close: prints `1`, `.skilled/skills/system-skilled-bots/runtime/tests/channel-transports.vitest.ts:2940` and `.skilled/skills/system-skilled-bots/runtime/tests/channel-transports.vitest.ts:3510` | Met | - |
| AC-002 | REQ-002 | Given a chat whose window is closed, When `channel list` runs, Then it shows the closed window | `vt cli-channel.vitest.ts IO-28` prints `1` Observed at the close: prints `1`, `.skilled/skills/system-skilled-bots/runtime/tests/cli-channel.vitest.ts:748` | Met | - |
| AC-003 | REQ-003 | Given a prompt on Slack, When a terminal answer arrives, Then the Slack adapter receives one `chat.update` for the prompt's message id | `vt channel-transports.vitest.ts IO-27` prints `1` Observed at the close: prints `1`, `.skilled/skills/system-skilled-bots/runtime/tests/channel-transports.vitest.ts:3068` and the drained form cases at `.skilled/skills/system-skilled-bots/runtime/tests/channel-transports.vitest.ts:3827` | Met | - |
| AC-004 | REQ-004 | Given a run whose first post is stored, When its second post is sent, Then that post carries the first post's `ts` as `thread_ts` | `vt channel-transports.vitest.ts IO-38` prints `1` Observed at the close: prints `1`, `.skilled/skills/system-skilled-bots/runtime/tests/channel-transports.vitest.ts:3016` and `.skilled/skills/system-skilled-bots/runtime/tests/channel-transports.vitest.ts:3667` | Met | - |
| AC-005 | Gate | Given the rows of this phase, When their tests run, Then each row has a named test and every one passes | V-S1 below prints `1` and no `no test for` line Observed at the close: `rows_tested` prints nothing and the filtered run prints `1`, with 43 tests passed in 5 files. Cited: `.skilled/skills/system-skilled-bots/runtime/tests/channel-transports.vitest.ts:2940`, `.skilled/skills/system-skilled-bots/runtime/tests/channel-transports.vitest.ts:3068` and `.skilled/skills/system-skilled-bots/runtime/tests/channel-transports.vitest.ts:3016` | Met | - |
| AC-006 | Gate | Given the runtime, When its whole test suite and type check run, Then both pass | `cd $RT && npm test && npm run typecheck` exits 0 Observed at the close: the locked `npm test` run at `654a9f785f4` passed 67 files and 1291 tests with exit 0, no runtime file changed after it, and `npm run typecheck` exits 0. Cited: `implementation-summary.md:149` | Met | - |
| AC-007 | Gate | Given a bot run marker, When each write verb runs inside it, Then each is refused `child-write-refused` | V-S4 below prints `2` Observed at the close: prints `2`. Cited: `.skilled/bin/bots.cjs:2835` | Met | - |
| AC-008 | Gate | Given the manual testing playbook, When its validator runs, Then it passes with 58 scenarios and no violation | `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-bots` prints `PASS` with `scenarios=58` and `violations=0` Observed at the close: prints `PASS` with `scenarios=58`, `violations=0` and `warnings=0`. Cited: `implementation-summary.md:152` | Met | - |
| AC-009 | Gate | Given the phase diff, When one Fable medium review reads it, or under Q049 one Opus high review, Then it records a pass and no open failure | V-S6 below prints at least `1`, and `rg -c '\| fail \|$' $F/evidence/review.md` prints nothing Observed at the close: V-S6 prints `1` and the fail count prints nothing. The pass row is `evidence/review.md:23`, the Opus high round three re-review of `6157db8d3cb` under Q049 | Met | - |
| AC-010 | Gate | Given this folder, When strict validation runs, Then it passes and no acceptance row reads `Unmet` | `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $F --strict` prints `RESULT: PASSED`, and `rg -c '\| Unmet \|' $F/acceptance-criteria.md` prints nothing Observed at the close: prints `Errors: 0  Warnings: 0` and `RESULT: PASSED`, and the Unmet count prints nothing. Cited: `tasks.md:138` | Met | - |
| AC-011 | REQ-005 | Given a Telegram prompt, When a terminal answer arrives, Then the adapter receives one `editMessageText` for the prompt's message id | `vt channel-transports.vitest.ts "IO-27 telegram"` prints `1` Observed at the close: prints `1`, `.skilled/skills/system-skilled-bots/runtime/tests/channel-transports.vitest.ts:3156` | Met | - |

The row checks fail today, because each names code, a test or an evidence file the build has not written yet. The regression gates pass today and must still pass: the full runtime suite, the type check, the crate gate where this child has one, the playbook validator, and any child-write loop that holds only verbs that exist today.

**V-S1.** It checks that each of the three rows has a named test and that the filtered vitest run passes, printing `1` with no `no test for` line.

```bash
rows_tested IO-28 IO-27 IO-38; (cd $RT && NO_COLOR=1 npx vitest run -t "^(IO-28|IO-27|IO-38) " 2>&1 | rg -c 'Tests +[1-9][0-9]* passed')
```

**V-S4.** It checks that each write verb is refused inside a bot run marker, printing `2`.

```bash
bash -c 'for v in "run x" drain; do SKILLED_BOT_RUN_ID=x node .skilled/bin/bots.cjs $v 2>&1 | head -1; done' | rg -c '^bots: child-write-refused'
```

**V-S6.** It checks that `evidence/review.md` holds at least one pass row from a Fable medium review or, under operator decision Q049, an Opus high review, printing at least `1`.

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

Every row reads `Met`, each with the evidence observed at the close.
<!-- /ANCHOR:closure -->
