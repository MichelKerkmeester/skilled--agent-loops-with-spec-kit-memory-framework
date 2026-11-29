---
title: "Tasks: Phase 16.2: workflow-triggers-and-authoring"
description: "Task Format: T### [P?] Description (file path). Verify: the command prints the expected output"
trigger_phrases:
  - "workflow triggers and authoring tasks"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: tasks-core | v2.4 -->
# Tasks: Phase 16.2: workflow-triggers-and-authoring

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

Every command runs from the repository root. Export the three variables once: `P=specs/system-skilled-bots/003-openbot-parity-build; R=$P/016-improvement-research/002-workflow-triggers-and-authoring/research; C=$P/016-improvement-research/002-workflow-triggers-and-authoring`. `P` is the build parent, `R` is this phase's research folder and `C` is this phase's folder.
<!-- /ANCHOR:notation -->

---

<!-- ANCHOR:phase-1 -->
## Phase 1: Setup

- [ ] T001 Confirm phase 015 has merged into `system-skilled-bots` (`$P/015-deep-review/review/deep-review-findings-registry.json`). Verify: `node -e "const s=require('./specs/system-skilled-bots/003-openbot-parity-build/015-deep-review/review/deep-review-findings-registry.json').findingsBySeverity;console.log(s.P0,s.P1)"` prints `0 0`, and `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh specs/system-skilled-bots/003-openbot-parity-build/015-deep-review --strict` prints `RESULT: PASSED`. If either fails, stop: the run does not start.
- [ ] T002 Probe the Fable dispatch (`plan.md` section 3). Verify: from the Claude Code session that will start the run, `claude -p --model claude-fable-5-2 --effort medium "Reply with OK" </dev/null 2>&1` prints `OK`, and `implementation-summary.md` records the reply, the model and the effort under `### Probes`. If the CLI answers `unrecognized_model` or does not return, stop: the run does not start.
- [ ] T003 [P] Confirm the runtime and the OpenBot source are readable (`.skilled/bin/bots.cjs`, `.skilled/skills/system-skilled-bots/runtime/lib`, `.skilled/skills/system-skilled-bots/assets/bot-template.txt`, `.skilled/skills/system-skilled-bots/mode-registry.json`, `specs/system-skilled-bots/context/OpenBot-main/`). Verify: `ls .skilled/bin/bots.cjs .skilled/skills/system-skilled-bots/assets/bot-template.txt .skilled/skills/system-skilled-bots/mode-registry.json specs/system-skilled-bots/context/OpenBot-main/docs/how-openbot-works.md` prints four paths and exits 0, and `ls -d .skilled/skills/system-skilled-bots/runtime/lib` exits 0.
- [ ] T004 [P] Confirm the run starts fresh in a flat `research/` folder (`$R`). Verify: `ls $R` exits 1, and `node -e "const {resolveArtifactRoot}=require('./.skilled/skills/system-spec-kit/shared/review-research-paths.cjs');console.log(resolveArtifactRoot('$C','research').artifactDir.endsWith('002-workflow-triggers-and-authoring/research'))"` prints `true`.
- [ ] T005 [P] Vibe preflight (`.vibe/config.toml`). Verify: `command -v vibe` exits 0, `vibe --version </dev/null` prints `vibe 3.1.2`, `/usr/bin/security find-generic-password -s ai.mistral.vibe -a MISTRAL_API_KEY >/dev/null` exits 0 and `rg -A1 '^alias = "deepseek-flash"$' .vibe/config.toml` prints `thinking = "max"`. If one fails, run the Vibe group on the fallback route from the start, as `plan.md` section 7 step 4 says, and record it under `### Lineage fallbacks`.
- [ ] T006 Rerun the dry run (`plan.md` section 3, Dry-run preview). Verify: the command with `--dry-run` appended prints a preview whose `topic_digest` is `2dbb288bac8c8514a908a3a419efc2670bb91e54891f0ae4cc0b2dda87d226d8`, whose `fable` lineage runs `claude-fable-5-2` at `medium` with `bypassPermissions`, and whose `aggregate_budget.upper_bound.per_lineage` entries read `base_cost_units` 5 for `fable` and 15 for `vibe`, and `git status --porcelain` reads the same before and after.
<!-- /ANCHOR:phase-1 -->

