---
title: "Acceptance Criteria: Phase 1: key-map-delta"
description: "The criteria this packet must satisfy before it may be closed, one row per requirement of the key-map delta, each met, waived by a decision record, or superseded by one."
trigger_phrases:
  - "key map delta acceptance criteria"
  - "phase 20 key map approval criteria"
importance_tier: "important"
contextType: "implementation"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/001-key-map-delta"
    last_updated_at: "2026-12-03T09:00:00Z"
    last_updated_by: "020-001-close"
    recent_action: "Marked every criterion Met at the close"
    next_safe_action: "None, the packet is closeable"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "020-plan-001-ac"
      parent_session_id: null
    completion_pct: 100
    open_questions: []
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: acceptance-criteria | v2.4 -->
# Acceptance Criteria: Phase 1: key-map-delta

<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->

> This document decides whether the packet may close. A packet is closeable when
> every row below is `Met`, `Waived` or `Superseded`. A `Waived` or `Superseded`
> row MUST name an ADR that exists in `decision-record.md`.

---

<!-- ANCHOR:metadata -->
## 1. METADATA

**Packet:** `system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/001-key-map-delta`
**Level:** 2
**Status:** Complete
**Date:** 2026-12-02
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:criteria -->
## 2. CRITERIA

One row per criterion. `AC-ID` is stable once written: supersede a criterion, never renumber it. A new row takes the highest AC-ID plus one.

Every command runs from the repository root and needs no tty. Paste the helper block once, then run any Verification cell as written:

```bash
P=specs/system-skilled-bots/003-openbot-parity-build; N=$P/020-terminal-ux-build
SK=.skilled/skills/system-skilled-bots; CR=.skilled/crates/bots-tui; B=.skilled/bin/bots.cjs
TS=$SK/skilled-bot-status/references/terminal-screen.md; UG=$SK/USER-GUIDE.md; TP=$SK/THIRD_PARTY_NOTICES.md
L=/Users/michelkerkmeester/MEGA/Development/Skilled/.skilled/skills/.state/openbot-build/suite-lock.sh
ct() { out=$(cargo test --locked --manifest-path "$CR/Cargo.toml" "$1" 2>&1) && printf '%s\n' "$out" | rg -c 'test result: ok\. [1-9][0-9]* passed'; }
F=$N/001-key-map-delta
```

