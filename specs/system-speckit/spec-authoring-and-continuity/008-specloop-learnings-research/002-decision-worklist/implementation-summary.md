---
title: "Implementation Summary"
description: "Open with a hook: what changed and why it matters. One paragraph, impact first."
trigger_phrases:
  - "decision worklist implementation summary"
importance_tier: "normal"
contextType: "general"
_memory:
  continuity:
    packet_pointer: "system-speckit/spec-authoring-and-continuity/008-specloop-learnings-research/002-decision-worklist"
    last_updated_at: "2026-11-30T07:32:17Z"
    last_updated_by: "template-author"
    recent_action: "Built the decision worklist and the answer-log fix, gate review APPROVED"
    next_safe_action: "Land the build by PR"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "scaffold-002-decision-worklist"
      parent_session_id: null
    completion_pct: 0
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
| **Spec Folder** | 002-decision-worklist |
| **Completed** | 2026-11-30 |
| **Level** | 1 |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:what-built -->
## What Was Built

One command now lists every operator decision in the repository that no task or doc carries yet, with the packet each one lives in. Over the real `specs` tree it lists 443 open decisions, unlinked first, in about 10 seconds, and changes no file.

### Phase 2: decision-worklist

Run `node .skilled/skills/system-spec-kit/runtime/cli/spec/decision-worklist.mjs` and you get one tab-separated `ROW` line per open decision: verdict, packet, row id and the Carried by text. Unlinked rows come first, then rows that point at something missing, then rows that name nothing checkable. `COUNT`, `CHECKED` and `NOTE` lines close the list, and the note names `--scan-orphans` for answers not recorded yet.

The phase 1 helper also stopped reading answer-log tables as decisions. A table header with an `ID` cell and no `Carried by` cell starts another table, and its 11 answer-log rows in the `008-command-surfacing-build` record no longer count. A decision row whose text reads `ID` is still read as a decision.

### Answer-log cutoff fix

The first version of that change never resumed reading after an answer log, so 22 real decisions appended below one, 11 of them open, dropped out of the rule and the worklist without a message. The alignment run after the merge found it. A Q row below another table now counts as a decision when it has the `Carried by` header's width and not the other table's, which brings the `008-command-surfacing-build` record from 73 checked rows to 95. The docs now say what the rule reads, the advisor routes a request for the worklist, and v2.16.1.0 records the fix.

### Files Changed

| File | Action | Purpose |
|------|--------|---------|
| `.skilled/skills/system-spec-kit/runtime/cli/spec/decision-worklist.mjs` | Created | The read-only worklist script |
| `.skilled/skills/system-spec-kit/runtime/cli/tests/decision-worklist.vitest.ts` | Created | Five tests: order, id order, scope, usage, read-only |
| `.skilled/skills/system-spec-kit/runtime/cli/rules/check-decision-carried-by-helper.mjs` | Modified | Skips answer-log rows and reads a decision appended below them by its width |
| `.skilled/skills/system-spec-kit/runtime/cli/tests/decision-carried-by-rule.vitest.ts` | Modified | Answer-log and `ID`-text fixtures |
| `runtime/cli/spec/README.md`, `references/validation/validation-rules.md` | Modified | Tree line, key-files row and two rule-doc paragraphs |
| `feature-catalog/tooling-and-scripts/decision-worklist.md`, `feature-catalog/feature-catalog.md` | Created, Modified | Catalog entry and index section |
| `manual-testing-playbook/tooling-and-scripts/decision-worklist.md`, `manual-testing-playbook/manual-testing-playbook.md` | Created, Modified | Scenario 497 and its index row |
| `changelog/v2.16.0.0.md`, `SKILL.md` | Created, Modified | Release entry, version 2.15.0.0 to 2.16.0.0 |
| `decision-record.md` (this packet) | Created | The hook-recorded model choice, with its reason |
<!-- /ANCHOR:what-built -->

---

<!-- ANCHOR:how-delivered -->
## How It Was Delivered

The code ran on Mistral Vibe (`deepseek-flash`) in three print-mode briefs, each ending with `export.json` exit code 0 and outcome `finished`: the helper fix with its failing test first, the script, then its suite. Every result was checked again in this session. Docs were written directly. The new answer-log test failed on the unfixed helper (1 failed, 32 passed) and passed after. Breaking the script's sort and its scratch skip on purpose each failed one test. A read-only `@review` gate returned APPROVED, 93 of 100, with three P2 suggestions. Two were fixed here (an `ID`-text row read as a header, and no test of id order), and the third is this summary.
<!-- /ANCHOR:how-delivered -->

---

<!-- ANCHOR:decisions -->
## Key Decisions

| Decision | Why |
|----------|-----|
| The build ran on `deepseek-flash` | The operator chose it, as decision-record Q001 records: it is the alias the cli-mistral-vibe dispatch shape uses by default |
| The review fixes were made directly, not by a fourth Vibe brief | Each was a few lines, and Vibe had built every planned task |
| The doc tasks were written in this session, not by Vibe | The implement workflow routes skill docs to the main agent with sk-doc, never to a code executor |
<!-- /ANCHOR:decisions -->

---

<!-- ANCHOR:verification -->
## Verification

| Check | Result |
|-------|--------|
| T001 baseline, helper loop over 256 anchored records | resolved 1110, unresolved 263, no-referent 171, unlinked 31 |
| T017, corrected after the cutoff fix | Pre-fix helper against the fixed one over 1018 tracked records: one record, the `008-command-surfacing-build` record, differs, by its 11 answer-log rows, all no-referent. The first T017 run matched 13, 9 and 11 fewer only because the cutoff dropped 22 real decisions |
| T020 to T022 cutoff fix | New fixture failed on the shipped helper (1 failed, 35 passed) and passed after (36 of 36). The `008-command-surfacing-build` record checks 95 rows, was 73; Q074 to Q095 back as 2 no-referent, 11 resolved and 9 unresolved |
| T024 advisor | `skill-graph-freshness.cjs --strict` exit 0. The worklist request routes to `system-spec-kit` at 0.82; the primary checkout without the signal returns no recommendation |
| T014 worklist over `specs` | 443 `ROW` lines, equal to the loop's 443 open rows. `COUNT` lines 31, 254 and 158 sum to 443. `CHECKED 1542 239` |
| T015 order and read-only | unlinked, unresolved, no-referent once each in that order. `git status --short` identical before and after. 10.15 s real |
| T016 and the phase 1 suites | 6 files, 43 tests passed before the review fixes. After them, the two changed suites pass 39 of 39 |
| `test-validation-system.cjs` | Passed 102, Failed 0 |
| `quality-gate.cjs --worktree` | `NO_BLOCKER_FOUND` |
| Catalog, playbook, links, changelog shape | Catalog 0 fail, same 1 warn. Playbook PASS, 126 scenarios, same 2 warnings. 0 broken links. Changelog PASS |
<!-- /ANCHOR:verification -->

---

<!-- ANCHOR:limitations -->
## Known Limitations

1. **Many unresolved rows are naming slips.** A bare file name such as `research.md` resolves only under the packet, a phase child or the repository root, and paths written before a track rename no longer resolve. Fix the cell, or treat those rows as lower priority.
2. **Phase parents hide some rows.** Any child's task id satisfies a parent row, so those rows read as resolved and never reach the list.
3. **A row shows the Carried by text, not the decision.** Open the record to read what was decided.
<!-- /ANCHOR:limitations -->

---


