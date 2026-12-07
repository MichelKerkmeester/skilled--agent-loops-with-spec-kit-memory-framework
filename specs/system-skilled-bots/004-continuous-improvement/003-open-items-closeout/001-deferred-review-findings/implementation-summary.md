---
title: "Implementation Summary"
description: "A reply of long links now costs one OSC 8 pair per row instead of one per cell, a failed chat line returns only to its own conversation, and the crate lane's other deferred findings and open checklist rows are closed."
trigger_phrases:
  - "deferred review findings implementation summary"
importance_tier: "normal"
contextType: "implementation"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/004-continuous-improvement/003-open-items-closeout/001-deferred-review-findings"
    last_updated_at: "2026-12-05T16:30:00Z"
    last_updated_by: "claude-opus"
    recent_action: "Fixed the four P2s of review r1 and pointed the closed 020 records at the fix"
    next_safe_action: "Coordinator merges the lane"
    blockers: []
    key_files:
      - ".skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/pane_frame.rs"
      - ".skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/chat.rs"
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "89ccf26b-46fe-4aad-ab79-61aad588531b"
      parent_session_id: null
    completion_pct: 100
    open_questions: []
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: impl-summary-core | v2.4 -->
# Implementation Summary

<!-- SPECKIT_LEVEL: 2 -->
<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->

---

<!-- ANCHOR:metadata -->
## Metadata

| Field | Value |
|-------|-------|
| **Spec Folder** | 001-deferred-review-findings |
| **Completed** | 2026-12-05 |
| **Level** | 2 |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:what-built -->
## What Was Built

A chat reply full of long links no longer floods the terminal: a 120 by 40 frame of 100-character links costs 8856 bytes where it cost 460296. A chat line whose send fails after you moved to another conversation of the same bot stays out of that conversation's draft, so `Enter` can no longer send it where it was never written.

### Phase 1: deferred-review-findings

The screen now draws through `LinkRuns`, a thin backend wrapper. Each link cell still holds its own whole OSC 8 pair, which keeps the split-link fix of 020.011 intact, and the wrapper joins the neighbouring same-target cells of one draw into one open, the characters and one close. The chat send's reply now names the conversation it was written in, so a failed line goes back only to its own bot and conversation. The packager's name check now walks into a crate and skips only cargo's own names and `target/`. The `crates/` citation redirect names the runtime folder. Under Q143 every folder item the compiler accepts narrower is narrowed, and the open rows of 020.006 and 020.007 are ticked on checks that can pass.

### Files Changed

| File | Action | Purpose |
|------|--------|---------|
| `runtime/bots-tui/src/components/pane_frame.rs` | Modified | `LinkRuns`, `coalesce_links`, `link_parts`, the byte-bound test, the split test through the wrapper |
| `runtime/bots-tui/src/lib.rs` | Modified | The terminal is built on `LinkRuns` |
| `runtime/bots-tui/src/state/messages.rs`, `src/data.rs`, `src/update/mod.rs`, `src/update/chat.rs` | Modified | `Msg::ChatSent.conversation` and the restore check |
| `runtime/bots-tui/tests/chat.rs`, `tests/chat/flow.rs`, `src/update/reads.rs` | Modified | The new `tx_06_` test and the new field in existing tests |
| `runtime/bots-tui/src/{cli,layout,state,text,update}/*.rs` | Modified | Q143 narrowing (eight cli-pi workers, then the re-exports and a compiler probe) |
| `runtime/bots-tui/src/{components,state,update}/README.md`, `USER-GUIDE.md` | Modified | The docs of the changed behaviour |
| `sk-doc/sk-create-skill/scripts/package_skill.py`, `sk-doc/scripts/tests/test_package_skill_regressions.py` | Modified | The crate walk and its test |
| `sk-doc/shared/scripts/cite-drift-redirects.json` | Modified | The `crates/` target |
| `manual-testing-playbook/conversations/chat-failed-line-stays-with-its-conversation.md`, `terminal-screen/link-bytes-per-row.md`, `manual-testing-playbook.md` | Created/Modified | BOT-089, BOT-090 and the index, 90 scenarios |
| `020-terminal-ux-build/006-history-and-search/{tasks.md,evidence/review.md,graph-metadata.json}` | Modified | T000, CHK-001, CHK-005, CHK-010, CHK-019, CHK-030 and the P2-7 fix sha |
| `020-terminal-ux-build/007-composer-extras/{tasks.md,graph-metadata.json}` | Modified | CHK-001 and CHK-020 |
| `020-terminal-ux-build/010-ui-architecture/design/ui-architecture.md` | Modified | The visibility limit marked closed with both counts |
| `020-terminal-ux-build/{011-desktop-grade-look/decision-record.md,011-desktop-grade-look/implementation-summary.md,010-ui-architecture/implementation-summary.md,007-composer-extras/evidence/review.md,007-composer-extras/implementation-summary.md}` | Modified | After review r1: each names the fix `4a6e2dd831f` |
| `runtime/bots-tui/src/data.rs` | Modified | After review r1: the chat worker test for a named conversation |
<!-- /ANCHOR:what-built -->

