---
title: "Implementation Plan: Phase 11: desktop-grade-look"
description: "Four gated stages: a 12-iteration DeepSeek research run through cli-pi, a Fable synthesis with an Opus peer review, an operator-approved visual design and a crate build after 020.010 cut 2."
trigger_phrases:
  - "desktop grade look plan"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: plan-core | v2.4 -->
# Implementation Plan: Phase 11: desktop-grade-look

<!-- SPECKIT_LEVEL: 3 -->

---

<!-- ANCHOR:summary -->
## 1. SUMMARY

### Technical Context

| Aspect | Value |
|--------|-------|
| **Language/Stack** | Rust (the bots-tui crate) and Markdown and JSON (the research and design) |
| **Framework** | ratatui and crossterm, already in `Cargo.toml` |
| **Storage** | None |
| **Testing** | `cargo test --locked` through `suite-lock.sh`, golden frames in `tests/golden/`, and `validate.sh --strict` for this folder |

### Overview

The research run reads our crate, Warp's public docs, the context repos and the best desktop-grade TUIs online, and records cited opportunities. Fable turns them into one ranked table, the design turns the approved part into mockups and build rows, and the build lands them in the crate one row per commit. Each stage has its own gate, and only the build writes a crate file.
<!-- /ANCHOR:summary -->

---

<!-- ANCHOR:quality-gates -->
## 2. QUALITY GATES

### Definition of Ready

- [x] Problem statement clear and scope documented
- [x] Success criteria measurable
- [x] Dependencies identified

### Definition of Done

- [ ] All acceptance criteria met
- [ ] `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh <this folder> --strict` prints `RESULT: PASSED`, and the crate gate is green through `suite-lock.sh` after the last build row
- [ ] Docs updated (spec/plan/tasks)
<!-- /ANCHOR:quality-gates -->

---

<!-- ANCHOR:architecture -->
## 3. ARCHITECTURE

### Pattern

Gated staged delivery.

### Key Components

- **The research run**: `research/`, written only by `/deep:research` and its `pi` lineage.
- **The synthesis**: `research/research.md`, the ranked `DG-` table the design reads.
- **The design**: `design/visual-spec.md`, its mockups and the approval line that opens the build.
- **The crate**: `.skilled/crates/bots-tui/src/style`, `components`, `layout` and `screens`, where 020.010 put the style sheet and the component library the build extends.

### Data Flow

Sources feed the research iterations, the iterations feed the findings registry, the registry feeds the synthesis, the synthesis feeds the design, and the approved design feeds the build rows.
<!-- /ANCHOR:architecture -->

---

<!-- ANCHOR:affected-surfaces -->
## FIX ADDENDUM: AFFECTED SURFACES

N/A. This child is new research, design and build work, not a fix, and the build's surfaces are named row by row in the approved design.
<!-- /ANCHOR:affected-surfaces -->

---

<!-- ANCHOR:phases -->
## 4. IMPLEMENTATION PHASES

Follow the ordered tasks in `tasks.md`. It owns the Setup, Implementation and Verification phase checkboxes and task state.

Setup scaffolds this child, amends the 020 parent and the epic row 20, and runs the research (stage 1). Implementation writes the synthesis and fixes its review (stage 2), the design to the operator's approval (stage 3) and the build after 020.010 cut 2 (stage 4). Verification runs the strict validation, the epic goal counts and the crate gate.

### Stage 4 build order

The build rows are the table of `spec.md` section 3, the one copy. They land one per commit, in this order:

1. DL-01, the surface pairs, their derivation from a reported background and the surface-scoped look. Every later fill row needs it.
2. DL-02, the background query with its late-reply rule and skip switch, so the pairs have a polarity before anything draws on them.
3. DL-12, `--theme`, right after the query, so `--theme light` never draws light page inks under dark surfaces. It waits for TX-17 of 020.005 if that has not merged, and the rest go on.
4. DL-03, synchronized output, which changes no cell.
5. DL-04 and DL-05, the chrome top bar, then its tab cut-out.
6. DL-06 and DL-07, the raised panels, then the raised detail.
7. DL-08, the selection band, then DL-09 the chips and DL-10 the filled ask.
8. DL-15 and DL-16, the Warp rows: the composer as an input editor, then Chat exchanges as blocks. If the operator approves the design without them, both drop.
9. DL-11, links.
10. DL-13, the docs, in PD-1's owner order, then DL-14, the after shots.

Each code row runs its own `ct dl_NN_` test and the crate suite through `suite-lock.sh` before its commit.
<!-- /ANCHOR:phases -->

---

<!-- ANCHOR:testing -->
## 5. TESTING STRATEGY

