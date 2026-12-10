---
title: "Tasks: Phase 8: docs-and-router"
description: "Task Format: T### [P?] Description (file path). Verify: <command> prints <expected output>"
trigger_phrases:
  - "docs and router tasks"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: tasks-core | v2.4 -->
# Tasks: Phase 8: docs-and-router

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

**Task Format**: `T### [P?] Description (file path). Verify: <command> prints <expected output>`
<!-- /ANCHOR:notation -->

---

<!-- ANCHOR:phase-1 -->
## Phase 1: Setup

- [ ] T001 Re-find each cited line by its text in `.skilled/skills/system-skilled-bots/USER-GUIDE.md`, `ROUTER.md` and `ARCHITECTURE.md`, and note any shift in `plan.md` section 3. Verify: `rg -n -F 'quarantined: <reason>' .skilled/skills/system-skilled-bots/USER-GUIDE.md` prints one line that starts with `2782:`.
- [ ] T002 Record a decision for Open questions 1, 2 and 3 in `specs/system-skilled-bots/005-bots-refinement-research/008-docs-and-router/spec.md` section 7. Verify: `rg -c 'Decision: pending' specs/system-skilled-bots/005-bots-refinement-research/008-docs-and-router/spec.md || echo none` prints `none`.
<!-- /ANCHOR:phase-1 -->

---

<!-- ANCHOR:phase-2 -->
## Phase 2: Implementation

- [ ] T003 [P] Remove `bots runs`, `bot run history` and `list bot runs` from the STATUS keyword list on line 54 (`.skilled/skills/system-skilled-bots/ROUTER.md`). Verify: `rg -n -F -e 'bots runs' -e 'bot run history' -e 'list bot runs' .skilled/skills/system-skilled-bots/ROUTER.md || echo none` prints `none`.
- [ ] T004 [P] Re-point the anchors on line 82 of `ARCHITECTURE.md` to the lines in `plan.md` section 3, and change "before the refusals" to "after the four bars and before the other child refusals" (`.skilled/skills/system-skilled-bots/ARCHITECTURE.md`). Verify: `sed -n 82p .skilled/skills/system-skilled-bots/ARCHITECTURE.md | rg -o 'bots\.cjs:[0-9]+' | sort -u` prints the 17 lines `bots.cjs:2197`, `bots.cjs:2497`, `bots.cjs:2502`, `bots.cjs:2511`, `bots.cjs:2565`, `bots.cjs:3873`, `bots.cjs:3879`, `bots.cjs:3885`, `bots.cjs:3891`, `bots.cjs:3896`, `bots.cjs:3909`, `bots.cjs:3911`, `bots.cjs:3913`, `bots.cjs:3914`, `bots.cjs:3915`, `bots.cjs:3922` and `bots.cjs:3976`. Also `rg -c 'after the four bars and before the other child refusals' .skilled/skills/system-skilled-bots/ARCHITECTURE.md` prints 1.
- [ ] T005 Add the recovery paragraph from `plan.md` section 3 after the troubleshooting table in `.skilled/skills/system-skilled-bots/USER-GUIDE.md`, after line 2784 and before the rule above `## 11. FAQ`. It names the reason file, the seen marker folder and the `grep -l <request id>` lookup, and it gives the recovery: read the reason, fix the cause, answer the item again, which queues a fresh resume. Blocked until phase 004's runtime fix lands (T009 reads 004's landed test first). Verify: `rg -n 'requests/seen' .skilled/skills/system-skilled-bots/USER-GUIDE.md` prints one line between the table end and `## 11. FAQ`, `rg -c 'grep -l' .skilled/skills/system-skilled-bots/USER-GUIDE.md` prints 1, and `rg -c 'queues a fresh resume' .skilled/skills/system-skilled-bots/USER-GUIDE.md` prints 1.
- [ ] T006 Confirm `.skilled/skills/system-skilled-bots/hub-router.json` is unchanged. Verify: `git diff --quiet HEAD -- .skilled/skills/system-skilled-bots/hub-router.json && echo unchanged` prints `unchanged`.
- [ ] T012 [P] Verify the O7 cited lines, then replace the ALWAYS rule on line 62 of the scheduling mode contract with one sentence: the confirm before an install applies to `:confirm` runs, and choosing `:auto` is the approval that skips that confirm. First check that line 62 reads `- Confirm before an install, because it writes and loads a launchd agent.` and that `.skilled/commands/bots/assets/bots-schedule-auto.yaml` line 13 reads `approvals: none`. Do not edit the YAML (`.skilled/skills/system-skilled-bots/skilled-bot-scheduling/SKILL.md`). This edit runs in the implementation pass, because the planning pass writes only inside this folder. Verify: `rg -n 'is the approval' .skilled/skills/system-skilled-bots/skilled-bot-scheduling/SKILL.md` prints one line that starts with `62:`.
<!-- /ANCHOR:phase-2 -->

