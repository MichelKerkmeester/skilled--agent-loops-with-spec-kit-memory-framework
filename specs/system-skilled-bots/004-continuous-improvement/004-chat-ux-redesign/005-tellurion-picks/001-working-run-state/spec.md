---
title: "Feature Specification: Phase 1: working-run-state"
description: "A working run on the bots screen reads `now` whatever its age, and a dead run that still holds its bot reads as healthy work. This phase draws the run's age, names a quiet run and draws the runtime's leftover-child reason."
trigger_phrases:
  - "working run state"
  - "phase 1 working run state"
  - "working run age"
  - "leftover child reason on the screen"
  - "quiet working run"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: spec-core | v2.4 -->
# Feature Specification: Phase 1: working-run-state

<!-- SPECKIT_LEVEL: 2 -->
---

<!-- ANCHOR:metadata -->
## 1. METADATA

| Field | Value |
|-------|-------|
| **Level** | 2 |
| **Priority** | P1 |
| **Status** | Complete |
| **Created** | 2026-12-08 |
| **Branch** | `worktrees/661-openbot-chat-ux-redesign` |
| **Parent Spec** | ../spec.md |
| **Phase** | 1 of 3 |
| **Predecessor** | None |
| **Successor** | 002-menu-and-failure-draft |
| **Handoff Criteria** | The crate suite and clippy pass, `write-frames.sh` exits 0 with no `still failing:` line, and `validate.sh --strict` on this folder prints `RESULT: PASSED` |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:phase-context -->
## Phase Context

This is **Phase 1** of the Tellurion picks: six terminal UI and UX improvements for the bots screen specification. It carries picks 1 and 2 of that list.

**Scope Boundary**: The `bots-tui` crate at `.skilled/skills/system-skilled-bots/runtime/bots-tui` (called C below), its design frames and the playbook leaves that quote a changed cell. The runtime, the `bots` CLI and every JSON payload stay as they are.

**Dependencies**:
- The activity payload's working row as `runtime/lib/activity.ts` builds it: `at` is the run's `dispatchedAt`, `reason` is `leftover-child` when a dead run's child holds the bot, and `progress.lastOutputAt` is the stdout log's last growth.

**Deliverables**:
- A working row and the bots column that say how long a run has worked
- A working row and the bots column that say when a run went quiet or died
<!-- /ANCHOR:phase-context -->

---

<!-- ANCHOR:problem -->
## 2. PROBLEM & PURPOSE

### Problem Statement
A working run's time column on the Activity tab reads the literal `now`, so a run that has ground for 43 minutes looks like one that just began, and the bots column says `Working` with no age at all. A run that died while its executor child still holds the bot comes to the screen as a working row with the reason `leftover-child`, but the screen draws a reason only for failed and stopped rows, so that run reads as healthy work. A run whose output log stopped growing many minutes ago also reads as healthy work.

### Purpose
An operator glancing at the Activity tab or the bots column can tell how long each run has worked and whether it went quiet or died, from fields the screen already reads.
<!-- /ANCHOR:problem -->

<!-- ANCHOR:measured-behavior -->
### Measured Behavior
Run from the repository root at the start of this phase, before any code change.

```text
$ rg -n '"now"' .skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/activity_row.rs .skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/sidebar.rs .skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/detail_block.rs
.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/activity_row.rs:40:        RunState::Working => "now".to_string(),
.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/sidebar.rs:308:        News::Working => Some("now"),
.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/detail_block.rs:362:            parts.push("now".to_string());

$ rg -n 'RunState::Failed \| RunState::Stopped' .skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/activity_row.rs
65:    if !matches!(row.state, RunState::Failed | RunState::Stopped) {

$ rg -n '"Working".to_string\(\)\)' .skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/sidebar.rs
330:        News::Working => (Some(RunState::Working), "Working".to_string()),

$ rg -n 'LEFTOVER_CHILD|at: live.dispatchedAt' .skilled/skills/system-skilled-bots/runtime/lib/activity.ts | cut -c1-200
178:export const LEFTOVER_CHILD = 'leftover-child';
279:    const reason = leftover === null ? null : LEFTOVER_CHILD;
281:    rows.push({ botId: live.botId, identity: live.identity, state: 'working', at: live.dispatchedAt, actor: live.actor, runId: live.runId, schedule: null, reason, detail, progress });
```

