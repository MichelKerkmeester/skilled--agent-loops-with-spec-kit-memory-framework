---
title: "Feature Specification: Continuous improvement loop for system-skilled-bots"
description: "An overnight loop of review, triage and fix cycles over the system-skilled-bots skill, run by CLI executors in worktree 648 until 07:00 on 2026-12-04, one cycle per dispatch."
trigger_phrases:
  - "continuous improvement"
  - "continuous improvement loop for system skilled bots"
  - "bots overnight improvement cycles"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: spec-core | v2.4 -->
# Feature Specification: Continuous improvement loop for system-skilled-bots

<!-- SPECKIT_LEVEL: 2 -->
---

<!-- ANCHOR:metadata -->
## 1. METADATA

| Field | Value |
|-------|-------|
| **Level** | 2 |
| **Priority** | P1 |
| **Status** | In Progress |
| **Created** | 2026-12-03 |
| **Branch** | `worktrees/648-openbot-continuous-improvement` |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:problem -->
## 2. PROBLEM & PURPOSE

### Problem Statement
The `system-skilled-bots` skill grew fast through the OpenBot parity build, and each unit was reviewed against its own plan rather than against the skill as a whole. Defects that sit between units, docs that drifted from the code and commands whose assets lag the CLI stay unfound until someone looks across them.

The operator ordered a loop that keeps looking overnight. The order, verbatim (Q111, about 00:20 on 2026-12-04):

> "Keep doing deepseek flash max or glm 5.3 cli vibe, llmgatewY or opencode go and luna xhigh fast xli codex research runs and implementation runs on logic, ui, ux, documentation, comnands etc. And xontiniuosly iterate l, review, test etc untill 0700 Dont iust stop with current phases"

Two later corrections bind the executors: "Glm 5.3 flash max btw not normal one" (about 01:00) and "Also swe 2 max cli devin" (about 01:05).

### Purpose
Each cycle leaves the skill with fewer confirmed defects than it found, every fix carried by a test or a doc check, and every gate green on the cycle's head.
<!-- /ANCHOR:problem -->

<!-- ANCHOR:measured-behavior -->
### Measured Behavior
```text
Baseline on 587f2cb0707 (WT 648, before cycle 01), 2026-12-04 00:10:
$ suite-lock.sh <runtime> npm test
 Test Files  73 passed (73)
      Tests  1614 passed (1614)
TEST_EXIT 0
$ suite-lock.sh <runtime> npm run typecheck
TC_EXIT 0
$ node validate-playbook-package.cjs --package .skilled/skills/system-skilled-bots/manual-testing-playbook
PASS package=system-skilled-bots tier=FAIL_CLOSED scenarios=58 categories=17 operator=52 routing_gold_excluded=6 violations=0 warnings=0
```
<!-- /ANCHOR:measured-behavior -->

---

<!-- ANCHOR:scope -->
## 3. SCOPE

### In Scope
- Review the skill's runtime logic, CLI, docs, slash commands, CLI UX and tests in a fixed rotation, one area per cycle, through a deep-review or deep-research fan-out.
- Fix each confirmed P0 and P1 finding, and the P2 findings that are cheap and safe, with a test that fails first for every behavior fix.
- Record each cycle as one row in `cycles.md`, with its executors, findings, fixes, commits and gate numbers.
- Hand UI findings on the terminal app to the crate units as research rows instead of fixing them here.

### Out of Scope
- `.skilled/crates/**`, every folder under `specs/system-skilled-bots/003-openbot-parity-build/`, `THIRD_PARTY_NOTICES.md`, `skilled-bot-status/references/terminal-screen.md`, `assets/screenshots/**` and the 019 harness - the 020 crate units build there at the same time.
- Real launchctl, brew, keychain or network calls from the code under test, and writes to `~/Library/LaunchAgents` or the real state root - the loop runs unattended on the operator's machine.

### Files to Change

| File Path | Change Type | Description |
|-----------|-------------|-------------|
| `.skilled/skills/system-skilled-bots/runtime/lib/*.ts` | Modify | Confirmed logic defects, each with a test |
| `.skilled/skills/system-skilled-bots/runtime/tests/*.test.ts` | Modify/Create | The failing-first test for each behavior fix |
| `.skilled/bin/bots.cjs` | Modify | CLI defects, help text and refusal wording |
| `.skilled/skills/system-skilled-bots/**/*.md` | Modify | Docs, references, catalog and playbook drift |
| `specs/system-skilled-bots/004-continuous-improvement/` | Create/Modify | This packet, `cycles.md` and each cycle's review or research state |
<!-- /ANCHOR:scope -->

