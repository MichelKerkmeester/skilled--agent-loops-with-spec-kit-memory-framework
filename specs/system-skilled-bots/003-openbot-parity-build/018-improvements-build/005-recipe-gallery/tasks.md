---
title: "Tasks: Phase 5: recipe-gallery"
description: "Fourteen tasks across six waves: W1 to W3 build the five recipes, the create route, the recipe gate and the recorded authoring run, and W4 to W6 review, fix and close the unit."
trigger_phrases:
  - "recipe gallery tasks"
importance_tier: "normal"
contextType: "general"
packet_pointer: "system-skilled-bots/003-openbot-parity-build/018-improvements-build/005-recipe-gallery"
last_updated_by: "018-plan-writer"
---
<!-- SPECKIT_TEMPLATE_SOURCE: tasks-core | v2.4 -->
# Tasks: Phase 5: recipe-gallery

<!-- SPECKIT_LEVEL: 2 -->

---

<!-- ANCHOR:notation -->
## Task Notation

| Prefix | Meaning |
|--------|---------|
| `[ ]` | Pending |
| `[x]` | Completed |
| `[P]` | Parallelizable |
| `[B]` | Blocked |

**Task Format**: `T### [W#] [P?] Description (file paths). Verify: the command prints the expected output`

Every command runs from the repository root. Paste this block once:

```bash
P=specs/system-skilled-bots/003-openbot-parity-build; N=$P/018-improvements-build
SK=.skilled/skills/system-skilled-bots; RT=$SK/runtime; CR=.skilled/crates/bots-tui; B=.skilled/bin/bots.cjs
vt() { (cd "$RT" && NO_COLOR=1 npx vitest run "tests/$1" -t "^$2 " 2>&1 | rg -c 'Tests +[1-9][0-9]* passed'); }
ct() { out=$(cargo test --locked --manifest-path "$CR/Cargo.toml" "$1" 2>&1) && printf '%s\n' "$out" | rg -c 'test result: ok\. [1-9][0-9]* passed'; }
rows_tested() { for r in "$@"; do rg -q -e "describe\\('$r " -e "fn $(printf '%s' "$r" | tr 'A-Z-' 'a-z_')_" "$RT/tests" "$CR/tests" "$CR/src" || echo "no test for $r"; done; }
F=$N/005-recipe-gallery
```

`vt <file> <ROW>` prints `1` when at least one test named `<ROW> ...` passes and none in the filter fails, `ct <prefix>` prints at least `1`, and `rows_tested` prints nothing when every row has a test.
<!-- /ANCHOR:notation -->

---

<!-- ANCHOR:phase-1 -->
## Phase 1: Setup

- [x] T000 Confirm every unit in Depends on has merged into `system-skilled-bots`, re-run the Measured Behavior checks of spec.md on the merged code, and write `Base: <sha>` (the output of `git rev-parse HEAD`) into `$F/implementation-summary.md`. Verify: `sed -n 's/^Base: //p' $F/implementation-summary.md` prints a sha, and each Measured Behavior check still shows the gap. If a check no longer shows it, stop and report.
<!-- /ANCHOR:phase-1 -->

---

<!-- ANCHOR:phase-2 -->
## Phase 2: Implementation

