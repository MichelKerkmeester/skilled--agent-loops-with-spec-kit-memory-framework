---
title: "ASD-009 -- tools/list runtime discovery"
description: "This scenario validates runtime tool discovery for `ASD-009`. It focuses on capturing the tools/list inventory as a fixture and reporting drift from the four-tool inventory recorded on build 2.26.1206.512."
version: 1.0.2.0
---

# ASD-009 -- tools/list runtime discovery

This document captures the realistic user-testing contract, current behavior, execution flow, source anchors, and metadata for `ASD-009`.

---

## 1. OVERVIEW

This scenario runs `tools/list` against a spawned `aside mcp` process, saves the inventory as a fixture and compares it against the inventory recorded on build 2.26.1206.512 on 2026-12-06. That record holds four default tools: `exec`, `repl`, `browser_profiles` and `memory_search`. `repl` requires only `code`.

### Why This Matters

The server advertises `tools.listChanged: true`, so any hardcoded tool list becomes a defect after the next release. The packet's hardest rule is discover, never assume. Discovery carries that rule only when it is a tested and repeatable operation that saves a fixture for each installed build.

---

## 2. SCENARIO CONTRACT

Operators run the exact prompt and command sequence for `ASD-009` and confirm the expected signals without contradictory evidence.

- Objective: Verify `tools/list` returns a tools array, the fixture is saved, and every recorded default tool is found or its absence is reported. Inventory drift is a finding, not a failure.
- Real user request: `"What can the Aside MCP server on this machine actually do, right now?"`
- Prompt: `Discover the Aside MCP tool inventory at runtime, save it as a fixture and compare against the recorded four-tool result.`
- Expected execution process: probe run, fixture save, drift comparison.
- Expected signals: non-empty tools array. Fixture file on disk. Explicit drift statement that names any missing or extra tool.
- Desired user-visible outcome: The discovered tool names and required inputs, the fixture path and the drift verdict.
- Pass/fail: PASS if discovery ran and the fixture saved, regardless of drift. FAIL if tools/list returned nothing or the fixture was not persisted.

---

## 3. TEST EXECUTION

### Prompt

- Prompt: `Discover the Aside MCP tool inventory at runtime, save it as a fixture and compare against the recorded four-tool result.`

### Commands

1. `bash: bash .skilled/skills/mcp-browser-use/mcp-aside-devtools/examples/mcp-handshake-probe.sh /tmp/aside-mcp-fixtures`
2. `bash: ls /tmp/aside-mcp-fixtures/handshake-*.jsonl`
3. Inspect the tools array (the probe prints names and required inputs when `jq` is present).

### Expected

- Step 1: probe exits 0 and reports the discovered tools.
- Step 2: fixture file exists.
- Step 3: recorded on build 2.26.1206.512 on 2026-12-06: four default tools `exec`, `repl`, `browser_profiles` and `memory_search`, with `repl` requiring only `code`. The probe prints a `PASS` line when those four are present and a `NOTE` line naming each one that is missing.

### Evidence

Fixture path and contents. The explicit drift statement, which reads either `matches recorded inventory` or `drift: <details>`.

### Pass / Fail

- **Pass**: tools array returned AND fixture saved AND drift explicitly stated.
- **Fail**: empty tools array (MCP_TOOLS_EMPTY, triage below) or no fixture.

### Failure Triage

1. MCP_TOOLS_EMPTY: confirm the handshake (ASD-008) passed in the same run. If it did, treat this as version drift large enough to re-baseline `references/mcp-wiring.md` section 3 before any invocation.
2. A recorded tool is missing or an extra tool appears: record each name and its schema in the fixture. Do not invoke a tool whose contract has not been reviewed.
3. The `repl` required inputs differ from `code` alone: record the new schema in the fixture and keep the drift statement. The same rediscovery rule covers the input side.

---

## 4. SOURCE FILES

### Playbook Sources

| File | Role |
|---|---|
| `manual-testing-playbook.md` | Root directory page and scenario summary |

### Implementation And Test Anchors

| File | Role |
|---|---|
| `.skilled/skills/mcp-browser-use/mcp-aside-devtools/references/mcp-wiring.md` | Recorded tool inventory per mode and the rediscovery mandate |
| `.skilled/skills/mcp-browser-use/mcp-aside-devtools/references/discovery-fixture-2026-12-06.json` | Recorded tools/list inventory for build 2.26.1206.512 |
| `.skilled/skills/mcp-browser-use/mcp-aside-devtools/references/aside-2-0-research-2026-12-06.md` | Probe log behind the recorded inventory |
| `.skilled/skills/mcp-browser-use/mcp-aside-devtools/examples/mcp-handshake-probe.sh` | Stdio probe that captures the fixture and prints the drift verdict |

---

## 5. SOURCE METADATA

- Group: MCP TRANSPORT
- Playbook ID: ASD-009
- Canonical root source: `manual-testing-playbook.md`
- Feature file path: `mcp-transport/tools-list-discovery.md`
