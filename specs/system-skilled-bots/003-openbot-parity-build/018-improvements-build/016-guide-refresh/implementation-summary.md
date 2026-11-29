---
title: "Implementation Summary"
description: "Planned state of phase 16: nothing is built yet."
trigger_phrases:
  - "guide refresh implementation summary"
importance_tier: "normal"
contextType: "general"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/003-openbot-parity-build/018-improvements-build/016-guide-refresh"
    last_updated_at: "2026-11-29T18:41:11Z"
    last_updated_by: "018-plan-writer"
    recent_action: "Planned the phase"
    next_safe_action: "Build from tasks.md T000 once Depends on has merged"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "scaffold-016-guide-refresh"
      parent_session_id: null
    completion_pct: 0
    open_questions: []
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: impl-summary-core | v2.4 -->
# Implementation Summary

<!-- SPECKIT_LEVEL: 2 -->
<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->

---

<!-- ANCHOR:metadata -->
## Metadata

| Field | Value |
|-------|-------|
| **Spec Folder** | 016-guide-refresh |
| **Status** | Draft |
| **Completed** | Not yet |
| **Level** | 2 |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:what-built -->
## What Was Built

Nothing is built yet. The 018 plan unit wrote this folder's docs on 2026-11-29.

### Phase 16: guide-refresh

Both guides describe what 018 built. After this phase the install guide and the user guide name every built surface, and every `bash` block in them has been run again on the merged code.

### Files Changed

| File | Action | Purpose |
|------|--------|---------|
| `.skilled/skills/system-skilled-bots/INSTALL-GUIDE.md` | Planned | Install guide refresh |
| `.skilled/skills/system-skilled-bots/USER-GUIDE.md` | Planned | User guide refresh |
| `specs/system-skilled-bots/003-openbot-parity-build/013-manual-testing-scenarios/scratch/scenario-inventory.md` | Planned | Verdict column from `results.csv` |
| `specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/016-guide-refresh/evidence/`, `scratch/` | Planned | Block transcripts, example runs, claim review and surface notes |
<!-- /ANCHOR:what-built -->

---

<!-- ANCHOR:how-delivered -->
## How It Was Delivered

Not delivered yet. Z4 fills this section after the build.

### Deviations

The plan unit wrote these docs from the 018 plan and recorded these deviations from it, each with its evidence.

| # | Deviation | Evidence |
|---|-----------|----------|
| 1 | 016 depends on 018.001 to 018.015 and 018.017 to 018.019 each merged, with no `Waived` child | 015 closes only WF-06 `Waived` and still merges its rename |
| 2 | The section map names `/bots:create` and a standing grant with its expiry | Q040: the rename, and IO-31 built in full |
| 3 | REQ-005 also requires `bots grants list` in a guide | IO-31 is built, so its verb is a built surface |
| 4 | Every goal criterion is written out in full from the repository root | The plan's S1 to S7 use `vt`, `ct`, `rows_tested`, `$RT` and `$F`, which only tasks.md defines, so a goal line using them would fail with `command not found` |
| 5 | Acceptance checks that need a shell pipe or an alternation sit in labelled fences under the table | A raw copy of a cell's `\|` reaches the shell as a literal backslash and pipe, which breaks both a pipe and an alternation group |

<!-- /ANCHOR:how-delivered -->

---

<!-- ANCHOR:decisions -->
## Key Decisions

| Decision | Why |
|----------|-----|
| Builds last, and writes only the two guides, the inventory file and its own folder | Every earlier child is merged by then and no runtime file changes, so the guides describe the merged code |
| The install guide keeps its ten H2 sections and the user guide its twelve, and new material lands as H3 under an existing H2 | REQ-002 counts ten install sections and REQ-003 counts twelve user sections, so a new H2 breaks the count |
| Product voice, with no spec id, no `specs/` path and no phase talk | Every literal is copied from the merged code, so a claim the code does not hold cannot appear |
| Every `bash` block of both guides is run again on the merged code in a `mktemp -d` world, using a copy of 017's `scratch/world.sh` | `evidence/example-runs.md` holds one row per block as the guides now stand, so a block that no longer runs is caught |
| A provider-bound step reads `Documented, not run here` | The intake is run for real against loopback with signed fixture posts, so the intake is proven and a provider-bound step is not |
| A feature appears only if its verb or key is in the merged code, and a `Waived` row is not documented | A verb or key that is not in the merged code is not a built surface |
| The tunnel subsection sits under `## 8. LOOPS AND WORKFLOWS`, with the precheck `curl -fsS -o /dev/null "$BOTS_INTAKE_URL/healthz" \|\| exit 1` | REQ-009 reads the precheck's exit code both ways, and the user guide must name `/healthz` |
| Recipes 6 and 7 are added as `### Recipe 6: A review that starts when a task changes status` and `### Recipe 7: A chain the drain follows` | REQ-010 counts seven `### Recipe N: ` headings in the user guide |
| One Fable medium pass per guide checks every claim against the code and the voice | REQ-008 reads one `fable \| medium` row per guide with zero wrong claims |
| The inventory's Verdict column is copied from `results.csv` | REQ-011 compares every `BOT-NNN` row's verdict against its results row and prints `0` |
<!-- /ANCHOR:decisions -->

---

<!-- ANCHOR:verification -->
## Verification

| Check | Result |
|-------|--------|
| Goal criteria and acceptance rows | Not run. Each fails today, because nothing is built. |
<!-- /ANCHOR:verification -->

---

<!-- ANCHOR:limitations -->
## Known Limitations

1. **The line estimate.** The Level 2 rating rests on an inferred estimate, not a measurement: an S row is about 90 lines with tests and an M row about 300, and this phase holds one of each. The diff size after the build confirms or corrects it.
2. **The grant verbs and the 24-hour cap.** The user guide documents `bots grants list`, `bots grants revoke` and the `--expires` cap of 24 hours, which are the orchestrator's defaults and revisable. 013's T001 records them as such, and a change there changes the guide.
3. **The steps that are not run.** D5 has a provider-bound step read `Documented, not run here`, and REQ-007 lets a MESSAGING CLIENTS row read `not-run`. Neither is proven by a transcript. A run against a real provider confirms the first, and a run of the messaging-client blocks confirms the second.
4. **017's world script.** D4 runs every block in a `mktemp -d` world built from a copy of 017's `scratch/world.sh`, which is 017's file and not this phase's. The first block run on the merged code confirms the copy still builds a world the merged code accepts.
<!-- /ANCHOR:limitations -->

---