- [x] T001 [W1] [P] Three of the five recipes, worker one (WF-02), in `$SK/assets/recipes/<name>/BOT.md` and `recipe.json` for `nightly-report`, `commit-reviewer` and `ci-queue-worker`. Verify: REQ-001 `ls $SK/assets/recipes/*/recipe.json | rg -c .` prints `5`.
- [x] T002 [W1] [P] Two of the five recipes, worker two (WF-02), in `$SK/assets/recipes/<name>/BOT.md` and `recipe.json` for `review-then-fix` and `artifact-hand-off`. Verify: REQ-001 `ls $SK/assets/recipes/*/recipe.json | rg -c .` prints `5` after T001.
- [x] T003 [W1] [P] The create command, assets and `skilled-bot-creation/SKILL.md` (WF-04, D3), in `.skilled/commands/bots/create.md`, `.skilled/commands/bots/assets/bots-create-auto.yaml`, `.skilled/commands/bots/assets/bots-create-confirm.yaml`, `.skilled/commands/bots/assets/bots-create-presentation.txt` and `$SK/skilled-bot-creation/SKILL.md`. Verify: REQ-004 `rg -c 'recipe' .skilled/commands/bots/assets/bots-create-auto.yaml` prints at least `3`, and `rg -c -e '--recipe' $SK/command-metadata.json` prints `1`.
- [x] T004 [W1] [P] Registry, router, metadata, advisor row (WF-12, D5), in `$SK/mode-registry.json`, `$SK/hub-router.json`, `$SK/command-metadata.json` and the advisor row in `.skilled/skills/system-skilled-advisor/runtime/scripts/routing-accuracy/command-prompts.jsonl`. Verify: REQ-006 `node .skilled/bin/compiled-route.cjs --hub system-skilled-bots --prompt "make a workflow that reviews code when a ClickUp task moves to code review" | rg -c '"workflowMode":"skilled-bot-creation"'` prints `1`.
- [x] T005 [W2] [P] Instantiate helper and gate test (WF-13, D4), in `$SK/scripts/recipe-instantiate.cjs` and `$RT/tests/recipe-gate.vitest.ts`. Verify: REQ-002 `vt recipe-gate.vitest.ts WF-13` prints `1`, and REQ-003 `vt recipe-gate.vitest.ts "WF-13 unknown key"` prints `1`.
- [x] T006 [W2] [P] Gallery index and `bot-definition.md` (WF-02, D2), in `$SK/assets/recipes/README.md`, `$SK/feature-catalog/feature-catalog.md` and `$SK/skilled-bot-creation/references/bot-definition.md`. Verify: REQ-002 `vt recipe-gate.vitest.ts WF-13` prints `1`.
- [x] T007 [W2] [P] Recapture baseline, regenerate bridges, sync compiled routes and mirrors (WF-12, REQ-007), in `command-prompts.jsonl`, `command-routing-baseline.json`, `command-bridges.generated.json` and the runtime mirrors of the create command. Verify: REQ-007 `rg -c '"expected_command":"/bots:create"' .skilled/skills/system-skilled-advisor/runtime/scripts/routing-accuracy/command-prompts.jsonl` prints `4`, and `cd .skilled/skills/system-skilled-advisor/runtime && npx vitest run tests/command-routing-slice.vitest.ts` exits 0.
- [x] T008 [W3] The recorded authoring run (WF-04, REQ-005), in `$F/evidence/author-recipe-run.txt`. Verify: REQ-005 `rg -c -e '^exit=0$' -e 'bots secret set' -e 'bots schedule install' $F/evidence/author-recipe-run.txt` prints at least `3`.
<!-- /ANCHOR:phase-2 -->

---

<!-- ANCHOR:phase-3 -->
## Phase 3: Verification

- [x] Z1 [W3] Vibe, 1 worker. Surface sync. Search every changed printed line, flag and key in `$SK/feature-catalog`, `$SK/manual-testing-playbook`, `$SK/bots-*/references`, `$RT/lib/README.md`, `$CR/README.md` and `$P/contracts/`. Edit each page that quotes one. Add no scenario file. It starts only after 018.003 has merged, because 018.003's Z1 and Z5 write the same pages in W21. Verify: the playbook validator prints `PASS` with `scenarios=58` and `violations=0`.
- [x] Z5 Vibe, 1 worker, before Z2. Kept current. If this child changes a connection that `$SK/ARCHITECTURE.md` or `$SK/assets/architecture-map.html` shows, update both in the same commit as the change, moving each such tag from `[planned: recipe-gallery]` to `[built: recipe-gallery]`. It starts only after 018.003 has merged, because 018.003's Z1 and Z5 write the same pages in W21. Verify: `test -f $SK/ARCHITECTURE.md && test -f $SK/assets/architecture-map.html` exits 0, and `rg -c -F '[planned: recipe-gallery]' $SK/ARCHITECTURE.md $SK/assets/architecture-map.html` prints nothing.
- [x] Z2 [W4] Fable 5.2 medium, one pass. Read `git diff <Base>..HEAD` against the REQ rows, the build goal's D1 to D6, every D-row of this child and the child-write bar. Write `evidence/review.md` with rows `| Commit | Finding | Regression test | Fails when reverted | Model | Effort | Verdict |`. It also checks that Z5 moved every connection this child built to `[built: recipe-gallery]`. Verify: `ls $F/evidence/review.md` exits 0.
- [x] Z3 [W5] Vibe, one worker per file group. One commit per finding, each with a test that fails when the fix is reverted. Fable medium re-reads each fix commit and adds its row. Verify: `rg -c '\| fail \|$' $F/evidence/review.md` prints nothing.
- [x] Z4 [W6] Orchestrator. Run the gates, mark acceptance rows, write `implementation-summary.md`, set the 018 map status. Verify: `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $F --strict` prints `RESULT: PASSED`. The 018 map status is left to the top orchestrator, because the parent folder sits outside this unit's write scope.
<!-- /ANCHOR:phase-3 -->

---

## Waves

