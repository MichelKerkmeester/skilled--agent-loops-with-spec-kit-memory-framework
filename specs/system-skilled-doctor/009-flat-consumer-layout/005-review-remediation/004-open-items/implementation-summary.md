---
title: "Implementation Summary: 004-open-items"
description: "Every deep-review self-check row now reaches the ledger, scenario SKD-015 covers the repository-root re-pin stage, and all seven staged re-pin probes route to system-skilled-doctor while sk-git keeps all five of its own."
trigger_phrases:
  - "open items implementation summary"
importance_tier: "normal"
contextType: "implementation"
_memory:
  continuity:
    packet_pointer: "system-skilled-doctor/009-flat-consumer-layout/005-review-remediation/004-open-items"
    last_updated_at: "2026-12-08T20:47:35Z"
    last_updated_by: "generate-context"
    recent_action: "Built and pushed all four 005 phases; strict recursive validate PASSED on 009 and 005"
    next_safe_action: "Run the Barter re-pin locally"
    packet_purpose: "Purpose: Every self-check row reaches the ledger, the repository-root stage has an operator scenario, and a staged re-pin request reaches system-skilled-doctor without taking sk-git's own git requests from it."
    blockers: []
    key_files:
      - ".skilled/commands/doctor/scripts/overlay-engine.cjs"
      - ".skilled/skills/system-skilled-advisor/runtime/lib/scorer/text.ts"
      - ".skilled/commands/deep/assets/deep-review.yaml"
    session_dedup:
      fingerprint: "sha256:28304b5b37ab9dc0fa83a91b7ddcc5ca5f39fdd626ed3c0d0f1877ac8fc3bd18"
      session_id: "implement-005-004-open-items"
      parent_session_id: null
    session_ref:
      runtime: "claude"
      sessionId: "ecf7509f-a874-40bf-b8b2-a6918d99eb45"
      workspace: "/Users/michelkerkmeester/MEGA/Development/Skilled"
      savedAt: "2026-12-08T20:47:35Z"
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

| Field | Value |
|-------|-------|
| **Spec Folder** | 004-open-items |
| **Completed** | 2026-12-08 |
| **Level** | 1 |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:what-built -->
## What Was Built

### 004-open-items

A deep review's self-check now records every adjudication it makes, not only the first. An operator has a scenario, `SKD-015`, for staging a re-pin of a tree vendored at the repository root. A request to stage that re-pin, or to re-pin the repository root, now reaches the doctor skill in all seven probe wordings, and git's own requests still reach sk-git.

The self-check loop fed its rows to `while read` through a heredoc, and the gateway call inside the loop inherited that heredoc as its stdin. The gateway read it, so every row after the first was gone. The call now reads `/dev/null`.

The tune alone reached five of the seven wordings. The other two say "show" and used no write verb the advisor's read-only explainer check knew, so the advisor read them as questions and floored every candidate's confidence at 0.25, and the helper fallback won. With the operator's approval the check now counts "re-pin" or "repin" as a write verb, and a move to a commit inside one sentence as a write request. A bare "move" still counts as nothing, because it is as often a question about moving something.

One of the four new trigger phrases, `show the staged re-pin plan first`, then missed its own bridge in the phrase-reach probe. A prompt that opens with "show" is read-only at the check's leading-verb test, before any write verb is looked at, so the re-pin verb never counted. The phrase now reads `stage the re-pin and show its plan first`, the bridges and the advisor dist were regenerated from it, and the scorer is unchanged.

### Files Changed

| File | Action | Purpose |
|------|--------|---------|
| `.skilled/commands/deep/assets/deep-review.yaml` | Modified | `</dev/null` on the self-check gateway call |
| `.skilled/skills/system-deep-loop/runtime/tests/unit/deep-review-bookkeeping-emission.vitest.ts` | Modified | The two-row self-check test |
| `.skilled/commands/deep/assets/compiled/deep-review.contract.markdown` | Regenerated | Source digest of the edited YAML |
| `.skilled/skills/system-skilled-doctor/manual-testing-playbook/overlays/repository-root-repin-stage.md` | Created | Scenario `SKD-015` |
| `.skilled/skills/system-skilled-doctor/manual-testing-playbook/manual-testing-playbook.md` | Modified | Wave row, `SKD-015` section, `/doctor:overlay` range and coverage row |
| `.skilled/skills/system-skilled-doctor/README.md`, `manual-testing-playbook/doctor-commands/README.md` | Modified | Ranges now end at `SKD-015` |
| `.skilled/commands/doctor/_routes.yaml` | Modified | Four repin trigger phrases, one reworded so it does not open with a read-only verb |
| `.skilled/skills/system-skilled-advisor/runtime/scripts/command-bridges/command-bridges.generated.json` | Regenerated | Repin command row phrases |
| `.skilled/skills/system-skilled-advisor/runtime/lib/scorer/projection.ts` | Regenerated | The generated command-bridge block, repin row only |
| `.skilled/skills/system-skilled-advisor/runtime/lib/scorer/lanes/explicit.ts` | Modified | Five PHRASE_BOOSTS entries for system-skilled-doctor |
| `.skilled/skills/system-skilled-advisor/runtime/lib/scorer/text.ts` | Modified | `isReadOnlyExplainer` counts a re-pin and a move to a commit as write requests |
| `.skilled/skills/system-skilled-advisor/runtime/tests/scorer/read-only-explainer.vitest.ts` | Modified | Three cases: two re-pin prompts read as writes, a show prompt stays read-only |
| `scratch/skd-015-steps.sh` | Created | Runs the `SKD-015` steps as written |
| `scratch/skill-advisor-proposal-20261208T193711Z.md`, `scratch/rollback-20261208T193711Z.sh` | Created | The tune proposal and its rollback script |
<!-- /ANCHOR:what-built -->

