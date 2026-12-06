---
title: "ASD-004 -- Direct natural-language task"
description: "This scenario validates the agent-task lane for `ASD-004`. It focuses on running a read-only natural-language task and judging the user-visible outcome, with pauses treated as human gates."
version: 1.0.2.0
---

# ASD-004 -- Direct natural-language task

This document captures the realistic user-testing contract, current behavior, execution flow, source anchors, and metadata for `ASD-004`.

---

## 1. OVERVIEW

This scenario runs the primary Aside surface, the `aside exec` agent task, on a harmless read-only goal. It judges the outcome and not just the exit code. A clean exit with a wrong or empty summary is still a failure.

Status: Not yet run on 2.26.1206.512. The `exec` lane rests on the installed help and on Aside's developer docs so far.

### Why This Matters

The agent-task lane is the packet's headline capability and the one lane where success cannot be reduced to exit codes: a clean exit with a wrong or empty answer is a failure. It is also where the human-gate model (approvals, MFA, CAPTCHA) first shows up in practice. The caller passes `--agent other` and `--title "<short task name>"` so the user can see which agent is using their browser and why.

---

## 2. SCENARIO CONTRACT

Operators run the exact prompt and command sequence for `ASD-004` and confirm the expected signals without contradictory evidence.

- Objective: Verify `aside exec --agent other --title "example.com summary" "Open https://example.com and summarize the page"` returns and the output plausibly summarizes the page. Document any pause as a human boundary.
- Real user request: `"Have the browser agent open example.com and tell me what's on it."`
- Prompt: `Run a read-only Aside agent task summarizing https://example.com and judge the outcome.`
- Expected execution process: preflight (ASD-001/003 assumed), single task run, outcome judgment.
- Expected signals: the run returns. The output references the page's real content. A pause is documented and not retried.
- Desired user-visible outcome: The summary plus a verdict on whether it matches the real page.
- Pass/fail: PASS if the run returns and the summary matches the page. FAIL on an error or on an outcome that does not answer the goal.
- Verification status: Not yet run on 2.26.1206.512.

---

## 3. TEST EXECUTION

### Prompt

- Prompt: `Run a read-only Aside agent task summarizing https://example.com and judge the outcome.`

### Commands

1. Precondition: ASD-001 (binary) and ASD-003 (account) passed. `aside --version` prints a 2.x build.
2. `bash: aside exec --agent other --title "example.com summary" "Open https://example.com and summarize the page" 2>&1`
3. Judge the output against the page's known content (the example.com placeholder text).

### Expected

- Step 2: returns with exit 0. The answer is on stdout and the session id is on stderr.
- Step 3: the summary reflects the page's real content.

### Evidence

Full task transcript with stderr included, the summary text and the judgment rationale. Record the session id from stderr. Redact anything account-identifying beyond the account id.

### Pass / Fail

- **Pass**: run returns AND the summary matches the page.
- **Fail**: an errored run, empty output or a summary of the wrong page.

### Failure Triage

1. Pause on approval/MFA/CAPTCHA: not a failure. Detect it with `aside session inspect <id>`, which shows the task waiting. Document the human gate, act in the Aside app if authorized and record the resume behavior. Continue the task with `aside session resume <id> "<prompt>"`.
2. Signed-out failure of built-in models: cross-reference ASD-003. Aside's own models fail closed until the user signs in again and API-key providers keep working. Recover with `aside account use <id>` or `--account <id>` on the next run, then re-run once.
3. Exit 1 after `--timeout`, or an `outcome: timed_out` in `--json` output: the timeout stopped the CLI and the session still runs. Run `aside session inspect <id>` first, then wait, stop it with `aside session stop <id>` or continue it with `aside session resume <id> "<prompt>"`. Never start the same task again first.
4. `This task is not bound to a browser profile.` is a binding failure, not an auth failure. List profiles with `aside host profiles`, pass one with `--profile <id>` and retry once. If it persists, surface the error verbatim and escalate.

---

## 4. SOURCE FILES

### Playbook Sources

| File | Role |
|---|---|
| `manual-testing-playbook.md` | Root directory page and scenario summary |

### Implementation And Test Anchors

| File | Role |
|---|---|
| `.skilled/skills/mcp-browser-use/mcp-aside-devtools/examples/agent-task-session.sh` | Scripted equivalent of this lane |

---

## 5. SOURCE METADATA

- Group: AGENT TASK
- Playbook ID: ASD-004
- Canonical root source: `manual-testing-playbook.md`
- Feature file path: `agent-task/direct-task.md`
