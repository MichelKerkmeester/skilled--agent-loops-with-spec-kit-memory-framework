---
title: "Decision Record: Phase 11: desktop-grade-look"
description: "Why the research runs as one pi lineage, the seven open questions of the synthesis settled under the overnight order Q110 and awaiting the operator, and the design's own choices."
trigger_phrases:
  - "desktop grade look decision record"
importance_tier: "normal"
contextType: "general"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/011-desktop-grade-look"
    last_updated_at: "2026-12-03T20:00:00Z"
    last_updated_by: "020-011-stage-1"
    recent_action: "Recorded the one-lineage research run and Q108"
    next_safe_action: "Add the design's decisions at stage 3"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "020-011-stage-1"
      parent_session_id: null
    completion_pct: 0
    open_questions: []
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: decision-record | v2.2 -->
# Decision Record: Phase 11: desktop-grade-look

<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->

---

<!-- ANCHOR:adr-001 -->
## ADR-001: The research runs as one `pi` lineage of the fan-out runner

### Metadata

| Field | Value |
|-------|-------|
| **Status** | Accepted |
| **Date** | 2026-12-03 |
| **Deciders** | The unit orchestrator, on the coordinator's order to follow 019.001's fan-out and lineage pattern with one lineage `pi` at 12 |

---

<!-- ANCHOR:adr-001-context -->
### Context

The operator chose 12 DeepSeek flash max iterations through `cli-pi` and a Fable synthesis (Q108). The coordinator's order asks for 019.001's fan-out and lineage pattern with one lineage `pi` at 12, and stops this stage before the synthesis. The `/deep:research` command runs a matrix that expands to one lineage on its single-executor path, and `fanout-run.cjs` refuses a one-lineage matrix unless `--only-lineage` names the lineage, the flag a rerun of one lineage uses.

### Constraints

- The run writes only this child's `research/` folder.
- Fable writes the synthesis at stage 2, so this stage must not run the workflow's synthesis or save phases.
<!-- /ANCHOR:adr-001-context -->

---

<!-- ANCHOR:adr-001-decision -->
### Decision

**We chose**: the workflow's fan-out steps (root config, expansive frontier seed and `fanout-run.cjs`) with the matrix `{"kind":"cli-pi","model":"deepseek-v4.1-flash-1017","reasoningEffort":"max","iterations":12,"label":"pi"}` and `--only-lineage pi`, stopping before `phase_synthesis`.

**How it works**: `fanout-run.cjs --preview --only-lineage pi` printed the lineage command `pi -p --offline --model llmgateway/deepseek-v4.1-flash-1017 --thinking max`, so the matrix's bare roster literal reaches the operator's named route. The lineage runs every iteration in one `pi` process under `research/lineages/pi/`, with `PI_BLACKHOLE_PASSIVE=true` set as the cli-pi skill asks.
<!-- /ANCHOR:adr-001-decision -->

---

<!-- ANCHOR:adr-001-alternatives -->
### Alternatives Considered

| Option | Pros | Cons | Score |
|--------|------|------|-------|
| **Fan-out runner, one lineage `pi`, `--only-lineage`** | 019.001's layout, one command to re-run a dropped lineage, no synthesis to skip by hand | Passes the runner's one-lineage guard through its rerun flag | 8/10 |
| Single-executor `/deep:research` workflow with a `cli-pi` executor | The command's own path for one executor | No lineage folder, and the orchestrator drives each of 12 iterations by hand through its loop steps | 6/10 |

**Why this one**: it gives the coordinator the lineage layout it asked for, and the guard's stated reason, that a one-lineage run skips the synthesis and save phases, is what this stage is ordered to do.
<!-- /ANCHOR:adr-001-alternatives -->

---

<!-- ANCHOR:adr-001-consequences -->
### Consequences

**What improves**:
- The run's state sits at `research/lineages/pi/`, the same layout as 019.001 and 016.006.
- A dropped lineage re-runs with the same command on `cli-pi`, then with a `cli-devin` matrix.

**What it costs**:
- The seeded six nodes fill the run's node cap of six at 12 iterations, so the frontier cannot grow past depth 1. Mitigation: each node is broad enough for about two iterations, and leaves can still record follow-up questions.

**Risks**:

| Risk | Impact | Mitigation |
|------|--------|------------|
| A DevPass quota or auth stop ends the lineage early | M | Re-run on `cli-pi`, then `cli-devin`, and report the iterations each run completed |
<!-- /ANCHOR:adr-001-consequences -->

---

<!-- ANCHOR:adr-001-five-checks -->
### Five Checks Evaluation

