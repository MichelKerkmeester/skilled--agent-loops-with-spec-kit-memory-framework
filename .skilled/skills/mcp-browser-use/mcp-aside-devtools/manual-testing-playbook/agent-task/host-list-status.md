---
title: "ASD-029 -- Host list and status"
description: "This scenario validates the read-only half of the `aside host` group for `ASD-029`: `aside host status` shows the default session host and `aside host list` lists the available hosts as JSON."
version: 1.0.0.0
---

# ASD-029 -- Host list and status

This document captures the realistic user-testing contract, current behavior, execution flow, source anchors and metadata for `ASD-029`.

---

## 1. OVERVIEW

This scenario reads the session hosts with `aside host status` and `aside host list --json`. Both commands are read-only. Both were recorded on 2.26.1206.512 on 2026-12-06. On an account without Remote Control the status printed `local` and the list exited 1 with `Remote Control requires the Pro plan`.

### Why This Matters

A run on another machine names its host with `--host`, and a profile id belongs to one host. A caller has to know which hosts exist before choosing one. `aside host use`, `aside login` and `aside logout` change the machine or the account, so they stay operator-invoked and this scenario never runs them.

---

## 2. SCENARIO CONTRACT

Operators run the exact prompt and command sequence for `ASD-029` and confirm the expected signals without contradictory evidence.

- Objective: Show the default host, then list the available hosts as JSON and count them.
- Real user request: `"Which machines can Aside run a session on?"`
- Prompt: `List the Aside hosts and tell me which one is the default.`
- Expected execution process: two read-only commands, the status first and the list second.
- Expected signals: the status names a default host. The list prints JSON, or exits 1 with the plan message on an account without Remote Control.
- Desired user-visible outcome: The default host and the host count. No token and no credential file content appears.
- Pass/fail: PASS when the status names a host and the list prints parseable JSON with at least one host. SKIP with the plan as blocker when the list exits 1 with `Remote Control requires the Pro plan`. FAIL on any other non-zero exit or unparseable output.

---

## 3. TEST EXECUTION

### Prompt

- Prompt: `List the Aside hosts and tell me which one is the default.`

### Commands

1. `bash: aside --version 2>&1`
2. `bash: aside host status 2>&1`
3. `bash: aside host list --json > hosts.json 2> hosts.err; echo "exit $?"; head -1 hosts.err`
4. Only when step 3 exits 0: `bash: jq 'if type == "array" then length else keys end' hosts.json`

### Expected

- Step 1 prints a 2.x build.
- Step 2 names the default session host. With no remote host registered that is the local machine.
- Step 3 exits 0 on an account with Remote Control. Without it the command exits 1 and stderr reads `Error: Couldn't list remote hosts: Remote Control requires the Pro plan`, which was recorded on 2.26.1206.512 on 2026-12-06.
- Step 4 prints a host count, or the top-level keys when the output is not an array. The JSON shape of a successful `aside host list` is not recorded for 2.26.1206.512.

### Evidence

The transcript of steps 1 to 4. Record the default host kind, local or remote, and the host count. Leave device names out of a shared report.

### Pass / Fail

- **Pass**: the status names a host and the list prints parseable JSON with at least one host.
- **Skip**: the list exits 1 with `Remote Control requires the Pro plan`. The plan is the blocker.
- **Fail**: any other non-zero exit, unparseable JSON or an empty host list.

### Failure Triage

1. `Remote Control requires the Pro plan`: the account has no remote hosts to list. Record the SKIP. Upgrading is the user's choice.
2. `unknown command 'host'`: the build is the 1.26 line. That is CLI_OUTDATED.
3. A remote host missing from the list is REMOTE_HOST_OFFLINE. Keep Aside open on that machine and confirm the plan and the remote-sessions setting with the user.
4. A signed-out error: run ASD-003. `aside login` is operator-invoked.
5. Never print `ASIDE_API_TOKEN` or the CLI credential file to debug this scenario.

---

## 4. SOURCE FILES

### Playbook Sources

| File | Role |
|---|---|
| `manual-testing-playbook.md` | Root directory page and scenario summary |

### Implementation And Test Anchors

| File | Role |
|---|---|
| `.skilled/skills/mcp-browser-use/mcp-aside-devtools/feature-catalog/task/remote-hosts.md` | The remote-host capability, its setup and its evidence status |
| `.skilled/skills/mcp-browser-use/mcp-aside-devtools/references/aside-cli-reference.md` | The `aside host` group and the `--host` flag |
| `.skilled/skills/mcp-browser-use/mcp-aside-devtools/references/troubleshooting.md` | The REMOTE_HOST_OFFLINE recovery row |

---

## 5. SOURCE METADATA

- Group: AGENT TASK
- Playbook ID: ASD-029
- Canonical root source: `manual-testing-playbook.md`
- Feature file path: `agent-task/host-list-status.md`
