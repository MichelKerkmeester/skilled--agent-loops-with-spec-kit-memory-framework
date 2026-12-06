---
title: "Implementation Summary"
description: "Open with a hook: what changed and why it matters. One paragraph, impact first."
trigger_phrases:
  - "hub routing aside first implementation summary"
importance_tier: "normal"
contextType: "general"
_memory:
  continuity:
    packet_pointer: "mcp/mcp-browser-use/002-aside-2-0-alignment/003-hub-routing-aside-first"
    last_updated_at: "2026-12-06T10:24:54Z"
    last_updated_by: "generate-context"
    recent_action: "Closed phase 003: hub routes Aside first, gates and replay verified"
    next_safe_action: "Verify the parent packet with recursive strict validation"
    packet_purpose: "Purpose: A generic browser request reaches the Aside mode first, and reaches Bladebro and then Chrome DevTools when Aside is unavailable."
    blockers: []
    key_files:
      - ".skilled/skills/mcp-browser-use/SKILL.md"
      - ".skilled/skills/mcp-browser-use/hub-router.json"
      - ".skilled/skills/mcp-browser-use/mode-registry.json"
      - ".skilled/skills/mcp-browser-use/graph-metadata.json"
      - ".skilled/skills/mcp-browser-use/mcp-aside-devtools/ROUTER.md"
    session_dedup:
      fingerprint: "sha256:2ca97c8050185e234556adb69cd76cdd111bdae020073aa1685e4ac5ba86355e"
      session_id: "scaffold-003-hub-routing-aside-first"
      parent_session_id: null
    session_ref:
      runtime: "claude"
      sessionId: "0047c643-8608-40fd-ba48-f36e6333d271"
      workspace: "/Users/michelkerkmeester/worktrees/public/658-aside-2-0-alignment"
      savedAt: "2026-12-06T10:24:54Z"
      locatorKind: "transcript_path"
      version: 1
    completion_pct: 100
    open_questions: []
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: impl-summary-core | v2.4 -->
# Implementation Summary

<!-- SPECKIT_LEVEL: 2 -->
<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->

---

<!-- ANCHOR:metadata -->
## Metadata
<!-- FILL: Fill the folder name, the completion date and the level. Use the real date. GOOD: `004-rotate-logs-keep`. Completed 2026-10-24. Level 1. WEAK: Folder: TBD. -->

| Field | Value |
|-------|-------|
| **Spec Folder** | 003-hub-routing-aside-first |
| **Completed** | 2026-12-06 |
| **Level** | 2 |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:what-built -->
## What Was Built
<!-- FILL: Open with the user-visible change in two sentences, then list each changed file. GOOD: `--keep 3` leaves three archives in `logs/archive`. A plain run leaves all ten. WEAK: Implemented the feature. -->

A browser request that names no tool now goes to Aside. Bladebro is the first fallback and Chrome DevTools the last, and work only Chrome can do still goes to Chrome DevTools.

### Phase 3: hub-routing-aside-first

You no longer have to name Aside to get it. Before this phase the hub ranked Chrome DevTools first, deferred on a generic request such as `open this site and check the form`, and said Aside offered no console or network capture. The hub now ranks Aside, then Bladebro, then Chrome DevTools, and its capability matrix matches the Aside mode at 2.0.0.0.

The router is a static scorer, so it cannot test whether Aside is installed. The fallback is a rule the Aside mode follows: it runs `command -v aside` first, and when Aside is missing, unreachable or signed out it hands the request to Bladebro and then to Chrome DevTools, saying which mode took it. Requests that name Aside sessions, memory, history, hosts, skills or Sub-profiles now carry a hub signal.

### Files Changed

All paths sit under `.skilled/skills/mcp-browser-use/` unless they start with a dot.

| File | Action | Purpose |
|------|--------|---------|
| `SKILL.md` | Modified | Version 1.2.0.0. Aside-first mode table and capability matrix, the tie-break sentence and an availability fallback subsection |
| `hub-router.json`, `mode-registry.json` | Modified | Tie-break and mode order Aside, Bladebro, Chrome DevTools. Aside 2.0 signals and aliases |
| `graph-metadata.json`, `description.json` | Modified | The Aside 2.0 vocabulary for the advisor and the new order |
| `ROUTER.md`, `README.md` | Modified | The same order, the generic-work rule and the fallback |
| `mcp-aside-devtools/ROUTER.md` | Modified | Maps `references/repl-api.md` and adds the `SESSION` and `MEMORY` intents |
| `manual-testing-playbook/hub-routing/generic-browser-work-aside.md` | Created | Scenario MT-014: a generic request routes to Aside |
| `manual-testing-playbook/manual-testing-playbook.md` | Modified | Root lists 8 scenarios |
| `changelog/v1.2.0.0.md` | Created | The hub release entry |
| `leaf-manifest.json`, `.skilled/bin/lib/compiled-routing/` canary fixture and activation manifest with their authored copies | Modified | Regenerated from the files above |
<!-- /ANCHOR:what-built -->

