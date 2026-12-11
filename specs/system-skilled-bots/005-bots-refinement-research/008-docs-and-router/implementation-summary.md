---
title: "Implementation Summary"
description: "Implemented. Three unused phrases left ROUTER.md, the line 82 anchors in ARCHITECTURE.md point at the bots.cjs lines that hold their code, one quarantine recovery paragraph joined USER-GUIDE.md and the scheduling mode contract now says choosing :auto is the approval."
trigger_phrases:
  - "docs and router implementation summary"
importance_tier: "normal"
contextType: "general"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/005-bots-refinement-research/008-docs-and-router"
    last_updated_at: "2026-12-10T13:30:00Z"
    last_updated_by: "markdown-agent"
    recent_action: "Built change set F: router phrases, anchors, guide paragraph"
    next_safe_action: "Review the scoped diff, then commit change set F and start phase 009"
    blockers: []
    key_files:
      - "specs/system-skilled-bots/005-bots-refinement-research/008-docs-and-router/spec.md"
      - "specs/system-skilled-bots/005-bots-refinement-research/008-docs-and-router/plan.md"
      - "specs/system-skilled-bots/005-bots-refinement-research/008-docs-and-router/tasks.md"
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "scaffold-008-docs-and-router"
      parent_session_id: null
    completion_pct: 100
    open_questions: []
    answered_questions:
      - "The quarantine paragraph describes the recovery phase 004 made possible, not the state alone"
      - "The verb table below ARCHITECTURE.md line 82 keeps its drifted anchors, because C20 names line 82 only"
      - "The bots runs misroute stays a follow-up item, because a hub-router.json change needs its own route check"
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
| **Spec Folder** | 008-docs-and-router |
| **Status** | Complete |
| **Completed** | 2026-12-10 |
| **Level** | 1 |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:what-built -->
## What Was Built

Three documentation gaps closed under `.skilled/skills/system-skilled-bots/`, and one approval rule aligned in the scheduling mode contract. No runtime code changed.

### Phase 8: docs-and-router

`ROUTER.md` now lists only status phrases that `hub-router.json` also carries. The three that left the STATUS keyword list are `bots runs`, `bot run history` and `list bot runs`, and the list now opens `bot status`, `bots status`, `last bot run`. Nothing else in the file moved, and `hub-router.json` is unchanged, so no live route shifts.

The paragraph on line 82 of `ARCHITECTURE.md` now cites the `bots.cjs` lines that hold its code. It keeps its twelve-line map of `main`, the five early returns, the four bars, the parse, the child refusals and `loadRuntime`, and every number was read back on the build tree. It also says the early verbs leave `main` "after the four bars and before the other child refusals" in place of "before the refusals", because the bars run before the parse and the early returns run after it.

`USER-GUIDE.md` gains one paragraph after the troubleshooting table, at line 2786. It names the `requests/quarantine/` folder, the `.reason.json` file beside each quarantined request, the `requests/seen/` folder and the `grep -l <request id>` lookup that finds one marker. It then gives the recovery: read the reason, fix the cause it names, answer the item again, and that answer queues a fresh resume because the earlier one sits in quarantine. The paragraph leans on phase 004's answer-path change, which re-queues a resume whose earlier request is quarantined after removing that request's seen marker.

Line 62 of `skilled-bot-scheduling/SKILL.md` now reads that the confirm before an install applies to `:confirm` runs and that choosing `:auto` is the approval that skips it. The `:auto` schedule workflow already declares `approvals: none` at line 13 of `bots-schedule-auto.yaml`, so the two files now give a reader one answer. The YAML was not edited.

### Files Changed

