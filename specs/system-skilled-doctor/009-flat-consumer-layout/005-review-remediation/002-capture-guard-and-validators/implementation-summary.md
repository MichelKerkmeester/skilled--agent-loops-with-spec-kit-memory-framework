---
title: "Implementation Summary: 002-capture-guard-and-validators"
description: "A capture now refuses a token-named file by its name only, protectedPaths and every state map refuse the paths their siblings refuse, the adopt allowlist is exported and asserted, a marked-section capture refuses instead of throwing, and pre-commit names only a remedy that works."
trigger_phrases:
  - "capture guard and validators implementation summary"
importance_tier: "normal"
contextType: "implementation"
_memory:
  continuity:
    packet_pointer: "system-skilled-doctor/009-flat-consumer-layout/005-review-remediation/002-capture-guard-and-validators"
    last_updated_at: "2026-12-08T20:30:00Z"
    last_updated_by: "implement-worker"
    recent_action: "Built all 26 tasks; overlay suite 598 of 598, each new test failed before its fix"
    next_safe_action: "Conductor reviews the evidence, commits the phase and runs the continuity save"
    blockers: []
    key_files:
      - ".skilled/commands/doctor/scripts/overlay-engine.cjs"
      - ".skilled/commands/doctor/scripts/tests/overlay-engine-sync.test.cjs"
      - ".skilled/commands/doctor/scripts/tests/overlay-engine-fixes.test.cjs"
      - ".skilled/commands/doctor/scripts/tests/overlay-engine-strict-writes.test.cjs"
      - ".skilled/skills/system-skilled-doctor/references/overlays.md"
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "plan-005-002-capture-guard-and-validators"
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

| Field | Value |
|-------|-------|
| **Spec Folder** | 002-capture-guard-and-validators |
| **Completed** | 2026-12-08 |
| **Level** | 1 |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:what-built -->
## What Was Built

A capture now judges a token-named path by its file name, the way a read does, so a checkout under a folder such as `tokenizer-service` captures again and `design-tokens/readme.md` is captured like any other file. Around that guard, five smaller fixes landed and one finding closed with evidence alone.

### 002-capture-guard-and-validators

- `isCaptureRestricted` tests each path with `isTokenName`, which reads the base name. The `.env` test and the exact-record escape are unchanged.
- `protectedPathsFor` refuses a value holding a backslash or a null byte, or one `path.win32.isAbsolute` accepts, with its existing "is not a path inside the entry" refusal.
- `loadState` refuses a key in `links`, `items`, `sets` and `keys` that holds a backslash or a null byte, is absolute in either dialect, or whose `path.posix.normalize` form is `.`, `..` or starts with `../`. A bad key reads `sync-state.json has an invalid <link|item|set|key> entry: <key>`. Those maps are keyed by a path as the manifest spells it, so a key such as `./baseline.json` that the engine wrote itself loads again. The `files` map, keyed by the normalized path, keeps its stricter segment test and gains the same checks.
- `isRefusedAdoptName` is exported, and `references/overlays.md` names the seven extensions adopt takes for a token-named file.
- `classifyDestination` reads a marked-section destination that holds the entry's base copy as `overlay-edited`. `analyze` reads the base copy and passes it in as `baseBytes`, beside `upstreamBytes`.
- `captureUnderLock` turns a `live file is missing ...` error from `extractMarkedSection` into a `refuse:` line, a reason line and a `Next:` line that reruns the capture, with exit 2. Any other error is rethrown.
- `commandPreCommit` prints only `Next: drop it: git -C <tree> restore --staged -- <path>` for a path `isRefusedAdoptName` refuses, with a reason line that says why adopt is not offered.
- The case-containment finding closed with no code change. On the final engine, `scratch/token-and-case-probe.test.cjs` printed:

```text
BELOW STATUS code=1 escapes=false
ROOT-CASE STATUS code=1 escapes=false
```

### Files Changed

| File | Action | Purpose |
|------|--------|---------|
| `.skilled/commands/doctor/scripts/overlay-engine.cjs` | Modified | The seven engine changes above |
| `.skilled/commands/doctor/scripts/tests/overlay-engine-sync.test.cjs` | Modified | Four new tests, and the guard table's flipped `tokens/readme.md` row, ancestor row and adopt rows |
| `.skilled/commands/doctor/scripts/tests/overlay-engine-fixes.test.cjs` | Modified | Backslash and null-byte rows in the `protectedPaths` refusal test |
| `.skilled/commands/doctor/scripts/tests/overlay-engine-strict-writes.test.cjs` | Modified | New test `pre-commit names only the restore remedy for a path adopt refuses` |
| `.skilled/skills/system-skilled-doctor/references/overlays.md` | Modified | The `protectedPaths` refusals at `:200` and the adopt extensions at `:359` |
| `spec.md`, `plan.md`, `tasks.md`, `implementation-summary.md` | Modified | Status, Definition of Done, task evidence and this summary |
<!-- /ANCHOR:what-built -->

---

<!-- ANCHOR:how-delivered -->
## How It Was Delivered

Tests first, one finding at a time. The suite baseline was 592 of 592, exit 0. Each new or extended test ran on the engine as the previous task left it and failed before its fix:

