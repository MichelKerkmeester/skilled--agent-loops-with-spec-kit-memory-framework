---
title: "Decision Record: Phase 19.3: improvements-build"
description: "The amendments to the verdict rule, the PF-06 score, the further-fall bars, the reviewers, the one row with a stop rule and the row built by waiting on markers, each with the operator decision or rule behind it and the four rows the operator's reviewer ruled on."
trigger_phrases:
  - "019-003 improvements build decisions"
importance_tier: "normal"
contextType: "implementation"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/003-openbot-parity-build/019-performance-audit/003-improvements-build"
    last_updated_at: "2026-12-02T23:30:00Z"
    last_updated_by: "019-003-plan"
    recent_action: "Recorded the amendments the approval carries"
    next_safe_action: "Build the waves in plan.md section 3"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "019-003-dr"
      parent_session_id: null
    completion_pct: 100
    open_questions: []
    answered_questions: []
---

# Decision Record: Phase 19.3: improvements-build

<!-- SPECKIT_TEMPLATE_SOURCE: decision-record | v2.2 -->
<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->

The other docs of this folder name `ADR-001` as the record for a close with no approved row. Q081 approved twelve rows, so that record was never needed and `ADR-001` below is the first amendment.

---

<!-- ANCHOR:adr-001 -->
## ADR-001: PF-07 and PF-09 are read with a copy of the harness on both heads

### Metadata

| Field | Value |
|-------|-------|
| **Status** | Accepted |
| **Date** | 2026-12-02 |
| **Deciders** | The operator (Q081 in `../../decision-record.md`) |

---

<!-- ANCHOR:adr-001-context -->
### Context

Neither row has a case in 001's baseline. D3 compares an after median with 002's re-measure, so as written it can never score them. The fourth approval question said: "PF-07 and PF-09 have no case in the baseline, so ticking either also approves a small change to 019.003's rule D3 first." Both were ticked.

### Constraints

- 001's folder and 002's folder stay as they are.
- The `better` rule itself does not change.
<!-- /ANCHOR:adr-001-context -->

---

<!-- ANCHOR:adr-001-decision -->
### Decision

**We chose**: a copy of 001's harness under `scratch/harness/` with four new cases, read on 002's head `4cde0025d48` and on the after head back to back.

**How it works**: The copy is taken into the detached worktree D3 describes, so `head` in each line is the head it measured. The re-run is named `rerun-n` and the after run `after-n`, as T004 names them, and the two are back to back. Baseline median reads `none` for both rows. For PF-07 the stop rule of its seed is read first, on `4cde0025d48` alone: when the wall median at 20000 runs is at most 2 times the wall median at 200, the row ends, its Verdict reads `waived` against ADR-006 with the numbers and no product file changes for it.
<!-- /ANCHOR:adr-001-decision -->

---

<!-- ANCHOR:adr-001-alternatives -->
### Alternatives Considered

| Option | Pros | Cons | Score |
|--------|------|------|-------|
| **Harness copy on both heads (chosen)** | the same code measures both sides | seeding 20000 runs costs minutes per attempt | 8/10 |
| Edit 001's harness in place | no copy | changes a closed unit's evidence | 3/10 |
| Leave both rows out | no new case | the operator ticked both | 2/10 |

**Why this one**: it follows the decision named in the metadata. The scores are the orchestrator's judgment and not the operator's.
<!-- /ANCHOR:adr-001-alternatives -->

---

<!-- ANCHOR:adr-001-consequences -->
### Consequences

**What improves**:
- both rows can read `better`, `waived` or be reverted by one rule.

**What it costs**:
- the copy can drift from 001's script. Mitigation: `diff` of the two files shows only the named additions.

**Risks**:

| Risk | Impact | Mitigation |
|------|--------|------------|
| The two loads differ by more than 2.0 | M | D3's second attempt and its `waived` path |
<!-- /ANCHOR:adr-001-consequences -->

---

<!-- ANCHOR:adr-001-five-checks -->
### Five Checks Evaluation

| # | Check | Result | Evidence |
|---|-------|--------|----------|
| 1 | **Necessary?** | PASS | D3 cannot score a row with no baseline case |
| 2 | **Beyond Local Maxima?** | PASS | three options were weighed |
| 3 | **Sufficient?** | PASS | no product file and no verdict margin changes |
| 4 | **Fits Goal?** | PASS | it serves D3 and criterion 1 |
| 5 | **Open Horizons?** | PASS | a later reading can replace it by a new record |

**Checks Summary**: 5/5 PASS
<!-- /ANCHOR:adr-001-five-checks -->

---

<!-- ANCHOR:adr-001-impl -->
### Implementation

**What changes**:
- `goal.md` log, `spec.md` scope, `plan.md` section 3 and T004, T012 and T111 in `tasks.md`.

**How to roll back**: revert the commit that carries this record.
<!-- /ANCHOR:adr-001-impl -->
<!-- /ANCHOR:adr-001 -->

---

<!-- ANCHOR:adr-002 -->
## ADR-002: PF-06 is scored on treeCpuMs of the ui-idle lines

### Metadata

| Field | Value |
|-------|-------|
| **Status** | Accepted |
| **Date** | 2026-12-02 |
| **Deciders** | The operator (Q081 in `../../decision-record.md`), on the first check of the approved row |

---

