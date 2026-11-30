---
title: "Feature Specification: Relaunch from repo root and subfolder-safe Claude hook guard"
description: "A hand-over relaunches the receiver in the cwd the relaunch record carries, so a session that drifted into a subfolder hands over a receiver whose CLAUDE_PROJECT_DIR is that subfolder. Every Skilled Claude hook command guards on .skilled/hooks in that folder and exits 0 silently there. The receiver therefore runs with no hand-over nudges, no spec gate, no dispatch guards and no env-secret guard."
trigger_phrases:
  - "relaunch from repo root"
  - "relaunch from repo root and subfolder safe claude"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: spec-core | v2.4 -->
# Feature Specification: Relaunch from repo root and subfolder-safe Claude hook guard

<!-- SPECKIT_LEVEL: 1 -->
---

<!-- ANCHOR:metadata -->
## 1. METADATA
<!-- FILL: Fill every row: level, priority, status, date and branch. Use the real branch name. GOOD: Priority P1. Status Draft. Branch `feat/rotate-logs-keep`. WEAK: Priority TBD. Status maybe. -->

| Field | Value |
|-------|-------|
| **Level** | 1 |
| **Priority** | P1 |
| **Status** | Complete |
| **Created** | 2026-11-30 |
| **Branch** | `main` |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:problem -->
## 2. PROBLEM & PURPOSE
<!-- FILL: State the problem in two sentences: what breaks, and for whom. GOOD: The rotate-logs script never deletes old archives, so a host that copies `logs/archive` fills its disk. WEAK: The script has issues with output. -->

### Problem Statement
Claude Code keeps a Bash `cd` between tool calls, so a session that runs `cd .skilled/skills/.state/openbot-build` drifts its working folder into that subfolder. When it hands over, the `skilled-loop` wrapper (`.skilled/bin/skilled-loop`) starts the receiver in the cwd the relaunch record carries, so the receiver opens in the subfolder and its `CLAUDE_PROJECT_DIR` is that subfolder. Every Skilled Claude hook command starts with the guard `cd "${CLAUDE_PROJECT_DIR:-$PWD}" && { [ -e .skilled/hooks ] || exit 0; }`, so in that receiver every hook exits 0 silently: the hand-over nudges, the spec gate, the dispatch guards and the env-secret guard.

### Purpose
A hand-over lands the receiver at the repository root, and a Claude session opened in any subfolder of a Skilled checkout keeps its hooks, while a project without Skilled stays silent.
<!-- /ANCHOR:problem -->

<!-- ANCHOR:measured-behavior -->
### Measured Behavior
<!-- FILL: Run the command this change affects and paste the command and its verbatim output. Quote every number the spec states about current behavior from this block. Write `N/A:` and a reason when no command applies. GOOD: `bash scripts/rotate-logs.sh` with 10 archives, then `ls logs/archive | wc -l` prints 10. WEAK: The script deletes old logs. -->
```text
$ CLAUDE_PROJECT_DIR=/Users/michelkerkmeester/MEGA/Development/Skilled bash -c 'cd "${CLAUDE_PROJECT_DIR:-$PWD}" && { [ -e .skilled/hooks ] || exit 0; } && echo hook-ran'
hook-ran
exit=0
$ CLAUDE_PROJECT_DIR=/Users/michelkerkmeester/MEGA/Development/Skilled/.skilled/skills/.state/openbot-build bash -c 'cd "${CLAUDE_PROJECT_DIR:-$PWD}" && { [ -e .skilled/hooks ] || exit 0; } && echo hook-ran'
exit=0
```
<!-- /ANCHOR:measured-behavior -->

---

<!-- ANCHOR:scope -->
## 3. SCOPE
<!-- FILL: List three to five things this change does, each starting with a verb. Before you list a new file, module, option, layer or dependency, name what fails today without it, or drop it. GOOD: Add a `--keep <n>` option that deletes all but the newest n archives in `logs/archive/`. WEAK: Update the script and docs. -->

