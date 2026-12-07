---
title: "Goal: Phase 16.6: terminal-ux-research"
description: "The durable directive this packet executes against and the criteria that decide when it is done."
trigger_phrases:
  - "terminal ux research goal"
importance_tier: "important"
contextType: "planning"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/003-openbot-parity-build/016-improvement-research/006-terminal-ux-research"
    last_updated_at: "2026-12-02T03:00:00Z"
    last_updated_by: "016-am3"
    recent_action: "Closed the child after the Fable review passed"
    next_safe_action: "Await the coordinator's merge of the unit branch"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "016-am3-goal"
      parent_session_id: null
    completion_pct: 100
    open_questions: []
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: goal | v2.2 -->
# Goal: Phase 16.6: terminal-ux-research

<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->
<!-- GOAL_AUTHORING: .skilled/skills/sk-doc/sk-create-goal/SKILL.md -->

---

<!-- ANCHOR:directive -->
## 1. DURABLE DIRECTIVE

**Objective:** Give the operator a reviewed, ranked list of TX rows that bring the bots-tui terminal app closer in UI and UX to Claude Code and the best terminal UIs in the context repos and online, from 10 Vibe deepseek-flash and 5 Opus 5.5 medium research iterations, as child 006 of phase 16.

### Decisions

Frozen choices. Changing one is an amendment.

| ID | Decision |
|----|----------|
| D1 | Read-only on the product. The research writes only under `006-terminal-ux-research/research/`, the review only `research/review.md`, and the workflow's bounded writes stay in this folder's `spec.md` and `implementation-summary.md`. |
| D2 | One `/deep:research:auto` fan-out run, the command in `plan.md` section 3: `vibe` on `cli-mistral-vibe` with `deepseek-flash` for 10 iterations, and `opus` on `cli-claude-code` with `claude-opus-5-5` at `medium` and `--sandbox-mode=danger-full-access` for 5, with `--depth-mode=expansive` and `--stop-policy=max-iterations`. |
| D3 | An Opus failure on quota or auth stops this child and is reported. The model never changes. A dropped Vibe lineage reruns on Vibe, then on `cli-pi`. |
| D4 | Sources: the bots-tui crate, the 004 interaction spec and key map, the 018 children that built them, Claude Code's public docs, the nine context repos and open-source terminal UIs online. Product claims cite a `.skilled` path:line, repo claims a context path:line and web claims a URL. |
| D5 | Mirror interaction patterns only. No Anthropic branding, logos or wording. A lift comes only from an MIT or Apache-2.0 source, with its notice. |
| D6 | One Fable 5.2 medium peer review writes `research/review.md`. On REVISE, Vibe workers fix `research/research.md` and the same reviewer re-checks, until `Final verdict: PASS`. |
| D7 | No row reopens the build goal's D1 to D6. |
| D8 | No recommendation may let a bot start, queue, schedule or answer another bot. |

<!-- /ANCHOR:directive -->

---

<!-- ANCHOR:completion -->
## 3. COMPLETION CRITERIA

