---
title: "Tasks: Phase 16.5: living-memory"
description: "Task Format: T### [P?] Description (file path). Verify: the command prints the expected output"
trigger_phrases:
  - "living memory tasks"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: tasks-core | v2.4 -->
# Tasks: Phase 16.5: living-memory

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

Every command runs from the repository root. Export the four variables once: `P=specs/system-skilled-bots/003-openbot-parity-build; C=$P/016-improvement-research/005-living-memory; R=$C/research; D=$C/design`. `P` is the build parent, `C` is this phase's folder, `R` is its research folder and `D` is its design folder.
<!-- /ANCHOR:notation -->

---

<!-- ANCHOR:phase-1 -->
## Phase 1: Setup

- [x] T001 Probe the Fable dispatch (`plan.md` section 3). Verify: `claude -p --model claude-fable-5-2 --effort medium "Reply with OK" </dev/null 2>&1` prints `OK`, and `implementation-summary.md` records the reply under `### Probes`. A quota or auth failure stops the child: report it and never change the model.
- [x] T002 [P] Probe the Devin dispatch (`plan.md` section 3). Verify: `devin -p --model deepseek-v4-1-flash-1017-max --permission-mode auto --respect-workspace-trust false -- "Reply with OK" </dev/null` prints `OK`, recorded the same way, with the same stop rule.
- [x] T003 [P] Confirm the sources are readable. Verify: `ls -d specs/system-skilled-bots/context/buzz-main specs/system-skilled-bots/context/hermes-muse-main specs/system-skilled-bots/context/OpenBot-main specs/system-skilled-bots/context/OpenGhost-main specs/system-skilled-bots/context/openhuman-main specs/system-skilled-bots/context/openhuman-full specs/system-skilled-bots/context/OpenMausBot-main specs/system-skilled-bots/context/rakazo-main specs/system-skilled-bots/context/tinychannels-main specs/system-skilled-bots/context/turnstone-main $P/005-memory/spec.md .skilled/skills/system-skilled-bots/runtime/lib/memory.ts $P/018-improvements-build` prints thirteen paths and exits 0.
- [x] T004 [P] Confirm the run starts fresh in a flat `research/` folder (`$R`). Verify: `ls $R` exits 1, and `node -e "const {resolveArtifactRoot}=require('./.skilled/skills/system-spec-kit/shared/review-research-paths.cjs');console.log(resolveArtifactRoot('$C','research').artifactDir.endsWith('005-living-memory/research'))"` prints `true`.
- [x] T005 Record the dry run (`plan.md` section 3, Dry-run preview). Verify: the preview lists the two lineages with the commands `plan.md` records, the workflow halts at `step_frontier_seed` with the halt line `plan.md` records, and `git status --porcelain` reads the same before and after.
- [x] T006 Add the 005 rows to the 016 parent (`../goal.md`, `../spec.md`). Verify: `node .skilled/skills/sk-doc/sk-create-goal/scripts/check-goal.cjs $P/016-improvement-research` prints `RESULT: PASSED`, `node .skilled/hooks/goal/bin/goal.cjs packet $P/016-improvement-research` prints `packet_budget=ok`, and `rg -c '^\| 5 \| 005-living-memory/ \|' $P/016-improvement-research/spec.md` prints `1`.
<!-- /ANCHOR:phase-1 -->

---

<!-- ANCHOR:phase-2 -->
## Phase 2: Run

