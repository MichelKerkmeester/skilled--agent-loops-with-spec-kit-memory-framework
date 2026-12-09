---
title: "Implementation Summary"
description: "An ended session's answers can now be adopted into a named packet, and the matcher consumes them by the source key the written record names."
trigger_phrases:
  - "orphan session adopt implementation summary"
importance_tier: "normal"
contextType: "general"
_memory:
  continuity:
    packet_pointer: "hooks-plugins-extensions/decision-capture/001-decision-capture/017-orphan-session-adopt"
    last_updated_at: "2026-12-09T06:52:19Z"
    last_updated_by: "generate-context"
    recent_action: "Matcher consumes by source key; fdd43528 cleared from the AI Systems scan"
    next_safe_action: "Commit the Skilled changes once the operator approves"
    packet_purpose: "Purpose: An operator can name an ended session and a packet, and one documented save writes that session's answers there and stops the scan from listing them."
    blockers: []
    key_files:
      - ".skilled/commands/speckit/save.md"
      - ".skilled/skills/system-spec-kit/runtime/lib/continuity/decision-table-matcher.ts"
      - ".skilled/skills/system-spec-kit/runtime/cli/continuity/match-decision-table.ts"
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "scaffold-017-orphan-session-adopt"
      parent_session_id: null
    session_ref:
      runtime: "claude"
      sessionId: "54adbd39-f3c4-40f7-9ff5-7ea510705cba"
      workspace: "/Users/michelkerkmeester/MEGA/Development/Skilled"
      savedAt: "2026-12-09T06:52:19Z"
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
<!-- FILL: Fill the folder name, the completion date and the level. Use the real date. GOOD: `004-rotate-logs-keep`. Completed 2026-10-24. Level 1. WEAK: Folder: TBD. -->

| Field | Value |
|-------|-------|
| **Spec Folder** | 017-orphan-session-adopt |
| **Completed** | 2026-12-09 |
| **Level** | 1 |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:what-built -->
## What Was Built

You can now adopt the answers of a session that ended without a save: name the session and the packet, and `/speckit:save` lists that session's answers from its transcript and writes them into the packet. When the queue lives under another project, one consume run from that project clears the answers from its orphan scan.

### Phase 17: orphan-session-adopt

The save command already listed orphaned sessions but wrote none of their answers. Step 3 of its section 4 now says how to adopt one, and what to run when the packet sits in a nested repository whose project is not the one that holds the queue.

That last step needed a code change. The matcher compared each queued answer with the answer column of a hand-written table, and a record the writer produced has no such column. It does name each answer's queue key in a `<!-- source: <key> -->` line under its appendix id, so the matcher now reads those lines and matches an exact key before any scoring.

### Files Changed

| File | Action | Purpose |
|------|--------|---------|
| `.skilled/commands/speckit/save.md` | Modified | The adopt route and the consume step in section 4, step 3 |
| `.skilled/skills/system-spec-kit/runtime/lib/continuity/decision-table-matcher.ts` | Modified | `parseSourceKeys`, and a `sourceIds` match that runs before scoring |
| `.skilled/skills/system-spec-kit/runtime/cli/continuity/match-decision-table.ts` | Modified | Passes the record's source keys to the matcher |
| `.skilled/skills/system-spec-kit/runtime/api/index.ts` | Modified | Exports `parseSourceKeys` |
| `.skilled/skills/system-spec-kit/runtime/cli/tests/match-decision-table.vitest.ts` | Modified | A writer record outside the project root, matched by key and consumed |
| `.skilled/skills/system-spec-kit/runtime/cli/tests/decision-table-matcher.vitest.ts` | Modified | The parser ignores a source line outside a `Qnnn` heading |
<!-- /ANCHOR:what-built -->

---

<!-- ANCHOR:how-delivered -->
## How It Was Delivered

The save command change came first, then session fdd43528 was adopted through it. The writer put 2 decisions into Muesli packet 006 and 4 into packet 007. The scan from the AI Systems root still listed the session, so the matcher change followed. Its CLI test failed first with `1 pending no row`, then passed after the change and both builds (`runtime` and `runtime/cli`). The consume run from the AI Systems root then cleared fdd43528.
<!-- /ANCHOR:how-delivered -->

---

<!-- ANCHOR:decisions -->
## Key Decisions

| Decision | Why |
|----------|-----|
| Match by source key, not a new writer option | The record already names each key, so the matcher can prove the match without writing anything new, and the existing `--release` undoes a wrong consume |
| The key match runs before scoring and wins | An exact key is proof the record holds that answer, which no answer, topic or option overlap can outrank |
| ea1d6c8f stays unsaved | Its one answer is a commit-scope process question, and the operator chose "Don't save it" |
<!-- /ANCHOR:decisions -->

---

<!-- ANCHOR:verification -->
## Verification

| Check | Result |
|-------|--------|
| New CLI test before the change | Failed: `1 pending no row` where `1 Q002 1.00` was expected |
| `npx vitest run cli/tests/match-decision-table.vitest.ts cli/tests/decision-table-matcher.vitest.ts --config ../vitest.config.ts` | 27 of 27 passed |
| `npm test` in `system-spec-kit/runtime` | Exit 0: `test:cli` 2781 passed and 20 skipped in 213 files, `test:core` 1378 passed and 11 skipped in 93 files, 0 failed |
| `validate_document.py` on `save.md` | `VALID`, 0 issues |
| Dry run from the AI Systems root, fdd43528 against packets 006 and 007 | `consumed 2, refused 0, pending 4` and `consumed 4, refused 0, pending 2`: the six answers split with none left over |
| `--apply` for both records, then `--scan-orphans` | 0 lines for fdd43528 |
<!-- /ANCHOR:verification -->

---

<!-- ANCHOR:limitations -->
## Known Limitations

1. **The consume step is a separate run.** The save writes the record under the packet's project and does not touch the queue's project. Run `match-decision-table.js --session <id> --record <path> --apply` from the queue's project after the save, as `save.md` says. Session 0207b86a, saved on 2026-12-08, still needs that run: 8 of its 13 answers match packet 015's record by key.
<!-- /ANCHOR:limitations -->

---


