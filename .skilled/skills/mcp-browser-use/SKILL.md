---
name: mcp-browser-use
description: "Parent hub for three browser modes: Aside, Bladebro and Chrome DevTools. Routes by workflowMode through mode-registry.json."
allowed-tools: [Read, Write, Edit, Bash, Glob, Grep, mcp__code_mode__call_tool_chain]
version: 1.2.0.0
metadata:
  family: mcp
---

<!-- Keywords: mcp-browser-use, mode-registry, hub-router, workflowMode, packetKind, mcp-aside-devtools, mcp-bladebro, mcp-chrome-devtools, aside-repl, aside-session, bladebro, stealth-browser, chrome-devtools, cdp -->

# MCP Browser Use Hub (mcp-browser-use)

One skill, three browser modes, one advisor identity. The hub reads `hub-router.json` to resolve a `workflowMode`. It then delegates through `mode-registry.json`. The hub holds no per-mode logic. Each mode keeps its contract in its own packet.

`mcp-code-mode` is the shared MCP execution substrate for the modes that use Code Mode. It is external infrastructure, not a hub member.

**Version authority.** This file's `version` matches the newest entry under `changelog/`. The hub metadata files carry the same value.

---

## 1. WHEN TO USE

Use this hub for any browser task. Aside is the first choice. A request that names one of the three modes, or work only one mode can do, goes to that mode.

| Mode | Use it for | Packet |
|------|------------|--------|
| **mcp-aside-devtools** | General browser work first: agent tasks on signed-in sites, deterministic REPL runs with captured evidence, session control and read-only memory and history, through Aside | `mcp-aside-devtools/` |
| **mcp-bladebro** | Stealth browsing, agentic branching and attachment to a caller-owned or already-open browser that names no Chrome, through Bladebro. Also the first fallback when Aside is unavailable | `mcp-bladebro/` |
| **mcp-chrome-devtools** | Chrome-only work: raw CDP, Lighthouse, performance traces, HAR export and attaching to the user's own Chrome. Also the last fallback | `mcp-chrome-devtools/` |

### Capability Matrix

Each mode owns a distinct band. A row marked **MCP lane only** runs through Code Mode even when the mode's CLI is installed, because the CLI ships no command for it. Confirm MCP tool names with Code Mode discovery before calling them; this hub freezes no tool count.

| Capability | mcp-aside-devtools | mcp-bladebro | mcp-chrome-devtools |
|------------|--------------------|--------------|---------------------|
| Page model and DOM reads | `snapshot(page)` and the Playwright-style `page` API in `aside repl` | `see` model, content, outline and find | `bdg dom query` / `dom eval`; MCP element tools |
| Actions | `aside exec "<task>"`, deterministic `aside repl` | `act` verbs and `run` plans with branches | `bdg` session, `bdg cdp <Method>`, MCP clicks and forms |
| Console and network | Console lines through `page.console.logs()`. Network through the `request` and `response` page events | `see logs` rings | `bdg console --list`, CDP network methods |
| HAR export | Not offered. A script can write its own JSON from the network events | Not offered | `bdg network har <path>` |
| Raw CDP | Not offered | Not offered | 300+ methods across 53 domains |
| Lighthouse audit | Not offered | Not offered | `lighthouse_audit`, **MCP lane only**; excludes performance |
| Performance trace | Performance API timing only | Not offered | `performance_start_trace` / `performance_stop_trace` / `performance_analyze_insight`, **MCP lane only** |
| Signed-in profile | Signed-in account by default, with a browser profile per run | Attach to, clone or profile the caller's browser | `chrome_devtools_live --autoConnect` |
| Session control, memory and history | `aside session`, `aside memory` and `aside history`. Memory and history are read-only | Not offered | Not offered |
| Stealth | Not offered | Stealth browsing | Not offered |

### When NOT to Use

- A request that names no browser work and no mode. The hub defers, so ask what the reader wants done.
- A quick read or edit with no browser step. Use the relevant skill directly.
- Shared MCP execution infrastructure with no browser bridge. Use `mcp-code-mode` directly.

---

## 2. SMART ROUTING

`hub-router.json` scores the request against its vocabulary classes. It then selects one `workflowMode`, an ordered bundle or a defer outcome. `mode-registry.json` maps that mode to its packet folder. The root [`ROUTER.md`](./ROUTER.md) maps the request to the selected mode's leaves and holds the fallback checklist, so read it before selecting a packet.

