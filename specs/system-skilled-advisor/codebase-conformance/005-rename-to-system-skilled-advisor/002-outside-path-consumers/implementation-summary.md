---
title: "Implementation Summary"
description: "Outside consumers of the advisor now use the new name, and the IPC layer still finds daemons started under the old one."
trigger_phrases:
  - "outside path consumers implementation summary"
importance_tier: "normal"
contextType: "general"
_memory:
  continuity:
    packet_pointer: "system-skilled-advisor/codebase-conformance/005-rename-to-system-skilled-advisor/002-outside-path-consumers"
    last_updated_at: "2026-11-29T11:38:26Z"
    last_updated_by: "template-author"
    recent_action: "Phase 002 built and verified"
    next_safe_action: "Start phase 003"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "scaffold-002-outside-path-consumers"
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
<!-- FILL: Fill the folder name, the completion date and the level. Use the real date. GOOD: `004-rotate-logs-keep`. Completed 2026-10-24. Level 1. WEAK: Folder: TBD. -->

| Field | Value |
|-------|-------|
| **Spec Folder** | 002-outside-path-consumers |
| **Completed** | 2026-11-29 |
| **Level** | 2 |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:what-built -->
## What Was Built

Every machine-read file outside the skill folder now points at `system-skilled-advisor`: CI, `.gitignore`, the hooks of each runtime, the doctor and create commands, the build freshness registry and the guards. The IPC layer uses the new socket directory and service id and still finds a daemon that an older checkout started under the old ones.

### Phase 2: outside-path-consumers

A client that asks the bridge with `preferExisting` gets a socket an older daemon bound under `/tmp/system-skill-advisor` when the new directory has none. The bridge accepts both service ids. The cleanup scripts match both launcher names, so they still sweep daemons from older checkouts. `hook-flags.cjs` honours the new spellings of the three kill switches beside the kept ones, and the MCP route guard exempts both underscore tokens.

### Files Changed

| File | Action | Purpose |
|------|--------|---------|
| `.skilled/bin/lib/launcher-ipc-bridge.cjs` | Modified | New defaults, both service ids, legacy socket lookup |
| `.skilled/bin/skill-advisor.cjs` | Modified | New root, env alias helper first |
| `system-spec-kit/shared/ipc/socket-server.ts` | Modified | New default socket directory |
| `.skilled/bin/launcher-ipc-bridge-legacy-names.vitest.ts` | Created | Tests both ids and the legacy socket lookup |
| `.skilled/hooks/shared/hook-flags.cjs` | Modified | New kill-switch spellings accepted |
| `.skilled/scripts/orphan-mcp-sweeper.sh`, `session-cleanup.sh` | Modified | Match old and new launcher names |
| `.github/`, `.gitignore`, hooks, doctor and create commands, guards | Modified | New root path and env names |
| `.opencode/plugins/tests/system-skilled-advisor.test.cjs` | Moved | Plugin test follows the plugin |
| `sk-doc/scripts/tests/code-folder/*.json` | Modified | Live-root rows only |
<!-- /ANCHOR:what-built -->

---

<!-- ANCHOR:how-delivered -->
## How It Was Delivered

Four Vibe workers on `deepseek-flash` ran in parallel on non-overlapping files: the IPC protocol fallbacks, the guards and cleanup scripts, the mechanical consumers and the tests. Each export record read `exit_code` 0 and `outcome` `finished`. The orchestrator reviewed every changed line that is not a pure rename, fixed one sweep test to cover both DB_DIR names, put back one spec-track fixture path the mechanical replace had changed, and then ran the residue, syntax, ignore and targeted test checks.
<!-- /ANCHOR:how-delivered -->

---

<!-- ANCHOR:decisions -->
## Key Decisions

| Decision | Why |
|----------|-----|
| The legacy socket lookup is opt-in through `preferExisting` | Only clients look for an existing daemon; a launcher choosing where to bind must never land in the old directory |
| Cleanup matchers accept both launcher names | A daemon started from an older checkout keeps the old name until it exits |
| The verdict baseline got a path-only edit instead of a full `--write` | A full rewrite also changed hundreds of unrelated stale rows, outside this packet's scope |
<!-- /ANCHOR:decisions -->

---

<!-- ANCHOR:verification -->
## Verification

| Check | Result |
|-------|--------|
| Residue over the phase scope | 111 lines, all classed in `scratch/kept-lines.txt` |
| `node --check`, `bash -n`, YAML and `jq` on every edited file | all exit 0 |
| `git check-ignore` on the new dist and database paths | exit 0 |
| Bridge and env alias tests | 2 files, 8 tests passed |
| `hook-flags` and route-guard tests | 33 passed, 0 failed |
| Added code lines naming a packet label | 0 |
<!-- /ANCHOR:verification -->

---

<!-- ANCHOR:limitations -->
## Known Limitations

1. **The full suites are compared in phase 004.** `dist/` is still built from the old paths, so a suite run before the rebuild says nothing about this phase.
<!-- /ANCHOR:limitations -->

---


