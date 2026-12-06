---
title: Aside MCP Wiring
description: Aside MCP server modes, handshake, recorded tool inventories, runtime rediscovery and the Code Mode registration posture on Aside 2.x.
trigger_phrases:
  - "aside mcp server"
  - "aside tools list"
  - "aside utcp manual"
  - "aside code mode"
  - "aside mcp handshake"
  - "aside mcp memory"
  - "aside browser_profiles"
importance_tier: normal
contextType: reference
version: 2.0.0.0
---

# Aside MCP Wiring

Launch, discovery and Code Mode wiring reference for the Aside MCP server.

## 1. OVERVIEW

### Purpose

How the Aside MCP server is launched, which tools each of its three modes exposed when probed, why the inventory is rediscovered at runtime and how the registered Code Mode manual is shaped.

### When to Use

Use this reference to verify transport and registration, then rediscover the live tool schema before a call.

---

## 2. TRANSPORT AND MODES

`aside mcp` is a local **stdio** process the client spawns. The published client configuration is:

```json
{
  "mcpServers": {
    "aside": { "command": "aside", "args": ["mcp"] }
  }
}
```

There is no URL, port, token or credential field. The server uses the signed-in CLI account.

| Mode | Launch | Serves |
|---|---|---|
| Browser (default) | `aside mcp` | Agent tasks, the REPL, profile listing and memory search |
| Memory | `aside mcp --memory` | Read-only memory and history tools, with no browser control |
| Computer Use | `aside mcp --computer-use [--app <NAME_OR_BUNDLE_ID>]` | One `repl` tool whose only app API is `computer`, for native apps on this machine |

All three accept `--account`, `--profile`, `--host` and `--incognito`.

The Computer Use mode works only after the user turns Computer Use on (`aside settings computer-use enable`, or the app's settings) and it follows the app's allowed-apps rules. Turning it on is the user's decision. This skill never enables it and never starts that mode unless the user asked for native-app control. It was not started here.

---

## 3. HANDSHAKE AND TOOL INVENTORY

Recorded on 2026-12-06 against build `2.26.1206.512` by a direct stdio probe (`initialize`, then `tools/list`). The fixture is [`discovery-fixture-2026-12-06.json`](./discovery-fixture-2026-12-06.json).

```json
{
  "protocolVersion": "2024-11-05",
  "capabilities": {"tools": {"listChanged": true}},
  "serverInfo": {"name": "aside", "version": "2.26.1206.512"}
}
```

### Default Mode

| Tool | Required | Other inputs | Purpose |
|---|---|---|---|
| `exec` | `prompt` | `session_id`, `profile_id`, `agent`, `title`, `session_title` | Run the browser agent on signed-in sites. Returns a session that `session_id` continues |
| `repl` | `code` | `profile_id`, `agent`, `title`, `session_title` | Run Playwright-style JavaScript against open pages. 120-second timeout |
| `browser_profiles` | none | none | List browser profiles. Pass a returned id as `profile_id` |
| `memory_search` | `queries` | `max_results` | Semantic search over Aside's memory |

### Memory Mode

| Tool | Required | Other inputs |
|---|---|---|
| `memory_search` | `queries` | `max_results` |
| `memory_read` | `path` | none |
| `history_search` | none | `queries`, `from`, `to`, `app`, `domain`, `limit`, `offset` |
| `history_read` | `ids` | `match`, `context_lines`, `offset` |

The history tools return results only while Context Awareness is on in the Aside app.

Pass `agent` and `title` on every `exec` and `repl` call, as on the CLI, so the user sees who is using their browser and why. On the 1.26 line the server had one tool, `repl`, and `title` was a required input. Omit `profile_id` when continuing an `exec` session with `session_id`. Changing `profile_id` on `repl` resets its variables and attached tabs.

### Rediscovery Is Mandatory

`tools.listChanged` is true and Aside ships weekly, so the inventory above is evidence for one build. Before a call path is used:

1. Run `initialize` and `tools/list` against the spawned process, or run `scripts/doctor.sh`, which does both.
2. In Code Mode, run `list_tools()` or `search_tools()`, then `tool_info()` on each callable you intend to use.
3. When the inventory differs, save a new dated fixture. Never hardcode tool names or input schemas.

---

## 4. PROFILE SELECTION

A server process uses the account's first browser profile unless told otherwise. To pick another:

1. Call `browser_profiles`.
2. Pass a returned `profileId` as `profile_id` to `repl` or to a new `exec` session.

On builds before 2.x a fresh `aside mcp` process could answer `This task is not bound to a browser profile. Open it in Aside browser and try again.` and no selection call existed. If that message appears on 2.x, it is still a binding failure and not an auth failure. Check that the Aside app is running and signed in, list the profiles, pass one explicitly and stop if it persists.

---

## 5. CODE MODE REGISTRATION (REGISTERED)

The `aside` manual is registered in `.utcp_config.json` `manual_call_templates[]`. Verify it with jq and do not add it again. The snapshot is in [`../assets/utcp-aside-manual.md`](../assets/utcp-aside-manual.md).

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

Registration notes:

- `command: "aside"` assumes PATH. When Code Mode's environment differs, resolve the absolute path with `command -v aside` there and substitute it as a reviewed config change.
- `env: {}` is correct. No credential goes into `.utcp_config.json` or `.env`.
- The manual starts the default mode, so it carries memory search and no history tools.

### Callable Names

Recorded on 2026-12-06 with Code Mode `list_tools()`: the registry names are `aside.aside.exec`, `aside.aside.repl`, `aside.aside.browser_profiles` and `aside.aside.memory_search`. The registry form is dotted, `{manual}.{server}.{tool}`.

Inside `call_tool_chain` the TypeScript callable takes the underscore form `{manual}.{manual}_{tool}`, so `aside.aside_repl(args)`, `aside.aside_exec(args)`, `aside.aside_browser_profiles(args)` and `aside.aside_memory_search(args)`. `aside.aside_repl` was confirmed by `tool_info` on 2026-07-16. The other three follow the same convention and were not called here, so confirm each with `tool_info()` before its first use.

### One Manual

Exactly one `aside` manual is registered, on purpose. A second manual for `aside mcp --memory` has no caller today, because the default server already searches memory and the CLI covers history. A second parallel browser manual needs a controlled multi-client test first, as [session-management.md](./session-management.md) section 6 explains.

---

## 6. INVOCATION PATTERN

Run MCP browser work inside `call_tool_chain()` with an explicit timeout, a `try` and `catch` around each call and cleanup in `finally`. Check artifacts yourself: a screenshot is a non-empty file with the PNG signature, and structured output must parse.

An `exec` call starts an agent task that can outlive the tool call. Keep the returned session id and report it, so the task can be inspected or stopped with `aside session inspect <id>` and `aside session stop <id>`.

---

## 7. REFERENCES AND RELATED RESOURCES

- [aside-cli-reference.md](./aside-cli-reference.md): CLI surface.
- [repl-api.md](./repl-api.md): what the `repl` tool's sandbox offers.
- [session-management.md](./session-management.md): profiles, hosts and concurrency.
- [troubleshooting.md](./troubleshooting.md): MCP failure states.
- [../mcp-servers/aside-mcp/README.md](../mcp-servers/aside-mcp/README.md): registration package pointer.
- Repository contract: `.skilled/skills/mcp-code-mode/SKILL.md`.
- Primary sources: `aside mcp --help`, <https://docs.aside.com/help/developers>.
