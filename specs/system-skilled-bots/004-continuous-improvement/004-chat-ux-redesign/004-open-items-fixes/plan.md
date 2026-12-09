---
title: "Implementation Plan: The open items the docs phase left"
description: "Fix one comment, one README and the stale playbook cells against the code and a live render, add an icons option to the component gallery, give the shot renderer an emoji face, then review the change with a DeepSeek swarm in repeated rounds until one is clean."
trigger_phrases:
  - "open items fixes plan"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: plan-core | v2.4 -->
# Implementation Plan: The open items the docs phase left

<!-- SPECKIT_LEVEL: 2 -->

---

<!-- ANCHOR:summary -->
## 1. SUMMARY

### Technical Context

| Aspect | Value |
|--------|-------|
| **Language/Stack** | Rust test code, Python capture scripts, Markdown docs |
| **Framework** | ratatui for the crate, Pillow for the renderer |
| **Storage** | None |
| **Testing** | `cargo test --release`, `design/write-frames.sh`, the playbook validator, `validate.sh --strict` |

### Overview

The comment, the screens README and the playbook cells change to match the code and a live render. The component gallery gains an option that turns the icons on, off by default. The shot renderer gains Apple Color Emoji as its last face. The pictures that hold icons or the emoji are retaken. Then `/deep:review` runs over the change with an expansive frontier, its findings are fixed and it runs again, round after round, until a round reports 0 P0 and 0 P1.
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
- [x] `cargo test --release` passes and `write-frames.sh` exits 0 with no `still failing:` line
- [ ] A deep review round reports no open P0 or P1 and no failed required gate
<!-- /ANCHOR:quality-gates -->

---

<!-- ANCHOR:architecture -->
## 3. ARCHITECTURE

### Pattern

Docs follow code. A test-only option, off by default, for the gallery.

### Key Components

- **`tests/gallery.rs`**: draws every component state, and now reads `BOTS_GALLERY_NERD_FONT`
- **`scratch/capture/render_wide.py`**: turns a captured screen into a PNG through a chain of font faces

### Data Flow

The gallery and the capture harness write cell text. The renderers draw that text into the published PNGs, and the indexes describe how.
<!-- /ANCHOR:architecture -->

---

<!-- ANCHOR:phases -->
## 4. IMPLEMENTATION PHASES

Follow the ordered tasks in `tasks.md`. Setup measures the open items, Implementation fixes them and retakes the pictures, and Verification runs the suites, deep review rounds until one is clean, and strict validation.
<!-- /ANCHOR:phases -->

---

<!-- ANCHOR:testing -->
## 5. TESTING STRATEGY

| Test Type | Scope | Tools |
|-----------|-------|-------|
| Unit | The gallery option, both halves | `cargo test --release --test gallery` |
| Integration | The crate suites and the frame documents | `cargo test --release`, `write-frames.sh` |
| Manual | Retaken pictures read as images | The Read tool on the PNGs |
| Review | The whole change | `/deep:review` fan-out, expansive frontier, repeated rounds until one reports 0 P0 and 0 P1 with no required gate failed |
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:dependencies -->
## 6. DEPENDENCIES

| Dependency | Type | Status | Impact if Blocked |
|------------|------|--------|-------------------|
| `cargo`, `python3` with Pillow, tmux | Internal | Green | No retake |
| Apple Color Emoji | External | Green | Shot 108 keeps its box |
| vibe, devin, pi and opencode executors | External | Devin quota exhausted on 2026-12-07. The DevPass credit pi uses returned a provider `402` from round thirteen on | The review runs on the executors that answer: vibe and pi through round thirteen, then three vibe and four `opencode-go` lineages from round fourteen |
<!-- /ANCHOR:dependencies -->

---

<!-- ANCHOR:rollback -->
## 7. ROLLBACK PLAN

- **Trigger**: a picture or a doc states what the code does not draw, or the gallery option changes the default output.
- **Procedure**: `git revert <sha>` of this phase's commit. It holds docs, pictures, one test file and one comment.
<!-- /ANCHOR:rollback -->

---

<!-- ANCHOR:phase-deps -->
## L2: PHASE DEPENDENCIES

```
Setup ──► Implementation ──► Verification
```

| Phase | Depends On | Blocks |
|-------|------------|--------|
| Setup | Phase 003 pushed | Implementation |
| Implementation | Setup | Verification |
| Verification | Implementation | The commit and the push |
<!-- /ANCHOR:phase-deps -->

---
