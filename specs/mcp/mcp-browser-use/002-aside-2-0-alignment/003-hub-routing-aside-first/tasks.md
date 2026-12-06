---
title: "Tasks: Phase 3: hub-routing-aside-first"
description: "Task Format: T### [P?] Description (file path). Verify: <command> prints <expected output>"
trigger_phrases:
  - "hub routing aside first tasks"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: tasks-core | v2.4 -->
# Tasks: Phase 3: hub-routing-aside-first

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

`H` in the notes below is `.skilled/skills/mcp-browser-use`. `SR` is this packet's `scratch/replays`.

**Task Format**: `T### [P?] Description (file path). Verify: <command> prints <expected output>`
<!-- /ANCHOR:notation -->

---

<!-- ANCHOR:phase-1 -->
## Phase 1: Setup
<!-- FILL: Replace the sample tasks with the real setup steps. Each task names a file and a verify command. GOOD: T001 Confirm `logs/archive/` holds 10 archives. Verify: `ls logs/archive | wc -l` prints 10. WEAK: T001 Set up the project. -->

- [x] T001 Record the routing baseline on the unchanged hub (`scratch/replays/baseline-main.out`). Verify: a replay of `scratch/replays/prompts.txt` on `main` prints `route:mcp-chrome-devtools` for `run a Lighthouse audit on this page`. Evidence: the replay ran against `main` at `e43288f51d2`, where the hub is unchanged. It printed `route:mcp-chrome-devtools` for the five Chrome-only prompts and `defer:` for `open this site and check the form`. The baseline was taken from `main` after the build and not before the first edit.
- [x] T002 Record the checker baseline on the unchanged hub (`.skilled/skills/mcp-browser-use`). Verify: `parent-skill-check.cjs .skilled/skills/mcp-browser-use` on `main` prints `OK: parent-skill-check`. Evidence: on `main` it printed `OK: parent-skill-check — all hard invariants passed, 0 warnings`.
<!-- /ANCHOR:phase-1 -->

---

<!-- ANCHOR:phase-2 -->
## Phase 2: Implementation
<!-- FILL: Write one implementation task per file change. Add a `Verify:` line with the command and its expected output. GOOD: T002 Add the `--keep <n>` branch. Verify: `--keep 3` leaves 3 archives. WEAK: T002 Implement the feature. -->

- [x] T003 Reorder the tie-break and add the Aside signals in the hub router (`.skilled/skills/mcp-browser-use/hub-router.json`). Verify: `jq -c '..|.tieBreak? // empty'` on it prints the order Aside, Bladebro, Chrome DevTools. Evidence: it printed `["mcp-aside-devtools","mcp-bladebro","mcp-chrome-devtools"]`.
- [x] T004 Reorder the modes and add the Aside 2.0 aliases in the registry (`.skilled/skills/mcp-browser-use/mode-registry.json`). Verify: `jq -c '[.modes[].workflowMode]'` on it prints the same order. Evidence: it printed `["mcp-aside-devtools","mcp-bladebro","mcp-chrome-devtools"]`.
- [x] T005 Rewrite the mode table, the capability matrix, the tie-break sentence and the fallback subsection (`.skilled/skills/mcp-browser-use/SKILL.md`). Verify: `rg -c "Aside comes before Bladebro. Bladebro comes before Chrome DevTools"` on it prints 1 and `rg -c "command -v aside"` prints 1 or more. Evidence: both counts printed 1. The file is at version 1.2.0.0.
- [x] T006 Add the Aside vocabulary to the hub graph metadata (`.skilled/skills/mcp-browser-use/graph-metadata.json`). Verify: `rg -c 'aside session resume'` on it prints 1 or more. Evidence: `rg -n` found `aside session resume` at line 128 with the memory, history, host, skills and sub-profile phrases beside it.
- [x] T007 State the new order and the generic-work rule in the hub router document (`.skilled/skills/mcp-browser-use/ROUTER.md`). Verify: `rg -c 'Aside is the first choice'` on it prints 1 or more. Evidence: line 30 says generic browser work fires the Aside intent because Aside is the first choice. The file is at version 1.1.8.0.
- [x] T008 Update the hub README and description to the new order (`.skilled/skills/mcp-browser-use/README.md`, `.skilled/skills/mcp-browser-use/description.json`). Verify: `rg -c 'The tie-break order is Aside, then Bladebro, then Chrome DevTools'` on the README prints 1. Evidence: the count printed 1, at README line 46. `description.json` names `mcp-aside-devtools` first.
- [x] T009 Map the REPL reference and add the `SESSION` and `MEMORY` intents in the mode router (`.skilled/skills/mcp-browser-use/mcp-aside-devtools/ROUTER.md`). Verify: `rg -c 'repl-api'` on it prints 1 or more. Evidence: `references/repl-api.md` is mapped at line 96 and the two intents sit at lines 87 and 88.
- [x] T010 Add the generic-request scenario and list it in the hub playbook root (`.skilled/skills/mcp-browser-use/manual-testing-playbook/hub-routing/generic-browser-work-aside.md`, `.skilled/skills/mcp-browser-use/manual-testing-playbook/manual-testing-playbook.md`). Verify: `validate-playbook-package.cjs --package .skilled/skills/mcp-browser-use/manual-testing-playbook` prints `scenarios=8` and `violations=0`. Evidence: it printed `scenarios=8 ... violations=0 warnings=0`.
- [x] T011 Write the hub changelog entry (`.skilled/skills/mcp-browser-use/changelog/v1.2.0.0.md`). Verify: `check_changelog_shape.py` on it prints PASS. Evidence: it printed `PASS` and `SUMMARY files=1 pass=1 fail=0`.
- [x] T012 Regenerate the leaf manifest, the canary fixture and the activation manifest, then rebuild the advisor (`.skilled/skills/mcp-browser-use/leaf-manifest.json`). Verify: `compiled-route-sync.cjs --check` prints that every served copy matches. Evidence: it printed `all 69 served copies match their authored files`.
<!-- /ANCHOR:phase-2 -->