---

<!-- ANCHOR:phase-2 -->
## Phase 2: Run

- [ ] T007 Run the one command in `plan.md` section 3 from the repository root (`$R/`). Verify: `node -e "const c=require('./$R/deep-research-config.json');console.log(c.stopPolicy,c.antiConvergence.depthMode,c.fanout.executors.map(e=>[e.label,e.kind,e.model,e.reasoningEffort||'-',e.iterations].join(' ')).join(', '))"` prints `max-iterations expansive vibe cli-mistral-vibe deepseek-flash - 15, fable cli-claude-code claude-fable-5-2 medium 5`, or after the fallback in `plan.md` section 7 the same line with `pi-fallback cli-pi deepseek-v4.1-flash-1017 max 15` in place of the `vibe` entry, and `node -e "const fs=require('fs'),d='$R/';const r=require('./'+d+'findings-registry.json'),f=require('./'+d+'lineages/fable/findings-registry.json');const n=fs.readdirSync(d+'lineages').reduce((s,l)=>s+fs.readdirSync(d+'lineages/'+l+'/iterations').filter(x=>/^iteration-[0-9]{3}[.]md$/.test(x)).length,0);console.log(r.metrics.iterationsCompleted,f.metrics.iterationsCompleted,n)"` prints `20 5 20`. Under `## How It Was Delivered` in `implementation-summary.md`, add a `### Dispatches` table with the header `| Lineage | Executor | Model | Effort | Iterations | Outcome |` and one row per folder under `$R/lineages/`, its executor, model and effort read from that folder's `invocation-metadata.json` `effectiveConfig`, the Vibe lineage's effort written as `max` because its roster row fixes it, its iterations from that folder's `findings-registry.json` and its outcome from `$R/orchestration-summary.json`. Then verify: `rg -c '^\| fable \| cli-claude-code \| claude-fable-5-2 \| medium \| 5 \|' $C/implementation-summary.md` prints `1`, and `rg -c -e '^\| vibe \| cli-mistral-vibe \| deepseek-flash \| max \| 15 \|' -e '^\| pi-fallback \| cli-pi \| deepseek-v4.1-flash-1017 \| max \| 15 \|' $C/implementation-summary.md` prints `1`. When a lineage failed or ended short, follow `plan.md` section 7 and run this verify again.
<!-- /ANCHOR:phase-2 -->

---

<!-- ANCHOR:phase-3 -->
## Phase 3: Synthesis and Close

- [ ] T008 Check the ranked table (`$R/research.md`). Verify: `rg -c '^\| ID \| Opportunity \| Area \| Value \| Cost \| Evidence \| Plan seed \|$' $R/research.md` prints `1`, and `rg -c '^\| WF-[0-9]{2} \|([^|]*[^| ][^|]*\|){6}$' $R/research.md` prints the same number of at least `1` as `rg -c '^\| WF-[0-9]{2} \|' $R/research.md`.
- [ ] T009 Check each row's value, cost and evidence (`$R/research.md`). Verify: `rg -c '^\| WF-[0-9]{2} \|([^|]+\|){2} [HML][a-z]+ \| [SML] \|' $R/research.md` and `rg -c -e '^\| WF-[0-9]{2} \|([^|]+\|){4}[^|]*SOURCE: [^|]+:[0-9]' -e '^\| WF-[0-9]{2} \|([^|]+\|){4}[^|]*https?://' $R/research.md` each print the row count.
- [ ] T010 [P] Check the three sources are cited (`$R/research.md`). Verify: `rg -c -e '[.]skilled/bin/bots[.]cjs' -e 'system-skilled-bots/runtime/lib/' $R/research.md`, `rg -c 'context/OpenBot-main/' $R/research.md` and `rg -c 'https?://' $R/research.md` each print at least `1`.
- [ ] T011 [P] Check the seven areas the topic names are covered (`$R/research.md`). Verify: `for t in webhook polling signature replay 'bots:author' recipe 'doctor:bots' advisor; do rg -c -i -- "$t" $R/research.md; done` prints eight counts of at least `1`.
- [ ] T012 [P] Check no row reopens the frozen decisions D1 to D6 or lets a bot drive another bot (`$R/research.md`). Verify: `rg -c --include-zero -i '^\| WF-[0-9]{2} \|.*(desktop app|skip list|browser computer)' $R/research.md` prints `0`, and `rg -c --include-zero -i '^\| WF-[0-9]{2} \|.*(starts? another bot|queues? another bot|schedules? another bot|answers? another bot|bot-to-bot)' $R/research.md` prints `0`. Whether a row lets one bot drive another is also read by hand at the close.
- [ ] T013 [P] Check the research wrote nothing outside this folder (`$R/`). Verify: `ls $R/research.md` exits 0, and `git status --porcelain | rg -c --include-zero -v -e '^.. specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/002-workflow-triggers-and-authoring/' -e '^.. specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/00[12]-[^/]+/' -e '^.. specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/(graph-metadata|description)[.]json$' -e '^.. specs/system-skilled-bots/003-openbot-parity-build/(graph-metadata|description)[.]json$'` prints `0`. The sibling research child may run at the same time, so its folder is allowed too.
- [ ] T014 Close the phase (`acceptance-criteria.md`, `implementation-summary.md`, `tasks.md`). Mark each acceptance row `Met` with its evidence, name the top three workflow opportunities by id in `implementation-summary.md` and tick each task whose verify passed. Verify: `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $C --strict` prints `RESULT: PASSED`, and `rg -c '\| Unmet \|' $C/acceptance-criteria.md` prints nothing.
<!-- /ANCHOR:phase-3 -->

