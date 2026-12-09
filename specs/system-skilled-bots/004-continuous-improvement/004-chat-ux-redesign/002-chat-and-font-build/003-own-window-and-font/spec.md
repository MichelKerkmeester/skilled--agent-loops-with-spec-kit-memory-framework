---
title: "Feature Specification: The bots screen in its own window in JetBrainsMono Nerd Font"
description: "`bots ui` runs in whatever terminal and font started it, and no setup check names the font. This phase opens the screen in its own window in Ghostty, WezTerm, kitty or Terminal.app in JetBrainsMono Nerd Font, and adds a font row to the setup check that offers the install. Superseded on 2026-12-08 by the operator's choice: plain `bots ui` now runs in place, and the window opens with `--terminal <name>`, built in `005-tellurion-picks/004-terminal-agnostic-launch`."
trigger_phrases:
  - "own window and font"
  - "bots ui own window"
  - "jetbrains mono nerd font default"
importance_tier: "important"
contextType: "implementation"
---
<!-- SPECKIT_TEMPLATE_SOURCE: spec-core | v2.4 -->
# Feature Specification: The bots screen in its own window in JetBrainsMono Nerd Font

<!-- SPECKIT_LEVEL: 2 -->
---

<!-- ANCHOR:metadata -->
## 1. METADATA

| Field | Value |
|-------|-------|
| **Level** | 2 |
| **Priority** | P1 |
| **Status** | Complete |
| **Created** | 2026-12-07 |
| **Branch** | `worktrees/661-openbot-chat-ux-redesign` |
| **Parent Spec** | ../spec.md |
| **Phase** | 3 of 3 |
| **Predecessor** | 002-stop-and-progress |
| **Successor** | None |
| **Handoff Criteria** | `bots ui` opens its own window in the font on this Mac, the setup check has its font row, the suites are green and this phase validates strictly |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:phase-context -->
## Phase Context

This is **Phase 3** of the chat and font build.

**Scope Boundary**: How the screen starts and whether the font is there. The `ui` and `setup` verbs of `.skilled/bin/bots.cjs`, the runtime's setup steps and the `/doctor:bots` command doc. The screen itself only takes the `--nerd-font` flag phase 001 added.

**Dependencies**:
- Phase 001's `--nerd-font` flag
- Ruling Q184 and Q186 in `../../decision-record.md`
- Ghostty 1.4.0 at `/Applications/Ghostty.app`, installed under Q186

**Deliverables**:
- A `bots ui` that opens its own window in the font, a flag to pick the terminal, and a font row that offers the install
  - Superseded on 2026-12-08 by the operator's choice: plain `bots ui` now runs in place, and the window opens with `--terminal <name>`, built in `005-tellurion-picks/004-terminal-agnostic-launch`.
<!-- /ANCHOR:phase-context -->

---

<!-- ANCHOR:problem -->
## 2. PROBLEM & PURPOSE

### Problem Statement
A terminal app cannot pick its font, so `bots ui` draws in whatever font its terminal uses and the Nerd Font icons cannot be relied on. The setup check has no row for the font, so nothing tells an operator it is missing.

### Purpose
`bots ui` opens the screen in its own window in JetBrainsMono Nerd Font with the icons on, and the setup check names the font and offers its install, as Q184 and Q186 ruled.

Superseded on 2026-12-08 by the operator's choice: plain `bots ui` now runs in place, and the window opens with `--terminal <name>`, built in `005-tellurion-picks/004-terminal-agnostic-launch`.
<!-- /ANCHOR:problem -->

<!-- ANCHOR:measured-behavior -->
### Measured Behavior
Run from the worktree root at `164d7c60536` on this Mac.
```text
$ node .skilled/bin/bots.cjs setup --check --json | jq -r '[.steps[].id] | join(" ")'
state config bot checker job:drain commit-trigger tool:cargo screen channel:telegram channel:slack channel:signal channel:whatsapp
$ grep -n "const run = spawnSync(bin, args" .skilled/bin/bots.cjs
3660:  const run = spawnSync(bin, args, { stdio: 'inherit' });
$ ls -d /Applications/{Ghostty,WezTerm,kitty}.app /System/Applications/Utilities/Terminal.app
ls: /Applications/kitty.app: No such file or directory
ls: /Applications/WezTerm.app: No such file or directory
/Applications/Ghostty.app
/System/Applications/Utilities/Terminal.app
```
The setup check has no font row, and `bots ui` runs the binary in the terminal that started it.
<!-- /ANCHOR:measured-behavior -->

