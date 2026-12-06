---
title: "ASD-022 -- Session inspect and stop"
description: "This scenario validates the agent-task stop path for `ASD-022`. It focuses on a run that outlives a `--timeout` wait, then inspects and stops the session that is still running before any retry."
version: 1.0.0.0
---

# ASD-022 -- Session inspect and stop

This document captures the realistic user-testing contract, current behavior, execution flow, source anchors and metadata for `ASD-022`.

---

## 1. OVERVIEW

This scenario starts an Aside task that outlives a 30s CLI wait. The tester reads the session id, inspects the running session, stops it and inspects it again. Not yet run on 2.26.1206.512.

### Why This Matters

`--timeout` stops the CLI from waiting. It does not cancel the session. A retry that starts before the first session is inspected or stopped runs beside it on the same profile. One writer per account and profile is the default posture, so two sessions on one site can undo each other.

---

## 2. SCENARIO CONTRACT

Operators run the exact prompt and command sequence for `ASD-022` and confirm the expected signals without contradictory evidence.

- Objective: Verify that a run with `--timeout` leaves a session still running, that `aside session inspect <id>` can report it and that `aside session stop <id>` ends it before any retry.
- Real user request: `"The wait timed out. Is that task still running, and can you stop it before we try again?"`
- Prompt: `Start a task that outlives a 30s wait, capture its session id, then inspect and stop the running session before a retry.`
- Expected execution process: preflight run, id capture, first inspect, stop, second inspect.
- Expected signals: exit 1 with a `timed_out` outcome, a session id, a running status before the stop and an ended status after it.
- Desired user-visible outcome: The session id, both status readings and the confirmation that the session ended before a retry.
- Pass/fail: PASS if `inspect` reports the session before and after the stop and the second reading shows it ended. FAIL if no id appears or the session still runs after `stop`.

---

## 3. TEST EXECUTION

### Prompt

- Prompt: `Start a task that outlives a 30s wait, capture its session id, then inspect and stop the running session before a retry.`

### Commands

1. Precondition: ASD-001 (binary) and ASD-003 (account) passed. Complete every step inside one sitting, because an unsaved session is deleted after 15 minutes idle.
2. `bash: aside exec --agent other --title "session inspect and stop" --json --timeout 30s "<long task>" 2>&1`
3. Read the session id from the JSON object or from stderr.
4. `bash: aside session inspect <id> 2>&1`
5. `bash: aside session stop <id> 2>&1`
6. `bash: aside session inspect <id> 2>&1`

### Expected

- Step 2: exit 1, an `outcome` of `timed_out` and a session id in the JSON object. That object shape comes from Aside's developer docs and was not exercised here. The session id also goes to stderr.
- Step 4: `inspect` prints the session status and its latest answer. Record the exact status word. The session is still running at this point.
- Step 5: `stop` returns without an error message.
- Step 6: `inspect` prints a status that shows the session is no longer running. The status differs from the step 4 reading.

### Evidence

The full transcript of every command in section 3 and the session id. Include both `inspect` status words and the exit code from step 2. Keep answer text out of the report.

### Pass / Fail

- **Pass**: step 2 exits 1 with a `timed_out` outcome and an id. Step 4 shows a running session. Step 6 shows the session ended.
- **Fail**: no session id or a second `inspect` that still shows the session running.

### Failure Triage

1. No `timed_out` outcome: the task finished inside 30s. Use a longer task or pass a shorter `--timeout` value, then rerun from step 2.
2. Exit 2 instead of 1: that is invalid usage and not a timeout. Check the flags against the option list for `aside exec`.
3. `inspect` reports no such session: the session aged out, because an unsaved session is deleted after 15 minutes idle when save-sessions is off. Tighten the gap between steps or enable save-sessions, which is the user's setting to change.
4. A retry was started before the stop: two sessions now run on one profile. Record both ids and stop the one you meant to end. Read-only work may run beside a writer. Two writers on one profile may not.

---

## 4. SOURCE FILES

### Playbook Sources

| File | Role |
|---|---|
| `manual-testing-playbook.md` | Root directory page and scenario summary |

### Implementation And Test Anchors

| File | Role |
|---|---|
| `.skilled/skills/mcp-browser-use/mcp-aside-devtools/references/aside-cli-reference.md` | `exec` options, `--json` result contract and the `timed_out` retry rule |
| `.skilled/skills/mcp-browser-use/mcp-aside-devtools/references/session-management.md` | Session control commands, idle deletion and the one-writer posture |

---

## 5. SOURCE METADATA

- Group: AGENT TASK
- Playbook ID: ASD-022
- Canonical root source: `manual-testing-playbook.md`
- Feature file path: `agent-task/session-inspect-stop.md`
