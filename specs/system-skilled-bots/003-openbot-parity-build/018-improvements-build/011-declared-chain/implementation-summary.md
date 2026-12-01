---
title: "Implementation Summary"
description: "Planned state of phase 11: nothing is built yet."
trigger_phrases:
  - "declared chain implementation summary"
importance_tier: "normal"
contextType: "general"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/003-openbot-parity-build/018-improvements-build/011-declared-chain"
    last_updated_at: "2026-11-29T18:41:06Z"
    last_updated_by: "018-plan-writer"
    recent_action: "Planned the phase"
    next_safe_action: "Build from tasks.md T000 once 018.017 and Depends on have merged"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "scaffold-011-declared-chain"
      parent_session_id: null
    completion_pct: 0
    open_questions: []
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: impl-summary-core | v2.4 -->
# Implementation Summary

<!-- SPECKIT_LEVEL: 3 -->
<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->

---

<!-- ANCHOR:metadata -->
## Metadata

| Field | Value |
|-------|-------|
| **Spec Folder** | 011-declared-chain |
| **Status** | Draft |
| **Completed** | Not yet |
| **Level** | 3 |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:what-built -->
## What Was Built

Nothing is built yet. The 018 plan unit wrote this folder's docs on 2026-11-29.

### Phase 11: declared-chain

The drain follows a chain the operator approved, under a stored hash, a step cap and no re-entry. No bot run touches the queue.

### Files Changed

| File | Action | Purpose |
|------|--------|---------|
| `.skilled/skills/system-skilled-bots/runtime/lib/chain.ts`, `.skilled/skills/system-skilled-bots/runtime/tests/chain.vitest.ts` | Planned | The chain reader and planner, with the row tests |
| `.skilled/skills/system-skilled-bots/runtime/lib/request-drain.ts`, `installer.ts`, `state-root.ts`, `run-record.ts` | Planned | The drain hook, the approval store and the `workflow` group |
| `.skilled/skills/system-skilled-bots/scripts/bot-check.cjs` and its fixture | Planned | The chain fixture |
| `.skilled/bin/bots.cjs` | Planned | The approve verb |
| `specs/system-skilled-bots/003-openbot-parity-build/contracts/records.md`, `refusals.md` | Planned | The `workflow` group and the refusal |
| `.skilled/skills/system-skilled-bots/runtime/lib/README.md` | Planned | The new `chain.ts` |
<!-- /ANCHOR:what-built -->

---

<!-- ANCHOR:how-delivered -->
## How It Was Delivered

Base: 384f58ee72311c20d31817b734388c1efbc9a53f

The unit opened on 2026-12-01 in its own worktree, cut from `system-skilled-bots` at the base above, which already holds 017, 015, 001 to 008. The Measured Behavior checks still showed the gap there: `ls $RT/lib/chain.ts` failed and `rg -c 'workflow approve' $B` printed nothing. `CHILD_REFUSED_VERBS` sits at line 235 now, not 211, with the same ten verbs. Z4 fills the rest of this section after the build.

### Parked Tasks

| Task | Waits for |
|------|-----------|
| T002, the approval store in `installer.ts` and `state-root.ts` | 018.010 merged |
| T006, the approve verb in `bots.cjs` | The surface set |
| T007, the contracts and `lib/README.md` | The surface set |
| Z1 and Z5 | The surface set |

### Deviations

The plan unit wrote these docs from the 018 plan and recorded these deviations from it, each with its evidence.

| # | Deviation | Evidence |
|---|-----------|----------|
| 1 | Every goal criterion is written out in full from the repository root | The plan's S1 to S7 use `vt`, `ct`, `rows_tested`, `$RT` and `$F`, which only tasks.md defines, so a goal line using them would fail with `command not found` |
| 2 | Acceptance checks that need a shell pipe or an alternation sit in labelled fences under the table | A raw copy of a cell's `\|` reaches the shell as a literal backslash and pipe, which breaks both a pipe and an alternation group |
| 3 | T003 adds no new fixture folder. The `workflow-clean` checkout is the chain fixture, and the checker's new `workflow-chain` line runs on it | `runtime/tests/bot-check.vitest.ts` pins the fixture folder set to the four clean folders plus one per hard invariant, and `workflow-clean` already holds a two-step chain on the `needs` model (`sort`, then `check` which needs `sort`) |
| 4 | T004 ran as two briefs, `setRunWorkflow` in `run-record.ts` first and the drain hook in `request-drain.ts` second | The executor rule is one change per brief, and the hook calls the record helper |
| 5 | D6 is a rewrite of the finished run's record by the drain, through `setRunWorkflow`, which also advances the generation stamp | `runner.ts` writes the group as null and is not in this child's Files to Change. Only a request with source `chain` is rewritten, so the queued-run test that pins an untouched record still passes |
| 6 | Each chain run of each workflow keeps one progress file, `<identity>/chains/<workflow id>/<chain run id>.json`, whose path `chain.ts` names and which refuses an unsafe workflow or chain run id. The pre-review found that a path named by the chain run alone let two workflows one run starts overwrite each other | A step with two `needs` entries must know whether the other one completed in the same chain run, and the request record's key set is fixed. The approved hash still goes under `state-root.ts` in T002 |
| 7 | The drain reads the approved digest through a new `DrainInput.approvedWorkflowDigest` seam. Absent, no workflow counts as approved, so no chain runs until T002 lands | T002, which writes the approval store, waits for 018.010. T002 must also make the store the seam's default in `request-drain.ts`, so `tasks.md` now names that file in T002 and checks that the `() => null` default is gone |
| 8 | CHK-010 searches for `source: CHAIN_SOURCE` in `request-drain.ts` instead of the literal `'chain'` | The drain names the source through `CHAIN_SOURCE`, which `chain.ts` defines as `'chain'`, so the literal search printed nothing on correct code |
| 9 | The two-drain race case runs a new follower driver, `tests/fixtures/chain-race-driver.cjs`, which is not in the Files to Change | The pre-review asked for a race case modelled on `race.vitest.ts`. Its driver runs a whole drain pass with no approval seam, so a separate driver calls `followChain` alone, and the shared driver stays untouched |

