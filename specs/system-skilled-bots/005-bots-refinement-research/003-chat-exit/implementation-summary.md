---
title: "Implementation Summary: Phase 3: chat-exit"
description: "Change set A is built and verified: a saved chat line leaves with exit 6 and a quarantined send names its cause."
trigger_phrases:
  - "chat exit implementation summary"
importance_tier: "normal"
contextType: "general"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/005-bots-refinement-research/003-chat-exit"
    last_updated_at: "2026-12-10T13:06:17Z"
    last_updated_by: "markdown-agent"
    recent_action: "Change set A built and verified, all sixteen tasks passed"
    next_safe_action: "Phase 004 can read this packet as complete, and phase 008 re-reads its bots.cjs line anchors"
    blockers: []
    key_files:
      - ".skilled/bin/bots.cjs"
      - ".skilled/skills/system-skilled-bots/runtime/tests/cli-chat.vitest.ts"
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "scaffold-003-chat-exit"
      parent_session_id: null
    completion_pct: 100
    open_questions:
      - "OQ-2: the lost-claim branch has no spawned-CLI test, accepted as a code read for this phase"
    answered_questions:
      - "OQ-1: the lost-claim sentence changes to say another drain runs the line, decided as change"
      - "OQ-2: the code read in T005 is the check for this phase"
---
<!-- SPECKIT_TEMPLATE_SOURCE: impl-summary-core | v2.4 -->
# Implementation Summary

<!-- SPECKIT_LEVEL: 1 -->
<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->

---

<!-- ANCHOR:metadata -->
## Metadata

| Field | Value |
|-------|-------|
| **Spec Folder** | 003-chat-exit |
| **Completed** | 2026-12-10 |
| **Level** | 1 |
| **Status** | Complete |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:what-built -->
## What Was Built

Change set A is in. A line that `bots chat` has already saved and queued now leaves with exit 6, the code the screen already draws as a waiting notice with an empty draft, so `Enter` no longer queues the same message a second time. A quarantined send now names its cause on one stderr line instead of showing a bare exit code in the status row.

### Phase 3: chat-exit

Three branches of `sendMessage` in `.skilled/bin/bots.cjs` changed. The not-drained branch returns `EXIT_CODES.waiting` instead of `EXIT_CODES.runFailure`. The lost-claim branch does the same, and its sentence now reads `bots: <requestId> was claimed by another drain, which runs it`, so the notice that exit 6 draws on screen reads as a wait rather than jargon. A third addition sits after the `ran` branch and before the final `runFailure` return: when the drained line's outcome is `quarantined`, one `bots: <requestId> quarantined: <reason>` line goes to stderr, in the same words the drain already uses on its own stdout.

Two cases were added to `describe('bots chat')` in `cli-chat.vitest.ts`. The held-line case plants a live claim on an earlier line of the same conversation and proves the new exit code through a spawned CLI. The quarantine cause case runs the `crash` bot and proves the stderr line.

### Files Changed

| File | Action | Purpose |
|------|--------|---------|
| `.skilled/bin/bots.cjs` | Modified | The not-drained and lost-claim returns of `sendMessage` become `waiting`, the lost-claim sentence is reworded, and one quarantine cause line is added before the final return. |
| `.skilled/skills/system-skilled-bots/runtime/tests/cli-chat.vitest.ts` | Modified | Adds `renameSync`, `queueOf` and `entries` to the imports, and adds the held-line and quarantine cause cases at the end of `describe('bots chat')`. |
| `spec.md`, `tasks.md`, `implementation-summary.md` | Modified | This packet's completion records. |
| `graph-metadata.json` | Modified by `repair-derived.cjs` | Re-derives the synopsis fingerprint after the document edits and records the packet as complete. |
<!-- /ANCHOR:what-built -->

---

<!-- ANCHOR:how-delivered -->
## How It Was Delivered

The tasks ran in order in one session. T001 re-read the three return lines at the numbers the packet names. T002 captured the baseline, which was 23 tests passed and 0 failed. T004 to T006 made the three edits to `sendMessage`. T007 to T009 added the imports and the two cases. T010 to T016 ran the whole file, the syntax check, the scope and hygiene checks, the validator and the completion records.

Two things are worth naming. First, the two cases were first written at the end of `describe('chat history verbs')` and then moved into `describe('bots chat')`, where `spec.md` and T008 place them, after the block boundaries were checked with a line listing. T008 and T009 were re-run from the new position and T010 was re-run against the final file. Second, T012's literal expected output could not hold. Its command lists every uncommitted file under `.skilled`, and this worktree carries other phases' uncommitted work plus writes from a concurrent process, so it listed 16 paths. The scope lock itself was checked another way and held: a search of those 16 paths for this phase's own text found the new sentence and the quarantine line only in `.skilled/bin/bots.cjs` and the held-line case only in `cli-chat.vitest.ts`.