<!-- ANCHOR:adr-002-context -->
### Context

The report leaves out what the screen's children cost. The `ui-idle` lines of `remeasure.jsonl` and `after.jsonl` hold it as `treeCpuMs`, median 7828.5 ms with a spread of 291.2 ms on the re-measure. Reviewer finding RC-01 adds that the harness shim answers the 5000 item inbox only when the first argument is `inbox`.

### Constraints

- No new metric is added to the harness.
- `ui-inbox-large` must still draw 5000 items.
<!-- /ANCHOR:adr-002-context -->

---

<!-- ANCHOR:adr-002-decision -->
### Decision

**We chose**: read the median and spread of `treeCpuMs` from the jsonl lines, and keep `inbox` as the first argument of the refresh call.

**How it works**: The new call is `bots inbox --json --with <parts>`. The copy of the shim also answers that form with the large inbox as its `inbox` part, so `ui-inbox-large` still measures 5000 items on both heads.
<!-- /ANCHOR:adr-002-decision -->

---

<!-- ANCHOR:adr-002-alternatives -->
### Alternatives Considered

| Option | Pros | Cons | Score |
|--------|------|------|-------|
| **treeCpuMs, inbox first (chosen)** | the field is already in both files | read from the jsonl, not from the report | 9/10 |
| Add a report column | visible in the report | changes 001's report format | 5/10 |
| Score cpu-time | in the report | leaves out every child, which is the cost of the row | 2/10 |

**Why this one**: it follows the decision named in the metadata. The scores are the orchestrator's judgment and not the operator's.
<!-- /ANCHOR:adr-002-alternatives -->

---

<!-- ANCHOR:adr-002-consequences -->
### Consequences

**What improves**:
- the row is judged on the cost it cuts.

**What it costs**:
- the number has to be read by a command and not from `after.md`. Mitigation: T004 names the command.

**Risks**:

| Risk | Impact | Mitigation |
|------|--------|------------|
| The shim copy answers wrongly and the case ends with no-inbox-frame | M | T110 runs `ui-inbox-large` once on the copy before its commit |
<!-- /ANCHOR:adr-002-consequences -->

---

<!-- ANCHOR:adr-002-five-checks -->
### Five Checks Evaluation

| # | Check | Result | Evidence |
|---|-------|--------|----------|
| 1 | **Necessary?** | PASS | the report leaves the scored field out |
| 2 | **Beyond Local Maxima?** | PASS | three options were weighed |
| 3 | **Sufficient?** | PASS | no product file and no verdict margin changes |
| 4 | **Fits Goal?** | PASS | it serves D3 and criterion 1 |
| 5 | **Open Horizons?** | PASS | a later reading can replace it by a new record |

**Checks Summary**: 5/5 PASS
<!-- /ANCHOR:adr-002-five-checks -->

---

<!-- ANCHOR:adr-002-impl -->
### Implementation

**What changes**:
- `plan.md` section 3, T004 and T110 in `tasks.md` and the PF-06 row of `spec.md`.

**How to roll back**: revert the commit that carries this record.
<!-- /ANCHOR:adr-002-impl -->
<!-- /ANCHOR:adr-002 -->

---

<!-- ANCHOR:adr-003 -->
## ADR-003: Rows that follow another row on one case have their own bar

### Metadata

| Field | Value |
|-------|-------|
| **Status** | Accepted |
| **Date** | 2026-12-02 |
| **Deciders** | The operator (Q081 in `../../decision-record.md`), on the first checks of the approved rows |

---

<!-- ANCHOR:adr-003-context -->
### Context

PF-11, PF-04, PF-08, PF-12, PF-13 and PF-15 share a case with another approved row. Without a reading between them the later row would ride on the gain of the earlier one.

### Constraints

- Each reading has its own `--name`.
- The commit order keeps the two compared commits next to each other.
<!-- /ANCHOR:adr-003-context -->

---

<!-- ANCHOR:adr-003-decision -->
### Decision

**We chose**: each such row is scored by its First check in the ranked table, with the leading row's own reading as the thing to beat.

**How it works**: The Re-measure columns under `### Verdicts` hold the leading row's reading for PF-11 (`pf02`), PF-04 and PF-08 (`pf03`) and PF-13 (`pf12`). The row must also beat 002's re-measure by the larger spread. PF-12 leads on `ui-idle` and PF-15 stands alone on `cargo-suite`, so both are read against 002's re-measure. `spec.md` keeps 002's number in its Re-measure column.
<!-- /ANCHOR:adr-003-decision -->

---

<!-- ANCHOR:adr-003-alternatives -->
### Alternatives Considered

| Option | Pros | Cons | Score |
|--------|------|------|-------|
| **First check with interim readings (chosen)** | no row rides on another | about two and a half more hours of machine time | 8/10 |
| One after reading for all | short | a later row is credited with an earlier row's gain | 3/10 |
| Build one row per head and discard | cleanest | needs twelve heads | 4/10 |

**Why this one**: it follows the decision named in the metadata. The scores are the orchestrator's judgment and not the operator's.
<!-- /ANCHOR:adr-003-alternatives -->

---

<!-- ANCHOR:adr-003-consequences -->
### Consequences

**What improves**:
- every gain belongs to one row.

**What it costs**:
- more machine time. Mitigation: the readings are taken in detached worktrees of the row commits in one quiet window.

