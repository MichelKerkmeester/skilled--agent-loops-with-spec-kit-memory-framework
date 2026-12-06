---
title: "ASD-026 -- Console log capture"
description: "This scenario validates Console-panel parity for `ASD-026` through `page.console.logs()` in the aside REPL: one evaluation opens example.com, logs a sentinel from the page and prints the captured entries with their level and timestamp."
version: 1.0.0.0
---

# ASD-026 -- Console log capture

This document captures the realistic user-testing contract, current behavior, execution flow, source anchors and metadata for `ASD-026`.

---

## 1. OVERVIEW

This scenario reads console lines with `page.console.logs()` in one `aside repl --agent other --title "console capture"` evaluation. It opens `https://example.com`, logs `ASD-026 sentinel` from the page, then prints the entries as JSON. A probe recorded the entry shape on 2.26.1206.512 on 2026-12-06, with a different sentinel text. That probe ran from a script file, so the single command below is not yet run on 2.26.1206.512 as written.

### Why This Matters

`page.on('console')` still throws on 2.x with: page event "console" is not supported. Read page.console.logs() instead. So `page.console.logs()` is the only console read path. Its entry shape is what a caller has to parse. Console lines from a signed-in page can hold personal data, so this scenario uses example.com only.

---

## 2. SCENARIO CONTRACT

Operators run the exact prompt and command sequence for `ASD-026` and confirm the expected signals without contradictory evidence.

- Objective: In one `aside repl` evaluation, open `https://example.com`, log `ASD-026 sentinel` from the page and print the captured console entries.
- Real user request: `"What did this page print to the console?"`
- Prompt: `Read the console lines of a page with page.console.logs() in the aside REPL and report the entry shape.`
- Expected execution process: one REPL evaluation. The tab opens first, then the page logs the sentinel, then the entries print as JSON.
- Expected signals: a printed JSON array with one entry whose `message` is `ASD-026 sentinel`. That entry carries `level` and `timestamp`.
- Desired user-visible outcome: The entry shape for the sentinel line, with its level and its timestamp. No value from a signed-in page appears.
- Pass/fail: PASS when the sentinel entry comes back with `level` and `timestamp`. FAIL on an empty result, a missing field or a throw.

---

## 3. TEST EXECUTION

### Prompt

- Prompt: `Read the console lines of a page with page.console.logs() in the aside REPL and report the entry shape.`

### Commands

1. Precondition: the Aside app is running. Run `aside guide repl` once in the session, because it is the guide for the installed build.
2. `bash:` one evaluation opens the tab, logs the sentinel from the page and prints the entries:
   `aside repl --agent other --title "console capture" "await openTab('https://example.com'); await page.evaluate(() => console.log('ASD-026 sentinel')); console.log(JSON.stringify(await page.console.logs()))" 2>&1`
3. Read the printed JSON. Find the entry whose `message` is `ASD-026 sentinel` and check it for `level` and `timestamp`.

### Expected

- Step 2 prints a JSON array. One entry has `message` equal to `ASD-026 sentinel`, with a `level` and a `timestamp`.
- The probe recorded on 2.26.1206.512 on 2026-12-06 returned one entry with `level`, `message` and `timestamp` after a `console.log` in the page. It used a different sentinel text.
- Exit 1 means the REPL code threw. Exit 0 alone is not proof, because an empty array still exits 0.

### Evidence

The REPL transcript and the printed JSON. Record the entry count, the `level` and the `timestamp` of the sentinel entry. Keep every other console value out of the report, because console lines can hold personal data.

### Pass / Fail

- **Pass**: an entry for `ASD-026 sentinel` that carries `level` and `timestamp`.
- **Fail**: no entry with that message. An entry without `level` or `timestamp`. A throw against a working tab.

### Failure Triage

1. `page` is null or a binding error: `page` starts unset, so the tab must open in the same evaluation. Confirm the `openTab('https://example.com')` call ran first.
2. `page.on('console')` throws: that is expected on this build. The error names the supported events and points at `page.console.logs()`. Switch the read to `page.console.logs()`.
3. An empty array: the page `console.log` did not run before the read. Confirm the `page.evaluate` call finished first, then retry once.
4. `This task is not bound to a browser profile.` is a binding failure. It is not an auth failure.
5. Exit 1: the code threw. Read the error text before any retry, because a throw and an empty result need different fixes.

---

## 4. SOURCE FILES

### Playbook Sources

| File | Role |
|---|---|
| `manual-testing-playbook.md` | Root directory page and scenario summary |

### Implementation And Test Anchors

| File | Role |
|---|---|
| `.skilled/skills/mcp-browser-use/mcp-aside-devtools/references/repl-api.md` | Console capture call, entry fields and the recorded probe |
| `.skilled/skills/mcp-browser-use/mcp-aside-devtools/references/aside-2-0-research-2026-12-06.md` | Section 3 records the console capture probe |

---

## 5. SOURCE METADATA

- Group: DEVTOOLS PARITY
- Playbook ID: ASD-026
- Canonical root source: `manual-testing-playbook.md`
- Feature file path: `devtools-parity/console-log-capture.md`
