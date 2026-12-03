---
title: "Decision Record: Phase 1: key-map-delta"
description: "The decisions the key-map delta of phase 20 took when its design was written and revised: the amended scope and crate order, the approve guard listed as made, the review model, the executor, the approval wording and the first-reply decision."
trigger_phrases:
  - "key map delta decisions"
  - "phase 20 key map adr"
importance_tier: "normal"
contextType: "implementation"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/001-key-map-delta"
    last_updated_at: "2026-12-03T09:00:00Z"
    last_updated_by: "020-001-design"
    recent_action: "Recorded ADR-006, the first-reply decision"
    next_safe_action: "Coordinator runs the Fable review"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "020-001-design-adr"
      parent_session_id: null
    completion_pct: 0
    open_questions: []
    answered_questions: []
---

# Decision Record: Phase 1: key-map-delta

<!-- SPECKIT_TEMPLATE_SOURCE: decision-record | v2.2 -->
<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->

---

<!-- ANCHOR:adr-001 -->
## ADR-001: Scope (D1 amended)

### Metadata

| Field | Value |
|-------|-------|
| **Status** | Accepted |
| **Date** | 2026-12-03 |
| **Deciders** | The coordinator's task file for 020.001 |

---

<!-- ANCHOR:adr-001-context -->
### Context

The planned D1 covered only the 16 key-changing rows of research.md section 7. The 020.009 design named five phone items for this delta in its section 11.3, and the operator's requirement of 2026-12-02 binds them, verbatim: "Our app should also work seamlessly when opened as terminal in orca mobile app". Without a decision the phone items would land in a build that changes no key.

### Constraints

- The operator requirement of 2026-12-02 binds the five phone items to this delta.
- 020.009 changes no key, so a phone item's key or label change cannot land there.
<!-- /ANCHOR:adr-001-context -->

---

<!-- ANCHOR:adr-001-decision -->
### Decision

**We chose**: The delta covers the 16 key-changing rows and the five phone items, written PH-01 to PH-05, and nothing else.

**How it works**: Each needed key or label change of the 020.009 design comes to this delta. The delta lists phone rows with `PH-` ids beside the `TX-` rows, and C1 still prints only the 16 `TX-` ids.
<!-- /ANCHOR:adr-001-decision -->

---

<!-- ANCHOR:adr-001-alternatives -->
### Alternatives Considered

| Option | Pros | Cons | Score |
|--------|------|------|-------|
| **The 16 rows and the five phone items** | Meets the operator requirement of 2026-12-02 inside the delta that changes keys | The delta grows by five rows | 8/10 |
| Leave the items to 020.009 | 020.009 keeps its own scope | 020.009 changes no key, so the items would have no home | 3/10 |

**Why this one**: The five items need key or label changes, and 020.009 changes no key. The operator requirement of 2026-12-02 binds them, so the delta that changes keys is their home.
<!-- /ANCHOR:adr-001-alternatives -->

---

<!-- ANCHOR:adr-001-consequences -->
### Consequences

**What improves**:
- The operator requirement of 2026-12-02 is met inside this delta.
- Every key or label change of the 020.009 design has one home.

**What it costs**:
- The delta carries five phone rows beside the 16 `TX-` rows. Mitigation: the phone rows keep `PH-` ids, so C1 still prints only the 16 `TX-` ids.

**Risks**:

| Risk | Impact | Mitigation |
|------|--------|------------|
| A phone item needs a key or label change that waits on the 020.009 design | M | Each needed change of the 020.009 design comes to this delta |
<!-- /ANCHOR:adr-001-consequences -->

---

<!-- ANCHOR:adr-001-five-checks -->
### Five Checks Evaluation

| # | Check | Result | Evidence |
|---|-------|--------|----------|
| 1 | **Necessary?** | PASS | The operator requirement of 2026-12-02 binds the five phone items |
| 2 | **Beyond Local Maxima?** | PASS | Leaving the items to 020.009 was considered and rejected |
| 3 | **Sufficient?** | PASS | The delta takes the 16 rows and PH-01 to PH-05, nothing else |
| 4 | **Fits Goal?** | PASS | Every key or label change of the 020.009 design comes here |
| 5 | **Open Horizons?** | PASS | `PH-` ids keep the phone rows distinct from the `TX-` rows |

**Checks Summary**: 5/5 PASS
<!-- /ANCHOR:adr-001-five-checks -->

---

<!-- ANCHOR:adr-001-impl -->
### Implementation

**What changes**:
- The row list gains PH-01 to PH-05 beside the 16 `TX-` rows.
- C1 keeps printing only the 16 `TX-` ids.

