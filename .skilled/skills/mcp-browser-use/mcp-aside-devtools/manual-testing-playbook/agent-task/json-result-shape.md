---
title: "ASD-023 -- JSON result shape"
description: "This scenario validates the `--json` result shape for `ASD-023`. It focuses on the fields each run lane prints and on keeping the recorded `repl` shape apart from the documented `exec` shape."
version: 1.0.0.0
---

# ASD-023 -- JSON result shape

This document captures the realistic user-testing contract, current behavior, execution flow, source anchors and metadata for `ASD-023`.

---

## 1. OVERVIEW

This scenario reads the `--json` result of one `aside exec` call and one `aside repl` call and checks the fields of each. The `aside repl --json` shape is recorded for build 2.26.1206.512 in the research record. It printed a `run` object with `content`, `error` and `elapsedMs`. The `aside exec --json` shape comes from Aside's developer docs. Not yet run on 2.26.1206.512.

### Why This Matters

The `--json` output is what a calling agent parses. Each lane prints a different object, so a caller that assumes one shape reads the wrong keys. A field that moves breaks the caller without breaking the run.

---

## 2. SCENARIO CONTRACT

Operators run the exact prompt and command sequence for `ASD-023` and confirm the expected signals without contradictory evidence.

- Objective: Verify `aside exec --json` prints one object with `session.id`, `outcome`, `answer` and `error`, with `outcome` one of `completed`, `failed` or `timed_out`. Verify `aside repl --json` prints a `run` object with `content`, `error` and `elapsedMs`.
- Real user request: `"Before I wire this into the agent, what exactly does the JSON output look like?"`
- Prompt: `Capture one aside exec --json result and one aside repl --json result, then report the fields each object holds.`
- Expected execution process: precondition, exec call, repl call, field comparison against the result contract.
- Expected signals: one parseable JSON object per call. The exec object holds `session.id`, `outcome`, `answer` and `error`. The repl object holds `content`, `error` and `elapsedMs`.
- Desired user-visible outcome: The field list for each lane, and a statement on whether each shape matches the reference.
- Pass/fail: PASS if both calls printed one parseable JSON object and every documented field is reported. FAIL if a call printed no JSON, or a documented field is missing with no explanation.

---

## 3. TEST EXECUTION

### Prompt

- Prompt: `Capture one aside exec --json result and one aside repl --json result, then report the fields each object holds.`

### Commands

1. Precondition: ASD-001 (binary) and ASD-003 (account) passed.
2. `bash: aside exec --agent other --title "example.com page title" --json "Open https://example.com and report the page title" 2>&1`
3. `bash: aside repl --agent other --title "repl json shape" --json "console.log(1+1)" 2>&1`
4. Read the keys of each object and compare them with the result contract.

### Expected

- Step 2: prints one JSON object with `session.id`, `outcome`, `answer` and `error`. Not yet run on 2.26.1206.512.
- Step 3: prints a `run` object with `content`, `error` and `elapsedMs`. This shape is recorded for build 2.26.1206.512.
- Step 4: every documented key is present, or its absence is named.

### Evidence

The key names of both objects, the value of `outcome`, the value of `elapsedMs` and the output of `aside --version`. Record key names and field values only. Do not copy cookie, memory or history values into the report.

### Pass / Fail

- **Pass**: both calls printed one parseable JSON object AND every documented field is reported or its absence is named.
- **Fail**: a call printed no JSON, or a documented field is missing with no explanation.

### Failure Triage

1. A documented key is missing: record the keys that did come back with the build id. A shape that differs between builds is a finding, not a bad test.
2. `outcome` reads `timed_out`: `--timeout` stopped the wait and the session may still run. Run `aside session inspect <id>` before any retry.
3. `aside repl --json` exits 1: the code threw. Read `error` in the `run` object for the reason.
4. Only part of the output parses: split the two streams and read stdout on its own. The reference puts only the answer on stdout.

---

## 4. SOURCE FILES

### Playbook Sources

| File | Role |
|---|---|
| `manual-testing-playbook.md` | Root directory page and scenario summary |

### Implementation And Test Anchors

| File | Role |
|---|---|
| `.skilled/skills/mcp-browser-use/mcp-aside-devtools/references/aside-cli-reference.md` | Result contract for `--json`, the exit code table and the `--timeout` rule |
| `.skilled/skills/mcp-browser-use/mcp-aside-devtools/references/aside-2-0-research-2026-12-06.md` | Section 3 records the `repl --json` shape and section 4 lists the `exec` shape as read and not run |

---

## 5. SOURCE METADATA

- Group: AGENT TASK
- Playbook ID: ASD-023
- Canonical root source: `manual-testing-playbook.md`
- Feature file path: `agent-task/json-result-shape.md`
