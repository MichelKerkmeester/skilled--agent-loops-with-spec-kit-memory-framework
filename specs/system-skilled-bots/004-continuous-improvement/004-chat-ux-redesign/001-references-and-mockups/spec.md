---
title: "Feature Specification: Phase 1: references-and-mockups"
description: "Capture Claude Code, study Warp, and mock up the bots chat, input, working line and typing in JetBrains Mono Nerd Font for the operator to pick from."
trigger_phrases:
  - "references and mockups"
  - "phase 2 references and mockups"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: spec-core | v2.4 -->
# Feature Specification: Phase 1: references-and-mockups

<!-- SPECKIT_LEVEL: 2 -->
---

<!-- ANCHOR:metadata -->
## 1. METADATA
<!-- FILL: Fill every row: level, priority, status, date and branch. Use the real branch name. GOOD: Priority P1. Status Draft. Branch `feat/rotate-logs-keep`. WEAK: Priority TBD. Status maybe. -->

| Field | Value |
|-------|-------|
| **Level** | 2 |
| **Priority** | P1 |
| **Status** | In Progress |
| **Created** | 2026-12-07 |
| **Branch** | `worktrees/661-openbot-chat-ux-redesign` |
| **Parent Spec** | ../spec.md |
| **Phase** | 1 of 3 |
| **Predecessor** | None |
| **Successor** | 002-chat-and-font-build |
| **Handoff Criteria** | The operator has picked a direction, recorded in the parent decision record |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:phase-context -->
## Phase Context

This is **Phase 1** of the Chat UX redesign specification.

**Scope Boundary**: references and mockups only; no file outside this phase folder changes.

**Dependencies**:
- `claude` and `tmux` on this machine, and the JetBrainsMono Nerd Font for the frames

**Deliverables**:
- Reference captures and a pattern table, mockups of two or three directions, and the operator's pick
<!-- /ANCHOR:phase-context -->

---

<!-- ANCHOR:problem -->
## 2. PROBLEM & PURPOSE
<!-- FILL: State the problem in two sentences: what breaks, and for whom. GOOD: The rotate-logs script never deletes old archives, so a host that copies `logs/archive` fills its disk. WEAK: The script has issues with output. -->

### Problem Statement
The operator wants the bots chat closer to Claude Code and Warp (Q182) and in JetBrains Mono Nerd Font (Q184), but no reference frames of those apps and no drawn direction exist yet. Building without them would guess at the look and spend crate work the operator may reject.

### Purpose
Give the operator two or three drawn directions for the chat, input, working line and typing, on real cell frames beside the references, so they can pick one before any build.
<!-- /ANCHOR:problem -->

<!-- ANCHOR:measured-behavior -->
### Measured Behavior
<!-- FILL: Run the command this change affects and paste the command and its verbatim output. Quote every number the spec states about current behavior from this block. Write `N/A:` and a reason when no command applies. GOOD: `bash scripts/rotate-logs.sh` with 10 archives, then `ls logs/archive | wc -l` prints 10. WEAK: The script deletes old logs. -->
```text
$ ls assets/screenshots/terminal-screen/desktop | rg -c chat
42
$ rg -c -i 'nerd|jetbrains' runtime/bots-tui/src -g '*.rs' | wc -l
       0
$ rg -o 'font-family: [^;]+' assets/screenshots/terminal-screen/contact-sheet.html | sort | uniq -c
   2 font-family: Menlo, monospace
(run from .skilled/skills/system-skilled-bots on 2026-12-07)
```
<!-- /ANCHOR:measured-behavior -->

---

<!-- ANCHOR:scope -->
## 3. SCOPE
<!-- FILL: List three to five things this change does, each starting with a verb. Before you list a new file, module, option, layer or dependency, name what fails today without it, or drop it. GOOD: Add a `--keep <n>` option that deletes all but the newest n archives in `logs/archive/`. WEAK: Update the script and docs. -->

### In Scope
- Capture Claude Code's input box, transcript, working line and command menu in a tmux pane drawn in JetBrainsMono Nerd Font
- Study Warp's open-source clone for its input block, blocks and status patterns, naming each pattern with its file and licence
- Draw today's chat and two or three directions as cell frames in JetBrains Mono Nerd Font at 132x30 and 80x24
- Ask the operator to pick one and record the pick

### Out of Scope
- Any change to the crate, the runtime or the published docs - D1 of the parent goal holds them until the pick
- Copying Warp or Claude Code code, assets or values - D2 of the parent goal

### Files to Change

| File Path | Change Type | Description |
|-----------|-------------|-------------|
| `001-references-and-mockups/scratch/references/` | Create | Claude Code captures and the Warp pattern table |
| `001-references-and-mockups/scratch/mockups/` | Create | Mockup frames and their index |
<!-- /ANCHOR:scope -->

---