| # | Check | Result | Evidence |
|---|-------|--------|----------|
| 1 | **Necessary?** | PASS | The operator asked for the research (Q108) |
| 2 | **Beyond Local Maxima?** | PASS | The single-executor path was weighed above |
| 3 | **Sufficient?** | PASS | One lineage of 12 iterations is the operator's choice |
| 4 | **Fits Goal?** | PASS | Stage 1 of the four stages in `spec.md` |
| 5 | **Open Horizons?** | PASS | The synthesis stage reads the run's registry unchanged |

**Checks Summary**: 5/5 PASS
<!-- /ANCHOR:adr-001-five-checks -->

---

<!-- ANCHOR:adr-001-impl -->
### Implementation

**What changes**:
- `research/deep-research-config.json`, `fanout-config.json`, `fanout-research-topic.txt` and `frontier-seed.json`, written before the spawn.
- `research/lineages/pi/`, written by the run.

**How to roll back**: revert the commit that adds `research/`. No file outside this folder changes.
<!-- /ANCHOR:adr-001-impl -->
<!-- /ANCHOR:adr-001 -->

---

<!-- ANCHOR:adr-002 -->
## ADR-002: `system` asks the terminal for its background, with dark pairs as the fallback

### Metadata

| Field | Value |
|-------|-------|
| **Status** | Accepted under Q110, awaiting the operator's confirmation at 07:00 on 2026-12-04 |
| **Date** | 2026-12-04 |
| **Deciders** | The coordinator, under the epic's overnight order Q110 (nothing waits for the operator), recorded by the unit orchestrator |

---

<!-- ANCHOR:adr-002-context -->
### Context

The app cannot know whether its terminal is dark or light, and a fill under the terminal's own foreground is unreadable on the other polarity. Question 1 of the synthesis offered A (dark pairs always), B (no surface unless `--theme`) and C (an OSC 11 query). The peer review showed that lazygit ships C with a dark fallback and that the Orca PTY owner answers the query.

### Constraints

- The epic's overnight order Q110: each open choice is taken on its sound option and saved for the operator at 07:00 in the coordinator's question list.
- P13 and P14 of the design: mono, 16 colours and `--ascii` keep today's frames, and a missing protocol is harmless.
<!-- /ANCHOR:adr-002-context -->

---

<!-- ANCHOR:adr-002-decision -->
### Decision

**We chose**: C with A as the fallback: one OSC 11 query at startup, followed by a device attributes query, read for 200 ms before the key loop. A light reply picks the light pairs; silence or a dark reply picks the dark pairs.

**How it works**: `design/visual-spec.md` section 5 and DL-02 carries it.
<!-- /ANCHOR:adr-002-decision -->

---

<!-- ANCHOR:adr-002-alternatives -->
### Alternatives Considered

| Option | Pros | Cons | Score |
|--------|------|------|-------|
| **C with A as the fallback** | A light terminal that answers is right, one that does not still reads, and lazygit ships the rule | One startup read with a timeout | 9/10 |
| A alone | No query and no timeout | A light terminal always gets dark slabs | 6/10 |
| B | The default look never changes | The look appears only for an operator who passes a flag | 4/10 |

**Why this one**: it is the recommendation of the synthesis and its peer review, and the coordinator ruled it under Q110.
<!-- /ANCHOR:adr-002-alternatives -->

---

<!-- ANCHOR:adr-002-consequences -->
### Consequences

**What improves**:
- The design and its build rows can be written and reviewed overnight.

**What it costs**:
- The choice is provisional until the operator confirms it. Mitigation: If the operator picks A, DL-02 is dropped and every terminal draws the dark pairs. If B, DL-01's look draws no surface unless `--theme` names one.

**Risks**:

| Risk | Impact | Mitigation |
|------|--------|------------|
| The operator picks another option at 07:00 | L | Nothing is built before the approval line reads Met, so only the design text changes |
<!-- /ANCHOR:adr-002-consequences -->

---

<!-- ANCHOR:adr-002-five-checks -->
### Five Checks Evaluation

| # | Check | Result | Evidence |
|---|-------|--------|----------|
| 1 | **Necessary?** | PASS | The design cannot draw its frames without the answer |
| 2 | **Beyond Local Maxima?** | PASS | The alternatives above were weighed |
| 3 | **Sufficient?** | PASS | It settles the question for the design and its build rows |
| 4 | **Fits Goal?** | PASS | Stage 3 of `spec.md` |
| 5 | **Open Horizons?** | PASS | Each other option is named with what it changes |

**Checks Summary**: 5/5 PASS
<!-- /ANCHOR:adr-002-five-checks -->

---

