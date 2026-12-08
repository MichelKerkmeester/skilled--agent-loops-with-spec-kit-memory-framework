---
title: "Tasks: Phase 3: overlay-docs"
description: "Task Format: T### [P?] Description (file path). Verify: <command> prints <expected output>"
trigger_phrases:
  - "overlay docs tasks"
importance_tier: "normal"
contextType: "implementation"
---
<!-- SPECKIT_TEMPLATE_SOURCE: tasks-core | v2.4 -->
# Tasks: Phase 3: overlay-docs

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

`E` is `.skilled/commands/doctor/scripts/overlay-engine.cjs`. `TC` is `.skilled/commands/doctor/scripts/tests/doctor-overlay-contract.test.cjs`. `O` is `.skilled/commands/doctor/overlay.md`. `D` is `.skilled/skills/system-skilled-doctor`. `P4` is `specs/system-skilled-doctor/009-flat-consumer-layout/004-alignment-remediation`. `VD` is `python3 .skilled/skills/sk-doc/scripts/validate_document.py`. `SUITE` is `node --test .skilled/commands/doctor/scripts/tests/overlay-engine-*.test.cjs .skilled/commands/doctor/scripts/tests/doctor-overlay-contract.test.cjs`.
<!-- /ANCHOR:notation -->

---

<!-- ANCHOR:phase-1 -->
## Phase 1: Setup

- [ ] T001 Record the suite count after phase 2 (`.skilled/commands/doctor/scripts/tests/`). Verify: `$SUITE` prints `tests 597`, `fail 0` and exits 0.
- [ ] T002 Confirm the gaps are still there (`$O`, `$D/README.md`, `$D/references/overlays.md`). Verify: `rg -c -e "--guard" -e "pre-commit" $O $D/README.md` exits 1, and `sed -n 51p $D/references/overlays.md` shows `` `guard` `` with no dashes.
<!-- /ANCHOR:phase-1 -->

---

<!-- ANCHOR:phase-2 -->
## Phase 2: Implementation

- [ ] T003 Add the test `the router names the two engine entry points a git hook runs` (`$TC`): `ROUTER` holds `` `--guard <path>` `` and `` `pre-commit` ``. Verify: `node --test --test-name-pattern="engine entry points" $TC` prints `fail 1`.
- [ ] T004 Add one plain sentence under the argument table that names `--guard <path>` and `pre-commit` as engine entry points a git hook runs outside this router, and points at `references/overlays.md` (`$O`). Verify: `node --test $TC` prints `fail 0`, and `$VD $O` prints `Total issues: 0`.
- [ ] T005 [P] Name the two entry points in the `/doctor:overlay` row (`$D/README.md:48`). Verify: `rg -n -e "--guard" -e "pre-commit" $D/README.md` prints that row, and `$VD $D/README.md` prints `Total issues: 0`.
- [ ] T006 [P] Change `guard` to `--guard` in the command list (`$D/references/overlays.md:51`). Verify: `sed -n 51p $D/references/overlays.md` shows `` `--guard` ``, and `$VD $D/references/overlays.md` prints `Total issues: 0`.
- [ ] T007 Move the `auditVendoredTree` doc block from above `unownedVendoredJudge` to above `auditVendoredTree` (`$E`). Verify: `rg -n -B1 -e "^function auditVendoredTree\(" -e "^function unownedVendoredJudge\(" $E` prints a ` */` line above each, and `rg -n -A8 "^function unownedVendoredJudge" $E` holds no `isAvailable`.
- [ ] T008 Confirm which alignment id the recheck resolved (`~/.local/state/local-skilled-alignment/Skilled/20261208T153503Z/`). Verify: the run's report or a read-only recheck names one resolved id, expected BAT-01, and the other eight as needs-review.
- [ ] T009 Name B-2, D-2 and BAT-01 with their dispositions on the recheck row: B-2 and D-2 planned in `005-review-remediation/004-open-items`, BAT-01 as T008 found it (`$P4/implementation-summary.md:109`). Verify: `rg -o -e A-1 -e X-1 -e A-2 -e B-1 -e B-2 -e C-1 -e D-1 -e D-2 -e BAT-01 $P4/implementation-summary.md | sort -u | wc -l` prints 9.
<!-- /ANCHOR:phase-2 -->

---

<!-- ANCHOR:phase-3 -->
## Phase 3: Verification

- [ ] T010 Repair and validate `004-alignment-remediation`'s packet (`$P4`). Verify: `node .skilled/skills/system-spec-kit/runtime/cli/spec/repair-derived.cjs --folder $P4 --apply` exits 0, and `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $P4 --strict` prints `RESULT: PASSED`.
- [ ] T011 Run the sk-code checks on the changed code files (`$E`, `$TC`). Verify: `node .skilled/skills/sk-code/sk-code-quality/scripts/quality-gate.cjs --files $E $TC` exits 0, and `.skilled/skills/sk-code/sk-code-quality/scripts/check-comment-hygiene.sh <file>` prints nothing and exits 0 for each.
- [ ] T012 Run the whole suite on the final state (`.skilled/commands/doctor/scripts/tests/`). Verify: `$SUITE` prints `tests 598`, `pass 598`, `fail 0` and exits 0. The delta from T001 is the one new contract test.
<!-- /ANCHOR:phase-3 -->

---

<!-- ANCHOR:completion -->
## Completion Criteria

- [ ] All tasks marked `[x]`
- [ ] No `[B]` blocked tasks remaining
- [ ] Task T003 recorded `fail 1` before T004 and `fail 0` after it
<!-- /ANCHOR:completion -->

---

<!-- ANCHOR:cross-refs -->
## Cross-References

- **Specification**: See `spec.md`
- **Plan**: See `plan.md`
- **Review report**: `../../004-alignment-remediation/review/review-report.md`
<!-- /ANCHOR:cross-refs -->

---
