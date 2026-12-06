---
title: "Mcp"
description: "The Aside MCP transport: aside mcp over local stdio, four default tools across three server modes, profile selection through browser_profiles, the runtime rediscovery mandate and Code Mode composition through the one registered aside manual."
trigger_phrases:
  - "aside mcp"
  - "aside code mode"
  - "aside tools list"
  - "aside utcp manual"
version: 1.0.2.0
---

# Mcp (stdio transport and Code Mode composition)

## 1. OVERVIEW

Carries the composition lane: browser work chained with other Code Mode tools through the Aside MCP server. `aside mcp` is a client-spawned local **stdio** process with no URL, port, token or credential field. It inherits the signed-in CLI account and provider context. On `2.26.1206.512` (protocol `2024-11-05`) the default inventory holds four tools: `exec`, `repl`, `browser_profiles` and `memory_search`. The `repl` tool requires only `code`, and its other inputs are optional. That inventory is evidence for one build, never a permanent contract.

The `aside` UTCP manual **is registered** in `.utcp_config.json` (registered 2026-07-16). The byte-true snapshot is [`../../assets/utcp-aside-manual.md`](../../assets/utcp-aside-manual.md). **Recorded on 2026-12-06** with Code Mode `list_tools()`: the registry names are `aside.aside.exec`, `aside.aside.repl`, `aside.aside.browser_profiles` and `aside.aside.memory_search`. The registry form is dotted, `{manual}.{server}.{tool}`. The fixture is [`../../references/discovery-fixture-2026-12-06.json`](../../references/discovery-fixture-2026-12-06.json). Inside `call_tool_chain` the TypeScript callable takes the underscore form, `aside.aside_repl(args)`. Only `aside.aside_repl` was confirmed with `tool_info()`. Confirm the other three the same way before their first use. Per-session rediscovery still precedes first invocation.

---

## 2. HOW IT WORKS

Discovery first, always: `initialize` then `tools/list` against the spawned process (`bash examples/mcp-handshake-probe.sh` does both and reports the inventory), and, post-registration, Code Mode `search_tools()`/`list_tools()`/`tool_info()` on every intended callable. Because `tools.listChanged` is true, save the discovered schema as a versioned fixture and never hardcode tool names. Once discovery-confirmed, invoke inside `call_tool_chain()` with try/catch, explicit timeouts (the `repl` tool advertises 120 s) and cleanup in `finally`. Verify artifacts independently of the tool response.

| Mode | Launch | Serves |
|---|---|---|
| Browser (default) | `aside mcp` | `exec`, `repl`, `browser_profiles` and `memory_search` |
| Memory | `aside mcp --memory` | `memory_search`, `memory_read`, `history_search` and `history_read`, with no browser control |
| Computer Use | `aside mcp --computer-use [--app <NAME_OR_BUNDLE_ID>]` | One `repl` tool whose only app API is `computer`, for native apps on this machine |

All three modes accept `--account`, `--profile`, `--host` and `--incognito`. The memory mode is read-only, and its history tools return results only while Context Awareness is on in the Aside app. The Computer Use mode works only after the user turns Computer Use on with `aside settings computer-use enable` or in the app's settings, and it follows the app's allowed-apps rules. Turning it on is the user's decision. This skill never enables it and never starts that mode unless the user asked for native-app control. It was not started on `2.26.1206.512`.

Profile selection: a server process uses the account's first browser profile unless told otherwise. Call `browser_profiles` to list the profiles. Pass a returned `profileId` as `profile_id` to `repl` or to a new `exec` session. Omit `profile_id` when continuing an `exec` session with `session_id`. Changing `profile_id` on `repl` resets its variables and attached tabs. The same choice on the CLI is `aside host profiles` plus `--profile <id>`. Pass `agent` and `title` on every `exec` and `repl` call, as on the CLI, so the user sees who is using their browser and why.

Constraints: on builds before 2.x a fresh `aside mcp` process could answer `This task is not bound to a browser profile.` and no selection call existed. On 2.x that message is a binding failure and never an auth failure. Recover with the profile selection above: check that the Aside app is running and signed in, list the profiles, pass one explicitly and stop if the message persists. Not yet run on `2.26.1206.512`: whether a fresh process binds without an explicit `profile_id`. There are no first-class `navigate`, `dom`, `screenshot`, `console` or `network` MCP tools. Deterministic page work goes through the `repl` tool. Exactly one manual is registered, on purpose. A second manual for `aside mcp --memory` has no caller today, because the default server already searches memory and the CLI covers history. A second parallel browser manual needs a controlled multi-client test first. Not yet run on `2.26.1206.512`: which permission mode the `aside mcp` server inherits. `aside mcp` takes no `--permission` flag.

---

## 3. SOURCE FILES

### Implementation

| File | Layer | Role |
|---|---|---|
| `references/mcp-wiring.md` | Shared | Transport, the three modes, handshake, rediscovery mandate, profile selection, registered-manual shape |
| `references/discovery-fixture-2026-12-06.json` | Evidence fixture | Recorded handshake and tool inventories for the default and memory modes |
| `assets/utcp-aside-manual.md` | Asset | Byte-true snapshot of the registered manual plus post-registration checklist |
| `mcp-servers/aside-mcp/README.md` | Server package | Registration pointer and remaining discovery steps |
| `examples/mcp-handshake-probe.sh` | Example | Initialize and tools/list probe with clean process shutdown |

### Validation And Tests

| File | Type | Role |
|---|---|---|
| `manual-testing-playbook/mcp-transport/mcp-handshake.md` | Manual playbook | ASD-008 stdio initialize handshake |
| `manual-testing-playbook/mcp-transport/tools-list-discovery.md` | Manual playbook | ASD-009 runtime inventory discovery with drift reporting |
| `manual-testing-playbook/mcp-transport/four-tool-inventory.md` | Manual playbook | ASD-024 four-tool default inventory check |
| `manual-testing-playbook/mcp-transport/memory-mode-discovery.md` | Manual playbook | ASD-025 memory-mode inventory check |
| `manual-testing-playbook/mcp-transport/unbound-profile-error.md` | Manual playbook | ASD-010 binding state and PROFILE_UNBOUND classification |
| `manual-testing-playbook/mcp-transport/code-mode-discovery.md` | Manual playbook | ASD-011 Code Mode callable confirmation against the registered manual |

---

## 4. SOURCE METADATA

- Group: Mcp
- Canonical catalog source: `feature-catalog.md`
- Feature file path: `mcp/mcp-transport-and-code-mode.md`

Related references:
- [repl-evidence-capture.md](../repl/repl-evidence-capture.md) covers the same REPL surface on the CLI lane
- [troubleshooting-recipes.md](../troubleshoot/troubleshooting-recipes.md) covers PROFILE_UNBOUND and dead-child classification
