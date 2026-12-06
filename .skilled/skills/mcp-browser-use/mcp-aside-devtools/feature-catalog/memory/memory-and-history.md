---
title: "Memory and history"
description: "Read-only access to Aside's memory and browsing history through the aside CLI and the MCP memory mode. Covers the aside memory and aside history command groups, the memory_search tool on the default server, the four tools of aside mcp --memory and the rule that returned personal data stays out of the repository and out of reports."
trigger_phrases:
  - "aside memory search"
  - "aside memory list"
  - "aside history search"
  - "aside mcp memory"
version: 1.0.2.0
---

# Memory and history

## 1. OVERVIEW

Carries the context lane: the user's own stored context, read before asking the user for it. `aside memory search <query...>`, `aside memory list`, `aside memory show <path>` and `aside memory path` read Aside's memory. `aside history search [query...]` and `aside history read <id...>` read what the user saw and did.

The capability class is READ-ONLY. Neither group writes to the user's memory, to their history or to this workspace.

`aside history search` returns results only while Context Awareness is on in the Aside app. Never edit a memory file. When the user wants Aside to remember something, send it through `aside exec`.

Over MCP the default server carries `memory_search` beside `exec`, `repl` and `browser_profiles`. `aside mcp --memory` carries the four read-only tools `memory_search`, `memory_read`, `history_search` and `history_read`, with no browser control.

Results can hold the user's personal data. They stay out of the repository and out of reports.

---

## 2. HOW IT WORKS

Run `aside --version 2>&1` and `aside --help 2>&1` first, because the command surface is version-pinned. `aside guide` prints Aside's own usage guide for the installed build.

Read memory before asking the user. `aside memory search "<query>" --json` is the form this skill uses when a task needs the user's own context. `aside memory list` lists what is stored. `aside memory show <path>` reads the entry at a given path. `aside memory path` reports the memory path.

History covers what the user saw or did. `aside history search [query...]` takes an optional query. `aside history read <id...>` reads entries by id. Both return results only while Context Awareness is on in the Aside app. While it is off, `aside history search` exits 1 and says so on stderr.

The default `aside mcp` server lists four tools. `exec` requires `prompt`. `repl` requires only `code`. `browser_profiles` requires nothing. `memory_search` requires `queries` and takes `max_results`. That inventory was recorded on 2.26.1206.512 on 2026-12-06 by a stdio `initialize` and `tools/list`.

`aside mcp --memory` lists four tools and no browser control:

| Tool | Required | Other inputs |
|---|---|---|
| `memory_search` | `queries` | `max_results` |
| `memory_read` | `path` | none |
| `history_search` | none | `queries`, `from`, `to`, `app`, `domain`, `limit`, `offset` |
| `history_read` | `ids` | `match`, `context_lines`, `offset` |

The history tools return results only while Context Awareness is on in the Aside app. All three MCP modes accept `--account`, `--profile`, `--host` and `--incognito`.

In Code Mode the registry name is `aside.aside.memory_search` and the TypeScript form is `aside.aside_memory_search(args)`. `list_tools()` listed that name on 2.26.1206.512 on 2026-12-06. Only `aside.aside_repl` was confirmed with `tool_info()`, so confirm `aside.aside_memory_search` before its first use.

The registered `aside` manual starts the default mode, so it carries memory search and no history tools. A second manual for `aside mcp --memory` has no caller today, because the default server already searches memory and the CLI covers history.

Boundary rules. `aside memory` and `aside history` are read-only, so no lane writes a memory file. Keep returned values out of files in the repository and out of reports. Record the command, the result shape and the count instead of the values.

Evidence. The `tools/list` inventory of both servers was recorded on 2.26.1206.512 on 2026-12-06. Scenario ASD-030 ran one `aside memory search --json` and one `aside history search` on that build the same day, with every result piped into a counter. The memory search exited 0 and returned an array of 5 items, each with the keys `chunkId`, `date`, `excerpt`, `headings`, `line`, `lineEnd`, `path`, `relevance`, `score` and `title`. Context Awareness was off, so the history search exited 1 with no output and the stderr line `Error: Context Awareness is disabled — stored history is not readable.` A history search with Context Awareness on, `aside history read`, `aside memory list` and `aside memory show` are Not yet run on 2.26.1206.512.

---

## 3. SOURCE FILES

### Implementation

| File | Layer | Role |
|---|---|---|
| `references/aside-cli-reference.md` | Shared | The `aside memory` and `aside history` command groups, their read-only class and the private-data rule |
| `references/mcp-wiring.md` | Shared | `memory_search` on the default server, the four `aside mcp --memory` tools and the Code Mode callable name |

### Validation And Tests

| File | Type | Role |
|---|---|---|
| `manual-testing-playbook/mcp-transport/memory-mode-discovery.md` | Manual playbook | ASD-025 memory mode tool discovery and read-only memory search |
| `manual-testing-playbook/cli-lifecycle/memory-history-search.md` | Manual playbook | ASD-030 CLI memory and history search, counts only |

---

## 4. SOURCE METADATA

- Group: Memory
- Canonical catalog source: `feature-catalog.md`
- Feature file path: `memory/memory-and-history.md`

Related references:
- [mcp-transport-and-code-mode.md](../mcp/mcp-transport-and-code-mode.md) covers the default `aside mcp` server and Code Mode registration
- [agent-tasks.md](../task/agent-tasks.md) covers `aside exec --agent other --title "<short task name>"`, the lane to use when the user wants Aside to remember something
- [troubleshooting-recipes.md](../troubleshoot/troubleshooting-recipes.md) covers signed-out and transport failure recovery
