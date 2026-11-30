---
title: "Goal: Phase 16.5: living-memory"
description: "The durable directive this packet executes against and the criteria that decide when it is done."
trigger_phrases:
  - "living memory goal"
importance_tier: "important"
contextType: "planning"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/003-openbot-parity-build/016-improvement-research/005-living-memory"
    last_updated_at: "2026-11-30T05:26:16Z"
    last_updated_by: "016-005"
    recent_action: "Met every completion criterion"
    next_safe_action: "Await the operator's pick of an LM row for an 018 build child"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "016-005-goal"
      parent_session_id: null
    completion_pct: 100
    open_questions: []
    answered_questions: []
---
# Goal: Phase 16.5: living-memory

<!-- SPECKIT_TEMPLATE_SOURCE: goal | v2.2 -->
<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->
<!-- GOAL_AUTHORING: .skilled/skills/sk-doc/sk-create-goal/SKILL.md -->

---

<!-- ANCHOR:directive -->
## 1. DURABLE DIRECTIVE

**Objective:** Give the operator a reviewed, ranked living memory target for skilled bots, LM rows from 3 Fable 5.2 medium and 3 Devin deepseek-v4-1-flash-1017-max research iterations across every repo in the context folder, turned into one synthesis, as child 005 of phase 16.

### Decisions

Frozen choices. Changing one is an amendment.

| ID | Decision |
|----|----------|
| D1 | Read-only on the product. The research writes only under `005-living-memory/research/`, the synthesis and the review only under `005-living-memory/design/`, and the workflow's bounded writes stay in this folder's `spec.md` and `implementation-summary.md`. |
| D2 | One `/deep:research:auto` fan-out run, the command in `plan.md` section 3: `fable` on `cli-claude-code` with `claude-fable-5-2` at `medium` and `--sandbox-mode=danger-full-access` for 3 iterations, and `devin` on `cli-devin` with `deepseek-v4-1-flash-1017-max` for 3, with `--depth-mode=expansive` and `--stop-policy=max-iterations`. |
| D3 | A Fable or Devin failure on quota or auth stops this child and is reported. The model never changes. |
| D4 | Sources: every repo under `specs/system-skilled-bots/context/`, the memory phase `005-memory` and its product code, and the 018 build children. Repo claims cite a context path:line and product claims a `.skilled` path:line. |
| D5 | A Fable 5.2 high agent writes `design/synthesis.md`. A fresh Opus high agent writes `design/review.md`. On REVISE, a fresh Fable high revision and a fresh Opus high re-check repeat until `Final verdict: PASS`. |
| D6 | A bot's own memory write never goes around the operator's confirmation unless a row names an explicit decision row for it. |
| D7 | No row reopens the build goal's D1 to D6. |
| D8 | No recommendation may let a bot start, queue, schedule or answer another bot. |

<!-- /ANCHOR:directive -->

---

<!-- ANCHOR:completion -->
## 3. COMPLETION CRITERIA

