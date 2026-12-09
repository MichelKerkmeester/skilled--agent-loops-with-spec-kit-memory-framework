---
title: "Implementation Summary: 001-stage-allow-list"
description: "A staged re-pin now copies only what the re-pin reads, so a consumer can vendor Skilled at its repository root without staging .git or its project folders."
trigger_phrases:
  - "stage allow list implementation summary"
importance_tier: "normal"
contextType: "implementation"
_memory:
  continuity:
    packet_pointer: "system-skilled-doctor/009-flat-consumer-layout/001-stage-allow-list"
    last_updated_at: "2026-12-08T08:32:54Z"
    last_updated_by: "generate-context"
    recent_action: "Stage allow-list built and verified, suite 576 pass"
    next_safe_action: "Await the operator's finish choice for worktree 662"
    packet_purpose: "Purpose: A staged re-pin copies only what the re-pin reads, so it costs the same at a flat repository root as in today's nested layout."
    blockers: []
    key_files:
      - ".skilled/commands/doctor/scripts/overlay-engine.cjs"
      - ".skilled/commands/doctor/scripts/tests/overlay-engine-repin.test.cjs"
    session_dedup:
      fingerprint: "sha256:943c98fa971b7e21cf78f3daab937a4619ea6612bce26dd51096b30a890596a2"
      session_id: "plan-001-stage-allow-list"
      parent_session_id: null
    session_ref:
      runtime: "claude"
      sessionId: "60e820b2-d45d-4e2a-970e-868f886e5db2"
      workspace: "/Users/michelkerkmeester/worktrees/public/662-repin-stage-allow-list"
      savedAt: "2026-12-08T08:32:54Z"
      locatorKind: "transcript_path"
      version: 1
    completion_pct: 100
    open_questions: []
    answered_questions: []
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
| **Spec Folder** | 001-stage-allow-list |
| **Completed** | 2026-12-08 |
| **Level** | 1 |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:what-built -->
## What Was Built

`repin --stage` no longer copies the whole tree root. It copies the entries a re-pin reads, so a project whose tree root is its repository root no longer stages its `.git`, `specs` or other project folders. On ai-speckit today the stage dropped from 1.7G to 975M with the same report.

### Stage allow-list

`stageSelection` builds the list from the manifest: the repin roots, the root files, the setting file, the top level of every overlay destination, remove-root path and layout link, and the overlay folder without its past run records. A top-level entry upstream changed that the list leaves out keeps only its kind, a folder copied empty, because the not-copied report asks only whether the tree holds a real entry there. `copyTreeForStage` takes the selection as an optional argument and copies everything when none is given. The out-of-tree branch also leaves `repin-runs/` out.

### Files Changed

| File | Action | Purpose |
|------|--------|---------|
| `.skilled/commands/doctor/scripts/overlay-engine.cjs` | Modified | `stageSelection`, the select argument of `copyTreeForStage`, and the refusal wording |
| `.skilled/commands/doctor/scripts/tests/overlay-engine-repin.test.cjs` | Modified | Flat-root stage test comparing a staged and a live run |
| `scratch/stage-paths.md` | Created | Every path a staged re-pin reads, and what covers it |
<!-- /ANCHOR:what-built -->

---

<!-- ANCHOR:how-delivered -->
## How It Was Delivered

Built in worktree `worktrees/662-repin-stage-allow-list`. The baseline suite ran first, the new test was written and seen to fail against the unchanged engine, then the engine changed and the whole suite ran again. A real staged re-pin of ai-speckit was then run with both the changed and the unchanged engine, and their outputs compared.
<!-- /ANCHOR:how-delivered -->

---

<!-- ANCHOR:decisions -->
## Key Decisions

| Decision | Why |
|----------|-----|
| Copy by kind the top-level entries upstream changed outside the list | `notCopiedChanges` checks whether the tree holds a real entry there, so dropping such an entry would hide an upstream change, and copying it whole would stage a project's `specs` |
| Derive the list from the manifest instead of a fixed set | Barter's `opencode-default-model` overlay writes `opencode.json`, which is neither a repin root nor a root file |
| Leave `generated` and `regenerate` outputs out | A stage skips the regenerate and verify steps, and `generated` feeds only the commit-time write check |
<!-- /ANCHOR:decisions -->

---

<!-- ANCHOR:verification -->
## Verification

| Check | Result |
|-------|--------|
| `node --test .skilled/commands/doctor/scripts/tests/overlay-engine-*.test.cjs`, before | 575 pass, 0 fail, exit 0 |
| The new test against the unchanged engine | Failed: `.git was staged` |
| `node --test .skilled/commands/doctor/scripts/tests/overlay-engine-*.test.cjs`, after | 576 pass, 0 fail, exit 0 |
| `node --test .skilled/commands/doctor/scripts/tests/doctor-overlay-contract.test.cjs` | 9 pass, 0 fail |
| Staged re-pin of ai-speckit, changed versus unchanged engine | Same output apart from the old engine's count of one environment file it left out. `RESULT: BLOCKED` in both, from ten upstream-moved Barter overlays |
| `quality-gate.cjs --files` on both changed files | `gate=NO_BLOCKER_FOUND`, 0 findings |
| `run-all-drift-guards.sh` | Exit 1 on two `[TS-MODULE-HEADER]` errors in `specs/system-skilled-advisor/.../ts-diff-probe.mts` and `ts-gate-probe.mts`, files this change does not touch. The other guards pass |
<!-- /ANCHOR:verification -->

---

<!-- ANCHOR:limitations -->
## Known Limitations

1. **The overlay folder's own `relayout-runs/` is still copied.** Only `repin-runs/` was measured as large and unread. A later change can leave it out the same way if it grows.
<!-- /ANCHOR:limitations -->

---
