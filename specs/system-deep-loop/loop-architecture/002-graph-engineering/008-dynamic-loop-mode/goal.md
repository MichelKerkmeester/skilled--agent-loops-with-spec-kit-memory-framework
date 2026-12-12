---
title: "Goal: Dynamic loop mode for system-deep-loop"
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
    packet_pointer: "system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode"
    last_updated_at: "2026-12-10T17:31:03Z"
    last_updated_by: "scaffold"
    recent_action: "Authored the durable directive"
    next_safe_action: "Execute against the completion criteria"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "claude-opus-2026-12-10"
      parent_session_id: null
    completion_pct: 0
    open_questions: []
    answered_questions: []
---
# Goal: Dynamic loop mode for system-deep-loop

<!-- SPECKIT_TEMPLATE_SOURCE: goal | v2.2 -->
<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->
<!-- GOAL_AUTHORING: .skilled/skills/sk-doc/sk-create-goal/SKILL.md -->

---

<!-- ANCHOR:directive -->
## 1. DURABLE DIRECTIVE
<!-- FILL: Write one sentence: what the packet is for, not how. GOOD: Keep only the newest n archives on request. WEAK: Improve the script. -->

**Objective:** Give operators one system-deep-loop command that builds a bounded, verified loop on the spot and nests it in the packet, phase or goal that owns it.

### Decisions

Frozen choices. Changing one is an amendment.

| ID | Decision |
|----|----------|
| D2 | Build workers are GPT Luna xhigh fast (cli-codex) or DeepSeek V4.1 Flash max (opencode-go, cli-mistral-vibe), never Claude, and each result is verified. Opus runs only the 007 research. |
| D3 | The mode composes goals, phase children, the runtime and validate.sh, adding no framework a small loop spec could replace. |
| D4 | All work stays in worktree 673, uncommitted and unpushed unless the operator asks. |
| D5 | The command is `/deep:loop`. Bounds live in a goal.md `Loop:` row, items in `loop.md`, round state in `loop-state.jsonl`. |
| D6 | A change must improve UX, automation, reliability or effectiveness, or it is overengineering. |
| D7 | After the 007 synthesis, DeepSeek V4.1 Flash max workers build its adopt-now items in 008 unattended, taking recommended options and logging blockers. |

<!-- /ANCHOR:directive -->

---

<!-- ANCHOR:binding -->
## 2. BINDING
<!-- FILL: List each child phase and its goal path. Name the precedence rule. GOOD: 001 and 002. Decisions here outrank child detail. WEAK: Children are bound. -->

**Read the child goal before working a phase.** Each is authoritative for its
phase and binds as if written here.

| Phase | Goal document |
|-------|---------------|
| 001-research | `001-research/goal.md` |
| 002-contract | `002-contract/goal.md` |
| 003-runner | `003-runner/goal.md` |
| 004-wiring | `004-wiring/goal.md` |
| 005-docs-playbook | `005-docs-playbook/goal.md` |
| 006-live-trials | `006-live-trials/goal.md` |
| 007-graph-teachings-research | `007-graph-teachings-research/goal.md` |
| 008-teachings-build | `008-teachings-build/goal.md` |
| 009-review-remediation | `009-review-remediation/goal.md` |
| 010-integration-polish | `010-integration-polish/goal.md` |

**Precedence.** Decisions above outrank child detail. Child detail outranks any
summary of it. Name a conflict rather than resolving it silently.

**Stop.** Only the criteria below decide done. An evaluator sees the objective
string, not these files.
<!-- /ANCHOR:binding -->

---

<!-- ANCHOR:completion -->
## 3. COMPLETION CRITERIA
<!-- FILL: Write one command-checkable criterion per line. GOOD: `--keep 3` leaves 3 archives in `logs/archive` and exits 0. WEAK: The work is done. -->

- [x] 001-research/research/research.md answers ten research questions, each with a cited path:line.
- [x] 001-research/implementation-summary.md holds a ranked recommendation list and a loop-spec contract with a bots example.
- [x] validate.sh --strict --recursive on 008-dynamic-loop-mode prints RESULT: PASSED for every folder.
- [x] `/deep:loop` routes through the system-deep-loop hub and two real loops have run to a recorded stop with `loop.cjs`.
- [x] Every adopt-now item in 007's implementation-summary.md is built in 008 with passing tests, or logged there as blocked.
- [x] git status in worktree 673 lists changes only under 008-dynamic-loop-mode, 002-graph-engineering metadata, the system-deep-loop hub, the sk-create-goal lint, /deep:loop with its mirrors and advisor wiring, and the files the 009 and 010 spec.md files list or generate.
- [x] Every finding in 009-review-remediation/scratch/findings-inventory.tsv is closed in its acceptance-criteria.md or named out of scope.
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
| Research fan-out | Done | Both lineages exited 0 with 5 iterations each, 10 of 10 route-proof records |
| Synthesis and evidence check | Done | research/research.md written, with three citations corrected |
| Validation | Done | validate.sh --strict printed RESULT: PASSED (errors=0) for 008 and 001-research |
| Scope | Done | git status lists only 008-dynamic-loop-mode/ and 002 graph-metadata.json |
| Recursive validation | Done | validate.sh --strict --recursive on 008-dynamic-loop-mode printed RESULT: PASSED nine times (parent and phases 001-008), exit 0. 007 keeps one SOURCE_TAGS warning for gitignored context paths |
| Routing and live loops | Done | advisor routes a /deep:loop prompt to system-deep-loop, workflowMode loop, packet deep-loop, policy hash d8196a58. status prints stop done for run-1 and stop capped for run-2 |
| 007 final synthesis | Done | fresh Opus high pass wrote research.md and the final ranking (5 adopt-now, 9 adopt-later, 14 reject). 007 validate --strict RESULT: PASSED. The closeout halt count_only_state_findings_not_reconstructed is recorded in its Known Limitations and the research was not rerun |
| 008 teachings build | Done | all 5 adopt-now items built by DeepSeek V4.1 Flash max workers, none blocked. Runner 51/51, goal lint 47/47, parent-skill-check 0, four playbook scripts exit 0, hub at 2.3.0.1, manifest fresh |
| Scope | Done | git status lists nothing outside 008-dynamic-loop-mode, 002-graph-engineering metadata, the system-deep-loop hub, compiled-routing files, sk-create-goal and /deep:loop with its four runtime mirrors |
| Continuity save | Done | /speckit:save --full-auto wrote continuity to 008-teachings-build (completion 100). No pending operator answers this session |
| Criterion 6 correction | Done | Q003: 4 trigger-index files restored to HEAD, criterion 6 amended; full git status maps every path to the amended scope; slice 3999 chars (ok) |

### Deviations and findings

| Item | Note |
|------|------|
| Executor shape | cli-mistral-vibe runs only as a fan-out lineage, so the ten iterations are spread over two lineages and cannot be extended with --extend |
<!-- /ANCHOR:log -->
