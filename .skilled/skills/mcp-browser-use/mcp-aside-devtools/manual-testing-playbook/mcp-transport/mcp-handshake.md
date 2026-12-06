---
title: "ASD-008 -- MCP stdio handshake"
description: "This scenario validates the MCP transport for `ASD-008`. It focuses on completing a JSON-RPC initialize against a spawned `aside mcp` process, confirming the four default tools are listed, and closing the process cleanly."
version: 1.0.3.0
---

# ASD-008 -- MCP stdio handshake

This document captures the realistic user-testing contract, current behavior, execution flow, source anchors, and metadata for `ASD-008`.

---

## 1. OVERVIEW

This scenario spawns `aside mcp`, completes the `initialize` handshake over stdio, lists the default tools, and confirms the process closes without leaks.

### Why This Matters

The stdio handshake is the entire transport contract. There is no URL, no port and no credential. The client spawns a child that inherits the signed-in CLI context. The handshake is also where a dead child and an unavailable daemon first become distinguishable, because stderr carries the difference. That difference drives two different recovery paths. A direct stdio `initialize` and `tools/list` probe recorded the handshake on 2.26.1206.512 on 2026-12-06. It returned protocol `2024-11-05`, `serverInfo` name `aside`, and `capabilities.tools.listChanged` true.

---

## 2. SCENARIO CONTRACT

Operators run the exact prompt and command sequence for `ASD-008` and confirm the expected signals without contradictory evidence.

- Objective: Verify `initialize` returns a `protocolVersion`, a `serverInfo.name` of `aside` and `tools.listChanged: true`, that `tools/list` lists the four default tools, and that no `aside mcp` process survives the probe.
- Real user request: `"Is the Aside MCP server actually reachable on this machine?"`
- Prompt: `Complete an MCP initialize handshake against aside mcp over stdio and confirm clean shutdown.`
- Expected execution process: probe script run, response inspection, inventory comparison against the recorded four default tools, leak check.
- Expected signals: protocol version returned. `serverInfo` names `aside`. `tools.listChanged` is true. All four default tools are listed. No process leaks.
- Desired user-visible outcome: The handshake summary with the protocol version, the server version and the four discovered tool names, with a PASS verdict.
- Pass/fail: PASS if every signal above holds. FAIL on no response, a missing tool name or a leaked process.

---

## 3. TEST EXECUTION

### Prompt

- Prompt: `Complete an MCP initialize handshake against aside mcp over stdio and confirm clean shutdown.`

### Commands

1. `bash: bash .skilled/skills/mcp-browser-use/mcp-aside-devtools/examples/mcp-handshake-probe.sh /tmp/aside-mcp-fixtures`
2. `bash: pgrep -f "aside mcp" || echo "no leaked process"`

### Expected

- Step 1: exits 0 and prints a `PASS` line. The recorded response is `protocolVersion` `2024-11-05`, `serverInfo` name `aside` and `capabilities.tools.listChanged` true. The `PASS` line names `exec`, `repl`, `browser_profiles` and `memory_search`.
- Step 2: no leaked process

### Evidence

The saved fixture file (`handshake-*.jsonl`), the probe's stdout, and the leak-check output. A protocol version differing from `2024-11-05` is a version-drift finding, not a failure. A missing tool name prints a `NOTE` line instead of `PASS` and is also version drift. Report protocol fields, tool names and the fixture path only.

### Pass / Fail

- **Pass**: initialize responded AND serverInfo names `aside` AND all four default tools listed AND no leaked process.
- **Fail**: no response (triage below), a missing tool name with no new fixture saved, or a leaked process.

### Failure Triage

1. No response with stderr mentioning daemon or browser unavailability: classify `DAEMON_UNAVAILABLE`. Respawning will not help. Check the Aside app is running and escalate.
2. No response with a silently exited child: classify `MCP_HANDSHAKE_FAILED` on a dead stdio child. Verify `aside mcp --help` works, respawn once, then escalate with both stderr captures.
3. `tools/list` returns a set other than the four recorded names: classify `MCP_TOOLS_DRIFT`. Save the new fixture with its date and build, then re-check every workflow that names a tool.

---

## 4. SOURCE FILES

### Playbook Sources

| File | Role |
|---|---|
| `manual-testing-playbook.md` | Root directory page and scenario summary |

### Implementation And Test Anchors

| File | Role |
|---|---|
| `.skilled/skills/mcp-browser-use/mcp-aside-devtools/examples/mcp-handshake-probe.sh` | Probe implementation |
| `.skilled/skills/mcp-browser-use/mcp-aside-devtools/references/mcp-wiring.md` | Handshake contract and fixture policy |
| `.skilled/skills/mcp-browser-use/mcp-aside-devtools/references/aside-2-0-research-2026-12-06.md` | Probe record behind the recorded handshake |

---

## 5. SOURCE METADATA

- Group: MCP TRANSPORT
- Playbook ID: ASD-008
- Canonical root source: `manual-testing-playbook.md`
- Feature file path: `mcp-transport/mcp-handshake.md`
