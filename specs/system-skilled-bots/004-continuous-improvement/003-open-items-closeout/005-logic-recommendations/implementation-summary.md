---
title: "Implementation Summary"
description: "An operator can now stop a run, see why each row is where it is and read one run's answer, and the queue waits out provider outages, retries only orphans that never started and runs bots that cannot collide side by side."
trigger_phrases:
  - "logic recommendations implementation summary"
  - "run control implementation summary"
importance_tier: "important"
contextType: "implementation"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/004-continuous-improvement/003-open-items-closeout/005-logic-recommendations"
    last_updated_at: "2026-12-05T23:10:00Z"
    last_updated_by: "build-step"
    recent_action: "Fixed review r1 (3 P1, 7 P2) and built the opt-in 1.6 recovery preamble by Q156"
    next_safe_action: "Coordinator r2 review of the lane commit"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "build-005-logic-recommendations"
      parent_session_id: null
    completion_pct: 90
    open_questions: []
    answered_questions:
      - "Q156: build the 1.6 recovery preamble now, opt-in, at most two re-runs a day"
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
| **Spec Folder** | 005-logic-recommendations |
| **Completed** | Built 2026-12-05; the review row is pending |
| **Level** | 3 |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:what-built -->
## What Was Built

### Phase 5: logic-recommendations

Eight of Fable's nine run logic items and the safe half of the ninth, plus every inherited runtime piece. Each started with a test that failed on the base. Review r1's ten findings were fixed red first, and the 1.6 recovery preamble was built opt-in by operator ruling Q156.

| Item | State | Evidence |
|------|-------|----------|
| 1.5 provider outage waits | Built | `provider-wait.vitest.ts`, BOT-140 |
| 1.11 postcheck | Built | `postcheck.vitest.ts`, BOT-141 |
| 1.7 no-update outcome | Built | `no-update.vitest.ts`, BOT-142 |
| 1.6 orphan triage, safe half | Built | `orphan-triage.vitest.ts`, BOT-143 |
| 1.6 recovery preamble | Built, opt-in (Q156) | `orphan-recovery.vitest.ts`, BOT-154 |
| 1.8 harness session resume | Built | `session-resume.vitest.ts`, BOT-144 |
| 1.9 `bots stop` | Built | `run-control.vitest.ts`, `cli-logic.vitest.ts`, BOT-145 |
| 1.10 drain lanes | Built | `drain-lanes.vitest.ts`, BOT-146 |
| 1.13 stall watchdog and progress | Built | `run-control.vitest.ts`, BOT-147 |
| 1.12 until continuation | Built | `until-continue.vitest.ts`, BOT-148 |
| 2.2 activity reason, detail, `--explain` | Built | `activity.vitest.ts`, `cli-logic.vitest.ts`, BOT-149 |
| 2.3 `bots runs show` | Built | `cli-logic.vitest.ts`, BOT-150 |
| 2.8 `waitingElsewhere` | Built | `cli-logic.vitest.ts`, BOT-151 |
| `bots ui --bell-failed` | Built | `cli-ui.vitest.ts`, BOT-152 |
| `bots ui --no-motion` passthrough | Built | `cli-ui.vitest.ts`, BOT-152 stub; pi row left to child 010 |
| Deferred-chat notice | Built | `cli-logic.vitest.ts`, BOT-153 |
| Send-order drain | Already built by child 004 | `listInboxInSendOrder`, BOT-117 turn 4 |
| IO-31 flake | Fixed | Red and green under a 300 ms hook budget |

### Files Changed

| File | Action | Purpose |
|------|--------|---------|
| `system-deep-loop/runtime/lib/deep-loop/executor-audit.ts` | Modified | Optional `abortSignal` on the async runner |
| `runtime/lib/run-control.ts` | Created | Stop requests, live run files, run progress |
| `runtime/lib/runner.ts`, `dispatch.ts`, `run-record.ts`, `run-context.ts` | Modified | Control timer, postcheck, no-update, sessions, continuation, provider class, `readRunAnswer` |
| `runtime/lib/request-drain.ts`, `request-queue.ts`, `request-record.ts` | Modified | Provider defer, orphan triage, lanes, `waitCause` |
| `runtime/lib/definition.ts`, `routine.ts`, `routine-state.ts`, `repo-config.ts`, `delivery.ts` | Modified | `postcheck`, `stall_minutes`, `continue`, `drainLanes`, streak exemptions, no-update delivery |
| `runtime/lib/activity.ts`, `status.ts`, `status-index.ts`, `run-history.ts` | Modified | Row reasons, progress, explain, one-run detail, `waitingElsewhere` |
| `.skilled/bin/bots.cjs` | Modified | `stop`, `activity --explain`, `runs show`, `ui --bell-failed`, the chat notice |
| `runtime/tests/` | Created, Modified | Ten new test files, payload-shape updates, the stub's `say` and `stderr` directives, the IO-31 fix |
| `manual-testing-playbook/run-control/` and the root page | Created, Modified | BOT-140 to BOT-153 |
| ARCHITECTURE, USER-GUIDE, creation reference, both catalogs | Modified | Each behaviour described |
| `runtime/tests/run-logic-review.vitest.ts`, `orphan-recovery.vitest.ts` | Created | The review r1 fixes and the recovery, red first |
| `skilled-bot-creation/assets/bot-template.txt` | Modified | Commented `postcheck`, `stall_minutes`, `recovery` and `routine.continue` |
<!-- /ANCHOR:what-built -->