---

<!-- ANCHOR:completion -->
## Completion Criteria

- [ ] All tasks marked `[x]`
- [ ] No `[B]` blocked tasks remaining
- [ ] Manual verification passed
- [ ] `$R/research.md` holds the ranked table and the merged registry records twenty iterations
<!-- /ANCHOR:completion -->

---

<!-- ANCHOR:cross-refs -->
## Cross-References

- **Specification**: See `spec.md`
- **Plan**: See `plan.md`
- **Acceptance**: See `acceptance-criteria.md`
- **Parent phase**: `../spec.md` and `../goal.md`
- **Parent decision**: Q035 and Q038 in `../../decision-record.md`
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
- [ ] CHK-002 [P0] `plan.md` section 3 holds the one run command: `rg -c -- '--depth-mode=expansive --stop-policy=max-iterations' $C/plan.md` prints `1`
- [ ] CHK-003 [P1] T002's Fable probe returned `OK` and T005's Vibe preflight passed
<!-- /ANCHOR:pre-impl -->

---

<!-- ANCHOR:code-quality -->
## Code Quality

- [ ] CHK-010 [P0] The phase writes no code and nothing outside this folder: T013 prints `0`
- [ ] CHK-011 [P1] Every `[SOURCE: path:line]` tag in `research/` resolves, because the `SOURCE_TAGS` rule passes in T014's validation
<!-- /ANCHOR:code-quality -->

---

<!-- ANCHOR:testing -->
## Testing Checklist

- [ ] CHK-020 [P0] Every row in `acceptance-criteria.md` reads `Met`
- [ ] CHK-021 [P0] T007's count prints `20 5 20`
- [ ] CHK-022 [P1] T008 and T009 print equal row counts
- [ ] CHK-023 [P1] T010 prints at least `1` for each source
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
- [ ] CHK-031 [P1] Every web claim in `research.md` carries its URL, per T009 and T010
<!-- /ANCHOR:security -->

---

<!-- ANCHOR:docs -->
## Documentation

- [ ] CHK-040 [P1] `spec.md`, `plan.md`, `tasks.md` and `acceptance-criteria.md` name the same Fable model: `rg -c 'claude-fable-5-2' $C/spec.md $C/plan.md $C/tasks.md $C/acceptance-criteria.md` prints a count for each file
- [ ] CHK-041 [P1] `implementation-summary.md` names the top three workflow opportunities by id
<!-- /ANCHOR:docs -->

---

<!-- ANCHOR:file-org -->
## File Organization

- [ ] CHK-050 [P1] The run writes only inside `$C/` apart from generated metadata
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
