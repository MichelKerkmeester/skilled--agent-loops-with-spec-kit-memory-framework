---
title: "Session control"
description: "Session control through the aside CLI: list, inspect, resume, stop, steer, queue, archive and delete a task session. Mutating on the Aside side. The steer, queue and delete commands work only on a local host."
trigger_phrases:
  - "aside session control"
  - "aside session list"
  - "aside session resume"
  - "aside session steer"
  - "aside session stop"
version: 1.0.1.0
---

# Session control

## 1. OVERVIEW

Carries a task that is already running or paused: reading its state, continuing it, redirecting it and ending it. The `aside session` group has eight commands: `list`, `inspect`, `resume`, `stop`, `steer`, `queue`, `archive` and `delete`.

The capability class is MUTATING. `list` and `inspect` only read session state. The other six commands change it. `delete` cannot be undone, so it needs the user's approval each time.

Continuation is a command on 2.x, not a global option. The `resume` command does that job.

---

## 2. HOW IT WORKS

Capture `aside --version` first. The command surface is evidence for one build, so read the installed help before relying on a flag.

A run that may need steering starts with `aside exec --agent other --title "<short task name>" "<task>"`. The session id comes back on stderr.

`aside session list` prints every session, including ones that were never saved to the chat list. `aside session inspect <id>` shows a session's status and its latest answer. `aside session resume <id> "<prompt>"` continues an existing session.

`aside session steer <id> "<prompt>"` interrupts the current step with the new prompt. `aside session queue <id> "<prompt>"` waits for the current step and runs next. Both print a receipt and exit.

`aside session stop <id>` stops a running session. `aside session archive <id>` archives a session. `aside session delete <id> --yes` deletes it. That cannot be undone.

`steer`, `queue` and `delete` reject a non-local host. `list`, `inspect`, `stop`, `archive` and `resume` work on a remote host.

`--timeout` stops the CLI from waiting and leaves the session running. After a `timed_out` result, run `aside session inspect <id>` or `aside session stop <id>` before any retry. A retry without that step runs beside the first session. A paused task shows in `aside session inspect <id>`, so report what it waits on and hand control back to the operator.

`aside settings save-sessions` decides whether CLI runs show on the chat list. Sessions stay off that list by default. `aside settings save-sessions enable` puts them on it. The setting belongs to the user. Per Aside's docs, an unsaved session is deleted after 15 minutes idle.

`aside session list` was recorded on 2.26.1206.512 on 2026-12-06. `resume`, `steer`, `queue`, `stop`, `archive` and `delete` were read from the installed help and were not run. The `save-sessions` values were read from help too. None of these is yet run on 2.26.1206.512.

---

## 3. SOURCE FILES

### Implementation

| File | Layer | Role |
|---|---|---|
| `references/aside-cli-reference.md` | Shared | The `aside session` commands, the result contract and the retry rule after a timeout |
| `references/session-management.md` | Shared | Session state layers, the save-sessions setting and the local-host limit on steer, queue and delete |

### Validation And Tests

| File | Type | Role |
|---|---|---|
| `manual-testing-playbook/agent-task/session-inspect-stop.md` | Manual playbook | ASD-022 inspect and stop a session after a timeout |
| `manual-testing-playbook/agent-task/session-continuation.md` | Manual playbook | ASD-005 session continuation with prior context |

---

## 4. SOURCE METADATA

- Group: Task
- Canonical catalog source: `feature-catalog.md`
- Feature file path: `task/session-control.md`

Related references:
- [agent-tasks.md](./agent-tasks.md) covers starting the task that a session carries
- [troubleshooting-recipes.md](../troubleshoot/troubleshooting-recipes.md) covers signed-out and pause-state recovery
