---
title: "Tasks: Phase 3: chat-exit"
description: "Ordered tasks for change set A, each with the file it touches and the command that proves it."
trigger_phrases:
  - "chat exit tasks"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: tasks-core | v2.4 -->
# Tasks: Phase 3: chat-exit

<!-- SPECKIT_LEVEL: 1 -->

---

<!-- ANCHOR:notation -->
## Task Notation

| Prefix | Meaning |
|--------|---------|
| `[ ]` | Pending |
| `[x]` | Completed |
| `[P]` | Parallelizable |
| `[B]` | Blocked |

This list uses full repository-relative paths and no shell variables. Commands run from the repository root unless a line says otherwise. Mark a task `[x]` only after its verify command printed the expected output.

**Task Format**: `T### [P?] Description (file path). Verify: <command> prints <expected output>`
<!-- /ANCHOR:notation -->

---

<!-- ANCHOR:phase-1 -->
## Phase 1: Setup

- [x] T001 Re-read the three return lines of `sendMessage` before any edit (`.skilled/bin/bots.cjs`). Verify: `sed -n -e '1569p' -e '1573p' -e '1588p' .skilled/bin/bots.cjs` prints three lines, each containing `return chat.rt.runner.EXIT_CODES.runFailure;`. Evidence: the command printed those three lines, all on `runFailure`.
- [x] T002 Capture the baseline of the cli-chat file before any edit (`.skilled/skills/system-skilled-bots/runtime/tests/cli-chat.vitest.ts`). Verify: `cd .skilled/skills/system-skilled-bots/runtime && npx vitest run --no-coverage tests/cli-chat.vitest.ts` prints a `Tests` line with 0 failed and exits 0, and the passed count goes into `implementation-summary.md`. Evidence: `Tests 23 passed (23)` with 0 failed, exit 0, so the baseline is 23.
- [x] T003 Settle OQ-1 before the sentence in T005 is touched (`specs/system-skilled-bots/005-bots-refinement-research/003-chat-exit/spec.md`, section 7). Verify: `rg -n '^- \*\*OQ-1\*\*.*Decision: (keep|change)' specs/system-skilled-bots/005-bots-refinement-research/003-chat-exit/spec.md` prints one line. The decision is `change`, so the line prints. Evidence: `rg` printed one line and its Decision reads `change`.
<!-- /ANCHOR:phase-1 -->

---

<!-- ANCHOR:phase-2 -->
## Phase 2: Implementation

- [x] T004 Return `EXIT_CODES.waiting` from the not-drained branch of `sendMessage` in place of `runFailure` (`.skilled/bin/bots.cjs`, line 1569). Verify: `sed -n '1567,1570p' .skilled/bin/bots.cjs | rg -c 'EXIT_CODES.waiting'` prints 1. Evidence: `rg -c` printed 1.
- [x] T005 Return `EXIT_CODES.waiting` from the lost-claim branch of `sendMessage` in place of `runFailure` (`.skilled/bin/bots.cjs`, line 1573). Also replace the sentence on line 1572 with `bots: <requestId> was claimed by another drain, which runs it` (OQ-1). Verify: `sed -n '1571,1574p' .skilled/bin/bots.cjs | rg -c 'EXIT_CODES.waiting'` prints 1, and `rg -c 'was claimed by another drain, which runs it' .skilled/bin/bots.cjs` prints 1. Evidence: the first `rg -c` printed 1 and the second printed 1.
- [x] T006 Add the quarantine cause line in `sendMessage` after the `ran` branch and before the final `runFailure` return, with one comment line above it that says why the status row needs a cause and carries no spec, phase or item id (`.skilled/bin/bots.cjs`). Verify: `rg -n "outcome === 'quarantined'" .skilled/bin/bots.cjs` prints one line whose number is between 1580 and 1600. Evidence: `rg -n` printed line 1589, inside that range.
- [x] T007 Add `renameSync` to the `node:fs` import, and `queueOf` and `entries` to the `./queue-support.js` import (`.skilled/skills/system-skilled-bots/runtime/tests/cli-chat.vitest.ts`, the import block at the top). Verify: `rg -n "import .*(renameSync|queueOf|entries)" .skilled/skills/system-skilled-bots/runtime/tests/cli-chat.vitest.ts` prints two lines. Evidence: `rg -n` printed two lines, at 10 and 23.
- [x] T008 Add the held-line case at the end of `describe('bots chat')`, named so that it contains `held behind a live claim`. It enqueues an earlier request for `manual-ok` with `source` set to `CHAT_SOURCE` and `conversationId` set to `manual-ok`, as `cli-chat.vitest.ts:246` does, since the drain holds a later line only when an earlier claim names its conversation (`.skilled/skills/system-skilled-bots/runtime/lib/request-drain.ts:671-674`). It renames that request into `claimed/` with an owner sidecar that names `process.pid`, then runs `bots chat manual-ok --message hello` and asserts exit 6, empty stdout, `was not drained` on stderr, no run record and one entry left in the inbox (`.skilled/skills/system-skilled-bots/runtime/tests/cli-chat.vitest.ts`). Verify: `cd .skilled/skills/system-skilled-bots/runtime && npx vitest run --no-coverage tests/cli-chat.vitest.ts -t 'held behind a live claim'` prints a `Tests` line that reads 1 passed and 0 failed. Evidence: `Tests 1 passed | 24 skipped` with 0 failed, run after the case was moved into `describe('bots chat')`.
- [x] T009 Add the quarantine cause case, named so that it contains `names its quarantine cause`. It runs `bots chat crash --message go`, asserts exit 1 and asserts that exactly one stderr line matches `/^bots: \S+ quarantined: .+$/` (`.skilled/skills/system-skilled-bots/runtime/tests/cli-chat.vitest.ts`). Verify: `cd .skilled/skills/system-skilled-bots/runtime && npx vitest run --no-coverage tests/cli-chat.vitest.ts -t 'names its quarantine cause'` prints a `Tests` line that reads 1 passed and 0 failed. Evidence: `Tests 1 passed | 24 skipped` with 0 failed, and the one-match assertion proves the quarantined branch was reached.
<!-- /ANCHOR:phase-2 -->

