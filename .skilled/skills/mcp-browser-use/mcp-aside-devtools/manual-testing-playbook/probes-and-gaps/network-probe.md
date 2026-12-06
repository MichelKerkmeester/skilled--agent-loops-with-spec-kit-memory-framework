---
title: "ASD-013 -- Network capture probe (guarded)"
description: "This scenario validates the network-capture contract for `ASD-013`. It is a guarded probe for the request and response listeners on a bound page. Both listeners are recorded as registering on 2.26.1206.512, and no native HAR export exists in any outcome."
version: 1.0.5.0
---

# ASD-013 -- Network capture probe (guarded)

This document captures the realistic user-testing contract, current behavior, execution flow, source anchors, and metadata for `ASD-013`.

---

## 1. OVERVIEW

This scenario probes whether `page.on('request', ...)` and `page.on('response', ...)` yield structured network events on a bound page. A probe on 2.26.1206.512 recorded both listeners registering and delivering events. There is no typed `aside network` subcommand, and no native call produces a HAR file.

### Why This Matters

Users coming from `bdg network har <path>` will ask for network traces. Console lines are a separate read through `page.console.logs()`, which ASD-012 and ASD-026 cover. The recorded outcome is event delivery, not a HAR. A script collects request and response records and writes its own JSON file, and that file has to be named as script-assembled. On the 1.26 line both listeners threw, with an error that says the event is not supported and lists the supported page events. One guard per listener keeps the same script honest on both builds.

---

## 2. SCENARIO CONTRACT

Operators run the exact prompt and command sequence for `ASD-013` and confirm the expected signals without contradictory evidence.

- Objective: Attempt guarded request and response listeners around a page load. Record each listener's own outcome. When a listener registers, keep the events it delivered with method, status and URL only. When it throws, keep the error verbatim. Claim no native HAR export either way.
- Real user request: `"Can Aside show me which requests the page makes?"`
- Prompt: `Probe network event capture on a bound page through the aside REPL and report each listener outcome honestly, redacting headers and bodies.`
- Expected execution process: one REPL evaluation that opens its own tab, registers each guarded listener, navigates, and prints the result with `console.log`. A separate `aside repl` call starts with `page` null, and a top-level `return` value is never printed.
- Expected signals: a printed `listeners` map that reads `registered` or `UNSUPPORTED: <error>` for each event, plus a parseable array of the events the navigation produced.
- Desired user-visible outcome: A per-event verdict with redacted evidence, and a note that any saved file is script-assembled rather than a HAR export.
- Pass/fail: PASS for either honest outcome. FAIL if a listener is unguarded, the probe is skipped, the verdict overclaims, or headers, cookies or bodies reach the evidence.

---

## 3. TEST EXECUTION

### Prompt

- Prompt: `Probe network event capture on a bound page through the aside REPL and report each listener outcome honestly, redacting headers and bodies.`

### Commands

1. Precondition: ASD-006 passed, so `openTab()` works on this profile. Its tab does not carry over to this call, so the evaluation opens its own before registering listeners.
2. `bash:` single REPL evaluation with one guard per listener, capturing method, status and URL only:
   `aside repl --agent other --title "network probe" "await openTab('https://example.com'); const events = []; const listeners = {}; try { page.on('request', r => events.push({ kind: 'req', method: r.method?.(), url: r.url?.() })); listeners.request = 'registered'; } catch (e) { listeners.request = 'UNSUPPORTED: ' + e.message; } try { page.on('response', r => events.push({ kind: 'res', status: r.status?.(), url: r.url?.() })); listeners.response = 'registered'; } catch (e) { listeners.response = 'UNSUPPORTED: ' + e.message; } await page.goto('https://example.com/'); await sleep(1000); console.log(JSON.stringify({ listeners, events }))" 2>&1`
3. Read the printed object. `listeners` carries the per-event verdict. `events` carries what the navigation produced.

### Expected

- Recorded on 2.26.1206.512 on 2026-12-06: both listeners registered, and one `page.goto` produced two requests and two responses with status 200. That probe ran as an `aside repl --file` script, so the inline command above is not yet run on 2.26.1206.512 as written.
- Supported path: `listeners.request` and `listeners.response` both read `registered`, and `events` is a parseable array. Save it as a fixture with method, status and URL only, and name it a script-assembled event log.
- Unsupported path, the outcome on the 1.26 line: `UNSUPPORTED:` followed by the error that lists the supported page events. Save that error verbatim, because it belongs to that event.
- A different event count is not a failure. Check that the array parses and that each listener reports its own outcome.
- An empty output means the result was returned rather than logged. Exit 0 alone is not a signal, because the guards catch each listener error. `aside repl` exits 1 when code throws, so read the printed object rather than the exit code.

### Evidence

The full REPL transcript and, when a listener registered, the redacted event fixture. Confirm that no headers, cookies or bodies were captured. Record the build from `aside --version` with the fixture. Never copy cookie, memory or history values into the report.

### Pass / Fail

- **Pass**: either outcome, honestly evidenced, redaction intact, no HAR-export claim. The saved reason opens with `supported:` or `unsupported:`, so a PASS row in the report index never reads as a working HAR capture.
- **Fail**: a listener left unguarded, a skipped probe, an overclaimed verdict, or sensitive data in the evidence.

### Failure Triage

1. `events` is empty while both listeners read `registered`: record the timing and retry once with a longer wait. An empty-but-registered result is distinct from a listener failure and should be evidenced as such.
2. `page` is null or a binding error: the tab was not opened before the listeners, or the profile is unbound. Cross-reference ASD-006/ASD-010. A `This task is not bound to a browser profile.` message is a binding failure, not an auth failure. List profiles with `aside host profiles`, then pass one with `--profile <id>`.
3. An `UNSUPPORTED` message that names a null `page` is triage item 2, not an unsupported event.
4. A listener registered but a field you want is absent: record the record shape you saw and stop. Do not swap in a raw CDP call.
5. A request for a HAR file or a DevTools network panel: no call produces a HAR, and Aside has no raw CDP. Offer the redacted event log and say the script assembled it.

---

## 4. SOURCE FILES

### Playbook Sources

| File | Role |
|---|---|
| `manual-testing-playbook.md` | Root directory page and scenario summary |
| `devtools-parity/console-network-capture.md` | Console and network capture scenario, ASD-018 |

### Implementation And Test Anchors

| File | Role |
|---|---|
| `.skilled/skills/mcp-browser-use/mcp-aside-devtools/references/repl-api.md` | The network listeners and the missing HAR export |
| `.skilled/skills/mcp-browser-use/mcp-aside-devtools/references/troubleshooting.md` | Capability-gap fail-closed policy and redaction rules |
| `.skilled/skills/mcp-browser-use/mcp-aside-devtools/references/aside-2-0-research-2026-12-06.md` | Probe results recorded on 2.26.1206.512 |

---

## 5. SOURCE METADATA

- Group: PROBES AND GAPS
- Playbook ID: ASD-013
- Canonical root source: `manual-testing-playbook.md`
- Feature file path: `probes-and-gaps/network-probe.md`
