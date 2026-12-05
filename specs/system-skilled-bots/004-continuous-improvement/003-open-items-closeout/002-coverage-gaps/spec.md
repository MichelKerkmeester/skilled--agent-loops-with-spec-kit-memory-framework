---
title: "Feature Specification: Phase 2: coverage-gaps"
description: "Closes the coverage gaps the OpenBot parity build left behind: six bots-ui components with no picture in the index, 59 cut 2 comparison shots taken at a timeout, the operator's manual checks unwritten as playbook steps and six fixture conversations that no shot or test reads."
trigger_phrases:
  - "coverage gaps"
  - "phase 2 coverage gaps"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: spec-core | v2.4 -->
# Feature Specification: Phase 2: coverage-gaps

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
| **Branch** | `worktrees/657-openbot-closeout-coverage`, a lane worktree cut from `system-skilled-bots` (operator Q145) |
| **Parent Spec** | ../spec.md |
| **Phase** | 2 of 10 |
| **Predecessor** | 001-deferred-review-findings |
| **Successor** | 003-runtime-faults |
| **Handoff Criteria** | `validate-playbook-package.cjs --package system-skilled-bots` prints `violations=0`, and every picture and scenario this child names exists |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:phase-context -->
## Phase Context

This is **Phase 2** of the Open items closeout children specification.

**Scope Boundary**: the component index and the six pictures it lacks, the cut 2 shot list and its retake, the two real-window playbook scenarios and their runs, and seven fixture shots. No crate source, no runtime library and no final screenshot refresh.

**Dependencies**:
- The crate lane (001) merges before the six fixture conversations are wired into crate tests. It merged into `system-skilled-bots` at `03fe89c29fd`, and the coordinator released the crate tests for this child's review r1 fix round.
- An external DeepSeek pi worker runs each new scenario twice, once with the stub executor and once with the pi executor.

**Deliverables**:
- Six component pictures and index rows 30 to 35.
- A rewritten cut 2 shot list, both cut 2 binaries retaken with it and the text equality count recorded.
- Two real-window playbook scenarios with an EXECUTOR switch, both indexed, validator at `violations=0`.
- Shots 105 to 111 for the six fixture conversations, with index and contact sheet rows, and a crate test target that reads all six.
- An evidence log holding two run rows per new scenario.
<!-- /ANCHOR:phase-context -->

---

<!-- ANCHOR:problem -->
## 2. PROBLEM & PURPOSE

### Problem Statement
The OpenBot parity build left coverage gaps behind it. Six bots-ui components (highlight, markdown, selection_mark, sidebar, theme_list and welcome) have no picture in the component index. 59 of the 87 cut 2 comparison shots were taken at a timeout, because the shot list waits for text that predates the redesigned screen. The operator's manual checks are not written as steps: the 020.011 CHK-021 look, the desktop window and phone grids, and the seven real-window shots waived under Q136 and Q137. The six fixture conversations from the scenarios lane are drawn by no shot and read by no test.

### Purpose
Every gap ends filled and checked, so children 009 and 010 inherit no untested coverage.
<!-- /ANCHOR:problem -->

<!-- ANCHOR:measured-behavior -->
### Measured Behavior

```text
$ git ls-tree --name-only e84cfbc050c .skilled/skills/system-skilled-bots/assets/screenshots/components/desktop/ | wc -l
      29
$ grep -c '^    ("' .skilled/skills/system-skilled-bots/runtime/bots-tui/tests/gallery.rs
35
$ node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-bots
PASS package=system-skilled-bots tier=FAIL_CLOSED scenarios=88 categories=17 operator=82 routing_gold_excluded=6 violations=0 warnings=0
```

The gallery test registers 35 components while the index holds a picture for 29, and the six missing names are exactly the ones listed in the problem statement.

The cut 2 acceptance row (020.010 AC-013) reads:

> In cut 2, 59 of the 87 shots never showed the text 020.008's shot list waits for, because that list predates 020.009's redesigned text.

Baseline at start: `cargo test -q --locked --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml --test gallery` reported 5 tests passed, 35 components and 142 states. The playbook held 88 scenarios with `violations=0`.
<!-- /ANCHOR:measured-behavior -->

---

<!-- ANCHOR:scope -->
## 3. SCOPE

### In Scope
- Add the six component pictures and their index rows, 30 to 35, for highlight, markdown, selection_mark, sidebar, theme_list and welcome (REQ-001).
- Rewrite the cut 2 shot list so every wait and expect string settles on the screen's own text, drop a state the redesigned screen cannot reach, retake both cut 2 binaries with it and record the text equality count with the script and frames that reproduce it (REQ-002).
- Write the two real-window playbook scenarios with an EXECUTOR switch, index both and hold validator violations at 0 (REQ-003).
- Draw the six fixture conversations as shots 105 to 111, with index and contact sheet rows (REQ-004).
- Run each new scenario twice through an external worker, log every row in the evidence file and record the raw markdown rendering finding for child 006 or 007 (REQ-005, REQ-006).
- Read the six fixture conversations from a crate test target, tests only (REQ-007).

