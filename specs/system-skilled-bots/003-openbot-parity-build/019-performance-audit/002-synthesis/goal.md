---
title: "Goal: Phase 19.2: synthesis"
description: "The durable directive this packet executes against and the criteria that decide when it is done."
trigger_phrases:
  - "synthesis goal"
importance_tier: "important"
contextType: "planning"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/003-openbot-parity-build/019-performance-audit/002-synthesis"
    last_updated_at: "2026-12-02T22:15:00Z"
    last_updated_by: "019-002-close"
    recent_action: "Closed the child, every criterion holds"
    next_safe_action: "Merge the child, then open 003-improvements-build"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "019-plan-002-goal"
      parent_session_id: null
    completion_pct: 100
    open_questions: []
    answered_questions: []
---
# Goal: Phase 19.2: synthesis

<!-- SPECKIT_TEMPLATE_SOURCE: goal | v2.2 -->
<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->
<!-- GOAL_AUTHORING: .skilled/skills/sk-doc/sk-create-goal/SKILL.md -->

---

<!-- ANCHOR:directive -->
## 1. DURABLE DIRECTIVE

**Objective:** Give the operator one ranking of the RAM and CPU rows on numbers re-measured on the head 003 builds from, written by Opus 5.5 medium and passed by a fresh Fable 5.2 medium review, and record the rows the operator approves, as child 002 of phase 19.

### Decisions

Frozen choices. Changing one is an amendment.

| ID | Decision |
|----|----------|
| D1 | Read only on the product and on child 001. This child writes only its `scratch/` re-measure, `research/research.md`, `research/peer-review.md`, its own docs and one decision-record entry for the approval. |
| D2 | It opens after 001 closes and waits for no 018 unit to open. Its re-measure runs only on a head that holds 018.012, 018.013, 018.014, 018.019 and the 018.009 follow-up. |
| D3 | The re-measure runs every case of 001's baseline with 001's harness, at least 3 runs each, every full suite and soak through `suite-lock.sh`, and never touches the host. |
| D4 | Opus 5.5 medium writes the ranking and any revision as a Claude agent with `subagent_type: opus-medium` and `effort: medium`. A fresh Fable 5.2 medium agent (`model: fable`, `effort: medium`) reviews it, with at most one revision and one re-check. A `Final verdict: FAIL` holds this child for the operator. |
| D5 | Rows keep their `PF-nn` id from 001, rank by value against cost on the re-measured numbers and name `remeasure.md` in their evidence. |
| D6 | The operator approves the rows 003 builds through AskUserQuestion, recorded verbatim in the parent decision record and as the `Approved rows:` and `Decision:` lines. |
| D7 | No row lets a bot start, queue, schedule or answer another bot, and none reopens the build goal's D1 to D6. |

<!-- /ANCHOR:directive -->

---

<!-- ANCHOR:completion -->
## 3. COMPLETION CRITERIA

