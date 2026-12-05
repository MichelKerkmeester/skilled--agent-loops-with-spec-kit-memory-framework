---
title: "Implementation Summary"
description: "The Vibe packet now pins 3.2.1, holds thinking at max against the new --thinking flag and has one live dispatch on record."
trigger_phrases:
  - "vibe 3 2 1 repin implementation summary"
importance_tier: "normal"
contextType: "general"
_memory:
  continuity:
    packet_pointer: "cli-external-orchestration/runtime-lifecycle/004-cli-mistral-vibe-creation/025-vibe-3-2-1-repin"
    last_updated_at: "2026-12-05T12:41:58Z"
    last_updated_by: "claude-sonnet-5-5"
    recent_action: "Re-pinned the Vibe packet to 3.2.1 and ran the live proof"
    next_safe_action: "Commit when the operator asks"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "scaffold-025-vibe-3-2-1-repin"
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
<!-- FILL: Fill the folder name, the completion date and the level. Use the real date. GOOD: `004-rotate-logs-keep`. Completed 2026-10-24. Level 1. WEAK: Folder: TBD. -->

| Field | Value |
|-------|-------|
| **Spec Folder** | 025-vibe-3-2-1-repin |
| **Completed** | 2026-12-05 |
| **Level** | 2 |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:what-built -->
## What Was Built
<!-- FILL: Open with the user-visible change in two sentences, then list each changed file. GOOD: `--keep 3` leaves three archives in `logs/archive`. A plain run leaves all ten. WEAK: Implemented the feature. -->

Vibe dispatches start again. The binary moved to 3.2.1 with no re-pin, so the exact-version preflight refused every run. The packet, the dispatch hook, the deep-loop runner and their tests now pin 3.2.1, and one live deepseek-flash dispatch finished there.

### Phase 25: vibe-3-2-1-repin

A fresh capture showed what changed. `--thinking` now overrides the model row that holds max, so the closed-roster rule refuses any level but max. Print mode runs file writes and denies the shell under the default `accept-edits` policy, and `--add-dir` carried a write into a scratch directory. The catalog lost `mistral-medium-3.5` and gained rows that run at `high`, and `--enabled-tools` reports `grep` as matching no tool, so a read-only lineage passes `read_file` alone. The hook runner moved into the bundled runtime, so the 3.1.2 source citations in `guards-and-hooks.md` are marked as 3.1.2 reads and the hook behavior was re-proved live.

### Files Changed

| File | Action | Purpose |
|------|--------|---------|
| `.skilled/skills/cli-external-orchestration/cli-mistral-vibe/` (SKILL, README, references, playbook, hard rules, changelog v1.0.1.0) | Modified, Created | Pin 3.2.1 and record the changed contract |
| `.skilled/skills/cli-external-orchestration/` (SKILL, ROUTER, feature catalog) and `.skilled/skills/sk-prompt/SKILL.md` | Modified | Move the pin text |
| `.skilled/hooks/cli-dispatch/lib/dispatch-rule-checks.mjs` and its test | Modified | Refuse a `--thinking` level other than max |
| `.skilled/skills/system-deep-loop/runtime/` (runner, unit tests, stress shim and contracts) | Modified | `VIBE_VERSION` 3.2.1 and the one-tool read-only list |
| `.skilled/skills/system-skilled-bots/runtime/tests/` (stub, runner test) | Modified | Stub version and the read-only tool list |
| `.skilled/skills/sk-doc/sk-create-manual-testing-playbook/references/conversation-scenarios.md` | Modified | Note that print mode was re-proved on 3.2.1 |
| `.skilled/bin/skilled-loop` and `.skilled/hooks/session-handover/tests/skilled-loop-wrapper-launch-arguments.test.cjs` | Modified | Value-taking Vibe options gain `--thinking` and `--approval-policy`, with a hop test |
| `.vibe/README.md`, `.vibe/SYNC.md`, `.vibe/config.toml` | Modified | Version and the stale no-flag claim, no setting changed |
| `evidence/` | Created | Help text, nine export records, the live proof and `capture-notes.md` |
<!-- /ANCHOR:what-built -->

---