- [x] T007 Run the one command in `plan.md` section 3 from the repository root (`$R/`). Verify: `node -e "const c=require('./$R/deep-research-config.json');console.log(c.stopPolicy,c.antiConvergence.depthMode,c.fanout.executors.map(e=>[e.label,e.kind,e.model,e.reasoningEffort||'none',e.iterations].join(':')).join(' '))"` prints `max-iterations expansive fable:cli-claude-code:claude-fable-5-2:medium:3 devin:cli-devin:deepseek-v4-1-flash-1017-max:none:3`, and `node -e "const fs=require('fs'),d='$R/',g=p=>require('./'+d+p+'findings-registry.json').metrics.iterationsCompleted,n=l=>fs.readdirSync(d+'lineages/'+l+'/iterations').filter(x=>/^iteration-[0-9]{3}[.]md$/.test(x)).length;console.log(g(''),g('lineages/fable/'),g('lineages/devin/'),n('fable'),n('devin'))"` prints `6 3 3 3 3`.
- [x] T008 Add the `### Dispatches` table to `implementation-summary.md` under `## How It Was Delivered`, with the header `| Step | Executor | Model | Effort | Returned |` and the two research rows `| research | cli-claude-code | claude-fable-5-2 | medium | 3 iterations, maxIterationsReached |` and `| research | cli-devin | deepseek-v4-1-flash-1017-max | max | 3 iterations, maxIterationsReached |`, each Returned cell read from the lineage registry and the lineage state log's stop reason. Verify: `rg -c '^\| research \| cli-claude-code \| claude-fable-5-2 \| medium \| 3 iterations, maxIterationsReached' $C/implementation-summary.md` and `rg -c '^\| research \| cli-devin \| deepseek-v4-1-flash-1017-max \| max \| 3 iterations, maxIterationsReached' $C/implementation-summary.md` each print `1`, and `rg -c '"stopReason":"maxIterationsReached"' $R/lineages/fable/deep-research-state.jsonl $R/lineages/devin/deep-research-state.jsonl` prints a count of at least `1` for each of the two files.
<!-- /ANCHOR:phase-2 -->

---

<!-- ANCHOR:phase-3 -->
## Phase 3: Research checks

- [x] T009 Check the ranked table (`$R/research.md`). Verify: `rg -c '^\| ID \| Opportunity \| Area \| Value \| Cost \| Evidence \| Plan seed \|$' $R/research.md` prints `1`, and `rg -c '^\| LM-[0-9]{2} \|([^|]*[^| ][^|]*\|){6}$' $R/research.md` prints the same number of at least `1` as `rg -c '^\| LM-[0-9]{2} \|' $R/research.md`.
- [x] T010 [P] Check each row's fields (`$R/research.md`). Verify: each of these five prints the row count T009 printed.
  - value and cost: `rg -c '^\| LM-[0-9]{2} \|([^|]+\|){2} [HML][a-z]+ \| [SML] \|' $R/research.md`
  - the three labelled parts: `rg -c '^\| LM-[0-9]{2} \| Repo: [^|]*Ours: [^|]*Target: [^|]*\|' $R/research.md`
  - the repo pattern cited in the context folder: `rg -c '^\| LM-[0-9]{2} \|([^|]+\|){4}[^|]*SOURCE: specs/system-skilled-bots/context/[^|]+:[0-9]' $R/research.md`
  - our behaviour cited in the product: `rg -c '^\| LM-[0-9]{2} \|([^|]+\|){4}[^|]*SOURCE: \.skilled/[^|]+:[0-9]' $R/research.md`
  - the 018 child, the frozen flag and the confirmation flag: `rg -c '^\| LM-[0-9]{2} \|([^|]+\|){5} 018: (new child|extends [0-9]{3})\. Frozen: (none|D[1-6])\. Confirmation: (kept|needs decision row)\.' $R/research.md`