---

<!-- ANCHOR:phase-3 -->
## Phase 3: Verification

- [ ] T007 Re-run the phrase check over both router files after T003 and T006 (`.skilled/skills/system-skilled-bots/ROUTER.md` and `.skilled/skills/system-skilled-bots/hub-router.json`). Verify: `rg -n -F -e 'bots runs' -e 'bot run history' -e 'list bot runs' .skilled/skills/system-skilled-bots/ROUTER.md .skilled/skills/system-skilled-bots/hub-router.json || echo none` prints `none`.
- [ ] T008 Re-run the `bots.cjs` command in the Measured Behavior block of `spec.md` section 2 and compare its output with the block (`.skilled/bin/bots.cjs`). Verify: the run prints the same 25 lines as the block, from `2197:function setupBarRefusal(` to `3976:await loadRuntime()`.
- [ ] T009 Re-check the guide paragraph's claims against the code it names (`.skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts` and `answer.ts`), and against phase 004's landed fix and test. Confirm that answering a quarantined item again queues a fresh resume, and that the paragraph names no marker removal unless 004's test needs one. Verify: `rg -n 'eventDigest\(request\.workflowId' .skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts` prints one line that starts with `212:`, `rg -n "status: 'duplicate', requestId: item.resumeRequestId" .skilled/skills/system-skilled-bots/runtime/lib/answer.ts` prints one line that starts with `530:`, and the vitest case that phase 004 adds for re-answering a quarantined item exits 0 (its exact command is copied from `../004-notices-status-retention/tasks.md` once that fix lands).
- [ ] T010 Update `implementation-summary.md` in this packet with the files changed and the checks run (`specs/system-skilled-bots/005-bots-refinement-research/008-docs-and-router/implementation-summary.md`). Verify: `rg -c 'Not started' specs/system-skilled-bots/005-bots-refinement-research/008-docs-and-router/implementation-summary.md || echo none` prints `none`.
- [ ] T011 Run `validate.sh` with `--strict` on this packet after the last edit and read its RESULT line (`specs/system-skilled-bots/005-bots-refinement-research/008-docs-and-router/`). Verify: the run prints `RESULT: PASSED`.
<!-- /ANCHOR:phase-3 -->

---

<!-- ANCHOR:completion -->
## Completion Criteria

- [ ] All tasks marked `[x]`
- [ ] No `[B]` blocked tasks remaining
- [ ] Manual verification passed
<!-- /ANCHOR:completion -->

---

<!-- ANCHOR:cross-refs -->
## Cross-References

- **Specification**: See `spec.md`
- **Plan**: See `plan.md`
- **Implementation summary**: See `implementation-summary.md`
- **Source**: `specs/system-skilled-bots/005-bots-refinement-research/research/combined-synthesis.md` section 3 (C13 and C20) and section 4 (change set F)
<!-- /ANCHOR:cross-refs -->
