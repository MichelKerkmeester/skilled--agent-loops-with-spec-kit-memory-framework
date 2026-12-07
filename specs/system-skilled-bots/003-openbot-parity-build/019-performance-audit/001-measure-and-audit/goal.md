---
title: "Goal: Phase 19.1: measure-and-audit"
description: "The durable directive this packet executes against and the criteria that decide when it is done."
trigger_phrases:
  - "measure and audit goal"
importance_tier: "important"
contextType: "planning"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/003-openbot-parity-build/019-performance-audit/001-measure-and-audit"
    last_updated_at: "2026-12-01T14:00:00Z"
    last_updated_by: "019-plan"
    recent_action: "Authored the durable directive"
    next_safe_action: "Execute against the completion criteria"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "019-plan-001-goal"
      parent_session_id: null
    completion_pct: 100
    open_questions: []
    answered_questions: []
---
# Goal: Phase 19.1: measure-and-audit

<!-- SPECKIT_TEMPLATE_SOURCE: goal | v2.2 -->
<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->
<!-- GOAL_AUTHORING: .skilled/skills/sk-doc/sk-create-goal/SKILL.md -->

---

<!-- ANCHOR:directive -->
## 1. DURABLE DIRECTIVE

**Objective:** Give the operator one measured RAM and CPU baseline over the runtime, the long-lived jobs, the screen and the test suites, and one ranked list of improvements with evidence and plan seeds from 13 fan-out iterations on Vibe deepseek-flash and Fable 5.2 high, as child 001 of phase 19.

### Decisions

Frozen choices. Changing one is an amendment.

| ID | Decision |
|----|----------|
| D1 | The product is read only. The harness and the baseline live in `001-measure-and-audit/scratch/`, the research in `001-measure-and-audit/research/`, and the workflow's own bounded writes stay in this folder's `spec.md` and `implementation-summary.md`. |
| D2 | Every number comes with the command that produced it, the head sha, the machine load (`uptime`) and the repeat count. A single run is never a finding: report a median of at least 3 runs. |
| D3 | No measurement touches the host: no real `launchctl`, `brew`, network or keychain call and no write to the real state root or `~/Library/LaunchAgents`. Long-lived jobs run in-process or as child processes against temp state roots. |
| D4 | Exactly 13 iterations in two lineages: 12 on `vibe`, `cli-mistral-vibe` with `deepseek-flash` at its fixed max, and 1 on `fable`, `cli-claude-code` with `claude-fable-5-2` at `high` and `--sandbox-mode=danger-full-access`. The 12 is the coordinator's revisable default (Q054). |
| D5 | The run is the one `/deep:research:auto` command in `plan.md` section 3, with `--stop-policy=max-iterations` and one `--executor` group per lineage and no `--depth-mode`, so its config records `default`. It starts only after the baseline exists, and T002 probes the Fable id first. |
| D6 | A dropped Vibe lineage re-runs first on Vibe `deepseek-flash`, then on `llmgateway/deepseek-v4.1-flash-1017` through `cli-pi` at `max` for the same 12 iterations, as `plan.md` section 7 says. |
| D7 | Every full suite, soak and release build runs through `suite-lock.sh`. The two-drain chain case and its `afterEach(cleanupTemp)` hook are re-measured, and the record says whether the head holds the 018.011 follow-up of Q056. |
| D8 | The sources are the baseline, the code and web search through the Fable lineage. Product claims cite file:line, web claims their URL and numbers their baseline case id. |
| D9 | No row lets a bot start, queue, schedule or answer another bot, and none reopens the build goal's D1 to D6: no desktop app, no research skip list and no browser computer per bot. |

<!-- /ANCHOR:directive -->

---

<!-- ANCHOR:completion -->
## 3. COMPLETION CRITERIA

