---
title: "Tasks: Phase 4: open-items"
description: "Task Format: T### [P?] Description (file path). Verify: <command> prints <expected output>"
trigger_phrases:
  - "open items tasks"
importance_tier: "normal"
contextType: "implementation"
---
<!-- SPECKIT_TEMPLATE_SOURCE: tasks-core | v2.4 -->
# Tasks: Phase 4: open-items

<!-- SPECKIT_LEVEL: 1 -->

---

<!-- ANCHOR:notation -->
## Task Notation

| Prefix | Meaning |
|--------|---------|
| `[ ]` | Pending |
| `[x]` | Completed |
| `[P]` | Parallelizable |
| `[B]` | Blocked |

**Task Format**: `T### [P?] Description (file path). Verify: <command> prints <expected output>`

`Y` is `.skilled/commands/deep/assets/deep-review.yaml`. `RT` is `.skilled/skills/system-deep-loop/runtime`. `VT` is `cd $RT && npx vitest run --no-coverage tests/unit/deep-review-bookkeeping-emission.vitest.ts`. `PB` is `.skilled/skills/system-skilled-doctor/manual-testing-playbook`. `VP` is `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-doctor`. `RP` is `node .skilled/commands/assets/local-skilled-alignment/run-probes.cjs --probes`. `HERE` is this folder. Commands run from the repository root unless they `cd`.
<!-- /ANCHOR:notation -->

---

<!-- ANCHOR:phase-1 -->
## Phase 1: Setup

- [x] T001 Rerun the three baselines (`$HERE/scratch/`). Verify: `node $HERE/scratch/selfcheck-loop-probe.cjs` prints `fed=2 reached=1`, `$VP` prints `scenarios=80` and `violations=0`, `$RP $HERE/scratch/repin-routing-probes.json` prints `pass=2 fail=5`, and `$RP $HERE/scratch/sk-git-control-probes.json` prints `pass=5 fail=0`. Evidence: probe printed `fed=2 reached=1 ids=F-001`, `$VP` printed `PASS ... scenarios=80 ... violations=0 warnings=12`, re-pin probes `STATUS=FINDINGS run-probes: pass=2 fail=5`, sk-git controls `STATUS=OK run-probes: pass=5 fail=0`.
- [x] T002 Confirm the loop is the only one of its kind (`.skilled/commands/deep`). Verify: `rg -n -e "while read" -e "while IFS" .skilled/commands/deep` prints only `assets/deep-review.yaml:2212`. Evidence: printed one line, `.skilled/commands/deep/assets/deep-review.yaml:2212:            while read -r FINDING_ID FINAL_SEVERITY; do`.
- [x] T003 Record the vitest baseline (`$RT/tests/unit/deep-review-bookkeeping-emission.vitest.ts`). Verify: `$VT` prints `Tests  2 passed (2)`. Evidence: `Tests  2 passed (2)`.
<!-- /ANCHOR:phase-1 -->

---

<!-- ANCHOR:phase-2 -->
## Phase 2: Implementation

