---
title: "Tasks: Phase 16.4: claude-code-ui-parity"
description: "Task Format: T### [P?] Description (file path). Verify: the command prints the expected output"
trigger_phrases:
  - "claude code ui parity tasks"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: tasks-core | v2.4 -->
# Tasks: Phase 16.4: claude-code-ui-parity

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

Every command runs from the repository root. Export the four variables once: `P=specs/system-skilled-bots/003-openbot-parity-build; C=$P/016-improvement-research/004-claude-code-ui-parity; R=$C/research; D=$C/design`. `P` is the build parent, `C` is this phase's folder, `R` is its research folder and `D` is its design folder.
<!-- /ANCHOR:notation -->

---

<!-- ANCHOR:phase-1 -->
## Phase 1: Setup

- [x] T001 Probe the Fable dispatch (`plan.md` section 3). Verify: `claude -p --model claude-fable-5-2 --effort medium "Reply with OK" </dev/null 2>&1` prints `OK`, and `implementation-summary.md` records the reply under `### Probes`. A quota or auth failure stops the child: report it and never change the model.
- [x] T002 [P] Confirm the three sources are readable. Verify: `ls .skilled/crates/bots-tui/src/view/overlay.rs .skilled/crates/bots-tui/design/mockups.md .skilled/crates/bots-tui/design/chat-mockups.md $P/003-terminal-screen/001-ux-and-component-map/design/key-map.md $P/010-conversations/001-chat-ux-and-pane-map/design/key-map-delta.md .skilled/skills/system-skilled-bots/bots-status/references/terminal-screen.md .skilled/skills/system-skilled-bots/USER-GUIDE.md /Users/michelkerkmeester/MEGA/Development/Skilled/.skilled/skills/.state/openbot-build/plan-018-fable.md` prints eight paths and exits 0.
- [x] T003 [P] Confirm the run starts fresh in a flat `research/` folder (`$R`). Verify: `ls $R` exits 1, and `node -e "const {resolveArtifactRoot}=require('./.skilled/skills/system-spec-kit/shared/review-research-paths.cjs');console.log(resolveArtifactRoot('$C','research').artifactDir.endsWith('004-claude-code-ui-parity/research'))"` prints `true`.
- [x] T004 Record the dry run (`plan.md` section 3, Dry-run preview). Verify: the dry run halts at `step_create_directories` with the halt line `plan.md` records, and `git status --porcelain` reads the same before and after.
- [x] T005 Add the 004 rows to the 016 parent (`../goal.md`, `../spec.md`). Verify: `node .skilled/skills/sk-doc/sk-create-goal/scripts/check-goal.cjs $P/016-improvement-research` prints `RESULT: PASSED`, `node .skilled/hooks/goal/bin/goal.cjs packet $P/016-improvement-research` prints `packet_budget=ok`, and `rg -c '^\| 4 \| 004-claude-code-ui-parity/ \|' $P/016-improvement-research/spec.md` prints `1`.
<!-- /ANCHOR:phase-1 -->

---

<!-- ANCHOR:phase-2 -->
## Phase 2: Run

- [x] T006 Run the one command in `plan.md` section 3 from the repository root (`$R/`). Verify: `node -e "const c=require('./$R/deep-research-config.json');console.log(c.maxIterations,c.stopPolicy,c.antiConvergence.depthMode,c.executor.kind,c.executor.model,c.executor.reasoningEffort,c.executor.sandboxMode)"` prints `5 max-iterations expansive cli-claude-code claude-fable-5-2 medium danger-full-access`, and `node -e "const fs=require('fs'),d='$R/';console.log(require('./'+d+'findings-registry.json').metrics.iterationsCompleted,fs.readdirSync(d+'iterations').filter(x=>/^iteration-[0-9]{3}[.]md$/.test(x)).length)"` prints `5 5`.
- [x] T007 Add the `### Dispatches` table to `implementation-summary.md` under `## How It Was Delivered`, with the header `| Step | Executor | Model | Effort | Returned |` and the `research` row `| research | cli-claude-code | claude-fable-5-2 | medium | 5 iterations, maxIterationsReached |`, its Returned cell read from the registry and the state log's stop reason. Verify: `rg -c '^\| research \| cli-claude-code \| claude-fable-5-2 \| medium \| 5 iterations' $C/implementation-summary.md` prints `1`.
<!-- /ANCHOR:phase-2 -->

