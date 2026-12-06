---
title: Aside 2.0 Research Record (2026-12-06)
description: Sources and probe results behind this skill's Aside 2.x claims, recorded against build 2.26.1206.512, with what was run, what was only read and what stayed unverified.
trigger_phrases:
  - "aside 2.0 research"
  - "aside 2.0 changes"
  - "aside v2 probe results"
importance_tier: normal
contextType: research
version: 1.0.0.0
---

# Aside 2.0 Research Record (2026-12-06)

Where each Aside 2.x claim in this skill came from, and how strong the evidence is.

---

## 1. OVERVIEW

### Purpose

Aside 2.0 was announced on 2026-12-04. This record covers the pass that moved the skill from build `1.26.626.1517` to `2.26.1206.512`. It replaces [aside-online-research-2026-07-17.md](./aside-online-research-2026-07-17.md) as the current record. That file stays as the record of the earlier build.

### When to Use

- Checking how a claim in the skill was established
- Deciding whether a claim needs a fresh probe after an Aside update

### Evidence Labels

- **Run**: a command or call executed on this machine on 2026-12-06, with its output read.
- **Help**: printed by the installed `aside --help`, `aside <command> --help`, `aside guide` or `aside guide repl`.
- **Docs**: read on docs.aside.com or aside.com and not exercised.

---

## 2. WHAT CHANGED FROM 1.26 TO 2.26

| Area | Build 1.26.626.1517 | Build 2.26.1206.512 | Evidence |
|---|---|---|---|
| Subcommands | `account`, `exec`, `repl`, `mcp` | Adds `session`, `host`, `login`, `logout`, `memory`, `history`, `skills`, `guide`, `settings`, `update` | Help |
| Continuing a task | Global `--session <id>` | `aside session resume <id>`. No `--session` flag | Help |
| `--account` on `repl` and `mcp` | Not offered | Offered, with `--profile`, `--host`, `--incognito` | Help |
| New run flags | None of these | `--agent`, `--title`, `--json`, `--timeout`, `--permission`, `--incognito`, `--host`, `--profile` | Help |
| `--effort` and `--speed` | No `max`, no `ultrafast` | Adds `max` and `ultrafast` | Help |
| MCP default tools | `repl` only, `title` required | `exec`, `repl`, `browser_profiles`, `memory_search`. `repl` requires only `code` | Run |
| MCP modes | One | Default, `--memory`, `--computer-use` | Run for the first two, Help for the third |
| Console capture | `page.on('console')` threw. `page.console.logs()` not run | `page.on('console')` throws. `page.console.logs()` returns lines | Run |
| Network events | `page.on('request' \| 'response')` threw | Both deliver events | Run |
| `page.context` | Undefined | Undefined | Run |
| Installer platforms | macOS only | macOS and Linux | Run (read of the official installer's platform gate) |
| Installer digest | Pinned in `scripts/install.sh` | The pinned digest still matches the published installer | Run |

---

## 3. PROBES RUN

All on 2026-12-06, signed in, Aside app running, against `https://example.com`.

**MCP inventory.** A stdio `initialize` and `tools/list` against `aside mcp` and `aside mcp --memory`. Result: [`discovery-fixture-2026-12-06.json`](./discovery-fixture-2026-12-06.json). The Computer Use mode was not started.

**Code Mode registry.** `list_tools()` returned `aside.aside.browser_profiles`, `aside.aside.repl`, `aside.aside.memory_search` and `aside.aside.exec`.

**REPL capture.** One `aside repl --file` run that opened a tab and tried each call inside its own `try` and `catch`:

- `page.on('console')` threw `page event "console" is not supported. Read page.console.logs() instead.` and listed the supported events.
- `page.console.logs()` returned one entry with `level`, `message` and `timestamp` after a `console.log` in the page.
- `page.on('request')` and `page.on('response')` registered. A following `page.goto` produced two requests and two responses with status 200.
- `page.context` was undefined.
- `snapshot(page, { interactive: true })` returned an object with the keys `tree`, `refs` and `diff`.
- `page.screenshot({ path: './artifacts/probe.png' })` wrote 84,637 bytes that start with the PNG signature.
- `page.pdf({ path: './artifacts/p.pdf' })` wrote a file that starts with `%PDF`.
- `subProfiles` was an object. `annotatedScreenshot`, `attachActiveBrowserTab`, `listBrowserTabs`, `fetch` and `display` were functions. None was called.
- The session folder was under `~/.aside/u/0/sessions/`.

**REPL result shape.** `aside repl --json "console.log(1+1)"` printed a `run` object with `content`, `error` and `elapsedMs`.

**Read-only CLI.** `aside session list`, `aside settings get`, `aside host status`, `aside skills list`, and `aside account status` through the doctor.

---

## 4. READ AND NOT RUN

- The `aside exec --json` result shape and the meaning of each `outcome` value. Docs.
- Session `resume`, `steer`, `queue`, `stop`, `archive` and `delete`. Help.
- `aside memory` and `aside history` output. Help. They were not run, to keep the user's memory and history out of this record.
- Remote Control and `aside login`. Help and Docs.
- Sub-profile behavior, lifetime and the 403 rule. Help.
- Site skills beyond their names. Help.
- The 15-minute deletion of unsaved sessions and the seven-day `tmp/` purge. Docs.
- Permission modes in the app, the sandbox, Aside Vault agent access and the advisory nature of "Ask first". Docs.
- Environment variables. Docs.
- Computer Use. Help and Docs.

---

## 5. PRODUCT CHANGES IN 2.0 THAT TOUCH THIS SKILL

From the changelog entry of 2026-12-04 and the components changelog. All Docs.

- **Agent Activity** shows live views of every tab an agent controls, and a cursor shows what Aside is doing. Tabs an agent opens from the CLI or MCP appear there as of 2026-12-06.
- **Sub-profiles** let agents work across several accounts of one site.
- **Browser automation** is described as up to eight times faster with 30 percent less memory. Not measured here.
- **Sync** covers chat history and memory across devices. Memory sync is standard account sync, not vault encryption.
- **Aside Agent**, cloud agents that use the user's browser, is in early access. Out of this skill's scope.
- **Hosted connectors removed**: Notion, Linear, Jira and Confluence, Sentry, PostHog, Airtable, Stripe and others. Gmail, Google Calendar, Slack, Microsoft 365 and the user's own MCP servers remain.
- **Aside's own skill.** `aside skills install` writes an `aside-browser` skill into coding agents. It tells the agent to prefer Aside over other browser tools and to read `aside guide`. Inside this repository the `mcp-browser-use` hub decides the browser mode, and `aside guide` is read as the freshest usage source.

---

## 6. OPEN ITEMS

- The three TypeScript callables other than `aside.aside_repl` were not confirmed with `tool_info()`.
- Working beside the user (background tabs, focus) was measured on `1.26.626.1517` only.
- No agent task was started in this pass, so the `exec` lane rests on Help and Docs.
- The Computer Use mode was not started.

---

## 7. REFERENCES AND RELATED RESOURCES

- [aside-cli-reference.md](./aside-cli-reference.md), [repl-api.md](./repl-api.md), [mcp-wiring.md](./mcp-wiring.md), [session-management.md](./session-management.md), [troubleshooting.md](./troubleshooting.md)
- <https://aside.com/changelog/261204>, <https://docs.aside.com/help/developers>, <https://docs.aside.com/help/security>, <https://docs.aside.com/help/memory>, <https://docs.aside.com/help/context-awareness>