**Risks**:

| Risk | Impact | Mitigation |
|------|--------|------------|
| A bar is missed by the spread alone | M | one rework, then the commit is reverted and the numbers are reported |
<!-- /ANCHOR:adr-003-consequences -->

---

<!-- ANCHOR:adr-003-five-checks -->
### Five Checks Evaluation

| # | Check | Result | Evidence |
|---|-------|--------|----------|
| 1 | **Necessary?** | PASS | two rows share each of these cases |
| 2 | **Beyond Local Maxima?** | PASS | three options were weighed |
| 3 | **Sufficient?** | PASS | no product file and no verdict margin changes |
| 4 | **Fits Goal?** | PASS | it serves D3 and criterion 1 |
| 5 | **Open Horizons?** | PASS | a later reading can replace it by a new record |

**Checks Summary**: 5/5 PASS
<!-- /ANCHOR:adr-003-five-checks -->

---

<!-- ANCHOR:adr-003-impl -->
### Implementation

**What changes**:
- `plan.md` section 3 readings table and T004 and T013 in `tasks.md`.

**How to roll back**: revert the commit that carries this record.
<!-- /ANCHOR:adr-003-impl -->
<!-- /ANCHOR:adr-003 -->

---

<!-- ANCHOR:adr-004 -->
## ADR-004: Re-reviews of fix commits run on Opus 5.5 medium

### Metadata

| Field | Value |
|-------|-------|
| **Status** | Accepted |
| **Date** | 2026-12-02 |
| **Deciders** | The operator rule of 2026-12-02 evening |

---

<!-- ANCHOR:adr-004-context -->
### Context

T010 and the plan named Opus 5.5 high for the re-review of each fix commit. The operator rule of 2026-12-02 evening moves those re-reviews to medium. The Z2 review stays Fable 5.2 medium.

### Constraints

- The coordinator dispatches both reviewers.
- D6's Q049 fallback for Z2 stays.
<!-- /ANCHOR:adr-004-context -->

---

<!-- ANCHOR:adr-004-decision -->
### Decision

**We chose**: Opus 5.5 medium for T010's re-reviews and Fable 5.2 medium for Z2.

**How it works**: `evidence/review.md` keeps its row forms for Z2. T009's two commands stay as they are, since a re-review row names its executor and ends `pass` or `fail`.
<!-- /ANCHOR:adr-004-decision -->

---

<!-- ANCHOR:adr-004-alternatives -->
### Alternatives Considered

| Option | Pros | Cons | Score |
|--------|------|------|-------|
| **Opus medium re-reviews (chosen)** | follows the operator rule | less effort per re-review | 8/10 |
| Opus high re-reviews | more effort | contradicts the rule | 4/10 |
| Fable re-reviews | same model as Z2 | uses more Fable than the rule allows | 4/10 |

**Why this one**: it follows the decision named in the metadata. The scores are the orchestrator's judgment and not the operator's.
<!-- /ANCHOR:adr-004-alternatives -->

---

<!-- ANCHOR:adr-004-consequences -->
### Consequences

**What improves**:
- the plan and the rule agree.

**What it costs**:
- less effort per re-review. Mitigation: each fix commit is one finding in one file.

**Risks**:

| Risk | Impact | Mitigation |
|------|--------|------------|
| A re-review misses a fault | L | the full suites of T006 run after the last fix |
<!-- /ANCHOR:adr-004-consequences -->

---

<!-- ANCHOR:adr-004-five-checks -->
### Five Checks Evaluation

| # | Check | Result | Evidence |
|---|-------|--------|----------|
| 1 | **Necessary?** | PASS | T010 contradicted the operator rule |
| 2 | **Beyond Local Maxima?** | PASS | three options were weighed |
| 3 | **Sufficient?** | PASS | no product file and no verdict margin changes |
| 4 | **Fits Goal?** | PASS | it serves D3 and criterion 1 |
| 5 | **Open Horizons?** | PASS | a later reading can replace it by a new record |

**Checks Summary**: 5/5 PASS
<!-- /ANCHOR:adr-004-five-checks -->

---

<!-- ANCHOR:adr-004-impl -->
### Implementation

**What changes**:
- T010 in `tasks.md`, the Z3 row of `plan.md` and `goal.md` log.

**How to roll back**: revert the commit that carries this record.
<!-- /ANCHOR:adr-004-impl -->
<!-- /ANCHOR:adr-004 -->

---

<!-- ANCHOR:adr-005 -->
## ADR-005: PF-15 is built by waiting on markers

### Metadata

| Field | Value |
|-------|-------|
| **Status** | Accepted |
| **Date** | 2026-12-03 |
| **Deciders** | The coordinator (AUTO-DECISION, operator asleep), on the operator's tick in Q081 |

---

<!-- ANCHOR:adr-005-context -->
### Context

T112 as planned ended the row by its own stop rule, because `pty_smoke` is not the slowest binary. The operator ticked "Replaces fixed sleeps in the terminal tests with waits on output. The crate suite takes 33 s and about 80 percent of it is waiting. Tests only." The `slow-hold-answer` fixture's 2 s sleep is such a sleep, so the fixture may wait on a marker the test writes or reads. Its file is a test file and joins the row's files.

### Constraints