---

<!-- ANCHOR:how-delivered -->
## How It Was Delivered
<!-- FILL: Name the commands that proved it and the order they ran. GOOD: Ran `--keep 3` and a plain run, then the suite. All three passed. WEAK: Tested and shipped. -->

The hub files were edited by hand, then the leaf manifest, the canary fixture and the activation manifest were regenerated and the advisor was rebuilt. An advisor probe after the first pass showed the generic phrases captured unrelated work, so six phrases were removed and three narrower ones added. From the final state the parent-skill checker ran with the hub path, then the intent-signal check, the admission check and the sync check. Last, 22 prompts were replayed through the compiled front door and compared with a replay of the same prompts on `main`.
<!-- /ANCHOR:how-delivered -->

---

<!-- ANCHOR:decisions -->
## Key Decisions
<!-- FILL: Write one decision per row. Give the reason, not the label. GOOD: Option over environment variable: one run can pick a different count without editing config. WEAK: Used the best approach. -->

| Decision | Why |
|----------|-----|
| Availability is a rule of the Aside mode and not a router probe | The router is a static scorer and cannot run `command -v aside`. A probe inside it would be a new mechanism the packet put out of scope. |
| Generic phrases end in a preposition | Bare `fill out the form` and `open this page` matched editor and code work. `fill out the form on` only matches a request that names a site. |
| The hub took a minor version, 1.2.0.0 | The default mode changed, which is a behavior change for every caller of the hub. |
| The two other mode packets were not edited | Only their rank changed. Their own documents still describe what they do. |
<!-- /ANCHOR:decisions -->

---

<!-- ANCHOR:verification -->
## Verification
<!-- FILL: Write one check per row with the exact output. GOOD: `ls logs/archive | wc -l` after `--keep 3`: 3. After a plain run: 10. Suite: PASSED. WEAK: All tests pass. -->

| Check | Result |
|-------|--------|
| `parent-skill-check.cjs .skilled/skills/mcp-browser-use` | Subject line names the hub. `OK: parent-skill-check — all hard invariants passed, 0 warnings`. The baseline on `main` printed the same |
| `generate-router-intent-signals.cjs --check --hub mcp-browser-use` | `missing=  0 orphans=  0` and `RESULT: PASSED` |
| `compiled-route-admission.cjs --hub mcp-browser-use` | `8 pass, 0 drift, 0 stale, 0 n/a` |
| `compiled-route-sync.cjs --check` | `all 69 served copies match their authored files` |
| Replay of 22 prompts through `compiled-route.cjs` | 8 prompts that deferred on `main` now route to Aside, among them the generic prompt. The other 14 are unchanged: 6 route to Chrome DevTools, 1 to Aside, 1 to Bladebro and 6 out-of-domain prompts defer |
| `advisor_recommend` for `use aside session resume` | `mcp-browser-use` at 0.95, route `mcp-aside-devtools` |
| `validate-playbook-package.cjs` on the hub playbook | `scenarios=8 ... violations=0 warnings=0` |
| `validate.sh --strict` on this folder | RESULT: PASSED |
<!-- /ANCHOR:verification -->

---

<!-- ANCHOR:limitations -->
## Known Limitations
<!-- FILL: Name one real limit and the workaround. GOOD: `--keep` deletes the older archives for good. Copy `logs/archive/` aside first when a run may cut too deep. WEAK: No limitations. -->

1. **The fallback was read and not run.** No machine without Aside was used, so the hand-off to Bladebro and then Chrome DevTools is a documented rule with no recorded run.
2. **One editor prompt still surfaces the hub in the advisor.** `open this page in the editor and fix the typo` returns the hub at 0.82, level with `sk-doc`. The hub router defers on it, so no browser mode is selected. No advisor baseline was taken before the change.
3. **The routing baseline was taken late.** It was replayed on `main`, where the hub is unchanged, after the build and not before the first edit.
<!-- /ANCHOR:limitations -->

---


