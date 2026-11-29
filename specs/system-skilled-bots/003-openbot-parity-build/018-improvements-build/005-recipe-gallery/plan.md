---
title: "Implementation Plan: Phase 5: recipe-gallery"
description: "Built in three build waves on Vibe `deepseek-flash`: the five recipes and the create route land first, then the instantiate helper, the gate test and the gallery index, then one recorded authoring run before the tail."
trigger_phrases:
  - "recipe gallery plan"
importance_tier: "normal"
contextType: "general"
packet_pointer: "system-skilled-bots/003-openbot-parity-build/018-improvements-build/005-recipe-gallery"
last_updated_by: "018-plan-writer"
---
<!-- SPECKIT_TEMPLATE_SOURCE: plan-core | v2.4 -->
# Implementation Plan: Phase 5: recipe-gallery

<!-- SPECKIT_LEVEL: 2 -->

---

<!-- ANCHOR:summary -->
## 1. SUMMARY

### Technical Context

| Aspect | Value |
|--------|-------|
| **Language/Stack** | TypeScript runtime under `.skilled/skills/system-skilled-bots/runtime` tested by vitest, plus the skill and command files under `.skilled/skills/system-skilled-bots` and `.skilled/commands/bots`. No `bots.cjs` and no crate file is in this child's Files list |
| **Framework** | None: plain TypeScript modules, a Node CLI and markdown skill and command files |
| **Storage** | None: no D row names a file under the bots state root, and the recipes are files under `.skilled/skills/system-skilled-bots/assets/recipes` |
| **Testing** | vitest in the runtime, plus `npm run typecheck` and the advisor's `command-routing-slice` test |

### Overview
Recipes that run on today's runtime, a create route that starts from one, and a gate that keeps them valid, with no runtime file changes. Five recipe folders ship under the skill's assets, each a `BOT.md` and a `recipe.json` whose parameters are `{name, prompt, required}`, and a recipe is copied at creation so no `BOT.md` points at one. `/bots:create` gains one optional recipe input and ends by printing operator commands it never runs, the workflow, loop, recipe and trigger phrases join the create mode's aliases and router class, and a gate test in `runtime/tests/` instantiates every shipped recipe and runs the definition checker on the result.
<!-- /ANCHOR:summary -->

---

<!-- ANCHOR:quality-gates -->
## 2. QUALITY GATES

### Definition of Ready
- [ ] Every unit in "Depends on" has merged into `system-skilled-bots`
- [ ] The Measured Behavior checks in `spec.md` have been re-run on the merged code and still show the gap
- [ ] `Base: <sha>` is written in `implementation-summary.md`

### Definition of Done
- [ ] Five recipe folders exist and the WF-13 gate passes for every shipped recipe
- [ ] The WF-12 prompt routes to create, the advisor corpus holds four `/bots:create` rows and the routing slice test passes
- [ ] The runtime test suite and the type check pass
- [ ] The manual testing playbook validator passes with 58 scenarios and no violation
- [ ] One Fable medium review records a pass and no open failure
- [ ] Strict validation passes and no acceptance row reads `Unmet`
- [ ] No file under `runtime/lib` or `bots.cjs` changed in the phase diff
- [ ] Every acceptance row reads `Met`, or `Waived` against a decision record
<!-- /ANCHOR:quality-gates -->

---

<!-- ANCHOR:architecture -->
## 3. ARCHITECTURE

### Pattern
Recipe assets with a gate

### Key Components
- **`.skilled/skills/system-skilled-bots/assets/recipes/<name>/BOT.md` and `recipe.json`**: the five recipes, `nightly-report`, `commit-reviewer`, `ci-queue-worker`, `review-then-fix` and `artifact-hand-off`, each a folder with its definitions, a metadata file and an origin comment. A recipe is copied at creation and no `BOT.md` points at one (D1, D2, WF-02).
- **`.skilled/skills/system-skilled-bots/assets/recipes/README.md`**: the gallery index of the five recipes (WF-02).
- **`.skilled/skills/system-skilled-bots/scripts/recipe-instantiate.cjs`**: instantiates every shipped recipe for the gate (WF-13).
- **`.skilled/skills/system-skilled-bots/runtime/tests/recipe-gate.vitest.ts`**: the gate test, in `runtime/tests/` because vitest includes only `tests/**/*.vitest.ts` (D4, WF-13).
- **`.skilled/skills/system-skilled-bots/feature-catalog/feature-catalog.md`**: indexes the gallery (WF-02).
- **`.skilled/skills/system-skilled-bots/bots-create/references/bot-definition.md`**: records `recipe.json` parameters as `{name, prompt, required}` (D2).
- **`.skilled/skills/system-skilled-bots/bots-create/SKILL.md` and `.skilled/commands/bots/create.md` with its three assets**: the create route names one optional recipe input and a step that prints operator commands, and runs none of them (D3, WF-04).
- **`.skilled/skills/system-skilled-bots/mode-registry.json`, `hub-router.json` and `command-metadata.json`**: the workflow, loop, recipe and trigger phrases join the create mode's aliases and router class, never the hub-identity class, and `--recipe` is recorded (D5, REQ-004).
- **The advisor files `command-prompts.jsonl`, `command-routing-baseline.json` and `command-bridges.generated.json`**: hold the new plain row and the recaptured baseline (REQ-007).
- **Runtime mirrors of the create command**: carry the recipe input (D3).

