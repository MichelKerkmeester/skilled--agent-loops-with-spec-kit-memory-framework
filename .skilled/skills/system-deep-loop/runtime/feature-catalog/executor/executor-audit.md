---
title: "Executor audit"
description: "Records executor provenance and guards recursive external-CLI dispatch inside iteration state logs."
trigger_phrases:
  - "executor audit"
  - "executor-audit.ts"
  - "audit executor"
  - "recursion guard"
  - "dispatch-failure emission"
version: 1.4.5.0
---

# Executor audit

---

## 1. OVERVIEW

Records executor provenance and guards recursive external-CLI dispatch inside iteration state logs.

This feature belongs to the executor group and is catalogued as F002 in the `runtime/` inventory.

---

## 2. HOW IT WORKS

Recursion guard, executor audit record writing, dispatch-failure emission, and audited command spawning.

The recursion guard refuses a CLI dispatch before spawn, with exit 3 and a `recursion-guard-<layer>` reason. It checks five layers in order. The lineage layer fires inside a fan-out lineage and the stack layer when the kind already sits in `SPECKIT_CLI_DISPATCH_STACK`. The ancestry layer fires when the kind's binary is in the process ancestry, and the env layer when the kind's session variable is set, such as `CLAUDE_CODE_SESSION_ID`. The lockfile layer fires on a dispatch lockfile in the kind's state path.

An operator can run a dispatch from their own CLI session on purpose by setting `SPECKIT_ALLOW_HOST_SESSION_EXECUTOR=1`. Only the exact value `1` turns it on. It skips the ancestry check and the session-variable check, the two that detect the host session. The lineage, stack and lockfile layers still refuse, and so does the `cli-deepseek-harness` state-variable check on the env layer. When the switch lets a dispatch through that would otherwise have been refused, the runner prints one stderr line naming the skipped layers. The executor record on that dispatch's receipts and failure rows then carries them as `recursionGuardRelaxed`, for example `["ancestry","env"]`. The child env filter drops the variable, so a nested dispatch never inherits it.

The synchronous runner sends the child's stdout to a file, never to a memory buffer, so a long stream-json run cannot fail with `ENOBUFS`. A caller names the file with `stdoutLogPath`; without one the runner uses a temporary file and removes it. The checks that follow, `onStdout`, `completionCheck`, the unavailable-marker scan and the opt-in model check, read the whole file up to 20 MB and its last 20 MB past that, cut at a line boundary. The terminal echo copies the file in chunks. The 10 MB `maxBuffer` now bounds stderr only. `dispatch-iteration.cjs` points the file at `iterations/iteration-NNN.out` and masks it with the fan-out lineage-log redactor after the run.

The asynchronous runner, `runAuditedExecutorCommandAsync`, gives a caller what the synchronous runner gives. The child writes stdout to the file named by `stdoutLogPath`, or to a temporary file the run removes, and the `onStdout` and `onStderr` sinks receive both streams. The caller's `dispatchEnv` keys pass the same gate, so a key outside it throws before any receipt, and the run is judged the same way: the echo switch, the `completionCheck`, the unavailable-marker scan and the opt-in model check. Stderr is held whole and handed over when the child settles, inside the same 10 MB cap, so a caller can redact it before any of it reaches the terminal.

The runner also owns the child's process group. On POSIX the child starts detached in a group of its own, so at the bound the runner sends SIGTERM to the group and then SIGKILL after `timeoutGraceMs`, 250 ms unless the caller names another grace. The group signal stands even when the leader is already gone, because a child of the leader can ignore SIGTERM and outlive it. The grace timer keeps the caller's process alive until it fires, so a caller that returns and has nothing left to do still sends that SIGKILL before it exits. Windows has no group, so the signal goes to the child alone.

A caller may also pass `abortSignal`, an `AbortSignal`. When it fires, the runner ends the child's group the same way, SIGTERM then SIGKILL after the grace, without marking the run as timed out, so the caller records why it stopped the child. The bot runner uses it for `bots stop` and for a run that writes no output for its stall bound. The listener is removed when the child settles.

The event loop stays free while the child works, which is the reason for the asynchronous form: a lease heartbeat lands during a long run. The headless bot dispatch awaits this runner with a 5 second kill grace, `DISPATCH_KILL_GRACE_MS`, so a run that hits its bound ends every process its executor started. The deep-loop iteration dispatch still calls the synchronous runner.

Two failures stay with the caller rather than ending its process. A child that exits without reading its whole prompt closes the stdin pipe under the write, and the EPIPE that follows is dropped, because the child's exit status already records the outcome. An error thrown while the run is wrapped up, such as a sink that throws or a stdout file that cannot be read, rejects the returned promise, so the caller can close its record.

The implementation is source-backed and covered by runtime-owned tests under `.skilled/skills/system-deep-loop/runtime/tests/`. Treat this as shipped behavior, not a roadmap claim.

---

## 3. SOURCE FILES

### Implementation

| File | Layer | Role |
|---|---|---|
| `lib/deep-loop/executor-audit.ts` | Runtime | Recursion guard, executor audit record writing, dispatch-failure emission, and audited command spawning. |

### Validation And Tests

| File | Type | Role |
|---|---|---|
| `tests/unit/executor-audit.vitest.ts` | Automated test | Primary regression coverage for Executor audit. |
| `tests/unit/executor-audit-async-parity.vitest.ts` | Unit | Async runner parity with the synchronous runner. |
| `tests/unit/executor-audit-abort.vitest.ts` | Unit | An aborted dispatch ends the child's process group without a timeout mark. |
| `tests/unit/executor-audit-process-group.vitest.ts` | Unit | Async process-group audit coverage. |
| `tests/unit/dispatch-failure.vitest.ts` | Unit | Dispatch-failure event coverage. |

---

## 4. SOURCE METADATA

- Group: Executor
- Canonical catalog source: `feature-catalog.md`
- Feature file path: `executor/executor-audit.md`
- Primary sources: `lib/deep-loop/executor-audit.ts`, `tests/unit/executor-audit.vitest.ts`
Related references:
- [executor-config.md](../../feature-catalog/executor/executor-config.md) — Executor config
- [fallback-router.md](../../feature-catalog/executor/fallback-router.md) — Fallback router
