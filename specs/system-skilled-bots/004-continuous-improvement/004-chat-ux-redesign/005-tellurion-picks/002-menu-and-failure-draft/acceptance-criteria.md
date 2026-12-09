---
title: "Acceptance Criteria: Phase 2: menu-and-failure-draft"
description: "The criteria this packet must satisfy before it may be closed, each one met, waived by a decision record, or superseded by one."
trigger_phrases:
  - "menu and failure draft acceptance criteria"
importance_tier: "important"
contextType: "implementation"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/004-continuous-improvement/004-chat-ux-redesign/005-tellurion-picks/002-menu-and-failure-draft"
    last_updated_at: "2026-12-08T12:00:00Z"
    last_updated_by: "close-out"
    recent_action: "Set every criterion Met with observed evidence"
    next_safe_action: "Start 003-focus-and-health-page"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "scaffold-002-menu-and-failure-draft"
      parent_session_id: null
    completion_pct: 100
    open_questions: []
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: acceptance-criteria | v2.4 -->
# Acceptance Criteria: Phase 2: menu-and-failure-draft

<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->

> This document decides whether the packet may close. A packet is closeable when
> every row below is `Met`, `Waived` or `Superseded`. A `Waived` or `Superseded`
> row MUST name an ADR that exists in `decision-record.md`.

---

<!-- ANCHOR:metadata -->
## 1. METADATA
<!-- FILL: Fill the packet id, the level, the status and the date. GOOD: `004-rotate-logs-keep`. Level 1. Draft. 2026-10-24. WEAK: Packet TBD. -->

**Packet:** `002-menu-and-failure-draft`
**Level:** 2
**Status:** Complete
**Date:** 2026-12-08
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:criteria -->
## 2. CRITERIA
<!-- FILL: Write one row per requirement. The Then clause names a command. GOOD: AC-001: When `--keep 3` runs, Then `ls logs/archive | wc -l` prints 3. WEAK: The feature works. -->

One row per criterion. `AC-ID` is stable once written: supersede a criterion, never renumber it. A new row takes the highest AC-ID plus one.

