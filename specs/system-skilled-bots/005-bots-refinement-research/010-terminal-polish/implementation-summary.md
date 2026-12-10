---
title: "Implementation Summary: Phase 10: terminal-polish"
description: "Planned changes for the terminal app observations, with the four operator decisions of 2026-12-10 built into the plan. Nothing is built yet, and this file records the build once it lands."
trigger_phrases:
  - "terminal polish implementation summary"
importance_tier: "normal"
contextType: "general"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/005-bots-refinement-research/010-terminal-polish"
    last_updated_at: "2026-12-10T12:00:00Z"
    last_updated_by: "markdown-agent"
    recent_action: "Re-planned phase 010 with four operator decisions"
    next_safe_action: "Wait for phases 006 and 009 to land, then run T001 of tasks.md"
    blockers:
      - "Phases 006-answer-send-safety and 009-screen-cues have not landed"
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "scaffold-010-terminal-polish"
      parent_session_id: null
    completion_pct: 0
    open_questions:
      - "O18 scope of 003 K2 (open and out of scope, with the Ctrl+C bindings left as they are)"
    answered_questions:
      - "O13 narrow status row: drop the bots-ui: speaker when the row clips (recommended default accepted)"
      - "O17 Alt chords in the composer: bind Alt+T, Alt+S and Ctrl+P in the Chat context as help rows"
      - "R24 intent of the read label: the shown tab's own last good read"
      - "O3 follow-up: exit 5 draws as a waiting notice, as exit 6 does"
---
<!-- SPECKIT_TEMPLATE_SOURCE: impl-summary-core | v2.4 -->
# Implementation Summary

<!-- SPECKIT_LEVEL: 1 -->
<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->

---

<!-- ANCHOR:metadata -->
## Metadata

| Field | Value |
|-------|-------|
| **Spec Folder** | 010-terminal-polish |
| **Status** | Planned |
| **Completed** | Not yet. Planning only, 2026-12-10 |
| **Level** | 1 |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:what-built -->
## What Was Built

Nothing is built yet. This phase is planned: spec.md, plan.md and tasks.md are written, and the Rust code, the golden files, the design mockups, the pty tests and the user guide are unchanged.

### Phase 10: terminal-polish

The phase re-checks the 14 terminal app observations of the combined synthesis and builds the eight items that hold: O3 (with the parked-run waiting notice), O11, O13, O14, O15, O16, O17 and R24. Section 3 of spec.md records each verdict with its reason. This file records the build once it lands, with the files that changed and the checks that passed.

### Files Changed

| File | Action | Purpose |
|------|--------|---------|
| None yet | Not started | The planned files are listed in spec.md section 3, Files to Change |
<!-- /ANCHOR:what-built -->

---

<!-- ANCHOR:how-delivered -->
## How It Was Delivered

Not delivered. The planning pass re-read the cited lines with `rg` and `sed`, ran the Setup verify commands, then wrote the spec, plan and task documents. It ran no build and no test. The build waits for phases 006 and 009.
<!-- /ANCHOR:how-delivered -->

---

<!-- ANCHOR:decisions -->
## Key Decisions

| Decision | Why |
|----------|-----|
| O13: drop the `bots-ui:` speaker when the status row clips, and only then | Operator decision 1, the recommended default. The cause is the part the reader acts on, and a row that fits keeps its speaker |
| O17: bind Alt+T, Alt+S and Ctrl+P in the Chat context, shown in help only | Operator decision 2. The composer resolves against the Chat context alone (`state/context.rs:105`), and the typing footer keeps its one line under 003 Q125 |
| O3 follow-up: exit 5 draws as a waiting notice, with the screen sentence | Operator decision 3. The reducer already files exit 6 as `Source::ChatWaiting` (`update/chat.rs:991`), which draws with no mark and no key, and exit 5 now follows it |
| R24: the read label shows the shown tab's own last good read | Operator decision 4. The label now reads the newest of two surfaces (`components/header.rs:190`), and the shown tab's read is what the reader is looking at |
| O18 stays open and out of scope | No answer in the code, and only the operator can answer whether 003 K2 meant Help and Health as new modes. The build leaves the Ctrl+C bindings as they are |
| O11 covers all three pty shims | `write_shim`, `write_held_shim` and `write_holding_shim` each hard-code `ok` (`tests/pty_smoke.rs:221`, `:249`, `:2898`), so one helper reads the file in every shim |
| The frame documents are regenerated with the test command, not `design/write-frames.sh` | The script also copies the design documents into the packet 003 folders, which this phase does not own |
| O19, O20, O21, O22 and O9 stay dropped | Verdicts in spec.md section 3, re-checked by symbol name in the Setup tasks |
<!-- /ANCHOR:decisions -->

---

<!-- ANCHOR:verification -->
## Verification

| Check | Result |
|-------|--------|
| The bots-tui test set (`cargo test --locked`) | Not run: no build has started |
| The golden diff changes only the three kinds of line in REQ-008 | Not run: no golden rewrite has happened |
| `validate.sh --strict` on the planning documents | `RESULT: PASSED`, 0 errors and 0 warnings, after `repair-derived.cjs --apply` rewrote the derived graph metadata on 2026-12-10 |
<!-- /ANCHOR:verification -->

---

<!-- ANCHOR:limitations -->
## Known Limitations

1. **Line numbers predate phases 006 and 009.** Both phases edit the same screen files, so each verification task finds its symbol by name before any edit.
2. **The O20 count changed.** The Setup check finds 14 `usageExit(` lines in the CLI, not the 8 the planning pass recorded. The verdict rests on the read verbs that reach the screen, and its evidence was not re-argued beyond that count.
3. **The packet 003 design copies are stale after this phase.** The R24 frames change only the TUI design documents. The copies in the packet 003 design folders move only when the operator runs `design/write-frames.sh` or approves the copy.
<!-- /ANCHOR:limitations -->

---