<!-- ANCHOR:adr-002-impl -->
### Implementation

**What changes**:
- `design/visual-spec.md` section 5 and DL-02.

**How to roll back**: rewrite the named sections and rows before the build opens. No crate file changes at stage 3.
<!-- /ANCHOR:adr-002-impl -->
<!-- /ANCHOR:adr-002 -->

---

<!-- ANCHOR:adr-003 -->
## ADR-003: Fills are allowed under P5, and new rules are not

### Metadata

| Field | Value |
|-------|-------|
| **Status** | Accepted under Q110, awaiting the operator's confirmation at 07:00 on 2026-12-04 |
| **Date** | 2026-12-04 |
| **Deciders** | The coordinator, under the epic's overnight order Q110 (nothing waits for the operator), recorded by the unit orchestrator |

---

<!-- ANCHOR:adr-003-context -->
### Context

P5 of 009 says no box anywhere and a rule only where the keys change hands. Question 2 asked whether a filled block is inside P5. DG-07 makes the ask a filled block, and DG-08 and DG-04 add hairline rules where no key changes hands.

### Constraints

- The epic's overnight order Q110: each open choice is taken on its sound option and saved for the operator at 07:00 in the coordinator's question list.
- P13 and P14 of the design: mono, 16 colours and `--ascii` keep today's frames, and a missing protocol is harmless.
<!-- /ANCHOR:adr-003-context -->

---

<!-- ANCHOR:adr-003-decision -->
### Decision

**We chose**: A fill is not a box, so the surfaces, the selection band, the chips and the filled ask (DG-07) are in. DG-08 and DG-04 are held, because they add rules where no key changes hands.

**How it works**: `design/visual-spec.md` sections 2 and 8, DL-10 carries it.
<!-- /ANCHOR:adr-003-decision -->

---

<!-- ANCHOR:adr-003-alternatives -->
### Alternatives Considered

| Option | Pros | Cons | Score |
|--------|------|------|-------|
| **Fills in, rules held** | The depth the operator asked for with P5 kept for lines | Two Medium rows wait | 9/10 |
| Fills and rules in | Warp's block dividers too | Rules stack under the tab rule and reopen P5 | 5/10 |
| No fills | P5 untouched | No desktop look at all | 2/10 |

**Why this one**: it is the recommendation of the synthesis and its peer review, and the coordinator ruled it under Q110.
<!-- /ANCHOR:adr-003-alternatives -->

---

<!-- ANCHOR:adr-003-consequences -->
### Consequences

**What improves**:
- The design and its build rows can be written and reviewed overnight.

**What it costs**:
- The choice is provisional until the operator confirms it. Mitigation: If the operator allows rules too, DG-08 and DG-04 come back as new DL rows. If no fills, DL-04 to DL-10 drop.

**Risks**:

| Risk | Impact | Mitigation |
|------|--------|------------|
| The operator picks another option at 07:00 | L | Nothing is built before the approval line reads Met, so only the design text changes |
<!-- /ANCHOR:adr-003-consequences -->

---

<!-- ANCHOR:adr-003-five-checks -->
### Five Checks Evaluation

| # | Check | Result | Evidence |
|---|-------|--------|----------|
| 1 | **Necessary?** | PASS | The design cannot draw its frames without the answer |
| 2 | **Beyond Local Maxima?** | PASS | The alternatives above were weighed |
| 3 | **Sufficient?** | PASS | It settles the question for the design and its build rows |
| 4 | **Fits Goal?** | PASS | Stage 3 of `spec.md` |
| 5 | **Open Horizons?** | PASS | Each other option is named with what it changes |

**Checks Summary**: 5/5 PASS
<!-- /ANCHOR:adr-003-five-checks -->

---

<!-- ANCHOR:adr-003-impl -->
### Implementation

**What changes**:
- `design/visual-spec.md` sections 2 and 8, DL-10.

**How to roll back**: rewrite the named sections and rows before the build opens. No crate file changes at stage 3.
<!-- /ANCHOR:adr-003-impl -->
<!-- /ANCHOR:adr-003 -->

---

<!-- ANCHOR:adr-004 -->
## ADR-004: The chrome pair covers the top bar only

### Metadata

| Field | Value |
|-------|-------|
| **Status** | Accepted under Q110, awaiting the operator's confirmation at 07:00 on 2026-12-04 |
| **Date** | 2026-12-04 |
| **Deciders** | The coordinator, under the epic's overnight order Q110 (nothing waits for the operator), recorded by the unit orchestrator |

---

<!-- ANCHOR:adr-004-context -->
### Context