| File | Action | Purpose |
|------|--------|---------|
| `.skilled/skills/system-skilled-bots/ROUTER.md` | Modified | Removed `bots runs`, `bot run history` and `list bot runs` from the STATUS keyword list on line 54 |
| `.skilled/skills/system-skilled-bots/ARCHITECTURE.md` | Modified | Re-pointed the 17 anchors on line 82 and replaced "before the refusals" with "after the four bars and before the other child refusals" |
| `.skilled/skills/system-skilled-bots/USER-GUIDE.md` | Modified | Added the quarantine recovery paragraph after the troubleshooting table, now line 2786 |
| `.skilled/skills/system-skilled-bots/skilled-bot-scheduling/SKILL.md` | Modified | Replaced the ALWAYS rule on line 62 with the `:confirm` and `:auto` approval sentence |
| `specs/system-skilled-bots/005-bots-refinement-research/008-docs-and-router/plan.md` | Modified | Section 3 records the two-line anchor shift measured at build time and the shipped numbers |
| `specs/system-skilled-bots/005-bots-refinement-research/008-docs-and-router/tasks.md` | Modified | Tasks marked complete with their command and result, and the completion criteria marked |
| `specs/system-skilled-bots/005-bots-refinement-research/008-docs-and-router/spec.md` | Modified | Status set to Complete, with the phase description refreshed |
| `specs/system-skilled-bots/005-bots-refinement-research/008-docs-and-router/implementation-summary.md` | Modified | This summary |
| `specs/system-skilled-bots/005-bots-refinement-research/008-docs-and-router/graph-metadata.json` | Regenerated | The derived-metadata re-mint the strict validator requires after the doc edits |
| `specs/system-skilled-bots/005-bots-refinement-research/008-docs-and-router/description.json` | Regenerated | The derived description the re-mint rewrites |
<!-- /ANCHOR:what-built -->

---

<!-- ANCHOR:how-delivered -->
## How It Was Delivered

The tasks ran in order. Setup re-found every cited line by its text and found one shift the plan did not have. Implementation removed the three router phrases, re-pointed the line 82 anchors, added the guide paragraph and replaced the scheduling ALWAYS rule. Verification re-ran the phrase check over both router files, the anchor check on line 82, the `bots.cjs` command and the O7 line check, ran phase 004's quarantined-answer test, filled this summary and ran the strict validator.

The packet's line numbers were a snapshot, and the tree had moved by two lines. An uncommitted screen change had added two lines inside `sendMessage`, above the first cited anchor, so all seventeen anchors sat two lines higher than the plan had them. Writing the planned numbers would have pointed the doc at the wrong code, which is the defect the phase exists to fix. Every anchor was therefore re-found by content and written at its current line, and `plan.md` section 3 records both sets with the reason. This is the one place where a verify command prints numbers that differ from the packet, and the difference is exactly two on every anchor.

The guide paragraph follows the plan's text with one addition. The CLI usage line reads `answer <item-id> <text>`, so the paragraph writes the text argument rather than naming the item alone, which a reader would otherwise type and see refused.

The worktree was shared while this phase ran. Phase 004's answer-path fix is already in place, which is what the paragraph describes, and the screen change to `bots.cjs` belongs to another phase. That answer path was retuned again during this pass: the guard moved from `requestQuarantined` to `requestAwaitingRequeue`, which is true only while the request sits in quarantine and is not also in `inbox`, `claimed` or `done`, so a replacement resume cannot run twice. The guide sentence still holds under the retuned guard, and phase 004's two cases still pass by name. This change set edited no runtime file and no test.
<!-- /ANCHOR:how-delivered -->

---

<!-- ANCHOR:decisions -->
## Key Decisions

| Decision | Why |
|----------|-----|
| Delete the three ROUTER-only phrases instead of adding them to `hub-router.json` | The live router reads the JSON file alone, so the phrases never routed, and adding "bots runs" would tie the status and run modes at 4 each, so the phrase would route to both |
| Write the anchors at their current lines, not the planned numbers | The code moved by two lines, and an anchor that lands on a doc comment is the defect this phase repairs |
| Keep the sentence "after the four bars and before the other child refusals" | The four bars run before the parse and the early returns come after it, so "before the refusals" misstated the order of the code, and "other" marks the bars as refusals too |
| Describe the recovery in the guide paragraph, not the state alone | Phase 004 landed the answer-path change, and its two tests show that re-answering a quarantined item queues a fresh resume |
| Name the marker folder as a record location, never as a recovery step | Removing a marker is not the documented path, and answering the item again is what queues the resume |
| Leave `hub-router.json`, the `:auto` YAML and `mode-registry.json` alone | Each needs its own route or registry check, and the phase is documentation only |
<!-- /ANCHOR:decisions -->

---

<!-- ANCHOR:verification -->
## Verification

