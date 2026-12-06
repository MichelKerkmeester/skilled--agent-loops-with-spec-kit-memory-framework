---
title: "Cookies and Web Storage"
description: "Chrome-DevTools Application-panel parity through the aside repl on Aside 2.26.1206.512. Page-visible cookie names and localStorage/sessionStorage keys through page.evaluate, values redacted. page.context is undefined on 2.26.1206.512, so context cookies stay a gap."
trigger_phrases:
  - "aside cookies"
  - "aside localStorage"
  - "aside sessionStorage"
  - "aside context cookies"
last_updated: "2026-12-06"
version: 1.0.6.0
---

# Cookies and Web Storage (DevTools parity)

## 1. OVERVIEW

Chrome DevTools' Application panel (Cookies, Local Storage, Session Storage) maps onto `page.evaluate` in the repl. The discovery fixture ([`../../references/discovery-fixture-2026-07-16.json`](../../references/discovery-fixture-2026-07-16.json)) confirms `page` is a real Playwright `Page`. That suggested `page.context().cookies()` and `page.context().addCookies()` as the `bdg network getCookies` and `Network.setCookie` analogs. `page.context` is undefined on 2.26.1206.512, so neither call is available.

**Recorded result on Aside 2.26.1206.512 (2026-12-06).** The probe read `typeof page.context` against `https://example.com` and it came back undefined. The probe did not call `page.context()`. Context cookies, including HttpOnly ones and their domains, cannot be read this way. `addCookies()` is unavailable for the same reason. The `page.evaluate` read of page-visible cookie names and storage keys is not among the probes the research record lists. Not yet run on 2.26.1206.512. A run on the 1.26 line, on 2026-11-22, read those names and keys without error. Retry `page.context().cookies()` only when a later build reports `typeof page.context` as `"function"`.

Capability class: READ-ONLY for reads of cookie names and storage keys, MUTATING for writes such as `localStorage.setItem`. Cookies and storage are sensitive. Redact values from every log, transcript, saved capture, report and reply. Record names and keys only (SKILL.md ALWAYS rule 8). Saved password values stay hidden from the agent, per `references/session-management.md` section 4.

---

## 2. HOW IT WORKS

The read below opens its own tab, records whether the context API exists and reads names and keys only. The API check was recorded on 2.26.1206.512 on 2026-12-06. The name and key reads are not among the probes the research record lists. Not yet run on 2.26.1206.512. The storage write after the read has not been run either.

Run it from a file:

```bash
aside repl --agent other --title "Read cookie names and storage keys" --file cookies.js
```

```js
await openTab('https://example.com');
// Records the context-cookie gap instead of calling page.context(), which is unavailable
const contextApi = typeof page.context;
// Page-visible cookie names and storage keys, with values left out
const st = await page.evaluate(() => ({
  cookieNames: document.cookie.split('; ').filter(Boolean).map(c => c.split('=')[0]),
  local: Object.keys(localStorage),
  session: Object.keys(sessionStorage),
}));
console.log(JSON.stringify({ contextApi, cookieNames: st.cookieNames, storage: { local: st.local, session: st.session } }));

// Write a storage key (MUTATING)
await page.evaluate(() => localStorage.setItem('demo', '1'));
console.log('storage set');
```

`aside repl` exits 1 when the code throws, so read the output. Exit 0 alone is not a pass signal. `document.cookie` cannot see HttpOnly cookies or cookie domains, and the probe ran against a plain example page, not a signed-in site. Reading context cookies and injecting a cookie through `addCookies()` are gaps on 2.26.1206.512.

Constraints: needs a bound tab. Choose a browser profile with `aside host profiles` and `--profile <id>`. The `--account u0:<PROFILE_ID>` form works too. Add `--host <id-or-name>` when the session runs on a remote host, and pick the profile from `aside host profiles` on that host. Over MCP, use the `browser_profiles` tool with `profile_id`. An existing session keeps the profile it started with. Aside has no isolated browser instance, so do not expect a `chrome_devtools_1`-style split. Cookie and storage state stays inside the browser profile. A Sub-profile gives a second account of one site its own cookie jar. It is not a way to run two writers on one account. Keep one writer per account and profile. Redact all values. Log names and keys only unless the operator explicitly needs a value.

---

## 3. SOURCE FILES

### Implementation

| File | Layer | Role |
|---|---|---|
| `references/discovery-fixture-2026-07-16.json` | Fixture | Proves `page` is a Playwright `Page` |
| `references/discovery-fixture-2026-12-06.json` | Fixture | Records the MCP tool inventory on 2.26.1206.512, where `repl` requires only `code`, so the same sandbox runs over MCP |
| `references/repl-api.md` | Shared | §5 records the `page.context` gap and the `page.evaluate` read. §7 records the Sub-profile cookie jar |
| `references/session-management.md` | Shared | §2 records the profile binding and §6 the one-writer-per-profile posture. §4 records that saved password values stay hidden |
| `references/aside-2-0-research-2026-12-06.md` | Research | §3 lists every probe that ran. The `page.context` check is among them, the name and key reads are not |

### Validation And Tests

| File | Type | Role |
|---|---|---|
| `manual-testing-playbook/devtools-parity/cookies-storage.md` | Manual playbook | ASD-019 context-cookie check plus the cookie-name and storage-key read, with values redacted (SKIP-valid without a bound session) |

---

## 4. SOURCE METADATA

- Group: DevTools Parity
- Canonical catalog source: `feature-catalog.md`
- Feature file path: `devtools-parity/cookies-and-storage.md`

Related references:
- [console-and-network-capture.md](console-and-network-capture.md) covers the request and response events recorded on 2.26.1206.512
- [navigation-and-tabs.md](navigation-and-tabs.md) covers binding a tab before reading its state
