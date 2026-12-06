---
title: "Implementation Summary"
description: "Open with a hook: what changed and why it matters. One paragraph, impact first."
trigger_phrases:
  - "alignment findings remediation implementation summary"
importance_tier: "normal"
contextType: "general"
_memory:
  continuity:
    packet_pointer: "mcp/mcp-browser-use/002-aside-2-0-alignment/004-alignment-findings-remediation"
    last_updated_at: "2026-12-06T20:29:54Z"
    last_updated_by: "generate-context"
    recent_action: "Added a changelog entry for each of the 14 touched skills"
    next_safe_action: "Review packet 004, which is complete and merged"
    packet_purpose: "Purpose: Every finding the reports raised is fixed in worktree 659 with a check that shows it, and the ones left as written are named with their evidence."
    blockers: []
    key_files:
      - ".skilled/skills/system-skilled-advisor/runtime/lib/scorer/lanes/lexical.ts"
      - ".skilled/skills/system-skilled-advisor/runtime/lib/scorer/lanes/explicit.ts"
      - ".skilled/skills/sk-doc/sk-create-skill/scripts/router-reach-allowlist.json"
      - ".skilled/skills/mcp-browser-use/mcp-aside-devtools/manual-testing-playbook/manual-testing-playbook.md"
    session_dedup:
      fingerprint: "sha256:ea937b625da418cab4a45b3f012e09343eefcaddbccb8c27549d74b2df2fae41"
      session_id: "scaffold-004-alignment-findings-remediation"
      parent_session_id: null
    session_ref:
      runtime: "claude"
      sessionId: "fe19fb52-da03-457d-9f96-87479fee65cd"
      workspace: "/Users/michelkerkmeester/MEGA/Development/Skilled"
      savedAt: "2026-12-06T20:29:54Z"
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
| **Spec Folder** | 004-alignment-findings-remediation |
| **Completed** | 2026-12-06 |
| **Level** | 2 |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:what-built -->
## What Was Built
<!-- FILL: Open with the user-visible change in two sentences, then list each changed file. GOOD: `--keep 3` leaves three archives in `logs/archive`. A plain run leaves all ten. WEAK: Implemented the feature. -->

The browser hub and its Aside mode now describe what build 2.26.1206.512 does, and the two alignment reports have no finding left open without a reason. A reader who follows the Aside packet no longer runs a probe that exits 127, and the missing-binary scenario now asks for the install pointer the doctor actually prints.

### Phase 4: alignment-findings-remediation

The two reports raised 80 findings: 36 from the change-range run and 44 from the doc run. The report tool applied 34 of them as literal edits. You get the same pages back with the file and line corrected, and the fixes a tool cannot make were written by hand against the installed build.

The Aside mode carries 31 of the 83 changed paths. Its scripts start `aside mcp` so the watchdog kills the server and not a wrapper, its parity labels now separate recorded behavior from documented behavior, and four new playbook scenarios cover site skills, hosts, memory and Sub-profiles. The Chrome DevTools packet takes the live results the reports asked for, and the advisor lifts a read-only request that names an Aside surface instead of flooring the hub.

A second pass closed the five items the first one left open. A request that only opens a file or a page in an editor no longer reaches the browser hub, because an ordinary verb such as `open` or `copy` no longer names the one skill that happens to list it. The fleet-wide reach check passes, the six `await` triage lines name the old server build as the cause, and ASD-028 and ASD-030 have a recorded run.

A probe in the primary checkout after the merge showed the editor prompt still tied there. That checkout links in one private skill, which raised the rarity limit from three skills to four and let `page` name the browser hub. Private `local-*` skills are now left out of that count, so every checkout scores the shared skills the same way.

### Files Changed

All paths below are relative to the repository root. The count is every path `git -c core.fsmonitor=false status --short` lists.

| File | Action | Purpose |
|------|--------|---------|
| `.skilled/skills/mcp-browser-use/mcp-aside-devtools/` (31 files) | Modified/Created | Mode docs, parity labels, catalog, playbook, `scripts/doctor.sh`, the two MCP examples and the settings entry |
| `.skilled/skills/mcp-browser-use/mcp-chrome-devtools/` (16 files) | Modified | Sandbox guidance, cookie isolation, the invalid URL scenario, the eval page and the catalog |
| `.skilled/skills/mcp-browser-use/mcp-bladebro/` (2 files) | Modified | The Code Mode lane page and the MCP README |
| `.skilled/skills/mcp-browser-use/` hub docs (3 files) | Modified | Benchmark index, hub playbook root and one holdout |
| `.skilled/skills/system-skilled-advisor/` (3 files) | Modified | The Aside read-only gate, its three cases and the regenerated skill graph |
| `.skilled/skills/mcp-tooling/`, `mcp-code-mode/`, `sk-doc/`, `sk-code/` (18 files) | Modified | Tooling pages the doc report named, the reach allowlist and the routing notes |
| `.skilled/skills/system-spec-kit/` (2 files) | Modified | The link checker and the feature-flag governance page |
| `.skilled/bin/lib/compiled-routing/.../mcp-tooling/manifest.json` and its authored copy under `specs/sk-doc/z_archive/` | Modified | The refreshed manifest and the copy the sync check compares |
| `README.md`, `.skilled/changelog/skilled/v4.3.0.0.md`, `.env.example` | Modified | The hub summary, the release entry and `ASIDE_AGENT_ID` |
| `specs/mcp/mcp-browser-use/002-aside-2-0-alignment/spec.md`, `graph-metadata.json` | Modified | The phase 4 rows and the child pointer |
| `.skilled/skills/system-skilled-advisor/runtime/lib/scorer/lanes/lexical.ts`, `explicit.ts` and two test files | Modified | Second pass: the ordinary-verb rule, two phrase anchors and four cases |
| `.skilled/skills/mcp-browser-use/mcp-aside-devtools/benchmark/reports/2026-12-06--manual-testing-playbook--sub-profile-and-memory/` and the index | Created/Modified | Second pass: the recorded run of ASD-028 and ASD-030 |
| Seven Aside pages, five Chrome DevTools playbook pages and one Bladebro page | Modified | Second pass: the two scenario results and the six reworded triage lines |
<!-- /ANCHOR:what-built -->

