---
title: "Feature Specification: Phase 19: performance-audit"
description: "A phase parent for the RAM and CPU performance audit: a measured baseline over four surfaces and one two-lineage deep-research fan-out of Vibe deepseek-flash x12 beside Fable 5.2 high x1, a re-measured and peer-reviewed ranking, then a build of the rows the operator approves."
trigger_phrases:
  - "performance audit"
  - "phase 19 performance audit"
  - "ram and cpu audit"
  - "skilled bots performance"
importance_tier: "important"
contextType: "general"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/003-openbot-parity-build/019-performance-audit"
    last_updated_at: "2026-12-01T14:00:00Z"
    last_updated_by: "019-plan"
    recent_action: "Planned the phase parent and its three children"
    next_safe_action: "Run child 001 from its tasks.md T001"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "019-plan-parent"
      parent_session_id: null
    completion_pct: 100
    open_questions: []
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: phase-parent-spec | v2.3 -->
<!-- SPECKIT_LEVEL: 2 -->
<!-- CONTENT DISCIPLINE: PHASE PARENT
  FORBIDDEN content (do NOT author at phase-parent level):
    - merge/migration/consolidation narratives (consolidate*, merged from, renamed from, collapsed, X→Y, reorganization history)
    - migrated from, ported from, originally in
    - heavy docs: plan.md, tasks.md, decision-record.md, implementation-summary.md. These belong in child phase folders only
  REQUIRED content (MUST author at phase-parent level):
    - Root purpose: what problem does this entire phased decomposition solve?
    - Sub-phase list: which child phase folders exist and what each one does
    - What needs done: the high-level outcome the phases work toward
-->

# Feature Specification: Phase 19: performance-audit

<!-- ANCHOR:metadata -->
## 1. METADATA

| Field | Value |
|-------|-------|
| **Level** | 2 |
| **Priority** | P1 |
| **Status** | Complete |
| **Created** | 2026-12-01 |
| **Branch** | `system-skilled-bots` |
| **Parent Spec** | `../spec.md` |
| **Parent Packet** | `system-skilled-bots/003-openbot-parity-build` |
| **Phase** | 19 of 19 |
| **Predecessor** | `018-improvements-build` |
| **Successor** | None |
| **Handoff Criteria** | Child 001 closes with a baseline over all four surfaces at three runs or more and a merged registry of 13 iterations, 1 of them Fable's. Child 002 closes with a ranked table on re-measured numbers, `research/peer-review.md` ending `Final verdict: PASS` and the operator's approved rows recorded. Child 003 closes with every approved row shown better than 002's re-measure past the noise margin by the same harness case, with 001's baseline kept beside it, and `validate.sh --recursive --strict` prints `RESULT: PASSED` for this folder. |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:problem -->
## 2. PROBLEM & PURPOSE

### Problem Statement
No phase has measured how much memory and CPU skilled bots spends. Seven orphaned `bots-ui` processes [SOURCE: .skilled/crates/bots-tui/Cargo.toml:15] from a review's pty tests ran at about 90% CPU each for 5.5 hours and ignored SIGTERM. They pushed the machine load to about 15. Under that load the npm suite's two-drain chain case took 49 s and its cleanup hook timed out, where the same file passes in 28 s at normal load [SOURCE: .skilled/skills/system-skilled-bots/runtime/tests/chain.vitest.ts:477]. The full npm suite at `6ea1189a742` runs 67 files and 1248 tests in about 180 s wall and about 2300 s summed test time. The operator asked on 2026-12-01 for a dedicated RAM and CPU audit, improvement and research phase, decision Q054 in `../decision-record.md`.

### Purpose
One measured baseline and one evidence-ranked list of RAM and CPU improvements across the runtime, its long-lived jobs, the screen and the test suites, then a build of the rows the operator approves, each shown against that baseline.

> **Phase-parent note:** This `spec.md` and `goal.md` are the only authored documents at the parent level. The plan, tasks, acceptance criteria and continuity of each work stream live in the three child folders listed in the Phase Documentation Map below.
<!-- /ANCHOR:problem -->

---

<!-- ANCHOR:scope -->
## 3. SCOPE

### In Scope
- A measurement harness and a baseline over the four surfaces, the runtime and CLI, the long-lived launchd jobs, the `bots-ui` screen and the npm and cargo suites. Every run takes a temp checkout through `--repo` and a temp state root through `SKILLED_BOTS_STATE_ROOT`, never a real job [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/state-root.ts:44]. Then one `/deep:research:auto` fan-out, `vibe` on `cli-mistral-vibe` with `deepseek-flash` at max for 12 iterations beside `fable` on `cli-claude-code` with `claude-fable-5-2` at `high` for 1 (child 001)
- A re-measure on the head 003 builds from, an Opus 5.5 medium synthesis that ranks the findings by value and cost with evidence and a plan seed, a fresh Fable 5.2 medium peer review and the operator's approval (child 002)
- The build of the approved rows, each shown better than 002's re-measure past the noise margin with the same harness case, with 001's baseline kept beside it (child 003)