| Wave | Workers | Tasks | Verify |
|---|---|---|---|
| W1 | 4 | T001 and T002 the five recipes, two workers. T003 the create command, assets and `skilled-bot-creation/SKILL.md`. T004 registry, router, metadata, advisor row | REQ-001, REQ-004, REQ-006 |
| W2 | 3 | T005 instantiate helper and gate test. T006 gallery index and `bot-definition.md`. T007 recapture baseline, regenerate bridges, sync compiled routes and mirrors | REQ-002, REQ-003, REQ-007 |
| W3 | 1 | T008 the recorded authoring run. Z1. Z1 and Z5 start only after 018.003 has merged | REQ-005 |
| W4 to W6 | 1 | Z5, Z2, Z3, Z4. Z1 and Z5 start only after 018.003 has merged | Tail verifies |

Vibe `deepseek-flash` at max. A failed worker re-runs once on Vibe, then on `cli-pi` at `llmgateway/deepseek-v4.1-flash-1017` with `--thinking max`. A unit that fails both is held.

No two live workers ever write the same file. Tasks that share a file run one after another in one worker slot.

---

<!-- ANCHOR:completion -->
## Completion Criteria

- [x] All tasks marked `[x]`
- [x] No `[B]` blocked tasks remaining
- [x] Manual verification passed

The criteria in goal.md decide done. In helper form they are:

- [x] **REQ-001 joined with REQ-002** `ls $SK/assets/recipes/*/recipe.json | rg -c .` prints `5`, and `vt recipe-gate.vitest.ts WF-13` prints `1`.
- [x] **REQ-006 joined with REQ-007** `node .skilled/bin/compiled-route.cjs --hub system-skilled-bots --prompt "make a workflow that reviews code when a ClickUp task moves to code review" | rg -c '"workflowMode":"skilled-bot-creation"'` prints `1`, `rg -c '"expected_command":"/bots:create"' .skilled/skills/system-skilled-advisor/runtime/scripts/routing-accuracy/command-prompts.jsonl` prints `4`, and `cd .skilled/skills/system-skilled-advisor/runtime && npx vitest run tests/command-routing-slice.vitest.ts` exits 0.
- [x] **S2** `cd $RT && npm test && npm run typecheck` exits 0.
- [x] **S5** `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-bots` prints `PASS` with `scenarios=58` and `violations=0`.
- [x] **S6** `rg -c '\| fable \| medium \| pass \|$' $F/evidence/review.md` prints at least `1`, and `rg -c '\| fail \|$' $F/evidence/review.md` prints nothing.
- [x] **S7** `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $F --strict` prints `RESULT: PASSED`, and `rg -c '\| Unmet \|' $F/acceptance-criteria.md` prints nothing.
- [x] **Runtime untouched** `BASE=$(sed -n 's/^Base: //p' $F/implementation-summary.md); test -n "$BASE" && git diff --name-only "$BASE" HEAD -- $RT/lib $B | rg -c --include-zero .` prints `0`.
<!-- /ANCHOR:completion -->

---

<!-- ANCHOR:cross-refs -->
## Cross-References

- **Specification**: `spec.md` holds the four rows, D1 to D5 and REQ-001 to REQ-007.
- **Plan**: `plan.md` holds the three build waves, the three-wave tail, the testing strategy and the rollback plan.
- **Acceptance**: `acceptance-criteria.md` holds AC-001 to AC-012, the closure gate.
- **Goal**: `goal.md` holds the durable directive and the seven completion criteria.
- **Phase parent**: `../spec.md` holds the nineteen children, the build waves W19 to W34 and the phase handoff criteria.
- **Parent packet**: `../../spec.md` holds the eighteen phases of the OpenBot parity build.
<!-- /ANCHOR:cross-refs -->

---

## Verification Checklist

<!-- ANCHOR:protocol -->
## Verification Protocol

| Priority | Handling | Completion Impact |
|----------|----------|-------------------|
| **[P0]** | HARD BLOCKER | Cannot claim done until complete |
| **[P1]** | Required | Must complete OR get user approval |
| **[P2]** | Optional | Can defer with documented reason |

Some checks below pass before the build by design. A doc guard reads this folder's own `spec.md`, `plan.md`, `tasks.md` or `acceptance-criteria.md` and checks that the plan docs agree. A pre-implementation check confirms the merged state or the Measured Behavior gap before the first wave. A regression guard says so on its own line and must still pass after the build. Every other check fails until the build lands.

A failed verify gets one retry on the same task, files and verify, then the task is marked `[B]` BLOCKED with its output and the wave stops.

- [x] CHK-001 [P0] Every `[x]` task carries its verify command, full output and exit status in the worker's report
- [x] CHK-002 [P1] A `[B]` task names its failing output and holds the unit, so no later wave starts
<!-- /ANCHOR:protocol -->

---

<!-- ANCHOR:pre-impl -->
## Pre-Implementation

