---
title: "Feature Specification: Phase 1: deferred-review-findings"
description: "Five review findings of the terminal UX build were deferred, the 133 pub(crate) items of the 020.010 split were left wide, and seven checklist rows of 020.006 and 020.007 stayed open. This child fixes each finding with a test that failed first, narrows the visibility, and makes each open row honest and ticked."
trigger_phrases:
  - "deferred review findings"
  - "phase 1 deferred review findings"
  - "osc 8 link bytes per row"
  - "failed send conversation draft"
  - "pub crate narrowing q143"
importance_tier: "normal"
contextType: "implementation"
---
<!-- SPECKIT_TEMPLATE_SOURCE: spec-core | v2.4 -->
# Feature Specification: Phase 1: deferred-review-findings

<!-- SPECKIT_LEVEL: 2 -->
---

<!-- ANCHOR:metadata -->
## 1. METADATA

| Field | Value |
|-------|-------|
| **Level** | 2 |
| **Priority** | P1 |
| **Status** | In Progress |
| **Created** | 2026-12-05 |
| **Branch** | `worktrees/656-openbot-closeout-crate`, merged into `system-skilled-bots` |
| **Parent Spec** | ../spec.md |
| **Phase** | 1 of 10 |
| **Predecessor** | None |
| **Successor** | 002-coverage-gaps |
| **Handoff Criteria** | The crate half is merged and `cargo test --locked` through `suite-lock.sh` exits 0 on the merge, so the crate lane is free for 006 |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:phase-context -->
## Phase Context

This is **Phase 1** of the open items close-out. It runs in the crate lane and is the only crate writer while it runs.

**Scope Boundary**: the five deferred findings of `review-020-011-z2-r2.md` P2-1, `review-020-007-z2-r2.md` P2-1, `review-020-012-z2-r1.md` P2-4, P2-5 and P2-6, the Q143 narrowing of `review-020-010-cut2-z2-r1.md` P2-1, and the open checklist rows T000, CHK-001, CHK-005, CHK-010, CHK-019 and CHK-030 of 020.006 and CHK-001 and CHK-020 of 020.007.

**Dependencies**:
- Operator rulings Q139, Q143, Q145 and Q146 in the parent `decision-record.md`.
- The integration branch `system-skilled-bots` at `6405b358a11` or later.

**Deliverables**:
- The OSC 8 backend wrapper, the conversation on the send reply, the packager crate walk and the redirect target, each with its test or check.
- The narrowed visibility, counted before and after.
- Honest ticked rows in 020.006 and 020.007, both strict PASSED.
- Playbook scenarios BOT-089 and BOT-090, each run with the stub and with an external executor.
<!-- /ANCHOR:phase-context -->

---

<!-- ANCHOR:problem -->
## 2. PROBLEM & PURPOSE

### Problem Statement
A chat reply with long links costs hundreds of kilobytes on every full redraw, because each link cell carries the whole OSC 8 pair. A send that fails after the operator moved to another conversation of the same bot puts its line into that conversation's draft, so the next `Enter` sends it where it was never written. The skill packager never looks inside a crate, a citation redirect points at a folder that no longer exists, 119 folder items are visible to the whole crate, and seven checklist rows stayed open with checks that cannot pass as written.

### Purpose
Every deferred finding of the terminal UX build is fixed with a test that failed first, or recorded, and every open row of 020.006 and 020.007 is ticked on an honest check.
<!-- /ANCHOR:problem -->

<!-- ANCHOR:measured-behavior -->
### Measured Behavior
The red runs before each fix, in this worktree at `6405b358a11` plus the new tests.

