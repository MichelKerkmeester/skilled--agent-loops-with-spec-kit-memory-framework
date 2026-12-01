---
title: "Implementation Summary"
description: "validate.sh now warns on each operator decision whose Carried by cell is unlinked, names nothing it can check, or names a task, requirement or doc that does not exist. Warn-only, so strict runs stay green."
trigger_phrases:
  - "carried by rule implementation summary"
importance_tier: "normal"
contextType: "general"
_memory:
  continuity:
    packet_pointer: "system-speckit/spec-authoring-and-continuity/008-specloop-learnings-research/001-carried-by-rule"
    last_updated_at: "2026-11-30T08:21:25Z"
    last_updated_by: "generate-context"
    recent_action: "Fixed the post-merge review findings in worktree 609, gate green"
    next_safe_action: "Land the review follow-up by PR, then plan phase 002 on the helper ROW output"
    packet_purpose: "Purpose: `validate.sh` warns, row by row, when an operator decision's Carried by cell names no task id or packet doc, or names one that does not exist."
    blockers: []
    key_files:
      - ".skilled/skills/system-spec-kit/runtime/cli/rules/check-decision-carried-by-helper.mjs"
      - ".skilled/skills/system-spec-kit/runtime/cli/rules/check-decision-carried-by.sh"
      - ".skilled/skills/system-spec-kit/runtime/cli/lib/validator-registry.json"
      - ".skilled/skills/system-spec-kit/runtime/cli/tests/decision-carried-by-rule.vitest.ts"
      - ".skilled/skills/system-spec-kit/references/validation/validation-rules.md"
    session_dedup:
      fingerprint: "sha256:b0a20768eacf831baca3420091681b3a7d8eca8de4dae47c387ef40fa4180174"
      session_id: "scaffold-001-carried-by-rule"
      parent_session_id: null
    session_ref:
      runtime: "claude"
      sessionId: "e3296234-54dc-4c25-9de9-b889180d1a51"
      workspace: "/Users/michelkerkmeester/worktrees/public/608-decision-carried-by-rule"
      savedAt: "2026-11-30T08:21:25Z"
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
| **Spec Folder** | 001-carried-by-rule |
| **Completed** | 2026-11-30 |
| **Level** | 1 |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:what-built -->
## What Was Built
<!-- FILL: Open with the user-visible change in two sentences, then list each changed file. GOOD: `--keep 3` leaves three archives in `logs/archive`. A plain run leaves all ten. WEAK: Implemented the feature. -->

`validate.sh` now warns, row by row, when an operator decision's Carried by cell is the unlinked marker, names no task id, requirement id or doc path, or names one that does not exist. The measured packet with 8 unlinked rows still ends `RESULT: PASSED`, and now shows one `DECISION_CARRIED_BY` warning naming Q001 to Q008.

### Phase 1: carried-by-rule

You see which recorded decisions no task or doc picked up, without failing any strict run. The rule reads the `operator-decisions` table of `decision-record.md`, finds the Carried by column by its header, keeps an escaped pipe inside its cell and skips fenced lines. A task id resolves in `tasks.md`, a `REQ`, `SC`, `AC` or `ADR` id in its home doc, and a path under the packet folder or the repository root. In a phase parent an id the parent lacks also resolves in a direct phase child.

The helper prints one tab-separated `ROW` line per decision and a final `CHECKED` count, which is the hand-off phase 2 reads.

### Review follow-up

A post-merge review returned REQUESTED_CHANGES, and the operator chose to fix its findings here. Ids joined by a hyphen or slash, such as `T001-T003`, now resolve as separate ids instead of warning. A slash word with no extension counts as a path only when its first segment exists, so `origin/main` or `N/A` no longer reads as a missing file. In a phase parent, a doc path also resolves in a direct child, and a bare `NNN-slug` resolves as a child or sibling folder. Across the corpus that moved 133 warned rows to resolved, and no row got worse.

### Files Changed

