---
title: "aside-mcp"
description: "Setup pointer for the Aside MCP server (aside mcp, local stdio) and the registered aside UTCP manual in .utcp_config.json."
trigger_phrases:
  - "aside mcp server"
  - "aside utcp manual"
  - "register aside mcp"
  - "aside code mode setup"
version: 1.0.3.0
---

# aside-mcp

> Nothing to install here. The Aside MCP server is built into the `aside` binary and launched on demand as `aside mcp` over stdio. The UTCP manual below **is registered** in `.utcp_config.json` (2026-07-16). Verify with jq and do not re-add it.

---

## 1. OVERVIEW

### At a Glance

| Aspect | What you get |
|---|---|
| **Use it for** | Confirming how the Aside MCP server will be configured for Code Mode. There is no separate package to install. |
| **Invoke with** | Code Mode `call_tool_chain({ code: "..." })`: the `aside` manual is registered. Confirm callables through discovery in a fresh Code Mode session first. |
| **Works on** | `aside mcp` over local stdio, spawned by the client. No URL, port, token or env credential. |
| **Produces** | Four default tools on build `2.26.1206.512`: `exec`, `repl`, `browser_profiles` and `memory_search`, protocol `2024-11-05`. `repl` requires only `code`. `aside mcp --memory` adds read-only memory and history tools. `aside mcp --computer-use` is operator-enabled only. |

### Why This Package Exists

mcp-aside-devtools routes composition work, browser operations chained with other Code Mode tools, through the Aside MCP server. That server is not vendored source: it ships inside the `aside` binary (install via [`../aside-cli/README.md`](../aside-cli/README.md)). This folder documents the transport facts and mirrors the registered manual object. The canonical byte-true snapshot lives in [`../../assets/utcp-aside-manual.md`](../../assets/utcp-aside-manual.md).

### What It Does

`aside mcp` speaks MCP over stdio and uses the signed-in CLI account. There is no URL, port, token or credential field. The default-mode probe on 2026-12-06 listed four tools: `exec`, `repl`, `browser_profiles` and `memory_search`. `repl` requires only `code` and runs Playwright-style JavaScript against open pages with a 120-second call timeout. `exec` runs the browser agent on signed-in sites and returns a `session_id` that continues the task. `aside mcp --memory` serves `memory_search`, `memory_read`, `history_search` and `history_read` with no browser control. `aside mcp --computer-use` exposes one `repl` tool for native apps. It is operator-enabled only, and this skill never starts it unless the user asked for native-app control. All three modes accept `--account`, `--profile`, `--host` and `--incognito`. With `tools.listChanged: true` the inventory is evidence for one build, so every consumer must rediscover at runtime (`initialize` then `tools/list`, and `search_tools()` or `tool_info()` after registration) and never hardcode it. A server process uses the account's first browser profile unless told otherwise. To pick another, call `browser_profiles` and pass a returned `profileId` as `profile_id`. The CLI form is `aside host profiles` then `--profile <id>`.

---

## 2. REGISTERED UTCP MANUAL

> **Status: REGISTERED** (2026-07-16). This entry is present in `.utcp_config.json` `manual_call_templates[]`: verify with `jq '.manual_call_templates[] | select(.name == "aside")' .utcp_config.json`, do not re-add it. Post-registration discovery ran on 2026-12-06 (fixture: `references/discovery-fixture-2026-12-06.json`). That discovery listed four registry names: `aside.aside.exec`, `aside.aside.repl`, `aside.aside.browser_profiles` and `aside.aside.memory_search`.

The registered entry in `.utcp_config.json` `manual_call_templates[]`:

```json
{
  "name": "aside",
  "call_template_type": "mcp",
  "config": {
    "mcpServers": {
      "aside": {
        "transport": "stdio",
        "command": "aside",
        "args": ["mcp"],
        "env": {}
      }
    }
  }
}
```

Post-registration checklist (remaining steps):

1. Resolve `command: "aside"` to an absolute path via `command -v aside` under the Code Mode server's environment if PATH differs.
2. `jq empty .utcp_config.json`: syntax gate.
3. Code Mode `search_tools({ task_description: "Aside browser automation", limit: 20 })`, then `tool_info()` on every intended callable.
4. Callable naming, from live discovery 2026-12-06 (`references/discovery-fixture-2026-12-06.json`): the registry names are `aside.aside.exec`, `aside.aside.repl`, `aside.aside.browser_profiles` and `aside.aside.memory_search`, dotted as `{manual}.{server}.{tool}`. The TypeScript callable takes the underscore form `{manual}.{manual}_{tool}`, so `aside.aside_repl(args)`, `aside.aside_exec(args)`, `aside.aside_browser_profiles(args)` and `aside.aside_memory_search(args)`. `aside.aside_repl` was confirmed with `tool_info` on 2026-07-16. The other three follow the same convention and were not called here, so confirm each one with `tool_info()` before its first use.
5. Invoke only discovered callables inside `call_tool_chain()`; structured `{ success, data, errors, timestamp }` returns; explicit timeouts; cleanup in `finally`; preserve stderr/timeout detail without leaking browser data.

`env: {}` is deliberate: auth is account/session-based (signed-in Aside account), not env-var: unlike API-key manuals such as `clickup_official`.

### Single vs Dual Manual

Register **one** manual, on purpose. The dual-manual layout (`aside_1`/`aside_2`, mirroring `chrome_devtools_1/2`) was proposed by one research lineage and eliminated by another. Aside has no `--isolated=true` equivalent and no isolation guarantee for two writers on one profile. The posture is one manual plus a single-writer lock per account and profile. A manual for `aside mcp --memory` has no caller today, because the default server already searches memory and the CLI covers history. A second parallel browser manual needs a controlled multi-client test first, as a separate decision.

---

## 3. RELATED DOCUMENTS

- [`../../references/mcp-wiring.md`](../../references/mcp-wiring.md): server modes, transport, handshake, tool inventory and profile selection
- [`../../references/session-management.md`](../../references/session-management.md): sessions, process lifecycle, hosts and concurrency posture
- [`../aside-cli/README.md`](../aside-cli/README.md): installing the binary that hosts this server
- Source: https://docs.aside.com/help/developers#use-mcp · https://docs.aside.com/changelog/components.md
