---
title: "Tasks: Phase 2: aside-catalog-and-playbook-v2"
description: "Task Format: T### [P?] Description (file path). Verify: <command> prints <expected output>"
trigger_phrases:
  - "aside catalog and playbook v2 tasks"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: tasks-core | v2.4 -->
# Tasks: Phase 2: aside-catalog-and-playbook-v2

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

`M` in the notes below is `.skilled/skills/mcp-browser-use/mcp-aside-devtools`. `FC` is `.skilled/skills/mcp-browser-use/mcp-aside-devtools/feature-catalog`. `PB` is `.skilled/skills/mcp-browser-use/mcp-aside-devtools/manual-testing-playbook`.

**Task Format**: `T### [P?] Description (file path). Verify: <command> prints <expected output>`
<!-- /ANCHOR:notation -->

---

<!-- ANCHOR:phase-1 -->
## Phase 1: Setup
<!-- FILL: Replace the sample tasks with the real setup steps. Each task names a file and a verify command. GOOD: T001 Confirm `logs/archive/` holds 10 archives. Verify: `ls logs/archive | wc -l` prints 10. WEAK: T001 Set up the project. -->

- [x] T001 Record the validator baseline (`.skilled/skills/mcp-browser-use/mcp-aside-devtools/feature-catalog`, `.skilled/skills/mcp-browser-use/mcp-aside-devtools/manual-testing-playbook`). Verify: `validate_catalog_package.py --package mcp-browser-use/mcp-aside-devtools` prints `PASS: 0 violations` and `validate-playbook-package.cjs --package .skilled/skills/mcp-browser-use/mcp-aside-devtools/manual-testing-playbook` prints `scenarios=29`. Evidence: both validators ran before the first edit and printed `PASS: 0 violations` and `scenarios=29 ... violations=0`.
- [x] T002 Write one brief per file for the cli-pi children (`scratch/briefs/`). Verify: `ls scratch/briefs | wc -l` prints 35 or more. Evidence: `ls scratch/briefs | wc -l` printed 41: the header, 39 file briefs and the playbook root brief.
<!-- /ANCHOR:phase-1 -->

---

<!-- ANCHOR:phase-2 -->
## Phase 2: Implementation
<!-- FILL: Write one implementation task per file change. Add a `Verify:` line with the command and its expected output. GOOD: T002 Add the `--keep <n>` branch. Verify: `--keep 3` leaves 3 archives. WEAK: T002 Implement the feature. -->

