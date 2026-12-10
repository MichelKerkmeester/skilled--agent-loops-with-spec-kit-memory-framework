---
title: "Feature Specification: Phase 2: Terminal app and UX follow-up research"
description: "Five Opus medium research iterations on the bots terminal app and its general UI and UX: navigation, chat, the answer flow, layout robustness and feedback states."
trigger_phrases:
  - "tui ux followup"
  - "bots terminal app ux research"
importance_tier: "normal"
contextType: "research"
---
<!-- SPECKIT_TEMPLATE_SOURCE: spec-core | v2.4 -->
# Feature Specification: Phase 2: Terminal app and UX follow-up research

<!-- SPECKIT_LEVEL: 1 -->
---

<!-- ANCHOR:metadata -->
## 1. METADATA

| Field | Value |
|-------|-------|
| **Level** | 1 |
| **Priority** | P2 |
| **Status** | Complete |
| **Created** | 2026-12-10 |
| **Branch** | `worktrees/671-bots-refinement-research` |
| **Parent Spec** | ../spec.md |
| **Phase** | 2 of 2 |
| **Predecessor** | 001-opus-followup |
| **Successor** | None |
| **Handoff Criteria** | `research/research.md` ranks terminal app and UX findings through the five-part bar and the packet passes strict validation |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:phase-context -->
## Phase Context

This is **Phase 2** of the bots refinement research. The parent's 30 iterations and phase 1's five touched the terminal app only where a runtime seam crossed it. This phase gives the screen and its user experience its own five iterations.

**Scope Boundary**: read-only research over `.skilled/skills/system-skilled-bots/runtime/bots-tui/`, its design mockups and the CLI output it draws. No code changes.

**Dependencies**:
- The parent synthesis `../research/research.md` and phase 1's `../001-opus-followup/research/research.md`, read as prior state.
- The `claude` binary running `claude-opus-5-5` at medium effort.

**Deliverables**:
- `research/research.md` in this child, with ranked recommendations and observations on the terminal app.
<!-- /ANCHOR:phase-context -->

---

<!-- ANCHOR:problem -->
## 2. PROBLEM & PURPOSE

### Problem Statement
The earlier runs found screen defects only as side effects of runtime questions: R1 (resend of a queued line), R7 (Esc drops a typed answer), R12 and R13. Navigation, layout robustness, feedback states and first-run experience were never read as a whole, so their gaps are unknown.

### Purpose
A ranked list of terminal app and UX changes, each with a concrete failure, `path:line` evidence and the smallest fix, or a finding that an area holds.

<!-- BEGIN GENERATED: deep-research/spec-findings -->
Source of truth: `research/research.md`. Five iterations, stop reason maxIterationsReached, 5 of 5 questions answered.

- R20: after a send fails while another conversation is shown, its notice row offers `Enter sends it again` and sends that conversation's own draft. Offer the resend key only on the failed send's conversation.
- R21: a typed answer refused after the panel closed is lost. Save it to the answer drafts on a refusal with no open panel, alongside R7.
- R22: three needs-you predicates disagree on an answer in flight. Have `is_open` and `open_count` call `waiting`; this replaces R12's fix.
- R23: the transcript marker says `PgUp` while the composer is focused, where PgUp is dead. Add typing-mode PgUp and PgDn rows.
- R24: the tab strip says `read 0s ago` above a failed tab. Date the label from the visible tab's own read.
- R25: a line refused while another bot is shown leaves no copy. Name the bot and the line's first words in the refusal line.
- R26: Alt+T is dead on Inbox. Add one Inbox row.
- Prior R1 and R13 stand; R7 gains R21; R12's fix is widened by R22. Resize, wide characters, empty states and first-run wording hold.
<!-- END GENERATED: deep-research/spec-findings -->
<!-- /ANCHOR:problem -->

<!-- ANCHOR:measured-behavior -->
### Measured Behavior
```text
N/A: research only. No command runs the screen in this phase; the research reads code, golden frames and mockups.
```
<!-- /ANCHOR:measured-behavior -->

---

<!-- ANCHOR:scope -->
## 3. SCOPE

### In Scope
- Read navigation, key maps, the help panel and the palette for discoverability and conflicts.
- Read the chat view, the composer and the inbox answer flow for lost input, unclear states and wording.
- Read layout under narrow and short terminals, resize, no-colour and wide characters.
- Read loading, empty, error and first-run states for feedback the user can act on.

### Out of Scope
- Changing screen code - this packet only researches.
- Runtime and command findings the earlier runs already ranked - they are only challenged where the screen side changes them.

### Files to Change

| File Path | Change Type | Description |
|-----------|-------------|-------------|
| `002-tui-ux-followup/research/` | Create | The five-iteration run and its synthesis |
| `../spec.md` | Modify | Phase map row for this child |
<!-- /ANCHOR:scope -->

---

<!-- ANCHOR:requirements -->
## 4. REQUIREMENTS

REQ ids run in one sequence across the P0 and P1 tables. A new requirement takes the highest REQ id plus one. validate.sh does not link ids between files.

### P0 - Blockers (MUST complete)

| ID | Requirement | Acceptance Criteria |
|----|-------------|---------------------|
| REQ-001 | Run five iterations through `/deep:research` on `cli-claude-code` with `claude-opus-5-5` at medium effort | `ls research/iterations/iteration-*.md \| wc -l` prints 5 |

### P1 - Required (complete OR user-approved deferral)

| ID | Requirement | Acceptance Criteria |
|----|-------------|---------------------|
| REQ-002 | Give every recommendation the five-part bar with `path:line` evidence | Each recommendation in `research/research.md` names its failure, evidence, missed guard, smallest change and history check |
<!-- /ANCHOR:requirements -->

---

<!-- ANCHOR:success-criteria -->
## 5. SUCCESS CRITERIA

- **SC-001**: `validate.sh <this folder> --strict` prints `RESULT: PASSED`.
- **SC-002**: Each of the five focus areas ends with ranked findings or a stated reason it holds.
<!-- /ANCHOR:success-criteria -->

---

<!-- ANCHOR:risks -->
## 6. RISKS & DEPENDENCIES

| Type | Item | Impact | Mitigation |
|------|------|--------|------------|
| Dependency | The `claude` CLI and its Opus quota | The run cannot start | Stop and report; do not swap the executor |
| Risk | UX taste presented as defect | Med | The five-part bar needs a concrete failure a user hits, not a preference |
<!-- /ANCHOR:risks -->

---

<!-- ANCHOR:questions -->
## 7. OPEN QUESTIONS

- Deep research topic: the bots terminal app and its general UI and UX, covering navigation, the chat screen, the inbox and answer flow, layout robustness, and feedback and first-run states.

### Research Context
Deep research is active for this topic. `research/research.md` in this folder stays the canonical record.
<!-- /ANCHOR:questions -->

---
