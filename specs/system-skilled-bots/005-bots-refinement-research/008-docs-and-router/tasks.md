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

- [x] T001 Re-find each cited line by its text in `.skilled/skills/system-skilled-bots/USER-GUIDE.md`, `ROUTER.md` and `ARCHITECTURE.md`, and note any shift in `plan.md` section 3. Verify: `rg -n -F 'quarantined: <reason>' .skilled/skills/system-skilled-bots/USER-GUIDE.md` prints one line that starts with `2782:`. Evidence: printed `2782:` for the troubleshooting row and one older hit at `710:` for the prose line that lists the drain outcomes, and after T005 the new paragraph adds a third hit at `2786:`. The router line 54, the architecture line 82 and the scheduling line 62 all held their text, and `bots.cjs` had moved by two lines, which `plan.md` section 3 now records.
- [x] T002 Record a decision for Open questions 1, 2 and 3 in `specs/system-skilled-bots/005-bots-refinement-research/008-docs-and-router/spec.md` section 7. Verify: `rg -c 'Decision: pending' specs/system-skilled-bots/005-bots-refinement-research/008-docs-and-router/spec.md || echo none` prints `none`. Evidence: no match, exit 1, so the command printed `none`. All three questions already carried a decision on arrival.
<!-- /ANCHOR:phase-1 -->

---

<!-- ANCHOR:phase-2 -->
## Phase 2: Implementation

- [x] T003 [P] Remove `bots runs`, `bot run history` and `list bot runs` from the STATUS keyword list on line 54 (`.skilled/skills/system-skilled-bots/ROUTER.md`). Verify: `rg -n -F -e 'bots runs' -e 'bot run history' -e 'list bot runs' .skilled/skills/system-skilled-bots/ROUTER.md || echo none` prints `none`. Evidence: printed `none`. The list now opens `"bot status", "bots status", "last bot run"` and nothing else on the line moved.
- [x] T004 [P] Re-point the anchors on line 82 of `ARCHITECTURE.md` to the lines in `plan.md` section 3, and change "before the refusals" to "after the four bars and before the other child refusals" (`.skilled/skills/system-skilled-bots/ARCHITECTURE.md`). Verify: `sed -n 82p .skilled/skills/system-skilled-bots/ARCHITECTURE.md | rg -o 'bots\.cjs:[0-9]+' | sort -u` prints the 17 lines `bots.cjs:2197`, `bots.cjs:2497`, `bots.cjs:2502`, `bots.cjs:2511`, `bots.cjs:2565`, `bots.cjs:3873`, `bots.cjs:3879`, `bots.cjs:3885`, `bots.cjs:3891`, `bots.cjs:3896`, `bots.cjs:3909`, `bots.cjs:3911`, `bots.cjs:3913`, `bots.cjs:3914`, `bots.cjs:3915`, `bots.cjs:3922` and `bots.cjs:3976`. Also `rg -c 'after the four bars and before the other child refusals' .skilled/skills/system-skilled-bots/ARCHITECTURE.md` prints 1. Evidence: the check printed 17 lines from `bots.cjs:2199` to `bots.cjs:3978`, which is the listed set plus 2, because an uncommitted screen change added two lines above the first anchor. The wording check printed `1` and `before the refusals` no longer matches. `plan.md` section 3 records the shift.
- [x] T005 Add the recovery paragraph from `plan.md` section 3 after the troubleshooting table in `.skilled/skills/system-skilled-bots/USER-GUIDE.md`, after line 2784 and before the rule above `## 11. FAQ`. It names the reason file, the seen marker folder and the `grep -l <request id>` lookup, and it gives the recovery: read the reason, fix the cause, answer the item again, which queues a fresh resume. Blocked until phase 004's runtime fix lands (T009 reads 004's landed test first). Verify: `rg -n 'requests/seen' .skilled/skills/system-skilled-bots/USER-GUIDE.md` prints one line between the table end and `## 11. FAQ`, `rg -c 'grep -l' .skilled/skills/system-skilled-bots/USER-GUIDE.md` prints 1, and `rg -c 'queues a fresh resume' .skilled/skills/system-skilled-bots/USER-GUIDE.md` prints 1. Evidence: the three commands printed `2786:`, `1` and `1`, with the table end at 2784 and `## 11. FAQ` at 2790. Phase 004's fix is landed, so the paragraph describes the recovery. The answer form carries `<text>`, which the CLI usage needs.
- [x] T006 Confirm `.skilled/skills/system-skilled-bots/hub-router.json` is unchanged. Verify: `git diff --quiet HEAD -- .skilled/skills/system-skilled-bots/hub-router.json && echo unchanged` prints `unchanged`. Evidence: printed `unchanged` with exit 0.
- [x] T012 [P] Verify the O7 cited lines, then replace the ALWAYS rule on line 62 of the scheduling mode contract with one sentence: the confirm before an install applies to `:confirm` runs, and choosing `:auto` is the approval that skips that confirm. First check that line 62 reads `- Confirm before an install, because it writes and loads a launchd agent.` and that `.skilled/commands/bots/assets/bots-schedule-auto.yaml` line 13 reads `approvals: none`. Do not edit the YAML (`.skilled/skills/system-skilled-bots/skilled-bot-scheduling/SKILL.md`). This edit runs in the implementation pass, because the planning pass writes only inside this folder. Verify: `rg -n 'is the approval' .skilled/skills/system-skilled-bots/skilled-bot-scheduling/SKILL.md` prints one line that starts with `62:`. Evidence: the cited line and the YAML line 13 both held their text, and the check printed one line at `62:` with a count of `1`.
<!-- /ANCHOR:phase-2 -->

