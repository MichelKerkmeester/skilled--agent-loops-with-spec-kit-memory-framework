---
title: "Goal: Phase 16.4: claude-code-ui-parity"
description: "The durable directive this packet executes against and the criteria that decide when it is done."
trigger_phrases:
  - "claude code ui parity goal"
importance_tier: "important"
contextType: "planning"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/003-openbot-parity-build/016-improvement-research/004-claude-code-ui-parity"
    last_updated_at: "2026-11-29T21:30:00Z"
    last_updated_by: "016-am2"
    recent_action: "Met every completion criterion"
    next_safe_action: "Operator confirms or revises the auto-approved key map"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "016-am2-004-goal"
      parent_session_id: null
    completion_pct: 100
    open_questions: []
    answered_questions: []
---
# Goal: Phase 16.4: claude-code-ui-parity

<!-- SPECKIT_TEMPLATE_SOURCE: goal | v2.2 -->
<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->
<!-- GOAL_AUTHORING: .skilled/skills/sk-doc/sk-create-goal/SKILL.md -->

---

<!-- ANCHOR:directive -->
## 1. DURABLE DIRECTIVE

**Objective:** Give the operator a reviewed and approved Claude Code parity target for the terminal app, ranked UI rows from 5 Fable 5.2 medium research iterations turned into one interaction spec and one key map, as child 004 of phase 16.

### Decisions

Frozen choices. Changing one is an amendment.

| ID | Decision |
|----|----------|
| D1 | Read-only on the product. The research writes only under `004-claude-code-ui-parity/research/`, the spec and the review only under `004-claude-code-ui-parity/design/`, and the workflow's bounded writes stay in this folder's `spec.md` and `implementation-summary.md`. |
| D2 | One `/deep:research:auto` run, the command in `plan.md` section 3: a plain `cli-claude-code` executor run on `claude-fable-5-2` at `medium` with `--sandbox-mode=danger-full-access`, `--max-iterations=5`, `--depth-mode=expansive` and `--stop-policy=max-iterations`. |
| D3 | A Fable failure on quota or auth stops this child and is reported. The model never changes. |
| D4 | Three sources: the bots-tui crate, the packet design docs with the USER-GUIDE and the 018 plan, and Claude Code's public docs. Product claims cite file:line and web claims their URL. |
| D5 | Mirror Claude Code's interaction patterns. Copy no Anthropic branding, logos or wording. |
| D6 | A Fable 5.2 high agent writes `design/interaction-spec.md` and `design/key-map.md`. A fresh Opus high agent writes `design/review.md`. On REVISE, one Fable high revision pass and one Opus high re-check. |
| D7 | `design/key-map.md` replaces the key-map delta 018 child 009 plans, and binds only once its Approved row reads Met. |
| D8 | No row reopens the build goal's D1 to D6. |
| D9 | No recommendation may let a bot start, queue, schedule or answer another bot. |

<!-- /ANCHOR:directive -->

---

<!-- ANCHOR:completion -->
## 3. COMPLETION CRITERIA

