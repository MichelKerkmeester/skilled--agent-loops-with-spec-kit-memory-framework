---
title: mcp-aside-devtools
description: "Turns browser work into agent work with the Aside AI browser: natural-language tasks that finish goals and a deterministic JavaScript REPL for evidence, with an MCP path for Code Mode composition."
trigger_phrases:
  - "aside browser"
  - "ai browser automation"
  - "aside cli"
  - "aside mcp"
  - "browser agent task"
version: 2.0.1.0
---

# mcp-aside-devtools

> Turn browser work into agent work: describe the outcome and let the Aside browser finish it. Or run deterministic JavaScript steps that leave evidence you can verify.

---

## 1. OVERVIEW

### At a Glance

| Aspect | What it gives you |
|---|---|
| **Use it for** | Browser goals an agent can finish and deterministic browser steps that leave checkable evidence |
| **Invoke with** | "aside", "aside browser", "AI browser automation", "aside cli", "aside mcp" or the `mcp-browser-use` hub's mode signal |
| **Works on** | macOS and Linux, on arm64 and x64. The CLI installer covers both. Windows installs from the Aside app |
| **Produces** | Task answers, REPL results, screenshots, PDFs and snapshots, plus refreshed MCP inventory fixtures |

### What It Does

This skill turns browser work into an agent-run goal or a deterministic step you can check. The `aside` CLI is the surface you run. `aside "<task>"` and `aside exec` hand a goal to the browser agent under a signed-in account. `aside repl "<JavaScript>"` runs Playwright steps in a persistent context. `aside mcp` starts a local stdio server that Code Mode reaches through the registered `aside` manual. On build `2.26.1206.512` that server exposed four tools: `exec`, `repl`, `browser_profiles` and `memory_search`.

The skill routes between these lanes and keeps the account and permission boundaries the product requires. The MCP transport belongs to `mcp-code-mode`. Chrome CDP debugging and HAR export stay with `mcp-chrome-devtools`. Application code that the browser only verifies belongs to `sk-code`.

### Why This Skill Exists

Browser work arrives in two shapes. A goal such as sign in and download wants an agent that decides the steps. A proof step such as open this tab and screenshot it wants a deterministic run you can repeat. Aside serves both from one binary and adds a local MCP server for chaining with other tools. Sending a proof job to the agent lane spends tokens on steps you already know.

### The Lane Capability Layer

| Capability | What the skill knows how to operate |
|---|---|
| **Agent task lane** | multi-step goals under a signed-in account, with approval gates and human-only identity checks |
| **Deterministic REPL lane** | Playwright JavaScript in a persistent context, with `openTab`, `snapshot`, `page.screenshot` and `page.pdf` helpers |
| **Session control** | `aside session list`, `inspect <id>`, `resume <id>`, `steer`, `queue`, `stop`, `archive` and `delete <id>` on a session that is still running or saved |
| **Read-only memory and history** | `aside memory search`, `list`, `show` and `path`, plus `aside history search` and `read`. Both groups are read-only, and history returns results only while Context Awareness is on |
| **MCP composition path** | four tools over local stdio (`exec`, `repl`, `browser_profiles`, `memory_search`) for chaining browser work with other Code Mode tools |
| **DevTools parity** | DOM read through `snapshot(page)`, screenshot and PDF through the `page` API, and navigation through `openTab(url)`. Console lines come from `page.console.logs()`, because `page.on('console')` throws. Network events arrive through `page.on('request')` and `page.on('response')`. There is no native HAR export |

---

## 2. QUICK START

**Step 1: Install the CLI.** The installer covers macOS and Linux, on arm64 and x64, and it is operator-invoked. Windows installs from the Aside app. The wrapper checks the official installer against a pinned sha256 before it runs it.

```bash
bash scripts/install.sh
```

Expect the binary at `~/.local/bin/aside`. Add `~/.local/bin` to PATH if `command -v aside` finds nothing.

**Step 2: Verify the binary and the account.**

```bash
command -v aside
aside --version 2>&1
aside account status 2>&1
```

