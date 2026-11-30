---
title: "Implementation Summary"
description: "Phase 5 is built: five recipes, the instantiate helper, the gate test and a create route that starts from a recipe."
trigger_phrases:
  - "recipe gallery implementation summary"
importance_tier: "normal"
contextType: "general"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/003-openbot-parity-build/018-improvements-build/005-recipe-gallery"
    last_updated_at: "2026-11-30T19:10:00Z"
    last_updated_by: "018-005-unit-orchestrator"
    recent_action: "Closed the phase after two review rounds"
    next_safe_action: "A narrow third review of the advisor fix and the canaries, then the merge"
    blockers: []
    key_files:
      - ".skilled/skills/system-skilled-bots/scripts/recipe-instantiate.cjs"
      - ".skilled/skills/system-skilled-bots/runtime/tests/recipe-gate.vitest.ts"
      - ".skilled/skills/system-skilled-bots/assets/recipes/README.md"
      - ".skilled/commands/bots/assets/bots-create-auto.yaml"
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "scaffold-005-recipe-gallery"
      parent_session_id: null
    completion_pct: 100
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
| **Status** | Complete |
| **Completed** | 2026-11-30 |
| **Level** | 2 |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:what-built -->
## What Was Built

Five recipes ship under `assets/recipes/`, each a `BOT.md` with `{{parameter}}` tokens and a `recipe.json` that lists its parameters, defaults, samples and operator commands. `scripts/recipe-instantiate.cjs` fills a recipe into a new `bots/<id>/BOT.md` and runs the definition checker over every recipe in its gate mode. `/bots:create` takes an optional `--recipe <name>` and ends by printing the recipe's operator commands. The gate test fills each recipe with its samples and checks the result.

### Phase 5: recipe-gallery

Five recipes ship that run on today's runtime and a create route starts from one. A gate keeps every recipe valid and the operator starts a new bot from a recipe that already runs with no runtime file changes.

### Files Changed

| File | Action | Purpose |
|------|--------|---------|
| `.skilled/skills/system-skilled-bots/assets/recipes/<name>/BOT.md` and `recipe.json` for `nightly-report`, `commit-reviewer`, `ci-queue-worker`, `review-then-fix` and `artifact-hand-off` | Created | The five shipped recipes |
| `.skilled/skills/system-skilled-bots/assets/recipes/README.md` | Created | The gallery index |
| `.skilled/skills/system-skilled-bots/scripts/recipe-instantiate.cjs` | Created | The instantiate helper |
| `.skilled/skills/system-skilled-bots/runtime/tests/recipe-gate.vitest.ts` | Created | The conformance gate test |
| `.skilled/skills/system-skilled-bots/feature-catalog/feature-catalog.md`, `skilled-bot-creation/references/bot-definition.md`, `skilled-bot-creation/SKILL.md`, `mode-registry.json`, `hub-router.json` and `command-metadata.json` | Modified | The gallery index, the recipe input and the create aliases |
| `.skilled/commands/bots/create.md` and its three assets | Modified | The recipe input and the printed command step |
| `command-prompts.jsonl`, `command-routing-baseline.json` and `command-bridges.generated.json` | Modified | The new plain row, the recaptured baseline and the regenerated bridges |
| The runtime mirrors of the create command | No change | The mirrors point at the command file, and every mirror check passes |
| `.skilled/skills/system-skilled-bots/ROUTER.md`, `SKILL.md`, `README.md`, `description.json` and `graph-metadata.json` | Modified | The hub's fallback keywords, mode table, descriptions and the two bot-specific advisor phrases |
| `.skilled/skills/system-skilled-bots/skilled-bot-creation/README.md` and `ROUTER.md`, and `feature-catalog/definition/bot-definition-contract.md` and `feature-catalog/hub-routing/four-mode-hub-routing.md` | Modified | The create mode pages name the recipe |
| `.skilled/skills/system-skilled-bots/scripts/README.md`, `ARCHITECTURE.md` and `assets/architecture-map.html` | Modified | The helper in the scripts tree and the built tags |
| `.skilled/commands/README.txt` | Modified | The create row names the recipe option |
| The hub's activation manifest and `canary-cases.v1.json`, each with its twin under `specs/sk-doc/z_archive/` | Modified | The re-minted policy hash and ten new canary cases |
<!-- /ANCHOR:what-built -->

---

<!-- ANCHOR:how-delivered -->
## How It Was Delivered

Base: e85ab8a0a1918ca32a56f3160eb5573a73010c88

