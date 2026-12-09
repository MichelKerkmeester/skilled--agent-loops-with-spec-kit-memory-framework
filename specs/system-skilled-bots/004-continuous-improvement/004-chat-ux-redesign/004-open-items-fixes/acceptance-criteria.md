---
title: "Acceptance Criteria: The open items the docs phase left"
description: "The criteria this packet must satisfy before it may be closed, each one met, waived by a decision record, or superseded by one."
trigger_phrases:
  - "open items fixes acceptance criteria"
importance_tier: "important"
contextType: "implementation"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/004-continuous-improvement/004-chat-ux-redesign/004-open-items-fixes"
    last_updated_at: "2026-12-09T11:14:03Z"
    last_updated_by: "claude-opus"
    recent_action: "Recorded review rounds twenty-five and twenty-six in AC-006"
    next_safe_action: "Close AC-006 when a round reports 0 P0 and 0 P1 with every frontier question answered"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "1632a4b0-e191-4b19-85e3-f92598c89261"
      parent_session_id: null
    completion_pct: 90
    open_questions: []
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: acceptance-criteria | v2.4 -->
# Acceptance Criteria: The open items the docs phase left

<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->

> This document decides whether the packet may close. A packet is closeable when
> every row below is `Met`, `Waived` or `Superseded`. A `Waived` or `Superseded`
> row MUST name an ADR that exists in `decision-record.md`.

---

<!-- ANCHOR:metadata -->
## 1. METADATA

**Packet:** 004-open-items-fixes
**Level:** 2
**Status:** In Progress
**Date:** 2026-12-08
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:criteria -->
## 2. CRITERIA

One row per criterion. `AC-ID` is stable once written: supersede a criterion, never renumber it. A new row takes the highest AC-ID plus one.

