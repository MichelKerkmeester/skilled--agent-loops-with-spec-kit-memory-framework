---
title: "BOT-197 -- A quarantined resume can be queued again"
description: "This scenario runs the focused answer test and confirms a quarantined resume is requeued once with the same request id."
version: 1.0.1.0
---

# BOT-197 -- A quarantined resume can be queued again

This document records the command, expected test output and pass rule for `BOT-197`.

---

## 1. OVERVIEW

When a resume request is quarantined before it runs, answering the same item again queues a fresh copy with the same request id if no inbox, claimed or done copy exists. The quarantine file stays in place.

### Why This Matters

The item still needs its parked run to resume. A quarantined request must not make every later answer look like a duplicate when the run never started.

---

## 2. SCENARIO CONTRACT

- Objective: Verify an answer requeues the same resume id after its earlier copy enters quarantine.
- Real user request: `Retry the answer for a parked run when its resume request was quarantined.`
- Prompt: `Retry the answer for a parked run when its resume request was quarantined.`
- Expected execution process: run the focused Vitest test from a throwaway checkout with the state root pinned to the scenario's temporary folder.
- Expected signals: the second answer returns `enqueued` with the first request id, one copy is in inbox and the earlier quarantine file remains.
- Desired user-visible outcome: the operator can retry a resume that never ran without creating a different request identity.
- Pass/fail: PASS if the focused test checks those three facts and exits 0. FAIL if the request id changes, the inbox has duplicate copies or quarantine is removed.

---

## 3. TEST EXECUTION

### Prompt

- Prompt: `Retry the answer for a parked run when its resume request was quarantined.`

### Commands

Run in a throwaway checkout with the runtime package dependencies installed.

```bash
REPO_ROOT="$(git rev-parse --show-toplevel)"
W="$(d="$(mktemp -d)" && cd "$d" && pwd -P)"
mkdir -p "$W/state"
cd "$REPO_ROOT/.skilled/skills/system-skilled-bots/runtime"
set +e
SKILLED_BOTS_STATE_ROOT="$W/state" pnpm exec vitest run tests/answer.vitest.ts -t "answers again once the resume is quarantined and queues a fresh resume"
TEST_EXIT=$?
SKILLED_BOTS_STATE_ROOT="$W/state" pnpm exec vitest run tests/answer.vitest.ts -t "answers as a duplicate once the fresh resume has finished"
FINISH_EXIT=$?
echo "finish exit=$FINISH_EXIT"
set -e
echo "exit=$TEST_EXIT"
rm -rf "$W"
```

### Expected

- Vitest reports `answers again once the resume is quarantined and queues a fresh resume` as passed.
- Vitest reports `answers as a duplicate once the fresh resume has finished` as passed: once the requeued resume finishes, the quarantine folder holds no copy of it, the inbox is empty and a later answer reads as a duplicate rather than dispatching it again. The block prints `finish exit=0`.
- The test confirms the requeued id equals the original id, the inbox has one copy and quarantine still contains that id.
- The block prints `exit=0`.

### Evidence

Keep the focused test result and the block's exit line.

### Pass / Fail

- **Pass**: the named test passes and the command exits 0.
- **Fail**: the test fails, a request id or folder result differs or the command exits non-zero.
- **Skip**: only when Node, pnpm or the runtime package dependencies are unavailable.

### Failure Triage

1. `No test files found`: run from the runtime package folder and check the test file path.
2. The item reports duplicate before a fresh inbox copy exists: inspect resume presence checks in `runtime/lib/answer.ts` and the queue fixture in `runtime/tests/answer.vitest.ts`.

---

## 4. SOURCE FILES

### Playbook Sources

| File | Role |
|---|---|
| [manual-testing-playbook.md](../manual-testing-playbook.md) | Scenario index |
| `manual-run/quarantined-resume-requeued.md` | Focused execution contract |

### Implementation And Test Anchors

| File | Role |
|---|---|
| `.skilled/skills/system-skilled-bots/runtime/lib/answer.ts` | Checks for a live resume before deciding an answer is a duplicate |
| `.skilled/skills/system-skilled-bots/runtime/tests/answer.vitest.ts` | Simulates quarantine and asserts a same-id requeue |
| [needs-you-answer.md](../../feature-catalog/operator-loop/needs-you-answer.md) | Needs-you answer catalog entry |

---

## 5. SOURCE METADATA

- Group: Manual Run
- Playbook ID: BOT-197
- Canonical root source: `manual-testing-playbook.md`
- Feature file path: `manual-run/quarantined-resume-requeued.md`
