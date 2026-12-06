---
title: "ASD-025 -- Memory-mode discovery"
description: "This scenario validates memory-mode tool discovery for `ASD-025`. It focuses on the read-only inventory that `aside mcp --memory` advertises and on keeping memory and history content out of the evidence."
version: 1.0.0.0
---

# ASD-025 -- Memory-mode discovery

This document captures the realistic user-testing contract, current behavior, execution flow, source anchors and metadata for `ASD-025`.

---

## 1. OVERVIEW

This scenario spawns `aside mcp --memory`, sends `initialize` and `tools/list`, and compares the advertised names against the recorded memory-mode inventory. The recorded names are `memory_search`, `memory_read`, `history_search` and `history_read`. Neither `repl` nor `exec` belongs to this mode. A direct stdio `initialize` and `tools/list` probe recorded this inventory on 2.26.1206.512 on 2026-12-06. The fixture is `references/discovery-fixture-2026-12-06.json`. The tester calls no tool in this scenario. No memory value and no history value reaches the evidence.

### Why This Matters

Memory mode is the read-only surface for the user's memory and browsing history. It serves no browser control, so a `repl` name or an `exec` name here means the wrong server answered. A workflow that starts this mode for a search breaks at its first tool call when the inventory has moved underneath it. This mode also lets a tester read the tool surface without starting an agent task. The history tools return results only while Context Awareness is on in the Aside app. That setting is checked elsewhere. This scenario reads the inventory and stops, which keeps the user's own memory and history out of the report.

---

## 2. SCENARIO CONTRACT

Operators run the exact prompt and command sequence for `ASD-025` and confirm the expected signals without contradictory evidence.

- Objective: Verify that `aside mcp --memory` lists `memory_search`, `memory_read`, `history_search` and `history_read`, that `repl` and `exec` are absent, and that the saved output holds no memory or history content.
- Real user request: `"Can the read-only Aside MCP server see my memory and history without touching my browser?"`
- Prompt: `Spawn aside mcp --memory, send initialize and tools/list, and confirm the four memory and history tools are listed with no repl or exec.`
- Expected execution process: build check, one stdio spawn of the memory server, initialize, tools/list, name-by-name comparison with the recorded fixture.
- Expected signals: an `initialize` response carrying `protocolVersion` and `serverInfo`. A `tools/list` response carrying the four names. No `repl` and no `exec`.
- Desired user-visible outcome: The four names with their required inputs and an explicit statement that the two browser tools are absent.
- Pass/fail: PASS if all four names appear, both browser tools are absent, and the saved file holds no memory or history value. FAIL if a name is missing, a browser tool appears, or the server sent no inventory.

---

## 3. TEST EXECUTION

### Prompt

- Prompt: `Spawn aside mcp --memory, send initialize and tools/list, and confirm the four memory and history tools are listed with no repl or exec.`

### Commands

1. `bash: aside --version`
2. `bash: { printf '%s\n' '{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2024-11-05","capabilities":{},"clientInfo":{"name":"asd-025","version":"1.0.0"}}}' '{"jsonrpc":"2.0","method":"notifications/initialized"}' '{"jsonrpc":"2.0","id":2,"method":"tools/list","params":{}}'; sleep 4; } | aside mcp --memory > /tmp/asd-025-memory.jsonl`
3. `bash: rg -o '"name": ?"[a-z_]+"' /tmp/asd-025-memory.jsonl`

### Expected

- Step 1: prints the installed build. A build other than `2.26.1206.512` needs a fresh fixture before the comparison means anything.
- Step 2: the server answers both requests and exits when stdin closes. No page opens and no tab changes.
- Step 3: prints `memory_search`, `memory_read`, `history_search` and `history_read`, with no other tool name. The server name `aside` from `serverInfo` also matches the pattern and is not a tool. Required inputs on the recorded fixture are `queries` for `memory_search`, `path` for `memory_read`, none for `history_search` and `ids` for `history_read`.

### Evidence

The build string from step 1, the four tool names from step 3 and the required input per tool. The names and the schema are the evidence. Do not copy a memory entry or a history entry into the report. No tool is called in this scenario, so the saved file holds response envelopes only.

### Pass / Fail

- **Pass**: all four names returned AND neither `repl` nor `exec` present AND no memory or history value in the saved file.
- **Fail**: a name is missing (`MCP_TOOLS_DRIFT`, triage below), a browser tool appears (wrong mode, triage below) or the saved file is empty.

### Failure Triage

1. Wrong mode: the process that answered is not the memory server. Re-read the `--memory` flag in step 2, kill any stray `aside mcp` child and rerun. Do not call the browser tool that appeared.
2. `MCP_TOOLS_DRIFT`: compare the saved file with the recorded fixture. A history name that disappears means the installed build moved. Save the file as a new dated fixture and report the drift before a workflow depends on that name.
3. Empty saved file: the server may have exited before it answered. Rerun step 2 and read stderr. `scripts/doctor.sh` probes the default server only, so it cannot confirm this mode.

---

## 4. SOURCE FILES

### Playbook Sources

| File | Role |
|---|---|
| `manual-testing-playbook.md` | Root directory page and scenario summary |
| `feature-catalog/memory/memory-and-history.md` | Feature catalog entry that names this scenario |

### Implementation And Test Anchors

| File | Role |
|---|---|
| `.skilled/skills/mcp-browser-use/mcp-aside-devtools/references/mcp-wiring.md` | Memory-mode launch flags and the recorded memory-mode tool table |
| `.skilled/skills/mcp-browser-use/mcp-aside-devtools/references/discovery-fixture-2026-12-06.json` | Recorded memory-mode inventory used for the comparison |

---

## 5. SOURCE METADATA

- Group: MCP TRANSPORT
- Playbook ID: ASD-025
- Canonical root source: `manual-testing-playbook.md`
- Feature file path: `mcp-transport/memory-mode-discovery.md`