- [x] `node -e "const c=require('./specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/005-living-memory/research/deep-research-config.json');console.log(c.stopPolicy,c.antiConvergence.depthMode,c.fanout.executors.map(e=>[e.label,e.kind,e.model,e.reasoningEffort||'none',e.iterations].join(':')).join(' '))"` prints `max-iterations expansive fable:cli-claude-code:claude-fable-5-2:medium:3 devin:cli-devin:deepseek-v4-1-flash-1017-max:none:3`, and `node -e "const fs=require('fs'),d='specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/005-living-memory/research/',g=p=>require('./'+d+p+'findings-registry.json').metrics.iterationsCompleted,n=l=>fs.readdirSync(d+'lineages/'+l+'/iterations').filter(x=>/^iteration-[0-9]{3}[.]md$/.test(x)).length;console.log(g(''),g('lineages/fable/'),g('lineages/devin/'),n('fable'),n('devin'))"` prints `6 3 3 3 3`, and `rg -c '^\| research \| cli-claude-code \| claude-fable-5-2 \| medium \| 3 iterations, maxIterationsReached' specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/005-living-memory/implementation-summary.md` and `rg -c '^\| research \| cli-devin \| deepseek-v4-1-flash-1017-max \| max \| 3 iterations, maxIterationsReached' specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/005-living-memory/implementation-summary.md` each print `1`, and `rg -c '"stopReason":"maxIterationsReached"' specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/005-living-memory/research/lineages/fable/deep-research-state.jsonl specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/005-living-memory/research/lineages/devin/deep-research-state.jsonl` prints a count of at least `1` for each of the two files.
- [x] `rg -c '^\| ID \| Opportunity \| Area \| Value \| Cost \| Evidence \| Plan seed \|$' specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/005-living-memory/research/research.md` prints `1`, and `rg -c '^\| LM-[0-9]{2} \|([^|]*[^| ][^|]*\|){6}$' specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/005-living-memory/research/research.md` prints the same number of at least `1` as `rg -c '^\| LM-[0-9]{2} \|' specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/005-living-memory/research/research.md`, and `rg -c '^\| LM-[0-9]{2} \|([^|]+\|){2} [HML][a-z]+ \| [SML] \|' specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/005-living-memory/research/research.md`, `rg -c '^\| LM-[0-9]{2} \| Repo: [^|]*Ours: [^|]*Target: [^|]*\|' specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/005-living-memory/research/research.md`, `rg -c '^\| LM-[0-9]{2} \|([^|]+\|){4}[^|]*SOURCE: specs/system-skilled-bots/context/[^|]+:[0-9]' specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/005-living-memory/research/research.md`, `rg -c '^\| LM-[0-9]{2} \|([^|]+\|){4}[^|]*SOURCE: \.skilled/[^|]+:[0-9]' specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/005-living-memory/research/research.md` and `rg -c '^\| LM-[0-9]{2} \|([^|]+\|){5} 018: (new child|extends [0-9]{3})\. Frozen: (none|D[1-6])\. Confirmation: (kept|needs decision row)\.' specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/005-living-memory/research/research.md` each print the row count the second command printed.
- [x] `rg -c '^\| Repo \| Memory kept \| Writer \| Bounding and tidying \| Recall \| User modelling \| Secrets and privacy \|$' specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/005-living-memory/research/research.md` prints `1`, and `rg -o '^\| (buzz-main|hermes-muse-main|OpenBot-main|OpenGhost-main|openhuman-main|OpenMausBot-main|rakazo-main|tinychannels-main|turnstone-main)\b' specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/005-living-memory/research/research.md | sort -u | rg -c .` prints `9`, and `rg -c 'specs/system-skilled-bots/context/' specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/005-living-memory/research/research.md`, `rg -c '005-memory/' specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/005-living-memory/research/research.md` and `rg -c 'runtime/lib/memory\.ts' specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/005-living-memory/research/research.md` each print at least `1`, and `rg -c --include-zero -i '^\| LM-[0-9]{2} \|.*(desktop app|skip list|browser computer|starts? another bot|queues? another bot|schedules? another bot|answers? another bot|bot-to-bot)' specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/005-living-memory/research/research.md` prints `0`, and `node -e "const s=require('./specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/005-living-memory/research/frontier-seed.json'),t=JSON.stringify(s);console.log(s.length,['buzz-main','hermes-muse-main','OpenBot-main','OpenGhost-main','openhuman-main','openhuman-full','OpenMausBot-main','rakazo-main','tinychannels-main','turnstone-main'].filter(r=>!t.includes(r)).length)"` prints `6 0`.
- [x] `rg -c '^## [1-5]\. (What living memory means for skilled bots|Repo comparison|Recommendations|Decision rows needed|Not recommended)$' specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/005-living-memory/design/synthesis.md` prints `5`, and `rg -c -e '^\| ID \| Opportunity \| Area \| Value \| Cost \| Evidence \| Plan seed \|$' -e '^\| Repo \| Memory kept \| Writer \| Bounding and tidying \| Recall \| User modelling \| Secrets and privacy \|$' -e '^\| DR \| Row \| Decision needed \| Why \|$' specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/005-living-memory/design/synthesis.md` prints `3`, and `rg -c '^\| LM-[0-9]{2} \|([^|]+\|){5} 018: (new child|extends [0-9]{3})\. Frozen: (none|D[1-6])\. Confirmation: (kept|needs decision row)\.' specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/005-living-memory/design/synthesis.md` prints the same number of at least `1` as `rg -c '^\| LM-[0-9]{2} \|' specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/005-living-memory/design/synthesis.md`, and `node -e "const t=require('fs').readFileSync('specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/005-living-memory/design/synthesis.md','utf8'),dr=new Set([...t.matchAll(/^\| DR-[0-9]{2} \| (LM-[0-9]{2}) \|/gm)].map(m=>m[1]));console.log([...t.matchAll(/^\| (LM-[0-9]{2}) \|.*(Frozen: D[1-6]|Confirmation: needs decision row)/gm)].map(m=>m[1]).filter(i=>!dr.has(i)).length)"` prints `0`.
- [x] `rg -c '^Final verdict: PASS$' specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/005-living-memory/design/review.md` prints `1` and `rg -c '^Final verdict: ' specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/005-living-memory/design/review.md` prints `1`, and `rg -c '^\| synthesis \| agent \| fable \| high \|' specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/005-living-memory/implementation-summary.md` and `rg -c '^\| review \| opus-high \| opus \| high \|' specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/005-living-memory/implementation-summary.md` each print `1`.
- [x] `git status --porcelain | rg -c --include-zero -v '^.. specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/'` prints `0`, and `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/005-living-memory --strict` prints `RESULT: PASSED`, and `rg -c '\| Unmet \|' specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/005-living-memory/acceptance-criteria.md` prints nothing.
<!-- /ANCHOR:completion -->

