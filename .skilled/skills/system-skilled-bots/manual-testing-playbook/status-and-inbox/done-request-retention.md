---
title: "BOT-196 -- Rebuild keeps only the newest done requests"
description: "This scenario runs the focused retention test for done requests and confirms claimed, seen and quarantined requests remain untouched."
version: 1.0.0.0
---

# BOT-196 -- Rebuild keeps only the newest done requests

This document records the command, expected test output and pass rule for `BOT-196`.

---

## 1. OVERVIEW

The status index applies `doneRequestsPerIdentity` to the request `done/` folder. This test sets the bound to two, keeps the two newest valid files and checks that claimed, seen and quarantine folders are unchanged.

### Why This Matters

Completed requests should have a bounded history. A rebuild should preserve the newest useful requests without treating requests in other queue states as completed history.

---

## 2. SCENARIO CONTRACT

- Objective: Verify rebuild prunes old done requests and leaves claimed, seen and quarantine folders alone.
- Real user request: `Keep the newest completed requests and preserve anything still in another queue state.`
- Prompt: `Keep the newest completed requests and preserve anything still in another queue state.`
- Expected execution process: run the focused Vitest test from a throwaway checkout with the state root pinned to the scenario's temporary folder.
- Expected signals: the test keeps `rq-b.json` and `rq-c.json`, deletes `rq-a.json` and leaves the claimed, seen and quarantine files in place.
- Desired user-visible outcome: a rebuild enforces the done-folder bound without deleting active or quarantined requests.
- Pass/fail: PASS if the focused test confirms every expected file result and exits 0. FAIL if an unexpected file is deleted or kept.

---

## 3. TEST EXECUTION

### Prompt

- Prompt: `Keep the newest completed requests and preserve anything still in another queue state.`

### Commands

Run in a throwaway checkout with the runtime package dependencies installed.

```bash
REPO_ROOT="$(git rev-parse --show-toplevel)"
W="$(d="$(mktemp -d)" && cd "$d" && pwd -P)"
mkdir -p "$W/state"
cd "$REPO_ROOT/.skilled/skills/system-skilled-bots/runtime"
set +e
SKILLED_BOTS_STATE_ROOT="$W/state" pnpm exec vitest run tests/status-index.vitest.ts -t "keeps the newest done requests and removes the rest, leaving the claimed, seen and quarantine folders alone"
TEST_EXIT=$?
set -e
echo "exit=$TEST_EXIT"
rm -rf "$W"
```

### Expected

- Vitest reports `keeps the newest done requests and removes the rest, leaving the claimed, seen and quarantine folders alone` as passed.
- The test confirms the remaining done files are `rq-b.json` and `rq-c.json`, the deleted file is `rq-a.json` and the other three folders retain their fixtures.
- The block prints `exit=0`.

### Evidence

Keep the focused test result and the block's exit line.

### Pass / Fail

- **Pass**: the named test passes and the command exits 0.
- **Fail**: the test fails, the remaining files differ or the command exits non-zero.
- **Skip**: only when Node, pnpm or the runtime package dependencies are unavailable.

### Failure Triage

1. `No test files found`: run from the runtime package folder and check the test file path.
2. An expected file is missing: inspect `applyRetention` in `runtime/lib/status-index.ts` and the fixture setup in `runtime/tests/status-index.vitest.ts`.

---

## 4. SOURCE FILES

### Playbook Sources

| File | Role |
|---|---|
| [manual-testing-playbook.md](../manual-testing-playbook.md) | Scenario index |
| `status-and-inbox/done-request-retention.md` | Focused execution contract |

### Implementation And Test Anchors

| File | Role |
|---|---|
| `.skilled/skills/system-skilled-bots/runtime/lib/status-index.ts` | Plans and applies request retention during rebuild |
| `.skilled/skills/system-skilled-bots/runtime/tests/status-index.vitest.ts` | Asserts the done bound and untouched folders |
| [status-index.md](../../feature-catalog/status/status-index.md) | Status index catalog entry |

---

## 5. SOURCE METADATA

- Group: Status And Inbox
- Playbook ID: BOT-196
- Canonical root source: `manual-testing-playbook.md`
- Feature file path: `status-and-inbox/done-request-retention.md`