- [x] T011 [P] Check the repo comparison (`$R/research.md`). Verify: `rg -c '^\| Repo \| Memory kept \| Writer \| Bounding and tidying \| Recall \| User modelling \| Secrets and privacy \|$' $R/research.md` prints `1`, and `rg -o '^\| (buzz-main|hermes-muse-main|OpenBot-main|OpenGhost-main|openhuman-main|OpenMausBot-main|rakazo-main|tinychannels-main|turnstone-main)\b' $R/research.md | sort -u | rg -c .` prints `9`.
- [x] T012 [P] Check the sources, the exclusions and the seed (`$R/research.md`, `$R/frontier-seed.json`). Verify: `rg -c 'specs/system-skilled-bots/context/' $R/research.md`, `rg -c '005-memory/' $R/research.md` and `rg -c 'runtime/lib/memory\.ts' $R/research.md` each print at least `1`, `rg -c --include-zero -i '^\| LM-[0-9]{2} \|.*(desktop app|skip list|browser computer|starts? another bot|queues? another bot|schedules? another bot|answers? another bot|bot-to-bot)' $R/research.md` prints `0`, and `node -e "const s=require('./$R/frontier-seed.json'),t=JSON.stringify(s);console.log(s.length,['buzz-main','hermes-muse-main','OpenBot-main','OpenGhost-main','openhuman-main','openhuman-full','OpenMausBot-main','rakazo-main','tinychannels-main','turnstone-main'].filter(r=>!t.includes(r)).length)"` prints `6 0`. Whether a row lets one bot drive another, or lets a bot's own memory write go around the operator's confirmation without a decision row, is also read by hand at the close.
<!-- /ANCHOR:phase-3 -->

---

<!-- ANCHOR:phase-4 -->
## Phase 4: Synthesis and review

- [x] T013 Stop at `HANDOFF SYNTHESIS`. The top orchestrator dispatches the synthesis brief of `plan.md` section 3. Then add the `synthesis` row to `### Dispatches`. Verify: `ls $D/synthesis.md` exits 0 and `rg -c '^\| synthesis \| agent \| fable \| high \|' $C/implementation-summary.md` prints `1`.
- [x] T014 Check the synthesis (`$D/synthesis.md`). Verify: `rg -c '^## [1-5]\. (What living memory means for skilled bots|Repo comparison|Recommendations|Decision rows needed|Not recommended)$' $D/synthesis.md` prints `5`, `rg -c -e '^\| ID \| Opportunity \| Area \| Value \| Cost \| Evidence \| Plan seed \|$' -e '^\| Repo \| Memory kept \| Writer \| Bounding and tidying \| Recall \| User modelling \| Secrets and privacy \|$' -e '^\| DR \| Row \| Decision needed \| Why \|$' $D/synthesis.md` prints `3`, `rg -c '^\| LM-[0-9]{2} \|([^|]+\|){5} 018: (new child|extends [0-9]{3})\. Frozen: (none|D[1-6])\. Confirmation: (kept|needs decision row)\.' $D/synthesis.md` prints the same number of at least `1` as `rg -c '^\| LM-[0-9]{2} \|' $D/synthesis.md`, and `node -e "const t=require('fs').readFileSync('$D/synthesis.md','utf8'),dr=new Set([...t.matchAll(/^\| DR-[0-9]{2} \| (LM-[0-9]{2}) \|/gm)].map(m=>m[1]));console.log([...t.matchAll(/^\| (LM-[0-9]{2}) \|.*(Frozen: D[1-6]|Confirmation: needs decision row)/gm)].map(m=>m[1]).filter(i=>!dr.has(i)).length)"` prints `0`.
- [x] T015 The top orchestrator dispatches the review brief of `plan.md` section 3, then on `Verdict: REVISE` a fresh Fable high revision and a fresh opus-high re-check, repeated until the record ends `Final verdict: PASS`. Add the review, revision and re-check rows. Verify: `rg -c '^Final verdict: PASS$' $D/review.md` prints `1` and `rg -c '^Final verdict: ' $D/review.md` prints `1`, and `rg -c '^\| synthesis \| agent \| fable \| high \|' $C/implementation-summary.md` and `rg -c '^\| review \| opus-high \| opus \| high \|' $C/implementation-summary.md` each print `1`.
<!-- /ANCHOR:phase-4 -->

---

<!-- ANCHOR:phase-5 -->
## Phase 5: Close