### Data Flow
An operator names a recipe on `/bots:create`, which copies that recipe's `BOT.md` and `recipe.json` into the new bot folder and prompts for each parameter `recipe.json` lists as `{name, prompt, required}` (D1, D2). The route ends by printing the operator commands the new bot needs, and runs none of them (D3). The workflow, loop, recipe and trigger phrases route a make-a-workflow request to the create mode through `mode-registry.json` and `hub-router.json`, never the hub-identity class (D5). The gate test instantiates every shipped recipe through `recipe-instantiate.cjs` and runs `bot-check.cjs` on the result, so a recipe with an unknown frontmatter key fails and the failure names the recipe (WF-13).
<!-- /ANCHOR:architecture -->

---

<!-- ANCHOR:affected-surfaces -->
## FIX ADDENDUM: AFFECTED SURFACES

Use this section when `research_intent=fix_bug`, when planning from a deep-review FAIL/CONDITIONAL verdict, or when any finding touches security, path handling, env precedence, schema boundaries, persistence, public responses, or shared policy.

| Surface | Current Role | Action | Verification |
|---------|--------------|--------|--------------|
| `.skilled/skills/system-skilled-bots/assets/recipes/<name>/BOT.md` and `recipe.json` | Owns the five recipe definitions, their parameters and their origin comment | update | REQ-001: `ls $SK/assets/recipes/*/recipe.json \| rg -c .` prints `5` |
| `.skilled/skills/system-skilled-bots/scripts/recipe-instantiate.cjs` | Owns instantiating every shipped recipe for the gate | update | REQ-002: `vt recipe-gate.vitest.ts WF-13` prints `1` |
| `.skilled/skills/system-skilled-bots/runtime/tests/recipe-gate.vitest.ts` | Observes the gate: every recipe passes the checker and an unknown key fails naming the recipe | update | REQ-002 and REQ-003: `vt recipe-gate.vitest.ts WF-13` and `vt recipe-gate.vitest.ts "WF-13 unknown key"` each print `1` |
| `.skilled/commands/bots/create.md` and its three assets | Own the create route's recipe input and its printing step | update | REQ-004: `rg -c 'recipe' .skilled/commands/bots/assets/bots-create-auto.yaml` prints at least `3` |
| `.skilled/skills/system-skilled-bots/command-metadata.json` | Records the `--recipe` flag | update | REQ-004: `rg -c -e '--recipe' $SK/command-metadata.json` prints `1` |
| `.skilled/skills/system-skilled-bots/mode-registry.json` and `hub-router.json` | Own the create mode's aliases and router class | update | REQ-006: the WF-12 prompt prints `"workflowMode":"create"` |
| The advisor files `command-prompts.jsonl`, `command-routing-baseline.json` and `command-bridges.generated.json` | Hold the new plain row and the recaptured baseline | update | REQ-007: the corpus holds `4` `/bots:create` rows and the routing slice test exits 0 |
| `.skilled/skills/system-skilled-bots/feature-catalog/feature-catalog.md` | Reads the gallery and indexes it | update | REQ-001: the five recipe folders it indexes exist |
| `.skilled/skills/system-skilled-bots/bots-create/references/bot-definition.md` | Reads the `recipe.json` parameter shape | update | REQ-004: the create route names the recipe input |
| Runtime mirrors of the create command | Read the create command and carry the recipe input | update | REQ-004: the mirrors carry the recipe input |
| `.skilled/skills/system-skilled-bots/runtime/lib` and `.skilled/bin/bots.cjs` | Do not read the recipe gallery | unchanged | The last goal criterion: `BASE=$(sed -n 's/^Base: //p' $F/implementation-summary.md); test -n "$BASE" && git diff --name-only "$BASE" HEAD -- $RT/lib $B \| rg -c --include-zero .` prints `0` |
| `.skilled/crates/bots-tui` | Does not read the recipe gallery | unchanged | No crate file is in this child's Files list |
| `specs/system-skilled-bots/003-openbot-parity-build/contracts/` | Reads the CLI JSON and refusal shapes, which this child does not change | unchanged | No contract page is in this child's Files list |