| File | Action | Purpose |
|------|--------|---------|
| `.skilled/skills/system-spec-kit/runtime/cli/rules/check-decision-carried-by-helper.mjs` | Created | Reads the table and resolves each Carried by referent; prints `SKIP`, `ROW` and `CHECKED` lines |
| `.skilled/skills/system-spec-kit/runtime/cli/rules/check-decision-carried-by.sh` | Created | `run_check` wrapper: maps the helper's lines to `warn` or `pass`, and warns when the helper cannot run |
| `.skilled/skills/system-spec-kit/runtime/cli/lib/validator-registry.json` | Modified | Adds the `DECISION_CARRIED_BY` row at `warn`, category `authored_template` |
| `.skilled/skills/system-spec-kit/runtime/cli/tests/decision-carried-by-rule.vitest.ts` | Created | 14 tests over throwaway packets: each verdict, header and pipe handling, a row above the header, the REQ, AC and ADR homes, phase-child lookup, helper failure, line protocol, registry severity |
| `.skilled/skills/system-spec-kit/references/validation/validation-rules.md` | Modified | Summary table row and a `DECISION_CARRIED_BY` section |
| `.skilled/skills/system-spec-kit/README.md` | Modified | Both "42-rule registry" claims become 43 |
| `.skilled/skills/system-spec-kit/SKILL.md` | Modified | One line beside the measured-behavior warning |
| `.skilled/skills/system-spec-kit/runtime/cli/rules/README.md` | Modified | Helper added to the tree and the helper sentence |
| `.skilled/skills/system-spec-kit/references/validation/decision-format.md` | Modified | One line naming the rule after the `operator-decisions` column line |
| `.skilled/skills/system-spec-kit/feature-catalog/tooling-and-scripts/decision-carried-by-rule.md`, `feature-catalog/feature-catalog.md` | Created, Modified | Catalog entry and its root section |
| `.skilled/skills/system-spec-kit/manual-testing-playbook/template-authoring/decision-carried-by-warns-unlinked.md`, `manual-testing-playbook/manual-testing-playbook.md` | Created, Modified | Scenario 496 and its index row |
| Review follow-up: `check-decision-carried-by-helper.mjs` | Modified | Joined ids, the slash first-segment rule, child paths and folder slugs; `main` lost its injectable output and seven unused exports went |
| Review follow-up: `decision-carried-by-rule.vitest.ts` | Modified | 32 tests: 16 table-driven cell forms, the no-column skip through the wrapper and a check that the session-stop hook writes the same unlinked marker |
| Review follow-up: `validation-rules.md`, `feature-catalog/tooling-and-scripts/decision-carried-by-rule.md` | Modified | The new forms and the phase-parent `T001` limit |
| Review follow-up: root `README.md`, `.skilled/commands/speckit/implement.md`, `complete.md` | Modified | Three 42-rule counts become 43; each command doc names the rule in one sentence |
| Review follow-up: `.skilled/skills/system-spec-kit/changelog/v2.15.0.0.md`, `SKILL.md` | Created, Modified | Release entry for the rule; version 2.14.0.0 becomes 2.15.0.0 |
<!-- /ANCHOR:what-built -->

---

<!-- ANCHOR:how-delivered -->
## How It Was Delivered
<!-- FILL: Name the commands that proved it and the order they ran. GOOD: Ran `--keep 3` and a plain run, then the suite. All three passed. WEAK: Tested and shipped. -->

Baselines came first: the four registry-coupled suites, `test-validation-system.cjs`, the strict run on the measured packet, the catalog and playbook validators, and a recursive strict run on the parent. Then the helper, the wrapper and the registry row went in, each checked with its task's verify command on the measured packet. The fixture suite passed 12 of 12. Two deliberate breaks of the helper (every referent resolving, the escaped pipe ignored) failed 3 and 1 of its tests, so the suite catches both, and the helper was restored byte-identical. Docs followed. The read-only gate review then returned APPROVED with five suggestions. It found a crash on a Q row above the table header and an order-dependent test; both were fixed, the crash fix was proven by running the new test against the pre-fix helper (1 failed), and the whole gate was rerun from the final state. The work merged as PR #111.

The review follow-up ran in worktree 609. Baselines first: 5 suites 20 of 20, `test-validation-system.cjs` 102 passed, and the corpus. The 16 new fixtures then ran against the unfixed helper and 8 failed, exactly the cases the fixes target. The helper changes made all 32 pass, and the whole gate was rerun from the final state.
<!-- /ANCHOR:how-delivered -->

---

<!-- ANCHOR:decisions -->
## Key Decisions
<!-- FILL: Write one decision per row. Give the reason, not the label. GOOD: Option over environment variable: one run can pick a different count without editing config. WEAK: Used the best approach. -->

| Decision | Why |
|----------|-----|
| A helper that cannot run warns instead of erroring, under `--strict` too | REQ-006 forbids error in every mode, so a broken Node setup cannot redden old records; `SOURCE_TAGS` errors there and this rule deliberately does not |
| The registry row carries no aliases | Nothing selects the rule by another name, and `aliases: []` is already a valid row shape |
| The rules README sentence lost its count instead of moving from "Three" to "Four" | The folder already held more helpers than the sentence listed, so any number written there would be wrong |
| The playbook scenario sends stderr to its own file | A Draft packet's auto-repair prints to stderr, and the merged stream broke `jq` in the dry run |
<!-- /ANCHOR:decisions -->

---

<!-- ANCHOR:verification -->
## Verification
<!-- FILL: Write one check per row with the exact output. GOOD: `ls logs/archive | wc -l` after `--keep 3`: 3. After a plain run: 10. Suite: PASSED. WEAK: All tests pass. -->