### Out of Scope
- Any real `launchctl`, `brew`, network or keychain call and any write to the real state root or `~/Library/LaunchAgents`
- Any product change in children 001 and 002
- Any row the operator has not approved
- Any change that lets a bot start, queue, schedule or answer another bot
- The desktop app, a research skip list and a browser computer per bot, which the build goal's D6 keeps out

### Files to Change
Every write lands under the three children's own folders, except the product files that 003 changes. Each child's `spec.md` section 3 lists its files.

| File Path | Change Type | Phase | Description |
|-----------|-------------|-------|-------------|
| `001-measure-and-audit/scratch/harness/` | Create | 001 | The harness `measure.mjs` and its case table `cases.json` |
| `001-measure-and-audit/scratch/baseline.md` and `baseline.jsonl` | Create | 001 | The baseline, one row per case and metric |
| `001-measure-and-audit/research/` | Create | 001 | The fan-out's lineages, merged registry and `research.md`, written by the workflow |
| `002-synthesis/scratch/remeasure.md` and `002-synthesis/research/` | Create | 002 | The re-measure, the synthesis, the peer review and the approval lines |
| The product files each approved row names | Modify | 003 | Listed in 003's `tasks.md` once the operator approves its rows |
<!-- /ANCHOR:scope -->

---

<!-- ANCHOR:phase-map -->
## PHASE DOCUMENTATION MAP

> This spec uses phased decomposition. Each phase is an independently executable child spec folder. All implementation details (plan, tasks, checklist, decisions, continuity) live inside the phase children.

| Phase | Folder | Focus | Status |
|-------|--------|-------|--------|
| 1 | 001-measure-and-audit/ | A measurement harness and a baseline over the runtime, the long-lived jobs, the screen and the suites, then 13 research iterations, Vibe x12 beside Fable 5.2 high x1, ids `PF-01` upward | Complete |
| 2 | 002-synthesis/ | A re-measure on the head 003 builds from, an Opus 5.5 medium ranking by value and cost, a fresh Fable 5.2 medium review and the operator's approval | Complete |
| 3 | 003-improvements-build/ | The approved `PF-` rows, built by Vibe workers and each shown better than 002's re-measure past the noise margin with the same harness case, with 001's baseline kept beside it | Complete |

### Phase Transition Rules

- Each phase MUST pass `validate.sh` independently before the next phase begins
- Parent spec tracks aggregate progress via this map
- Use `/speckit:resume [parent-folder]/[NNN-phase]/` to resume a specific phase
- Run `validate.sh --recursive` on parent to validate all phases as integrated unit
- 001 waits for no other phase. It starts now on the integration head and reads the product without changing it.
- 002 opens once 001 closes. Its re-measure waits for 018.012, 018.013, 018.014, 018.019 and the 018.009 follow-up, the head 003 builds from.
- 003 opens once 002 closes and once every 018 code unit above has merged, so it never shares a file with a unit in flight. This timing is the coordinator's reading of Q054.
- Every full `npm test`, `cargo test`, release build or soak runs through `suite-lock.sh`.

### Phase Handoff Criteria

| From | To | Criteria | Verification |
|------|-----|----------|--------------|
| 001-measure-and-audit | 002-synthesis | The baseline covers all four surfaces at three runs or more, the merged registry reads 13 iterations with 1 from Fable and every acceptance row is Met | `node -e "const d='./specs/system-skilled-bots/003-openbot-parity-build/019-performance-audit/001-measure-and-audit/research/';console.log(require(d+'findings-registry.json').metrics.iterationsCompleted,require(d+'lineages/fable/findings-registry.json').metrics.iterationsCompleted)"` prints `13 1` |
| 002-synthesis | 003-improvements-build | The review ends `Final verdict: PASS`, `research/research.md` holds the `Approved rows:` line and every acceptance row is Met | `rg -c '^Final verdict: PASS$' specs/system-skilled-bots/003-openbot-parity-build/019-performance-audit/002-synthesis/research/peer-review.md` prints `1` |
<!-- /ANCHOR:phase-map -->

---

<!-- ANCHOR:questions -->
## 4. OPEN QUESTIONS

- None block the plan.
- The 12 Vibe iterations, three per surface, are the coordinator's default and not the operator's, and they are revisable (Q054).
- The Signal daemon and the tunnel are third-party binaries that need the network, so 001 reads their rendered jobs and does not run them.
<!-- /ANCHOR:questions -->

---

## RELATED DOCUMENTS

- **Phase children**: the three `[0-9][0-9][0-9]-*/` folders beside this file
- **Parent Spec**: `../spec.md`
- **Parent Goal**: `../goal.md`, whose row for this phase binds this packet's `goal.md`
- **Decisions**: Q054 in `../decision-record.md`