Required inventories:
- Same-class producers: `rg -n 'recipe' .skilled/skills/system-skilled-bots/assets/recipes .skilled/skills/system-skilled-bots/scripts/recipe-instantiate.cjs .skilled/commands/bots/assets/bots-create-auto.yaml`.
- Consumers of changed symbols: `rg -n 'recipe|--recipe|workflowMode' .skilled/skills/system-skilled-bots/mode-registry.json .skilled/skills/system-skilled-bots/hub-router.json .skilled/skills/system-skilled-bots/command-metadata.json .skilled/skills/system-skill-advisor/runtime/scripts/routing-accuracy/command-prompts.jsonl --glob '*.json' --glob '*.jsonl' --glob '*.md'`.
- Matrix axes: the recipe (five names), the parameter set (`{name, prompt, required}`), the frontmatter key (known, unknown) and the route class (create, hub-identity). The required rows are REQ-001 to REQ-007.
- Algorithm invariant: a recipe is copied at creation and no `BOT.md` points at one, and the gate fails naming the recipe when a frontmatter key is unknown. The adversarial cases are a recipe folder with no `recipe.json`, an unknown frontmatter key and a fifth `/bots:create` row in the advisor corpus.
<!-- /ANCHOR:affected-surfaces -->

---

<!-- ANCHOR:phases -->
## 4. IMPLEMENTATION PHASES

Follow the ordered tasks in `tasks.md`. It owns the Setup, Implementation and Verification phase checkboxes and task state.

| Wave | Workers | Tasks | Verify |
|---|---|---|---|
| W1 | 4 | T001 and T002 the five recipes, two workers. T003 the create command, assets and `bots-create/SKILL.md`. T004 registry, router, metadata, advisor row | REQ-001, REQ-004, REQ-006 |
| W2 | 3 | T005 instantiate helper and gate test. T006 gallery index and `bot-definition.md`. T007 recapture baseline, regenerate bridges, sync compiled routes and mirrors | REQ-002, REQ-003, REQ-007 |
| W3 | 1 | T008 the recorded authoring run. Z1. Z1 and Z5 start only after 018.003 has merged | REQ-005 |
| W4 to W6 | 1 | Z5, Z2, Z3, Z4. Z1 and Z5 start only after 018.003 has merged | Tail verifies |
<!-- /ANCHOR:phases -->

---

<!-- ANCHOR:testing -->
## 5. TESTING STRATEGY

| REQ | Test file | Test name | Proves |
|-----|-----------|-----------|--------|
| REQ-001 | No test: the check is a file count | `ls $SK/assets/recipes/*/recipe.json \| rg -c .` prints `5` | Five recipe folders exist, each with both files |
| REQ-002 | `.skilled/skills/system-skilled-bots/runtime/tests/recipe-gate.vitest.ts` | `describe('WF-13 ...')` | Each recipe, filled with its sample parameters, passes `bot-check.cjs` |
| REQ-003 | `.skilled/skills/system-skilled-bots/runtime/tests/recipe-gate.vitest.ts` | `describe('WF-13 unknown key ...')` | A recipe with an unknown frontmatter key fails the gate and the failure names the recipe |
| REQ-004 | No test: the check reads the command assets | `rg -c 'recipe' .skilled/commands/bots/assets/bots-create-auto.yaml` prints at least `3`, and `rg -c -e '--recipe' $SK/command-metadata.json` prints `1` | The create route names the recipe input and a step that prints commands |
| REQ-005 | No test: the check reads the recorded run | `rg -c -e '^exit=0$' -e 'bots secret set' -e 'bots schedule install' $F/evidence/author-recipe-run.txt` prints at least `3` | One recorded authoring run from `commit-reviewer` writes a `BOT.md` the checker passes and prints the operator commands |
| REQ-006 | No test: the check runs the compiled route | `node .skilled/bin/compiled-route.cjs --hub system-skilled-bots --prompt "make a workflow that reviews code when a ClickUp task moves to code review" \| rg -c '"workflowMode":"create"'` prints `1` | The WF-12 prompt routes to create |
| REQ-007 | `.skilled/skills/system-skill-advisor/runtime/tests/command-routing-slice.vitest.ts` | The whole file: `npx vitest run tests/command-routing-slice.vitest.ts` exits 0 | The advisor corpus holds the new plain row and its baseline is recaptured |

