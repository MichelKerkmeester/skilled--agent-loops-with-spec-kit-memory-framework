---
title: "Navigation and Multi-Tab Management"
description: "Chrome-DevTools page-lifecycle parity through the aside repl on Aside 2.26.1206.512: openTab, tabs, attachBrowserTab, attachActiveBrowserTab, closeTab, plus page.goto and waitForLoadState. Records each helper's evidence status, the single-session multi-tab surface and the honest gap on parallel isolated instances."
trigger_phrases:
  - "aside open tab"
  - "aside navigate"
  - "aside multi tab"
  - "aside attach browser tab"
last_updated: "2026-12-06"
version: 1.0.3.0
---

# Navigation and Multi-Tab Management (DevTools parity)

## 1. OVERVIEW

Chrome DevTools MCP's `new_page` / `select_page` / `navigate_page` / `list_pages` map onto Aside's tab helpers plus the Playwright page API. The tab helpers are `openTab(url)`, `tabs` (`Page[]`), `attachBrowserTab(targetId)`, `attachActiveBrowserTab()`, `getTabByTargetId(targetId)` and `closeTab(tab)`. The page methods are `page.goto()` and `page.waitForLoadState()`. `listBrowserTabs()` lists the user's open Aside Browser tabs without attaching.

Evidence status comes from [repl-api.md](../../references/repl-api.md) section 3. `openTab` and `closeTab` ran in the REPL probe recorded on 2.26.1206.512 on 2026-12-06. `tabs`, `attachBrowserTab` and `getTabByTargetId` come from `aside guide repl` alone. `listBrowserTabs` and `attachActiveBrowserTab` exist on the build and were not called. Run `aside guide repl` before the first REPL call of a session, because it wins when it disagrees with this file.

Capability class: MUTATING (browser navigation, tab open, tab close). Honest gap: Aside has no parallel isolated-instance model. There is no `chrome_devtools_1` / `chrome_devtools_2` dual-manual. There is no `--isolated=true` equivalent. Several tabs inside one session are supported. Parallel isolated browsers are not. Keep one writer per account and profile.

`subProfiles` is the one separation Aside offers. It gives a separate cookie jar for a second account of one site. Use it for accounts of one site. Never use it to run two writers on the same account. See [sub-profiles.md](../repl/sub-profiles.md).

---

## 2. HOW IT WORKS

A fresh repl starts neutral, so `page` may be null. Bind first. Attach the user's active tab, attach a specific open tab, or open a new one. Run the script from a file:

```bash
aside repl --agent other --title "Tab navigation" --file nav.js
```

```js
// See what is already open before assuming a page (no attach)
const open = await listBrowserTabs();
console.log(JSON.stringify(open));

// Attach the user's current tab (preferred for a read-only "the page I'm on" request)
const p1 = await attachActiveBrowserTab();
console.log(p1.url());

// Or open a fresh tab: when no relevant tab exists, and for every step that clicks, types or presses keys
const p2 = await openTab('https://example.com'); // waits until interactive, mutates page and tabs
console.log(p2.url());

// Navigate and wait for load (DevTools navigate_page analog)
await page.goto('https://example.com/pricing', { waitUntil: 'load' });
await page.waitForLoadState('networkidle');
console.log(page.url());

// Viewport emulation (DevTools device-toolbar / Emulation.setDeviceMetricsOverride analog)
await page.setViewportSize({ width: 390, height: 844 }); // mobile
console.log(page.viewportSize());

// Enumerate this session's attached tabs, then close one
console.log(tabs.length);
await closeTab(p2); // closing the last tab leaves page null
```

`page.goto()` ran inside the capture probe recorded on 2.26.1206.512 on 2026-12-06. `page.waitForLoadState()` and `page.setViewportSize()` come from `aside guide repl` and were not called. Not yet run on 2.26.1206.512. Confirm each result on a bound session before relying on it.

Constraints. `attachBrowserTab` and `attachActiveBrowserTab` need a bound browser profile. A run is bound when it names a profile: `aside host profiles` lists the ids and `--profile <id>` selects one, and the MCP `browser_profiles` tool lists them for `profile_id`. Without that, a call answers `This task is not bound to a browser profile.` That is a binding failure and never an auth failure. Recovery is in [troubleshooting.md](../../references/troubleshooting.md).

Use `openTab()` when no relevant tab exists, when the operator asks for a new page, and for every step that changes something. Never attach to the user's active tab for a step that changes something. Close only the tab you opened.

Working beside the user was measured on the 1.26 line on 2026-11-06 and not repeated on 2.x. There `openTab()` opened a background tab the user never saw, and the active tab in each of the user's windows was the same before and after. Inside that tab `document.visibilityState` was `visible` and `document.hasFocus()` was `true`, so `page.evaluate` and `page.keyboard.press` worked there. `chrome.tabs.create` was refused. Not yet run on 2.26.1206.512. The measurement is in [session-management.md](../../references/session-management.md) section 6.

---

## 3. SOURCE FILES

### Implementation

| File | Layer | Role |
|---|---|---|
| `references/repl-api.md` | Shared | REPL globals, reading order and the recorded, present or documented status of each tab helper |
| `references/session-management.md` | Shared | Browser-profile and sub-profile state, single-writer posture and the working-beside-the-user measurement |
| `references/troubleshooting.md` | Shared | PROFILE_UNBOUND classification (binding, not auth) |
| `references/discovery-fixture-2026-12-06.json` | Fixture | MCP tool inventory and server version recorded on 2.26.1206.512 |

### Validation And Tests

| File | Type | Role |
|---|---|---|
| `manual-testing-playbook/devtools-parity/navigation-multi-tab.md` | Manual playbook | ASD-021 attach or open, `page.goto`, `page.waitForLoadState` and multi-tab enumeration, with a SKIP-valid path when no session is bound |
| `manual-testing-playbook/repl-evidence/repl-open-tab.md` | Manual playbook | ASD-006 baseline deterministic tab open |

---

## 4. SOURCE METADATA

- Group: DevTools Parity
- Canonical catalog source: `feature-catalog.md`
- Feature file path: `devtools-parity/navigation-and-tabs.md`

Related references:
- [dom-inspection.md](dom-inspection.md) covers reading a bound tab once attached
- [console-and-network-capture.md](console-and-network-capture.md) covers listeners registered before navigation
- [../repl/sub-profiles.md](../repl/sub-profiles.md) covers the separate cookie jar for a second account of one site