| Test Type | Scope | Tools |
|-----------|-------|-------|
| Unit | Each build row's drawing, named in the design | `cargo test --locked` through `suite-lock.sh` |
| Integration | Golden frames and the pty tests that read the changed screens | `tests/golden/` with `BOTS_GOLDEN_WRITE=1` per PD-23 |
| Manual | The desktop window and the phone grids | 020.008's capture harness and the Orca mobile app's terminal |
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:dependencies -->
## 6. DEPENDENCIES

| Dependency | Type | Status | Impact if Blocked |
|------------|------|--------|-------------------|
| `pi` with DevPass for `deepseek-v4.1-flash-1017` | External | Green | The research lineage stops, and is re-run on `cli-pi`, then `cli-devin` |
| Fable 5.2 medium and Opus medium | External | Yellow | The synthesis or its review waits |
| 020.010 cut 2 merged | Internal | Red | The build waits; stages 1 to 3 do not |
| The operator's design approval | Internal | Red | The build does not open |
<!-- /ANCHOR:dependencies -->

---

<!-- ANCHOR:rollback -->
## 7. ROLLBACK PLAN

- **Trigger**: a build row breaks a phone grid, mono or the crate gate after merge.
- **Procedure**: revert that row's own commit with `git revert <sha>`. Stages 1 to 3 write only this folder, so reverting their commits removes them whole.
<!-- /ANCHOR:rollback -->

---

<!-- ANCHOR:phase-deps -->
## L2: PHASE DEPENDENCIES

```
Research ──► Synthesis ──► Design (operator approval) ──► Build (after 020.010 cut 2)
```

| Phase | Depends On | Blocks |
|-------|------------|--------|
| Research | The scaffold | Synthesis |
| Synthesis and design | The research run's 12 iterations | Build |
| Build | The approval line Met and 020.010 cut 2 merged | Closure |
<!-- /ANCHOR:phase-deps -->

---

<!-- ANCHOR:dependency-graph -->
## L3: DEPENDENCY GRAPH

```
┌──────────┐     ┌───────────┐     ┌──────────┐     ┌──────────┐
│ Research │────►│ Synthesis │────►│  Design  │────►│  Build   │
│ stage 1  │     │  stage 2  │     │ stage 3  │     │ stage 4  │
└──────────┘     └───────────┘     └────┬─────┘     └────▲─────┘
                                        │                │
                                  operator approval  020.010 cut 2
```

### Dependency Matrix

| Component | Depends On | Produces | Blocks |
|-----------|------------|----------|--------|
| Research | None | `research/` with 12 iterations | Synthesis |
| Synthesis | Research | `research/research.md` | Design |
| Design | Synthesis | `design/visual-spec.md` with its approval line | Build |
| Build | Design, 020.010 cut 2 | The crate rows and their tests | None |
<!-- /ANCHOR:dependency-graph -->

---

<!-- ANCHOR:critical-path -->
## L3: CRITICAL PATH

1. **Research** - about 2 to 3 hours of DeepSeek iterations - CRITICAL
2. **Design to approval** - operator-paced - CRITICAL
3. **Build** - after 020.010 cut 2, one row per commit - CRITICAL

**Total Critical Path**: set by the operator's approval and 020.010 cut 2, not by this child's own work.

**Parallel Opportunities**:
- The research, synthesis and design run beside the crate builds of 020, because they write only this folder.
- The build's doc files run in parallel slots after its code rows, as PD-1 allows.
<!-- /ANCHOR:critical-path -->

---

<!-- ANCHOR:milestones -->
## L3: MILESTONES

| Milestone | Description | Success Criteria | Target |
|-----------|-------------|------------------|--------|
| M1 | Research handed off | `ls research/lineages/pi/iterations/iteration-*.md \| wc -l` prints 12 | Stage 1 |
| M2 | Design approved | `tail -n 1 design/visual-spec.md` prints `\| **Approved** \| Met \|` | Stage 3 |
| M3 | Build merged | No `Unmet` or `Pending` row in `acceptance-criteria.md` and the crate gate green | Stage 4 |
<!-- /ANCHOR:milestones -->

---

## L3: ARCHITECTURE DECISION RECORD

### ADR-001: The research runs as one `pi` lineage

**Status**: Accepted

**Context**: The operator chose 12 DeepSeek flash max iterations with a Fable synthesis (Q108), and the coordinator asked for 019.001's fan-out and lineage pattern with one lineage `pi`.

**Decision**: Run the fan-out runner with the one-lineage matrix and `--only-lineage pi`, so the run writes `research/lineages/pi/` like 019.001, and stop before the workflow's synthesis because Fable writes it.

**Consequences**:
- The run has 019.001's layout, and a dropped lineage re-runs with the same command.
- The runner's one-lineage guard is passed through its rerun flag. Mitigation: `decision-record.md` ADR-001 records it and the report names it.

**Alternatives Rejected**:
- The single-executor workflow: it writes the run at `research/` with no lineage folder, and its synthesis and save phases are the coordinator's here.
