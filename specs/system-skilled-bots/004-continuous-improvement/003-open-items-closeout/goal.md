---
title: "Goal: Open items close-out for the skilled-bots OpenBot parity work"
description: "The durable directive this packet executes against and the criteria that decide when it is done."
trigger_phrases:
  - "packet goal"
  - "durable directive"
  - "completion criteria"
  - "goal binding"
importance_tier: "important"
contextType: "planning"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/004-continuous-improvement/003-open-items-closeout"
    last_updated_at: "2026-12-05T15:20:00Z"
    last_updated_by: "scaffold"
    recent_action: "Authored the durable directive"
    next_safe_action: "Execute against the completion criteria"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "89ccf26b-46fe-4aad-ab79-61aad588531b"
      parent_session_id: null
    completion_pct: 0
    open_questions: []
    answered_questions: []
---
# Goal: Open items close-out for the skilled-bots OpenBot parity work

<!-- SPECKIT_TEMPLATE_SOURCE: goal | v2.2 -->
<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->
<!-- GOAL_AUTHORING: .skilled/skills/sk-doc/sk-create-goal/SKILL.md -->

---

<!-- ANCHOR:directive -->
## 1. DURABLE DIRECTIVE

**Objective:** Leave nothing of the skilled-bots OpenBot parity work open, untested, unverified or undocumented: every deferred finding, coverage gap, runtime fault and ranked recommendation built or declined by the operator, a channel history system built, docs matching code, and the branch merged into `main` with its worktrees removed.

### Decisions

Frozen choices. Changing one is an amendment.

| ID | Decision |
|----|----------|
| D1 | The parent holds only `spec.md`, `goal.md` and the operator rulings. |
| D2 | One writer per file. Runtime lane: 003, 004, 005, 008's runtime half. Crate lane: 001's crate half, 006, 007, one crate writer. |
| D3 | Every behaviour fix lands with a test that failed first, after the finding is confirmed in the code. |
| D4 | Lifts only from MIT or Apache-2.0, each with a `THIRD_PARTY_NOTICES.md` row. The "Do not adopt" rows of `fable-review.md` stay unbuilt, recorded with reasons. |
| D5 | Claude sub-agents and reviews: Opus 5.5 medium, at most three (Q127). DeepSeek workers: `pi-worker.sh`, at most eight on disjoint files (Q133). Full suites: `suite-lock.sh`. |
| D6 | An install, a release publish, a push to `main` and a worktree removal wait for the operator's yes. |
| D7 | A child closes only once a review leaves no P0 or P1 open. |
| D8 | Every behaviour change ships a playbook scenario, every chat change a test conversation, each run for real on an external executor CLI by an external agent, never Claude (Q146). |

<!-- /ANCHOR:directive -->

---

<!-- ANCHOR:binding -->
## 2. BINDING

**Read the child goal before working a phase.** Each is authoritative for its
phase and binds as if written here.

| Phase | Goal document |
|-------|---------------|
| 001 | `001-deferred-review-findings/goal.md` |
| 002 | `002-coverage-gaps/goal.md` |
| 003 | `003-runtime-faults/goal.md` |
| 004 | `004-channel-history-system/goal.md` |
| 005 | `005-logic-recommendations/goal.md` |
| 006 | `006-terminal-ux-recommendations/goal.md` |
| 007 | `007-terminal-visual-recommendations/goal.md` |
| 008 | `008-other-recommendations/goal.md` |
| 009 | `009-docs-refresh/goal.md` |
| 010 | `010-final-gate-and-merge/goal.md` |

**Precedence.** Decisions above outrank child detail. Child detail outranks any
summary of it. Name a conflict rather than resolving it silently.

**Stop.** Only the criteria below decide done. An evaluator sees the objective
string, not these files.
<!-- /ANCHOR:binding -->

---

<!-- ANCHOR:completion -->
## 3. COMPLETION CRITERIA

- [ ] `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh specs/system-skilled-bots/004-continuous-improvement/003-open-items-closeout --recursive --strict` prints `RESULT: PASSED` for the parent and ten children.
- [ ] `rg -l '\| (Unmet|Pending) \|' -g acceptance-criteria.md specs/system-skilled-bots/004-continuous-improvement/003-open-items-closeout | rg -c --include-zero .` prints `0`.
- [ ] `(cd .skilled/skills/system-skilled-bots/runtime && npm test && npm run typecheck) && cargo test --locked --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml` exits 0.
- [ ] `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-bots` prints `PASS` and `violations=0`, and this packet's `010-final-gate-and-merge/evidence/scenario-runs.md` holds one `| PASS |` row per scenario it counts and no `| FAIL |` row.
- [ ] `git fetch origin && git merge-base --is-ancestor origin/system-skilled-bots origin/main` exits 0.
- [ ] `git worktree list | rg -c --include-zero '/6(4[0-9]|5[0-4])-'` prints `0`.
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
| Packet scaffolded with ten children | Done | `create.sh --level phase-parent` and `create.sh --phase --phases 10` exited 0 on 2026-12-05 |
| Operator rulings Q138 to Q143 recorded | Done | `decision-record.md` |
| Q144 (3.4 and 3.5) | Pending | The operator asked for reference screenshots first |

### Deviations and findings

| Item | Note |
|------|------|
| Q146 adds D8 and a scenario-run criterion | Criteria merged to stay at seven and under 4,000 characters: the two suites share one criterion, the validator and the run record share another |
| Q141 widens Fable item 1.3 | A full history system replaces the size M append, so it is its own child, 004 |
<!-- /ANCHOR:log -->