- [ ] `for s in runtime jobs screen suites; do rg -c "^\| [a-z0-9-]+ \| $s \|" specs/system-skilled-bots/003-openbot-parity-build/019-performance-audit/001-measure-and-audit/scratch/baseline.md; done` prints four counts each at least `1`, `for c in cli-help cli-status-json cli-drain-empty bot-run-stub queue-drain-10 soak-intake-idle soak-listener-idle ui-idle ui-inbox-large ui-redraw ui-dead-tty npm-suite cargo-suite chain-file; do rg -q "^\| $c \|" specs/system-skilled-bots/003-openbot-parity-build/019-performance-audit/001-measure-and-audit/scratch/baseline.md || echo "missing $c"; done` prints nothing, and `rg -c '^\| [a-z0-9-]+ \| [a-z]+ \|([^|]+\|){3} [12] \|' specs/system-skilled-bots/003-openbot-parity-build/019-performance-audit/001-measure-and-audit/scratch/baseline.md` prints nothing.
- [ ] `rg -c -e launchctl -e 'brew ' -e '/usr/bin/security' -e 'https?://' -e LaunchAgents specs/system-skilled-bots/003-openbot-parity-build/019-performance-audit/001-measure-and-audit/scratch/harness` prints nothing, and `node -e "const os=require('os'),l=require('fs').readFileSync('specs/system-skilled-bots/003-openbot-parity-build/019-performance-audit/001-measure-and-audit/scratch/baseline.jsonl','utf8').trim().split('\n').map(JSON.parse);console.log(l.length>0&&l.every(r=>r.stateRoot.startsWith(os.tmpdir())))"` prints `true`.
- [ ] `node -e "const c=require('./specs/system-skilled-bots/003-openbot-parity-build/019-performance-audit/001-measure-and-audit/research/deep-research-config.json');console.log(c.stopPolicy,c.antiConvergence.depthMode,c.fanout.executors.map(e=>[e.label,e.kind,e.model,e.reasoningEffort||'-',e.iterations].join(' ')).join(', '))"` prints `max-iterations default vibe cli-mistral-vibe deepseek-flash - 12, fable cli-claude-code claude-fable-5-2 high 1`, or the same line with `pi-fallback cli-pi deepseek-v4.1-flash-1017 max 12` in place of the `vibe` entry after the fallback, and `rg -c -e '^\| fable \| cli-claude-code \| claude-fable-5-2 \| high \| 1 \|' -e '^\| (vibe \| cli-mistral-vibe \| deepseek-flash|pi-fallback \| cli-pi \| deepseek-v4.1-flash-1017) \| max \| 12 \|' specs/system-skilled-bots/003-openbot-parity-build/019-performance-audit/001-measure-and-audit/implementation-summary.md` prints `2`.
- [ ] `node -e "const fs=require('fs'),d='specs/system-skilled-bots/003-openbot-parity-build/019-performance-audit/001-measure-and-audit/research/';const r=require('./'+d+'findings-registry.json'),f=require('./'+d+'lineages/fable/findings-registry.json');const n=fs.readdirSync(d+'lineages').reduce((s,l)=>s+fs.readdirSync(d+'lineages/'+l+'/iterations').filter(x=>/^iteration-[0-9]{3}[.]md$/.test(x)).length,0);console.log(r.metrics.iterationsCompleted,f.metrics.iterationsCompleted,n)"` prints `13 1 13`.
- [ ] `rg -c '^\| ID \| Opportunity \| Area \| Value \| Cost \| Evidence \| Plan seed \|$' specs/system-skilled-bots/003-openbot-parity-build/019-performance-audit/001-measure-and-audit/research/research.md` prints `1`, and `rg -c '^\| PF-[0-9]{2} \|' specs/system-skilled-bots/003-openbot-parity-build/019-performance-audit/001-measure-and-audit/research/research.md`, `rg -c '^\| PF-[0-9]{2} \|([^|]*[^| ][^|]*\|){6}$' specs/system-skilled-bots/003-openbot-parity-build/019-performance-audit/001-measure-and-audit/research/research.md`, `rg -c '^\| PF-[0-9]{2} \|[^|]+\| (runtime|jobs|screen|suites) \| [HML][a-z]+ \| [SML] \|' specs/system-skilled-bots/003-openbot-parity-build/019-performance-audit/001-measure-and-audit/research/research.md` and `rg -c '^\| PF-[0-9]{2} \|([^|]+\|){4}[^|]*(SOURCE: [^|]+:[0-9]|https?://|baseline)' specs/system-skilled-bots/003-openbot-parity-build/019-performance-audit/001-measure-and-audit/research/research.md` print the same number of at least `1`.
- [ ] `rg -c --include-zero -i '^\| PF-[0-9]{2} \|.*(desktop app|skip list|browser computer|another bot|bot-to-bot)' specs/system-skilled-bots/003-openbot-parity-build/019-performance-audit/001-measure-and-audit/research/research.md` prints `0`, and `git status --porcelain | rg -c --include-zero -v -e '^.. specs/system-skilled-bots/003-openbot-parity-build/019-performance-audit/001-measure-and-audit/' -e '^.. specs/system-skilled-bots/003-openbot-parity-build/019-performance-audit/[a-z-]+[.]json$' -e '^.. specs/system-skilled-bots/003-openbot-parity-build/[a-z-]+[.]json$'` prints `0`.
- [ ] `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh specs/system-skilled-bots/003-openbot-parity-build/019-performance-audit/001-measure-and-audit --strict` prints `RESULT: PASSED`, and `rg -c '\| Unmet \|' specs/system-skilled-bots/003-openbot-parity-build/019-performance-audit/001-measure-and-audit/acceptance-criteria.md` prints nothing.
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
| Goal authored | Done | `node .skilled/skills/sk-doc/sk-create-goal/scripts/check-goal.cjs specs/system-skilled-bots/003-openbot-parity-build/019-performance-audit/001-measure-and-audit` prints `RESULT: PASSED` |

### Deviations and findings

| Item | Note |
|------|------|
| Criteria merge acceptance rows | Criterion 1 carries AC-003 and AC-004, 2 is AC-002, 3 is AC-005, 4 is AC-006, 6 carries AC-010 and AC-011 and 7 is AC-012. 5 carries AC-007 and AC-008's counts, and criterion 7 carries AC-008's per-surface check. AC-001, the probes, rides in D5 and AC-009, the sources, in D8, because the goal sits at its seven-criterion cap |
| Count source | On a fan-out the root keeps no iteration state log, so criterion 4 reads the merged `findings-registry.json`, which sums each lineage's own count, and the Fable lineage's registry |
| Chain cleanup seed fact | The coordinator added on 2026-12-01 that the two-drain chain case timed out twice in full locked runs with its cleanup hook at the 10 s limit, so D7 names it |
| Chain case fix | Q056 of 2026-12-01: a probe found a test defect, and a post-merge follow-up to 018.011 moves the cleanup into each round, sets a 180 s case timeout and kills the followers on abort. D7 now re-measures the case rather than asking the research for its cause. The coordinator's update |
| Default depth mode | D5 passes no `--depth-mode`, so both lineages see the whole topic and the config records `default`. A review fix by the coordinator on 2026-12-01 |
<!-- /ANCHOR:log -->
