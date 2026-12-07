---
title: "Implementation Plan: Phase 1: references-and-mockups"
description: "Capture Claude Code in a tmux pane, study Warp as patterns, and draw cell-frame mockups in JetBrains Mono Nerd Font with the earlier mockup renderer, for the operator to pick from."
trigger_phrases:
  - "references and mockups plan"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: plan-core | v2.4 -->
# Implementation Plan: Phase 1: references-and-mockups

<!-- SPECKIT_LEVEL: 2 -->

---

<!-- ANCHOR:summary -->
## 1. SUMMARY
<!-- FILL: Fill the stack row and write three sentences: what changes, where, and how you will prove it. GOOD: Change one bash script. Add one `--keep <n>` option. Prove it with an archive count. WEAK: This plan describes the implementation. -->

### Technical Context

| Aspect | Value |
|--------|-------|
| **Language/Stack** | Python 3 with Pillow for frames, tmux for captures |
| **Framework** | None |
| **Storage** | Files under `scratch/` |
| **Testing** | Counts of frames and the operator's pick |

### Overview
Nothing outside this folder changes. Claude Code is captured as cell text from a tmux pane, Warp's clone is read for patterns, and each direction is written as ANSI cell frames that the 009 visual redesign's renderer draws to PNG in JetBrains Mono Nerd Font. The phase ends when the operator picks a direction.
<!-- /ANCHOR:summary -->

---

<!-- ANCHOR:quality-gates -->
## 2. QUALITY GATES
<!-- FILL: Turn each gate into a check a command can answer. Keep the boxes unticked until they pass. GOOD: `ls scripts/rotate-logs.sh` prints the path and `ls logs/archive | wc -l` prints 10 before the task starts. WEAK: The team agrees the plan is ready. -->

### Definition of Ready
- [ ] Problem statement clear and scope documented
- [ ] Success criteria measurable
- [ ] Dependencies identified

### Definition of Done
- [ ] All acceptance criteria met
- [ ] `ls scratch/mockups/*.png | wc -l` prints at least 6, and the parent decision record holds the pick
- [ ] Docs updated (spec/plan/tasks)
<!-- /ANCHOR:quality-gates -->

---

<!-- ANCHOR:architecture -->
## 3. ARCHITECTURE
<!-- FILL: Name the pattern in three words, then list the one component that changes. Name what fails today without each component you add, or drop it. GOOD: Single script branch. The component is `scripts/rotate-logs.sh`. WEAK: Standard architecture. -->

### Pattern
Text frames to pictures: ANSI cell frames rendered by one script.

### Key Components
- **`scratch/references/`**: the Claude Code captures and the Warp pattern table
- **`scratch/mockups/`**: the frame sources, the renderer copy and the PNGs with an index

### Data Flow
tmux `capture-pane -e` writes cell text with colour codes, the frame scripts write `.ans` files, and the renderer turns each into a PNG.
<!-- /ANCHOR:architecture -->

---

<!-- ANCHOR:affected-surfaces -->
## FIX ADDENDUM: AFFECTED SURFACES

N/A: this phase fixes nothing and changes no shipped file.
<!-- /ANCHOR:affected-surfaces -->


---

<!-- ANCHOR:phases -->
## 4. IMPLEMENTATION PHASES
<!-- FILL: Point to `tasks.md` and name the three phases in one line. GOOD: Setup reads `scripts/rotate-logs.sh` and counts the archives. Implementation adds `--keep` to `scripts/rotate-logs.sh`. Verification runs `scripts/rotate-logs.sh --keep 3` and counts 3. WEAK: See tasks. -->

Follow the ordered tasks in `tasks.md`. It owns the Setup, Implementation and Verification phase checkboxes and task state.
<!-- /ANCHOR:phases -->

---

<!-- ANCHOR:testing -->
## 5. TESTING STRATEGY
<!-- FILL: Name the one command you will run and the output it must print. GOOD: `ls logs/archive | wc -l` prints 3 after `--keep 3` and 10 after a plain run. WEAK: Test it manually. -->

| Test Type | Scope | Tools |
|-----------|-------|-------|
| Manual | Each frame read beside its reference capture | The PNGs |
| Count | Frames per direction and size | `ls scratch/mockups/*.png \| wc -l` |
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:dependencies -->
## 6. DEPENDENCIES
<!-- FILL: List each tool the change needs, or write `None`. GOOD: `bash` and `awk`. No new package. WEAK: Usual dependencies. -->

| Dependency | Type | Status | Impact if Blocked |
|------------|------|--------|-------------------|
| `claude`, `tmux` | External | Green | No Claude Code capture; fall back to the operator's screenshots |
| JetBrainsMono Nerd Font files in `~/Library/Fonts` | External | Green | Frames drawn in another font |
| Pillow | External | Green | No PNGs; the `.ans` frames still show the cells |
<!-- /ANCHOR:dependencies -->

---

<!-- ANCHOR:rollback -->
## 7. ROLLBACK PLAN
<!-- FILL: Name the trigger and the one command that reverts the change. GOOD: Trigger: `--keep 3` removes an archive newer than the three kept. Revert the one commit. WEAK: Roll back if needed. -->

- **Trigger**: the operator rejects every direction
- **Procedure**: nothing to revert; draw new directions from the operator's notes
<!-- /ANCHOR:rollback -->

---


---

<!-- ANCHOR:phase-deps -->
## L2: PHASE DEPENDENCIES
<!-- FILL: Draw the phase order in the fence, then fill the table with depends-on and blocks. Write `N/A` with one reason, or delete the whole section. GOOD: Setup to Implementation to Verification. Verification blocks close. WEAK: Phases depend on each other. -->

```
Setup ──► Implementation ──► Verification
```

| Phase | Depends On | Blocks |
|-------|------------|--------|
| Setup (references) | None | Mockups |
| Implementation (mockups) | References | The pick |
| Verification (the pick) | Mockups | Child 002 |
<!-- /ANCHOR:phase-deps -->

---