| AC-ID | REQ | Given / When / Then | Verification | Status | Waiver |
|-------|-----|---------------------|--------------|--------|--------|
| AC-001 | REQ-001 | Given the delta at `$F/design/key-map.md`, When its row ids are collected, Then exactly the 16 key-changing rows appear and no other row does | `rg -o 'TX-[0-9]{2}' $F/design/key-map.md \| sort -u \| tr '\n' ' '` prints `TX-02 TX-03 TX-05 TX-06 TX-11 TX-12 TX-13 TX-15 TX-16 TX-17 TX-18 TX-19 TX-24 TX-26 TX-27 TX-28 ` with one trailing space Observed 2026-12-03 at the design handoff: it prints the 16 ids | Met | - |
| AC-002 | REQ-002 | Given the key table of the delta, When each line is read, Then every line names a key, its context, its action and label and the row behind it, and every key a key-changing row's Target names has a line | `rg -c '^[\|] Today [\|] Key [\|] Context [\|] Action and label [\|] Row [\|]$' $F/design/key-map.md` prints `1`, and `rg -o -r '$1' '^[\|] .* [\|] (TX-[0-9]{2}) [\|]$' $F/design/key-map.md \| sort -u \| tr '\n' ' '` prints the 16 ids of AC-001. The hand check at the review confirms each key a row's Target names has its line Observed 2026-12-03 at the close: the header count prints 1 and the row list prints the 16 ids. The hand check is row REQ-002 of `evidence/review.md` (Fable r1, What holds item 1) | Met | - |
| AC-003 | REQ-003 | Given the reversal section of the delta, When it is read, Then the eight reversed rulings and rows and the five one-meaning cases are named, the printable-key rule of line 171 of the approved map among the rulings, that every printable key is text in a typed line, which the delta reverses for `@` at a word start (TX-28) and a backslash before `Enter` (TX-11) | `for t in 'Esc' 'Ctrl+R' 'Shift+Enter' 'mouse' 'AM:248' 'AM:114' 'TX-06' 'TX-27' 'TX-16' 'PD-6' 'line 171'; do if ! rg -q -F "$t" $F/design/key-map.md; then echo "missing $t"; fi; done` prints nothing, and the hand check at the review confirms each term sits in the reversal section rather than only in the key table Observed 2026-12-03 at the close: the loop prints nothing. The hand check is row REQ-003 of `evidence/review.md` (Fable r1 and r2 F11) | Met | - |
| AC-004 | REQ-004 | Given the clash check section, When it is read, Then each new key is compared against the 84 rows of the approved map in the same context and every clash is listed for the operator | `rg -c -F '004-claude-code-ui-parity/design/key-map.md' $F/design/key-map.md` prints at least `1`, and `rg -c -i -F 'clash' $F/design/key-map.md` prints at least `1`. The hand check at the review confirms each new key has its comparison and that no clash is resolved by the writer Observed 2026-12-03 at the close: the path count prints 2 and the clash count 30. The hand check is row REQ-004 of `evidence/review.md` (Fable r1, What holds item 3). K1 was the one clash and the operator decided it (Q087) | Met | - |
| AC-005 | REQ-005 | Given `evidence/review.md`, When its rows are read, Then a Fable 5.2 medium row reads pass and no row reads fail | `rg -c '[\|] fable [\|] medium [\|] pass [\|]$' $F/evidence/review.md` prints at least `1`, and `rg -c '[\|] fail [\|]$' $F/evidence/review.md` prints nothing Observed 2026-12-03 at the close: the pass count prints 25 and the fail count prints nothing (exit 1) | Met | - |
| AC-006 | REQ-006 | Given the operator's answer recorded as a new Q row, When the delta's last line is read, Then it reads `\| **Approved** \| Met \|` and the approval record holds a `Struck rows:` line, which is empty until the operator answers. The operator approves the delta row by row. A row the operator strikes is removed from the delta and listed as struck in the approval record, and it does not build. Its child skips it, closes its REQ and AC rows `Waived` against the same Q row and records the skip. The goals that name the row are amended to drop it (PD-17) | `tail -n 1 $F/design/key-map.md` prints `\| **Approved** \| Met \|`, `rg -c '^[\|] \*\*Q row\*\* [\|] Q[0-9]{3}' $F/design/key-map.md` prints `1`, and `rg -c '^Struck rows:' $F/design/key-map.md` prints `1`. Until the operator answers the last line reads `\| **Approved** \| Pending \|` Observed 2026-12-03 at the close: the last line prints `\| **Approved** \| Met \|`, the Q row count prints 1 (Q086 to Q089) and the `Struck rows:` count prints 1, with nothing struck | Met | - |
| AC-007 | REQ-007 | Given the approved map of 016.004, When its approval line is counted, Then it still reads `\| **Approved** \| Met \|` and the delta changed nothing in it | `rg -c '^[\|] \*\*Approved\*\* [\|] Met [\|]' $P/016-improvement-research/004-claude-code-ui-parity/design/key-map.md` prints `1` Observed 2026-12-03 at f5bc7034bd4: it prints 1 | Met | - |
| AC-008 | REQ-008 | Given this folder, When strict validation runs, Then it prints `RESULT: PASSED` and no acceptance row reads `Unmet` | `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $F --strict` prints `RESULT: PASSED`, and `rg -c '[\|] Unmet [\|]' $F/acceptance-criteria.md` prints nothing Observed 2026-12-03 at the close: validate strict prints `RESULT: PASSED` and the Unmet count prints nothing | Met | - |
| AC-009 | REQ-009 | Given the delta and the approval question, When they are read, Then the five phone items PH-01 to PH-05, the phone table, the label priority at 46, 100 and 140 columns and the first-reply decision are written, and the approval question groups every row into at most four questions with two to four options each, `Approve` and `Strike` among them | `for t in PH-01 PH-02 PH-03 PH-04 PH-05 '46 columns' '100 and 140 columns' 'FIRST REPLY' 'PHONE TABLE'; do rg -q -F "$t" $F/design/key-map.md \|\| echo "missing $t"; done` prints nothing, and `rg -c '^### Question [1-4]$' $F/design/approval-question.md` prints `4`. Observed 2026-12-03: the loop prints nothing and the count is 4 | Met | - |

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

Every row is Met. AC-001, AC-007 and AC-009 were met at the design handoff, and AC-002 to AC-006 and AC-008 at the close on 2026-12-03, after the Fable r3 pass and the operator's approval of every row (Q086 to Q089).
<!-- /ANCHOR:closure -->