---

<!-- ANCHOR:phase-3 -->
## Phase 3: Research checks

- [x] T008 Check the ranked table (`$R/research.md`). Verify: `rg -c '^\| ID \| Opportunity \| Area \| Value \| Cost \| Evidence \| Plan seed \|$' $R/research.md` prints `1`, and `rg -c '^\| UI-[0-9]{2} \|([^|]*[^| ][^|]*\|){6}$' $R/research.md` prints the same number of at least `1` as `rg -c '^\| UI-[0-9]{2} \|' $R/research.md`.
- [x] T009 [P] Check each row's fields (`$R/research.md`). Verify: each of these five prints the row count T008 printed.
  - value and cost: `rg -c '^\| UI-[0-9]{2} \|([^|]+\|){2} [HML][a-z]+ \| [SML] \|' $R/research.md`
  - the three labelled parts: `rg -c '^\| UI-[0-9]{2} \| Claude Code: [^|]*Ours: [^|]*Target: [^|]*\|' $R/research.md`
  - our behaviour cited in the crate: `rg -c '^\| UI-[0-9]{2} \|([^|]+\|){4}[^|]*SOURCE: \.skilled/crates/bots-tui/[^|]+:[0-9]' $R/research.md`
  - a URL for the Claude Code pattern: `rg -c '^\| UI-[0-9]{2} \|([^|]+\|){4}[^|]*https://' $R/research.md`
  - the 018 child and the key-map flag: `rg -c '^\| UI-[0-9]{2} \|([^|]+\|){5} 018 child: (001|003|009|013|new crate task)\. Key map: (changes|unchanged)\.' $R/research.md`
- [x] T010 [P] Check the sources and the exclusions (`$R/research.md`). Verify: `rg -c 'bots-tui/' $R/research.md`, `rg -c '003-terminal-screen/' $R/research.md`, `rg -c 'plan-018-fable.md' $R/research.md` and `rg -c 'https://' $R/research.md` each print at least `1`, and `rg -c --include-zero -i '^\| UI-[0-9]{2} \|.*(desktop app|skip list|browser computer|starts? another bot|queues? another bot|schedules? another bot|answers? another bot|bot-to-bot)' $R/research.md` prints `0`. Whether a row copies Anthropic branding or wording, or lets one bot drive another, is also read by hand at the close.
<!-- /ANCHOR:phase-3 -->

---

<!-- ANCHOR:phase-4 -->
## Phase 4: Spec, review and approval