Line 40 is the working row's time column, line 308 the bots column's first-line age and line 362 the detail column's working fact. Line 65 is the guard that drops every reason but a failed or stopped one. Line 330 is the bots column's `Working` word. Lines 279 and 281 show the runtime sends `leftover-child` on a working row, and that a working row's `at` is the run's dispatch time.
<!-- /ANCHOR:measured-behavior -->

---

<!-- ANCHOR:scope -->
## 3. SCOPE

### In Scope
- Draw a working row's age since its `at` in the Activity time column, the dock and the detail column, through the crate's existing `span` helper in `C/src/text/age.rs`
- Draw the age after `Working` on the bots column's second line, and drop the first line's `now` above it, so the bot's age stands once; a bot that needs a look carries its run's age on the first line instead
- Draw a working row's reason, the runtime's `leftover-child`, on its second line in place of its progress, and say `Needs a look` in the bots column for that bot
- Lead a working row's progress line with `quiet <age>` once its last output is older than one named bound
- Update the tests, the regenerated frames and any playbook leaf that quotes a changed cell

### Out of Scope
- Any change to the `bots` CLI, the runtime or a JSON payload - every field this phase reads is already in the activity payload
- A scored health rating or a new colour - the words and the existing stale-warning ink carry the state
- A quiet word in the bots column - the column's second line keeps one fact, and the parent phase names only the age and the dead-run word for it
- Reordering the bots column for a dead run - the attention order is its own rule and no pick asks to change it

### Files to Change

| File Path | Change Type | Description |
|-----------|-------------|-------------|
| `C/src/state/attention.rs` | Modify | Add the quiet bound `QUIET_MS`, the working row a bot's fresh read holds and how long a working run has been quiet |
| `C/src/state/mod.rs` | Modify | Re-export the two new questions beside `bot_working` |
| `C/src/components/activity_row.rs` | Modify | The working age in the time column, the reason on a working row and the quiet word on the progress line |
| `C/src/components/sidebar.rs` | Modify | `Working <age>` and `Needs a look` on the bots column's second line, and the first line's time slot to match |
| `C/src/components/detail_block.rs` | Modify | The detail column dates a working row the way the row does, so the two never disagree |
| `C/design/mockups.md` and the packet copy `write-frames.sh` makes | Modify | Regenerated frames where the fixture's working row now draws its age |
| `C/tests/golden/lists.txt`, `C/tests/golden/tiers.txt` | Modify | Rewritten with `BOTS_GOLDEN_WRITE=1`, because `write-frames.sh` does not run the golden test |
| `C/tests/golden.rs` | Modify | The `status row working count` fixture's working rows carry a dispatch instant, so the golden draws a typical working row and not the `?` fallback |
| `C/src/state/README.md` | Modify | Name the three new exports in the attention row of the module table |
| `C/tests/panes/activity.rs` | Modify | The pane test spells the working row's age cell in its own assertion, so the writer cannot change it |
<!-- /ANCHOR:scope -->

---

<!-- ANCHOR:requirements -->
## 4. REQUIREMENTS

REQ ids run in one sequence across the P0 and P1 tables. A new requirement takes the highest REQ id plus one. validate.sh does not link ids between files.

### P0 - Blockers (MUST complete)

| ID | Requirement |
|----|-------------|
| REQ-001 | A working row's time column draws the span since its `at` through `span` (`3m` for a run dispatched three minutes ago), never the literal `now`, and `?` when `at` does not parse |
| REQ-002 | A working row whose payload carries a reason draws that reason and its detail on its second line in place of its progress, with the reason word in the stale-warning ink (`flag_stale`) |
| REQ-003 | The bots column's second line for a bot whose fresh working row carries a reason reads `Needs a look` in the stale-warning ink instead of `Working` |

### P1 - Required (complete OR user-approved deferral)

| ID | Requirement |
|----|-------------|
| REQ-004 | The bots column's second line for a working bot reads `Working <span>` when the row's `at` parses and `Working` alone when it does not |
| REQ-005 | A working row whose `progress.lastOutputAt` is more than `QUIET_MS` (five minutes) old draws `quiet <span> · last <event> · <size>` with `quiet <span>` in the stale-warning ink, and a row at or under the bound, or one with no output yet, draws its progress line unchanged |
| REQ-006 | The detail column and the dock of a working row draw `working · <span>`, the same age the row draws |
| REQ-007 | The crate suite and clippy pass, and `bash C/design/write-frames.sh` exits 0 with no `still failing:` line |
| REQ-008 | No playbook leaf quotes a working row's `now` or the bots column's bare `Working` cell as an expected signal after the change |

