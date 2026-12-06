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
    last_updated_at: "2026-12-06T17:02:31Z"
    last_updated_by: "generate-context"
    recent_action: "Applied both alignment fix sets in worktree 659"
    next_safe_action: "Run compiled-route-manifest.cjs refresh for both changed hubs"
    packet_purpose: "Parent purpose (specs/mcp/mcp-browser-use/002-aside-2-0-alignment): The Aside mode, its catalog and playbook, and the hub routing all describe and prefer Aside as it works on 2.26.1206.512."
    blockers: []
    key_files:
      - ".skilled/skills/mcp-browser-use/mcp-aside-devtools/scripts/doctor.sh"
      - ".skilled/skills/system-skilled-advisor/runtime/lib/scorer/fusion.ts"
      - ".skilled/skills/system-spec-kit/runtime/cli/check-markdown-links.cjs"
      - ".skilled/skills/mcp-browser-use/hub-router.json"
      - ".skilled/skills/mcp-browser-use/mcp-aside-devtools/manual-testing-playbook/manual-testing-playbook.md"
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "scaffold-004-alignment-findings-remediation"
      parent_session_id: null
    session_ref:
      runtime: "claude"
      sessionId: "0047c643-8608-40fd-ba48-f36e6333d271"
      workspace: "/Users/michelkerkmeester/worktrees/public/659-aside-alignment-fixes"
      savedAt: "2026-12-06T17:02:31Z"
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
<!-- /ANCHOR:what-built -->

---

<!-- ANCHOR:how-delivered -->
## How It Was Delivered
<!-- FILL: Name the commands that proved it and the order they ran. GOOD: Ran `--keep 3` and a plain run, then the suite. All three passed. WEAK: Tested and shipped. -->

Both reports and their fix plans were copied into `scratch/`, then `apply-fixes.cjs --root <worktree>` applied the literal edits. The judgment fixes were written by hand, area by area, and the gates ran in this order from the final state: `skill-graph-freshness.cjs --strict`, `parent-skill-check.cjs` with the hub path, `generate-router-intent-signals.cjs --check`, `ci-router-vocabulary-reach.cjs --hub mcp-browser-use`, `compiled-route-admission.cjs` for both changed hubs, `compiled-route-sync.cjs --check`, the four playbook packages, `check-markdown-links.cjs`, the advisor suite, the release-coverage and env-token checks, and last the 22-prompt replay. The replay diffed clean against `003-hub-routing-aside-first/scratch/replays/replay.out`. Nothing was committed, merged or pushed.
<!-- /ANCHOR:how-delivered -->

---

<!-- ANCHOR:decisions -->
## Key Decisions
<!-- FILL: Write one decision per row. Give the reason, not the label. GOOD: Option over environment variable: one run can pick a different count without editing config. WEAK: Used the best approach. -->

| Decision | Why |
|----------|-----|
| The report tool applied the literal fixes and the judgment fixes were written by hand | The operator's answer was "Tool for literal, me for judgment", and a literal edit can name a file and a line while a judgment call needs the installed build. |
| The four page-opening phrases were restored, not narrowed | The narrowing made `open this site and check the form` defer and did not remove the editor tie, so the original wording came back and the three files are unchanged in the final state. |
| The editor prompt tie at 0.82 was left alone | It predates the Aside commit and sits in the shared scorer, so changing it would move scoring for every hub rather than for this one. |
| Six conditional playbook triage lines were left as written | They mention the old `await` error on a condition no run hit, and the main rule was corrected in eleven docs. |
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
| `check-markdown-links.cjs` | `7960 files, 16307 links checked, 0 broken` |
| Advisor vitest suite | `195 files, 3569 passed, 4 skipped` |
| 22-prompt replay through `compiled-route.cjs` | Byte-identical to `003-hub-routing-aside-first/scratch/replays/replay.out`, and `open this site and check the form` still routes to `mcp-aside-devtools` |
| Release coverage and env tokens | `missing=0` and `unlisted=0` |
| `validate.sh --strict` on this folder | `RESULT: PASSED` with 0 errors |
| `validate.sh --recursive --strict` on the parent | `RESULT: PASSED` for the parent and all four children |
<!-- /ANCHOR:verification -->

---

<!-- ANCHOR:limitations -->
## Known Limitations
<!-- FILL: Name one real limit and the workaround. GOOD: `--keep` deletes the older archives for good. Copy `logs/archive/` aside first when a run may cut too deep. WEAK: No limitations. -->

1. **The editor prompt tie is still there.** `open this page in the editor and fix the typo` scores the browser hub at 0.82, and it did so before the Aside commit. The cause sits in the shared scorer, so no hub change moves it. The workaround is the hub router, which defers on that prompt and selects no browser mode.
2. **Six conditional playbook triage lines still name the old `await` error.** They fire only on a condition no run hit. Read the main rule in `.skilled/skills/mcp-code-mode/SKILL.md:106` when the two disagree.
3. **Two new scenarios are written and not run.** ASD-028 and ASD-030 have never run on build 2.26.1206.512. Treat them as written, not proven, until a run records its evidence.
4. **Nothing is committed, merged or pushed.** All 83 paths sit uncommitted in worktree 659, and the operator has not been asked for a merge. The vendored Product Owner and Barter copies trail until then.
5. **The fleet-wide reach check reports three outranked phrases.** Run without `--hub`, `ci-router-vocabulary-reach.cjs` fails on two `sk-doc` phrases and one `system-deep-loop` phrase. The `mcp-browser-use` row passes with `allowed=1`, and the two failing rows sit outside the browser hub. This packet records them and leaves them as they are.
<!-- /ANCHOR:limitations -->

---



