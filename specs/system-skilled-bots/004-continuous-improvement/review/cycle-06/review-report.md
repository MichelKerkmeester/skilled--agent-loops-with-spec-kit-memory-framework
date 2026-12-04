---
title: "Review Report: cycle 06, runtime logic under failure"
description: "Three-lineage deep-review fan-out plus a SWE-2 max pass over the bots runtime's locks, crash windows, idempotency and clock edges, with the triage of every finding."
trigger_phrases:
  - "bots cycle 06 review report"
importance_tier: "normal"
contextType: "implementation"
---
# Review Report: cycle 06, runtime logic under failure

## 1. RUN

| Field | Value |
|-------|-------|
| Target | `state-root.ts`, `request-queue.ts`, `request-drain.ts`, `request-record.ts`, `answer.ts`, `run-record.ts`, `result-ledger.ts`, `routine.ts`, `routine-state.ts`, `cron-translator.ts`, `slot-accounting.ts`, `chain.ts`, `activity.ts`, `run-history.ts` and `.skilled/bin/bots.cjs`, for state-root locking, crash and partial-write recovery, enqueue, drain and answer idempotency, and clock and timezone edges |
| Base | `9a8df0771c9`, WT 648 after merging the integration head `2c198f51f3f` |
| Lineages | `deepseek` (cli-pi DeepSeek V4.1 Flash max, 11 min), `glm` (cli-pi GLM 5.3 Flash max, 7.5 min), `luna` (cli-codex GPT-6 Luna xhigh fast, 27 min, inside the 30-minute cap), 1 iteration each; a separate `swe` pass (cli-devin SWE-2 max) in `review/cycle-06-swe/` |
| Merge | `fanout-merge.cjs`: P0 0, P1 4, P2 10, failed gate `coverage` at the 1-iteration cap. The SWE pass adds 14 findings, several the same as a lineage's |

The triage below is the orchestrator's. Each finding was read against the code before a disposition was given; each fix has a test that failed on the code before it.

---

## 2. TRIAGE

| Finding | Sev | Disposition | Evidence |
|---------|-----|-------------|----------|
| A completed chain step is moved to `done/` before its chain moves on, so a drain killed between the two stalls the chain with no error (deepseek) | P1 | Fixed `ef7413aa8c4` | The new `chain.vitest.ts` case makes the move to `done/` fail after a completed step; step two was not queued before the fix |
| Two passes see one orphaned claim; the loser of the quarantine move ends its pass on `request-vanished` before draining anything (deepseek) | P2 | Fixed `e30ec964d18` | The new `orphan-race.vitest.ts` lets a second pass win the move; the pass ended on `request-vanished` before the fix |
| The enqueue tmp write throws instead of returning a refusal (swe) | P2 | Fixed `cfb0d5fba2e` | The new `request-queue.vitest.ts` case makes `tmp/` unwritable; the call threw EACCES before the fix |
| Unlocked read-modify-write of `routine-state.json`: a closing run or the fatigue check can undo `bots enable` (glm P1, swe P1, deepseek P2) | P2 | Held | Confirmed by reading: no lock on any writer. Each read and write sits in one synchronous call; the operator's enable must land inside that window, or answer a fatigue notice milliseconds after it was written. A per-bot lock is later work |
| A stale claim sidecar can be removed by a second claimer, and `claimRequest` removes the shared sidecar path on a lost rename (swe P1) | P2 | Held | Confirmed by reading `writeOwner` and `claimRequest`. Needs a sidecar left by a drain killed between its two calls plus two concurrent claimers. The fix is the rename-aside pattern `acquireItemLock` uses |
| Seen marker kept after a failed or killed inbox rename; a retry reports `duplicate` (luna P1, deepseek P2) | - | Rejected | Documented at-most-once design: `request-queue.ts` keeps the marker "so this event is lost rather than ever run twice" |
| A claim whose drain died before dispatch is quarantined, not retried (luna P1) | - | Rejected | Documented: `request-drain.ts` quarantines because the dead drain may already have dispatched it |
| Generation stamp lost increment hides a change from status (glm, deepseek, swe) | P2 | Concurrent variant refuted; crash variant held | Every writer finishes its change before it reads the stamp, so a refresh that reads the later stamp also reads both changes. A kill between a record write and its stamp leaves status stale until the next write or `bots status --rebuild` |
| Unlocked rewrites of a run record (`setRunWorkflow`, `stampAnsweredBy`, delivery), of the registered-roots file and of the slot snapshot (glm, deepseek, swe) | P2 | Held | Confirmed by reading; synchronous windows; same lock work as routine state |
| Chain progress written once after the enqueue loop, so a kill inside the follow loses marks (deepseek, swe) | P2 | Held | Needs a recovery sweep from run records |
| Owner sidecar leaks when a drain dies after the move (glm) | P2 | Held | A sweep must check the pid, because a live claimer writes its sidecar before its rename |
| `--no-resume` with a different text on an answered item reports `reviewed` (swe) | - | Rejected | Pinned on purpose in `answer.vitest.ts`: the stored answer stays and the call succeeds |
| `readQuarantineReasons` throws on one damaged file (swe) | - | Rejected | No production caller; its doc names it a test reader. `quarantineByReason`, which status uses, tolerates damage |
| Reply appended after the queue move (swe); `--no-resume` unlink races a claim (swe); out-of-order cursor write (swe); clock rollback in slot accounting and routine last run (swe, luna) | P2 | Held | Narrow windows or clock moves; later cycle |
