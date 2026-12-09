---
title: "Implementation Summary"
description: "The doctor's AGENTS.md check now passes a linked CLAUDE.md or other runtime copy only when the link reaches this repository's root document. A link to another repository's AGENTS.md, or a dangling one, is a finding instead of a pass."
trigger_phrases:
  - "agents md link target implementation summary"
importance_tier: "normal"
contextType: "general"
_memory:
  continuity:
    packet_pointer: "system-skilled-doctor/009-flat-consumer-layout/007-agents-md-link-target"
    last_updated_at: "2026-12-09T12:22:24Z"
    last_updated_by: "generate-context"
    recent_action: "Fixed the AGENTS.md link verdict to compare resolved paths, suites green"
    next_safe_action: "Review the diff, then commit when the operator asks"
    packet_purpose: "Purpose: A linked runtime copy passes only when it resolves to the same file as the repository's root document, and every other link is a finding that says why."
    blockers: []
    key_files:
      - ".skilled/commands/doctor/scripts/agents-md-check.cjs"
      - ".skilled/commands/doctor/scripts/tests/agents-md-check.test.cjs"
    session_dedup:
      fingerprint: "sha256:d67b48cbb9bd56150800497420ad427b19b352d0eb3b81101b976d0c2e7af9e0"
      session_id: "scaffold-007-agents-md-link-target"
      parent_session_id: null
    session_ref:
      runtime: "claude"
      sessionId: "37466084-1fc5-40c9-9194-f739dc56d455"
      workspace: "/Users/michelkerkmeester/MEGA/Development/Skilled"
      savedAt: "2026-12-09T12:22:24Z"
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
| **Spec Folder** | 007-agents-md-link-target |
| **Completed** | 2026-12-09 |
| **Level** | 1 |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:what-built -->
## What Was Built
<!-- FILL: Open with the user-visible change in two sentences, then list each changed file. GOOD: `--keep 3` leaves three archives in `logs/archive`. A plain run leaves all ten. WEAK: Implemented the feature. -->

`/doctor:agents-md` no longer tells you a linked `CLAUDE.md` is fine just because its target is named `AGENTS.md`. A link to another repository's `AGENTS.md` is now a `symlink elsewhere` finding, and a link to a file that does not exist is a `broken symlink` finding.

### Phase 7: agents-md-link-target

The check resolves the link and the root document through every link on the way and passes only when both reach the same file. A chain that ends at your root document still passes, whatever its text, so a project that links `CLAUDE.md` into a framework checkout whose `AGENTS.md` is the same file keeps its pass.

### Files Changed

| File | Action | Purpose |
|------|--------|---------|
| `.skilled/commands/doctor/scripts/agents-md-check.cjs` | Modified | The symbolic-link branch of `copyVerdict` compares resolved paths through a new `realpathOrNull` helper |
| `.skilled/commands/doctor/scripts/tests/agents-md-check.test.cjs` | Modified | A case for a link into another repository and a case for a dangling link |
<!-- /ANCHOR:what-built -->

---

<!-- ANCHOR:how-delivered -->
## How It Was Delivered
<!-- FILL: Name the commands that proved it and the order they ran. GOOD: Ran `--keep 3` and a plain run, then the suite. All three passed. WEAK: Tested and shipped. -->

Three scratch repositories showed the bug first: `good`, `foreign` and `dangling` each reported `PASS` for `CLAUDE.md`. The two new cases went in next and failed on the unchanged checker with `actual: 'PASS'`, `expected: 'FINDING'`, while the other 44 passed. The fix followed, then the focused suite, the scratch repositories, the whole doctor suite, `node --check`, the comment-hygiene checker and the sk-code quality gate. Nothing is committed or pushed.
<!-- /ANCHOR:how-delivered -->

---

<!-- ANCHOR:decisions -->
## Key Decisions
<!-- FILL: Write one decision per row. Give the reason, not the label. GOOD: Option over environment variable: one run can pick a different count without editing config. WEAK: Used the best approach. -->

| Decision | Why |
|----------|-----|
| Compare resolved paths, not link text | A relative and an absolute link to the same file are both correct, and a correctly named link to another file is not. Only the resolved path tells them apart. |
| A separate `broken symlink` kind | A dangling link and a link to the wrong file need different repairs, so the finding names which one it is. |
| Extend phase parent 009 | The operator chose to add this as a child of the flat consumer layout packet. |
<!-- /ANCHOR:decisions -->

---

<!-- ANCHOR:verification -->
## Verification
<!-- FILL: Write one check per row with the exact output. GOOD: `ls logs/archive | wc -l` after `--keep 3`: 3. After a plain run: 10. Suite: PASSED. WEAK: All tests pass. -->

| Check | Result |
|-------|--------|
| `node --test agents-md-check.test.cjs`, before the fix | tests 46, pass 44, fail 2; both new cases `actual: 'PASS'`, `expected: 'FINDING'` |
| `node --test agents-md-check.test.cjs`, after | tests 46, pass 46, fail 0 |
| Whole doctor suite, `node --test *.test.cjs` | before tests 1749, pass 1749, fail 0; after tests 1751, pass 1751, fail 0 |
| Scratch repositories, A10 `CLAUDE.md` entry | `good` PASS `symlink`; `foreign` FINDING `symlink elsewhere`; `dangling` FINDING `broken symlink` |
| `node --check agents-md-check.cjs` | exit 0 |
| `check-comment-hygiene.sh` run with `python3` on both files | exit 0, no output |
| `quality-gate.cjs --files` on both files | `NO_BLOCKER_FOUND`, 0 findings |
<!-- /ANCHOR:verification -->

---

<!-- ANCHOR:limitations -->
## Known Limitations

<!-- FILL: Name one real limit and the workaround. GOOD: `--keep` deletes the older archives for good. Copy `logs/archive/` aside first when a run may cut too deep. WEAK: No limitations. -->

1. **No release ships this yet.** The doctor skill version and changelog are unchanged, so consumers such as ai-speckit get the fix only with the next Skilled release and re-pin.
<!-- /ANCHOR:limitations -->

---