- [x] T003 Update the eleven existing catalog entries (`.skilled/skills/mcp-browser-use/mcp-aside-devtools/feature-catalog/**/*.md`). Verify: `rg -l '1\.26\.626\.1517' .skilled/skills/mcp-browser-use/mcp-aside-devtools/feature-catalog` prints nothing. Evidence: the `rg -l` search printed nothing.
- [x] T004 Create the five new catalog entries (`.skilled/skills/mcp-browser-use/mcp-aside-devtools/feature-catalog/task/session-control.md`, `.skilled/skills/mcp-browser-use/mcp-aside-devtools/feature-catalog/memory/memory-and-history.md`, `.skilled/skills/mcp-browser-use/mcp-aside-devtools/feature-catalog/repl/site-skills.md`, `.skilled/skills/mcp-browser-use/mcp-aside-devtools/feature-catalog/repl/sub-profiles.md`, `.skilled/skills/mcp-browser-use/mcp-aside-devtools/feature-catalog/task/remote-hosts.md`). Verify: `ls` on the five paths exits 0. Evidence: `ls` on the five paths exited 0.
- [x] T005 Update the catalog root (`.skilled/skills/mcp-browser-use/mcp-aside-devtools/feature-catalog/feature-catalog.md`). Verify: `rg -c 'session-control|memory-and-history|site-skills|sub-profiles|remote-hosts'` on it prints 5 or more. Evidence: the count printed 6.
- [x] T006 Update the eighteen existing scenarios that name the earlier surface (`.skilled/skills/mcp-browser-use/mcp-aside-devtools/manual-testing-playbook/**/*.md`). Verify: `rg -l '1\.26\.626\.1517' .skilled/skills/mcp-browser-use/mcp-aside-devtools/manual-testing-playbook` prints nothing. Evidence: the `rg -l` search printed nothing.
- [x] T007 Rewrite the unbound-profile scenario as profile binding (`.skilled/skills/mcp-browser-use/mcp-aside-devtools/manual-testing-playbook/mcp-transport/unbound-profile-error.md`). Verify: `rg -c 'browser_profiles' ` on it prints 1 or more. Evidence: the count printed 11.
- [x] T008 Create the five new scenarios (`.skilled/skills/mcp-browser-use/mcp-aside-devtools/manual-testing-playbook/agent-task/session-inspect-stop.md`, `.skilled/skills/mcp-browser-use/mcp-aside-devtools/manual-testing-playbook/agent-task/json-result-shape.md`, `.skilled/skills/mcp-browser-use/mcp-aside-devtools/manual-testing-playbook/mcp-transport/four-tool-inventory.md`, `.skilled/skills/mcp-browser-use/mcp-aside-devtools/manual-testing-playbook/mcp-transport/memory-mode-discovery.md`, `.skilled/skills/mcp-browser-use/mcp-aside-devtools/manual-testing-playbook/devtools-parity/console-log-capture.md`). Verify: `ls` on the five paths exits 0. Evidence: `ls` on the five paths exited 0.
- [x] T009 Update the playbook root (`.skilled/skills/mcp-browser-use/mcp-aside-devtools/manual-testing-playbook/manual-testing-playbook.md`). Verify: `rg -c 'ASD-022|ASD-023|ASD-024|ASD-025|ASD-026'` on it prints 5 or more. Evidence: the count printed 21.
<!-- /ANCHOR:phase-2 -->

---

<!-- ANCHOR:phase-3 -->
## Phase 3: Verification
<!-- FILL: Write one verification task per requirement. Each one runs a command. GOOD: T003 Run both invocations. Verify: `ls logs/archive | wc -l` prints 3 and 10. WEAK: T003 Test everything. -->

- [x] T010 Run the catalog validator (`.skilled/skills/mcp-browser-use/mcp-aside-devtools/feature-catalog`). Verify: it prints `PASS: 0 violations`. Evidence: `validate_catalog_package.py --package mcp-browser-use/mcp-aside-devtools` printed `PASS: 0 violations`.
- [x] T011 Run the playbook validator (`.skilled/skills/mcp-browser-use/mcp-aside-devtools/manual-testing-playbook`). Verify: it prints `scenarios=34` and `violations=0`. Evidence: `validate-playbook-package.cjs` printed `scenarios=34` and `violations=0`.
- [x] T012 Check every relative link in both roots (`.skilled/skills/mcp-browser-use/mcp-aside-devtools/feature-catalog/feature-catalog.md`, `.skilled/skills/mcp-browser-use/mcp-aside-devtools/manual-testing-playbook/manual-testing-playbook.md`). Verify: the link check prints `broken=0`. Evidence: the link check over both folders and both roots printed `checked=213 broken=0`.
- [x] T013 Read each child diff against the references (`scratch/briefs/`). Verify: `git status --short` lists no file outside `.skilled/skills/mcp-browser-use/mcp-aside-devtools/feature-catalog`, `.skilled/skills/mcp-browser-use/mcp-aside-devtools/manual-testing-playbook` and this packet. Evidence: every child diff was read. `git status --short` lists the two folders, this packet and the phase 1 and phase 3 files, and no child wrote outside its target.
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

- [x] CHK-001 [P0] Requirements documented in spec.md Evidence: `spec.md` holds six requirements.
- [x] CHK-002 [P0] Technical approach defined in plan.md Evidence: `plan.md` names the sources, the delegation and the checks.
- [x] CHK-003 [P1] Phase 1 is Complete, so the references exist Evidence: phase 1 `validate.sh --strict` printed RESULT: PASSED and the six references exist.
<!-- /ANCHOR:pre-impl -->