---

<!-- ANCHOR:how-delivered -->
## How It Was Delivered
<!-- FILL: Name the commands that proved it and the order they ran. GOOD: Ran `--keep 3` and a plain run, then the suite. All three passed. WEAK: Tested and shipped. -->

Both reports and their fix plans were copied into `scratch/`, then `apply-fixes.cjs --root <worktree>` applied the literal edits. The judgment fixes were written by hand, area by area, and the gates ran in this order from the final state: `skill-graph-freshness.cjs --strict`, `parent-skill-check.cjs` with the hub path, `generate-router-intent-signals.cjs --check`, `ci-router-vocabulary-reach.cjs --hub mcp-browser-use`, `compiled-route-admission.cjs` for both changed hubs, `compiled-route-sync.cjs --check`, the four playbook packages, `check-markdown-links.cjs`, the advisor suite, the release-coverage and env-token checks, and last the 22-prompt replay. The replay diffed clean against `003-hub-routing-aside-first/scratch/replays/replay.out`. That pass is commit `94755b2ef55`.

The second pass started from the failing check each time. The new anchor case failed with `expected [ 'mcp-browser-use' ] to deeply equal []` before the scorer change, and the reach check printed `outranked=3` before the two anchors and the allowlist entry. Both scenarios ran against the installed Aside app, with every memory and history result piped into a counter. Then the advisor was rebuilt and the whole gate set ran again from the final state. The operator answered the merge question with yes, so `main` was fast-forwarded and pushed, and the private-skill change followed from worktree 660.
<!-- /ANCHOR:how-delivered -->

---

<!-- ANCHOR:decisions -->
## Key Decisions
<!-- FILL: Write one decision per row. Give the reason, not the label. GOOD: Option over environment variable: one run can pick a different count without editing config. WEAK: Used the best approach. -->

| Decision | Why |
|----------|-----|
| The report tool applied the literal fixes and the judgment fixes were written by hand | The operator's answer was "Tool for literal, me for judgment", and a literal edit can name a file and a line while a judgment call needs the installed build. |
| The four page-opening phrases were restored, not narrowed | The narrowing made `open this site and check the form` defer and did not remove the editor tie, so the original wording came back and the three files are unchanged in the final state. |
| Each touched skill and mode got its own changelog entry | The fix commits had edited only the global release entry. A skill's `SKILL.md` version is anchored to its newest changelog entry, so 14 entries were added and each version raised by one patch step. |
| A private skill is scored but not counted | The rarity limit is a quarter of the skills. A linked-in `local-*` skill lists none of the shared words, so counting it only raised the limit. It still passes on its own words, which the same test checks. |
| The editor prompt tie was fixed in the shared scorer and not in the hub | The hub declares no "open this page" phrase. The lift came from the anchor test, which counted `open` as the hub's own word because no other skill lists it. `copy`, `take`, `put`, `load` and `move` lifted other skills the same way, so the fix names ordinary verbs once instead of special-casing the browser hub. |
| Two of the three outranked phrases got a phrase anchor and `review target` an allowlist entry | `audit the docs` and a question about what a skill needs belong to `sk-doc` alone. `review target` is a term both the review loop and the code skill's review use, so the bare phrase reads as either. |
| ASD-030 is recorded as PASS with the history search exiting 1 | Context Awareness is off on this machine, and the command answers that with exit 1 and a named error. The scenario had guessed exit 0 with no rows, so its expected result was corrected to what the build does. |
| The run result went into `benchmark/reports/` and the scenario files carry no date | The package validator rejects dated run evidence in a scenario file, and `record-playbook-run.cjs` is the one writer for a run folder. |
| The `mcp-tooling` manifest was refreshed and copied to its authored copy | The router reads the served copy and the sync check compares the authored one, so both had to be written before the check could pass. |
<!-- /ANCHOR:decisions -->

---