<!-- ANCHOR:how-delivered -->
## How It Was Delivered
<!-- FILL: Name the commands that proved it and the order they ran. GOOD: Ran `--keep 3` and a plain run, then the suite. All three passed. WEAK: Tested and shipped. -->

Each probe ran in a scratch directory with a fresh `VIBE_HOME`, the repository config and the rendered hooks, and with a harmless prompt. The rule change came with refused and accepted command forms in its test. The touched suites ran before and after, and the working tree stays uncommitted for the operator.
<!-- /ANCHOR:how-delivered -->

---

<!-- ANCHOR:decisions -->
## Key Decisions
<!-- FILL: Write one decision per row. Give the reason, not the label. GOOD: Option over environment variable: one run can pick a different count without editing config. WEAK: Used the best approach. -->

| Decision | Why |
|----------|-----|
| Follow the installed binary | The operator chose to re-pin to 3.2.1 and not downgrade. |
| Omit `--thinking` and refuse any level but max | The row already holds max, and a level below it runs a row the roster never approved. |
| Keep `--auto-approve` and skip `--approval-policy` | The default `accept-edits` policy runs writes, `--auto-approve` runs the shell, and the new flag adds no posture. |
| Change no `.vibe/config.toml` setting | 3.2.1 needs none. Turning off auto-update is the operator's choice in `~/.vibe/config.toml`. |
| Pass `--enabled-tools read_file` alone | 3.2.1 reports `grep` as matching no tool, so the old second flag only added a warning. |
<!-- /ANCHOR:decisions -->

---

<!-- ANCHOR:verification -->
## Verification
<!-- FILL: Write one check per row with the exact output. GOOD: `ls logs/archive | wc -l` after `--keep 3`: 3. After a plain run: 10. Suite: PASSED. WEAK: All tests pass. -->

| Check | Result |
|-------|--------|
| `node --test` on the rule suite | 66 pass, 0 fail, before and after |
| `vitest` on `cli-dispatch` | 417 pass in 5 files, before and after |
| `vitest` on `fanout-run`, `combo-matrix` and `executor-adapter-capabilities` | 284 pass, before and after |
| `vitest` on the bots runtime | 381 pass, 1 failed after the first edit and fixed by the read-only list change |
| Relaunch wrapper launch-arguments suite | 68 pass before, 70 pass after, and the two new tests fail (68 pass, 2 fail) against the old option list |
| Other `skilled-loop` wrapper suites (shell, claim-goal, decline-manual) | 43, 42 and 48 pass, 0 fail |
| Session reader test | 11 pass, before and after |
| sk-code quality gate on the 9 changed code files | `NO_BLOCKER_FOUND`, 0 findings |
| `parent-skill-check.cjs` on the hub | OK, version and packet changelog agree |
| VIB-CLI-001 on 3.2.1 | `exit_code` 0, `outcome` `finished`, the reply quoted the goal Objective line |
| End-to-end `--add-dir` write on 3.2.1 | `exit_code` 0, `outcome` `finished`, `e2e-proof.txt` written, row `thinking` `max` |
| `goal` checker | `RESULT: PASSED (5/5 checks)` |
<!-- /ANCHOR:verification -->

---

<!-- ANCHOR:limitations -->
## Known Limitations
<!-- FILL: Name one real limit and the workaround. GOOD: `--keep` deletes the older archives for good. Copy `logs/archive/` aside first when a run may cut too deep. WEAK: No limitations. -->

1. **The interactive hook scenarios did not rerun.** The 26 conversation scenarios ran on 3.1.2, and only the print-mode paths and one guard deny were re-proved on 3.2.1.
2. **Whether `allowed_models` closes the catalog is UNKNOWN on 3.2.1.** The dispatch preflight refuses a non-roster model, so the probe was not run.
3. **The cause of the upgrade is UNKNOWN.** `enable_auto_update` defaults to true, and setting it false is untested against a real upgrade.
4. **The wrapper still denies `--model` on a hop for a 3.1.2 reason.** Its test says the flag is headless-only, and the 3.2.1 help drops that wording. It was left unchanged because the replay or record choice is a behavior decision.
5. **A read-only lineage cannot search.** With `grep` gone and the shell disabled, it can read named files only.
<!-- /ANCHOR:limitations -->

---


