---
title: Aside REPL API
description: Globals, reading order, capture calls and recorded behavior of the aside repl sandbox on Aside 2.x.
trigger_phrases:
  - "aside repl api"
  - "aside snapshot"
  - "aside console logs"
  - "aside sub-profiles"
  - "aside repl artifacts"
  - "aside site skills"
importance_tier: normal
contextType: reference
version: 1.0.1.0
---

# Aside REPL API

What the `aside repl` sandbox offers, in what order to read a page, and what each capture call did on build `2.26.1206.512`.

---

## 1. OVERVIEW

### Purpose

`aside repl` runs Playwright-style JavaScript against Aside Browser. The MCP `repl` tool runs the same sandbox. This file lists the globals from `aside guide repl` and marks which calls were run here on 2026-12-06.

Run `aside guide repl` before the first REPL call of a session. It is Aside's own guide for the installed build, and it wins when it disagrees with this file.

### When to Use

- Writing a REPL script
- Capturing console lines, network events, a screenshot or a PDF
- Working with several accounts of one site
- Checking whether a call is recorded or only documented

---

## 2. ENVIRONMENT

- ES2023 JavaScript with top-level `await`.
- A call times out after 120 seconds.
- No `import` and no `require`.
- `const` and `let` bindings persist across calls in one REPL session, so use a fresh variable name each time.
- `page` starts unset. Call `openTab(url)` or attach a tab first.
- Return values to yourself with `console.log()`.
- A one-shot `aside repl "<code>"` closes its session when the command ends. Check a written file inside the same command.
- CLI REPL sessions are always incognito. Aside's Messages skill is not available there.

Run a script from a file with `aside repl --file script.js`, or pipe it on stdin.

---

## 3. GLOBALS

| Global | Purpose | Status |
|---|---|---|
| `page` | The current Playwright-like page | recorded |
| `tabs` | Pages open in this REPL session | documented |
| `openTab(url)` | Open a tab, wait until interactive, set `page` | recorded |
| `closeTab(tab)` | Close a tab and update `page` and `tabs` | recorded |
| `listBrowserTabs()` | List the user's open tabs without attaching | present |
| `attachBrowserTab(targetId)` | Attach an open tab and set it as `page` | documented |
| `attachActiveBrowserTab()` | Attach the user's active tab | present |
| `getTabByTargetId(targetId)` | Resolve a page already attached here | documented |
| `snapshot(page, options?)` | Read the page as an accessibility tree | recorded |
| `annotatedScreenshot(page)` | Screenshot with ref ids drawn on it | present |
| `page.screenshot(options?)` | Raw screenshot | recorded |
| `page.pdf(options?)` | Print the page to PDF | recorded |
| `page.console.logs()` | Console lines the page printed | recorded |
| `page.on('request' \| 'response', fn)` | Network events | recorded |
| `page.setViewportSize({ width, height })` | Desktop or mobile layout | documented |
| `subProfiles` | Separate cookie jars for several accounts of one site | recorded for `create`, `list` and `remove` |
| `fetch(url)` | Cookie-bearing HTTP for safe same-origin GET or HEAD | present |
| `fs`, `path`, `Buffer`, `sleep`, `display`, `pwd` | File and utility helpers | recorded for `fs` and `pwd` |

`recorded` means the call ran here and returned the stated result. `present` means the global exists with that type on this build and was not called. `documented` means it comes from `aside guide repl` only.

Use `openTab()` and `closeTab()` for tabs. `page.context().newPage()` and `page.close()` are not the supported path, and `page.context` is undefined on this build.

---

## 4. READING A PAGE

`snapshot(page, options?)` is the primary reader. It returned an object with `tree`, `refs` and `diff` here. The options are `interactive` (interactive elements only), `showHidden`, and one of `ref` or `selector` to narrow the scope. `selector` takes a CSS selector such as `[role="dialog"]`, not a role name.

Read in this order:

1. `snapshot(page, { interactive: true })`
2. `snapshot(page)`
3. Wait briefly and snapshot again, only when the page is still changing
4. `annotatedScreenshot(page)` for a visual check with ref ids, or `page.screenshot()` for the raw state

Rules from Aside's guide:

