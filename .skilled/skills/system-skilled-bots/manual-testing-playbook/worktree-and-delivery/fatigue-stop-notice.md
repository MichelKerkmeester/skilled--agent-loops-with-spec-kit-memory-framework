---
title: "BOT-200 -- A fatigue stop still notifies its target"
description: "This scenario runs the focused delivery test and verifies the failure reaching the fatigue threshold still tells the failure target."
version: 1.0.0.0
---

# BOT-200 -- A fatigue stop still notifies its target

This document records the command, expected test output and pass rule for `BOT-200`.

---

## 1. OVERVIEW

The first failed run sends its failure notice. Later failures in the same streak stay quiet until one reaches the configured fatigue threshold. That threshold failure still notifies its declared failure target as the runtime disables the bot.

### Why This Matters

The fatigue item records why the bot stopped. The stop notice also needs to reach the declared target so an unattended bot does not disappear without alerting its operator.

---

## 2. SCENARIO CONTRACT

- Objective: Verify the threshold failure sends a stop notice to the configured failure target.
- Real user request: `Tell the failure target when the run that disables a bot reaches the fatigue limit.`
- Prompt: `Tell the failure target when the run that disables a bot reaches the fatigue limit.`
- Expected execution process: run the focused delivery Vitest test from a throwaway checkout with the state root pinned to the scenario's temporary folder.
- Expected signals: at a threshold of two, the test sees two notices, the second is addressed to `desktop:oncall` and the bot's disabled switch and fatigue item exist.
- Desired user-visible outcome: the target hears about the run that stops the bot.
- Pass/fail: PASS if the focused test confirms the second target notice and exits 0. FAIL if the threshold run is silent or the switch and item are missing.

---

## 3. TEST EXECUTION

### Prompt

- Prompt: `Tell the failure target when the run that disables a bot reaches the fatigue limit.`

### Commands

Run in a throwaway checkout with the runtime package dependencies installed.

```bash
REPO_ROOT="$(git rev-parse --show-toplevel)"
W="$(d="$(mktemp -d)" && cd "$d" && pwd -P)"
mkdir -p "$W/state"
cd "$REPO_ROOT/.skilled/skills/system-skilled-bots/runtime"
set +e
SKILLED_BOTS_STATE_ROOT="$W/state" pnpm exec vitest run tests/delivery.vitest.ts -t "switches a bot off at the repository threshold"
TEST_EXIT=$?
set -e
echo "exit=$TEST_EXIT"
rm -rf "$W"
```

### Expected

- Vitest reports `switches a bot off at the repository threshold` as passed.
- The test sees two failure notices and confirms the second target is `desktop:oncall`.
- The test confirms the bot is disabled and one fatigue item is open.
- The block prints `exit=0`.

### Evidence

Keep the focused test result and the block's exit line.

### Pass / Fail

- **Pass**: the named test passes, the second notice reaches `desktop:oncall` and the command exits 0.
- **Fail**: the threshold failure sends no notice, the target differs, the fatigue state is missing or the command exits non-zero.
- **Skip**: only when Node, pnpm or the runtime package dependencies are unavailable.

### Failure Triage

1. `No test files found`: run from the runtime package folder and check the test file path.
2. Only one notice is recorded: inspect the threshold exception in `runtime/lib/delivery.ts` and the test in `runtime/tests/delivery.vitest.ts`.

---

## 4. SOURCE FILES

### Playbook Sources

| File | Role |
|---|---|
| [manual-testing-playbook.md](../manual-testing-playbook.md) | Scenario index |
| `worktree-and-delivery/fatigue-stop-notice.md` | Focused execution contract |

### Implementation And Test Anchors

| File | Role |
|---|---|
| `.skilled/skills/system-skilled-bots/runtime/lib/delivery.ts` | Keeps the fatigue threshold failure from the quiet streak rule |
| `.skilled/skills/system-skilled-bots/runtime/tests/delivery.vitest.ts` | Asserts the failure target hears the threshold stop |
| [run-delivery.md](../../feature-catalog/operator-loop/run-delivery.md) | Run delivery catalog entry |

---

## 5. SOURCE METADATA

- Group: Worktree And Delivery
- Playbook ID: BOT-200
- Canonical root source: `manual-testing-playbook.md`
- Feature file path: `worktree-and-delivery/fatigue-stop-notice.md`
