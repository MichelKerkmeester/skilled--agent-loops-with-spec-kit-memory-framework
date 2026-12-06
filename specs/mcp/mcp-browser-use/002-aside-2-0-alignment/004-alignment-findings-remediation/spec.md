---
title: "Feature Specification: Phase 4: alignment-findings-remediation"
description: "Two alignment reports raised 80 findings against the browser hub, the Aside mode and the docs that describe them. Every finding is now fixed in worktree 659 with a check that shows it, or recorded as a known limitation. The gates, the 22-prompt replay and the packet validation pass from the final state."
trigger_phrases:
  - "alignment findings remediation"
  - "phase 4 alignment findings remediation"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: spec-core | v2.4 -->
# Feature Specification: Phase 4: alignment-findings-remediation

<!-- SPECKIT_LEVEL: 2 -->
---

<!-- ANCHOR:metadata -->
## 1. METADATA
<!-- FILL: Fill every row: level, priority, status, date and branch. Use the real branch name. GOOD: Priority P1. Status Draft. Branch `feat/rotate-logs-keep`. WEAK: Priority TBD. Status maybe. -->

| Field | Value |
|-------|-------|
| **Level** | 2 |
| **Priority** | P1 |
| **Status** | Complete |
| **Created** | 2026-12-06 |
| **Branch** | `worktrees/659-aside-alignment-fixes` |
| **Parent Spec** | ../spec.md |
| **Phase** | 4 of 4 |
| **Predecessor** | 003-hub-routing-aside-first |
| **Successor** | None |
| **Handoff Criteria** | Every gate this packet names is green, the 22-prompt replay still matches `003-hub-routing-aside-first/scratch/replays/replay.out`, and `validate.sh --strict` prints RESULT: PASSED for this folder |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:phase-context -->
## Phase Context

This is **Phase 4** of the browser hub alignment specification: fix every finding of the two alignment reports.

**Scope Boundary**: The two report runs and their fix plans, every file the reports name under `.skilled/skills/mcp-browser-use/`, the shared advisor scorer, the link checker, the repo-level docs the reports quote and the compiled-route manifest for `mcp-tooling`. The five packet documents and the two parent rows for phase 4 are in scope. A commit, a merge and a push are not.

**Dependencies**:
- Phases 1 to 3 Complete, so the reports describe a hub that already prefers Aside.
- The two report runs and their `fix-plan.md` files, copied into `scratch/`.
- The installed Aside build 2.26.1206.512 and the packet gates.

**Deliverables**:
- Every finding fixed with the check that shows it, and the ones left as written named with their evidence.
- The five packet documents filled, and the parent phase map row for phase 4 set.
<!-- /ANCHOR:phase-context -->

---

<!-- ANCHOR:problem -->
## 2. PROBLEM & PURPOSE
<!-- FILL: State the problem in two sentences: what breaks, and for whom. GOOD: The rotate-logs script never deletes old archives, so a host that copies `logs/archive` fills its disk. WEAK: The script has issues with output. -->

### Problem Statement
The two alignment reports raised 80 findings over the browser hub, the Aside mode and the docs that describe them. 36 came from the change-range run (4 P0, 16 P1, 16 P2) and 44 from the doc run (3 P0, 15 P1, 26 P2). A reader who follows the worst pages runs a probe that exits 127, reads a doctor step that never prints the curl command it promises, and sees working behavior labelled a gap. The operator said "Fix all".

### Purpose
Every finding the reports raised is fixed in worktree 659 with a check that shows it, and the ones left as written are named with their evidence.
<!-- /ANCHOR:problem -->

