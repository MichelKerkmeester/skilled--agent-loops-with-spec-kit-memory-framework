---
title: "Console and Network Capture"
description: "Chrome-DevTools Console and Network panel parity in the aside repl on Aside 2.26.1206.512. page.console.logs() returns console lines and page.on('console') throws. page.on('request') and page.on('response') deliver network events. There is no native HAR export, so a script assembles its own JSON."
trigger_phrases:
  - "aside console capture"
  - "aside network capture"
  - "aside page.on request"
  - "aside har"
last_updated: "2026-12-06"
version: 1.0.5.0
---

# Console and Network Capture (DevTools parity)

## 1. OVERVIEW

Chrome DevTools' Console list and Network panel map onto Playwright calls in the `aside repl`. Earlier research flagged console and network capture as UNKNOWN, because Aside exposes no dedicated console or network tool. The discovery fixture ([`../../references/discovery-fixture-2026-07-16.json`](../../references/discovery-fixture-2026-07-16.json)) suggested the `page.on` listeners for console, request and response. The 1.26 line rejected all three.

**Recorded result on Aside 2.26.1206.512 (2026-12-06).** `page.on('console')` throws with: page event "console" is not supported. Read page.console.logs() instead. `page.console.logs()` returned one entry with `level`, `message` and `timestamp` after a `console.log` in the page. `page.on('request')` and `page.on('response')` registered. One `page.goto` after them produced two requests and two responses with status 200. Both captures work on this build, each through a different call.

Capability class: READ-ONLY. Listeners only observe. There is **no native HAR export** (contrast `bdg network har`). A script can collect request and response records from the two listeners and write its own JSON file. That file is assembled by the script. It is not a HAR that Aside produced.

---

## 2. HOW IT WORKS

Three rules govern the form below. Register the network listeners before the navigation that should produce the events. Read console lines with `page.console.logs()` after the page logs them. Keep the `page.on('console')` call inside a `try`/`catch` only to show the recorded failure.

Run the script from a file:

```bash
aside repl --agent other --title "console and network capture" --file capture.js
```

```js
await openTab('https://example.com');

const net = [];
let consoleListener = 'registered';

try {
  // The console event is unsupported on 2.x, so this call throws and the catch records the error
  page.on('console', () => {});
} catch (e) {
  consoleListener = 'UNSUPPORTED: ' + e.message;
}

// Both network events deliver, so register them before the navigation they should see
page.on('request', r => net.push({ phase: 'req', url: r.url(), method: r.method() }));
page.on('response', r => net.push({ phase: 'res', url: r.url(), status: r.status() }));

await page.evaluate(() => console.log('capture sentinel'));
await page.goto('https://example.com/');

const logged = await page.console.logs();
const consoleLines = logged.map(l => ({ level: l.level, message: l.message, timestamp: l.timestamp }));
console.log(JSON.stringify({ consoleListener, consoleLines: consoleLines.slice(0, 20), net: net.slice(0, 20) }));
```

The `page.on('console')` call throws on 2.26.1206.512. The `page.console.logs()` call returns the lines instead. Each console entry carries `level`, `message` and `timestamp`. The recorded run read two requests and two responses with status 200 through the two network listeners.

The 2026-12-06 run did not write the collected records to a file, so that step is Not yet run on 2.26.1206.512. A script that saves one may write it under `./artifacts/`. Name the result "Playwright event capture, HAR-equivalent assembled by the caller". Never call it a HAR export.

On the 1.26 line all three listeners threw. A script that must run on both builds wraps each listener in its own `try` and `catch` and reports the outcome per event.

Constraints: needs a bound tab. Redact cookies and credentials from saved evidence. Also redact request and response headers and bodies. Record names, urls and status codes only. Never claim parity with a dedicated console tool or with a native HAR file.

---

## 3. SOURCE FILES

### Implementation

| File | Layer | Role |
|---|---|---|
| `references/discovery-fixture-2026-07-16.json` | Fixture | Shows `page` is a Playwright `Page`, with `aside.aside.repl` as the only Aside browser tool on the 1.26 line |
| `references/discovery-fixture-2026-12-06.json` | Fixture | Records the default and memory MCP tool inventories on 2.26.1206.512 |
| `references/repl-api.md` | Reference | §5 records the console, network and HAR behavior on 2.26.1206.512 |
| `references/aside-2-0-research-2026-12-06.md` | Research record | §3 lists the REPL capture probe that was run on 2026-12-06 |
| `references/aside-online-research-2026-07-17.md` | Reference | Earlier build record. §8 moves console and network capture from UNKNOWN to pattern-documented for the 1.26 line |
| `references/troubleshooting.md` | Shared | §4 fail-closed policy for the console gap and the HAR gap |

### Validation And Tests

| File | Type | Role |
|---|---|---|
| `manual-testing-playbook/devtools-parity/console-log-capture.md` | Manual playbook | ASD-026 console read through `page.console.logs()` (SKIP-valid without a bound session) |
| `manual-testing-playbook/devtools-parity/console-network-capture.md` | Manual playbook | ASD-018 console and network event capture on 2.26.1206.512 (SKIP-valid without a bound session) |
| `manual-testing-playbook/probes-and-gaps/console-probe.md` | Manual playbook | ASD-012 guarded console probe on 2.26.1206.512, with the 1.26 line kept as history |
| `manual-testing-playbook/probes-and-gaps/network-probe.md` | Manual playbook | ASD-013 guarded network probe, with the HAR gap |

---

## 4. SOURCE METADATA

- Group: DevTools Parity
- Canonical catalog source: `feature-catalog.md`
- Feature file path: `devtools-parity/console-and-network-capture.md`

Related references:
- [cookies-and-storage.md](cookies-and-storage.md) covers page-visible cookie names and storage keys
- [performance-timing.md](performance-timing.md) covers timing measurement without a Lighthouse export