```text
$ cargo test --locked --lib dl_11_a_long_link
thread 'components::pane_frame::tests::dl_11_a_long_link_costs_one_pair_per_row' panicked at src/components/pane_frame.rs:978:9:
4000 opens for 40 linked rows
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 549 filtered out; finished in 0.01s

$ (a probe print in the same test) opens=4000 rows=4000 plain=4296 sent=460296

$ cargo test --locked --test chat tx_06_a_failed_line_returns
thread 'tx_06_a_failed_line_returns_only_to_the_conversation_it_was_sent_from' panicked at tests/chat.rs:3198:5:
another conversation's draft took the failed line: "hi"
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 161 filtered out; finished in 0.00s

$ python3 -m pytest -q test_package_skill_regressions.py -k 'crate or cargo'
FAILED test_package_skill_regressions.py::test_kebab_case_check_still_names_authored_files_inside_a_crate
1 failed, 2 passed, 46 deselected in 0.08s

$ cargo test --locked --lib chat_job_reply_names   (worker mutated to send conversation: None)
panicked at src/data.rs:955:51:
assertion `left == right` failed: the send result lost the conversation it was written in
  left: None
 right: Some("side")
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 550 filtered out; finished in 0.05s

$ C=.skilled/skills/system-skilled-bots/runtime/bots-tui
$ for r in 6405b358a11 4a6e2dd831f; do
    git grep -n 'pub(crate)' $r -- "$C/src/*/*.rs" | grep -v 'pub(crate) use' \
      | grep -v ':[[:space:]]*//' | wc -l
    git grep -n 'pub(crate)' $r -- "$C/src/*.rs" "$C/src/**/*.rs" | wc -l
  done
137   (folder items at pub(crate) before narrowing)
145   (pub(crate) lines in Rust files before)
18    (folder items after)
25    (lines after)
```
<!-- /ANCHOR:measured-behavior -->

---

<!-- ANCHOR:scope -->
## 3. SCOPE

### In Scope
- Send each run of same-target link cells as one OSC 8 pair through a backend wrapper, with a byte-bound test, and keep the split-link test green.
- Carry the conversation on the chat send's reply, and put a failed line back only into its own bot and conversation, with a test that switches conversation mid-send.
- Walk into a crate in the packager's kebab-case check, skipping only cargo-owned names and `target/`.
- Retarget the stale `crates/` citation redirect to the runtime folder.
- Narrow every folder item the compiler accepts narrower (Q143), counted before and after.
- Make the open rows of 020.006 and 020.007 honest and ticked.
- Add scenarios BOT-089 and BOT-090 and run each with the stub and an external executor (Q146).

### Out of Scope
- Rewording commit `9f18a27505c`. History on a shared branch is never rewritten, so the misleading message is recorded only.
- The 020.006 and 020.007 rows the task does not name, such as their manual verification rows. They are left as their close recorded them.
- The runtime TypeScript. No runtime file needed the conversation id, because the crate's own chat job already carries it.

### Files to Change

| File Path | Change Type | Description |
|-----------|-------------|-------------|
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/pane_frame.rs` | Modify | `LinkRuns` backend wrapper, `coalesce_links`, the byte-bound test |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/lib.rs` | Modify | The terminal is built on `LinkRuns` |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/state/messages.rs`, `src/data.rs`, `src/update/mod.rs`, `src/update/chat.rs` | Modify | The conversation on `Msg::ChatSent` and the restore check |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/tests/chat.rs`, `tests/chat/flow.rs`, `src/update/reads.rs` | Modify | The new test and the reply's new field in existing tests |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/{cli,layout,state,text,update}/*.rs` | Modify | Q143 visibility narrowing |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/{components,state,update}/README.md`, `.skilled/skills/system-skilled-bots/USER-GUIDE.md` | Modify | The docs that describe the changed behaviour |
| `.skilled/skills/sk-doc/sk-create-skill/scripts/package_skill.py`, `.skilled/skills/sk-doc/scripts/tests/test_package_skill_regressions.py` | Modify | The crate walk and its test |
| `.skilled/skills/sk-doc/shared/scripts/cite-drift-redirects.json` | Modify | The `crates/` redirect target |
| `.skilled/skills/system-skilled-bots/manual-testing-playbook/` | Create/Modify | BOT-089, BOT-090 and the index |
| `specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/{006,007}*/` | Modify | The open rows, the 006 P2-7 fix sha and the derived metadata |
| `specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/010-ui-architecture/design/ui-architecture.md` | Modify | The visibility limit marked closed |
<!-- /ANCHOR:scope -->

---

<!-- ANCHOR:requirements -->
## 4. REQUIREMENTS

REQ ids run in one sequence across the P0 and P1 tables. A new requirement takes the highest REQ id plus one. validate.sh does not link ids between files.

### P0 - Blockers (MUST complete)

| ID | Requirement | Acceptance Criteria |
|----|-------------|---------------------|
| REQ-001 | A full redraw of a long link costs one OSC 8 pair per row, and a partial redraw still closes every open | `dl_11_a_long_link_costs_one_pair_per_row` and `dl_11_a_redrawn_link_closes_every_open` pass, the first red before the fix |
| REQ-002 | A failed send's line returns only to the bot and conversation it was sent from | `tx_06_a_failed_line_returns_only_to_the_conversation_it_was_sent_from` passes, red before the fix |
| REQ-003 | The whole crate gate passes | `cargo test --locked` through `suite-lock.sh` exits 0, `cargo fmt --check` and `cargo clippy --all-targets -- -D warnings` exit 0 |