---

<!-- ANCHOR:how-delivered -->
## How It Was Delivered

Red first per item, in the brief's order, each red output kept in `evidence/red/`. The shared contract's callers were listed before its edit: production `runtime/lib/dispatch.ts:870`; tests `runtime/tests/apps.vitest.ts:47,56`, `runtime/tests/runner.vitest.ts:69-70` and the deep-loop unit files `executor-audit-async-faults`, `executor-audit-process-group` and `executor-audit-async-parity`. Every scenario ran twice through a pi-worker DeepSeek worker in a detached tmux session under `env -i`.

**IO-31 root cause.** The case builds 48 bot worlds in one `it`, each with two git repositories and a home, state and temp folder, and frees none of them until `afterEach(cleanupTemp)`. That hook then removes about 9,600 entries with a synchronous `rmSync`, 614 ms on an idle machine, and on a loaded one it passes vitest's 10 s default hook budget. The fix frees each world at the end of its loop turn, so the hook removes only the last. Red: the case under a 300 ms hook budget prints `Hook timed out in 300ms`; green: it passes under the same budget.

**Fields handed to child 007** (contract major stays 1):
- Activity row: `reason: string|null`, `detail: string|null`, `progress: {outputBytes, lastOutputAt, lastEvent}|null` on every row; queued rows give `waitCause` and `waits until <iso>`.
- Status payload: `checkout.waitingElsewhere: Array<{identity, waiting}>`.
- Run summary in the status index: `exitDetail?`, `noUpdate?`.
- Run record: `exit.detail`, `noUpdate`, `harnessSession {kind, id, resumed}`.
- CLI: `bots stop <bot>` (for the command menu), `bots activity --explain <bot>`, `bots runs show <run-id> [--json]` with `{version, run}`, and `--bell-failed` passed to `bots-ui`.
<!-- /ANCHOR:how-delivered -->

---

<!-- ANCHOR:decisions -->
## Key Decisions

| Decision | Why |
|----------|-----|
| Contract major stays 1 | Every field is additive and the crate's serde reads have no `deny_unknown_fields` |
| Dispatch evidence is the lease side file and the run record | The side file is written before any child starts, so it precedes the executor's intent receipt, which is not read |
| Session id derived from the run id | The resume can compute it without a new stored key, and pi creates a session for an unknown id |
| Lanes only for worktree or read-only bots | Two bots writing the shared checkout must never run at once |
| Stop and stall abort through the audited runner | One process-group kill path for timeouts, stops and stalls |
| Stderr chunks count as stall activity; silent kinds refuse `stall_minutes` | The runner's stdout log grows only at settle for text kinds; pi, cursor, devin and vibe write nothing while working, so no signal can tell their work from a hang |
| A provider wait is exempt only on a queued or resumed run | Only the queue retries; a scheduled or manual run must count and tell |
| A continuation is refused only by a newer last run | Run ids sort by start time, and the run that queues a continuation records itself after queueing it |
| `runs show` scoped to the checkout's identity, refused in a bot run | An answer from another repository's bot must not reach a child |
| A dead run's live child holds its claim and its bot's lease until it is gone or past its deadline | The drain that owned the child's timeout is gone, so re-running the request beside it would run it twice; past the deadline the group is ended the way a timeout ends it |
| Recovery is opt-in, twice a day, with a prompt line and the session reopened | A re-run of a dispatched orphan can repeat a side effect, so the bot owner chooses it and the run is told to check first |
| IO-31 red by a tight hook budget instead of a CPU hog | The hook's time grows with the entries it removes; a 300 ms budget reproduces the failure deterministically; a CPU hog was not tried |
<!-- /ANCHOR:decisions -->

---

<!-- ANCHOR:verification -->
## Verification

| Check | Result |
|-------|--------|
| Bots runtime `npm test` through `suite-lock.sh` | r2: 93 files, 1807 passed, exit 0 (r1 with `--no-motion` 1799) (r0 90 files, 1783; baseline 81 files, 1731) |
| Bots runtime `npm run typecheck` | exit 0 |
| Deep-loop `npm test` through `suite-lock.sh` | r2: 232 files, 4101 passed, r1: 4100, 11 skipped, exit 0 (r0 4099; child 003 reported 231, 4098, 11) |
| Deep-loop `npm run typecheck` | exit 0 |
| Playbook validator | r1: scenarios=125 violations=0 warnings=0 (r0 124, baseline 110) |
| Scenario runs | r0 28 rows: 27 PASS, 1 SKIP (BOT-152 external); r1 reruns 14 rows, 14 PASS |
| `validate.sh <child> --strict` | See the handoff |
<!-- /ANCHOR:verification -->

---

<!-- ANCHOR:limitations -->
## Known Limitations

1. **Recovery is opt-in.** Without `recovery: true` an orphan with dispatch evidence still goes to quarantine. A recovery of a run killed before its record was written reopens the session id derived from its run id only when the harness still holds it, and a recovery whose evidence named no run reopens none.
2. **BOT-152's external run is a SKIP** until the screen lane ships a `bots-ui` that takes `--bell-failed`.
3. **A provider outage cannot be forced on a live model,** so BOT-140's external run is a control that a healthy call is not misread.
4. **A dead run's child is ended only at its deadline.** Until then its request stays claimed and its bot busy, so a hung child of a dead run holds the bot for up to its own timeout plus the grace.
<!-- /ANCHOR:limitations -->

---