**How to roll back**: Revert this child's commit.
<!-- /ANCHOR:adr-001-impl -->
<!-- /ANCHOR:adr-001 -->

---

<!-- ANCHOR:adr-002 -->
## ADR-002: Crate order (D3 amended)

### Metadata

| Field | Value |
|-------|-------|
| **Status** | Accepted |
| **Date** | 2026-12-03 |
| **Deciders** | The coordinator's task file for 020.001 |

---

<!-- ANCHOR:adr-002-context -->
### Context

The crate order sets when each crate is written. The planned D3 order put 019.003 then 020.002 to 020.007, and Q084 and Q085 amended it. This child writes no crate file, so the order reaches it only as a wait.

### Constraints

- 019.003 comes first.
- This child writes no crate file.
<!-- /ANCHOR:adr-002-context -->

---

<!-- ANCHOR:adr-002-decision -->
### Decision

**We chose**: The order is 019.003, then 020.010 cut 1, then the 020.009 build, then 020.002 to 020.007, then 020.010 cut 2, per Q084 and Q085.

**How it works**: Each step lands before the next one starts. This child still writes no crate file, so the order binds it only as a wait.
<!-- /ANCHOR:adr-002-decision -->

---

<!-- ANCHOR:adr-002-alternatives -->
### Alternatives Considered

| Option | Pros | Cons | Score |
|--------|------|------|-------|
| **019.003, 020.010 cut 1, the 020.009 build, 020.002 to 020.007, 020.010 cut 2** | Matches Q084 and Q085 | The order carries five steps | 8/10 |
| The planned order of 019.003 then 020.002 to 020.007 | Shorter order | Superseded by Q084 and Q085 | 3/10 |

**Why this one**: Q084 and Q085 set the amended order, and the planned order is superseded.
<!-- /ANCHOR:adr-002-alternatives -->

---

<!-- ANCHOR:adr-002-consequences -->
### Consequences

**What improves**:
- The order matches Q084 and Q085.
- 020.010 cut 1 lands before the 020.009 build.

**What it costs**:
- Crate work waits on 019.003, 020.010 cut 1 and the 020.009 build. Mitigation: this child writes no crate file, so the order binds it only as a wait.

**Risks**:

| Risk | Impact | Mitigation |
|------|--------|------------|
| A named step slips, so every later crate waits | M | The order names each step, so a slip shows at its step |
<!-- /ANCHOR:adr-002-consequences -->

---

<!-- ANCHOR:adr-002-five-checks -->
### Five Checks Evaluation

| # | Check | Result | Evidence |
|---|-------|--------|----------|
| 1 | **Necessary?** | PASS | Q084 and Q085 amended the planned D3 order |
| 2 | **Beyond Local Maxima?** | PASS | The planned order was considered and superseded |
| 3 | **Sufficient?** | PASS | One ordered list, no extra step |
| 4 | **Fits Goal?** | PASS | 019.003 stays first, as D3 planned |
| 5 | **Open Horizons?** | PASS | 020.010 cut 2 closes the order |

**Checks Summary**: 5/5 PASS
<!-- /ANCHOR:adr-002-five-checks -->

---

<!-- ANCHOR:adr-002-impl -->
### Implementation

**What changes**:
- The crate order records 019.003, 020.010 cut 1, the 020.009 build, 020.002 to 020.007, then 020.010 cut 2.
- This child writes no crate file.

**How to roll back**: Revert this child's commit.
<!-- /ANCHOR:adr-002-impl -->
<!-- /ANCHOR:adr-002 -->

---

<!-- ANCHOR:adr-003 -->
## ADR-003: The approve guard is made, not a row

### Metadata

| Field | Value |
|-------|-------|
| **Status** | Accepted |
| **Date** | 2026-12-03 |
| **Deciders** | The coordinator's task file for 020.001 |

---

<!-- ANCHOR:adr-003-context -->
### Context

OX-06 carried an approve guard. The operator folded that guard into 020.009's VR-10 at Q082, so the delta had to decide whether the guard takes a row of its own.

### Constraints

- The operator already approved the guard at Q082.
- The key stays `y`.
<!-- /ANCHOR:adr-003-context -->

---

<!-- ANCHOR:adr-003-decision -->
### Decision

**We chose**: The delta lists the approve guard as made, in its intro, and gives it no row.

**How it works**: The operator folded OX-06's approve guard into 020.009's VR-10 at Q082. `y` approves only when the approval panel shows the ask, and the key stays `y`.
<!-- /ANCHOR:adr-003-decision -->

