---
title: "Acceptance Criteria: Phase 6: history-and-search"
description: "The criteria this history and search child must satisfy before it may close, one row per requirement, each naming the command that proves it."
trigger_phrases:
  - "history and search acceptance criteria"
  - "phase 6 acceptance criteria"
  - "transcript search acceptance"
importance_tier: "important"
contextType: "implementation"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/006-history-and-search"
    last_updated_at: "2026-12-04T12:00:00Z"
    last_updated_by: "020.006-close"
    recent_action: "Marked AC-010 and AC-011 Met at the close"
    next_safe_action: "None, every row is Met"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "scaffold-006-history-and-search"
      parent_session_id: null
    completion_pct: 100
    open_questions: []
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: acceptance-criteria | v2.4 -->
# Acceptance Criteria: Phase 6: history-and-search

<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->

> This document decides whether the packet may close. A packet is closeable when
> every row below is `Met`, `Waived` or `Superseded`. A `Waived` or `Superseded`
> row MUST name an ADR that exists in `decision-record.md`.

---

<!-- ANCHOR:metadata -->
## 1. METADATA

**Packet:** `system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/006-history-and-search`
**Level:** 2
**Status:** Complete
**Date:** 2026-12-04
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:criteria -->
## 2. CRITERIA

One row per criterion. `AC-ID` is stable once written: supersede a criterion, never renumber it. A new row takes the highest AC-ID plus one.

Every command runs from the repository root and needs no tty. Source the block once, then run any Verification cell as written. `ct <prefix>` prints at least `1` when at least one test whose name holds the prefix passes, and it fails today for every `tx_` prefix, because `rg -c 'fn tx_' $CR` finds nothing at `31e19203852`.

```bash
P=specs/system-skilled-bots/003-openbot-parity-build; N=$P/020-terminal-ux-build
SK=.skilled/skills/system-skilled-bots; CR=.skilled/crates/bots-tui; B=.skilled/bin/bots.cjs
TS=$SK/skilled-bot-status/references/terminal-screen.md; UG=$SK/USER-GUIDE.md; TP=$SK/THIRD_PARTY_NOTICES.md
L=/Users/michelkerkmeester/MEGA/Development/Skilled/.skilled/skills/.state/openbot-build/suite-lock.sh
ct() { out=$(cargo test --locked --manifest-path "$CR/Cargo.toml" "$1" 2>&1) && printf '%s\n' "$out" | rg -c 'test result: ok\. [1-9][0-9]* passed'; }
F=$N/006-history-and-search
```