- [x] CHK-003 [P0] T000 wrote the base commit: `sed -n 's/^Base: //p' $F/implementation-summary.md` prints a sha
- [x] CHK-004 [P0] Each Measured Behavior check of `spec.md` still shows the gap: `node .skilled/bin/compiled-route.cjs --hub system-skilled-bots --prompt "make a workflow that reviews code when a ClickUp task moves to code review" | rg -o '"action":"[a-z]+"'` prints `"action":"defer"`
- [x] CHK-005 [P1] `018.017` and `018.015` have merged into `system-skilled-bots` before W1 starts, so the command, mode and packet folder read `create`
<!-- /ANCHOR:pre-impl -->

---

<!-- ANCHOR:code-quality -->
## Code Quality

- [x] CHK-006 [P0] `cd $RT && npm run typecheck` exits 0 (S2)
- [x] CHK-007 [P0] The phase changes no runtime file: `BASE=$(sed -n 's/^Base: //p' $F/implementation-summary.md); test -n "$BASE" && git diff --name-only "$BASE" HEAD -- $RT/lib $B | rg -c --include-zero .` prints `0`
- [x] CHK-008 [P1] The four prompt-mirror scripts (`codex/sync-prompts`, `pi/sync-prompts-pi`, `dsh/sync-prompts-dsh` and `vibe/sync-prompts-vibe` under `.skilled/skills/system-spec-kit/runtime/cli/`), each with `--check`, `node .skilled/bin/compiled-route-sync.cjs --check` and `node .skilled/skills/system-skilled-advisor/runtime/scripts/command-bridges/derive-command-bridges.cjs --check` exit 0 after T007. This is a regression guard that passes today and must still pass.
<!-- /ANCHOR:code-quality -->

---

<!-- ANCHOR:testing -->
## Testing Checklist

- [x] CHK-009 [P0] `vt recipe-gate.vitest.ts WF-13` prints `1` (REQ-002)
- [x] CHK-010 [P0] `vt recipe-gate.vitest.ts "WF-13 unknown key"` prints `1` (REQ-003)
- [x] CHK-011 [P0] `ls $SK/assets/recipes/*/recipe.json | rg -c .` prints `5` (REQ-001)
- [x] CHK-012 [P1] `cd .skilled/skills/system-skilled-advisor/runtime && npx vitest run tests/command-routing-slice.vitest.ts` exits 0 (REQ-007)
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:fix-completeness -->
## FIX ADDENDUM: FIX COMPLETENESS

- [x] CHK-013 [P0] Each Z3 fix commit carries a test that fails when the fix is reverted
- [x] CHK-014 [P0] `rg -c '\| fail \|$' $F/evidence/review.md` prints nothing after Z3
- [x] CHK-015 [P1] `evidence/review.md` pins each row to its commit, not a moving branch range
- [x] CHK-024 [P1] Z5 left no connection of this child marked planned in the architecture map: `rg -c -F '[planned: recipe-gallery]' $SK/ARCHITECTURE.md` prints nothing
<!-- /ANCHOR:fix-completeness -->

---

<!-- ANCHOR:security -->
## Security

- [x] CHK-016 [P0] The child-write bar still prints `2`: `bash -c 'for v in "run x" drain; do SKILLED_BOT_RUN_ID=x node .skilled/bin/bots.cjs $v 2>&1 | head -1; done' | rg -c '^bots: child-write-refused'` (S4)
- [x] CHK-017 [P0] This child adds no write verb, so the S4 loop keeps `run x` and `drain` and no third entry
- [x] CHK-018 [P1] NFR-S01 holds: this child adds no credential, listener or secret handling, and `rg -c 'bots secret set' $SK/assets/recipes` prints at least `1` because the create route prints that command rather than running it (D3)
<!-- /ANCHOR:security -->

---

<!-- ANCHOR:docs -->
## Documentation

- [x] CHK-019 [P0] Z1 edited every page that quotes a changed printed line, flag or key, and added no scenario file
- [x] CHK-020 [P0] `$SK/feature-catalog/feature-catalog.md` indexes the five recipes (WF-02)
- [x] CHK-021 [P1] `$SK/skilled-bot-creation/references/bot-definition.md` lists `recipe.json` parameters as `{name, prompt, required}` (D2)
<!-- /ANCHOR:docs -->

---

<!-- ANCHOR:file-org -->
## File Organization

- [x] CHK-022 [P1] The gate test sits in `$RT/tests/`, because vitest includes only `tests/**/*.vitest.ts` (D4)
- [x] CHK-023 [P1] `$F/scratch/` holds only working notes and is cleaned before completion
<!-- /ANCHOR:file-org -->

---

<!-- ANCHOR:summary -->
## Verification Summary

| Category | Total | Verified |
|----------|-------|----------|
| Tasks | 14 | 0 of 14 done |
| REQ rows | 7 | 0 of 7 done |
| Acceptance rows | 12 | 0 of 12 done |

**Verification Date**: 2026-11-29
<!-- /ANCHOR:summary -->

---
