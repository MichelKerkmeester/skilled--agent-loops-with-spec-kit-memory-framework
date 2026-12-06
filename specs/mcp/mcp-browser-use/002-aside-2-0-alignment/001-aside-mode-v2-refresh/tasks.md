---
title: "Tasks: Phase 1: aside-mode-v2-refresh"
description: "Task Format: T### [P?] Description (file path). Verify: <command> prints <expected output>"
trigger_phrases:
  - "aside mode v2 refresh tasks"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: tasks-core | v2.4 -->
# Tasks: Phase 1: aside-mode-v2-refresh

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

`M` in the notes below is `.skilled/skills/mcp-browser-use/mcp-aside-devtools`. `scratch/probes/` is this packet's probe folder.

**Task Format**: `T### [P?] Description (file path). Verify: <command> prints <expected output>`
<!-- /ANCHOR:notation -->

---

<!-- ANCHOR:phase-1 -->
## Phase 1: Setup
<!-- FILL: Replace the sample tasks with the real setup steps. Each task names a file and a verify command. GOOD: T001 Confirm `logs/archive/` holds 10 archives. Verify: `ls logs/archive | wc -l` prints 10. WEAK: T001 Set up the project. -->

- [x] T001 Record the official installer's sha256 (`scratch/probes/installer.sha256`). Verify: `wc -c < scratch/probes/installer.sha256` prints 65 or more. Evidence: `wc -c` printed 65.
- [x] T002 Record the default `tools/list` result as the new fixture (`.skilled/skills/mcp-browser-use/mcp-aside-devtools/references/discovery-fixture-2026-12-06.json`). Verify: `python3 -m json.tool` on the file exits 0 and `rg -c 'browser_profiles' ` on it prints 1 or more. Evidence: `python3 -m json.tool` exited 0 and the count printed 1.
<!-- /ANCHOR:phase-1 -->

---

<!-- ANCHOR:phase-2 -->
## Phase 2: Implementation
<!-- FILL: Write one implementation task per file change. Add a `Verify:` line with the command and its expected output. GOOD: T002 Add the `--keep <n>` branch. Verify: `--keep 3` leaves 3 archives. WEAK: T002 Implement the feature. -->

- [x] T003 Rewrite the CLI reference for the v2 command tree (`.skilled/skills/mcp-browser-use/mcp-aside-devtools/references/aside-cli-reference.md`). Verify: `rg -c 'aside session resume|aside host use|aside memory search|aside history search' ` on the file prints 4 or more. Evidence: the count printed 7.
- [x] T004 Add the REPL API reference (`.skilled/skills/mcp-browser-use/mcp-aside-devtools/references/repl-api.md`). Verify: `rg -c 'page.console.logs|subProfiles|snapshot\(' ` on the file prints 3 or more. Evidence: the count printed 10.
- [x] T005 Rewrite the session reference (`.skilled/skills/mcp-browser-use/mcp-aside-devtools/references/session-management.md`). Verify: `rg -c 'steer|queue|save-sessions' ` on the file prints 3 or more. Evidence: the count printed 8.
- [x] T006 Rewrite the MCP wiring reference and the manual snapshot (`.skilled/skills/mcp-browser-use/mcp-aside-devtools/references/mcp-wiring.md`, `.skilled/skills/mcp-browser-use/mcp-aside-devtools/assets/utcp-aside-manual.md`). Verify: `rg -c 'browser_profiles' ` prints 1 or more for each file. Evidence: the counts printed 5 and 2.
- [x] T007 Rewrite the troubleshooting reference (`.skilled/skills/mcp-browser-use/mcp-aside-devtools/references/troubleshooting.md`). Verify: `rg -c 'timed_out|ASIDE_DEBUG' ` on the file prints 2 or more. Evidence: the count printed 2.
- [x] T008 Add the dated research record (`.skilled/skills/mcp-browser-use/mcp-aside-devtools/references/aside-2-0-research-2026-12-06.md`). Verify: `rg -c '2.26.1206.512' ` on the file prints 1 or more. Evidence: the count printed 3.
- [x] T009 Rewrite `SKILL.md` for v2 and bump it to 2.0.0.0 (`.skilled/skills/mcp-browser-use/mcp-aside-devtools/SKILL.md`). Verify: `rg -c '^version: 2.0.0.0' ` prints 1 and `rg -c -- '--session <id>' ` prints nothing. Evidence: the version count printed 1 and the `--session <id>` search printed nothing.
- [x] T010 Update the doctor for the four-tool inventory (`.skilled/skills/mcp-browser-use/mcp-aside-devtools/scripts/doctor.sh`). Verify: the run exits 0 and `rg -c 'exec|browser_profiles|memory_search' ` on its output prints 3 or more. Evidence: the run exited 0 and printed `Discovered tool:` lines for `browser_profiles`, `repl`, `memory_search` and `exec`.
- [x] T011 Update the installer wrapper for Linux and the new digest (`.skilled/skills/mcp-browser-use/mcp-aside-devtools/scripts/install.sh`). Verify: `bash -n` exits 0 and `rg -c 'Linux' ` on the file prints 1 or more. Evidence: `bash -n` exited 0 and the `Linux` count printed 5. The pinned digest already equals the published installer digest, so it did not change.
- [x] T012 Update the README, the install guide, the examples and the two server READMEs (`.skilled/skills/mcp-browser-use/mcp-aside-devtools/README.md`, `.skilled/skills/mcp-browser-use/mcp-aside-devtools/INSTALL-GUIDE.md`, `.skilled/skills/mcp-browser-use/mcp-aside-devtools/examples/`, `.skilled/skills/mcp-browser-use/mcp-aside-devtools/mcp-servers/`). Verify: `rg -l '1\.26\.626\.1517' ` over those paths prints nothing. Evidence: the search printed nothing and exited 1. `examples/mcp-handshake-probe.sh` now checks four tools and printed its PASS line in a live run.
- [x] T013 Add the release note (`.skilled/skills/mcp-browser-use/mcp-aside-devtools/changelog/v2.0.0.0.md`). Verify: `ls` prints the path. Evidence: `ls` printed the path and `check_changelog_shape.py` printed `PASS`.
<!-- /ANCHOR:phase-2 -->

