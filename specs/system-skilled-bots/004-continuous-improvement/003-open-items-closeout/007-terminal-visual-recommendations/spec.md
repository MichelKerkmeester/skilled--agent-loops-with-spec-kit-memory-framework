---
title: "Feature Specification: Phase 7: terminal-visual-recommendations"
description: "Builds the visual half of the reference review's terminal items on the crate: direction B's ruled panes with a three-band frame and the polish pass, the Activity fold, the compact bots column from 107 columns with every defined bot listed, reasons on failed rows, a weight on fresh results, a no-motion switch and markdown quotes, tables, rules and task items."
trigger_phrases:
  - "terminal visual recommendations"
  - "phase 7 terminal visual recommendations"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: spec-core | v2.4 -->
# Feature Specification: Phase 7: terminal-visual-recommendations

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
| **Branch** | `worktrees/656-openbot-closeout-crate`, the crate lane worktree cut from `system-skilled-bots` (operator Q145) |
| **Parent Spec** | ../spec.md |
| **Phase** | 7 of 10 |
| **Predecessor** | 006-terminal-ux-recommendations |
| **Successor** | 008-other-recommendations |
| **Handoff Criteria** | the crate suite through `suite-lock.sh`, fmt and clippy pass, `validate-playbook-package.cjs` prints `violations=0`, `validate.sh --strict` prints `RESULT: PASSED`, and `evidence/scenario-runs.md` holds a stub row and an external row for each new or changed scenario |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:phase-context -->
## Phase Context

This is **Phase 7** of the Open items closeout children specification.

**Scope Boundary**: the crate side of `fable-review.md` items 3.1 to 3.6, direction B (Q150, Q151) with the six Q149 polish changes, the Q147 builds of 3.4 and 3.5, Q154's every defined bot, and what child 006 handed over: markdown quotes, tables, rules and task items, and 2.2's reason drawing. Only files under `runtime/bots-tui/`, the skill's docs that describe the changed behaviour and the playbook. No runtime library file.

**Dependencies**:
- Child 006's fix-round head, which this lane built on.
- The status payload's `checkout.bots`, which the runtime already prints.
- External DeepSeek pi workers run each new scenario twice, once with the stub executor and once with a `cli-pi` bot on llmgateway `glm-5.3-flash`.

**Deliverables**:
- Direction B: every pane in a thin rounded rule with its title on the top edge, a tab strip, a body and a status bar of keys.
- The Activity fold of the quiet groups and the compact one-line bots column from 107 columns.
- Every defined bot in the column, a never-run bot last with an idle mark.
- Reasons on failed and stopped rows, a weight on fresh done runs, `--no-motion` and markdown blocks.
- Playbook scenarios BOT-120 to BOT-126 and their stub and external runs, and real frames per step under `evidence/screens/`.
<!-- /ANCHOR:phase-context -->

---

<!-- ANCHOR:problem -->
## 2. PROBLEM & PURPOSE

### Problem Statement
The screen drew five bands with no edges between its parts, counted one question in three places and lost the bots column on every laptop width below 132 columns. A long Activity list pushed the failures off a small screen, a failed row said nothing about why, a fresh result looked like last week's, the spinner had no off switch, and a reply's table, quote and checklist drew as the pipes, `>` and brackets the bot typed.

### Purpose
The operator reads each pane by its title, finds what needs them on one screen at any common size, and reads a bot's reply as laid out text.
<!-- /ANCHOR:problem -->

<!-- ANCHOR:measured-behavior -->
### Measured Behavior
The red runs of steps 2 and 3, recorded under `evidence/red/` before each fix landed (excerpts, verbatim):

```text
$ cargo test --locked --test panes fold::
test fold::ascii_folds_draw_plus_and_minus ... FAILED
test fold::a_click_on_a_folded_heading_opens_it ... FAILED
test fold::the_quiet_groups_draw_folded ... FAILED
test fold::a_selected_heading_opens_its_group ... FAILED
$ cargo test --locked --test panes column::
test column::below_107_columns_no_column_draws ... ok
test column::from_107_columns_the_compact_column_draws ... FAILED
test column::every_defined_bot_is_listed_and_a_new_one_stands_last ... FAILED
$ cargo test --locked --test conversations markdown
test markdown_task_items_draw_a_mark_for_their_state ... FAILED
test markdown_quotes_tables_and_rules_draw_as_structure ... FAILED
```
<!-- /ANCHOR:measured-behavior -->

---

<!-- ANCHOR:scope -->
## 3. SCOPE

