---
title: "Implementation Summary: TUI style trials from six Refero DESIGN.md color systems"
description: "Six DESIGN.md color systems ran on throwaway builds of the bots terminal screen, five screens each. A second round applied fixed tables written from each style’s own rules; all six keep their states apart, and Claude runs as a dark theme."
trigger_phrases:
  - "tui style trials implementation summary"
importance_tier: "normal"
contextType: "general"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/005-bots-refinement-research/012-tui-style-trials"
    last_updated_at: "2026-12-11T16:00:00Z"
    last_updated_by: "claude-opus"
    recent_action: "Re-ran the six styles from fixed tables and republished the comparison page"
    next_safe_action: "Operator picks a direction; a follow-up packet ports it into the shipped sheet"
    blockers: []
    key_files:
      - "scratch/harness/capture.sh"
      - "scratch/harness/render_wide.py"
      - "scratch/harness/shots-template.tsv"
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "4f6a06d2-2153-4731-a807-4f2a7910af92"
      parent_session_id: null
    completion_pct: 100
    open_questions:
      - "Which direction does the operator pick for the real redesign?"
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: impl-summary-core | v2.4 -->
# Implementation Summary: TUI style trials from six Refero DESIGN.md color systems

<!-- SPECKIT_LEVEL: 1 -->

---

<!-- ANCHOR:metadata -->
## Metadata

| Field | Value |
|-------|-------|
| **Spec Folder** | 012-tui-style-trials |
| **Completed** | 2026-12-11 |
| **Level** | 1 |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:what-built -->
## What Was Built

You can now compare six redesign directions on the real bots screen instead of on color tables. Each style has five captured screens drawn at exact colors on its own page, next to a baseline of today's look.

### Style trials

Six throwaway crate copies each took one DESIGN.md's colors in `sheet.rs`, changing only truecolor hex values. The shots are activity, inbox, the approval overlay, the command palette and a chat with markdown and code. Each style folder holds `mapping.md`, which traces every changed entry to its DESIGN.md token with its contrast ratio.

### Files Changed

| File | Action | Purpose |
|------|--------|---------|
| `scratch/harness/` | Created | Harness copy: `BC_TRUECOLOR=1` adds `COLORTERM=truecolor`, `BC_PAGE_FG` and `BC_PAGE_BG` paint the page, and `shots-template.tsv` holds the five shots |
| `scratch/shots/00-today/` | Created | Baseline of today's look at truecolor |
| `scratch/shots/01-oxide/` to `06-claude/` | Created | Five PNGs, `run.tsv`, `mapping.md` and `overview.png` per style |
<!-- /ANCHOR:what-built -->

---

<!-- ANCHOR:how-delivered -->
## How It Was Delivered

The harness copy was proved first on today's binary: the first run failed four of five shots, because the page step delays start-up half a second and the keys arrived early, so each shot now waits for `Message archive` first. Six DeepSeek Flash workers (cli-mistral-vibe, `deepseek-flash`, thinking max) then mapped, built and captured one style each in parallel. All six exports ended `exit_code 0`, `outcome finished`. Every frame was then opened and reviewed.
<!-- /ANCHOR:how-delivered -->

---

<!-- ANCHOR:decisions -->
## Key Decisions

| Decision | Why |
|----------|-----|
| Throwaway crate copies in the session scratchpad | The shipped crate stays clean and no golden frame moves before a direction is picked |
| Capture at the truecolor tier on the style's own page | The published harness draws at 256 colors on a fixed grey, which would hide the hex values the styles define |
| Dark styles edit `SHEET`, light styles edit `LIGHT` | The System theme picks its sheet from the page the terminal reports, so each style lands on the sheet its page selects |
<!-- /ANCHOR:decisions -->

---

<!-- ANCHOR:verification -->
## Verification

| Check | Result |
|-------|--------|
| Run records | Each of the six `run.tsv` files lists five `settled` rows; five PNGs per folder |
| Crate copies changed only colors | `diff -rq` against the shipped crate lists only `sheet.rs` per copy; non-hex diff lines are the light sheets' `stale` entry and one comment in the Fingerprint copy |
| Shipped crate untouched | `git status --porcelain` lists only the untracked `012-tui-style-trials/` folder |
| Round one (workers chose colors) | Rejected by the operator: workers spread each accent across borders, titles and keys against the styles’ own rules, and the reported page replaced the styles’ panel fills |
| Round two (fixed tables from `palettes.py`, no page report) | All six `run.tsv` files list five `settled` rows; a grep finds every table hex in each copy’s `sheet.rs` |
| Contrast | Every text ink reaches 4.5:1 on the page and on its panel fill, checked by `palettes.py` |
| Visual review, Oxide, Warp code, Linear, Cursor | PASS: focus, working, needs-you and failed each keep their own hue on all five screens |
| Visual review, Fingerprint, Claude dark | PASS with a caveat: the warm needs-you and the failure red sit close; the dot and cross glyphs carry the difference |

<!-- /ANCHOR:verification -->

---

<!-- ANCHOR:limitations -->
## Known Limitations

1. **Only the truecolor tier was tried.** The 16 and 256-color tiers and mono kept today's values, so a port needs its own nearest-color pass.
2. **Claude dark is derived.** The library holds no dark Claude style, so it uses the Anthropic style’s dark footer colors, and its failure red is not in that style.
<!-- /ANCHOR:limitations -->

---
