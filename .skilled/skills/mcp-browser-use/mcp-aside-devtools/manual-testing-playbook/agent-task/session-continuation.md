---
title: "ASD-005 -- Session continuation"
description: "This scenario validates agent-task continuation for `ASD-005`. It focuses on continuing a prior task with `aside session resume <id>` and confirming prior context is actually used."
version: 1.0.3.0
---

# ASD-005 -- Session continuation

This document captures the realistic user-testing contract, current behavior, execution flow, source anchors, and metadata for `ASD-005`.

---

## 1. OVERVIEW

This scenario continues a prior agent task with `aside session resume <id> "<follow-up>"` and verifies the continuation demonstrably uses prior-task context. The first run prints the session id on stderr. `aside session list` lists the sessions the CLI can resume, including unsaved ones. The older global session flag is gone in 2.x. Not yet run on 2.26.1206.512.

### Why This Matters

`aside session resume` is the agent-task continuation contract. It persists across CLI invocations and it is strictly NOT an MCP browser selector. Proving real context reuse also proves the session id can be obtained from either documented source, the run's stderr or `aside session list`.

---

## 2. SCENARIO CONTRACT

Operators run the exact prompt and command sequence for `ASD-005` and confirm the expected signals without contradictory evidence.

- Objective: Capture the session id from a seed task's stderr or from `aside session list`, then continue that task with a follow-up that only makes sense with prior context and verify the response uses that context.
- Real user request: `"Pick up where the last browser task left off and answer a follow-up."`
- Prompt: `Continue the prior Aside task by session id with a context-dependent follow-up and verify prior context is used.`
- Expected execution process: preflight, seed task, session id capture, continuation with `aside session resume <id> "<follow-up>"`, inspect, context judgment.
- Expected signals: one id captured with its source named, the continuation returns, the follow-up answer references prior-run content it was never re-told.
- Desired user-visible outcome: The follow-up answer plus the judgment that it required prior context.
- Pass/fail: PASS if the continuation demonstrably reuses context. FAIL if it starts cold or errors on a valid id. SKIP with the blocker `session id unavailable` when neither the seed run's stderr nor `aside session list` shows a new session id, and record where it was looked for.

---

## 3. TEST EXECUTION

Not yet run on 2.26.1206.512.

### Prompt

- Prompt: `Continue the prior Aside task by session id with a context-dependent follow-up and verify prior context is used.`

### Commands

1. Precondition: ASD-001 (binary present) and ASD-003 (account selected) passed.
2. Seed: `bash: aside exec --agent other --title "ASD-005 seed" "Open https://example.com and note the exact page title" 2>&1 | tee <scratch>/asd005-seed.txt`
3. Read the session id from the stderr lines in `<scratch>/asd005-seed.txt`. If no id appears there, run `bash: aside session list 2>&1` and take the id of the session the seed just created. Record which of the two sources gave the id.
4. `bash: aside session resume <id> "What was the exact page title you noted?" 2>&1 | tee <scratch>/asd005-resume.txt`
5. `bash: aside session inspect <id> 2>&1` to confirm the status and the latest answer belong to that session.
6. Judge whether the follow-up answer used the seed's context.

### Expected

- Step 2: the seed task returns and states the page title it read.
- Step 3: exactly one id is captured, and its source is named.
- Step 4: the continuation returns.
- Step 5: the inspected session carries the seed id and shows the follow-up answer.
- Step 6: the answer repeats the title without re-navigating from scratch, or otherwise shows prior-task awareness.

### Evidence

Both transcripts, the session id with its source, the inspect output, and the context-reuse judgment.

### Pass / Fail

- **Pass**: the continuation returns AND demonstrates prior context.
- **Fail**: a cold-start answer, or an error on a valid id.
- **SKIP**: no session id in the seed run's stderr and none from `aside session list`. Document exactly where it was looked for.

### Failure Triage

1. Unknown or invalid session id: take the id verbatim from the seed run's stderr or from `aside session list`, then confirm that `aside session list` shows it. Cross-check the active account (ASD-003) before treating the session as lost.
2. Step 3 yields no id or several: another task ran in the same window. Rerun steps 2 and 3 with nothing else running.
3. Continuation behaves cold: record it. With save-sessions off, a CLI session is deleted after 15 minutes idle, so resume promptly. That 15-minute deletion comes from Aside's docs and was not timed here.
4. `--timeout` passed during the seed: the session keeps running. Run `aside session inspect <id>`, then wait, queue the follow-up with `aside session queue <id> "<follow-up>"` or stop the task with `aside session stop <id>`. Start a new task only after that.

---

## 4. SOURCE FILES

### Playbook Sources

| File | Role |
|---|---|
| `manual-testing-playbook.md` | Root directory page and scenario summary |

### Implementation And Test Anchors

| File | Role |
|---|---|
| `.skilled/skills/mcp-browser-use/mcp-aside-devtools/references/session-management.md` | State layers, the `aside session` commands and session persistence |

---

## 5. SOURCE METADATA

- Group: AGENT TASK
- Playbook ID: ASD-005
- Canonical root source: `manual-testing-playbook.md`
- Feature file path: `agent-task/session-continuation.md`
