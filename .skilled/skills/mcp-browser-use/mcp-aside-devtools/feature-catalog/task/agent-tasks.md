---
title: "Task"
description: "Outcome-oriented browser-agent work through the aside CLI. Natural-language tasks, session continuation with aside session resume, explicit exec with provider, model and permission controls, and account or profile selection. Approval-gated and mutating on the browser side."
trigger_phrases:
  - "aside agent task"
  - "aside browser task"
  - "aside exec"
  - "aside session continuation"
version: 1.0.2.0
---

# Task (agent-task lane over the aside CLI)

## 1. OVERVIEW

Carries goal-driven, multi-step browser work: "sign in and download", "compare and book", "fill the form". These are jobs where the outcome matters more than the steps. The lane is the primary surface of the skill.

`aside exec --agent other --title "<short task name>" "<task>"` starts a natural-language browser-agent task under the signed-in account. `aside exec` also takes explicit provider and model controls. `aside session resume <id> "<prompt>"` continues a prior session. `--account <id>` selects the account and `--profile <id>` selects a browser profile for one run.

The capabilities are MUTATING on the browser side: navigation, form actions, downloads and autofill sign-in. Hard human-only boundaries stop them. MFA, CAPTCHA, identity checks, vault unlock and approval gates pause the task until the operator acts.

---

## 2. HOW IT WORKS

Run the preflight first. `command -v aside`, `aside --version 2>&1` and `aside --help 2>&1` are fixtures, because the command surface is version-pinned. `aside guide` prints Aside's own usage guide for the installed build.

Then hand the goal to the agent: `aside exec --agent other --title "summarize example.com" "Open https://example.com and summarize the page"`.

Documented agent capabilities cover navigation, page and DOM inspection, screenshots, downloads, file use, approval requests and vault autofill sign-in. Saved password values are never exposed to the agent. Pass `--agent <id>` and `--title "<short task name>"` on every call, so the user sees which agent is using their browser and why. Use `other` when the calling runtime has no id in the list.

Continuation is `aside session resume <id> "<prompt>"`. The session id arrives on stderr and the answer is the only thing on stdout, so capture both streams. The 1.26 line had a global session flag. That flag is gone in 2.x. `aside session list` includes sessions that were never saved to the chat list. `aside session inspect <id>` shows the status and the latest answer, and a paused task continues from there. Sessions stay off the chat list by default. `aside settings save-sessions enable` puts CLI runs on the list, and that is the user's setting to change.

Run controls on `aside exec`: `--permission <ask|guard|full-access>`, `--json`, `--timeout`, `--agent` and `--title`. `ask` and `guard` are the same mode, Guard, and it is the default. `full-access` removes the folder prompts, so pass it only when the user asked for it. `--json` prints the session, the outcome and the answer as one object. It needs a prompt. `--timeout <DURATION>` stops the CLI waiting, and the session keeps running. `-m, --model` and `-p, --provider` both still exist. `--model provider/model` overrides `--provider`.

Boundary rules. `--account`, `--profile`, `--host` and `--incognito` work on `aside`, `aside exec`, `aside repl` and `aside mcp`, so no lane is barred from them. Continuation goes through `aside session resume`, never through a flag on a new run. `--timeout` does not cancel a session, so run `aside session inspect <id>` or `aside session stop <id>` before any retry. `aside session steer`, `queue` and `delete` reject a non-local host. `aside update` and `aside login` change the user's machine or account, so both stay operator-invoked.

Evidence. No agent task was started on 2.26.1206.512 in this pass. The lane rests on the installed help and on Aside's own docs. Not yet run on 2.26.1206.512.

---

## 3. SOURCE FILES

### Implementation

| File | Layer | Role |
|---|---|---|
| `references/aside-cli-reference.md` | Shared | Verified 2.x command surface, run options and boundary rules |
| `references/session-management.md` | Shared | Session layers, the resume/steer/stop controls and the permission modes |
| `examples/agent-task-session.sh` | Example | Agent-task workflow with `aside session resume` continuation |

### Validation And Tests

| File | Type | Role |
|---|---|---|
| `manual-testing-playbook/agent-task/direct-task.md` | Manual playbook | ASD-004 direct natural-language task end-to-end |
| `manual-testing-playbook/agent-task/session-continuation.md` | Manual playbook | ASD-005 session continuation with prior context |

---

## 4. SOURCE METADATA

- Group: Task
- Canonical catalog source: `feature-catalog.md`
- Feature file path: `task/agent-tasks.md`

Related references:
- [repl-evidence-capture.md](../repl/repl-evidence-capture.md) covers the deterministic lane when the steps ARE the deliverable
- [troubleshooting-recipes.md](../troubleshoot/troubleshooting-recipes.md) covers signed-out, unbound-profile and pause-state recovery
- [session-control.md](session-control.md) covers the `aside session` resume, steer, queue, stop and archive controls
- [remote-hosts.md](remote-hosts.md) covers `aside host` and running a task on a remote machine
