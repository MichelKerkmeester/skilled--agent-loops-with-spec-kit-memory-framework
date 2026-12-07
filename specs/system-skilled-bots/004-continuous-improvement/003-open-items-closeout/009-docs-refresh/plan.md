---
title: "Implementation Plan: Phase 9: docs-refresh"
description: "Run the doc alignment for the bots skill and fix each finding against the code, re-point the CLI pointers, fix the setup sheet at its printer red first, record the declined patterns, then re-capture every published picture with the close-out's capture harness and build one contact sheet."
trigger_phrases:
  - "docs refresh plan"
importance_tier: "important"
contextType: "implementation"
---
<!-- SPECKIT_TEMPLATE_SOURCE: plan-core | v2.4 -->
# Implementation Plan: Phase 9: docs-refresh

<!-- SPECKIT_LEVEL: 2 -->

---

<!-- ANCHOR:summary -->
## 1. SUMMARY

### Technical Context

| Aspect | Value |
|--------|-------|
| **Language/Stack** | Markdown, TypeScript run through tsx, Rust for the screen binary the pictures are taken from |
| **Framework** | None |
| **Storage** | None |
| **Testing** | vitest, the playbook validator, the sk-doc CI checks, the capture harness |

### Overview
The docs move to the code, never the reverse. Each alignment finding is re-checked against the line it cites before the doc changes, and a finding whose proposed text is wrong gets the text the code supports. The one behaviour change, the bare setup sheet, goes test first. The pictures are taken last, from a release binary of the head, so every frame shows the merged screen.
<!-- /ANCHOR:summary -->

---

<!-- ANCHOR:quality-gates -->
## 2. QUALITY GATES

### Definition of Ready
- Children 003 to 008 and 011 merged into the worktree's branch.
- The baseline gates and `npm test` recorded before the first edit.

### Definition of Done
- The alignment rerun lists no open finding, BOT-184 passes twice, the gates match or beat the baseline, and `validate.sh --strict` prints `RESULT: PASSED`.
<!-- /ANCHOR:quality-gates -->

---

<!-- ANCHOR:architecture -->
## 3. ARCHITECTURE

### Pattern
Doc follows code. A count is derived from the code or the validator at the time of writing, never copied from another doc.

### Key Components
- `manualLines` in `runtime/lib/channel-setup.ts`: reads a sheet's manual steps for the terminal.
- The capture harness in `scratch/capture/`: drives the release binary in tmux against a fake CLI, renders each frame and records the run.
- `render.py` for the component pictures and `render_wide.py` for the terminal frames.

### Data Flow
Fixture payload, fake CLI, `bots-ui` in tmux, the ANSI frame, the renderer, the published PNG, the index and the contact sheet.
<!-- /ANCHOR:architecture -->

---

<!-- ANCHOR:phases -->
## 4. IMPLEMENTATION PHASES

1. Baseline: gates and `npm test`.
2. Docs: ARCHITECTURE pointers and section 4.5, the old names, the hub description, the banner removal, the mockup citations.
3. Sheet: test red, fix, test green, scenario BOT-184, two worker runs.
4. Alignment: run, fix each finding, rerun.
5. Pictures: gallery and component renders, the two capture sets, indexes and the contact sheet.
6. Close: spec docs, goal, the whole gate, commit.
<!-- /ANCHOR:phases -->

---

<!-- ANCHOR:testing -->
## 5. TESTING STRATEGY

The sheet fix has one vitest case, red before and green after, plus BOT-184 on the stub and on pi. The docs are checked by the alignment rerun and the CI doc checks. The pictures are checked by the harness's own wait for each shot's text and by the contact sheet's image count.
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:dependencies -->
## 6. DEPENDENCIES

The release binary at the head, Pillow and the macOS fonts the renderers name, tmux, and `pi-worker.sh` for the scenario runs. Nothing is installed.
<!-- /ANCHOR:dependencies -->

---

<!-- ANCHOR:rollback -->
## 7. ROLLBACK PLAN

Revert the child's one commit. The pictures and the deleted `banner.png` come back with it.
<!-- /ANCHOR:rollback -->

---

<!-- ANCHOR:affected-surfaces -->
## FIX ADDENDUM: AFFECTED SURFACES

| Surface | Current Role | Action | Verification |
|---------|--------------|--------|--------------|
| `manualLines` in `runtime/lib/channel-setup.ts` | Producer of the printed sheet lines | update | `rg -n 'manualLines'` finds one caller, `setupChannel` at line 1081 |
| The shipped sheets under `assets/channels/` | Source text with the backticks the render check needs | unchanged | The sheet keeps `` `https://t.me/BotFather` ``, BOT-184 turn 1 |
| `channel-setup.vitest.ts` helper `manualSteps` | Reads the sheet the way setup does | update | Strips the same marks, 44/44 pass |

Invariant: each pair of backticks around a code span is removed and the span's text kept, a lone backtick stays, a blank line is still dropped.
<!-- /ANCHOR:affected-surfaces -->

<!-- ANCHOR:phase-deps -->
## L2: PHASE DEPENDENCIES

```
Baseline ──► Docs ──► Sheet ──► Alignment ──► Pictures ──► Close
```

| Phase | Depends On | Blocks |
|-------|------------|--------|
| Docs and Sheet | Baseline | Alignment, since the run reads the edited docs |
| Pictures | The crate source unchanged since the binary build | Close |
| Close | Every phase | The handoff |
<!-- /ANCHOR:phase-deps -->