<!-- ANCHOR:measured-behavior -->
### Measured Behavior
<!-- FILL: Run the command this change affects and paste the command and its verbatim output. Quote every number the spec states about current behavior from this block. Write `N/A:` and a reason when no command applies. GOOD: `bash scripts/rotate-logs.sh` with 10 archives, then `ls logs/archive | wc -l` prints 10. WEAK: The script deletes old logs. -->
```text
$ git -c core.fsmonitor=false status --short | wc -l
83
$ rg -n '^- Findings:' specs/mcp/mcp-browser-use/002-aside-2-0-alignment/004-alignment-findings-remediation/scratch/skilled-alignment/report.md
12:- Findings: 36 (P0 4, P1 16, P2 16), 7 literal, 0 inferred, 5 outside the scope; 0 more overturned by the critic and not counted
$ rg -n '^- Findings:' specs/mcp/mcp-browser-use/002-aside-2-0-alignment/004-alignment-findings-remediation/scratch/doc-alignment/report.md
12:- Findings: 44 (P0 3, P1 15, P2 26), 29 literal, 0 inferred, 0 outside the scope; 0 more overturned by the critic and not counted
$ node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package .skilled/skills/mcp-browser-use/mcp-aside-devtools/manual-testing-playbook | tail -1
PASS package=mcp-browser-use/mcp-aside-devtools tier=FAIL_CLOSED scenarios=38 categories=8 operator=38 routing_gold_excluded=0 violations=0 warnings=0
```
<!-- /ANCHOR:measured-behavior -->

---

<!-- ANCHOR:scope -->
## 3. SCOPE
<!-- FILL: List three to five things this change does, each starting with a verb. Before you list a new file, module, option, layer or dependency, name what fails today without it, or drop it. GOOD: Add a `--keep <n>` option that deletes all but the newest n archives in `logs/archive/`. WEAK: Update the script and docs. -->

### In Scope
- Fix every finding the two reports list, starting with the literal ones the fix plans carry a file and line for.
- Correct the Aside mode docs against build 2.26.1206.512: parity labels, REPL routing recall, the DOM example, the install step and a new settings catalog entry.
- Write four playbook scenarios ASD-027 to ASD-030 and wire them into the root playbook.
- Correct the Chrome DevTools, Bladebro, Figma, Mobbin, Refero, ClickUp and Code Mode pages the doc report names.
- Refresh the compiled-route manifest for `mcp-tooling` and rerun the routing gates and the 22-prompt replay.
- Close the five items the first pass left open, on the operator's instruction "Fix open": the editor prompt tie in the shared scorer, the three phrases the fleet-wide reach check reported, the six `await` triage lines, the two scenarios that were never run and the spec-kit CLI package check.

### Out of Scope
- An `npm install` under `system-spec-kit/runtime/cli` to make one battery row start - the operator chose to skip it.
- A history search with Context Awareness on - turning it on is the user's choice and is never done by a task.
- Live runs on a second Aside build - only 2.26.1206.512 sits on this machine.

### Files to Change

| File Path | Change Type | Description |
|-----------|-------------|-------------|
| `.skilled/skills/mcp-browser-use/mcp-aside-devtools/` (31 files) | Modify/Create | Mode docs, catalog, playbook, scripts and examples |
| `.skilled/skills/mcp-browser-use/mcp-chrome-devtools/` (16 files) | Modify | Sandbox, cookie, invalid-URL and eval pages from the reports |
| `.skilled/skills/mcp-browser-use/mcp-bladebro/` (2 files) | Modify | The Code Mode lane page and the MCP README |
| `.skilled/skills/mcp-browser-use/` hub docs (3 files) | Modify | Benchmark index, hub playbook root and one holdout |
| `.skilled/skills/system-skilled-advisor/` (3 files) | Modify | The Aside list, show and inspect gate, its tests and the regenerated graph |
| `.skilled/skills/mcp-tooling/`, `mcp-code-mode/`, `sk-doc/`, `sk-code/` (18 files) | Modify | Tooling docs the reports named, the reach allowlist and the routing notes |
| `.skilled/skills/system-spec-kit/` (2 files) | Modify | The link checker and the feature-flag governance page |
| `.skilled/bin/lib/compiled-routing/` and `specs/sk-doc/z_archive/` (2 files) | Modify | The `mcp-tooling` manifest and its authored copy |
| `README.md`, `.skilled/changelog/skilled/v4.3.0.0.md`, `.env.example` | Modify | The hub summary, the release entry and the Aside agent variable |
| `specs/mcp/mcp-browser-use/002-aside-2-0-alignment/` parent files | Modify | The phase map row and the handoff row for phase 4 |
| `.skilled/skills/system-skilled-advisor/runtime/lib/scorer/lanes/` (2 files) and `tests/scorer/` (2 files) | Modify | The ordinary-verb rule in the anchor test, two phrase anchors and their cases |
| `.skilled/skills/mcp-browser-use/mcp-aside-devtools/benchmark/reports/` (1 run folder and the index) | Create/Modify | The recorded run of ASD-028 and ASD-030 |
<!-- /ANCHOR:scope -->

