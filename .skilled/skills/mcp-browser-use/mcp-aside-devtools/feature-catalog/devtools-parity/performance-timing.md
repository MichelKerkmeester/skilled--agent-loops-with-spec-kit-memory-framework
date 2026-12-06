---
title: "Performance Timing and Web Vitals"
description: "Chrome-DevTools Performance parity through the aside repl with page.evaluate over the Performance API: navigation timing, resource entries and paint metrics. The Lighthouse gap stays. Aside has no built-in Lighthouse audit, no trace recorder and no raw CDP, so a Lighthouse-parity run needs external tooling."
trigger_phrases:
  - "aside performance"
  - "aside web vitals"
  - "aside navigation timing"
  - "aside lighthouse"
last_updated: "2026-12-06"
version: 1.0.1.0
---

# Performance Timing and Web Vitals (DevTools parity)

## 1. OVERVIEW

Chrome DevTools' Performance panel and the Chrome DevTools MCP's `performance_start_trace` and `lighthouse_audit` map only PARTIALLY onto Aside. Timing metrics come from `page.evaluate` over the browser Performance API: navigation timing, resource entries and paint metrics. The default `aside mcp` server lists four tools on 2.26.1206.512: `exec`, `repl`, `browser_profiles` and `memory_search`. None of them runs a Lighthouse audit. A DevTools performance trace has no dedicated tool in that list.

That is the honest gap. Timing metrics through the Performance API are available. A Lighthouse score is not, so a Lighthouse-parity run needs external tooling, such as a separate Lighthouse run against the URL. A request for a Lighthouse score, for raw CDP or for an isolated browser instance routes to `mcp-chrome-devtools`, because Aside has none of the three.

Capability class: READ-ONLY. Measurement only. `page.evaluate` runs page-context JavaScript, and it was recorded on 2.26.1206.512 on 2026-12-06 inside the REPL capture probe. The Performance API calls in section 2 were not run. Not yet run on 2.26.1206.512. The Lighthouse gap rests on the recorded tool inventory and not on a failed call.

---

## 2. HOW IT WORKS

`page` starts unset. Open a tab inside the same evaluation with `openTab(url)`. A separate call must attach a tab first. `aside repl` exits 1 when the code throws, so read the output. Exit 0 alone is not a pass signal.

Run the code from a file:

```bash
aside repl --agent other --title "Measure page load timing" --file perf.js
```

```js
// Navigation timing (DevTools "Timing" / performance_start_trace analog, coarse)
const nav = await page.evaluate(() => {
  const [n] = performance.getEntriesByType('navigation');
  return n ? { ttfbMs: n.responseStart, domContentLoadedMs: n.domContentLoadedEventEnd, loadMs: n.loadEventEnd } : null;
});
console.log(JSON.stringify(nav));

// Paint / web-vitals-style metrics
const paint = await page.evaluate(() =>
  performance.getEntriesByType('paint').map(p => ({ name: p.name, startMs: p.startTime }))
);
console.log(JSON.stringify(paint)); // includes first-contentful-paint

// Slowest resources (Network waterfall analog, coarse)
const slow = await page.evaluate(() =>
  performance.getEntriesByType('resource')
    .map(r => ({ name: r.name, durationMs: Math.round(r.duration) }))
    .sort((a, b) => b.durationMs - a.durationMs).slice(0, 10)
);
console.log(JSON.stringify(slow));
```

Honest gap wording: report these as "Performance-API timing metrics", never as a Lighthouse score or a DevTools performance trace. If a Lighthouse-parity audit is required, state that Aside does not provide it and route to external Lighthouse tooling.

An empty `paint` list or a `loadMs` of 0 means the load event had not fired when the read ran. Register `page.on('load', fn)` before the `page.goto`, then read the entries after the listener fires. `load` is one of the supported page events that the `page.on('console')` error names. Report numbers and verdicts only. Keep cookie, memory and history values out of the report.

Not yet run on 2.26.1206.512.

---

## 3. SOURCE FILES

### Implementation

| File | Layer | Role |
|---|---|---|
| `references/discovery-fixture-2026-12-06.json` | Fixture | Records the default inventory of four tools on 2.26.1206.512, none for a Lighthouse audit or a trace |
| `references/repl-api.md` | Shared | §5 records `page.evaluate` and lists the supported page events |
| `references/troubleshooting.md` | Shared | §4 keeps the Lighthouse, raw CDP and isolated-instance gaps fail-closed |
| `references/aside-2-0-research-2026-12-06.md` | Research | §3 lists every probe that ran. No performance probe is among them |

### Validation And Tests

| File | Type | Role |
|---|---|---|
| `manual-testing-playbook/devtools-parity/performance-timing.md` | Manual playbook | ASD-020 Performance-API timing capture plus the Lighthouse-gap assertion. Not yet run on 2.26.1206.512. SKIP-valid without a bound session |

---

## 4. SOURCE METADATA

- Group: DevTools Parity
- Canonical catalog source: `feature-catalog.md`
- Feature file path: `devtools-parity/performance-timing.md`

Related references:
- [console-and-network-capture.md](console-and-network-capture.md) covers the `page.on('request')` and `page.on('response')` events for request-level timing
- [dom-inspection.md](dom-inspection.md) covers the `page.evaluate` primitive these metrics build on
