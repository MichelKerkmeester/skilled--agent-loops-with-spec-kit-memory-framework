---
title: "Feature Specification: Terminal app UI/UX testing scenarios and conversations for bots-ui"
description: "The bots-ui terminal app has three playbook scenarios, all test or source checks, and none an operator runs in the screen itself. This lane adds operator scenarios for every screen, key, click and size, scripted chat conversations, seeded fixture transcripts and live bot conversations."
trigger_phrases:
  - "terminal uiux scenarios"
  - "terminal app ui ux testing scenarios and conversations"
  - "bots-ui playbook scenarios"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: spec-core | v2.4 -->
# Feature Specification: Terminal app UI/UX testing scenarios and conversations for bots-ui

<!-- SPECKIT_LEVEL: 1 -->
---

<!-- ANCHOR:metadata -->
## 1. METADATA

| Field | Value |
|-------|-------|
| **Level** | 1 |
| **Priority** | P1 |
| **Status** | Complete |
| **Created** | 2026-12-04 |
| **Branch** | `worktrees/653-openbot-uiux-scenarios` |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:problem -->
## 2. PROBLEM & PURPOSE

### Problem Statement
The `bots-ui` terminal app draws four tabs, a composer, panels, themes, mouse selection and links, yet the skill's playbook holds three terminal scenarios, BOT-043 to BOT-045, and each runs a test or searches the source. No scenario has an operator open the screen and press the keys, so a frame that reads wrong to a person passes every check.

### Purpose
An operator can walk every built screen, key, click target, size and chat flow of `bots-ui` from the playbook, with exact steps and the exact text each screen should show.
<!-- /ANCHOR:problem -->

<!-- ANCHOR:measured-behavior -->
### Measured Behavior
```text
$ node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-bots
PASS package=system-skilled-bots tier=FAIL_CLOSED scenarios=58 categories=17 operator=52 routing_gold_excluded=6 violations=0 warnings=0
$ ls .skilled/skills/system-skilled-bots/manual-testing-playbook/terminal-screen/
banner-and-overlay.md  inbox-pane-answers.md  screen-refuses-without-binary.md
```
<!-- /ANCHOR:measured-behavior -->

---

<!-- ANCHOR:scope -->
## 3. SCOPE

### In Scope
- Write an inventory of every screen, state, key, click target and flow of `bots-ui` today, with the 020.006, 020.007 and 020.011 rows marked pending, in `scratch/uiux-inventory.md`.
- Add one playbook scenario per built UI area under `terminal-screen/` and one per chat flow under `conversations/`, registered in the root `manual-testing-playbook.md`.
- Add six seeded chat transcripts under `.skilled/crates/bots-tui/tests/fixtures/conversations/` with a README.
- Add two live bot conversation scenarios that run on a scratch state root through a llmgateway model.
- Amend the forward-looking playbook-count checks of the open 020 units to the new count, citing Q130.

### Out of Scope
- Scenarios for 020.006, 020.007 and 020.011 features - those features are not built; their scenarios are added when each unit merges.
- Any change to crate source or existing crate tests - the crate belongs to the 020.006 build in worktree 652.
- The epic `goal.md` and the state folder's `merge-gate.sh` - the coordinator amends those.
- Historical evidence rows that record a count observed at a past sha - they stay as written.

### Files to Change

| File Path | Change Type | Description |
|-----------|-------------|-------------|
| `.skilled/skills/system-skilled-bots/manual-testing-playbook/terminal-screen/*.md` | Create | One scenario per built UI area |
| `.skilled/skills/system-skilled-bots/manual-testing-playbook/conversations/*.md` | Create | Chat conversation and live bot scenarios |
| `.skilled/skills/system-skilled-bots/manual-testing-playbook/manual-testing-playbook.md` | Modify | Register each new scenario and the new count |
| `.skilled/crates/bots-tui/tests/fixtures/conversations/` | Create | Six transcripts and a README |
| `specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/0{06,07,08,10,11}-*/` | Modify | Forward-looking count checks from 58 to the new count |
<!-- /ANCHOR:scope -->

---

<!-- ANCHOR:requirements -->
## 4. REQUIREMENTS

REQ ids run in one sequence across the P0 and P1 tables.

### P0 - Blockers (MUST complete)

| ID | Requirement | Acceptance Criteria |
|----|-------------|---------------------|
| REQ-001 | Every new scenario follows the package's operator-scenario contract and is registered in the root index. | `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-bots` prints `PASS` with the new `scenarios=` count and `violations=0` |
| REQ-002 | Every screen string a scenario quotes is drawn by the source. | Each scenario's quoted strings were checked against `.skilled/crates/bots-tui/src`, and a sample of scenarios was driven in a real pty under tmux, recorded in `implementation-summary.md` |
| REQ-003 | No crate source or existing crate test changes. | `git diff --stat origin/system-skilled-bots -- .skilled/crates/bots-tui` lists only files under `tests/fixtures/conversations/` |

### P1 - Required (complete OR user-approved deferral)

| ID | Requirement | Acceptance Criteria |
|----|-------------|---------------------|
| REQ-004 | The six fixture transcripts parse and keep the transcript shape. | Each file parses as JSON, each message carries the nine transcript keys, ids are unique and human and bot turns alternate |
| REQ-005 | The live scenarios never touch the operator's real state root. | Each live scenario sets `SKILLED_BOTS_STATE_ROOT` and the config `stateRoot` inside its throwaway world |
| REQ-006 | The open units' forward-looking count checks name the new count. | `rg -n 'scenarios=58' specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/0{06,07,08,10,11}-*` prints no forward-looking row |
<!-- /ANCHOR:requirements -->

---

<!-- ANCHOR:success-criteria -->
## 5. SUCCESS CRITERIA

- **SC-001**: The playbook validator prints `PASS` with the new count and `violations=0`.
- **SC-002**: `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh <this folder> --strict` and the same on the parent print `RESULT: PASSED`.
<!-- /ANCHOR:success-criteria -->

---

<!-- ANCHOR:risks -->
## 6. RISKS & DEPENDENCIES

| Type | Item | Impact | Mitigation |
|------|------|--------|------------|
| Dependency | The 020.006 build in worktree 652 edits the same unit records this lane amends | A merge conflict on the count lines | The amendment changes only the count token and Q130 citation on each line |
| Risk | A worker quotes a screen string the source does not draw | A scenario that fails for a correct screen | Every file is read before commit, strings are checked in the source and sampled in a pty under tmux |
<!-- /ANCHOR:risks -->

---

<!-- ANCHOR:questions -->
## 7. OPEN QUESTIONS

- None. Decisions taken while the operator was away are recorded in `implementation-summary.md`.
<!-- /ANCHOR:questions -->

---
