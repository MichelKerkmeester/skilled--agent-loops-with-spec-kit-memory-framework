---
title: "Run control and recovery"
description: "Ends, explains, continues and recovers runs: provider waits, postchecks, no-update answers, orphan triage, harness session resume, bots stop, drain lanes, the stall watchdog, until continuations and the reads that show why."
trigger_phrases:
  - "bots stop"
  - "stop a bot run"
  - "provider unavailable"
  - "drain lanes"
  - "stall watchdog"
  - "runs show"
  - "activity explain"
version: 1.0.6.0
---

# Run control and recovery

## 1. OVERVIEW

Ends, explains, continues and recovers runs: provider waits, postchecks, no-update answers, orphan triage, harness session resume, `bots stop`, drain lanes, the stall watchdog, until continuations and the reads that show why.

A run that went wrong used to be found by its process id and ended by hand, a provider outage counted as a crash, and a row said "failed" without saying why. These pieces let an operator end a run with one command, let the queue wait out a provider that is down, and put the reason on every row.

---

## 2. HOW IT WORKS

### Provider Outage Waits

A run whose executor printed a usage-limit, rate-limit or outage marker on a failed exit is recorded with exit `provider-unavailable`, class `environment`, and the marker as `exit.detail`. The drain puts its request back with `"waitCause": "provider-unavailable"`, no attempt counted and a not-before time at least ten minutes on. Such a queued run counts toward no failure streak, raises no failure notice and sends nothing to the bot's targets, because the queue runs it again. A scheduled or manual run has no retry, so its provider refusal counts and tells the failure targets. A chat sender is told the message waits until the provider is back.

### Postcheck

A bot may declare `postcheck: <command>`. After a clean run the runner runs it in the run's working folder with the precheck's rules. A non-zero exit records the run as failed with reason `postcheck-failed`, class `author` and the check's output as detail, and the drain does not retry it.

### No-Update Answers

An answer with a line starting `[NO-UPDATE]` completes the run and sets `"noUpdate": true` on its record. Delivery skips the bot's declared targets, and a chat that asked still gets its reply.

### Orphan Triage

A claim whose drain died is judged by dispatch evidence: a lease side file naming the request, or a record of the request from a run that started after the claim. With none, the request goes back to the inbox with one attempt counted, while attempts remain. With evidence it is quarantined as `claim-orphaned` with the evidence in its detail, because running it again could repeat work that already happened.

### Opt-In Recovery

A bot whose `BOT.md` says `recovery: true` gets an orphan with evidence run again instead, at most twice per request in 24 hours, counted apart from its attempts. The request goes back with `recovery: {runId, at}` and the drain prints `<request id> retry`; `claim-recovered` is the reason the drain result carries and is not printed. The recovery run's prompt names the interrupted run and tells it to check what already happened before it acts, its record keeps `request.recoveryOf`, and a `cli-pi` or `cli-claude-code` run reopens the interrupted run's session when the harness holds it. A third orphan in the window is quarantined with `recovered twice in the last day`. When the evidence names no run, the prompt says the run id is unknown, `recoveryOf` is null and no session is reopened.

### A Dead Run's Live Child

A run writes its executor child's pid, process group and deadline into its lease side file once the child spawns, then adds the child's start token, so a run that dies while `ps` reads the token has still named its child. While a dead run's child group still works, the drain leaves its request claimed (`claim-child-running`) and a new run of the bot is refused `lease-held`. Past the deadline the group is ended the way a timeout ends it, and the request is judged as any orphan; a group that outlives SIGKILL stays `working` and keeps holding the claim and the bot. `bots activity` lists such a leftover child in the Working group with reason `leftover-child` and a detail naming its pid, its deadline and `bots stop <bot>`, and `bots stop <bot>` ends its group at once, printing `bots: <bot> leftover child pid <pid> of run <run id> ended`, or `did not end` with exit 1 for a group that took no signal.

### Harness Session Resume

A `cli-pi` or `cli-claude-code` run starts its harness with a session id derived from its run id and records `harnessSession: {kind, id, resumed}`. The resume of an answered run reopens that session, `--session-id <id>` for pi and `--resume <id>` for Claude Code, when the parked run's kind and folder match and the harness still holds the session. Otherwise the resume starts a fresh session.

### Stop, Stall And Progress

`bots stop <bot>` writes `<lease>.stop.json` naming each live run. The run's control timer reads it once a second and aborts the dispatch, which ends the child's process group, SIGTERM then SIGKILL after the grace, and records `stopped-by-operator`, class `operator`, with `by <name>` as detail. A bot may declare `stall_minutes: <n>`; a run whose child has written nothing to stdout or stderr for that long is ended the same way and recorded as `stalled`, class `environment`. The key is refused for `native`, `cli-pi`, `cli-cursor`, `cli-devin` and `cli-mistral-vibe`, which write nothing until they end. `native` is the default kind, so a bot with no `runtime` block is refused too. `bots stop` prints `stopped` only for a run its stop ended, and `ended <reason> before the stop` otherwise. A stop with no run in flight prints `bots: no-live-run: <bot> has no run in flight` and exits 4. `/bots:run stop <bot>` treats that case as success, ends with `STATUS=OK` and quotes the same line. Neither result counts toward a failure streak, and a stopped request is not retried. A live run's activity row carries `progress`: `outputBytes`, `lastOutputAt` and `lastEvent`, the type word of the last JSON event, never the output text.