- [x] `node -e "const d='./specs/system-skilled-bots/003-openbot-parity-build/019-performance-audit/001-measure-and-audit/research/';console.log(require(d+'findings-registry.json').metrics.iterationsCompleted,require(d+'lineages/fable/findings-registry.json').metrics.iterationsCompleted)"` prints `13 1`, and `rg -c '\| Unmet \|' specs/system-skilled-bots/003-openbot-parity-build/019-performance-audit/001-measure-and-audit/acceptance-criteria.md` prints nothing.
- [x] `for u in 012-channel-messages 013-grants-and-skills 014-trigger-extensions 019-first-run-setup; do rg -c '\| Unmet \|' specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/$u/acceptance-criteria.md; done` prints nothing, and `git merge-base --is-ancestor "$(rg -o -r '$1' '^\| 018.009 follow-up \| ([0-9a-f]{11}) \|' specs/system-skilled-bots/003-openbot-parity-build/019-performance-audit/002-synthesis/implementation-summary.md)" HEAD` exits 0.
- [x] `diff <(rg -o '^\| [a-z0-9-]+ \|' specs/system-skilled-bots/003-openbot-parity-build/019-performance-audit/001-measure-and-audit/scratch/baseline.md | sort -u) <(rg -o '^\| [a-z0-9-]+ \|' specs/system-skilled-bots/003-openbot-parity-build/019-performance-audit/002-synthesis/scratch/remeasure.md | sort -u)` prints nothing, and `rg -c '^\| [a-z0-9-]+ \| [a-z]+ \|([^|]+\|){3} [12] \|' specs/system-skilled-bots/003-openbot-parity-build/019-performance-audit/002-synthesis/scratch/remeasure.md` prints nothing.
- [x] `rg -c -e '^\| synthesis \| [^|]+ \| opus \| medium \|' -e '^\| review \| (opus-high \| opus \| high|fable-medium \| fable \| medium) \|' specs/system-skilled-bots/003-openbot-parity-build/019-performance-audit/002-synthesis/implementation-summary.md` prints `2`, and `rg -c '^Final verdict: ' specs/system-skilled-bots/003-openbot-parity-build/019-performance-audit/002-synthesis/research/peer-review.md` and `rg -c '^Final verdict: PASS$' specs/system-skilled-bots/003-openbot-parity-build/019-performance-audit/002-synthesis/research/peer-review.md` each print `1`.
- [x] `rg -c '^\| ID \| Opportunity \| Area \| Value \| Cost \| Evidence \| Plan seed \|$' specs/system-skilled-bots/003-openbot-parity-build/019-performance-audit/002-synthesis/research/research.md` prints `1`, `rg -c '^\| PF-[0-9]{2} \|' specs/system-skilled-bots/003-openbot-parity-build/019-performance-audit/002-synthesis/research/research.md`, `rg -c '^\| PF-[0-9]{2} \|([^|]*[^| ][^|]*\|){6}$' specs/system-skilled-bots/003-openbot-parity-build/019-performance-audit/002-synthesis/research/research.md`, `rg -c '^\| PF-[0-9]{2} \|[^|]+\| (runtime|jobs|screen|suites) \| [HML][a-z]+ \| [SML] \|' specs/system-skilled-bots/003-openbot-parity-build/019-performance-audit/002-synthesis/research/research.md` and `rg -c '^\| PF-[0-9]{2} \|([^|]+\|){4}[^|]*remeasure' specs/system-skilled-bots/003-openbot-parity-build/019-performance-audit/002-synthesis/research/research.md` print the same number of at least `1`, and `rg -c --include-zero -i '^\| PF-[0-9]{2} \|.*(desktop app|skip list|browser computer|another bot|bot-to-bot)' specs/system-skilled-bots/003-openbot-parity-build/019-performance-audit/002-synthesis/research/research.md` prints `0`.
- [x] `rg -c -e '^Approved rows: (none|PF-[0-9]{2}(, PF-[0-9]{2})*)$' -e '^Decision: Q[0-9]{3}$' specs/system-skilled-bots/003-openbot-parity-build/019-performance-audit/002-synthesis/research/research.md` prints `2`, and `rg -c "^\| $(rg -o -r '$1' '^Decision: (Q[0-9]{3})$' specs/system-skilled-bots/003-openbot-parity-build/019-performance-audit/002-synthesis/research/research.md) \|" specs/system-skilled-bots/003-openbot-parity-build/decision-record.md` prints `1`.
- [x] `git status --porcelain | rg -c --include-zero -v -e '^.. specs/system-skilled-bots/003-openbot-parity-build/019-performance-audit/002-synthesis/' -e '^.. specs/system-skilled-bots/003-openbot-parity-build/decision-record[.]md$' -e '^.. specs/system-skilled-bots/003-openbot-parity-build/019-performance-audit/[a-z-]+[.]json$' -e '^.. specs/system-skilled-bots/003-openbot-parity-build/[a-z-]+[.]json$'` prints `0`, `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh specs/system-skilled-bots/003-openbot-parity-build/019-performance-audit/002-synthesis --strict` prints `RESULT: PASSED`, and `rg -c '\| Unmet \|' specs/system-skilled-bots/003-openbot-parity-build/019-performance-audit/002-synthesis/acceptance-criteria.md` prints nothing.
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
| Goal authored | Done | `node .skilled/skills/sk-doc/sk-create-goal/scripts/check-goal.cjs specs/system-skilled-bots/003-openbot-parity-build/019-performance-audit/002-synthesis` prints `RESULT: PASSED` |
| Re-measure, ranking and review | Done | `scratch/remeasure.md` holds 62 rows at `4cde0025d48`, `research/research.md` ranks thirteen rows and `research/peer-review.md` ends `Final verdict: PASS` |
| Operator approval | Done | Q081 in `../../decision-record.md`, twelve of the thirteen rows |
| Close | Done | All seven criteria held on 2026-12-02 and `acceptance-criteria.md` reads Met in every row |

### Deviations and findings

| Item | Note |
|------|------|
| Criteria merge acceptance rows | Criterion 1 is AC-001, 2 is AC-002, 3 is AC-003, 4 carries AC-004 and AC-008, 5 carries AC-005, AC-006 and AC-007, 6 is AC-009 and 7 carries AC-010 and AC-011, because the goal sits at its seven-criterion cap |
| Synthesis and review executors | The operator's answers name the research executors only. D4 copied 016.003's Fable 5.2 high synthesis and fresh Opus high review, the precedent the plan task names, until Q066 changed the reviewer and ADR-002 the writer |
| Q066 reviewer amendment | The operator answered "Fable medium, amend goal (Recommended)" on 2026-12-02, recorded as Q066 in `../../decision-record.md` and as ADR-001 in `decision-record.md`. The objective and D4 now name a fresh Fable 5.2 medium reviewer, and criterion 4 also accepts a `fable-medium` review row. The synthesis writer stayed Fable 5.2 high until ADR-002 |
| Writer amendment | On the evening of 2026-12-02 the operator said "btw never use claude opus max, extra high or high in this session as sub agents", "only opus medium or fable medium sub-agents are allowed, mainly opus medium. fable only for improtant review" and "also next sessions if handing over", recorded as ADR-002 in `decision-record.md`. The objective, D4 and criterion 4 now name an Opus 5.5 medium writer in place of Fable 5.2 high. No Dispatches row existed, so criterion 4 accepts no Fable high row. The reviewer stays ADR-001's fresh Fable 5.2 medium agent, so the writer and the reviewer are different model families |
<!-- /ANCHOR:log -->
