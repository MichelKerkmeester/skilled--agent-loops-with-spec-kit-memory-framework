---
title: "Tasks: Phase 4: alignment-findings-remediation"
description: "Task Format: T### [P?] Description (file path). Verify: <command> prints <expected output>"
trigger_phrases:
  - "alignment findings remediation tasks"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: tasks-core | v2.4 -->
# Tasks: Phase 4: alignment-findings-remediation

<!-- SPECKIT_LEVEL: 2 -->

---

<!-- ANCHOR:notation -->
## Task Notation
<!-- FILL: Keep the prefix table and add the two shell variables this task list uses. GOOD: `R` is `scripts/rotate-logs.sh`. `A` is `logs/archive/`. WEAK: Variables are defined below. -->

| Prefix | Meaning |
|--------|---------|
| `[ ]` | Pending |
| `[x]` | Completed |
| `[P]` | Parallelizable |
| `[B]` | Blocked |

`H` in the notes below is `.skilled/skills/mcp-browser-use`. `SR` is this packet's `scratch`. `A` is `.skilled/skills/mcp-browser-use/mcp-aside-devtools`.

**Task Format**: `T### [P?] Description (file path). Verify: <command> prints <expected output>`
<!-- /ANCHOR:notation -->

---

<!-- ANCHOR:phase-1 -->
## Phase 1: Setup
<!-- FILL: Replace the sample tasks with the real setup steps. Each task names a file and a verify command. GOOD: T001 Confirm `logs/archive/` holds 10 archives. Verify: `ls logs/archive | wc -l` prints 10. WEAK: T001 Set up the project. -->

- [x] T001 Work in the worktree branch and not in the primary checkout (`worktrees/659-aside-alignment-fixes`). Verify: `git -c core.fsmonitor=false rev-parse --abbrev-ref HEAD` prints `worktrees/659-aside-alignment-fixes`. Evidence: it printed that name. The packet lives only in this worktree.
- [x] T002 Copy both report runs and their fix plans into the packet (`SR/skilled-alignment/`, `SR/doc-alignment/`). Verify: `ls SR/skilled-alignment SR/doc-alignment` lists `report.md`, `fix-plan.md` and `findings.json` in each. Evidence: three files in each folder, so the packet carries its own evidence.
- [x] T003 Sort every finding into literal or judgment against its fix plan (`SR/skilled-alignment/fix-plan.md`, `SR/doc-alignment/fix-plan.md`). Verify: `rg -c '^## ' SR/skilled-alignment/fix-plan.md` prints 2, for the in-scope and the out-of-scope sections. Evidence: the change-range plan carries 36 findings and the doc plan 44, and each row names a file and a line or is marked judgment.
<!-- /ANCHOR:phase-1 -->

---

<!-- ANCHOR:phase-2 -->
## Phase 2: Implementation
<!-- FILL: Write one implementation task per file change. Add a `Verify:` line with the command and its expected output. GOOD: T002 Add the `--keep <n>` branch. Verify: `--keep 3` leaves 3 archives. WEAK: T002 Implement the feature. -->

