---
title: "Goal: Phase 8: teachings-build"
description: "The durable directive this packet executes against and the criteria that decide when it is done."
trigger_phrases:
  - "teachings build goal"
importance_tier: "important"
contextType: "planning"
_memory:
  continuity:
    packet_pointer: "system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/008-teachings-build"
    last_updated_at: "2026-12-10T22:46:50Z"
    last_updated_by: "scaffold"
    recent_action: "Authored the durable directive"
    next_safe_action: "Execute against the completion criteria"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "[SESSION-ID]"
      parent_session_id: null
    completion_pct: 0
    open_questions: []
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: goal | v2.2 -->
# Goal: Phase 8: teachings-build

<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->
<!-- GOAL_AUTHORING: .skilled/skills/sk-doc/sk-create-goal/SKILL.md -->

---

<!-- ANCHOR:directive -->
## 1. DURABLE DIRECTIVE
<!-- FILL: Write one sentence: what the packet is for, not how. GOOD: Keep only the newest n archives on request. WEAK: Improve the script. -->

**Objective:** Build the adopt-now improvements from the graph-teachings research so the loop mode gets easier to use, more automatic and more reliable without new machinery.

### Decisions

Frozen choices. Changing one is an amendment.

| ID | Decision |
|----|----------|
| D1 | Workers run DeepSeek V4.1 Flash max through cli-opencode's opencode-go route. If that route fails on auth, quota or refusal, cli-mistral-vibe DeepSeek Flash takes over. If both fail, the item is logged as blocked and the build moves on. |
| D2 | Scope is the adopt-now list in `../007-graph-teachings-research/implementation-summary.md` as the Opus high pass leaves it. Adopt-later and reject items stay follow-ups. |
| D3 | The build runs unattended. Each open choice takes the recommended option and is logged here, and no question goes to the operator. |
| D4 | One brief per item, one change per brief. The orchestrator reads each diff and reruns the gates below before the next item starts. A hub file change bumps the hub patch version with a changelog line. |

<!-- /ANCHOR:directive -->

---


<!-- ANCHOR:completion -->
## 3. COMPLETION CRITERIA
<!-- FILL: Write one command-checkable criterion per line. GOOD: `--keep 3` leaves 3 archives in `logs/archive` and exits 0. WEAK: The work is done. -->

- [x] `implementation-summary.md` in this folder lists every adopt-now item as built, with its verifying output, or as blocked, with its reason.
- [x] `node --test .skilled/skills/system-deep-loop/deep-loop/scripts/tests/` exits 0.
- [x] `node --test .skilled/skills/sk-doc/sk-create-goal/scripts/tests/` exits 0.
- [x] `node .skilled/commands/doctor/scripts/parent-skill-check.cjs .skilled/skills/system-deep-loop` exits 0.
- [x] Each of the four scenario scripts in `.skilled/skills/system-deep-loop/manual-testing-playbook/loop-mode/` exits 0.
- [x] validate.sh --strict on this folder prints RESULT: PASSED.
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
| Item 0 stale LM-004 playbook counts | Done | baseline gate run failed LM-004 with 'verified rotation record requires --p0, --p1 and --fixed' (guard added by the run 2 fixer). DeepSeek worker appended the counts to both inspect records. Gates rerun: runner 51/51, goal lint 47/47, parent-skill-check 0, four playbook scripts exit 0 |
| Item 1 verify rule | Done | DeepSeek V4.1 Flash max, diff matched the build sheet. Proof greps print 1, 0, 1. Gates: runner 51/51, goal lint 47/47, parent-skill-check 0, four playbook scripts exit 0 |
| Item 2 counts rule | Done | DeepSeek V4.1 Flash max, diff matched the build sheet, and the --note flag the rule relies on exists in loop.cjs. Proof greps print 0 and 1. Gates all exit 0, runner 51/51 |
| Item 3 one shape rule | Done | DeepSeek V4.1 Flash max in two briefs. The build sheet missed playbook LM-001, which used a list with an after edge as its refused case, so a second brief switched it to a list with a repeat line (choice taken unattended). loop.cjs 882 to 868 lines, grep 'does not allow after edges' prints 0. Gates all exit 0, runner 51/51 |
| Item 4 delete --diff-read | Done | DeepSeek V4.1 Flash max, diff matched the build sheet. grep over the four files prints nothing (exit 1), loop.cjs 868 to 862 lines, run-2 trial status still prints stop capped. Runtime command mirrors are symlinks, so no sync needed. Gates all exit 0, runner 51/51 |
| Item 5 child-loop sentence | Done | DeepSeek V4.1 Flash max, diff matched the build sheet. grep 'make that cycle a child loop' prints 1, and the child verify on the run-2 trial prints not-done. Gates all exit 0 |
| Hub patch bump 2.3.0.1 | Done | DeepSeek worker log shows four version-line edits plus changelog/v2.3.0.1.md with one line per item. The bump made the compiled-route manifest stale (policy hash covers hub-router.json), so it was refreshed, and freshness prints fresh. Gates all exit 0 |

### Deviations and findings

| Item | Note |
|------|------|
| Build sheet missed playbook LM-001 | Item 3 made its refused case legal, so the same item updated the scenario to refuse a list with a repeat line |
| Stale LM-004 at baseline | The run 2 fixer added a count guard to loop.cjs after LM-004 was written. Fixed first as item 0 so the gates started green |
| One hub bump, not one per item | 2.3.0.0 is itself uncommitted, so one 2.3.0.1 changelog lists every item |
<!-- /ANCHOR:log -->