Whole-gate checks the goal names:

- `ls .skilled/skills/system-skilled-bots/assets/recipes/*/recipe.json | rg -c .` prints `5`, and `cd .skilled/skills/system-skilled-bots/runtime && NO_COLOR=1 npx vitest run tests/recipe-gate.vitest.ts -t "^WF-13 " 2>&1 | rg -c 'Tests +[1-9][0-9]* passed'` prints `1`.
- `node .skilled/bin/compiled-route.cjs --hub system-skilled-bots --prompt "make a workflow that reviews code when a ClickUp task moves to code review" | rg -c '"workflowMode":"create"'` prints `1`, `rg -c '"expected_command":"/bots:create"' .skilled/skills/system-skill-advisor/runtime/scripts/routing-accuracy/command-prompts.jsonl` prints `4`, and `cd .skilled/skills/system-skill-advisor/runtime && npx vitest run tests/command-routing-slice.vitest.ts` exits 0.
- `cd .skilled/skills/system-skilled-bots/runtime && npm test && npm run typecheck` exits 0.
- `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-bots` prints `PASS` with `scenarios=58` and `violations=0`.
- `rg -c '\| fable \| medium \| pass \|$' specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/005-recipe-gallery/evidence/review.md` prints at least `1`, and `rg -c '\| fail \|$' specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/005-recipe-gallery/evidence/review.md` prints nothing.
- `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/005-recipe-gallery --strict` prints `RESULT: PASSED`, and `rg -c '\| Unmet \|' specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/005-recipe-gallery/acceptance-criteria.md` prints nothing.
- `B=$(sed -n 's/^Base: //p' specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/005-recipe-gallery/implementation-summary.md); test -n "$B" && git diff --name-only "$B" HEAD -- .skilled/skills/system-skilled-bots/runtime/lib .skilled/bin/bots.cjs | rg -c --include-zero .` prints `0`.
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:dependencies -->
## 6. DEPENDENCIES

| Dependency | Type | Status | Impact if Blocked |
|------------|------|--------|-------------------|
| 017 merged into `system-skilled-bots` | Internal | Green | This child cannot start, because W21 starts only after 017 has merged |
| 018.017 merged into `system-skilled-bots` | Internal | Yellow | The architecture map, which builds first and shows every connection this child adds. This child cannot start, because W21 starts only after 018.017 has merged |
| 018.015 `015-create-mode-rename` | Internal | Yellow | The command, mode and packet folder are not yet named `create`, so every author name in this child would be wrong |
| `npm` in `.skilled/skills/system-skilled-bots/runtime` | Internal | Green | The gate test and the type check cannot run |
| `node` for `.skilled/bin/compiled-route.cjs` | Internal | Green | The WF-12 route check cannot run |

`cargo` is not needed: no crate file is in this child's Files list.
<!-- /ANCHOR:dependencies -->

---

<!-- ANCHOR:rollback -->
## 7. ROLLBACK PLAN

- **Trigger**: A REQ check that fails after merge, or a shipped recipe that fails the gate on the merged code.
- **Procedure**: Revert this child's commits in reverse order. The revert is safe because the five recipe folders are new files and no `BOT.md` points at a recipe (D1), the recipe input on `/bots:create` is optional and the route runs none of the commands it prints (D3), and the advisor row is one added line whose baseline is recaptured from the corpus.
<!-- /ANCHOR:rollback -->

---

<!-- ANCHOR:phase-deps -->
## L2: PHASE DEPENDENCIES

```
017 merged ──► 018.017 (W19) ──► 018.015 ──► 018.005 (W21) ──► 018.006
```

| Phase | Depends On | Blocks |
|-------|------------|--------|
| 017 merged | 016, which merged before it | 018.005 |
| 018.017 `017-architecture-map` | 017 merged, and 016.004 merged with its `design/interaction-spec.md` and `design/key-map.md` | Every other 018 child |
| 018.015 `015-create-mode-rename` | 018.017 and 017 merged | 018.005, 018.019 and 018.016 |
| 018.005 (this child) | 018.017, 017 merged and 018.015 | 018.006 and 018.019 |
<!-- /ANCHOR:phase-deps -->

---
