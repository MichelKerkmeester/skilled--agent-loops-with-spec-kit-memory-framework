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
    last_updated_at: "2026-12-09T18:20:00Z"
    last_updated_by: "template-author"
    recent_action: "Retired the repo-rules symlink entry"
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

A project linked before this change carried a `repo-rules` link into the checkout that now dangles. The symlink manifest lists that path under `retired`, so `/doctor:symlink check` exits 1 on it and `link` removes it. A real folder, or a link pointing anywhere else, is the project's own and stays. A run record written while the entry was still linked still unlinks it.

### Files Changed

| File | Action | Purpose |
|------|--------|---------|
| `repo-rules/` | Deleted | Three symlinks into `.skilled/repo-rules/` |
| `.skilled/commands/doctor/assets/symlink-manifest.json` | Modified | Drop the `repo-rules` extra |
| `.skilled/commands/doctor/assets/doctor-symlink-check.yaml`, `doctor-symlink-link.yaml`, `.skilled/commands/doctor/symlink.md` | Modified | Drop it from the include lists |
| `.github/workflows/repo-rules-corpus.yml` | Modified | Drop the root path filter |
| `.skilled/commands/doctor/scripts/symlink-engine.cjs` | Modified | Report, remove and unlink a retired link |
| `.skilled/commands/doctor/scripts/tests/symlink-engine.test.cjs` | Modified | Three tests for the retired entry |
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
| `symlink-engine.test.cjs` | PASS, 28 of 28 |
| `doctor-symlink-contract.test.cjs` | PASS, 34 of 34 |
| `check-gate-inputs.test.sh` | PASS, 61 passed, 0 failed |
| `check-repo-rules.cjs` | PASS, 7/7 |
| `symlink-engine.cjs check --include repo-rules` | Refused, exit 2 |
| Dangling `repo-rules` link on a temp project | check exit 1, apply removed it, check exit 0 |
<!-- /ANCHOR:verification -->

---

<!-- ANCHOR:limitations -->
## Known Limitations

1. **A retired link that still resolves only warns.** `check` names it but does not fail, and `link` leaves it until the source checkout drops the path.
<!-- /ANCHOR:limitations -->
