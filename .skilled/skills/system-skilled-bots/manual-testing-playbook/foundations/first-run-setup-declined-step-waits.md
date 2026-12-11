---
title: "BOT-201 -- A declined first-run setup step returns one waiting result"
description: "This scenario validates first-run setup for `BOT-201`. It focuses on declining the config write and getting the exact waiting line with exit 5, without the no-tty `nothing changed` line."
version: 1.0.0.0
---

# BOT-201 -- A declined first-run setup step returns one waiting result

This document records the command, expected output and pass rule for `BOT-201`.

---

## 1. OVERVIEW

The operator runs `bots setup` in a real terminal on a throwaway checkout with an origin identity, no bots/config.json and a state root pinned inside the temporary world. The state-root step settles without a question. At the config step, the operator declines the proposal to write bots/config.json.

The command ends with the exact result line `bots: setup-waiting: config: setup-waiting` and exit 5. It does not print `bots: nothing changed`, which is the separate no-tty result.

### Why This Matters

A declined prompt means setup reached a step and is waiting for the operator. The no-tty message describes a different path, so printing it after a decline would misreport what happened.

---

## 2. SCENARIO CONTRACT

- Objective: Prove declining the config write ends first-run setup with the waiting result and exit 5, without the no-tty message.
- Real user request: `Start setting up this checkout, but leave the config unwritten when it asks.`
- Prompt: `Start setting up this checkout, but leave the config unwritten when it asks.`
- Expected execution process: create a throwaway checkout with an origin remote and no config, run `bots setup` in a terminal, answer `no` to the `write bots/config.json` prompt, then check the exit and that no config was created.
- Expected signals: the final result line is exactly `bots: setup-waiting: config: setup-waiting`, the command prints `exit=5`, `bots: nothing changed` is absent, and the final check prints `config absent exit=0`.
- Desired user-visible outcome: the operator can tell setup paused at the declined config step and that no config file was written.
- Pass/fail: PASS if all expected signals hold. FAIL if the result names another step or line, the exit is not 5, the no-tty message appears, or the config file exists.

---

## 3. TEST EXECUTION

### Prompt

- Prompt: `Start setting up this checkout, but leave the config unwritten when it asks.`

> **Interactive terminal.** Run this from a plain terminal with the runtime dependencies already installed. Decline the `write bots/config.json` confirmation by typing `no`.

### Commands

Run from the repository root in bash.

```bash
REPO_ROOT="$(git rev-parse --show-toplevel)"
NODE="$(command -v node)"
BOTS_CLI="$REPO_ROOT/.skilled/bin/bots.cjs"
W="$(d="$(mktemp -d)" && cd "$d" && pwd -P)"
mkdir -p "$W/checkout/bots" "$W/acct" "$W/state"
git -C "$W/checkout" init -q
git -C "$W/checkout" remote add origin https://github.com/local/bots-playbook.git
HOME="$W/acct" SKILLED_BOTS_STATE_ROOT="$W/state" "$NODE" "$BOTS_CLI" setup --repo "$W/checkout"
echo "exit=$?"
test ! -e "$W/checkout/bots/config.json"; echo "config absent exit=$?"
rm -rf "$W"
```

### Expected

- Answer `no` when setup asks to write bots/config.json.
- The final result line is exactly `bots: setup-waiting: config: setup-waiting`.
- The command prints `exit=5` and does not print `bots: nothing changed`.
- The final check prints `config absent exit=0`.

### Evidence

Record the config proposal prompt, the final result line, the command exit and the config absence check. Confirm the transcript contains no `bots: nothing changed` line.

### Pass / Fail

- **Pass**: setup stops at `config`, prints only the waiting result line as its final status, exits 5, creates no config file and never prints `bots: nothing changed`.
- **Fail**: setup exits 4, prints the no-tty message, reports another step or result, or leaves bots/config.json behind.
- **Skip**: only when there is no interactive terminal, Node is missing or stage one asks to install runtime dependencies that are not available, naming the blocker.

### Failure Triage

1. `bots: setup-needs-tty: nothing changed`: the command did not receive a terminal. Run it from a real terminal and answer the config prompt.
2. The result names a different step: check whether bots/config.json already exists or whether the state root step settled.
3. Exit 4 after a prompt was declined: read the setup result mapping in `runtime/lib/setup-steps.ts` and the `setup` handler in `.skilled/bin/bots.cjs`.

---

## 4. SOURCE FILES

### Playbook Sources

| File | Role |
|---|---|
| [manual-testing-playbook.md](../manual-testing-playbook.md) | Root directory page and scenario summary |
| [first-run-setup.md](../../feature-catalog/foundations/first-run-setup.md) | Catalog behavior for the setup walk |

### Implementation And Test Anchors

| File | Role |
|---|---|
| `.skilled/bin/bots.cjs` | Prints the waiting result line and returns the setup exit |
| `.skilled/skills/system-skilled-bots/runtime/lib/first-run-setup.ts` | The ordered first-run step table and declined config step |
| `.skilled/skills/system-skilled-bots/runtime/lib/setup-steps.ts` | Maps a waiting step outcome to exit 5 |

---

## 5. SOURCE METADATA

- Group: Foundations
- Playbook ID: BOT-201
- Canonical root source: `manual-testing-playbook.md`
- Feature file path: `foundations/first-run-setup-declined-step-waits.md`
