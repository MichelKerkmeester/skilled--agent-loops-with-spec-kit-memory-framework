---
title: "Implementation Summary"
description: "All five adopt-now teachings are built: a verify must be able to fail, a missing count is never 0, one shape rule, no --diff-read and a named child-loop pattern. Every gate passes."
trigger_phrases:
  - "teachings build implementation summary"
importance_tier: "normal"
contextType: "general"
_memory:
  continuity:
    packet_pointer: "system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/008-teachings-build"
    last_updated_at: "2026-12-11T05:13:15Z"
    last_updated_by: "generate-context"
    recent_action: "Recorded deep review iterations 1-2 and finished local doc alignment"
    next_safe_action: "Run post.sh 3, then dispatch deep review iterations 4 to 10 and synthesize"
    packet_purpose: "Purpose: The loop refuses to verify unmet work, never invents a zero count and carries less code, with every gate still green."
    blockers: []
    key_files:
      - "review/deep-review-config.json"
      - "review/deep-review-strategy.md"
    session_dedup:
      fingerprint: "sha256:8cfea9a70356ddefeca4c6818239da92bfe0f08905ebd1f88bb03af9b0c2a7bb"
      session_id: "scaffold-008-teachings-build"
      parent_session_id: null
    session_ref:
      runtime: "claude"
      sessionId: "d7a2f7d0-cee4-4faf-aa62-fa83b0d1d382"
      workspace: "/Users/michelkerkmeester/worktrees/public/673-dynamic-loop-mode"
      savedAt: "2026-12-11T05:13:15Z"
      locatorKind: "transcript_path"
      version: 1
    completion_pct: 100
    open_questions: []
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: impl-summary-core | v2.4 -->
# Implementation Summary

<!-- SPECKIT_LEVEL: 1 -->
<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->

---

<!-- ANCHOR:metadata -->
## Metadata
<!-- FILL: Fill the folder name, the completion date and the level. Use the real date. GOOD: `004-rotate-logs-keep`. Completed 2026-10-24. Level 1. WEAK: Folder: TBD. -->

| Field | Value |
|-------|-------|
| **Spec Folder** | 008-teachings-build |
| **Completed** | 2026-12-11 |
| **Level** | 1 |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:what-built -->
## What Was Built
<!-- FILL: Open with the user-visible change in two sentences, then list each changed file. GOOD: `--keep 3` leaves three archives in `logs/archive`. A plain run leaves all ten. WEAK: Implemented the feature. -->

A loop can no longer close a row as verified with a check that passes whether or not the work was done, and the `/deep:loop` workflow no longer writes a missing findings count as 0. Both failures were seen in the live trials. The runner also got smaller, from 882 to 862 lines.

### Phase 8: teachings-build

When you draft a loop, the contract now tells you to write each `verify` as the command that answers the row's evidence bar, so it exits nonzero when the work is unmet. When an executor forgets its `COUNTS` or `FIXED` line, the workflow records a `failed` row instead of a clean 0, so a rotation cannot stop `done` on missing data.

`loop.cjs check` now applies one shape rule: a rotation needs a `repeat:` line and a list or graph may not have one. `after` edges are legal everywhere. The unread `--diff-read` flag is gone, and the contract names the child-loop pattern for an item that hides its own cycle.

| Item | State | Proof |
|------|-------|-------|
| 1. Verify rule | Built | `grep -c 'must exit nonzero when the evidence bar is unmet'` on the contract prints 1, `grep -c 'git diff --check'` prints 0, the YAML grep prints 1 |
| 2. Counts rule | Built | `grep -c 'Use 0 for each count that is absent'` on the YAML prints 0, `grep -c 'never as 0'` prints 1 |
| 3. One shape rule | Built | `grep -c 'does not allow after edges'` on `loop.cjs` prints 0, runner suite pass 51 fail 0 |
| 4. Delete `--diff-read` | Built | grep over the four files prints nothing, run-2 trial `status` prints `"stop":"capped"` |
| 5. Child-loop sentence | Built | `grep -c 'make that cycle a child loop'` prints 1, the child verify on the run-2 trial prints `not-done` |

No adopt-now item is blocked.

### Files Changed

