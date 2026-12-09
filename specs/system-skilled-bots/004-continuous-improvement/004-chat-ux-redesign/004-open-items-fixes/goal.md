---
title: "Goal: The open items the docs phase left"
description: "The durable directive this phase executes against and the criteria that decide when it is done."
trigger_phrases:
  - "open items fixes goal"
importance_tier: "important"
contextType: "planning"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/004-continuous-improvement/004-chat-ux-redesign/004-open-items-fixes"
    last_updated_at: "2026-12-09T11:14:03Z"
    last_updated_by: "claude-opus"
    recent_action: "Fixed the findings of review round twenty-six"
    next_safe_action: "Run review round twenty-seven and close AC-006 if clean"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "1632a4b0-e191-4b19-85e3-f92598c89261"
      parent_session_id: null
    completion_pct: 90
    open_questions: []
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: goal | v2.2 -->
# Goal: The open items the docs phase left

<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->
<!-- GOAL_AUTHORING: .skilled/skills/sk-doc/sk-create-goal/SKILL.md -->

---

<!-- ANCHOR:directive -->
## 1. DURABLE DIRECTIVE

**Objective:** Fix the five open items phase 003 left, so the crate's comments and docs, the playbook and every published picture match the screen the code draws.

### Decisions

Frozen choices. Changing one is an amendment.

| ID | Decision |
|----|----------|
| D1 | The code and a live render are the truth: each changed sentence or quoted cell is read against one of them. |
| D2 | The gallery's icons option is off by default, so the app and the frame documents draw as before. |
| D3 | Shot 108 keeps its fixture: the renderer gains an emoji font, and the test text does not change. |
| D4 | The push to `main` waits for the operator's yes in the moment. |
| D5 | After the fixes, `/deep:review` runs over this phase's change with `--depth-mode=expansive`, as a DeepSeek Flash max swarm on cli-mistral-vibe, cli-pi or cli-opencode (provider opencode-go), whichever routes answer. Its findings are fixed, then the review runs again after each fix, until a round reports 0 active P0 and 0 active P1 with no required gate failed (Q191). Round twenty-eight is the last (Q192): it reviews round twenty-seven's fixes with the round-history records out of scope and descriptive drift in them rated P2, and if it is not clean the review stops and its remaining findings go to the operator before any merge. |

<!-- /ANCHOR:directive -->

---


<!-- ANCHOR:completion -->
## 3. COMPLETION CRITERIA

- [ ] `rg -n "at most five" .skilled/skills/system-skilled-bots/runtime/bots-tui/src` prints nothing.
- [ ] `rg -n "two rules" .skilled/skills/system-skilled-bots/runtime/bots-tui/src/screens/README.md` prints no line about the composer.
- [ ] `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-bots` prints `PASS` and `violations=0`.
- [ ] `cargo test --release` in the crate passes, and `bash .skilled/skills/system-skilled-bots/runtime/bots-tui/design/write-frames.sh` exits 0 with no `still failing:` line.
- [ ] Two component pictures and shot 108, read as images, show their icons and the rocket emoji drawn.
- [ ] Every P0 and P1 finding of each expansive deep review round is fixed or recorded as refuted in `implementation-summary.md`, and the newest round, run after the last fix on DeepSeek Flash max lineages, leaves `activeP0` and `activeP1` both at 0 and `failedRequiredGateIds` empty in the merged registry, `review/deep-review-findings-registry.json` in this packet.
- [ ] `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh specs/system-skilled-bots/004-continuous-improvement/004-chat-ux-redesign/004-open-items-fixes --strict` prints `RESULT: PASSED`.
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
| Phase scaffolded | Done | `create.sh --phase --parent` wrote `004-open-items-fixes/` |
| Docs, comment and scenario cells | Done | `implementation-summary.md` records each item fixed and every review round's findings fixed or refuted |
| Gallery icons and shot 108 | Done | `components/index.md` and `terminal-screen/index.md` record the redrawn pictures, and shot 108 draws its emoji and CJK text with no empty box |
| Round twenty-seven fixes | Done | 11 P1 come to six defects; REQ-006 and the fix paragraph now carry the two-minute tolerance; D5 and the review criterion now also require no failed required gate, the ground Q191 refused round twenty-five's 0/0 on (its scope gate failed); the other four were fixed while the round ran |
| Review round twenty-eight | In progress | /deep:review --restart, generation 28, seven DeepSeek lineages; operator answers saved to decision-record.md |
| Review round twenty-eight | Done, not clean | FAIL: 0 P0, 8 P1 (two defects: AC-006 and plan.md lacked the failed-gate condition), coverage and evidence gates failed; on the operator's answer both were fixed and the phase merges with AC-006 Unmet and the BOT-190 to BOT-194 root cells uncovered |
| AC-006 waiver | Done | ADR-001 waives AC-006 on the operator's answer after round 28; no Unmet acceptance row remains |

### Deviations and findings

| Item | Note |
|------|------|
| Deep review added (amendment, D5) | The operator asked on 2026-12-07: "Add to goal that we do a expanded mode deep review run using deepseek flash max swarm cli vibe and cli devin and cli pi llmgateway. When remediated, rerun". |
| Amendment, D5 and the closure criterion | The operator asked on 2026-12-08: "increase usage of deepseek flash max 4.1 agents parallel through cli opencode, opencode go or cli vibe". Rounds 1 to 13 ran on vibe and pi, and round 1 also had two cli-devin lineages. The operator reports that the DevPass credit behind pi and llmgateway returned `402` until 2026-12-10. From round 14 the review ran on vibe with three lineages and on opencode-go with four, all DeepSeek Flash max. D5 and the closure criterion now name that rule: the expansive review runs again after each fix until a round reports 0 active P0 and 0 active P1. At this amendment the newest merged registry reads activeP0 0 and activeP1 4, so the closure criterion is still open. |
| REQ-006 wording corrected (2026-12-09) | Round twenty-six's vibe-1 found that the runner passes the instant of its check as the completion window's end, so a row the gateway committed after the lineage process ended never fails in a live run. The base commit `cd94e5bc204` passed the same instant, so the runner never gave that protection. Ending the window at the tracked process's exit was declined: the pool keeps a slot open while a child the CLI handed off to is still writing (`scripts/fanout-pool.cjs`, the post-exit grace), and such a lineage would be failed. REQ-006, the summary's fix paragraph and the runner's comment now say what the code guarantees. |
| Amendment, D5 capped (2026-12-09) | The operator answered "Final round 28, scoped (Recommended)" (Q192 in the parent's decision record) after round twenty-seven's P1 rows aimed almost all at the packet's own round records. |
| Criteria merged (2026-12-08) | The first-review criterion and the newest-review criterion became one, bringing the criteria to seven, after the operator answered "Merge them (Recommended)". A clean newest round can only follow a first round, so no requirement was lost. |
<!-- /ANCHOR:log -->
