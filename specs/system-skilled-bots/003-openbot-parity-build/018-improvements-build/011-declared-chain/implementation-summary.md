---
title: "Implementation Summary"
description: "Phase 11 is built, reviewed and closed: every task, both review rounds and every acceptance row."
trigger_phrases:
  - "declared chain implementation summary"
importance_tier: "normal"
contextType: "general"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/003-openbot-parity-build/018-improvements-build/011-declared-chain"
    last_updated_at: "2026-11-29T18:41:06Z"
    last_updated_by: "018-plan-writer"
    recent_action: "Closed the phase at Z4 after the round one fixes"
    next_safe_action: "The narrow Opus high re-review, then the coordinator merges the child"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "scaffold-011-declared-chain"
      parent_session_id: null
    completion_pct: 100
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
| **Status** | Complete |
| **Completed** | 2026-12-01 |
| **Level** | 3 |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:what-built -->
## What Was Built

The drain follows a declared workflow chain once an operator approves the workflow file. `bots workflow approve <workflow-id>` stores the file's sha256 under the state root. After a completed run the drain queues each step whose needs are all complete, with source `chain`, while the file still hashes to the approved digest. One chain run starts at most 8 steps and each step once, and the drain sets the run record's `workflow` group on each run it queued. A bot run cannot approve, queue or drain: every form of the approve verb is refused before the parser, and `bots enqueue --source chain` is a usage error. Both review rounds are closed and every acceptance row reads Met.

### Phase 11: declared-chain

The drain follows a chain the operator approved, under a stored hash, a step cap and no re-entry. No bot run touches the queue.

### Files Changed

| File | Action | Purpose |
|------|--------|---------|
| `.skilled/skills/system-skilled-bots/runtime/lib/chain.ts`, `.skilled/skills/system-skilled-bots/runtime/tests/chain.vitest.ts`, `.skilled/skills/system-skilled-bots/runtime/tests/fixtures/chain-race-driver.cjs` | Created | The chain reader, progress file, lock and planner, with the row tests and the two-drain race driver |
| `.skilled/skills/system-skilled-bots/runtime/lib/request-drain.ts`, `run-record.ts` | Modified | The drain hook, its approval default and the `workflow` group rewrite |
| `.skilled/skills/system-skilled-bots/runtime/lib/installer.ts`, `state-root.ts` | Modified | `approveWorkflow`, and the approval file's path and reader |
| `.skilled/skills/system-skilled-bots/scripts/bot-check.cjs`, `runtime/tests/bot-check.vitest.ts`, `runtime/tests/run-record.vitest.ts` | Modified | The `workflow-chain` checker lines and the record rewrite tests |
| `.skilled/bin/bots.cjs`, `.skilled/skills/system-skilled-bots/runtime/tests/workflow.vitest.ts` | Modified | The approve verb, its bar, the `--source chain` usage error, the `workflow-chain` lines in `workflow check`, and the `WF-10 approve` tests |
| `specs/system-skilled-bots/003-openbot-parity-build/contracts/records.md`, `refusals.md`, `cli-json.md` | Modified | The `workflow` group, the chain request, progress and approval files, the new refusals and the approve verb's JSON line |
| `.skilled/skills/system-skilled-bots/runtime/lib/README.md` | Modified | The new `chain.ts` and the approval store |
| `.skilled/skills/system-skilled-bots/ARCHITECTURE.md`, `assets/architecture-map.html` | Modified | Every `declared-chain` connection moved to built |
| `.skilled/skills/system-skilled-bots/feature-catalog/requests/queue-drain.md`, `feature-catalog/feature-catalog.md`, `feature-catalog/definition/definition-checker.md`, `skilled-bot-creation/references/bot-definition.md` | Modified | Z1: the drain, checker and workflow file pages describe the chain |
<!-- /ANCHOR:what-built -->

---

<!-- ANCHOR:how-delivered -->
## How It Was Delivered

Base: 384f58ee72311c20d31817b734388c1efbc9a53f

Own-change base: c794be3a0e7482113102506b3b3e514a98461ed2

The unit opened on 2026-12-01 in its own worktree, cut from `system-skilled-bots` at the base above, which already holds 017, 015, 001 to 008. The Measured Behavior checks still showed the gap there: `ls $RT/lib/chain.ts` failed and `rg -c 'workflow approve' $B` printed nothing. `CHILD_REFUSED_VERBS` sits at line 235 now, not 211, with the same ten verbs. Z4 fills the rest of this section after the build.

### Review Rounds