---

<!-- ANCHOR:requirements -->
## 4. REQUIREMENTS

REQ ids run in one sequence across the P0 and P1 tables. A new requirement takes the highest REQ id plus one. validate.sh does not link ids between files.

### P0 - Blockers (MUST complete)

| ID | Requirement |
|----|-------------|
| REQ-001 | Every cycle ends with `npm test` and `npm run typecheck` in the bots runtime exiting 0 through `suite-lock.sh` on the cycle's head. |
| REQ-002 | No cycle commits a change under an out-of-bounds path listed in section 3. |
| REQ-003 | Every behavior fix lands with a test that failed before the fix and passes after it. |

### P1 - Required (complete OR user-approved deferral)

| ID | Requirement |
|----|-------------|
| REQ-004 | Every cycle adds one `cycles.md` row naming its area, executors and their outcome, findings by severity, fixed and held items, commits and gate numbers. |
| REQ-005 | The playbook validator prints `violations=0` on every cycle's head, and `cycles.md` records the scenario count. |
| REQ-006 | Strict validation on this packet prints `RESULT: PASSED` at the end of every cycle. |

> Acceptance criteria for these requirements live in `acceptance-criteria.md`,
> which is the document that decides whether this packet may close.
<!-- /ANCHOR:requirements -->

---

<!-- ANCHOR:success-criteria -->
## 5. SUCCESS CRITERIA

- **SC-001**: Each `cycles.md` row shows a test count at or above the baseline in the Measured Behavior block, with exit 0.
- **SC-002**: `git log` on the branch shows each fix as its own commit, and `git diff --stat` against the start commit lists no out-of-bounds path.
<!-- /ANCHOR:success-criteria -->

---

<!-- ANCHOR:risks -->
## 6. RISKS & DEPENDENCIES

| Type | Item | Impact | Mitigation |
|------|------|--------|------------|
| Dependency | The CLI executors (cli-pi DeepSeek and GLM 5.3 Flash, cli-codex Luna, cli-devin SWE-2) | A route that is down or out of quota leaves a lane empty | Smoke-test each route before use, drop a route after two failures for the cycle, and record it in `cycles.md` |
| Risk | A worker edits a file another worktree's unit also edits | Merge conflicts at the coordinator's merge | Each worker gets its own files, and the out-of-bounds list keeps the loop off the crate units' paths |
<!-- /ANCHOR:risks -->

---

<!-- ANCHOR:nfr -->
## L2: NON-FUNCTIONAL REQUIREMENTS
<!-- /ANCHOR:nfr -->

### Performance
- **NFR-P01**: A cycle fits in about 60 to 90 minutes, so the review fan-out runs 2 or 3 iterations per lineage.
- **NFR-P02**: At most 6 CLI workers run at once, and no new worker starts while the one-minute load average is above 9.

### Security
- **NFR-S01**: No worker brief carries a credential, and no code under test reads the keychain.
- **NFR-S02**: No test writes to `~/Library/LaunchAgents` or the real bots state root.

### Reliability
- **NFR-R01**: Full suites run one at a time across the machine through `suite-lock.sh`.
- **NFR-R02**: A red gate is fixed or its commit reverted before the cycle ends.

---

<!-- ANCHOR:edge-cases -->
## L2: EDGE CASES

- Empty input: a cycle whose review finds nothing records a row with zero findings and no fix commits.
- Maximum input: a cycle with more confirmed findings than it can fix records the rest as held items for the next cycle on the same area.
- Failure path: a route that fails twice is dropped for the cycle and named in its `cycles.md` row; Luna on quota exhaustion is dropped for the night and saved as a 07:00 question.
<!-- /ANCHOR:edge-cases -->

---

<!-- ANCHOR:complexity -->
## L2: COMPLEXITY ASSESSMENT

| Dimension | Score | Notes |
|-----------|-------|-------|
| Scope | 15/25 | About 30 files over the night across runtime, CLI, docs and commands |
| Risk | 10/25 | Shared runtime and CLI with a large test suite as the net |
| Research | 12/20 | Each cycle starts from a fresh review fan-out |
| **Total** | **37/70** | **Level 2** |
<!-- /ANCHOR:complexity -->

---

<!-- ANCHOR:questions -->
## 10. OPEN QUESTIONS

- None block the loop. Questions for the operator go to the overnight questions file for 07:00, and each decision taken meanwhile is an AUTO-DECISION in `decision-record.md`.
<!-- /ANCHOR:questions -->

---