- [x] `node -e "const c=require('./specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/004-claude-code-ui-parity/research/deep-research-config.json');console.log(c.maxIterations,c.stopPolicy,c.antiConvergence.depthMode,c.executor.kind,c.executor.model,c.executor.reasoningEffort,c.executor.sandboxMode)"` prints `5 max-iterations expansive cli-claude-code claude-fable-5-2 medium danger-full-access`, and `node -e "const fs=require('fs'),d='specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/004-claude-code-ui-parity/research/';console.log(require('./'+d+'findings-registry.json').metrics.iterationsCompleted,fs.readdirSync(d+'iterations').filter(x=>/^iteration-[0-9]{3}[.]md$/.test(x)).length)"` prints `5 5`, and `rg -c '^\| research \| cli-claude-code \| claude-fable-5-2 \| medium \| 5 iterations' specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/004-claude-code-ui-parity/implementation-summary.md` prints `1`.
- [x] `rg -c '^\| ID \| Opportunity \| Area \| Value \| Cost \| Evidence \| Plan seed \|$' specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/004-claude-code-ui-parity/research/research.md` prints `1`, and `rg -c '^\| UI-[0-9]{2} \|([^|]*[^| ][^|]*\|){6}$' specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/004-claude-code-ui-parity/research/research.md` prints the same number of at least `1` as `rg -c '^\| UI-[0-9]{2} \|' specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/004-claude-code-ui-parity/research/research.md`, and `rg -c '^\| UI-[0-9]{2} \|([^|]+\|){2} [HML][a-z]+ \| [SML] \|' specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/004-claude-code-ui-parity/research/research.md`, `rg -c '^\| UI-[0-9]{2} \| Claude Code: [^|]*Ours: [^|]*Target: [^|]*\|' specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/004-claude-code-ui-parity/research/research.md`, `rg -c '^\| UI-[0-9]{2} \|([^|]+\|){4}[^|]*SOURCE: \.skilled/crates/bots-tui/[^|]+:[0-9]' specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/004-claude-code-ui-parity/research/research.md`, `rg -c '^\| UI-[0-9]{2} \|([^|]+\|){4}[^|]*https://' specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/004-claude-code-ui-parity/research/research.md` and `rg -c '^\| UI-[0-9]{2} \|([^|]+\|){5} 018 child: (001|003|009|013|new crate task)\. Key map: (changes|unchanged)\.' specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/004-claude-code-ui-parity/research/research.md` each print the row count the third command printed.
- [x] `rg -c 'bots-tui/' specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/004-claude-code-ui-parity/research/research.md`, `rg -c '003-terminal-screen/' specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/004-claude-code-ui-parity/research/research.md`, `rg -c 'plan-018-fable.md' specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/004-claude-code-ui-parity/research/research.md` and `rg -c 'https://' specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/004-claude-code-ui-parity/research/research.md` each print at least `1`, and `rg -c --include-zero -i '^\| UI-[0-9]{2} \|.*(desktop app|skip list|browser computer|starts? another bot|queues? another bot|schedules? another bot|answers? another bot|bot-to-bot)' specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/004-claude-code-ui-parity/research/research.md` prints `0`.
- [x] `rg -c '^## [1-6]\. (Approval prompt|Prompt box|Slash menu|Shortcuts help|Esc and Ctrl\+C|Status line)$' specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/004-claude-code-ui-parity/design/interaction-spec.md` prints `6`, and `rg -c '^Frame: .+ at 80x24$' specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/004-claude-code-ui-parity/design/interaction-spec.md` and `rg -c '^Frame: .+ at 24x8$' specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/004-claude-code-ui-parity/design/interaction-spec.md` each print at least `6`, and `diff <(rg -o '^\| UI-[0-9]{2} ' specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/004-claude-code-ui-parity/research/research.md | sort -u) <(rg -o '^\| UI-[0-9]{2} ' specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/004-claude-code-ui-parity/design/interaction-spec.md | sort -u)` prints nothing and exits 0.
- [x] `rg -c '^\| Key \| Context \| Action \| Source \|$' specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/004-claude-code-ui-parity/design/key-map.md` prints `1`, and `tail -n 1 specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/004-claude-code-ui-parity/design/key-map.md` prints `| **Approved** | Met |`, and `node -e "const fs=require('fs');const r=fs.readFileSync('specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/004-claude-code-ui-parity/research/research.md','utf8'),k=fs.readFileSync('specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/004-claude-code-ui-parity/design/key-map.md','utf8');console.log([...r.matchAll(/^\| (UI-[0-9]{2}) \|.*Key map: changes/gm)].map(m=>m[1]).filter(i=>!k.includes(i)).length)"` prints `0`, and `rg -c '^\| \*\*Approved on\*\* \| 2026-' specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/004-claude-code-ui-parity/design/key-map.md` prints `1`, and `rg -c '^\| approval \| cli-mistral-vibe \| deepseek-flash \| max \|' specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/004-claude-code-ui-parity/implementation-summary.md` prints `1`.
- [x] `rg -c '^Final verdict: PASS$' specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/004-claude-code-ui-parity/design/review.md` prints `1`, and `rg -c '^Final verdict: ' specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/004-claude-code-ui-parity/design/review.md` prints `1`, and `rg -c '^\| spec \| agent \| fable \| high \|' specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/004-claude-code-ui-parity/implementation-summary.md` and `rg -c '^\| review \| opus-high \| opus \| high \|' specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/004-claude-code-ui-parity/implementation-summary.md` each print `1`.
- [x] `git status --porcelain | rg -c --include-zero -v '^.. specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/'` prints `0`, and `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/004-claude-code-ui-parity --strict` prints `RESULT: PASSED`, and `rg -c '\| Unmet \|' specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/004-claude-code-ui-parity/acceptance-criteria.md` prints nothing.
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
| Goal authored | Done | `node .skilled/skills/sk-doc/sk-create-goal/scripts/check-goal.cjs specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/004-claude-code-ui-parity` prints `RESULT: PASSED` |
| Research run | Done | Five Fable 5.2 medium iterations, stopped on `maxIterationsReached`. The registry reads `5` and `research/research.md` ranks 32 UI rows |
| Spec, review and approval | Done | `design/review.md` ends `Final verdict: PASS` and `design/key-map.md` ends with the Approved row reading Met, as an auto-decision for the operator to confirm |

### Deviations and findings

| Item | Note |
|------|------|
| The scaffold that a stopped earlier run left in this folder is kept | It was the raw `create.sh` output, all files written in one second with no content filled, and re-running append mode would have made 005 |
| The run is a plain `cli-claude-code` executor run with `--max-iterations=5` | The workflow routes zero or one `--executor` group to the single-executor path, and a direct call of the fan-out runner that expands to one research lineage is refused, so the form the workflow accepts is the plain `cli-claude-code` executor run |
| 018's screen facts come from `plan-018-fable.md` | 018 is uncommitted in another unit's worktree, which this unit does not read |
| 009's delta was approved by the operator | It was approved by the operator on 2026-11-29 (Q040); `design/key-map.md` supersedes it, and keeps every key it approved. Corrected on 2026-11-30 from the 018 plan unit, a logged cross-folder edit |
| The 016 goal's two 003 record criteria merge into one, and the new 004 criterion takes the freed slot | The goal checker allows three to seven criteria and the parent already had seven |
| A second revision pass and a second re-check ran | D6 allows one of each. The first re-check failed on UR-12, a P1, so the top orchestrator ran a second short Fable high revision and a fresh Opus high re-check, which returned PASS |
| The top orchestrator applied UR-14 itself | One P2 wording fix at `design/interaction-spec.md:838`, raised by the second re-check |
| The key map approval is an auto-decision | The top orchestrator approved it under the operator's overnight standing order of 2026-11-29. It is open for the operator to confirm or revise |
<!-- /ANCHOR:log -->