<!-- ANCHOR:requirements -->
## 4. REQUIREMENTS
<!-- FILL: Write one testable requirement per row. Name the exact command or output. GOOD: With 10 archives, `bash scripts/rotate-logs.sh --keep 3` exits 0 and `ls logs/archive | wc -l` prints 3. WEAK: The option should work well. -->
REQ ids run in one sequence across the P0 and P1 tables. A new requirement takes the highest REQ id plus one. validate.sh does not link ids between files.

### P0 - Blockers (MUST complete)

| ID | Requirement |
|----|-------------|
| REQ-001 | `scratch/mockups/` holds today's chat and at least two directions, each drawn in JetBrains Mono Nerd Font at 132x30 and 80x24, covering the input box, transcript, working line and typing |

### P1 - Required (complete OR user-approved deferral)

| ID | Requirement |
|----|-------------|
| REQ-002 | `scratch/references/index.md` lists each pattern taken from Claude Code or Warp with its source and licence, and copies no value |
| REQ-003 | The parent `decision-record.md` records the operator's pick word for word |

> Acceptance criteria for these requirements live in `acceptance-criteria.md`,
> which is the document that decides whether this packet may close.
<!-- /ANCHOR:requirements -->

---

<!-- ANCHOR:success-criteria -->
## 5. SUCCESS CRITERIA
<!-- FILL: Write one measurable outcome per line. A command can prove it. GOOD: With 10 archives in `logs/archive`, `bash scripts/rotate-logs.sh --keep 3` leaves 3. WEAK: The feature is successful. -->

- **SC-001**: The operator picks a direction from the mockups, recorded as a ruling in the parent decision record
- **SC-002**: `ls scratch/mockups/*.png | wc -l` prints at least 6: today plus two directions, at two sizes each
<!-- /ANCHOR:success-criteria -->

---

<!-- ANCHOR:risks -->
## 6. RISKS & DEPENDENCIES
<!-- FILL: Name one dependency and one risk. Give each a concrete mitigation. GOOD: A script that reads `--keep` with no value could delete every archive. Mitigation: reject a missing value with exit 2 and test it. WEAK: There may be some risk. -->

| Type | Item | Impact | Mitigation |
|------|------|--------|------------|
| Dependency | JetBrainsMono Nerd Font installed for the capture terminal | Frames fall back to another font | Install it only on the operator's yes (D6); until then render the frames from cell text with the font file |
| Risk | A mockup promises a look a terminal cannot draw | Med | Draw only from cells, one glyph per cell, with the 256-colour and ASCII fallbacks shown |
<!-- /ANCHOR:risks -->

---


---

<!-- ANCHOR:nfr -->
## L2: NON-FUNCTIONAL REQUIREMENTS
<!-- FILL: Name one measurable limit per line. Write `N/A` and one reason when the packet runs no service, or delete the whole section. GOOD: The option adds under 5 ms to a run. WEAK: Performance is good. -->
N/A: this phase runs no service and ships no code; it produces pictures and a ruling.
<!-- /ANCHOR:nfr -->

---

<!-- ANCHOR:edge-cases -->
## L2: EDGE CASES
<!-- FILL: Name the empty input, the maximum input and the failure path. One line each. Write `N/A` with one reason, or delete the whole section. GOOD: Empty input: an empty `logs/archive/` deletes nothing and exits 0. Maximum: `--keep 3` over 10,000 archives keeps the newest 3. Failure path: a missing `--keep` value exits 2 with usage. WEAK: Handle edge cases. -->

- Empty input: an empty chat with no bot shows the empty state in each direction
- Maximum input: a ten-line draft and a reply taller than the window are drawn in each direction
- Failure path: a failed send and the font missing (ASCII fallback) are drawn in each direction
<!-- /ANCHOR:edge-cases -->

---

<!-- ANCHOR:complexity -->
## L2: COMPLEXITY ASSESSMENT
<!-- FILL: Score each row with the number the change earns. The total must match the level. Write `N/A` with one reason, or delete the whole section. GOOD: Scope 6/25: one option in `scripts/rotate-logs.sh`. Total 18/100. WEAK: Complexity is medium. -->

| Dimension | Score | Notes |
|-----------|-------|-------|
| Scope | 6/25 | Scratch files only |
| Risk | 3/25 | No code change |
| Research | 14/20 | Two reference apps to study |
| **Total** | **23/70** | **Level 2** |
<!-- /ANCHOR:complexity -->

---

<!-- ANCHOR:questions -->
## 10. OPEN QUESTIONS
<!-- FILL: Write each open question as one line. Write `None` when nothing blocks. GOOD: Does a missing `--keep` value delete every archive? Decision: no, a missing value exits 2. WEAK: Edge cases are unclear. -->

- Which terminal hosts the own window (Ghostty, WezTerm or kitty) is drawn as part of the mockups and asked with the pick.
<!-- /ANCHOR:questions -->

---