- [x] T004 Add the test `the self-check loop hands every adjudication row to the gateway` (`$RT/tests/unit/deep-review-bookkeeping-emission.vitest.ts`), ported from `scratch/selfcheck-loop-probe.cjs`: two rows, a scratch run folder, a stub gateway that reads stdin. Its comments give the durable reason, that a child process inherits the loop's stdin, and name no finding id. Verify: `$VT` prints `1 failed` with one gateway call where two were expected. Evidence: before the fix `$VT` printed `Tests  1 failed | 2 passed (3)`, with `expected [ 'F-001' ] to deeply equal [ 'F-001', 'F-002' ]`. The comments name the inherited-stdin reason and no finding id.
- [x] T005 Redirect the gateway call's stdin from `/dev/null` (`$Y:2218`). Verify: `$VT` prints `Tests  3 passed (3)`, and `node $HERE/scratch/selfcheck-loop-probe.cjs` prints `fed=2 reached=2`. Evidence: `$VT` printed `Tests  3 passed (3)`, and the probe printed `fed=2 reached=2 ids=F-001,F-002 exit=0`.
- [x] T006 Regenerate the compiled review contract (`.skilled/commands/deep/assets/compiled/deep-review.contract.markdown`). Verify: `node .skilled/skills/system-deep-loop/runtime/scripts/compile-command-contracts.cjs --command deep/review --write` exits 0, and `node .skilled/skills/system-deep-loop/runtime/scripts/check-contract-drift.cjs` prints `[CONTRACT DRIFT] OK commands=2`. Evidence: drift before regeneration printed `class=STALE_SOURCE_DIGEST` (exit 2); compile exited 0 and wrote the contract; drift then printed `[CONTRACT DRIFT] OK commands=2` (exit 0).
- [x] T007 [P] Load sk-doc's playbook contract before writing (`.skilled/skills/sk-doc/sk-create-manual-testing-playbook/`). Verify: the router resolves `assets/manual-testing-playbook-snippet-template.md` and `references/prompt-voice.md`, and both are read. Evidence: `compiled-route.cjs --hub sk-doc` routed to `sk-create-manual-testing-playbook`; its ROUTER.md PER_FEATURE_SCENARIO intent maps the snippet template, `references/prompt-voice.md`, `references/common-pitfalls.md` and `references/examples.md`, all read.
- [x] T008 [P] Author scenario `SKD-015`, the repository-root re-pin stage, modelled on `SKD-014` (`$PB/overlays/repository-root-repin-stage.md`). It stages a re-pin of a tree that holds `.git/`, a project folder and an overlay folder with a `repin-runs/` record, and checks `RESULT: STAGED` and that none of the three reached the stage. Verify: every step in the file runs as written in a scratch folder and prints what its expected column says. Evidence: `scratch/skd-015-steps.sh` runs the 18 steps as written; step 12 printed `RESULT: STAGED`, step 13 `0`, step 14 `absent .git`, `absent specs`, `absent skilled-overlays/repin-runs/old-run`, step 15 `v2`, step 16 `v1`, step 17 `old-run`.
- [x] T009 [P] Index `SKD-015` (`$PB/manual-testing-playbook.md`: the overlays row at `:121`, a `### SKD-015` section after `SKD-014` at `:244`, the range at `:410`, the coverage row at `:512`). Verify: `rg -c "SKD-015" $PB/manual-testing-playbook.md` prints at least 4. Evidence: `rg -c "SKD-015"` printed `5`.
- [x] T010 [P] Move both stated ranges to `SKD-015` (`.skilled/skills/system-skilled-doctor/README.md:163`, `$PB/doctor-commands/README.md:44`). Verify: `rg -n "SKD-001. to .SKD-015" .skilled/skills/system-skilled-doctor/README.md` and `rg -n "SKD-003. to .SKD-015" $PB/doctor-commands/README.md` each print one line. Evidence: each command printed one line, README.md:163 and doctor-commands/README.md:44.
- [x] T011 Run `/doctor:skill-advisor tune` for system-skilled-doctor as a dry run (`.skilled/commands/doctor/assets/doctor-skill-advisor-tune.yaml`). Verify: its proposal diff lands in packet-local scratch and names only `graph-metadata.json` triggers and topics or boost-table entries, with no write to a live file. Evidence: discovery read 16 tracked skills, 57 edges, 0 stale; the proposal landed at `scratch/skill-advisor-proposal-20261208T193711Z.md` (mode 0600) and names only five PHRASE_BOOSTS entries for system-skilled-doctor, with no collision and no schema violation; `git status` on explicit.ts, lexical.ts and every graph-metadata.json printed nothing.
- [x] T012 Add repin trigger phrases that pair a re-pin with a stage, a staged plan or a repository root, never a bare stage word (`.skilled/commands/doctor/_routes.yaml:713-716`). Verify: `node .skilled/skills/system-skilled-advisor/runtime/scripts/command-bridges/derive-command-bridges.cjs` regenerates the bridges, and its `--check` run then prints `"changed": []`. Evidence: four phrases added at `_routes.yaml:717-720`; the write run listed `command-bridges.generated.json` and `projection.ts` as changed, and `--check` then printed `"changed": []` (exit 0).
- [x] T013 Apply the `tune` proposals the operator approves, and let the workflow rebuild the advisor and run its suite (`.skilled/skills/system-skilled-doctor/graph-metadata.json`, the advisor boost tables). Verify: the workflow's verification phase reports the advisor suite passing and the rebuild exiting 0. Evidence: the five approved PHRASE_BOOSTS entries applied to `explicit.ts` behind `scratch/rollback-20261208T193711Z.sh`. After the operator-approved scorer change below, build exit 0, `advisor_rebuild` exit 0 (`rebuilt=true skillCount=16`), `skill_graph_validate` `isValid=true errors=0 warnings=3`, the same three warnings as before on metadata this run did not touch. Suite: `Tests  1 failed | 3585 passed | 4 skipped (3590)`, the 3582 baseline plus the three new explainer cases. The one failure is unchanged, `keeps skill descriptions non-empty` naming the gitignored leftover `.skilled/skills/system-skill-advisor/`, which holds no SKILL.md and no file this phase touches.
- [x] T019 Reword the re-pin phrase `show the staged re-pin plan first` so it does not open with a read-only verb (`.skilled/commands/doctor/_routes.yaml:719`). Its leading `show` makes `isReadOnlyExplainer` return at its leading-verb check before any write verb is tested, so the phrase floors and misses its bridge. The scorer is left alone. Verify: before the edit, `node .skilled/commands/doctor/scripts/doctor-phrase-reach.cjs --json` prints `missed: 1`, and the miss is that phrase. Evidence: before the edit the probe printed `"phrases": 272`, `"missed": 1`, with the miss topped by `command-doctor-helper`, and `node --test .skilled/commands/doctor/scripts/tests/doctor-phrase-reach.test.cjs` failed with `1 !== 0`. The phrase now reads `stage the re-pin and show its plan first`.
- [x] T020 Regenerate the derived copies (`.skilled/skills/system-skilled-advisor/runtime/scripts/command-bridges/command-bridges.generated.json`, `.skilled/skills/system-skilled-advisor/runtime/lib/scorer/projection.ts`). Verify: `node .skilled/skills/system-skilled-advisor/runtime/scripts/command-bridges/derive-command-bridges.cjs` lists both as changed, and its `--check` run then prints `"changed": []`. Evidence: `--check` printed `"changed": []` before the edit. The write run listed exactly those two files, and `--check` then printed `"changed": []`, exit 0. Each file's diff is the one phrase.
- [x] T021 Rebuild the advisor dist as T013 did (`.skilled/skills/system-skilled-advisor/runtime`). Verify: `npm --prefix .skilled/skills/system-skilled-advisor/runtime run build` exits 0, and the built `projection.js` holds the new phrase and not the old one. Evidence: build exit 0, with `dist build attestation recorded` for both entries. `grep -c` on `dist/runtime/lib/scorer/projection.js` printed 1 for the new phrase and 0 for the old one.
<!-- /ANCHOR:phase-2 -->