| AC-ID | REQ | Given / When / Then | Verification | Status | Waiver |
|-------|-----|---------------------|--------------|--------|--------|
| AC-001 | REQ-001 | Given the seeded in-memory history holds `status`, `run triage` and `run digest`, When `Ctrl+R` opens the search while typing and `run` is typed, Then the search shows `run digest`, a second `Ctrl+R` shows `run triage`, `Enter` puts the match in the draft and `Esc` restores the draft | `ct tx_05_` prints at least `1`. Observed: `56616d258c8`: `tx_05_ctrl_r_searches_the_history_newest_first`, red first (draft read `keeprun`); no match, an empty history and `Esc` covered (ADR-002) | Met | - |
| AC-002 | REQ-002 | Given a 40-message transcript scrolled to its top, When `End` is pressed on the Chat tab outside typing, Then the newest message draws on the last transcript row, no newer marker draws and the follow is pinned again | `ct tx_12_` prints at least `1`. Observed: `f5092e3568e`: `tx_12_home_and_end_jump_to_either_end_of_the_transcript` at 80x24 and 120x40, red first (Home left the scroll at 0); `End` and the marker naming it came from 020.004 round 2B | Met | - |
| AC-003 | REQ-003 | Given a transcript with three lines holding `deploy`, When `Ctrl+F` opens the search line and `deploy` is typed and `Enter` is pressed, Then the newest match comes into view, `n` moves to the next older one, `N` moves back and `Esc` closes the search and restores the scroll | `ct tx_16_` prints at least `1`. Observed: `f5755d4eb41`: `tx_16_ctrl_f_finds_and_steps_through_transcript_matches`, red first (no search line); matches drawn in the `row_selected` role (ADR-003) | Met | - |
| AC-004 | REQ-004 | Given the Chat tab with a scrolled transcript, When `Ctrl+O` is pressed, Then the whole transcript draws full screen with its own scroll, `End` draws the newest message and `Esc` returns to the chat pane at the same scroll | `ct tx_18_` prints at least `1`. Observed: `801522ac772`: `tx_18_the_viewer_reads_the_whole_transcript_and_restores_the_scroll` (80x24, 120x40, a resize, from the focused input) and `tx_18_a_turn_taller_than_the_pane_is_read_whole_in_the_viewer` (F-1: a 61-line reply at 60x40 reached 27 lines red, 61 green) | Met | - |
| AC-005 | REQ-005 | Given a transcript scrolled up past the operator line `run triage`, When the window draws, Then its top row names the earlier count and `run triage` dimmed and clipped | `ct tx_22_` prints at least `1`. Observed: `a28d9836fbf`: `tx_22_the_earlier_marker_names_the_operator_line_above_the_window` at 80 and 40 columns with wide text, red first | Met | - |
| AC-006 | REQ-006 | Given the `print` menu command chosen, When the screen exits on a second `Ctrl+D`, Then the shell output holds the transcript's last message text as plain text | `ct tx_25_` prints at least `1`. Observed: `8b324817fe0`: `tx_25_print_writes_the_conversation_to_the_scrollback_on_exit` (pty, a terminal and a piped stdout, the whole conversation after the last alternate-screen exit, no escape in it) and `tx_25_print_is_a_chat_menu_command_that_arms_plain_text` (Chat only, an empty conversation, wide text, control characters); red first with the entry left out ("Nothing matches print."); `tx_14_chat_lists_its_main_rows_and_enter_type_starts_a_draft` asserts `print` sixth (PD-20, ADR-005) | Met | - |
| AC-007 | REQ-007 | Given `001-key-map-delta/design/key-map.md`, When its last line is read, Then it reads `\| **Approved** \| Met \|` before the first key-changing row builds | `rg -c '^\| \*\*Approved\*\* \| Met \|' $N/001-key-map-delta/design/key-map.md` prints `1`. Observed 2026-12-04: prints `1` | Met | - |
| AC-008 | REQ-008 | Given the crate after the six rows land, When the format check, the lint and the full test run through the suite lock, Then all three exit 0 | `cargo fmt --check --manifest-path $CR/Cargo.toml` and `cargo clippy --locked --manifest-path $CR/Cargo.toml --all-targets -- -D warnings` exit 0, and `bash $L "$PWD" cargo test --locked --manifest-path $CR/Cargo.toml` exits 0. Observed at the final head: fmt and clippy exit 0, the crate suite through the lock exit 0 (974 passed, 1 ignored). Observed 2026-12-04 at the close on the integration head `8d0e8867f45`: fmt and clippy exit 0, the locked suite exits 0 with 1012 passed, 0 failed and 1 ignored over 14 of 14 targets | Met | - |
| AC-009 | REQ-009 | Given the manual testing playbook, When its validator runs, Then it prints `PASS` with `scenarios=88` (Q130) and `violations=0` | `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-bots` prints `PASS` with `scenarios=88` (Q130) and `violations=0`. Before Q130's scenarios merged, observed 2026-12-04 at the final head: PASS, scenarios=58, violations=0. Observed 2026-12-04 at the close: `PASS package=system-skilled-bots tier=FAIL_CLOSED scenarios=88 ... violations=0` | Met | - |
| AC-010 | REQ-010 | Given the child's diff, When one Fable 5.2 medium or, under Q127, Opus 5.5 medium review reads it, Then `evidence/review.md` records a pass row and no open fail row | `rg -c '\| fable \| medium \| pass \|$' $F/evidence/review.md` or `rg -c '\| opus \| medium \| pass \|$' $F/evidence/review.md` prints at least `1` (Q127, ADR-004), and `rg -c '\| fail \|$' $F/evidence/review.md` prints nothing. Observed 2026-12-04: the opus count prints `9` (the eight fixes of the Opus medium Z2 round 1 and the narrow re-check, part B of `review-020-007-z2-r1.md`, `006 fixes: PASS`), and the fail count prints nothing | Met | - |
| AC-011 | REQ-011 | Given this folder, When strict validation runs, Then it prints `RESULT: PASSED` and no acceptance row reads `Unmet` | `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $F --strict` prints `RESULT: PASSED`, and `rg -c '\| Unmet \|' $F/acceptance-criteria.md` prints nothing. Observed 2026-12-04: strict validation prints `RESULT: PASSED` and the count prints nothing | Met | - |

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

Every row is Met. Row 0 and the six rows are built: TX-05 (AC-001), TX-12 (AC-002), TX-16 (AC-003), TX-18 with the carried F-1 (AC-004), TX-22 (AC-005) and TX-25 (AC-006, ADR-005). The coordinator's Opus 5.5 medium Z2 round 1 returned REVISE with P0 0, P1 1 and P2 7, all eight were fixed in 020.007's worktree, and the Opus medium narrow re-check read all eight fixed (AC-010, Q127). The end gates passed at the close on 2026-12-04 (AC-008, AC-009, AC-011).
<!-- /ANCHOR:closure -->
