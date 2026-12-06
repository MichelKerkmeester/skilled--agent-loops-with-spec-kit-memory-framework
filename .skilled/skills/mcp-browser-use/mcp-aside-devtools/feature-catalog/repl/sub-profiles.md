---
title: "Sub-profiles"
description: "Separate cookie jars for a second account of one site inside the aside repl sandbox. Create one with subProfiles.create and open a tab into it. Aside's guide and docs give the lifetime and the 403 rule. Neither was timed. The capability class is MUTATING on the browser side."
trigger_phrases:
  - "aside sub-profile"
  - "aside sub-profiles"
  - "subProfiles.create"
  - "aside second account"
  - "aside separate cookie jar"
version: 1.0.2.0
---

# Sub-profiles

## 1. OVERVIEW

A Sub-profile is a separate cookie jar inside the user's browser profile. It lets one agent work several accounts of the same site at once. The REPL global `subProfiles` owns them.

The `subProfiles` object carries four calls. `subProfiles.create(name)` makes a Sub-profile. `subProfiles.list()`, `subProfiles.note(name, text)` and `subProfiles.remove(name)` list them, attach a note to one and remove one. After a create, `openTab(url, { subProfile: name })` opens a tab inside it.

The capability class is MUTATING on the browser side. `subProfiles.create` adds a cookie jar that the browser keeps. A sign-in inside it changes what the browser holds. `subProfiles.list()` on its own is READ-ONLY.

Evidence is two observations on 2.26.1206.512 on 2026-12-06. The capture probe saw `subProfiles` as an object of that type. Scenario ASD-028 then ran `subProfiles.create`, `openTab` with `subProfile`, `subProfiles.list()` and `subProfiles.remove` in one evaluation on example.com. It exited 0, the list named the Sub-profile, the page URL was `https://example.com/` and the remove left nothing behind. `subProfiles.note`, a sign-in, the lifetime and the 403 rule were read from Aside's guide and docs and are not yet run on 2.26.1206.512.

The `aside repl --file` form in section 2 was read from help and not run in that exact form. ASD-028 passed the code inline.

---

## 2. HOW IT WORKS

Start the REPL in the browser profile the work belongs to. `aside repl` accepts `--profile <id>`, `--host <host>` and `--incognito`, so the run starts in the profile you name. A Sub-profile is then created inside that profile.

```bash
aside repl --agent other --title "second account" --file sub-profile.js
```

```js
subProfiles.create('second-account');
openTab('https://example.com', { subProfile: 'second-account' });
```

A Sub-profile is not a browser profile. A browser profile is chosen with `aside host profiles` plus `--profile <id>`. Over MCP the `browser_profiles` tool lists the ids and `profile_id` selects one. A Sub-profile is made inside the REPL and stays inside that browser profile.

A new Sub-profile starts signed out, even when the user is signed in to the same site in their own tab. Open the site's home page first and sign in through the site's own login link. Nothing is copied from the main tab.

It expires after about an hour unused or when the browser restarts. Bookmarks and saved passwords stay shared with the profile. The lifetime comes from Aside's docs and guide. It was not timed here.

Use a Sub-profile for a second account of one site. Never use one to run two writers on the same account. Two agents that change the same site in one profile can undo each other. A Sub-profile does not isolate them.

When a site answers Access Denied or 403 inside a Sub-profile, stop retrying. Creating more Sub-profiles does not help. Tell the user. The recovery row is `SUBPROFILE_BLOCKED` in [troubleshooting.md](../../references/troubleshooting.md). Its advice is to use the main tab or try later.

A CLI REPL session is always incognito. How a Sub-profile behaves there was not tested.

---

## 3. SOURCE FILES

### Implementation

| File | Layer | Role |
|---|---|---|
| `references/repl-api.md` | Shared | Globals table and the Sub-profiles section: the call names, the sign-in step, the lifetime and the 403 rule |
| `references/session-management.md` | Shared | State layers table for the Sub-profile lifetime and the one-writer concurrency rule |
| `references/troubleshooting.md` | Shared | `SUBPROFILE_BLOCKED` recovery row for Access Denied or 403 inside a Sub-profile |
| `references/aside-2-0-research-2026-12-06.md` | Shared | Probe record showing `subProfiles` was an object and no method was called |

### Validation And Tests

| File | Type | Role |
|---|---|---|
| `manual-testing-playbook/repl-evidence/sub-profile-second-account.md` | Manual playbook | ASD-028 creates a Sub-profile, opens a tab in it and removes it |
| `manual-testing-playbook/repl-evidence/repl-open-tab.md` | Manual playbook | ASD-006 REPL open tab |

---

## 4. SOURCE METADATA

- Group: Repl
- Canonical catalog source: `feature-catalog.md`
- Feature file path: `repl/sub-profiles.md`

Related references:
- [repl-evidence-capture.md](repl-evidence-capture.md) covers the deterministic lane that a Sub-profile tab would run in
- [site-skills.md](site-skills.md) covers Aside's ready-made site recipes, which document a REPL global for a site the build already knows
- [mcp-transport-and-code-mode.md](../mcp/mcp-transport-and-code-mode.md) covers the MCP `repl` tool over the same sandbox
- [session-control.md](../task/session-control.md) covers the `aside session` resume, steer, queue, stop and archive controls
