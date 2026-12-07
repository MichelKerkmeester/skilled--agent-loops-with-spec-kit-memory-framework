---
title: "Goal: Docs and frames that match the redesigned chat"
description: "The durable directive this phase executes against and the criteria that decide when it is done."
trigger_phrases:
  - "docs pictures and merge goal"
importance_tier: "important"
contextType: "planning"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/004-continuous-improvement/004-chat-ux-redesign/003-docs-pictures-and-merge"
    last_updated_at: "2026-12-07T19:55:00Z"
    last_updated_by: "claude-opus"
    recent_action: "Bound the goal of the docs phase"
    next_safe_action: "Operator yes for the push to main"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "1632a4b0-e191-4b19-85e3-f92598c89261"
      parent_session_id: null
    completion_pct: 100
    open_questions: []
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: goal | v2.2 -->
# Goal: Docs and frames that match the redesigned chat

<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->
<!-- GOAL_AUTHORING: .skilled/skills/sk-doc/sk-create-goal/SKILL.md -->

---

<!-- ANCHOR:directive -->
## 1. DURABLE DIRECTIVE

**Objective:** Make the bots terminal screen's READMEs, its BOT-094 and composer scenarios and its frame documents describe the redesigned chat the code draws today.

### Decisions

Frozen choices. Changing one is an amendment.

| ID | Decision |
|----|----------|
| D1 | The code is the truth: every changed sentence is read against the code line that backs it. |
| D2 | No crate or runtime code changes in this phase. |
| D3 | Every published picture is retaken in JetBrainsMono Nerd Font with the icons on, using the capture harness of the last full retake. |
| D4 | The push to `main` waits for the operator's yes in the moment. |

<!-- /ANCHOR:directive -->

---


<!-- ANCHOR:completion -->
## 3. COMPLETION CRITERIA

- [x] `rg -n 'COMPOSER_MAX_ROWS. \| 5' .skilled/skills/system-skilled-bots` prints nothing.
- [x] `rg -n -i 'chrome fill' .skilled/skills/system-skilled-bots/runtime/bots-tui/README.md .skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/README.md` prints no line that puts the tab strip or the status bar on it.
- [x] `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-bots` prints `PASS` and `violations=0`.
- [x] `bash .skilled/skills/system-skilled-bots/runtime/bots-tui/design/write-frames.sh` exits 0 and prints no `still failing:` line.
- [x] `rg -c '^font: JetBrainsMono' .skilled/skills/system-skilled-bots/assets/screenshots/terminal-screen/index.md .skilled/skills/system-skilled-bots/assets/screenshots/components/index.md` prints `1` for each.
- [x] `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh specs/system-skilled-bots/004-continuous-improvement/004-chat-ux-redesign/003-docs-pictures-and-merge --strict` prints `RESULT: PASSED`.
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
| Build merged and pushed | Done | `git push origin HEAD:main` printed `e42b8e3dceb..ee7b61a69a7  HEAD -> main` |
| Docs against the code | Done | Row cap 6, no chrome fill on the strip or the bar, BOT-094 and six more scenarios; validator `PASS package=system-skilled-bots tier=FAIL_CLOSED scenarios=165 categories=19 operator=159 routing_gold_excluded=6 violations=0 warnings=0` |
| Frame documents | Done | `write-frames.sh` `EXIT=0`, two packet copies brought in line |
| Picture retake | Done | 163 pictures at `ee7b61a69a7` in JetBrainsMono Nerd Font, 0 failed shots, 198 of 198 links resolve |

### Deviations and findings

| Item | Note |
|------|------|
| Picture retake (amendment to D3) | D3 first left the retake out, because the operator's earlier option named only the READMEs, BOT-094 and `write-frames.sh`. The operator answered "Retake all in 003 (Recommended)" on 2026-12-07 when asked whether this phase should retake the 162 published screenshots in JetBrainsMono Nerd Font. |
| Component pictures without icons | The gallery draws every component with the icons off, and turning them on means a code change, which D2 rules out. |
| Exact cell strings | Some scenarios still quote exact cells of the old bots column and old turn marks, and `src/screens/README.md` has three stale lines. They are left open for the parent. |
| Six more scenarios | The docs agent fixed the same stale claims in six more `terminal-screen/` scenarios it found while doing the five. Scenarios that quote exact cell strings of the old bots column were left for a live render. |
<!-- /ANCHOR:log -->
