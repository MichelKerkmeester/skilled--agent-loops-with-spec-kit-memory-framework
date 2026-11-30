---
title: "Implementation Summary"
description: "Planned state of phase 5: nothing is built yet."
trigger_phrases:
  - "recipe gallery implementation summary"
importance_tier: "normal"
contextType: "general"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/003-openbot-parity-build/018-improvements-build/005-recipe-gallery"
    last_updated_at: "2026-11-29T18:41:01Z"
    last_updated_by: "018-plan-writer"
    recent_action: "Planned the phase"
    next_safe_action: "Build from tasks.md T000 once 018.017 and 018.015 have merged"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "scaffold-005-recipe-gallery"
      parent_session_id: null
    completion_pct: 0
    open_questions: []
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: impl-summary-core | v2.4 -->
# Implementation Summary

<!-- SPECKIT_LEVEL: 2 -->
<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->

---

<!-- ANCHOR:metadata -->
## Metadata

| Field | Value |
|-------|-------|
| **Spec Folder** | 005-recipe-gallery |
| **Status** | Draft |
| **Completed** | Not yet |
| **Level** | 2 |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:what-built -->
## What Was Built

Nothing is built yet. The 018 plan unit wrote this folder's docs on 2026-11-29.

### Phase 5: recipe-gallery

Five recipes ship that run on today's runtime and a create route starts from one. A gate keeps every recipe valid and the operator starts a new bot from a recipe that already runs with no runtime file changes.

### Files Changed

| File | Action | Purpose |
|------|--------|---------|
| `.skilled/skills/system-skilled-bots/assets/recipes/<name>/BOT.md` and `recipe.json` for `nightly-report`, `commit-reviewer`, `ci-queue-worker`, `review-then-fix` and `artifact-hand-off` | Planned | The five shipped recipes |
| `.skilled/skills/system-skilled-bots/assets/recipes/README.md` | Planned | The gallery index |
| `.skilled/skills/system-skilled-bots/scripts/recipe-instantiate.cjs` | Planned | The instantiate helper |
| `.skilled/skills/system-skilled-bots/runtime/tests/recipe-gate.vitest.ts` | Planned | The conformance gate test |
| `.skilled/skills/system-skilled-bots/feature-catalog/feature-catalog.md`, `skilled-bot-creation/references/bot-definition.md`, `skilled-bot-creation/SKILL.md`, `mode-registry.json`, `hub-router.json` and `command-metadata.json` | Planned | The gallery index, the recipe input and the create aliases |
| `.skilled/commands/bots/create.md` and its three assets | Planned | The recipe input and the printed command step |
| `command-prompts.jsonl`, `command-routing-baseline.json` and `command-bridges.generated.json` | Planned | The new plain row, the recaptured baseline and the regenerated bridges |
| The runtime mirrors of the create command | Planned | The mirrored create command |
<!-- /ANCHOR:what-built -->

---

<!-- ANCHOR:how-delivered -->
## How It Was Delivered

Base: 1f9668be83d948eb9bcb7e33b76e5948fa90cbc3

Not delivered yet. Z4 fills this section after the build.

### Deviations

The plan unit wrote these docs from the 018 plan and recorded these deviations from it, each with its evidence.

