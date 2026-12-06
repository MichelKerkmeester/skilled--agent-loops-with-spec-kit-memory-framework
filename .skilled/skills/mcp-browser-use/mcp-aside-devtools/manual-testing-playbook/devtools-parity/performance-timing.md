---
title: "ASD-020 -- Performance timing + Lighthouse gap"
description: "This scenario validates Chrome-DevTools Performance parity for `ASD-020`: page.evaluate over the Performance API through the aside REPL on Aside 2.x, and an explicit assertion of the honest Lighthouse gap, with a SKIP-valid path when no bound session exists. Not yet run on 2.26.1206.512."
version: 1.0.3.0
---

# ASD-020 -- Performance timing + Lighthouse gap

This document captures the realistic user-testing contract, current behavior, execution flow, source anchors, and metadata for `ASD-020`.

---

## 1. OVERVIEW

This scenario captures navigation-timing and paint metrics with `page.evaluate` over the Performance API. It also asserts the honest gap. Aside has no built-in Lighthouse audit and no raw CDP. Timing metrics are available. A Lighthouse score is not.

This scenario is not yet run on 2.26.1206.512.

### Why This Matters

Users coming off the Chrome DevTools MCP's `lighthouse_audit` and `performance_start_trace` will ask for a score or a trace. The packet must not fabricate one. This scenario proves the timing path that works and records the Lighthouse gap as a hard boundary. A request for a Lighthouse score or for raw CDP routes to `mcp-chrome-devtools`.

---

## 2. SCENARIO CONTRACT

Operators run the exact prompt and command sequence for `ASD-020` and confirm the expected signals without contradictory evidence.

- Objective: On a bound tab, return navigation timing and paint entries through the Performance API. State in the same answer that no Lighthouse score is produced.
- Real user request: `"How fast does this page load? Give me the timing metrics."`
- Prompt: `Capture Performance-API timing through the aside REPL on a bound tab and state the Lighthouse gap.`
- Expected execution process: one REPL evaluation that opens its own tab. A separate `aside repl` call starts with `page` unset.
- Expected signals: a parseable object with navigation timing (ttfb, dcl, load) and a paint array.
- Desired user-visible outcome: The timing metrics, plus an explicit note that no Lighthouse score is produced and that a Lighthouse audit needs external tooling.
- Pass/fail: PASS when the timing parses and the verdict states the Lighthouse gap. SKIP is valid with the blocker "no bound Aside session available". FAIL when the verdict claims a Lighthouse score or a trace.

---

## 3. TEST EXECUTION

### Prompt

- Prompt: `Capture Performance-API timing through the aside REPL on a bound tab and state the Lighthouse gap.`

### Commands

1. Precondition: ASD-006 passed, so `openTab()` works on this profile. If no bound session is available, SKIP with that blocker.
2. `bash:` open the tab and read the timing in the same evaluation:
   `aside repl --agent other --title "Measure page load timing" "await openTab('https://example.com'); const perf = await page.evaluate(() => { const [n] = performance.getEntriesByType('navigation'); return { nav: n ? { ttfbMs: Math.round(n.responseStart), dclMs: Math.round(n.domContentLoadedEventEnd), loadMs: Math.round(n.loadEventEnd) } : null, paint: performance.getEntriesByType('paint').map(p => ({ name: p.name, startMs: Math.round(p.startTime) })) }; }); console.log(JSON.stringify(perf))" 2>&1`

### Expected

- The output parses to `{ nav: { ttfbMs, dclMs, loadMs }, paint: [{ name: 'first-contentful-paint', startMs }] }`.
- The verdict says no Lighthouse score is produced and that a Lighthouse audit needs external tooling.
- `aside repl` exits 1 when the code throws. Read the output, since exit 0 alone is not a pass signal.
- A `loadMs` of 0 means the load event had not fired when the read ran. Re-run once and read the entries again.

### Evidence

The REPL transcript, the `aside --version` output from the same shell and the parsed timing JSON. Include the written Lighthouse-gap statement. The scenario is not yet run on 2.26.1206.512, so keep the build number with the result. Report timing numbers and the verdict only. Keep cookie, memory and history values out of the report.

### Pass / Fail

- **Pass**: timing parses and the verdict states the Lighthouse gap.
- **Skip**: no bound session, documented blocker.
- **Fail**: the verdict claims a Lighthouse score or a trace, or a genuinely bound tab returns an error.

### Failure Triage

1. Empty `paint` or a `loadMs` of 0: the load event had not fired when the read ran. Register `page.on('load', ...)` before a `page.goto` and read the entries after the listener fires.
2. `page` is null: the tab was not opened in the same evaluation. Open it with `openTab()` first.
3. A binding error that reads `This task is not bound to a browser profile.` is a binding failure and not an auth failure. List profiles with `aside host profiles` and pass one with `--profile <id>`. Then cross-reference ASD-006 and ASD-010.

---

## 4. SOURCE FILES

### Playbook Sources

| File | Role |
|---|---|
| `manual-testing-playbook.md` | Root directory page and scenario summary |

### Implementation And Test Anchors

| File | Role |
|---|---|
| `.skilled/skills/mcp-browser-use/mcp-aside-devtools/feature-catalog/devtools-parity/performance-timing.md` | Capability leaf with the repl code + Lighthouse gap |
| `.skilled/skills/mcp-browser-use/mcp-aside-devtools/references/repl-api.md` | REPL globals and the capture calls recorded on 2.x |
| `.skilled/skills/mcp-browser-use/mcp-aside-devtools/references/discovery-fixture-2026-12-06.json` | Recorded default inventory of four tools, none for Lighthouse or a trace |

---

## 5. SOURCE METADATA

- Group: DEVTOOLS PARITY
- Playbook ID: ASD-020
- Canonical root source: `manual-testing-playbook.md`
- Feature file path: `devtools-parity/performance-timing.md`
