---
title: "Implementation Summary: Strip bulk from older review archives"
description: "Older review archives now lose their bulk; the newest stays whole."
trigger_phrases:
  - "review archive retention implementation summary"
importance_tier: "normal"
contextType: "implementation"
_memory:
  continuity:
    packet_pointer: "system-deep-loop/loop-architecture/007-bounded-re-review-loops/009-review-archive-retention"
    last_updated_at: "2026-12-09T17:41:11Z"
    last_updated_by: "generate-context"
    recent_action: "Merged phases 007-009 into main and removed worktree 666"
    next_safe_action: "Run the chat UX re-review under its own packet"
    packet_purpose: "Purpose: A long review chain keeps its evidence without keeping gigabytes of byte copies."
    blockers: []
    key_files:
      - "specs/system-deep-loop/loop-architecture/007-bounded-re-review-loops/009-review-archive-retention/implementation-summary.md"
      - "specs/system-deep-loop/loop-architecture/graph-metadata.json"
    session_dedup:
      fingerprint: "sha256:6dde7436300f8db527b40c25be0497f98fd354ee6ff9fb49e33dd99d92acbfee"
      session_id: "009-review-archive-retention-build"
      parent_session_id: null
    session_ref:
      runtime: "claude"
      sessionId: "ad01e5b5-c3a4-499d-9ac1-753116c08cdb"
      workspace: "/Users/michelkerkmeester/worktrees/public/668-rereview-decision-save"
      savedAt: "2026-12-09T17:41:11Z"
      locatorKind: "transcript_path"
      version: 1
    completion_pct: 100
    open_questions: []
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: impl-summary-core | v2.4 -->
# Implementation Summary: Strip bulk from older review archives

<!-- SPECKIT_LEVEL: 2 -->
<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->

---

<!-- ANCHOR:metadata -->
## Metadata

| Field | Value |
|-------|-------|
| **Spec Folder** | 009-review-archive-retention |
| **Status** | Complete |
| **Completed** | 2026-12-09 |
| **Level** | 2 |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:what-built -->
## What Was Built

Every review restart archived the whole packet, and the audited chat UX review's archive reached 8.8 GB across 26 generations, nearly all of it containment baselines and executor session folders. Older archives now shed that bulk after each restart, and the evidence stays.

### Strip bulk from older review archives

`review-archive-retention.cjs` keeps the newest archive whole, because a refused re-review moves it back, and removes `containment/baseline`, `vibe-home` and `vibe-output` from every older archive, at the packet root and in each lineage. Reports, registries, state logs, iterations, deltas, logs and quarantined evidence stay, and each pruned archive gets a `retention.json` listing what went and how many bytes. The review workflow runs it after the lifecycle archive and any re-review plan, and in the confirm restart path; a failure is logged as a warning.

### Read-only folders, fixed after the first real run

The first run on a real archive, the chat UX review's at round twenty-eight, stopped on `ENOTEMPTY` and freed nothing. Vibe writes its plugin package cache under `vibe-home` as read-only folders, and an entry cannot be removed from a folder its owner may not write to. `makeRemovable` now gives every real folder in a bulk tree owner read, write and search permission before the tree is measured and removed, and leaves symlinks alone. Rerun on the same archive, the script pruned 26 archives and freed 7.34 GiB, from 9.4 GB to 989 MB, and kept the newest archive whole.

### Files Changed

| File | Action | Purpose |
|------|--------|---------|
| `.skilled/skills/system-deep-loop/runtime/scripts/review-archive-retention.cjs` | Created | Retention CLI |
| `.skilled/commands/deep/assets/deep-review.yaml`, `.skilled/commands/deep/assets/compiled/deep-review.contract.markdown` | Modified | Two calls, regenerated contract |
| `.skilled/skills/system-deep-loop/deep-review/references/protocol/loop-protocol.md`, script and test READMEs | Modified | Describe the retention |
| `.skilled/skills/system-deep-loop/runtime/tests/unit/review-archive-retention.vitest.ts` | Created | Five cases, the read-only one added with the fix |
<!-- /ANCHOR:what-built -->

---

<!-- ANCHOR:how-delivered -->
## How It Was Delivered

The cases were written before the script, though not run red first. The bulk paths are the ones the measured archive showed as the weight; quarantine copies stay because they are evidence of a write outside a lineage.
<!-- /ANCHOR:how-delivered -->

---

<!-- ANCHOR:decisions -->
## Key Decisions

| Decision | Why |
|----------|-----|
| Keep the newest archive whole | The re-review plan moves it back on a refusal |
| Strip bulk instead of deleting archives | Reports, registries and state carry the generation chain and its evidence |
| A failure is a warning | Retention frees space; a failed prune must not fail a review |
<!-- /ANCHOR:decisions -->

---

<!-- ANCHOR:verification -->
## Verification

| Check | Result |
|-------|--------|
| Retention cases | PASS: 4 tests |
| Contract drift | PASS: `check-contract-drift.cjs` exit 0 |
| Full runtime suite | PASS: 240 files, 4,151 passed, 11 skipped with phases 007 to 009 applied (baseline 237 and 4,140) |
| Runtime typecheck | PASS: exit 0 |
| Read-only fix, red first | FAIL before: the new case stopped on `ENOTEMPTY`, as the real run did; PASS after: 5 retention tests |
| Full runtime suite after the fix | PASS: 240 files, 4,162 passed, 11 skipped. A first run had one `fanout-run.vitest.ts` failure while seven review lineages loaded the machine; that test passed alone twice and the rerun suite passed whole |
| Real archive after the fix | PASS: 26 archives pruned, 7.34 GiB freed, 9.4 GB to 989 MB, newest kept whole |
<!-- /ANCHOR:verification -->

---

<!-- ANCHOR:limitations -->
## Known Limitations

1. **No case was observed red first.** The three script cases were written before the script existed, but neither they nor the wiring case were run before the change.
2. **First real run failed.** Until the read-only fix, the script had run only on temp archives, and the first real archive showed it freed nothing where Vibe lineages ran. The fix's case was run red first.
<!-- /ANCHOR:limitations -->

---