<!-- ANCHOR:verification -->
## Verification
<!-- FILL: Write one check per row with the exact output. GOOD: `ls logs/archive | wc -l` after `--keep 3`: 3. After a plain run: 10. Suite: PASSED. WEAK: All tests pass. -->

| Check | Result |
|-------|--------|
| `skill-graph-freshness.cjs --strict` | Exit 0, `SIGNAL DRIFT compiled vs disk: none` |
| `parent-skill-check.cjs .skilled/skills/mcp-browser-use` | `OK: parent-skill-check — all hard invariants passed, 0 warnings` |
| `generate-router-intent-signals.cjs --check --hub mcp-browser-use` | `missing=0, orphans=0`, `RESULT: PASSED` |
| `ci-router-vocabulary-reach.cjs --hub mcp-browser-use` | `outranked=0, no-reach=0, allowed=1`, `RESULT: PASSED`. The one allowed phrase is `core web vitals` |
| `compiled-route-admission.cjs` for `mcp-browser-use` and `mcp-tooling` | `8 pass, 0 drift, 0 stale, 0 n/a` and `12 pass, 0 drift, 0 stale, 0 n/a`, `Every hub passes the admission check.` |
| `compiled-route-manifest.cjs freshness` for both hubs | `"fresh":true` for `mcp-browser-use` at generation 1 and `mcp-tooling` at generation 4 |
| `compiled-route-sync.cjs --check` | `all 9 hubs resolve`, `all 69 served copies match their authored files` |
| Four `validate-playbook-package.cjs` runs | Hub `scenarios=8`, Aside `scenarios=38`, Chrome DevTools `scenarios=30`, Bladebro `scenarios=15`, `violations=0 warnings=0` on each |
| `check-markdown-links.cjs` | `7962 files, 16308 links checked, 0 broken` |
| Advisor vitest suite | `195 files, 3574 passed, 4 skipped`, up from 3569 by the five new cases |
| Editor prompt scored against the primary checkout's 16 skills | `sk-doc=0.82` alone, where the run before the last change returned the browser hub at 0.82 as well |
| `ci-router-vocabulary-reach.cjs` without `--hub` | `checked=9 hub(s), wrong-hub=0, outranked=0, no-reach=0, allowed=9`, `RESULT: PASSED` |
| `npm --prefix .skilled/skills/system-spec-kit/runtime/cli run check` | Exit 0, `Source/dist alignment check passed` |
| `record-playbook-run.cjs` for ASD-028 and ASD-030 | `2 PASS, verdict PASS` |
| `check_changelog_shape.py` on the 14 skill changelog entries | `SUMMARY files=14 pass=14 fail=0` |
| Alignment battery on the second-pass commit `8e7f1c8493a` | `pass=75 fail=0 cannot_run=0 not_applicable=5` |
| Alignment battery over both commits of the branch | `pass=169 fail=0 cannot_run=1 not_applicable=2` |
| 22-prompt replay through `compiled-route.cjs` | Byte-identical to `003-hub-routing-aside-first/scratch/replays/replay.out`, and `open this site and check the form` still routes to `mcp-aside-devtools` |
| Release coverage and env tokens | `missing=0` and `unlisted=0` |
| `validate.sh --strict` on this folder | `RESULT: PASSED` with 0 errors |
| `validate.sh --recursive --strict` on the parent | `RESULT: PASSED` for the parent and all four children |
<!-- /ANCHOR:verification -->

---

<!-- ANCHOR:limitations -->
## Known Limitations
<!-- FILL: Name one real limit and the workaround. GOOD: `--keep` deletes the older archives for good. Copy `logs/archive/` aside first when a run may cut too deep. WEAK: No limitations. -->

1. **The vendored copies carry no scorer.** Both passes are on `main` as `bc1718dd1cb`, pushed on the operator's yes, and the Product Owner repository and its workspace copy were synced to them. The advisor is not vendored there, so the scorer changes reach only this repository.
2. **A history search with results is not yet run.** Context Awareness is off on this machine, so `aside history search` exits 1. Turning it on is the user's choice. Until a run with it on, treat the result shape of a history search as unknown.
3. **One battery row still cannot start.** Over both commits the battery reports `cannot_run=1` for `S1-package-check` on `system-spec-kit/runtime/cli`, because the row asks for a `node_modules` folder there. The check it wraps was run by hand and exited 0. Making the row itself run takes an `npm install` in that folder, which waits for the operator's yes.
4. **The rarity limit still moves with the shared fleet.** It is a quarter of the shared skills, rounded down. A sixteenth shared skill raises it to four, and `page` would name the browser hub again. The case in `lexical-anchor-naming.vitest.ts` fails when that happens.
5. **The ordinary-verb set is a fixed list of 21 words.** A new ordinary verb that only one skill lists can lift that skill again. Add the word to `ORDINARY_VERBS` in `lexical.ts` when a prompt shows it.
6. **`audit the docs folder script for bugs` now ranks `sk-doc` first.** The new anchor takes 1.0 from `sk-code` on any prompt holding `audit the docs`. Both skills still pass the threshold on that prompt, so name the script or the language when the code skill is the one wanted.
<!-- /ANCHOR:limitations -->

---