---

<!-- ANCHOR:scope -->
## 3. SCOPE

### In Scope
- Open the screen in a new window of the first installed terminal, in the order Ghostty, WezTerm, kitty, Terminal.app, started in "JetBrainsMono NF" and given `--nerd-font`. Superseded on 2026-12-08 by the operator's choice: plain `bots ui` now runs in place, and the window opens with `--terminal <name>`, built in `005-tellurion-picks/004-terminal-agnostic-launch`.
- Add `--terminal <ghostty|wezterm|kitty|terminal|here>` to name one, where `here` runs the screen in the current terminal as today.
- Run in place, as today, when there is no desktop to open a window on: off macOS, over SSH, inside tmux or screen, with no TTY, or inside a window `bots ui` itself opened.
- Add a `font` row to `bots setup --check` that finds the font, and an install step that runs `brew install --cask font-jetbrains-mono-nerd-font` only after a yes.
- Make `/doctor:bots` report the font row.

### Out of Scope
- Installing the font or another terminal on any machine without the operator's yes (parent D6)
- Linux and Windows windows: off macOS the screen runs in place
- Docs and pictures: the parent's phase 003 owns them

### Files to Change

| File Path | Change Type | Description |
|-----------|-------------|-------------|
| `.skilled/bin/bots.cjs` | Modify | The window launch in `uiVerb`, the `--terminal` flag and its usage text |
| `.skilled/skills/system-skilled-bots/runtime/lib/ui-window.ts` | Create | Pick the terminal and build its argv, apart from the verb so a test can drive it with a fake filesystem and env |
| `.skilled/skills/system-skilled-bots/runtime/lib/first-run-setup.ts` | Modify | The font row and its install step. Amended from `setup-steps.ts`, which holds only the step engine: every setup row is built in `firstRunSteps` here |
| `.skilled/skills/system-skilled-bots/runtime/tests/` | Modify | Tests for the pick, each argv, the in-place cases and the font row |
| `.skilled/commands/doctor/bots.md` and its runtime mirrors | Modify | The font row in the doctor's report |
| `manual-testing-playbook/` | Create | Scenarios for the window and the font row |
<!-- /ANCHOR:scope -->

---

<!-- ANCHOR:requirements -->
## 4. REQUIREMENTS
REQ ids run in one sequence across the P0 and P1 tables. A new requirement takes the highest REQ id plus one. validate.sh does not link ids between files.

### P0 - Blockers (MUST complete)

| ID | Requirement |
|----|-------------|
| REQ-001 | With Ghostty installed and a desktop TTY, `bots ui` starts Ghostty with the font family `JetBrainsMono NF` running `bots ui --terminal here --nerd-font` plus the flags it was given, and exits 0. A test asserts the argv. Superseded on 2026-12-08 by the operator's choice: plain `bots ui` now runs in place, and the window opens with `--terminal <name>`, built in `005-tellurion-picks/004-terminal-agnostic-launch`. |
| REQ-002 | The pick follows Ghostty, WezTerm, kitty, Terminal.app, and each terminal's argv sets the font in the way its own docs give. A test covers each of the four, and each argv is checked against that terminal's docs, cited in the plan. Superseded on 2026-12-08 by the operator's choice: plain `bots ui` now runs in place, and the window opens with `--terminal <name>`, built in `005-tellurion-picks/004-terminal-agnostic-launch`. |
| REQ-003 | `bots ui` runs in place, as today, off macOS, with `SSH_CONNECTION` or `SSH_TTY` set, with `TMUX` or `STY` set, without a TTY on stdin and stdout, with `--terminal here`, and inside a window it opened. A test covers each case. Superseded on 2026-12-08 by the operator's choice: plain `bots ui` now runs in place, and the window opens with `--terminal <name>`, built in `005-tellurion-picks/004-terminal-agnostic-launch`. |
| REQ-004 | `bots setup --check --json` has a `font` row that passes when a JetBrainsMono Nerd Font file is in `~/Library/Fonts` or `/Library/Fonts`, and warns otherwise with the brew command as its next step. |
| REQ-005 | `npm test` and `npm run typecheck` exit 0. |

