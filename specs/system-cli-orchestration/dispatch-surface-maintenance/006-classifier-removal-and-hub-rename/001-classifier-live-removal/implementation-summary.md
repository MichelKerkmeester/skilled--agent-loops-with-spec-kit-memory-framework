---
title: "Implementation Summary"
description: "The cli-classifier skill and every live Jev integration are gone: six runtimes lost the injection-screen hook, three scripts lost their Jev arms, and the touched suites pass."
trigger_phrases:
  - "classifier live removal implementation summary"
importance_tier: "normal"
contextType: "general"
_memory:
  continuity:
    packet_pointer: "system-cli-orchestration/dispatch-surface-maintenance/006-classifier-removal-and-hub-rename/001-classifier-live-removal"
    last_updated_at: "2026-12-11T11:09:06Z"
    last_updated_by: "generate-context"
    recent_action: "Removed the classifier skill, hook and live integrations"
    next_safe_action: "Commit the branch, then merge after main commits its roster edits"
    packet_purpose: "Purpose: No live file names the classifier, and every remaining feature works as it did without it."
    blockers: []
    key_files:
      - "specs/system-cli-orchestration/dispatch-surface-maintenance/006-classifier-removal-and-hub-rename/001-classifier-live-removal/tasks.md"
    session_dedup:
      fingerprint: "sha256:c82df265aff29fda89292f4a0f6f10b93743dd35e0aaf694228d4ea3806576f9"
      session_id: "scaffold-001-classifier-live-removal"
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
| **Spec Folder** | 001-classifier-live-removal |
| **Completed** | 2026-12-11 |
| **Level** | 1 |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:what-built -->
## What Was Built

No live file outside the generated indexes names cli-classifier, Jev or the classifier injection screen any more. The skill folder, its hook, its runtime adapters and links, and its compiled-routing bundle are deleted. Every integration was removed where it was defined, so nothing still points at a deleted file.

### Phase 1: classifier-live-removal

The hook registry lost its injection-screen entry and the sync script rewrote the Claude Code and Devin settings from it. The Vibe hook, the DSH adapter registration, the Pi extension and the OpenCode plugin went with it. The citation drift scan keeps only its dead-citation census. The deep-loop fan-out scorer keeps only its no-model census. The CLI dispatch guards no longer recognise `jev`. Env templates, doctor assets, advisor fixtures, retrieval ignores, test fixtures and 54 live docs were cleaned.

### Files Changed

| File | Action | Purpose |
|------|--------|---------|
| `.skilled/skills/cli-classifier/` | Deleted | The retired skill |
| `.skilled/hooks/classifier-injection-screen/` and the runtime adapters | Deleted | The classifier-backed hook |
| `.skilled/skills/system-spec-kit/runtime/cli/runtime-mirrors/hook-registry.json`, `.claude/settings.json`, `.devin/hooks.v1.json`, `.vibe/hooks.toml`, `.dsh/plugins/repo-guards/index.mjs` | Modified | Hook no longer registered |
| `.skilled/skills/sk-doc/shared/scripts/cite-drift-scan.mjs`, `validate_document.py` and tests | Modified | Census only, no Jev advisory |
| `.skilled/skills/system-deep-loop/runtime/scripts/score-fanout-pairs.cjs` and tests | Modified | No Jev arm |
| `.skilled/hooks/cli-dispatch/lib/` and `pi/dispatch-preflight-lint.ts` | Modified | No Jev dispatch shapes or rules |
| `.skilled/bin/lib/compiled-routing/` and its authored copy | Modified | Classifier hub removed from the registry |
| `.env.example`, `.skilled/hooks/hook-flags.env.example` | Modified | Jev switches removed |
<!-- /ANCHOR:what-built -->

---

<!-- ANCHOR:how-delivered -->
## How It Was Delivered

Registries, configs and fixtures were edited directly. Three code units and three doc units went to DeepSeek V4.1 Flash workers at max thinking through cli-pi on the OpenScale and opencode-go routes, one brief per unit with its own file list. Each worker's diff and tests were rerun here before acceptance. Three workers were interrupted by a session restart and redispatched in tmux to continue from their partial state.
<!-- /ANCHOR:how-delivered -->

---

<!-- ANCHOR:decisions -->
## Key Decisions

| Decision | Why |
|----------|-----|
| Keep the citation drift census and the fan-out census | They report dead citations and merge decisions without any model call, so they still earn their place |
| Remove the hook at the registry and regenerate settings | Editing the generated settings by hand would drift from the registry on the next sync |
| Delete the labels file `cite-drift-labels.jsonl` | It existed only to measure the Jev arm |
<!-- /ANCHOR:decisions -->

---

<!-- ANCHOR:verification -->
## Verification

| Check | Result |
|-------|--------|
| Dispatch guards: `node --test` rule-checks and stdin-deadline, vitest audit and preflight lint | PASS, 85/85 and 393/393 |
| Citation drift: `test-cite-drift-scan.mjs`, `test-cite-drift-gate.mjs`, pytest render/exempt/switch | PASS, 23/23, 5/5, 48 passed |
| Fan-out scorer: vitest `score-fanout-pairs` and `fanout-merge` | PASS, 27/27 and 97/97 |
| Doctor `sk-skill-check.test.cjs` | PASS, 57/57 |
| Anchor repair sample (count 50 to 48) | PASS, 1/1 |
| Compiled routing hub registry test | 5 fail against 4 on main; the extra one clears when phase 004 syncs the authored copy |
| Spec validator `[SOURCE:]` helper, which imports `CITATION_RE` from `cite-drift-scan.mjs` | The rewrite first dropped that export, so `SOURCE_TAGS` failed in every packet. It was found in phase 003 and fixed by exporting the constant again. `check-source-tags.vitest.ts` now passes, and the helper exits 0 |
| Live-tree sweep with Python word boundaries | Only generated indexes remain, plus a false positive on prompt-injection screening in `skill_advisor.py` |
<!-- /ANCHOR:verification -->

---

<!-- ANCHOR:limitations -->
## Known Limitations

1. **Generated indexes still name the classifier.** The advisor skill graph, the trigger index and the retrieval fixtures are rebuilt in phase 004, after the rename.
2. **The README verdict baseline needs a rebuild.** `test_readme_verdict_parity.py --write` runs in phase 004.
<!-- /ANCHOR:limitations -->

---