---

<!-- ANCHOR:how-delivered -->
## How It Was Delivered

The loop test came first and failed on the unchanged YAML with one gateway call where two were expected, then passed after the one-line fix. The scenario's 18 steps ran as a script in a temporary tree before the file was written, and the validator then caught one forbidden verdict word, which was rephrased. The routing item ran `/doctor:skill-advisor tune` through discovery, analysis, a dry-run proposal, an apply behind a rollback script, a dist build, `advisor_rebuild`, `skill_graph_validate` and the advisor suite, with the operator's up-front approval at each gate. That reached five of seven, and the operator then approved a scorer change for the last two. Its tests failed first on the unchanged check and passed after it.
<!-- /ANCHOR:how-delivered -->

---

<!-- ANCHOR:decisions -->
## Key Decisions

| Decision | Why |
|----------|-----|
| Redirect the gateway's stdin, not the loop's input | `</dev/null` on the one node call is the smallest change, and the probe printed `fed=2 reached=2` with it |
| Put the loop test in the bookkeeping emission vitest | That file already tests what `deep-review.yaml` hands the gateway |
| Tune only the explicit lane | The doctor already led the lexical lane on the sk-git collisions, and the explicit lane, where sk-git read 1.0 from `commit` and the doctor 0, was the gap. No derived or lexical entry was needed |
| Pair every new phrase with re-pin, its stage or the repository root | A bare stage or commit word would pull git staging requests to the doctor. All five sk-git controls still route to sk-git |
| Finish the last two probes in the explainer check, not with more phrases | The two misses came from the confidence floor `isReadOnlyExplainer` sets, which no phrase boost lifts. The tune workflow may not edit the scorer, so the operator approved the change separately |
| Count a move only when it goes to a commit in the same sentence | The operator ruled out a bare `move`. Bounding the match to one sentence keeps a move in one sentence and a commit in another from reading as a write |
| Reword the missed phrase rather than widen the explainer check again | The phrase opened with a read-only verb, and the check's leading-verb return is what keeps a real "show me" request read-only. Opening the phrase with "stage" keeps its meaning and needs no scorer change |
| Keep the tune applied under the scorer change | The operator kept it. `scratch/rollback-20261208T193711Z.sh` undoes both advisor changes and rebuilds the dist |
| No `@review` dispatch at completion | This run is a leaf worker that may not dispatch another agent, so the conductor's own review stands in for the workflow's review step |
<!-- /ANCHOR:decisions -->

---

<!-- ANCHOR:verification -->
## Verification

| Check | Result |
|-------|--------|
| Self-check probe | Before `fed=2 reached=1 ids=F-001`, after `fed=2 reached=2 ids=F-001,F-002` |
| Bookkeeping vitest | Before the fix `Tests  1 failed \| 2 passed (3)`, after `Tests  3 passed (3)` |
| Contract drift | Before regeneration `STALE_SOURCE_DIGEST`, after `[CONTRACT DRIFT] OK commands=2` |
| Playbook validator | Before `scenarios=80 ... violations=0 warnings=12`, after `PASS ... scenarios=81 ... violations=0 warnings=12` |
| Markdown links | `check-markdown-links.cjs`: `0 broken` |
| Re-pin probes | Before `pass=2 fail=5`, after the tune `pass=5 fail=2`, after the explainer change `pass=7 fail=0` |
| sk-git controls | Before and after `pass=5 fail=0` |
| Command bridges | `derive-command-bridges.cjs --check` printed `"changed": []` |
| Advisor graph | `advisor_rebuild` exit 0, `skill_graph_validate` `isValid: true`, 0 errors, 3 warnings on metadata this run did not touch |
| Explainer tests | Before the change `Tests  2 failed \| 15 passed (17)`, after `Tests  17 passed (17)` |
| Advisor suite | After the tune `Tests  1 failed \| 3582 passed \| 4 skipped (3587)`, after the explainer change `Tests  1 failed \| 3585 passed \| 4 skipped (3590)`. Both runs fail only the description test on the leftover `system-skill-advisor` folder |
| Advisor typecheck | `npm run typecheck` exit 0 |
| Overlay suite | `tests 596`, `fail 0`; planned 598 while another agent edits those tests |
| Quality gate and hygiene | `NO_BLOCKER_FOUND`, exit 0, and hygiene printed nothing on every changed code file |
| Phrase reach after the reword | Before `"phrases": 272`, `"missed": 1`, the miss topped by `command-doctor-helper`, and the phrase-reach test failing `1 !== 0`. After `"status": "ok"`, `"missed": 0`, and the test passing |
| Bridges, dist and probes after the reword | `derive-command-bridges.cjs --check` `"changed": []`; build exit 0; re-pin probes `pass=7 fail=0`; sk-git controls `pass=5 fail=0` |
| Suites after the reword | Overlay suite with the contract and phrase-reach tests `tests 603`, `pass 603`, `fail 0`; advisor suite `Tests  3586 passed \| 4 skipped (3590)`, 0 failed |
<!-- /ANCHOR:verification -->

---

<!-- ANCHOR:limitations -->
## Known Limitations

1. **A move phrased across two sentences still reads as a question.** "Move the copy to the new layout. Then show me the last commit" keeps the explainer floor, by design.
2. **The advisor suite has one failure this run did not cause.** `.skilled/skills/system-skill-advisor/` is a gitignored leftover with no SKILL.md, and the description test lists every folder.
3. **Changelog entries are not written.** The spec leaves them to the operator before the commit, for system-deep-loop, system-skilled-doctor and system-skilled-advisor.
<!-- /ANCHOR:limitations -->

---