| AC-ID | REQ | Given / When / Then | Verification | Status | Waiver |
|-------|-----|---------------------|--------------|--------|--------|
| AC-001 | REQ-001 | Given the code allows six composer rows, When the crate's comments and the screens README are read, Then `rg -n "at most five"` over the crate's `src` and `rg -n "two rules"` over the screens README print nothing, and no doc under the crate, its `design/` folder included, says the composer grows to five rows | Both printed nothing, exit 1. Rerun 2026-12-08 after round fifteen over the whole crate: `rg -n -i "at most five\|five rows\|grows to five"` finds only the five-row draft test comment in `.skilled/skills/system-skilled-bots/runtime/bots-tui/tests/panes/dl_15.rs:413`, which is correct, now that `design/chat-mockups.md` says six | Met | - |
| AC-002 | REQ-002 | Given the gallery option is off by default, When `cargo test --release` and `write-frames.sh` run, Then no test fails and no `still failing:` line prints | `cargo test --release`: 16 suites `test result: ok`, 0 failed. `write-frames.sh`: `WF_EXIT=0`, 0 `still failing:` lines | Met | - |
| AC-003 | REQ-003 | Given the screen draws `●` replies, `▎` operator turns and a plain `Bots N` caption, When the playbook is read, Then its quoted cells say so and the validator prints `PASS` with `violations=0` | 14 terminal-screen and 13 conversations scenarios and the root page rewritten from live captures of shots 27 and 37. `PASS package=system-skilled-bots tier=FAIL_CLOSED scenarios=170 categories=19 operator=164 routing_gold_excluded=6 violations=0 warnings=0` (rerun 2026-12-08 on the 170-scenario package after the round-fourteen fixes, exit 0) | Met | - |
| AC-004 | REQ-004 | Given `BOTS_GALLERY_NERD_FONT=1`, When the gallery draws, Then the component pictures show their icons, and without it the 35 PNGs are byte-identical to the earlier set | same=35 without the variable. `composer.png` and `chat-status.png` read as images show the bot and branch icons | Met | - |
| AC-005 | REQ-005 | Given the renderer ends its chain with Apple Color Emoji, When shot 108 is drawn, Then the rocket and the CJK draw with no box, and the other shots stay byte-identical | Shot 108 read as an image shows the rocket and the CJK. The other faces are unchanged: 127 of 128 shots re-rendered from fresh captures matched the published PNGs byte for byte. After the renderer fixes, 108 still matched its emoji picture and 16, 71 and 76 still matched theirs. The emoji route itself is proven by the 108 picture and the coverage report, which names U+1F680 as `emoji` | Met | - |
| AC-006 | REQ-002 | Given the change is fixed after the first review, When the same expansive review runs again, Then its merge reports 0 active P0 and 0 active P1 with no required gate failed | Round one 0/7, round two 0/4, round three 1/6, round four 0/7, round five 0/4, round six 0/2, round seven 0/1, round eight 0/5, round nine 0/5, round ten 0/4, round eleven 0/3 on vibe alone, because both pi lineages stamped an iteration after their process ended and the runner refused them, round twelve 0/0 with three questions unreviewed after two lineages were refused, round thirteen 0/2 on vibe alone, round fourteen 0/11 (six distinct) on seven lineages, all complete: three vibe on `deepseek-flash` and four `cli-opencode` on `opencode-go/deepseek-v4.1-flash` at max, with no pi or llmgateway lineage because the DevPass credit is exhausted until 12/10 (a provider `402`), round fifteen 0/4 on the same seven lineages, all complete, with the conversations and BOT-190 to BOT-194 questions closed as `exhausted` by the runner's recovery and passed live on external DeepSeek runs instead (P0/P1). Round sixteen 0/3 (two distinct) on the same seven lineages, run after the 77 semicolon lines were rewritten, with the root playbook and terminal-screen question closed as `exhausted`. Round seventeen 0/9 (three distinct) on the same seven lineages, all complete. Round eighteen 0/5 (two distinct) on the same seven lineages, all complete. Round nineteen 0/2 on the same seven lineages, all complete, with every frontier question answered and no gate failed. Round twenty 0/3, one of them refuted, on the same seven lineages. Round twenty-one 0/5 (two distinct) on the same seven lineages, two of them stopped after writing their reports, with two questions closed as `exhausted`. Round twenty-two 0/4 (two distinct) on the same seven lineages, three of them stopped after writing their reports. Round twenty-three 0/2, one of them refuted, on the same seven lineages. Round twenty-four 0/3, all from ocgo-1, with the other six lineages reporting none. Round twenty-five 0/0 on the same seven lineages, all complete, but its scope gate failed with three questions not fully reviewed, so it was not taken as clean (Q191 in the parent's decision record). Round twenty-six 0/3 on seven narrow seeds over those three questions, with four lineages stopped after writing their reports and F-1-005, the root page's terminal-screen section, closed as `exhausted`. Round twenty-seven 0/11 (six distinct) on the same seven lineages, all complete, with the coverage and scope gates failed because ocgo-1, which held F-1-004, had passes 4 to 9 unexamined. Round twenty-eight, the last round (Q192), 0/8 (two distinct) on the same seven lineages, all complete, with the coverage and evidence gates failed and the root BOT-190 to BOT-194 questions closed as `exhausted`. Each P0 and P1 finding is fixed or refuted in `implementation-summary.md`, as the goal's closure criterion asks, and the next round runs after the latest round's fixes | Waived | ADR-001 |
| AC-007 | REQ-006 | Given the state rows of the four lineages refused in rounds eleven and twelve and the stderr of the round-thirteen pi attempts, When the completion check and the runner judge them, Then the four lineages complete, a row committed more than the two-minute tolerance after the process ended still fails when the completion check is given that end, and a pi lineage refused for credit fails once as `quota` with no retry | Eight replay tests: before the fix 7 failed and 1 passed, after it 8 passed. The late-commit replay commits its row at 11:56:00, about three minutes after its window ends at 11:53:01, and the existing test `fails on a zoned stamp beyond the process end plus tolerance, and allows one inside it` holds the boundary: a row 4 s past the end passes and one past the tolerance fails. Whole deep-loop runtime suite: `npm test` exit 0, 232 of 232 files and 4109 tests passed, 11 skipped, 0 failed. `npm run typecheck` exit 0 | Met | - |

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

AC-006 waits for a review round that reports 0 active P0 and 0 active P1 with no required gate failed. The latest finished round is the last one the AC-006 row lists, and `implementation-summary.md` records how each of its P0 and P1 findings was fixed or refuted. The next round runs after those fixes, with every frontier question covered and the runner files REQ-006 names in its scope. Round twenty-eight is the last round (Q192 in the parent's decision record): it keeps the packet's round-history records out of scope and rates descriptive drift in them P2. If it is not clean, the review stops and its remaining findings go to the operator before any merge. Round twenty-eight was not clean, and on the operator's answer its two defects were fixed and the phase merged with AC-006 still `Unmet`: no round has been clean, and the root BOT-190 to BOT-194 playbook cells were never covered by a trusted lineage. Both stay open follow-ups. AC-006 is then waived by ADR-001 in this phase's decision record, on the operator's answer, so the phase closes.
<!-- /ANCHOR:closure -->