- [x] T004 Apply the literal fixes from both plans (`.skilled/skills/`, `README.md`). Verify: `apply-fixes.cjs --root <worktree>` reports the applied count for each run. Evidence: it applied 5 from the change-range run and 29 from the doc run, 34 of the 80 findings.
- [x] T005 Start `aside mcp` with process substitution so the watchdog kills the server itself (`A/scripts/doctor.sh`, `A/examples/mcp-handshake-probe.sh`). Verify: the stub test counts leftover `aside mcp` processes after the probe. Evidence: the old script left 1 and the new script left 0. The process substitution sits at `scripts/doctor.sh:72` and the comment at line 80 says `$!` is the server itself.
- [x] T006 Answer `--help` in the agent task example (`A/examples/agent-task-session.sh`). Verify: `bash A/examples/agent-task-session.sh --help` exits 0 and prints a line starting `Usage: agent-task-session.sh`. Evidence: it printed the usage block with the three examples and exited 0.
- [x] T007 Name the caller variable in the REPL evidence example and the env template (`A/examples/repl-evidence-capture.sh`, `.env.example`). Verify: `rg -c 'ASIDE_AGENT_ID' .env.example` prints 1. Evidence: `.env.example:595` and `examples/repl-evidence-capture.sh:19`.
- [x] T008 Lift a list, show or inspect prompt that names an Aside surface in the shared read-only gate (`.skilled/skills/system-skilled-advisor/runtime/lib/scorer/fusion.ts`). Verify: `npx vitest run tests/scorer/route-gates.vitest.ts` passes. Evidence: the new branch starts at `fusion.ts:693` and the three new cases sit at `route-gates.vitest.ts:112` to `:122`.
- [x] T009 Correct the Aside mode docs against the installed build: parity labels, both REPL routing-recall scenarios and the negative control, the DOM example and the install step (`A/SKILL.md`, `A/references/`, `A/manual-testing-playbook/`). Verify: `rg -n 'Status labels' A/SKILL.md` prints one line that names `recorded`, `documented`, `not yet run` and `gap`. Evidence: the line is at `SKILL.md:227`, and the DOM example now opens a tab before it inspects the page.
- [x] T010 Add the settings and update catalog entry (`A/feature-catalog/install/settings-and-update.md`, `A/feature-catalog/feature-catalog.md`). Verify: `rg -c 'settings-and-update' A/feature-catalog/feature-catalog.md` prints 2. Evidence: the entry is named at `feature-catalog.md:105` and listed in the Install row at `:185`.
- [x] T011 Write ASD-027 to ASD-030 and wire them into the root playbook (`A/manual-testing-playbook/`, `A/manual-testing-playbook/manual-testing-playbook.md`). Verify: `validate-playbook-package.cjs --package A/manual-testing-playbook` prints `scenarios=38` and `violations=0`. Evidence: `PASS ... scenarios=38 categories=8 operator=38 ... violations=0 warnings=0`. The root playbook lists ASD-027 at line 161, ASD-030 at 174 and ASD-029 at 245.
- [x] T012 Run ASD-027 and ASD-029 live and record the account result (`A/manual-testing-playbook/agent-task/host-list-status.md`, `A/manual-testing-playbook/cli-lifecycle/site-skills-browse.md`). Verify: `aside host list --json` on this account exits 1 and names the plan it needs. Evidence: it exited 1 with `Remote Control requires the Pro plan`, and the scenario records that result rather than a pass.
- [x] T013 Correct the Chrome DevTools pages the doc report names (`H/mcp-chrome-devtools/`). Verify: `rg -n 'exit code is 80' H/mcp-chrome-devtools/manual-testing-playbook/recovery-and-failure/invalid-url.md` prints 1. Evidence: line 51 records `bdg "fake url"` exiting 80 with `Error: Invalid URL format: 'fake url' (contains spaces)`. The sandbox page no longer asks for `CHROME_FLAGS` and the cookie page states the isolation objective.
- [x] T014 Correct the Bladebro, Figma, Mobbin, Refero, ClickUp and Code Mode pages the doc report names (`.skilled/skills/mcp-tooling/`, `.skilled/skills/mcp-code-mode/`, `H/mcp-bladebro/`). Verify: `rg -n 'top-level .await.' .skilled/skills/mcp-code-mode/SKILL.md` prints one line that says a top-level await on a real promise runs. Evidence: line 106 now says the server wraps the code in an async function (`@utcp/code-mode` 1.2.12), after a live call returned `{"x":7}` for a top-level await.
- [x] T015 Update the repo-level docs the reports quote (`README.md`, `.skilled/changelog/skilled/v4.3.0.0.md`, `H/benchmark/README.md`, `H/manual-testing-playbook/manual-testing-playbook.md`, `.skilled/skills/sk-doc/sk-create-skill/references/`). Verify: `rg -c 'Aside comes first' README.md` prints 1. Evidence: `README.md:299`, and the changelog section `Browser work goes to Aside first` sits at `.skilled/changelog/skilled/v4.3.0.0.md:151`.
- [x] T016 Skip untracked runtime state under `.state/` in the link checker and keep each state folder's README checked (`.skilled/skills/system-spec-kit/runtime/cli/check-markdown-links.cjs`). Verify: `node .skilled/skills/system-spec-kit/runtime/cli/check-markdown-links.cjs` prints `0 broken`. Evidence: it printed `7960 files, 16307 links checked, 0 broken` in the worktree and the same in the primary checkout. The helper is at line 90.
- [x] T017 Record the one allowed routing phrase in the reach allowlist (`.skilled/skills/sk-doc/sk-create-skill/scripts/router-reach-allowlist.json`). Verify: `rg -c 'core web vitals' .skilled/skills/sk-doc/sk-create-skill/scripts/router-reach-allowlist.json` prints 1. Evidence: the entry sits at line 126, and the hub reach run reports `allowed=1`.
- [x] T018 Refresh the `mcp-tooling` compiled-route manifest and copy it to its authored copy (`.skilled/bin/lib/compiled-routing/013-live-activation/activation/mcp-tooling/manifest.json`, `specs/sk-doc/z_archive/019-skill-routing-refactor/015-router-unification-program/013-live-activation/activation/mcp-tooling/manifest.json`). Verify: `compiled-route-manifest.cjs freshness --hub mcp-tooling --skill-root .skilled/skills/mcp-tooling` prints `"fresh":true`. Evidence: it printed `"fresh":true,"causeCode":"fresh"` at generation 4, and the same for `mcp-browser-use` at generation 1.
<!-- /ANCHOR:phase-2 -->

