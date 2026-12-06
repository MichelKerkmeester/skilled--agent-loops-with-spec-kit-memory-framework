---
title: "mcp-aside-devtools: Feature Catalog"
description: "Unified capability inventory for the mcp-aside-devtools orchestrator on Aside 2.x: the task, repl, mcp, memory, install and troubleshoot domains plus the DevTools-parity family, mapped over the agent-task CLI, the deterministic REPL and the registered Aside MCP manual, with the mutation class and the evidence status of each capability."
trigger_phrases:
  - "aside"
  - "aside feature catalog"
  - "aside capabilities"
  - "aside chrome devtools parity"
last_updated: "2026-12-06"
version: 1.1.1.0
---

# mcp-aside-devtools: Feature Catalog

This document is the canonical capability inventory for the `mcp-aside-devtools` skill. The root catalog is the directory. It maps the Smart Router intent domains from `../ROUTER.md` onto the lanes the skill routes between: the natural-language agent task, the deterministic Playwright-style REPL, read-only memory and history, and the Aside MCP server through Code Mode. Every capability below traces to the packet's references, examples or playbook scenarios.

> **Registration status (read first).** The `aside` UTCP manual **is registered** in `.utcp_config.json`. The snapshot is [`../assets/utcp-aside-manual.md`](../assets/utcp-aside-manual.md). Code Mode `list_tools()` listed four registry names on 2026-12-06: `aside.aside.exec`, `aside.aside.repl`, `aside.aside.browser_profiles` and `aside.aside.memory_search`. The fixture is [`../references/discovery-fixture-2026-12-06.json`](../references/discovery-fixture-2026-12-06.json). Inside `call_tool_chain` the TypeScript form is `aside.aside_repl(args)`. Only that callable was confirmed with `tool_info()`, so confirm the other three before their first use. Rediscover in each session, because `tools.listChanged` is true.

> **Verification note.** The command surface and the MCP inventory are evidence for build `2.26.1206.512`, recorded on 2026-12-06. [`../references/aside-2-0-research-2026-12-06.md`](../references/aside-2-0-research-2026-12-06.md) says which claims were run, which were read from the installed help and which come from Aside's docs alone. Capture `aside --help` and run `tools/list` again before relying on a flag or a tool name.

---

## 1. OVERVIEW

Use this catalog as the inventory for the `mcp-aside-devtools` surface. The numbered sections group the capability areas, so a reader can move from the summary into one area without losing the lane context.

The surface has one prerequisite and four lanes. Everything depends on the **installed, signed-in `aside` binary**. The CLI installs on macOS and Linux, and a Linux host drives an Aside app on another machine through a remote host. Aside's own models fail closed when the account is signed out. From there the router picks a lane. A goal goes to `aside exec`. A deterministic step that must leave evidence goes to `aside repl`. The user's own context comes from `aside memory` and `aside history`. Work chained with other Code Mode tools goes through the registered `aside` manual.

Some things stay out of scope. This skill never installs or updates the binary implicitly. It never registers a second `aside` manual. It never invents typed subcommands: `aside navigate`, `aside dom`, `aside screenshot`, `aside console` and `aside network` do not exist. It never calls a script-assembled network log a HAR export. It never enables Computer Use.

### Capability class

Browser lanes act on live pages under the signed-in Aside account. Agent tasks and REPL steps are MUTATING on the browser side: tabs, navigation and form actions. They stay read-only against this workspace, except for artifact writes the operator directs. Diagnostics are READ-ONLY: `doctor.sh`, account status and the MCP handshake probe. Memory and history are READ-ONLY. A capability that no probe has run on `2.26.1206.512` says so in its own file.

### Capability areas

| Capability area | Intent role | Key constraint |
|---|---|---|
| Task | Outcome-oriented browser-agent goals, session control and remote hosts | Approval, MFA and CAPTCHA pauses are human-only boundaries |
| Repl | Deterministic browser steps that leave evidence, site skills and Sub-profiles | An artifact is proven by its bytes |
| Mcp | Code Mode composition through the registered `aside` manual | Four default tools on `2.26.1206.512`. Rediscover in each session |
| Memory | Read-only memory and history | Returned personal data stays out of the repository and out of reports |
| Install | Operator-invoked install, verification and diagnostics | Never install or update implicitly |
| Troubleshoot | Failure classification and recovery | PROFILE_UNBOUND is a binding state and never an auth failure |

---

## 2. TASK

Outcome-oriented browser-agent work. `aside exec` runs a natural-language goal under the signed-in account. The `aside session` group continues, redirects and ends a task. `--host` runs it on another machine.

