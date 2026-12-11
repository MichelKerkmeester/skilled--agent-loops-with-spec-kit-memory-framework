---
title: "BOT-195 -- Status names a failed intake's last exit"
description: "This scenario runs the focused status test for the note an installed intake adds after a non-zero launchd exit."
version: 1.0.0.0
---

# BOT-195 -- Status names a failed intake's last exit

This document records the command, expected test output and pass rule for `BOT-195`.

---

## 1. OVERVIEW

Status adds one note when an installed intake is loaded and its last run exited non-zero. For a ClickUp intake that exited with code 4, the exact note is `note: intake:clickup is loaded and its last run exited with code 4`.

### Why This Matters

An installed intake may stay loaded after its last run fails. The note tells the operator what happened without treating a loaded job as healthy.

---

## 2. SCENARIO CONTRACT

- Objective: Verify the status formatter names the intake provider and last non-zero exit code.
- Real user request: `Tell me why the loaded ClickUp intake is not running cleanly.`
- Prompt: `Tell me why the loaded ClickUp intake is not running cleanly.`
- Expected execution process: run the focused Vitest test from a throwaway checkout with the state root pinned to the scenario's temporary folder.
- Expected signals: the test prints one note with the exact ClickUp wording and passes with exit 0.
- Desired user-visible outcome: status makes a failed intake run visible while its launchd job remains loaded.
- Pass/fail: PASS if the focused test passes and confirms the exact note. FAIL if the provider, loaded state or exit code is missing or differs.

---

## 3. TEST EXECUTION

### Prompt

- Prompt: `Tell me why the loaded ClickUp intake is not running cleanly.`

### Commands

Run in a throwaway checkout with the runtime package dependencies installed.

```bash
REPO_ROOT="$(git rev-parse --show-toplevel)"
W="$(d="$(mktemp -d)" && cd "$d" && pwd -P)"
mkdir -p "$W/state"
cd "$REPO_ROOT/.skilled/skills/system-skilled-bots/runtime"
set +e
SKILLED_BOTS_STATE_ROOT="$W/state" pnpm exec vitest run tests/status.vitest.ts -t "prints one note that names the job and the code launchd last exited with"
TEST_EXIT=$?
set -e
echo "exit=$TEST_EXIT"
rm -rf "$W"
```

### Expected

- Vitest reports `prints one note that names the job and the code launchd last exited with` as passed.
- The assertion checks the exact note `note: intake:clickup is loaded and its last run exited with code 4`.
- The block prints `exit=0`.

### Evidence

Keep the focused test result and the block's exit line.

### Pass / Fail

- **Pass**: the named test passes, its exact note assertion holds and the command exits 0.
- **Fail**: the test fails, the expected note changes or the command exits non-zero.
- **Skip**: only when Node, pnpm or the runtime package dependencies are unavailable.

### Failure Triage

1. `No test files found`: run from the runtime package folder and check the test file path.
2. The test runs but fails its note assertion: inspect `formatStatus` in `runtime/lib/status.ts` and the launchctl fixture in `runtime/tests/status.vitest.ts`.

---

## 4. SOURCE FILES

### Playbook Sources

| File | Role |
|---|---|
| [manual-testing-playbook.md](../manual-testing-playbook.md) | Scenario index |
| `status-and-inbox/intake-failure-note.md` | Focused execution contract |

### Implementation And Test Anchors

| File | Role |
|---|---|
| `.skilled/skills/system-skilled-bots/runtime/lib/status.ts` | Formats the failed intake note |
| `.skilled/skills/system-skilled-bots/runtime/tests/status.vitest.ts` | Asserts the exact note for a ClickUp intake with exit code 4 |
| [status-and-inbox-report.md](../../feature-catalog/status/status-and-inbox-report.md) | Status and inbox catalog entry |

---

## 5. SOURCE METADATA

- Group: Status And Inbox
- Playbook ID: BOT-195
- Canonical root source: `manual-testing-playbook.md`
- Feature file path: `status-and-inbox/intake-failure-note.md`
