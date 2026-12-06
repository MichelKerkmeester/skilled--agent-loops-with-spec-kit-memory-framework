---
title: "ASD-024 -- Four-tool default inventory"
description: "This scenario validates the default MCP tool inventory for `ASD-024` against the recorded four-tool result, so any missing name is reported as version drift with a fresh fixture."
version: 1.0.0.0
---

# ASD-024 -- Four-tool default inventory

This document captures the realistic user-testing contract, current behavior, execution flow, source anchors and metadata for `ASD-024`.

---

## 1. OVERVIEW

This scenario runs the read-only MCP probe twice, once through the doctor and once through the handshake example, and compares the discovered names against the recorded default inventory. The recorded names are `exec`, `repl`, `browser_profiles` and `memory_search`. A direct stdio `initialize` and `tools/list` probe recorded this inventory on 2.26.1206.512 on 2026-12-06. The fixture is `references/discovery-fixture-2026-12-06.json`.

### Why This Matters

The server advertises `tools.listChanged: true` and Aside ships weekly, so any fixed tool list goes stale. On the 1.26 line the default server listed one tool, `repl`, and `title` was a required input. On 2.x it lists four tools and `repl` requires only `code`. A workflow composed against one inventory breaks against another. This scenario makes the difference visible before a workflow depends on a name that the installed build no longer serves.

---

## 2. SCENARIO CONTRACT

Operators run the exact prompt and command sequence for `ASD-024` and confirm the expected signals without contradictory evidence.

- Objective: Verify the default `aside mcp` server lists `exec`, `repl`, `browser_profiles` and `memory_search`, with `repl` requiring only `code`, and that a missing name is recorded as version drift with a fresh fixture.
- Real user request: `"Which tools does the Aside MCP server on this machine expose right now?"`
- Prompt: `Confirm the default aside mcp server lists exec, repl, browser_profiles and memory_search, and record any drift as a new fixture.`
- Expected execution process: doctor run, stdio probe run, name-by-name comparison with the recorded fixture.
- Expected signals: doctor reports all four names found. Probe prints PASS and saves a fixture. `repl` lists `code` as its only required input.
- Desired user-visible outcome: The four discovered names with their required inputs, the fixture path and a drift verdict.
- Pass/fail: PASS if all four names appear and the probe saved a fixture. FAIL if a name is missing and no new fixture was saved.

---

## 3. TEST EXECUTION

### Prompt

- Prompt: `Confirm the default aside mcp server lists exec, repl, browser_profiles and memory_search, and record any drift as a new fixture.`

### Commands

1. `bash: bash .skilled/skills/mcp-browser-use/mcp-aside-devtools/scripts/doctor.sh`
2. `bash: bash .skilled/skills/mcp-browser-use/mcp-aside-devtools/examples/mcp-handshake-probe.sh /tmp/aside-mcp-fixtures`
3. Inspect the discovered tools block in the probe output (the probe prints names and required inputs when `jq` is present).

### Expected

- Step 1: doctor prints `Discovered tool:` for `exec`, `repl`, `browser_profiles` and `memory_search`, with no `Tool inventory differs` warning
- Step 2: probe exits 0, prints `PASS` and names the saved `handshake-*.jsonl` fixture
- Step 3: the four names match `references/discovery-fixture-2026-12-06.json`, and `repl` requires only `code`

### Evidence

The doctor output, the probe output and the saved `handshake-*.jsonl` fixture path. The drift verdict, either `matches the recorded inventory` or `drift: <name> missing`. Report tool names and required inputs only. Do not paste memory or history values into the report.

### Pass / Fail

- **Pass**: all four names discovered AND the probe saved a fixture AND `repl` requires only `code`.
- **Fail**: a name is missing (`MCP_TOOLS_DRIFT` in triage below) or the probe saved no fixture.

### Failure Triage

1. `MCP_TOOLS_DRIFT`: a missing name means the installed build differs from the recorded one. Save the new `handshake-*.jsonl` fixture with its date and build, then re-check every workflow that names a tool before its next call.
2. No `tools/list` response at all: treat it as `MCP_HANDSHAKE_FAILED` and clear the handshake scenario `ASD-008` first. Read stderr to tell a dead stdio child from an unavailable daemon.
3. `repl` lists `title` or any other input as required: that is drift too. Record the required list in the new fixture before a call is composed against it.

---

## 4. SOURCE FILES

### Playbook Sources

| File | Role |
|---|---|
| `manual-testing-playbook.md` | Root directory page and scenario summary |

### Implementation And Test Anchors

| File | Role |
|---|---|
| `.skilled/skills/mcp-browser-use/mcp-aside-devtools/references/mcp-wiring.md` | Recorded four-tool inventory, `repl` input policy and the rediscovery mandate |
| `.skilled/skills/mcp-browser-use/mcp-aside-devtools/references/discovery-fixture-2026-12-06.json` | Recorded fixture the discovered names are compared with |
| `.skilled/skills/mcp-browser-use/mcp-aside-devtools/scripts/doctor.sh` | Read-only probe that checks all four names |
| `.skilled/skills/mcp-browser-use/mcp-aside-devtools/examples/mcp-handshake-probe.sh` | Stdio probe that prints and saves the inventory |

---

## 5. SOURCE METADATA

- Group: MCP TRANSPORT
- Playbook ID: ASD-024
- Canonical root source: `manual-testing-playbook.md`
- Feature file path: `mcp-transport/four-tool-inventory.md`