- [x] T011 Stop at `HANDOFF UI-SPEC`. The top orchestrator dispatches the spec brief of `plan.md` section 3. Then add the `spec` row to `### Dispatches`. Verify: `ls $D/interaction-spec.md $D/key-map.md` exits 0, `rg -c '^\| spec \| agent \| fable \| high \|' $C/implementation-summary.md` prints `1` and `tail -n 1 $D/key-map.md` prints `| **Approved** | Unmet |`.
- [x] T012 Check the spec (`$D/`). Verify: `rg -c '^## [1-6]\. (Approval prompt|Prompt box|Slash menu|Shortcuts help|Esc and Ctrl\+C|Status line)$' $D/interaction-spec.md` prints `6`, `rg -c '^Frame: .+ at 80x24$' $D/interaction-spec.md` and `rg -c '^Frame: .+ at 24x8$' $D/interaction-spec.md` each print at least `6`, `diff <(rg -o '^\| UI-[0-9]{2} ' $R/research.md | sort -u) <(rg -o '^\| UI-[0-9]{2} ' $D/interaction-spec.md | sort -u)` prints nothing and exits 0, and `rg -c '^\| Key \| Context \| Action \| Source \|$' $D/key-map.md` prints `1`.
- [x] T013 Stop at `HANDOFF UI-REVIEW`. The top orchestrator dispatches the review brief of `plan.md` section 3. Then add the `review` row. Verify: `rg -c -e '^Verdict: PASS$' -e '^Verdict: REVISE$' $D/review.md` prints `1` and `rg -c '^\| review \| opus-high \| opus \| high \|' $C/implementation-summary.md` prints `1`.
- [x] T014 On `Verdict: REVISE` only, run the one revision pass by a fresh Fable high agent and the one re-check by a fresh opus-high agent, and add their rows. Verify: `rg -c '^Final verdict: PASS$' $D/review.md` prints `1` and `rg -c '^Final verdict: ' $D/review.md` prints `1`, and `rg -c '^\| spec \| agent \| fable \| high \|' $C/implementation-summary.md` and `rg -c '^\| review \| opus-high \| opus \| high \|' $C/implementation-summary.md` each print `1`. A `Final verdict: FAIL` holds the child for the operator. Two revision passes and two re-checks ran, a logged deviation: the first re-check failed on UR-12, a P1, and the second returned PASS.
- [x] T015 Stop at `HANDOFF UI-APPROVAL` with a short summary of the key-map changes against today's map. A Vibe worker records the answer in `$D/key-map.md`, after any change the operator asks for. Add the `approval` row. Verify: `rg -c '^\| Key \| Context \| Action \| Source \|$' $D/key-map.md` prints `1`, `tail -n 1 $D/key-map.md` prints `| **Approved** | Met |`, `node -e "const fs=require('fs');const r=fs.readFileSync('$R/research.md','utf8'),k=fs.readFileSync('$D/key-map.md','utf8');console.log([...r.matchAll(/^\| (UI-[0-9]{2}) \|.*Key map: changes/gm)].map(m=>m[1]).filter(i=>!k.includes(i)).length)"` prints `0`, `rg -c '^\| \*\*Approved on\*\* \| 2026-' $D/key-map.md` prints `1`, and `rg -c '^\| approval \| cli-mistral-vibe \| deepseek-flash \| max \|' $C/implementation-summary.md` prints `1`.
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
- [x] The registry reads 5 and the key map reads Approved Met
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

- [x] CHK-001 [P0] T001 replied `OK` before the run
- [x] CHK-002 [P0] `plan.md` holds the one command: `rg -c -- '--depth-mode=expansive --stop-policy=max-iterations' $C/plan.md` prints `1`
- [x] CHK-003 [P1] T002 printed eight paths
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
- [x] CHK-021 [P0] T006's count prints `5 5`
- [x] CHK-022 [P1] The five K5 counts equal the K4 row count
- [x] CHK-023 [P1] T010 prints at least `1` for each source
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:fix-completeness -->
## FIX ADDENDUM: FIX COMPLETENESS

N/A: this phase fixes no finding.
<!-- /ANCHOR:fix-completeness -->

---

<!-- ANCHOR:security -->
## Security

- [x] CHK-030 [P0] No key or token under `research/` or `design/`: `rg -c 'sk-[A-Za-z0-9]{20,}|API_KEY=' $C` prints nothing Over `$R` and `$D` it prints nothing. Over `$C` its only hit is this line's own pattern.
- [x] CHK-031 [P1] No row copies Anthropic branding or wording, read by hand
<!-- /ANCHOR:security -->

---

<!-- ANCHOR:docs -->
## Documentation

- [x] CHK-040 [P1] `spec.md`, `plan.md`, `tasks.md` and `acceptance-criteria.md` name the same model: `rg -c 'claude-fable-5-2' $C/spec.md $C/plan.md $C/tasks.md $C/acceptance-criteria.md` prints a count for each file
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
| P0 Items | 6 | 0/6 |
| P1 Items | 9 | 0/9 |
| P2 Items | 0 | 0/0 |

**Verification Date**: 2026-11-29
<!-- /ANCHOR:summary -->

---