---

<!-- ANCHOR:how-delivered -->
## How It Was Delivered

Each behaviour fix ran red first, then green: the byte-bound test (`4000 opens for 40 linked rows`), the conversation test (`another conversation's draft took the failed line: "hi"`) and the packager test (1 failed). The redirect is data, checked by parsing it and running the drift gate and its tests. The narrowing ran as eight cli-pi DeepSeek V4.1 Flash workers on disjoint files, two of them rerun once because their first brief listed no items, then a compiler probe kept each remaining item narrower only when `cargo check --all-targets` stayed clean. BOT-089 and BOT-090 ran with the stub and with an external executor, each driven by a cli-pi worker in a clean detached tmux session, recorded in `evidence/scenario-runs.md`.
<!-- /ANCHOR:how-delivered -->

---

<!-- ANCHOR:decisions -->
## Key Decisions

| Decision | Why |
|----------|-----|
| Join link runs in a backend wrapper, keep a whole pair per buffer cell | The diff repaints any subset of cells, so only a per-draw join can bound the bytes without reopening the split-link bug |
| Put `LinkRuns` in `pane_frame.rs`, not `terminal.rs` | The import table bars `terminal` from ratatui, and the module that writes the per-cell pairs is the one that knows their shape |
| Carry the conversation on `Msg::ChatSent` inside the crate | The chat job already held it, so no runtime TypeScript changed |
| Leave the failed line out of another conversation's draft with no extra note | The send's own failure line already names what happened, and F106 pins that line for another bot |
| Narrow by compiler, not by name search | A name search counted 34 items as cross-folder, and 16 of them compiled narrower |
| Retarget the redirect by hand | A rebuild of the census would rewrite every rule from history; one entry was stale |
<!-- /ANCHOR:decisions -->

---

<!-- ANCHOR:verification -->
## Verification

| Check | Result |
|-------|--------|
| Baseline crate suite through `suite-lock.sh` | exit 0, 1090 passed, 0 failed, 1 ignored, 14 binaries |
| Final crate suite through `suite-lock.sh` | exit 0, 1093 passed, 0 failed, 1 ignored, 14 binaries (+3: the two new tests at `4a6e2dd831f`, then the chat worker test after review r1) |
| `cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings` | both exit 0 |
| Packager tests | 49 passed; bots skill `--check` `Result: PASS`, 0.36 s |
| Drift gate `--base HEAD` and its tests | exit 0; 5 of 5 and 67 of 67 |
| `git grep` count of folder `pub(crate)` items (command in `spec.md` Measured Behavior) | 137 before, 18 after; 145 and 25 lines |
| Playbook validator | `PASS ... scenarios=90 ... violations=0` |
| 020.006, 020.007, 010 `validate.sh --strict` | `RESULT: PASSED` each |
| Scenario runs | BOT-089 and BOT-090, stub and external `glm-5.3-flash` each: four PASS in `evidence/scenario-runs.md`; BOT-089 external rerun as run 3 with its receipts kept |
| Coordinator review r1 | opus, medium, PASS, P0 0, P1 0, P2 4, all four fixed in the follow-up commit |
<!-- /ANCHOR:verification -->

---

<!-- ANCHOR:limitations -->
## Known Limitations

1. **Commit `9f18a27505c`'s message does not match its diff.** It describes the CLI, CI, ignore and doc rewrites of the crate move, but the diff only deletes `.skilled/crates/README.md`; the rewrites are in `5404ab20ac7`, whose body says so. History on the shared branch is not rewritten, so this record is the fix.
2. **Records outside this lane now point at the fix.** After review r1, 020.011's ADR-018 amendment and summary item 8, 020.010's summary item 7, and 020.007's review row and summary item 8 each name `4a6e2dd831f`; 020.007's CHK-020 check now counts the round 2 row and prints `11`.
3. **BOT-089 and BOT-090 may clash with lane 002's new scenario ids** at the merge. Renumbering is mechanical.
4. **The goal workflow's chat slice was not printed,** because this lane's final message has a fixed shape. `goal.cjs packet` prints it on demand.
<!-- /ANCHOR:limitations -->

---