### Out of Scope
- Any edit to crate `src/` or the runtime `lib/` - the crate lane (001) owns both trees.
- Building the compact bots column (3.4) or the Activity fold (3.5) - child 007 owns both.
- The final screenshot refresh - child 009 runs it once every behaviour change has landed.
- Any change to how the crate draws a fixture - the test target pins today's behaviour, and the markdown gaps it shows go to child 006 or 007.

### Files to Change

| File Path | Change Type | Description |
|-----------|-------------|-------------|
| `.skilled/skills/system-skilled-bots/assets/screenshots/components/desktop/*.png` (highlight, markdown, selection_mark, sidebar, theme_list, welcome) | Create | One picture per missing component, rendered by the harness so a rerun reproduces an existing picture byte for byte |
| `.skilled/skills/system-skilled-bots/assets/screenshots/components/index.md` | Modify | Rows 30 to 35, one per new picture |
| `.skilled/skills/system-skilled-bots/assets/screenshots/terminal-screen/desktop/105..111-*.png` | Create | Seven shots covering the six fixture conversations |
| `.skilled/skills/system-skilled-bots/assets/screenshots/terminal-screen/index.md` | Modify | Rows 105 to 111 for the same seven shots |
| `.skilled/skills/system-skilled-bots/assets/screenshots/terminal-screen/contact-sheet.html` | Modify | Tiles 105 to 111 |
| `.skilled/skills/system-skilled-bots/manual-testing-playbook/manual-testing-playbook.md` | Modify | Index BOT-094 and BOT-095 |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/tests/conversations.rs` | Create | The test target that lands each of the six fixture conversations on the chat tab and pins what it draws |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/tests/README.md` and `tests/fixtures/conversations/README.md` | Modify | Name the new target and say the fixtures are now read |
| `evidence/cut2/` (this child) | Create | `equality.sh`, the frames of both takes under `frames/base/` and `frames/end/`, the run records and the residual diffs |
| `.skilled/skills/system-skilled-bots/manual-testing-playbook/terminal-screen/real-window-look.md` | Create | The desktop-grade look in a real window at 140x40, 46x36 and 92x12, with truecolor and mode 2026 recorded |
| `.skilled/skills/system-skilled-bots/manual-testing-playbook/terminal-screen/real-window-captures.md` | Create | The seven main screens captured by hand in a real window |
| `scratch/capture/` (this child) | Create | The capture harness copy with the BC_SHOTS, BC_OUT, BC_RENDER and BC_FIXTURES overrides, `render_wide.py`, `shots-conversations.tsv`, the rewritten `shots-cut2.tsv`, `payloads/conv-*.json` and `fleet/make-fleet.py` |
| `evidence/scenario-runs.md` (this child) | Create | One row per new scenario and executor, each real-window SKIP row naming its blocker |
| `../007-terminal-visual-recommendations/scratch/q144/` | Reference | The Q144 pack committed as an input to the visual decisions, unchanged here |
<!-- /ANCHOR:scope -->

---

<!-- ANCHOR:requirements -->
## 4. REQUIREMENTS

REQ ids run in one sequence across the P0 and P1 tables. A new requirement takes the highest REQ id plus one. validate.sh does not link ids between files.

### P0 - Blockers (MUST complete)

| ID | Requirement | Acceptance Criteria |
|----|-------------|---------------------|
| REQ-001 | Six component pictures land in `.skilled/skills/system-skilled-bots/assets/screenshots/components/desktop/` as `<name>.png`, each with an index row at 30 to 35. | `ls .skilled/skills/system-skilled-bots/assets/screenshots/components/desktop/*.png \| wc -l` prints 35, and a rerun of the render script reproduces an existing picture byte for byte. |
| REQ-002 | The cut 2 shot list at `scratch/capture/shots-cut2.tsv` names wait and expect strings that each settle on the screen's own text, a before-list state the redesigned screen cannot reach is dropped with its reason recorded, and both cut 2 binaries (2c389fca444 base, eb97668426e end) are retaken with it. | Each take records its settled, nosettle and timeout counts over the list's rows with no shot left at the timeout, every frame holds its own expected text, and `evidence/cut2/equality.sh` reruns the AC-013 text equality over the committed frames of both takes. |
| REQ-003 | Two scenarios land as `manual-testing-playbook/terminal-screen/real-window-look.md` (BOT-094) and `real-window-captures.md` (BOT-095), each carrying an EXECUTOR switch between stub and pi, both indexed in `manual-testing-playbook.md`. | `validate-playbook-package.cjs --package system-skilled-bots` prints `violations=0`, and `real-window-look.md` names 140x40, 46x36 and 92x12 with truecolor and mode 2026 recorded. |
| REQ-004 | The six fixture conversations draw as shots 105 to 111 under `assets/screenshots/terminal-screen/desktop/`. | `rg -c '^\| 1(0[5-9]\|1[01]) \|' .skilled/skills/system-skilled-bots/assets/screenshots/terminal-screen/index.md` prints 7, and the contact sheet carries the same seven tiles. |
| REQ-005 | Each new scenario runs twice, once with the stub executor and once with the pi executor on llmgateway glm-5.3-flash, inside a detached tmux with a clean environment, by an external DeepSeek pi worker. | `evidence/scenario-runs.md` holds one row per scenario and executor as `\| <scenario id> \| <executor and model> \| PASS/FAIL/SKIP \| <evidence> \|`, and a real-window turn records SKIP with its blocker. |