Question 3 asked whether the chrome reaches only the top bar or the status row and the two footer rows as well. Two strips on the 24x8 and 92x12 phone frames squeeze the body the phone keeps.

### Constraints

- The epic's overnight order Q110: each open choice is taken on its sound option and saved for the operator at 07:00 in the coordinator's question list.
- P13 and P14 of the design: mono, 16 colours and `--ascii` keep today's frames, and a missing protocol is harmless.
<!-- /ANCHOR:adr-004-context -->

---

<!-- ANCHOR:adr-004-decision -->
### Decision

**We chose**: The top bar only, for now. The status row and the footer rows stay on the page.

**How it works**: `design/visual-spec.md` section 7, DL-04 carries it.
<!-- /ANCHOR:adr-004-decision -->

---

<!-- ANCHOR:adr-004-alternatives -->
### Alternatives Considered

| Option | Pros | Cons | Score |
|--------|------|------|-------|
| **Top bar only** | One strip that reads as a title bar, no squeeze on the phone | The window is not framed at the bottom | 8/10 |
| Top bar, status and footer | A framed window | A quieter page between two strips on the phone | 6/10 |

**Why this one**: it is the recommendation of the synthesis and its peer review, and the coordinator ruled it under Q110.
<!-- /ANCHOR:adr-004-alternatives -->

---

<!-- ANCHOR:adr-004-consequences -->
### Consequences

**What improves**:
- The design and its build rows can be written and reviewed overnight.

**What it costs**:
- The choice is provisional until the operator confirms it. Mitigation: If the operator wants the full frame, DL-04 widens to the status and footer rows in `src/screens/mod.rs`.

**Risks**:

| Risk | Impact | Mitigation |
|------|--------|------------|
| The operator picks another option at 07:00 | L | Nothing is built before the approval line reads Met, so only the design text changes |
<!-- /ANCHOR:adr-004-consequences -->

---

<!-- ANCHOR:adr-004-five-checks -->
### Five Checks Evaluation

| # | Check | Result | Evidence |
|---|-------|--------|----------|
| 1 | **Necessary?** | PASS | The design cannot draw its frames without the answer |
| 2 | **Beyond Local Maxima?** | PASS | The alternatives above were weighed |
| 3 | **Sufficient?** | PASS | It settles the question for the design and its build rows |
| 4 | **Fits Goal?** | PASS | Stage 3 of `spec.md` |
| 5 | **Open Horizons?** | PASS | Each other option is named with what it changes |

**Checks Summary**: 5/5 PASS
<!-- /ANCHOR:adr-004-five-checks -->

---

<!-- ANCHOR:adr-004-impl -->
### Implementation

**What changes**:
- `design/visual-spec.md` section 7, DL-04.

**How to roll back**: rewrite the named sections and rows before the build opens. No crate file changes at stage 3.
<!-- /ANCHOR:adr-004-impl -->
<!-- /ANCHOR:adr-004 -->

---

<!-- ANCHOR:adr-005 -->
## ADR-005: Links are URLs only, with an http and https allow-list

### Metadata

| Field | Value |
|-------|-------|
| **Status** | Accepted under Q110, awaiting the operator's confirmation at 07:00 on 2026-12-04 |
| **Date** | 2026-12-04 |
| **Deciders** | The coordinator, under the epic's overnight order Q110 (nothing waits for the operator), recorded by the unit orchestrator |

---

<!-- ANCHOR:adr-005-context -->
### Context

Question 4 asked what an OSC 8 link should wrap. A link target comes from bot output, so it needs a scheme rule, and a file path has no meaning on the phone.

### Constraints

- The epic's overnight order Q110: each open choice is taken on its sound option and saved for the operator at 07:00 in the coordinator's question list.
- P13 and P14 of the design: mono, 16 colours and `--ascii` keep today's frames, and a missing protocol is harmless.
<!-- /ANCHOR:adr-005-context -->

---

<!-- ANCHOR:adr-005-decision -->
### Decision

**We chose**: URLs only, and only the `http` and `https` schemes. Every other scheme, `javascript:` and `file:` included, writes no link.

**How it works**: `design/visual-spec.md` section 10, DL-11 carries it.
<!-- /ANCHOR:adr-005-decision -->

---

<!-- ANCHOR:adr-005-alternatives -->
### Alternatives Considered

| Option | Pros | Cons | Score |
|--------|------|------|-------|
| **URLs, http and https** | The safe, useful case on both desktop and phone | Paths stay plain text | 9/10 |
| URLs and file paths | Click-to-open paths on the desktop | A `file:` rule, and nothing to open on the phone | 5/10 |