- The test still proves a hold that outlasts the first read.
- A pinning test fails when a fixed sleep comes back.
<!-- /ANCHOR:adr-005-context -->

---

<!-- ANCHOR:adr-005-decision -->
### Decision

**We chose**: the fixture waits on markers.

**How it works**: In `slow-hold-answer` a read waits only while the file `hold-reads` exists beside the log. It logs `fixture-read-held` once when it starts to wait, checks every 50 ms and gives up after 10 s. In both hold scenarios the answer waits for the file `release-answer` beside the log in the same way, with the same 10 s bound, in place of its 2 s sleep. `quit.rs` writes `hold-reads` before the tick, waits for `fixture-read-held` in place of its 300 ms sleep, presses the key, asserts the quit and writes `release-answer` only after the quit assertions. `fn pf_15_fixed_sleeps_do_not_come_back` reads the fixture and `quit.rs` through `include_str!` and fails when the hold block of the fixture holds a sleep of a whole second or more, or when `quit.rs` holds a `thread::sleep` over 50 ms. `pty_smoke.rs` keeps its sleeps, since it takes 1.48 s of the run.
<!-- /ANCHOR:adr-005-decision -->

---

<!-- ANCHOR:adr-005-alternatives -->
### Alternatives Considered

| Option | Pros | Cons | Score |
|--------|------|------|-------|
| **Waiting on markers (chosen)** | the hold lasts as long as the test needs and no longer | the fixture and the test now share two files | 8/10 |
| End the row | no code changes | the operator ticked the row | 3/10 |
| Shorten the sleep | one number changes | the hold may no longer outlast the read | 4/10 |

**Why this one**: it follows the decision named in the metadata. The scores are the orchestrator's judgment and not the operator's.
<!-- /ANCHOR:adr-005-alternatives -->

---

<!-- ANCHOR:adr-005-consequences -->
### Consequences

**What improves**:
- about 10 s less in `answer_flow`, inferred from the split.

**What it costs**:
- the fixture and the test now share two files. Mitigation: the pinning test fails when a fixed sleep comes back.

**Risks**:

| Risk | Impact | Mitigation |
|------|--------|------------|
| A hold that no longer outlasts the read | M | `pf_15` and the quit tests |
<!-- /ANCHOR:adr-005-consequences -->

---

<!-- ANCHOR:adr-005-five-checks -->
### Five Checks Evaluation

| # | Check | Result | Evidence |
|---|-------|--------|----------|
| 1 | **Necessary?** | PASS | the operator ticked the row and the fixture's sleep is the cost |
| 2 | **Beyond Local Maxima?** | PASS | three options were weighed |
| 3 | **Sufficient?** | PASS | no product file and no verdict margin changes |
| 4 | **Fits Goal?** | PASS | it serves D3 and criterion 1 |
| 5 | **Open Horizons?** | PASS | a later reading can replace it by a new record |

**Checks Summary**: 5/5 PASS
<!-- /ANCHOR:adr-005-five-checks -->

---

<!-- ANCHOR:adr-005-impl -->
### Implementation

**What changes**:
- T112 in `tasks.md` and the PF-15 rows of `plan.md`.

**How to roll back**: revert the commit that carries this record.
<!-- /ANCHOR:adr-005-impl -->
<!-- /ANCHOR:adr-005 -->

---

<!-- ANCHOR:adr-006 -->
## ADR-006: PF-07 ends by its stop rule

### Metadata

| Field | Value |
|-------|-------|
| **Status** | Accepted |
| **Date** | 2026-12-03 |
| **Deciders** | The stop rule the operator approved with the row (Q081 in `../../decision-record.md`), applied by the orchestrator |

---

<!-- ANCHOR:adr-006-context -->
### Context

T111 as planned reads `seedcheck` first. The stop rule the operator approved with the row says that when the wall median of `cli-status-seed-20000` is at most 2 times that of `cli-status-seed-200`, the row ends, its Verdict reads `waived` against this record with the numbers and no product file changes for it. The reading was taken in W0 with the harness copy on head `4cde0025d48`, 3 runs per case. It is recorded in `scratch/seedcheck.md`. Wall is in ms.

| Case | Median | Runs | Spread (max minus min) | Median load |
|------|--------|------|------------------------|-------------|
| `cli-status-seed-200` | 139.4 | 139.4, 217.3, 137 | 80.3 | 6.21 |
| `cli-status-seed-2000` | 145.8 | 145.8, 145, 147.9 | 2.9 | 5.55 |
| `cli-status-seed-20000` | 227.1 | 262.7, 205.4, 227.1 | 57.3 | 4.52 |

The ratio 227.1 / 139.4 is 1.63, at most 2, so the row ends.

The second reading, `seedcheck-2`, was taken in the quiet window on the same head and is recorded in `scratch/seedcheck-2.md`.

| Case | Median | Runs | Spread (max minus min) | Median load |
|------|--------|------|------------------------|-------------|
| `cli-status-seed-200` | 134 | 134.5, 134, 132 | 2.5 | 3.56 |
| `cli-status-seed-2000` | 135.4 | 136.3, 134.8, 135.4 | 1.5 | 2.21 |
| `cli-status-seed-20000` | 198 | 199.5, 198, 192.9 | 6.6 | 2.88 |

The ratio 198 / 134 is 1.48, at most 2, so this record stands.

