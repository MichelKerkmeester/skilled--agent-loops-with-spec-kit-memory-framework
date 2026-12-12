---
title: "Native MCP Advisory: Session-Start Migration Prompt"
description: "Finds native MCP servers outside Code Mode and asks the model to offer moving them into the Code Mode config across six runtimes."
trigger_phrases:
  - "native MCP advisory"
  - "native MCP migration"
importance_tier: "normal"
contextType: "reference"
---

# Native MCP Advisory: Session-Start Migration Prompt

---

## 1. OVERVIEW

`native-mcp-advisory/` checks the active runtime's native MCP configuration at session start and tells the model which servers may belong in `.utcp_config.json`. It asks the user before any config is changed.

The shared core is `lib/native-mcp-advisory.cjs`. Each adapter uses it to read server names and remote URL presence, compare server families with the manuals in `.utcp_config.json`, and render one advisory. The core skips `code_mode`, other internal server tokens and names on the local declined list. It never writes a native MCP config or `.utcp_config.json`.

The concern key is `native-mcp-advisory`. Set `SYSTEM_NATIVE_MCP_ADVISORY_DISABLED=1` to turn it off. `SYSTEM_HOOKS_DISABLED=1` turns off every concern that uses the shared hook switch resolver.

---

## 2. HOW IT WORKS

`isEnabled` checks the concern switch through the shared hook flag resolver. `scanNativeMcp` reads the project and user config paths for one runtime, skips unreadable or malformed files, ignores internal server names, removes duplicates across files and labels each remaining server `duplicate` when its normalized family already has a Code Mode manual, or its name extends a manual's name past a separator (`figma-remote` beside `figma`), and `candidate` otherwise. Devin is read from `.devin/mcp_config.json`, `.devin/mcp_config.local.json` and the user-level `~/.config/devin/mcp_config.json`. Config reads are capped at 5 MB.

`renderAdvisory` lists duplicates before candidates and tells the model to ask the user once whether to move the servers into `.utcp_config.json`. A duplicate line names the covering manual and asks the user to confirm it offers the needed tools before the native entry goes, because a related name can be a different package. For a remote URL candidate it explains that the manual needs a stdio `mcp-remote` wrapper. If the user declines a server, `--decline <server>` records its name in `.skilled/skills/.state/native-mcp-advisory/declined.json`, and later advisories skip that name. No server config is changed by the advisory or decline command.

---

## 3. RUNTIME COVERAGE

| Runtime | Event | Entry in this folder | Real file | What the runtime shows |
|---|---|---|---|---|
| Claude | `SessionStart` | `cli/native-mcp-advisory.cjs` | `.skilled/hooks/native-mcp-advisory/cli/native-mcp-advisory.cjs` | Advisory text on stdout as model context. |
| Codex | `SessionStart` | `cli/native-mcp-advisory.cjs` | `.skilled/hooks/native-mcp-advisory/cli/native-mcp-advisory.cjs` | `hookSpecificOutput.additionalContext`. |
| Cursor | `sessionStart` | `cli/native-mcp-advisory.cjs` | `.skilled/hooks/native-mcp-advisory/cli/native-mcp-advisory.cjs` | `permission: allow` with the advisory in `agent_message`. |
| Devin | `SessionStart` | `cli/native-mcp-advisory.cjs` | `.skilled/hooks/native-mcp-advisory/cli/native-mcp-advisory.cjs` | `hookSpecificOutput.additionalContext`. |
| OpenCode | `experimental.chat.system.transform` | `opencode/native-mcp-advisory.js` | `.opencode/plugins/native-mcp-advisory.js` | Advisory text in `output.system`, once per session. |
| Pi | `session_start` on `startup` or `new` | `pi/native-mcp-advisory.ts` | `.skilled/hooks/native-mcp-advisory/pi/native-mcp-advisory.ts` | `pi.sendMessage` with `display: false` adds model context without showing chat text. |
| DSH | None | None | None | Nothing. DSH mounts only `code_mode` through an opt-in patch. |
| Vibe | None | None | None | Nothing. Vibe has no native MCP config section. |