**Why this one**: it is the recommendation of the synthesis and its peer review, and the coordinator ruled it under Q110.
<!-- /ANCHOR:adr-005-alternatives -->

---

<!-- ANCHOR:adr-005-consequences -->
### Consequences

**What improves**:
- The design and its build rows can be written and reviewed overnight.

**What it costs**:
- The choice is provisional until the operator confirms it. Mitigation: If the operator wants paths too, DL-11 adds a `file://` rule for absolute paths on the desktop only.

**Risks**:

| Risk | Impact | Mitigation |
|------|--------|------------|
| The operator picks another option at 07:00 | L | Nothing is built before the approval line reads Met, so only the design text changes |
<!-- /ANCHOR:adr-005-consequences -->

---

<!-- ANCHOR:adr-005-five-checks -->
### Five Checks Evaluation

| # | Check | Result | Evidence |
|---|-------|--------|----------|
| 1 | **Necessary?** | PASS | The design cannot draw its frames without the answer |
| 2 | **Beyond Local Maxima?** | PASS | The alternatives above were weighed |
| 3 | **Sufficient?** | PASS | It settles the question for the design and its build rows |
| 4 | **Fits Goal?** | PASS | Stage 3 of `spec.md` |
| 5 | **Open Horizons?** | PASS | Each other option is named with what it changes |

**Checks Summary**: 5/5 PASS
<!-- /ANCHOR:adr-005-five-checks -->

---

<!-- ANCHOR:adr-005-impl -->
### Implementation

**What changes**:
- `design/visual-spec.md` section 10, DL-11.

**How to roll back**: rewrite the named sections and rows before the build opens. No crate file changes at stage 3.
<!-- /ANCHOR:adr-005-impl -->
<!-- /ANCHOR:adr-005 -->

---

<!-- ANCHOR:adr-006 -->
## ADR-006: `--ascii` draws no surface, like the turn band

### Metadata

| Field | Value |
|-------|-------|
| **Status** | Accepted under Q110, awaiting the operator's confirmation at 07:00 on 2026-12-04 |
| **Date** | 2026-12-04 |
| **Deciders** | The coordinator, under the epic's overnight order Q110 (nothing waits for the operator), recorded by the unit orchestrator |

---

<!-- ANCHOR:adr-006-context -->
### Context

Question 5 asked whether `--ascii` keeps the surfaces. Today `banded` drops the turn band in an ASCII frame (`src/style/look.rs:673`).

### Constraints

- The epic's overnight order Q110: each open choice is taken on its sound option and saved for the operator at 07:00 in the coordinator's question list.
- P13 and P14 of the design: mono, 16 colours and `--ascii` keep today's frames, and a missing protocol is harmless.
<!-- /ANCHOR:adr-006-context -->

---

<!-- ANCHOR:adr-006-decision -->
### Decision

**We chose**: The same rule for every surface and chip: `--ascii` draws today's ASCII frame. The mockup D11 shows it.

**How it works**: `design/visual-spec.md` sections 4 and 11, D11 carries it.
<!-- /ANCHOR:adr-006-decision -->

---

<!-- ANCHOR:adr-006-alternatives -->
### Alternatives Considered

| Option | Pros | Cons | Score |
|--------|------|------|-------|
| **Same rule as the turn band** | One rule, and an ASCII frame never changes | `--ascii` on a truecolor terminal loses the look | 8/10 |
| Keep the fills, swap only the glyphs | The look on terminals with poor glyphs | Two rules for one flag | 6/10 |

**Why this one**: it is the recommendation of the synthesis and its peer review, and the coordinator ruled it under Q110.
<!-- /ANCHOR:adr-006-alternatives -->

---

<!-- ANCHOR:adr-006-consequences -->
### Consequences

**What improves**:
- The design and its build rows can be written and reviewed overnight.

**What it costs**:
- The choice is provisional until the operator confirms it. Mitigation: If the operator wants fills under `--ascii`, DL-01's scoped look reads `filled` instead of `banded`.

**Risks**:

| Risk | Impact | Mitigation |
|------|--------|------------|
| The operator picks another option at 07:00 | L | Nothing is built before the approval line reads Met, so only the design text changes |
<!-- /ANCHOR:adr-006-consequences -->

---

<!-- ANCHOR:adr-006-five-checks -->
### Five Checks Evaluation

| # | Check | Result | Evidence |
|---|-------|--------|----------|
| 1 | **Necessary?** | PASS | The design cannot draw its frames without the answer |
| 2 | **Beyond Local Maxima?** | PASS | The alternatives above were weighed |
| 3 | **Sufficient?** | PASS | It settles the question for the design and its build rows |
| 4 | **Fits Goal?** | PASS | Stage 3 of `spec.md` |
| 5 | **Open Horizons?** | PASS | Each other option is named with what it changes |