### Constraints

- No product file changes for the row.
- The pinning test is the only code change.
- A ratio above 2 in the quiet reading needs a new record, not an edit of this one.
<!-- /ANCHOR:adr-006-context -->

---

<!-- ANCHOR:adr-006-decision -->
### Decision

**We chose**: the row ends by its stop rule.

**How it works**: The Verdict reads `waived` in the Approved rows table of `spec.md` and under `### Verdicts` of `implementation-summary.md`, with the medians, spreads and loads above. No product file changes for the row. The only code change is `describe('PF-07 the status read names the newest run of each bot'` in `.skilled/skills/system-skilled-bots/runtime/tests/status-index.vitest.ts`, which holds the read to one row per bot with the newest run id and the same report as a full read. `plan.md` section 3 reads `seedcheck` again in the quiet window when its first ratio lies between 1.5 and 2.5. 1.63 lies there, so the coordinator takes that second reading with T004. If that reading gives a ratio above 2, a new record supersedes this one and the row is built as T111 (a) to (c) set out. Until then the verdict is `waived`.
<!-- /ANCHOR:adr-006-decision -->

---

<!-- ANCHOR:adr-006-alternatives -->
### Alternatives Considered

| Option | Pros | Cons | Score |
|--------|------|------|-------|
| **End by the rule (chosen)** | no product change and the row closes on a reading already taken | the 20000-row read keeps its 87.7 ms over the 200-row case | 8/10 |
| Build the bounded read anyway | the read gets faster | cost with no measured need, since 20000 rows add under 90 ms | 4/10 |
| Wait for the quiet reading before deciding | the decision rests on the quieter number | holds the build for a reading the coordinator takes later anyway | 5/10 |

**Why this one**: it follows the decision named in the metadata. The scores are the orchestrator's judgment and not the operator's.
<!-- /ANCHOR:adr-006-alternatives -->

---

<!-- ANCHOR:adr-006-consequences -->
### Consequences

**What improves**:
- the row closes on a reading already taken, and no product file changes for it.

**What it costs**:
- the 20000-row status read keeps its 87.7 ms over the 200-row case. Mitigation: the second quiet reading and a new record if the ratio exceeds 2.

**Risks**:

| Risk | Impact | Mitigation |
|------|--------|------------|
| The quiet reading gives a ratio above 2 | M | a new record supersedes this one and the row is built as T111 (a) to (c) set out |
| The 200-row median carries an 80.3 spread on 139.4 | M | the ratio is read on medians of three runs, and the quiet reading is taken again |
<!-- /ANCHOR:adr-006-consequences -->

---

<!-- ANCHOR:adr-006-five-checks -->
### Five Checks Evaluation

| # | Check | Result | Evidence |
|---|-------|--------|----------|
| 1 | **Necessary?** | PASS | the operator approved the stop rule with the row and the reading meets it |
| 2 | **Beyond Local Maxima?** | PASS | three options were weighed |
| 3 | **Sufficient?** | PASS | no product file and no verdict margin changes |
| 4 | **Fits Goal?** | PASS | it serves D3 and criterion 1 |
| 5 | **Open Horizons?** | PASS | a later reading can replace it by a new record |

**Checks Summary**: 5/5 PASS
<!-- /ANCHOR:adr-006-five-checks -->

---

<!-- ANCHOR:adr-006-impl -->
### Implementation

**What changes**:
- the PF-07 row of the Approved rows table in `spec.md`, the log of `goal.md` and `describe('PF-07 the status read names the newest run of each bot'` in `.skilled/skills/system-skilled-bots/runtime/tests/status-index.vitest.ts`.

**How to roll back**: revert the commit that carries this record.
<!-- /ANCHOR:adr-006-impl -->
<!-- /ANCHOR:adr-006 -->

---

<!-- ANCHOR:adr-007 -->
## ADR-007: PF-02 is kept and waived

### Metadata

| Field | Value |
|-------|-------|
| **Status** | Accepted |
| **Date** | 2026-12-03 |
| **Deciders** | The operator, asked through AskUserQuestion on 2026-12-03, answered "Ask fable" for PF-02 and PF-11 and "Ask same fable" for PF-09 and PF-12, so the Fable 5.2 medium reviewer's ruling under `## Ruling on the not-better rows` of the Z2 review `review-019-003-z2-r1.md`, kept in the coordinator's build state folder, binds as the operator's decision |

---

<!-- ANCHOR:adr-007-context -->
### Context

The row's metric is the `npm-suite` wall. It read 284695.2 on `4cde0025d48` and 269777.4 at the row's commit, a fall inside the margin of 54733.9, so the wall is level and the wall First check stays unmet. Suite CPU of the same two readings fell 21.6 percent: 551790, from the runs 553810, 551790 and 551200 with a spread of 2610 at load 4.64, to 432340, from the runs 432340, 432680 and 431780 with a spread of 900 at load 3.07. The fall of 119450 is past the margin of 2610 at loads 1.57 apart. It holds at the head, 556960 to 453240 with a spread of 10700 at loads 5.19 and 5.63. max-rss is level, 380.4 to 441.7 MB inside a spread of 66.7.

### Constraints

