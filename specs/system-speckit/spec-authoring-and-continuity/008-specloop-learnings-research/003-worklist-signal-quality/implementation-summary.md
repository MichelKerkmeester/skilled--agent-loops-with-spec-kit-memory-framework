---
title: "Implementation Summary"
description: "The decision worklist now lists 265 open decisions instead of 454, because merged pull requests, commits, uniquely named files and ADRs in plan.md resolve and git-ignored copies drop out. The writer keeps new decisions in the decision table, so the reader's width guess is gone."
trigger_phrases:
  - "worklist signal quality implementation summary"
importance_tier: "normal"
contextType: "general"
_memory:
  continuity:
    packet_pointer: "system-speckit/spec-authoring-and-continuity/008-specloop-learnings-research/003-worklist-signal-quality"
    last_updated_at: "2026-11-30T21:36:03Z"
    last_updated_by: "template-author"
    recent_action: "Built and tested the writer, helper and worklist fixes"
    next_safe_action: "Land the build by PR"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "scaffold-003-worklist-signal-quality"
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

| Field | Value |
|-------|-------|
| **Spec Folder** | 003-worklist-signal-quality |
| **Completed** | 2026-11-30 |
| **Level** | 1 |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:what-built -->
## What Was Built

The decision worklist over this repository now lists 265 open decisions instead of 454, and every one of the 1570 decisions it checks is still checked. A Carried by cell that names a merged pull request, a commit, a file by a name only one tracked file has, or an ADR defined in `plan.md` now resolves. Git-ignored copies of packets no longer repeat their rows.

### Phase 3: worklist-signal-quality

The decision-record writer now adds a new decision right after the last row of the table whose header has `Carried by`, and replaces a row by id only inside that table. It used to append after the last table line in the anchor, which put decisions below an answer log, and that is why the reader needed a column-width guess. With the writer fixed and the one affected record restructured, the guess is gone and a Q row below another table is never read as a decision.

The worklist imports the helper's new `checkPacket` instead of starting a node process per record, and lists records through `git ls-files` inside a work tree. The rule shows at most 10 detail lines and names how many more there are and the worklist command.

### Files Changed

| File | Action | Purpose |
|------|--------|---------|
| `.skilled/skills/system-spec-kit/runtime/lib/continuity/decision-record-writer.ts` | Modified | Insert and replace inside the Carried by table, and the accepted forms in the `carriedBy` doc comment |
| `.skilled/skills/system-spec-kit/runtime/cli/rules/check-decision-carried-by-helper.mjs` | Modified | No width guess, four new referent forms read through git once per process, exported `checkPacket` |
| `.skilled/skills/system-spec-kit/runtime/cli/spec/decision-worklist.mjs` | Modified | Imports `checkPacket`, lists records through git |
| `.skilled/skills/system-spec-kit/runtime/cli/rules/check-decision-carried-by.sh` | Modified | 10-line detail cap and wording for the new forms |
| `.skilled/skills/system-spec-kit/runtime/cli/tests/decision-*.vitest.ts` | Modified | 11 new tests, two width-guess tests replaced by one |
| `.skilled/skills/system-spec-kit/runtime/cli/tests/snapshots/scaffold-golden-snapshots.vitest.ts.snap` | Modified | The template's new FILL wording |
| `specs/system-skilled-advisor/routing-and-scoring/008-command-surfacing-build/decision-record.md` and its `graph-metadata.json` | Modified | Q074 to Q095 moved into the decision table, the answer logs moved after the anchor |
| `.skilled/skills/system-spec-kit/references/`, `templates/addons/decision-record.md.tmpl`, `feature-catalog/`, `runtime/cli/spec/README.md` | Modified | The accepted Carried by forms and the new worklist listing |
| `.skilled/skills/system-spec-kit/changelog/v2.17.0.0.md`, `SKILL.md` | Created, Modified | Release v2.17.0.0 |
| `.skilled/changelog/skilled/v4.3.0.0.md` | Modified | One glance row and a System Spec Kit section, because the open root release notes must name a skill whose minor version ships |
<!-- /ANCHOR:what-built -->

---

<!-- ANCHOR:how-delivered -->
## How It Was Delivered

Each behavior change got a test first. The 11 new tests failed against the old code, then passed after the change. The ignored-copy test was also run against the old worklist, which listed the ignored copy. Before touching the helper, each tracked record's checked count was saved, then compared after the change. The worklist ran in the worktree and the primary checkout, and the full CLI suite, the quality gate and strict validation ran last.
<!-- /ANCHOR:how-delivered -->

---

<!-- ANCHOR:decisions -->
## Key Decisions

| Decision | Why |
|----------|-----|
| Fix the writer and restructure the record, then drop the width guess | The guess only existed because the writer put decisions below an answer log. Fixing the producer removes a heuristic that could not tell two same-width tables apart |
| A hex word counts as a commit only when the repository has it | Any other hex word stays prose, so a number or a word made of the letters a to f never warns as a lost commit |
| A bare file name resolves only when exactly one tracked file matches | Two matches cannot say which file carries the decision, so the row still warns |
| The worklist test runs git with the machine's global config off | The operator's global excludes file ignores `/specs`, which hid the test's own records |
<!-- /ANCHOR:decisions -->

---

<!-- ANCHOR:verification -->
## Verification

| Check | Result |
|-------|--------|
| New tests before the change | 11 failed in 3 files |
| Focused tests after the change | `decision-carried-by-rule`, `decision-worklist`, `decision-record-writer`, `validator-git-fsmonitor`: 75 passed |
| Per-record checked counts, 240 records | No record checks fewer decisions. Total 1570 before and after |
| Worklist in this worktree | `COUNT unlinked 31`, `unresolved 136`, `no-referent 98`, `CHECKED 1570 240`, 3.27 s. Baseline 31, 263, 160 in 6.85 s |
| Worklist in the primary checkout at the base commit | 240 records, down from 299. 22 fewer decisions, the advisor 008 rows that checkout has not restructured |
| Advisor 008 record | `CHECKED 95`, open decisions 36 to 24, strict validation `RESULT: PASSED` |
| Full CLI suite | 212 files passed, 1 failed on the intended template snapshot, updated and rerun: 12 passed |
| Quality gate on 7 changed code files | 0 findings, typecheck exit 0 |
| Alignment battery over the branch against `origin/main` | 56 pass, 0 fail. The runtime package check could not run, because this worktree has no `node_modules` for the runtime. CI runs it |
<!-- /ANCHOR:verification -->

---

<!-- ANCHOR:limitations -->
## Known Limitations

1. **A path resolves against the files on disk.** A git-ignored file that exists in one checkout, such as `.claude/settings.local.json`, resolves there and not in a fresh worktree, so five rows differ between the primary checkout and this worktree.
2. **An explicit folder that git ignores lists nothing.** Inside a work tree only tracked and not-ignored records are read. Run the worklist from outside the work tree, or on a tracked folder.
3. **Not built:** advisor paraphrase signals for the worklist, and reporting of symlinked or unreadable folders the walk skips. The operator did not choose them.
<!-- /ANCHOR:limitations -->

---