Claude, Codex, Cursor and Devin register the CLI runner in `.skilled/skills/system-spec-kit/runtime/cli/runtime-mirrors/hook-registry.json` with the runtime name and a five-second timeout. Pi discovers `.pi/extensions/native-mcp-advisory.ts`, which imports the adapter above. OpenCode loads `.opencode/plugins/native-mcp-advisory.js` directly. The `opencode/` link in this folder is for browsing and is not loaded by OpenCode.

The adapters fail open. Missing or malformed config files are skipped, unexpected errors produce no advisory and the CLI exits 0.

---

## 4. DIRECTORY TREE

```text
native-mcp-advisory/
├── README.md
├── cli/
│   └── native-mcp-advisory.cjs
├── lib/
│   ├── native-mcp-advisory.cjs
│   └── native-mcp-advisory.test.cjs
├── opencode/
│   └── native-mcp-advisory.js -> ../../../../.opencode/plugins/native-mcp-advisory.js
└── pi/
    └── native-mcp-advisory.ts
```

The runtime adapters are split between the CLI runner, Pi handler and the OpenCode plugin link.

---

## 5. KEY FILES

| File | Responsibility |
|---|---|
| `lib/native-mcp-advisory.cjs` | Reads native server names, classifies them against Code Mode manuals and renders the advisory. |
| `cli/native-mcp-advisory.cjs` | Runs the core for Claude, Codex, Cursor and Devin, or records a declined server. |
| `lib/native-mcp-advisory.test.cjs` | Checks config parsing, classification, decline handling and advisory text. |
| `pi/native-mcp-advisory.ts` | Delivers the advisory to Pi model context at session start. |
| `.pi/extensions/native-mcp-advisory.ts` | Loads the Pi adapter. |
| `.opencode/plugins/native-mcp-advisory.js` | Adds the advisory to OpenCode system context once per session. |
| `.skilled/skills/system-spec-kit/runtime/cli/runtime-mirrors/hook-registry.json` | Registers the four CLI bindings. |
| `.skilled/hooks/shared/hook-flags.cjs` | Resolves the concern and master switches. |

---

## 6. CONFIGURATION

The concern is on by default. Set its disable switch to `1`, `true`, `yes` or `on`, in any case, to turn it off.

| Switch | Effect |
|---|---|
| `SYSTEM_NATIVE_MCP_ADVISORY_DISABLED=1` | Turns off the native MCP advisory on all six supported runtimes. |
| `SYSTEM_HOOKS_DISABLED=1` | Turns off every hook concern that uses the shared resolver. |

Set a switch in the process environment or `.skilled/hooks/hook-flags.env`. To keep a setting, copy `.skilled/hooks/hook-flags.env.example` to that gitignored file. The environment wins over the file. The CLI accepts `node .skilled/hooks/native-mcp-advisory/cli/native-mcp-advisory.cjs --runtime <runtime>` and `node .skilled/hooks/native-mcp-advisory/cli/native-mcp-advisory.cjs --decline <server>`.

---

## 7. VALIDATION

Run the commands from the repository root.

```bash
node --test .skilled/hooks/native-mcp-advisory/lib/native-mcp-advisory.test.cjs
```

Expected result: 21 tests pass, 0 fail and exit status 0.

Example switch check:

```bash
SYSTEM_NATIVE_MCP_ADVISORY_DISABLED=1 node .skilled/hooks/native-mcp-advisory/cli/native-mcp-advisory.cjs --runtime claude < /dev/null
```

Expected result: no stdout or stderr and exit status 0.

---

## 8. RELATED

- [Hooks index](../README.md): the hook concerns, switches and runtime coverage.
- [Coverage rationale](../coverage-rationale.md): why Vibe and DSH have no adapter.
- [Shared helpers](../shared/README.md): the switch resolver and runtime helpers.
- [Pi extension](../../../.pi/extensions/native-mcp-advisory.ts): the Pi loader entry.
- [OpenCode plugin](../../../.opencode/plugins/native-mcp-advisory.js): the OpenCode entry.