- The row's config and its test `describe('PF-02 ` stay.
- Only the PF-02 Verdict cells change.
<!-- /ANCHOR:adr-007-context -->

---

<!-- ANCHOR:adr-007-decision -->
### Decision

**We chose**: the row is kept and its Verdict reads `waived`.

**How it works**: The Verdict reads `waived` in the Approved rows table of `spec.md` and under `### Verdicts` of `implementation-summary.md`, with the readings above. The row's config and its test `describe('PF-02 ` stay, so nothing the row built leaves the tree.
<!-- /ANCHOR:adr-007-decision -->

---

<!-- ANCHOR:adr-007-alternatives -->
### Alternatives Considered

| Option | Pros | Cons | Score |
|--------|------|------|-------|
| **Keep the row and waive it (chosen)** | the CPU fall of 21.6 percent stays in the tree | the wall the row names does not move, so the row cannot read `better` | 8/10 |
| Revert the row's commit | the suite returns to one config | loses a CPU fall of 119450 that holds at the head | 4/10 |

**Why this one**: it follows the decision named in the metadata. The scores are the orchestrator's judgment and not the operator's.
<!-- /ANCHOR:adr-007-alternatives -->

---

<!-- ANCHOR:adr-007-consequences -->
### Consequences

**What improves**:
- the suite keeps a CPU fall of 119450 past a margin of 2610 at loads 1.57 apart and again at the head.

**What it costs**:
- the wall the row names is level, so the row adds no wall gain. Mitigation: the readings above record where the gain went.

**Risks**:

| Risk | Impact | Mitigation |
|------|--------|------------|
| A later reading finds the CPU fall was load noise | M | the fall holds at the head at loads 5.19 and 5.63 |
<!-- /ANCHOR:adr-007-consequences -->

---

<!-- ANCHOR:adr-007-five-checks -->
### Five Checks Evaluation

| # | Check | Result | Evidence |
|---|-------|--------|----------|
| 1 | **Necessary?** | PASS | the wall reads level while CPU fell 21.6 percent, so a ruling was owed |
| 2 | **Beyond Local Maxima?** | PASS | the keep and the revert were both weighed |
| 3 | **Sufficient?** | PASS | no product file and no verdict margin changes |
| 4 | **Fits Goal?** | PASS | criterion 1 counts `better` or `waived` |
| 5 | **Open Horizons?** | PASS | a later reading can replace it by a new record |

**Checks Summary**: 5/5 PASS
<!-- /ANCHOR:adr-007-five-checks -->

---

<!-- ANCHOR:adr-007-impl -->
### Implementation

**What changes**:
- the PF-02 Verdict cells of the Approved rows table in `spec.md` and of `### Verdicts` in `implementation-summary.md`.

**How to roll back**: revert the commit that carries this record.
<!-- /ANCHOR:adr-007-impl -->
<!-- /ANCHOR:adr-007 -->

---

<!-- ANCHOR:adr-008 -->
## ADR-008: PF-11 is reverted

### Metadata

| Field | Value |
|-------|-------|
| **Status** | Accepted |
| **Date** | 2026-12-03 |
| **Deciders** | The operator, asked through AskUserQuestion on 2026-12-03, answered "Ask fable" for PF-02 and PF-11 and "Ask same fable" for PF-09 and PF-12, so the Fable 5.2 medium reviewer's ruling under `## Ruling on the not-better rows` of the Z2 review `review-019-003-z2-r1.md`, kept in the coordinator's build state folder, binds as the operator's decision |

---

<!-- ANCHOR:adr-008-context -->
### Context

The wall is read against the `pf02` reading, 269777.4 to 315348.4, the runs 282071.1, 315348.4 and 319918.5 against 256277.4, 269777.4 and 311011.3. The rise of 45571 lies inside the margin of 54733.9, so neither a gain nor a harm is shown. CPU is level, 432340 to 437120. max-rss 441.7 to 330.1 MB with a spread of 122.7 shows no gain. The row was approved because `runner.vitest.ts` set the suite wall by itself. After the split the largest file was 0.465 to 0.523 of the wall and the wall still did not fall, so the premise failed.

### Constraints

- The 77 runner tests go back into `runner.vitest.ts`.
- The test README and three feature-catalog pages name `runner.vitest.ts` again.
<!-- /ANCHOR:adr-008-context -->

---

<!-- ANCHOR:adr-008-decision -->
### Decision

**We chose**: the row is reverted.

**How it works**: The revert of `6bdeacf7169` puts the 77 runner tests back into `runner.vitest.ts` and makes the test README and three feature-catalog pages name that file again. The Verdict reads `waived` against this record in the Approved rows table of `spec.md` and under `### Verdicts` of `implementation-summary.md`. The row's test left with its code, so goal criterion 2 and AC-003 do not count a missing `describe('PF-11 ` for this row. A settling reading of the head before and after the revert is recorded under `### Probes` of `implementation-summary.md`.
<!-- /ANCHOR:adr-008-decision -->

---

<!-- ANCHOR:adr-008-alternatives -->
### Alternatives Considered

| Option | Pros | Cons | Score |
|--------|------|------|-------|
| **Revert the split (chosen)** | the 77 runner tests sit in one file again, as the premise assumed | the split work is discarded | 8/10 |
| Keep the split and waive it | the files stay smaller | keeps a change whose premise failed and that moved no wall | 4/10 |

**Why this one**: it follows the decision named in the metadata. The scores are the orchestrator's judgment and not the operator's.
<!-- /ANCHOR:adr-008-alternatives -->