---

<!-- ANCHOR:phase-3 -->
## Phase 3: Verification
<!-- FILL: Write one verification task per requirement. Each one runs a command. GOOD: T003 Run both invocations. Verify: `ls logs/archive | wc -l` prints 3 and 10. WEAK: T003 Test everything. -->

- [x] T019 Run the parent-skill checker with the hub path (`H`). Verify: it prints `OK: parent-skill-check`. Evidence: the last line printed `OK: parent-skill-check — all hard invariants passed, 0 warnings` and the exit was 0.
- [x] T020 Check that the skill graph on disk still matches its sources (`.skilled/skills/system-skilled-advisor/runtime/scripts/skill-graph.json`). Verify: `skill-graph-freshness.cjs --strict` exits 0. Evidence: it printed `SIGNAL DRIFT compiled vs disk: none` and exited 0.
- [x] T021 Check that every declared router intent has a signal (`H/ROUTER.md`). Verify: `generate-router-intent-signals.cjs --check --hub mcp-browser-use` prints RESULT: PASSED. Evidence: it printed `checked=1 hub(s), missing=0, orphans=0` and `RESULT: PASSED`.
- [x] T022 Check that every multi-word phrase the hub advertises reaches it (`H/graph-metadata.json`). Verify: `ci-router-vocabulary-reach.cjs --hub mcp-browser-use` prints RESULT: PASSED. Evidence: it printed `checked=1 hub(s), wrong-hub=0, outranked=0, no-reach=0, allowed=1` and `RESULT: PASSED`. The one allowed phrase is `core web vitals`.
- [x] T023 Run the admission check for both changed hubs (`H/hub-router.json`, `.skilled/skills/mcp-tooling/`). Verify: `compiled-route-admission.cjs --hub mcp-browser-use` prints `8 pass, 0 drift` and `--hub mcp-tooling` prints `12 pass, 0 drift`. Evidence: it printed `8 pass, 0 drift, 0 stale, 0 n/a` and `12 pass, 0 drift, 0 stale, 0 n/a`, and ended `Every hub passes the admission check.`
- [x] T024 Confirm every served copy matches its authored file (`.skilled/bin/compiled-routing/`, `specs/sk-doc/z_archive/`). Verify: `compiled-route-sync.cjs --check` prints `all 69 served copies match their authored files`. Evidence: it printed `all 9 hubs resolve` and `all 69 served copies match their authored files`.
- [x] T025 Validate the four playbook packages (`H/manual-testing-playbook/`, the three mode playbooks). Verify: each prints `violations=0`. Evidence: hub `scenarios=8`, Aside `scenarios=38`, Chrome DevTools `scenarios=30`, Bladebro `scenarios=15`, all with `violations=0 warnings=0`.
- [x] T026 Confirm the release coverage and the env docs (`README.md`, `.env.example`). Verify: the release-coverage check reports `missing=0` and the env-token check reports `unlisted=0`. Evidence: both printed those counts in the final state.
- [x] T027 Run the advisor suite (`.skilled/skills/system-skilled-advisor/runtime/tests/`). Verify: `npx vitest run` under `runtime` reports 195 files with 3569 passed and 4 skipped. Evidence: it printed `195 files, 3569 passed, 4 skipped`.
- [x] T028 Replay the 22 prompts through the compiled front door (`003-hub-routing-aside-first/scratch/replays/prompts.txt`). Verify: the output diffs against `003-hub-routing-aside-first/scratch/replays/replay.out` with no output. Evidence: the 22 lines are identical, and `open this site and check the form` still prints `route:mcp-aside-devtools`.
- [x] T029 Validate this folder and then the parent (`specs/mcp/mcp-browser-use/002-aside-2-0-alignment/`). Verify: `validate.sh --strict` on this folder prints RESULT: PASSED and `validate.sh --recursive --strict` on the parent prints RESULT: PASSED for the parent and all four children. Evidence: the strict run on this folder printed `RESULT: PASSED` with 0 errors, and the recursive run printed `RESULT: PASSED` on every line.
- [x] T030 Stop an ordinary verb from naming the one skill that lists it (`.skilled/skills/system-skilled-advisor/runtime/lib/scorer/lanes/lexical.ts`, `tests/scorer/lexical-anchor-naming.vitest.ts`). Verify: `npx vitest run tests/scorer/lexical-anchor-naming.vitest.ts` reports 5 passed, and the advisor returns no skill for `open file`. Evidence: the new case failed before the change with `expected [ 'mcp-browser-use' ] to deeply equal []` and 5 of 5 pass after it. `open this page in the editor and fix the typo` now returns `sk-doc` alone at 0.82, and `open this site and check the form` returns the browser hub at 0.916.
- [x] T031 Hand the two doc-hub phrases back to `sk-doc` and record `review target` (`.skilled/skills/system-skilled-advisor/runtime/lib/scorer/lanes/explicit.ts`, `tests/scorer/route-gates.vitest.ts`, `.skilled/skills/sk-doc/sk-create-skill/scripts/router-reach-allowlist.json`). Verify: `ci-router-vocabulary-reach.cjs` without `--hub` prints RESULT: PASSED. Evidence: it printed `checked=9 hub(s), wrong-hub=0, outranked=0, no-reach=0, allowed=9` and `RESULT: PASSED`, where the run before printed `outranked=3` and `RESULT: FAILED`.
- [x] T032 Reword the six `await` triage lines (five files under `H/mcp-chrome-devtools/manual-testing-playbook/mcp-parallel-instances/`, `.skilled/skills/mcp-browser-use/mcp-bladebro/manual-testing-playbook/mcp-lane/mcp-tools-and-code-mode.md`). Verify: a search for `still uses .await` and `tool calls are synchronous` under the browser hub, outside `benchmark/reports/`, prints nothing. Evidence: it printed nothing, and each line now names a server older than `@utcp/code-mode` 1.2.12.
- [x] T033 Run ASD-028 and ASD-030 on 2.26.1206.512 and record both (`A/manual-testing-playbook/`, `A/feature-catalog/repl/sub-profiles.md`, `A/feature-catalog/memory/memory-and-history.md`, `A/benchmark/reports/`). Verify: `record-playbook-run.cjs` prints the verdict and `validate-playbook-package.cjs --package A/manual-testing-playbook` prints `violations=0`. Evidence: ASD-028 exited 0 with `{"listed":true,"url":"https://example.com/","removed":true}`. ASD-030 gave a memory count of 5 with exit 0, and the history search exited 1 because Context Awareness is off. The recorder printed `2 PASS, verdict PASS` and the package printed `scenarios=38 ... violations=0 warnings=0`.
- [x] T034 Run the spec-kit CLI package check (`.skilled/skills/system-spec-kit/runtime/cli/`). Verify: `npm --prefix .skilled/skills/system-spec-kit/runtime/cli run check` exits 0. Evidence: exit 0, with `Source/dist alignment check passed` and `AST handler cycle check passed`. The folder needs no `node_modules` of its own, because the tools resolve from the parent package.
- [x] T035 Rerun the full gate set from the final state (`.skilled/skills/system-skilled-advisor/runtime/tests/`, `H`). Verify: the advisor suite, the hub gates, the four playbook packages, the link checker and the 22-prompt replay all pass. Evidence: `195 files, 3573 passed, 4 skipped`, `OK: parent-skill-check`, `missing=0, orphans=0`, `8 pass, 0 drift`, `all 69 served copies match their authored files`, `violations=0` four times, `7962 files, 16308 links checked, 0 broken` and a replay with no diff.
- [x] T036 Leave a privately linked skill out of the rarity count (`.skilled/skills/system-skilled-advisor/runtime/lib/scorer/lanes/lexical.ts`, `tests/scorer/lexical-anchor-naming.vitest.ts`). Verify: `npx vitest run tests/scorer/lexical-anchor-naming.vitest.ts` reports 6 passed, and the 16-skill fleet of the primary checkout returns `sk-doc` alone for the editor prompt. Evidence: the new case failed first with `expected true to be false`, and 6 of 6 pass after the change. Scored against the primary checkout with its `local-webflow` skill, the prompt returned `sk-doc=0.82` alone, `open the page in my editor` returned nothing and `debug the webflow page animation` still returned `local-webflow`. The full suite printed `195 files, 3574 passed, 4 skipped`.
- [x] T037 Give each touched skill and mode its own changelog entry and raise its version to match (14 `changelog/` folders under `.skilled/skills/`, 14 `SKILL.md` files and the three version JSON files of the `mcp-browser-use` and `sk-code` hubs). Verify: `check_changelog_shape.py` passes all 14 and `frontmatter-version.mjs verify` exits 0. Evidence: `SUMMARY files=14 pass=14 fail=0`, `[verify] 5818 files | ok=3222`, and `parent-skill-check.cjs` printed `OK` for `mcp-browser-use`, `sk-code`, `mcp-tooling` and `sk-doc`.
<!-- /ANCHOR:phase-3 -->