---

<!-- ANCHOR:phase-3 -->
## Phase 3: Verification

- [x] T007 Re-run the phrase check over both router files after T003 and T006 (`.skilled/skills/system-skilled-bots/ROUTER.md` and `.skilled/skills/system-skilled-bots/hub-router.json`). Verify: `rg -n -F -e 'bots runs' -e 'bot run history' -e 'list bot runs' .skilled/skills/system-skilled-bots/ROUTER.md .skilled/skills/system-skilled-bots/hub-router.json || echo none` prints `none`. Evidence: printed `none`.
- [x] T008 Re-run the `bots.cjs` command in the Measured Behavior block of `spec.md` section 2 and compare its output with the block (`.skilled/bin/bots.cjs`). Verify: the run prints the same 25 lines as the block, from `2197:function setupBarRefusal(` to `3976:await loadRuntime()`. Evidence: printed 25 lines with the same statements, from `2199:function setupBarRefusal(` to `3978:await loadRuntime()`. Every number is the block's number plus 2 for the anchor shift recorded in `plan.md` section 3.
- [x] T009 Re-check the guide paragraph's claims against the code it names (`.skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts` and `answer.ts`), and against phase 004's landed fix and test. Confirm that answering a quarantined item again queues a fresh resume, and that the paragraph names no marker removal unless 004's test needs one. Verify: `rg -n 'eventDigest\(request\.workflowId' .skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts` prints one line that starts with `212:`, `rg -n "status: 'duplicate', requestId: item.resumeRequestId" .skilled/skills/system-skilled-bots/runtime/lib/answer.ts` prints one line that starts with `530:`, and the vitest case that phase 004 adds for re-answering a quarantined item exits 0 (its exact command is copied from `../004-notices-status-retention/tasks.md` once that fix lands). Evidence: `212:` matched, the duplicate guard printed at `533:` on the first pass and `534:` on the final pass because the answer path was retuned in this shared worktree, and `./node_modules/.bin/vitest run --no-coverage tests/answer.vitest.ts -t "quarantined"` exited 0 with `Tests  2 passed | 57 skipped (59)`. The guard reads `!requestAwaitingRequeue(folders, item.resumeRequestId)`, which is true only while the request is quarantined and not also in `inbox`, `claimed` or `done`, the seen marker is removed by `forgetSeenMarker` at line 551, and the paragraph names no marker removal.
- [x] T010 Update `implementation-summary.md` in this packet with the files changed and the checks run (`specs/system-skilled-bots/005-bots-refinement-research/008-docs-and-router/implementation-summary.md`). Verify: `rg -c 'Not started' specs/system-skilled-bots/005-bots-refinement-research/008-docs-and-router/implementation-summary.md || echo none` prints `none`. Evidence: no match, exit 1, so the command printed `none`.
- [x] T011 Run `validate.sh` with `--strict` on this packet after the last edit and read its RESULT line (`specs/system-skilled-bots/005-bots-refinement-research/008-docs-and-router/`). Verify: the run prints `RESULT: PASSED`. Evidence: printed `Summary: Errors: 0  Warnings: 0` and `RESULT: PASSED`. A `repair-derived.cjs --apply` run re-derived the source fingerprint first.
<!-- /ANCHOR:phase-3 -->

---

<!-- ANCHOR:completion -->
## Completion Criteria

- [x] All tasks marked `[x]`
- [x] No `[B]` blocked tasks remaining
- [x] Manual verification passed: the phrase check over both router files prints `none`, the line 82 check prints the 17 anchors and the O7 check prints `62:`, phase 004's quarantined-answer test exits 0, and `validate.sh --strict` prints `RESULT: PASSED`
<!-- /ANCHOR:completion -->

---

<!-- ANCHOR:cross-refs -->
## Cross-References

- **Specification**: See `spec.md`
- **Plan**: See `plan.md`
- **Implementation summary**: See `implementation-summary.md`
- **Source**: `specs/system-skilled-bots/005-bots-refinement-research/research/combined-synthesis.md` section 3 (C13 and C20) and section 4 (change set F)
<!-- /ANCHOR:cross-refs -->
