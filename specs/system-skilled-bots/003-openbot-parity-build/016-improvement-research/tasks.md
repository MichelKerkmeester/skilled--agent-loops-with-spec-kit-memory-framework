---
title: "Tasks: Phase 16: improvement-research"
description: "Task Format: T### [P?] Description (file path). Verify: the command prints the expected output"
trigger_phrases:
  - "improvement research tasks"
  - "skilled bots improvement research tasks"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: tasks-core | v2.4 -->
# Tasks: Phase 16: improvement-research

<!-- SPECKIT_LEVEL: 2 -->

---

<!-- ANCHOR:notation -->
## Task Notation

| Prefix | Meaning |
|--------|---------|
| `[ ]` | Pending |
| `[x]` | Completed |
| `[P]` | Parallelizable |
| `[B]` | Blocked |

**Task Format**: `T### [P?] Description (file path). Verify: the command prints the expected output`

Every command runs from the repository root. Export the two variables once: `P=specs/system-skilled-bots/003-openbot-parity-build; R=$P/016-improvement-research/research`. `P` is the parent packet and `R` is this phase's research folder.
<!-- /ANCHOR:notation -->

---

<!-- ANCHOR:phase-1 -->
## Phase 1: Setup

- [ ] T001 Confirm phase 015 has merged into `system-skilled-bots` (`$P/015-deep-review/review/deep-review-findings-registry.json`). Verify: `node -e "const s=require('./$P/015-deep-review/review/deep-review-findings-registry.json').findingsBySeverity;console.log(s.P0,s.P1)"` prints `0 0`, and `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $P/015-deep-review --strict` prints `RESULT: PASSED`. If either fails, stop: the run does not start.
- [ ] T002 Check that an Agent dispatch with `model: fable, effort: medium` returns (`plan.md` section 3). Verify: an Agent dispatch with the tool parameters `model: fable` and `effort: medium` and the prompt `Reply with OK` returns `OK`, and `implementation-summary.md` records the reply and the two parameters as passed. If the dispatch does not return or the tool refuses either parameter, stop: the run does not start.
- [ ] T003 [P] Confirm the three sources are readable (`specs/system-skilled-bots/context/OpenBot-main/`, `$P/013-manual-testing-scenarios/scratch/`, `$P/015-deep-review/review/`). Verify: `ls specs/system-skilled-bots/context/OpenBot-main/docs/how-openbot-works.md $P/013-manual-testing-scenarios/scratch/results.csv $P/013-manual-testing-scenarios/scratch/failures.md $P/015-deep-review/review/review-report.md` prints four paths and exits 0.
- [ ] T004 [P] Confirm the run starts fresh in a flat `research/` folder (`$R`). Verify: `ls $R` exits 1, and `node -e "const {resolveArtifactRoot}=require('./.skilled/skills/system-spec-kit/shared/review-research-paths.cjs');console.log(resolveArtifactRoot('$P/016-improvement-research','research').artifactDir.endsWith('016-improvement-research/research'))"` prints `true`.
- [ ] T005 [P] Confirm the native route's agent definition carries web search (`.claude/agents/deep-research.md`). Verify: `rg -c '^tools: .*WebSearch' .claude/agents/deep-research.md` prints `1`.
<!-- /ANCHOR:phase-1 -->

---

<!-- ANCHOR:phase-2 -->
## Phase 2: Run

- [ ] T006 Run the one command in `plan.md` section 3, Run command, from the repository root (`$R/`). Verify: `node -e "const f=require('fs');console.log(new Set(f.readFileSync('$R/deep-research-state.jsonl','utf8').split('\n').filter(Boolean).map(JSON.parse).filter(r=>r.type==='iteration').map(r=>r.run??r.iteration)).size)"` prints `5`, and `node -e "const c=require('./$R/deep-research-config.json');console.log(c.status,c.executor.kind,c.maxIterations,c.stopPolicy)"` prints `complete native 5 max-iterations`. Under `## How It Was Delivered` in `implementation-summary.md`, add a `### Dispatches` table with the header `| Iteration | Model | Effort | Returned |` and one row per iteration, each naming the model and effort exactly as passed to the Agent tool: `rg -c '^\| [1-5] \| fable \| medium \|' $P/016-improvement-research/implementation-summary.md` prints `5`. When the count is below five, extend the run as `plan.md` section 7 says and run this verify again.
<!-- /ANCHOR:phase-2 -->

---

<!-- ANCHOR:phase-3 -->
## Phase 3: Synthesis and Close