---

<!-- ANCHOR:code-quality -->
## Code Quality
<!-- FILL: Write one check per file rule. A command must answer it. GOOD: CHK-010 [P0] `bash -n scripts/rotate-logs.sh` exits 0. WEAK: Code is clean. -->

- [x] CHK-010 [P0] The catalog validator prints `PASS: 0 violations` Evidence: the catalog validator printed `PASS: 0 violations`.
- [x] CHK-011 [P0] The playbook validator prints `violations=0` Evidence: the playbook validator printed `violations=0`.
- [x] CHK-012 [P1] A scenario that expects a thrown error quotes the recorded message Evidence: `console-probe.md`, `console-log-capture.md` and `console-network-capture.md` quote `page event "console" is not supported. Read page.console.logs() instead.`
- [x] CHK-013 [P1] Each new file follows the structure of its sibling files Evidence: each new file was written from a named sibling, and both validators accept all ten.
<!-- /ANCHOR:code-quality -->

---

<!-- ANCHOR:testing -->
## Testing Checklist
<!-- FILL: Write one check per acceptance criterion. GOOD: CHK-020 [P0] `--keep 3` leaves 3 archives. WEAK: Tests pass. -->

- [x] CHK-020 [P0] All acceptance criteria met Evidence: all six rows in `acceptance-criteria.md` are Met.
- [x] CHK-021 [P0] Every child diff was read Evidence: all 39 file diffs and the root diff were read against the references. About twenty small corrections were made by hand.
- [x] CHK-022 [P1] A scenario whose precondition is missing states the expected skip Evidence: the DevTools-parity scenarios keep the blocker `no bound Aside session available`, and ASD-005 names `session id unavailable`.
- [x] CHK-023 [P1] No scenario claims a 2.x result that no probe recorded Evidence: a search for passed-live wording printed no claim. Each unrun call says `Not yet run on 2.26.1206.512`.
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:security -->
## Security
<!-- FILL: Write one check per security surface. Write `N/A` with a reason when none applies. GOOD: CHK-030 [P0] `scripts/rotate-logs.sh` reads no credential. WEAK: Security is fine. -->

- [x] CHK-030 [P0] No scenario asks a tester to paste cookie, memory or history values into a report Evidence: the scenarios tell the tester to record names, keys, counts and shapes only.
- [x] CHK-031 [P0] No account address or memory content appears in a new file Evidence: a search for an address or a home path over both folders printed nothing.
- [x] CHK-032 [P1] Computer Use and remote sessions are described as the user's decision Evidence: `mcp-transport-and-code-mode.md` and `remote-hosts.md` call both the user's decision.
<!-- /ANCHOR:security -->

---

<!-- ANCHOR:docs -->
## Documentation
<!-- FILL: Write one check per document that must agree. GOOD: CHK-040 [P1] `spec.md` and `tasks.md` both name `--keep <n>`. WEAK: Docs are updated. -->

- [x] CHK-040 [P1] Spec/plan/tasks synchronized Evidence: `spec.md`, `plan.md` and `tasks.md` name the same sixteen catalog files and 34 scenarios.
- [x] CHK-041 [P1] Both roots list every file in their folders Evidence: the catalog root links sixteen entry files and the playbook validator counts 34 scenarios in the root.
- [x] CHK-042 [P2] The catalog count summary matches the entry files Evidence: the count summary lists 26 capabilities over 16 per-feature files, and `ls` counts 16.
<!-- /ANCHOR:docs -->

---

<!-- ANCHOR:file-org -->
## File Organization
<!-- FILL: Write one check per file location rule. GOOD: CHK-050 [P1] Test copies live under `scratch/test/`. WEAK: Files are organized. -->

- [x] CHK-050 [P1] Temp files in scratch/ only Evidence: briefs and the probe output sit under `scratch/`.
- [x] CHK-051 [P1] scratch/ cleaned before completion Evidence: `scratch/` holds only the briefs and one probe output, kept as the delegation record.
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