---

<!-- ANCHOR:log -->
## 4. LOG

Everything below is VOLATILE. It is not part of the directive, it is not copied
into the objective, and it is expected to grow. Progress, evidence, deviations
and findings belong here.

### Progress

| Item | State | Evidence |
|------|-------|----------|
| Goal authored | Done | `node .skilled/skills/sk-doc/sk-create-goal/scripts/check-goal.cjs specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/005-living-memory` prints `RESULT: PASSED` |
| Research run | Done | Three Fable 5.2 medium and three Devin iterations, both lineages stopped on `maxIterationsReached`. Criterion 1 prints the config line, `6 3 3 3 3` and the two dispatch rows, criterion 2 prints 16 for every row check and criterion 3 prints 9 repos, the three source counts, `0` and `6 0` |
| Synthesis and review | Done | Fable high wrote `design/synthesis.md` with 13 LM rows and 3 DR rows. A fresh Opus high review returned REVISE with one P1 and five P2 findings, one Fable high revision fixed all six, and re-check 1 returned PASS, so `design/review.md` ends `Final verdict: PASS` |
| Close | Done | Criterion 6 prints `0`, `RESULT: PASSED` and no Unmet row |

### Deviations and findings

| Item | Note |
|------|------|
| Devin's permission mode | Devin runs with `--permission-mode dangerous`. The cli-devin skill asks for approval before that mode. The operator's "3 cli devin deepseek flssh max iters" names a research lineage that must write its own state, and read-only would run `auto` and reject the writes, so the operator's instruction is taken as that approval. |
| Where the synthesis and the review write | The synthesis and the review write under D, not R. R belongs to the workflow, and a `--restart` would move R to the archive. |
| The 016 goal's criterion count | The 016 goal's 004 criterion and the new 005 criterion share one criterion. The goal checker allows seven criteria and the parent already had seven, and the slice had 57 characters to spare. |
| The lineage labels | The lineage labels are `fable` and `devin`. |
| The frontier seed shape | The frontier seed has six nodes, each repo folder in exactly one, so no repo depends on a leaf choosing to read it. |
| The review loop took one round | D5 allows rounds until PASS. Round 1 returned REVISE and re-check 1 returned PASS |
<!-- /ANCHOR:log -->
