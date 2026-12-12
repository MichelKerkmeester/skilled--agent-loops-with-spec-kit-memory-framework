[0m
> build · deepseek-v4.1-flash
I'll start by reading the files under review and the contract documents.
[0m→ [0mRead .skilled/skills/system-deep-loop/deep-loop/SKILL.md 
[0m→ [0mRead .skilled/skills/system-deep-loop/deep-loop/references/loop-contract.md 
[0m→ [0mRead specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/003-runner/spec.md 
> build · deepseek-v4.1-flash
Now let me read the runner implementation and prior review findings.
[0m$ [0mwc -l .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs .skilled/skills/system-deep-loop/deep-loop/scripts/tests/loop.test.cjs; ls specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/006-live-trials/scratch/trials/run-2-review-rotation/findings/
864 .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs
     627 .skilled/skills/system-deep-loop/deep-loop/scripts/tests/loop.test.cjs
    1491 total
1-command.fix.log
1-command.fix.md
1-command.md
1-command.md.raw
1-packet-docs.md.raw
1-runner.fix.log
1-runner.fix.md
1-runner.md
1-runner.md.raw
[0m✱ [0mGlob ".skilled/skills/system-deep-loop/deep-loop/**/*" [90m0 matches[0m
> build · deepseek-v4.1-flash
[0m→ [0mRead .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs 
> build · deepseek-v4.1-flash
[0m→ [0mRead .skilled/skills/system-deep-loop/deep-loop/scripts/tests/loop.test.cjs 
[0m$ [0mcd specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/006-live-trials/scratch/trials/run-2-review-rotation/findings && for f in *.md; do echo "===== $f"; cat "$f"; done
===== 1-command.fix.md
# Command Review Fix Outcomes

## P0: Rotation finding counts

Confirmed and fixed. `loop.cjs record` writes `findings: null` unless a finding count flag is passed, and rotation status uses those counts. The workflow now supplies `--p0`, `--p1` and `--fixed` on every record, with absent counts set to zero. A regression test checks that the workflow command includes all three flags.

## P1: Repaired command metadata

Confirmed and fixed. `loop.cjs record` refuses `repaired` without `--old-cmd`, `--reason` and `--new-cmd`. The workflow now appends quoted values for repaired records and omits those arguments for other statuses.

## P1: Repeat areas with spaces

Confirmed and fixed. The record parser expects the area value as one argument, so an unquoted multiword area is split. The workflow now quotes `{item.area}` when it adds `--area`.

## Verification

- `node --test .skilled/skills/system-deep-loop/deep-loop/scripts/tests/`: 43 passed, 0 failed.
- YAML parse with PyYAML: passed.
===== 1-command.md
[0m
> build · deepseek-v4.1-flash
I'll start by reading the files under review and the contract they implement.
[0m→ [0mRead .skilled/commands/deep/loop.md 
[0m→ [0mRead .skilled/commands/deep/assets/deep-loop.yaml 
[0m→ [0mRead .skilled/skills/system-deep-loop/deep-loop/references/loop-contract.md 
> build · deepseek-v4.1-flash
[0m→ [0mRead specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/003-runner/spec.md 
[0m✱ [0mGlob "specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/006-live-trials/scratch/trials/run-2-review-rotation/findings/**" [90m5 matches[0m
> build · deepseek-v4.1-flash
[0m→ [0mRead specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/006-live-trials/scratch/trials/run-2-review-rotation/findings/1-runner.md 
[0m→ [0mRead specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/006-live-trials/scratch/trials/run-2-review-rotation/findings/1-command.md.raw 
> build · deepseek-v4.1-flash
[0m→ [0mRead .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs 
> build · deepseek-v4.1-flash
[0m✱ [0mGrep "on_rejection|CANCELLED|execution_mode|branch_on" [90min .skilled/commands · 100 matches[0m
[0m$ [0mls .skilled/commands/deep .skilled/commands/deep/assets
.skilled/commands/deep:
assets
loop.md
research.md
review.md

.skilled/commands/deep/assets:
compiled
deep-loop.yaml
deep-research-presentation.txt
deep-research.yaml
deep-review-presentation.txt
deep-review.yaml
legacy
> build · deepseek-v4.1-flash
[0m→ [0mRead .skilled/commands/deep/assets/deep-review.yaml 
[0m→ [0mRead .skilled/commands/deep/review.md 
> build · deepseek-v4.1-flash
[0m→ [0mRead .skilled/skills/system-deep-loop/deep-loop/SKILL.md 
[0m$ [0mfind specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode -path '*findings*' -type f | sort; echo ---; ls specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/006-live-trials/scratch/trials/run-2-review-rotation/
specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/001-research/research/deep-research-findings-registry.json
specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/001-research/research/findings-registry.json
specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/001-research/research/lineages/a-opencode-go/findings-registry.json
specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/001-research/research/lineages/b-vibe/findings-registry.json
specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/006-live-trials/scratch/trials/run-2-review-rotation/findings/1-command.md.raw
specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/006-live-trials/scratch/trials/run-2-review-rotation/findings/1-runner.fix.log
specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/006-live-trials/scratch/trials/run-2-review-rotation/findings/1-runner.fix.md
specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/006-live-trials/scratch/trials/run-2-review-rotation/findings/1-runner.md
specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/006-live-trials/scratch/trials/run-2-review-rotation/findings/1-runner.md.raw
---
findings
goal.md
loop-state.jsonl
loop.md
run-log.md
> build · deepseek-v4.1-flash
[0m→ [0mRead specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/006-live-trials/scratch/trials/run-2-review-rotation/run-log.md 
[0m→ [0mRead specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/006-live-trials/scratch/trials/run-2-review-rotation/findings/1-runner.fix.md 
[0m→ [0mRead specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/006-live-trials/scratch/trials/run-2-review-rotation/findings/1-runner.fix.log 
> build · deepseek-v4.1-flash
[0m→ [0mRead .skilled/skills/system-deep-loop/deep-loop/ROUTER.md 
[0m$ [0mgit log --oneline -5 -- .skilled/commands/deep/loop.md .skilled/commands/deep/assets/deep-loop.yaml; git status --short -- .skilled/commands/deep/loop.md .skilled/commands/deep/assets/deep-loop.yaml; git diff HEAD --stat -- .skilled/commands/deep/ | head
?? .skilled/commands/deep/assets/deep-loop.yaml
?? .skilled/commands/deep/loop.md
> build · deepseek-v4.1-flash
[0m✱ [0mGrep "after_all_ready|phase_prepare|applies_to:\s*auto|on_exit_0" [90min .skilled · 7 matches[0m
[0m$ [0mrg -n "deep-loop\.yaml|deep-loop.yaml" --glob '!**/node_modules/**' --glob '!*.raw' --glob '!*.log' . | head -30
./specs/system-deep-loop/loop-architecture/003-deprecate-improvement-modes/001-removal-research/001-model-benchmark-inventory/research/resource-map.md:64:| .skilled/commands/doctor/assets/doctor-deep-loop.yaml | Cited | OK | Citations=1; Iterations=1 |
./specs/system-deep-loop/loop-architecture/003-deprecate-improvement-modes/001-removal-research/001-model-benchmark-inventory/research/lineages/deepseek/resource-map.md:64:| .skilled/commands/doctor/assets/doctor-deep-loop.yaml | Cited | OK | Citations=1; Iterations=1 |
./specs/system-deep-loop/loop-architecture/003-deprecate-improvement-modes/001-removal-research/001-model-benchmark-inventory/research/lineages/deepseek/events/iteration-010.json:1:{"type":"iteration","iteration":10,"run":10,"runId":"fanout-deepseek-1791657286793-xs8psf","sessionId":"fanout-deepseek-1791657286793-xs8psf","lineageId":"fanout-deepseek-1791657286793-xs8psf","mode":"research","target_agent":"deep-research","agent_definition_loaded":true,"resolved_route":"Resolved route: mode=research target_agent=deep-research","newInfoRatio":0.85,"status":"complete","focus":"Validators and doctor checks, hub playbook/feature-catalog residual pages, corpus-manifest capture, strict dual-mode gap sweep with residual reconciliation","findingsCount":10,"noveltyJustification":"7 of 10 findings are new (BARTER.md, compiled dist, sandboxes, hub playbook/catalog pages, corpus lines); 3 consolidate prior surface checks.","keyQuestions":["Which deep-loop hub registries and metadata files reference the model-benchmark mode, and how is each reference classified (DELETE vs EDIT)?","Which .skilled/commands/deep surfaces and deep-improvement packet files implement the model-benchmark mode?","How is model-benchmark wired into system-skill-advisor and sk-doc surfaces (projections, aliases, drift guards, sk-create-benchmark)?","Which runtime mirrors (.claude .opencode .codex .cursor .pi .devin .hermes) and repo-level surfaces (hooks, bin/, scripts, READMEs, changelogs, env examples) reference the mode, and is each a symlink, a generated copy, or a hand-written file?","Which indirect wiring (compiled contracts, generated mirrors, drift guards, tests, fixtures, validators, doctor checks) covers the mode's surfaces, and does anything outside the repository consume the mode?"],"answeredQuestions":[],"ruledOut":["Doctor or validator edits (no mode references)","Hand-editing compiled dist or sandbox artifacts","Escalating cite-drift-redirects.json (spec-tree history)"],"edgeCase":"contradictory-evidence","toolsUsed":["Bash"],"sourcesQueried":[".skilled/commands/doctor/assets/doctor-deep-loop.yaml",".skilled/skills/system-deep-loop/manual-testing-playbook/manual-testing-playbook.md",".skilled/skills/system-deep-loop/feature-catalog/feature-catalog.md",".skilled/skills/system-spec-kit/runtime/cli/retrieval/fixtures/corpus-manifest.json","BARTER.md",".skilled/skills/system-skill-advisor/runtime/dist/runtime/lib/scorer/explicit.js",".skilled/bin/tests/.sandboxes/"],"timestamp":"2026-10-10T19:02:08Z","durationMs":182000}
./specs/system-deep-loop/loop-architecture/003-deprecate-improvement-modes/001-removal-research/001-model-benchmark-inventory/research/lineages/deepseek/iterations/iteration-010.md:15:1. Doctor commands carry no model-benchmark reference (sweep of `.skilled/commands/doctor/**` clean); `doctor-deep-loop.yaml` validates loops generically. **No edit** — but doctor runs after the deletion are part of the verification plan [SOURCE: .skilled/commands/doctor/assets/doctor-deep-loop.yaml]
./specs/system-deep-loop/loop-architecture/003-deprecate-improvement-modes/001-removal-research/001-model-benchmark-inventory/research/lineages/deepseek/iterations/iteration-010.md:45:- .skilled/commands/doctor/assets/doctor-deep-loop.yaml
./specs/system-deep-loop/loop-architecture/003-deprecate-improvement-modes/001-removal-research/001-model-benchmark-inventory/research/lineages/deepseek/logs/fanout-lineage.out:13:{"type":"tool_use","timestamp":1791657337336,"sessionID":"ses_ed8e74cf1ffePOKstMD2z8jRCa","part":{"type":"tool","tool":"bash","callID":"call_01_BerBjks5XPHBAopU6pOX2535","state":{"status":"completed","input":{"command":"find .skilled -name \"*.yaml\" -path \"*deep*\" 2>/dev/null; echo \"---\"; grep -rl \"phase_init\" .skilled/skills/system-deep-loop/ --include=\"*.yaml\" --include=\"*.yml\" 2>/dev/null | head; echo \"---\"; find .skilled/skills/system-deep-loop -maxdepth 4 -type d | head -40"},"output":".skilled/commands/doctor/assets/doctor-deep-loop.yaml\n.skilled/commands/deep/assets/deep-ai-council-confirm.yaml\n.skilled/commands/deep/assets/deep-review-confirm.yaml\n.skilled/commands/deep/assets/deep-ai-council-auto.yaml\n.skilled/commands/deep/assets/deep-agent-improvement-auto.yaml\n.skilled/commands/deep/assets/deep-research-auto.yaml\n.skilled/commands/deep/assets/deep-agent-improvement-confirm.yaml\n.skilled/commands/deep/assets/deep-review-auto.yaml\n.skilled/commands/deep/assets/deep-research-confirm.yaml\n.skilled/commands/deep/assets/deep-model-benchmark-auto.yaml\n.skilled/commands/deep/assets/deep-model-benchmark-confirm.yaml\n.skilled/skills/system-deep-loop/deep-review/assets/review-mode-contract.yaml\n---\n---\n.skilled/skills/system-deep-loop\n.skilled/skills/system-deep-loop/benchmark\n.skilled/skills/system-deep-loop/benchmark/reports\n.skilled/skills/system-deep-loop/benchmark/reports/baseline\n.skilled/skills/system-deep-loop/benchmark/reports/compiled-routing\n.skilled/skills/system-deep-loop/benchmark/reports/compiled-routing/2026-07-21--verify--luna-high\n.skilled/skills/system-deep-loop/benchmark/reports/compiled-routing/2026-07-21--playbook-verify--sonnet\n.skilled/skills/system-deep-loop/benchmark/reports/compiled-routing/2026-07-21--real--luna-high\n.skilled/skills/system-deep-loop/feature-catalog\n.skilled/skills/system-deep-loop/feature-catalog/fanout-write-containment\n.skilled/skills/system-deep-loop/feature-catalog/deep-loop-mode-classification\n.skilled/skills/system-deep-loop/feature-catalog/compiled-routing-and-legacy-fallback\n.skilled/skills/system-deep-loop/changelog\n.skilled/skills/system-deep-loop/node_modules\n.skilled/skills/system-deep-loop/node_modules/@spec-kit\n.skilled/skills/system-deep-loop/node_modules/.vite\n.skilled/skills/system-deep-loop/node_modules/.vite/vitest\n.skilled/skills/system-deep-loop/node_modules/.vite/vitest/da39a3ee5e6b4b0d3255bfef95601890afd80709\n.skilled/skills/system-deep-loop/deep-research\n.skilled/skills/system-deep-loop/deep-research/feature-catalog\n.skilled/skills/system-deep-loop/deep-research/feature-catalog/research-output\n.skilled/skills/system-deep-loop/deep-research/feature-catalog/loop-lifecycle\n.skilled/skills/system-deep-loop/deep-research/feature-catalog/convergence\n.skilled/skills/system-deep-loop/deep-research/feature-catalog/state-management\n.skilled/skills/system-deep-loop/deep-research/changelog\n.skilled/skills/system-deep-loop/deep-research/references\n.skilled/skills/system-deep-loop/deep-research/references/protocol\n.skilled/skills/system-deep-loop/deep-research/references/state\n.skilled/skills/system-deep-loop/deep-research/references/convergence\n.skilled/skills/system-deep-loop/deep-research/references/guides\n.skilled/skills/system-deep-loop/deep-research/manual-testing-playbook\n.skilled/skills/system-deep-loop/deep-research/manual-testing-playbook/convergence-and-recovery\n.skilled/skills/system-deep-loop/deep-research/manual-testing-playbook/fanout\n.skilled/skills/system-deep-loop/deep-research/manual-testing-playbook/synthesis-save-and-guardrails\n.skilled/skills/system-deep-loop/deep-research/manual-testing-playbook/entry-points-and-modes\n.skilled/skills/system-deep-loop/deep-research/manual-testing-playbook/pause-resume-and-fault-tolerance\n.skilled/skills/system-deep-loop/deep-research/manual-testing-playbook/command-flow-stress-tests\n.skilled/skills/system-deep-loop/deep-research/manual-testing-playbook/iteration-execution-and-state-discipline\n.skilled/skills/system-deep-loop/deep-research/manual-testing-playbook/intra-routing-recall\n.skilled/skills/system-deep-loop/deep-research/manual-testing-playbook/initialization-and-state-setup\n","metadata":{"output":".skilled/commands/doctor/assets/doctor-deep-loop.yaml\n.skilled/commands/deep/assets/deep-ai-council-confirm.yaml\n.skilled/commands/deep/assets/deep-review-confirm.yaml\n.skilled/commands/deep/assets/deep-ai-council-auto.yaml\n.skilled/commands/deep/assets/deep-agent-improvement-auto.yaml\n.skilled/commands/deep/assets/deep-research-auto.yaml\n.skilled/commands/deep/assets/deep-agent-improvement-confirm.yaml\n.skilled/commands/deep/assets/deep-review-auto.yaml\n.skilled/commands/deep/assets/deep-research-confirm.yaml\n.skilled/commands/deep/assets/deep-model-benchmark-auto.yaml\n.skilled/commands/deep/assets/deep-model-benchmark-confirm.yaml\n.skilled/skills/system-deep-loop/deep-review/assets/review-mode-contract.yaml\n---\n---\n.skilled/skills/system-deep-loop\n.skilled/skills/system-deep-loop/benchmark\n.skilled/skills/system-deep-loop/benchmark/reports\n.skilled/skills/system-deep-loop/benchmark/reports/baseline\n.skilled/skills/system-deep-loop/benchmark/reports/compiled-routing\n.skilled/skills/system-deep-loop/benchmark/reports/compiled-routing/2026-07-21--verify--luna-high\n.skilled/skills/system-deep-loop/benchmark/reports/compiled-routing/2026-07-21--playbook-verify--sonnet\n.skilled/skills/system-deep-loop/benchmark/reports/compiled-routing/2026-07-21--real--luna-high\n.skilled/skills/system-deep-loop/feature-catalog\n.skilled/skills/system-deep-loop/feature-catalog/fanout-write-containment\n.skilled/skills/system-deep-loop/feature-catalog/deep-loop-mode-classification\n.skilled/skills/system-deep-loop/feature-catalog/compiled-routing-and-legacy-fallback\n.skilled/skills/system-deep-loop/changelog\n.skilled/skills/system-deep-loop/node_modules\n.skilled/skills/system-deep-loop/node_modules/@spec-kit\n.skilled/skills/system-deep-loop/node_modules/.vite\n.skilled/skills/system-deep-loop/node_modules/.vite/vitest\n.skilled/skills/system-deep-loop/node_modules/.vite/vitest/da39a3ee5e6b4b0d3255bfef95601890afd80709\n.skilled/skills/system-deep-loop/deep-research\n.skilled/skills/system-deep-loop/deep-research/feature-catalog\n.skilled/skills/system-deep-loop/deep-research/feature-catalog/research-output\n.skilled/skills/system-deep-loop/deep-research/feature-catalog/loop-lifecycle\n.skilled/skills/system-deep-loop/deep-research/feature-catalog/convergence\n.skilled/skills/system-deep-loop/deep-research/feature-catalog/state-management\n.skilled/skills/system-deep-loop/deep-research/changelog\n.skilled/skills/system-deep-loop/deep-research/references\n.skilled/skills/system-deep-loop/deep-research/references/protocol\n.skilled/skills/system-deep-loop/deep-research/references/state\n.skilled/skills/system-deep-loop/deep-research/references/convergence\n.skilled/skills/system-deep-loop/deep-research/references/guides\n.skilled/skills/system-deep-loop/deep-research/manual-testing-playbook\n.skilled/skills/system-deep-loop/deep-research/manual-testing-playbook/convergence-and-recovery\n.skilled/skills/system-deep-loop/deep-research/manual-testing-playbook/fanout\n.skilled/skills/system-deep-loop/deep-research/manual-testing-playbook/synthesis-save-and-guardrails\n.skilled/skills/system-deep-loop/deep-research/manual-testing-playbook/entry-points-and-modes\n.skilled/skills/system-deep-loop/deep-research/manual-testing-playbook/pause-resume-and-fault-tolerance\n.skilled/skills/system-deep-loop/deep-research/manual-testing-playbook/command-flow-stress-tests\n.skilled/skills/system-deep-loop/deep-research/manual-testing-playbook/iteration-execution-and-state-discipline\n.skilled/skills/system-deep-loop/deep-research/manual-testing-playbook/intra-routing-recall\n.skilled/skills/system-deep-loop/deep-research/manual-testing-playbook/initialization-and-state-setup\n","exit":0,"truncated":false},"title":"find .skilled -name \"*.yaml\" -path \"*deep*\" 2>/dev/null; echo \"---\"; grep -rl \"phase_init\" .skilled/skills/system-deep-loop/ --include=\"*.yaml\" --include=\"*.yml\" 2>/dev/null | head; echo \"---\"; find .skilled/skills/system-deep-loop -maxdepth 4 -type d | head -40","time":{"start":1791657334764,"end":1791657337334}},"id":"prt_1271956c70014stsiK0e8nKjuz","sessionID":"ses_ed8e74cf1ffePOKstMD2z8jRCa","messageID":"msg_127194021001fpLxld38EAiurt"}}

[lines 91-3062 of 3408 cut (277 KB); full output saved to /Users/michelkerkmeester/.local/share/opencode/shell/4c10847297631c3af43d766cf1908920fe00c449/sh_261b08402001uYcYDOCaywqz8v.out]

exit=0
== specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/006-live-trials/scratch/trials/bots-005-graph
{"ok":true,"shape":"graph","cap":3,"items":[{"id":"t001","after":[],"executor":"Fable 5.2 medium planner","mutates":true,"evidenceBar":"The research plan contains 20 question headings.","verify":"rg -c '^### Q[0-9]+' $P/scratch/research-plan.md prints 20."},{"id":"t002","after":["t001"],"executor":"fanout-run.cjs","mutates":false,"evidenceBar":"Preview status is preview and names three lineages.","verify":"fanout-run.cjs --preview prints \"status\":\"preview\" with three lineages."},{"id":"t003","after":["t002"],"executor":"frontier-admit.cjs","mutates":true,"evidenceBar":"Six frontier ids, F-1-001 through F-1-006, are admitted.","verify":"frontier-admit.cjs seed prints six admitted ids, F-1-001 to F-1-006."},{"id":"t004","after":["t003"],"executor":"fanout-run.cjs with the three /deep:research lineages","mutates":true,"evidenceBar":"Exactly 30 iteration files exist across the lineages.","verify":"ls $R/lineages/*/iterations/iteration-*.md | wc -l prints 30."},{"id":"t005","after":["t004"],"executor":"fanout-merge.cjs","mutates":true,"evidenceBar":"The research lineage registries merge successfully.","verify":"fanout-merge.cjs --loop-type research exits 0."},{"id":"t006","after":["t005"],"executor":"Orchestrator","mutates":true,"evidenceBar":"The synthesis has its expected section headings.","verify":"rg -n '^## ' $R/research.md lists the synthesis sections."},{"id":"t007","after":["t006"],"executor":"Orchestrator","mutates":false,"evidenceBar":"Every top-tier recommendation names the file the orchestrator opened.","verify":"Each top-tier item names the file the orchestrator opened."},{"id":"t008","after":["t007"],"executor":"Orchestrator","mutates":false,"evidenceBar":"Strict packet validation prints RESULT: PASSED.","verify":"validate.sh $P --strict prints RESULT: PASSED."}],"repeat":null}
exit=0
> build · deepseek-v4.1-flash
[0m$ [0mnode .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs next --packet specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/006-live-trials/scratch/trials/bots-004-rotation; echo "exit=$?"; node .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs status --packet specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/006-live-trials/scratch/trials/bots-004-rotation; echo "exit=$?"
{"round":1,"ready":[{"id":"review-area","area":"runtime logic and CLI commands","mutates":true,"executor":"fanout-run.cjs with cli-pi DeepSeek V4.1 Flash max, cli-pi GLM 5.3 Flash max, cli-codex Luna xhigh fast and cli-devin SWE-2 max","evidence_bar":"The cycle report records ranked P0/P1/P2 findings and each confirmed finding has code-read or failing-test evidence.","verify":"Review state is under review/cycle-NN; the orchestrator confirms each finding by reading code or running a failing test."}],"stop":"continue"}
exit=0
{"shape":"rotation","cap":3,"round":1,"items_done":0,"items_total":10,"stop":"continue","reason":"work remains"}
exit=0
> build · deepseek-v4.1-flash
[0m$ [0mcd /Users/michelkerkmeester/worktrees/public/673-dynamic-loop-mode && node - <<'NODE'
const cp = require('node:child_process');
const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const SCRIPT = '.skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs';
const d = fs.mkdtempSync(path.join(os.tmpdir(), 'probe-count-'));
fs.writeFileSync(path.join(d,'goal.md'), ['### Decisions','','| ID | Decision |','|---|---|','| D1 | Loop: rotation. Cap: 3 rotations. No-progress exit: stop and report no progress. |',''].join('\n'));
fs.writeFileSync(path.join(d,'loop.md'), ['| id | after | executor | mutates | evidence bar | verify |','|---|---|---|---|---|---|','| a | | x | no | b | c |','| b | a | x | no | b | c |','','repeat: a, b over s, t',''].join('\n'));
cp.execFileSync('git',['init','-q'],{cwd:d});
function rec(item, area, extra=[]) { const r = cp.spawnSync(process.execPath,[SCRIPT,'record','--packet',d,'--item',item,'--status','verified','--area',area,'--verify-cmd','c','--exit','0',...extra],{encoding:'utf8'}); if (r.status!==0) console.log('rec fail', r.stdout); }
function run(a){ const r=cp.spawnSync(process.execPath,[SCRIPT,...a],{encoding:'utf8'}); return r.stdout.trim(); }
rec('a','s'); rec('b','s'); rec('a','t'); rec('b','t');
console.log(run(['status','--packet',d]));
console.log(run(['next','--packet',d]));
NODE
{"shape":"rotation","cap":3,"round":2,"items_done":4,"items_total":4,"stop":"done","reason":"the last completed round has no open findings"}
{"round":2,"ready":[],"stop":"done"}
> build · deepseek-v4.1-flash
[0m$ [0mfind specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/006-live-trials -name '*.md' -maxdepth 2 | head; sed -n 1,120p specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/006-live-trials/spec.md 2>/dev/null | head -120
specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/006-live-trials/implementation-summary.md
specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/006-live-trials/goal.md
specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/006-live-trials/tasks.md
specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/006-live-trials/plan.md
specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/006-live-trials/spec.md
---
title: "Feature Specification: Phase 6: live-trials"
description: "Express the three bots loops in the contract and run two real /deep:loop loops to a recorded stop."
trigger_phrases:
  - "dynamic loop live-trials"
  - "phase 6 live-trials"
importance_tier: "normal"
contextType: "implementation"
---
<!-- SPECKIT_TEMPLATE_SOURCE: spec-core | v2.4 -->
# Feature Specification: Phase 6: live-trials

<!-- SPECKIT_LEVEL: 1 -->
---

<!-- ANCHOR:metadata -->
## 1. METADATA

| Field | Value |
|-------|-------|
| **Level** | 1 |
| **Priority** | P1 |
| **Status** | Draft |
| **Created** | 2026-12-10 |
| **Branch** | `worktrees/673-dynamic-loop-mode` |
| **Parent Spec** | ../spec.md |
| **Phase** | 6 of 6 |
| **Predecessor** | 005-docs-playbook |
| **Successor** | None |
| **Handoff Criteria** | Every completion criterion in this phase's `goal.md` is met |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:phase-context -->
## Phase Context

This is **Phase 6** of the dynamic loop mode build. The research in `../001-research/research/research.md` sets its direction.

**Scope Boundary**: Express the three bots loops in the contract and run two real /deep:loop loops to a recorded stop.

**Dependencies**:
- Phases 002 to 005

**Deliverables**:
- Write the bots 004 rotation, the bots 005 build graph and the bots 005-011 open-work loop as contracts and check them
- Walk each through `next` to its first ready set
- Run two real `/deep:loop` loops to a recorded stop
<!-- /ANCHOR:phase-context -->

---

<!-- ANCHOR:problem -->
## 2. PROBLEM & PURPOSE

### Problem Statement
A contract that has only seen synthetic fixtures may not fit real loops, which is the failure the research warned about.

### Purpose
The contract is proven on the three bots loop shapes and on two real runs.
<!-- /ANCHOR:problem -->

<!-- ANCHOR:measured-behavior -->
### Measured Behavior
```text
N/A: no loop has run on the contract before this phase.
```
<!-- /ANCHOR:measured-behavior -->

---

<!-- ANCHOR:scope -->
## 3. SCOPE

### In Scope
- Write the bots 004 rotation, the bots 005 build graph and the bots 005-011 open-work loop as contracts and check them
- Walk each through `next` to its first ready set
- Run two real `/deep:loop` loops to a recorded stop

### Out of Scope
- Changing the bots packets - the contracts are written here as fixtures

### Files to Change

| File Path | Change Type | Description |
|-----------|-------------|-------------|
| `scratch/trials/` | Create | The three expressed contracts and two run logs |
<!-- /ANCHOR:scope -->

---

<!-- ANCHOR:requirements -->
## 4. REQUIREMENTS

### P0 - Blockers (MUST complete)

| ID | Requirement | Acceptance Criteria |
|----|-------------|---------------------|
| REQ-001 | All three bots contracts pass `loop.cjs check` | Each exits 0 |
| REQ-002 | Two real runs end with a status stop other than `continue` | Each run's `loop-state.jsonl` and final status are kept |

### P1 - Required (complete OR user-approved deferral)

| ID | Requirement | Acceptance Criteria |
|----|-------------|---------------------|
| REQ-003 | Any shape that needs a special case is recorded as a contract defect | The summary lists it, or says none |
<!-- /ANCHOR:requirements -->

---

<!-- ANCHOR:success-criteria -->
## 5. SUCCESS CRITERIA

- **SC-001**: Three `loop.cjs check` runs exit 0.
- **SC-002**: Two real loops record a final stop.
<!-- /ANCHOR:success-criteria -->

---

<!-- ANCHOR:risks -->
> build · deepseek-v4.1-flash
[0m$ [0mrg -n "runner|loop\.cjs|defect|finding|rotation|stop" specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/006-live-trials/plan.md | head -40
3:description: "Setup copies the bots loops from the research scratch. Implementation writes the three contracts and runs two real loops. Verification checks each contract and keeps each run's state and stop."
29:Express the three bots loops in the contract and run two real /deep:loop loops to a recorded stop.
44:- [ ] Three `loop.cjs check` runs exit 0.
60:The orchestrator reads the contract through `loop.cjs`, dispatches the named executors itself and records verified results back through `loop.cjs`.
68:Setup copies the bots loops from the research scratch. Implementation writes the three contracts and runs two real loops. Verification checks each contract and keeps each run's state and stop. Follow the ordered tasks in `tasks.md`.
76:Three `loop.cjs check` runs exit 0. Two real loops record a final stop.
> build · deepseek-v4.1-flash
[0m$ [0mcat "specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/006-live-trials/scratch/trials/bots-004-rotation/loop.md" | head -30; echo ===; cat .skilled/skills/system-deep-loop/deep-loop/README.md | sed -n 25,75p
| id | after | executor | mutates | evidence bar | verify |
|---|---|---|---|---|---|
| review-area | | fanout-run.cjs with cli-pi DeepSeek V4.1 Flash max, cli-pi GLM 5.3 Flash max, cli-codex Luna xhigh fast and cli-devin SWE-2 max | yes | The cycle report records ranked P0/P1/P2 findings and each confirmed finding has code-read or failing-test evidence. | Review state is under review/cycle-NN; the orchestrator confirms each finding by reading code or running a failing test. |
| fix-area | review-area | Worker scripts in the overnight state folder and the orchestrator | yes | Each accepted fix has a failing-first test where applicable; the cycle row records fixed and held outcomes, commits and gate results. | suite-lock.sh <runtime> npm test; npm run typecheck; validate-playbook-package.cjs; strict packet validation as recorded in cycles.md. |

repeat: review-area, fix-area over runtime logic and CLI commands, docs and guides against code, slash commands and assets, CLI UX, tests
===
| **Invoke with** | `/deep:loop` |
| **Produces** | A checked `goal.md` Loop row, `loop.md` work table and `loop-state.jsonl` log |
| **Stops on** | `done`, `blocked`, `no_progress` or `capped` |

### What It Does

The `loop` mode builds a bounded work plan in the packet, phase child or goal that owns it. The orchestrator dispatches ready items, verifies outcomes and records each result through `loop.cjs`.

---

## 2. QUICK START

1. Add one `Loop:` row to the `Decisions` table in the owning `goal.md`.
2. Create `loop.md` beside `goal.md` using the six columns in [the loop contract](./references/loop-contract.md).
3. Check the packet:

```bash
node .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs check --packet <packet-dir>
```

4. Repeat `next`, assistant dispatch, verification, `record` and `status` until a stop status is returned.

---

## 3. HOW IT WORKS

| Stage | Action |
| --- | --- |
| **Setup** | Declare a list, rotation or graph shape, cap and no-progress exit. |
| **Check** | Validate the goal decision and loop table before work begins. |
| **Dispatch** | The orchestrator assigns ready items. The script never spawns assistants. |
| **Verify** | Run each item's `verify` command and inspect the evidence. |
| **Record** | Append the actual result with `loop.cjs record`. Verified status requires a command and exit 0. |
| **Status** | Continue on `continue`; stop on `done`, `blocked`, `no_progress` or `capped`. |

The runner returns at most one ready item that mutates files. Read-only ready items may be dispatched together. Keep one mutating writer active per worktree.

### Key Files

| File | Role |
| --- | --- |
| [`SKILL.md`](./SKILL.md) | Mode workflow and operating rules |
| [`ROUTER.md`](./ROUTER.md) | Packet-local resource router |
| [`references/loop-contract.md`](./references/loop-contract.md) | Goal row, table, state and command contract |
| [`scripts/loop.cjs`](./scripts/loop.cjs) | `check`, `next`, `record` and `status` runner |

---

## 4. INTEGRATION & NAVIGATION

### When To Use This Skill
> build · deepseek-v4.1-flash
[0m$ [0mrg -n "defect|finding|P0|P1|runner|rotate" specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/006-live-trials/implementation-summary.md | head -40; wc -l specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/006-live-trials/implementation-summary.md
35:<!-- FILL: Fill the folder name, the completion date and the level. Use the real date. GOOD: `004-rotate-logs-keep`. Completed 2026-10-24. Level 1. WEAK: Folder: TBD. -->
     106 specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/006-live-trials/implementation-summary.md
> build · deepseek-v4.1-flash
[0m$ [0mcd /Users/michelkerkmeester/worktrees/public/673-dynamic-loop-mode && node - <<'NODE'
const loop = require('./.skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs');
const goal = ['### Decisions','','| ID | Decision |','|---|---|','| D1 | Loop: rotation. Cap: at most twenty-one rotations. No-progress exit: stop and report no progress. |',''].join('\n');
const loopMd = ['| id | after | executor | mutates | evidence bar | verify |','|---|---|---|---|---|---|','| a | | x | no | b | c |','','repeat: a over s',''].join('\n');
const r = loop.parseGoal(goal);
console.log(r);
NODE
{ shape: 'rotation', cap: 1, errors: [] }
> build · deepseek-v4.1-flash
[0m$ [0mcat specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/006-live-trials/goal.md | sed -n 35,80p
<!-- ANCHOR:directive -->
## 1. DURABLE DIRECTIVE
<!-- FILL: Write one sentence: what the packet is for, not how. GOOD: Keep only the newest n archives on request. WEAK: Improve the script. -->

**Objective:** Prove the loop contract on the three bots loop shapes and on two real runs that reach a recorded stop.

### Decisions

Frozen choices. Changing one is an amendment.

| ID | Decision |
|----|----------|
| D1 | A shape that needs a special case in the runner counts as a contract defect, not a fixture problem. |

<!-- /ANCHOR:directive -->

---

<!-- ANCHOR:completion -->
## 3. COMPLETION CRITERIA
<!-- FILL: Write one command-checkable criterion per line. GOOD: `--keep 3` leaves 3 archives in `logs/archive` and exits 0. WEAK: The work is done. -->

- [ ] `loop.cjs check` exits 0 for the bots rotation, graph and list contracts.
- [ ] Two real `/deep:loop` runs each end with a status stop other than continue, and their state files are kept.
- [ ] validate.sh --strict on this folder prints RESULT: PASSED.
<!-- /ANCHOR:completion -->

---

<!-- ANCHOR:log -->
## 4. LOG
<!-- FILL: Record each step with its command output. Keep this table current. GOOD: T001 Done. `ls logs/archive | wc -l` printed 3. WEAK: Progress is good. -->

Everything below is VOLATILE. It is not part of the directive, it is not copied
into the objective, and it is expected to grow. Progress, evidence, deviations
and findings belong here.

### Progress

| Item | State | Evidence |
|------|-------|----------|
| Phase work | Pending | Not started |

### Deviations and findings
> build · deepseek-v4.1-flash
[0m$ [0mcd /Users/michelkerkmeester/worktrees/public/673-dynamic-loop-mode && node - <<'NODE'
const cp=require('node:child_process');const fs=require('node:fs');const os=require('node:os');const path=require('node:path');
const S='.skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs';
const d=fs.mkdtempSync(path.join(os.tmpdir(),'probe-strand-'));
fs.writeFileSync(path.join(d,'goal.md'),['### Decisions','','| ID | Decision |','|---|---|','| D1 | Loop: rotation. Cap: 3 rotations. No-progress exit: stop and report no progress. |',''].join('\n'));
fs.writeFileSync(path.join(d,'loop.md'),['| id | after | executor | mutates | evidence bar | verify |','|---|---|---|---|---|---|','| review | | a | no | b | c |','| report | review | a | no | b | c |','','repeat: review over a',''].join('\n'));
cp.execFileSync('git',['init','-q'],{cwd:d});
function r(a){const x=cp.spawnSync(process.execPath,[S,...a],{encoding:'utf8'});return x.status+' '+x.stdout.trim();}
console.log(r(['record','--packet',d,'--item','review','--status','verified','--area','a','--verify-cmd','c','--exit','0']));
console.log(r(['status','--packet',d]));
console.log(r(['next','--packet',d]));
NODE
0 {"ts":"2026-12-10T20:04:17.294Z","packet_path":".","worktree":"/private/var/folders/3c/zfqcqsts0kn19cgblj82gqhm0000gn/T/probe-strand-l4by2g","round":1,"item":"review","area":"a","status":"verified","verify":{"cmd":"c","exit":0,"diff_read":false},"findings":null,"repair":null,"note":null}
0 {"shape":"rotation","cap":3,"round":2,"items_done":1,"items_total":2,"stop":"done","reason":"the last completed round has no open findings"}
0 {"round":2,"ready":[],"stop":"done"}
> build · deepseek-v4.1-flash
[0m$ [0mcd /Users/michelkerkmeester/worktrees/public/673-dynamic-loop-mode && node - <<'NODE'
const cp=require('node:child_process');const fs=require('node:fs');const os=require('node:os');const path=require('node:path');
const S='.skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs';
const d=fs.mkdtempSync(path.join(os.tmpdir(),'probe-dup2-'));
fs.writeFileSync(path.join(d,'goal.md'),['### Decisions','','| ID | Decision |','|---|---|','| D1 | Loop: rotation. Cap: 3 rotations. No-progress exit: stop and report no progress. |',''].join('\n'));
fs.writeFileSync(path.join(d,'loop.md'),['| id | after | executor | mutates | evidence bar | verify |','|---|---|---|---|---|---|','| inspect | | a | no | b | c |','','repeat: inspect, inspect over a',''].join('\n'));
cp.execFileSync('git',['init','-q'],{cwd:d});
function r(a){const x=cp.spawnSync(process.execPath,[S,...a],{encoding:'utf8'});return x.status+' '+x.stdout.trim();}
console.log(r(['record','--packet',d,'--item','inspect','--status','verified','--area','a','--verify-cmd','c','--exit','0','--p0','1','--p1','0','--fixed','1']));
console.log(r(['status','--packet',d]));
NODE
0 {"ts":"2026-12-10T20:04:26.534Z","packet_path":".","worktree":"/private/var/folders/3c/zfqcqsts0kn19cgblj82gqhm0000gn/T/probe-dup2-1TBR1t","round":1,"item":"inspect","area":"a","status":"verified","verify":{"cmd":"c","exit":0,"diff_read":false},"findings":{"p0":1,"p1":0,"fixed":1},"repair":null,"note":null}
0 {"shape":"rotation","cap":3,"round":2,"items_done":0,"items_total":2,"stop":"continue","reason":"work remains"}
> build · deepseek-v4.1-flash
[0m$ [0mcd /Users/michelkerkmeester/worktrees/public/673-dynamic-loop-mode && node - <<'NODE'
const cp=require('node:child_process');const fs=require('node:fs');const os=require('node:os');const path=require('node:path');
const S='.skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs';
const d=fs.mkdtempSync(path.join(os.tmpdir(),'probe-pipe-'));
fs.writeFileSync(path.join(d,'goal.md'),['### Decisions','','| ID | Decision |','|---|---|','| D1 | Loop: list. Cap: 3 rounds. No-progress exit: stop and report no progress. |',''].join('\n'));
fs.writeFileSync(path.join(d,'loop.md'),['| id | after | executor | mutates | evidence bar | verify |','|---|---|---|---|---|---|','| inspect | | a | no | b | c |','','Note: pipe output with cmd | tee out',''].join('\n'));
const x=cp.spawnSync(process.execPath,[S,'check','--packet',d],{encoding:'utf8'});
console.log(x.status, x.stdout.trim());
NODE
1 {"ok":false,"errors":["loop.md must contain exactly one markdown table"]}
> build · deepseek-v4.1-flash
I ran the suite (39/39 pass, `node --test .skilled/skills/system-deep-loop/deep-loop/scripts/tests/` exits 0) and probed the runner with temporary packets. The findings below are the untested edges.

[P1] `.skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:181` - The repeat-line check rejects a line if **any** area entry is empty, while the contract requires only that the area list contain at least one non-empty area (`loop-contract.md:30`); a trailing comma is doc-valid but fails `check` - loop.md with `repeat: inspect over source files,` returns `{"ok":false,"errors":["loop.md repeat line must name a non-empty area list"]}` and exits 1.

[P1] `.skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:582` - `roundFindings` sums only `contract.repeat.items`/`areas`, so P0/P1 recorded on a non-repeat row in the same completed round are invisible to `done`/`no_progress`, although the spec defines the decision from "the last completed round's rows" (`003-runner/spec.md:105-106`, `loop-contract.md:107-108`) - rotation with repeat `review` over `a` plus non-repeat `audit`; record `audit` verified with `--p0 1` at round 1 and `review`/`a` verified with no findings; `status` prints `"stop":"done"` where the round has p0=1 and fixed=0 (expected `no_progress`).

[P1] `.skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:601` - `latestRowsByItem` keys only by item id, so a repeat item's `failed` row is "latest" only until another area of the same item is appended; the same per-unit state yields different stop values and `next` can return a failed unit - rotation `inspect`/`fix` over `a,b`; verify `inspect/a`, fail `fix/a`, verify `inspect/b`, verify `fix/b` → `status` `"stop":"continue"` and `next` returns `fix` area `a` (its latest row is `failed`); append `fix/b` before `fix/a` and the same state reports `"stop":"blocked"` with `ready:[]`.

[P2] `.skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:615` - A rotation reports `done` as soon as the last completed round has zero findings even when a non-repeat item that depends on the repeat items is unverified; `stop` then suppresses `ready`, so the item never runs (contract gap between spec:105 and the `next` dependency rule) - rotation `review` repeat over `a` plus `report` after `review`; verify `review/a` with zero findings → `status` `"stop":"done"`, `items_done:1`, `items_total:2`, `next` `ready:[]` forever.

[P2] `.skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:247` - A list table with no data rows passes `check` and immediately reports done - goal `Loop: list ...` with loop.md containing only the header and separator → `{"ok":true,...,"items":[]}` and `status` `"stop":"done"` with `items_total:0`.

[P2] `.skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:318` - Duplicate ids in the repeat line are not rejected; `items_total` counts the duplicate while `doneUnits` and `roundFindings` iterate `contract.items` once, so progress is permanently wrong and findings/fixed are double-counted - `repeat: inspect, inspect over a`; record `inspect/a` verified → `status` `items_done:1`, `items_total:2`; with `--p0 1 --fixed 1`, `roundFindings` sees p0=2 and fixed=2 from one row.

[P2] `.skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:137` - The no-progress requirement matches the label alone, so a row that names no exit passes - `Loop: list. Cap: 3 rounds. No-progress exit: none.` → `check` exits 0 with `ok:true`.

[P2] `.skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:148` - `collectPipeBlocks` treats any line containing `|` as part of a table block, so a prose note or title containing a pipe makes a valid loop.md fail - table followed by a blank line and `Note: pipe output with cmd | tee out` → `check` exits 1 with "loop.md must contain exactly one markdown table".

[P2] `.skilled/skills/system-deep-loop/deep-loop/scripts/tests/loop.test.cjs:487` - The suite has no test for `record --status verified` with `--verify-cmd` and a nonzero `--exit`, and none of the edge cases above (empty area entry, non-repeat findings, a failed repeat unit followed by another area); the guard's nonzero-exit half and those behaviors can regress silently - no test invokes `record --item inspect --status verified --verify-cmd true --exit 1`, so a regression that accepted any exit for verified would keep the suite green.

COUNTS p0=0 p1=3
> build · deepseek-v4.1-flash
[0m→ [0mRead specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/006-live-trials/scratch/trials/run-2-review-rotation/findings/1-runner.fix.md 
[0m→ [0mRead specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/006-live-trials/scratch/trials/run-2-review-rotation/findings/1-runner.md 
> build · deepseek-v4.1-flash
[0m→ [0mRead .skilled/skills/system-deep-loop/deep-loop/ROUTER.md 
[0m$ [0msed -n 1,160p .skilled/commands/deep/loop.md
---
description: "Build and run a bounded, verified loop nested in its packet: list, rotation or graph. Modes :auto, :confirm."
argument-hint: "<situation> [:auto|:confirm] [--spec-folder=PATH]"
allowed-tools: Read, Write, Edit, Bash, Grep, Glob, Task
---

# Deep Loop

Thin router for building and running a bounded, verified loop in its owning packet.

## 1. ROUTER CONTRACT

- Require a non-empty `<situation>`. If it is missing, stop and ask for it. Do not infer it from context.
- Resolve the owning spec folder through Gate 3. Treat `--spec-folder` as the candidate path when supplied.
- Keep `goal.md`, `loop.md` and `loop-state.jsonl` in that owning packet.
- The AI dispatches ready items. Never use `loop.cjs` as the executor or worker dispatcher.
- Do not load the workflow until the situation, owner folder and execution mode are resolved.

---

## 2. OWNED ASSETS

| Purpose | Asset |
|---------|-------|
| Packet route map | `.skilled/skills/system-deep-loop/deep-loop/ROUTER.md` |
| Packet loop contract | `.skilled/skills/system-deep-loop/deep-loop/references/loop-contract.md` |
| Loop runner | `.skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs` |
| Workflow | `.skilled/commands/deep/assets/deep-loop.yaml` |

---

## 3. MODE ROUTING

1. Parse an attached `:auto` or `:confirm` suffix and bind the remaining arguments as workflow inputs.
2. With no suffix, ask whether to proceed as `:confirm` or `:auto` and wait for the choice.
3. Load `.skilled/skills/system-deep-loop/SKILL.md`, then `.skilled/skills/system-deep-loop/deep-loop/SKILL.md`.
4. Follow the packet's `ROUTER.md` and load its `references/loop-contract.md` leaf on every invocation.
5. Load `.skilled/commands/deep/assets/deep-loop.yaml` and follow its steps with the resolved inputs.
6. Stop and report a missing resource or unresolved owner folder. Do not substitute another workflow.

---

## 4. EXECUTION TARGETS

| Mode | Target |
|------|--------|
| `:auto` | `.skilled/commands/deep/assets/deep-loop.yaml` with `execution_mode: auto` |
| `:confirm` | `.skilled/commands/deep/assets/deep-loop.yaml` with `execution_mode: confirm` |

---

## 5. PRESENTATION BOUNDARY

- In `:confirm`, show the drafted Loop decision row and `loop.md`, then wait for approval before round one.
- In `:auto`, continue to the first round after `loop.cjs check` passes.

---

## 6. WORKFLOW SUMMARY

The workflow drafts and checks the packet loop, applies the confirmation gate when selected, dispatches ready items through the AI, records verification results, then reports the runner's stop value, reason and open items.
> build · deepseek-v4.1-flash
[0m$ [0mnode - <<'NODE'
const cp=require('node:child_process'), fs=require('node:fs'), os=require('node:os'), path=require('node:path');
const S='.skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs';
function packet(goal, loop, opts={}) {
  const d=fs.mkdtempSync(path.join(os.tmpdir(),'docreview-'));
  fs.writeFileSync(path.join(d,'goal.md'),goal); fs.writeFileSync(path.join(d,'loop.md'),loop);
  if (opts.git!==false) cp.execFileSync('git',['init','-q'],{cwd:d});
  return d;
}
function run(d,a){const r=cp.spawnSync(process.execPath,[S,...a],{encoding:'utf8'});return {status:r.status,out:r.stdout.trim()};}
const goal=(shape,cap='at most 3 rotations',exit='stop after one full rotation with no fix and report open findings as follow-ups')=>['### Decisions','','| ID | Decision |','|---|---|','| D1 | Loop: '+shape+'. Cap: '+cap+'. No-progress exit: '+exit+'. |',''].join('\n');

// contract list example
let d=packet(goal('list','3 rounds'),['| id | after | executor | mutates | evidence bar | verify |','|---|---|---|---|---|---|','| inspect-input | | local agent | no | input summary is present | test -s summary.md |','| review-output | | local agent | no | output has a source for each claim | node check-output.cjs |',''].join('\n'));
console.log('list example', run(d,['check','--packet',d]));

// contract rotation example
d=packet(goal('rotation'),['| id | after | executor | mutates | evidence bar | verify |','|---|---|---|---|---|---|','| inspect | | local agent | no | each file has a recorded finding | node inspect.cjs |','| repair | inspect | local agent | yes | each selected fix has a diff | git diff --check |','','repeat: inspect, repair over source files, test files',''].join('\n'));
console.log('rotation example', run(d,['check','--packet',d]));

// contract graph example
d=packet(goal('graph','3 generations'),['| id | after | executor | mutates | evidence bar | verify |','|---|---|---|---|---|---|','| define-contract | | local agent | no | contract fields are listed | node check-contract.cjs |','| implement-check | define-contract | local agent | yes | checker emits a result | node --test |','| review-result | define-contract, implement-check | local agent | no | result matches the contract | node review-result.cjs |',''].join('\n'));
console.log('graph example', run(d,['check','--packet',d]));
NODE
list example {
  status: 0,
  out: '{"ok":true,"shape":"list","cap":3,"items":[{"id":"inspect-input","after":[],"executor":"local agent","mutates":false,"evidenceBar":"input summary is present","verify":"test -s summary.md"},{"id":"review-output","after":[],"executor":"local agent","mutates":false,"evidenceBar":"output has a source for each claim","verify":"node check-output.cjs"}],"repeat":null}'
}
rotation example {
  status: 0,
  out: '{"ok":true,"shape":"rotation","cap":3,"items":[{"id":"inspect","after":[],"executor":"local agent","mutates":false,"evidenceBar":"each file has a recorded finding","verify":"node inspect.cjs"},{"id":"repair","after":["inspect"],"executor":"local agent","mutates":true,"evidenceBar":"each selected fix has a diff","verify":"git diff --check"}],"repeat":{"items":["inspect","repair"],"areas":["source files","test files"]}}'
}
graph example {
  status: 0,
  out: '{"ok":true,"shape":"graph","cap":3,"items":[{"id":"define-contract","after":[],"executor":"local agent","mutates":false,"evidenceBar":"contract fields are listed","verify":"node check-contract.cjs"},{"id":"implement-check","after":["define-contract"],"executor":"local agent","mutates":true,"evidenceBar":"checker emits a result","verify":"node --test"},{"id":"review-result","after":["define-contract","implement-check"],"executor":"local agent","mutates":false,"evidenceBar":"result matches the contract","verify":"node review-result.cjs"}],"repeat":null}'
}
[0m$ [0mnode --test .skilled/skills/system-deep-loop/deep-loop/scripts/tests/ 2>&1 | tail -12
✔ deep-loop workflow records findings and quotes repeat and repair arguments (0.581541ms)
✔ record refuses every invalid item and area binding without changing state (214.54375ms)
✔ existing rows bound to another packet path or worktree are refused (310.928542ms)
✔ each runner subcommand checks the contract before reading or writing state (121.017542ms)
ℹ tests 43
ℹ suites 0
ℹ pass 43
ℹ fail 0
ℹ cancelled 0
ℹ skipped 0
ℹ todo 0
ℹ duration_ms 2713.280208
> build · deepseek-v4.1-flash
[0m$ [0msed -n 1,200p .skilled/skills/system-deep-loop/SKILL.md
---
name: system-deep-loop
version: 2.3.0.0
description: "Routes research, review and loop modes through registry-selected packets."
allowed-tools: [Read, Write, Edit, Bash, Grep, Glob, Task, WebFetch]
---

<!-- Keywords: system-deep-loop, deep-loop, deep-research, deep-review, autoresearch, iterative-research, review-loop, deep-review-wave, release-readiness, severity-findings, P0-P1-P2, benchmark-harness, convergence-detection, externalized-state, iteration-files, coverage-graph, mode-registry, workflowmode, runtimeloop-type, backendkind -->

# System Deep Loop

One skill has three active workflow modes and one nested runtime layer.
`system-deep-loop` is the public, advisor-routable home for active deep-loop workflows.
`runtime/` is the frozen, MCP-free infrastructure layer consumed by research and review.
This hub holds NO per-mode convergence, state or synthesis logic.
Each active mode keeps its own contract in its packet. The hub only routes by `workflowMode` through `mode-registry.json`.

**Version authority.** This file's `version` frontmatter is the hub's release version and matches the newest entry under `changelog/`; `description.json`, `mode-registry.json` and `hub-router.json` carry the same value, so every hub-root JSON routing file states the same release; `ROUTER.md` keeps its own document version.

Use `@context` for one-shot retrieval, `/deep:research` for iterative investigation with a bounded context snapshot, `/deep:review` for iterative audit with a bounded review snapshot, `/deep:loop` for a bounded goal-driven workflow loop, or `/speckit:plan` for implementation planning. Use `/doctor:deep-loop` to diagnose a run whose coverage graph or convergence looks wrong.

---

## 1. WHEN TO USE

Use this skill (through the hub) for any active deep-loop workflow. Invoke it as `Skill(system-deep-loop)` (optionally with a mode hint such as `research: <request>` or `loop: <request>`); the hub classifies the request, resolves a `workflowMode`, and loads the matching nested mode packet. Active `/deep:*` commands and native agent types remain as complementary surfaces over the same packets.

| Mode | Use it for | Packet | Command | Agent |
|------|-----------|--------|---------|-------|
| **research** | Outward, web + code iterative investigation → `research/research.md` | `system-deep-loop/deep-research/` | `/deep:research` | `deep-research` |
| **review** | Iterative review loop → P0/P1/P2 findings + verdict | `system-deep-loop/deep-review/` | `/deep:review` | `deep-review` |
| **loop** | Bounded, goal-driven workflow loop with verified progress | `system-deep-loop/deep-loop/` | `/deep:loop` | none |

A planning council is not a mode of this hub. It runs as the standalone `@ai-council` agent, reached through `/speckit:ai-council`.

### When NOT to Use
- A single quick read/edit (no loop) — use the relevant code or doc skill directly.
- Backend/runtime support (executor, coverage-graph, scoring, fan-out) — that is `runtime/`, consumed here, not invoked as a user workflow (formerly the separate deep-loop-runtime skill).

---

## 2. SMART ROUTING

Routing is **registry-driven at runtime and authored in `hub-router.json`** in two stages.
Stage 1 (hub → mode) selects a mode: `hub-router.json` `vocabularyClasses` is the one authored vocabulary, and its `routerSignals` keys are `research`, `review` and `loop`.
The `mode-registry.json` aliases, each packet's `Keyword triggers:` line where one exists and the root `ROUTER.md` intents are checked against it.
Stage 2 (mode → leaves) lives in the root [`ROUTER.md`](./ROUTER.md), which maps the request's deep-loop intent to the packet-local leaf resources that mode loads.
The advisor routes every deep-loop query to the single identity `system-deep-loop`.
Resolve the mode with `node .skilled/bin/compiled-route.cjs --hub system-deep-loop --prompt-file <task-file>` (write the task there with your file tool, never a heredoc).
Compiled routing is the default. `route` loads its `targets`, `clarify` and `defer` ask, `reject` refuses.
An unclear deep-loop intent asks for disambiguation, because `routerPolicy.defaultMode` is `null`.
The `routerPolicy.defaultResource` list is only a defer-time suggestion, never a silent default.
Run the compiled-routing directive in [`ROUTER.md`](./ROUTER.md) before selecting hub resources.

---

## 3. HOW IT WORKS

### Terms

- **`workflowMode`**: the public active mode key, `research`, `review` or `loop`.
- **`runtimeLoopType`**: the graph-backed convergence key that `runtime/scripts/convergence.cjs` consumes, validated against `research|review`, explicitly `null` for a custom backend and never inferred from `workflowMode`.
- **`backendKind`**: `runtime-loop-type` for research and review, which run on the `runtime/` convergence backend, and `custom` for loop.
- **mode packet**: one of the three nested folders that owns its mode's convergence, state and artifact contract.
- **`runtime/`**: the frozen, MCP-free layer every mode consumes, holding the executor config, atomic state, coverage graph, Bayesian scoring, fan-out and the seat-dispatch file the divergent pivot uses.
- **`mode-registry.json`**: the registry that owns each mode's discriminator and its authoritative `packet` path.
- **`hub-router.json`**: stage one's signals, vocabulary classes and tie-break order.
- **`vocabularyClasses`**: the authored deep-loop vocabulary that stage one scores.
- **`UNKNOWN_FALLBACK`**: the load level the router returns, with its disambiguation checklist, when no mode resolves or the registry has no entry for the mode.
- **leaf**: a canonical `(workflowMode, leafResourceId)` pair from `leaf-manifest.json`.
- **`defer`**: the outcome that asks for disambiguation, which this hub reaches because `routerPolicy.defaultMode` is `null`.
- **advisor projection map**: one of the hardcoded advisor maps that a drift-guard test keeps equal to the registry projection.

### Layout
```
system-deep-loop/
  SKILL.md               # this routing hub (no per-mode logic)
  ROUTER.md              # stage-two surface router (deep-loop intent -> leaf sets)
  mode-registry.json     # the three-tier discriminator + advisorRouting (single source of truth)
  graph-metadata.json    # the ONE advisor identity for the whole skill
  deep-research/   deep-review/   deep-loop/   # active mode packets
  shared/synthesis/      # workflows-shared synthesis (e.g. emitResourceMap)
```

Always resolve a packet path through `mode-registry.json` instead of hardcoding it.
Each active mode packet keeps its own `SKILL.md`, `references/`, `scripts/`, `assets/`, `feature-catalog/` or `manual-testing-playbook/`, as applicable, with internal paths repointed.
Mode packets have **no per-packet `graph-metadata.json`**. Only this hub carries one, so the advisor discovers exactly one skill.

### Backend
The research and review modes consume `runtime/`, a frozen, MCP-free layer.
It provides executor config, prompt-pack, validation, atomic state, coverage-graph, Bayesian scoring, fan-out and the seat-dispatch file the divergent pivot uses.

- The offline fan-out pair replay at `runtime/scripts/score-fanout-pairs.cjs` reads the merge's own decisions on near-line and cross-body pairs.
- It compares a backend's judgment with the operator's labels and makes no model call by default.
- Until the operator has labeled 40 pairs, 10 of them cross-body, it prints `stop: fewer than 40 labeled pairs`.
- It runs its `--jev` arm only with `--out <dir>` and past that backend's own gate.
- It leaves the merge unchanged.

---

## 4. RULES

### ✅ ALWAYS
- **ALWAYS** resolve a mode through `mode-registry.json` (read the `packet` key; never hardcode a router mapping or packet path in the hub).
- **ALWAYS** keep advisor projection maps hardcoded and drift-guarded against the registry; command mode routing is still hardcoded in the command files and does not resolve through `mode-registry.json`.
- **ALWAYS** keep each mode's convergence/state/artifact contract in its packet — the hub stays logic-free.
- **ALWAYS** keep exactly one `graph-metadata.json` (this hub's) so the advisor sees one skill identity, whether a mode is reached via `Skill(system-deep-loop)`, a `/deep:*` command, or an agent.
- **ALWAYS** keep the root `ROUTER.md` `RESOURCE_MAP` in sync with `leaf-manifest.json` — the leaf sets dual-read to canonical typed pairs at the one contract boundary.
- **ALWAYS** keep `Skill(system-deep-loop)` hub routing, the `/deep:*` commands, and the agent types as complementary surfaces over the same packets — never let one surface fork per-mode logic out of its packet.

### ⛔ NEVER
- **NEVER** infer `runtimeLoopType` from `workflowMode` — read it from the registry (explicit `null` is load-bearing).
- **NEVER** add a `graph-metadata.json` or a discoverable skill marker inside a mode packet or `shared/`.
- **NEVER** let a CLI lineage dispatch a nested executor for its own iteration, and prefer not to edit tracked files in a checkout with a live lineage (write containment reports them against that lineage; it no longer reverts them, and a lane that produced its artifacts still completes). Both rules live in `deep-research/references/protocol/loop-protocol.md` under "Executor Resolution".

### ⚠️ ESCALATE IF
- A new mode is needed beyond the three registered — extend `mode-registry.json` and open a packet, do not bolt logic onto the hub.
- A change would require the runtime to gain MCP tools — that contradicts the architecture; escalate.

---

## 5. REFERENCES

- Backend: `.skilled/skills/system-deep-loop/runtime/` (frozen, consumed by every mode; nested infrastructure, not a separate skill).
- Mode packets: `deep-research/SKILL.md`, `deep-review/SKILL.md` and `deep-loop/SKILL.md` (per-mode detail).
- Commands: the active `/deep:*` commands under `.skilled/commands/deep/` (complementary surface).
- Registry: `mode-registry.json` (the routing contract — the authoritative `packet` paths).
- Surface router: `ROUTER.md` (deep-loop intent to packet-local leaf sets).

---

## 6. SUCCESS CRITERIA

- The hub resolves one primary active `workflowMode` for the request through `mode-registry.json` (never by array order).
- The selected mode packet owns the detailed convergence/state/artifact workflow; the hub stayed routing-only.
- `Skill(system-deep-loop[, hint])` reaches a mode, and the `/deep:*` commands and agent types still reach the same packets.
- Exactly one `graph-metadata.json` exists for the whole skill; no packet carries its own.

---

## 7. INTEGRATION POINTS

### Modes
- `research` — outward web + code iterative investigation (`research/research.md`).
- `review` — iterative review loop, P0/P1/P2 findings + verdict.
- `loop` — bounded goal-driven workflow loop with verified progress.

### Surfaces and Consumers
- `Skill(system-deep-loop)` is the invokable hub; active `/deep:*` commands and the agent types (`deep-research`, `deep-review`) are complementary surfaces over the same packets.
- `runtime/` is the frozen, MCP-free backend every mode consumes (nested infrastructure, not a separate skill).
- `/speckit:plan` consumes `@context` packages plus research/review outputs; spec-folder docs consume research/review output.

---

## 8. RELATED RESOURCES

- Pattern: `.skilled/skills/sk-doc/sk-create-skill/references/parent-skill/parent-skills-nested-packets.md` (parent-skill hub + nested packets, the one-graph-metadata invariant).
- Sibling example: `.skilled/skills/sk-prompt/` (the same invokable-hub + `mode-registry.json` Option E pattern).
- Registry: `mode-registry.json` (this hub's routing contract).
> build · deepseek-v4.1-flash
[0m$ [0mrg -n "loop-contract|deep-loop/SKILL|003-runner" .skilled/bin/lib/compiled-routing 2>/dev/null | head -20
.skilled/bin/lib/compiled-routing/009-parent-hub-rollout/002-system-deep-loop/fixtures/canary-cases.v1.json:56:          "deep-loop/references/loop-contract.md"
[0m$ [0mrg -l --hidden "The loop contract has three parts" . 2>/dev/null | head -20; rg -l --hidden "Bounded Deep Loop" . 2>/dev/null | head -20
./.skilled/skills/system-deep-loop/deep-loop/references/loop-contract.md
./specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/006-live-trials/scratch/trials/run-2-review-rotation/findings/1-runner.md
./specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/006-live-trials/scratch/trials/run-2-review-rotation/findings/1-runner.md.raw
./specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/002-contract/spec.md
./.skilled/skills/system-deep-loop/deep-loop/SKILL.md
./specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/006-live-trials/scratch/trials/run-2-review-rotation/findings/1-runner.md
./specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/006-live-trials/scratch/trials/run-2-review-rotation/findings/1-runner.md.raw
> build · deepseek-v4.1-flash
[0m→ [0mRead specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/002-contract/spec.md 
> build · deepseek-v4.1-flash
[0m$ [0msed -n 1,220p .skilled/commands/deep/assets/deep-loop.yaml
workflow:
  phase_prepare:
    purpose: Draft and validate the bounded loop in its owning packet
    steps:
      step_draft_packet:
        action: "Draft the Loop decision row in goal.md and the matching loop.md table."
        requirements:
          - "Use the resolved situation and one supported shape: list, rotation or graph."
          - "Keep the cap, dependencies, repeat areas and no-progress exit consistent with loop-contract.md."
      step_check_contract:
        action: "Validate goal.md and loop.md with the loop runner."
        command: "node .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs check --packet {spec_folder}"
        on_exit_0: "Continue only when the JSON result has ok:true."
        on_exit_1: "Do not start a round. Fix the contract against loop-contract.md and rerun check. Continue only after exit 0."
        on_exit_2: "Stop and report the usage or missing-file error."
      gate_confirm:
        applies_to: confirm
        type: approval_gate
        purpose: "Approve the drafted packet loop before its first round."
        present: "Show the drafted Loop decision row and the complete loop.md."
        wait_for: "Explicit approval to start round one."
        on_approval: { proceed_to: phase_loop }
        on_rejection: { status: "CANCELLED" }
      step_auto_ready:
        applies_to: auto
        action: "Proceed to phase_loop after step_check_contract exits 0."

  phase_loop:
    purpose: Dispatch and verify ready work until the runner returns a stop value
    repeat: true
    steps:
      step_get_next:
        action: "Ask the runner for the current round, ready items and stop value."
        command: "node .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs next --packet {spec_folder}"
        outputs: [round, ready, stop]
      step_check_stop:
        branch_on: "next.stop"
        if_continue: { proceed_to: step_dispatch_ready }
        if_other: { proceed_to: phase_close }
      step_dispatch_ready:
        for_each: "item in next.ready, in returned order"
        action: "The AI dispatches item.executor with item.evidence_bar."
        constraints:
          - "Do not use loop.cjs to launch an executor or worker."
          - "Run one mutating executor at a time. Finish its verification and record before dispatching another mutating item."
          - "Run item.verify and capture its real integer exit code, then read the resulting diff."
          - "Pass area_argument only when item.area is not null."
        finding_counts: "Set p0_count, p1_count and fixed_count from the executor's observed result. Use 0 for each count that is absent."
        record_command: "node .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs record --packet {spec_folder} --item {item.id} --status {status} --verify-cmd \"{item.verify}\" --exit {verify_exit} --diff-read --p0 {p0_count} --p1 {p1_count} --fixed {fixed_count}"
        area_argument: 'Add --area "{item.area}" only when item.area is not null.'
        repair_arguments: 'When status is repaired, append --old-cmd "{old_verify}" --reason "{repair_reason}" --new-cmd "{new_verify}". Do not append these for other statuses.'
        status_rules:
          verified: "Use only when the current verify command exits 0."
          failed: "Use when verification remains nonzero and no repair can be completed. Record the exact exit code, then let next return blocked."
          repaired: "Use when a repair changes the verify command. Set old_verify, repair_reason and new_verify to the observed values, append repair_arguments and include the real exit code. This row is not completion; call next again and record verified only after the current verify command exits 0."
        after_all_ready: { goto: step_get_next }

  phase_close:
    purpose: Report the bounded loop result
    steps:
      step_status:
        action: "Read the final status and reason from the runner."
        command: "node .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs status --packet {spec_folder}"
        outputs: [shape, cap, round, items_done, items_total, stop, reason]
      step_report:
        action: "Report stop, reason and every item without a latest verified row as open."
> build · deepseek-v4.1-flash
[0m$ [0msed -n 1,200p specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/006-live-trials/scratch/trials/run-2-review-rotation/goal.md; echo '====LOOP'; sed -n 1,80p specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/006-live-trials/scratch/trials/run-2-review-rotation/loop.md; echo '====LOG'; sed -n 1,200p specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/006-live-trials/scratch/trials/run-2-review-rotation/run-log.md
# Goal: review the dynamic loop mode build to zero P0 and P1

**Objective:** The loop runner, the /deep:loop command and the loop packet docs carry no open P0 or P1 finding.

### Decisions

| ID | Decision |
|----|----------|
| D1 | Loop: rotation. Round cap: at most 2 rotations. No-progress exit: a full rotation that fixes nothing stops and reports, and open findings are kept as follow-ups. |
====LOOP
# Loop: review rotation over the loop mode build

| id | after | executor | mutates | evidence bar | verify |
|----|-------|----------|---------|--------------|--------|
| review |  | cli-opencode opencode-go/deepseek-v4.1-flash#max, read-only | no | findings file ends with a COUNTS line | tail -1 findings/<round>-<area>.md matches ^COUNTS p0=[0-9]+ p1=[0-9]+$ |
| fix | review | cli-codex gpt-6-luna xhigh fast | yes | every P0 and P1 in the round's findings file is fixed or rejected with a reason | node --test .skilled/skills/system-deep-loop/deep-loop/scripts/tests/ exits 0 and the diff was read |

repeat: review, fix over runner, command, packet-docs
====LOG
# Run 2 log
## round 1 runner review (20:35:28)
{"ts":"2026-12-10T20:05:36.946Z","packet_path":"specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/006-live-trials/scratch/trials/run-2-review-rotation","worktree":"/Users/michelkerkmeester/worktrees/public/673-dynamic-loop-mode","round":1,"item":"review","area":"runner","status":"verified","verify":{"cmd":"tail -1 specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/006-live-trials/scratch/trials/run-2-review-rotation/findings/1-runner.md | grep -Eq '^COUNTS p0=[0-9]+ p1=[0-9]+$'","exit":0,"diff_read":true},"findings":{"p0":0,"p1":3,"fixed":0},"repair":null,"note":"reviewer exit 0"}
## round 1 runner fix (21:05:37)
tests: ℹ pass 42 ℹ fail 0  exit=0
 .../fixtures/canary-cases.v1.json                  | 17 +++++
 .../activation/system-deep-loop/manifest.json      |  2 +-
 .../references/authoring-standards.md              |  2 +
 .../sk-create-goal/scripts/lint-goal-criteria.cjs  |  8 ++-
 .../scripts/tests/lint-goal-criteria.test.cjs      | 33 ++++++++-
 .skilled/skills/system-deep-loop/README.md         | 82 ++++++++++++----------
 .skilled/skills/system-deep-loop/ROUTER.md         | 33 +++++----
 .skilled/skills/system-deep-loop/SKILL.md          | 32 +++++----
 .../skills/system-deep-loop/command-metadata.json  | 55 +++++++++++++++
 .skilled/skills/system-deep-loop/description.json  |  6 +-
 .../deep-loop-mode-classification.md               | 10 +--
 .../feature-catalog/feature-catalog.md             | 28 ++++++--
 .../skills/system-deep-loop/graph-metadata.json    | 30 +++++++-
 .skilled/skills/system-deep-loop/hub-router.json   | 12 +++-
 .../skills/system-deep-loop/leaf-manifest.json     |  7 ++
 .../manual-testing-playbook.md                     | 65 ++++++++++-------
 .../skills/system-deep-loop/mode-registry.json     | 25 ++++++-
 17 files changed, 333 insertions(+), 114 deletions(-)
{"ts":"2026-12-10T20:14:31.066Z","packet_path":"specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/006-live-trials/scratch/trials/run-2-review-rotation","worktree":"/Users/michelkerkmeester/worktrees/public/673-dynamic-loop-mode","round":1,"item":"fix","area":"runner","status":"verified","verify":{"cmd":"node --test .skilled/skills/system-deep-loop/deep-loop/scripts/tests/","exit":0,"diff_read":true},"findings":{"p0":0,"p1":0,"fixed":3},"repair":null,"note":"fixer reported FIXED 3"}
## round 1 command review (21:14:31)
{"ts":"2026-12-10T20:27:43.182Z","packet_path":"specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/006-live-trials/scratch/trials/run-2-review-rotation","worktree":"/Users/michelkerkmeester/worktrees/public/673-dynamic-loop-mode","round":1,"item":"review","area":"command","status":"verified","verify":{"cmd":"tail -1 specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/006-live-trials/scratch/trials/run-2-review-rotation/findings/1-command.md | grep -Eq '^COUNTS p0=[0-9]+ p1=[0-9]+$'","exit":0,"diff_read":true},"findings":{"p0":1,"p1":2,"fixed":0},"repair":null,"note":"reviewer exit 0"}
## round 1 command fix (21:27:43)
tests: ℹ pass 43 ℹ fail 0  exit=0
 .../fixtures/canary-cases.v1.json                  | 17 +++++
 .../activation/system-deep-loop/manifest.json      |  2 +-
 .../references/authoring-standards.md              |  2 +
 .../sk-create-goal/scripts/lint-goal-criteria.cjs  |  8 ++-
 .../scripts/tests/lint-goal-criteria.test.cjs      | 33 ++++++++-
 .skilled/skills/system-deep-loop/README.md         | 82 ++++++++++++----------
 .skilled/skills/system-deep-loop/ROUTER.md         | 33 +++++----
 .skilled/skills/system-deep-loop/SKILL.md          | 32 +++++----
 .../skills/system-deep-loop/command-metadata.json  | 55 +++++++++++++++
 .skilled/skills/system-deep-loop/description.json  |  6 +-
 .../deep-loop-mode-classification.md               | 10 +--
 .../feature-catalog/feature-catalog.md             | 28 ++++++--
 .../skills/system-deep-loop/graph-metadata.json    | 30 +++++++-
 .skilled/skills/system-deep-loop/hub-router.json   | 12 +++-
 .../skills/system-deep-loop/leaf-manifest.json     |  7 ++
 .../manual-testing-playbook.md                     | 65 ++++++++++-------
 .../skills/system-deep-loop/mode-registry.json     | 25 ++++++-
 17 files changed, 333 insertions(+), 114 deletions(-)
{"ts":"2026-12-10T20:41:08.602Z","packet_path":"specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/006-live-trials/scratch/trials/run-2-review-rotation","worktree":"/Users/michelkerkmeester/worktrees/public/673-dynamic-loop-mode","round":1,"item":"fix","area":"command","status":"verified","verify":{"cmd":"node --test .skilled/skills/system-deep-loop/deep-loop/scripts/tests/","exit":0,"diff_read":true},"findings":{"p0":0,"p1":0,"fixed":3},"repair":null,"note":"fixer reported FIXED 3"}
## round 1 packet-docs review (21:41:08)
> build · deepseek-v4.1-flash
[0m$ [0mnode - <<'NODE'
const cp=require('node:child_process'), fs=require('node:fs'), os=require('node:os'), path=require('node:path');
const S='.skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs';
function packet(goal, loop){const d=fs.mkdtempSync(path.join(os.tmpdir(),'docprobe-'));fs.writeFileSync(path.join(d,'goal.md'),goal);fs.writeFileSync(path.join(d,'loop.md'),loop);cp.execFileSync('git',['init','-q'],{cwd:d});return d;}
function run(d,a){const r=cp.spawnSync(process.execPath,[S,...a],{encoding:'utf8'});return {status:r.status,out:r.stdout.trim()};}
const goal=(s,c,e)=>['### Decisions','','| ID | Decision |','|---|---|','| D1 | Loop: '+s+'. Cap: '+c+'. No-progress exit: '+e+'. |',''].join('\n');
const base=goal('rotation','3 rotations','stop and report after a rotation with no fix');

// 1. blocked per-area: inspect/fix over a,b; fix/a failed last-ish, fix/b verified later
let d=packet(base,['| id | after | executor | mutates | evidence bar | verify |','|---|---|---|---|---|---|','| inspect | | local agent | no | findings recorded | node inspect.cjs |','| fix | inspect | local agent | yes | fix verified | git diff --check |','','repeat: inspect, fix over a, b',''].join('\n'));
let rec=(item,area,status,extra=[])=>run(d,['record','--packet',d,'--item',item,'--status',status,'--area',area,...extra]);
console.log('r1', rec('inspect','a','verified',['--verify-cmd','c','--exit','0']).status);
console.log('r2', rec('fix','a','failed',['--verify-cmd','c','--exit','1']).status);
console.log('r3', rec('inspect','b','verified',['--verify-cmd','c','--exit','0']).status);
console.log('r4', rec('fix','b','verified',['--verify-cmd','c','--exit','0']).status);
console.log('status blocked probe', run(d,['status','--packet',d]));
console.log('next blocked probe', run(d,['next','--packet',d]));

// 2. empty list table
d=packet(goal('list','3 rounds','stop and report after no progress'),['| id | after | executor | mutates | evidence bar | verify |','|---|---|---|---|---|---|',''].join('\n'));
console.log('empty table check', run(d,['check','--packet',d]));
console.log('empty table status', run(d,['status','--packet',d]));

// 3. contract-first vs usage: invalid contract + unknown flag on record
d=packet(['### Decisions','','| ID | Decision |','|---|---|','| D1 | Loop: list. No-progress exit: stop. |',''].join('\n'),['| id | after | executor | mutates | evidence bar | verify |','|---|---|---|---|---|---|','| inspect | | x | no | b | c |',''].join('\n'));
console.log('record invalid contract + unknown flag', run(d,['record','--packet',d,'--item','inspect','--status','failed','--bogus']));
console.log('record invalid contract alone', run(d,['record','--packet',d,'--item','inspect','--status','failed']));
NODE
r1 0
r2 0
r3 0
r4 0
status blocked probe {
  status: 0,
  out: '{"shape":"rotation","cap":3,"round":1,"items_done":3,"items_total":4,"stop":"blocked","reason":"latest row for fix is failed"}'
}
next blocked probe { status: 0, out: '{"round":1,"ready":[],"stop":"blocked"}' }
empty table check {
  status: 0,
  out: '{"ok":true,"shape":"list","cap":3,"items":[],"repeat":null}'
}
empty table status {
  status: 0,
  out: '{"shape":"list","cap":3,"round":1,"items_done":0,"items_total":0,"stop":"done","reason":"every item is verified"}'
}
record invalid contract + unknown flag {
  status: 2,
  out: '{"ok":false,"errors":["usage: record --packet <dir> --item <id> --status <verified|failed|repaired> [options]"]}'
}
record invalid contract alone {
  status: 1,
  out: '{"ok":false,"errors":["goal.md Loop row must include a cap before rounds, rotations, cycles, passes or generations"]}'
}
> build · deepseek-v4.1-flash
[0m$ [0mpython3 - <<'PY'
import json
for f in ['.skilled/skills/system-deep-loop/leaf-manifest.json','.skilled/skills/system-deep-loop/mode-registry.json','.skilled/skills/system-deep-loop/hub-router.json']:
    print('====',f)
    d=json.load(open(f))
    s=json.dumps(d,indent=1)
    print(s[:4000])
PY
==== .skilled/skills/system-deep-loop/leaf-manifest.json
{
 "modes": [
  {
   "leaves": [
    "references/loop-contract.md"
   ],
   "packet": "deep-loop",
   "workflowMode": "loop"
  },
  {
   "leaves": [
    "assets/deep-research-config.json",
    "assets/deep-research-dashboard.md",
    "assets/deep-research-strategy.md",
    "assets/prompt-pack-iteration.md.tmpl",
    "assets/runtime-capabilities.json",
    "references/convergence/convergence-graph.md",
    "references/convergence/convergence-recovery.md",
    "references/convergence/convergence-reference-only.md",
    "references/convergence/convergence-signals.md",
    "references/convergence/convergence.md",
    "references/guides/capability-matrix.md",
    "references/guides/quick-reference.md",
    "references/protocol/context-snapshot.md",
    "references/protocol/loop-protocol.md",
    "references/protocol/spec-check-protocol.md",
    "references/state/state-format.md",
    "references/state/state-jsonl.md",
    "references/state/state-outputs.md",
    "references/state/state-reducer-registry.md"
   ],
   "packet": "deep-research",
   "workflowMode": "research"
  },
  {
   "leaves": [
    "assets/deep-review-config.json",
    "assets/deep-review-dashboard.md",
    "assets/deep-review-strategy.md",
    "assets/prompt-pack-iteration.md.tmpl",
    "assets/review-mode-contract-snapshot.md",
    "assets/review-mode-contract.yaml",
    "assets/runtime-capabilities.json",
    "references/convergence/convergence-recovery.md",
    "references/convergence/convergence-signals.md",
    "references/convergence/convergence.md",
    "references/protocol/completion-criteria.md",
    "references/protocol/loop-protocol.md",
    "references/protocol/loop-state-and-gates.md",
    "references/protocol/quick-reference.md",
    "references/state/state-format.md",
    "references/state/state-jsonl.md",
    "references/state/state-outputs.md",
    "references/state/state-reducer-registry.md"
   ],
   "packet": "deep-review",
   "workflowMode": "review"
  }
 ],
 "resourceContractVersion": 1
}
==== .skilled/skills/system-deep-loop/mode-registry.json
{
 "skill": "system-deep-loop",
 "version": "2.3.0.0",
 "resourceContractVersion": 1,
 "description": "Declarative mode registry: the single source of truth for the three-tier discriminator (workflowMode/runtimeLoopType/backendKind) PLUS the advisorRouting projection. The advisor keeps its hardcoded projection maps (Python DEEP_ROUTING_MODE_BY_KEY, TypeScript DEEP_MODE_BY_CANONICAL) in sync with this registry via a CI drift-guard test (maps == registry projection); the advisor does NOT read this file at runtime, which avoids cross-skill import coupling on the advisor hot path.",
 "discriminator": {
  "workflowMode": "Public command/advisor/mode key. Stable identity used in commands, advisor aliases, and this registry. Carried by every mode.",
  "runtimeLoopType": "The graph-backed convergence loop key consumed by runtime/scripts/convergence.cjs. Validated against exactly research|review. NEVER inferred from workflowMode.",
  "backendKind": "Which backend actually runs the mode: runtime-loop-type (runtime/ convergence) or custom (packet-owned execution)."
 },
 "advisorRoutingContract": {
  "routingClass": "How the advisor finds the mode. 'lexical' = weighted-regex scoring in skill_advisor.py AND present in both projection maps. 'alias-fold' = TS DEEP_MODE_BY_CANONICAL only (alias projection, not lexically scored). 'metadata' = resolved by skill membership; no advisor map entry. 'command-bridge' = routed by its /deep:* command, not an advisor map entry.",
  "legacyAdvisorId": "The legacy deep-* skill id the projection maps key on (present for lexical + alias-fold modes only).",
  "advisorDefaultMode": "Marks the default mode a multi-mode legacy id folds to. Never inferred from array order.",
  "legacyAliases": "The TypeScript scorer alias set (aliases.ts SKILL_ALIAS_GROUPS[legacyAdvisorId]) the merged-identity layer keys on; the drift-guard asserts these match it order-insensitive. The Python deep-router uses its own alias set + regex patterns by design (same keys, different values), so the guard only cross-checks that each legacyAdvisorId key also exists in the Python SKILL_ALIAS_GROUPS.",
  "packetSkillName": "The packet's SKILL.md name. Most packets use folder == packetSkillName == deep-<mode> (e.g. deep-research).",
  "driftGuard": ".skilled/skills/system-skilled-advisor/runtime/tests/routing-registry-drift-guard.vitest.ts"
 },
 "extensions": {
  "runtime-loop": {
   "description": "Declares the runtime-loop backend: modes with backendKind 'runtime-loop-type' converge over runtime/, keyed by runtimeLoopType (research|review). Custom backends carry an explicit null runtimeLoopType and name their backend path. runtimeLoopType is never inferred from workflowMode.",
   "runtimeLoopTypes": [
    "research",
    "review"
   ]
  },
  "advisor-projection": {
   "description": "Declares that the advisor keeps hardcoded projection maps (Python DEEP_ROUTING_MODE_BY_KEY, TypeScript DEEP_MODE_BY_CANONICAL) in sync with this registry's advisorRouting projection. The advisor does not read this file at runtime; a CI drift-guard asserts maps == registry projection.",
   "driftGuard": ".skilled/skills/system-skilled-advisor/runtime/tests/routing-registry-drift-guard.vitest.ts"
  }
 },
 "deprecatedModes": [],
 "modes": [
  {
   "workflowMode": "research",
   "runtimeLoopType": "research",
   "backendKind": "runtime-loop-type",
   "packetKind": "workflow",
   "grandfatheredFolderMismatch": false,
   "toolSurface": {
    "allowed": [
     "Read",
     "Write",
     "Edit",
     "Bash",
     "Grep",
     "Glob",
     "Task",
     "WebFetch"
    ],
    "forbidden": [],
    "mutatesWorkspace": true,
    "bashAllowlist": []
   },
   "packet": "deep-research",
   "packetSkillName": "deep-research",
   "command": "/deep:research",
   "agent": "deep-research",
   "artifactRoot": "research/",
   "aliases": [
    "deep-research",
    "research loop",
    "iterative investigation workflow",
    "research convergence detection",
    "autoresearch",
    "it
==== .skilled/skills/system-deep-loop/hub-router.json
{
 "skill": "system-deep-loop",
 "version": "2.3.0.0",
 "routerPolicy": {
  "defaultMode": null,
  "ambiguityDelta": 1,
  "tieBreak": [
   "research",
   "review",
   "loop"
  ],
  "outcomes": {
   "single": "one dominant deep-loop intent routes to one mode",
   "orderedBundle": "clearly separate deep-loop intents route to an ordered mode list",
   "defer": "unclear or contradictory deep-loop intent asks for disambiguation"
  },
  "defaultResource": [
   "ROUTER.md",
   "mode-registry.json"
  ],
  "defaultResourceSemantics": "fallback-only",
  "defaultResourceContract": "A scored route assembles exactly the selected mode's declared resources. defaultResource is consulted only when no mode scores (zero-signal branch), and then only as the defer-time suggestion offered with the disambiguation checklist. It is never a stage-two preamble loaded on every route, and never unioned into a scored route's resource set.",
  "launcherVocabularyClasses": [],
  "discoveryClasses": [
   "hub-identity"
  ],
  "discoveryClassesContract": "Classes listed here are hub discovery/defer evidence only. They are intentionally referenced by NO mode's scoring classes: a prompt naming only the hub (including its former identity) scores zero modes and takes the defer outcome instead of guessing a loop."
 },
 "routerSignals": {
  "research": {
   "weight": 4,
   "classes": [
    "research-aliases"
   ],
   "resources": [
    "deep-research/SKILL.md"
   ]
  },
  "review": {
   "weight": 4,
   "classes": [
    "review-aliases"
   ],
   "resources": [
    "deep-review/SKILL.md"
   ]
  },
  "loop": {
   "weight": 4,
   "classes": [
    "loop-aliases"
   ],
   "resources": [
    "deep-loop/SKILL.md"
   ]
  }
 },
 "vocabularyClasses": {
  "research-aliases": {
   "keywords": [
    "deep-research",
    "deep research",
    "research loop",
    "iterative investigation workflow",
    "research summary",
    "research convergence detection",
    "autoresearch",
    "iterative-research",
    "iterative investigation",
    "investigate why",
    "research convergence",
    "find out everything",
    "this research run",
    "follow-up question frontier",
    "frontier of follow-up questions",
    "iterative research",
    "multi-round research"
   ]
  },
  "review-aliases": {
   "keywords": [
    "deep-review",
    "deep review",
    "before running deep review",
    "review request",
    "review loop",
    "iterative review loop",
    "severity weighted findings",
    "convergence review",
    "release-readiness",
    "deep-review wave",
    "release readiness",
    "deep review of",
    "iterative review",
    "severity findings",
    "review convergence",
    "audit the diff",
    "findings stop changing",
    "review target",
    "sub-targets"
   ]
  },
  "loop-aliases": {
   "keywords": [
    "deep-loop",
    "deep loop mode",
    "/deep:loop",
    "dynamic loop",
    "loop mode",
    "bounded loop",
    "loop contract",
    "loop.md",
    "build a loop",
    "on the fly loop",
    "rotation loop",
    "graph loop",
    "verified loop"
   ]
  },
  "hub-identity": {
   "keywords": [
    "system-deep-loop",
    "deep-loop-workflows",
    "deep loop workflows",
    "deep loop workflow",
    "depth-capped frontier"
   ]
  }
 }
}
> build · deepseek-v4.1-flash
[0m$ [0msed -n 1,140p .skilled/skills/system-deep-loop/deep-loop/README.md
---
title: "deep-loop"
description: "Builds bounded, verified loops in the packet, phase child or goal that owns the work."
trigger_phrases:
  - "deep loop"
  - "dynamic loop mode"
  - "bounded verified loop"
  - "/deep:loop"
version: 1.0.0.0
---

# deep-loop

> Turn a situation into ordered work with explicit verification, state and stop conditions.

---

## 1. OVERVIEW

### At a Glance

| Aspect | What you get |
| --- | --- |
| **Use it for** | A bounded loop tailored to the current situation and its owning goal |
| **Invoke with** | `/deep:loop` |
| **Produces** | A checked `goal.md` Loop row, `loop.md` work table and `loop-state.jsonl` log |
| **Stops on** | `done`, `blocked`, `no_progress` or `capped` |

### What It Does

The `loop` mode builds a bounded work plan in the packet, phase child or goal that owns it. The orchestrator dispatches ready items, verifies outcomes and records each result through `loop.cjs`.

---

## 2. QUICK START

1. Add one `Loop:` row to the `Decisions` table in the owning `goal.md`.
2. Create `loop.md` beside `goal.md` using the six columns in [the loop contract](./references/loop-contract.md).
3. Check the packet:

```bash
node .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs check --packet <packet-dir>
```

4. Repeat `next`, assistant dispatch, verification, `record` and `status` until a stop status is returned.

---

## 3. HOW IT WORKS

| Stage | Action |
| --- | --- |
| **Setup** | Declare a list, rotation or graph shape, cap and no-progress exit. |
| **Check** | Validate the goal decision and loop table before work begins. |
| **Dispatch** | The orchestrator assigns ready items. The script never spawns assistants. |
| **Verify** | Run each item's `verify` command and inspect the evidence. |
| **Record** | Append the actual result with `loop.cjs record`. Verified status requires a command and exit 0. |
| **Status** | Continue on `continue`; stop on `done`, `blocked`, `no_progress` or `capped`. |

The runner returns at most one ready item that mutates files. Read-only ready items may be dispatched together. Keep one mutating writer active per worktree.

### Key Files

| File | Role |
| --- | --- |
| [`SKILL.md`](./SKILL.md) | Mode workflow and operating rules |
| [`ROUTER.md`](./ROUTER.md) | Packet-local resource router |
| [`references/loop-contract.md`](./references/loop-contract.md) | Goal row, table, state and command contract |
| [`scripts/loop.cjs`](./scripts/loop.cjs) | `check`, `next`, `record` and `status` runner |

---

## 4. INTEGRATION & NAVIGATION

### When To Use This Skill

Use it when the current work needs a small, explicit loop with bounded retries and evidence for closure. Use a specialized mode when it already owns the work's lifecycle.

---

## 5. TROUBLESHOOTING

| What you see | Likely cause | Next step |
| --- | --- | --- |
| `check` returns errors | The goal row or table does not match the contract | Fix the named rows and rerun `check` |
| `next` returns no ready work | Dependencies remain open or a stop status was reached | Run `status` and inspect the reason |
| `record` rejects the state log | The log belongs to another packet or worktree | Resume from the original packet and checkout |

---

## 6. FAQ

### Does the runner dispatch assistants?

No. The orchestrator dispatches the ready items. The runner only checks the plan, selects work, records outcomes and reports status.

### What counts as verified?

The declared verification command ran and returned exit code `0`. The record must include that command and exit status.

---

## 7. VERIFICATION

The packet check prints JSON with `ok: true` for a valid contract. Each verified item must also have a recorded verification command that exited `0`.

---

## 8. RELATED DOCUMENTS

- [`SKILL.md`](./SKILL.md) describes the mode workflow.
- [`ROUTER.md`](./ROUTER.md) loads the loop contract for this mode.
- [`references/loop-contract.md`](./references/loop-contract.md) defines packet files and runner behavior.
- [`scripts/loop.cjs`](./scripts/loop.cjs) implements the runner commands.
> build · deepseek-v4.1-flash
[0m$ [0mls .skilled/skills/system-deep-loop/manual-testing-playbook/loop-mode/; sed -n 1,140p .skilled/skills/system-deep-loop/manual-testing-playbook/loop-mode/verified-record-guard.md
check-contract-shape.md
rotation-stop-status.md
single-writer-next.md
verified-record-guard.md
---
id: LM-003
category: loop_mode
stage: runtime
title: "LM-003: Verified Record Guard"
description: "Verify record refuses verified status without --verify-cmd and --exit 0 while preserving loop-state.jsonl."
expected_intent: loop
expected_workflow_mode: loop
expected_leaf_resources: []
version: "1.0.0.0"
---

# LM-003: Verified Record Guard

## 1. OVERVIEW

This scenario verifies that a verified record needs both verification fields and that a refusal leaves the state log unchanged.

---

## 2. SCENARIO CONTRACT

**Realistic user request**: An operator wants to make sure a loop cannot record verified work without proof from a successful command.

**Exact prompt**:
```
Try to record a loop item as verified without a verification command and zero exit status, then confirm the state file is unchanged.
```

**Expected behavior**:
- A failed seed record creates a state file for comparison.
- Each verified record attempt missing either required verification field exits 1.
- The runner reports `verified status requires --verify-cmd and --exit 0`.
- The state file remains byte-identical after every refusal.

---

## 3. TEST EXECUTION

### Preconditions

1. Run the command sequence from the repository root.
2. Git and Node.js are available.
3. The fixture item is a non-repeat item so no area is required.

### Exact Command Sequence

```bash
set -eu
REPO_ROOT="$(git rev-parse --show-toplevel)"
TEMP_ROOT="$(mktemp -d)"
trap 'rm -rf "$TEMP_ROOT"' EXIT
git init -q "$TEMP_ROOT"
cat > "$TEMP_ROOT/goal.md" <<'EOF'
# Goal

## Decisions

| Decision | Choice |
|---|---|
| Loop: list. Cap: at most 1 round. No-progress exit: stop after one pass without progress and report open work. | bounded workflow |
EOF
cat > "$TEMP_ROOT/loop.md" <<'EOF'
| id | after | executor | mutates | evidence bar | verify |
|---|---|---|---|---|---|
| inspect | | local agent | no | findings are recorded | node inspect.cjs |
EOF
node "$REPO_ROOT/.skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs" record --packet "$TEMP_ROOT" --item inspect --status failed
cp "$TEMP_ROOT/loop-state.jsonl" "$TEMP_ROOT/state-before.jsonl"
set +e
node "$REPO_ROOT/.skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs" record --packet "$TEMP_ROOT" --item inspect --status verified
missing_both_status=$?
set -e
printf 'missing_both_exit=%s\n' "$missing_both_status"
test "$missing_both_status" -eq 1
cmp "$TEMP_ROOT/state-before.jsonl" "$TEMP_ROOT/loop-state.jsonl"
printf 'state_unchanged_after_missing_both=yes\n'
set +e
node "$REPO_ROOT/.skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs" record --packet "$TEMP_ROOT" --item inspect --status verified --exit 0
missing_command_status=$?
set -e
printf 'missing_command_exit=%s\n' "$missing_command_status"
test "$missing_command_status" -eq 1
cmp "$TEMP_ROOT/state-before.jsonl" "$TEMP_ROOT/loop-state.jsonl"
printf 'state_unchanged_after_missing_command=yes\n'
set +e
node "$REPO_ROOT/.skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs" record --packet "$TEMP_ROOT" --item inspect --status verified --verify-cmd true
missing_exit_status=$?
set -e
printf 'missing_exit_status=%s\n' "$missing_exit_status"
test "$missing_exit_status" -eq 1
cmp "$TEMP_ROOT/state-before.jsonl" "$TEMP_ROOT/loop-state.jsonl"
printf 'state_unchanged_after_missing_exit=yes\n'
```

### Expected Signals

| Step | Signal |
|---|---|
| 1 | The failed seed record exits 0 and creates `loop-state.jsonl`. |
| 2 | Each verified attempt exits 1 with the verification requirement error. |
| 3 | Each `cmp` succeeds and the matching state-unchanged line prints. |

### Evidence

- The four runner JSON results, three exit statuses and three successful state-file comparisons.

### Pass/Fail Criteria

- **PASS** iff every verified attempt is refused with exit 1 and the state file remains byte-identical after each attempt.
- **FAIL** iff a verified record is appended, a refusal has another exit status or a `cmp` fails.

### Failure Triage

1. If a verified attempt succeeds, inspect the runner's verification option checks.
2. If a state comparison fails, compare the state file before and after the refused record.
3. If the seed record fails, confirm that the goal row and loop table are valid.

---

## 4. SOURCE FILES

- `.skilled/skills/system-deep-loop/deep-loop/references/loop-contract.md`
- `.skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs`
- `.skilled/skills/system-deep-loop/deep-loop/scripts/tests/loop.test.cjs`
- [manual-testing-playbook.md](../manual-testing-playbook.md) - package-level operator guidance.
- [loop-mode.md](../../feature-catalog/loop-mode/loop-mode.md) - catalog entry for the contract and runner.

---

## 5. SOURCE METADATA

- **Critical path**: Yes
- **Destructive**: No
- **Sandbox**: A temporary directory created by `mktemp -d`.
- **Concurrent-safe**: Yes
- **Last validated**: See captured run evidence.
> build · deepseek-v4.1-flash
[0m$ [0mnode - <<'NODE'
const cp=require('node:child_process'), fs=require('node:fs'), os=require('node:os'), path=require('node:path');
const S='.skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs';
const d=fs.mkdtempSync(path.join(os.tmpdir(),'docfindings-'));
fs.writeFileSync(path.join(d,'goal.md'),['### Decisions','','| ID | Decision |','|---|---|','| D1 | Loop: rotation. Cap: 3 rotations. No-progress exit: stop and report after a rotation with no fix. |',''].join('\n'));
fs.writeFileSync(path.join(d,'loop.md'),['| id | after | executor | mutates | evidence bar | verify |','|---|---|---|---|---|---|','| review | | local agent | no | findings are recorded | node review.cjs |','','repeat: review over source files',''].join('\n'));
cp.execFileSync('git',['init','-q'],{cwd:d});
function run(a){const r=cp.spawnSync(process.execPath,[S,...a],{encoding:'utf8'});return {status:r.status,out:r.stdout.trim()};}
console.log('record verified with no findings flags:', run(['record','--packet',d,'--item','review','--status','verified','--area','source files','--verify-cmd','node review.cjs','--exit','0']));
console.log('status after clean-looking record:', run(['status','--packet',d]));
console.log('next:', run(['next','--packet',d]));
NODE
record verified with no findings flags: {
  status: 0,
  out: '{"ts":"2026-12-10T20:52:18.692Z","packet_path":".","worktree":"/private/var/folders/3c/zfqcqsts0kn19cgblj82gqhm0000gn/T/docfindings-ME9BOs","round":1,"item":"review","area":"source files","status":"verified","verify":{"cmd":"node review.cjs","exit":0,"diff_read":false},"findings":null,"repair":null,"note":null}'
}
status after clean-looking record: {
  status: 0,
  out: '{"shape":"rotation","cap":3,"round":2,"items_done":1,"items_total":1,"stop":"done","reason":"the last completed round has no open findings"}'
}
next: { status: 0, out: '{"round":2,"ready":[],"stop":"done"}' }
> build · deepseek-v4.1-flash
[0m$ [0mnode - <<'NODE'
const cp=require('node:child_process'), fs=require('node:fs'), os=require('node:os'), path=require('node:path');
const S='.skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs';
const d=fs.mkdtempSync(path.join(os.tmpdir(),'docreport-'));
fs.writeFileSync(path.join(d,'goal.md'),['### Decisions','','| ID | Decision |','|---|---|','| D1 | Loop: rotation. Cap: 3 rotations. No-progress exit: stop and report after a rotation with no fix. |',''].join('\n'));
fs.writeFileSync(path.join(d,'loop.md'),['| id | after | executor | mutates | evidence bar | verify |','|---|---|---|---|---|---|','| review | | local agent | no | findings recorded | node review.cjs |','| report | review | local agent | yes | report written | node report.cjs |','','repeat: review over source files',''].join('\n'));
cp.execFileSync('git',['init','-q'],{cwd:d});
function run(a){const r=cp.spawnSync(process.execPath,[S,...a],{encoding:'utf8'});return {status:r.status,out:r.stdout.trim()};}
console.log('record review verified zero findings:', run(['record','--packet',d,'--item','review','--status','verified','--area','source files','--verify-cmd','node review.cjs','--exit','0','--p0','0','--p1','0','--fixed','0']).status);
console.log('status:', run(['status','--packet',d]));
console.log('next:', run(['next','--packet',d]));
NODE
record review verified zero findings: 0
status: {
  status: 0,
  out: '{"shape":"rotation","cap":3,"round":2,"items_done":1,"items_total":2,"stop":"done","reason":"the last completed round has no open findings"}'
}
next: { status: 0, out: '{"round":2,"ready":[],"stop":"done"}' }
> build · deepseek-v4.1-flash
[0m$ [0mnode - <<'NODE'
const cp=require('node:child_process'), fs=require('node:fs'), os=require('node:os'), path=require('node:path');
const S='.skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs';
const d=fs.mkdtempSync(path.join(os.tmpdir(),'docprogress-'));
fs.writeFileSync(path.join(d,'goal.md'),['### Decisions','','| ID | Decision |','|---|---|','| D1 | Loop: rotation. Cap: 3 rotations. No-progress exit: stop and report after a rotation with no fix. |',''].join('\n'));
fs.writeFileSync(path.join(d,'loop.md'),['| id | after | executor | mutates | evidence bar | verify |','|---|---|---|---|---|---|','| review | | local agent | no | findings recorded | node review.cjs |','','repeat: review over a, b',''].join('\n'));
cp.execFileSync('git',['init','-q'],{cwd:d});
function run(a){const r=cp.spawnSync(process.execPath,[S,...a],{encoding:'utf8'});return {status:r.status,out:r.stdout.trim()};}
for (const area of ['a','b']) {
  console.log('record', area, run(['record','--packet',d,'--item','review','--status','verified','--area',area,'--verify-cmd','true','--exit','0','--p0','1','--p1','0','--fixed','1']).status);
}
console.log('status after round 1 complete, continue:', run(['status','--packet',d]));
NODE
record a 0
record b 0
status after round 1 complete, continue: {
  status: 0,
  out: '{"shape":"rotation","cap":3,"round":2,"items_done":0,"items_total":2,"stop":"continue","reason":"work remains"}'
}
> build · deepseek-v4.1-flash
[0m$ [0mnode - <<'NODE'
const cp=require('node:child_process'), fs=require('node:fs'), os=require('node:os'), path=require('node:path');
const S='.skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs';
function mk(repeatLine){const d=fs.mkdtempSync(path.join(os.tmpdir(),'docdup-'));fs.writeFileSync(path.join(d,'goal.md'),['### Decisions','','| ID | Decision |','|---|---|','| D1 | Loop: rotation. Cap: 3 rotations. No-progress exit: stop and report after a rotation with no fix. |',''].join('\n'));fs.writeFileSync(path.join(d,'loop.md'),['| id | after | executor | mutates | evidence bar | verify |','|---|---|---|---|---|---|','| inspect | | local agent | no | findings recorded | node inspect.cjs |','','repeat: '+repeatLine,''].join('\n'));cp.execFileSync('git',['init','-q'],{cwd:d});return d;}
function run(d,a){const r=cp.spawnSync(process.execPath,[S,...a],{encoding:'utf8'});return {status:r.status,out:r.stdout.trim()};}
let d=mk('inspect, inspect over a');
console.log('dup item check', run(d,['check','--packet',d]).status);
console.log('dup item record', run(d,['record','--packet',d,'--item','inspect','--status','verified','--area','a','--verify-cmd','true','--exit','0','--p0','0','--p1','0','--fixed','0']).status);
console.log('dup item status', run(d,['status','--packet',d]));

d=mk('inspect over a, a');
console.log('dup area check', run(d,['check','--packet',d]).status);
console.log('dup area record', run(d,['record','--packet',d,'--item','inspect','--status','verified','--area','a','--verify-cmd','true','--exit','0','--p0','0','--p1','0','--fixed','0']).status);
console.log('dup area status', run(d,['status','--packet',d]));
NODE
dup item check 0
dup item record 0
dup item status {
  status: 0,
  out: '{"shape":"rotation","cap":3,"round":2,"items_done":1,"items_total":2,"stop":"done","reason":"the last completed round has no open findings"}'
}
dup area check 0
dup area record 0
dup area status {
  status: 0,
  out: '{"shape":"rotation","cap":3,"round":2,"items_done":2,"items_total":2,"stop":"done","reason":"the last completed round has no open findings"}'
}
> build · deepseek-v4.1-flash
[0m$ [0mnode - <<'NODE'
const lint = require('./.skilled/skills/sk-doc/sk-create-goal/scripts/lint-goal-criteria.cjs');
console.log(Object.keys(lint));
NODE
[
  'getAnchorBody',
  'getGoalSections',
  'getCriterionItems',
  'readGoalCriteria',
  'readLoopCapFindings',
  'rule4DanglingRefs',
  'rule5ExternalFile',
  'classifyCriterion',
  'lintCriterion',
  'walkGoalFiles',
  'lintGoalFile',
  'lintWorkspace',
  'lintPacket',
  'formatLintReport',
  'parseLintArguments',
  'main'
]
[0m$ [0msed -n 1,80p .skilled/skills/sk-doc/sk-create-goal/scripts/README.md 2>/dev/null; node .skilled/skills/sk-doc/sk-create-goal/scripts/lint-goal-criteria.cjs --help 2>&1 | head -20
---
title: "sk-create-goal scripts: goal checker and criteria lint"
description: "Read-only checker and criteria lint for packet goal files, with the node:test suites and fixtures."
trigger_phrases:
  - "check-goal script"
  - "goal conformance checker"
  - "goal template parity test"
  - "goal criteria lint"
version: 1.0.4.0
---

# sk-create-goal scripts: goal checker and criteria lint

---

## 1. OVERVIEW

`scripts/` holds the read-only checker the mode runs before it hands off an authored or revised `goal.md`. It catches five things the system-spec-kit validator does not catch on its own: a phase child with no binding row, leftover template placeholders, a criterion count outside three to seven, a parent over the 4,000-character durable budget and a stray `---` line that closed the frontmatter early.

Beside it sits a criteria lint. Its rules 4 and 5, which the checker does not test, are advisory: each criterion self-contained and checkable without opening another file. Its loop-cap rule is blocking: a review loop that runs until zero P0 or P1 must name a round cap and a no-progress exit.

Current state:

- `check-goal.cjs` reads goal files and never writes one.
- Durable-slice cutting and budget lookup come from the goal hooks' `goal-slice.cjs`, so the checker measures a goal the same way `goal.cjs packet` does.
- Placeholder detection covers system-spec-kit's `goal.md.tmpl` wording and the wording of the three templates in `../assets/`, which the checker reads at load time.
- `lint-goal-criteria.cjs` reads goal files and writes nothing. It exits 1 only for a `loop_cap` finding, so rule 4 and rule 5 rows never block a handoff.
- The lint copies the checker's criterion parser instead of importing it, because the checker exports only packet-level runners. A parity test holds the two to the same criteria count.

---

## 2. DIRECTORY TREE

```text
scripts/
+-- check-goal.cjs               # CLI and exported checks
+-- lint-goal-criteria.cjs       # Criteria rules 4 and 5, blocking loop cap
+-- tests/
|   +-- check-goal.test.cjs      # Positive, negative and unfilled-template controls
|   +-- lint-goal-criteria.test.cjs # All three rules, the walker and parser parity
|   +-- template-parity.test.cjs # Asset templates against goal.md.tmpl
|   `-- fixtures/
|       `-- goal-fixtures.cjs    # Builds the positive and negative packets
`-- README.md
```

---

## 3. KEY FILES

| File | Responsibility |
|---|---|
| `check-goal.cjs` | Runs the five named checks on one packet, or on every active goal with `--all`. Exports `CHECKS`, `checkMissingBindingRows`, `checkPlaceholders`, `checkCriteriaCount`, `checkParentBudget`, `checkFrontmatterFence`, `checkGoalPacket` and `scanCorpus`. |
| `lint-goal-criteria.cjs` | Lints the criteria of one packet, or of every active goal with `--all`, for rules 4 and 5. Skips `z_archive` and counts `scratch` goals apart. Also flags a review loop with no round cap or no-progress exit in the Decisions and Completion Criteria. Prints counts and flagged lines, or JSON with `--json`. Exits 1 when a `loop_cap` row exists, otherwise 0. |
| `tests/check-goal.test.cjs` | Proves the positive fixture passes every check, each negative fixture fails only its named check, and an unfilled copy of each asset template fails the placeholder check. |
| `tests/lint-goal-criteria.test.cjs` | Holds each rule to its pass and fail cases, the walker to its scratch and archive exclusions, the loop-cap rule to real loop wording, the parser to the checker's criteria count and the command line to its exit codes. |
| `tests/template-parity.test.cjs` | Fails when an asset template's fixed text drifts from `goal.md.tmpl` at that template's level. |
| `tests/fixtures/goal-fixtures.cjs` | Writes throwaway goal packets into a temporary directory for the checker tests. |

---

## 4. BOUNDARIES AND FLOW

The checker imports only Node built-ins and `../../../../hooks/goal/lib/goal-slice.cjs`. It reads `goal.md` and the direct phase-child directories of the packet it is given, plus the three asset templates. It changes no file and no session state.

```text
<packet>/goal.md ──▶ goal-slice.cjs (durable slice, budget) ──▶ five checks ──▶ findings + exit code
../assets/goal-*-template.md ──▶ placeholder wording ────┘
```

The lint imports the same `goal-slice.cjs` and nothing else outside Node. It makes no model call and spawns no process.

```text
specs/**/goal.md ──▶ lint-goal-criteria.cjs (rules 4, 5, loop cap) ──▶ report or JSON, exit 0 or 1
```

---

## 5. ENTRYPOINTS

[lint-goal-criteria] ERROR unknown option: --help
> build · deepseek-v4.1-flash
[0m$ [0mnode - <<'NODE'
const lint = require('./.skilled/skills/sk-doc/sk-create-goal/scripts/lint-goal-criteria.cjs');
for (const cap of ['Cap: at most 3 rotations', 'Cap: 3 rotations', 'Round cap: 3 rotations', 'Cap: 3 rounds']) {
  const goal = ['### Decisions','','| ID | Decision |','|---|---|','| D1 | Loop: rotation. '+cap+'. No-progress exit: stop and report after a rotation with no fix. |',''].join('\n');
  const result = lint.readLoopCapFindings(goal);
  console.log(cap, JSON.stringify(result));
}
NODE
Cap: at most 3 rotations {"findings":[],"error":null}
Cap: 3 rotations {"findings":[{"line":5,"missing":["round cap"]}],"error":null}
Round cap: 3 rotations {"findings":[],"error":null}
Cap: 3 rounds {"findings":[{"line":5,"missing":["round cap"]}],"error":null}
> build · deepseek-v4.1-flash
[0m$ [0mnode - <<'NODE'
const loop = require('./.skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs');
for (const row of [
  'Loop: rotation. No-progress exit: stop after one rotation with no fix. Cap: at most 3 rotations.',
  'Loop: rotation. Cap: at most 3 rotations. No-progress exit: stop after one full rotation with no fix.',
  'Loop: rotation. Cap: at most twenty-one rotations. No-progress exit: stop and report.',
]) {
  const goal = ['### Decisions','','| ID | Decision |','|---|---|','| D1 | '+row+' |',''].join('\n');
  const r = loop.parseGoal(goal);
  console.log(row, '=>', JSON.stringify(r));
}
NODE
Loop: rotation. No-progress exit: stop after one rotation with no fix. Cap: at most 3 rotations. => {"shape":"rotation","cap":1,"errors":[]}
Loop: rotation. Cap: at most 3 rotations. No-progress exit: stop after one full rotation with no fix. => {"shape":"rotation","cap":3,"errors":[]}
Loop: rotation. Cap: at most twenty-one rotations. No-progress exit: stop and report. => {"shape":"rotation","cap":1,"errors":[]}
> build · deepseek-v4.1-flash
[0m$ [0mnode - <<'NODE'
const cp=require('node:child_process'), fs=require('node:fs'), os=require('node:os'), path=require('node:path');
const S='.skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs';
const d=fs.mkdtempSync(path.join(os.tmpdir(),'docnoexit-'));
fs.writeFileSync(path.join(d,'goal.md'),['### Decisions','','| ID | Decision |','|---|---|','| D1 | Loop: list. Cap: 3 rounds. No-progress exit: none. |',''].join('\n'));
fs.writeFileSync(path.join(d,'loop.md'),['| id | after | executor | mutates | evidence bar | verify |','|---|---|---|---|---|---|','| inspect | | local agent | no | findings recorded | node inspect.cjs |',''].join('\n'));
const r=cp.spawnSync(process.execPath,[S,'check','--packet',d],{encoding:'utf8'});
console.log(r.status, r.stdout.trim());
NODE
0 {"ok":true,"shape":"list","cap":3,"items":[{"id":"inspect","after":[],"executor":"local agent","mutates":false,"evidenceBar":"findings recorded","verify":"node inspect.cjs"}],"repeat":null}
> build · deepseek-v4.1-flash
Reviewed `.skilled/skills/system-deep-loop/deep-loop/SKILL.md` and `.skilled/skills/system-deep-loop/deep-loop/references/loop-contract.md` against `loop.cjs` and the phase 3 spec. Baseline `node --test .skilled/skills/system-deep-loop/deep-loop/scripts/tests/` passes 43/43; the findings below come from temporary-packet probes.

- [P0] `.skilled/skills/system-deep-loop/deep-loop/references/loop-contract.md:94` - The record syntax makes `--p0/--p1/--fixed` optional and the state schema (line 78) permits `findings:null`, but the rotation `done`/`no_progress` rules (lines 107-108) are computed only from those counts; a rotation verified row without them is treated as a clean round, so the loop reports `done` and drops open findings. The command fix now always supplies counts, but the contract still documents them as optional. - Rotation with `repeat: review over source files`; record `review`/`source files` verified with `--verify-cmd "node review.cjs" --exit 0` and no finding flags while the review found a P1; `status` prints `{"stop":"done","reason":"the last completed round has no open findings","items_done":1,"items_total":1}` and `next` returns `ready:[]`; the P1 is lost.

- [P1] `.skilled/skills/system-deep-loop/deep-loop/references/loop-contract.md:104` - "`blocked` when an item's latest row is `failed`" is false for repeat items: the runner checks the latest row for each `(item, area)` pair, so a failed row in one area stays blocking even after another area is verified and is the item's globally latest row. - Rotation with `repeat: inspect, fix over a, b`; record `inspect/a` verified, `fix/a` failed, `inspect/b` verified, `fix/b` verified; `status` prints `{"stop":"blocked","reason":"latest row for fix is failed"}` and `next` returns `ready:[]`, although the latest row in the state file for `fix` is `fix/b` verified.

- [P1] `.skilled/skills/system-deep-loop/deep-loop/references/loop-contract.md:20` - The cap rule takes the first number word or digit immediately before a unit anywhere in the row, not the number in the `Cap:` phrase; a no-progress exit that mentions a rotation before the cap supplies the cap. - Goal row `Loop: rotation. No-progress exit: stop after one rotation with no fix. Cap: at most 3 rotations.` makes `parseGoal` return `cap: 1`, so a loop intended for three rotations stops capped after one; the same row with `Cap: at most 3 rotations` first returns `cap: 3`.

- [P1] `.skilled/skills/system-deep-loop/deep-loop/references/loop-contract.md:30` - The repeat line has no uniqueness rule for areas or item ids; the runner counts duplicate areas/items as separate units, but one row satisfies `areas.every`/`isRepeatUnitDone` for both copies, so `status` can report `done` while only one unit ran. - `repeat: inspect over a, a`; `record --item inspect --status verified --area a --verify-cmd true --exit 0 --p0 0 --p1 0 --fixed 0`; `status` prints `{"stop":"done","items_done":2,"items_total":2}` after only one area unit was executed. `repeat: inspect, inspect over a` instead reports `done` with `items_done:1` of `items_total:2`.

- [P2] `.skilled/skills/system-deep-loop/deep-loop/references/loop-contract.md:107` - The rotation `done` rule considers only the last completed round's findings; a non-repeat item whose `after` dependency is a repeat item is declared ready by the `next` rules but is never returned once `stop` becomes `done` and clears `ready`. - Rotation with `repeat: review over source files` plus non-repeat `report` after `review`; record `review/source files` verified with `--p0 0 --p1 0 --fixed 0`; `status` prints `{"stop":"done","items_done":1,"items_total":2}` and `next` returns `ready:[]`; `report` never runs. (Same gap the runner review recorded as P2.)

- [P2] `.skilled/skills/system-deep-loop/deep-loop/references/loop-contract.md:26` - The table rules require six columns but no data row; a header-only table passes `check` and immediately reports `done` with zero items. - Goal `Loop: list` with `loop.md` containing only the header and separator: `check` prints `{"ok":true,"shape":"list","cap":3,"items":[],"repeat":null}` and `status` prints `{"stop":"done","items_total":0}`.

- [P2] `.skilled/skills/system-deep-loop/deep-loop/references/loop-contract.md:84` - "All runner commands validate `goal.md` and `loop.md` first" is false for `record`: `parseRunnerArgs` runs before `checkPacket`, so an invalid contract plus an unknown flag exits 2 with a usage error instead of 1 with the contract errors. - Packet with no cap plus `record --item inspect --status failed --bogus` exits 2 with the usage error; the same record without `--bogus` exits 1 with "must include a cap".

- [P2] `.skilled/skills/system-deep-loop/deep-loop/references/loop-contract.md:90` - The contract documents only that non-repeat items wait for their dependencies; it omits the spec rule (`003-runner/spec.md:90`) that a repeat item can depend on a non-repeat item and waits for it. - Rotation with non-repeat `setup` and `inspect` with `after: setup`: the first `next` returns only `setup`, then `inspect/source files`; the contract's `next` section does not state this rule.

- [P2] `.skilled/skills/system-deep-loop/deep-loop/references/loop-contract.md:102` - The contract says a rotation's `round` is completed rounds plus one but never defines a completed round (every repeat item verified for every area in that round); progress also resets to the new round, so after completing round 1 with `continue`, `items_done` drops to 0. - Rotation with `repeat: review over a, b`; record both areas verified with `--p0 1 --p1 0 --fixed 1`; `status` prints `{"round":2,"items_done":0,"items_total":2,"stop":"continue"}` even though two units were verified in round 1.

- [P2] `.skilled/skills/system-deep-loop/deep-loop/references/loop-contract.md:20` - The contract says the row gives a no-progress exit but never defines the exit's required content; the checker's `LOOP_EXIT_PATTERN` matches the label alone, so a row that names no exit passes. - `Loop: list. Cap: 3 rounds. No-progress exit: none.` returns `{"ok":true}` from `check` (and the goal lint also passes).

- [P2] `.skilled/skills/system-deep-loop/deep-loop/references/loop-contract.md:20` - The cap definition accepts `Cap: 3 rotations`, and `loop.cjs check` exits 0, but `lint-goal-criteria.cjs` requires a qualifier (`at most`, `no more than`, `up to`, `maximum of`, `cap at/of`) or `Round cap`; the same goal row is a blocking `loop_cap` finding. - Goal row `Loop: rotation. Cap: 3 rotations. No-progress exit: stop and report after a rotation with no fix.` passes `loop.cjs check` but `lint-goal-criteria.cjs` exits 1 with `missing:["round cap"]`.

- [P2] `.skilled/skills/system-deep-loop/deep-loop/SKILL.md:62` - The run sequence says a verified record needs `--verify-cmd` and `--exit 0` but omits the `--area` requirement for repeat items and the finding counts for rotation records; a literal follower is refused or records a null-findings round. - `record --item review --status verified --verify-cmd "node review.cjs" --exit 0` for a repeat item exits 1 with "repeat item requires --area"; adding `--area` without counts reaches the P0 path above.

COUNTS p0=1 p1=3