The pre-review ran on Opus 5.5 high. It read the open build at `b93357eca3f` and returned revise with 3 P1 and 7 P2. Each finding landed in its own commit, and each code or test fix carries a test that fails when the fix is reverted or the reviewer's mutant is applied.

Round one ran on Fable 5.2 medium. It read `d2169582655` and returned revise with 1 P1 and 5 P2 and no P0. It killed 24 of 41 mutants. Every trust, bound and concurrency rule it probed held, and all ten pre-review fixes still held. Each finding was fixed in its own commit: r1-1 `b6b6e12ace2`, r1-2 `31e05a708e1`, r1-3 `33d3f877fe0`, r1-4 `2a54aa4b419`, r1-5 `ec93ec4586c` and r1-6 `36dcddf27fa`. `2228128f01b` re-anchored the citations those moved, and each code or test fix was proved by applying the reviewer's mutants. The full record is `evidence/review.md`.

Round two, the narrow re-review, ran on Opus 5.5 high, so its rows read `opus | high`. It read `ae7c7f47319` and returned pass with 3 P2 and no P0 or P1. Each finding was fixed in its own commit: r2-1 `b2c62432254` makes the chain lock takeover fail closed on any rename error but a lost race, r2-2 `a099f6718ac` drops a stale sentence on the records heading and r2-3 `8e67a5e478b` ages the live holder's lock in the give-up case. The orchestrator proved r2-1 and r2-3 by reverting each fix, and `865e1f874f7` re-anchored the ten test citations they moved.

### Parked Tasks

Each parked task was freed when 018.010 merged as `c794be3a0e7` and that head was merged into this worktree as `6b7f12c371a`. All of them are done.

| Task | Freed by | Commit |
|------|----------|--------|
| T002, the approval store in `state-root.ts`, `installer.ts` and the drain's default | 018.010 merged | `b2d29223352`, `c19b19ea4ec`, `9a5f87542be` |
| T006, the approve verb in `bots.cjs` | The surface set | `e642ca1d98d` |
| T007, the contracts and `lib/README.md` | The surface set | `e642ca1d98d`, `698d7f30cbd` |
| Z1, the surface sync and its citations | The surface set | `e0b16c72ce3`, `2685c8bdc23`, `823fbbe4cee` |
| Z5, the architecture page and map | The surface set | `e642ca1d98d` |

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
| 10 | CHK-033 to CHK-038 and the Z2 review read the diff from `Own-change base:`, the 010 head `c794be3a0e7`, instead of `Base:` | The 010 merge sits after `Base`, so `git diff Base..HEAD` also showed 010's own changes: `plist-render.ts` gained 214 lines and `repo-config.ts` 3, none of them from this unit. `git diff c794be3a0e7..HEAD` holds this unit's changes and nothing else, and it leaves both files and `package.json` untouched |
| 11 | T002 ran as three briefs: the path and reader in `state-root.ts`, `approveWorkflow` in `installer.ts`, then the drain's default and its test | One change per brief. The reader sits in `state-root.ts` because `installer.ts` already imports `request-drain.ts`, so the drain reading through the installer would close an import cycle |
| 12 | `bots enqueue --source chain` is a usage error, exit 2, and the approve tests live in `workflow.vitest.ts` | Known limitation 6 left the enqueue refusal to T006, and the brief took it so only the drain writes a chain request. The approve tests went beside the `workflow check` tests because a parallel worker was editing `chain.vitest.ts` at the time. `vt workflow.vitest.ts "WF-10 approve"` prints `1` |
| 13 | Z1 re-anchored the citations by a line diff and also fixed three citations it did not shift | Each `path:line` citation into `bots.cjs`, `request-drain.ts`, `run-record.ts`, `installer.ts`, `state-root.ts` and `bot-check.cjs` in `ARCHITECTURE.md` and the contracts was mapped from the 010 head through the unchanged blocks of a line diff. 223 of 278 moved, none fell inside a changed block, and a second pass moved none. Three already named a blank line at the 010 head and now name their code. The playbook, the feature catalog and the crate README hold no line citation into these files |
| 14 | Z1 also edited `skilled-bot-creation/references/bot-definition.md` and the feature catalog's checker page, which the task names only by folder | Both said `needs` drives nothing or omitted the `workflow-chain` lines, which this unit made untrue |
| 15 | The fix rows in `evidence/review.md` carry the model and effort of the round that raised each finding, as 010's record does, and the orchestrator ran each revert proof | Round one re-read the ten pre-review fixes and found all held, and the r1 fixes are proved by the reviewer's own mutants. The narrow Opus high re-review reads the r1 fixes next |
| 16 | Before the operator's Vibe-first rule of 2026-12-01 reached this unit, the orchestrator wrote some doc edits by hand: the r1-1 sentence and Known Limitation 7, the r1-6 records rows, the Known Limitation 5 extension, two citation fixes and `evidence/review.md` | The rule arrived during Z4. Every later doc write, this summary's close-out included, went to a Vibe worker |