- [x] T016 [P] Check nothing changed outside phase 16. Verify: `git status --porcelain | rg -c --include-zero -v '^.. specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/'` prints `0`.
- [x] T017 Close the phase: mark each acceptance row `Met` with its evidence, fill `implementation-summary.md`, tick each task whose verify passed and set this child's row in `../spec.md` to Complete. Verify: `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $C --strict` prints `RESULT: PASSED`, `rg -c '\| Unmet \|' $C/acceptance-criteria.md` prints nothing, `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $P/016-improvement-research --recursive --strict` prints `RESULT: PASSED`, and `node .skilled/skills/sk-doc/sk-create-goal/scripts/check-goal.cjs` prints `RESULT: PASSED` for `$P/016-improvement-research` and for `$C`. The validation's `SOURCE_TAGS` rule resolves every `[SOURCE: path:line]` tag under `$R/`.
<!-- /ANCHOR:phase-5 -->

---

<!-- ANCHOR:completion -->
## Completion Criteria

- [x] All tasks marked `[x]`
- [x] No `[B]` blocked tasks remaining
- [x] The manual reads are done
- [x] The registries read 6, 3 and 3 and the review reads `Final verdict: PASS`
<!-- /ANCHOR:completion -->

---

<!-- ANCHOR:cross-refs -->
## Cross-References

- **Specification**: See `spec.md`
- **Plan**: See `plan.md`
- **Acceptance**: See `acceptance-criteria.md`
- **Parent phase**: `../spec.md` and `../goal.md`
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

- [x] CHK-001 [P0] T001 and T002 replied `OK` before the run
- [x] CHK-002 [P0] `plan.md` holds the one command: `rg -c -- '--depth-mode=expansive --stop-policy=max-iterations' $C/plan.md` prints `1`
- [x] CHK-003 [P1] T003 printed thirteen paths
<!-- /ANCHOR:pre-impl -->

---

<!-- ANCHOR:code-quality -->
## Code Quality

- [x] CHK-010 [P0] No product file changes: T016 prints `0`
- [x] CHK-011 [P1] Every `[SOURCE: path:line]` tag under `research/` resolves, per the `SOURCE_TAGS` rule in T017's validation
<!-- /ANCHOR:code-quality -->

---

<!-- ANCHOR:testing -->
## Testing Checklist

- [x] CHK-020 [P0] Every row in `acceptance-criteria.md` reads `Met`
- [x] CHK-021 [P0] T007's count prints `6 3 3 3 3`
- [x] CHK-022 [P1] The five K5 counts equal the K4 row count
- [x] CHK-023 [P1] T011 prints `9` repos
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:fix-completeness -->
## FIX ADDENDUM: FIX COMPLETENESS

N/A: this phase fixes no finding.
<!-- /ANCHOR:fix-completeness -->

---

<!-- ANCHOR:security -->
## Security

- [x] CHK-030 [P0] No key or token appears in any file this child writes, read by hand
- [x] CHK-031 [P1] No row lets a bot's own memory write go around the operator's confirmation without a decision row, read by hand
<!-- /ANCHOR:security -->

---

<!-- ANCHOR:docs -->
## Documentation

- [x] CHK-040 [P1] `spec.md`, `plan.md`, `tasks.md` and `acceptance-criteria.md` name the same models: `rg -c 'deepseek-v4-1-flash-1017-max' $C/spec.md $C/plan.md $C/tasks.md $C/acceptance-criteria.md` prints a count for each file
- [x] CHK-041 [P1] `implementation-summary.md` names the top three rows by id
<!-- /ANCHOR:docs -->

---

<!-- ANCHOR:file-org -->
## File Organization

- [x] CHK-050 [P1] The run writes only inside `$C` apart from the 016 parent rows
- [x] CHK-051 [P1] `scratch/` holds only `.gitkeep` at the close
<!-- /ANCHOR:file-org -->

---

<!-- ANCHOR:summary -->
## Verification Summary

| Category | Total | Verified |
|----------|-------|----------|
| P0 Items | 6 | 6/6 |
| P1 Items | 9 | 9/9 |
| P2 Items | 0 | 0/0 |

**Verification Date**: 2026-11-30
<!-- /ANCHOR:summary -->

---