### Drain Lanes

`"drainLanes": <1..8>` in `bots/config.json` lets one drain pass run that many bots side by side. A bot in its own worktree or under a read-only sandbox gets a lane of its own; every bot that writes the shared checkout shares one serial lane. A bot worktree still links the shared paths such as `node_modules` and `dist`, so two worktree lanes can write those at once. One bot's requests always run one at a time. Without the key a pass stays serial.

### Until Continuation

A routine block may carry `continue: <1..10>`, which needs an `until_check`. After a completed run whose check is not met, the runner queues one continuation with source `continue` and key `continue:<first run>:<count>:<previous run>`, and the series stops at the count or when the check passes. A continuation that finds a newer run of its bot than the one it continues is refused as `continuation-superseded`; an older last run, which the run that queued it has not yet replaced, does not refuse it. A resume of a parked continuation keeps its series and count.

### Reads

Every activity row carries `reason` and `detail`, and `bots activity --explain <bot>` prints one line per row of that bot. `bots runs show <run-id> [--json]` prints one run's exit, delivery, kept worktree with its diff stat and the answer, read back from the redacted log and checked again for stored secrets. `bots status --json` carries `checkout.waitingElsewhere`, one count per other identity with open items, with no text of theirs. `bots ui --bell-failed` passes the switch to the screen.

---

## 3. SOURCE FILES

### Implementation

| File | Layer | Role |
|---|---|---|
| `.skilled/skills/system-skilled-bots/runtime/lib/run-control.ts` | Shared | Stop requests, live run files, run progress, `settleRunChild` and the leftover child readers |
| `.skilled/skills/system-skilled-bots/runtime/lib/runner.ts` | Shared | Postcheck, no-update, session choice, the control timer, continuation and `readRunAnswer` |
| `.skilled/skills/system-skilled-bots/runtime/lib/dispatch.ts` | Shared | Provider classification, the no-update marker and session flags |
| `.skilled/skills/system-skilled-bots/runtime/lib/request-drain.ts` | Shared | Provider defer, orphan triage and drain lanes |
| `.skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts` | Shared | `deferRequest` with a wait cause and `claimOwnerTime` |
| `.skilled/skills/system-skilled-bots/runtime/lib/activity.ts` | Shared | Row reasons, progress and the explain lines |
| `.skilled/skills/system-skilled-bots/runtime/lib/run-history.ts` | Shared | The one-run detail |
| `.skilled/skills/system-skilled-bots/runtime/lib/status.ts` | Shared | `waitingElsewhere` and live progress |
| `.skilled/skills/system-deep-loop/runtime/lib/deep-loop/executor-audit.ts` | Shared | `abortSignal` and the guarded `onSpawn` on the asynchronous audited runner |
| `.skilled/bin/bots.cjs` | Handler | `stop`, `activity --explain`, `runs show`, `ui --bell-failed` and the chat notice |

### Validation And Tests

| File | Type | Role |
|---|---|---|
| `.skilled/skills/system-skilled-bots/runtime/tests/provider-wait.vitest.ts` | Vitest | Provider outage classification and wait |
| `.skilled/skills/system-skilled-bots/runtime/tests/postcheck.vitest.ts` | Vitest | Postcheck pass and fail |
| `.skilled/skills/system-skilled-bots/runtime/tests/no-update.vitest.ts` | Vitest | The no-update marker and delivery |
| `.skilled/skills/system-skilled-bots/runtime/tests/orphan-triage.vitest.ts` | Vitest | Orphans with and without dispatch evidence |
| `.skilled/skills/system-skilled-bots/runtime/tests/session-resume.vitest.ts` | Vitest | Session flags and their reuse on resume |
| `.skilled/skills/system-skilled-bots/runtime/tests/run-control.vitest.ts` | Vitest | Stop, stall and progress |
| `.skilled/skills/system-skilled-bots/runtime/tests/drain-lanes.vitest.ts` | Vitest | Lanes, the cap and the serial default |
| `.skilled/skills/system-skilled-bots/runtime/tests/until-continue.vitest.ts` | Vitest | Continuations to the count and the superseded refusal |
| `.skilled/skills/system-skilled-bots/runtime/tests/cli-logic.vitest.ts` | Vitest | The CLI verbs and the chat notice |
| `.skilled/skills/system-skilled-bots/runtime/tests/leftover-child.vitest.ts` | Vitest | A leftover child in the activity read, ended by `bots stop`, never reported ended while it survives |
| `.skilled/skills/system-skilled-bots/runtime/tests/side-file-before-token.vitest.ts` | Vitest | The child is named before its start token is read |
| `.skilled/skills/system-deep-loop/runtime/tests/unit/executor-audit-abort.vitest.ts` | Vitest | An aborted dispatch ends its process group; a throwing spawn callback leaves the run waiting for its child |
| `.skilled/skills/system-skilled-bots/manual-testing-playbook/run-control/stop-ends-a-live-run.md` | Manual playbook | BOT-145, one of the run control scenarios BOT-140 to BOT-153 |
| `.skilled/skills/system-skilled-bots/manual-testing-playbook/run-control/leftover-child-shown-and-stopped.md` | Manual playbook | BOT-155, a dead run's child shown in `bots activity` and ended by `bots stop` |
