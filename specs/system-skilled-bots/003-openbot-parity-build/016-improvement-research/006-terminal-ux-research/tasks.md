---
title: "Tasks: Phase 16.6: terminal-ux-research"
description: "Task Format: T### [P?] Description (file path). Verify: the command prints the expected output"
trigger_phrases:
  - "terminal ux research tasks"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: tasks-core | v2.4 -->
# Tasks: Phase 16.6: terminal-ux-research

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

Every command runs from the repository root. Export the three variables once: `P=specs/system-skilled-bots/003-openbot-parity-build; C=$P/016-improvement-research/006-terminal-ux-research; R=$C/research`. `P` is the build parent, `C` is this phase's folder and `R` is its research folder.
<!-- /ANCHOR:notation -->

---

<!-- ANCHOR:phase-1 -->
## Phase 1: Setup

- [x] T001 Probe the Opus dispatch (`plan.md` section 3). Verify: `claude -p --model claude-opus-5-5 --effort medium "Reply with OK" </dev/null 2>&1` prints `OK`, and `implementation-summary.md` records the reply under `### Probes`. A quota or auth failure stops the child: report it and never change the model.
- [x] T002 [P] Probe the Vibe preflight (`plan.md` section 3). Verify: `vibe --version </dev/null` prints `vibe 3.1.2` and `rg -n -A1 'alias = "deepseek-flash"' .vibe/config.toml` shows `thinking = "max"`, recorded the same way, with the same stop rule.
- [x] T003 [P] Confirm the sources are readable. Verify: `ls -d .skilled/crates/bots-tui/src .skilled/crates/bots-tui/tests .skilled/crates/bots-tui/design .skilled/crates/bots-tui/README.md $P/016-improvement-research/004-claude-code-ui-parity/design/key-map.md $P/016-improvement-research/004-claude-code-ui-parity/design/interaction-spec.md $P/018-improvements-build/001-trust-gates $P/018-improvements-build/003-screen-fixes $P/018-improvements-build/009-screen-commands $P/018-improvements-build/013-grants-and-skills .skilled/skills/system-skilled-bots/skilled-bot-status/references/terminal-screen.md .skilled/skills/system-skilled-bots/USER-GUIDE.md specs/system-skilled-bots/context/buzz-main specs/system-skilled-bots/context/hermes-muse-main specs/system-skilled-bots/context/OpenBot-main specs/system-skilled-bots/context/OpenGhost-main specs/system-skilled-bots/context/openhuman-main specs/system-skilled-bots/context/OpenMausBot-main specs/system-skilled-bots/context/rakazo-main specs/system-skilled-bots/context/tinychannels-main specs/system-skilled-bots/context/turnstone-main` prints twenty-one paths and exits 0.
- [x] T004 [P] Confirm the run starts fresh in a flat `research/` folder (`$R`). Verify: `ls $R` exits 1, and `node -e "const {resolveArtifactRoot}=require('./.skilled/skills/system-spec-kit/shared/review-research-paths.cjs');console.log(resolveArtifactRoot('$C','research').artifactDir.endsWith('006-terminal-ux-research/research'))"` prints `true`.
- [x] T005 Record the dry run (`plan.md` section 3, Dry-run preview, and `implementation-summary.md` Probes). Verify: the preview lists the two lineages with the commands `plan.md` records, the workflow halts at `step_frontier_seed` with the halt line `plan.md` records and `git status --porcelain` reads the same before and after.
- [x] T006 Add the 006 rows to the 016 parent (`../goal.md` binding row, D3 amendment and criterion 5, `../spec.md` map row). Verify: `node .skilled/skills/sk-doc/sk-create-goal/scripts/check-goal.cjs $P/016-improvement-research` prints `RESULT: PASSED`, `node .skilled/hooks/goal/bin/goal.cjs packet $P/016-improvement-research --workspace "$PWD"` prints `packet_budget=ok` and `rg -c '^\| 6 \| 006-terminal-ux-research/ \|' $P/016-improvement-research/spec.md` prints `1`.
<!-- /ANCHOR:phase-1 -->

---

<!-- ANCHOR:phase-2 -->
## Phase 2: Run

