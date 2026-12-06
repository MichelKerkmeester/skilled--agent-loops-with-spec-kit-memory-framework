---
title: "ASD-030 -- Memory and history search from the CLI"
description: "This scenario validates the read-only CLI memory and history lanes for `ASD-030`: `aside memory search` and `aside history search` each return a result whose count is recorded while every returned value stays out of the report."
version: 1.0.1.0
---

# ASD-030 -- Memory and history search from the CLI

This document captures the realistic user-testing contract, current behavior, execution flow, source anchors and metadata for `ASD-030`.

---

## 1. OVERVIEW

This scenario runs one `aside memory search --json` and one `aside history search` and records only the result counts. On 2.26.1206.512 with Context Awareness off, the memory search exited 0 and the counter printed 5. The history search exited 1 with no output line and one error on stderr: `Error: Context Awareness is disabled — stored history is not readable.` A history search with Context Awareness on is not yet run on 2.26.1206.512.

### Why This Matters

Memory and history hold the user's own context, so a search is the first step before asking the user a question they already answered. The same data is personal. This scenario proves the commands answer without letting one returned value reach a file in the repository or a report.

---

## 2. SCENARIO CONTRACT

Operators run the exact prompt and command sequence for `ASD-030` and confirm the expected signals without contradictory evidence.

- Objective: Run one memory search and one history search with a neutral query and record the count of each result.
- Real user request: `"What did I look at last week about the invoice portal?"`
- Prompt: `Search my Aside memory and browsing history for the invoice portal and report how many results came back.`
- Expected execution process: two read-only commands. Each pipes its output into a counter, so no value is printed.
- Expected signals: the memory search exits 0 and prints a number. The history search exits 0 and prints a number while Context Awareness is on. While it is off, it exits 1 with a count of 0 and the Context Awareness error on stderr, and that is the expected result.
- Desired user-visible outcome: Two counts and the statement whether Context Awareness is on. No memory text, no history entry and no path appears.
- Pass/fail: PASS when the memory search exits 0 with a count and the history search either exits 0 with a count or exits 1 with the Context Awareness error. FAIL on any other non-zero exit, or when any returned value reaches the transcript.

---

## 3. TEST EXECUTION

### Prompt

- Prompt: `Search my Aside memory and browsing history for the invoice portal and report how many results came back.`

### Commands

1. `bash: aside --version 2>&1`
2. `bash: aside memory search "invoice portal" --json -n 5 2>/dev/null | jq 'if type == "array" then length else (.results // []) | length end'; echo "exit=${PIPESTATUS[0]}"`
3. `bash: aside history search "invoice portal" -n 5 2>history.err | wc -l; echo "exit=${PIPESTATUS[0]}"`, with `history.err` in a scratch folder outside the repository
4. When step 3 reports `exit=1`, read `history.err`. It holds an error message and no history entry.

### Expected

- Step 1 prints a 2.x build.
- Step 2 prints a number from 0 to 5 and `exit=0`. On 2.26.1206.512 the JSON is an array, and each item carries the keys `chunkId`, `date`, `excerpt`, `headings`, `line`, `lineEnd`, `path`, `relevance`, `score` and `title`. The counter still accepts an object with `results`, for a build that wraps the array.
- Step 3 prints a line count. History returns results only while Context Awareness is on in the Aside app. While it is off, the count is 0, the exit code is 1 and stderr names Context Awareness.

### Evidence

The two counts, the exit codes and whether Context Awareness is on. Never paste a result value, a memory path or a history entry.

### Pass / Fail

- **Pass**: the memory search exits 0 with a count, the history search exits 0 with a count or exits 1 with the Context Awareness error, and no returned value is in the transcript.
- **Fail**: any other non-zero exit, or a returned value in the transcript.

### Failure Triage

1. `unknown command 'memory'` or `'history'`: the build is the 1.26 line. That is CLI_OUTDATED.
2. The `jq` filter errors: the JSON shape differs from both forms the counter accepts. Record the top-level key names only, then adjust the counter.
3. A history count of 0 with exit 1: stderr reads `Context Awareness is disabled`. Report that it is off. Turning it on is the user's choice and is never done by a task.
4. A signed-out error: run ASD-003.
5. Never rerun a command without its counter to see why it failed. Read the exit code and stderr instead.

---

## 4. SOURCE FILES

### Playbook Sources

| File | Role |
|---|---|
| `manual-testing-playbook.md` | Root directory page and scenario summary |

### Implementation And Test Anchors

| File | Role |
|---|---|
| `.skilled/skills/mcp-browser-use/mcp-aside-devtools/feature-catalog/memory/memory-and-history.md` | The memory and history capability, its boundary rules and its evidence status |
| `.skilled/skills/mcp-browser-use/mcp-aside-devtools/references/aside-cli-reference.md` | The `aside memory` and `aside history` groups |
| `.skilled/skills/mcp-browser-use/mcp-aside-devtools/references/mcp-wiring.md` | The memory MCP mode that serves the same data |

---

## 5. SOURCE METADATA

- Group: CLI LIFECYCLE
- Playbook ID: ASD-030
- Canonical root source: `manual-testing-playbook.md`
- Feature file path: `cli-lifecycle/memory-history-search.md`