---

<!-- ANCHOR:phase-3 -->
## Phase 3: Verification

- [x] T014 Run the re-pin probes (`$HERE/scratch/repin-routing-probes.json`). Verify: `$RP $HERE/scratch/repin-routing-probes.json` prints `STATUS=OK run-probes: pass=7 fail=0`. If a row lands on `command-doctor-overlay-repin`, mark the task `[B]` and ask the operator whether that row counts. Evidence: `STATUS=OK run-probes: pass=7 fail=0 cannot_run=0`, every row top-1 on system-skilled-doctor, none on `command-doctor-overlay-repin`. P02 and P07 had been floored at confidence 0.25 because `isReadOnlyExplainer` read them as questions. With operator approval, `scorer/text.ts` now counts `re-?pin` as a write verb and a move to a commit inside one sentence as a write request, and the new cases in `tests/scorer/read-only-explainer.vitest.ts` failed first (`Tests  2 failed | 15 passed (17)`) and pass after (`Tests  17 passed (17)`). Quality gate `NO_BLOCKER_FOUND`, hygiene silent, `npm run typecheck` exit 0.
- [x] T015 Run the sk-git controls (`$HERE/scratch/sk-git-control-probes.json`). Verify: `$RP $HERE/scratch/sk-git-control-probes.json` prints `STATUS=OK run-probes: pass=5 fail=0`. Evidence: `STATUS=OK run-probes: pass=5 fail=0 cannot_run=0`.
- [x] T016 Validate the playbook package (`$PB`). Verify: `$VP` prints `PASS` with `scenarios=81` and `violations=0`. Evidence: `PASS package=system-skilled-doctor tier=FAIL_CLOSED scenarios=81 categories=3 operator=81 routing_gold_excluded=0 violations=0 warnings=12`, the same 12 warnings as the baseline.
- [x] T017 Run the overlay suite, since `_routes.yaml` changed (`.skilled/commands/doctor/scripts/tests/`). Verify: `node --test .skilled/commands/doctor/scripts/tests/overlay-engine-*.test.cjs .skilled/commands/doctor/scripts/tests/doctor-overlay-contract.test.cjs` prints `tests 598`, `fail 0`. Evidence: `tests 596`, `pass 596`, `fail 0`, exit 0. The total is 2 below the planned 598 while another agent edits overlay tests in the same tree, so the count is not attributable to this phase; `doctor-overlay-contract.test.cjs`, the one file that reads `_routes.yaml`, printed `tests 9`, `pass 9`.
- [x] T018 Run the sk-code checks on the changed test file (`$RT/tests/unit/deep-review-bookkeeping-emission.vitest.ts`). Verify: `node .skilled/skills/sk-code/sk-code-quality/scripts/quality-gate.cjs --files <that file>` exits 0, and `check-comment-hygiene.sh` on it prints nothing and exits 0. Evidence: `quality-gate.cjs --files` printed `"gate": "NO_BLOCKER_FOUND"`, exit 0; `check-comment-hygiene.sh` (a Python script, run through its shebang) printed nothing and exited 0 on the test file, explicit.ts and deep-review.yaml. `npm run typecheck:tests` reports 217 errors, none in this file.
- [x] T022 Rerun the reach probe, its test, the re-pin probes, the sk-git controls and the advisor suite on the rebuilt dist. Verify: the probe prints `missed: 0`, the phrase-reach test passes, `$RP $HERE/scratch/repin-routing-probes.json` prints `pass=7`, `$RP $HERE/scratch/sk-git-control-probes.json` prints `pass=5`, and the advisor suite fails nothing. Evidence: the probe printed `"status": "ok"`, `"bridges": 36`, `"phrases": 272`, `"missed": 0`, the new phrase reaching `command-doctor-overlay-repin` second under `system-skilled-doctor`. `node --test` on the overlay suite, the contract test and the phrase-reach test printed `tests 603`, `pass 603`, `fail 0`, exit 0, with `every admitted phrase reaches its bridge on the built advisor` passing. Re-pin probes `STATUS=OK run-probes: pass=7 fail=0 cannot_run=0`, sk-git controls `STATUS=OK run-probes: pass=5 fail=0 cannot_run=0`. `npx vitest run --no-coverage` printed `Test Files  195 passed (195)`, `Tests  3586 passed | 4 skipped (3590)`, exit 0. `quality-gate.cjs --files` printed `gate: NO_BLOCKER_FOUND`, exit 0, and `check-comment-hygiene.sh` printed nothing, exit 0, on `_routes.yaml` and `projection.ts`; the gate also passed on the generated JSON.
<!-- /ANCHOR:phase-3 -->

---

<!-- ANCHOR:completion -->
## Completion Criteria

- [x] All tasks marked `[x]`
- [x] No `[B]` blocked tasks remaining
- [x] Task T004 recorded `1 failed` before T005 (`Tests  1 failed | 2 passed (3)`)
<!-- /ANCHOR:completion -->

---

<!-- ANCHOR:cross-refs -->
## Cross-References

- **Specification**: See `spec.md`
- **Plan**: See `plan.md`
- **Alignment run**: `~/.local/state/local-skilled-alignment/Skilled/20261208T153503Z/report.md`, findings B-2 and D-2
<!-- /ANCHOR:cross-refs -->

---
