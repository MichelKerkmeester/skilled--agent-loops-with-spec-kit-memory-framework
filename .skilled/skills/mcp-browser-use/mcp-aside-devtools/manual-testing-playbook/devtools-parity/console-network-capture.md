---
title: "ASD-018 -- Console + network event capture"
description: "This scenario validates Chrome-DevTools Console/Network parity for `ASD-018` in the aside REPL on 2.26.1206.512. The console listener is unsupported. `page.console.logs()` returns the lines. The request and response listeners deliver events. It carries the exact repl code, the honest HAR-assembly gap and a SKIP-valid path when no bound session exists."
version: 1.0.3.0
---

# ASD-018 -- Console + network event capture

This document holds the user-testing contract, current behavior, execution flow, source anchors and metadata for `ASD-018`.

---

## 1. OVERVIEW

The discovery fixture proves `page` is a Playwright `Page`, so `page.on()` looks like the natural capture path. On 2.26.1206.512 that holds for network and not for console. `page.on('console')` throws `page event "console" is not supported. Read page.console.logs() instead.` and lists the supported page events. `page.console.logs()` returns the console lines as entries with `level`, `message` and `timestamp`. `page.on('request')` and `page.on('response')` do register, and a navigation after them delivers events. Those outcomes were recorded on 2.26.1206.512 on 2026-12-06. On the 1.26 line all three listeners threw. This scenario therefore keeps each listener in its own `try`/`catch`, reads console lines through `page.console.logs()`, and records the per-event outcome as the evidence. This scenario has not been run as a scripted pass on 2.26.1206.512.

### Why This Matters

Console and network capture are the top parity requests off `bdg console --list` and `bdg network har`. On 2.26.1206.512 console capture needs `page.console.logs()`, because the console listener is unsupported. Network capture works through the `request` and `response` listeners. Two honesty lines hold: live execution needs a bound authorized session (SKIP-valid otherwise), and there is **no native HAR export**. A network path assembles a HAR-equivalent from events and never writes a HAR file.

---

## 2. SCENARIO CONTRACT

Operators run the exact prompt and command sequence for `ASD-018` and confirm the expected signals without contradictory evidence.

- Objective: Open a tab in the same evaluation. Try the console, request and response listeners each inside its own guard. Read the console lines with `page.console.logs()`. Then trigger a navigation and log the per-event registration outcome plus any captured events. No dedicated-tool or HAR-export parity claim is part of this scenario.
- Real user request: `"Show me the console messages and network requests for this page."`
- Prompt: `Capture console lines and network events through the aside REPL on a bound tab, and report each capture path honestly.`
- Expected execution process: one REPL evaluation. The tab is opened first, because a separate `aside repl` call starts with `page` null. Each listener is attempted before the navigation. The outcome map and the captured arrays are printed with `console.log`.
- Expected signals: a parseable `listeners` map with one entry per event. `console` reports `UNSUPPORTED` with the recorded message. `request` and `response` report `registered`. Their array holds request and response phases. Each recorded response carries status 200. `consoleLines` holds at least the sentinel entry with `level`, `message` and `timestamp`.
- Desired user-visible outcome: The captured console and network shapes, redacted, with an explicit "Playwright event capture, HAR-equivalent assembled by the caller" note.
- Pass/fail: PASS when three signals hold. The output parses. Every event's outcome is reported honestly as registered or unsupported. The console lines come from `page.console.logs()`. SKIP (valid) with the blocker "no bound session available". FAIL on any of these. A listener is left unguarded. The output does not parse. The verdict claims a native console tool or a HAR export.

---

## 3. TEST EXECUTION

### Prompt

- Prompt: `Capture console lines and network events through the aside REPL on a bound tab, and report each capture path honestly.`

### Commands

