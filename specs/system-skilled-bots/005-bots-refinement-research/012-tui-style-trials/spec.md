---
title: "Feature Specification: TUI style trials from six Refero DESIGN.md color systems"
description: "The bots terminal screen has one pale-blue accent on grey and no tested alternative. This packet applies six DESIGN.md color systems from the sk-design styles library to throwaway copies of the screen and captures five screens each, so the operator can pick a redesign direction from real frames."
trigger_phrases:
  - "tui style trials"
  - "bots tui redesign mockups"
  - "design md color trial"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: spec-core | v2.4 -->
# Feature Specification: TUI style trials from six Refero DESIGN.md color systems

<!-- SPECKIT_LEVEL: 1 -->
---

<!-- ANCHOR:metadata -->
## 1. METADATA

| Field | Value |
|-------|-------|
| **Level** | 1 |
| **Priority** | P2 |
| **Status** | Complete |
| **Created** | 2026-12-11 |
| **Branch** | `worktrees/671-bots-refinement-research` |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:problem -->
## 2. PROBLEM & PURPOSE

### Problem Statement
The bots terminal screen draws every role from one style sheet, `runtime/bots-tui/src/style/sheet.rs`, with one pale-blue accent on grey. The operator wants to redesign it from a DESIGN.md in the sk-design styles library, but a color table on its own does not show how a style reads on the real screens.

### Purpose
Six shortlisted styles each get five real screen captures from a throwaway build, reviewed visually, so the operator can pick a direction.
<!-- /ANCHOR:problem -->

<!-- ANCHOR:measured-behavior -->
### Measured Behavior
```text
$ grep -n 'accent:' runtime/bots-tui/src/style/sheet.rs
        accent: tiers(LIGHT_BLUE, idx(153), hex("#afd7ff")),
        accent: tiers(BLUE, idx(25), hex("#1d6fb8")),
```
The published capture harness runs at `TERM=xterm-256color` with no `COLORTERM`, so its pictures show the 256-color tier, never the hex values.
<!-- /ANCHOR:measured-behavior -->

---

<!-- ANCHOR:scope -->
## 3. SCOPE

### In Scope
- Copy the capture harness into `scratch/harness/` with two opt-in switches: `BC_TRUECOLOR=1` draws at the truecolor tier, and `BC_PAGE_FG` with `BC_PAGE_BG` paint the style's page in the renderer.
- Map each of six styles (Oxide, Warp code, Linear as dark; Cursor, Fingerprint, Claude as light) onto a throwaway crate copy's `sheet.rs`, changing only the truecolor values.
- Capture five screens per style (activity, inbox, approval overlay, command palette, chat with markdown) plus a baseline of today's look.
- Review every frame visually and report a recommendation.

### Out of Scope
- Changing the shipped `sheet.rs` - the operator picks a direction first.
- The 16-color and 256-color tiers and the mono theme - a trial only needs the truecolor look.

### Files to Change

| File Path | Change Type | Description |
|-----------|-------------|-------------|
| `scratch/harness/` | Create | Harness copy with the truecolor and page switches and a five-shot template |
| `scratch/shots/` | Create | One folder per style with five PNGs, the run record and `mapping.md` |
<!-- /ANCHOR:scope -->

---

<!-- ANCHOR:requirements -->
## 4. REQUIREMENTS

### P0 - Blockers (MUST complete)

| ID | Requirement | Acceptance Criteria |
|----|-------------|---------------------|
| REQ-001 | Each of the six styles has five captured screens | `run.tsv` in each `scratch/shots/<nn>-<style>/` lists five `settled` rows and five PNGs exist |
| REQ-002 | The shipped crate is untouched | `git status --porcelain -- .skilled/skills/system-skilled-bots/runtime/bots-tui` prints nothing |

### P1 - Required (complete OR user-approved deferral)

| ID | Requirement | Acceptance Criteria |
|----|-------------|---------------------|
| REQ-003 | Every changed color is traced to its DESIGN.md token | each style's `mapping.md` lists entry, old hex, new hex, token and contrast |
| REQ-004 | Every frame is reviewed visually | `implementation-summary.md` records a verdict per style |
<!-- /ANCHOR:requirements -->

---

<!-- ANCHOR:success-criteria -->
## 5. SUCCESS CRITERIA

- **SC-001**: 30 style PNGs plus 5 baseline PNGs exist under `scratch/shots/`.
- **SC-002**: The operator has a ranked recommendation with the reason for each verdict.
<!-- /ANCHOR:success-criteria -->

---

<!-- ANCHOR:risks -->
## 6. RISKS & DEPENDENCIES

| Type | Item | Impact | Mitigation |
|------|------|--------|------------|
| Dependency | DeepSeek Flash workers through cli-mistral-vibe | A failed worker leaves a style without shots | Rerun that style alone, or map it by hand |
| Risk | The styles library flags every style as rights unknown | Med | Use the styles as color references only, not brand copies |
<!-- /ANCHOR:risks -->

---

<!-- ANCHOR:questions -->
## 7. OPEN QUESTIONS

- Which direction does the operator pick for the real redesign? That decision opens a follow-up packet.
<!-- /ANCHOR:questions -->

---
