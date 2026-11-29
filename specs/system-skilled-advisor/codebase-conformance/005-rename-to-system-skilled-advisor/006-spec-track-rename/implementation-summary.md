---
title: "Implementation Summary"
description: "The advisor spec track now lives at specs/system-skilled-advisor. Every packet records its new path, the history inside it reads as it did, and the trigger index and cite-drift redirects know the move."
trigger_phrases:
  - "spec track rename implementation summary"
importance_tier: "normal"
contextType: "implementation"
_memory:
  continuity:
    packet_pointer: "system-skilled-advisor/codebase-conformance/005-rename-to-system-skilled-advisor/006-spec-track-rename"
    last_updated_at: "2026-11-29T20:24:00Z"
    last_updated_by: "claude-opus"
    recent_action: "Moved the track, rewrote its locators and verified the counts"
    next_safe_action: "Operator decides the push and merge, then rebuilds specs/descriptions.json on main"
    blockers: []
    key_files:
      - "scratch/rewrite-track-locators.mjs"
      - "scratch/rg/check.sh"
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "006-spec-track-rename"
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
| **Spec Folder** | 006-spec-track-rename |
| **Completed** | 2026-11-29 |
| **Level** | 2 |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:what-built -->
## What Was Built

The advisor spec track moved from `specs/system-skill-advisor/` to `specs/system-skilled-advisor/`, so the track now carries the skill's name. Each packet records where it lives now, and everything that records past work still reads as written.

### Phase 6: spec-track-rename

One `git mv` moved 14,854 files. `scratch/rewrite-track-locators.mjs` then rewrote the identity fields of 326 `description.json` and 326 `graph-metadata.json` files and the `packet_pointer` line of 964 packet-level documents. It matches a whole value or a leading `system-skill-advisor/` prefix only, so packet names such as `006-system-skill-advisor-package-extraction` stay. `repair-derived.cjs` then re-derived 309 packets' graph metadata. Outside the track, the trigger index set was rebuilt and one redirect row was added.

### Files Changed

| File | Action | Purpose |
|------|--------|---------|
| `specs/system-skill-advisor/` to `specs/system-skilled-advisor/` | Moved | The track, 14,854 files |
| `specs/system-skilled-advisor/**/description.json`, `**/graph-metadata.json` | Modified | Identity fields, then re-derived fingerprints |
| 991 packet-level documents | Modified | `packet_pointer` line only: 964 by the rewrite, 27 `scaffold/` pointers by `repair-derived.cjs` |
| `.skilled/skills/sk-doc/scripts/tests/code-folder/baseline-readme-verdicts.json` | Modified | Eight moved README paths |
| `.skilled/skills/system-spec-kit/runtime/data/trigger-index.json` and three `retrieval/fixtures/` sidecars | Regenerated | `generate-trigger-index.mjs` |
| `.skilled/skills/sk-doc/shared/scripts/cite-drift-redirects.json` | Modified | One derived row from `specs/system-skill-advisor/` to `specs/system-skilled-advisor/` |
| `../spec.md` | Modified | Phase map row for this phase |
<!-- /ANCHOR:what-built -->

---

<!-- ANCHOR:how-delivered -->
## How It Was Delivered

Commits on `worktrees/599-rename-skilled-advisor-spec-track`, in order: `bacfb68a00d` adds this phase and the baseline, `676df2ee7d3` moves the track and rewrites its locators, `b15cbe77c74` rebuilds the trigger index, and `9c9df991867` adds the redirect row. The closeout commit carries these documents. Before the move, the parent's recursive strict validate, the README parity test and both vitest files passed in this worktree. After it, all of them passed again, and `scratch/rg/check.sh` compared every count with `e74f59b5ce3`. Nothing was pushed.
<!-- /ANCHOR:how-delivered -->

---

<!-- ANCHOR:decisions -->
## Key Decisions

| Decision | Why |
|----------|-----|
| Prefix and exact-match rewrite only | Packet names contain the old id and must stay as they are |
| Rewrite pointers in every packet-level document, not only the ones the precedent `33a389caa0a` reached | The precedent left 78 packet-level pointers on the old track, in 37 goals, 29 acceptance criteria and 12 decision records, and those are live locators too |
| Also rewrite `last_active_child_id`, manual edge ids and the track-root identity fields | Each names a packet's location; the precedent left the track root's own record on the old name |
| Leave `specs/descriptions.json` for a rebuild on `main` | Its producer stamps every row from file times. In a fresh worktree all files carry the checkout time, so a rebuild here rewrote 5,271 unrelated rows and was reverted |
| Leave `relocation-ledger.json` | It records `relocate.mjs` batches, and this move did not run through `relocate.mjs` |
| Leave the anchor-repair sample and the deep-loop closeout test | Both hold frozen strings their tests never read from disk, and both suites pass unchanged |
<!-- /ANCHOR:decisions -->

---

<!-- ANCHOR:verification -->
## Verification

| Check | Result |
|-------|--------|
| `validate.sh` on the parent, `--strict --recursive` | PASS, seven `RESULT: PASSED` lines, `scratch/evidence.txt` |
| Rewrite dry run after apply | PASS, every count 0 |
| `repair-derived.cjs --roots specs/system-skilled-advisor` after apply | PASS, `inspected=315 repairable=0 failed=0` |
| `generate-trigger-index.mjs --check` | PASS, exit 0 |
| `test_readme_verdict_parity.py` | PASS, `diff_entries=0` |
| `anchor-repair-sample.vitest.ts`, `synthesis-closeout-refinements.vitest.ts` | PASS, 1 and 4 tests |
| Historical counts, `scratch/rg/after-counts.txt` | PASS, outside `specs/` 91 and 91, other tracks 19,936 and 19,936, inside the track 26,643 and 26,643 |
<!-- /ANCHOR:verification -->

---

<!-- ANCHOR:limitations -->
## Known Limitations

1. **The description cache still lists the old paths.** `specs/descriptions.json` holds 308 rows under `system-skill-advisor/`. A caller of `ensureDescriptionCache` rebuilds it when it finds the folder list stale, and the rebuild on `main` after the merge is `node --input-type=module -e 'import {pathToFileURL} from "node:url"; const {ensureDescriptionCache} = await import(pathToFileURL(process.argv[1]).href); ensureDescriptionCache([process.argv[2]]);' "$PWD/.skilled/skills/system-spec-kit/runtime/dist/lib/search/folder-discovery.js" "$PWD/specs"`. That run also rewrites `lastUpdated` in packet `description.json` files, so commit only `specs/descriptions.json`.
2. **Sixteen graph-metadata files lost rename detection.** Their rewritten content differs too much from the old file, so git records an add and a delete. `git log --follow -M30%` still traces them.
3. **The parent's REQ-006 predates this phase.** Its check expects `specs/` to show only zero-line renames, which this approved phase changes on purpose.
<!-- /ANCHOR:limitations -->

---
