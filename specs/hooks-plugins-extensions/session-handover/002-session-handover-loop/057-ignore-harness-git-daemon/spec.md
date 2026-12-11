---
title: "Feature Specification: Stop the handover live-shell check from counting the harness git file-monitor daemon as running work"
description: "The handover prepare step counted Claude Code's git file-monitor wrapper shell as running work and refused every handover. The live-shell check now skips that daemon."
trigger_phrases:
  - "ignore harness git daemon"
  - "stop the handover live shell check from counting"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: spec-core | v2.4 -->
# Feature Specification: Stop the handover live-shell check from counting the harness git file-monitor daemon as running work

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
| **Created** | 2026-12-11 |
| **Branch** | `scaffold/057-ignore-harness-git-daemon` |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:problem -->
## 2. PROBLEM & PURPOSE
<!-- FILL: State the problem in two sentences: what breaks, and for whom. GOOD: The rotate-logs script never deletes old archives, so a host that copies `logs/archive` fills its disk. WEAK: The script has issues with output. -->

### Problem Statement
In a Claude Code session, `prepare` refused every handover with `Claude still has a live shell child (sh, pid ...)`. The shell was Claude Code's own wrapper around git's file-monitor daemon, which lives for the whole session and runs no agent work, so the operator could never hand off.

### Purpose
`prepare` skips a runtime shell child whose command line runs `git fsmonitor--daemon`, and still refuses every other live shell child.
<!-- /ANCHOR:problem -->

<!-- ANCHOR:measured-behavior -->
### Measured Behavior
<!-- FILL: Run the command this change affects and paste the command and its verbatim output. Quote every number the spec states about current behavior from this block. Write `N/A:` and a reason when no command applies. GOOD: `bash scripts/rotate-logs.sh` with 10 archives, then `ls logs/archive | wc -l` prints 10. WEAK: The script deletes old logs. -->
```text
$ node .skilled/hooks/session-handover/bin/session-handover.cjs prepare --handoff <note> --session <id> --runtime claude
[session-handover] Claude still has a live shell child (sh, pid 16813)
exit 2
$ ps -o command -p 16813
/bin/sh -c ... /usr/bin/git ... fsmonitor--daemon run
```
<!-- /ANCHOR:measured-behavior -->

---

<!-- ANCHOR:scope -->
## 3. SCOPE
<!-- FILL: List three to five things this change does, each starting with a verb. Before you list a new file, module, option, layer or dependency, name what fails today without it, or drop it. GOOD: Add a `--keep <n>` option that deletes all but the newest n archives in `logs/archive/`. WEAK: Update the script and docs. -->

### In Scope
- Skip a shell child whose `ps -o args=` line names `fsmonitor--daemon` in the live-shell check.
- Add a CLI test that proves the daemon no longer blocks `prepare`.

### Out of Scope
- Other long-lived helper processes - none was observed, and each needs its own evidence.
- Changing the `comm`-only process table read - the extra lookup runs only for a candidate shell.

### Files to Change

| File Path | Change Type | Description |
|-----------|-------------|-------------|
| `.skilled/hooks/session-handover/bin/session-handover.cjs` | Modify | Skip the harness git daemon shell |
| `.skilled/hooks/session-handover/tests/session-handover-cli.test.cjs` | Modify | Fake `ps` args branch and one new test |
<!-- /ANCHOR:scope -->

---

<!-- ANCHOR:requirements -->
## 4. REQUIREMENTS
<!-- FILL: Write one testable requirement per row. Name the exact command or output. GOOD: With 10 archives, `bash scripts/rotate-logs.sh --keep 3` exits 0 and `ls logs/archive | wc -l` prints 3. WEAK: The option should work well. -->
REQ ids run in one sequence across the P0 and P1 tables. A new requirement takes the highest REQ id plus one. validate.sh does not link ids between files.

### P0 - Blockers (MUST complete)

| ID | Requirement | Acceptance Criteria |
|----|-------------|---------------------|
| REQ-001 | `prepare` does not refuse when the only runtime shell child runs `git fsmonitor--daemon` | The new CLI test passes |

### P1 - Required (complete OR user-approved deferral)

| ID | Requirement | Acceptance Criteria |
|----|-------------|---------------------|
| REQ-002 | Every other live shell child still refuses | The existing live-shell tests pass, 211 of 211 in the file |
<!-- /ANCHOR:requirements -->

---

<!-- ANCHOR:success-criteria -->
## 5. SUCCESS CRITERIA
<!-- FILL: Write one measurable outcome per line. A command can prove it. GOOD: With 10 archives in `logs/archive`, `bash scripts/rotate-logs.sh --keep 3` leaves 3. WEAK: The feature is successful. -->

- **SC-001**: A real `prepare` in a Claude Code session no longer stops on the git file-monitor shell.
- **SC-002**: `node --test tests/session-handover-cli.test.cjs` reports 0 failures.
<!-- /ANCHOR:success-criteria -->

---

<!-- ANCHOR:risks -->
## 6. RISKS & DEPENDENCIES
<!-- FILL: Name one dependency and one risk. Give each a concrete mitigation. GOOD: A script that reads `--keep` with no value could delete every archive. Mitigation: reject a missing value with exit 2 and test it. WEAK: There may be some risk. -->

| Type | Item | Impact | Mitigation |
|------|------|--------|------------|
| Dependency | `ps -o args=` on macOS and Linux | A failed lookup returns false, so the shell still refuses | Fails closed by design |
| Risk | A real agent job whose command line names fsmonitor--daemon would be skipped | Low | Only git's own daemon subcommand carries that token |
<!-- /ANCHOR:risks -->

---

<!-- ANCHOR:questions -->
## 7. OPEN QUESTIONS
<!-- FILL: Write each open question as one line. Write `None` when nothing blocks. GOOD: Does a missing `--keep` value delete every archive? Decision: no, a missing value exits 2. WEAK: Edge cases are unclear. -->

- None
<!-- /ANCHOR:questions -->

---