### P1 - Required (complete OR user-approved deferral)

| ID | Requirement |
|----|-------------|
| REQ-006 | `--terminal <name>` with a terminal that is not installed exits 2 and names the terminals it found. |
| REQ-007 | The setup install step runs the brew command only after a yes at a TTY, and says what it would run otherwise. |
| REQ-008 | `/doctor:bots` reports the font row with its next step. |
| REQ-009 | Scenarios for the window and the font row are written and run on an external executor CLI, with their verdicts recorded. |

> Acceptance criteria for these requirements live in `acceptance-criteria.md`,
> which is the document that decides whether this packet may close.
<!-- /ANCHOR:requirements -->

---

<!-- ANCHOR:success-criteria -->
## 5. SUCCESS CRITERIA

- **SC-001**: On this Mac, `bots ui` from Terminal.app opens a Ghostty window showing the screen in JetBrainsMono NF with the icons drawn, and the operator confirms it on screen. Superseded on 2026-12-08 by the operator's choice: plain `bots ui` now runs in place, and the window opens with `--terminal <name>`, built in `005-tellurion-picks/004-terminal-agnostic-launch`.
- **SC-002**: `bots setup --check --json | jq '.steps[] | select(.id=="font")'` prints a passing row on this Mac.
<!-- /ANCHOR:success-criteria -->

---

<!-- ANCHOR:risks -->
## 6. RISKS & DEPENDENCIES

| Type | Item | Impact | Mitigation |
|------|------|--------|------------|
| Dependency | Each terminal's way to set a font from the command line | High: a wrong flag opens the window in the wrong font | Check each against its own docs before writing the argv, and run Ghostty and Terminal.app for real on this Mac |
| Risk | Terminal.app has no font flag | Med | Set the font on the new window through AppleScript, or open a generated profile. The plan picks one after a live check |
| Risk | Scripts and harnesses that run `bots ui` start opening windows | High | The in-place rules of REQ-003 cover tmux, SSH and no TTY, and the playbook harness runs in tmux |
<!-- /ANCHOR:risks -->

---

<!-- ANCHOR:nfr -->
## L2: NON-FUNCTIONAL REQUIREMENTS
<!-- /ANCHOR:nfr -->

### Performance
- **NFR-P01**: The terminal pick checks at most four paths and reads no network.
- **NFR-P02**: The font row reads two folders and finishes in under a second.

### Security
- **NFR-S01**: Every launch is an argv with no shell. The repo and skilled-tree paths go in as arguments and are never pasted into a script string, and the AppleScript route quotes them.
- **NFR-S02**: Nothing is installed without a yes.

### Reliability
- **NFR-R01**: A terminal that fails to start falls back to running in place, with one line that says why.
- **NFR-R02**: A window `bots ui` opened never opens another one.

---

<!-- ANCHOR:edge-cases -->
## L2: EDGE CASES

- Empty input: `bots ui` with no flags on a Mac with none of the three extra terminals opens Terminal.app.
- Maximum input: every flag `bots ui` takes today travels into the new window unchanged.
- Failure path: `--terminal kitty` with no kitty exits 2 with the list of terminals found.
<!-- /ANCHOR:edge-cases -->

---

<!-- ANCHOR:complexity -->
## L2: COMPLEXITY ASSESSMENT

| Dimension | Score | Notes |
|-----------|-------|-------|
| Scope | 12/25 | About 6 files in the CLI, the runtime library and one command doc |
| Risk | 12/25 | A changed default for `bots ui`, four external launch routes |
| Research | 12/20 | Four terminals' launch and font flags to check against their docs |
| **Total** | **36/70** | **Level 2** |
<!-- /ANCHOR:complexity -->

---

<!-- ANCHOR:questions -->
## 10. OPEN QUESTIONS

- How Terminal.app takes the font. Decision: settled in setup by a live check on this Mac, AppleScript or a generated profile, and recorded in the plan.
<!-- /ANCHOR:questions -->

---