### In Scope
- Draw every pane in a thin rounded rule titled on its top edge, between a tab strip and a status bar of keys, and retire the status row and the needs-you banner (direction B, Q149).
- Fold Scheduled, Done, Stopped and Recurring to one heading each when the Activity list outgrows its pane, a heading opening while selected (3.5).
- Draw a compact six-column bots column from 107 to 131 columns that keeps the detail pane, and list every defined bot with a never-run bot last and an idle mark (3.4, Q154).
- Draw a failed or stopped row's reason on a second line from optional payload fields, and a fresh done run in bold (3.1, 2.2, 3.2).
- Add `--no-motion` and `BOTS_NO_MOTION=1`, and draw a reply's quotes, task items, tables and rules as structure (3.3, the 006 handover).
- Name each compact tile by the shortest leading part no other listed bot shares (Q157), follow a light or dark switch of the terminal live (3.6, Q158), and mark a reply taller than the transcript with what is below it.
- Read child 005's runtime fields: a working row's `progress` as a now-doing line (1.13), `checkout.waitingElsewhere` as one count on the tab strip (2.8), and `stop` in the command menu sending `bots stop` (1.9), each drawing nothing where absent.

### Out of Scope
- The runtime half of 2.2: `reason` and `detail` on activity rows, a routine's last-run reason and `bots activity --explain` - runtime files, handed to child 005.
- `bots ui --no-motion` forwarding in `.skilled/bin/bots.cjs` - a runtime file, handed to child 005; the environment switch already passes through.
- The DSR 996 query for the current scheme - the start-up OSC 11 reading already picks the first frame, and mode-2031 reports carry every later switch (Q163).
- The Q148 Herdr polish mockups - built only once the operator approves them in the coverage lane.

### Files to Change

| File Path | Change Type | Description |
|-----------|-------------|-------------|
| `runtime/bots-tui/src/components/{rule,pane_frame,status_line,sidebar,activity_row,routine_row,group_heading,markdown}.rs` | Modify | The rule, the bar, the column, the rows, the fold heading and the markdown spans |
| `runtime/bots-tui/src/components/banner.rs` | Delete | The needs-you banner the status bar replaced |
| `runtime/bots-tui/src/state/{mod,rows,attention}.rs` | Modify | The fold, the column width, the attention rank and the walk |
| `runtime/bots-tui/src/layout/{frame,pane}.rs`, `src/style/{look,sheet,metrics}.rs` | Modify | The bands, the split, the insets, the roles, the glyphs and the widths |
| `runtime/bots-tui/src/update/{mod,lists,reads}.rs`, `src/{app,lib,main,model}.rs` | Modify | The clicks, the walk, the defined bots, no motion and the optional fields |
| `runtime/bots-tui/src/text/markdown.rs` | Modify | Quotes, task items, tables and rules |
| `runtime/bots-tui/tests/*`, `design/*.md`, `tests/golden/*.txt` | Create and modify | The red tests, pinned frames, goldens and gallery states |
| `USER-GUIDE.md`, `ARCHITECTURE.md`, `runtime/bots-tui/README.md` and the crate READMEs, `feature-catalog/terminal-screen/terminal-screen.md` | Modify | The changed behaviour |
| `runtime/bots-tui/src/{event,terminal}.rs`, `src/components/{header,scroll_marker}.rs`, `src/layout/chat.rs`, `src/state/{messages,palette}.rs` | Modify | The mode-2031 follow, the waiting-elsewhere count, the more-below marker and the stop verb |
| `runtime/bots-tui/src/input/{mod,filter}.rs`, `src/input/parse.rs`, `THIRD_PARTY_NOTICES.md` | Create, modify and delete | The pseudo-terminal interposer in front of crossterm's own reader and its report filter (Q164); the Q163 reader's lifted parser and its notice row removed |
| `runtime/bots-tui/src/{event,terminal,lib,external_editor}.rs`, `tests/{pty_smoke,interposer,architecture}.rs` | Modify and create | The key loop on crossterm's reader, raw mode on the real terminal, the pause around the editor and a stop, the editor's real stdin, the late-answer rule's upper-case hex, and their tests (Q164, r1 F1) |
| `manual-testing-playbook/` | Create and modify | BOT-120 to BOT-130, the index, and the wording the runs corrected |
<!-- /ANCHOR:scope -->

---

<!-- ANCHOR:requirements -->
## 4. REQUIREMENTS

REQ ids run in one sequence across the P0 and P1 tables. A new requirement takes the highest REQ id plus one.

### P0 - Blockers (MUST complete)

| ID | Requirement | Acceptance Criteria |
|----|-------------|---------------------|
| REQ-001 | The frame draws three bands and every pane in a titled rule, and the last row names only keys and the bar's end | the pane and golden tests pass and BOT-120 passes on both executors |
| REQ-002 | The quiet Activity groups fold when the list outgrows the pane and open while selected | the five `tests/panes/fold.rs` tests pass and BOT-121 passes on both executors |
| REQ-003 | From 107 to 131 columns the compact column draws beside the list and its detail pane, and takes a click | the compact column and click tests in `tests/panes/column.rs` pass and BOT-122 passes on both executors |
| REQ-004 | The column lists every defined bot, a never-run bot last with its idle mark | `every_defined_bot_is_listed_and_a_new_one_stands_last` passes and BOT-123 passes on both executors |

### P1 - Required (complete OR user-approved deferral)

