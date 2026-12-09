---
title: "Implementation Summary"
description: "Reply rules now live at one path, .skilled/repo-rules/: the root symlink folder and the doctor extra that linked it into projects are gone."
trigger_phrases:
  - "root folder removal implementation summary"
importance_tier: "normal"
contextType: "general"
_memory:
  continuity:
    packet_pointer: "agents-md/repo-rule-operations/006-repo-rule-system-slimdown/006-root-folder-removal"
    last_updated_at: "2026-12-09T17:36:19Z"
    last_updated_by: "template-author"
    recent_action: "Removed the root repo-rules folder"
    next_safe_action: "Commit and push the phase"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "scaffold-006-root-folder-removal"
      parent_session_id: null
    completion_pct: 100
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
| **Spec Folder** | 006-root-folder-removal |
| **Completed** | 2026-12-09 |
| **Level** | 2 |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:what-built -->
## What Was Built

The reply rules now have one home, `.skilled/repo-rules/`. The root `repo-rules/` folder of symlinks is gone, and `/doctor:symlink` no longer offers to link one into a project.

### Phase 6: root-folder-removal

You search and edit the rules in one place. The root folder only pointed back into `.skilled/repo-rules/`, and `grep -r` skipped its links, so it hid the files more than it exposed them. A linked project reaches the rules through its `.skilled` link, so the `repo-rules` extra added nothing. Asking for it now fails with `unknown extra: repo-rules`.

### Files Changed

| File | Action | Purpose |
|------|--------|---------|
| `repo-rules/` | Deleted | Three symlinks into `.skilled/repo-rules/` |
| `.skilled/commands/doctor/assets/symlink-manifest.json` | Modified | Drop the `repo-rules` extra |
| `.skilled/commands/doctor/assets/doctor-symlink-check.yaml`, `doctor-symlink-link.yaml`, `.skilled/commands/doctor/symlink.md` | Modified | Drop it from the include lists |
| `.github/workflows/repo-rules-corpus.yml` | Modified | Drop the root path filter |
<!-- /ANCHOR:what-built -->

---

<!-- ANCHOR:how-delivered -->
## How It Was Delivered

A `git grep` listed every consumer of the root path. After the edits, both symlink suites, the gate-input check and the corpus check ran from the final state, and the removed extra was tried on a temp folder.
<!-- /ANCHOR:how-delivered -->

---

<!-- ANCHOR:decisions -->
## Key Decisions

| Decision | Why |
|----------|-----|
| Remove the extra instead of pointing it at `.skilled/repo-rules/` | The core `.skilled` link already carries that folder |
| Keep the authoring docs' `repo-rules/` fallback | It describes a repository with no `.skilled/` folder, which still exists |
<!-- /ANCHOR:decisions -->

---

<!-- ANCHOR:verification -->
## Verification

| Check | Result |
|-------|--------|
| `symlink-engine.test.cjs` | PASS, 25 of 25 |
| `doctor-symlink-contract.test.cjs` | PASS, 34 of 34 |
| `check-gate-inputs.test.sh` | PASS, 61 passed, 0 failed |
| `check-repo-rules.cjs` | PASS, 7/7 |
| `symlink-engine.cjs check --include repo-rules` | Refused, exit 2 |
<!-- /ANCHOR:verification -->

---

<!-- ANCHOR:limitations -->
## Known Limitations

1. **A project linked earlier with `--include repo-rules` keeps its link.** It dangles once the source folder is gone. Remove it by hand or with `/doctor:symlink unlink`.
<!-- /ANCHOR:limitations -->
