---
title: "Settings and update"
description: "The aside settings group and aside update on Aside 2.x: read the effective CLI settings, and the three switches and the updater that change the user's machine or account and stay operator-invoked."
trigger_phrases:
  - "aside settings"
  - "aside settings get"
  - "aside settings computer-use"
  - "aside update"
version: 1.0.0.0
---

# Settings and update

## 1. OVERVIEW

Reads the CLI settings and names the switches this skill never flips. `aside settings get` prints the effective CLI settings as JSON. The three switches change an account or the machine. `aside update` installs a new release.

The capability class is READ-ONLY for `aside settings get` and MUTATING for the rest of the group and for `aside update`. A mutating command here is operator-invoked. This skill names it and stops.

Every command on this page was read from `aside settings --help` and `aside update --help` on 2.26.1206.512. None was run. Not yet run on 2.26.1206.512.

---

## 2. HOW IT WORKS

`aside settings get` prints the effective settings as JSON. Run it to see what a run will do before it starts. Its output can name an account, so it follows the capture rules in `SKILL.md` and stays out of the repository.

The three switches each take `enable` or `disable`:

- `aside settings save-sessions <value>` puts CLI runs on the browser chat list or keeps them off it. Off is the default.
- `aside settings computer-use <value>` lets Aside control native apps on this computer, as the app's Agents settings do. `aside mcp --computer-use` depends on it.
- `aside settings analytics <value>` turns usage analytics on or off for an account.

`aside settings computer-use enable` is the precondition behind the Computer Use MCP mode. `SKILL.md` forbids this skill from enabling Computer Use, so the operator runs the switch and this skill reports that it is needed.

`aside update` checks for a newer release and installs it. `-y` skips the confirmation. `aside --update` is a shortcut for the same command. An update changes the build that every reference here was recorded on, so the doctor and the help fixture run again after one.

The default account and browser profile are not set here. `aside account use` chooses them.

The `aside settings` group and `aside update` are new in 2.x.

---

## 3. SOURCE FILES

### Implementation

| File | Layer | Role |
|---|---|---|
| `references/aside-cli-reference.md` | Shared | The Setup rows for `aside settings` and `aside update`, and the rule that keeps them operator-invoked |
| `references/mcp-wiring.md` | Shared | The Computer Use MCP mode that the `computer-use` switch gates |
| `scripts/doctor.sh` | Script | The read-only check to rerun after an update |

### Validation And Tests

| File | Type | Role |
|---|---|---|
| `manual-testing-playbook/cli-lifecycle/help-fixture.md` | Manual playbook | ASD-002 captures the help that lists `aside settings` and `aside update` |

No scenario runs a settings switch or the updater, because each one changes the operator's machine or account.

---

## 4. SOURCE METADATA

- Group: Install
- Canonical catalog source: `feature-catalog.md`
- Feature file path: `install/settings-and-update.md`

Related references:
- [install-and-doctor.md](install-and-doctor.md) covers the installer and the doctor
- [mcp-transport-and-code-mode.md](../mcp/mcp-transport-and-code-mode.md) covers the MCP modes, Computer Use included
- [session-control.md](../task/session-control.md) covers the sessions that `save-sessions` shows or hides