---

<!-- ANCHOR:adr-003-alternatives -->
### Alternatives Considered

| Option | Pros | Cons | Score |
|--------|------|------|-------|
| **List the guard as made** | Records the guard without a new row | A reader meets the guard only in the intro | 8/10 |
| A delta row for the guard | The guard sits beside the other rows | The operator already approved it at Q082 | 3/10 |

**Why this one**: The operator folded the guard into 020.009's VR-10 at Q082, so a delta row would restate an approved decision.
<!-- /ANCHOR:adr-003-alternatives -->

---

<!-- ANCHOR:adr-003-consequences -->
### Consequences

**What improves**:
- The row list stays as ADR-001 set it.
- The guard is recorded as made.

**What it costs**:
- The guard has no row of its own. Mitigation: the intro states it as made.

**Risks**:

| Risk | Impact | Mitigation |
|------|--------|------------|
| A reader scans the rows and misses the guard | L | The intro lists the guard as made |
<!-- /ANCHOR:adr-003-consequences -->

---

<!-- ANCHOR:adr-003-five-checks -->
### Five Checks Evaluation

| # | Check | Result | Evidence |
|---|-------|--------|----------|
| 1 | **Necessary?** | PASS | OX-06's guard needed a home after Q082 |
| 2 | **Beyond Local Maxima?** | PASS | A delta row for the guard was considered and rejected |
| 3 | **Sufficient?** | PASS | One intro line, no new row |
| 4 | **Fits Goal?** | PASS | `y` approves only when the approval panel shows the ask |
| 5 | **Open Horizons?** | PASS | The key stays `y` |

**Checks Summary**: 5/5 PASS
<!-- /ANCHOR:adr-003-five-checks -->

---

<!-- ANCHOR:adr-003-impl -->
### Implementation

**What changes**:
- The delta intro lists the approve guard as made.
- The row list gains no row for the guard.

**How to roll back**: Revert this child's commit.
<!-- /ANCHOR:adr-003-impl -->
<!-- /ANCHOR:adr-003 -->

---

<!-- ANCHOR:adr-004 -->
## ADR-004: Reviews

### Metadata

| Field | Value |
|-------|-------|
| **Status** | Accepted |
| **Date** | 2026-12-03 |
| **Deciders** | The coordinator's task file for 020.001 |

---

<!-- ANCHOR:adr-004-context -->
### Context

D5 sets the review model for the delta. The coordinator dispatches every review, and this child stops at the design handoff.

### Constraints

- D5 names Fable.
- The coordinator dispatches every review.
<!-- /ANCHOR:adr-004-context -->

---

<!-- ANCHOR:adr-004-decision -->
### Decision

**We chose**: The full review of the delta is Fable 5.2 medium, and the narrow re-reviews of fix commits are also Fable medium.

**How it works**: D5 names Fable, so the narrow re-reviews follow the same model. The coordinator dispatches every review. This child stops at the design handoff and runs no review itself.
<!-- /ANCHOR:adr-004-decision -->

---

<!-- ANCHOR:adr-004-alternatives -->
### Alternatives Considered

| Option | Pros | Cons | Score |
|--------|------|------|-------|
| **Fable 5.2 medium for the full review and Fable medium for re-reviews** | Both passes use the model D5 names | The narrow re-reviews leave the build-wide default | 8/10 |
| Opus medium for the narrow re-reviews | Follows the build-wide default | D5 names Fable | 3/10 |

**Why this one**: D5 names Fable for the delta, so both the full review and the narrow re-reviews take Fable medium.
<!-- /ANCHOR:adr-004-alternatives -->

---

<!-- ANCHOR:adr-004-consequences -->
### Consequences

**What improves**:
- Both review passes use the model D5 names.
- The coordinator owns every review dispatch.

**What it costs**:
- The narrow re-reviews cannot use the build-wide Opus default. Mitigation: D5 names Fable.

**Risks**:

| Risk | Impact | Mitigation |
|------|--------|------------|
| A narrow re-review misses a defect the build-wide default would catch | M | The coordinator dispatches Fable for both passes, as D5 names |
<!-- /ANCHOR:adr-004-consequences -->

---

<!-- ANCHOR:adr-004-five-checks -->
### Five Checks Evaluation

| # | Check | Result | Evidence |
|---|-------|--------|----------|
| 1 | **Necessary?** | PASS | D5 sets the review model for the delta |
| 2 | **Beyond Local Maxima?** | PASS | Opus medium for re-reviews was considered and rejected |
| 3 | **Sufficient?** | PASS | One model for both passes |
| 4 | **Fits Goal?** | PASS | This child stops at the design handoff and runs no review |
| 5 | **Open Horizons?** | PASS | Every review comes from the coordinator, so the model holds across fix commits |

