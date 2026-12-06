---
title: "ASD-019 -- Cookies + web storage read"
description: "This scenario validates Chrome-DevTools Application-panel parity for `ASD-019`: the `page.context` cookie gap recorded on build 2.26.1206.512, page-visible cookie names and localStorage/sessionStorage key reads through the aside REPL, all redacted, with a SKIP-valid path when no bound session exists."
version: 1.0.4.0
---

# ASD-019 -- Cookies + web storage read

This document captures the realistic user-testing contract, current behavior, execution flow, source anchors, and metadata for `ASD-019`.

---

## 1. OVERVIEW

This scenario was written to read cookies for the browser context through `page.context().cookies()` and to enumerate `localStorage`/`sessionStorage` keys through `page.evaluate`, the Application-panel parity path. On build 2.26.1206.512 `page.context` is undefined, recorded on 2026-12-06. The context cookie read is therefore a gap, and `addCookies()` is not available either. The scenario records that the API is absent. It reads only the cookie names the page itself can see through `document.cookie`. Those names carry no HttpOnly entries and no domains. The storage-key read stays. Values are redacted, so only names and keys are logged.

### Why This Matters

Cookie and storage inspection is a common debugging need, the `bdg network getCookies` analog. The Playwright context API would make context cookies reachable, and Aside exposes no `page.context` on 2.26.1206.512 or on the 1.26 line. Cookies and storage are also sensitive. The packet redacts values by default, and `references/session-management.md` section 4 records that saved password values stay hidden from the agent.

---

## 2. SCENARIO CONTRACT

Operators run the exact prompt and command sequence for `ASD-019` and confirm the expected signals without contradictory evidence.

- Objective: On a tab opened in the same evaluation, record that `page.context` is undefined, return the page-visible cookie names and the storage key lists, with no values in saved evidence.
- Real user request: `"What cookies and local storage does this page have?"`
- Prompt: `Read cookies and web-storage keys through the aside REPL on a bound tab, redacting values.`
- Expected execution process: one REPL evaluation that opens its own tab first, since a separate `aside repl` call starts with `page` unset. The API check, the cookie names and the storage keys are read in that call.
- Expected signals: `contextApi` reports `"undefined"` on build 2.26.1206.512, recorded on 2026-12-06. A parseable `cookieNames` array. A parseable `{ local: [...], session: [...] }` key map.
- Desired user-visible outcome: Cookie names and storage keys, values redacted, PASS verdict, with the context-cookie gap stated.
- Pass/fail: PASS when the output parses and the verdict states the context-cookie gap. SKIP (valid) with the blocker "no bound Aside session available". FAIL if values are logged unredacted, or the call errors against a bound tab.

---

## 3. TEST EXECUTION

### Prompt

- Prompt: `Read cookies and web-storage keys through the aside REPL on a bound tab, redacting values.`

### Commands

1. Precondition: ASD-006 passed, so `openTab()` works on this profile. Bind the profile first with `aside host profiles` and `--profile <id>`, or over MCP with the `browser_profiles` tool and `profile_id`. A "This task is not bound to a browser profile." message is a binding failure, never an auth failure. If no bound session is available, SKIP with that blocker.
2. `bash:` open the tab, check the context API, read page-visible cookie names (redacted) and storage keys:
   `aside repl --agent other --title "cookies and storage read" "await openTab('https://example.com'); const contextApi = typeof page.context; const st = await page.evaluate(() => ({ cookieNames: document.cookie.split('; ').filter(Boolean).map(c => c.split('=')[0]), local: Object.keys(localStorage), session: Object.keys(sessionStorage) })); console.log(JSON.stringify({ contextApi, cookieNames: st.cookieNames, storage: { local: st.local, session: st.session } }))" 2>&1`

### Expected

- Output parses to `{ contextApi, cookieNames: [...], storage: { local: [...], session: [...] } }` and carries no error line. For `example.com` the arrays may be empty (valid). `contextApi` reports `"undefined"` on 2.26.1206.512, recorded on 2026-12-06. The verdict states that context cookies and `addCookies()` are not available this way. If a later build reports `"function"`, record it as version drift and retry the context cookie read.
- `aside repl` exits 1 when the code throws. A 0 exit is expected here, but it is not a pass signal on its own. Read the output.

### Evidence

The REPL transcript and the parsed, redacted JSON. Never save cookie or storage VALUES.

### Pass / Fail

- **Pass**: the output parses. The verdict states the context-cookie gap. No values in evidence. The saved reason opens with `gap:` and names what was read, so a PASS row in the report index never reads as working context-cookie access.
- **Skip**: no bound session, documented blocker.
- **Fail**: values logged unredacted, or the call errors against a genuinely bound tab.

### Failure Triage

1. `page` is null or a binding error: the tab was not opened in the same evaluation, or no browser profile is bound. List profiles with `aside host profiles` and pass one with `--profile <id>`, or use the MCP `browser_profiles` tool with `profile_id`. Cross-reference ASD-006 and ASD-010.
2. `page.context is not a function`: the call still uses `page.context().cookies()`. That API is absent on 2.26.1206.512, recorded on 2026-12-06, and it was absent on the 1.26 line too. Use the check above and report the gap.

---

## 4. SOURCE FILES

### Playbook Sources

| File | Role |
|---|---|
| `manual-testing-playbook.md` | Root directory page and scenario summary |

### Implementation And Test Anchors

| File | Role |
|---|---|
| `.skilled/skills/mcp-browser-use/mcp-aside-devtools/feature-catalog/devtools-parity/cookies-and-storage.md` | Capability leaf with the repl code patterns |
| `.skilled/skills/mcp-browser-use/mcp-aside-devtools/references/session-management.md` | §4: saved password values stay hidden from the agent |

---

## 5. SOURCE METADATA

- Group: DEVTOOLS PARITY
- Playbook ID: ASD-019
- Canonical root source: `manual-testing-playbook.md`
- Feature file path: `devtools-parity/cookies-storage.md`