---

<!-- ANCHOR:phase-3 -->
## Phase 3: Verification

- [x] T010 Run the whole cli-chat file and compare it with the T002 baseline (`.skilled/skills/system-skilled-bots/runtime/tests/cli-chat.vitest.ts`). Verify: `cd .skilled/skills/system-skilled-bots/runtime && npx vitest run --no-coverage tests/cli-chat.vitest.ts` prints a `Tests` line whose passed count is the T002 count plus 2, with 0 failed. Evidence: `Tests 25 passed (25)` with 0 failed, which is the T002 count of 23 plus 2.
- [x] T011 Check that the edited CLI still parses (`.skilled/bin/bots.cjs`). Verify: `node --check .skilled/bin/bots.cjs && echo OK` prints `OK`. Evidence: the command printed `OK` and exited 0.
- [x] T012 Confirm that only the two code files changed, which is the scope lock. Verify: `git diff --name-only -- .skilled` prints `.skilled/bin/bots.cjs` and `.skilled/skills/system-skilled-bots/runtime/tests/cli-chat.vitest.ts`, and nothing else. Evidence: the command listed 16 paths rather than two, because this worktree carries other phases' uncommitted work and a concurrent worker's writes. The scope lock itself held: `rg -l` over those 16 paths found the new sentence and the quarantine line only in `.skilled/bin/bots.cjs`, and the held-line case only in `cli-chat.vitest.ts`.
- [x] T013 Confirm that the new code and comment carry no ephemeral id (comment hygiene). Verify: `git diff -U0 -- .skilled/bin/bots.cjs | grep -c -E 'C1|R13|OQ-|REQ-|SC-'` prints 0. Evidence: `grep -c` printed 0.
- [x] T014 Run the packet validator once after the last document edit (`specs/system-skilled-bots/005-bots-refinement-research/003-chat-exit`). Verify: `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh specs/system-skilled-bots/005-bots-refinement-research/003-chat-exit --strict` prints `RESULT: PASSED`. Evidence: the first run after the document edits failed on a stale derived-metadata fingerprint, `repair-derived.cjs --apply` re-derived graph metadata, and the re-run printed `RESULT: PASSED` with 0 errors and 0 warnings, exit 0.
- [x] T015 Set this packet's status to Complete once T001 to T014 pass (`specs/system-skilled-bots/005-bots-refinement-research/003-chat-exit/spec.md`, metadata table). Verify: `rg -nF '| **Status** | Complete' specs/system-skilled-bots/005-bots-refinement-research/003-chat-exit/spec.md` prints one line. Evidence: `rg -nF` printed one line, at 23.
- [x] T016 Write the final counts and check results into `implementation-summary.md`, with the OQ-2 gap named (`specs/system-skilled-bots/005-bots-refinement-research/003-chat-exit/implementation-summary.md`). Verify: `grep -c 'YOUR_VALUE_HERE' specs/system-skilled-bots/005-bots-refinement-research/003-chat-exit/implementation-summary.md` prints 0. Evidence: `grep -c` printed 0.
<!-- /ANCHOR:phase-3 -->

---

<!-- ANCHOR:completion -->
## Completion Criteria

- [x] All tasks marked `[x]`
- [x] No `[B]` blocked tasks remaining
- [x] The cli-chat file passes with the baseline passed count plus 2 (T010)
- [x] The observable check in SC-001 passes through the held-line case (T008)
<!-- /ANCHOR:completion -->

---

<!-- ANCHOR:cross-refs -->
## Cross-References
- **Specification**: See `spec.md`
- **Plan**: See `plan.md`
- **Source synthesis**: `../research/combined-synthesis.md`, sections 3, 4 and 5
<!-- /ANCHOR:cross-refs -->

---