| Test | Failure before its fix |
|------|------------------------|
| `capture takes a file under a token-named folder` (new) | `refuse: protected capture path: directory-live/design-tokens/readme.md`, `actual: 2`, `expected: 0` |
| Guard table, `tokens/readme.md` and ancestor rows (extended) | `actual: true`, `expected: false` |
| Guard table, adopt rows (extended) | `TypeError [Error]: engine.isRefusedAdoptName is not a function` |
| `protectedPaths` refusal, backslash row (extended) | `actual: 1`, `expected: 2`; the null-byte row alone printed `NULL code=1 namesProtectedPaths=false` |
| `a state file whose link, item, set or key map names an unsafe path is refused` (new) | `links` row: `actual: 0`, `expected: 2` |
| `a marked-section destination holding its base copy waits for apply` (new) | `status` printed `live-edited marked.md` |
| `a capture of a marked-section file without its markers refuses with a Next line` (new) | `[overlay-engine] live file is missing the insertBefore line` |
| `pre-commit names only the restore remedy for a path adopt refuses` (new) | the output held `apply --adopt` for both staged paths |
| `a set on a ./-prefixed destination is recorded, loads again and returns to the pin` (new, added after the first close-out) | `[overlay-engine] sync-state.json has an invalid set entry: ./baseline.json`, `actual: 2`, `expected: 0` |
| Unsafe-path test with absolute, drive-letter, backslash and null-byte keys (extended) | `links "C:/escape"`: `actual: 0`, `expected: 2` |

Each fix then turned its test green, and the whole suite ran once more on the final state.
<!-- /ANCHOR:how-delivered -->

---

<!-- ANCHOR:decisions -->
## Key Decisions

| Decision | Why |
|----------|-----|
| Close the case-containment finding with evidence and change no code | Both case probes ran with no `escapes the sync root` line, because every `relativeKey` call gets a path built from `ctx.root` |
| Keep three secret-name policies instead of one shared predicate | After the capture guard uses `isTokenName`, reads, captures and adopts differ by design: exact paths, entry scope and an extension allowlist |
| Change the `pre-commit` remedy line, not its filter | Exempting env-named keys would let an unowned change to a vendored file pass `strictWrites` |
| The missing-marker test captures a placed block below its anchor line | [DEVIATION from T015] Once the base copy reads `overlay-edited`, a hand-deleted marker never reaches `extractMarkedSection`: the planner blocks the entry and the capture already refuses cleanly. The one shape that still threw raw was a placed block whose `insertBefore` line no longer follows it, so the test keeps the deleted-markers case and adds that one, which carries the fail-first proof |
| Judge the link, item, set and key map keys by their normalized form, and leave the write side alone | The engine keys those maps by the raw manifest `destination` and layout link `path`, which may hold a `.` segment. Judging where a key leads accepts every key the engine writes and still refuses each escape, and no reader of the maps changes, so state files written before this phase load as they did |
| Catch only `live file is missing ...` errors at the capture | A broad catch would turn an unrelated bug into a refusal that hides it |
| Pass the base copy to `classifyDestination` from `analyze` | The function takes no `ctx`, and `analyze` already passes `upstreamBytes` the same way |
<!-- /ANCHOR:decisions -->

---

<!-- ANCHOR:verification -->
## Verification

| Check | Result |
|-------|--------|
| Suite baseline before any edit | `tests 592`, `pass 592`, `fail 0`, exit 0 |
| Probes on the engine phase 1 left | `CAPTURE relative code=2` under a `tokenizer-` folder, `LINKS code=0 no state refusal`, `[overlay-engine] live file is missing the begin marker` |
| Probes on the final engine | `CAPTURE relative code=0` under a `tokenizer-` folder, `LINKS code=2 ... invalid link entry: ../escape`, the marked probe prints `overlay-edited marked.md` and no raw throw, both case probes print `escapes=false` |
| `quality-gate.cjs --files <file>`, one call per changed code file | `gate: NO_BLOCKER_FOUND`, `exit_code: 0`, zero P0, P1 and P2 findings, for all four files |
| `check-comment-hygiene.sh <file>`, one direct call per changed code file | No output, exit 0, for all four files; a control file with a finding id printed a finding and exit 1 |
| Finding ids in code | `rg` printed nothing, exit 1 |
| `validate_document.py references/overlays.md` | `VALID`, `Total issues: 0` |
| `hvr_scan.py references/overlays.md`, before and after | Hard blockers 2 and 2, mechanical deductions -27 and -27, both from lines this phase did not touch |
| Suite after T023 | `tests 597`, `pass 597`, `fail 0`, exit 0 |
| Suite on the final state, after T025 | `tests 598`, `pass 598`, `fail 0`, exit 0; the delta from the baseline is the six new tests |
| `quality-gate.cjs` and `check-comment-hygiene.sh` after T025, on the engine and the sync test file | `gate: NO_BLOCKER_FOUND`, `exit_code: 0`, zero findings; hygiene printed nothing, exit 0 |
| `validate.sh <this folder> --strict` | `Errors: 0  Warnings: 0`, `RESULT: PASSED`, after `repair-derived.cjs --apply` re-derived `graph-metadata.json` |
<!-- /ANCHOR:verification -->

---

<!-- ANCHOR:limitations -->
## Known Limitations

1. **No separate post-execution review.** The implement workflow's Step 7 dispatches `@review`. This build ran as a leaf worker that may not dispatch agents, so that review is left to the conductor.
2. **A capture given an absolute path in another case than `--root`** still prints `refuse: path is not an overlay destination`. It is outside this phase and named in `spec.md` as a follow-up.
<!-- /ANCHOR:limitations -->
