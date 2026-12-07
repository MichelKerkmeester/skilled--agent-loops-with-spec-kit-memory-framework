---
title: "Acceptance Criteria: Phase 7: terminal-visual-recommendations"
description: "The criteria this packet must satisfy before it may be closed, each one met, waived by a decision record, or superseded by one."
trigger_phrases:
  - "terminal visual recommendations acceptance"
importance_tier: "important"
contextType: "implementation"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/004-continuous-improvement/003-open-items-closeout/007-terminal-visual-recommendations"
    last_updated_at: "2026-12-06T09:30:00Z"
    last_updated_by: "closeout-007-crate"
    recent_action: "Fixed review r3 N1 and closed the child"
    next_safe_action: "None: the child is Complete; the coordinator merges it"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "scaffold-007-terminal-visual-recommendations"
      parent_session_id: null
    completion_pct: 100
    open_questions: []
    answered_questions: []
---
# Acceptance Criteria: Phase 7: terminal-visual-recommendations

<!-- SPECKIT_LEVEL: 2 -->

<!-- SPECKIT_TEMPLATE_SOURCE: acceptance-criteria | v2.4 -->
<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->

> This document decides whether the packet may close. A packet is closeable when
> every row below is `Met`, `Waived` or `Superseded`. A `Waived` or `Superseded`
> row MUST name an ADR that exists in `decision-record.md`.

---

<!-- ANCHOR:metadata -->
## 1. METADATA

**Packet:** `007-terminal-visual-recommendations`
**Level:** 2
**Status:** Complete
**Date:** 2026-12-06
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:criteria -->
## 2. CRITERIA
<!-- FILL: Write one row per requirement. The Then clause names a command. GOOD: AC-001: When `--keep 3` runs, Then `ls logs/archive | wc -l` prints 3. WEAK: The feature works. -->

One row per criterion. `AC-ID` is stable once written: supersede a criterion, never renumber it. A new row takes the highest AC-ID plus one.