**Checks Summary**: 5/5 PASS
<!-- /ANCHOR:adr-006-five-checks -->

---

<!-- ANCHOR:adr-006-impl -->
### Implementation

**What changes**:
- `design/visual-spec.md` sections 4 and 11, D11.

**How to roll back**: rewrite the named sections and rows before the build opens. No crate file changes at stage 3.
<!-- /ANCHOR:adr-006-impl -->
<!-- /ANCHOR:adr-006 -->

---

<!-- ANCHOR:adr-007 -->
## ADR-007: macOS Terminal is not checked by hand overnight

### Metadata

| Field | Value |
|-------|-------|
| **Status** | Accepted under Q110, awaiting the operator's confirmation at 07:00 on 2026-12-04 |
| **Date** | 2026-12-04 |
| **Deciders** | The coordinator, under the epic's overnight order Q110 (nothing waits for the operator), recorded by the unit orchestrator |

---

<!-- ANCHOR:adr-007-context -->
### Context

Question 6 offered a check of macOS Terminal with 020.008's capture harness. The order allows it only if it runs without driving the operator's own windows. 020.008's real-window path, `scratch/capture/window.sh`, opens a Terminal window, sizes it, shoots it and closes it on the operator's desktop.

### Constraints

- The epic's overnight order Q110: each open choice is taken on its sound option and saved for the operator at 07:00 in the coordinator's question list.
- P13 and P14 of the design: mono, 16 colours and `--ascii` keep today's frames, and a missing protocol is harmless.
<!-- /ANCHOR:adr-007-context -->

---

<!-- ANCHOR:adr-007-decision -->
### Decision

**We chose**: Skip the check and save it for the operator. Every macOS Terminal cell in the synthesis stays unknown, and every protocol the design uses is harmless where it is missing (P14).

**How it works**: `design/visual-spec.md` section 11 carries it.
<!-- /ANCHOR:adr-007-decision -->

---

<!-- ANCHOR:adr-007-alternatives -->
### Alternatives Considered

| Option | Pros | Cons | Score |
|--------|------|------|-------|
| **Skip and save** | Nothing touches the operator's desktop overnight | Truecolor and mode 2026 in macOS Terminal stay unknown | 8/10 |
| Run the window harness | Settles the unknowns | Drives the operator's windows while they sleep, which the order rules out | 2/10 |

**Why this one**: it is the recommendation of the synthesis and its peer review, and the coordinator ruled it under Q110.
<!-- /ANCHOR:adr-007-alternatives -->

---

<!-- ANCHOR:adr-007-consequences -->
### Consequences

**What improves**:
- The design and its build rows can be written and reviewed overnight.

**What it costs**:
- The choice is provisional until the operator confirms it. Mitigation: If the operator runs the check later and macOS Terminal mishandles mode 2026, DL-03 adds a `TERM_PROGRAM` exclusion.

**Risks**:

| Risk | Impact | Mitigation |
|------|--------|------------|
| The operator picks another option at 07:00 | L | Nothing is built before the approval line reads Met, so only the design text changes |
<!-- /ANCHOR:adr-007-consequences -->

---

<!-- ANCHOR:adr-007-five-checks -->
### Five Checks Evaluation

| # | Check | Result | Evidence |
|---|-------|--------|----------|
| 1 | **Necessary?** | PASS | The design cannot draw its frames without the answer |
| 2 | **Beyond Local Maxima?** | PASS | The alternatives above were weighed |
| 3 | **Sufficient?** | PASS | It settles the question for the design and its build rows |
| 4 | **Fits Goal?** | PASS | Stage 3 of `spec.md` |
| 5 | **Open Horizons?** | PASS | Each other option is named with what it changes |

**Checks Summary**: 5/5 PASS
<!-- /ANCHOR:adr-007-five-checks -->

---

<!-- ANCHOR:adr-007-impl -->
### Implementation

**What changes**:
- `design/visual-spec.md` section 11.

**How to roll back**: rewrite the named sections and rows before the build opens. No crate file changes at stage 3.
<!-- /ANCHOR:adr-007-impl -->
<!-- /ANCHOR:adr-007 -->

---

<!-- ANCHOR:adr-008 -->
## ADR-008: The mouse stays with 020.004

### Metadata

| Field | Value |
|-------|-------|
| **Status** | Accepted under Q110, awaiting the operator's confirmation at 07:00 on 2026-12-04 |
| **Date** | 2026-12-04 |
| **Deciders** | The coordinator, under the epic's overnight order Q110 (nothing waits for the operator), recorded by the unit orchestrator |