| Feature | One-line description | Class | Canonical invocation |
|---|---|---|---|
| Direct agent task | Natural-language multi-step browser goal under the signed-in account | MUTATING (browser-side) | `aside exec --agent other --title "<task name>" "<task>"` |
| Session continuation | Continue a prior session | MUTATING (browser-side) | `aside session resume <id> "<prompt>"` |
| Run controls | Provider, model, permission mode, JSON result and timeout | MUTATING (browser-side) | `aside exec --json --timeout 5m ...` |
| Account and profile selection | Run under a chosen account and browser profile | MUTATING (browser-side) | `--account <id>`, `--profile <id>` |
| Session control | List, inspect, steer, queue, stop, archive and delete a session | MUTATING (Aside-side) | `aside session inspect <id>` |
| Remote hosts | Sign the CLI in and run a session on another machine | MUTATING (CLI host and account) | `aside host list`, `--host <id-or-name>` |

See [`task/agent-tasks.md`](task/agent-tasks.md) for the boundary rules and the pause model, [`task/session-control.md`](task/session-control.md) for the `aside session` group and the retry rule after a timeout, and [`task/remote-hosts.md`](task/remote-hosts.md) for hosts, `aside login` and Remote Control.

---

## 3. REPL

Deterministic proof steps. `aside repl` runs Playwright-style JavaScript for tabs, snapshots, screenshots and PDFs. Site skills and Sub-profiles live in the same sandbox.

| Feature | One-line description | Class | Canonical invocation |
|---|---|---|---|
| Deterministic browser steps | Playwright-style ES2023 REPL: `openTab(url)`, `snapshot(page)` | MUTATING (browser-side) | `aside repl --agent other --title "<task name>" "<JavaScript>"` |
| Evidence capture | Screenshot and PDF artifacts checked by their bytes, not by the tool response | MUTATING (writes artifacts) | One evaluation that opens the tab, writes the file under the session folder and reads it back with `fs` (ASD-007) |
| Site skills | Aside's ready-made recipes for sites it already knows how to drive | READ-ONLY to browse, MUTATING to install | `aside skills list`, `aside skills show <name>` |
| Sub-profiles | A separate cookie jar for a second account of one site | MUTATING (browser-side) | `subProfiles.create(name)`, then `openTab(url, { subProfile: name })` |

See [`repl/repl-evidence-capture.md`](repl/repl-evidence-capture.md) for the evidence lane and the artifact rule, [`repl/site-skills.md`](repl/site-skills.md) for the site skills and the operator-invoked `aside skills install`, and [`repl/sub-profiles.md`](repl/sub-profiles.md) for the Sub-profile lifetime and the 403 rule.

---

## 4. MCP

Code Mode composition. `aside mcp` is a local stdio process with no credential field. Its default mode lists four tools on `2.26.1206.512`. The registered `aside` manual makes them reachable from `call_tool_chain()` after discovery.

| Feature | One-line description | Class | Canonical invocation |
|---|---|---|---|
| Stdio handshake and discovery | `initialize` then `tools/list`. Four default tools: `exec`, `repl`, `browser_profiles` and `memory_search` | READ-ONLY | `bash examples/mcp-handshake-probe.sh` |
| Code Mode composition | Chain browser work with other Code Mode tools through the registered manual | MUTATING (browser-side) | `aside.aside_repl({ code, agent, title })`. Registry name `aside.aside.repl` |
| Profile selection | List browser profiles and bind a call to one | READ-ONLY to list | `browser_profiles`, then `profile_id` on `repl` or `exec` |

See [`mcp/mcp-transport-and-code-mode.md`](mcp/mcp-transport-and-code-mode.md) for the three server modes, the rediscovery mandate and the profile selection steps.

---

## 5. INSTALL

Operator-invoked setup and diagnostics: the official curl installer for macOS and Linux, the packaged wrapper and the read-only doctor.

| Feature | One-line description | Class | Canonical invocation |
|---|---|---|---|
| CLI install (operator-invoked) | Official curl bootstrap installer. The wrapper adds a platform gate, a pinned sha256 check and idempotency | MUTATING (host install) | `bash scripts/install.sh` |
| Health diagnostics | Read-only doctor: binary, version, account, MCP handshake, the four default tools and the registered manual | READ-ONLY | `bash scripts/doctor.sh` |
| CLI settings | Read the effective settings. The `save-sessions`, `computer-use` and `analytics` switches are operator-invoked | READ-ONLY to read, MUTATING to switch | `aside settings get` |
| CLI update (operator-invoked) | Check for and install the newest release | MUTATING (host install) | `aside update` |

See [`install/install-and-doctor.md`](install/install-and-doctor.md) for prerequisites, the preflight fixture discipline and the never-install-implicitly rule. See [`install/settings-and-update.md`](install/settings-and-update.md) for the settings group, the Computer Use switch and the updater.