- [ ] T007 Check the ranked table in the synthesis (`$R/research.md`). Verify: `rg -c '^\| ID \| Opportunity \| Area \| Value \| Cost \| Evidence \| Plan seed \|$' $R/research.md` prints `1`, `rg -c '^\| IO-[0-9]{2} \|' $R/research.md` prints at least `1`, and `rg -c '^\| IO-[0-9]{2} \|([^|]*[^| ][^|]*\|){6}$' $R/research.md` prints the same number.
- [ ] T008 Check each row's value, cost and evidence (`$R/research.md`). Verify: `rg -c '^\| IO-[0-9]{2} \|([^|]+\|){2} (High|Medium|Low) \| (S|M|L) \|' $R/research.md` and `rg -c '^\| IO-[0-9]{2} \|([^|]+\|){4}[^|]*(SOURCE: [^|]+:[0-9]|https?://)' $R/research.md` each print the row count T007 printed.
- [ ] T009 [P] Check the three sources are cited (`$R/research.md`). Verify: `rg -c 'context/OpenBot-main/' $R/research.md`, `rg -c 'https?://' $R/research.md`, `rg -c '013-manual-testing-scenarios/' $R/research.md` and `rg -c '015-deep-review/' $R/research.md` each print at least `1`.
- [ ] T010 [P] Check no row reopens the frozen decisions D1 to D6 (`$R/research.md`). Verify: `rg -c --include-zero -i '^\| IO-[0-9]{2} \|.*(desktop app|skip list|browser computer)' $R/research.md` prints `0`.
- [ ] T011 [P] Check the research wrote nothing outside this folder apart from the parent's generated metadata (the working tree). Verify: `ls $R/research.md` exits 0, and `git status --porcelain | rg -c --include-zero -v -e '^.. specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/' -e '^.. specs/system-skilled-bots/003-openbot-parity-build/graph-metadata\.json$' -e '^.. specs/system-skilled-bots/003-openbot-parity-build/description\.json$'` prints `0`.
- [ ] T012 Close the phase (`acceptance-criteria.md`, `implementation-summary.md`, `tasks.md`). Mark each acceptance row `Met` with its evidence, name the top three opportunities by id in `implementation-summary.md` and tick each task whose verify passed. Verify: `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $P/016-improvement-research --strict` prints `RESULT: PASSED`, and `rg -c '\| Unmet \|' $P/016-improvement-research/acceptance-criteria.md` prints nothing.
<!-- /ANCHOR:phase-3 -->

---

<!-- ANCHOR:completion -->
## Completion Criteria

- [ ] All tasks marked `[x]`
- [ ] No `[B]` blocked tasks remaining
- [ ] Manual verification passed
- [ ] `$R/research.md` holds the ranked table and the run's state records five iterations
<!-- /ANCHOR:completion -->

---

<!-- ANCHOR:cross-refs -->
## Cross-References

- **Specification**: See `spec.md`
- **Plan**: See `plan.md`
- **Acceptance**: See `acceptance-criteria.md`
- **Parent decision**: Q035 in `../decision-record.md`
<!-- /ANCHOR:cross-refs -->

---

## Verification Checklist

<!-- ANCHOR:protocol -->
## Verification Protocol

| Priority | Handling | Completion Impact |
|----------|----------|-------------------|
| **[P0]** | HARD BLOCKER | Cannot claim done until complete |
| **[P1]** | Required | Must complete OR get user approval |
| **[P2]** | Optional | Can defer with documented reason |

A P0 item blocks the close. A P1 item needs a recorded reason to stay open.
<!-- /ANCHOR:protocol -->

---

<!-- ANCHOR:pre-impl -->
## Pre-Implementation

- [ ] CHK-001 [P0] T001 printed `0 0` and `RESULT: PASSED` for 015 before the run started
- [ ] CHK-002 [P0] `plan.md` section 3 holds the one run command: `rg -c -- '--max-iterations=5 --stop-policy=max-iterations' $P/016-improvement-research/plan.md` prints `1`
- [ ] CHK-003 [P1] T002's Agent dispatch on `fable` returned `OK`
<!-- /ANCHOR:pre-impl -->

---

<!-- ANCHOR:code-quality -->
## Code Quality

- [ ] CHK-010 [P0] The phase writes no code and nothing outside this folder: T011 prints `0`
- [ ] CHK-011 [P1] Every `[SOURCE: path:line]` tag in `research/` resolves, because the `SOURCE_TAGS` rule passes in T012's validation
<!-- /ANCHOR:code-quality -->

---

<!-- ANCHOR:testing -->
## Testing Checklist

- [ ] CHK-020 [P0] Every row in `acceptance-criteria.md` reads `Met`
- [ ] CHK-021 [P0] T006's iteration count prints `5`
- [ ] CHK-022 [P1] T007 and T008 print equal row counts
- [ ] CHK-023 [P1] T009 prints at least `1` for each source
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:fix-completeness -->
## FIX ADDENDUM: FIX COMPLETENESS

N/A: this phase fixes no finding.
<!-- /ANCHOR:fix-completeness -->

---

<!-- ANCHOR:security -->
## Security

- [ ] CHK-030 [P0] No key or token sits in `research/`: `rg -c 'sk-[A-Za-z0-9]{20,}|API_KEY=' $R` prints nothing
- [ ] CHK-031 [P1] Every web claim in `research.md` carries its URL, per T008 and T009
<!-- /ANCHOR:security -->

---

<!-- ANCHOR:docs -->
## Documentation

- [ ] CHK-040 [P1] `spec.md`, `plan.md`, `tasks.md` and `acceptance-criteria.md` name the same model: `rg -c 'fable' $P/016-improvement-research/spec.md $P/016-improvement-research/plan.md $P/016-improvement-research/tasks.md $P/016-improvement-research/acceptance-criteria.md` prints a count for each file
- [ ] CHK-041 [P1] `implementation-summary.md` names the top three opportunities by id
<!-- /ANCHOR:docs -->

---

<!-- ANCHOR:file-org -->
## File Organization

- [ ] CHK-050 [P1] The run writes only inside `$P/016-improvement-research/` apart from generated metadata
- [ ] CHK-051 [P1] `scratch/` holds only `.gitkeep` at the close
<!-- /ANCHOR:file-org -->

---

<!-- ANCHOR:summary -->
## Verification Summary

| Category | Total | Verified |
|----------|-------|----------|
| P0 Items | 6 | [ ]/6 |
| P1 Items | 9 | [ ]/9 |
| P2 Items | 0 | [ ]/0 |

**Verification Date**: 2026-11-29
<!-- /ANCHOR:summary -->

---