Expect a binary path and a version string. The account command prints a signed-in account line that names its profiles. The CLI and MCP observations in this skill were recorded on build `2.26.1206.512`.

**Step 3: Run a lane.**

```bash
aside --agent other --title "Summarize a page" "Open https://example.com and summarize the page"
aside repl --agent other --title "Open example.com" "await openTab('https://example.com')"
```

The task lane prints the agent's answer. The REPL lane returns without an error and opens a tab in Aside.

**Step 4: Use the MCP path with Code Mode.**

Discovery lists four registry names: `aside.aside.exec`, `aside.aside.repl`, `aside.aside.browser_profiles` and `aside.aside.memory_search`. The TypeScript callable inside `call_tool_chain` is `aside.aside_repl(args)`. Rediscover per session because `tools.listChanged` is true.

```typescript
call_tool_chain({ code: `
  const result = aside.aside_repl({
    agent: "other",
    title: "Open example.com",
    code: "await openTab('https://example.com'); console.log(await snapshot(page));"
  });
  return result;
` })
```

The call returns `{ success, result, logs }`. `result` holds the object your code returned and `logs` holds each `console.log` line. A discovered inventory that differs from these four tools means version drift, so run discovery again before you rely on the call.

---

## 3. HOW IT WORKS

Browser work enters through the `mcp-browser-use` hub mode signal. A weighted intent scorer reads the request text, picks the lane, then loads only the reference files the router maps to that choice.

```text
                            ┌──────────────────────┐
                            │ Browser request      │
                            └──────────┬───────────┘
                                       │
                                       ▼
                            ┌──────────────────────┐
                            │ Weighted intent      │
                            │ scoring              │
                            └──────────┬───────────┘
                                       │
           ┬───────────────────────────┼───────────────────────────┬
           │                           │                           │
           ▼                           ▼                           ▼
│ aside task lane      │    │ aside repl lane      │    │ Aside MCP tools via  │
│                      │    │                      │    │ Code Mode            │
└──────────┬───────────┘    └──────────┬───────────┘    └──────────┬───────────┘
           │                           │                           │
           ▼                           ▼                           ▼
│ Task answer          │    │ Screenshot, PDF or   │    │ Chained tool result  │
│                      │    │ snapshot             │    │                      │
└──────────────────────┘    └──────────────────────┘    └──────────────────────┘
```

### The Routing Rule

The skill prefers the CLI. A goal with approvals or sign-in routes to the agent-task lane. A deterministic proof step routes to the REPL lane. Work that must chain with other Code Mode tools routes to the MCP path. The router maps seven intent domains to reference files and suggests the CLI reference when nothing matches.

### The CLI Lanes

The agent-task lane covers `aside "<task>"`, `aside exec`, `aside session resume <id>` continuation and `--account <id>` selection. The task runs in its own session inside Aside, with Aside's site skills and memory. Sign-in goes through Aside Vault autofill, and saved password values stay hidden from the agent. MFA, passkeys, CAPTCHA, vault approvals and permission prompts pause the task until the user acts.

The REPL lane keeps a persistent JavaScript context with Playwright APIs and helpers such as `openTab(url)`, `snapshot(page)`, `page.screenshot(options)` and `page.pdf(options)`. Read [`references/repl-api.md`](./references/repl-api.md) for the globals, the reading order and what was recorded on this build. Check each artifact on disk, because a one-shot `aside repl "<code>"` closes its session when the command ends.

### The MCP Path

`aside mcp` is a client-spawned local stdio process with no credential field. It inherits the signed-in CLI context. The handshake recorded on `2.26.1206.512` reported protocol `2024-11-05` with `tools.listChanged: true`. `tools/list` returned four tools: `exec`, `repl`, `browser_profiles` and `memory_search`. The `repl` tool needs only `code`, and a call times out after 120 seconds.

A server process uses the account's first browser profile. To pick another, call `browser_profiles` and pass a returned `profileId` as `profile_id` to `repl` or to a new `exec` session. The message `This task is not bound to a browser profile.` means the binding failed, and it is not an auth failure. Check that the Aside app is running and signed in, list the profiles, pass one explicitly and stop if it persists.