**Checks Summary**: 5/5 PASS
<!-- /ANCHOR:adr-004-five-checks -->

---

<!-- ANCHOR:adr-004-impl -->
### Implementation

**What changes**:
- The full review runs on Fable 5.2 medium.
- The narrow re-reviews of fix commits run on Fable medium.

**How to roll back**: Revert this child's commit.
<!-- /ANCHOR:adr-004-impl -->
<!-- /ANCHOR:adr-004 -->

---

<!-- ANCHOR:adr-005 -->
## ADR-005: Executor and approval wording

### Metadata

| Field | Value |
|-------|-------|
| **Status** | Accepted |
| **Date** | 2026-12-03 |
| **Deciders** | The coordinator's task file for 020.001 |

---

<!-- ANCHOR:adr-005-context -->
### Context

The workers ran on an external CLI, and the approval record needed a wording that matches the coordinator's task file. The plan and PD-17 set `| **Approved** | Unmet |` and `Struck rows: none`, and the task file sets a different wording.

### Constraints

- `vibe-worker.sh` reads the macOS keychain through `security find-generic-password` at its line 12.
- The host rules forbid a keychain call.
<!-- /ANCHOR:adr-005-context -->

---

<!-- ANCHOR:adr-005-decision -->
### Decision

**We chose**: The workers ran on cli-pi `llmgateway/deepseek-v4.1-flash-1017 --thinking max`, not Vibe. The approval record ends with `| **Approved** | Pending |` and holds an empty `Struck rows:` line until the operator answers. PD-17 of the 020 parent now reads the same.

**How it works**: `vibe-worker.sh` reads the macOS keychain through `security find-generic-password` at its line 12, and the host rules forbid a keychain call. The approval wording follows the coordinator's task file in place of the plan and PD-17. The answer takes the next free Q id of the parity build's decision record, since `Q059`, which the plan named, is long taken, because the record reaches Q085.
<!-- /ANCHOR:adr-005-decision -->

---

<!-- ANCHOR:adr-005-alternatives -->
### Alternatives Considered

| Option | Pros | Cons | Score |
|--------|------|------|-------|
| **cli-pi with the task file's approval wording** | No keychain call, and the wording matches the task file | The answer takes a new Q id | 8/10 |
| Vibe | The planned executor | Blocked by the keychain rule | 3/10 |
| Keep the plan's wording | The plan already carried it | The task file overrides it | 3/10 |

**Why this one**: Vibe is blocked by the keychain rule, so the workers run on cli-pi. The task file sets the approval wording in place of the plan and PD-17.
<!-- /ANCHOR:adr-005-alternatives -->

---

<!-- ANCHOR:adr-005-consequences -->
### Consequences

**What improves**:
- The workers run without a keychain call.
- The approval record stays `Pending` until the operator answers.

**What it costs**:
- The answer takes the next free Q id of the parity build's decision record. Mitigation: `Q059` is long taken, because the record reaches Q085.

**Risks**:

| Risk | Impact | Mitigation |
|------|--------|------------|
| The operator never answers, so the `Struck rows:` line stays empty | M | The approval record reads `Pending` until the answer lands |
<!-- /ANCHOR:adr-005-consequences -->

---

<!-- ANCHOR:adr-005-five-checks -->
### Five Checks Evaluation

| # | Check | Result | Evidence |
|---|-------|--------|----------|
| 1 | **Necessary?** | PASS | `vibe-worker.sh` reads the keychain, and the host rules forbid the call |
| 2 | **Beyond Local Maxima?** | PASS | Vibe and the plan's wording were considered |
| 3 | **Sufficient?** | PASS | cli-pi with the task file's wording, no extra step |
| 4 | **Fits Goal?** | PASS | The workers run without a keychain call |
| 5 | **Open Horizons?** | PASS | The approval record stays `Pending` until the operator answers |

**Checks Summary**: 5/5 PASS
<!-- /ANCHOR:adr-005-five-checks -->

---

<!-- ANCHOR:adr-005-impl -->
### Implementation

**What changes**:
- Workers run on cli-pi `llmgateway/deepseek-v4.1-flash-1017 --thinking max`.
- The approval record ends with `| **Approved** | Pending |` and an empty `Struck rows:` line.

**How to roll back**: Revert this child's commit.
<!-- /ANCHOR:adr-005-impl -->
<!-- /ANCHOR:adr-005 -->