---

<!-- ANCHOR:adr-008-context -->
### Context

Question 7 asked whether mouse support and hover move into this unit. TX-26 in 020.004 owns an opt-in mouse flag, and 009 weighed its phone cost.

### Constraints

- The epic's overnight order Q110: each open choice is taken on its sound option and saved for the operator at 07:00 in the coordinator's question list.
- P13 and P14 of the design: mono, 16 colours and `--ascii` keep today's frames, and a missing protocol is harmless.
<!-- /ANCHOR:adr-008-context -->

---

<!-- ANCHOR:adr-008-decision -->
### Decision

**We chose**: The mouse stays with TX-26 in 020.004. This design draws no hover state and adds nothing to TX-26.

**How it works**: `design/visual-spec.md` section 14 carries it.
<!-- /ANCHOR:adr-008-decision -->

---

<!-- ANCHOR:adr-008-alternatives -->
### Alternatives Considered

| Option | Pros | Cons | Score |
|--------|------|------|-------|
| **Stays with 020.004** | One owner for the flag, and no hover without a pointer path | No click targets designed here | 9/10 |
| Moves to 011 | Hover states in the look | Two units on one flag | 3/10 |

**Why this one**: it is the recommendation of the synthesis and its peer review, and the coordinator ruled it under Q110.
<!-- /ANCHOR:adr-008-alternatives -->

---

<!-- ANCHOR:adr-008-consequences -->
### Consequences

**What improves**:
- The design and its build rows can be written and reviewed overnight.

**What it costs**:
- The choice is provisional until the operator confirms it. Mitigation: If the operator moves it, a new DL row designs hover on the raised and selection pairs after TX-26.

**Risks**:

| Risk | Impact | Mitigation |
|------|--------|------------|
| The operator picks another option at 07:00 | L | Nothing is built before the approval line reads Met, so only the design text changes |
<!-- /ANCHOR:adr-008-consequences -->

---

<!-- ANCHOR:adr-008-five-checks -->
### Five Checks Evaluation

| # | Check | Result | Evidence |
|---|-------|--------|----------|
| 1 | **Necessary?** | PASS | The design cannot draw its frames without the answer |
| 2 | **Beyond Local Maxima?** | PASS | The alternatives above were weighed |
| 3 | **Sufficient?** | PASS | It settles the question for the design and its build rows |
| 4 | **Fits Goal?** | PASS | Stage 3 of `spec.md` |
| 5 | **Open Horizons?** | PASS | Each other option is named with what it changes |

**Checks Summary**: 5/5 PASS
<!-- /ANCHOR:adr-008-five-checks -->

---

<!-- ANCHOR:adr-008-impl -->
### Implementation

**What changes**:
- `design/visual-spec.md` section 14.

**How to roll back**: rewrite the named sections and rows before the build opens. No crate file changes at stage 3.
<!-- /ANCHOR:adr-008-impl -->
<!-- /ANCHOR:adr-008 -->

---

<!-- ANCHOR:adr-009 -->
## ADR-009: The design's own choices: values, the held rows and the mockup method

### Metadata

| Field | Value |
|-------|-------|
| **Status** | Accepted under Q110, awaiting the operator's confirmation at 07:00 on 2026-12-04 |
| **Date** | 2026-12-04 |
| **Deciders** | The coordinator, under the epic's overnight order Q110 (nothing waits for the operator), recorded by the unit orchestrator |

---

<!-- ANCHOR:adr-009-context -->
### Context

The order left four things to the design: the values of the pairs, which Low and held rows enter it, the colour of failed on a surface, and how the frames are drawn.

### Constraints

- The epic's overnight order Q110: each open choice is taken on its sound option and saved for the operator at 07:00 in the coordinator's question list.
- P13 and P14 of the design: mono, 16 colours and `--ascii` keep today's frames, and a missing protocol is harmless.
<!-- /ANCHOR:adr-009-context -->

---

<!-- ANCHOR:adr-009-decision -->
### Decision

**We chose**: The pairs of `design/visual-spec.md` section 3, each ink computed to at least 4.5 for text and 3 for muted and hues at both 256 and truecolor. Failed takes 203 `#ff5f5f` on every surface, because the page's 160 measures 2.80 on raised at 256. DG-11, the blank row above the composer, is held: it is Low, changes the body height the composer tests read, and is not part of the surface look. DG-20 waits for TX-14. The 12 frames are 009's built frame bodies with this design's fills laid over them by a script, so no word, glyph or position can drift from 009. That made a DeepSeek frame writer unnecessary: no worker was dispatched.

