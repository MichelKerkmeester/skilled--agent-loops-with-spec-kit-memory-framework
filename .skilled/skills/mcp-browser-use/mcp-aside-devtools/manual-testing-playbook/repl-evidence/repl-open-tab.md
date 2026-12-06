---
title: "ASD-006 -- REPL open tab"
description: "This scenario validates the deterministic REPL lane for `ASD-006`. It focuses on `aside repl` round-tripping an `openTab()` call against a bound browser context."
version: 1.0.3.0
---

# ASD-006 -- REPL open tab

This document captures the realistic user-testing contract, current behavior, execution flow, source anchors, and metadata for `ASD-006`.

---

## 1. OVERVIEW

This scenario exercises the deterministic lane's documented entry point: `aside repl --agent other --title "open tab probe" "await openTab('https://example.com')"`. Each `aside repl` call starts a new process in which `page` is unset, so the tab this scenario opens does not carry over to a later call. Scenarios that need a page open their own tab at the start of the same evaluation. Only `console.log` output is printed, so a value must be logged to be seen. `aside repl` exits 1 when the code throws, so read the exit code with the output and treat the logged URL as the pass signal.

### Why This Matters

`openTab(url)` is the entry point of the REPL lane, and it was recorded on 2.26.1206.512 on 2026-12-06. It is also the cheapest way to hit the binding boundary. On 2.x the binding step is documented. A profile is chosen with `aside host profiles` and `--profile <id>`, or over MCP with the `browser_profiles` tool and `profile_id`. An unbound result therefore means the call ran with no profile selected. It never means the account is signed out.

---

## 2. SCENARIO CONTRACT

Operators run the exact prompt and command sequence for `ASD-006` and confirm the expected signals without contradictory evidence.

- Objective: Verify the REPL call opens the tab and logs its URL, or surfaces the unbound-profile state, correctly classified.
- Real user request: `"Open example.com in the Aside browser with a script, not by agent improvisation."`
- Prompt: `Open https://example.com deterministically through the aside REPL and report the result.`
- Expected execution process: one REPL invocation with `--agent other` and `--title`, then result classification.
- Expected signals: the output carries the logged URL `https://example.com/` and no error or binding text. The tab appears in the Aside browser where that is observable.
- Desired user-visible outcome: a one-line report of the tab result, or a correctly classified binding state.
- Pass/fail: PASS if the logged URL appears and the output carries no error. FAIL-with-binding-cause if the unbound-profile message appears, classified as PROFILE_UNBOUND and never as auth. FAIL otherwise.

---

## 3. TEST EXECUTION

### Prompt

- Prompt: `Open https://example.com deterministically through the aside REPL and report the result.`

### Commands

1. Precondition: ASD-001 and ASD-003 passed.
2. `bash: aside repl --agent other --title "open tab probe" "await openTab('https://example.com'); console.log(page.url())" 2>&1`
3. Optional: add `--profile <id>` taken from `aside host profiles` to bind a chosen profile. Without it the run uses the account's first profile.

### Expected

- Step 2: prints `https://example.com/` with no error line and no `not bound to a browser profile` text.
- Step 2: `aside repl` exits 1 when the code throws, so read the exit code with the output. Exit 0 alone is not a pass signal, because the pass signal is the logged URL.
- Recorded status: the `openTab` call against https://example.com was recorded on 2.26.1206.512 on 2026-12-06. The `console.log(page.url())` check is not yet run on 2.26.1206.512.

### Evidence

Full transcript including the exit code. Where the Aside browser UI is observable, note whether the tab appeared. Never paste a cookie, a memory value or a history value into the report.

### Pass / Fail

- **Pass**: the logged URL names `example.com` AND the output carries no error or binding text.
- **Fail (binding)**: the unbound-profile message. Report PROFILE_UNBOUND. It is a binding failure and never an auth failure. Pick a profile with `aside host profiles` and `--profile <id>`, then cross-reference ASD-010.
- **Fail (other)**: any other error. Capture it verbatim for triage.

### Failure Triage

1. Binding error: pick a profile with `aside host profiles` and `--profile <id>`. Do not loop retries and do not improvise a binding workaround. If it persists, escalate with the verbatim message.
2. Exit 1 with an error line: the code threw. Read the message and fix the script before a retry.
3. Signed-out symptoms: cross-reference ASD-003 before blaming the REPL lane.

---

## 4. SOURCE FILES

### Playbook Sources

| File | Role |
|---|---|
| `manual-testing-playbook.md` | Root directory page and scenario summary |

### Implementation And Test Anchors

| File | Role |
|---|---|
| `.skilled/skills/mcp-browser-use/mcp-aside-devtools/references/aside-cli-reference.md` | REPL lane contract, run flags, exit codes and profile selection |
| `.skilled/skills/mcp-browser-use/mcp-aside-devtools/references/repl-api.md` | `openTab()` recorded status and the `console.log()` output rule |
| `.skilled/skills/mcp-browser-use/mcp-aside-devtools/references/troubleshooting.md` | PROFILE_UNBOUND taxonomy entry and its recovery |

---

## 5. SOURCE METADATA

- Group: REPL EVIDENCE
- Playbook ID: ASD-006
- Canonical root source: `manual-testing-playbook.md`
- Feature file path: `repl-evidence/repl-open-tab.md`
