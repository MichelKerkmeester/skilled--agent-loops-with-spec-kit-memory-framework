---
title: "ASD-021 -- Navigation + multi-tab management"
description: "This scenario validates Chrome-DevTools page-lifecycle parity for `ASD-021`: browser-profile binding, then listBrowserTabs/openTab/attachActiveBrowserTab, page.goto with waitForLoadState and the session tabs count through the aside REPL, with the isolation gap noted and a SKIP-valid path when no bound session exists."
version: 1.0.2.0
---

# ASD-021 -- Navigation + multi-tab management

This document captures the realistic user-testing contract, current behavior, execution flow, source anchors and metadata for `ASD-021`.

---

## 1. OVERVIEW

This scenario exercises the tab and navigation surface on build 2.26.1206.512. It lists the user's open tabs with `listBrowserTabs()`, opens a tab with `openTab()` or attaches one with `attachActiveBrowserTab()`, navigates with `page.goto` and `page.waitForLoadState` and prints the session `tabs` count.

Not every helper here was called on this build. `listBrowserTabs()` and `attachActiveBrowserTab()` exist as functions and were not called. `tabs` comes from `aside guide repl` only. The REPL API reference records the status of each.

Aside has no parallel isolated-instance model. This scenario tests the multi-tab path that exists and records that gap in the same result.

### Why This Matters

The Chrome DevTools MCP's `new_page`, `select_page` and `navigate_page` calls map onto Aside's single-session multi-tab helpers. Aside registers one `aside` manual. A second parallel manual needs a controlled multi-client test first. There is also no isolated browser instance. This scenario tests the multi-tab path that exists and records the isolation gap beside it.

---

## 2. SCENARIO CONTRACT

Operators run the exact prompt and command sequence for `ASD-021` and confirm the expected signals without contradictory evidence.

- Objective: Bind a browser profile, then list the open tabs, open or attach one tab, navigate it, print the session tab count and state the no-parallel-isolation gap.
- Real user request: `"Open the pricing page in a new tab and confirm both tabs are there."`
- Prompt: `Manage tabs and navigate through the aside REPL: enumerate, open or attach, goto and list session tabs.`
- Expected execution process: `listBrowserTabs`, then `openTab` or attach, then `page.goto` with `waitForLoadState`, then read `tabs`.
- Expected signals: `page.url()` shows the navigated page and `tabs.length` is at least 1.
- Desired user-visible outcome: The navigated URL and the tab count, plus a "no parallel isolated instances" note.
- Pass/fail: PASS when navigation and enumeration both hold. SKIP is valid with the blocker `no bound Aside session available`. FAIL on an error against a genuinely bound profile.

---

## 3. TEST EXECUTION

### Prompt

- Prompt: `Manage tabs and navigate through the aside REPL: enumerate, open or attach, goto and list session tabs.`

### Commands

1. Precondition: the Aside app is running, the account is signed in and a browser profile is chosen. List the profiles with `aside host profiles` and pass the chosen id as `--profile <id>`. Run `aside guide repl` once, because it is the guide for the installed build. If the call reports `This task is not bound to a browser profile.`, record it as PROFILE_UNBOUND and cross-reference ASD-010.
2. `bash:` enumerate, open, navigate and print the count:
   `aside repl --agent other --title "navigation multi tab" "const open = await listBrowserTabs(); const p = await openTab('https://example.com'); await p.goto('https://example.com/'); await p.waitForLoadState('networkidle'); console.log(JSON.stringify({ openBefore: open.length, url: p.url(), sessionTabs: tabs.length }))" 2>&1`
3. Read the printed JSON. Check `url` against `example.com` and check that `sessionTabs` is at least 1.

### Expected

- Step 2 prints one JSON object with `openBefore` at least 0, `url` matching `/example\.com/` and `sessionTabs` at least 1.
- `openTab` is recorded in the REPL API table. `listBrowserTabs()` and `attachActiveBrowserTab()` exist as functions on 2.26.1206.512 and were not called, so record their result shape on the first run.
- `page.goto` was recorded on 2.26.1206.512 on 2026-12-06 inside the capture probe, where it produced two requests and two responses with status 200. The full command in step 2 is not yet run on 2.26.1206.512.
- `tabs` comes from `aside guide repl` only, so its count is a documented expectation rather than a recorded one.
- `openTab` waits until the page is interactive, so no `sleep()` belongs right after it.
- Exit 1 means the REPL code threw. Exit 0 alone is not proof, because a wrong value still exits 0.

### Evidence

The full REPL transcript and the parsed JSON. Add the written note that one account and profile carries one writer at a time and that Aside offers no parallel isolated instances. The tab here is example.com, so its values are safe to record. Keep page values read from a signed-in site out of every report.

### Pass / Fail

- **Pass**: `page.url()` shows the navigation, `tabs` is enumerated and the isolation note is written.
- **Skip**: no bound session, with the documented blocker `no bound Aside session available`.
- **Fail**: an error against a genuinely bound profile or a verdict that claims parallel isolated instances.

### Failure Triage

1. `This task is not bound to a browser profile.`: PROFILE_UNBOUND, which is a binding state and never an auth failure. Confirm the Aside app is running and signed in. List the profiles with `aside host profiles` and pass one with `--profile <id>`. Cross-reference ASD-010.
2. `page` is unset or a binding error: `page` starts unset and a one-shot `aside repl` call closes its session when the command ends. Open the tab in the same command that reads it.
3. `openTab` hang: `openTab` waits until the page is interactive and a call times out after 120 seconds. Record the timeout and retry once against a lighter URL.
4. `waitForLoadState` is not yet run on 2.26.1206.512. Record its call form and its result the first time it runs.
5. `attachActiveBrowserTab()` returns a tab the user is working in: never attach to the user's active tab for a step that changes something. Work in a tab opened with `openTab` and close it with `closeTab`.
6. Exit 1: the code threw. Read the error text before any retry, because a throw and a wrong value need different fixes.

---

## 4. SOURCE FILES

### Playbook Sources

| File | Role |
|---|---|
| `manual-testing-playbook.md` | Root directory page and scenario summary |

### Implementation And Test Anchors

| File | Role |
|---|---|
| `.skilled/skills/mcp-browser-use/mcp-aside-devtools/feature-catalog/devtools-parity/navigation-and-tabs.md` | Capability leaf with the repl code + isolation gap |
| `.skilled/skills/mcp-browser-use/mcp-aside-devtools/manual-testing-playbook/repl-evidence/repl-open-tab.md` | ASD-006 baseline deterministic tab open |
| `.skilled/skills/mcp-browser-use/mcp-aside-devtools/references/repl-api.md` | Tab globals, the recorded status of each and the 120-second timeout |
| `.skilled/skills/mcp-browser-use/mcp-aside-devtools/references/session-management.md` | Concurrency posture and browser-profile selection |
| `.skilled/skills/mcp-browser-use/mcp-aside-devtools/references/troubleshooting.md` | The PROFILE_UNBOUND state and its recovery path |
| `.skilled/skills/mcp-browser-use/mcp-aside-devtools/references/aside-2-0-research-2026-12-06.md` | Section 3 records the REPL capture probe |

---

## 5. SOURCE METADATA

- Group: DEVTOOLS PARITY
- Playbook ID: ASD-021
- Canonical root source: `manual-testing-playbook.md`
- Feature file path: `devtools-parity/navigation-multi-tab.md`
