---
title: "Implementation Summary"
description: "Every generated store is rebuilt for the removal and the rename, compiled routing serves all eight hubs again, and every touched suite matches main."
trigger_phrases:
  - "rebuild and verify implementation summary"
importance_tier: "normal"
contextType: "general"
_memory:
  continuity:
    packet_pointer: "system-cli-orchestration/dispatch-surface-maintenance/006-classifier-removal-and-hub-rename/004-rebuild-and-verify"
    last_updated_at: "2026-12-11T11:09:17Z"
    last_updated_by: "generate-context"
    recent_action: "Rebuilt stores and manifests; fixed the hub tiebreaker"
    next_safe_action: "Commit the branch, then merge after main commits its roster edits"
    packet_purpose: "Purpose: Every generated artifact matches the new tree and the test gates pass."
    blockers: []
    key_files:
      - "specs/system-cli-orchestration/dispatch-surface-maintenance/006-classifier-removal-and-hub-rename/004-rebuild-and-verify/tasks.md"
    session_dedup:
      fingerprint: "sha256:5db759b62ad4b6ce94f3309723926ba2cfab619ddacf31379adf0e0f45b1e690"
      session_id: "scaffold-004-rebuild-and-verify"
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
<!-- FILL: Fill the folder name, the completion date and the level. Use the real date. GOOD: `004-rotate-logs-keep`. Completed 2026-10-24. Level 1. WEAK: Folder: TBD. -->

| Field | Value |
|-------|-------|
| **Spec Folder** | 004-rebuild-and-verify |
| **Completed** | 2026-12-11 |
| **Level** | 1 |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:what-built -->
## What Was Built

The generated stores now match the tree. The advisor graph, its database, the trigger index and the retrieval fixtures name neither the classifier nor the old hub. Compiled routing serves all eight hubs again, and the renamed hub routes a dispatch request to `cli-opencode`.

### Phase 4: rebuild-and-verify

The rebuild found three faults that the rename and removal had left behind, and each one is fixed. First, the sk-doc, system-deep-loop and renamed CLI hub manifests carried policy hashes from before the change, so those hubs fell back to legacy serving. Second, the advisor's Python iteration-loop tiebreaker found the CLI hub by its `cli-` prefix, so after the rename it stopped demoting the hub below a loop command. Third, two advisor tests pinned the old hub count and one pinned a fixture hash that the rename changed.

### Files Changed

| File | Action | Purpose |
|------|--------|---------|
| `.skilled/skills/system-skilled-advisor/runtime/scripts/skill-graph.json` and `runtime/database/` | Rebuilt | Advisor graph without the classifier, under the new hub name |
| `.skilled/skills/system-spec-kit/runtime/data/trigger-index.json` and `runtime/cli/retrieval/fixtures/` (3 files) | Regenerated | Retrieval index for the current corpus |
| `.skilled/bin/lib/compiled-routing/013-live-activation/activation/{sk-doc,system-cli-orchestration,system-deep-loop}/manifest.json` and their authored twins | Re-minted | Manifests carry the current policy hashes |
| `.skilled/skills/system-skilled-advisor/runtime/scripts/skill_advisor.py` | Modified | The iteration-loop tiebreaker names the CLI hub by id |
| `.skilled/skills/system-skilled-advisor/runtime/tests/python/test_skill_advisor.py` | Modified | Regression test for that tiebreaker |
| `.skilled/skills/system-skilled-advisor/runtime/tests/compiled-routing-hub-registry.vitest.ts`, `scripts/routing-accuracy/scorer-eval-baseline.json` | Modified | Hub counts 8 and 9, and the re-pinned holdout hash |
| `.skilled/skills/sk-doc/scripts/tests/code-folder/baseline-readme-verdicts.json` (via `--write`) | Rebuilt | README verdict baseline for 1,288 tracked READMEs |
| Three research `skill-graph.sqlite` snapshots under the advisor specs track | Pruned | Classifier rows deleted, hub renamed, database vacuumed |
| `.skilled/skills/system-cli-orchestration/cli-pi/SKILL.md` and `ROUTER.md` | Modified | Classifier Calls section, its two rules and the `CLASSIFIER` intent signal removed, and the hub manifest re-minted |
| `.skilled/skills/sk-code/graph-metadata.json`, `.skilled/skills/system-skilled-advisor/graph-metadata.json` | Modified | Hub edges raised to 0.45 and 0.75 so they survive the graph lane's four-edge cut |
<!-- /ANCHOR:what-built -->

---

<!-- ANCHOR:how-delivered -->
## How It Was Delivered

Main's numbers were recorded first. Then each store was rebuilt with its own generator: `init-skill-graph.sh` for the graph, `generate-trigger-index.mjs` for the index and fixtures, `compiled-route-manifest.cjs refresh` for the manifests, `npm run build` for the advisor `dist`, and `test_readme_verdict_parity.py --write` for the README baseline. Every suite ran here and on main, and the delta for each was explained. A failing advisor test either matched a fault fixed at its source or a pinned value the change legitimately moved.
<!-- /ANCHOR:how-delivered -->

---

<!-- ANCHOR:decisions -->
## Key Decisions

