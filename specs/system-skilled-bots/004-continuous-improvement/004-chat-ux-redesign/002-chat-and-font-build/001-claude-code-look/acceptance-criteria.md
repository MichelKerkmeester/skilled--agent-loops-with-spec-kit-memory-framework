---
title: "Acceptance Criteria: Claude Code look for the bots screen"
description: "The criteria this packet must satisfy before it may be closed, each one met, waived by a decision record, or superseded by one."
trigger_phrases:
  - "claude code look acceptance criteria"
importance_tier: "important"
contextType: "implementation"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/004-continuous-improvement/004-chat-ux-redesign/002-chat-and-font-build/001-claude-code-look"
    last_updated_at: "2026-12-07T15:20:42Z"
    last_updated_by: "scaffold"
    recent_action: "Authored the acceptance criteria for this packet"
    next_safe_action: "Meet, waive or supersede the open criteria"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "scaffold-001-claude-code-look"
      parent_session_id: null
    completion_pct: 0
    open_questions: []
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: acceptance-criteria | v2.4 -->
# Acceptance Criteria: Claude Code look for the bots screen

<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->

> This document decides whether the packet may close. A packet is closeable when
> every row below is `Met`, `Waived` or `Superseded`. A `Waived` or `Superseded`
> row MUST name an ADR that exists in `decision-record.md`.

---

<!-- ANCHOR:metadata -->
## 1. METADATA

**Packet:** system-skilled-bots/004-continuous-improvement/004-chat-ux-redesign/002-chat-and-font-build/001-claude-code-look
**Level:** 2
**Status:** Complete
**Date:** 2026-12-07
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:criteria -->
## 2. CRITERIA

One row per criterion. `AC-ID` is stable once written: supersede a criterion, never renumber it. A new row takes the highest AC-ID plus one.

| AC-ID | REQ | Given / When / Then | Verification | Status | Waiver |
|-------|-----|---------------------|--------------|--------|--------|
| AC-001 | REQ-001 | Given the system and dark sheets, When the sheet test runs, Then `dim` is xterm 145, `accent` and `working` 153, the selection 189 and `needs_you` 174, with matching 24-bit values | `cargo test --locked style::` output and the test name. Observed: `style::sheet::tests::dark_page_inks_hold_the_agent_app_roles ... ok` in the gate at `1f4d9886cd8` | Met | - |
| AC-002 | REQ-002 | Given a chat with two of your messages and a reply, When it is drawn at 132x30, Then the golden shows no box, a `▎` bar with a sender row under it and a `●` reply mark | The chat golden diff and `cargo test --test golden`. Observed: `golden_chat ... ok`; `tests/golden/chat.txt` holds no `┌` or `└`, and BOT-185 read `▎ hello look` and `● look answer` at 132x30 | Met | - |
| AC-003 | REQ-003 | Given a ten-line draft, When the input is drawn, Then it shows six rows in a rounded frame naming the bot and `↑ 4 more lines` | The composer test and `rg -n "COMPOSER_MAX_ROWS: usize = 6" bots-tui/src/style/metrics.rs`. Observed: `a_ten_line_draft_shows_six_rows_and_counts_the_four_above ... ok`; `rg` prints `COMPOSER_MAX_ROWS: usize = 6`; BOT-185 read `↑ 4 more lines` and six rows | Met | - |
| AC-004 | REQ-004 | Given widths 80 and 132 and a folder with no `.git`, When the status line is drawn, Then 80 drops the keys and the folder drops the branch with no error | The status line tests. Observed: `a_wide_line_names_the_branch_the_count_the_keys_and_what_waits`, `a_narrow_line_drops_the_keys`, `the_branch_is_read_only_where_a_branch_is_out` all `ok` | Met | - |
| AC-005 | REQ-005 | Given the whole crate, When `cargo test --locked` runs, Then it exits 0 with the 80x24, 16-colour and ASCII frames passing | The suite output with its pass count. Observed: `cargo test --locked --no-fail-fast` exit 0, passed 1248 failed 0, the tiers, 80x24 and ASCII goldens included | Met | - |
| AC-006 | REQ-006 | Given each of the four tabs, When drawn, Then the bot list shows one thin rule and no box corner | The four tab goldens. Observed: `golden_tiers ... ok`; its 140x40 frames show the list behind one rule with no box on Activity, Inbox, Routines and Chat (lines 448, 2545, 4461, 6137) | Met | - |
| AC-007 | REQ-007 | Given a reply taller than its window, When drawn, Then the chip reads `N lines above · PgUp` | The scroll marker test. Observed: `components::scroll_marker::tests::the_earlier_chip_counts_the_lines_above ... ok` | Met | - |
| AC-008 | REQ-008 | Given `--nerd-font`, no flag, and `--ascii`, When the empty chat is drawn, Then it shows the icon, today's mark and the stand-in in turn | The glyph tier test. Observed: `an_icon_draws_only_under_the_nerd_font`, `the_heading_opens_on_the_bot_icon_under_the_nerd_font` `ok`; BOT-185 read both icons only under `--nerd-font` and `non-ascii cells: 0` under `--ascii` | Met | - |
| AC-009 | REQ-009 | Given the look scenario, When an external executor CLI runs it, Then its verdict is PASS and recorded | The executor run log and `goal.md` section 4. Observed: A cli-pi DeepSeek V4.1 Flash worker ran BOT-185: PASS on the stub and PASS on cli-pi llmgateway `glm-5.3-flash`, proven by its pi session log (`scratch/bot-185-verdict.md`, `goal.md` §4) | Met | - |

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

Every row is Met against the gate at `1f4d9886cd8` and the BOT-185 runs.
<!-- /ANCHOR:closure -->