---

<!-- ANCHOR:phase-3 -->
## Phase 3: Verification
<!-- FILL: Write one verification task per requirement. Each one runs a command. GOOD: T003 Run both invocations. Verify: `ls logs/archive | wc -l` prints 3 and 10. WEAK: T003 Test everything. -->

- [x] T013 Run the parent-skill checker with the hub path (`.skilled/skills/mcp-browser-use`). Verify: its subject line names `mcp-browser-use` and it prints `OK: parent-skill-check`. Evidence: the first line printed `INFO: Parent skill: .skilled/skills/mcp-browser-use` and the last printed `OK: parent-skill-check — all hard invariants passed, 0 warnings`, with exit 0.
- [x] T014 Check the router intent signals (`.skilled/skills/mcp-browser-use/ROUTER.md`). Verify: `generate-router-intent-signals.cjs --check --hub mcp-browser-use` prints RESULT: PASSED. Evidence: it printed `declared=110 signals=122 missing=  0 orphans=  0` and `RESULT: PASSED`.
- [x] T015 Run the admission check for the hub (`.skilled/skills/mcp-browser-use/hub-router.json`). Verify: `compiled-route-admission.cjs --hub mcp-browser-use` prints 0 drift. Evidence: it printed `8 pass, 0 drift, 0 stale, 0 n/a`.
- [x] T016 Replay the 22 prompts through the compiled front door (`scratch/replays/prompts.txt`). Verify: the output matches `scratch/replays/replay.out`. Evidence: the replay ran again from the final state and `diff` against `scratch/replays/replay.out` printed nothing. Nine prompts route to `mcp-aside-devtools`, six to `mcp-chrome-devtools` and one to `mcp-bladebro`, and the six out-of-domain prompts defer.
- [x] T017 Probe the rebuilt advisor (`.skilled/skills/mcp-browser-use/graph-metadata.json`). Verify: `advisor_recommend` for `use aside session resume` returns `mcp-browser-use` first. Evidence: it returned `mcp-browser-use:0.95` with the route `mcp-aside-devtools`.
<!-- /ANCHOR:phase-3 -->

---

<!-- ANCHOR:completion -->
## Completion Criteria
<!-- FILL: Keep the three completion lines and add the one artifact that proves the phase is done. GOOD: `--keep 3` leaves 3 archives and the suite passes. WEAK: Work is complete. -->

- [x] All tasks marked `[x]`
- [x] No `[B]` blocked tasks remaining
- [x] Manual verification passed
<!-- /ANCHOR:completion -->

---

<!-- ANCHOR:cross-refs -->
## Cross-References
<!-- FILL: Name the spec and plan files. Add the decision record when the packet has one. GOOD: Specification: `spec.md`. Plan: `plan.md`. WEAK: See the other docs. -->

- **Specification**: See `spec.md`
- **Plan**: See `plan.md`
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

- [x] CHK-001 [P0] Requirements documented in spec.md Evidence: `spec.md` holds seven requirements.
- [x] CHK-002 [P0] Technical approach defined in plan.md Evidence: `plan.md` names the surfaces, the regeneration step and the three checks.
- [x] CHK-003 [P1] Phases 1 and 2 are Complete, so the hub describes a mode that matches Aside 2.0 Evidence: `validate.sh --strict` printed RESULT: PASSED for both phases.
<!-- /ANCHOR:pre-impl -->

---

<!-- ANCHOR:code-quality -->
## Code Quality
<!-- FILL: Write one check per file rule. A command must answer it. GOOD: CHK-010 [P0] `bash -n scripts/rotate-logs.sh` exits 0. WEAK: Code is clean. -->