Generic browser work goes to Aside. Stealth work, agentic branching and a caller-owned browser that names no Chrome go to Bladebro. Chrome-only work goes to Chrome DevTools: raw CDP, Lighthouse, performance traces, HAR export and the user's own Chrome. A request that names no browser work defers.

Take the mode from the compiled front door first: `node .skilled/bin/compiled-route.cjs --hub mcp-browser-use --prompt-file <task-file>`, with the task written there by your file tool. A file has no closing line, so no task line can run as shell. Act on the decision: `route` loads its targets, `clarify` and `defer` ask, `reject` refuses. On a `{"servingAuthority":"legacy"}` sentinel or any error, use the `hub-router.json` routing above. `SPECKIT_COMPILED_ROUTING=0` forces legacy routing fleet-wide.

---

## 3. HOW IT WORKS

### Terms

- **`workflowMode`**: the public mode key the hub resolves to one browser packet.
- **`packetKind`**: the axis a mode sits on. Every mode here is `workflow`.
- **`backendKind`**: which backend runs the mode. Every mode here is `cli-plus-mcp`.
- **advisor routing class**: how the advisor finds a mode. Every mode here is `metadata`, so the advisor routes this hub and the hub picks the mode.
- **`mode-registry.json`**: the registry for each mode's identity, tool surface, aliases and advisor routing class.
- **`hub-router.json`**: stage one's policy, signals, vocabulary classes and tie-break order.
- **tie-break**: the order that ranks modes when more than one scores. Aside comes before Bladebro. Bladebro comes before Chrome DevTools.
- **`defer`**: the outcome that asks for disambiguation when a request names no browser work and no mode.

### Layout

```text
mcp-browser-use/
  SKILL.md
  README.md
  mode-registry.json
  hub-router.json
  ROUTER.md
  description.json
  graph-metadata.json
  leaf-manifest.json
  leaf-scopes.json
  changelog/
  manual-testing-playbook/
  benchmark/
  shared/
  mcp-chrome-devtools/
  mcp-aside-devtools/
  mcp-bladebro/
```

### Companion metadata

- `mode-registry.json` owns the workflow mode, packet kind, backend kind, tool surface, packet identity, aliases and advisor routing class.
- `hub-router.json` owns stage-one policy, signals, vocabulary classes and tie-break order.
- `ROUTER.md` owns the hub routing directive and the stage-two maps: `INTENT_SIGNALS` and `RESOURCE_MAP` pick the selected mode's leaves.
- `leaf-scopes.json` adds the Chrome DevTools Lighthouse and performance-trace catalog leaf to that mode's routable leaves.
- `description.json` and the single hub `graph-metadata.json` provide advisor discovery without a second identity for any mode.
- `leaf-manifest.json` is generated from packet resources. Never hand-edit it.

### Availability fallback

The router is a static scorer and does not test the machine. The selected Aside mode runs `command -v aside` first. When that fails, or the Aside app is unreachable or signed out, the request goes to Bladebro. When Bladebro is unavailable too, it goes to Chrome DevTools. Say which mode took the request and why. A fallback never changes account, profile or permission mode without saying so.

### Mode boundaries

Each mode keeps its own safety contract in its packet. This hub does not restate those contracts, so a reader who needs a mode's rules opens that mode's `SKILL.md`.

---

## 4. RULES

### ALWAYS

- Resolve packets through `mode-registry.json`. Packet roots are never hardcoded in routing logic.
- Keep this hub thin. Command and tool behavior belongs in the nested packet.
- Keep registry modes and router signal keys bidirectionally aligned.
- Replay positive and negative routing cases whenever aliases or signal classes change.

### NEVER

- Never add a second packet array or a second advisor identity for a hub member.
- Never send Chrome-only work to Aside or Bladebro: raw CDP, Lighthouse, performance traces, HAR export and the user's own Chrome stay on Chrome DevTools.
- Never fall back from Aside without running the availability check and naming the mode that took the request.
- Never move `mcp-code-mode` into this hub.

### ESCALATE IF

- A new mode cannot be classified against the existing outcomes.
- Registry modes, stage-one signals or generated manifest entries disagree.
- A debugging request and a signed-in request need one packet, so the boundary between modes is no longer clear.

---

## 5. REFERENCES

- [`mode-registry.json`](mode-registry.json): canonical mode identity and tool surface.
- [`hub-router.json`](hub-router.json): stage-one policy and signal classes.
- [`ROUTER.md`](ROUTER.md): the hub routing directive and its fallback checklist.
- [`README.md`](README.md): operator-facing hub overview.