### Post-merge follow-up: the chain race case under load

The operator approved this follow-up after the merge, on 2026-12-01, and kept the race at eight rounds. The two-drain race case in `WF-10 bounds` deleted nothing between its rounds, so the file's afterEach hook removed 96 folders and about 2,700 entries in one synchronous pass: the repositories with their git hook samples, a `tsx` compile cache per world and the state roots. Without load that took 0.16 to 0.49 s. Under other processes' frequent disk flushes it took 12.6 to 16.1 s, past the 10 s hook timeout, and the case failed. An aborted case also left its two followers re-parented and spinning on the start file at about half a core for up to 60 s.

The case now deletes each round's temp folders at the end of the round and has its own 180 s budget, since that delete now runs inside the case. A hook kills every follower still live when a case ends by its pid, and the follower driver stops spinning once the test process that started it is gone. No library file changed and no REQ was added, because this is a test fix with no behaviour change. The ten `chain.vitest.ts` citations in `acceptance-criteria.md` moved down by 24 lines, or by 26 for the two cited lines after the race case.

The case and hook times below come from a timing setup file kept outside the repository and run with Vitest's list hook order, so a hook time runs from the end of the case body to the end of the last afterEach hook.

| Task | Commit | Proof |
|------|--------|-------|
| T-FU1 the per-round delete, the 180 s budget and the follower kill | `e2e280de03a` | The T-FU2 runs below |
| T-FU2 the load proof | No file of its own. The runs are recorded here | Under eight node loops that write, flush and unlink 4 KB files: 5 of 5 passed, case times 62.9, 60.8, 65.7, 60.5 and 58.8 s, hook times 0, 0, 1, 0 and 0 ms. Without load: 5 of 5 passed, case times 9.8, 8.9, 9.9, 9.4 and 8.6 s, hook time 0 ms each. With the per-round delete undone under the same load: 2 of 2 failed with `Hook timed out in 10000ms`, the hook taking 17.9 s and 15.3 s. With a temporary 5 s timeout: 2 of 2 aborted with `Test timed out in 5000ms`, and `pgrep -fl chain-race-driver` printed nothing at once and at 1, 2 and 3 s after |
| T-FU3 these records and the re-anchored citations | The docs commit after `e2e280de03a` | Doc only. Strict validation passes |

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
| Child-write bar, S4 and V-005 | The S4 loop over `run x`, `drain`, `workflow approve x`, `workflow approve` and `enqueue x --source t --key k` under `SKILLED_BOT_RUN_ID=x` printed `5`, and the V-005 loop printed `2`. Removing the bar's call in `main` failed `refuses every form inside a bot run before the parser`, and restoring it passed |
| Checker line on the chain fixture | `bot-check.cjs scripts/fixtures/workflow-clean`, under temp `XDG_STATE_HOME` and `SKILLED_BOTS_STATE_ROOT`, exit 0, printing `PASS: workflow-chain: bots/review-chain.workflow.yaml: the drain follows 2 step(s) from sort under the step cap of 8, once an operator approves the file's sha256` |
| Host safety | No test or check wrote a `chains` folder under the real state root: `ls -d ~/.local/state/system-skilled-bots/*/chains` matched nothing |
| Pre-review fixes | The Opus high pre-review returned 3 P1 and 7 P2 findings. Each landed in its own commit with a test that fails when its fix is reverted or its guarded line is mutated: the library half of each code fix was reversed with `git apply -R` and the reviewer's surviving mutants M9, M12 to M16, M19, M20 and M23 were re-applied, and each failed its new test |
| Surface set, after the 010 merge | Baseline on the merged head `6b7f12c371a` through `suite-lock.sh`: `npm test` exit 0, 67 files and 1235 tests. At `823fbbe4cee`: exit 0, 67 files and 1240 tests, the five new ones being the store-backed drift case and the four `WF-10 approve` cases. `npm run typecheck` exit 0. The crate was not touched, so no cargo gate ran |
| Row tests at the surface hand-off | `vt` printed `1` for `chain.vitest.ts` rows `follows`, `drift`, `bounds`, `bar` and `record` and for `workflow.vitest.ts` row `approve`, and the filtered `-t "^(WF-10) "` run printed `1`. The old `?? (() => null)` default is gone, and putting it back failed the store-backed drift case |
| Surfaces | Playbook validator `PASS ... scenarios=58 ... violations=0`. `rg -c -F '[planned: declared-chain]'` over `ARCHITECTURE.md` and the map printed nothing |
| Host safety at the surface hand-off | No file under `~/Library/LaunchAgents` or the real state root is newer than this phase's first brief, and no `chains` or `approvals/workflows` folder exists under the real state root |
| Round one fixes | Each fix was proved by applying the reviewer's mutants: S1, S2, S3, S5, I1, I5, B2, B8, B9, B12, C9, K3 and D9 each failed its new case, the old lock rule failed the takeover case, and C11 made the give-up case never return within 90 seconds |
| Close-out gates | At `865e1f874f7`: `npm test` through `suite-lock.sh` exit 0 with 67 files and 1248 tests (1247 before round two), `npm run typecheck` exit 0, every row's `vt` prints 1, V-S1 prints 1 with no `no test for` line, V-005 prints 2, V-S4 prints 5, the playbook validator prints PASS with scenarios=58 and violations=0, and `evidence/review.md` holds 6 `fable \| medium \| pass` rows and 14 `opus \| high \| pass` rows and no `fail` row. The crate was not touched, so no cargo gate ran |
| Goal criteria and acceptance rows | All 13 acceptance rows read Met with the evidence observed at the close, and every goal criterion holds |
| Post-merge follow-up gates, from the final state on `e2e280de03a` | `npm test` through `suite-lock.sh` exit 0 with 67 files and 1248 tests, the same count as at the close. `npm run typecheck` exit 0. The playbook validator prints `PASS` with `scenarios=58` and `violations=0`. After every load run and aborted run `pgrep -fl chain-race-driver` printed nothing |
<!-- /ANCHOR:verification -->