---

<!-- ANCHOR:phase-3 -->
## Phase 3: Verification
<!-- FILL: Write one verification task per requirement. Each one runs a command. GOOD: T003 Run both invocations. Verify: `ls logs/archive | wc -l` prints 3 and 10. WEAK: T003 Test everything. -->

- [x] T014 Check every `aside` subcommand named in `SKILL.md` and the CLI reference against the installed help (`scratch/probes/command-check.sh`). Verify: the script prints `missing=0`. Evidence: the script printed `checked=39 missing=0`. A made-up `aside bogus` printed `missing=1` and exited 1.
- [x] T015 Run the doctor from the final state (`.skilled/skills/mcp-browser-use/mcp-aside-devtools/scripts/doctor.sh`). Verify: it exits 0 and names four tools. Evidence: exit 0 and four `Discovered tool:` lines.
- [x] T016 Count the stale build pin in the mode's core files (`.skilled/skills/mcp-browser-use/mcp-aside-devtools`). Verify: `rg -l '1\.26\.626\.1517' .skilled/skills/mcp-browser-use/mcp-aside-devtools -g '!**/changelog/**' -g '!**/benchmark/**' -g '!**/feature-catalog/**' -g '!**/manual-testing-playbook/**' -g '!**/aside-online-research-2026-07-17.md' -g '!**/discovery-fixture-2026-07-16.json'` prints only files that name it as the earlier build. Evidence: the search printed four lines in `references/aside-2-0-research-2026-12-06.md` and `references/repl-api.md`, each naming it as the earlier build.
- [x] T017 Run the sk-doc skill check on the mode (`.skilled/skills/mcp-browser-use/mcp-aside-devtools/SKILL.md`). Verify: the check reports no error. Evidence: `quick_validate.py` printed `Skill is valid!` with no warning and `validate_skill_package.py` printed `PASS (exit 0)`.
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

- [x] CHK-001 [P0] Requirements documented in spec.md Evidence: `spec.md` holds nine requirements.
- [x] CHK-002 [P0] Technical approach defined in plan.md Evidence: `plan.md` names the sources and the checks.
- [x] CHK-003 [P1] Dependencies identified and available Evidence: `aside --version` printed 2.26.1206.512 and `command -v pi` printed a path.
<!-- /ANCHOR:pre-impl -->

---

