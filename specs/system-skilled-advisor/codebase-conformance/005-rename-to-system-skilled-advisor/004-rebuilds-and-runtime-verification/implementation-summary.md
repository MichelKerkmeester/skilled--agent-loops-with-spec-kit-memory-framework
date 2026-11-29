---
title: "Implementation Summary"
description: "The renamed tree is rebuilt and green on every suite; live sessions, the push and the primary daemon remain for the operator."
trigger_phrases:
  - "rebuilds and runtime verification implementation summary"
importance_tier: "normal"
contextType: "general"
_memory:
  continuity:
    packet_pointer: "system-skilled-advisor/codebase-conformance/005-rename-to-system-skilled-advisor/004-rebuilds-and-runtime-verification"
    last_updated_at: "2026-11-29T11:38:27Z"
    last_updated_by: "template-author"
    recent_action: "Phase 004 in-tree work built and verified"
    next_safe_action: "Operator: live sessions, push and CI, primary daemon stop"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "scaffold-004-rebuilds-and-runtime-verification"
      parent_session_id: null
    completion_pct: 85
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
<!-- FILL: Fill the folder name, the completion date and the level. Use the real date. GOOD: `004-rotate-logs-keep`. Completed 2026-10-24. Level 1. WEAK: Folder: TBD. -->

| Field | Value |
|-------|-------|
| **Spec Folder** | 004-rebuilds-and-runtime-verification |
| **Completed** | 2026-11-29 |
| **Level** | 2 |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:what-built -->
## What Was Built

The renamed tree is rebuilt and green. Both runtimes compile, the advisor graph serves `system-skilled-advisor` at generation 5, and every host's prompt hook delivers a brief naming it. All five suites pass at or above the baseline. The remaining work is outside the tree: live sessions, the push and the primary checkout's daemon.

### Phase 4: rebuilds-and-runtime-verification

The rebuild turned up four defects the rename had caused, and each was fixed at its source:

- The launcher now falls back to an inline alias rule when it runs copied without `lib/`, as it already did for its bridge.
- A test fixture now copies the env helper beside the bridge.
- A pin on the kill-switch list length moved from 10 to 13 to match the three alias spellings added in phase 002.
- The spec-kit dist was rebuilt. Its compiled shims still pointed at the old folder.

The pass also found three frozen files the prose pass had renamed, all restored from the base: two copies of historical spec docs in `anchor-repair-sample` and one fixture copy of a historical sk-git tree. Two derived files were regenerated: the AGENTS.md manifest, whose stale offsets were left by the line 64 edit, and the command-routing baseline, which changed in renamed rows and its corpus hash only.

### Files Changed

| File | Action | Purpose |
|------|--------|---------|
| `.skilled/bin/system-skilled-advisor-launcher.cjs` | Modified | Alias rule falls back inline when `lib/` is absent |
| `runtime/tests/launcher-bootstrap.vitest.ts` | Modified | Kill-switch list length is 13 |
| `runtime/tests/skill-advisor-launcher-orphan-reaping.vitest.ts` | Modified | Fixture carries the env helper |
| `runtime/scripts/routing-accuracy/command-routing-baseline.json` | Regenerated | Renamed rows and corpus hash |
| `runtime/scripts/skill-graph.json`, trigger index and its three sidecars | Regenerated | New id |
| `.skilled/commands/doctor/assets/agents-md-manifest.json` | Regenerated | Offsets and hashes after the line 64 edit |
| `anchor-repair-sample/` (2 files), `sk-skill-convert` sk-git fixture | Restored | Frozen copies keep their historical text |
<!-- /ANCHOR:what-built -->

---

<!-- ANCHOR:how-delivered -->
## How It Was Delivered

The orchestrator ran the rebuilds in the planned order, then the five suites against the phase 001 baseline. It fixed each new failure and reran all five from the final state. The doctor checks ran in their check-only forms. Each host's hook file was called headless with the new names and with a legacy env override.
<!-- /ANCHOR:how-delivered -->

---

<!-- ANCHOR:decisions -->
## Key Decisions

| Decision | Why |
|----------|-----|
| Re-capture the command-routing baseline instead of keeping it frozen | The test compares live routing to it, and the only rows that moved are the renamed ones |
| Rebuild the spec-kit runtime as well | Its compiled shims carry the advisor path, and a stale dist would silence the brief on four hosts |
| Phase stays In Progress | AC-003 and AC-005 are Met with operator rulings Q011, Q013 and Q014; the primary daemon stop and the merge are still the operator's |
<!-- /ANCHOR:decisions -->

---

<!-- ANCHOR:verification -->
## Verification

| Check | Result |
|-------|--------|
| Advisor runtime suite | 3564 passed, 4 skipped (baseline 3558 passed) |
| Spec-kit runtime suite | 1378 passed, 11 skipped (same as baseline) |
| `.skilled/bin`, plugins, doctor | 103/103, 595/595, 1723/1723 (doctor baseline had 6 failures) |
| Typecheck | exit 0 |
| Graph freshness, agents-md, 15 of 16 mirror checkers | clean; Codex approval warns for this unapproved worktree path only |
| Headless briefs on Claude, Codex, Cursor, Devin, Pi, Vibe, DSH | brief naming `system-skilled-advisor`, with new and legacy env |
| Residue | every line classed, 0 unclassed |
| Comment scan | 0 |
<!-- /ANCHOR:verification -->

---

<!-- ANCHOR:limitations -->
## Known Limitations

1. **Live sessions not run.** A headless call proves each hook file, not each host's loader. Six interactive sessions remain after the merge.
2. **No push, no CI result.** T017 waits on the operator's go-ahead.
3. **Primary daemon still runs the old launcher.** It has to be stopped and its graph DB backed up before the merge lands (`scratch/primary-daemon.txt`).
4. **Commit hook reads the primary checkout.** The global `pre-commit` links to the primary checkout's copy, which names the old card-sync guard path until the merge. Commits on this branch ran the guard by hand and set `SPECKIT_SKIP_CARD_SYNC=1`.
<!-- /ANCHOR:limitations -->

---


