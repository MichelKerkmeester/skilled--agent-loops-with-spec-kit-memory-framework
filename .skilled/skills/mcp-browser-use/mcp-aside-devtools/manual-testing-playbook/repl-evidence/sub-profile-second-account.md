---
title: "ASD-028 -- Sub-profile for a second account"
description: "This scenario validates the Sub-profile calls for `ASD-028` in one aside REPL evaluation: create a Sub-profile, open example.com inside it, list it and remove it again."
version: 1.0.1.0
---

# ASD-028 -- Sub-profile for a second account

This document captures the realistic user-testing contract, current behavior, execution flow, source anchors and metadata for `ASD-028`.

---

## 1. OVERVIEW

This scenario creates a Sub-profile with `subProfiles.create(name)`, opens `https://example.com` in it with `openTab(url, { subProfile: name })`, lists it and removes it, all in one `aside repl` evaluation. On 2.26.1206.512 the evaluation exited 0 and printed `{"listed":true,"url":"https://example.com/","removed":true}`, and a second evaluation found no tab and no `asd028` left. `subProfiles.note` was not run.

### Why This Matters

A Sub-profile is a separate cookie jar for a second account of one site. It is not a browser profile, and it does not isolate two writers on one account. This scenario uses example.com only, so no sign-in and no personal data is involved.

---

## 2. SCENARIO CONTRACT

Operators run the exact prompt and command sequence for `ASD-028` and confirm the expected signals without contradictory evidence.

- Objective: In one evaluation, create the Sub-profile `asd028`, open `https://example.com` inside it, confirm `subProfiles.list()` names it, then remove it.
- Real user request: `"Can I use a second account of the same site without signing out of the first?"`
- Prompt: `Create an Aside Sub-profile, open example.com in it and remove it again.`
- Expected execution process: one REPL evaluation. The create runs first, then the tab opens inside the Sub-profile, then the list prints, then the remove runs.
- Expected signals: printed JSON with `listed: true`, a `url` that matches example.com and `removed: true`.
- Desired user-visible outcome: A statement that the Sub-profile was created, used and removed, with the page URL. No cookie value appears.
- Pass/fail: PASS when the JSON reports `listed: true`, an example.com `url` and `removed: true`. FAIL on a throw or a Sub-profile left behind.

---

## 3. TEST EXECUTION

### Prompt

- Prompt: `Create an Aside Sub-profile, open example.com in it and remove it again.`

### Commands

1. Precondition: the Aside app is running. Run `aside guide repl` once in the session.
2. `bash:` one evaluation creates the Sub-profile, opens the tab in it, lists it and removes it:
   `aside repl --agent other --title "sub-profile check" "await subProfiles.create('asd028'); await openTab('https://example.com', { subProfile: 'asd028' }); const listed = JSON.stringify(await subProfiles.list()).includes('asd028'); const url = page.url(); await subProfiles.remove('asd028'); const removed = !JSON.stringify(await subProfiles.list()).includes('asd028'); console.log(JSON.stringify({ listed, url, removed }))" 2>&1`
3. Read the printed JSON.

### Expected

- Step 2 prints one JSON object with `listed`, `url` and `removed`.
- `listed` and `removed` are both `true` and `url` matches `/example\.com/`.
- The open step prints `Opened a new tab and set it active` with the page title and `in Sub-profile "asd028"` before the JSON line.
- The return shape of `subProfiles.list()` is not recorded for 2.26.1206.512, so the check reads its JSON text for the name.
- The create, the open, the list and the remove all ran in a CLI REPL session on 2.26.1206.512. A throw at the create on another build is a finding to record and not a retry case.

### Evidence

The REPL transcript and the printed JSON. Record the three fields and the exit code.

### Pass / Fail

- **Pass**: `listed: true`, an example.com `url` and `removed: true`.
- **Fail**: a throw, `listed: false`, or `removed: false`, which leaves the Sub-profile behind.

### Failure Triage

1. `subProfiles is not defined`: the build is older than 2.x. That is CLI_OUTDATED.
2. A throw at `subProfiles.create`: record the error text. The call ran clean on 2.26.1206.512, so on another build the text is the finding.
3. `removed: false`: run `aside repl "await subProfiles.remove('asd028')"` once, then report the leftover.
4. Access Denied or 403 inside the Sub-profile is SUBPROFILE_BLOCKED. Stop retrying and tell the user.
5. `This task is not bound to a browser profile.` is a binding failure. It is not an auth failure.

---

## 4. SOURCE FILES

### Playbook Sources

| File | Role |
|---|---|
| `manual-testing-playbook.md` | Root directory page and scenario summary |

### Implementation And Test Anchors

| File | Role |
|---|---|
| `.skilled/skills/mcp-browser-use/mcp-aside-devtools/feature-catalog/repl/sub-profiles.md` | The Sub-profile capability, its limits and its evidence status |
| `.skilled/skills/mcp-browser-use/mcp-aside-devtools/references/repl-api.md` | The `subProfiles` calls and the note that none was run |
| `.skilled/skills/mcp-browser-use/mcp-aside-devtools/references/troubleshooting.md` | The SUBPROFILE_BLOCKED recovery row |

---

## 5. SOURCE METADATA

- Group: REPL EVIDENCE
- Playbook ID: ASD-028
- Canonical root source: `manual-testing-playbook.md`
- Feature file path: `repl-evidence/sub-profile-second-account.md`
