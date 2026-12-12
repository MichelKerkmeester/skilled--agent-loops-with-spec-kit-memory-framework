---
title: "Goal: Phase 7: graph-teachings-research"
description: "The durable directive this packet executes against and the criteria that decide when it is done."
trigger_phrases:
  - "graph teachings research goal"
importance_tier: "important"
contextType: "planning"
_memory:
  continuity:
    packet_pointer: "system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/007-graph-teachings-research"
    last_updated_at: "2026-12-10T23:55:00Z"
    last_updated_by: "final-pass"
    recent_action: "Wrote the final synthesis and ranking, all five criteria hold"
    next_safe_action: "Build the five adopt-now items in 008-teachings-build"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "[SESSION-ID]"
      parent_session_id: null
    completion_pct: 100
    open_questions: []
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: goal | v2.2 -->
# Goal: Phase 7: graph-teachings-research

<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->
<!-- GOAL_AUTHORING: .skilled/skills/sk-doc/sk-create-goal/SKILL.md -->

---

<!-- ANCHOR:directive -->
## 1. DURABLE DIRECTIVE
<!-- FILL: Write one sentence: what the packet is for, not how. GOOD: Keep only the newest n archives on request. WEAK: Improve the script. -->

**Objective:** Find the teachings in past graph-engineering research and its context repositories that make the dynamic loop mode easier to use, more automatic, more reliable and more effective, without overengineering it.

### Decisions

Frozen choices. Changing one is an amendment.

| ID | Decision |
|----|----------|
| D1 | DeepSeek V4.1 Flash max runs all 20 iterations through cli-opencode's opencode-go route, in two waves of 10 on one lineage. The second wave extends it with `--extend=10`. |
| D2 | A fresh Opus medium analyzes the mode, plans the research and writes the wave 1 synthesis, the wave 2 steering and the initial final synthesis. A fresh Opus high then writes the final synthesis and ranking. |
| D3 | Each recommendation carries a cost, a rating for UX, automation, reliability and effectiveness, and a verdict of adopt-now, adopt-later or reject. An addition that prevents no failure seen in a real loop is rejected. |
| D4 | This phase is research only. No file outside this folder changes. |

<!-- /ANCHOR:directive -->

---


<!-- ANCHOR:completion -->
## 3. COMPLETION CRITERIA
<!-- FILL: Write one command-checkable criterion per line. GOOD: `--keep 3` leaves 3 archives in `logs/archive` and exits 0. WEAK: The work is done. -->

- [x] `research/deep-research-state.jsonl` in this folder records 20 completed iterations, each run by `opencode-go/deepseek-v4.1-flash`.
- [x] `research/synthesis-wave-1.md`, `research/steering-wave-2.md`, `research/synthesis-initial-final.md` and `research/final-pass-brief.md` exist in this folder.
- [x] `research/research.md` in this folder is the Opus high final synthesis and cites a path:line from each of the six graph-engineering studies and from the context repositories.
- [x] `implementation-summary.md` in this folder ranks every recommendation with its cost, its four-axis rating and its verdict.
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
| Criterion 1: 20 iterations on DeepSeek V4.1 Flash | Done | `grep -c '"type":"iteration"' research/deep-research-state.jsonl` printed 20 (iterations 1 to 19 `complete`, iteration 20 `insight`, both completed statuses per `state-jsonl.md`). The 20 `iteration_start` rows cover iterations 1 to 20 once each with executor model `opencode-go/deepseek-v4.1-flash`, and all 40 dispatch receipts name it |
| Criterion 2: four synthesis and steering files | Done | `ls` printed `research/synthesis-wave-1.md`, `research/steering-wave-2.md`, `research/synthesis-initial-final.md` and `research/final-pass-brief.md` |
| Criterion 3: final synthesis cites all studies and repositories | Done | `research/research.md` rewritten by the final pass. A grep per source counted path:line citations for 001 (2), 002 (1), 003 (3), 004 (2), 005 (3), 006 (1) and for context agent-swarms, graphene-main, graph-arch, graph-engineering-master, blog-posts and research-paper (each 1 or more) |
| Criterion 4: final ranking | Done | `implementation-summary.md` ranks 28 rows, each with cost, UX / automation / reliability / effectiveness rating, value per cost and verdict: 5 adopt-now with a build sheet, 9 adopt-later, 14 reject |
| Criterion 5: strict validation | Done | `validate.sh <this folder> --strict` printed `Summary: Errors: 0  Warnings: 1` and `RESULT: PASSED`, exit 0. The warning is SOURCE_TAGS for gitignored context paths with spaces |

### Deviations and findings

| Item | Note |
|------|------|
| D4: two writes outside this folder | The wave 1 continuity save refreshed `graph-metadata.json` in the `008-dynamic-loop-mode` and `002-graph-engineering` parents. The final pass left them alone rather than make a second outside write |
| Wave 2 closeout refused | `synthesis-closeout.cjs` stopped with `count_only_state_findings_not_reconstructed` because iterations 15 and 17 used `### N.` finding subheadings. The config stays `initialized` and the research was deliberately not rerun |
| Draft adopt-now list cut under parent D6 | The final pass kept five adopt-now items, each tied to a failure seen in a 006 trial. `next` printing `reason`, the retry, `status --expect`, the digest, intake questions, open items in `status` and most contract sentences moved to adopt-later. Verify equality and the optional cap moved to reject |
| Citation corrections | `swarmGraph.ts` back to line 48 (the earlier move to 50 was wrong), `005/research.md:46` to lines 105 and 106, `WORKFLOWS.md:7` to 23, run-2 correction rows to lines 9 and 10 |
| Finding: the runner already refuses rotation rows without counts | `loop.cjs:753` landed mid-run from a run-2 fix, so the counts change is the `deep-loop.yaml:51` wording only |
<!-- /ANCHOR:log -->