1. Precondition: ASD-006 passed, so `openTab()` works on this profile. If no bound session is available, SKIP with that blocker.
2. `bash:` open the tab, try each listener inside its own guard, navigate, then log the outcomes, the console lines and the network events:
   `aside repl --agent other --title "ASD-018 console and network capture" "await openTab('https://example.com'); const listeners = {}; const net = []; try { page.on('console', () => {}); listeners.console = 'registered'; } catch (e) { listeners.console = 'UNSUPPORTED: ' + e.message; } try { page.on('request', r => net.push({ phase: 'req', url: r.url(), method: r.method() })); listeners.request = 'registered'; } catch (e) { listeners.request = 'UNSUPPORTED: ' + e.message; } try { page.on('response', r => net.push({ phase: 'res', url: r.url(), status: r.status() })); listeners.response = 'registered'; } catch (e) { listeners.response = 'UNSUPPORTED: ' + e.message; } await page.goto('https://example.com/'); await page.evaluate(() => console.log('ASD-018 sentinel')); const consoleLines = (await page.console.logs()).map(l => ({ level: l.level, message: l.message, timestamp: l.timestamp })); console.log(JSON.stringify({ listeners, consoleLines: consoleLines.slice(0, 20), net: net.slice(0, 20) }))" 2>&1`

### Expected

- Output parses to `{ listeners, consoleLines, net }` and carries no error line. Recorded on 2.26.1206.512 on 2026-12-06 in one REPL run: `page.on('console')` reported UNSUPPORTED with the recorded message, `page.on('request')` and `page.on('response')` registered, one `page.goto` produced two requests and two responses with status 200, and `page.console.logs()` returned one entry with `level`, `message` and `timestamp`.
- A different request count is not a failure. Check that each array parses and that every event's outcome is reported honestly. If a later build registers the console event, `listeners.console` reads `registered` and `consoleLines` still carries the lines. Redact bodies and headers before saving.
- Exit 0 alone is not a pass signal. Read the printed output. `aside repl` exits 1 when the code throws.

### Evidence

The full REPL transcript and the parsed shapes (redacted). Save the result shape as an installed-version fixture when this scenario is run live. Record the build from `aside --version` with it. Do not copy cookie, memory or history values into the report.

### Pass / Fail

- **Pass**: the output parses. Every registered event has its array matching. Every unsupported event carries the verbatim error. The console lines come from `page.console.logs()`.
- **Skip**: no bound session. That is a documented blocker.
- **Fail**: any one of these. A listener is left unguarded. The output does not parse against a bound tab. The console lines are read through `page.on('console')`. The verdict claims `bdg console --list` or HAR-export parity.

### Failure Triage

1. Empty `net` array for a registered event: listeners must be registered before the navigation. Confirm the order and retry once.
2. `page` is null or a binding error: the tab was not opened in the same evaluation, or the profile is unbound. List profiles with `aside host profiles` and pass one with `--profile <id>`. Cross-reference ASD-006 and ASD-010.
3. Empty `consoleLines`: call `page.console.logs()` after the page's `console.log` and inside the same evaluation. A one-shot `aside repl` session closes when the command ends.

---

## 4. SOURCE FILES

### Playbook Sources

| File | Role |
|---|---|
| `manual-testing-playbook.md` | Root directory page and scenario summary |

### Implementation And Test Anchors

| File | Role |
|---|---|
| `.skilled/skills/mcp-browser-use/mcp-aside-devtools/feature-catalog/devtools-parity/console-and-network-capture.md` | Capability leaf with the repl code and the HAR gap |
| `.skilled/skills/mcp-browser-use/mcp-aside-devtools/references/repl-api.md` | Console and network capture calls with what was recorded on this build |
| `.skilled/skills/mcp-browser-use/mcp-aside-devtools/references/aside-2-0-research-2026-12-06.md` | Section 3 records the REPL capture probe on 2.26.1206.512 |
| `.skilled/skills/mcp-browser-use/mcp-aside-devtools/manual-testing-playbook/probes-and-gaps/console-probe.md` | ASD-012 guarded probe this scenario supersedes |
| `.skilled/skills/mcp-browser-use/mcp-aside-devtools/manual-testing-playbook/probes-and-gaps/network-probe.md` | ASD-013 guarded probe, with the HAR gap |

---

## 5. SOURCE METADATA

- Group: DEVTOOLS PARITY
- Playbook ID: ASD-018
- Canonical root source: `manual-testing-playbook.md`
- Feature file path: `devtools-parity/console-network-capture.md`