---

## 6. TROUBLESHOOT

Failure classification and recovery. It separates binding, auth, transport, daemon and timeout failures, and it keeps the remaining capability gaps fail-closed.

| Feature | One-line description | Class | Canonical entry point |
|---|---|---|---|
| Error taxonomy and recovery | PROFILE_UNBOUND, signed-out, dead child, daemon outage, timed-out session and inventory drift | READ-ONLY | [`references/troubleshooting.md`](../references/troubleshooting.md) |
| Guarded capability probes | Console and network probes that record each listener's own outcome | READ-ONLY (probe) | Playbook ASD-012 and ASD-013 |

See [`troubleshoot/troubleshooting-recipes.md`](troubleshoot/troubleshooting-recipes.md) for the recovery sequences and the gaps that still fail closed.

---

## 7. DEVTOOLS PARITY

A family that mirrors the Chrome DevTools capability surface (`mcp-chrome-devtools`) through the one lane Aside exposes for structured browser work: the Playwright-style `page` API inside `aside repl`. On `2.26.1206.512` console lines come from `page.console.logs()`, and network events come from the `request` and `response` page events. `page.on('console')` still throws. Three gaps remain: **no native HAR export**, **no built-in Lighthouse audit** and **no raw CDP**. `page.context` is undefined, so context cookies stay a gap too. A request for one of these goes to `mcp-chrome-devtools`.

| Feature | One-line description | Class | Canonical repl pattern |
|---|---|---|---|
| DOM inspection and JS eval | Query, evaluate and read structure | READ-ONLY | `snapshot(page)`, `page.evaluate`, `page.$eval` |
| Screenshots and PDF | Page capture and print | MUTATING (artifacts) | `page.screenshot({ path })`, `page.pdf({ path })` |
| Console and network capture | Console lines and request and response events. No native HAR | READ-ONLY | `page.console.logs()`, `page.on('request')`, `page.on('response')` |
| Cookies and storage | Page-visible cookie names and storage keys | READ-ONLY read, MUTATING write | `page.evaluate` over `document.cookie` and `localStorage`. `page.context` is undefined |
| Performance timing | Navigation and paint metrics. No Lighthouse | READ-ONLY | `page.evaluate(performance.getEntriesByType(...))` |
| Navigation and multi-tab | Open, attach, navigate and enumerate. No parallel isolation | MUTATING (browser-side) | `openTab`, `attachActiveBrowserTab`, `page.goto`, `tabs` |

See [`devtools-parity/dom-inspection.md`](devtools-parity/dom-inspection.md), [`devtools-parity/screenshots-and-pdf.md`](devtools-parity/screenshots-and-pdf.md), [`devtools-parity/console-and-network-capture.md`](devtools-parity/console-and-network-capture.md), [`devtools-parity/cookies-and-storage.md`](devtools-parity/cookies-and-storage.md), [`devtools-parity/performance-timing.md`](devtools-parity/performance-timing.md) and [`devtools-parity/navigation-and-tabs.md`](devtools-parity/navigation-and-tabs.md).

### Chrome DevTools capability -> Aside repl pattern

Each DevTools capability with its Aside repl pattern and its evidence status on `2.26.1206.512`. `recorded` means a probe ran it on 2026-12-06. `not yet run` means the pattern is documented and no probe ran it on this build. `gap` means Aside has no equivalent.

