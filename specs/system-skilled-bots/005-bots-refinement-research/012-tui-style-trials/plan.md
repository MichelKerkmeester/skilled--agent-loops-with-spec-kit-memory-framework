---
title: "Implementation Plan: TUI style trials from six Refero DESIGN.md color systems"
description: "Six throwaway crate copies each take one style's colors in sheet.rs, build at release, and run a copied capture harness at the truecolor tier on the style's own page. DeepSeek Flash workers map and capture; the orchestrator reviews every frame."
trigger_phrases:
  - "tui style trials plan"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: plan-core | v2.4 -->
# Implementation Plan: TUI style trials from six Refero DESIGN.md color systems

<!-- SPECKIT_LEVEL: 1 -->

---

<!-- ANCHOR:summary -->
## 1. SUMMARY

### Technical Context

| Aspect | Value |
|--------|-------|
| **Language/Stack** | Rust (ratatui screen), bash capture harness, Python renderer |
| **Framework** | ratatui |
| **Storage** | None |
| **Testing** | The capture run record (`run.tsv`) and a visual review of each PNG |

### Overview
Each style gets a crate copy in the session scratchpad whose `sheet.rs` truecolor values come from that style's DESIGN.md. A harness copy in `scratch/harness/` runs the five shots at the truecolor tier and paints the style's page. The shipped crate and the published harness stay untouched.
<!-- /ANCHOR:summary -->

---

<!-- ANCHOR:quality-gates -->
## 2. QUALITY GATES

### Definition of Ready
- [x] Problem statement clear and scope documented
- [x] Success criteria measurable
- [x] Dependencies identified

### Definition of Done
- [x] All acceptance criteria met
- [x] Each `scratch/shots/<nn>-<style>/run.tsv` lists five `settled` rows
- [x] Docs updated (spec/plan/tasks)
<!-- /ANCHOR:quality-gates -->

---

<!-- ANCHOR:architecture -->
## 3. ARCHITECTURE

### Pattern
Throwaway build per style.

### Key Components
- **`scratch/harness/capture.sh`**: the published harness plus `BC_TRUECOLOR=1`, which adds `COLORTERM=truecolor` so the screen draws its hex values.
- **`scratch/harness/render_wide.py`**: the published renderer plus `BC_PAGE_FG` and `BC_PAGE_BG`, so the picture shows the style's canvas.
- **`scratch/harness/shots-template.tsv`**: five shots, each opening with `ground CANVAS ; wait Message archive`, so the screen reads the style's page before any key.

### Data Flow
DESIGN.md color table → worker edits the crate copy's `sheet.rs` → release build → capture with the style's page → PNGs and `mapping.md` → visual review.
<!-- /ANCHOR:architecture -->


---

<!-- ANCHOR:phases -->
## 4. IMPLEMENTATION PHASES

`tasks.md` owns the phases: setup copies the harness and proves it on today's look, implementation runs the six workers, verification reviews every frame.
<!-- /ANCHOR:phases -->

---

<!-- ANCHOR:testing -->
## 5. TESTING STRATEGY

Each style's `run.tsv` must list five `settled` rows, and every PNG is opened and reviewed.
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:dependencies -->
## 6. DEPENDENCIES

`cargo`, `tmux`, `python3` with Pillow, and `vibe` 3.2.1 with the `deepseek-flash` alias.
<!-- /ANCHOR:dependencies -->

---

<!-- ANCHOR:rollback -->
## 7. ROLLBACK PLAN

Delete `scratch/harness/` and `scratch/shots/`. Nothing outside this packet changes.
<!-- /ANCHOR:rollback -->

---