| # | Deviation | Evidence |
|---|-----------|----------|
| 1 | Every author name reads `create`, and 005 depends on 018.015 | Operator answer of 2026-11-29, decision Q040: the rename runs first |
| 2 | REQ-006 keeps the WF-12 prompt check, now as `"workflowMode":"skilled-bot-creation"` | The hub router prints `"action":"defer"` for that prompt today, so it can only pass after this child adds the aliases |
| 3 | REQ-007 names the corpus path and the slice test command | The plan wrote `<command-prompts.jsonl>` and "the advisor's `command-routing-slice` test" |
| 4 | Criteria are folded to seven | The plan listed nine, and `check-goal.cjs` allows three to seven |
| 5 | Every goal criterion is written out in full from the repository root | The plan's S1 to S7 use `vt`, `ct`, `rows_tested`, `$RT` and `$F`, which only tasks.md defines, so a goal line using them would fail with `command not found` |
| 6 | Acceptance checks that need a shell pipe or an alternation sit in labelled fences under the table | A raw copy of a cell's `\|` reaches the shell as a literal backslash and pipe, which breaks both a pipe and an alternation group |
| 7 | The hub's activation manifest and its authored twin under `specs/sk-doc/z_archive/` changed, though no task's Files list names them | The compiled route printed `"servingAuthority":"legacy"` for the WF-12 prompt until `compiled-route-manifest.cjs refresh` re-minted the hash, which covers `SKILL.md`, the router and the registry |
| 8 | The trigger index and its three retrieval fixtures were regenerated and then restored, left for the regeneration at merge | T007's Files list does not name them, and the stale base index made the regeneration a 91k-line diff |
| 9 | `scripts/README.md` lists `recipe-instantiate.cjs` in its tree and key files, though no task's Files list names it | It is a sync of the file this child added, so the README no longer omits a script that ships in its folder |
| 10 | The helper refuses a `bot_id` outside the bot id rule and any write path outside `bots/` | A value such as `../x` or an absolute path wrote outside the checkout's `bots/` folder. The new `WF-13 refuses a bot id` tests fail with the guard removed |
| 11 | `evidence/author-recipe-run.txt` was recorded again after the first commit | The commit hook added `version: 1.0.0.0` to each recipe `BOT.md`, so the first record no longer matched the recipe |
| 12 | The hub's own `.skilled/skills/system-skilled-bots/graph-metadata.json` was committed with the alias fix | The pre-commit skill-authoring gate blocked the commit until `generate-router-intent-signals.cjs --write --hub system-skilled-bots` added the nine surviving create phrases to it. It is the skill's metadata, not a spec folder's |
| 13 | The unit orchestrator ran the manifest refresh, the twin copy and the intent-signal generator itself, not through a worker | Each is a generator the commit hook runs or names as its fix, and the orchestrator also needed the refresh to replay the canary cases before the commit |
| 14 | The alias fix and the hub router keyword change landed in one commit | The activation manifest hash covers the hub's `SKILL.md`, and the commit hook re-mints from the working tree, so two commits would have minted a hash over a file the first did not hold |
<!-- /ANCHOR:how-delivered -->

---

<!-- ANCHOR:decisions -->
## Key Decisions

| Decision | Why |
|----------|-----|
| A recipe is copied at creation | No `BOT.md` points at a recipe |
| `recipe.json` lists parameters as `{name, prompt, required}` | Each `BOT.md` carries an origin comment |
| `/bots:create` gains one optional recipe input | It ends by printing operator commands and runs none |
| The gate test lives in `runtime/tests/` | Vitest includes only `tests/**/*.vitest.ts`, so this departs from the seed's "under scripts/" |
| Workflow, loop, recipe and trigger phrases join the create mode's aliases and router class | They never join the hub-identity class |
<!-- /ANCHOR:decisions -->

---

<!-- ANCHOR:verification -->
## Verification

| Check | Result |
|-------|--------|
| Goal criteria and acceptance rows | Not run. Each fails today, because nothing is built. |
<!-- /ANCHOR:verification -->

---

<!-- ANCHOR:limitations -->
## Known Limitations

1. **The Level 2 sizing rests on inferred line estimates.** The 018 plan gives an S row as about 90 lines with tests, an M row about 300 and an L row about 800. It says the estimates are inferred, not measured. The phase diff line count at Z4 would confirm or correct the level.
2. **The W21 bound of 4 Vibe workers at once is the plan's allocation.** The 018 plan sets this child at 4 workers inside a W21 of 9. The wave's elapsed time at Z4 would confirm the bound holds.
3. **The advisor does not send a make-a-workflow request to this hub.** The recaptured command routing baseline pins the WF-12 prompt as a miss: its top is `sk-code`, and the bots hub is not in its top three. The live advisor sends that prompt to `sk-code` at 0.95, and `make a bot workflow from a recipe` gets no recommendation. REQ-006 and REQ-007 pass as written because V-006 is scoped to the hub, so a make-a-workflow request reaches create only after something else picked the hub. A hub-wide `make a workflow` signal would shadow `sk-code`, so this limit is recorded rather than coded around.
<!-- /ANCHOR:limitations -->

---