The document edits then left the packet's derived metadata stale, which the first validator run reported as a source fingerprint mismatch. `repair-derived.cjs --apply` re-derived `graph-metadata.json` and the next validator run passed with no errors and no warnings. No document changed after that run.
<!-- /ANCHOR:how-delivered -->

---

<!-- ANCHOR:decisions -->
## Key Decisions

| Decision | Why |
|----------|-----|
| Both saved-and-waiting branches return exit 6 | The line is saved and another drain or a later pass runs it, which is what exit 6 already means for a deferred line and what the user guide promises for `--message`. |
| The not-drained branch also covers a line that waits for its not-before time | That path returns no line for the request either, and it is a wait, so exit 6 is right there too. |
| The quarantine cause uses the drain's own words behind the `bots:` prefix | The drain already reports `<id> quarantined: <reason>` on its stdout, so the status row reads the same cause in the same words. |
| The lost-claim sentence changes, per OQ-1 | Exit 6 turns that sentence into the screen's waiting notice, so the old text would have shown as jargon where a wait belongs. |
| The held-line test plants a chat claim that names `manual-ok` and an owner sidecar with the test process pid | The drain holds a later line only when an earlier claim names its conversation, and the owner sidecar makes the claim read as live. Copying the webhook claim from the orphan-triage case would not hold the line. If the claim read as orphaned, the test would fail instead of passing by accident. |
| The TUI is not changed | Exit 6 already draws a waiting notice with no restored draft, so the screen needs no edit. |
<!-- /ANCHOR:decisions -->

---

<!-- ANCHOR:verification -->
## Verification

| Check | Result |
|-------|--------|
| `npx vitest run --no-coverage tests/cli-chat.vitest.ts`, run in `.skilled/skills/system-skilled-bots/runtime`, before the edit | `Tests 23 passed (23)`, 0 failed, exit 0. This is the baseline. |
| The same command, after the edit | `Tests 25 passed (25)`, 0 failed, exit 0. That is the baseline plus the two new cases. |
| `npx vitest run --no-coverage tests/cli-chat.vitest.ts -t 'held behind a live claim'` | `Tests 1 passed | 24 skipped`, 0 failed. The case asserts status 6, empty stdout, `was not drained` on stderr, no run record and one entry left in the inbox. |
| `npx vitest run --no-coverage tests/cli-chat.vitest.ts -t 'names its quarantine cause'` | `Tests 1 passed | 24 skipped`, 0 failed. The one-match assertion could only pass if the quarantined branch was reached and wrote exactly one cause line. |
| `node --check .skilled/bin/bots.cjs` | Printed `OK`, exit 0. |
| `git diff -U0 -- .skilled/bin/bots.cjs \| grep -c -E 'C1\|R13\|OQ-\|REQ-\|SC-'` | Printed 0, so the new code and comment carry no ephemeral id. |
| `git diff --name-only -- .skilled` | Listed 16 paths, not the two this phase changed, because the worktree carries other phases' uncommitted work and a concurrent process writes there. A search of those paths for this phase's own text found it only in the two files `spec.md` names. See "How It Was Delivered". |
| `node .skilled/skills/system-spec-kit/runtime/cli/spec/repair-derived.cjs --folder specs/system-skilled-bots/005-bots-refinement-research/003-chat-exit --apply` | Printed `repaired 1` and `failed=0`, exit 0. The first validator run after the document edits failed on a source fingerprint mismatch, which is the signal that derived metadata is stale, and this is the fix the validator names. |
| `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh specs/system-skilled-bots/005-bots-refinement-research/003-chat-exit --strict` | `RESULT: PASSED`, 0 errors, 0 warnings, exit 0, run after the repair and after the last document edit. |
| `grep -c` for the scaffold placeholder token on this file | Printed 0. |
<!-- /ANCHOR:verification -->

---

<!-- ANCHOR:limitations -->
## Known Limitations

1. **The lost-claim branch has no spawned-CLI test.** The CLI assigns the request id at enqueue, so no test can plant the competing claim before the send starts. Its check is the code read in T005, which `spec.md` OQ-2 records as accepted for this phase. A later phase could add a test seam.
2. **A quarantine cause can be hidden in one rare case.** The screen reads only the first `bots:` line on stderr. If the last-chat record fails to write, its warning prints before the cause, so the notice names the warning instead. This needs that record write to fail.
3. **Phase 008 must re-read its line anchors.** This change adds two lines inside `sendMessage`, so the `bots.cjs` line numbers that `ARCHITECTURE.md` cites below this function move by two. `spec.md` section 6 records the dependency.
<!-- /ANCHOR:limitations -->

---