| DevTools capability | Aside repl pattern | File(s) | Status |
|---|---|---|---|
| DOM query / Elements panel | `snapshot(page)`, `page.$eval` | [`devtools-parity/dom-inspection.md`](devtools-parity/dom-inspection.md) · ASD-016 | `snapshot` recorded. `$eval` not yet run |
| Console eval | `page.evaluate(() => ...)` | [`devtools-parity/dom-inspection.md`](devtools-parity/dom-inspection.md) · ASD-016 | recorded |
| Screenshot | `page.screenshot({ path })` | [`devtools-parity/screenshots-and-pdf.md`](devtools-parity/screenshots-and-pdf.md) · ASD-017 | recorded with `path` only. `fullPage`, `clip` and element capture not yet run |
| Print to PDF | `page.pdf({ path })` | [`devtools-parity/screenshots-and-pdf.md`](devtools-parity/screenshots-and-pdf.md) · ASD-017 | recorded with `path` only. `format` not yet run |
| Console capture | `page.console.logs()` | [`devtools-parity/console-and-network-capture.md`](devtools-parity/console-and-network-capture.md) · ASD-018, ASD-026 | recorded. `page.on('console')` throws |
| Network capture | `page.on('request')`, `page.on('response')` | [`devtools-parity/console-and-network-capture.md`](devtools-parity/console-and-network-capture.md) · ASD-018 | recorded |
| HAR export | none. A script can write its own JSON from the network events | [`devtools-parity/console-and-network-capture.md`](devtools-parity/console-and-network-capture.md) | **gap: no native HAR** |
| Cookies (read and inject) | none. `page.context` is undefined | [`devtools-parity/cookies-and-storage.md`](devtools-parity/cookies-and-storage.md) · ASD-019 | **gap: no context cookies**. Page-visible names through `document.cookie` |
| Web storage | `page.evaluate(() => localStorage / sessionStorage)` | [`devtools-parity/cookies-and-storage.md`](devtools-parity/cookies-and-storage.md) · ASD-019 | not yet run |
| Performance timing | `page.evaluate(performance.getEntriesByType(...))` | [`devtools-parity/performance-timing.md`](devtools-parity/performance-timing.md) · ASD-020 | not yet run |
| Lighthouse audit | none. External tooling required | [`devtools-parity/performance-timing.md`](devtools-parity/performance-timing.md) | **gap: no Lighthouse** |
| Navigate / page lifecycle | `page.goto`, `page.waitForLoadState` | [`devtools-parity/navigation-and-tabs.md`](devtools-parity/navigation-and-tabs.md) · ASD-021 | `goto` recorded. `waitForLoadState` not yet run |
| Multi-tab (single session) | `openTab`, `attachBrowserTab`, `tabs` | [`devtools-parity/navigation-and-tabs.md`](devtools-parity/navigation-and-tabs.md) · ASD-021 | `openTab` and `closeTab` recorded. The rest not yet run |
| Parallel isolated instances | none. One manual, one writer per account and profile | [`devtools-parity/navigation-and-tabs.md`](devtools-parity/navigation-and-tabs.md) | **gap: no isolation** |
| Viewport emulation | `page.setViewportSize(...)` | [`devtools-parity/navigation-and-tabs.md`](devtools-parity/navigation-and-tabs.md) | not yet run |
| Raw CDP domain access | none. Playwright-style API only | none | **gap: no CDP** |

---

## 8. MEMORY

The context lane. `aside memory` and `aside history` read the user's own stored context, so a task can find it before asking the user. Over MCP the default server carries `memory_search`, and `aside mcp --memory` carries four read-only tools with no browser control.

| Feature | One-line description | Class | Canonical invocation |
|---|---|---|---|
| Memory search | Read Aside's memory | READ-ONLY | `aside memory search "<query>" --json` |
| History search | Read what the user saw and did. Needs Context Awareness on | READ-ONLY | `aside history search "<query>"` |
| MCP memory mode | Four read-only memory and history tools | READ-ONLY | `aside mcp --memory` |

See [`memory/memory-and-history.md`](memory/memory-and-history.md) for the command groups, the memory-mode tool table and the private-data rule.

---

## 9. CAPABILITY COUNT SUMMARY

Each area maps to its per-feature files. The DevTools-parity family holds six leaves that mirror the Chrome DevTools surface through the repl.

| Section | Area | Capabilities | Per-feature file(s) |
|---|---|---|---|
| 2 | Task | 6 | [`task/agent-tasks.md`](task/agent-tasks.md), [`task/session-control.md`](task/session-control.md), [`task/remote-hosts.md`](task/remote-hosts.md) |
| 3 | Repl | 4 | [`repl/repl-evidence-capture.md`](repl/repl-evidence-capture.md), [`repl/site-skills.md`](repl/site-skills.md), [`repl/sub-profiles.md`](repl/sub-profiles.md) |
| 4 | Mcp | 3 | [`mcp/mcp-transport-and-code-mode.md`](mcp/mcp-transport-and-code-mode.md) |
| 5 | Install | 4 | [`install/install-and-doctor.md`](install/install-and-doctor.md), [`install/settings-and-update.md`](install/settings-and-update.md) |
| 6 | Troubleshoot | 2 | [`troubleshoot/troubleshooting-recipes.md`](troubleshoot/troubleshooting-recipes.md) |
| 7 | DevTools Parity | 6 | `devtools-parity/` (6 leaves) |
| 8 | Memory | 3 | [`memory/memory-and-history.md`](memory/memory-and-history.md) |
| **Total** | **6 areas + parity** | **28 capabilities** | **17 per-feature files** |

> The command surface is the one `aside --help` prints on the installed build, and [`../references/aside-cli-reference.md`](../references/aside-cli-reference.md) records it for `2.26.1206.512`. Nothing else may be invented. Two items are not yet run on that build: whether a fresh `aside mcp` process binds a profile without an explicit `profile_id`, and which permission mode the server inherits. The capability gaps (no native HAR export, no Lighthouse audit, no parallel isolation, no raw CDP, no context cookies) are documented in the DevTools-parity family.