---

<!-- ANCHOR:adr-008-consequences -->
### Consequences

**What improves**:
- the tree returns to the layout the suite was measured with, so the 77 runner tests sit in one file again.

**What it costs**:
- the split work of `6bdeacf7169` is discarded and one file holds the suite wall again. Mitigation: a later row can split it against a reading that shows the wall move.

**Risks**:

| Risk | Impact | Mitigation |
|------|--------|------------|
| The suite keeps a wall that no single file explains | L | the settling reading under `### Probes` records the wall before and after the revert |
<!-- /ANCHOR:adr-008-consequences -->

---

<!-- ANCHOR:adr-008-five-checks -->
### Five Checks Evaluation

| # | Check | Result | Evidence |
|---|-------|--------|----------|
| 1 | **Necessary?** | PASS | the row moved no wall and its premise failed |
| 2 | **Beyond Local Maxima?** | PASS | the keep and the revert were both weighed |
| 3 | **Sufficient?** | PASS | no verdict margin changes and no new metric |
| 4 | **Fits Goal?** | PASS | criterion 1 counts the `waived` verdict |
| 5 | **Open Horizons?** | PASS | a later reading can replace it by a new record |

**Checks Summary**: 5/5 PASS
<!-- /ANCHOR:adr-008-five-checks -->

---

<!-- ANCHOR:adr-008-impl -->
### Implementation

**What changes**:
- commit `6bdeacf7169` is reverted and the 77 runner tests go back into `runner.vitest.ts`.
- the test README and three feature-catalog pages name `runner.vitest.ts` again.
- the PF-11 Verdict cells read `waived`.

**How to roll back**: revert the revert commit.
<!-- /ANCHOR:adr-008-impl -->
<!-- /ANCHOR:adr-008 -->

---

<!-- ANCHOR:adr-009 -->
## ADR-009: PF-09 is reverted

### Metadata

| Field | Value |
|-------|-------|
| **Status** | Accepted |
| **Date** | 2026-12-03 |
| **Deciders** | The operator, asked through AskUserQuestion on 2026-12-03, answered "Ask fable" for PF-02 and PF-11 and "Ask same fable" for PF-09 and PF-12, so the Fable 5.2 medium reviewer's ruling under `## Ruling on the not-better rows` of the Z2 review `review-019-003-z2-r1.md`, kept in the coordinator's build state folder, binds as the operator's decision |

---

<!-- ANCHOR:adr-009-context -->
### Context

The `queue-drain-10-vault` wall read 5528 on `4cde0025d48` and 5502.9 at the head, inside a margin of 62.8 at loads 4.36 and 3.96. CPU 2290 to 2270 and max-rss 139.2 to 138.6 MB are level. The same ten-request drain took 5354.2 without a vault and 5376.4 with one, about 2 ms per request, so the file store has no cost to remove. A keychain store might cost more, but goal D4 keeps the keychain out of every measurement, so that gain cannot be shown here. The row put a cache into the path that keeps stored values out of prompts and chats, and the Z2 review found its product wiring unpinned by any test and a crash window in which a replaced value was not seen until the pass ended.

### Constraints

- Every body and delivery check reads the vault again.
- The reading files stay in `scratch/`.
<!-- /ANCHOR:adr-009-context -->

---

<!-- ANCHOR:adr-009-decision -->
### Decision

**We chose**: the row is reverted.

**How it works**: The revert of `db4a28c825b` turns every body and delivery check back to the vault and returns the citations of the five files it moved to where they were. The reading files stay in `scratch/` as the record that the vault read is not a cost worth a row. The Verdict reads `waived` against this record in the Approved rows table of `spec.md` and under `### Verdicts` of `implementation-summary.md`. This closes the review's P1 finding on the vault tests and its P2 finding on the crash window with no other change. The row's test left with its code, so goal criterion 2 and AC-003 do not count a missing `describe('PF-09 ` for this row.
<!-- /ANCHOR:adr-009-decision -->

---

<!-- ANCHOR:adr-009-alternatives -->
### Alternatives Considered

| Option | Pros | Cons | Score |
|--------|------|------|-------|
| **Revert the cache (chosen)** | the cached path leaves the tree and both findings close with no new test | the vault read stays as it was | 8/10 |
| Keep the cache and waive it | the cache stays for a later keychain store | keeps product wiring that no test pins and a crash window open | 4/10 |

**Why this one**: it follows the decision named in the metadata. The scores are the orchestrator's judgment and not the operator's.
<!-- /ANCHOR:adr-009-alternatives -->

---

<!-- ANCHOR:adr-009-consequences -->
### Consequences

**What improves**:
- the path that keeps stored values out of prompts and chats holds no cache, so the two review findings close with no new test.

**What it costs**:
- the row leaves no product change. Mitigation: the reading files in `scratch/` record that the vault read is not a cost worth a row.

**Risks**:

| Risk | Impact | Mitigation |
|------|--------|------------|
| A later keychain store pays a vault read that the cache would have saved | L | goal D4 keeps the keychain out of every measurement, so that cost sits outside this goal |
<!-- /ANCHOR:adr-009-consequences -->

---

<!-- ANCHOR:adr-009-five-checks -->
### Five Checks Evaluation

