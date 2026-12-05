---
title: "Acceptance Criteria: Phase 6: terminal-ux-recommendations"
description: "The criteria this packet must satisfy before it may be closed, each one met, waived by a decision record, or superseded by one."
trigger_phrases:
  - "terminal ux acceptance"
  - "next waiting key acceptance"
  - "bots column attention acceptance"
  - "notice by item acceptance"
importance_tier: "important"
contextType: "implementation"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/004-continuous-improvement/003-open-items-closeout/006-terminal-ux-recommendations"
    last_updated_at: "2026-12-05T17:19:40Z"
    last_updated_by: "closeout-006-crate"
    recent_action: "Authored the acceptance criteria for this packet"
    next_safe_action: "Meet, waive or supersede the open criteria"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "scaffold-006-terminal-ux-recommendations"
      parent_session_id: null
    completion_pct: 90
    open_questions: []
    answered_questions: []
---
# Acceptance Criteria: Phase 6: terminal-ux-recommendations

<!-- SPECKIT_LEVEL: 2 -->

<!-- SPECKIT_TEMPLATE_SOURCE: acceptance-criteria | v2.4 -->
<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->

> This document decides whether the packet may close. A packet is closeable when
> every row below is `Met`, `Waived` or `Superseded`. A `Waived` or `Superseded`
> row MUST name an ADR that exists in `decision-record.md`.

---

<!-- ANCHOR:metadata -->
## 1. METADATA

**Packet:** `006-terminal-ux-recommendations`
**Level:** 2
**Status:** In Progress
**Date:** 2026-12-05
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:criteria -->
## 2. CRITERIA

One row per criterion. `AC-ID` is stable once written: supersede a criterion, never renumber it. A new row takes the highest AC-ID plus one.

