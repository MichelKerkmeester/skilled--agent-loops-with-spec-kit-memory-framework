---
title: "Aside Code Mode Manual - registered snapshot"
description: "The REGISTERED aside .utcp_config.json manual entry (registered 2026-07-16 - verify with jq, do not re-add), kept byte-true to the live config: stdio aside mcp with an intentionally empty env, plus the callables recorded on Aside 2.26.1206.512 and the one-manual posture."
trigger_phrases:
  - "aside utcp config"
  - "aside manual snippet"
  - "aside mcp manual"
  - "registered aside manual"
importance_tier: normal
contextType: implementation
version: 2.0.0.0
---

# Aside Code Mode Manual - registered snapshot

Reference snapshot of the registered Aside Code Mode manual.

## 1. OVERVIEW

### Purpose

The `aside` manual entry as it stands **registered** in this repo's `.utcp_config.json` `manual_call_templates[]`. This asset exists so consumers can verify the registered shape and so any future re-registration pastes a verified object rather than improvising one.

### Usage

Use the snapshot and verification command below to compare the live registration without re-adding or editing it.

> **REGISTERED on 2026-07-16.** This manual is live in `.utcp_config.json`. **Verify with jq, do not re-add**: `jq '.manual_call_templates[] | select(.name == "aside")' .utcp_config.json` must return exactly the object below.
>
> **Callables recorded on 2026-12-06** with Code Mode `list_tools()` on Aside `2.26.1206.512`: `aside.aside.exec`, `aside.aside.repl`, `aside.aside.browser_profiles` and `aside.aside.memory_search`. Inside `call_tool_chain` the TypeScript form is `aside.aside_<tool>(args)`. The server-side inventory is in [`../references/discovery-fixture-2026-12-06.json`](../references/discovery-fixture-2026-12-06.json). On the 1.26 line the manual exposed one callable, `aside.aside.repl`.

---

## 2. THE REGISTERED MANUAL (SNAPSHOT, DO NOT RE-APPLY)

**Key Points**:
- Manual `name` is `aside`. The registry names are dotted, `{manual}.{server}.{tool}`, so `aside.aside.repl`. The TypeScript call surface inside `call_tool_chain` is `aside.aside_repl(args)`, per `mcp-code-mode/references/naming-convention.md`. The same two forms apply to `exec`, `browser_profiles` and `memory_search`.
- Transport is `stdio`: Code Mode spawns `aside mcp` directly from the installed binary. There is no URL, port, or remote endpoint; the server inherits the logged-in CLI account/provider context.
- The `env` block is **intentionally empty and must stay empty**: Aside MCP auth is account/session-based. No API key or auth env var exists for this transport — no credential of any kind goes into `.utcp_config.json` or `.env`.
- `command: "aside"` assumes PATH; if the Code Mode server's PATH differs, resolve the absolute path via `command -v aside` under that environment and substitute — as a reviewed config change, not an improvised one.

**Snapshot** (byte-true to `jq '.manual_call_templates[] | select(.name == "aside")' .utcp_config.json`):

```json
{
  "name": "aside",
  "call_template_type": "mcp",
  "config": {
    "mcpServers": {
      "aside": {
        "transport": "stdio",
        "command": "aside",
        "args": [
          "mcp"
        ],
        "env": {}
      }
    }
  }
}
```

If this snapshot and the live `.utcp_config.json` ever disagree, **the live config wins** and this asset must be re-synced from it; never the other way around.

---

## 3. POST-REGISTRATION CHECKLIST

Registration is done. Run these before relying on the manual in a new session:

- [ ] `jq empty .utcp_config.json` passes, and the jq select above returns the snapshot object.
- [ ] Code Mode `list_tools()` lists the four `aside.aside.*` names recorded on 2026-12-06. A different set means the installed build changed: save a new dated fixture and re-check the workflow.
- [ ] `tool_info()` on each callable you intend to use. `aside.aside_repl` was confirmed that way on 2026-07-16. The other three TypeScript names follow the convention and were not called.
- [ ] One smoke call inside `call_tool_chain()` with a `try` and `catch`, an explicit timeout (the `repl` tool allows 120 s) and cleanup in `finally`. Check any artifact yourself.
- [ ] No credential was added anywhere: `env` is still empty and the dotenv file has no Aside line.

### One Manual

Exactly **one** `aside` manual is registered, on purpose. It starts the default server mode. A manual for `aside mcp --memory` has no caller today, and a second parallel browser manual needs a controlled multi-client test first. Detail: [`../references/mcp-wiring.md`](../references/mcp-wiring.md) section 5.

---

## 4. RELATED RESOURCES

- [mcp-wiring.md](../references/mcp-wiring.md) - the full wiring reference: transport, handshake, rediscovery mandate, and registration notes.
- [session-management.md](../references/session-management.md) - the binding and concurrency model behind the single-writer posture.
- [aside-mcp/README.md](../mcp-servers/aside-mcp/README.md) - the server-package pointer that mirrors this registered entry.