---

<!-- ANCHOR:completion -->
## Completion Criteria
<!-- FILL: Keep the three completion lines and add the one artifact that proves the phase is done. GOOD: `--keep 3` leaves 3 archives and the suite passes. WEAK: Work is complete. -->

- [x] All tasks marked `[x]`
- [x] No `[B]` blocked tasks remaining
- [x] Manual verification passed
- [x] `compiled-route-sync.cjs --check` prints 69 of 69 copies and the replay diffs clean
<!-- /ANCHOR:completion -->

---

<!-- ANCHOR:cross-refs -->
## Cross-References
<!-- FILL: Name the spec and plan files. Add the decision record when the packet has one. GOOD: Specification: `spec.md`. Plan: `plan.md`. WEAK: See the other docs. -->

- **Specification**: See `spec.md`
- **Plan**: See `plan.md`
- **Decision record**: See `decision-record.md`
<!-- /ANCHOR:cross-refs -->

---

## Verification Checklist
<!-- FILL: Fill each checklist section below. GOOD: Each CHK line names the command that answers it. WEAK: The checklist is done. -->

<!-- ANCHOR:protocol -->
## Verification Protocol
<!-- FILL: Keep the three rows and add the rule this packet uses for a blocked task. GOOD: P0 blocks close. P1 needs a recorded reason. WEAK: Follow the priorities. -->