### In Scope
- Start every relaunched receiver, on every runtime the wrapper launches, in the recorded cwd when it holds its own `.skilled/hooks` and does not lie strictly below the start tree (the folder the loop started in when it holds a tree, else the git top of that folder when that holds one), else at the start tree when the cwd lies strictly below it, else at the top level of the git checkout the loop started in when the cwd lies inside it, else at `git -C <recorded cwd> rev-parse --show-toplevel`, and in the recorded cwd when that folder is outside git. The first branch is the D1 amendment the operator approved through AskUserQuestion on 2026-11-30 with the answer "Yes, amend D1 (Recommended)". The start-folder condition followed a second review and the operator's answer "Fix it".
- Change the Claude guard renderer so a project folder without `.skilled/hooks` moves to its git top level, tests again and exports `CLAUDE_PROJECT_DIR` as that top level before the script runs, and exits 0 only when both tests miss.
- Regenerate `.claude/settings.json` from the hook registry and resync the user-level copy in `~/.claude/settings.json`.
- Add regression tests for the relaunch from a subfolder, the guard in a Skilled subfolder and the guard in a subfolder of another checkout. Restate the advisor parity test's ban on git as the anchor so the fallback inside the project folder passes it.
- Update the three docs whose sentences describe the old guard or the old start folder.

### Out of Scope
- The hand-over note's recorded `cwd` field - it stays the truthful sender folder, and the history lookup and goal search still read it.
- Codex and Devin hook commands - they carry no tree guard, so they never went silent this way.
- Hook scripts that read the payload cwd before `CLAUDE_PROJECT_DIR` - the guard does not change the payload, so whether they work from a subfolder is a separate follow-up.

### Files to Change

| File Path | Change Type | Description |
|-----------|-------------|-------------|
| `.skilled/bin/skilled-loop` | Modify | Keep a cwd with its own tree, else start at the start checkout's or the cwd's git top level |
| `.skilled/skills/system-spec-kit/runtime/cli/runtime-mirrors/sync-hook-registrations.cjs` | Modify | Guard falls back to the git top level and exports `CLAUDE_PROJECT_DIR` there before it exits 0 |
| `.claude/settings.json` | Modify | Regenerated hook commands carrying the new guard |
| `.skilled/hooks/session-handover/tests/skilled-loop-wrapper-repo-root.test.cjs` | Modify | Relaunch from a subfolder, from a nested checkout, under a subfolder handoff root and from a folder with its own tree |
| `.skilled/skills/system-spec-kit/runtime/cli/tests/hook-registration-sync.vitest.ts` | Modify | Guard subfolder, other-checkout and exported-variable regression tests |
| `.skilled/skills/system-skilled-advisor/runtime/tests/hooks/settings-driven-invocation-parity.vitest.ts` | Modify | Restate its ban on git as the anchor as a check that the command starts with the project-folder `cd` and its tree test |
| `.skilled/bin/README.md` | Modify | Name the receiver's start folder |
| `.skilled/hooks/mcp-route-guard/claude/README.md` | Modify | Describe the new guard |
| `.skilled/hooks/decision-capture/claude/README.md` | Modify | Describe the new guard |
<!-- /ANCHOR:scope -->

---

<!-- ANCHOR:requirements -->
## 4. REQUIREMENTS
<!-- FILL: Write one testable requirement per row. Name the exact command or output. GOOD: With 10 archives, `bash scripts/rotate-logs.sh --keep 3` exits 0 and `ls logs/archive | wc -l` prints 3. WEAK: The option should work well. -->
REQ ids run in one sequence across the P0 and P1 tables. A new requirement takes the highest REQ id plus one. validate.sh does not link ids between files.

### P0 - Blockers (MUST complete)

| ID | Requirement | Acceptance Criteria |
|----|-------------|---------------------|
| REQ-001 | A relaunch whose record names a subfolder of a git checkout starts the receiver at that checkout's top level. | `skilled-loop-wrapper-repo-root.test.cjs` case 'a relaunch from a recorded subfolder starts the receiver at the git top level' passes and fails when the wrapper change is reverted. |
| REQ-002 | A guarded Claude hook run from a subfolder of a Skilled checkout runs its script. | `hook-registration-sync.vitest.ts` subfolder case sees the drift envelope from the missing adapter. |
| REQ-003 | A guarded Claude hook run outside a Skilled checkout exits 0 with no output, in a plain folder and in a subfolder of another git checkout. | The quiet cases in `hook-registration-sync.vitest.ts` pass. |

