---
title: "Aside CLI Installation Guide"
description: "Install the Aside AI-browser CLI on macOS and Linux, sign in, understand the permission tiers and verify the Aside MCP wiring for Code Mode."
version: 1.0.6.0
---

# Aside CLI Installation Guide

> Install the Aside AI-browser CLI on macOS and Linux, sign in, understand the permission tiers and verify the registered Aside MCP wiring for Code Mode.

---

## 0. AI-FIRST INSTALL GUIDE

Paste this prompt to an AI agent to run the install interactively:

```text
Install the Aside CLI on this macOS or Linux machine. Steps:
1. Confirm the platform is macOS or Linux on arm64 or x64. Abort on anything else.
2. Check for an existing binary with `command -v aside`. If one is present, report the version and stop.
3. With my confirmation, run: bash .skilled/skills/mcp-browser-use/mcp-aside-devtools/scripts/install.sh. It checks the official installer against a pinned sha256 and runs it only on a match.
4. Verify: `command -v aside` (expect ~/.local/bin/aside) and `aside --version 2>&1`.
5. Capture `aside --help 2>&1` as a fixture for the installed command surface.
6. Check sign-in state with `aside account list 2>&1` and `aside account status 2>&1`.
7. Do NOT run `aside update` or re-run the installer without asking me first. `aside --update` is a shortcut for the same command.
Report each step's output and stop on any failure.
```

### Quick Success Check (30 seconds)

```bash
command -v aside && aside --version 2>&1 && aside account status 2>&1
# Expected: a binary path, a version string, and an account status
```

---

## 1. OVERVIEW

### Core Principle

The CLI is the primary surface; the MCP server is a fallback launched from the same binary (`aside mcp`). Install once, verify with fixtures, and never install or update implicitly from a workflow.

### Distribution

Aside ships via an official curl bootstrap installer — **not npm** and not a GitHub package. Run it through the packaged wrapper, which downloads the script, checks its sha256 against a pinned digest and runs it only on a match:

```bash
bash .skilled/skills/mcp-browser-use/mcp-aside-devtools/scripts/install.sh
```

A digest mismatch means Aside changed its installer. Read the new script before bumping `INSTALLER_SHA256` in the wrapper. The pin covers the script only, not the archive it downloads.

The Developer settings page inside the Aside app can also install, update, or reinstall the CLI.

### Two Surfaces After Install

| Surface | Launch | Use |
|---|---|---|
| CLI | `aside ...` | Agent tasks, deterministic REPL, account management |
| MCP server | `aside mcp` (stdio, spawned by the client) | Code Mode composition — the `aside` UTCP manual is registered in `.utcp_config.json` |

---

## 2. PREREQUISITES

### Platform Support

- **macOS or Linux on arm64 or x64.** Windows installs from the Aside app.
- An Aside account for sign-in (built-in models require an active cloud sign-in).
- A Linux host can drive an Aside app on another machine. That path needs a Pro or Max plan and the remote-sessions setting on in that app. Run `aside login` on the calling machine. Then select the device with `aside host use <device>`.

`--account`, `--profile`, `--host` and `--incognito` work on `aside`, `aside exec`, `aside repl` and `aside mcp`. There is no global `--session` flag. Continue a task with `aside session resume <id> "<prompt>"`. Pass `--agent <id>` and `--title "<task>"` on every task and every REPL call, so the user sees which agent is using their browser.

### Installer Environment Overrides

The installer honors: `ASIDE_CLI_VERSION`, `ASIDE_CLI_BASE_URL`, `ASIDE_CLI_INSTALL_DIR`, `ASIDE_CLI_BIN_DIR`. The packaged wrapper refuses `ASIDE_CLI_BASE_URL`, because it verifies the installer script and not the archive the script downloads. Default shim location: `~/.local/bin/aside` — ensure `~/.local/bin` is on `PATH`.

> Install-target layout note: research descriptions of the app-bundle layout diverge (`Aside CLI.app` vs `~/.aside/cli`); both trace to the same installer. Capture your installed layout as a fixture if you need to document it.

---

## 3. INSTALLATION

### Step 1: Install the CLI

```bash
bash .skilled/skills/mcp-browser-use/mcp-aside-devtools/scripts/install.sh
```

Or run the packaged wrapper (platform gate + no-op when already installed):

```bash
bash .skilled/skills/mcp-browser-use/mcp-aside-devtools/scripts/install.sh
```

### Step 2: Verify the binary

```bash
command -v aside
aside --version 2>&1
aside --help 2>&1     # save this output — the command surface is version-pinned
```

### Step 3: Sign in and select an account

Sign-in happens through the Aside app/account flow. Verify from the CLI:

```bash
aside account list 2>&1
aside account status 2>&1
aside account use <id>    # select when multiple accounts exist
```

Provider tiers (Settings > AI > Providers):
1. **Aside built-in** — plan-included models; requires active cloud sign-in (fails closed when signed out).
2. **Subscription** — OAuth reuse of ChatGPT Plus/Pro, Claude Pro/Max, GitHub Copilot.
3. **API (BYO key)** — Anthropic, OpenAI, OpenRouter, Google, xAI, Vercel AI Gateway, Cloudflare AI Gateway (keep working when signed out).

### Step 4: Understand the permission tiers before first use