| Priority | Handling | Completion Impact |
|----------|----------|-------------------|
| **[P0]** | HARD BLOCKER | Cannot claim done until complete |
| **[P1]** | Required | Must complete OR get user approval |
| **[P2]** | Optional | Can defer with documented reason |
<!-- /ANCHOR:protocol -->

---

<!-- ANCHOR:pre-impl -->
## Pre-Implementation
<!-- FILL: Write one check per setup fact, each with a command. GOOD: CHK-001 [P0] The start commit is in `goal.md` section 4. WEAK: Setup is ready. -->

- [x] CHK-001 [P0] Requirements documented in spec.md Evidence: `spec.md` holds ten requirements.
- [x] CHK-002 [P0] Technical approach defined in plan.md Evidence: `plan.md` names the surfaces, the two passes and the gates that decide the result.
- [x] CHK-003 [P1] Phases 1 to 3 are Complete, so the reports describe a hub that already prefers Aside Evidence: `validate.sh --strict` printed RESULT: PASSED for each earlier child.
<!-- /ANCHOR:pre-impl -->

---

<!-- ANCHOR:code-quality -->
## Code Quality
<!-- FILL: Write one check per file rule. A command must answer it. GOOD: CHK-010 [P0] `bash -n scripts/rotate-logs.sh` exits 0. WEAK: Code is clean. -->