### Working Beside the User

`openTab(url)` opens a background tab, and the user's active tab stays where it was. The page inside the new tab still reports `document.visibilityState` as `visible` and `document.hasFocus()` as `true`, so `page.evaluate` and `page.keyboard.press` work there. That behavior was measured on the 1.26 line and not repeated on 2.x. Open your own tab for a mutating step and close it with `closeTab(tab)`.

---

## 4. INTEGRATION & NAVIGATION

### When To Use This Skill

Reach for this skill when a multi-step browser goal should run under a signed-in Aside account. Use it when a deterministic step must leave evidence you can check. Choose it as well when browser work must chain with other Code Mode tools.

Reach for `mcp-chrome-devtools` for CDP debugging or HAR export. Reach for a cross-browser test framework such as Playwright or Selenium when the job is a suite rather than one browser session.

### Related Skills

| Skill | Relationship |
|---|---|
| [`mcp-code-mode`](../../mcp-code-mode/README.md) | Owns the MCP transport. The `aside` manual is a registered provider, called through `call_tool_chain()` after discovery. |
| [`mcp-chrome-devtools`](../mcp-chrome-devtools/README.md) | Sibling packet for Chrome CDP debugging (`bdg`). Routing discipline is shared. Command surfaces are not. |
| [`sk-code`](../../sk-code/README.md) | Owns application-code standards and tests for the code the browser verifies. |

---

## 5. TROUBLESHOOTING

| What you see | Why | Fix |
|---|---|---|
| `command not found: aside` | CLI absent or `~/.local/bin` not on PATH | Run the official installer as an operator. Add `~/.local/bin` to PATH |
| The installer refuses to run | Host is not macOS or Linux | macOS and Linux, on arm64 and x64. Windows installs from the Aside app |
| `This task is not bound to a browser profile.` | The server process has no browser profile. It is a binding failure and not an auth failure | Check that the Aside app is running and signed in, then call `browser_profiles` and pass a returned `profileId` as `profile_id`. Escalate if it persists |
| Built-in models fail after sign-out | The built-in tier fails closed when signed out | Run `aside account use <id>` or sign in again. BYO API-key providers keep working |
| A task pauses mid-run | MFA, CAPTCHA, identity check, vault approval or an approval gate | Act in Aside, then continue with `aside session resume <id> "<prompt>"` |
| `tools/list` differs from `exec`, `repl`, `browser_profiles` and `memory_search` | Version drift under `listChanged: true` | Run discovery again, save a new fixture and re-check the workflow |

---

## 6. FAQ

### When should I use the agent-task lane instead of the REPL?

Use `aside "<prompt>"` when the outcome matters more than the steps, such as multi-site work, approvals or autofill sign-in. Continue an earlier task with `aside session resume <id> "<prompt>"`. Use `aside repl` when the steps are the deliverable, such as repeatable evidence you can check.

### Is the MCP path usable today?

Yes. `aside mcp` speaks stdio and the `aside` manual is registered in `.utcp_config.json`. The default server exposes four tools: `exec`, `repl`, `browser_profiles` and `memory_search`. Discovery lists them as `aside.aside.exec`, `aside.aside.repl`, `aside.aside.browser_profiles` and `aside.aside.memory_search`. Inside `call_tool_chain` the callable is `aside.aside_repl(args)`, and the other three follow the same underscore form. Confirm each with `tool_info()` before its first use. Rediscover per session because `tools.listChanged` is true. To choose a profile, call `browser_profiles` and pass a returned `profileId` as `profile_id`.

### Does Aside capture console logs or network traffic?

Yes for console lines and network events, and no for a native HAR export. Recorded on `2.26.1206.512`: `page.console.logs()` returned console lines as objects with `level`, `message` and `timestamp`. `page.on('console', ...)` throws, and the error lists the events that are supported. `page.on('request', ...)` and `page.on('response', ...)` deliver events, and a recorded `page.goto` after both listeners were registered produced two requests and two responses. Register the listeners before the navigation they should see. A script can collect request and response records into its own JSON file, but that file is assembled by the script and it is not a HAR that Aside produced. Page state such as page-visible cookie names and storage keys comes from `page.evaluate(...)`, because `page.context` is undefined.

