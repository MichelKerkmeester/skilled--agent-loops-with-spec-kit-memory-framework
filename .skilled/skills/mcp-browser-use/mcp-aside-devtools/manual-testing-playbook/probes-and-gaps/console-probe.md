---
title: "ASD-012 -- Console capture probe (guarded)"
description: "This scenario validates the console-capture gap for `ASD-012`. It is a guarded probe. The listener error and the `page.console.logs()` entry shape are both recorded on 2.26.1206.512, and no parity claim follows from either."
version: 1.0.5.0
---

# ASD-012 -- Console capture probe (guarded)

This document captures the realistic user-testing contract, current behavior, execution flow, source anchors, and metadata for `ASD-012`.

---

## 1. OVERVIEW

This scenario probes whether Playwright-style `page.on('console', ...)` works on a bound page inside the Aside REPL. There is no dedicated console tool on this build. A probe on 2.26.1206.512 recorded both halves of the answer. The listener throws, and `page.console.logs()` returns the entries.

That probe ran on 2.26.1206.512 on 2026-12-06 as one `aside repl --file` script that wrapped each call in its own `try` and `catch`. `page.on('console')` threw `page event "console" is not supported. Read page.console.logs() instead.` and listed the supported page events. The same run recorded `page.console.logs()` returning one entry with `level`, `message` and `timestamp` after a `console.log` in the page. That probe used a different sentinel text, so the single command in section 3 is not yet run on 2.26.1206.512 as written.

On the 1.26 line the listener threw the same way, and `page.console.logs()` was not run there.

### Why This Matters

Console capture is the most likely parity request from users coming off `bdg console --list`. Network capture is a separate path: `page.on('request')` and `page.on('response')` register on this build, and ASD-013 covers them. The rule is to probe and fail closed rather than promise parity. This scenario is that rule made executable, and its recorded outcome is the evidence.

---

## 2. SCENARIO CONTRACT

Operators run the exact prompt and command sequence for `ASD-012` and confirm the expected signals without contradictory evidence.

- Objective: Attempt a guarded console listener and a sentinel round trip on a bound page. Record the verbatim listener error and the entry shape `page.console.logs()` returns. Make no parity claim in either verdict.
- Real user request: `"Can Aside show me the page's console output?"`
- Prompt: `Probe console capture on a bound page through the aside REPL with a sentinel message and report supported/unsupported honestly.`
- Expected execution process: one REPL evaluation that opens its own tab, attempts the guarded listener, emits the sentinel in the page and prints the listener outcome and `JSON.stringify(await page.console.logs())` with `console.log`. A separate `aside repl` call starts with `page` null, and a top-level `return` value is never printed.
- Expected signals: the listener error line, then a printed JSON array with an entry whose `message` is the sentinel text and which carries `level` and `timestamp`.
- Desired user-visible outcome: A listener verdict with the exact error text, the entry the page printed, and confirmation that the one-shot session ended.
- Pass/fail: PASS for either honest listener outcome. FAIL if the probe is skipped, the listener is unguarded, or the verdict overclaims.

---

## 3. TEST EXECUTION

### Prompt

- Prompt: `Probe console capture on a bound page through the aside REPL with a sentinel message and report supported/unsupported honestly.`

### Commands

1. Precondition: ASD-006 passed, so `openTab()` works on this profile. Its tab does not carry over to this call, so the evaluation opens its own.
2. `bash:` run a single REPL evaluation that opens the tab, attempts the guarded listener, emits the sentinel and prints both results:
   `aside repl --agent other --title "console probe" "await openTab('https://example.com'); let unsupported = null; try { page.on('console', () => {}); } catch (e) { unsupported = 'LISTENER_UNSUPPORTED: ' + e.message; } console.log(unsupported || 'LISTENER_REGISTERED'); await page.evaluate(() => console.log('ASD-012 sentinel')); console.log(JSON.stringify(await page.console.logs()));" 2>&1`
3. Read both printed lines. The first is the listener outcome. The second is a JSON array of console entries.

### Expected

- Recorded on 2.26.1206.512 on 2026-12-06: the first line reads `LISTENER_UNSUPPORTED:` followed by `page event "console" is not supported. Read page.console.logs() instead.` The error also lists the supported page events. Save it verbatim.
- The second line is a JSON array. Expect an entry that carries `level`, `message` and `timestamp`, with the sentinel text as its `message`.
- Supported path, if a later build registers the listener: the first line reads `LISTENER_REGISTERED`, no error is saved, and the array is the capture evidence.
- An empty output means the result was returned rather than logged. `aside repl` exits 1 when the code throws. This command catches the listener error, so a listener failure still exits 0, and the printed text is what separates the two paths.

### Evidence

The full REPL transcript and the entry shape the printed array shows: `level`, `message` and `timestamp`. Note any truncation notice. Record the field names and the sentinel text only, and keep other page output out of the report.

### Pass / Fail

- **Pass**: an honest listener verdict with the verbatim error, the entry shape recorded and no `bdg console --list` parity claim. The saved reason opens with `supported:` or `unsupported:`, so a PASS row in the report index never reads as a working listener.
- **Fail**: probe skipped, listener left unguarded, or verdict claims capability beyond the evidence.

### Failure Triage

1. `page.evaluate` throws an argument error: record the exact call form and retry once with the simplest form.
2. `page` is null or a binding error: the tab was not opened in the same evaluation, or the profile is unbound. Cross-reference ASD-006 and ASD-010. A `This task is not bound to a browser profile.` message is a binding failure, not an auth failure. List profiles with `aside host profiles`, then pass one with `--profile <id>`.
3. The array is empty after the sentinel: reread `page.console.logs()` once after a short wait, and note the timing in the transcript.
4. The listener error points to `page.console.logs()`. The plain capture scenario is ASD-026 at `devtools-parity/console-log-capture.md`. This scenario records the listener failure and the entry shape only.

---

## 4. SOURCE FILES

### Playbook Sources

| File | Role |
|---|---|
| `manual-testing-playbook.md` | Root directory page and scenario summary |
| `devtools-parity/console-log-capture.md` | Plain console capture scenario, ASD-026 |

### Implementation And Test Anchors

| File | Role |
|---|---|
| `.skilled/skills/mcp-browser-use/mcp-aside-devtools/references/repl-api.md` | `page.console.logs()` shape and the listener error |
| `.skilled/skills/mcp-browser-use/mcp-aside-devtools/references/troubleshooting.md` | Capability-gap fail-closed policy |
| `.skilled/skills/mcp-browser-use/mcp-aside-devtools/references/aside-2-0-research-2026-12-06.md` | Probe results recorded on 2.26.1206.512 |

---

## 5. SOURCE METADATA

- Group: PROBES AND GAPS
- Playbook ID: ASD-012
- Canonical root source: `manual-testing-playbook.md`
- Feature file path: `probes-and-gaps/console-probe.md`
