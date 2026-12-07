---
title: "Goal: Phase 19: performance-audit"
description: "The durable directive this packet executes against and the criteria that decide when it is done."
trigger_phrases:
  - "performance audit goal"
  - "packet goal"
  - "durable directive"
  - "goal binding"
importance_tier: "important"
contextType: "planning"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/003-openbot-parity-build/019-performance-audit"
    last_updated_at: "2026-12-01T14:00:00Z"
    last_updated_by: "019-plan"
    recent_action: "Authored the durable directive"
    next_safe_action: "Run child 001 from its tasks.md T001"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "019-plan-parent-goal"
      parent_session_id: null
    completion_pct: 100
    open_questions: []
    answered_questions: []
---
# Goal: Phase 19: performance-audit

<!-- SPECKIT_TEMPLATE_SOURCE: goal | v2.2 -->
<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->
<!-- GOAL_AUTHORING: .skilled/skills/sk-doc/sk-create-goal/SKILL.md -->

---

<!-- ANCHOR:directive -->
## 1. DURABLE DIRECTIVE

**Objective:** Measure RAM and CPU across the runtime, its jobs, the screen and the suites, rank improvements from 13 research iterations and a re-measure, and build the approved rows against the baseline.

### Decisions

Frozen choices. Changing one is an amendment.

| ID | Decision |
|----|----------|
| D1 | Measurements never touch the host: no real `launchctl`, `brew`, network or keychain call, and no write to the real state root or `~/Library/LaunchAgents`. Long-lived jobs run in-process or as child processes against temp state roots. |
| D2 | Every number in a finding comes with the command that produced it, the head sha, the machine load at the time (`uptime`) and the repeat count. A single run is never a finding. Report a median of at least 3 runs. |
| D3 | Research is read-only on the product. It writes only under its own child folder, except the measurement harness, which lives in the child's `scratch/` or `research/`, never in the runtime or the crate. |
| D4 | 003 builds only rows that 002 ranks and the operator approves through AskUserQuestion, and each row's improvement is shown against 001's baseline and 002's re-measure on the same harness, past the noise margin. |
| D5 | 001 waits for no 018 unit. 002 opens after 001, and its re-measure waits for 018.012, 018.013, 018.014, 018.019 and the 018.009 follow-up. 003 opens after 002. |
| D6 | No row lets a bot start, queue, schedule or answer another bot, and none reopens the build goal's D1 to D6. |

<!-- /ANCHOR:directive -->

---

<!-- ANCHOR:binding -->
## 2. BINDING

**Read the child goal before working a phase.** Each is authoritative for its
phase and binds as if written here.

| Phase | Goal document |
|-------|---------------|
| 001-measure-and-audit | `001-measure-and-audit/goal.md` |
| 002-synthesis | `002-synthesis/goal.md` |
| 003-improvements-build | `003-improvements-build/goal.md` |

**Precedence.** Decisions above outrank child detail. Child detail outranks any
summary of it. Name a conflict rather than resolving it silently.

**Stop.** Only the criteria below decide done. An evaluator sees the objective
string, not these files.
<!-- /ANCHOR:binding -->

---

<!-- ANCHOR:completion -->
## 3. COMPLETION CRITERIA

- [x] `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh specs/system-skilled-bots/003-openbot-parity-build/019-performance-audit --recursive --strict` prints `RESULT: PASSED`.
- [x] `cd specs/system-skilled-bots/003-openbot-parity-build/019-performance-audit/001-measure-and-audit && node -e "const g=p=>require('./research/'+p+'findings-registry.json').metrics.iterationsCompleted;console.log(g(''),g('lineages/fable/'))" && for s in runtime jobs screen suites; do rg -c "^\| [a-z0-9-]+ \| $s \|" scratch/baseline.md; done` prints `13 1`, then four counts each at least `1`.
- [x] `cd specs/system-skilled-bots/003-openbot-parity-build/019-performance-audit/002-synthesis/research && rg -c --sort path -e '^\| ID \| Opportunity \| Area \| Value \| Cost \| Evidence \| Plan seed \|$' -e '^Final verdict: PASS$' -e '^Approved rows: ' research.md peer-review.md` prints `peer-review.md:1` and `research.md:2`.
- [x] `rg -l '\| Unmet \|' -g acceptance-criteria.md specs/system-skilled-bots/003-openbot-parity-build/019-performance-audit | rg -c --include-zero .` prints `0`.
- [x] `rg -c '\| (fable \| medium|opus \| high) \| pass \|$' specs/system-skilled-bots/003-openbot-parity-build/019-performance-audit/003-improvements-build/evidence/review.md` prints at least `1`.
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
| Goal authored | Done | `check-goal.cjs` on this folder prints `RESULT: PASSED (5/5 checks)` after the cuts in the Budget cuts row |
| Three children planned | Done | Each child holds spec, plan, tasks, acceptance criteria, goal and implementation summary |
| Measurement and research | Pending | Nothing has run at `6ea1189a742` |

### Deviations and findings

| Item | Note |
|------|------|
| The 12 Vibe iterations | Child 001's D4. The coordinator's revisable default, three per surface. The operator named Vibe max beside one Fable 5.2 high iteration but no count (Q054) |
| D5's build timing | The coordinator's reading of Q054: the recommended option's build timing, which the operator's answer did not change |
| 002 waits for 001 | D5 now says it: 002 ranks 001's findings, so it opens after 001 closes, and only its re-measure waits for the 018 units, as 002's T004 holds. A review fix by the coordinator on 2026-12-01 |
| Synthesis and review executors | The operator's answers name the research executors only. Child 002 copied 016.003's Fable 5.2 high synthesis and fresh Opus high review. Q066 changed the reviewer to a fresh Fable 5.2 medium agent on 2026-12-02, and the operator's rule of that evening changed the writer to an Opus 5.5 medium agent, recorded as ADR-002 in `002-synthesis/decision-record.md` |
| Criteria cover child detail | Each child goal holds the full checks. Criterion 1's recursive validation runs every child's own gate, and criterion 4 fails while any child holds an `Unmet` row |
| Goal over the 4,000 cap | The literal decisions, binding rows and criteria measure 4639 durable characters, 639 over. The cut order in `budget-and-handoff.md` section 3 shortens decision prose then criterion wording, and both are frozen inputs here, so the cut is the coordinator's amendment |
| Budget cuts | The first fill measured 4,639 characters against the 4,000 limit. By the cut order, criterion 3 now runs from the research folder, the objective and D5 are shorter, and two decisions that child goals already hold left the parent: the executor split (001 D4) and the suite-lock rule (001 D7, 002 D3, 003 D4). The four decided rows D1 to D4 and every criterion stay. The slice measured 3,976 after the cuts |
| Criterion 5 dropped | It ran the runtime and crate suites. 003's AC-005 runs the same suites through the suite lock, and criterion 4 fails while that row is `Unmet`. A review fix by the coordinator on 2026-12-01 |
| D4's verdict basis | The coordinator's amendment after review, not the operator's: a row reads `better` only against 002's re-measure past the noise margin, with 001's baseline kept beside it |
| Closed | All three children merged into `system-skilled-bots` (003 as `1107828b8a3`, 2026-12-03). The five criteria were run on that head and each holds: recursive strict PASSED, `13 1` with four baseline counts, the ranked table, approval and verdict lines, no `Unmet` row and 8 review pass rows |
<!-- /ANCHOR:log -->