---

<!-- ANCHOR:requirements -->
## 4. REQUIREMENTS
<!-- FILL: Write one testable requirement per row. Name the exact command or output. GOOD: With 10 archives, `bash scripts/rotate-logs.sh --keep 3` exits 0 and `ls logs/archive | wc -l` prints 3. WEAK: The option should work well. -->
REQ ids run in one sequence across the P0 and P1 tables. A new requirement takes the highest REQ id plus one. validate.sh does not link ids between files.

### P0 - Blockers (MUST complete)

| ID | Requirement |
|----|-------------|
| REQ-001 | Every literal finding the two fix plans list is applied to the file and line it names, and no P0 row of either report is left open without a recorded reason. |
| REQ-002 | `scripts/doctor.sh` and `examples/mcp-handshake-probe.sh` start `aside mcp` with process substitution, so the watchdog kills the server itself, and a stub run leaves 0 processes where the old script left 1. |
| REQ-003 | The advisor lifts a list, show or inspect prompt that names an Aside surface, and three new cases in `tests/scorer/route-gates.vitest.ts` cover it. |
| REQ-004 | `check-markdown-links.cjs` skips untracked runtime state under `.state/` and still checks each state folder's README, and it prints 0 broken links in the worktree. |

### P1 - Required (complete OR user-approved deferral)

| ID | Requirement |
|----|-------------|
| REQ-005 | The Aside mode docs match 2.26.1206.512 on the parity labels, both REPL routing-recall scenarios and the negative control, the DOM example and the install step. |
| REQ-006 | A new catalog entry `feature-catalog/install/settings-and-update.md` covers the settings group, the Computer Use switch and the updater, and the catalog index lists it. |
| REQ-007 | Four new playbook scenarios ASD-027 to ASD-030 are wired into the root playbook, which lists 38 scenarios with 0 violations. |
| REQ-008 | The Chrome DevTools docs carry the live results: sandbox guidance without `CHROME_FLAGS`, the cookie isolation objective and the invalid URL scenario on `bdg "fake url"` with exit 80. |
| REQ-009 | The `mcp-tooling` compiled-route manifest is refreshed and copied to its authored copy, and `compiled-route-sync.cjs --check` reports all 69 served copies match. |
| REQ-010 | A replay of the 22 prompts from the final state matches `003-hub-routing-aside-first/scratch/replays/replay.out` line for line. |
| REQ-011 | An ordinary verb that only one skill lists does not name that skill, so `open file` and `open this page in the editor and fix the typo` no longer pass the browser hub, and `open this site and check the form` still does. |
| REQ-012 | `ci-router-vocabulary-reach.cjs` run without `--hub` prints RESULT: PASSED: `audit the docs` and `which json files does a skill need` reach `sk-doc`, and `review target` is recorded in the allowlist with its reason. |
| REQ-013 | The six playbook triage lines say the `await` error appears only on a Code Mode server older than `@utcp/code-mode` 1.2.12. |
| REQ-014 | ASD-028 and ASD-030 are run on 2.26.1206.512 and the result is recorded in each scenario file, the root playbook, the matching catalog page and a run folder under `benchmark/reports/`, with no returned memory or history value in any of them. |
| REQ-015 | `npm --prefix .skilled/skills/system-spec-kit/runtime/cli run check` exits 0 in the worktree. |
| REQ-016 | A privately linked `local-*` skill is left out of the rarity count, so a checkout that links one in scores `open this page in the editor and fix the typo` the same as a clean checkout: the browser hub does not pass. |

> Acceptance criteria for these requirements live in `acceptance-criteria.md`,
> which is the document that decides whether this packet may close.
<!-- /ANCHOR:requirements -->

---

<!-- ANCHOR:success-criteria -->
## 5. SUCCESS CRITERIA
<!-- FILL: Write one measurable outcome per line. A command can prove it. GOOD: With 10 archives in `logs/archive`, `bash scripts/rotate-logs.sh --keep 3` leaves 3. WEAK: The feature is successful. -->