- [x] CHK-010 [P0] The parent-skill checker reports the hub as conforming Evidence: `parent-skill-check.cjs H` printed `OK: parent-skill-check — all hard invariants passed, 0 warnings`.
- [x] CHK-011 [P0] The link checker reports no broken link Evidence: `check-markdown-links.cjs` printed `7962 files, 16308 links checked, 0 broken`.
- [x] CHK-012 [P1] Every declared router intent has a signal Evidence: `generate-router-intent-signals.cjs --check` printed `missing=0, orphans=0` and `RESULT: PASSED`.
- [x] CHK-013 [P1] Every served copy matches its authored file Evidence: `compiled-route-sync.cjs --check` printed `all 69 served copies match their authored files`.
<!-- /ANCHOR:code-quality -->

---

<!-- ANCHOR:testing -->
## Testing Checklist
<!-- FILL: Write one check per acceptance criterion. GOOD: CHK-020 [P0] `--keep 3` leaves 3 archives. WEAK: Tests pass. -->

- [x] CHK-020 [P0] All acceptance criteria met Evidence: every row in `acceptance-criteria.md` is Met.
- [x] CHK-021 [P0] The advisor suite passes Evidence: `195 files, 3574 passed, 4 skipped`, which is the 3569 of the first pass plus the five new cases.
- [x] CHK-022 [P1] The four playbook packages pass Evidence: `violations=0` on hub, Aside, Chrome DevTools and Bladebro.
- [x] CHK-023 [P1] The routing replay is unchanged Evidence: the 22-prompt diff printed nothing.
- [x] CHK-024 [P1] The fleet-wide reach check passes Evidence: `ci-router-vocabulary-reach.cjs` without `--hub` printed `outranked=0` and `RESULT: PASSED`.
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:fix-completeness -->
## FIX ADDENDUM: FIX COMPLETENESS
<!-- FILL: Write this section when the packet fixes a reported finding. Delete it otherwise. GOOD: CHK-FIX-001 [P0] Every finding names one class. WEAK: All findings handled. -->

