---
title: "Feature Specification: Phase 9: docs-refresh"
description: "The bots skill's docs had drifted from the code the close-out built: stale CLI line pointers, counts and verb lists, an orphan banner picture, screenshots from before the redesign, and a channel sheet that printed its backticks. This child aligns every doc with the code, fixes the sheet at its printer, records the declined patterns and re-captures the whole picture set."
trigger_phrases:
  - "docs refresh"
  - "phase 9 docs refresh"
  - "screenshot refresh"
  - "do not adopt record"
  - "channel setup sheet backticks"
importance_tier: "important"
contextType: "implementation"
---
<!-- SPECKIT_TEMPLATE_SOURCE: spec-core | v2.4 -->
# Feature Specification: Phase 9: docs-refresh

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
| **Branch** | `worktrees/655-openbot-closeout-runtime`, at `744bb64dcea` when this child started |
| **Parent Spec** | ../spec.md |
| **Phase** | 9 of 10 |
| **Predecessor** | 008-other-recommendations |
| **Successor** | 010-final-gate-and-merge |
| **Handoff Criteria** | `validate.sh <child> --strict` prints `RESULT: PASSED`, every acceptance row is Met except the coordinator's review row, the doc alignment rerun lists no open finding, and `evidence/scenario-runs.md` holds a stub and an external PASS for BOT-184 |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:phase-context -->
## Phase Context

This is **Phase 9** of the open items close-out: the docs refresh after children 003 to 008 and 011 merged. It takes item 4.5 of `002-reference-repo-review/research/fable-review.md` and 4.9's five-axes row, and the operator's ruling Q165 that the whole published `assets/screenshots` set is re-captured once, here.

**Scope Boundary**: the bots skill's docs, its playbook and feature catalog, the published pictures, `ENV-REFERENCE.md`'s one bots row, one comment in `.skilled/bin/bots.cjs`, and the channel setup printer `runtime/lib/channel-setup.ts` with its test. No crate source file changes.

**Dependencies**:
- Children 003 to 008 and 011 merged, so the docs and pictures describe the merged head.
- The release binary built from the crate at the head, and the capture harness copied from children 002 and 007 of this close-out.
- `pi-worker.sh` DeepSeek workers for the Q146 scenario runs.

**Deliverables**:
- Every finding of `/local-doc-alignment system-skilled-bots` fixed, and a rerun with none open.
- Every `bots.cjs` pointer in `ARCHITECTURE.md` re-pointed and checked.
- The channel sheet printed without its inline code marks, with a red-first test and scenario BOT-184.
- The 25 Do not adopt rows recorded in `decision-record.md`.
- 112 desktop frames, 16 phone frames and 34 component pictures taken at the head, with one contact sheet holding every picture.
<!-- /ANCHOR:phase-context -->

---

<!-- ANCHOR:problem -->
## 2. PROBLEM & PURPOSE

### Problem Statement
The close-out's children changed the CLI, the runtime and the screen faster than the docs followed. `ARCHITECTURE.md` cited `main` at a line that is now a closing brace, docs counted five menu verbs where the screen has six, the component index listed a banner the crate no longer draws, and every published screenshot showed the screen before the redesign. `bots channel setup telegram` printed the sheet's link with the backticks that the markdown check needs, so an operator copying it took the marks along.

### Purpose
A reader of any bots doc, picture or setup sheet sees what the merged head does, and each claim can be checked against a line it cites.
<!-- /ANCHOR:problem -->

<!-- ANCHOR:measured-behavior -->
### Measured Behavior
Before the fix, `bots channel setup telegram` run under `script -q` in a throwaway world, with no token typed, printed:

```text
1. Open BotFather at `https://t.me/BotFather` and send /newbot.
2. Give the bot a name, then a username that ends in bot.
3. Keep the token BotFather replies with. Setup asks for it with echo off.
4. When setup prints a link code, open the bot's t.me link it prints and send the code to the bot.
secret value for telegram: 
```

The new test, run before the fix with `npx vitest run tests/channel-setup.vitest.ts -t "without the inline code marks"`:

```text
 FAIL  |light| tests/channel-setup.vitest.ts > CS-04 the shipped Slack manifest and step sheets > prints a sheet link as the operator types it, without the inline code marks
AssertionError: expected '1. Open BotFather at `https://t.me/Bo…' to be '1. Open BotFather at https://t.me/Bot…' // Object.is equality
      Tests  1 failed | 43 skipped (44)
```
<!-- /ANCHOR:measured-behavior -->

---

<!-- ANCHOR:scope -->
## 3. SCOPE

### In Scope
- Fix every finding of the doc alignment run for the topic `system-skilled-bots`, and every old name the brief lists.
- Re-point the 131 `bots.cjs:N` pointers in `ARCHITECTURE.md`, and add the bots column and the binary's environment reads to its terminal app section.
- Strip inline code marks from each manual step line at the printer, `manualLines` in `runtime/lib/channel-setup.ts`.
- Record the Do not adopt rows, remove the orphan `banner.png`, fix the two `chat-mockups.md` citations in both copies, and shorten the hub description to 130 characters or fewer.
- Re-capture the published picture set and build one contact sheet of every picture.

### Out of Scope
- Crate source changes - the crate lane owns them; a stale crate comment is named in the handoff instead.
- The parent's `spec.md`, `goal.md` and `decision-record.md` - the coordinator owns them.
- Real-window shots - waived for every set since ADR-002 of the screen-capture child, because they drive the operator's session.

### Files to Change

| File Path | Change Type | Description |
|-----------|-------------|-------------|
| `.skilled/skills/system-skilled-bots/runtime/lib/channel-setup.ts` | Modify | `manualLines` strips inline code marks |
| `.skilled/skills/system-skilled-bots/runtime/tests/channel-setup.vitest.ts` | Modify | The red-first test for the bare sheet line |
| `.skilled/skills/system-skilled-bots/manual-testing-playbook/channels/setup-sheet-prints-plain.md` | Create | Scenario BOT-184 |
| `.skilled/skills/system-skilled-bots/ARCHITECTURE.md`, `INSTALL-GUIDE.md`, `USER-GUIDE.md`, `SKILL.md`, the crate's `runtime/bots-tui/design/` mockups and the skill's READMEs, references, catalog and playbook | Modify | Alignment fixes, pointers, counts |
| `.skilled/skills/system-skilled-bots/assets/screenshots/` | Modify | Re-captured pictures, indexes and contact sheets; `banner.png` deleted |
| `.skilled/skills/system-spec-kit/runtime/ENV-REFERENCE.md` | Modify | The `NO_COLOR` row names the binary's own read |
| `.skilled/bin/bots.cjs` | Modify | One comment, same line count |
| `.skilled/commands/README.txt` | Modify | The create confirm sentence says each checkpoint its workflow defines |
| `.skilled/commands/bots/assets/bots-run-auto.yaml`, `bots-run-confirm.yaml` and `bots-run-presentation.txt` | None on net | An alignment round dropped the default run verb note and the review round restored it |
| `.skilled/commands/doctor/bots.md` | Modify | The setup leg passes `--repo "{root}"` |
| `.skilled/bin/lib/compiled-routing/013-live-activation/activation/system-skilled-bots/manifest.json` and its archive mirror under `specs/sk-doc/z_archive/019-skill-routing-refactor/015-router-unification-program/013-live-activation/activation/system-skilled-bots/` | Generated | The hub manifest re-minted for the shorter description |
| `specs/system-skilled-bots/003-openbot-parity-build/010-conversations/001-chat-ux-and-pane-map/design/mockups.md` | Modify | The packet copy of the chat mockups, kept byte-identical to the crate copy |
<!-- /ANCHOR:scope -->

---

<!-- ANCHOR:requirements -->
## 4. REQUIREMENTS

REQ ids run in one sequence across the P0 and P1 tables. A new requirement takes the highest REQ id plus one. validate.sh does not link ids between files.

### P0 - Blockers (MUST complete)

| ID | Requirement | Acceptance Criteria |
|----|-------------|---------------------|
| REQ-001 | Every doc alignment finding is fixed | A rerun of `/local-doc-alignment system-skilled-bots` reports no open finding |
| REQ-002 | The setup sheet prints bare | The new vitest case fails before the fix and passes after, and BOT-184 passes on the stub and on pi |
| REQ-003 | Every published picture shows the head | Every desktop, phone and component picture is rendered from a capture or gallery run at the head, and the contact sheet's `<img>` count equals `find assets/screenshots -name '*.png' | wc -l` |

### P1 - Required (complete OR user-approved deferral)

| ID | Requirement | Acceptance Criteria |
|----|-------------|---------------------|
| REQ-004 | Every `bots.cjs` pointer lands on its statement | Each of the 131 pointers printed beside its line and read |
| REQ-005 | Each Do not adopt row has a current reason | `decision-record.md` ADR-001 holds 25 rows, 7, 7, 5 and 6 by section |
| REQ-006 | Counts match | The playbook index, the component index, the gallery READMEs and the scenario counts agree with the validator and `STATES` |
| REQ-007 | The hub description fits | Strict packaging passes with no description warning, and the hub routing gates pass |
<!-- /ANCHOR:requirements -->

---

<!-- ANCHOR:success-criteria -->
## 5. SUCCESS CRITERIA

- **SC-001**: The alignment rerun's report lists 0 open findings.
- **SC-002**: The playbook validator prints `scenarios=160` and `violations=0`.
- **SC-003**: The contact sheet's `<img>` count equals the PNG count under `assets/screenshots`.
<!-- /ANCHOR:success-criteria -->

---

<!-- ANCHOR:risks -->
## 6. RISKS & DEPENDENCIES

| Type | Item | Impact | Mitigation |
|------|------|--------|------------|
| Dependency | The release binary at the head | Pictures of an older build | The harness refuses a crate with uncommitted source changes, and the index records the head |
| Risk | A shot whose wait text drifted captures the wrong moment | Med | A shot whose text never shows is a failure line, each was read and its expectation corrected, and the final run lists none |
<!-- /ANCHOR:risks -->

---

<!-- ANCHOR:nfr -->
## L2: NON-FUNCTIONAL REQUIREMENTS
<!-- /ANCHOR:nfr -->

### Performance
- **NFR-P01**: N/A, the one code change strips marks from at most a few sheet lines per setup run.

### Security
- **NFR-S01**: The scenario logs carry the gateway key redacted, checked by a search for the key's value.

### Reliability
- **NFR-R01**: The capture harness works only in temp roots and writes nothing outside its named output folder.

<!-- ANCHOR:edge-cases -->
## L2: EDGE CASES

- Empty input: a sheet line with no backtick prints unchanged.
- Maximum input: a line with several code spans loses each pair, and a lone backtick with no partner stays.
- Failure path: setup with no terminal prints the plan and `bots: setup-needs-tty: nothing changed` instead of the sheet.
<!-- /ANCHOR:edge-cases -->

<!-- ANCHOR:complexity -->
## L2: COMPLEXITY ASSESSMENT

| Dimension | Score | Notes |
|-----------|-------|-------|
| Scope | 16/25 | About 60 doc files, 162 pictures, one code line |
| Risk | 6/25 | Docs and pictures, one printer line with its test |
| Research | 10/20 | Each finding re-checked against the code before the fix |
| **Total** | **32/70** | **Level 2** |
<!-- /ANCHOR:complexity -->

<!-- ANCHOR:questions -->
## 10. OPEN QUESTIONS

- None blocks this child. The stale crate comment in `src/ids.rs` that names Activity as the opening tab is named for the crate lane.
<!-- /ANCHOR:questions -->

---
