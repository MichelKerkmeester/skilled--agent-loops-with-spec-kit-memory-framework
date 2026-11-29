---
title: "Implementation Summary"
description: "The advisor skill folder, its identity and its two moved files now carry the new id, with old environment names kept as permanent aliases."
trigger_phrases:
  - "skill folder move and identity implementation summary"
importance_tier: "normal"
contextType: "general"
_memory:
  continuity:
    packet_pointer: "system-skilled-advisor/codebase-conformance/005-rename-to-system-skilled-advisor/001-skill-folder-move-and-identity"
    last_updated_at: "2026-11-29T11:38:17Z"
    last_updated_by: "template-author"
    recent_action: "Phase 001 built and verified"
    next_safe_action: "Start phase 002"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "scaffold-001-skill-folder-move-and-identity"
      parent_session_id: null
    completion_pct: 100
    open_questions: []
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: impl-summary-core | v2.4 -->
# Implementation Summary

<!-- SPECKIT_LEVEL: 3 -->
<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->

---

<!-- ANCHOR:metadata -->
## Metadata
<!-- FILL: Fill the folder name, the completion date and the level. Use the real date. GOOD: `004-rotate-logs-keep`. Completed 2026-10-24. Level 1. WEAK: Folder: TBD. -->

| Field | Value |
|-------|-------|
| **Spec Folder** | 001-skill-folder-move-and-identity |
| **Completed** | 2026-11-29 |
| **Level** | 3 |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:what-built -->
## What Was Built

The advisor skill now lives at `.skilled/skills/system-skilled-advisor` and calls itself `system-skilled-advisor` in its `SKILL.md`, its graph metadata and its package name. The launcher and the OpenCode plugin moved with it, the 11 tracked symlinks point at the new paths, and every pre-rename environment name keeps working through a small alias helper.

### Phase 1: skill-folder-move-and-identity

The folder, the launcher, the plugin and the plugin's runtime test moved with `git mv`, so history follows them. Inside the folder every machine-read file now names the new id, and the environment prefix is `SYSTEM_SKILLED_ADVISOR_`. A process that still exports `SYSTEM_SKILL_ADVISOR_<X>` gets the value copied to the new name at start-up, and a new name that is already set wins. The three kill switches that `hook-flags.cjs` derives from the short `skill-advisor` concern slug keep their spelling.

### Files Changed

| File | Action | Purpose |
|------|--------|---------|
| `.skilled/skills/system-skilled-advisor/` | Moved | Folder, `name`, `skill_id`, package name and 101 machine-read files |
| `.skilled/bin/system-skilled-advisor-launcher.cjs` | Moved and modified | New paths and service name, alias helper called first |
| `.opencode/plugins/system-skilled-advisor.js` | Moved and modified | New plugin id, alias function, legacy config file fallback |
| `.skilled/bin/lib/legacy-advisor-env.cjs` | Created | CommonJS environment alias helper |
| `.skilled/bin/legacy-advisor-env.vitest.ts` | Created | Tests the CommonJS helper |
| `runtime/lib/legacy-env-aliases.ts` | Created | TypeScript alias helper, imported first by the server, the CLI and the projection |
| `runtime/tests/legacy-env-aliases.vitest.ts` | Created | Tests the TypeScript helper |
| `runtime/scripts/skill_advisor.py` | Modified | Python alias block after `import os` |
| 11 tracked symlinks | Retargeted | Point at the new folder and plugin paths |
<!-- /ANCHOR:what-built -->

---

<!-- ANCHOR:how-delivered -->
## How It Was Delivered

The worktree's own daemon was stopped first and the five suites were run for a baseline. The orchestrator did the `git mv` and the symlink retargets. Eight Vibe workers on `deepseek-flash` made the file edits in two waves of four, and each export record read `exit_code` 0 and `outcome` `finished`. The orchestrator then reviewed the diff: every changed line outside the alias helpers is a pure old-to-new rename. The residue, symlink and frozen-file checks ran last.
<!-- /ANCHOR:how-delivered -->

---

<!-- ANCHOR:decisions -->
## Key Decisions

| Decision | Why |
|----------|-----|
| Kill-switch names `SYSTEM_SKILL_ADVISOR_DISABLED`, `_HOOK_DISABLED` and `_PLUGIN_DISABLED` keep their spelling | `hook-flags.cjs` builds them from the concern slug `skill-advisor`, which is the kept short token; phase 002 adds the new spellings as accepted aliases |
| The alias helpers apply on import and are imported first | `projection.ts` reads the environment at module load, so a call after the imports would be too late |
| The legacy socket-directory lookup goes in the IPC bridge, not in each client | The socket path is scoped by a hash under the directory, and the bridge is the one place that computes it |
<!-- /ANCHOR:decisions -->

---

<!-- ANCHOR:verification -->
## Verification

| Check | Result |
|-------|--------|
| Residue over the phase scope | 125 lines, all classed in `scratch/kept-lines.txt` (F2 regenerated, F1 baseline, K3 config fallback) |
| Symlinks | 11 `ok`, 0 `BROKEN` |
| Frozen files | 85 files moved, 0 insertions, 0 deletions |
| `npm run typecheck` in the runtime | exit 0 |
| `node --check` on launcher and plugin | exit 0 |
| Suites against baseline | Not compared yet: phase 004 does that after the rebuilds. A run straight after this phase failed 69 advisor tests, as expected while the outside consumers and `dist/` still point at the old path |
<!-- /ANCHOR:verification -->

---

<!-- ANCHOR:limitations -->
## Known Limitations

1. **The tree does not build or pass its suites until phase 004.** Phase 002 updates the outside consumers and phase 004 rebuilds `dist/`. Until then, do not merge the branch.
<!-- /ANCHOR:limitations -->

---