- [x] CHK-FIX-001 [P0] Each actionable finding has a finding class: `instance-only`, `class-of-bug`, `cross-consumer`, `algorithmic`, `matrix/evidence`, or `test-isolation`. Evidence: the fix plans carry the 80 rows and each row is literal, judgment or outside the scope.
- [x] CHK-FIX-002 [P0] Same-class producer inventory completed, or instance-only status proven by grep. Evidence: the doc report names each page to change, and each page was edited in place.
- [x] CHK-FIX-003 [P0] Consumer inventory completed for changed helpers, policies, schema fields, response fields, docs, and tests. Evidence: the shared scorer branch is covered by `route-gates.vitest.ts`, and the link checker by its own run over the worktree.
- [x] CHK-FIX-004 [P0] Security/path/parser/redaction fixes include adversarial table tests for delimiter, joined-input, outside-root, no-op, and fallback cases. Evidence: the three new scorer cases include the ordinary-word negatives `sets aside memory` and `set aside history`.
- [x] CHK-FIX-005 [P1] Matrix axes and row count are listed before completion is claimed. Evidence: `spec.md` names 36 and 44 findings by severity and 83 changed paths.
- [x] CHK-FIX-006 [P1] Hostile env/global-state variant executed when tests or code read process-wide state. Evidence: the doctor stub test ran the probe with a stub `aside` binary and counted the leftover processes.
- [x] CHK-FIX-007 [P1] Evidence is pinned to a fix SHA or explicit diff range, not a moving branch-relative range. Evidence: the change-range report is pinned to `e43288f51d2..e46037c9361`, and the first pass is commit `94755b2ef55` in worktree 659.
<!-- /ANCHOR:fix-completeness -->

---

<!-- ANCHOR:security -->
## Security
<!-- FILL: Write one check per security surface. Write `N/A` with a reason when none applies. GOOD: CHK-030 [P0] `scripts/rotate-logs.sh` reads no credential. WEAK: Security is fine. -->

- [x] CHK-030 [P0] No account address or home path appears in a changed file Evidence: `check-env-tokens` reports `unlisted=0`, and a search for an address or a home path over the changed docs printed nothing.
- [x] CHK-031 [P0] No credential, token or cookie value is written into a doc or an example Evidence: the new pages name the variable and never a value.
- [x] CHK-032 [P1] A playbook scenario changes no account or profile without saying so Evidence: ASD-028 states that it creates a Sub-profile and names the account it uses.
<!-- /ANCHOR:security -->

---

<!-- ANCHOR:docs -->
## Documentation
<!-- FILL: Write one check per document that must agree. GOOD: CHK-040 [P1] `spec.md` and `tasks.md` both name `--keep <n>`. WEAK: Docs are updated. -->

- [x] CHK-040 [P1] Spec/plan/tasks synchronized Evidence: `spec.md`, `plan.md` and `tasks.md` name the same areas and the same gates.
- [x] CHK-041 [P1] The parent phase map and handoff row name phase 4 Evidence: the phase map row reads Complete and the handoff row names the gates and the replay.
- [x] CHK-042 [P2] The hub changelog entry is current Evidence: `.skilled/changelog/skilled/v4.3.0.0.md` carries the browser hub section at line 151.
<!-- /ANCHOR:docs -->

---

<!-- ANCHOR:file-org -->
## File Organization
<!-- FILL: Write one check per file location rule. GOOD: CHK-050 [P1] Test copies live under `scratch/test/`. WEAK: Files are organized. -->

- [x] CHK-050 [P1] Temp files in scratch/ only Evidence: both reports and their fix plans sit under `scratch/`, and the replay script stayed outside the repo.
- [x] CHK-051 [P1] scratch/ cleaned before completion Evidence: `scratch/` holds six files plus `.gitkeep`, all kept as the finding record.
<!-- /ANCHOR:file-org -->

---

<!-- ANCHOR:summary -->
## Verification Summary
<!-- FILL: Count the boxes by priority and write the three totals. GOOD: P0 12, P1 13, P2 1. WEAK: Most items done. -->

| Category | Total | Verified |
|----------|-------|----------|
| P0 Items | 12 | 12/12 |
| P1 Items | 14 | 14/14 |
| P2 Items | 1 | 1/1 |

**Verification Date**: 2026-12-06
<!-- /ANCHOR:summary -->

---



