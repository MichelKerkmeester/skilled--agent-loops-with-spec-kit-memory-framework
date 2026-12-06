---
title: "Remote hosts"
description: "Remote host selection and CLI sign-in through the aside CLI. Covers aside login and aside logout. Covers the aside host list, profiles, use and status commands and the --host flag. A CLI on one machine can drive the Aside app on another machine. Mutating on the CLI host and account side."
trigger_phrases:
  - "aside remote host"
  - "aside host list"
  - "aside host use"
  - "aside login"
  - "aside remote control"
version: 1.0.1.0
---

# Remote hosts

## 1. OVERVIEW

Carries the machine choice behind every run. A session runs on a host, the machine whose Aside app does the work. `local` is this machine. A remote host runs the same kinds of work through an Aside app on another machine.

`aside login` signs the CLI in by confirming a code in the app. `aside logout` signs it out. `aside host list` lists the hosts. `aside host profiles` lists the browser profiles on one host. `aside host use <host>` sets the default host. `aside host status` reports host state. `--host <HOST>` selects a host for one run on `aside`, `aside exec`, `aside repl` and `aside mcp`.

The capability class is MUTATING. `host list`, `host profiles` and `host status` only read host state. `host use` changes the default host of the CLI. `login` and `logout` change the user's account, so they stay operator-invoked.

Remote Control lets a CLI on one machine, for example a Linux host, drive the Aside app on another, for example the user's Mac. The plan it needs and the setting it needs are in [session-management.md](../../references/session-management.md). Both come from Aside's docs. Turning remote sessions on is the user's decision. A Linux host has no local Aside app, so a remote host is the only way it runs Aside work.

---

## 2. HOW IT WORKS

Capture `aside --version` first, then read the installed `aside --help`. The command surface is evidence for one build, so read the installed help before relying on a flag.

Choose the host first, then name it on the run. `aside host use <host>` sets the default. `--host <id-or-name>` sets it for one run:

```bash
aside exec --agent other --title "check the docs" --host <id-or-name> "<task>"
```

`--host` takes `local`, `remote` for the one registered host, a remote host id or its full device name. `aside host status` reports host state and changes nothing.

A browser profile belongs to a host. Saved local profile ids do not apply to a remote host, so a remote run needs a profile picked from that host. List the ids with `aside host profiles --host <id-or-name>` and pass one with `--profile <id>`. Over MCP the `browser_profiles` tool lists the profiles and `profile_id` selects one.

Session commands differ by host. `aside session list`, `inspect`, `stop`, `archive` and `resume` work on a remote host. `aside session steer`, `queue` and `delete` reject a non-local host. `delete` also needs the user's approval each time.

The setup is the operator's. Per Aside's docs, a remote host needs a Pro or Max plan, the setting "Allow remote sessions on this machine" turned on in the Aside app on that machine, that app open and `aside login` run on the calling machine. A task cannot change any of it. `ASIDE_API_TOKEN` is an API token for remote hosts from Aside's developer docs. It overrides `aside login`. It has not been exercised here. Never print that token or the contents of the CLI credential file.

Two failures are easy to confuse. `REMOTE_HOST_OFFLINE` means `aside host list` does not show the device as online. Keep Aside open on that machine and confirm the plan and the setting with the user. A rejected session command on a remote host is the local-host limit. It is not a sign-out.

Evidence. `aside host status` was recorded on 2.26.1206.512 on 2026-12-06, read-only, and printed `local`. `aside host list --json` was recorded the same day on an account without Remote Control: it exited 1 with `Remote Control requires the Pro plan`. `aside host profiles`, `use`, `login` and `logout` were read from the installed help and were not run. Remote Control itself came from Aside's docs and was not run. Not yet run on 2.26.1206.512.

---

## 3. SOURCE FILES

### Implementation

| File | Layer | Role |
|---|---|---|
| `references/aside-cli-reference.md` | Shared | The `aside host` and `aside login` commands, the `--host` values and the session commands that accept a remote host |
| `references/session-management.md` | Shared | The host state layer and the plan and setting Remote Control needs |
| `references/troubleshooting.md` | Shared | `REMOTE_HOST_OFFLINE`, the profile-binding rule and the Linux host with no local Aside app |

### Validation And Tests

| File | Type | Role |
|---|---|---|
| `manual-testing-playbook/agent-task/host-list-status.md` | Manual playbook | ASD-029 host status and host list, read-only |
| `manual-testing-playbook/cli-lifecycle/account-status.md` | Manual playbook | ASD-003 account status |

No scenario runs a session on a remote host, because the setup is the operator's.

---

## 4. SOURCE METADATA

- Group: Task
- Canonical catalog source: `feature-catalog.md`
- Feature file path: `task/remote-hosts.md`

Related references:
- [session-control.md](session-control.md) covers the session commands, including the three that reject a remote host
- [agent-tasks.md](agent-tasks.md) covers the task that a host runs
- [troubleshooting-recipes.md](../troubleshoot/troubleshooting-recipes.md) covers the signed-out and unbound-profile recovery that sits beside the remote-host failures