| AC-ID | REQ | Given / When / Then | Verification | Status | Waiver |
|-------|-----|---------------------|--------------|--------|--------|
| AC-001 | REQ-001 | Given the shell at 132x30 and 80x24, When it draws, Then row 0 is the tab strip, every pane stands in a titled rule and the last row names only keys and the bar's end | The pane, render-key and golden tests pass in the 1122-test suite. BOT-120 PASS on the stub and on cli-pi `glm-5.3-flash` (`evidence/scenario-runs.md`, step 1 table). Test at `.skilled/skills/system-skilled-bots/runtime/bots-tui/tests/render_keys.rs:356`. | Met | - |
| AC-002 | REQ-002 | Given an Activity list taller than its pane, When it draws and the selection moves onto a folded heading, Then Scheduled, Done, Stopped and Recurring draw one line each and the selected group opens | The five tests in `.skilled/skills/system-skilled-bots/runtime/bots-tui/tests/panes/fold.rs` failed first (`evidence/red/activity-fold.txt`, `fold-only-when-taller.txt`) and pass. BOT-121 stub PASS; its first external run failed on wording only and the rerun passed (`evidence/scenario-runs.md`, step 3). | Met | - |
| AC-003 | REQ-003 | Given a terminal 107 to 131 columns wide with bots, When the frame draws and a tile is clicked, Then a six-cell column lists tile and glyph per bot beside the list and its detail pane, and the click shows that bot | `from_107_columns_the_compact_column_draws`, `below_107_columns_no_column_draws` and `a_click_on_a_compact_tile_shows_its_bot` failed first (`evidence/red/compact-column-and-defined-bots.txt`, `compact-click.txt`) and pass. BOT-122 PASS on both executors. Test at `.skilled/skills/system-skilled-bots/runtime/bots-tui/tests/panes/column.rs:41`. | Met | - |
| AC-004 | REQ-004 | Given a checkout defining a bot that never ran, When the status read lands, Then the column lists it last with `○` and `No run yet` | `every_defined_bot_is_listed_and_a_new_one_stands_last` failed first and passes. BOT-123 failed on both executors in step 2 on the `Alt+J` stall, fixed red first (`evidence/red/walk-skips-rowless-bot.txt`), and passed on both in step 3. | Met | - |
| AC-005 | REQ-005 | Given a failed row with and without a reason and a done run not yet seen, When the list draws, Then the reason draws on a second line, a row without one keeps one line, and the fresh row is bold until shown | The four reason and weight tests failed first (`evidence/red/reasons-and-done-weight.txt`) and pass. BOT-124 PASS on both executors after its turn 2 fix (`s3b-124-*`). | Met | - |
| AC-006 | REQ-006 | Given `--no-motion` or `BOTS_NO_MOTION=1`, When a chat send is out, Then the working line draws `◑` still and the tick stays at one second | The three no-motion tests failed first (`evidence/red/no-motion.txt`) and pass. BOT-125 PASS on both executors. | Met | - |
| AC-007 | REQ-007 | Given a reply with a table, a quote, task items and `---`, When the transcript draws, Then they draw as an aligned table, a barred quote, marked items and a rule | `markdown_quotes_tables_and_rules_draw_as_structure` and `markdown_task_items_draw_a_mark_for_their_state` failed first (`evidence/red/markdown-blocks.txt`) and pass. BOT-126 PASS on both executors. Test at `.skilled/skills/system-skilled-bots/runtime/bots-tui/tests/conversations.rs:113`. | Met | - |
| AC-008 | REQ-008 | Given every changed frame, golden and doc, When the crate gates and the playbook validator run, Then each passes | The suite through `suite-lock.sh` printed 1169 passed, 0 failed, 1 ignored with the review r2 fixes (`evidence/r2-final-suite.txt`), against 1160 at `e3ac1552ef9`: the library 574 to 582 (2 filter, 5 copy-thread and pause, 1 panic-restore test) and `interposer` 4 to 5. Before that, 1160 passed, 0 failed, 1 ignored with the Q164 code (`evidence/q164-final-suite.txt`), against 1173 measured at `0fbc151861a` before it (`evidence/q164-baseline-suite.txt`): the library 600 to 574 (30 lifted parser tests, 7 reader tests and the scheme pump test removed; 6 filter, 4 interposer and 2 late-answer tests added), architecture 5 to 6, the new `interposer` target 4, pty_smoke 28 to 36. Earlier: 1173 with the Q163 code, 1134 at `b524a2edafb`. fmt and clippy clean. The validator printed `scenarios=137 ... violations=0 warnings=0`. | Met | - |
| AC-010 | REQ-009 | Given bots `pb-alpha`, `pb-beta`, `archive` and `aria`, When the compact column draws, Then they read `PA`, `PB`, `A1` and `A2` and every glyph stays in the column | `a_compact_tile_reads_the_shortest_unique_leading_part` failed first (`evidence/red/compact-tile-prefix.txt`) and passes. Shot `evidence/screens/step-4/emulated/01-activity-120x30.png`. BOT-127 PASS on both executors (`evidence/scenario-runs.md`, step 4). | Met | - |
| AC-011 | REQ-010 | Given a forty-line reply at 80x24, When the transcript draws, Then its last row reads `↓ <n> more lines · Ctrl+O read all` and a reply that fits draws none | The two tests failed first (`evidence/red/more-below-marker.txt`) and pass. Shot `03-chat-tall-80x24.png` reads `↓ 27 more lines`. BOT-128 PASS on both executors. | Met | - |
| AC-012 | REQ-011 | Given the system theme, When the terminal sends a mode-2031 dark or light report, split across writes or between keys, Then the frame redraws for that side at once, every key, paste and mouse event around it lands as typed, the reports are off on every way out, and `--theme` or a terminal that sends no report keeps the frame | Q164 build: the filter tests in `src/input/filter.rs` (split at every byte, interleaved keys, every other sequence byte for byte, a paste whole, the hold) and the copy-thread test in `src/input/mod.rs` pass; the pty cases `interposer_puts_a_pseudo_terminal_on_stdin` (red against the Q163 build, `evidence/red/interposer-pty.txt`), `interposer_holds_a_report_cut_after_its_escape`, `interposer_passes_a_paste_with_escapes_whole`, `interposer_hands_the_real_terminal_to_the_editor`, `interposer_passes_a_resize_at_the_new_size`, `interposer_ctrl_z_stops_and_continues_a_following_screen` and `scheme_reports_retheme_the_frame_and_lose_no_key` pass, and `interposer_holds_a_report_split_for_a_tenth_of_a_second` and `a_report_to_a_screen_that_does_not_follow_loses_no_key`, red on the first Q164 build after the BOT-129 stub run found them (`evidence/red/interposer-slow-split-and-unasked.txt`), pass; `tests/interposer.rs` proves the restore after a panic, a clean return and bytes left in the slave's output (red with the restore taken out, `interposer-restore.txt`); `keys_go_through_crossterms_own_reader` (red, `interposer-architecture.txt`) passes. Review r2: an Esc followed within 5 ms by a mouse report, an arrow key or a paste reaches unmodified crossterm as Esc and that one event (`an_esc_then_a_sequence_reaches_crossterm_as_two_events`, red with 22 events, `evidence/red/r2-esc-then-sequence.txt`), and a pause drops a held report prefix so the first keys after the resume pass alone (`a_pause_drops_a_held_report_prefix`, red under review r3 with `ESC [ ? 9 9 z a b` on the slave, `evidence/red/r3-pause-drops-prefix.txt`; the r2 form of the case was red in `r2-pause-prefix-and-copy-cases.txt`). Q163 before it: the parser tests, `tests/panes/ground.rs`, `scheme_reports_are_off_on_every_way_out_and_back_on_after` and the pty test failed first (`evidence/red/scheme-report-parser.txt`, `scheme-report-retheme.txt`, `scheme-reports-guard.txt`, `scheme-report-pty.txt`). Shots `evidence/screens/q163/` 01 to 03 draw `48;2;48;48;48`, `48;2;218;218;218`, then `48;2;48;48;48` again, with the composer at `abc`, `abcdefghi` and `abcdefghijkl`. BOT-129 PASS on the stub and on cli-pi `glm-5.3-flash` (`evidence/scenario-runs.md`, Q163 table); after Q164 BOT-129 PASS on both executors (Q164 table). | Met | - |
| AC-013 | REQ-012 | Given runtime payloads with `progress` and `waitingElsewhere`, When the screen draws, Then a working row draws its progress, the strip reads `<n> waiting elsewhere` and the menu offers `stop` | The field, progress, count and menu tests failed first and pass. Shots 01, 02 and 04. With child 005 merged, BOT-130 PASS on the stub and on cli-pi `glm-5.3-flash` with every signal run: the progress line, `1 waiting elsewhere`, both greps, the menu, the confirm and the stop landing as `stopped-by-operator` (`evidence/scenario-runs.md`, Q164 table). | Met | - |
| AC-009 | - | Given the closed lane, When the coordinator runs its review, Then no P0 or P1 stays open | `review-closeout-007-r1.md`: PASS, 0 P0, 0 P1, 6 P2, all six resolved (`implementation-summary.md`, review r1 findings), F1's start-up leftover fixed under Q164. `review-closeout-007-r2.md`: REVISE, 0 P0, 1 P1, 5 P2, F1 to F5 fixed red first in `a13cac19da9` and F6 history only. `review-closeout-007-r3.md`: PASS, 0 P0, 0 P1, 1 P2; its N1 is fixed red first in the close commit (`evidence/red/r3-pause-drops-prefix.txt`). No P0 or P1 stays open. | Met | - |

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

Every row is Met. Review r3 passed with no P0 or P1, and its one P2 is fixed.
<!-- /ANCHOR:closure -->