---

<!-- ANCHOR:limitations -->
## Known Limitations

1. **The line estimate.** The Level 3 rating rests on an inferred estimate of about 800 lines with tests, not a measurement. The phase diff line count at Z4 confirms or corrects it.
2. **The W28 bound of 3 Vibe workers at once is the plan's allocation.** The 018 plan does not measure how long the wave takes. The wave's elapsed time at Z4 would confirm the bound holds.
3. **An approval binds one identity and state root.** The approve verb resolves both through `jobEnv` with the drain's id, the environment the drain job runs with, so the approval lands where the drain reads it. A drain job later reinstalled with another pinned state root reads no approval until the operator approves again. This is read from `jobEnv`, not pinned by a test.
4. **A chain step that parks on a question ends its chain run.** Only a `completed` outcome moves a chain on, and the resumed run is a request with source `answer`, which carries no chain link.
5. **Drains that follow one chain run take turns.** Every read and rewrite of a chain run's progress happens under its lock, `<progress file>.lock`. The lock is created exclusively and holds the holder's pid, and a lock whose holder is gone is taken over. Without it, the pre-review's replay lost a completed mark: a join step was never queued and the step cap was overrun. A drain that waits more than 10 seconds for a live holder gives up on that one completion. That completion is then never counted, so a step that needs it is never queued and its chain run stops there, but no step runs twice. The two-drain race case in `WF-10 bounds` pins the lock. A lock that holds no readable pid, which a drain killed between creating the lock and writing its pid leaves, is taken over once its mtime is older than the 10 second wait, and a fresh one is left alone, because its holder may not have written its pid yet. A takeover renames the lock to a name only that waiter uses, so of two waiters that saw the same dead holder only one wins. A waiter whose check and rename straddle another waiter's whole takeover can still take that waiter's fresh lock, which at worst loses one completed mark and never queues a step twice. `withChainLock` takes an optional wait, which only the give-up and takeover cases shorten.
6. **Pages outside the Z1 list still describe only script chains.** `USER-GUIDE.md` Recipe 5 chains two bots from the operator's own script and says nothing holds them together in the runtime, which stays true for that recipe, but the guide has no declared-chain recipe.
7. **Only a queued run starts a chain.** The drain calls `followChain` from `drainQueue` alone, so a chain run starts only when the drain completes a queued run of the first step's bot, such as one from `bots enqueue`, a commit or an intake event. A `bots run` or a scheduled fire of that bot calls the runner directly and starts no chain, and nothing prints why: `chain-unapproved` and `chain-hash-drift` are silent too. An operator who schedules the first step's bot and approves the workflow sees step two never queued.
<!-- /ANCHOR:limitations -->

---