### Can I run parallel Aside sessions?

Not with any documented isolation. Keep one manual and one writer per account and profile, so two agents do not undo each other in one profile. Read-only work may run beside a writer. Use a Sub-profile for a second account of one site, and never to run two writers on the same account. The multi-client isolation test that would settle the question has not run.

---

## 7. VERIFICATION

| Check | Result |
|---|---|
| README structure | `python3 .skilled/skills/sk-doc/scripts/validate_document.py .skilled/skills/mcp-browser-use/mcp-aside-devtools/README.md` reports `✅ VALID` with zero issues |
| CLI health | `command -v aside && aside --version 2>&1 && aside account status 2>&1` prints a path, a version string and a signed-in account |
| Doctor | `bash .skilled/skills/mcp-browser-use/mcp-aside-devtools/scripts/doctor.sh` prints a ✓, ! or ✗ line per check and exits 1 only when the `aside` manual is missing from `.utcp_config.json` |
| MCP handshake | `bash .skilled/skills/mcp-browser-use/mcp-aside-devtools/examples/mcp-handshake-probe.sh` prints the protocol version and the discovered tools, then prints `Fixture saved: <path>` and a reminder to rediscover |
| Skill package | `python3 .skilled/skills/sk-doc/sk-create-skill/scripts/package_skill.py .skilled/skills/mcp-browser-use/mcp-aside-devtools --check` reports `Result: PASS` with three warnings: the `SKILL.md` word count and the two JSON fixtures under `references/` |

---

## 8. RELATED DOCUMENTS

| Document | Purpose |
|---|---|
| [`SKILL.md`](./SKILL.md) | Runtime instructions, rules and lane routing |
| [`ROUTER.md`](./ROUTER.md) | Intent model, resource map and loading levels |
| [`INSTALL-GUIDE.md`](./INSTALL-GUIDE.md) | Install, sign-in, permission tiers and MCP wiring |
| [`references/aside-cli-reference.md`](./references/aside-cli-reference.md) | Command surface, options and boundary rules |
| [`references/mcp-wiring.md`](./references/mcp-wiring.md) | Transport, handshake, discovery and registration |
| [`references/repl-api.md`](./references/repl-api.md) | REPL globals, reading order, capture calls and what was recorded |
| [`references/session-management.md`](./references/session-management.md) | Session layers, permissions and concurrency |
| [`references/troubleshooting.md`](./references/troubleshooting.md) | Error taxonomy and recovery |
| [`references/discovery-fixture-2026-12-06.json`](./references/discovery-fixture-2026-12-06.json) | Recorded discovery output that pins the four-tool inventory |
| [`references/discovery-fixture-2026-07-16.json`](./references/discovery-fixture-2026-07-16.json) | Earlier recorded discovery output, kept for comparison |
| [`assets/utcp-aside-manual.md`](./assets/utcp-aside-manual.md) | Registered `aside` manual snapshot |
| [`examples/README.md`](./examples/README.md) | Runnable lane scripts and their exit codes |
| [`scripts/doctor.sh`](./scripts/doctor.sh) | Read-only diagnostics |
| [`scripts/install.sh`](./scripts/install.sh) | Operator-invoked install wrapper |
| [`scripts/README.md`](./scripts/README.md) | Script side effects and usage |
| [`feature-catalog/feature-catalog.md`](./feature-catalog/feature-catalog.md) | Capability inventory over the six capability areas |
| [`manual-testing-playbook/manual-testing-playbook.md`](./manual-testing-playbook/manual-testing-playbook.md) | Manual scenarios across the lanes |
| [`mcp-servers/aside-cli/README.md`](./mcp-servers/aside-cli/README.md) | CLI install pointer |
| [`mcp-servers/aside-mcp/README.md`](./mcp-servers/aside-mcp/README.md) | MCP registration pointer |
| [`changelog/`](./changelog/) | Versioned release history |