> Acceptance criteria for these requirements live in `acceptance-criteria.md`,
> which is the document that decides whether this packet may close.
<!-- /ANCHOR:requirements -->

---

<!-- ANCHOR:success-criteria -->
## 5. SUCCESS CRITERIA

- **SC-001**: `rg -n '"now"' C/src/components/activity_row.rs C/src/components/sidebar.rs C/src/components/detail_block.rs` no longer prints the working row's line 40 or the detail column's line 362.
- **SC-002**: The new unit tests in `activity_row.rs`, `sidebar.rs`, `attention.rs` and `detail_block.rs` pass, and `cargo test --release --locked` reports every suite `ok`.
- **SC-003**: The regenerated mockups and goldens show the fixture's working row as `24s` where they read `now`, and the golden's bots column as `Working 24s`.
<!-- /ANCHOR:success-criteria -->

---

<!-- ANCHOR:risks -->
## 6. RISKS & DEPENDENCIES

| Type | Item | Impact | Mitigation |
|------|------|--------|------------|
| Dependency | The activity payload's working row: `at` from `dispatchedAt`, `reason` from `LEFTOVER_CHILD`, `progress` from the stdout log | A payload that stops sending these leaves the row as it was before this phase | Every new line falls back to the old one when its field is absent, and a test covers each fallback |
| Risk | A run that reports only on stderr reads `quiet`, because `lastOutputAt` tracks only the stdout log while the runtime's stall watchdog also counts stderr | Low | The word is `quiet`, never `stalled`, the row keeps its working glyph and no action follows from it |
| Risk | The screen's clock sits behind the runtime's, so a run's `at` lies ahead of `now` | Low | The age is floored at zero, and a test covers an `at` in the future |
<!-- /ANCHOR:risks -->

---


---

<!-- ANCHOR:nfr -->
## L2: NON-FUNCTIONAL REQUIREMENTS
<!-- /ANCHOR:nfr -->

### Performance
- **NFR-P01**: The age and the quiet check parse at most two timestamps per working row per frame, the same cost the progress line already pays.
- **NFR-P02**: No new read: every value comes from the activity read the screen already polls.

### Security
- **NFR-S01**: Every payload string the new lines draw goes through `printable`, as the existing reason and progress lines do.
- **NFR-S02**: N/A beyond that: the change adds no input, no file access and no command.

### Reliability
- **NFR-R01**: A payload missing `at`, `reason` or `progress` draws the line the screen drew before this phase.
- **NFR-R02**: The crate suite stays green before and after, with only the tests this phase adds or rewrites changing.

---

<!-- ANCHOR:edge-cases -->
## L2: EDGE CASES

- Empty input: a working row with an empty or unparseable `at` draws `?` in its time column and `Working` alone in the bots column; a working row with an empty reason keeps its progress line.
- Maximum input: a run that has worked for days draws `<n>d`, and a long leftover detail is cut with the ellipsis at the row's width like every other second line.
- Failure path: an `at` ahead of the screen's clock draws `0s`, and a `lastOutputAt` exactly at the bound is not yet quiet.
<!-- /ANCHOR:edge-cases -->

---

<!-- ANCHOR:complexity -->
## L2: COMPLEXITY ASSESSMENT

| Dimension | Score | Notes |
|-----------|-------|-------|
| Scope | 8/25 | Five Rust files in one crate, about 120 lines of code and 150 of tests |
| Risk | 5/25 | Drawing only; no payload, command or state file changes |
| Research | 6/20 | The payload's meaning of `at`, `reason` and `lastOutputAt` read from the runtime |
| **Total** | **19/70** | **Level 2** |
<!-- /ANCHOR:complexity -->

---

<!-- ANCHOR:questions -->
## 10. OPEN QUESTIONS

- Should the bots column also say `quiet` for a quiet run? Decision for this phase: no, the parent names only the age and the dead-run word for the column. A later phase can add it.
- None block this phase.
<!-- /ANCHOR:questions -->

---
