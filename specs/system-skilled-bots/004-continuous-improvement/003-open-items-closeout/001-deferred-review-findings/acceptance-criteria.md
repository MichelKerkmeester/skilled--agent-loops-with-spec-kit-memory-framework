---
title: "Acceptance Criteria: Phase 1: deferred-review-findings"
description: "The criteria this packet must satisfy before it may be closed, each one met, waived by a decision record, or superseded by one."
trigger_phrases:
  - "deferred review findings acceptance"
  - "osc 8 link bytes acceptance"
importance_tier: "important"
contextType: "implementation"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/004-continuous-improvement/003-open-items-closeout/001-deferred-review-findings"
    last_updated_at: "2026-12-05T16:20:00Z"
    last_updated_by: "scaffold"
    recent_action: "Authored the acceptance criteria for this packet"
    next_safe_action: "Meet, waive or supersede the open criteria"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "89ccf26b-46fe-4aad-ab79-61aad588531b"
      parent_session_id: null
    completion_pct: 90
    open_questions: []
    answered_questions: []
---
# Acceptance Criteria: Phase 1: deferred-review-findings

<!-- SPECKIT_LEVEL: 2 -->

<!-- SPECKIT_TEMPLATE_SOURCE: acceptance-criteria | v2.4 -->
<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->

> This document decides whether the packet may close. A packet is closeable when
> every row below is `Met`, `Waived` or `Superseded`. A `Waived` or `Superseded`
> row MUST name an ADR that exists in `decision-record.md`.

---

<!-- ANCHOR:metadata -->
## 1. METADATA

**Packet:** 001-deferred-review-findings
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
| AC-001 | REQ-001 | Given a 120 by 40 frame of 100-character links, When it draws through the screen's backend, Then it sends at most one open per row and every open has its close | `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/pane_frame.rs:1107` `dl_11_a_long_link_costs_one_pair_per_row`: red `4000 opens for 40 linked rows`, green `2 passed` with `dl_11_a_redrawn_link_closes_every_open`; 8856 bytes against 4296 plain, where it cost 460296 | Met | - |
| AC-002 | REQ-002 | Given a send out from the bot's own conversation, When the operator moves to another conversation of the same bot and the send fails, Then the line goes into no draft there | `.skilled/skills/system-skilled-bots/runtime/bots-tui/tests/chat.rs:3187` `tx_06_a_failed_line_returns_only_to_the_conversation_it_was_sent_from`: red `another conversation's draft took the failed line: "hi"`, green with the chat binary at 162 passed; the producer side is `src/data.rs:939` `chat_job_reply_names_the_conversation_it_was_sent_in`, red `left: None right: Some("side")` with the worker mutated to drop the field, green after | Met | - |
| AC-003 | REQ-003 | Given the finished crate, When the whole gate runs, Then the suite, fmt and clippy exit 0 | `.skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml:1` suite through `suite-lock.sh`: 1093 passed, 0 failed, 1 ignored over 14 binaries, exit 0 (baseline 1090; 1092 at `4a6e2dd831f`, plus the worker test after review r1); `cargo fmt --check` exit 0; clippy `--all-targets -- -D warnings` exit 0 | Met | - |
| AC-004 | REQ-004 | Given a crate with an authored `Chat_Mockups.md`, When the packager checks names, Then it warns on that file and on nothing cargo owns | `.skilled/skills/sk-doc/scripts/tests/test_package_skill_regressions.py:835`: red 1 failed, green 49 passed; the bots skill `--check` prints `Result: PASS` with 23 kebab warnings before and after, none under the crate | Met | - |
| AC-005 | REQ-005 | Given the redirect census, When a `crates/` cite is resolved, Then it points at `.skilled/skills/system-skilled-bots/runtime/` | `.skilled/skills/sk-doc/shared/scripts/cite-drift-redirects.json:3913`; JSON parses, `cite-drift-gate.mjs --base HEAD` exit 0 (294 older citations before and after), gate tests 5 of 5 and scan tests 67 of 67 | Met | - |
| AC-006 | REQ-006 | Given the crate's folder items, When each is narrowed where the compiler allows, Then only items another folder calls stay `pub(crate)` | `specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/010-ui-architecture/design/ui-architecture.md:629`; the `git grep` count in `spec.md` Measured Behavior gives 137 folder items at `pub(crate)` before, 18 after; 145 `pub(crate)` lines in Rust files before, 25 after; clippy `-D warnings` exit 0 | Met | - |
| AC-007 | REQ-007 | Given the open rows of 020.006 and 020.007, When their amended checks run, Then each prints what its row says and both folders validate strict | `specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/006-history-and-search/tasks.md:194` and `specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/007-composer-extras/tasks.md:196`; the sha checks print `8` of 8 and `10` of 10, no open P0 row in either, both `RESULT: PASSED` | Met | - |
| AC-008 | REQ-008 | Given BOT-089 and BOT-090, When each runs with the stub and with an external executor driven by a cli-pi worker, Then each run is PASS or a SKIP naming its blocker | `specs/system-skilled-bots/004-continuous-improvement/003-open-items-closeout/001-deferred-review-findings/evidence/scenario-runs.md:7` four PASS rows, stub and external `glm-5.3-flash` for each; validator `scenarios=90 ... violations=0` | Met | - |
| AC-009 | REQ-009 | Given commit `9f18a27505c`, When the summary is read, Then it names the misleading message | `specs/system-skilled-bots/004-continuous-improvement/003-open-items-closeout/001-deferred-review-findings/implementation-summary.md:120` | Met | - |
| AC-010 | REQ-003 | Given the child's commit, When the coordinator's Opus medium review reads it, Then it leaves no open P0 or P1 | `review-closeout-001-r1.md` in the build state folder: opus, medium, pass, P0 0, P1 0, P2 4; the four P2s fixed in the follow-up commit | Met | - |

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

Every row is Met. The coordinator's review r1 passed with no P0 or P1, and its four P2s are fixed in the follow-up commit.
<!-- /ANCHOR:closure -->