| AC-ID | REQ | Given / When / Then | Verification | Status | Waiver |
|-------|-----|---------------------|--------------|--------|--------|
| AC-001 | REQ-001 | Given two waiting items of two bots, When the command menu opens on the Chat tab, Then it lists `answer` twice with the details `<bot shown name>: <question>`, oldest question first, after the `bot` command and before the first key, and with no waiting item it lists no `answer` | `cargo test --release --locked --manifest-path C/Cargo.toml --lib attention_tests` passes the menu-listing test. Observed 2026-12-08: `cargo test --release --locked --manifest-path C/Cargo.toml --lib attention_tests` printed `test result: ok. 20 passed; 0 failed`, covering `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/attention_tests.rs:698` (two `answer` entries, `gamma: Question i1?` then `beta: Merge?[31m now?`, between `bot` and the first key, an empty question listed as `gamma: `, and none with nothing waiting) | Met | - |
| AC-002 | REQ-002 | Given that menu, When the second `answer` entry is chosen with Enter, Then the menu is closed, the Inbox tab is active with that item selected and its prompt open, and the returned effects hold no `Effect::Answer` | `cargo test --release --locked --manifest-path C/Cargo.toml --lib attention_tests` passes the menu-landing test. Observed 2026-12-08: the same `--lib attention_tests` run passed `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/attention_tests.rs:748`, which chooses the `beta` answer with Enter and asserts the menu closed, the Inbox tab, the row and the prompt `Alt+N` lands on, and no writing effect | Met | - |
| AC-003 | REQ-003 | Given the menu on a list tab, When `nw` is typed, Then `Alt+N next waiting` is listed as an initials hit after every entry that holds `nw` in a run, and a needle that matches nothing in a run or by initials lists nothing | `cargo test --release --locked --manifest-path C/Cargo.toml --test render_keys` passes the initials ranking test. Observed 2026-12-08: `cargo test --release --locked --manifest-path C/Cargo.toml --test render_keys` printed `test result: ok. 129 passed; 0 failed`, covering `.skilled/skills/system-skilled-bots/runtime/bots-tui/tests/render_keys.rs:4978` (`nwdesk: Is it pinned?`, then `digest: Can you unwrap it?`, then `Alt+N next waiting`, and `qz` lists nothing) and `.skilled/skills/system-skilled-bots/runtime/bots-tui/tests/render_keys.rs:5038` (an initials hit arms no row) | Met | - |
| AC-004 | REQ-004 | Given an initials hit and a contiguous hit, When the menu draws them, Then each initial of the first and the whole run of the second are in the menu's bold style, and no other letter of the name is | `cargo test --release --locked --manifest-path C/Cargo.toml --lib palette_panel` passes the bold-letters test. Observed 2026-12-08: `cargo test --release --locked --manifest-path C/Cargo.toml --lib palette_panel` printed `test result: ok. 6 passed; 0 failed`, covering `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/palette_panel.rs:345` | Met | - |
| AC-005 | REQ-005 | Given a selected failed Activity row of a chat bot with a run id and a reason, When `a` is pressed, Then the Chat tab shows that bot, the composer holds `Run <run id> failed: <reason> (<detail>). What went wrong?` in typing mode, and the effects send nothing; the same key on the Routines tab drafts from the shown bot's last run | `cargo test --release --locked --manifest-path C/Cargo.toml --lib attention_tests` passes the failure-draft tests. Observed 2026-12-08: the `--lib attention_tests` run passed `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/attention_tests.rs:858` (`Run r9 failed: timeout (budget). What went wrong?` in typing mode, no writing effect, the bare `Run r9 failed. What went wrong?`) and `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/attention_tests.rs:887` (from the Chat tab, `Run r1 failed: hub-down (hub). What went wrong?`) | Met | - |
| AC-006 | REQ-006 | Given a composer already holding a draft, When `a` is pressed, Then with no stash the old draft moves to the stash and a notice names `Ctrl+S`, and with a stash held the draft and stash are unchanged and a notice says so | `cargo test --release --locked --manifest-path C/Cargo.toml --lib attention_tests` passes the set-aside test. Observed 2026-12-08: the `--lib attention_tests` run passed `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/attention_tests.rs:910` (the old draft moves to the stash with a notice naming `Ctrl+S`, a second press sets nothing more aside, and with a stash held both stay and the notice says `not written`) | Met | - |
| AC-007 | REQ-007 | Given a failed run of a chat bot in reach, When the footer, help and menu draw, Then each lists `a ask`, and on a done row or for a bot that is not a chat bot none does and `a` changes nothing | `cargo test --release --locked --manifest-path C/Cargo.toml --lib attention_tests` passes the key-reach test. Observed 2026-12-08: the `--lib attention_tests` run passed `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/attention_tests.rs:858` (a bot the Chat tab cannot reach leaves `a` doing nothing) and `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/attention_tests.rs:887` (a calm last run draws no `a ask`), and the `--test render_keys` run passed `.skilled/skills/system-skilled-bots/runtime/bots-tui/tests/render_keys.rs:5054` (footer, help and menu list `a ask` on a failed row and none does on a done row) | Met | - |
| AC-008 | REQ-008 | Given the finished change, When the gates run, Then every `test result` line reads `ok`, clippy prints no warning, and `write-frames.sh` exits 0 with no `still failing:` line | `cargo test --release --locked --manifest-path C/Cargo.toml 2>&1 \| grep -E '^test result\|FAILED\|panicked'`, `cargo clippy --release --locked --manifest-path C/Cargo.toml --all-targets -- -D warnings` and `bash C/design/write-frames.sh` (gate script `.skilled/skills/system-skilled-bots/runtime/bots-tui/design/write-frames.sh:3`). Observed 2026-12-08 on the final code: three runs in a row of `cargo test --release --locked --manifest-path C/Cargo.toml` each exited 0 and printed 16 `test result: ok` lines, library `640 passed; 0 failed`, and no `FAILED` or `panicked` line; clippy with `-D warnings` exited 0 with no warning; `bash C/design/write-frames.sh` exited 0 with no `still failing:` line and left `.skilled/skills/system-skilled-bots/runtime/bots-tui/design/mockups.md` byte-identical | Met | - |
| AC-009 | REQ-009 | Given the playbook, When it is searched for a quoted menu list, match highlight, footer row or help row, Then no expected signal is made wrong by the change, and the package validates | The playbook search in `tasks.md` T013 and `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-bots`. Observed 2026-12-08: `rg -n 'Commands +[0-9]+ of [0-9]+\|Alt\+N next waiting\|answer \|a ask' P` matched 62 leaves. Without the prose word `answer `, the pattern matched three lines: `.skilled/skills/system-skilled-bots/manual-testing-playbook/terminal-screen/next-waiting-and-advance.md:176`, a source-file row naming the `Alt+N next waiting` key rows, and `.skilled/skills/system-skilled-bots/manual-testing-playbook/terminal-screen/help-and-command-menu.md:43` and `.skilled/skills/system-skilled-bots/manual-testing-playbook/terminal-screen/help-and-command-menu.md:121`, which count twenty-one Chat tab entries in a world of one bot with no waiting item and a stub executor that answers `stub done`, so no `answer` entry and no `a ask` joins that list. No leaf quotes a menu list, highlight, footer row or help row the change makes wrong; and `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-bots` printed `PASS package=system-skilled-bots tier=FAIL_CLOSED scenarios=165 categories=19 operator=159 routing_gold_excluded=6 violations=0 warnings=0` | Met | - |
| AC-010 | REQ-010 | Given the question `refresh the docs?` waiting, When `ref` is typed in the menu and Enter pressed, Then `r refresh` is listed first and armed, the `answer` entry is still listed, Enter refreshes, and no prompt opens; and with `docs` typed the answer is listed but nothing is armed | `cargo test --release --locked --manifest-path C/Cargo.toml --lib a_question_word` passes, and fails against the old matcher. Observed 2026-12-08: it printed `test result: ok. 1 passed; 0 failed` for `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/attention_tests.rs:783` against the fix at `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/state/palette.rs:298`; with the answer arm of that fix removed it failed with `left: Some(Answer(ItemId("i1")))`, `right: Some(Key("r refresh"))` | Met | - |
| AC-011 | REQ-011 | Given the four skill documents that list keys or describe the command menu, When each is searched, Then each names the `a` key, the `answer` entries and first-letters matching, and each sentence matches the code | `rg -c` over `USER-GUIDE.md`, `skilled-bot-status/references/terminal-screen.md`, `feature-catalog/terminal-screen/terminal-screen.md` and `runtime/bots-tui/README.md`, then a read against `failed_draft`, `draft_failed_run`, `palette_listed` and `palette_armed`. Observed 2026-12-08: the `a` key counted 2, 1, 1 and 1 lines, `answer` 7, 5, 1 and 3, and first-letters matching 3, 1, 1 and 1; the key rows stand at `.skilled/skills/system-skilled-bots/USER-GUIDE.md:1263`, `.skilled/skills/system-skilled-bots/USER-GUIDE.md:1284`, `.skilled/skills/system-skilled-bots/skilled-bot-status/references/terminal-screen.md:107` and `.skilled/skills/system-skilled-bots/runtime/bots-tui/README.md:161` | Met | - |
| AC-012 | REQ-012 | Given the three tests that failed under load, When each cause is fixed and the suite runs three times, Then each has a named cause with its fix at `file:line`, and every run reads `ok` | The causes and fixes in implementation-summary.md, two and three `pty_smoke` copies run at once, and three full suite runs. Observed 2026-12-08: the start-up sweep that held back the first frame now runs on a thread at `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/lib.rs:433`, the case that read `starts.log` at one instant waits for it at `.skilled/skills/system-skilled-bots/runtime/bots-tui/tests/pty_smoke.rs:3050`, the stale-draft check waits at `.skilled/skills/system-skilled-bots/runtime/bots-tui/tests/pty_smoke.rs:3160`, and the refresh fallback case at `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/cli/mod.rs:345` keeps the suite's 10-second deadline while `.skilled/skills/system-skilled-bots/runtime/bots-tui/tests/fixtures/bots:200` holds the refresh until that deadline kills it; before the sweep fix two copies at once failed 18 and then 1 of 37 cases, `dl_03_a_piped_stdout_gets_no_bracket` in each, and after it two copies and then three copies each printed `test result: ok. 37 passed; 0 failed`; the three full suite runs each exited 0 with 16 `test result: ok` lines | Met | - |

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
<!-- FILL: Write Yes or No and one sentence. Name a criterion by its id only when it blocks closure. Never write a count of criteria or an id range, because every added row makes it wrong. GOOD: No. AC-002 is unmet. WEAK: All eight criteria AC-001 to AC-008 are met. -->

**Closeable:** Yes

Every criterion is Met with the evidence observed on 2026-12-08 after the review gate's suggestion and the operator's three additions were done, and no row is waived or superseded.
<!-- /ANCHOR:closure -->