- [x] CHK-010 [P0] The parent-skill checker reports the hub as conforming Evidence: `parent-skill-check.cjs .skilled/skills/mcp-browser-use` printed `OK: parent-skill-check — all hard invariants passed, 0 warnings`.
- [x] CHK-011 [P0] The admission check reports no drift for the hub Evidence: `compiled-route-admission.cjs --hub mcp-browser-use` printed `8 pass, 0 drift, 0 stale, 0 n/a`.
- [x] CHK-012 [P1] Every declared router intent has a signal Evidence: `generate-router-intent-signals.cjs --check --hub mcp-browser-use` printed `missing=  0 orphans=  0` and `RESULT: PASSED`.
- [x] CHK-013 [P1] Every served copy matches its authored file Evidence: `compiled-route-sync.cjs --check` printed `all 69 served copies match their authored files`.
<!-- /ANCHOR:code-quality -->

---

<!-- ANCHOR:testing -->
## Testing Checklist
<!-- FILL: Write one check per acceptance criterion. GOOD: CHK-020 [P0] `--keep 3` leaves 3 archives. WEAK: Tests pass. -->

- [x] CHK-020 [P0] All acceptance criteria met Evidence: all seven rows in `acceptance-criteria.md` are Met.
- [x] CHK-021 [P0] Chrome-only requests stay on Chrome DevTools Evidence: the Lighthouse, raw CDP, HAR export, own-Chrome and performance-trace prompts print `route:mcp-chrome-devtools` in `scratch/replays/replay.out`, the same as in `scratch/replays/baseline-main.out`.
- [x] CHK-022 [P1] No new signal captures an out-of-domain phrase Evidence: six out-of-domain prompts print `defer:` in `scratch/replays/replay.out`, among them `leaving aside memory usage, why is the build slow` and `host the docs on a remote host`.
- [x] CHK-023 [P1] A generic browser request reaches Aside Evidence: `open this site and check the form` prints `route:mcp-aside-devtools`. On `main` it printed `defer:`.
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:security -->
## Security
<!-- FILL: Write one check per security surface. Write `N/A` with a reason when none applies. GOOD: CHK-030 [P0] `scripts/rotate-logs.sh` reads no credential. WEAK: Security is fine. -->

- [x] CHK-030 [P0] A fallback never changes account, profile or permission mode without saying so Evidence: `.skilled/skills/mcp-browser-use/SKILL.md` line 113 and `.skilled/skills/mcp-browser-use/mcp-aside-devtools/SKILL.md` line 63 both state it.
- [x] CHK-031 [P0] No account address or home path appears in a changed hub file Evidence: a search for an address or a home path over the nine hub files and the two new files printed nothing.
- [x] CHK-032 [P1] Attaching to the user's own Chrome stays on Chrome DevTools Evidence: `attach to my own chrome and read the console` prints `route:mcp-chrome-devtools` in `scratch/replays/replay.out`.
<!-- /ANCHOR:security -->

---

<!-- ANCHOR:docs -->
## Documentation
<!-- FILL: Write one check per document that must agree. GOOD: CHK-040 [P1] `spec.md` and `tasks.md` both name `--keep <n>`. WEAK: Docs are updated. -->

- [x] CHK-040 [P1] Spec/plan/tasks synchronized Evidence: `spec.md`, `plan.md` and `tasks.md` name the same hub files and the same order.
- [x] CHK-041 [P1] The hub `SKILL.md`, `ROUTER.md` and `README.md` state the same order Evidence: `SKILL.md` line 77, `ROUTER.md` line 30 and `README.md` line 46 each put Aside first.
- [x] CHK-042 [P2] The hub changelog entry has the required shape Evidence: `check_changelog_shape.py` printed PASS for `.skilled/skills/mcp-browser-use/changelog/v1.2.0.0.md`.
<!-- /ANCHOR:docs -->

---

<!-- ANCHOR:file-org -->
## File Organization
<!-- FILL: Write one check per file location rule. GOOD: CHK-050 [P1] Test copies live under `scratch/test/`. WEAK: Files are organized. -->

- [x] CHK-050 [P1] Temp files in scratch/ only Evidence: the replay prompts and outputs sit under `scratch/replays/`.
- [x] CHK-051 [P1] scratch/ cleaned before completion Evidence: `scratch/replays/` holds four files, kept as the routing record. The canary harness build folders were removed.
<!-- /ANCHOR:file-org -->

---

<!-- ANCHOR:summary -->
## Verification Summary
<!-- FILL: Count the boxes by priority and write the three totals. GOOD: P0 12, P1 13, P2 1. WEAK: Most items done. -->

| Category | Total | Verified |
|----------|-------|----------|
| P0 Items | 8 | 8/8 |
| P1 Items | 10 | 10/10 |
| P2 Items | 1 | 1/1 |

**Verification Date**: 2026-12-06
<!-- /ANCHOR:summary -->

---



