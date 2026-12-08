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

- [ ] T001 Rerun the three baselines (`$HERE/scratch/`). Verify: `node $HERE/scratch/selfcheck-loop-probe.cjs` prints `fed=2 reached=1`, `$VP` prints `scenarios=80` and `violations=0`, `$RP $HERE/scratch/repin-routing-probes.json` prints `pass=2 fail=5`, and `$RP $HERE/scratch/sk-git-control-probes.json` prints `pass=5 fail=0`.
- [ ] T002 Confirm the loop is the only one of its kind (`.skilled/commands/deep`). Verify: `rg -n -e "while read" -e "while IFS" .skilled/commands/deep` prints only `assets/deep-review.yaml:2212`.
- [ ] T003 Record the vitest baseline (`$RT/tests/unit/deep-review-bookkeeping-emission.vitest.ts`). Verify: `$VT` prints `Tests  2 passed (2)`.
<!-- /ANCHOR:phase-1 -->

---

<!-- ANCHOR:phase-2 -->
## Phase 2: Implementation

- [ ] T004 Add the test `the self-check loop hands every adjudication row to the gateway` (`$RT/tests/unit/deep-review-bookkeeping-emission.vitest.ts`), ported from `scratch/selfcheck-loop-probe.cjs`: two rows, a scratch run folder, a stub gateway that reads stdin. Its comments give the durable reason, that a child process inherits the loop's stdin, and name no finding id. Verify: `$VT` prints `1 failed` with one gateway call where two were expected.
- [ ] T005 Redirect the gateway call's stdin from `/dev/null` (`$Y:2218`). Verify: `$VT` prints `Tests  3 passed (3)`, and `node $HERE/scratch/selfcheck-loop-probe.cjs` prints `fed=2 reached=2`.
- [ ] T006 Regenerate the compiled review contract (`.skilled/commands/deep/assets/compiled/deep-review.contract.markdown`). Verify: `node .skilled/skills/system-deep-loop/runtime/scripts/compile-command-contracts.cjs --command deep/review --write` exits 0, and `node .skilled/skills/system-deep-loop/runtime/scripts/check-contract-drift.cjs` prints `[CONTRACT DRIFT] OK commands=2`.
- [ ] T007 [P] Load sk-doc's playbook contract before writing (`.skilled/skills/sk-doc/sk-create-manual-testing-playbook/`). Verify: the router resolves `assets/manual-testing-playbook-snippet-template.md` and `references/prompt-voice.md`, and both are read.
- [ ] T008 [P] Author scenario `SKD-015`, the repository-root re-pin stage, modelled on `SKD-014` (`$PB/overlays/repository-root-repin-stage.md`). It stages a re-pin of a tree that holds `.git/`, a project folder and an overlay folder with a `repin-runs/` record, and checks `RESULT: STAGED` and that none of the three reached the stage. Verify: every step in the file runs as written in a scratch folder and prints what its expected column says.
- [ ] T009 [P] Index `SKD-015` (`$PB/manual-testing-playbook.md`: the overlays row at `:121`, a `### SKD-015` section after `SKD-014` at `:244`, the range at `:410`, the coverage row at `:512`). Verify: `rg -c "SKD-015" $PB/manual-testing-playbook.md` prints at least 4.
- [ ] T010 [P] Move both stated ranges to `SKD-015` (`.skilled/skills/system-skilled-doctor/README.md:163`, `$PB/doctor-commands/README.md:44`). Verify: `rg -n "SKD-001. to .SKD-015" .skilled/skills/system-skilled-doctor/README.md` and `rg -n "SKD-003. to .SKD-015" $PB/doctor-commands/README.md` each print one line.
- [ ] T011 Run `/doctor:skill-advisor tune` for system-skilled-doctor as a dry run (`.skilled/commands/doctor/assets/doctor-skill-advisor-tune.yaml`). Verify: its proposal diff lands in packet-local scratch and names only `graph-metadata.json` triggers and topics or boost-table entries, with no write to a live file.
- [ ] T012 Add repin trigger phrases that pair a re-pin with a stage, a staged plan or a repository root, never a bare stage word (`.skilled/commands/doctor/_routes.yaml:713-716`). Verify: `node .skilled/skills/system-skilled-advisor/runtime/scripts/command-bridges/derive-command-bridges.cjs` regenerates the bridges, and its `--check` run then prints `"changed": []`.
- [ ] T013 Apply the `tune` proposals the operator approves, and let the workflow rebuild the advisor and run its suite (`.skilled/skills/system-skilled-doctor/graph-metadata.json`, the advisor boost tables). Verify: the workflow's verification phase reports the advisor suite passing and the rebuild exiting 0.
<!-- /ANCHOR:phase-2 -->

---

<!-- ANCHOR:phase-3 -->
## Phase 3: Verification

- [ ] T014 Run the re-pin probes (`$HERE/scratch/repin-routing-probes.json`). Verify: `$RP $HERE/scratch/repin-routing-probes.json` prints `STATUS=OK run-probes: pass=7 fail=0`. If a row lands on `command-doctor-overlay-repin`, mark the task `[B]` and ask the operator whether that row counts.
- [ ] T015 Run the sk-git controls (`$HERE/scratch/sk-git-control-probes.json`). Verify: `$RP $HERE/scratch/sk-git-control-probes.json` prints `STATUS=OK run-probes: pass=5 fail=0`.
- [ ] T016 Validate the playbook package (`$PB`). Verify: `$VP` prints `PASS` with `scenarios=81` and `violations=0`.
- [ ] T017 Run the overlay suite, since `_routes.yaml` changed (`.skilled/commands/doctor/scripts/tests/`). Verify: `node --test .skilled/commands/doctor/scripts/tests/overlay-engine-*.test.cjs .skilled/commands/doctor/scripts/tests/doctor-overlay-contract.test.cjs` prints `tests 598`, `fail 0`.
- [ ] T018 Run the sk-code checks on the changed test file (`$RT/tests/unit/deep-review-bookkeeping-emission.vitest.ts`). Verify: `node .skilled/skills/sk-code/sk-code-quality/scripts/quality-gate.cjs --files <that file>` exits 0, and `check-comment-hygiene.sh` on it prints nothing and exits 0.
<!-- /ANCHOR:phase-3 -->

---

<!-- ANCHOR:completion -->
## Completion Criteria

- [ ] All tasks marked `[x]`
- [ ] No `[B]` blocked tasks remaining
- [ ] Task T004 recorded `1 failed` before T005
<!-- /ANCHOR:completion -->

---

<!-- ANCHOR:cross-refs -->
## Cross-References

- **Specification**: See `spec.md`
- **Plan**: See `plan.md`
- **Alignment run**: `~/.local/state/local-skilled-alignment/Skilled/20261208T153503Z/report.md`, findings B-2 and D-2
<!-- /ANCHOR:cross-refs -->

---
