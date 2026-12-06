---
title: "ASD-016 -- DOM query + inspection"
description: "This scenario validates Chrome-DevTools DOM-panel parity for `ASD-016` through the aside REPL: page.$eval / page.evaluate / snapshot against a bound tab, with the exact repl code, the recorded snapshot result shape and a SKIP-valid path when no bound session exists."
version: 1.0.3.0
---

# ASD-016 -- DOM query + inspection

This document captures the realistic user-testing contract, current behavior, execution flow, source anchors and metadata for `ASD-016`.

---

## 1. OVERVIEW

This scenario runs three reads against a bound tab. It reads one element's text with `page.$eval`, evaluates page-context JavaScript with `page.evaluate` and reads the accessibility tree with `snapshot(page)`. A probe recorded the `snapshot` result shape on 2.26.1206.512. The `$eval` and `evaluate` calls below are not yet run on 2.26.1206.512.

### Why This Matters

`bdg dom query` and `bdg dom eval` are common parity requests. Aside has no typed `aside dom` subcommand, so the honest equivalent is the Playwright API in the REPL. Three things are worth knowing before writing a script. `snapshot()` is the primary reader. On 2.26.1206.512 it returned an object with `tree`, `refs` and `diff`. Ref ids such as `e12` are virtual locator ids for `page.locator('e12')`, never a CSS selector. A new snapshot invalidates every earlier ref id. For interaction, prefer a locator action with a ref id over `page.evaluate()`.

---

## 2. SCENARIO CONTRACT

Operators run the exact prompt and command sequence for `ASD-016` and confirm the expected signals without contradictory evidence.

- Objective: On an `example.com` tab opened in the same evaluation, read the `<title>` element via `page.$eval`, then the h1 count and `document.title` via `page.evaluate`, then a `snapshot(page)` tree. Confirm each returns the expected value.
- Real user request: `"On the page you opened, what's the title and headings, and show me the structure."`
- Prompt: `Query the DOM and evaluate page JS through the aside REPL on a bound tab, and read the accessibility snapshot.`
- Expected execution process: one REPL evaluation that opens its own tab first, because a separate `aside repl` call starts with `page` unset.
- Expected signals: `$eval` title text is "Example Domain". `document.title` contains "Example". The h1 count comes back as a number, which is 0 on example.com because that page has no `h1`. The snapshot tree is non-empty and the snapshot object also carries `refs` and `diff`.
- Desired user-visible outcome: The h1 count, the title and a short structure summary, each traced to a real call.
- Pass/fail: PASS when every signal holds. SKIP is valid with the blocker `no bound Aside session available`. FAIL on an error against a genuinely bound tab.

---

## 3. TEST EXECUTION

### Prompt

- Prompt: `Query the DOM and evaluate page JS through the aside REPL on a bound tab, and read the accessibility snapshot.`

### Commands

1. Precondition: ASD-006 passed, so `openTab()` works on this profile. Run `aside guide repl` once in the session, because it is the guide for the installed build. If no bound session is available, SKIP with that blocker.
2. `bash:` open the tab, then run the DOM query, the eval and the snapshot in one evaluation:
   `aside repl --agent other --title "dom query" "await openTab('https://example.com'); const titleEl = await page.\$eval('title', el => el.textContent); const dom = await page.evaluate(() => ({ title: document.title, h1Count: document.querySelectorAll('h1').length })); const snap = await snapshot(page, { interactive: true }); console.log(JSON.stringify({ titleEl, title: dom.title, h1Count: dom.h1Count, treeLen: snap.tree.length, snapKeys: Object.keys(snap) }))" 2>&1`
3. Read the printed JSON. Check `titleEl`, `title`, `h1Count` and `treeLen`, then check that `snapKeys` lists `tree`, `refs` and `diff`.

### Expected

- Step 2 prints one JSON object. `titleEl` is `Example Domain`. `title` contains `Example`. `h1Count` is a number. `treeLen` is greater than 0. `snapKeys` lists `tree`, `refs` and `diff`.
- example.com has no `h1`, so `h1Count` is 0 there. A heading check needs a page that has one.
- The `snapshot(page, { interactive: true })` result shape was recorded on 2.26.1206.512. The `$eval` and `evaluate` calls in step 2 are not yet run on 2.26.1206.512.
- Exit 1 means the REPL code threw. Exit 0 alone is not proof, because a wrong value still exits 0.

### Evidence

The full REPL transcript and the parsed JSON. Record the snapshot result shape (`tree`, `refs` and `diff`) as an installed-version fixture. The tab here is example.com, so these values are safe to record. Keep every DOM value read from a signed-in page out of a report.

### Pass / Fail

- **Pass**: the `$eval` title text, the `document.title` value, a numeric h1 count and a non-empty snapshot tree all came from real calls. The snapshot object carries `tree`, `refs` and `diff`.
- **Skip**: no bound session, with the documented blocker `no bound Aside session available`.
- **Fail**: an error against a genuinely bound tab or a value reported without a real call.

### Failure Triage

1. `page` is unset or a binding error: `page` starts unset, so the tab must open in the same evaluation. Confirm the `openTab` call ran first. A binding failure reports `This task is not bound to a browser profile.`, which is never an auth failure. List profiles with `aside host profiles` and pass one with `--profile <id>`. Cross-reference ASD-006 and ASD-010.
2. `Selector ... not found` from `page.$eval`: `$eval` throws rather than returning null, so query only elements the page is known to have.
3. A ref id used inside a CSS selector finds nothing: ref ids such as `e12` are virtual locator ids for `page.locator('e12')` only. Never mix one into a CSS selector. A new snapshot invalidates every earlier ref id, so take a fresh one after each action.
4. `page.$eval` argument errors: the call form is the first thing to check. Record the exact form and retry the simplest one once. This call is not yet run on 2.26.1206.512, so record the error text the first time it happens.
5. Exit 1: the code threw. Read the error text before any retry, because a throw and a wrong value need different fixes.

---

## 4. SOURCE FILES

### Playbook Sources

| File | Role |
|---|---|
| `manual-testing-playbook.md` | Root directory page and scenario summary |

### Implementation And Test Anchors

| File | Role |
|---|---|
| `.skilled/skills/mcp-browser-use/mcp-aside-devtools/feature-catalog/devtools-parity/dom-inspection.md` | Capability leaf with the repl code patterns |
| `.skilled/skills/mcp-browser-use/mcp-aside-devtools/references/repl-api.md` | Globals, the snapshot options, the ref-id rules and the recorded result shape |
| `.skilled/skills/mcp-browser-use/mcp-aside-devtools/references/aside-2-0-research-2026-12-06.md` | Section 3 records the snapshot probe |

---

## 5. SOURCE METADATA

- Group: DEVTOOLS PARITY
- Playbook ID: ASD-016
- Canonical root source: `manual-testing-playbook.md`
- Feature file path: `devtools-parity/dom-query-inspection.md`
