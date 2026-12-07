---
title: "Decision Record: Phase 11: desktop-grade-look"
description: "Why the research runs as one pi lineage, the seven open questions of the synthesis settled under the overnight order Q110 and awaiting the operator, the design's own choices and the choices of its review round."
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

Question 5 asked whether `--ascii` keeps the surfaces. Today `banded` drops the turn band in an ASCII frame (`Look::banded` in `src/style/look.rs`).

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
| **Status** | Accepted, confirmed by the operator under Q136 on 2026-12-05 |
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

**Why this one**: the coordinator's choice under Q110, because the only harness that opens macOS Terminal drives the operator's own windows, and the order rules that out while the operator sleeps. The synthesis offered the check and did not recommend skipping it. AC-011 first carried the check as a gate on the build. The operator confirmed the waiver under Q136 on 2026-12-05, so AC-011 closes as Waived and the check stays a step the operator runs when opening the app.
<!-- /ANCHOR:adr-007-alternatives -->

---

<!-- ANCHOR:adr-007-consequences -->
### Consequences

**What improves**:
- The design and its build rows can be written and reviewed overnight.

**What it costs**:
- macOS Terminal's handling of truecolor and mode 2026 stays unchecked by the build, which the operator confirmed under Q136. Mitigation: If the operator runs the check later and macOS Terminal mishandles mode 2026, DL-03 adds a `TERM_PROGRAM` exclusion.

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

**Why this one**: the coordinator's choice under Q110, because computed values can be checked figure by figure overnight, and laying fills over 009's built frames keeps every word and glyph identical to the approved redesign. The synthesis recommended none of these values or the method.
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

<!-- ANCHOR:adr-010 -->
## ADR-010: A late background reply is swallowed, type-ahead in the window is lost, and a switch skips the query

### Metadata

| Field | Value |
|-------|-------|
| **Status** | Accepted under Q110, awaiting the operator's confirmation at 07:00 on 2026-12-04 |
| **Date** | 2026-12-04 |
| **Deciders** | The coordinator's ruling on the design review, under the epic's overnight order Q110 (nothing waits for the operator), recorded by the unit orchestrator |

---

<!-- ANCHOR:adr-010-context -->
### Context

The design review (P1-1) found that a reply arriving after the 200 ms window reaches the keys: crossterm has no OSC parser, so `ESC ] 11 ; rgb:...` becomes Alt+`]`, digits, `r` and `/`, which pick tabs, refresh and open the command menu. It also found the loss of type-ahead unstated, and that every pty test would pay 200 ms against a terminal that never answers.

### Constraints

- The epic's overnight order Q110: each open choice is taken on its sound option and saved for the operator at 07:00 in the coordinator's question list.
- P14 of the design: a query is sent once, before the key loop, and its silence picks the safe answer.
<!-- /ANCHOR:adr-010-context -->

---

<!-- ANCHOR:adr-010-decision -->
### Decision