| Check | Result |
|-------|--------|
| `rg -n -F 'quarantined: <reason>' .skilled/skills/system-skilled-bots/USER-GUIDE.md` | PASS: the troubleshooting row is at `2782:`, and one other hit at `710:` is the prose line that lists the drain outcomes |
| `rg -c 'Decision: pending'` on `spec.md` | PASS: no match, exit 1, so all three open questions carry a decision |
| `rg -n -F -e 'bots runs' -e 'bot run history' -e 'list bot runs' .skilled/skills/system-skilled-bots/ROUTER.md` | PASS: printed `none` |
| `sed -n 82p .skilled/skills/system-skilled-bots/ARCHITECTURE.md \| rg -o 'bots\\.cjs:[0-9]+' \| sort -u` | PASS for the anchor set: 17 lines, `bots.cjs:2199` through `bots.cjs:3978`. Each number is the planned number plus 2, for the reason recorded in `plan.md` section 3 |
| `rg -c 'after the four bars and before the other child refusals' .skilled/skills/system-skilled-bots/ARCHITECTURE.md` | PASS: `1`, and `before the refusals` no longer matches |
| `sed -n` over each of the 17 anchors in `.skilled/bin/bots.cjs` | PASS: `function setupBarRefusal(`, `async function runChannelVerb(`, the two setup bar calls, the channel refusal, the four bar calls and `parseArgs` in `main`, the five early returns, the first child refusal and `await loadRuntime()` |
| `rg -n 'requests/seen' .skilled/skills/system-skilled-bots/USER-GUIDE.md` | PASS: one line, `2786:`, after the table end at 2784 and before `## 11. FAQ` at 2790 |
| `rg -c 'grep -l'` and `rg -c 'queues a fresh resume'` on `USER-GUIDE.md` | PASS: `1` for each |
| `git diff --quiet HEAD -- .skilled/skills/system-skilled-bots/hub-router.json && echo unchanged` | PASS: `unchanged`, exit 0 |
| `rg -n -F -e 'bots runs' -e 'bot run history' -e 'list bot runs'` over both router files | PASS: printed `none` |
| `rg -n 'is the approval' .skilled/skills/system-skilled-bots/skilled-bot-scheduling/SKILL.md` | PASS: one line, `62:` |
| `./node_modules/.bin/vitest run --no-coverage tests/answer.vitest.ts -t "quarantined"` in `runtime/` | PASS: exit 0, `Test Files  1 passed (1)` and `Tests  2 passed \| 57 skipped (59)`, with both phase 004 case names in the verbose output |
| `rg -n 'eventDigest\\(request\\.workflowId' .skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts` | PASS: `212:` |
| `rg -n "status: 'duplicate', requestId: item.resumeRequestId" .skilled/skills/system-skilled-bots/runtime/lib/answer.ts` | PASS for the guard. The line read `533:` on the first pass and `534:` on the final pass, because a concurrent worker retuned the answer path in this shared worktree. The packet expected `530:` |
| `node .skilled/skills/system-spec-kit/runtime/cli/spec/repair-derived.cjs --folder specs/system-skilled-bots/005-bots-refinement-research/008-docs-and-router --apply` | Ran after the final doc edits, which re-derived the source fingerprint. `description.json` needed no change |
| `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh specs/system-skilled-bots/005-bots-refinement-research/008-docs-and-router --strict` | PASS: `Summary: Errors: 0  Warnings: 0` and `RESULT: PASSED` |
<!-- /ANCHOR:verification -->

---

<!-- ANCHOR:limitations -->
## Known Limitations

1. **`bots runs` still reaches the run mode.** The scorer counts a plain keyword wherever it appears in a prompt, so the run mode's `bots run` also matches `bots runs`. The guide documents `bots runs` as a read verb, so this is a real defect, and the fix needs a `hub-router.json` change plus a route check through `/doctor:skill-advisor`. That is follow-up item 3 of section 7 of the spec.
2. **The verb table below line 82 keeps its drifted anchors.** Its `bots.cjs` citations from line 84 down point at lines that no longer hold those verbs. The change is separate, because C20 names line 82 only.
3. **The line numbers in the docs age with `bots.cjs`.** The anchors written here were read on this build tree, which already carries another phase's uncommitted two-line addition. A later edit above a cited line moves it again, and no test fails when it does.
<!-- /ANCHOR:limitations -->

---