The unit orchestrator briefed every task to a CLI worker. W1 and W2 built the recipes, the helper, the gate test and the create route, and T008 recorded one authoring run from `commit-reviewer`. After 018.003 merged as `e85ab8a0a19`, Z1 synced the pages and Z5 moved the architecture tags to built. Vibe answered `402 Vibe budget exhausted` from then on, so every later task ran on cli-devin or cli-pi, at most two at once. Two Fable medium review rounds followed. Round one returned 7 P1 and 5 P2, and round two 1 P1 and 8 P2. Each code fix carries a test that fails with the fix reverted, and `evidence/review.md` records every finding.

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
| 12 | The hub's own `.skilled/skills/system-skilled-bots/graph-metadata.json` was committed with the alias fix | The pre-commit skill-authoring gate blocked the commit until `generate-router-intent-signals.cjs --write --hub system-skilled-bots` added the two bot-specific create phrases to it, after a first pass that carried nine was cut back. It is the skill's metadata, not a spec folder's |
| 13 | The unit orchestrator ran the manifest refresh, the twin copy and the intent-signal generator itself, not through a worker | Each is a generator the commit hook runs or names as its fix, and the orchestrator also needed the refresh to replay the canary cases before the commit |
| 14 | The alias fix and the hub router keyword change landed in one commit | The activation manifest hash covers the hub's `SKILL.md`, and the commit hook re-mints from the working tree, so two commits would have minted a hash over a file the first did not hold |
| 15 | `Base:` moved from `1f9668be83d` to `e85ab8a0a19` | The merge of 018.003 brought four runtime files into the two-dot diff from the old base. This unit's own diff touches none, so V-RT measures from the merged head |
| 16 | The recipe alias is `a bot from a recipe` and `recipe gallery` is gone, where the second review asked for `bot from a recipe` | With `bot from a recipe`, `schedule the bot from a recipe gallery entry` still routed to create. Only the narrower pair returns all four canary prompts to their base outcomes |
| 17 | The generic workflow and loop phrases stay in the compiled route aliases and left the hub's advisor signals | The second review measured them taking spec planning, Rust and n8n requests in the advisor. In the compiled route they only act once a request reached this hub |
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
| The create aliases in `mode-registry.json` and `hub-router.json` are `make a workflow`, `build a workflow`, `create a workflow`, `make a loop`, `build a loop`, `bot recipe`, `a bot from a recipe` and `make a bot that triggers when`. Only `bot recipe` and `make a bot that triggers when` reach the advisor through `ROUTER.md` and `graph-metadata.json` | A generic phrase in the advisor took other hubs' requests, so only bot-specific phrases reach it. None of them joins the hub-identity class |
<!-- /ANCHOR:decisions -->

---

<!-- ANCHOR:verification -->
## Verification

| Check | Result |
|-------|--------|
| `cd .skilled/skills/system-skilled-bots/runtime && npm test` under the suite lock | 59 files and 909 tests passed, exit 0 |
| `cd .skilled/skills/system-skilled-bots/runtime && npm run typecheck` | exit 0 |
| `node .skilled/skills/system-skilled-bots/scripts/recipe-instantiate.cjs --check` | Five `PASS` lines, exit 0 |
| `cd .skilled/skills/system-skilled-bots/runtime && NO_COLOR=1 npx vitest run tests/recipe-gate.vitest.ts` | 24 tests passed |
| `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-bots` | `PASS`, `scenarios=58`, `violations=0` |
| `node .skilled/bin/compiled-route-sync.cjs --check` | `all 9 hubs resolve` and `all 69 served copies match`, exit 0 |
| The hub's 79 canary cases replayed through `node .skilled/bin/compiled-route.cjs` | 76 match. The 3 misses are the cases the base `e85ab8a0a19` also misses |
| `node .skilled/skills/system-skill-advisor/runtime/scripts/command-bridges/derive-command-bridges.cjs --check` | `"changed": []`, exit 0 |
| `cd .skilled/skills/system-skill-advisor/runtime && npx vitest run tests/command-routing-slice.vitest.ts` | 12 tests passed |
| `node .skilled/skills/sk-doc/sk-create-skill/scripts/generate-router-intent-signals.cjs --check --hub system-skilled-bots` | `RESULT: PASSED` |
| The seven prompt and runtime mirror `--check` scripts under `system-spec-kit/runtime/cli/` | Each exits 0 |
| V-RT from `acceptance-criteria.md` | `0` |
| `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/005-recipe-gallery --strict` | `RESULT: PASSED` with 0 errors and 0 warnings, and no `Unmet` row in `acceptance-criteria.md` |
<!-- /ANCHOR:verification -->

---

<!-- ANCHOR:limitations -->
## Known Limitations

1. **The Level 2 sizing rests on inferred line estimates.** The 018 plan gives an S row as about 90 lines with tests, an M row about 300 and an L row about 800. It says the estimates are inferred, not measured. The phase diff line count at Z4 would confirm or correct the level.
2. **The W21 bound of 4 Vibe workers at once is the plan's allocation.** The 018 plan sets this child at 4 workers inside a W21 of 9. The wave's elapsed time at Z4 would confirm the bound holds.
3. **The advisor does not send a make-a-workflow request to this hub.** Measured on 2026-11-30 with the live advisor after its reindex: the WF-12 prompt goes to `sk-code` at 0.95, then `mcp-tooling` and `cli-external-orchestration`, with the bots hub out of the top three. `make a workflow`, `create a workflow` and `create a workflow in n8n` get no recommendation. `build a workflow for spec planning` goes to `system-spec-kit`, and `build a loop in rust that retries the request` and `write a rust parser from a recipe file` go to `sk-code`. `make a bot workflow from a recipe` goes to the bots hub at 0.82 and `make a bot that triggers when CI fails` at 0.8587. Only `bot recipe` and `make a bot that triggers when` reach the advisor, so a generic workflow or loop request routes to create only once it already reached this hub. A hub-wide `make a workflow` signal would take spec planning, Rust and n8n requests from their own skills, so this limit is recorded rather than coded around.
<!-- /ANCHOR:limitations -->

---