- [x] `node -e "const c=require('./specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/006-terminal-ux-research/research/deep-research-config.json');console.log(c.stopPolicy,c.antiConvergence.depthMode,c.fanout.executors.map(e=>[e.label,e.kind,e.model,e.reasoningEffort||'none',e.iterations].join(':')).join(' '))"` prints `max-iterations expansive vibe:cli-mistral-vibe:deepseek-flash:none:10 opus:cli-claude-code:claude-opus-5-5:medium:5`, and `node -e "const fs=require('fs'),d='specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/006-terminal-ux-research/research/',g=p=>require('./'+d+p+'findings-registry.json').metrics.iterationsCompleted,n=l=>fs.readdirSync(d+'lineages/'+l+'/iterations').filter(x=>/^iteration-[0-9]{3}[.]md$/.test(x)).length;console.log(g(''),g('lineages/vibe/'),g('lineages/opus/'),n('vibe'),n('opus'))"` prints `15 10 5 10 5`, and `rg -c '^\| research \| cli-mistral-vibe \| deepseek-flash \| max \| 10 iterations, maxIterationsReached' specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/006-terminal-ux-research/implementation-summary.md` and `rg -c '^\| research \| cli-claude-code \| claude-opus-5-5 \| medium \| 5 iterations, maxIterationsReached' specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/006-terminal-ux-research/implementation-summary.md` each print `1`, and `rg -c '"stopReason":"maxIterationsReached"' specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/006-terminal-ux-research/research/lineages/vibe/deep-research-state.jsonl specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/006-terminal-ux-research/research/lineages/opus/deep-research-state.jsonl` prints a count of at least `1` for each of the two files.
- [x] `rg -c '^\| ID \| Opportunity \| Area \| Value \| Cost \| Evidence \| Plan seed \|$' specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/006-terminal-ux-research/research/research.md` prints `1`, and `rg -c '^\| TX-[0-9]{2} \|([^|]*[^| ][^|]*\|){6}$' specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/006-terminal-ux-research/research/research.md` prints the same number of at least `15` as `rg -c '^\| TX-[0-9]{2} \|' specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/006-terminal-ux-research/research/research.md`, and `rg -c '^\| TX-[0-9]{2} \|([^|]+\|){2} [HML][a-z]+ \| [SML] \|' specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/006-terminal-ux-research/research/research.md`, `rg -c '^\| TX-[0-9]{2} \| Source: [^|]*Ours: [^|]*Target: [^|]*\|' specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/006-terminal-ux-research/research/research.md`, `rg -c '^\| TX-[0-9]{2} \|([^|]+\|){4}[^|]*SOURCE: \.skilled/[^|]+:[0-9]' specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/006-terminal-ux-research/research/research.md`, `rg -c '^\| TX-[0-9]{2} \|([^|]+\|){4}[^|]*(SOURCE: specs/system-skilled-bots/context/[^|]+:[0-9]|https://)' specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/006-terminal-ux-research/research/research.md`, `rg -c '^\| TX-[0-9]{2} \|([^|]+\|){5} Key map: (unchanged|changes)\. Licence: (none|MIT|Apache-2\.0)\. Files: ' specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/006-terminal-ux-research/research/research.md` each print the row count the second command printed.
- [x] `rg -c '^\| Source \| Terminal UI \| Better than ours \| Licence \| Evidence \|$' specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/006-terminal-ux-research/research/research.md` prints `1`, and `rg -o '^\| (buzz-main|hermes-muse-main|OpenBot-main|OpenGhost-main|openhuman-main|OpenMausBot-main|rakazo-main|tinychannels-main|turnstone-main)\b' specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/006-terminal-ux-research/research/research.md | sort -u | rg -c .` prints `9`, and `rg -c '\.skilled/crates/bots-tui/' specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/006-terminal-ux-research/research/research.md`, `rg -c 'key-map\.md' specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/006-terminal-ux-research/research/research.md`, `rg -c 'specs/system-skilled-bots/context/' specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/006-terminal-ux-research/research/research.md` and `rg -c 'https://' specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/006-terminal-ux-research/research/research.md` each print at least `1`, and `rg -c --include-zero -i '^\| TX-[0-9]{2} \|.*(desktop app|skip list|browser computer|starts? another bot|queues? another bot|schedules? another bot|answers? another bot|bot-to-bot|logo)' specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/006-terminal-ux-research/research/research.md` prints `0`, and `node -e "const s=require('./specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/006-terminal-ux-research/research/frontier-seed.json'),t=JSON.stringify(s);console.log(s.length,['buzz-main','hermes-muse-main','OpenBot-main','OpenGhost-main','openhuman-main','OpenMausBot-main','rakazo-main','tinychannels-main','turnstone-main'].filter(r=>!t.includes(r)).length)"` prints `6 0`.
- [x] `rg -c -e '^\| Rank \| ID \| Why \|$' -e '^\| Pattern \| Source \| Why rejected \|$' specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/006-terminal-ux-research/research/research.md` prints `2`, and `rg -c '^\| ([1-9]|1[0-5]) \| TX-[0-9]{2} \|' specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/006-terminal-ux-research/research/research.md` prints `15`.
- [x] `rg -c '^Final verdict: PASS$' specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/006-terminal-ux-research/research/review.md` prints `1` and `rg -c '^Final verdict: ' specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/006-terminal-ux-research/research/review.md` prints `1`, and `rg -c '^\| review \| agent \| fable \| medium \|' specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/006-terminal-ux-research/implementation-summary.md` prints `1`.
- [x] `git status --porcelain | rg -c --include-zero -v '^.. specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/'` prints `0`, and `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/006-terminal-ux-research --strict` prints `RESULT: PASSED`, and `rg -c '\| Unmet \|' specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/006-terminal-ux-research/acceptance-criteria.md` prints nothing.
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
| Goal authored | Done | `node .skilled/skills/sk-doc/sk-create-goal/scripts/check-goal.cjs specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/006-terminal-ux-research` prints `RESULT: PASSED` |
| Close | Done | All six criteria ran on 2026-12-02 and each printed its expected value, and `research/review.md` ends `Final verdict: PASS` |

### Deviations and findings

| Item | Note |
|------|------|
| AD-4: where the review writes | The review writes `research/review.md`, as the coordinator's task names it. A `--restart` would move `research/` to the archive, so no restart runs after the review starts. |
| AD-5: the frontier seed shape | The frontier seed has six nodes. The web work (Claude Code and online TUIs) is dealt to `opus` and the repo reading (our code and the nine context repos) to `vibe`, each context repo folder in exactly one node. |
<!-- /ANCHOR:log -->