---

<!-- ANCHOR:adr-006 -->
## ADR-006: The first reply stays unchosen

### Metadata

| Field | Value |
|-------|-------|
| **Status** | Accepted |
| **Date** | 2026-12-03 |
| **Deciders** | The 020.001 orchestrator, on design review r1 and the coordinator's rulings |

---

<!-- ANCHOR:adr-006-context -->
### Context

Section 11.3 of the 020.009 visual spec handed this child the choice of whether a prompt opens on its first reply, as Claude Code's list does. Today the cursor is on no row when a prompt opens (`overlay_view.cursor` in `src/state.rs`). The first `Enter` does nothing (AM:131) and the first `↓` puts the cursor on the first reply (AM:130).

### Constraints

- On the phone `Enter` is the rail key that also opens the item from the inbox list.
- The operator's guard in VR-10 (Q082) covers `y` only, not `Enter`.
<!-- /ANCHOR:adr-006-context -->

---

<!-- ANCHOR:adr-006-decision -->
### Decision

**We chose**: A prompt keeps opening with no chosen reply, and no key changes.

**How it works**: Two quick taps on the rail's `Enter` open the item and then do nothing, so no reply is picked before the ask is read. The habit `↓` then `Enter` keeps picking the first reply. Section 6 of `design/key-map.md` holds the decision and its cost.
<!-- /ANCHOR:adr-006-decision -->

---

<!-- ANCHOR:adr-006-alternatives -->
### Alternatives Considered

| Option | Pros | Cons | Score |
|--------|------|------|-------|
| **Keep no chosen reply** | No approval by a double tap, and the `↓` then `Enter` habit holds | The first reply costs two taps | 8/10 |
| Open on the first reply | The first reply costs one tap, as in Claude Code | A double tap on the rail's `Enter` approves, and `↓` then `Enter` picks the second reply | 4/10 |
| Open on the first reply with an `Enter` guard like VR-10 | One tap and no accidental approval | A new key rule outside this delta's rows that the operator has not seen | 5/10 |

**Why this one**: It is the only option that keeps a double tap from approving with no new rule.
<!-- /ANCHOR:adr-006-alternatives -->

---

<!-- ANCHOR:adr-006-consequences -->
### Consequences

**What improves**:
- A double tap on the rail's `Enter` cannot approve.

**What it costs**:
- The first reply costs two taps, `↓` then `Enter`. Mitigation: every other reply costs what it costs today.

**Risks**:

| Risk | Impact | Mitigation |
|------|--------|------------|
| The operator wants the first reply in one tap | L | The second option of question 4 of `design/approval-question.md` reopens this ADR |
<!-- /ANCHOR:adr-006-consequences -->

---

<!-- ANCHOR:adr-006-five-checks -->
### Five Checks Evaluation

| # | Check | Result | Evidence |
|---|-------|--------|----------|
| 1 | **Necessary?** | PASS | 020.009 handed the choice to this child |
| 2 | **Beyond Local Maxima?** | PASS | Three options were weighed |
| 3 | **Sufficient?** | PASS | No key change is needed |
| 4 | **Fits Goal?** | PASS | The phone reaches every reply without an accidental approval |
| 5 | **Open Horizons?** | PASS | A named reopen condition stays |

**Checks Summary**: 5/5 PASS
<!-- /ANCHOR:adr-006-five-checks -->

---

<!-- ANCHOR:adr-006-impl -->
### Implementation

**What changes**: Nothing in the key table. Section 6 of `design/key-map.md` records the decision.

**Reopen when**: the operator picks `Approve, open on first reply` in question 4 of `design/approval-question.md`, or 020.009's task T021 shows on a real phone that the rail's `Enter` cannot land twice before the ask is drawn. Reopened, the first `Enter` picks the first reply and the first `↓` moves to the second, and that change becomes a row of section 1 of `design/key-map.md` for the operator.

**How to roll back**: Revert this ADR's commit.
<!-- /ANCHOR:adr-006-impl -->
<!-- /ANCHOR:adr-006 -->

---

<!-- ANCHOR:operator-decisions -->
## Operator Decisions

| ID | Decided | Why | Supersedes | Carried by |
|----|---------|-----|------------|------------|
<!-- /ANCHOR:operator-decisions -->

---

<!-- ANCHOR:operator-answers-verbatim -->
## Appendix: Verbatim Operator Answers

Each appendix item uses the same id as its operator decision. The options are included so the record preserves the full offered choice set.
<!-- /ANCHOR:operator-answers-verbatim -->

---