<!-- /ANCHOR:how-delivered -->

---

<!-- ANCHOR:decisions -->
## Key Decisions

| Decision | Why |
|----------|-----|
| The drain is the actor that enqueues a chain step | On a `completed` outcome it enqueues each step whose `needs` are all complete, with source `chain` |
| `bots workflow approve <workflow-id>` stores the sha256 of the workflow file under the state root | It is refused inside a bot run with `child-write-refused: workflow runs no write inside a bot run` |
| A hash that differs from the approved one stops the drain | A file whose hash differs from the approved one makes the drain enqueue nothing |
| `CHAIN_STEP_CAP` is 8 | A step runs at most once per chain run |
| `drain` and `enqueue` stay in `CHILD_REFUSED_VERBS` | No bot run touches the queue |
| The drain hook sets the run record's `workflow` group | It does so on the runs it queued |
<!-- /ANCHOR:decisions -->

---

<!-- ANCHOR:verification -->
## Verification

| Check | Result |
|-------|--------|
| Row tests, before `HANDOFF SURFACE` | `vt chain.vitest.ts "WF-10 <row>"` printed `1` for each of `follows`, `drift`, `bounds`, `bar` and `record`. `rows_tested WF-10` printed nothing, and the filtered `-t "^(WF-10) "` run printed `1` |
| Chain module holds no enqueue call | `rg -c 'enqueue' $RT/lib/chain.ts` printed nothing (exit 1), and `rg -c 'enqueue' $RT/lib/request-drain.ts` printed `3` |
| Runtime suite through `suite-lock.sh` | Before the pre-review: `npm test` exit 0, 62 files and 1090 tests, against the base's 61 files and 1080 tests. After its ten fixes: exit 0, 62 files and 1100 tests. `tests/chain.vitest.ts` holds 17 tests, `run-record.vitest.ts` gained 2 and `bot-check.vitest.ts` gained 1 |
| Type check | `npm run typecheck` exit 0 |
| Playbook validator | `PASS package=system-skilled-bots ... scenarios=58 ... violations=0` |
| Child-write bar on the verbs that exist today | `run x`, `drain` and `enqueue x --source t --key k` under `SKILLED_BOT_RUN_ID=x` printed `3` lines starting `bots: child-write-refused`. `workflow approve` waits for T006 |
| Checker line on the chain fixture | `bot-check.cjs scripts/fixtures/workflow-clean`, under temp `XDG_STATE_HOME` and `SKILLED_BOTS_STATE_ROOT`, exit 0, printing `PASS: workflow-chain: bots/review-chain.workflow.yaml: the drain follows 2 step(s) from sort under the step cap of 8, once an operator approves the file's sha256` |
| Host safety | No test or check wrote a `chains` folder under the real state root: `ls -d ~/.local/state/system-skilled-bots/*/chains` matched nothing |
| Pre-review fixes | The Opus high pre-review returned 3 P1 and 7 P2 findings. Each landed in its own commit with a test that fails when its fix is reverted or its guarded line is mutated: the library half of each code fix was reversed with `git apply -R` and the reviewer's surviving mutants M9, M12 to M16, M19, M20 and M23 were re-applied, and each failed its new test |
| Goal criteria and acceptance rows | Not marked yet. They wait for T002, T006, T007, Z1 to Z5 and the review |
<!-- /ANCHOR:verification -->

---

<!-- ANCHOR:limitations -->
## Known Limitations

1. **The line estimate.** The Level 3 rating rests on an inferred estimate of about 800 lines with tests, not a measurement. The phase diff line count at Z4 confirms or corrects it.
2. **The W28 bound of 3 Vibe workers at once is the plan's allocation.** The 018 plan does not measure how long the wave takes. The wave's elapsed time at Z4 would confirm the bound holds.
3. **No chain runs outside a test until T002 lands.** The drain's `approvedWorkflowDigest` seam has no default store yet, so every workflow reads as unapproved. T002 writes the store and makes it the seam's default, and the scheduled drain in `installer.ts` and the `bots drain` verb then read it.
4. **A chain step that parks on a question ends its chain run.** Only a `completed` outcome moves a chain on, and the resumed run is a request with source `answer`, which carries no chain link.
5. **Drains that follow one chain run take turns.** Every read and rewrite of a chain run's progress happens under its lock, `<progress file>.lock`. The lock is created exclusively and holds the holder's pid, and a lock whose holder is gone is taken over. Without it, the pre-review's replay lost a completed mark: a join step was never queued and the step cap was overrun. A drain that waits more than 10 seconds for a live holder gives up on that one completion. That completion is then never counted, so a step that needs it is never queued and its chain run stops there, but no step runs twice. The two-drain race case in `WF-10 bounds` pins the lock.
6. **For T006.** `bots workflow check` keeps only lines matching `WORKFLOW_LINE` in `bots.cjs`, which does not match the new `workflow-chain` id yet. T006 also weighs refusing `bots enqueue --source chain`, so only the drain writes a chain request.
<!-- /ANCHOR:limitations -->

---
