---
title: "DOM Inspection and JS Evaluation"
description: "Chrome-DevTools DOM-panel and console-eval parity through the aside repl on Aside 2.26.1206.512: the recorded snapshot(page) object with tree, refs and diff, the reading order from repl-api, ref ids as locator ids and page.evaluate read back through page.console.logs(). Aside has no typed aside dom subcommand."
trigger_phrases:
  - "aside dom query"
  - "aside page evaluate"
  - "aside querySelector"
  - "aside dom inspection"
last_updated: "2026-12-06"
version: 1.0.2.0
---

# DOM Inspection and JS Evaluation (DevTools parity)

## 1. OVERVIEW

Chrome DevTools' Elements panel and Console eval map onto the `aside repl` through a Playwright-like `page`. `page` is a recorded global on `2.26.1206.512`, and `aside guide repl` is its contract, so read [repl-api.md](../../references/repl-api.md) before the first call. There is no typed `aside navigate`, `aside dom`, `aside screenshot`, `aside console` or `aside network` subcommand ([aside-cli-reference.md](../../references/aside-cli-reference.md) section 2). Deterministic page work goes through the REPL. This is the honest analog of `bdg dom query` and `bdg dom eval`: the same capability, expressed as Playwright calls rather than as a command group.

Capability class: READ-ONLY against the page. Keep an inspection expression read-only. An evaluation that writes does change the page. The primary read path is `snapshot(page)`. On `2.26.1206.512` it returned an object with the keys `tree`, `refs` and `diff`. That result was recorded on 2026-12-06. Prefer a snapshot over a screenshot for reading structure, because the snapshot carries the element refs the browser agent acts on.

Pass `--agent other --title "<short task name>"` on every `aside repl` call, so the user sees which agent is using their browser and why.

---

## 2. HOW IT WORKS

Read a page in the order [repl-api.md](../../references/repl-api.md) section 4 gives. Take the interactive snapshot first. Take a full snapshot when the narrowed one is not enough. Snapshot once more only when the page is still changing. Use a screenshot for a visual check. Print `tree` first. Print `diff` after an action.

```bash
aside repl --agent other --title "Inspect the DOM" --file dom.js
```

```js
// A fresh `aside repl` starts with `page` unset, so open a tab first.
await openTab('https://example.com');

// 1. Interactive snapshot. Recorded: object with tree, refs and diff.
const s1 = await snapshot(page, { interactive: true });
console.log(s1.tree);

// 2. Full snapshot, and a scope narrowed by CSS selector.
const s2 = await snapshot(page);
console.log(s2.tree);
const s3 = await snapshot(page, { selector: '[role="dialog"]' });
console.log(s3.tree);

// 3. Page-context JS, the DevTools Console-eval analog.
await page.evaluate(() => console.log(document.title));
const logs1 = await page.console.logs();
console.log(logs1.map(e => e.message));

// 4. Visual check without ref ids. Recorded: PNG bytes written under ./artifacts/.
await page.screenshot({ path: './artifacts/dom.png' });
```

The snapshot options are `interactive` for interactive elements only and `showHidden`. Add one of `ref` or `selector` to narrow the scope. `selector` takes a CSS selector such as `[role="dialog"]`, not a role name. `page.evaluate` runs the code in page context. Read its `console.log` lines back with `page.console.logs()`, which returns entries with `level`, `message` and `timestamp`.

Recorded on `2.26.1206.512` on 2026-12-06: the `snapshot(page, { interactive: true })` result shape, a `page.evaluate` call that printed into the page console, `page.console.logs()` returning that line and `page.screenshot` writing PNG bytes. Not yet run on 2.26.1206.512: a snapshot narrowed by `selector`, `showHidden` or `ref`, a `page.locator(...)` read and `annotatedScreenshot(page)`.

Ref ids such as `e12` are virtual locator ids. Pass one to `page.locator('e12')`. Never mix one into a CSS selector. A new snapshot invalidates every earlier ref id, so take a fresh snapshot after each action. An action is unconfirmed until a fresh snapshot shows the expected state. `openTab()` and `click()` already wait for the page to settle, so add no `sleep()` right after them. Prefer a locator action with a ref id over `page.evaluate()` for interaction. Print a snapshot whole. The REPL warns when a script cuts one with `slice()` or `substring()`. It truncates a long one itself with a notice.

`page` starts unset. Call `openTab(url)` or attach a tab before the first read. When the user means a page that is already open, call `listBrowserTabs()` first and attach the match. Use `attachActiveBrowserTab()` only when the user asks about the current page. `page.context` is undefined on this build, so a context cookie read stays a gap. Read page-visible cookie names and storage keys with `page.evaluate`. Record names and keys only.

`aside repl` exits 1 when the code throws, so read the output. Exit 0 alone is not a pass signal. A one-shot `aside repl` closes its session when the command ends, so check a written file inside the same command. To continue a task, run `aside session resume <id> "<prompt>"`. There is no `--session` flag. Keep private page text out of saved evidence. Never paste a cookie, memory or history value into a report.

---

## 3. SOURCE FILES

### Implementation

| File | Layer | Role |
|---|---|---|
| `references/repl-api.md` | Reference | The REPL globals with their status, the reading order and the recorded snapshot, evaluate and screenshot behavior (§3, §4, §5) |
| `references/aside-cli-reference.md` | Shared | `aside repl` options, the exit codes and the rule that no typed `aside dom` subcommand exists (§2, §3) |
| `references/aside-2-0-research-2026-12-06.md` | Research | The probe list behind every recorded claim on this page (§3) |
| `references/discovery-fixture-2026-12-06.json` | Fixture | MCP tool inventory on `2.26.1206.512`. The `repl` tool requires only `code`, so the same sandbox runs over MCP |

### Validation And Tests

| File | Type | Role |
|---|---|---|
| `manual-testing-playbook/devtools-parity/dom-query-inspection.md` | Manual playbook | ASD-016 DOM query + evaluate + snapshot round trip |

---

## 4. SOURCE METADATA

- Group: DevTools Parity
- Canonical catalog source: `feature-catalog.md`
- Feature file path: `devtools-parity/dom-inspection.md`

Related references:
- [repl-evidence-capture.md](../repl/repl-evidence-capture.md) covers the deterministic evidence lane this parity family extends
- [screenshots-and-pdf.md](screenshots-and-pdf.md) covers visual capture, and [navigation-and-tabs.md](navigation-and-tabs.md) covers binding a tab first