- Task modes: `Default` (normal browser profile) or `Incognito`.
- Permission modes: **Read only / Guard (default) / Full access** — Full access never exposes saved password values to the agent.
- Layered Allow/Ask/Deny rules per agent and session; Deny wins.
- MFA, CAPTCHA, identity checks, vault unlock, and approvals pause tasks for a human — plan for resumable waiting.

### Step 5: Smoke test

```bash
aside repl --agent <id> --title "install smoke test" "await openTab('https://example.com'); console.log(page.url())" 2>&1
```

A working REPL round trip confirms the binary, the account context and the browser wiring. `aside repl` exits 1 when the code throws. If the result reports an unbound browser profile, list the profiles with `aside host profiles` and pass one with `--profile <id>`. That message is a binding state and not an auth failure.

---

## 4. CONFIGURATION (MCP VIA CODE MODE)

> **Registered.** The `aside` manual below is registered in `.utcp_config.json` and was registered on 2026-07-16. Verify it with jq and do not re-add it. The canonical snapshot lives in [`assets/utcp-aside-manual.md`](assets/utcp-aside-manual.md). Discovery was recorded on 2026-12-06 in [`references/discovery-fixture-2026-12-06.json`](references/discovery-fixture-2026-12-06.json).

The registered `manual_call_templates[]` entry:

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

Post-registration validation sequence:

1. `jq empty .utcp_config.json` — syntax gate.
2. Code Mode `search_tools({ task_description: "Aside browser automation", limit: 20 })`.
3. `tool_info()` on every intended callable. Discovery was recorded on 2026-12-06 against build `2.26.1206.512`, with the fixture in [`references/discovery-fixture-2026-12-06.json`](references/discovery-fixture-2026-12-06.json). The fixture lists the four bare MCP tool names: `exec`, `repl`, `browser_profiles` and `memory_search`. Code Mode registers them in the dotted `{manual}.{server}.{tool}` form, `aside.aside.exec`, `aside.aside.repl`, `aside.aside.browser_profiles` and `aside.aside.memory_search`, as the `list_tools()` run in [`references/aside-2-0-research-2026-12-06.md`](references/aside-2-0-research-2026-12-06.md) records. Inside `call_tool_chain` the TypeScript callable takes the underscore form `{manual}.{manual}_{tool}`, which gives `aside.aside_repl(args)`, `aside.aside_exec(args)`, `aside.aside_browser_profiles(args)` and `aside.aside_memory_search(args)`. Only `aside.aside_repl` was confirmed with `tool_info`, so confirm each callable before its first use.
4. Invoke only discovered callables inside `call_tool_chain()` with try/catch, explicit timeouts (the `repl` tool advertises 120 s), and cleanup in `finally`.

Notes: `env: {}` is correct, because auth comes from the signed-in CLI account and no transport credential exists. Resolve `command: "aside"` to an absolute path if the Code Mode server's PATH differs. Exactly **one** manual is registered, on purpose. A second manual for `aside mcp --memory` has no caller today, because the default server already searches memory and the CLI covers history. A second parallel browser manual needs a controlled multi-client test first. Never add a second `aside` manual without that test.

---

## 5. VERIFICATION

### One-Command Health Check

```bash
bash .skilled/skills/mcp-browser-use/mcp-aside-devtools/scripts/doctor.sh
```

### Full Verification Checklist

- [ ] Platform is macOS or Linux on arm64 or x64
- [ ] `command -v aside` returns a path
- [ ] `aside --version 2>&1` returns a version string
- [ ] `aside --help 2>&1` fixture captured for the installed version
- [ ] `aside guide` prints the usage guide for the installed build
- [ ] `aside account status 2>&1` shows a signed-in account (or BYO keys configured)
- [ ] REPL smoke test round-trips (or its binding error is understood)
- [ ] MCP handshake probe (`examples/mcp-handshake-probe.sh`) reports a protocol version and tool list
- [ ] `jq '.manual_call_templates[] | select(.name == "aside")' .utcp_config.json` returns the registered manual object
- [ ] No `aside update` or installer re-run happened without operator sign-off

---

## 6. TROUBLESHOOTING

| Symptom | Fix |
|---|---|
| `command not found: aside` | Add `~/.local/bin` to PATH; re-run the installer (operator-invoked) |
| Installer aborts | Confirm macOS or Linux on arm64 or x64. On Windows the CLI installs from the Aside app. |
| Built-in models fail | Signed out — `aside account use <id>` or re-sign-in; BYO keys unaffected |
| `not bound to a browser profile` | Binding state, not auth. Run `aside host profiles`, then pass an id with `--profile <id>`. MCP tools use `browser_profiles` and `profile_id`. See `references/troubleshooting.md`. |
| MCP tools differ from the documented four | Version drift. The four are `exec`, `repl`, `browser_profiles` and `memory_search`. Rediscover the inventory and save a new fixture. |

Full taxonomy: [`references/troubleshooting.md`](references/troubleshooting.md).

---

## 7. SOURCES

- https://docs.aside.com/help/developers (incl. `#use-mcp`)
- https://releases.aside.com/install.sh
- https://docs.aside.com/help/ai (provider tiers, sign-out behavior)
- https://docs.aside.com/help/security and https://docs.aside.com/help/tasks (permission modes)