| ID | Requirement | Acceptance Criteria |
|----|-------------|---------------------|
| REQ-005 | A failed or stopped row draws its reason when the payload has one and keeps one line when it has none, and a fresh done run draws bold | the `activity_row` and `routine_row` reason and weight tests pass and BOT-124 passes on both executors |
| REQ-006 | `--no-motion` and `BOTS_NO_MOTION=1` hold the working mark still and the tick slow | the three no-motion tests pass and BOT-125 passes on both executors |
| REQ-007 | A reply draws quotes, task items, tables and rules as structure | the conversation and markdown unit tests pass and BOT-126 passes on both executors |
| REQ-008 | Every changed frame, golden, gallery state and doc matches the code | the whole crate suite, fmt, clippy and the playbook validator pass |
| REQ-009 | A compact tile names its bot by the shortest leading part no other listed bot shares, within two cells | `a_compact_tile_reads_the_shortest_unique_leading_part` passes and BOT-127 passes on both executors |
| REQ-010 | A reply taller than the transcript ends its last row on a marker counting the lines below and naming `Ctrl+O` | the two more-below tests in `tests/chat.rs` pass and BOT-128 passes on both executors |
| REQ-011 | Under the system theme the screen turns on mode-2031 colour-scheme reports, redraws for each report at once, keeps every key, paste and mouse event around a report whole, and turns the reports off on every way out | the parser tests in `src/input/mod.rs`, `tests/panes/ground.rs`, the guard test in `src/terminal.rs` and `scheme_reports_retheme_the_frame_and_lose_no_key` in `tests/pty_smoke.rs` pass and BOT-129 passes on both executors |
| REQ-012 | A working row draws its progress, the tab strip counts waits elsewhere and the menu offers `stop`, each only where the runtime names it | the progress, field, waiting-elsewhere and menu tests pass and BOT-130 runs on both executors |
<!-- /ANCHOR:requirements -->

---

<!-- ANCHOR:success-criteria -->
## 5. SUCCESS CRITERIA

- **SC-001**: `cargo test --locked` through `suite-lock.sh` passes with no failure; it passed 1122 at the step 3 commit against 1123 at child 006's close `a727f995f8c`. The net one fewer is 27 tests added against 28 removed with the retired five-band frame, the banner and the status row.
- **SC-002**: `evidence/scenario-runs.md` holds a stub row and an external row for each of BOT-120 to BOT-126, with every FAIL traced to a fix or a wording change and rerun.
<!-- /ANCHOR:success-criteria -->

---

<!-- ANCHOR:risks -->
## 6. RISKS & DEPENDENCIES

| Type | Item | Impact | Mitigation |
|------|------|--------|------------|
| Dependency | The runtime's `reason` and `detail` fields | Without them no reason line draws | The fields are optional, so a row from today's runtime keeps its one line, and a test pins that |
| Risk | The compact column shows a bot by one letter, so bots sharing a prefix draw the same tile | Med | The glyph order still follows attention and a click shows the bot; the letter rule is an operator question |
| Risk | A fold hides rows a reader expects | Low | It folds only when the list outgrows the pane, and a heading opens when selected or clicked |
<!-- /ANCHOR:risks -->

---

<!-- ANCHOR:nfr -->
## L2: NON-FUNCTIONAL REQUIREMENTS
<!-- /ANCHOR:nfr -->

### Performance
- **NFR-P01**: The fold, the column and the markdown blocks read only the payloads in memory, so a frame starts no process and reads no file.

### Security
- **NFR-S01**: The column lists only the bots this checkout's own status read names, so another repository's bot never draws.

### Reliability
- **NFR-R01**: A payload without `reason`, `detail` or `checkout` parses and draws as before.

<!-- ANCHOR:edge-cases -->
## L2: EDGE CASES

- Empty input: a status read with no bot row draws no column at any width.
- Maximum input: a column with more bots than rows draws the bots that fit and a `+<n>` count line, and a table wider than the reply keeps its rows as typed.
- Failure path: a reason field that is empty or only spaces leaves the row on its one line.
<!-- /ANCHOR:edge-cases -->

<!-- ANCHOR:complexity -->
## L2: COMPLEXITY ASSESSMENT

| Dimension | Score | Notes |
|-----------|-------|-------|
| Scope | 20/25 | About 7,900 changed lines over 114 Rust files, most of them pinned frames and tests |
| Risk | 8/25 | Screen-only; the payload fields are optional |
| Research | 8/20 | Each item confirmed against the code and the fable source before it was built |
| **Total** | **36/70** | **Level 2** |
<!-- /ANCHOR:complexity -->

<!-- ANCHOR:questions -->
## 10. OPEN QUESTIONS

- Resolved by Q157: a compact tile draws the shortest unique leading part, two cells at most, with a first letter and digit where two letters cannot tell bots apart.
- Resolved by Q158: the theme follow is built.
- Resolved by Q163: the follow reads mode-2031 reports, and the OSC 11 re-probe every three seconds is removed.
- Resolved by Q164: the reports are taken out by a pseudo-terminal interposer physically in front of crossterm's own, unmodified reader, replacing Q163's own reader and its lifted copy of crossterm's parser.
<!-- /ANCHOR:questions -->

---