### P1 - Required (complete OR user-approved deferral)

| ID | Requirement | Acceptance Criteria |
|----|-------------|---------------------|
| REQ-004 | The packager checks authored names inside a crate and skips only cargo-owned names and build output | The new pytest passes, red before the fix, and the bots skill check still prints `Result: PASS` |
| REQ-005 | The `crates/` redirect names the moved runtime folder | The JSON parses and the drift gate and its tests exit 0 |
| REQ-006 | Every folder item the compiler accepts narrower is narrowed (Q143) | The `git grep` count in Measured Behavior gives 137 folder items at `pub(crate)` before and 18 after, and the build is clean |
| REQ-007 | The named open rows of 020.006 and 020.007 are ticked on honest checks | Each amended check prints what its row says, and both folders validate strict |
| REQ-008 | Each fixed behaviour has a playbook scenario run with the stub and an external executor (Q146) | The validator prints `violations=0` and `evidence/scenario-runs.md` holds a row per scenario and executor |
| REQ-009 | Commit `9f18a27505c`'s misleading message is recorded | `implementation-summary.md` names it |
<!-- /ANCHOR:requirements -->

---

<!-- ANCHOR:success-criteria -->
## 5. SUCCESS CRITERIA

- **SC-001**: A 120 by 40 frame of 100-character links costs 8856 bytes against 4296 plain, where it cost 460296.
- **SC-002**: A failed line never lands in another conversation's draft, proven by the test and by BOT-089.
- **SC-003**: The crate suite passes with the baseline's 1090 tests plus the new ones.
<!-- /ANCHOR:success-criteria -->

---

<!-- ANCHOR:risks -->
## 6. RISKS & DEPENDENCIES

| Type | Item | Impact | Mitigation |
|------|------|--------|------------|
| Dependency | The external executor runs need `pi` on llmgateway and network access | A run cannot happen | Record it `SKIP` with the blocker, never `PASS` |
| Risk | A coalesced run could leave an open with no close | High: every later cell reads as a link | A run never crosses one draw call, the close rides on the run's last cell, and both tests count opens against closes |
| Risk | Lane 002 adds playbook scenarios at the same time | Med: id or count clash at merge | BOT-089 and BOT-090 are named in the final message so the coordinator can renumber |
<!-- /ANCHOR:risks -->

<!-- ANCHOR:nfr -->
## L2: NON-FUNCTIONAL REQUIREMENTS

### Performance
- **NFR-P01**: A frame of long links costs at most the plain frame plus one open and one close per link row.
- **NFR-P02**: The packager's check of the bots skill stays under one second (measured 0.36 s).

### Security
- **NFR-S01**: No open OSC 8 link survives a draw, so no later cell turns into a link to a bot-supplied URL.
- **NFR-S02**: No new dependency and no lifted code.

### Reliability
- **NFR-R01**: The crate suite passes through `suite-lock.sh`.
- **NFR-R02**: Each scenario run records its blocker when it cannot run.
<!-- /ANCHOR:nfr -->

<!-- ANCHOR:edge-cases -->
## L2: EDGE CASES

- Empty input: a draw with no link cell passes every cell through unchanged.
- Maximum input: two links of different targets side by side stay two runs, and a run never crosses a row or a gap in the changed cells.
- Failure path: a failed send whose bot is still shown but whose conversation is not leaves the draft alone, and the send's failure line still names what happened.
<!-- /ANCHOR:edge-cases -->

<!-- ANCHOR:complexity -->
## L2: COMPLEXITY ASSESSMENT

| Dimension | Score | Notes |
|-----------|-------|-------|
| Scope | 16/25 | About 45 files, most of them one-line visibility edits |
| Risk | 10/25 | The terminal byte stream and the chat send path |
| Research | 6/20 | Each finding names its fix |
| **Total** | **32/70** | **Level 2** |
<!-- /ANCHOR:complexity -->

<!-- ANCHOR:questions -->
## 10. OPEN QUESTIONS

- None blocks this child. The parent's `goal.md` and the 011 and 010 records that still describe the old per-cell cost and the 133 widened items are the coordinator's or closed units' files, named in the handoff.
<!-- /ANCHOR:questions -->