| Decision | Why |
|----------|-----|
| Name the hub in the Python tiebreaker instead of reverting the rename's id | The advisor projects only top-level skills, so the hub was the one `cli-` skill this rule ever demoted. Naming it restores main's behavior, which the probes confirm |
| Leave the TypeScript `fusion.ts` `cli-` tool-name rule as is | It is written for leaf tools that wrap one named CLI. The hub matched it only by its old prefix, and its new id still matches by its full spaced name |
| Remove cli-pi's Classifier Calls section | Operator answer to "Should it stay?": "Remove it" |
| Re-weight the two hub edges | The graph lane follows four edges per skill and breaks weight ties by id, so the renamed hub fell out of the cut and "opencode go route" went to sk-code. Operator answer: "Re-weight two edges (Recommended)". The new weights restore main's edge sets |
| Refresh graph metadata only in packets whose docs this change edited | The rename and scrub edited docs in 1,264 packets without re-deriving their fingerprints. A repo-wide refresh would also have rewritten drift that already exists on main |
| Leave the classifier removal out of the v4.2.1.0 changelog | That release shipped before the removal. Its entry belongs in the next release note, so this change only rewrote paths there |
| Prune the research database snapshots rather than delete them | They are measurement evidence for another packet. Only the classifier rows and the old name go, and `VACUUM` clears the freed pages |
<!-- /ANCHOR:decisions -->

---

<!-- ANCHOR:verification -->
## Verification

| Check | Main | Here |
|-------|------|------|
| Advisor vitest | 3,586 passed, 4 skipped | 3,586 passed, 4 skipped |
| Advisor Python suite | 137/0 | 138/0, with the new tiebreaker test, which fails without the fix |
| `compiled-route-hub-registry.test.cjs` | 18/22 | 18/22, the same four failures |
| `compiled-route-sync.cjs --check` and `--verify` | 9 hubs | 8 hubs, both pass, 8 of 8 serve compiled |
| sk-skill-check, rule-checks plus stdin-deadline | 57/57, 88/88 | 57/57, 85/85 (Jev tests deleted) |
| Cite-drift scan and gate | 67/67, 5/5 | 23/23, 5/5 (Jev measurement tests deleted) |
| Fan-out vitest | 158/158 | 143/143 (Jev arm tests deleted) |
| Spec-kit retrieval vitest, with `check-source-tags` | 177 plus 1 skipped | 196 plus 1 skipped |
| README verdict parity | PASS | PASS after `--write`, 1,288 files |
| Agent mirror sync | OK | OK |
| `ci-router-vocabulary-reach.cjs` | PASSED | PASSED after the edge re-weight |
| `generate-trigger-index.mjs --check` | n/a | exit 0 |
| Doctor `sk-skill-check` on the hub | 2 findings | 1 finding, the same changelog frontmatter one main has |
| Raw sweep, tracked and untracked, `context/` excluded | n/a | Only three-byte `jev` runs inside compressed images, plus the `skill_advisor.py` prompt-injection false positive |
| `/local-doc-alignment` over the change, Luna xhigh fast, 8 lanes | n/a | 705 docs, 15 open findings, every one also present on main. The only old-name hits are this packet's own docs. Report in `../alignment/doc-alignment/report.md` |
| `/local-skilled-alignment` over the change, Luna xhigh fast | n/a | Battery 564 pass, 80 fail. The cause of 76 packet failures and the stale deep-loop contracts was this change, and both are fixed. Report in `../alignment/skilled-alignment/report.md`, recheck in `../alignment/skilled-recheck/recheck.md` |
| `check-contract-drift.cjs` | OK, 2 commands | OK, 2 commands, after recompiling `deep/review` and `deep/research` |
| `validate.sh --strict` on every changed packet | n/a | 1,256 of 1,258 pass after the graph-metadata refresh. Both failures fail identically on main |
| Merge of main (four commits, OpenScale slot cap and sk-design removal) | n/a | Rename conflicts resolved so main's cli-opencode, cli-pi and `010-openscale-concurrency-limit` edits sit under the new hub and track. No tracked file outside this packet names the old hub |
| Ten alignment findings fixed by DeepSeek Flash max workers through `opencode run` | n/a | 10 of 10 DONE, each diff checked against the code it cites. The CLI gold builder now throws `GOLD_MISMATCH` on a wrong fixture expectation and still builds 17 cases from the real one |
| `compiled-route-guard.cjs` after the rebuild | n/a | All hubs fresh or excused. The Vibe playbook records the live policy hash `dabf6804...` |
| `relocate-real-pipeline.vitest.ts` after commit | 4/4 | 4/4 |
| Advisor probes PRB-01, PRB-02, D-S8-01 and D-S8-02 after the new intent signals | n/a | "external CLI" dispatch now ranks the hub first (Python 0.95, TS 0.87) and the routing-maintenance probe ranks system-skilled-advisor first (Python 0.95, TS 0.82). Code-mode and hub controls keep their top-1. Python suite 138/0, vitest 3,586 passed and 4 skipped, router vocabulary reach PASSED |
| Alignment assets after the merge | n/a | The 9 `executors.json` preamble paths and 2 `topics.json` code roots name `system-cli-orchestration`, and each path exists |
<!-- /ANCHOR:verification -->

---

<!-- ANCHOR:limitations -->
## Known Limitations

1. **The benchmark report finding stays open.** BAT-01 flags `hub-reports/system-cli-orchestration.md` in the 2026-07-21 benchmark sweep, but all seven hub reports in that sweep fail `validate_document.py` the same way, because the validator falls back to README rules for this report type. The fix is a document-type rule in sk-doc's validator, a separate change.
<!-- /ANCHOR:limitations -->

---