| AC-ID | REQ | Given / When / Then | Verification | Status | Waiver |
|-------|-----|---------------------|--------------|--------|--------|
| AC-001 | REQ-001 | Given two questions waiting and the Chat tab shown, When the operator presses `Alt+N`, again, and then answers the prompt it opened, Then the Inbox tab opens the oldest question, the next press moves on and wraps, and a landed answer opens the next waiting one | `cargo test --locked --lib attention_tests` passed `alt_n_opens_the_next_waiting_item_from_anywhere`, which also reverses the inbox rows and still gets the oldest, and `a_landed_answer_moves_on_only_after_the_next_key`. BOT-100 PASS on the stub and on cli-pi (`evidence/scenario-runs.md`): `pb-ask-a`, then `pb-ask-b`, then wrap; after one `y` the `pb-ask-b` prompt opened by itself and after the second the status row read `nothing waits on you`. Test at `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/attention_tests.rs:99`; runs at `evidence/scenario-runs.md:7`. Review r1 P2-2: a half-typed answer survives the walk, `alt_n_keeps_a_half_typed_answer` red then green (`evidence/r1/red-runs.md`), and BOT-100 Turn 3b PASS on both executors (`evidence/r1/scenario-runs.md`). | Met | - |
| AC-002 | REQ-002 | Given one bot waiting and one idle, When the column draws and the operator presses `Alt+J`, `Alt+K` or clicks a bot line, Then the waiting bot stands first and each key or click changes the shown bot | `the_bots_column_sorts_by_attention` and `a_click_or_alt_j_k_selects_a_bot` passed. BOT-101 PASS on both executors: `Bots 2`, `pb-zed` above `pb-alpha`, the caption alternated and wrapped, and the click at column 7 row 8 made it read `pb-alpha`. Test at `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/attention_tests.rs:166`; runs at `evidence/scenario-runs.md:9`. Review r1 P2-1: a shown failed bot keeps its place until the next status read, `alt_j_walks_past_an_unseen_bot_without_skipping` red then green, BOT-101 rerun PASS on both executors (`evidence/r1/scenario-runs.md`). Review r2 N3: the held place now lasts until any other key or click ends the walk, not until the next status read, `alt_j_keeps_its_order_across_a_status_read` red (`["w", "f", "w", "x", "y"]`) then green. | Met | - |
| AC-003 | REQ-003 | Given a run that ends while another bot is shown, When the next status read lands, Then the bot line ends with `new` and the tab bar reads `Activity (1)` until that bot is shown | `an_unseen_run_counts_on_the_activity_tab_until_its_bot_is_shown` passed, including a bot a later read names for the first time. BOT-102 PASS on both executors: `1 Activity (1)` and `pb-note              new` within four polls, both gone after `Alt+J`. Test at `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/attention_tests.rs:232`; runs at `evidence/scenario-runs.md:11`. | Met | - |
| AC-004 | REQ-004 | Given `--bell-failed`, When a question parks and another bot's run fails, Then one notice names the bot and question, one names the failed run, and no notice says `waiting` | `cargo test --locked --test end_to_end` passed 22 of 22, among them `a_new_item_posts_even_when_the_count_stays_level`, `a_failure_notice_rings_as_a_failed_run_beside_the_question`, `a_failed_run_posts_only_with_the_failed_kind_on` and `kitty_gets_an_osc99_notice`. BOT-103 printed `asks=1 failed=1 count=0` on the stub and on cli-pi. Test at `.skilled/skills/system-skilled-bots/runtime/bots-tui/tests/end_to_end.rs:400`; runs at `evidence/scenario-runs.md:13`. | Met | - |
| AC-005 | REQ-005 | Given a selected needs-you row on Activity and the Inbox tab, When the footer draws, Then line 1 leads with `Enter answer` or `Enter open` and line 2 reads `/ commands · ? help · Ctrl+D exit` | `the_footer_leads_with_the_selected_rows_action` passed. BOT-104 PASS on both executors with those exact lines and `Enter` opening the `pb-ask` prompt. Test at `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/attention_tests.rs:265`; runs at `evidence/scenario-runs.md:15`. | Met | - |
| AC-006 | REQ-006 | Given a reply holding a markdown link, When the transcript draws it, Then the row reads its text then its target in parentheses and the raw transcript keeps the link | `a_link_draws_its_text_then_its_target` and `markdown_link_draws_its_text_then_its_target` passed. BOT-105 PASS on both executors: `the handbook (https://example.com/docs)` drawn, no `[the handbook]` or `](https://` drawn. Tests at `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/text/markdown.rs:1172` and `.skilled/skills/system-skilled-bots/runtime/bots-tui/tests/conversations.rs:131`; runs at `evidence/scenario-runs.md:17`. | Met | - |
| AC-007 | REQ-007 | Given every changed frame, golden and doc, When the crate gates and the playbook validator run, Then each passes | The suite through `suite-lock.sh` printed 1118 passed, 0 failed, 1 ignored over 15 targets with `EXIT 0`, against the 1101 the merged head passed. `cargo fmt --check` exit 0, clippy `-D warnings` clean. The validator printed `PASS ... scenarios=98 ... violations=0 warnings=0`. Validator index row at `.skilled/skills/system-skilled-bots/manual-testing-playbook/manual-testing-playbook.md:756`. After review r2 the suite printed 1123 passed, 0 failed, 1 ignored over 15 targets, `EXIT 0`, fmt and clippy clean. After review r1 it printed 1121 passed, 0 failed, 1 ignored over 15 targets, `EXIT 0`, fmt and clippy clean, validator `violations=0`. | Met | - |
| AC-009 | REQ-008 | Given a chat send on the Chat tab and a background run that ends while the Chat tab is shown, When the send returns or the next poll lands, Then the status row reads `✓ <bot> done` for one five-second window and then the read age | `the_finish_line_draws_on_the_chat_tab` and `a_finished_send_holds_its_window_once` failed first (`evidence/red-runs.md`) and pass. BOT-070 PASS on both executors: ` ✓ pb-chat done` on the Chat tab for 4.7 to 5.0 seconds on the stub and 4926 ms on cli-pi, then `Activity read <age>`. BOT-075 PASS on both. Tests at `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/attention_tests.rs:296` and `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/attention_tests.rs:337`; runs at `evidence/scenario-runs.md:30`. Review r1 P1-1: a send's run is named once however late the next read lands, `a_finished_send_is_named_once_when_the_read_lands_late` red at 16 s (`Some(21000)` against `Some(15000)`) then green, BOT-070 rerun PASS on both executors. Review r2 N1: the note is kept by the send's own run, the first run of its bot that began no earlier than the send, so `a_send_leaves_another_run_of_its_bot_to_finish_on_its_own` (red `Some(15000)` against `Some(78000)`) passes and a scheduled run of the same bot still draws its finish. | Met | - |
| AC-008 | - | Given the closed lane, When the coordinator runs its review, Then no P0 or P1 stays open | Review r1 returned REVISE 0/1/4 and review r2 REVISE 0/0/3 (`.skilled/skills/.state/openbot-build/review-closeout-006-r1.md` and `-r2.md`, outside the repository). The r1 findings were fixed in `42a7fb3062c`. The r2 findings N1 and N3 were fixed in `5ffd6c9cdcf`, each red first (`evidence/r2/red-runs.md:1`), and N2 is closed by the reruns from a clean build of that commit (`evidence/r2/scenario-runs.md:1`). No P0 or P1 stays open. | Met | - |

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

Every row is Met. AC-008 closed after review r2 and the fixes it asked for.
<!-- /ANCHOR:closure -->
