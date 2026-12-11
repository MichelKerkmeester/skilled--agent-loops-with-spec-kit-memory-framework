---
title: "Implementation Summary"
description: "The CLI hub, its runtime links, its changelog folder and its spec track are named system-cli-orchestration everywhere, and git sees the moves as renames."
trigger_phrases:
  - "hub and track rename implementation summary"
importance_tier: "normal"
contextType: "general"
_memory:
  continuity:
    packet_pointer: "system-cli-orchestration/dispatch-surface-maintenance/006-classifier-removal-and-hub-rename/002-hub-and-track-rename"
    last_updated_at: "2026-12-11T11:09:12Z"
    last_updated_by: "generate-context"
    recent_action: "Renamed hub, track, links and text to system-cli-orchestration"
    next_safe_action: "Commit the branch, then merge after main commits its roster edits"
    packet_purpose: "Purpose: The hub and its track are named system-cli-orchestration everywhere."
    blockers: []
    key_files:
      - "specs/system-cli-orchestration/dispatch-surface-maintenance/006-classifier-removal-and-hub-rename/002-hub-and-track-rename/tasks.md"
    session_dedup:
      fingerprint: "sha256:b67cb7d34d07b1e6a6edc3ec34b0c6a393bb9b225a6f2ee74093a5c471af889e"
      session_id: "scaffold-002-hub-and-track-rename"
      parent_session_id: null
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
<!-- FILL: Fill the folder name, the completion date and the level. Use the real date. GOOD: `004-rotate-logs-keep`. Completed 2026-10-24. Level 1. WEAK: Folder: TBD. -->

| Field | Value |
|-------|-------|
| **Spec Folder** | 002-hub-and-track-rename |
| **Completed** | 2026-12-11 |
| **Level** | 1 |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:what-built -->
## What Was Built

The CLI hub is now `system-cli-orchestration` in every path and every text file. The skill lives at `.skilled/skills/system-cli-orchestration/` and the spec track at `specs/system-cli-orchestration/`. Each runtime link points at the new folder.

### Phase 2: hub-and-track-rename

`scratch/rename.py` did the work in three passes. `paths` moved each old-name path component with `git mv`, shallowest first, so history follows the files. `links` retargeted every tracked symlink whose target held the old name. `text` rewrote the name and its case variants in tracked text files. This program's own docs keep the old name, because they describe the rename.

### Files Changed

| File | Action | Purpose |
|------|--------|---------|
| `.skilled/skills/system-cli-orchestration/`, `.skilled/changelog/system-cli-orchestration/`, `specs/system-cli-orchestration/` | Renamed | Hub, changelog and track under the new name |
| `.dsh/skills/`, `.vibe/skills/` and the per-runtime `manual-testing-playbook` links (35 links) | Retargeted | Links resolve into the renamed hub |
| 8,683 tracked text files | Modified | The old name and its variants rewritten |
<!-- /ANCHOR:what-built -->

---

<!-- ANCHOR:how-delivered -->
## How It Was Delivered

The scrub runners had all stopped first, so no worker held a file under an old path. The untracked packet was staged so `git mv` would carry it into the new track. The three passes ran from the worktree root. A case-insensitive grep then found two spellings the script did not list, in 14 research and review files, and those were rewritten too.
<!-- /ANCHOR:how-delivered -->

---

<!-- ANCHOR:decisions -->
## Key Decisions

| Decision | Why |
|----------|-----|
| Rename the spec track with the hub | The operator chose "Rename track too", so the packet and its history sit under the hub's new name |
| Stage the packet before moving paths | `git mv` moves tracked files only. An untracked packet would have stayed behind under the old track |
| Keep this program's own docs on the old name | They record the rename, and the old name is the subject of that record |
<!-- /ANCHOR:decisions -->

---

<!-- ANCHOR:verification -->
## Verification

| Check | Result |
|-------|--------|
| `git ls-files \| grep -c cli-external-orchestration` | 0 |
| `git grep -l -I -i -E 'cli[ _-]?external[ _-]?orchestration'` outside this packet | 0 |
| `find` for any path on disk with the old name | none |
| Tracked symlinks | All resolve except four research scratch links that point outside the repository, which are broken on main too |
| `git diff --cached -M --name-status` | 10,877 R rows |
<!-- /ANCHOR:verification -->

---

<!-- ANCHOR:limitations -->
## Known Limitations

1. **Main has uncommitted cli-opencode and cli-pi roster edits under the old hub path.** They must be committed on main and carried over before this branch merges, or the merge will conflict with the rename.
2. **Generated stores were edited as text, not rebuilt.** The text pass renamed the hub inside them, but their hashes and derived fields still reflect the old content. Phase 004 rebuilds the advisor graph, the compiled routing, the trigger index and the retrieval fixtures.
<!-- /ANCHOR:limitations -->

---