**How it works**: `design/visual-spec.md` sections 3 and 12, `design/mockups/build.py` carries it.
<!-- /ANCHOR:adr-009-decision -->

---

<!-- ANCHOR:adr-009-alternatives -->
### Alternatives Considered

| Option | Pros | Cons | Score |
|--------|------|------|-------|
| **Computed values, script-laid frames** | Every figure checkable, frames identical to 009 apart from fills | The frames show no new layout | 8/10 |
| Hand-written frames by workers | Freer compositions | Text drift from 009, and each frame needs a cell-by-cell check | 5/10 |

**Why this one**: it is the recommendation of the synthesis and its peer review, and the coordinator ruled it under Q110.
<!-- /ANCHOR:adr-009-alternatives -->

---

<!-- ANCHOR:adr-009-consequences -->
### Consequences

**What improves**:
- The design and its build rows can be written and reviewed overnight.

**What it costs**:
- The choice is provisional until the operator confirms it. Mitigation: If the operator wants DG-11, it returns as a DL row on `src/components/pane_frame.rs` from 20 body rows. If a value reads wrong in a real window, only its sheet line changes.

**Risks**:

| Risk | Impact | Mitigation |
|------|--------|------------|
| The operator picks another option at 07:00 | L | Nothing is built before the approval line reads Met, so only the design text changes |
<!-- /ANCHOR:adr-009-consequences -->

---

<!-- ANCHOR:adr-009-five-checks -->
### Five Checks Evaluation

| # | Check | Result | Evidence |
|---|-------|--------|----------|
| 1 | **Necessary?** | PASS | The design cannot draw its frames without the answer |
| 2 | **Beyond Local Maxima?** | PASS | The alternatives above were weighed |
| 3 | **Sufficient?** | PASS | It settles the question for the design and its build rows |
| 4 | **Fits Goal?** | PASS | Stage 3 of `spec.md` |
| 5 | **Open Horizons?** | PASS | Each other option is named with what it changes |

**Checks Summary**: 5/5 PASS
<!-- /ANCHOR:adr-009-five-checks -->

---

<!-- ANCHOR:adr-009-impl -->
### Implementation

**What changes**:
- `design/visual-spec.md` sections 3 and 12, `design/mockups/build.py`.

**How to roll back**: rewrite the named sections and rows before the build opens. No crate file changes at stage 3.
<!-- /ANCHOR:adr-009-impl -->
<!-- /ANCHOR:adr-009 -->

---

<!-- ANCHOR:operator-decisions -->
## Operator Decisions

| ID | Decided | Why | Supersedes | Carried by |
|----|---------|-----|------------|------------|
| Q108 | A new child `020-terminal-ux-build/011-desktop-grade-look` researches how to make the terminal app look like a dedicated desktop app, like the context repos and Warp, while it stays a terminal app, then writes a design for the operator to approve and builds it. The research is 12 DeepSeek flash max iterations through `cli-pi`, then a Fable 5.2 medium synthesis peer-reviewed by Opus medium. The build joins the crate order after 020.010 cut 2. | The operator asked on 2026-12-03 at about 20:55 and chose the three recommended answers the coordinator offered. The epic decision record holds the full row. | None | `spec.md`, REQ-001 to REQ-004, the 020 parent's phase map and PD-1 |
| Q110 | The epic's overnight order: autonomous work until 07:00 on 2026-12-04, with every open choice taken on its sound option, recorded as an ADR and saved for the operator. | The operator is asleep and ordered the night's work to continue. The epic decision record holds the full row. | None | ADR-002 to ADR-009 |
<!-- /ANCHOR:operator-decisions -->

---

<!-- ANCHOR:operator-answers-verbatim -->
## Appendix: Verbatim Operator Answers

Each appendix item uses the same id as its operator decision. The options are included so the record preserves the full offered choice set.

### Q108
<!-- source: the epic decision record's Q108 row and appendix entry at 115075a478c -->

Request:
```text
Also add new phase that research on how to upgrade the ui ux of the terminal app in a way that it looks more like a dedicated desktop app visually like the repo's in context whilst still being a terminal, kinda like warp also
```

Questions and answers:
```text
Where should the new research phase live? -> 020.011 child (Recommended)
How should the research run? -> DeepSeek x12 + Fable synth (Recommended)
What should the phase deliver? -> Research, design and build
```

Options not chosen:
```text
Epic phase 021, which would amend goal criterion 2, or a separate packet. DeepSeek x20 + Fable x5, or DeepSeek x6 quick. Research and mockups only, or research and design only
```
<!-- /ANCHOR:operator-answers-verbatim -->
