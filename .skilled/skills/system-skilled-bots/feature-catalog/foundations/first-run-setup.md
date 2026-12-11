---
title: "First-run setup"
description: "Takes a repository from nothing to a first bot with one command, bots setup, with a check form that changes nothing and an undo."
trigger_phrases:
  - "first-run setup"
  - "bots setup"
  - "setup check"
  - "setup remove"
version: 1.0.3.0
---

# First-run setup

## 1. OVERVIEW

Takes a repository from nothing to a first bot with one command, `bots setup`, with a check form that changes nothing and an undo.

An operator who wants bots working in a repository needs one command that installs what is missing, writes the config and a first bot, and starts the drain job, and needs to see every change before it lands. The command walks one step table and re-checks every step live, so a rerun resumes where the last one stopped.

---

## 2. HOW IT WORKS

`bots setup` runs in two stages. The first needs no installed package: it checks the Node range, `npm` on `PATH` and `tsx` in both runtime folders, and after a typed yes runs `npm ci` in each.

The second walks the steps in order: the state root, `bots/config.json`, a first bot from a recipe (`nightly-report` by default), the definition checker, the drain job, the commit trigger offer when a bot starts on a git hook, `cargo` and the terminal screen build, then one question per chat channel. Every change to the repository or the host shows the exact commands first and waits for a typed yes, and the state root is created owner-only with no question. The screen is optional: a declined build, a declined `brew install rust` or a host with neither cargo nor brew records the step skipped with the command that builds it later, and the run goes on to the channels. A drain job the operator installed, enabled or not, is left as found, and one that a stopped setup installed and never enabled is enabled by the rerun. A run killed in the moment between installing the drain job and recording it leaves a job the rerun reads as found, so its check row reads `installed, not enabled`, `--remove` leaves the job file and `bots enable drain` finishes it. Setup never runs a bot and never enables a bot's schedule, and it ends by naming the next commands.

`bots setup --check` reads local state only and prints one line per step, or with `--json` one document whose `next` names `bots setup` until every step settles, and it exits 0 only then. `bots setup --remove` reverses only what setup did, in reverse order, deletes a file only while it still reads as setup wrote it and never touches the state root.

A stopped run exits 1 when a step failed and 5 when a step waits for the operator. When an operator declines a step in a live `bots setup` walk, the final result line is `bots: setup-waiting: <step>: setup-waiting` and the command exits 5; it does not print `bots: nothing changed`. Without a tty the run prints every pending command and exits 4 with `bots: setup-needs-tty: nothing changed`, and inside a bot run every form is refused `child-write-refused`. `/doctor:install` names it as its sixth step and `/doctor:bots` runs its check form.

The record of what setup did lives in `setup.json` under the state root, in the `first-run` scope beside each channel's own scope. It holds who did each step, the undo for a job or a brew install and the digest of each repository file setup wrote, and never a secret value. A record that does not have that shape is refused `setup-record-malformed` and never read as empty.

---

## 3. SOURCE FILES

### Implementation

| File | Layer | Role |
|---|---|---|
| `.skilled/bin/bots.cjs` | CLI | The `setup` verb, its child bar and the `bots ui` build offer |
| `.skilled/skills/system-skilled-bots/scripts/setup-bootstrap.cjs` | Script | Stage one: the Node, npm and runtime dependency checks and the `npm ci` install, with no installed package |
| `.skilled/skills/system-skilled-bots/runtime/lib/first-run-setup.ts` | Setup | The step table, the check, the plan and the removal |
| `.skilled/skills/system-skilled-bots/runtime/lib/setup-steps.ts` | Setup | The step engine and the `setup.json` record shared with the channel setup |
| `.skilled/skills/system-skilled-bots/runtime/lib/host-tools.ts` | Setup | The `cargo` row and its brew plan |

### Validation And Tests

| File | Type | Role |
|---|---|---|
| `.skilled/skills/system-skilled-bots/runtime/tests/setup-bootstrap.vitest.ts` | Vitest | Stage one and its consent |
| `.skilled/skills/system-skilled-bots/runtime/tests/first-run-setup.vitest.ts` | Vitest | Every step, the check and the removal |
| `.skilled/skills/system-skilled-bots/runtime/tests/cli-setup.vitest.ts` | Vitest | The verb, its guards, the check document and the doctor reach |
| `.skilled/skills/system-skilled-bots/runtime/tests/cli-ui.vitest.ts` | Vitest | The `bots ui` build offer |
| `.skilled/skills/system-skilled-bots/runtime/tests/setup-steps.vitest.ts` | Vitest | The engine and the record |

---

## 4. SOURCE METADATA

- Group: Foundations
- Canonical catalog source: `feature-catalog.md`
- Feature file path: `foundations/first-run-setup.md`

Related references:
- [state-layout.md](state-layout.md) - the state root setup creates
- [repository-config-and-identity.md](repository-config-and-identity.md) - the config and identity setup writes
- [../operator-loop/messaging-channels.md](../operator-loop/messaging-channels.md) - the channel setup each offer hands its yes to
- [../terminal-screen/terminal-screen.md](../terminal-screen/terminal-screen.md) - the screen the build makes
