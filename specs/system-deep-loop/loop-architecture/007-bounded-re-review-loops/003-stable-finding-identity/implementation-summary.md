---
title: "Implementation Summary: Stable finding identity across lineage rows"
description: "The review merge now reports distinct active findings beside raw rows."
trigger_phrases:
  - "stable finding identity implementation summary"
importance_tier: "normal"
contextType: "implementation"
_memory:
  continuity:
    packet_pointer: "system-deep-loop/loop-architecture/007-bounded-re-review-loops/003-stable-finding-identity"
    last_updated_at: "2026-12-09T15:00:00Z"
    last_updated_by: "claude-opus"
    recent_action: "Built and verified distinct finding identity in the review merge"
    next_safe_action: "Build phase 004-bounded-re-review-mode"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "003-stable-finding-identity-build"
      parent_session_id: null
    completion_pct: 100
    open_questions: []
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: impl-summary-core | v2.4 -->
# Implementation Summary: Stable finding identity across lineage rows

<!-- SPECKIT_LEVEL: 2 -->
<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->

---

<!-- ANCHOR:metadata -->
## Metadata

| Field | Value |
|-------|-------|
| **Spec Folder** | 003-stable-finding-identity |
| **Status** | Complete |
| **Completed** | 2026-12-09 |
| **Level** | 2 |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:what-built -->
## What Was Built

When four lineages file the same defect under four ids, the merged registry now says so: it still lists four active P1 rows, and it also reports one distinct P1. Round-over-round progress checks read the distinct count, so repeats stop looking like a loop that is not converging.

### Stable finding identity across lineage rows

A new helper groups active findings into identities. Two rows share one when they name the same file and their titles share at least half their content words, after filler words are removed. Each identity gets a key hashed from its file and the words of its first title in sort order, so the key does not move when rows arrive in another order. The merge adds `distinctActiveP0`, `distinctActiveP1`, `distinctActiveP2` and `findingIdentities` to the merged registry, and `distinct_active_p0` and `distinct_active_p1` to its stdout summary. The verdict still reads raw counts.

### Files Changed

| File | Action | Purpose |
|------|--------|---------|
| `.skilled/skills/system-deep-loop/runtime/lib/deep-loop/finding-identity.cjs` | Created | Identity grouping and distinct counts |
| `.skilled/skills/system-deep-loop/runtime/scripts/fanout-merge.cjs` | Modified | Distinct counts and identities in the review merge output |
| `.skilled/skills/system-deep-loop/runtime/tests/unit/finding-identity.vitest.ts` | Created | Six grouping cases |
| `.skilled/skills/system-deep-loop/runtime/tests/unit/fanout-merge.vitest.ts` | Modified | One merge-level case |
| Runtime lib and test READMEs, fan-out feature catalog | Modified | Describe the module and the fields |
<!-- /ANCHOR:what-built -->

---

<!-- ANCHOR:how-delivered -->
## How It Was Delivered

The module was written and measured on all 26 archived rounds of the audited run before the merge used it. Every group with more than one row was printed and read: each was a rewording of one defect. Round 14 went from 11 raw to 8 distinct P1, round 18 from 5 to 3 and round 22 from 4 to 2. The tests went in next, the merge case failed, then the merge wiring made it pass.
<!-- /ANCHOR:how-delivered -->

---

<!-- ANCHOR:decisions -->
## Key Decisions

| Decision | Why |
|----------|-----|
| Group by same file plus title overlap of 0.5 | The four AC-003 rewordings overlap at 0.83 to 0.91, and the distinct findings on that file share one word. Body text differs between lineages, so a body key would not join them |
| Distinct counts sit beside raw counts, and the verdict keeps raw | A grouping mistake must never lower the count the release verdict reads. Only progress checks use the distinct count |
| Untitled rows never join | With no title there is nothing to compare, and joining them could hide a real finding |
<!-- /ANCHOR:decisions -->

---

<!-- ANCHOR:verification -->
## Verification

| Check | Result |
|-------|--------|
| Identity and merge-family tests | PASS: 7 files, 122 tests |
| Full runtime suite | PASS: 234 files, 4,120 passed, 11 skipped (baseline 232 and 4,103) |
| Runtime typecheck | PASS: exit 0 |
| Archive measurement over 26 rounds | Round 14: 11 raw, 8 distinct P1. No multi-row group joins distinct defects |
<!-- /ANCHOR:verification -->

---

<!-- ANCHOR:limitations -->
## Known Limitations

1. **Rewordings below the threshold stay apart.** A reviewer who renames a finding with mostly new words files a new identity. The count then stays as high as the raw count, never lower.
2. **Identity is per round.** Keys are stable for the same rows, but nothing joins an identity in one generation to its rewording in the next. The bounded re-review mode compares counts, not keys.
<!-- /ANCHOR:limitations -->

---