- **SC-001**: `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh <this folder> --strict` prints RESULT: PASSED, and the same command on the parent with `--recursive` prints RESULT: PASSED for the parent and all four children.
- **SC-002**: `compiled-route-admission.cjs --hub mcp-browser-use` prints `8 pass, 0 drift` and `--hub mcp-tooling` prints `12 pass, 0 drift`.
- **SC-003**: Each of the four playbook packages prints `violations=0`, with 8 hub scenarios, 38 Aside, 30 Chrome DevTools and 15 Bladebro.
- **SC-004**: The 22-prompt replay from the final state diffs against `003-hub-routing-aside-first/scratch/replays/replay.out` with no output.
<!-- /ANCHOR:success-criteria -->

---

<!-- ANCHOR:risks -->
## 6. RISKS & DEPENDENCIES
<!-- FILL: Name one dependency and one risk. Give each a concrete mitigation. GOOD: A script that reads `--keep` with no value could delete every archive. Mitigation: reject a missing value with exit 2 and test it. WEAK: There may be some risk. -->

| Type | Item | Impact | Mitigation |
|------|------|--------|------------|
| Dependency | The two report runs and their fix plans | A finding with no file and line cannot be fixed | Read the finding in `scratch/` and record it as left with its reason |
| Risk | Editing shared docs and the shared advisor scorer breaks a gate outside the browser hub | High | Run the full gate set after the last edit and not only the browser hub gates |
| Risk | Narrowing the four page-opening phrases makes a generic request defer | High | Restore the original wording and replay `open this site and check the form` |
<!-- /ANCHOR:risks -->

---


---

<!-- ANCHOR:nfr -->
## L2: NON-FUNCTIONAL REQUIREMENTS
<!-- FILL: Name one measurable limit per line. Write `N/A` and one reason when the packet runs no service, or delete the whole section. GOOD: The option adds under 5 ms to a run. WEAK: Performance is good. -->
<!-- /ANCHOR:nfr -->

### Performance
N/A: the change edits documents, one scorer branch and one script.

### Security
- **NFR-S01**: No account address or home path appears in any changed file, and `check-env-tokens` reports unlisted=0.
- **NFR-S02**: A playbook scenario never installs Aside and never changes an account or a profile without saying so.

### Reliability
N/A: no running service.

---

<!-- ANCHOR:edge-cases -->
## L2: EDGE CASES
<!-- FILL: Name the empty input, the maximum input and the failure path. One line each. Write `N/A` with one reason, or delete the whole section. GOOD: Empty input: an empty `logs/archive/` deletes nothing and exits 0. Maximum: `--keep 3` over 10,000 archives keeps the newest 3. Failure path: a missing `--keep` value exits 2 with usage. WEAK: Handle edge cases. -->

- Empty input: A finding that names no file in the scope sits under "Pre-existing or outside the scope" in its fix plan and is left as written.
- Maximum input: 80 findings over 83 changed paths. The literal pass ran first and the judgment fixes were written by hand.
- Failure path: A gate that fails after the fixes is fixed in the same pass, and nothing is committed until every gate passes.
<!-- /ANCHOR:edge-cases -->

---

<!-- ANCHOR:complexity -->
## L2: COMPLEXITY ASSESSMENT
<!-- FILL: Score each row with the number the change earns. The total must match the level. Write `N/A` with one reason, or delete the whole section. GOOD: Scope 6/25: one option in `scripts/rotate-logs.sh`. Total 18/100. WEAK: Complexity is medium. -->

| Dimension | Score | Notes |
|-----------|-------|-------|
| Scope | 20/25 | 83 changed paths over three mode packets, one scorer and the repo docs |
| Risk | 12/25 | Shared docs and one shared scorer, no public API and no schema |
| Research | 14/20 | 80 findings over two report runs to read and sort |
| **Total** | **46/70** | **Level 2** |
<!-- /ANCHOR:complexity -->

---

<!-- ANCHOR:questions -->
## 10. OPEN QUESTIONS
<!-- FILL: Write each open question as one line. Write `None` when nothing blocks. GOOD: Does a missing `--keep` value delete every archive? Decision: no, a missing value exits 2. WEAK: Edge cases are unclear. -->

- None. The operator answered the merge question with yes, and `main` carries the work.
<!-- /ANCHOR:questions -->

---