### P1 - Required (complete OR user-approved deferral)

| ID | Requirement | Acceptance Criteria |
|----|-------------|---------------------|
| REQ-004 | Every Skilled hook command in `.claude/settings.json` and `~/.claude/settings.json` carries the new guard. | A `jq` count of owned commands without the new guard prints 0 for both files. |
| REQ-005 | A recorded cwd outside any git checkout still starts the receiver in that folder. | The existing wrapper cases that assert `records[1].cwd` equals the recorded cwd still pass. |
| REQ-006 | A guarded Claude hook run from a subfolder of a Skilled checkout sees `CLAUDE_PROJECT_DIR` as the checkout root, and one run from a folder with its own tree sees the folder unchanged. | The exported-variable case in `hook-registration-sync.vitest.ts` passes, and `dispatch-preflight-lint` returns `permissionDecision: deny` for the same dsh payload from the root and from `.skilled/skills/.state/openbot-build`. |
| REQ-007 | A relaunch whose cwd lies in a separate checkout nested inside the start checkout starts at the start checkout's top level. | The wrapper case 'a relaunch from a checkout nested in the start checkout starts at the start checkout's top level' passes. |
| REQ-008 | A relaunch whose cwd holds its own `.skilled/hooks` stays in that cwd. | The wrapper case 'a relaunch from a folder that holds its own Skilled tree stays in that folder' passes. |
| REQ-009 | A relaunch whose cwd holds a vendored tree strictly below a start folder that holds a tree starts at the start checkout's top level, and a relaunch from a start folder with its own tree inside an outer checkout stays in that folder. | The wrapper cases 'a relaunch from a vendored tree below a start folder that holds a tree starts at the start checkout's top level' and 'a relaunch from a start folder that holds its own tree inside an outer checkout stays in that folder' pass. |
| REQ-010 | A relaunch whose cwd lies in a subfolder of a start folder that holds its own tree inside an outer checkout starts at that start folder. | The wrapper case 'a relaunch from a subfolder of a start folder that holds its own tree starts at that start folder' passes, and the wrapper file reports 11 of 11. |
<!-- /ANCHOR:requirements -->

---

<!-- ANCHOR:success-criteria -->
## 5. SUCCESS CRITERIA
<!-- FILL: Write one measurable outcome per line. A command can prove it. GOOD: With 10 archives in `logs/archive`, `bash scripts/rotate-logs.sh --keep 3` leaves 3. WEAK: The feature is successful. -->

- **SC-001**: `node --test .skilled/hooks/session-handover/tests/*.test.cjs` passes with the new case, from a 1079 of 1079 baseline.
- **SC-002**: `node sync-hook-registrations.cjs --check` prints PASS and `node .skilled/bin/sync-claude-user-hooks.mjs --check` prints OK after the resync.
<!-- /ANCHOR:success-criteria -->

---

<!-- ANCHOR:risks -->
## 6. RISKS & DEPENDENCIES
<!-- FILL: Name one dependency and one risk. Give each a concrete mitigation. GOOD: A script that reads `--keep` with no value could delete every archive. Mitigation: reject a missing value with exit 2 and test it. WEAK: There may be some risk. -->

| Type | Item | Impact | Mitigation |
|------|------|--------|------------|
| Dependency | `git` on the PATH of the wrapper and the hook shell | Without it the top-level lookup fails | Both fall back to the folder they already had, so behavior is unchanged |
| Risk | A nested checkout (a project folder that holds its own `.skilled/hooks` inside another git repository) would move to the outer top level if the guard always moved first | Med | The guard tests the project folder first and moves only when the tree is missing there |
<!-- /ANCHOR:risks -->

---

<!-- ANCHOR:questions -->
## 7. OPEN QUESTIONS
<!-- FILL: Write each open question as one line. Write `None` when nothing blocks. GOOD: Does a missing `--keep` value delete every archive? Decision: no, a missing value exits 2. WEAK: Edge cases are unclear. -->

- None
<!-- /ANCHOR:questions -->

---