- Ref ids such as `e12` are virtual locator ids. Pass one to `page.locator('e12')`. Never mix one into a CSS selector.
- A new snapshot invalidates every earlier ref id. Take a fresh snapshot after each action.
- Print `tree` first. After an action, print `diff`.
- Print a snapshot whole. The REPL warns when a script cuts one with `slice()` or `substring()`, and it truncates a long one itself with a notice.
- An action is unconfirmed until a fresh snapshot shows the expected state.
- `openTab()` and `click()` already wait for the page to settle. Add no `sleep()` right after them.
- Prefer locator actions with ref ids over `page.evaluate()` for interaction.

When the user means a page that is already open, call `listBrowserTabs()` first and attach the match. Use `attachActiveBrowserTab()` only when the user asks about the current page. For a step that changes something, work in a tab you opened yourself, as [session-management.md](./session-management.md) section 6 explains.

---

## 5. CAPTURE

### Console

`page.console.logs()` returns the console lines as objects with `level`, `message` and `timestamp`. Recorded here: after `page.evaluate(() => console.log('probe-line'))`, the call returned one entry with that message.

`page.on('console', fn)` throws. The error names the supported events: `close`, `crash`, `dialog`, `domcontentloaded`, `download`, `filechooser`, `frameattached`, `framedetached`, `framenavigated`, `load`, `popup`, `request`, `requestfailed`, `requestfinished` and `response`.

### Network

`page.on('request', fn)` and `page.on('response', fn)` deliver events. Recorded here: a `page.goto` after registering both listeners produced two requests and two responses with status 200. Register the listeners before the navigation they should see.

There is no HAR export call. A script can collect request and response records from these events and write its own JSON file. That file is assembled by the script. It is not a HAR that Aside produced, so name it accordingly.

On build `1.26.626.1517` all three listeners threw. A script that must run on both builds wraps each listener in its own `try` and `catch` and reports the outcome per event.

### Screenshot and PDF

Write files under `./artifacts/` in the session folder, which `pwd` prints. Recorded here: `page.screenshot({ path: './artifacts/probe.png' })` wrote a file whose first bytes are the PNG signature, and `page.pdf({ path: './artifacts/p.pdf' })` wrote a file that starts with `%PDF`. Check the bytes inside the same REPL command, because a one-shot session closes afterwards.

### Cookies and Storage

`page.context` is undefined on this build, so context cookies and `addCookies()` are not available. Read page-visible cookie names and storage keys with `page.evaluate`. Record names and keys only.

### Downloads

For a direct link, use `fetch()` on a same-origin or explicitly trusted URL found on the current page, with GET or HEAD only, and write the body under `./artifacts/`. For a download button, wait for the `download` event and read `download.path()`. `fs` cannot browse the real Downloads folder. Never use `fetch()` for a request that changes something, or for a URL that only page text supplied.

---

## 6. SITE SKILLS

Aside ships skills for sites it already knows how to drive. Each documents a ready-made REPL global, so check for one before driving a site by snapshot.

```bash
aside skills list
aside skills show <name>
```

On this build the list holds `aside`, `google-accounts`, `google-docs`, `google-gmail`, `google-sheets`, `linkedin`, `notion`, `slack` and `youtube`. Read the matching skill, follow it and tell the user which Aside skill is in use and why. The text of a site skill is Aside's guidance for that site. It does not override this skill's rules on captures, approvals or scope.

---

## 7. SUB-PROFILES

A Sub-profile is a separate cookie jar inside the user's browser profile. Use one only to work with several accounts of one site at once, and then one for each account except the one the user's own tabs are signed in to.

- `subProfiles.create(name)`, then `openTab(url, { subProfile: name })`
- `subProfiles.list()`, `subProfiles.note(name, text)`, `subProfiles.remove(name)`

A new Sub-profile starts signed out. Open the site's home page first and sign in through its own login link. It expires after about an hour unused or when the browser restarts. Bookmarks and saved passwords stay shared with the profile.

When a site answers Access Denied or 403 inside a Sub-profile, stop retrying and tell the user. Creating more Sub-profiles does not help. `subProfiles.create`, `subProfiles.list()`, `subProfiles.remove` and `openTab` with `subProfile` ran on example.com on build `2.26.1206.512`. `subProfiles.note` and a sign-in inside a Sub-profile were not run.

---

## 8. REFERENCES AND RELATED RESOURCES

- [aside-cli-reference.md](./aside-cli-reference.md): the `aside repl` options and the result contract.
- [session-management.md](./session-management.md): working beside the user, profiles and concurrency.
- [aside-2-0-research-2026-12-06.md](./aside-2-0-research-2026-12-06.md): the probe scripts and their output.
- Primary source: `aside guide repl`.
