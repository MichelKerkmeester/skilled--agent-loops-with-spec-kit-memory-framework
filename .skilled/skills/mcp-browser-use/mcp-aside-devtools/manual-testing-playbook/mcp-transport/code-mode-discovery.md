---
title: "ASD-011 -- Code Mode discovery"
description: "This scenario validates Code Mode discovery of the registered aside manual for `ASD-011` on Aside 2.26.1206.512 and confirms the exact Aside callable names."
version: 1.0.2.0
---

# ASD-011 -- Code Mode discovery

This document captures the realistic user-testing contract, current behavior, execution flow, source anchors, and metadata for `ASD-011`.

---

## 1. OVERVIEW

This scenario confirms that Code Mode discovery surfaces the four Aside callables from the registered `aside` manual in `.utcp_config.json`. The registry was listed with `list_tools()` and recorded on 2.26.1206.512 on 2026-12-06. The registry names are `aside.aside.exec`, `aside.aside.repl`, `aside.aside.browser_profiles` and `aside.aside.memory_search`. The registry form is dotted, `{manual}.{server}.{tool}`. Inside `call_tool_chain` the TypeScript callable takes the underscore form `{manual}.{manual}_{tool}`, so the `repl` tool is `aside.aside_repl(args)`.

Only `aside.aside_repl` has been confirmed with `tool_info()`. That confirmation is dated 2026-07-16 and belongs to the 1.26 line. `tool_info()` has not been run on 2.26.1206.512 for any of the four callables. So confirm a callable with `tool_info()` before its first use on this build.

> **PRECONDITION**: A session with the code_mode MCP loaded. The `aside` manual **is registered** in `.utcp_config.json`, and Code Mode loads manuals at startup, so discovery needs a session started after registration. Without a Code Mode session the correct outcome is SKIP with the blocker "no Code Mode session available".

### Why This Matters

The registry names are an observed fact for build 2.26.1206.512. The callable names are not re-confirmed on that build. Discovery is the cheap step that keeps both honest. Re-running this scenario diffs the live output against the recorded list. Drift reopens the claim, and one common drift is a tool added or removed by a later Aside update.

---

## 2. SCENARIO CONTRACT

Operators run the exact prompt and command sequence for `ASD-011` and confirm the expected signals without contradictory evidence.

- Objective: Verify that Code Mode `list_tools()` and `search_tools()` find the Aside callables, and that `tool_info()` confirms each exact callable name. Record the names and diff them against the registry list `aside.aside.exec`, `aside.aside.repl`, `aside.aside.browser_profiles`, `aside.aside.memory_search`.
- Real user request: `"Can I call Aside from a Code Mode tool chain now?"`
- Prompt: `Discover the registered Aside callables through Code Mode and confirm their exact names.`
- Expected execution process: registration check, registry listing, per-callable info, name confirmation.
- Expected signals: manual present. Four registry names found. Each callable name and input schema recorded.
- Desired user-visible outcome: The confirmed callable list with a PASS verdict, or a SKIP with the no-Code-Mode-session blocker.
- Pass/fail: PASS if discovery finds the callables and `tool_info()` returns a name and an input schema for each. SKIP (documented) when no Code Mode session is available. FAIL if the manual is missing (registration regressed) or discovery returns nothing in a loaded session.

---

## 3. TEST EXECUTION

### Prompt

- Prompt: `Discover the registered Aside callables through Code Mode and confirm their exact names.`

### Commands

1. `bash: jq '.manual_call_templates[] | select(.name == "aside")' .utcp_config.json` is the registration check. The manual is registered, so empty output is a FAIL (registration regressed) and not a SKIP.
2. Code Mode: `list_tools()` lists the registered callables.
3. Code Mode: `search_tools({ task_description: "Aside browser automation", limit: 20 })` is the alternative discovery path.
4. Code Mode: `tool_info()` on every returned Aside callable.

### Expected

- Step 1: the manual object (stdio, `command: "aside"`, `args: ["mcp"]`, `env: {}`)
- Step 2 and step 3: four Aside callables discovered, `aside.aside.exec`, `aside.aside.repl`, `aside.aside.browser_profiles` and `aside.aside.memory_search`
- Step 4: each callable name and input schema as `tool_info()` returns it. `aside.aside_repl` is the only name confirmed by `tool_info()`, and that confirmation is from the 1.26 line. Not yet run on 2.26.1206.512 for the other three.

### Evidence

Record the registration object, the discovery output and each callable name with its input schema. The tool inventory recorded on 2.26.1206.512 is in `../../references/discovery-fixture-2026-12-06.json`.

### Pass / Fail

- **Pass**: the four callables are discovered and `tool_info()` returns a name and an input schema for each.
- **SKIP**: no Code Mode session available. That is the only valid blocker.
- **Fail**: the manual is missing from `.utcp_config.json` (registration regressed), or discovery returns nothing in a loaded session (triage below).

### Failure Triage

1. Registered but undiscovered: verify `jq empty .utcp_config.json`, confirm the Code Mode session started after registration (manuals load at startup, so reconnect if not), then check whether the Code Mode server's PATH resolves `aside` (absolute-path substitution may be needed), then re-run discovery.
2. Callable name differs from the recorded list: save a fresh dated fixture and update the packet's MCP reference with the confirmed name. Treat that as a reviewed packet update and not an improvised call.

---

## 4. SOURCE FILES

### Playbook Sources

| File | Role |
|---|---|
| `manual-testing-playbook.md` | Root directory page and scenario summary |

### Implementation And Test Anchors

| File | Role |
|---|---|
| `.skilled/skills/mcp-browser-use/mcp-aside-devtools/mcp-servers/aside-mcp/README.md` | Registered manual pointer and post-registration checklist |
| `.skilled/skills/mcp-browser-use/mcp-aside-devtools/references/mcp-wiring.md` | Section 5 holds the registration shape and the recorded callable names |
| `.skilled/skills/mcp-browser-use/mcp-aside-devtools/references/aside-2-0-research-2026-12-06.md` | Section 3 is the probe record for build 2.26.1206.512 |
| `.skilled/skills/mcp-browser-use/mcp-aside-devtools/references/discovery-fixture-2026-12-06.json` | Tool inventory recorded against 2.26.1206.512 |
| `.skilled/skills/mcp-code-mode/SKILL.md` | Discovery and naming-convention contract |

---

## 5. SOURCE METADATA

- Group: MCP TRANSPORT
- Playbook ID: ASD-011
- Canonical root source: `manual-testing-playbook.md`
- Feature file path: `mcp-transport/code-mode-discovery.md`