| Check | Result |
|-------|--------|
| Five suites (T016): `decision-carried-by-rule`, `validator-registry-doc-count`, `validate-runs-every-registry-rule`, `validate-help-lists-every-rule`, `validator-git-fsmonitor` | PASS: `Test Files 5 passed (5)`, `Tests 20 passed (20)`. Baseline for the four existing files: 4 files, 6 tests, all still passing |
| `node runtime/cli/tests/test-validation-system.cjs` (T017) | PASS, exit 0: Passed 102, Failed 0, Skipped 1, Total 103. Baseline 101, 0, 1, 102; the new pass is `check-decision-carried-by.sh has run_check()` |
| Strict run on the measured packet (T018) | `RESULT: PASSED`, `Errors: 0 Warnings: 1`; `! DECISION_CARRIED_BY: 8 of 8 operator decision(s) have no Carried by referent that resolves`, details Q001 to Q008 unlinked. Baseline `Errors: 0 Warnings: 0` |
| Corpus measurement (T019), 1016 tracked decision records, 0 helper failures | 260 files with rows, 756 skipped (738 with no `operator-decisions` anchor, 18 with no Q rows). 1684 rows: resolved 1019, unresolved 411, no-referent 223, unlinked 31. Without `scratch/` fixtures: 968 files, 1569 rows, resolved 973, unresolved 342, no-referent 223, unlinked 31; 122 packets would warn |
| Catalog validator, `system-spec-kit` package | exit 0, 0 fail, 1 warn, 4 note, the same pre-existing findings as the baseline |
| Playbook validator, `system-spec-kit` package | exit 0, PASS, scenarios 124 to 125, violations 0, the same 2 pre-existing warnings |
| `check-markdown-links.cjs` | exit 0, 0 broken links |
| `quality-gate.cjs` on the four code files | `NO_BLOCKER_FOUND`, 0 findings; comment hygiene, syntax-node, syntax-shell and syntax-json ran clean |
| `verify_alignment_drift.py --root runtime/cli/rules` | PASS, 43 files, 0 findings |
| Helper on the largest table (106 rows, 40 phase children) | 0.02 s real |
| Review follow-up: five suites (T030) | PASS: `Test Files 5 passed (5)`, `Tests 38 passed (38)`. Baseline 20 of 20 |
| Review follow-up: `test-validation-system.cjs` | PASS, exit 0: Passed 102, Failed 0, Skipped 1, Total 103, unchanged from baseline |
| Review follow-up: strict run on the measured packet | `RESULT: PASSED`, `Errors: 0 Warnings: 1`, the same 8 unlinked rows |
| Review follow-up: corpus, 968 records outside `scratch/`, 1572 rows, 0 helper failures | Before: resolved 975, unresolved 343, no-referent 223, unlinked 31, 122 packets warn. After: resolved 1108, unresolved 263, no-referent 170, unlinked 31, 116 packets warn. Paired row by row, 133 rows became resolved, 21 branch names and moved folders went from unresolved to no-referent, and none got worse |
| Review follow-up: `quality-gate.cjs --worktree` | `NO_BLOCKER_FOUND` after one fix: the first run flagged example task ids in a new code comment |
| Review follow-up: catalog and playbook validators, `check-markdown-links.cjs`, `check_changelog_shape.py` | Catalog exit 0, 0 fail, 1 warn, 4 note as before. Playbook PASS, 125 scenarios, the same 2 warnings. 0 broken links. Changelog PASS |
| Gate review (`@review`, post-execution) | APPROVED, no P0 or P1. Of five P2 suggestions, the crash on a Q row above the header and the order-dependent REQ-006 test were fixed, with AC and ADR fixtures added; the slash-word heuristic was later narrowed by the review follow-up; the stale ARCHITECTURE.md count was fixed before merge; the counts it asked for are the T019 row above |
<!-- /ANCHOR:verification -->

---

<!-- ANCHOR:limitations -->
## Known Limitations
<!-- FILL: Name one real limit and the workaround. GOOD: `--keep` deletes the older archives for good. Copy `logs/archive/` aside first when a run may cut too deep. WEAK: No limitations. -->

1. **A word ending in a code extension still counts as a path.** The review follow-up narrowed the slash rule, but `Node.js` in prose still reads as a file and warns. Write the name without the extension, or cite a task id.
2. **A path with a space splits into two words.** `REPO RULES.md` reads as `REPO` and `RULES.md`, and the second warns. The corpus run produced no unresolved `RULES.md` token; other spaced names were not checked. Cite such a file by a task or requirement id.
3. **The T019 command as written undercounts on macOS.** `xargs -I{}` stops on one long path with "command line cannot be assembled, too long". The recorded counts come from a `while read` loop over the same file list.
4. **In a phase parent, any child's task id satisfies a parent row.** Every scaffolded child starts at `T001`, so a parent row citing a low task id passes when any child has it. `validation-rules.md` states this. Cite the child folder or its doc path when a row needs one child.
5. **The rules README helper list was already incomplete.** `runtime/cli/rules/README.md` names four helpers; `check-source-tags-helper.mjs` and `check-frontmatter-values-helper.cjs` also exist and are not listed. The sentence no longer states a count, so it is not wrong, only partial.
<!-- /ANCHOR:limitations -->