| # | Check | Result | Evidence |
|---|-------|--------|----------|
| 1 | **Necessary?** | PASS | the row had no cost to remove and the review found two faults |
| 2 | **Beyond Local Maxima?** | PASS | the keep and the revert were both weighed |
| 3 | **Sufficient?** | PASS | no verdict margin changes and no new metric |
| 4 | **Fits Goal?** | PASS | criterion 1 counts the `waived` verdict |
| 5 | **Open Horizons?** | PASS | a keychain reading can open a new row by a new record |

**Checks Summary**: 5/5 PASS
<!-- /ANCHOR:adr-009-five-checks -->

---

<!-- ANCHOR:adr-009-impl -->
### Implementation

**What changes**:
- commit `db4a28c825b` is reverted and the citations of the five files it moved go back.
- the PF-09 Verdict cells read `waived`.

**How to roll back**: revert the revert commit.
<!-- /ANCHOR:adr-009-impl -->
<!-- /ANCHOR:adr-009 -->

---

<!-- ANCHOR:adr-010 -->
## ADR-010: PF-12 is kept and waived

### Metadata

| Field | Value |
|-------|-------|
| **Status** | Accepted |
| **Date** | 2026-12-03 |
| **Deciders** | The operator, asked through AskUserQuestion on 2026-12-03, answered "Ask fable" for PF-02 and PF-11 and "Ask same fable" for PF-09 and PF-12, so the Fable 5.2 medium reviewer's ruling under `## Ruling on the not-better rows` of the Z2 review `review-019-003-z2-r1.md`, kept in the coordinator's build state folder, binds as the operator's decision |

---

<!-- ANCHOR:adr-010-context -->
### Context

`ui-idle` idle-wakeups fell from 15 to 10.18 per second at the row's commit, past a margin of 0.11, a fall of 32 percent in product code on the metric the row names. It misses only the two absolute bars of its First check: 10.18 is 0.18 above the bar of 10, and the `ui-redraw` cpu-per-key read 0.65 against 0.6, a gap equal to the spread at loads 1.25 and 4.49 that the verdict rule does not let be compared. The head passes both bars, 8.41 wake-ups per second and 0.4 cpu per key. PF-13 is scored against the `pf12` reading under ADR-003, so a revert would also unseat a row that reads better.

### Constraints

- The row's code and its test stay.
- PF-13 keeps the `pf12` reading it is scored against.
<!-- /ANCHOR:adr-010-context -->

---

<!-- ANCHOR:adr-010-decision -->
### Decision

**We chose**: the row is kept and its Verdict reads `waived`.

**How it works**: The Verdict reads `waived` against this record in the Approved rows table of `spec.md` and under `### Verdicts` of `implementation-summary.md`. The row's code and its test stay, so PF-13 keeps the `pf12` reading it is scored against under ADR-003.
<!-- /ANCHOR:adr-010-decision -->

---

<!-- ANCHOR:adr-010-alternatives -->
### Alternatives Considered

| Option | Pros | Cons | Score |
|--------|------|------|-------|
| **Keep the row and waive it (chosen)** | the screen keeps one timer and PF-13 keeps the reading it is scored against | the two absolute bars of the First check are missed at the row's commit | 8/10 |
| Revert the row's commit | the screen returns to two timers | unseats PF-13, which reads better against the `pf12` reading | 4/10 |

**Why this one**: it follows the decision named in the metadata. The scores are the orchestrator's judgment and not the operator's.
<!-- /ANCHOR:adr-010-alternatives -->

---

<!-- ANCHOR:adr-010-consequences -->
### Consequences

**What improves**:
- the screen keeps one timer and PF-13 keeps the reading it is scored against.

**What it costs**:
- the row misses two absolute bars at its own commit, so its Verdict is `waived`. Mitigation: the head passes both bars, 8.41 wake-ups per second and 0.4 cpu per key.

**Risks**:

| Risk | Impact | Mitigation |
|------|--------|------------|
| A later reading finds the fall was the load | M | the head reads 8.41, a margin of 1.59 below the bar of 10 |
| A later revert of PF-12 also unseats PF-13 | M | PF-13 is read against the `pf12` reading under ADR-003 |
<!-- /ANCHOR:adr-010-consequences -->

---

<!-- ANCHOR:adr-010-five-checks -->
### Five Checks Evaluation

| # | Check | Result | Evidence |
|---|-------|--------|----------|
| 1 | **Necessary?** | PASS | the row cuts wake-ups 32 percent yet misses two absolute bars |
| 2 | **Beyond Local Maxima?** | PASS | the keep and the revert were both weighed |
| 3 | **Sufficient?** | PASS | no verdict margin changes and no new metric |
| 4 | **Fits Goal?** | PASS | criterion 1 counts the `waived` verdict |
| 5 | **Open Horizons?** | PASS | a later reading can replace it by a new record |

**Checks Summary**: 5/5 PASS
<!-- /ANCHOR:adr-010-five-checks -->

---

<!-- ANCHOR:adr-010-impl -->
### Implementation

**What changes**:
- the PF-12 Verdict cells of the Approved rows table in `spec.md` and of `### Verdicts` in `implementation-summary.md`.

**How to roll back**: revert the commit that carries this record.
<!-- /ANCHOR:adr-010-impl -->
<!-- /ANCHOR:adr-010 -->