- [x] T007 Run the one command in `plan.md` section 3 from the repository root (`$R/`). Verify: `node -e "const c=require('./$R/deep-research-config.json');console.log(c.stopPolicy,c.antiConvergence.depthMode,c.fanout.executors.map(e=>[e.label,e.kind,e.model,e.reasoningEffort||'none',e.iterations].join(':')).join(' '))"` prints `max-iterations expansive vibe:cli-mistral-vibe:deepseek-flash:none:10 opus:cli-claude-code:claude-opus-5-5:medium:5`, and `node -e "const fs=require('fs'),d='$R/',g=p=>require('./'+d+p+'findings-registry.json').metrics.iterationsCompleted,n=l=>fs.readdirSync(d+'lineages/'+l+'/iterations').filter(x=>/^iteration-[0-9]{3}[.]md$/.test(x)).length;console.log(g(''),g('lineages/vibe/'),g('lineages/opus/'),n('vibe'),n('opus'))"` prints `15 10 5 10 5`.
- [x] T008 Compile `research/research.md` from the two lineage reports with a Vibe worker (the workflow's `step_compile_research`). Verify: `ls $R/research.md` exits 0 and `rg -c '^\| ID \| Opportunity \| Area \| Value \| Cost \| Evidence \| Plan seed \|$' $R/research.md` prints `1`.
- [x] T009 Add the `### Dispatches` table to `implementation-summary.md` under `## How It Was Delivered`, with the header `| Step | Executor | Model | Effort | Returned |`, the two research rows `| research | cli-mistral-vibe | deepseek-flash | max | 10 iterations, maxIterationsReached |` and `| research | cli-claude-code | claude-opus-5-5 | medium | 5 iterations, maxIterationsReached |` and the compile row, each Returned cell read from the lineage registry and the lineage state log's stop reason. Verify: `rg -c '^\| research \| cli-mistral-vibe \| deepseek-flash \| max \| 10 iterations, maxIterationsReached' $C/implementation-summary.md` and `rg -c '^\| research \| cli-claude-code \| claude-opus-5-5 \| medium \| 5 iterations, maxIterationsReached' $C/implementation-summary.md` each print `1`, and `rg -c '"stopReason":"maxIterationsReached"' $R/lineages/vibe/deep-research-state.jsonl $R/lineages/opus/deep-research-state.jsonl` prints a count of at least `1` for each of the two files.
<!-- /ANCHOR:phase-2 -->

---

<!-- ANCHOR:phase-3 -->
## Phase 3: Research checks

- [x] T010 Check the ranked table (`$R/research.md`). Verify: `rg -c '^\| ID \| Opportunity \| Area \| Value \| Cost \| Evidence \| Plan seed \|$' $R/research.md` prints `1`, and `rg -c '^\| TX-[0-9]{2} \|([^|]*[^| ][^|]*\|){6}$' $R/research.md` prints the same number of at least `15` as `rg -c '^\| TX-[0-9]{2} \|' $R/research.md`.
- [x] T011 [P] Check each row's fields (`$R/research.md`). Verify: each of these five prints the row count T010 printed.
  - value and cost: `rg -c '^\| TX-[0-9]{2} \|([^|]+\|){2} [HML][a-z]+ \| [SML] \|' $R/research.md`
  - the three labelled parts: `rg -c '^\| TX-[0-9]{2} \| Source: [^|]*Ours: [^|]*Target: [^|]*\|' $R/research.md`
  - our behaviour cited in the product: `rg -c '^\| TX-[0-9]{2} \|([^|]+\|){4}[^|]*SOURCE: \.skilled/[^|]+:[0-9]' $R/research.md`
  - the source pattern cited in the context folder or by URL: `rg -c '^\| TX-[0-9]{2} \|([^|]+\|){4}[^|]*(SOURCE: specs/system-skilled-bots/context/[^|]+:[0-9]|https://)' $R/research.md`
  - the key map flag, the licence flag and the files: `rg -c '^\| TX-[0-9]{2} \|([^|]+\|){5} Key map: (unchanged|changes)\. Licence: (none|MIT|Apache-2\.0)\. Files: ' $R/research.md`
- [x] T012 [P] Check the TUI survey (`$R/research.md`). Verify: `rg -c '^\| Source \| Terminal UI \| Better than ours \| Licence \| Evidence \|$' $R/research.md` prints `1`, and `rg -o '^\| (buzz-main|hermes-muse-main|OpenBot-main|OpenGhost-main|openhuman-main|OpenMausBot-main|rakazo-main|tinychannels-main|turnstone-main)\b' $R/research.md | sort -u | rg -c .` prints `9`.
- [x] T013 [P] Check the sources, the exclusions and the seed (`$R/research.md`, `$R/frontier-seed.json`). Verify: `rg -c '\.skilled/crates/bots-tui/' $R/research.md`, `rg -c 'key-map\.md' $R/research.md`, `rg -c 'specs/system-skilled-bots/context/' $R/research.md` and `rg -c 'https://' $R/research.md` each print at least `1`, `rg -c --include-zero -i '^\| TX-[0-9]{2} \|.*(desktop app|skip list|browser computer|starts? another bot|queues? another bot|schedules? another bot|answers? another bot|bot-to-bot|logo)' $R/research.md` prints `0` and `node -e "const s=require('./$R/frontier-seed.json'),t=JSON.stringify(s);console.log(s.length,['buzz-main','hermes-muse-main','OpenBot-main','OpenGhost-main','openhuman-main','OpenMausBot-main','rakazo-main','tinychannels-main','turnstone-main'].filter(r=>!t.includes(r)).length)"` prints `6 0`. Whether a row lets one bot drive another, or copies Anthropic branding, logos or wording, is also read by hand at the close.
- [x] T014 [P] Check the close tables (`$R/research.md`). Verify: `rg -c -e '^\| Rank \| ID \| Why \|$' -e '^\| Pattern \| Source \| Why rejected \|$' $R/research.md` prints `2`, and `rg -c '^\| ([1-9]|1[0-5]) \| TX-[0-9]{2} \|' $R/research.md` prints `15`.
<!-- /ANCHOR:phase-3 -->

---

<!-- ANCHOR:phase-4 -->
## Phase 4: Handoff and review

- [x] T015 Stop at `HANDOFF RESEARCH` with the head sha, the iteration counts per lineage read from state and the top 15 rows. The coordinator dispatches the Fable 5.2 medium peer review of `plan.md` section 3. Verify: `git rev-parse HEAD` prints the sha the handoff names, and `rg -c '"stopReason":"maxIterationsReached"' $R/lineages/vibe/deep-research-state.jsonl $R/lineages/opus/deep-research-state.jsonl` prints a count of at least `1` for each of the two files.
- [x] T016 The coordinator dispatches the review brief of `plan.md` section 3, then on `Verdict: REVISE` Vibe workers fix `research/research.md` one finding per brief, the orchestrator stops at `HANDOFF RE-REVIEW` and the same reviewer re-checks, until the record ends `Final verdict: PASS`. Add the review, fix and re-check rows to `### Dispatches`. Verify: `rg -c '^Final verdict: PASS$' $R/review.md` prints `1` and `rg -c '^Final verdict: ' $R/review.md` prints `1` and `rg -c '^\| review \| agent \| fable \| medium \|' $C/implementation-summary.md` prints `1`.
<!-- /ANCHOR:phase-4 -->

---

<!-- ANCHOR:phase-5 -->
## Phase 5: Close

- [x] T017 [P] Check nothing changed outside phase 16. Verify: `git status --porcelain | rg -c --include-zero -v '^.. specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/'` prints `0`.
- [x] T018 Close the phase: mark each acceptance row `Met` with its evidence, fill `implementation-summary.md`, tick each task whose verify passed, set this child's row in `../spec.md` to Complete, then stop at `HANDOFF CLOSE`. Verify: `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $C --strict` prints `RESULT: PASSED`, `rg -c '\| Unmet \|' $C/acceptance-criteria.md` prints nothing, `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $P/016-improvement-research --recursive --strict` prints `RESULT: PASSED` and `node .skilled/skills/sk-doc/sk-create-goal/scripts/check-goal.cjs` prints `RESULT: PASSED` for `$P/016-improvement-research` and for `$C`. The validation's `SOURCE_TAGS` rule resolves every `[SOURCE: path:line]` tag under `$R/`.
<!-- /ANCHOR:phase-5 -->

---

<!-- ANCHOR:completion -->
## Completion Criteria

- [x] All tasks marked `[x]`
- [x] No `[B]` blocked tasks remaining
- [x] The manual reads are done
- [x] The registries read 15, 10 and 5 and the review reads `Final verdict: PASS`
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

- [x] CHK-001 [P0] T001 and T002 passed before the run
- [x] CHK-002 [P0] `plan.md` holds the one command: `rg -c -- '--depth-mode=expansive --stop-policy=max-iterations' $C/plan.md` prints `1`
- [x] CHK-003 [P1] T003 printed twenty-one paths
<!-- /ANCHOR:pre-impl -->

---

<!-- ANCHOR:code-quality -->
## Code Quality

- [x] CHK-010 [P0] No product file changes: T017 prints `0`
- [x] CHK-011 [P1] Every `[SOURCE: path:line]` tag under `research/` resolves, per the `SOURCE_TAGS` rule in T018's validation
<!-- /ANCHOR:code-quality -->

---

<!-- ANCHOR:testing -->
## Testing Checklist

- [x] CHK-020 [P0] Every row in `acceptance-criteria.md` reads `Met`
- [x] CHK-021 [P0] T007's count prints `15 10 5 10 5`
- [x] CHK-022 [P1] The five K5 counts equal the K4 row count
- [x] CHK-023 [P1] T012 prints `9` repos
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:fix-completeness -->
## FIX ADDENDUM: FIX COMPLETENESS

N/A: this phase fixes no finding.
<!-- /ANCHOR:fix-completeness -->

---

<!-- ANCHOR:security -->
## Security

- [x] CHK-030 [P0] No key or token appears in any file this child writes, read by hand. Read 2026-12-02: the only key-like strings are placeholders such as `YOUR_API_KEY` in upstream READMEs fetched under `research/lineages/`.
- [x] CHK-031 [P1] No row copies Anthropic branding, logos or wording, read by hand. Read 2026-12-02: the Constraint Check in `research/research.md` records it and no row names Anthropic branding.
<!-- /ANCHOR:security -->

---

<!-- ANCHOR:docs -->
## Documentation

- [x] CHK-040 [P1] `spec.md`, `plan.md`, `tasks.md` and `acceptance-criteria.md` name the same models: `rg -c 'claude-opus-5-5' $C/spec.md $C/plan.md $C/tasks.md $C/acceptance-criteria.md` prints a count for each file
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

**Verification Date**: 2026-12-02
<!-- /ANCHOR:summary -->

---
