---
title: "Implementation Summary: 004-open-items"
description: "Every deep-review self-check row now reaches the ledger, scenario SKD-015 covers the repository-root re-pin stage, and five of seven staged re-pin probes route to system-skilled-doctor while sk-git keeps all five of its own. Two probes stay blocked by the advisor's read-only explainer floor."
trigger_phrases:
  - "open items implementation summary"
importance_tier: "normal"
contextType: "implementation"
_memory:
  continuity:
    packet_pointer: "system-skilled-doctor/009-flat-consumer-layout/005-review-remediation/004-open-items"
    last_updated_at: "2026-12-08T20:00:00Z"
    last_updated_by: "implement-worker"
    recent_action: "Built the self-check stdin fix, SKD-015 and the advisor tune; routing stopped at 5 of 7 probes"
    next_safe_action: "Operator rules on the explainer floor"
    blockers:
      - "P02 and P07 floored at confidence 0.25 by isReadOnlyExplainer, which the tune workflow may not change"
      - "Advisor suite fails one test on a gitignored leftover folder, .skilled/skills/system-skill-advisor"
    key_files:
      - ".skilled/commands/deep/assets/deep-review.yaml"
      - ".skilled/skills/system-skilled-doctor/manual-testing-playbook/overlays/repository-root-repin-stage.md"
      - ".skilled/skills/system-skilled-advisor/runtime/lib/scorer/lanes/explicit.ts"
      - ".skilled/commands/doctor/_routes.yaml"
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "implement-005-004-open-items"
      parent_session_id: null
    completion_pct: 85
    open_questions:
      - "Should the read-only explainer floor treat re-pin and move as write verbs, so a re-pin request that says show is not read as a question?"
    answered_questions:
      - "A top-1 command-doctor-overlay-repin row counts as a pass (operator, at dispatch)"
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
| **Completed** | Partly, 2026-12-08. The stdin fix and SKD-015 are done; the routing item stopped at 5 of 7 probes |
| **Level** | 1 |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:what-built -->
## What Was Built

### 004-open-items

A deep review's self-check now records every adjudication it makes, not only the first. An operator has a scenario, `SKD-015`, for staging a re-pin of a tree vendored at the repository root. A request to stage that re-pin, or to re-pin the repository root, now reaches the doctor skill in five of the seven probe wordings, and git's own requests still reach sk-git.

The self-check loop fed its rows to `while read` through a heredoc, and the gateway call inside the loop inherited that heredoc as its stdin. The gateway read it, so every row after the first was gone. The call now reads `/dev/null`.

Two of the seven re-pin wordings still miss. Both say "show" and use no write verb the advisor's read-only explainer check knows, since "re-pin" and "move" are not on its list. The advisor therefore treats them as questions and floors every candidate's confidence at 0.25, and the helper fallback wins, although the doctor now leads both on score. That check lives in the scorer's fusion logic, which the tune workflow may not edit, so the routing item stopped there as the operator instructed.

### Files Changed

| File | Action | Purpose |
|------|--------|---------|
| `.skilled/commands/deep/assets/deep-review.yaml` | Modified | `</dev/null` on the self-check gateway call |
| `.skilled/skills/system-deep-loop/runtime/tests/unit/deep-review-bookkeeping-emission.vitest.ts` | Modified | The two-row self-check test |
| `.skilled/commands/deep/assets/compiled/deep-review.contract.markdown` | Regenerated | Source digest of the edited YAML |
| `.skilled/skills/system-skilled-doctor/manual-testing-playbook/overlays/repository-root-repin-stage.md` | Created | Scenario `SKD-015` |
| `.skilled/skills/system-skilled-doctor/manual-testing-playbook/manual-testing-playbook.md` | Modified | Wave row, `SKD-015` section, `/doctor:overlay` range and coverage row |
| `.skilled/skills/system-skilled-doctor/README.md`, `manual-testing-playbook/doctor-commands/README.md` | Modified | Ranges now end at `SKD-015` |
| `.skilled/commands/doctor/_routes.yaml` | Modified | Four repin trigger phrases |
| `.skilled/skills/system-skilled-advisor/runtime/scripts/command-bridges/command-bridges.generated.json` | Regenerated | Repin command row phrases |
| `.skilled/skills/system-skilled-advisor/runtime/lib/scorer/projection.ts` | Regenerated | The generated command-bridge block, repin row only |
| `.skilled/skills/system-skilled-advisor/runtime/lib/scorer/lanes/explicit.ts` | Modified | Five PHRASE_BOOSTS entries for system-skilled-doctor |
| `scratch/skd-015-steps.sh` | Created | Runs the `SKD-015` steps as written |
| `scratch/skill-advisor-proposal-20261208T193711Z.md`, `scratch/rollback-20261208T193711Z.sh` | Created | The tune proposal and its rollback script |
<!-- /ANCHOR:what-built -->

---

<!-- ANCHOR:how-delivered -->
## How It Was Delivered

The loop test came first and failed on the unchanged YAML with one gateway call where two were expected, then passed after the one-line fix. The scenario's 18 steps ran as a script in a temporary tree before the file was written, and the validator then caught one forbidden verdict word, which was rephrased. The routing item ran `/doctor:skill-advisor tune` through discovery, analysis, a dry-run proposal, an apply behind a rollback script, a dist build, `advisor_rebuild`, `skill_graph_validate` and the advisor suite, with the operator's up-front approval at each gate.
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
| Stop the routing item at 5 of 7 | The two misses come from `isReadOnlyExplainer` in the scorer, which the tune workflow forbids editing. The operator's instruction was to stop and report rather than widen |
| Keep the applied tune instead of rolling it back | It moved the probes from 2 to 5 passing with no control lost, and the one suite failure is a leftover folder the change does not touch. `scratch/rollback-20261208T193711Z.sh` undoes it |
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
| Re-pin probes | Before `pass=2 fail=5`, after `pass=5 fail=2` (P02 and P07 fail) |
| sk-git controls | Before and after `pass=5 fail=0` |
| Command bridges | `derive-command-bridges.cjs --check` printed `"changed": []` |
| Advisor graph | `advisor_rebuild` exit 0, `skill_graph_validate` `isValid: true`, 0 errors, 3 warnings on metadata this run did not touch |
| Advisor suite | `Tests  1 failed \| 3582 passed \| 4 skipped (3587)`. The failure names the leftover `system-skill-advisor` folder |
| Overlay suite | `tests 596`, `fail 0`; planned 598 while another agent edits those tests |
| Quality gate and hygiene | `NO_BLOCKER_FOUND`, exit 0; hygiene printed nothing on the three changed code files |
<!-- /ANCHOR:verification -->

---

<!-- ANCHOR:limitations -->
## Known Limitations

1. **Two re-pin wordings still miss.** P02 and P07 say "show" with no write verb the read-only explainer check knows, so every candidate is floored at confidence 0.25. Adding `re-pin`, `repin` and `move` to that check's write verbs in `scorer/text.ts` is the likely fix, outside what the tune may change.
2. **The advisor suite has one failure this run did not cause.** `.skilled/skills/system-skill-advisor/` is a gitignored leftover with no SKILL.md, and the description test lists every folder.
3. **Changelog entries are not written.** The spec leaves them to the operator before the commit, for system-deep-loop, system-skilled-doctor and system-skilled-advisor.
<!-- /ANCHOR:limitations -->

---