| File | Action | Purpose |
|------|--------|---------|
| `.skilled/skills/system-deep-loop/deep-loop/references/loop-contract.md` | Modified | Verify rule, rotation example, shape sentence, record docs without `--diff-read`, child-loop paragraph |
| `.skilled/commands/deep/assets/deep-loop.yaml` | Modified | Verify drafting line, counts rule, `record_command` without `--diff-read` |
| `.skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs` | Modified | Two-branch shape rule, no `--diff-read` flag or `diff_read` field |
| `.skilled/skills/system-deep-loop/deep-loop/scripts/tests/loop.test.cjs` | Modified | Two shape tests now accept, `diff_read` expectations removed |
| `.skilled/skills/system-deep-loop/manual-testing-playbook/loop-mode/check-contract-shape.md` | Modified | LM-001 refuses a list with a repeat line |
| `.skilled/skills/system-deep-loop/manual-testing-playbook/loop-mode/rotation-stop-status.md` | Modified | LM-004 passes the counts the runner requires |
| `.skilled/skills/system-deep-loop/manual-testing-playbook/manual-testing-playbook.md` | Modified | LM-001 index row |
| `.skilled/skills/system-deep-loop/{SKILL.md,mode-registry.json,description.json,hub-router.json}` | Modified | Version 2.3.0.1 |
| `.skilled/skills/system-deep-loop/changelog/v2.3.0.1.md` | Created | One line per item |
| `.skilled/bin/lib/compiled-routing/013-live-activation/activation/system-deep-loop/manifest.json` | Modified | Refreshed after the version bump |
<!-- /ANCHOR:what-built -->

---

<!-- ANCHOR:how-delivered -->
## How It Was Delivered
<!-- FILL: Name the commands that proved it and the order they ran. GOOD: Ran `--keep 3` and a plain run, then the suite. All three passed. WEAK: Tested and shipped. -->

Each item went to one DeepSeek V4.1 Flash max worker through cli-opencode's opencode-go route, with one brief and one change. The orchestrator snapshotted the four target files before each worker, read the diff against the snapshot, ran the item's proof commands and reran every gate before the next item started. The gates are the runner suite, the goal-lint suite, `parent-skill-check.cjs` and the fenced bash blocks of the four loop-mode playbook scenarios. Briefs and worker logs are in `scratch/workers/`. The cli-mistral-vibe fallback was never needed. Nothing was committed or pushed.
<!-- /ANCHOR:how-delivered -->

---

<!-- ANCHOR:decisions -->
## Key Decisions
<!-- FILL: Write one decision per row. Give the reason, not the label. GOOD: Option over environment variable: one run can pick a different count without editing config. WEAK: Used the best approach. -->

| Decision | Why |
|----------|-----|
| Fix LM-004 first as item 0 | The baseline gate run failed it, because the run 2 fixer added a count guard to `loop.cjs` after the scenario was written. The goal needs all four scenarios at exit 0 |
| Update LM-001 inside item 3 | The build sheet missed that LM-001 used a list with an `after` edge as its refused case. Item 3 makes that legal, so the scenario now refuses a list with a repeat line |
| One 2.3.0.1 bump for the whole build | 2.3.0.0 is itself uncommitted, so one patch with a changelog line per item is the readable record |
| Refresh the compiled-route manifest | The version bump changed the router policy hash and `freshness` reported `stale-manifest` |
<!-- /ANCHOR:decisions -->

---

<!-- ANCHOR:verification -->
## Verification
<!-- FILL: Write one check per row with the exact output. GOOD: `ls logs/archive | wc -l` after `--keep 3`: 3. After a plain run: 10. Suite: PASSED. WEAK: All tests pass. -->

| Check | Result |
|-------|--------|
| Runner suite `node --test .skilled/skills/system-deep-loop/deep-loop/scripts/tests/` | PASS, pass 51 fail 0, exit 0 |
| Goal lint suite `node --test .skilled/skills/sk-doc/sk-create-goal/scripts/tests/` | PASS, pass 47 fail 0, exit 0 |
| `node .skilled/commands/doctor/scripts/parent-skill-check.cjs .skilled/skills/system-deep-loop` | PASS, exit 0 |
| Four loop-mode playbook scripts | PASS, each exit 0 |
| `compiled-route-manifest.cjs freshness --hub system-deep-loop` | PASS, `"fresh":true` |
<!-- /ANCHOR:verification -->

---

<!-- ANCHOR:limitations -->
## Known Limitations
<!-- FILL: Name one real limit and the workaround. GOOD: `--keep` deletes the older archives for good. Copy `logs/archive/` aside first when a run may cut too deep. WEAK: No limitations. -->

1. **The verify rule is advice, not a check.** The runner cannot tell whether a verify command can fail. The contract and the drafting step say so, and a reviewer must still read each `verify` cell.
2. **Old rows keep `diff_read`.** Rows written before this build still carry the field. The runner ignores it, so they read the same.
3. **The playbook coverage note still names 2.3.0.0.** `manual-testing-playbook.md` line 36 describes coverage at the version the scenarios were written for. It was left as is.
<!-- /ANCHOR:limitations -->

---