**We chose**: A swallow rule in `src/event.rs`: armed only when the startup read timed out, it drops one OSC sequence, from Alt+`]` to Alt+`\` or BEL, at most 64 events, within 2 seconds of the loop's start, and starts open when the window ended inside a reply. Bytes read inside the window that are not a reply are dropped, and the design says so. `BOTS_NO_BG_QUERY=1` skips the query and takes the no-reply path.

**How it works**: `design/visual-spec.md` section 5 and DL-02 in `spec.md`.
<!-- /ANCHOR:adr-010-decision -->

---

<!-- ANCHOR:adr-010-alternatives -->
### Alternatives Considered

| Option | Pros | Cons | Score |
|--------|------|------|-------|
| **Swallow one sequence, drop type-ahead, add a skip switch** | The garbled menu cannot happen, and tests start fast | A key pressed in the first 200 ms is lost, and an Alt+`]` typed in the first 2 seconds after a timeout is eaten | 8/10 |
| Replay type-ahead bytes into crossterm | No key lost | A second input path beside crossterm's reader, for a 200 ms window | 4/10 |
| Wait longer, 1 second | Fewer late replies | Every start on a silent terminal pays a second | 3/10 |

**Why this one**: the coordinator's ruling under Q110: it closes the one way a reply can reach the keys with the least new code, and it states the window's cost instead of hiding it.
<!-- /ANCHOR:adr-010-alternatives -->

---

<!-- ANCHOR:adr-010-consequences -->
### Consequences

**What improves**:
- A slow link cannot turn the background reply into tab switches or an open command menu.

**What it costs**:
- Type-ahead in the first 200 ms is lost. Mitigation: the window is short and the design says so in plain words.

**Risks**:

| Risk | Impact | Mitigation |
|------|--------|------------|
| The operator picks another option at 07:00 | L | Nothing is built before the approval line reads Met, so only the design text changes |
<!-- /ANCHOR:adr-010-consequences -->

---

<!-- ANCHOR:adr-010-five-checks -->
### Five Checks Evaluation

| # | Check | Result | Evidence |
|---|-------|--------|----------|
| 1 | **Necessary?** | PASS | A finding of the design review names the gap this closes |
| 2 | **Beyond Local Maxima?** | PASS | The alternatives above were weighed |
| 3 | **Sufficient?** | PASS | `design/review.md` marks the finding fixed |
| 4 | **Fits Goal?** | PASS | Stage 3 of `spec.md` |
| 5 | **Open Horizons?** | PASS | Each other option is named with what it changes |

**Checks Summary**: 5/5 PASS
<!-- /ANCHOR:adr-010-five-checks -->

---

<!-- ANCHOR:adr-010-impl -->
### Implementation

**What changes**:
- `design/visual-spec.md` section 5, DL-02 in `spec.md`.

**How to roll back**: rewrite the named sections and rows before the build opens. No crate file changes at stage 3.
<!-- /ANCHOR:adr-010-impl -->
<!-- /ANCHOR:adr-010 -->

---

<!-- ANCHOR:adr-011 -->
## ADR-011: Fills derive from the reported background, and the light threshold is 0.18

### Metadata

| Field | Value |
|-------|-------|
| **Status** | Accepted under Q110, awaiting the operator's confirmation at 07:00 on 2026-12-04 |
| **Date** | 2026-12-04 |
| **Deciders** | The coordinator's ruling on the design review, under the epic's overnight order Q110 (nothing waits for the operator), recorded by the unit orchestrator |

---

<!-- ANCHOR:adr-011-context -->
### Context

The design review (P2-3) measured the fixed greys on Gruvbox, Dracula, One Dark and Solarized dark and found the raised fill darker than the page, or level with it, on each. P2-4 found the 0.5 light threshold calls mid greys dark. The query already returns the real background.

### Constraints

- The epic's overnight order Q110: each open choice is taken on its sound option and saved for the operator at 07:00 in the coordinator's question list.
- P12 and P13 of the design: every fill carries its own inks, and colour only repeats meaning.
<!-- /ANCHOR:adr-011-context -->

---

<!-- ANCHOR:adr-011-decision -->
### Decision

**We chose**: At truecolor each fill is the reported background mixed toward white on a dark page, or black on a light one, by the least amount that reaches its target step (raised 1.10, chrome 1.26, selection 1.46 on dark; 1.21, 1.33 and 1.47 on light). The inks stay fixed. A guard turns every surface off when any pair misses its floors. At 256 the fixed greys stand under the same guard, because the grey ramp fails the hue floor on three of the four themes. A background of relative luminance 0.18 or above is light, the point where black and white text tie, with no hysteresis band because the reply is read once per start.

**How it works**: `design/visual-spec.md` sections 3.5 and 5, DL-01 and DL-02 in `spec.md`.
<!-- /ANCHOR:adr-011-decision -->

---

<!-- ANCHOR:adr-011-alternatives -->
### Alternatives Considered

| Option | Pros | Cons | Score |
|--------|------|------|-------|
| **Derive at truecolor, fixed greys at 256 under a guard, threshold 0.18** | Every themed dark page gets fills above it, each ink figure recomputed and passing | At 256 the four themes draw today's frame | 8/10 |
| Keep the fixed greys and state the limit | No new rule | Raised reads darker than the page on four common themes | 4/10 |
| Keep 0.5 with a hysteresis band | Matches the first draft | Mid greys get light inks on a light page that reads better with dark ones, and a band guards a second reading that never happens | 3/10 |

**Why this one**: the coordinator's ruling under Q110: the reply is already read, so using its colour costs one function, and 0.18 is the threshold the contrast formula itself gives.
<!-- /ANCHOR:adr-011-alternatives -->

---

<!-- ANCHOR:adr-011-consequences -->
### Consequences

**What improves**:
- Surfaces stand above the page on the operator's own theme, not only on two backgrounds.

**What it costs**:
- A theme near the guard may draw no surface. Mitigation: the guard falls back to today's frame, which loses nothing.

**Risks**:

| Risk | Impact | Mitigation |
|------|--------|------------|
| The operator picks another option at 07:00 | L | Nothing is built before the approval line reads Met, so only the design text changes |
<!-- /ANCHOR:adr-011-consequences -->

---

<!-- ANCHOR:adr-011-five-checks -->
### Five Checks Evaluation

| # | Check | Result | Evidence |
|---|-------|--------|----------|
| 1 | **Necessary?** | PASS | A finding of the design review names the gap this closes |
| 2 | **Beyond Local Maxima?** | PASS | The alternatives above were weighed |
| 3 | **Sufficient?** | PASS | `design/review.md` marks the finding fixed |
| 4 | **Fits Goal?** | PASS | Stage 3 of `spec.md` |
| 5 | **Open Horizons?** | PASS | Each other option is named with what it changes |

**Checks Summary**: 5/5 PASS
<!-- /ANCHOR:adr-011-five-checks -->

---

<!-- ANCHOR:adr-011-impl -->
### Implementation

**What changes**:
- `design/visual-spec.md` sections 3.5 and 5, DL-01 and DL-02 in `spec.md`.

**How to roll back**: rewrite the named sections and rows before the build opens. No crate file changes at stage 3.
<!-- /ANCHOR:adr-011-impl -->
<!-- /ANCHOR:adr-011 -->

---

<!-- ANCHOR:adr-012 -->
## ADR-012: The ask takes the chrome pair one column in, and the band is its own role

### Metadata

| Field | Value |
|-------|-------|
| **Status** | Accepted under Q110, awaiting the operator's confirmation at 07:00 on 2026-12-04 |
| **Date** | 2026-12-04 |
| **Deciders** | The coordinator's ruling on the design review, under the epic's overnight order Q110 (nothing waits for the operator), recorded by the unit orchestrator |

---

<!-- ANCHOR:adr-012-context -->
### Context

The design review found the filled ask and the selection band sharing one fill and touching (P2-7), and that a fill on `row_selected` would band five parts that use it as plain bold (P2-2).

### Constraints

- The epic's overnight order Q110: each open choice is taken on its sound option and saved for the operator at 07:00 in the coordinator's question list.
- P5 of the design: no box and no new rule.
<!-- /ANCHOR:adr-012-context -->

---

<!-- ANCHOR:adr-012-decision -->
### Decision

**We chose**: The open ask draws on the chrome pair, one column in from each edge of the detail column, so what needs an answer and where the cursor is take two fills that never meet. A new `row_band` role carries the selection fill, and `row_selected` stays weight only. The band follows the `❯`, so a list whose mark is gone while a panel holds the keys draws none, and the sidebar's shown bot keeps its band because its `▌` stays.

**How it works**: `design/visual-spec.md` sections 8.3 and 9, DL-08 and DL-10 in `spec.md`, frames D01 to D03, D05 and D13 to D16.
<!-- /ANCHOR:adr-012-decision -->

---

<!-- ANCHOR:adr-012-alternatives -->
### Alternatives Considered

| Option | Pros | Cons | Score |
|--------|------|------|-------|
| **Chrome pair, inset one column, new band role** | Two meanings, two fills, and no stepped shape | The ask's step over raised is small, 1.15 | 8/10 |
| Inset only, same selection fill | One change | One fill still carries two meanings | 5/10 |
| A fourth pair for the ask | Free choice of value | A pair to measure and keep for one block | 4/10 |

**Why this one**: the coordinator's ruling under Q110, taking both of the review's fixes at once: the chrome pair is already measured, and the inset keeps the shapes apart.
<!-- /ANCHOR:adr-012-alternatives -->

---

<!-- ANCHOR:adr-012-consequences -->
### Consequences

**What improves**:
- The eye reads the ask and the cursor as two things.

**What it costs**:
- The ask stands less far from the raised column than the band does. Mitigation: the operator sees it in D01 and D13 before approving.

**Risks**:

| Risk | Impact | Mitigation |
|------|--------|------------|
| The operator picks another option at 07:00 | L | Nothing is built before the approval line reads Met, so only the design text changes |
<!-- /ANCHOR:adr-012-consequences -->

---

<!-- ANCHOR:adr-012-five-checks -->
### Five Checks Evaluation

| # | Check | Result | Evidence |
|---|-------|--------|----------|
| 1 | **Necessary?** | PASS | A finding of the design review names the gap this closes |
| 2 | **Beyond Local Maxima?** | PASS | The alternatives above were weighed |
| 3 | **Sufficient?** | PASS | `design/review.md` marks the finding fixed |
| 4 | **Fits Goal?** | PASS | Stage 3 of `spec.md` |
| 5 | **Open Horizons?** | PASS | Each other option is named with what it changes |

**Checks Summary**: 5/5 PASS
<!-- /ANCHOR:adr-012-five-checks -->

---

<!-- ANCHOR:adr-012-impl -->
### Implementation

**What changes**:
- `design/visual-spec.md` sections 8.3 and 9, DL-08 and DL-10.

**How to roll back**: rewrite the named sections and rows before the build opens. No crate file changes at stage 3.
<!-- /ANCHOR:adr-012-impl -->
<!-- /ANCHOR:adr-012 -->

---

<!-- ANCHOR:adr-013 -->
## ADR-013: Warp's input editor and blocks are in: a raised composer and Chat exchanges as blocks

### Metadata

| Field | Value |
|-------|-------|
| **Status** | Accepted under Q110, awaiting the operator's confirmation at 07:00 on 2026-12-04 |
| **Date** | 2026-12-04 |
| **Deciders** | The coordinator's ruling on the design review, under the epic's overnight order Q110 (nothing waits for the operator), recorded by the unit orchestrator |

---

<!-- ANCHOR:adr-013-context -->
### Context

The operator asked for a look "kinda like warp also" (Q108). The design review (P1-3) found the input editor's look in no row, Chat blocks forgotten, and the approval record silent about it. The coordinator ruled that both rows be added, or a block row held with a reason.

### Constraints

- The epic's overnight order Q110: each open choice is taken on its sound option and saved for the operator at 07:00 in the coordinator's question list.
- P5 of the design: fills yes, new rules no. No row may cost a row or a column on the phone grids.
<!-- /ANCHOR:adr-013-context -->

---

<!-- ANCHOR:adr-013-decision -->
### Decision

**We chose**: Both in. DL-15 puts the composer, its two existing rules and its input rows, on the raised pair with the bold `❯` and the `Enter sends` hint. DL-16 puts each exchange, an operator turn with the replies that answer it, on the raised pair, with the blank row between exchanges left on the page as the divider. A Warp parity table in the approval record names each Warp trait, in or out, and the approval question offers the design with or without the two rows.

**How it works**: `design/visual-spec.md` sections 8.5, 8.6 and 15, DL-15 and DL-16 in `spec.md`, frames D04 and D09.
<!-- /ANCHOR:adr-013-decision -->

---

<!-- ANCHOR:adr-013-alternatives -->
### Alternatives Considered

| Option | Pros | Cons | Score |
|--------|------|------|-------|
| **Both rows in, with a choice at approval** | Chat reads like Warp, at no row or column, and the operator sees both answers | Two more rows in the build | 8/10 |
| Composer in, blocks held | Smaller build | Chat, the screen nearest to Warp, stays as it is | 5/10 |
| Both held, named in section 14 only | No build change | The request's Warp half stays mostly out | 3/10 |

**Why this one**: the coordinator's ruling under Q110: blocks and the input editor are Warp's two marks the request names, both cost no row or column and both fall away in mono, so nothing in P5 or P13 holds them back.
<!-- /ANCHOR:adr-013-alternatives -->

---

<!-- ANCHOR:adr-013-consequences -->
### Consequences

**What improves**:
- The Chat screen gains Warp's two marks, and the approval shows what is in and what is out.

**What it costs**:
- DL-16 must group turns into exchanges. Mitigation: its test pins a reply with no operator turn as its own block.

**Risks**:

| Risk | Impact | Mitigation |
|------|--------|------------|
| The operator approves without the Warp rows | L | DL-15 and DL-16 drop, and D04 and D09 return to 009's M19 and M46 with the chrome top bar |
<!-- /ANCHOR:adr-013-consequences -->

---

<!-- ANCHOR:adr-013-five-checks -->
### Five Checks Evaluation

| # | Check | Result | Evidence |
|---|-------|--------|----------|
| 1 | **Necessary?** | PASS | A finding of the design review names the gap this closes |
| 2 | **Beyond Local Maxima?** | PASS | The alternatives above were weighed |
| 3 | **Sufficient?** | PASS | `design/review.md` marks the finding fixed |
| 4 | **Fits Goal?** | PASS | Stage 3 of `spec.md` |
| 5 | **Open Horizons?** | PASS | Each other option is named with what it changes |

**Checks Summary**: 5/5 PASS
<!-- /ANCHOR:adr-013-five-checks -->

---

<!-- ANCHOR:adr-013-impl -->
### Implementation

**What changes**:
- `design/visual-spec.md` sections 8.5, 8.6, 14 and 15, DL-15 and DL-16.

**How to roll back**: rewrite the named sections and rows before the build opens. No crate file changes at stage 3.
<!-- /ANCHOR:adr-013-impl -->
<!-- /ANCHOR:adr-013 -->

---

<!-- ANCHOR:adr-014 -->
## ADR-014: The mockup set grows to 18 frames, still laid over the base frames by script

### Metadata

| Field | Value |
|-------|-------|
| **Status** | Accepted under Q110, awaiting the operator's confirmation at 07:00 on 2026-12-04 |
| **Date** | 2026-12-04 |
| **Deciders** | The coordinator's ruling on the design review, under the epic's overnight order Q110 (nothing waits for the operator), recorded by the unit orchestrator |

---

<!-- ANCHOR:adr-014-context -->
### Context

The design review (P1-2) found no frame of the operator's desktop window with fills, no command menu, help panel or picker frame and no 24x8 frame, which the synthesis's frame list asked for.

### Constraints

- The epic's overnight order Q110: each open choice is taken on its sound option and saved for the operator at 07:00 in the coordinator's question list.
- P13 of the design: mono, 16 colours and `--ascii` keep today's frames.
<!-- /ANCHOR:adr-014-context -->

---

<!-- ANCHOR:adr-014-decision -->
### Decision

**We chose**: Six frames are added with `build.py`: D13 and D14 (Activity at 140x40, dark and light, sidebar, list and raised detail), D15 (command menu), D16 (help panel), D17 (picker, on the crate's golden picker frame) and D18 (24x8). Each lays fills over a 009 frame or the golden frame, as the first twelve do. The frames were drawn by the script, so no CLI worker drew them. CLI workers checked the file lists and the recomputed contrast figures instead (the coordinator's order of 00:30).

**How it works**: `design/mockups/frames.md`, `design/visual-spec.md` section 12.
<!-- /ANCHOR:adr-014-decision -->

---

<!-- ANCHOR:adr-014-alternatives -->
### Alternatives Considered

| Option | Pros | Cons | Score |
|--------|------|------|-------|
| **Script-laid frames, workers as checkers** | No text drift from the base frames, and each figure checked twice | The frames show no layout of their own | 8/10 |
| Frames drawn by workers | More hands | Text drift, and each frame needs a cell-by-cell check | 4/10 |

**Why this one**: the coordinator's ruling under Q110: the overlay method already passed the review, and a new frame costs one Fills line.
<!-- /ANCHOR:adr-014-alternatives -->

---

<!-- ANCHOR:adr-014-consequences -->
### Consequences

**What improves**:
- The operator sees the desktop window, every raised panel and the floor before approving.

**What it costs**:
- Eighteen frames to keep fresh. Mitigation: `build.py --check` finds a stale one.

**Risks**:

| Risk | Impact | Mitigation |
|------|--------|------------|
| The operator picks another option at 07:00 | L | Nothing is built before the approval line reads Met, so only the design text changes |
<!-- /ANCHOR:adr-014-consequences -->

---

<!-- ANCHOR:adr-014-five-checks -->
### Five Checks Evaluation

| # | Check | Result | Evidence |
|---|-------|--------|----------|
| 1 | **Necessary?** | PASS | A finding of the design review names the gap this closes |
| 2 | **Beyond Local Maxima?** | PASS | The alternatives above were weighed |
| 3 | **Sufficient?** | PASS | `design/review.md` marks the finding fixed |
| 4 | **Fits Goal?** | PASS | Stage 3 of `spec.md` |
| 5 | **Open Horizons?** | PASS | Each other option is named with what it changes |

**Checks Summary**: 5/5 PASS
<!-- /ANCHOR:adr-014-five-checks -->

---

<!-- ANCHOR:adr-014-impl -->
### Implementation

**What changes**:
- `design/mockups/frames.md`, `design/visual-spec.md` section 12, REQ-008 and AC-008.

**How to roll back**: rewrite the named sections and rows before the build opens. No crate file changes at stage 3.
<!-- /ANCHOR:adr-014-impl -->
<!-- /ANCHOR:adr-014 -->

---

<!-- ANCHOR:adr-015 -->
## ADR-015: Synchronized output closes through a flag, and the draw holds its own handle

### Metadata

| Field | Value |
|-------|-------|
| **Status** | Accepted at build time, under Q116 |
| **Date** | 2026-12-04 |
| **Deciders** | The unit orchestrator at build time, after the operator approved the design as it stands and ratified its Q110 choices (Q116) |

---

<!-- ANCHOR:adr-015-context -->
### Context

Section 6 of the design puts each drawn frame between `CSI ? 2026 h` and `CSI ? 2026 l`, the synchronized-output row. Four ways out of a frame exist: a clean draw, a failed draw, a panic inside the draw and a stop or editor hand-off. The panic hook takes the guard's lock with `try_lock` and gives up when it is held, so a draw that held that lock for the length of a frame would leave a panic with no restore. Five pinned mode vectors in the terminal tests record the exact order in which a mode is turned on and off, and they must stay as they are.

### Constraints

- Section 6 of the design: the close is written on a failed draw too, and a return to the screen never begins a bracket.
- REQ-010: the bracket reaches a terminal only, never a pipe or a file.
<!-- /ANCHOR:adr-015-context -->

---

<!-- ANCHOR:adr-015-decision -->
### Decision

**We chose**: The guard hands out a `Bracket` that holds its own handle on the modes, and the app keeps it. The draw opens the bracket, draws and closes it whatever the draw returned, so it never holds the guard's lock. A process-wide flag records an open bracket. `leave_all` closes it first, before the mouse capture and the other modes, and only while the flag is set, so a clean exit writes no stray close and the five pinned vectors stay green. `enter_all` is unchanged, so a return from a stop or from the editor never reopens a bracket. The terminal check sits in the production modes, so a piped stdout gets no bracket bytes.

**How it works**: `Bracket::begin` sets the flag and writes the open through its own handle. `Bracket::end` closes only while the flag is set. `leave_all`, which `suspend` and `run_outside` both call, closes an open bracket before any other mode. `CrosstermModes` writes neither sequence when stdout is not a terminal. `design/visual-spec.md` section 6 and DL-03 carry the rule.
<!-- /ANCHOR:adr-015-decision -->

---

<!-- ANCHOR:adr-015-alternatives -->
### Alternatives Considered

| Option | Pros | Cons | Score |
|--------|------|------|-------|
| **A bracket handle held by the app, with an open flag** | The panic hook keeps its lock, and a clean exit writes no stray close | One flag and one handle to keep in step | 8/10 |
| The draw reads the modes through the guard's static | No new type to pass | A test that draws on a test terminal could write into another test's recording double, and the draw would take the lock the panic hook needs | 3/10 |
| The bracket closes only after a draw that succeeded | The fewest closes | A failed draw would leave the terminal holding its screen | 2/10 |
| The close always written in `leave_all` | No flag to keep | A stray close on every clean exit, and five pinned vectors to edit | 2/10 |

**Why this one**: it keeps the panic hook's lock free and the pinned vectors untouched, and the flag is what tells a leave whether a frame still waits for its close.
<!-- /ANCHOR:adr-015-alternatives -->

---

<!-- ANCHOR:adr-015-consequences -->
### Consequences

**What improves**:
- Each frame reaches the terminal whole, and every way out of a frame closes the bracket.

**What it costs**:
- Sixteen bytes on each drawn frame. The two sequences ride the frame's own output, so no frame and no wake is added.

**Risks**:

| Risk | Impact | Mitigation |
|------|--------|------------|
| A terminal that does not know mode 2026 | L | It ignores both sequences, so the frame draws as it does today |
<!-- /ANCHOR:adr-015-consequences -->

---

<!-- ANCHOR:adr-015-five-checks -->
### Five Checks Evaluation

| # | Check | Result | Evidence |
|---|-------|--------|----------|
| 1 | **Necessary?** | PASS | DL-03 and section 6 of the design name the bracket, and P2-10 of the design review names the panic case |
| 2 | **Beyond Local Maxima?** | PASS | The three alternatives above were weighed |
| 3 | **Sufficient?** | PASS | A clean draw, a failed draw, a panic and a hand-off each close the bracket |
| 4 | **Fits Goal?** | PASS | Stage 4 of `spec.md` and REQ-004 |
| 5 | **Open Horizons?** | PASS | A terminal without mode 2026 loses nothing |

**Checks Summary**: 5/5 PASS
<!-- /ANCHOR:adr-015-five-checks -->

---

<!-- ANCHOR:adr-015-impl -->
### Implementation

**What changes**, all under `.skilled/crates/bots-tui/`:
- `src/terminal.rs`: `Mode::SyncUpdate` with its terminal check, the `Bracket` handle, the open flag and `leave_all`'s first close.
- `src/app.rs`: the app holds the bracket, which is absent on a test terminal, and opens and closes it around each draw.
- `src/lib.rs`: the guard hands its bracket to the app's run.
- `tests/pty_smoke.rs`: one check that each drawn frame sits inside the bracket and one that a piped stdout gets no bracket bytes.

**How to roll back**: remove `Mode::SyncUpdate`, the `Bracket` handle and the flag, then delete the two pty checks. The order the other modes are set in stays as it is, so a revert touches no pinned vector.
<!-- /ANCHOR:adr-015-impl -->
<!-- /ANCHOR:adr-015 -->

---

<!-- ANCHOR:adr-016 -->
## ADR-016: Raised panels keep their edge on the page, and the detail column is raised from the body's first row to its last

### Metadata

| Field | Value |
|-------|-------|
| **Status** | Accepted at build time, under Q116 |
| **Date** | 2026-12-04 |
| **Deciders** | The unit orchestrator at build time, after the operator approved the design as it stands and ratified its Q110 choices (Q116) |

---

<!-- ANCHOR:adr-016-context -->
### Context

Section 8 of the design raises the docked panel, the command menu, help and the theme list, and it raises the detail beside the list and the dock under a narrow list. The build reached those rows with five choices still open. What a panel's rule row stands on. What the menu's confirm line stands on when it is drawn alone. What exact rectangle the raised detail column takes. What the open detail page stands on. How a component paints a fill when the architecture test keeps `Style::new(` and `.bg(` out of `src/components/`.

### Constraints

- P5 of the design: a fill is not a box, and no new rule is drawn.
- P13 of the design: mono, 16 colours and `--ascii` draw today's frame cell for cell.
- REQ-009: each code row carries its passing `dl_NN_` test.
- The architecture test of the crate keeps `Style::new(` and `.bg(` in the style module.
<!-- /ANCHOR:adr-016-context -->

---

<!-- ANCHOR:adr-016-decision -->
### Decision

**We chose**: A docked panel's rule row stays on the page as the edge the sheet stands under, and only the rows below it are raised, blank rows included. A panel too short for a rule is raised from its first row. The command menu's confirm line, when it is drawn alone with no menu above it, stays on the page with page inks, because it is a one-line question and not a sheet. The raised detail column is the detail's text rectangle plus one column on its left, out to the body's right edge, from the body's first row to its last, where the extra column keeps the text off the fill's edge and the full height reads as one sheet beside the list. The dock's rule row stays on the page and the rows under it are raised, the same rule as a docked panel. The open detail page takes the whole body, so it stays on the page with page inks: nothing stands beside it, and a raised sheet there would only tint the screen. Two helpers carry the paint. `Look::surface_style(surface)` in `src/style/look.rs` returns the fill style of a surface, or an empty style where the look draws no surface, so the style module stays the one place that writes `Style::new()` and `.bg(`. `panel::raise(frame, rect, rule_rows, look)` in `src/components/panel.rs` paints a panel's rows under its rule with that style and returns the rows' rectangle and the raised look, so every panel raises the same way.

**How it works**: each panel names the rule rows it draws and hands its rectangle to `panel::raise`, then draws its own rows and its rule with the look the helper returns. `pane_frame` takes the detail's text rectangle, adds the one column on the left and runs the fill out to the body's right edge from the body's first row to its last, and it raises the dock's rows below the dock's rule on the same terms as a panel. The lone confirm line draws with page inks, and the open detail page draws with no fill at all. `tests/panes/dl_06.rs` and `tests/panes/dl_07.rs` hold the raised rows, the rule left on the page and the empty paint where the look draws no surface.
<!-- /ANCHOR:adr-016-decision -->

---

<!-- ANCHOR:adr-016-alternatives -->
### Alternatives Considered

| Option | Pros | Cons | Score |
|--------|------|------|-------|
| **Rule on the page, rows raised, full-height detail, two paint helpers** | A panel keeps the edge that shows where it starts, the detail reads as one sheet, and one helper keeps every panel's paint the same | Each panel names its rule rows and each caller names its rectangles | 9/10 |
| Raise the rule row with the panel | One rectangle to paint | The panel loses the edge that shows where it starts | 3/10 |
| Raise the confirm line alone | The line reads as a surface | A one-row fill reads as a stray band, not a sheet | 3/10 |
| Raise only the detail's text rectangle | The fill hugs the text | The text would touch the fill's left edge, and the rows above and below the text would stay on the page, so the column would not read as one sheet | 4/10 |
| Raise the open detail page | The page gains a fill | A fill under the whole body adds no depth | 2/10 |
| Let each component build its own fill style | Each component paints as it likes | The architecture test keeps `Style::new(` and `.bg(` out of components, and one helper keeps every panel's paint the same | 3/10 |

**Why this one**: the rule stays the edge the sheet stands under, the full height makes the detail read as one surface beside the list, and the two helpers keep the style module the only place that writes a fill.
<!-- /ANCHOR:adr-016-alternatives -->

---

<!-- ANCHOR:adr-016-consequences -->
### Consequences

**What improves**:
- A panel reads as a sheet standing under its rule, and the detail reads as one surface beside the list.
- The style module stays the one place that writes `Style::new()` and `.bg(`.
- Where the look draws no surface the paint is empty and the frame is as before, so the three old golden files are unchanged and the tier golden shows the raised rows.

**What it costs**:
- Each panel names the rule rows it draws, so that count has to follow the panel's own height.

**Risks**:

| Risk | Impact | Mitigation |
|------|--------|------------|
| A panel's rule-row count drifts from the rule it draws | L | The count is clamped to the panel's height, so a count past the panel raises no row and the rule still draws |
<!-- /ANCHOR:adr-016-consequences -->

---

<!-- ANCHOR:adr-016-five-checks -->
### Five Checks Evaluation

| # | Check | Result | Evidence |
|---|-------|--------|----------|
| 1 | **Necessary?** | PASS | DL-06 and DL-07 of `spec.md` section 3 name the raised rows, and sections 8.1 and 8.2 of the design name the rectangles |
| 2 | **Beyond Local Maxima?** | PASS | The five other options above were weighed |
| 3 | **Sufficient?** | PASS | Each of the five open choices is settled, and a panel and the detail column raise the same way |
| 4 | **Fits Goal?** | PASS | Stage 4 of `spec.md` and REQ-009 |
| 5 | **Open Horizons?** | PASS | Where the look draws no surface the paint is empty, so mono, `--ascii` and 16 colours keep today's frames |

**Checks Summary**: 5/5 PASS
<!-- /ANCHOR:adr-016-five-checks -->

---

<!-- ANCHOR:adr-016-impl -->
### Implementation

**What changes**, all under `.skilled/crates/bots-tui/`:
- `src/style/look.rs`: `Look::surface_style`, the one place that builds a fill style.
- `src/components/panel.rs`: `panel::raise`, which paints a panel's rows under its rule and returns the rows' rectangle and the raised look.
- `src/components/overlay_panel.rs`, `src/components/palette_panel.rs`, `src/components/help_panel.rs`, `src/components/theme_list.rs`: each raises its rows through the helper.
- `src/components/pane_frame.rs`: the raised detail column and the dock, and the open detail page left on the page.
- `src/screens/activity.rs`, `src/screens/inbox.rs`, `src/screens/routines.rs`: each names the detail rectangle and the dock rule row it raises.
- `tests/panes/dl_06.rs` and `tests/panes/dl_07.rs`: the raised rows, the rule left on the page and the empty paint where the look draws no surface.

**How to roll back**: remove `Look::surface_style` and `panel::raise`, then return each panel and the pane frame to the page's look. The three old golden files stay as they are either way, so a revert reads no surface and edits no frame.
<!-- /ANCHOR:adr-016-impl -->
<!-- /ANCHOR:adr-016 -->

---

<!-- ANCHOR:adr-017 -->
## ADR-017: The band, the chips and the ask find their rows by the fill a line stands on

### Metadata

| Field | Value |
|-------|-------|
| **Status** | Accepted at build time, under Q116 |
| **Date** | 2026-12-04 |
| **Deciders** | The unit orchestrator at build time, after the operator approved the design as it stands and ratified its Q110 choices (Q116) |

---

<!-- ANCHOR:adr-017-context -->
### Context

The selection band, the state chips and the filled ask each left choices open at build time. The pane frame holds only lines, with no row rectangles of its own, so it could not know which row is selected and which lines are the ask. The list's focus mark is hidden while a panel holds the keys, and the band must go with it while the row keeps its weight. The ask must fill only in the raised column, never in the dock and never on the open detail page. The chips must not reach the parts that share `state_color`.

### Constraints

- P5 of the design: a fill is not a box, and no new rule is drawn.
- P13 of the design: mono, 16 colours and `--ascii` draw today's frame cell for cell.
- REQ-009: each code row carries its passing `dl_NN_` test.
- The architecture test of the crate keeps `Style::new(` and `.bg(` in the style module.
<!-- /ANCHOR:adr-017-context -->

---

<!-- ANCHOR:adr-017-decision -->
### Decision

**We chose**: A builder draws a row or an ask with a look scoped to its surface, `look.on(Surface::Selection)` for a selected row and `look.asking()` for an open ask, so its inks are the ones chosen against the fill. The painter then asks `Look::stands_on(line, surface)` whether a line's own style or one of its spans carries that surface's fill, and paints the whole row: the band across the list's or the panel's width through `pane_frame::band`, the ask across the raised rectangle less one column on each side. A look that draws no surface carries no fill, so mono, ASCII and 16 colours paint nothing. A new `row_band` role carries the selected weight through the selection surface, and `row_selected` stays the plain bold the panels, the detail and the empty states use. `Look::held()` gives a look whose selection draws no fill, and the three list screens build the row with it while a panel holds the keys, so the band goes with the hidden mark and the row keeps its bold. The command menu's armed entry is banded, and an empty filter arms the top entry, as the existing key tests pin, so the menu opens with its top entry banded while a filter that matches nothing arms none and draws no band. `Look::asking()` returns the ask surface only where the look stands on the raised surface, so the detail column fills its ask while the dock, the open detail page and a closed item draw it as before. `state_chip` in `src/components/status_mark.rs` draws the needs-you and the failed chips for the Activity and Inbox list rows alone, and `state_color` is unchanged, so the detail header, the dock, the sidebar, chat, the routine rows and the status line keep the bare glyph. A chip names its own background, so it keeps its pair on the band and in a raised sheet.

**How it works**: each row builder patches its selected weight through `row_band` under the selection surface and its other inks through the pair chosen against that fill, so a selected row's spans carry the fill the band looks for. `pane_frame::band` walks a pane's lines before the paragraph draws and paints the whole width of every row whose line stands on the selection fill, so a wrapped row bands on both its lines. The detail column paints its ask across the raised rectangle less one column on each side, which keeps the ask clear of a band that ends at the column's edge. `Look::held` sets one flag on the look, and `Look::fill` returns no colour for the selection surface while the flag is set, so the band's paint and its test both come out empty. The three list screens take the flag from the same held condition that hides the focus mark. The palette arms its top entry on an empty filter, so the band follows the arm the key tests already read. `tests/panes/dl_08.rs`, `dl_09.rs` and `dl_10.rs` hold the band edge to edge on a selected row, the chips on the band and the ask's fill in the raised column.
<!-- /ANCHOR:adr-017-decision -->

---

<!-- ANCHOR:adr-017-alternatives -->
### Alternatives Considered

| Option | Pros | Cons | Score |
|--------|------|------|-------|
| **The fill a line stands on, a band role, a held look and a chip of their own** | The band follows the row the list already built, the ask fills its column alone and the chips stay on the list rows | Each builder names its surface, and the pane walks its lines once more before it draws | 9/10 |
| Give `Body` a row range for the band | The frame would know the selected row without reading a line | About twenty constructors to change, and the line already says what it stands on | 3/10 |
| Give `row_selected` the fill | One role carries the band | It would band every part that uses it as bold, the panels, the detail and the empty states among them | 3/10 |
| Pass a selected flag of none while a panel is open | No new role and no new look | The row would lose its bold and the old golden frames would change | 2/10 |
| Return the chip from `state_color` | No second function to call | The chip would reach the detail header, the sidebar and chat | 2/10 |

**Why this one**: the line already carries the fill a row stands on, so the frame reads the row it has instead of being told about it, and every fill stays in the style module.
<!-- /ANCHOR:adr-017-alternatives -->

---

<!-- ANCHOR:adr-017-consequences -->
### Consequences

**What improves**:
- The band, the chips and the ask follow the row and the column they belong to, read off the fill the drawn line already carries.
- Where the look draws no surface no line stands on any fill, so the three old golden files are unchanged and the tier golden shows the band, the chips and the ask.

**What it costs**:
- One selection move repaints two full rows, the row that lost the band and the row that took it.

**Risks**:

| Risk | Impact | Mitigation |
|------|--------|------------|
| A row builder draws without the selection surface | L | The look falls back to the page's inks, so no line stands on a fill, the band draws nothing and the frame is as before |
<!-- /ANCHOR:adr-017-consequences -->

---

<!-- ANCHOR:adr-017-five-checks -->
### Five Checks Evaluation

| # | Check | Result | Evidence |
|---|-------|--------|----------|
| 1 | **Necessary?** | PASS | DL-08, DL-09 and DL-10 of `spec.md` section 3 name the band, the chips and the filled ask, and sections 8.3, 8.4 and 9 of the design name the rows |
| 2 | **Beyond Local Maxima?** | PASS | The four other options above were weighed |
| 3 | **Sufficient?** | PASS | Each of the three open choices is settled, and a band, a chip and an ask each have one rule to follow |
| 4 | **Fits Goal?** | PASS | Stage 4 of `spec.md` and REQ-009 |
| 5 | **Open Horizons?** | PASS | A look that draws no surface carries no fill, so mono, `--ascii` and 16 colours keep today's frames |

**Checks Summary**: 5/5 PASS
<!-- /ANCHOR:adr-017-five-checks -->

---

<!-- ANCHOR:adr-017-impl -->
### Implementation

**What changes**, all under `.skilled/crates/bots-tui/`:
- `src/style/look.rs`: `Look::held`, `Look::asking` and `Look::stands_on`, and the held flag that empties a selection's fill.
- `src/style/sheet.rs`: the `row_band` role, bold with no ink of its own, and `row_selected` left as plain bold.
- `src/components/pane_frame.rs`: `pane_frame::band`, and the ask's paint across the raised rectangle less one column on each side.
- `src/components/status_mark.rs`: `state_chip`, with `state_color` unchanged.
- `src/components/activity_row.rs`, `inbox_row.rs`, `routine_row.rs`, `picker_row.rs`, `palette_panel.rs`, `sidebar.rs` and `detail_block.rs`: each builds its row or its ask with the look scoped to its surface.
- `src/screens/mod.rs` and the screens `src/screens/activity.rs`, `inbox.rs` and `routines.rs`: the held look while a panel holds the keys.
- `tests/panes/dl_08.rs`, `dl_09.rs` and `dl_10.rs`: the band edge to edge on a selected row, the chips and the ask's fill in the raised column.

**How to roll back**: remove `Look::stands_on`, `Look::held`, `Look::asking` and `pane_frame::band`, then return each row builder and the ask to the page's look. The three old golden files stay as they are either way, so a revert reads no fill and edits no frame, and the tier golden returns to the raised rows alone.
<!-- /ANCHOR:adr-017-impl -->
<!-- /ANCHOR:adr-017 -->

---

<!-- ANCHOR:adr-018 -->
## ADR-018: OSC 8 links are written by one pass over the drawn cells

### Metadata

| Field | Value |
|-------|-------|
| **Status** | Accepted at build time, under Q116 |
| **Date** | 2026-12-05 |
| **Deciders** | The unit orchestrator at build time |

---

<!-- ANCHOR:adr-018-context -->
### Context

Section 10 of the design wraps an `http` or `https` link in an OSC 8 pair, in a reply and in the detail page, and DL-11 names the row. A span drops control characters, so the pair cannot ride inside the line a component builds. The import table lets `components` name no `lib`, so the terminal's `TERM_PROGRAM` allow-list cannot be read where the link is drawn, and each drawing component would otherwise carry the same bit and its own cell arithmetic.

### Constraints

- The import table of the architecture test: a file under `src/components/` or `src/screens/` may not name `lib`.
- P13 of the design: mono, 16 colours and `--ascii` draw today's frame cell for cell.
- REQ-009: each code row carries its passing `dl_NN_` test.
<!-- /ANCHOR:adr-018-context -->

---

<!-- ANCHOR:adr-018-decision -->
### Decision

**We chose**: The allow-list is read once in `lib.rs`, by `link_terminal` and `Args::with_env_links`, and its answer is copied into `Options.links` and `Theme.links`, so it rides in the look as one bit. `Look::linked` sets the bit and `Look::links` answers false under mono and under `--ascii`, where no link is written. A pure finder, `text::web_links`, returns the `http` and `https` links in one row of text as char ranges. `pane_frame::link_cells` then makes one pass over the drawn cells, after the paragraph is drawn: it reads each drawn row of the chat list, a detail page, the detail column and the dock, and writes the opening sequence into the link's first cell and the closing one into its last, each with `CellDiffOption::ForcedWidth(1)`, so no cell's visible text, colour or weight changes and the diff never skips the next cell.

**How it works**: `text::web_links` reads the scheme without regard to case, stops a link at any control, space or non-ASCII character and drops the trailing sentence punctuation, so the drawn text keeps its full stop while the target does not. `link_cells` builds each drawn row's text from the buffer, one char per cell, so a link's char range is the run of cells it covers, and a run of one char carries both sequences in that one cell. `pane_frame::band`, `sheet_rows` and the paragraph paint every row before the pass runs, so a link on a fill keeps the fill. The pass runs for the chat list and the two page kinds alone, so a list of rows never links.

**Deviation from the design's file list**: `turn.rs` and `detail_block.rs` are not changed, because the pass reads what they drew.
<!-- /ANCHOR:adr-018-decision -->

---

<!-- ANCHOR:adr-018-alternatives -->
### Alternatives Considered

| Option | Pros | Cons | Score |
|--------|------|------|-------|
| **One pass over the drawn cells** | Every drawing component keeps the line it built, and the bit and the cell arithmetic live in one place | The pass reads each drawn row's text back out of the buffer | 9/10 |
| Each component writes its own link cells | No pass after the draw | Every drawing component would need the bit and the cell math | 3/10 |
| A link field on `Body` | The frame would be told where the links are | About twenty constructors change | 3/10 |
| Wrap the pair inside the spans | No pass, and no read back | Impossible, because a span drops control characters | 1/10 |

**Why this one**: the pair has to reach the terminal after the paragraph has laid out its cells, so the pass is the one place it can be written without a component knowing the bit or the cell arithmetic, and the design's file list narrows to the files the pass itself reads.
<!-- /ANCHOR:adr-018-alternatives -->

---

<!-- ANCHOR:adr-018-consequences -->
### Consequences

**What improves**:
- A web link in a reply or a detail page carries its target to the terminal, and no drawing component knows the terminal reads links.
- A terminal the allow-list does not hold, a mono frame and an ASCII frame each write no pair, so the frame is as before.

**What it costs**:
- The pass reads each drawn row back out of the buffer, one char per cell.
- A link the column cuts with an ellipsis or wraps onto a second row carries only the part drawn on each row as its target.
- A list of rows never links, so a URL a row shows stays plain text.
- The full-screen transcript viewer draws no link, because it draws its lines through its own paragraph and not through the pane.

**Amended 2026-12-05 by `4a6e2dd831f`**: each link cell still holds its whole pair in the buffer, and the terminal's backend, `pane_frame::LinkRuns`, joins each run of same-target cells of one draw into one pair. A 120x40 frame of 100-char links now writes 8856 bytes against 4296 plain, where the per-cell pairs wrote 460296, and a partial redraw still closes every link it opens.

**Risks**:

| Risk | Impact | Mitigation |
|------|--------|------------|
| A row holding a wide glyph or an empty cell shifts a link's cells | L | The pass reads one char per cell, so a wide glyph or an empty cell reads as one space and no column after it moves |
| A terminal the allow-list holds does not read the pair | L | A terminal that does not know the pair ignores both sequences, so the link text draws as plain text |
<!-- /ANCHOR:adr-018-consequences -->

---

<!-- ANCHOR:adr-018-five-checks -->
### Five Checks Evaluation

| # | Check | Result | Evidence |
|---|-------|--------|----------|
| 1 | **Necessary?** | PASS | DL-11 of `spec.md` section 3 names the OSC 8 links, and section 10 of the design names what a link wraps |
| 2 | **Beyond Local Maxima?** | PASS | The three other options above were weighed |
| 3 | **Sufficient?** | PASS | A link in a reply and in a detail page is written, and another scheme, mono and `--ascii` write none |
| 4 | **Fits Goal?** | PASS | Stage 4 of `spec.md` and REQ-009 |
| 5 | **Open Horizons?** | PASS | A terminal the allow-list does not hold keeps its plain text, and one that reads the pair gets the link |

**Checks Summary**: 5/5 PASS
<!-- /ANCHOR:adr-018-five-checks -->

---

<!-- ANCHOR:adr-018-impl -->
### Implementation

**What changes**, all under `.skilled/crates/bots-tui/`:
- `src/lib.rs`: `link_terminal` and `Args::with_env_links`, which read `TERM_PROGRAM` against `Orca`, `iTerm.app`, `WezTerm` and `ghostty`.
- `src/style/mod.rs`: `Options.links` and `Theme.links`, and `.linked` on the look the theme builds.
- `src/style/look.rs`: the `links` bit, `Look::linked` and `Look::links`, which answers false under mono and `--ascii`.
- `src/text/mod.rs`: `web_links` and the scheme reader behind it.
- `src/components/pane_frame.rs`: `link_cells`, and its call sites after the paragraph draws.
- `tests/panes/dl_11.rs`: the pair an `http` url carries, and no pair for another scheme, mono or `--ascii`.

**How to roll back**: remove `link_cells` and its call sites, then return the look to a bit that is never set. A frame drawn with no pair is the frame the three old golden files already pin, so a revert edits no golden file.
<!-- /ANCHOR:adr-018-impl -->
<!-- /ANCHOR:adr-018 -->

---

<!-- ANCHOR:adr-019 -->
## ADR-019: The sweep's "matches the pinned frame" point is held by what already pins it

### Metadata

| Field | Value |
|-------|-------|
| **Status** | Accepted at build time, under Q116 |
| **Date** | 2026-12-05 |
| **Deciders** | The unit orchestrator at build time |

---

<!-- ANCHOR:adr-019-context -->
### Context

The surface sweep was asked to assert that a frame drawn with the surfaces off equals the pinned frame, so a fill could be shown to move no glyph. The only pins at 256 colours and truecolor are `tests/golden/tiers.txt`, and each fill row rewrites that file by design. It pins the filled frame, not a surface-free one, and no file pins a truecolor frame with the surfaces off. The sweep holds a second point too: a glyph on the page may not carry an ink only the surface pairs hold.

### Constraints

- AC-009: the surface sweep is part of what a passing code row needs.
- P13 of the design: mono, 16 colours and `--ascii` keep today's frames.
- Each fill row rewrites `tests/golden/tiers.txt` by design, so that file always pins the filled frame.
<!-- /ANCHOR:adr-019-context -->

---

<!-- ANCHOR:adr-019-decision -->
### Decision

**We chose**: The point is held by what already pins it, and the sweep gains the pair-only ink check in its place. The three 16-colour, mono and ASCII golden files `tests/golden/lists.txt`, `tests/golden/panels.txt` and `tests/golden/chat.txt` pin today's surface-free frames and are unchanged across the whole build, since `git diff 8fdc8cea78c..HEAD` on them prints nothing. The sweep's symbol leg asserts that every glyph of each filled frame equals the surfaces-off draw of the same state. `tiers.txt` pins every filled frame, so a change to one shows in review. No surfaces-off draw is compared to a truecolor pin, because none exists. Since the build review, the surfaces-off draw is compared glyph for glyph with the 16-colour draw of the same state, the frame the three old golden files pin, with a tile edge that holds band air where the 16-colour tile holds a bracket the one allowed difference, and a glyph on a fill must draw an ink a surface chose or an art ink. The second point is built: the sweep now fails when a glyph on the page carries an ink only the surface pairs hold.

**How it works**: `dl_sweep_every_recorded_state_keeps_its_cells` reads every state the three old golden files record and draws it under four option sets: a truecolor dark page, a truecolor light page, the fixed 256-colour table and a mid-grey page the contrast guard refuses, whose draw carries no surface at all and so gives the surfaces-off frame. `check_frame` compares every cell's symbol against that frame, and it fails a glyph drawn on the page in a pair ink, which `pair_only_inks` collects from the sheet's own surface pairs at the tier. Comparing the refused-page draw to `tiers.txt` would fail on every fill and prove nothing, so the sweep compares against the draw rather than against a file.
<!-- /ANCHOR:adr-019-decision -->

---

<!-- ANCHOR:adr-019-alternatives -->
### Alternatives Considered

| Option | Pros | Cons | Score |
|--------|------|------|-------|
| **The existing pins, with the pair-only ink check added** | Nothing new to pin, and every glyph of a filled frame is still read against the surfaces-off draw | The sweep holds no single assertion that a surfaces-off draw equals a pin | 8/10 |
| A new golden file for a truecolor surfaces-off frame | One file that holds the assertion directly | A pin to keep fresh for a draw no fill row touches, and the same frame the refused page already gives the sweep | 4/10 |
| Compare the surfaces-off draw to `tiers.txt` | No new file | It would fail on every fill and prove nothing, because that file pins the filled frame | 1/10 |
| Drop the point | No work | Nothing would check the glyphs a fill sits under | 2/10 |

**Why this one**: the three old golden files already pin a surface-free frame of every state, so a fill row that moved a glyph would fail them as well as the sweep, and the second point costs one comparison the sweep already has the cells for.
<!-- /ANCHOR:adr-019-alternatives -->

---

<!-- ANCHOR:adr-019-consequences -->
### Consequences

**What improves**:
- Every glyph of each filled frame is read against the surfaces-off draw of the same state, under four option sets.
- The three old golden files hold the surface-free frames of the whole build, and none of them moved in it.
- A page glyph in a pair ink fails the sweep, so a pair ink cannot reach the page unread.

**What it costs**:
- The sweep holds no assertion that compares a surfaces-off draw against a pinned frame at truecolor.
- Each state is drawn once per option set, so the sweep draws four frames where a pin check would have read one.

**Risks**:

| Risk | Impact | Mitigation |
|------|--------|------------|
| A fill row changes a glyph and rewrites `tiers.txt` with it | L | The sweep compares the same state's glyphs against the surfaces-off draw, which no fill row touches |
<!-- /ANCHOR:adr-019-consequences -->

---

<!-- ANCHOR:adr-019-five-checks -->
### Five Checks Evaluation

| # | Check | Result | Evidence |
|---|-------|--------|----------|
| 1 | **Necessary?** | PASS | AC-009 names the surface sweep, and the build's two points each need a check |
| 2 | **Beyond Local Maxima?** | PASS | The three other options above were weighed |
| 3 | **Sufficient?** | PASS | Both points are held, one by the existing pins and the symbol leg, one by the pair-only ink check |
| 4 | **Fits Goal?** | PASS | Stage 4 of `spec.md` and REQ-009 |
| 5 | **Open Horizons?** | PASS | A truecolor surfaces-off pin can be added when one is worth keeping |

**Checks Summary**: 5/5 PASS
<!-- /ANCHOR:adr-019-five-checks -->

---

<!-- ANCHOR:adr-019-impl -->
### Implementation

**What changes**, all under `.skilled/crates/bots-tui/`:
- `tests/golden.rs`: `dl_sweep_every_recorded_state_keeps_its_cells`, with `option_sets`, `drawn_frame`, `check_frame` and `pair_only_inks`.
- `tests/golden/lists.txt`, `tests/golden/panels.txt` and `tests/golden/chat.txt`: nothing, since each is unchanged across the build.
- `tests/golden/tiers.txt`: every filled frame at 256 colours and truecolor, rewritten by each fill row.

**How to roll back**: delete the sweep test and its four helpers. The golden files stay as they are either way, so a revert of this point edits no pin.
<!-- /ANCHOR:adr-019-impl -->
<!-- /ANCHOR:adr-019 -->

---

<!-- ANCHOR:adr-020 -->
## ADR-020: Keys typed in the start-up read window are dropped, and a silent start costs its window

### Metadata

| Field | Value |
|-------|-------|
| **Status** | Accepted at the build review's fix round |
| **Date** | 2026-12-05 |
| **Deciders** | The unit orchestrator, on the build review's finding that the drop and the silent-start cost were open against the swallow rule's own doc |

---

<!-- ANCHOR:adr-020-context -->
### Context

The start-up background query reads the terminal's answers for up to 200 ms before the key loop runs. Bytes in that window that are no reply are dropped, so a key the operator types in the first 200 ms, or one that shares a read with the device attributes reply, never reaches the screen. The swallow rule's doc said a key the operator typed must never be lost, which the window contradicts. A terminal that never answers also costs its start more than the window: ready measured 461 ms against 156 ms with `BOTS_NO_BG_QUERY=1`, 305 ms over where the bar allows 257 ms.

### Constraints

- DL-02 of the approved design: bytes in the window that are not a reply are dropped.
- Q116: the up to 200 ms later first frame on a terminal that never answers is accepted and measured with the 019 harness.
<!-- /ANCHOR:adr-020-context -->

---

<!-- ANCHOR:adr-020-decision -->
### Decision

**We chose**: Accept both, bounded to the start window. The drop stays deliberate, because a start that acted on a key read in the window could take a key the operator meant for the screen as part of a reply, or the other way round. The swallow rule's doc now says it covers keys once the key loop runs and that a key typed inside the read window is dropped by the read. The silent-start cost is recorded with its numbers.

**How it works**: `query_background` in `src/terminal.rs` drops what is no reply, and the `Swallow` doc in `src/event.rs` names the window as outside its promise.
<!-- /ANCHOR:adr-020-decision -->

---

<!-- ANCHOR:adr-020-alternatives -->
### Alternatives Considered

| Option | Pros | Cons | Score |
|--------|------|------|-------|
| **Accept, bounded to the window** | No new code path at start, and the doc no longer promises more than the code does | A key typed in the first 200 ms is lost, and a silent start is 305 ms later | 7/10 |
| Replay the window's non-reply bytes as keys | No key lost | A cut reply would reach the screen as a tab pick and a menu, the failure the rule exists to stop | 3/10 |
| Start the read workers before the query | Takes the 305 ms back on a silent terminal | A start-order change across `lib.rs` and `event.rs`, for the operator's call | 5/10 |

**Why this one**: the drop is what DL-02 approved, and the lever for the silent start is a start-order change the operator has not asked for.
<!-- /ANCHOR:adr-020-alternatives -->

---

<!-- ANCHOR:adr-020-consequences -->
### Consequences

**What improves**:
- The swallow rule's doc matches what the start does.

**What it costs**:
- A key typed in the start-up window is lost. A terminal that never answers shows its first frame about 305 ms later than with the query off.

**Risks**:

| Risk | Impact | Mitigation |
|------|--------|------------|
| An operator types at once on a silent terminal | L | `BOTS_NO_BG_QUERY=1` and `--theme` skip the query, and an answering terminal ends the window at its reply |
<!-- /ANCHOR:adr-020-consequences -->

---

<!-- ANCHOR:adr-020-five-checks -->
### Five Checks Evaluation

| # | Check | Result | Evidence |
|---|-------|--------|----------|
| 1 | **Necessary?** | PASS | The doc promised what the code does not do |
| 2 | **Beyond Local Maxima?** | PASS | Three options were weighed |
| 3 | **Sufficient?** | PASS | The doc and the record now match the code |
| 4 | **Fits Goal?** | PASS | DL-02 and Q116 |
| 5 | **Open Horizons?** | PASS | Starting the read workers first stays open for the operator |

**Checks Summary**: 5/5 PASS
<!-- /ANCHOR:adr-020-five-checks -->

---

<!-- ANCHOR:adr-020-impl -->
### Implementation

**What changes**:
- `.skilled/crates/bots-tui/src/event.rs`: the `Swallow` doc.

**How to roll back**: restore the doc sentence. No behaviour changes.
<!-- /ANCHOR:adr-020-impl -->
<!-- /ANCHOR:adr-020 -->

---

<!-- ANCHOR:operator-decisions -->
## Operator Decisions

| ID | Decided | Why | Supersedes | Carried by |
|----|---------|-----|------------|------------|
| Q108 | A new child `020-terminal-ux-build/011-desktop-grade-look` researches how to make the terminal app look like a dedicated desktop app, like the context repos and Warp, while it stays a terminal app, then writes a design for the operator to approve and builds it. The research is 12 DeepSeek flash max iterations through `cli-pi`, then a Fable 5.2 medium synthesis peer-reviewed by Opus medium. The build joins the crate order after 020.010 cut 2. | The operator asked on 2026-12-03 at about 20:55 and chose the three recommended answers the coordinator offered. The epic decision record holds the full row. | None | `spec.md`, REQ-001 to REQ-004, the 020 parent's phase map and PD-1 |
| Q110 | The epic's overnight order: autonomous work until 07:00 on 2026-12-04, with every open choice taken on its sound option, recorded as an ADR and saved for the operator. | The operator is asleep and ordered the night's work to continue. The epic decision record holds the full row. | None | ADR-002 to ADR-014 |
| Q136 | 020.011's AC-011 real-window check closes as Waived: ADR-007 is confirmed, because agents may not drive the operator's own terminal windows. The check stays as a step the operator runs when opening the app. | The build review found ADR-007 still awaiting confirmation. Asked, the operator chose "Confirm the waiver (Recommended)" on 2026-12-05. The epic decision record holds the full row. | AC-011 back to Pending until the operator runs it | ADR-007, AC-011 |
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