<!-- ANCHOR:code-quality -->
## Code Quality
<!-- FILL: Write one check per file rule. A command must answer it. GOOD: CHK-010 [P0] `bash -n scripts/rotate-logs.sh` exits 0. WEAK: Code is clean. -->

- [x] CHK-010 [P0] `bash -n` exits 0 on `scripts/doctor.sh` and `scripts/install.sh` Evidence: both runs exited 0.
- [x] CHK-011 [P0] The doctor run prints no failure line Evidence: the doctor printed no warning or failure line and exited 0.
- [x] CHK-012 [P1] `install.sh` still fails closed on a digest mismatch Evidence: read of `scripts/install.sh` lines 113 to 117. A digest that differs prints the mismatch and exits 1 before the installer runs. Not exercised, because the wrapper stops early when `aside` is already installed.
- [x] CHK-013 [P1] No code comment in either script names a spec path or a task id Evidence: `rg` for spec paths and task, requirement and criterion ids over `scripts/*.sh` and `examples/*.sh` printed nothing.
<!-- /ANCHOR:code-quality -->

---

<!-- ANCHOR:testing -->
## Testing Checklist
<!-- FILL: Write one check per acceptance criterion. GOOD: CHK-020 [P0] `--keep 3` leaves 3 archives. WEAK: Tests pass. -->

- [x] CHK-020 [P0] All acceptance criteria met Evidence: every row of `acceptance-criteria.md` is Met.
- [x] CHK-021 [P0] Manual testing complete Evidence: the doctor, the handshake probe and the evidence script each ran against the live app.
- [x] CHK-022 [P1] Edge cases tested Evidence: the command check accepts the five commands the docs declare absent and fails when one of them exists.
- [x] CHK-023 [P1] Error scenarios validated Evidence: the command check exits 1 on a made-up command.
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:security -->
## Security
<!-- FILL: Write one check per security surface. Write `N/A` with a reason when none applies. GOOD: CHK-030 [P0] `scripts/rotate-logs.sh` reads no credential. WEAK: Security is fine. -->

- [x] CHK-030 [P0] No account email, cookie value or memory content from the probes appears in a committed file Evidence: `rg` for the account address over the worktree printed nothing.
- [x] CHK-031 [P0] The capture-redaction rule remains in `SKILL.md` Evidence: `SKILL.md` rule 8 keeps the redaction rule.
- [x] CHK-032 [P1] Computer Use is documented as operator-enabled only Evidence: `SKILL.md` line 136 says the user turns Computer Use on and the skill never starts that mode unasked.
<!-- /ANCHOR:security -->

---

<!-- ANCHOR:docs -->
## Documentation
<!-- FILL: Write one check per document that must agree. GOOD: CHK-040 [P1] `spec.md` and `tasks.md` both name `--keep <n>`. WEAK: Docs are updated. -->

- [x] CHK-040 [P1] Spec/plan/tasks synchronized Evidence: the three docs name the same seventeen tasks and nine requirements.
- [x] CHK-041 [P1] `SKILL.md` and `README.md` state the same version Evidence: both print `version: 2.0.0.0`.
- [x] CHK-042 [P2] README updated Evidence: `README.md` names four MCP tools and build 2.26.1206.512.
<!-- /ANCHOR:docs -->

---

<!-- ANCHOR:file-org -->
## File Organization
<!-- FILL: Write one check per file location rule. GOOD: CHK-050 [P1] Test copies live under `scratch/test/`. WEAK: Files are organized. -->

- [x] CHK-050 [P1] Temp files in scratch/ only Evidence: the only scratch content is `scratch/probes/`.
- [x] CHK-051 [P1] scratch/ cleaned before completion Evidence: `scratch/probes/` holds only the probe scripts and outputs the criteria cite.
<!-- /ANCHOR:file-org -->

---

<!-- ANCHOR:summary -->
## Verification Summary
<!-- FILL: Count the boxes by priority and write the three totals. GOOD: P0 12, P1 13, P2 1. WEAK: Most items done. -->

| Category | Total | Verified |
|----------|-------|----------|
| P0 Items | 10 | 10/10 |
| P1 Items | 9 | 9/9 |
| P2 Items | 1 | 1/1 |

**Verification Date**: 2026-12-06
<!-- /ANCHOR:summary -->

---



