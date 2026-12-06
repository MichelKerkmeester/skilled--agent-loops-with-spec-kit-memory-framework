---
title: "ASD-010 -- Profile binding"
description: "This scenario validates browser-profile binding for `ASD-010`. It focuses on listing browser profiles with the MCP `browser_profiles` tool. It then passes one returned `profileId` as `profile_id` to a `repl` call. A not-bound error is classified PROFILE_UNBOUND, not auth."
version: 1.0.4.0
---

# ASD-010 -- Profile binding

This document captures the realistic user-testing contract, current behavior, execution flow, source anchors and metadata for `ASD-010`.

---

## 1. OVERVIEW

This scenario lists the user's browser profiles with the `browser_profiles` MCP tool. It then passes one returned `profileId` as `profile_id` to a `repl` call that logs only the count from `listBrowserTabs()`. On build 2.26.1206.512 `repl` requires only `code`. The `title`, `agent` and `profile_id` inputs are optional. Pass `agent` and `title` anyway, as on the CLI, so the user sees who is using their browser and why. Pass `profile_id` to bind the call to a chosen profile. The MCP `repl` tool prints only `console.log` output, never a returned value, so the count is logged.

Not yet run on 2.26.1206.512. The probe that recorded the default tool inventory listed `browser_profiles` and did not call it.

### Why This Matters

On builds before 2.x a fresh `aside mcp` process could answer `This task is not bound to a browser profile. Open it in Aside browser and try again.` and no selection call existed. On 2.x a profile is chosen explicitly, so the message has a step to try. It is still a binding failure, classified PROFILE_UNBOUND, and never an auth failure. Misdiagnosing it as missing auth sends operators hunting for credentials that do not exist.

---

## 2. SCENARIO CONTRACT

Operators run the exact prompt and command sequence for `ASD-010` and confirm the expected signals without contradictory evidence.

- Objective: List browser profiles with the MCP `browser_profiles` tool. Pass one returned `profileId` as `profile_id` to a `repl` call that logs only the `listBrowserTabs()` count. Classify any binding error as PROFILE_UNBOUND and never as missing credentials.
- Real user request: `"The Aside MCP server says my task isn't bound to a browser profile. What is wrong?"`
- Prompt: `Call the browser_profiles tool, pass one returned profile_id to a repl call and log only the listBrowserTabs() count.`
- Expected execution process: spawn, handshake, tools/call(browser_profiles), tools/call(repl) with `profile_id`, then classification.
- Expected signals: a profile list, then a logged tab count. Or the binding-error text, classified PROFILE_UNBOUND.
- Desired user-visible outcome: The tab count when the call is bound. Otherwise the verbatim error with its classification and its fix, which is to pass a profile explicitly.
- Pass/fail: PASS if the profile list returns AND a tab count is logged through a call that passed `profile_id`. PASS also if the error appears AND is classified PROFILE_UNBOUND. FAIL if the result text is empty, which means the code returned instead of logging. FAIL also if the report blames authentication.

---

## 3. TEST EXECUTION

### Prompt

- Prompt: `Call the browser_profiles tool, pass one returned profile_id to a repl call and log only the listBrowserTabs() count.`

### Commands

1. Spawn and handshake as in ASD-008, then send:
   `tools/call` → `{"name":"browser_profiles","arguments":{}}`
2. Read one returned `profileId`, then send:
   `tools/call` → `{"name":"repl","arguments":{"title":"profile binding probe","agent":"other","profile_id":"<PROFILE_ID>","code":"const bindingTabs = await listBrowserTabs(); console.log(JSON.stringify({ tabCount: bindingTabs.length }))"}}`
3. CLI equivalent: run `aside host profiles` and read the ids, then:
   `aside repl --agent other --title "profile binding probe" --profile <id> "const bindingTabs = await listBrowserTabs(); console.log(JSON.stringify({ tabCount: bindingTabs.length }))"`
4. Capture the result text and close the process.

### Expected

- Step 1: a profile list returns. `browser_profiles` takes no input. Each entry carries an id to pass as `profile_id`.
- Step 2: the result text carries `{"tabCount":<n>}` with n >= 0. Only the count is logged, so no tab title or URL from the user's browser lands in the evidence.
- Step 3: the CLI path logs the same shape. `aside repl` exits 1 when the code throws, so read the exit code with the output.
- Step 4: clean shutdown, no leaked process

### Evidence

The JSON-RPC transcript with tool names and input keys, the logged `{"tabCount":<n>}`, the verbatim error text when it appears, the classification statement and the leak check. Never paste a tab title, a URL, a cookie, a memory value or a history value into the report.

### Pass / Fail

- **Pass**: profile list returned AND a tab count logged through a call that passed `profile_id`. PASS also when the binding error is reproduced AND classified PROFILE_UNBOUND.
- **Fail**: empty result text (the value was returned, not logged). Also a report that blames authentication. Also a report that carries a tab title or a URL.

### Failure Triage

1. If the call prints `This task is not bound to a browser profile. Open it in Aside browser and try again.`, classify PROFILE_UNBOUND. It is a binding failure and never an auth failure. Confirm the Aside app is running and signed in. List the profiles with `aside host profiles` or the MCP `browser_profiles` tool. Pass one with `--profile <id>` or `profile_id`. Stop if it persists and surface the error verbatim.
2. If `tools/list` has no `browser_profiles`: the inventory drifted. Re-run `initialize` and `tools/list`, save a new dated fixture, then re-run the scenario.
3. If the result text is empty: the code used `return`. The MCP `repl` tool prints only `console.log` output.
4. If the call times out: cross-reference ASD-008 (transport) before classifying anything.

---

## 4. SOURCE FILES

### Playbook Sources

| File | Role |
|---|---|
| `manual-testing-playbook.md` | Root directory page and scenario summary |

### Implementation And Test Anchors

| File | Role |
|---|---|
| `.skilled/skills/mcp-browser-use/mcp-aside-devtools/references/mcp-wiring.md` | Profile selection steps and the recorded default-mode tool inventory |
| `.skilled/skills/mcp-browser-use/mcp-aside-devtools/references/troubleshooting.md` | PROFILE_UNBOUND taxonomy entry and its recovery |
| `.skilled/skills/mcp-browser-use/mcp-aside-devtools/references/repl-api.md` | `listBrowserTabs()` status and the `console.log()` output rule |
| `.skilled/skills/mcp-browser-use/mcp-aside-devtools/references/aside-2-0-research-2026-12-06.md` | Probes run, and which tools were listed but not called |
| `.skilled/skills/mcp-browser-use/mcp-aside-devtools/references/discovery-fixture-2026-12-06.json` | Recorded tool inventory this scenario reads |

---

## 5. SOURCE METADATA

- Group: MCP TRANSPORT
- Playbook ID: ASD-010
- Canonical root source: `manual-testing-playbook.md`
- Feature file path: `mcp-transport/unbound-profile-error.md`
