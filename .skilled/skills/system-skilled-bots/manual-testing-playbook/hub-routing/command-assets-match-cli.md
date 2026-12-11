---
title: "BOT-198 -- The bots command assets match the CLI"
description: "This scenario runs the command asset suite and checks that every workflow command parses, owned options are covered and drift mutations fail."
version: 1.0.2.0
---

# BOT-198 -- The bots command assets match the CLI

This document records the command, expected test output and pass rule for `BOT-198`.

---

## 1. OVERVIEW

The `/bots` workflow assets and the runtime CLI share one command surface. The command asset suite parses every workflow call through `parseArgs`, checks the options each route owns and fails when a deliberate drift mutation removes an option or route owner.

The run route passes optional `--skilled-tree <path>` only to `run` and `drain`. The schedule route passes it only to `schedule install`. Both routes omit it unless the operator supplied it.

### Why This Matters

A command asset can describe a flag the CLI rejects or omit a required option while its prose still looks plausible. The drift checks hold both sides to the same parser.

---

## 2. SCENARIO CONTRACT

- Objective: Verify workflow commands match the CLI and the suite detects command asset drift.
- Additional objective: Verify `--skilled-tree` is forwarded only to `run`, `drain` and `schedule install`.
- Real user request: `Check that the bots command assets still match what the shipped CLI accepts.`
- Prompt: `Check that the bots command assets still match what the shipped CLI accepts.`
- Expected execution process: run the complete command asset test file from a throwaway checkout with the state root pinned to the scenario's temporary folder.
- Expected signals: all command asset tests pass, including the deliberate missing-option and owner drift checks.
- Pass-through signals: auto and confirm run assets use `--skilled-tree` only on `run` and `drain`; auto and confirm schedule assets use it only on `schedule install`, while preview, uninstall, enable, disable, pause and resume omit it.
- Desired user-visible outcome: every command documented in a `/bots` workflow remains accepted and covered by its route.
- Pass/fail: PASS if all tests in the file pass with exit 0. FAIL if any asset command or drift assertion fails.

---

## 3. TEST EXECUTION

### Prompt

- Prompt: `Check that the bots command assets still match what the shipped CLI accepts.`

### Commands

Run in a throwaway checkout with the runtime package dependencies installed.

```bash
REPO_ROOT="$(git rev-parse --show-toplevel)"
W="$(d="$(mktemp -d)" && cd "$d" && pwd -P)"
mkdir -p "$W/state"
rg -n 'skilled-tree|skilled_tree' "$REPO_ROOT/.skilled/commands/bots/run.md" "$REPO_ROOT/.skilled/commands/bots/schedule.md" "$REPO_ROOT/.skilled/commands/bots/assets/bots-run-auto.yaml" "$REPO_ROOT/.skilled/commands/bots/assets/bots-run-confirm.yaml" "$REPO_ROOT/.skilled/commands/bots/assets/bots-schedule-auto.yaml" "$REPO_ROOT/.skilled/commands/bots/assets/bots-schedule-confirm.yaml"; echo "asset-read exit=$?"
rg -c '^STATUS=CANCELLED' "$REPO_ROOT"/.skilled/commands/bots/assets/bots-*-presentation.txt; echo "cancelled-read exit=$?"
cd "$REPO_ROOT/.skilled/skills/system-skilled-bots/runtime"
set +e
SKILLED_BOTS_STATE_ROOT="$W/state" pnpm exec vitest run tests/command-assets.vitest.ts
TEST_EXIT=$?
set -e
echo "exit=$TEST_EXIT"
rm -rf "$W"
```

### Expected

- The test `runs every command a route names through the CLI` passes.
- The suite reports seven passing tests, including the mutations that drop `--scope` or a CLI verb owner.
- The asset search prints the optional input declarations and the workflow command rows for both run modes and both schedule modes, with `--skilled-tree` only on the allowed commands; it prints `asset-read exit=0`.
- The cancelled search prints a count of at least 1 for each of the four bots presentation files, so every `/bots` route has a result block for a cancel, and it prints `cancelled-read exit=0`.
- The block prints `exit=0`.

### Evidence

Keep the test file summary and the block's exit line.

### Pass / Fail

- **Pass**: all seven tests pass and exit 0, and the asset lines pass the optional flag only to run, drain and schedule install.
- **Fail**: an asset command does not parse, an owned option is uncovered, a drift mutation is missed, another command receives `--skilled-tree` or a command exits non-zero.
- **Skip**: only when Node, pnpm or the runtime package dependencies are unavailable.

### Failure Triage

1. A route command does not parse: inspect the `/bots` workflow call and `parseArgs` in the same throwaway checkout.
2. A deliberate drift mutation passes: inspect the forward and reverse checks in `runtime/tests/command-assets.vitest.ts`.

---

## 4. SOURCE FILES

### Playbook Sources

| File | Role |
|---|---|
| [manual-testing-playbook.md](../manual-testing-playbook.md) | Scenario index |
| `hub-routing/command-assets-match-cli.md` | Focused execution contract |

### Implementation And Test Anchors

| File | Role |
|---|---|
| `.skilled/bin/bots.cjs` | CLI command and option parser |
| `.skilled/skills/system-skilled-bots/runtime/tests/command-assets.vitest.ts` | Checks route calls, owned options and intentional drift |
| `.skilled/commands/bots/run.md` | The run route's optional `--skilled-tree` input |
| `.skilled/commands/bots/schedule.md` | The schedule route's install-only `--skilled-tree` input |
| `.skilled/commands/bots/assets/bots-run-auto.yaml` and `.skilled/commands/bots/assets/bots-run-confirm.yaml` | Pass the optional tree on `run` and `drain` only |
| `.skilled/commands/bots/assets/bots-schedule-auto.yaml` and `.skilled/commands/bots/assets/bots-schedule-confirm.yaml` | Pass the optional tree on `schedule install` only |
| `.skilled/skills/system-skilled-bots/.claude/commands/` | `/bots` command asset directory |
| [four-mode-hub-routing.md](../../feature-catalog/hub-routing/four-mode-hub-routing.md) | Hub routing catalog entry |

---

## 5. SOURCE METADATA

- Group: Hub Routing
- Playbook ID: BOT-198
- Canonical root source: `manual-testing-playbook.md`
- Feature file path: `hub-routing/command-assets-match-cli.md`