### P1 - Required (complete OR user-approved deferral)

| ID | Requirement | Acceptance Criteria |
|----|-------------|---------------------|
| REQ-006 | The finding that links, block quotes, tables and rules draw as raw markdown text is recorded for child 006 or 007, naming `src/text/markdown.rs` and its absent table, quote and link handling. | The finding is written against shots 105 and 111 and assigned to child 006 or 007, with no crate source edit in this child. |
| REQ-007 | The six fixture conversations under `runtime/bots-tui/tests/fixtures/conversations/` are read by a crate test target that draws each on the chat tab, with no file under the crate's `src/` changed. | `cargo test --locked --test conversations` passes, the raw markdown text is pinned as today's behaviour, and `git diff --name-only -- runtime/bots-tui/src` over this child's commits prints nothing. |
<!-- /ANCHOR:requirements -->

---

<!-- ANCHOR:success-criteria -->
## 5. SUCCESS CRITERIA

- **SC-001**: `ls .skilled/skills/system-skilled-bots/assets/screenshots/components/desktop/*.png | wc -l` prints 35 and `rg -c '^| 1(0[5-9]|1[01]) |' .skilled/skills/system-skilled-bots/assets/screenshots/terminal-screen/index.md` prints 7.
- **SC-002**: The playbook validator prints `violations=0` with both new scenarios indexed, each new scenario holds a stub row and a pi row in the run log, and the gallery test still reports 5 tests passed.
<!-- /ANCHOR:success-criteria -->

---

<!-- ANCHOR:risks -->
## 6. RISKS & DEPENDENCIES

| Type | Item | Impact | Mitigation |
|------|------|--------|------------|
| Dependency | External DeepSeek pi worker on llmgateway glm-5.3-flash | No run rows land, so the scenario evidence stays empty | Record SKIP with the blocker rather than a guessed verdict, and keep the log honest about what ran |
| Risk | A rewritten wait string settles on text that a later redesign changes again | Med | Wait on text the screen itself owns, then rerun the text equality check so a drift shows as a count instead of a silent pass |
| Risk | A real-window turn needs the operator at the keyboard | Med | Keep those turns operator only, record SKIP with the blocker and let the stub rows prove the rest of the scenario |
<!-- /ANCHOR:risks -->

---

<!-- ANCHOR:nfr -->
## L2: NON-FUNCTIONAL REQUIREMENTS
<!-- /ANCHOR:nfr -->

### Performance
- **NFR-P01**: N/A: no service runs here, the work is picture rendering and document edits.
- **NFR-P02**: N/A: no throughput path exists, each capture is a single run.

### Security
- **NFR-S01**: N/A: no auth surface, every command runs as the local operator.
- **NFR-S02**: N/A: no data protection surface, the artifacts are local pictures and local logs.

### Reliability
- **NFR-R01**: N/A: no uptime target, the work is one shot capture and one document write.
- **NFR-R02**: N/A: no error rate, a failed capture shows as a missing file and a count that falls short.

<!-- ANCHOR:edge-cases -->
## L2: EDGE CASES

- Empty input: a capture run with the six pictures already present keeps the count at 35 and reproduces an existing picture byte for byte.
- Maximum input: the widest screen the real-window scenario names is 140x40, and 46x36 and 92x12 cover the narrower shapes.
- Failure path: a wait string that never matches leaves the shot at the timeout and the settled count falls short of the total, which is the gap this child starts from.
<!-- /ANCHOR:edge-cases -->

<!-- ANCHOR:complexity -->
## L2: COMPLEXITY ASSESSMENT

| Dimension | Score | Notes |
|-----------|-------|-------|
| Scope | 9/25 | Two asset trees, the playbook and this child's scratch, no source code |
| Risk | 6/25 | No auth and no API, the risk is a stale wait string or a missed shot |
| Research | 6/20 | The cut 2 retake needs both binaries and a wait list derived from the current screen text |
| **Total** | **21/70** | **Level 2** |
<!-- /ANCHOR:complexity -->

<!-- ANCHOR:questions -->
## 10. OPEN QUESTIONS

- None. Q136 and Q137 waived the seven real-window shots, Q144 committed the visual pack and Q146 fixed the external runs, so nothing here is undecided.
<!-- /ANCHOR:questions -->

---
