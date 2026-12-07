---
title: "Tasks: Phase 8: other-recommendations"
description: "Three setup tasks, eight implementation tasks and thirteen verification tasks that land the remaining recommendations, from the injection scan and systemd units to the release manifest and capability report."
trigger_phrases:
  - "other recommendations tasks"
importance_tier: "important"
contextType: "implementation"
---
<!-- SPECKIT_TEMPLATE_SOURCE: tasks-core | v2.4 -->
# Tasks: Phase 8: other-recommendations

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

**Task Format**: `T### [P?] Description (file path). Verify: <command> prints <expected output>`

`RT` is `.skilled/skills/system-skilled-bots/runtime`. `PB` is `.skilled/skills/system-skilled-bots/manual-testing-playbook`. `C` is this phase folder.
<!-- /ANCHOR:notation -->

---

<!-- ANCHOR:phase-1 -->
## Phase 1: Setup

- [x] T001 Record the base and confirm none of the new names exist (`spec.md` Measured Behavior). Verify: the `git grep -c` on `35d301b310c` prints `matches: 1`, no match.
- [x] T002 Confirm 4.2 was built in child 003 (`$RT/tests/queue-property.vitest.ts`). Verify: `git log --diff-filter=A` names `ac215285a78` with the `003-runtime-faults` Spec trailer.
- [x] T003 Confirm each finding against the code before its test. Verify: each red file in `$C/evidence/red/` fails for the named reason.
<!-- /ANCHOR:phase-1 -->

---

<!-- ANCHOR:phase-2 -->
## Phase 2: Implementation

- [x] T004 4.6 audit-only injection scan through the request, the record and `runs show` (`$RT/lib/injection-scan.ts`, `request-record.ts`, `request-drain.ts`, `runner.ts`, `run-record.ts`, `run-history.ts`). Verify: `npx vitest run tests/injection-scan.vitest.ts` prints 6 passed after `evidence/red/4.6-*-red.txt`.
- [x] T005 4.8 systemd user units behind the installer seam (`$RT/lib/systemd-render.ts`, `systemd-seams.ts`, `installer.ts`, `tests/fixtures/systemd/`). Verify: `npx vitest run tests/systemd-backend.vitest.ts` prints 10 passed after `evidence/red/4.8-systemd-red.txt`.
- [x] T006 4.8 Linux CI job (`.github/workflows/bots-runtime.yml`). Verify: `rg -n 'bots-systemd|systemd-analyze calendar' .github/workflows/bots-runtime.yml` prints both.
- [x] T007 4.3 release manifest, verify path and workflow with the publish step held (`scripts/bots-ui-release.cjs`, `.github/workflows/bots-ui-release.yml`). Verify: `npx vitest run tests/ui-release.vitest.ts` prints 8 passed after `evidence/red/4.3-ui-release-red.txt`.
- [x] T008 4.3 `bots ui --download` and the typed-yes `EAGAIN` wait (`.skilled/bin/bots.cjs`). Verify: `evidence/release-dry-run.txt` shows a verified install and a refused tampered asset after `evidence/red/4.3-typed-yes-eagain-red.txt`.
- [x] T009 4.4 capability report (`scripts/capability-report.cjs`). Verify: `npx vitest run tests/capability-report.vitest.ts` prints 4 passed after `evidence/red/4.4-capability-report-red.txt`.
- [x] T010 4.1 payload contract test (`$RT/tests/payload-contract.vitest.ts`, `tests/fixtures/payload-shapes.json`). Verify: 3 passed, and `evidence/red/4.1-guard-fires.txt` shows a changed shape failing.
- [x] T011 4.9 five-axes row (`ARCHITECTURE.md`). Verify: `rg -n 'Where it sits among agent harnesses' ARCHITECTURE.md` prints one line.
<!-- /ANCHOR:phase-2 -->

---

<!-- ANCHOR:phase-3 -->
## Phase 3: Verification

- [x] T012 Docs name each behaviour (INSTALL-GUIDE, USER-GUIDE, ARCHITECTURE, catalog). Verify: `validate_catalog_package.py --package system-skilled-bots --strict` passes.
- [x] T013 Scenarios BOT-180 to BOT-183 in `$PB`. Verify: the playbook validator prints `PASS` with `violations=0`.
- [x] T014 Eight scenario runs by `pi-worker.sh` workers. Verify: `$C/evidence/scenario-runs.md` holds a PASS stub and PASS external row per scenario.
- [x] T015 Runtime gate under `suite-lock.sh`. Verify: `npm test` passes above 1842 and `npm run typecheck` exits 0. `evidence/gates.txt`: 101 files, 1873 passed, exit 0; typecheck exit 0.
- [x] T016 `validate.sh $C --strict`. Verify: prints `RESULT: PASSED`, observed with `Errors: 0  Warnings: 0`.
- [x] T017 Review r1 renderer fixes: either-day calendars, control-character refusal, no `Persistent=` on an interval timer (`$RT/lib/systemd-render.ts`, `tests/fixtures/systemd/{interval,both-days}.timer`). Verify: `npx vitest run tests/systemd-backend.vitest.ts` prints 13 passed after `evidence/r1/systemd-render-red.txt`.
- [x] T018 Review r1 download fixes: build attestation through `gh attestation verify` on a private non-executable copy, `ui-install-failed` with no staged file, `ui-download-insecure` (`scripts/bots-ui-release.cjs`, `.skilled/bin/bots.cjs`). Verify: `npx vitest run tests/ui-release.vitest.ts` prints 14 passed after `evidence/r1/ui-release-red.txt`.
- [x] T019 Review r1 workflows: a read-only build job and a publish job alone holding write, id-token and attestation permissions with `actions/attest-build-provenance` pinned by SHA; `systemd-analyze --user verify` on the goldens. Verify: both workflows parse with `yaml`, and `evidence/r1/ci-verify-dry-run.txt` ends `step exit=0`.
- [x] T020 Review r1 docs: what each download check guards against, Linux linger as an operator step, `Persistent=` on calendar timers only. Verify: the catalog validator passes and INSTALL-GUIDE section 3.7 holds the three-row check table.
- [x] T021 Rerun BOT-181 and BOT-182 on stub and pi. Verify: `evidence/scenario-runs.md` holds four PASS r1 rows.
- [x] T022 r1 gate under `suite-lock.sh`. Verify: `npm test` passes above 1873 and typecheck exits 0; `validate.sh --strict` prints `RESULT: PASSED`. `evidence/r1/gates.txt`: 101 files, 1882 passed, exit 0; typecheck exit 0.
- [x] T023 Review r2 fixes: `--source-ref refs/heads/main` on the gh call, a 60-second timeout refusing `ui-attestation-timeout`, and CI replacing only the program word of ExecStart (`scripts/bots-ui-release.cjs`, `.skilled/bin/bots.cjs`, `.github/workflows/bots-runtime.yml`). Verify: `npx vitest run tests/ui-release.vitest.ts` prints 15 passed after `evidence/r2/ui-release-red.txt`; `evidence/r2/ci-verify-dry-run.txt` ends `step exit=0`.
- [x] T024 Rerun BOT-182 and run the r2 gate. Verify: two PASS r2 rows in `evidence/scenario-runs.md`; `npm test` above 1882, typecheck exit 0, `validate.sh --strict` `RESULT: PASSED`. `evidence/r2/gates.txt`: 101 files, 1883 passed, exit 0; typecheck exit 0.
<!-- /ANCHOR:phase-3 -->

---

<!-- ANCHOR:completion -->
## Completion Criteria

- [ ] All tasks marked `[x]`
- [x] No `[B]` blocked tasks remaining
- [x] Manual verification passed: eight scenario runs PASS in `evidence/scenario-runs.md`
<!-- /ANCHOR:completion -->

---

<!-- ANCHOR:cross-refs -->
## Cross-References

- **Specification**: See `spec.md`
- **Plan**: See `plan.md`
- **Acceptance**: See `acceptance-criteria.md`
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

A task blocked on the operator (the first release publish) is recorded as held with its question, never ticked.
<!-- /ANCHOR:protocol -->

<!-- ANCHOR:pre-impl -->
## Pre-Implementation

- [x] CHK-001 [P0] Requirements documented in spec.md: REQ-001 to REQ-009 each name a command.
- [x] CHK-002 [P0] Technical approach defined in plan.md: seams behind one transaction.
- [x] CHK-003 [P1] Dependencies available: no new package; `expect` at `/usr/bin/expect`.
<!-- /ANCHOR:pre-impl -->

<!-- ANCHOR:code-quality -->
## Code Quality

- [x] CHK-010 [P0] `npm run typecheck` in `$RT` exits 0.
- [x] CHK-011 [P0] No code comment holds a spec path or id: `git diff 35d301b310c -- '*.ts' '*.cjs' '*.yml' | rg '^\+.*(specs/|BOT-1[0-9][0-9]|REQ-|T0[0-9]{2})'` prints nothing.
- [x] CHK-012 [P1] Each refusal is named: `ui-checksum-mismatch`, `ui-download-needs-terminal`, `systemd-job-invalid`, `request-field-invalid`.
- [x] CHK-013 [P1] Code follows project patterns: new seams sit behind `defaultSeams`, new refusals use the CLI's `bots: <reason>: <detail>` form.
<!-- /ANCHOR:code-quality -->

<!-- ANCHOR:testing -->
## Testing Checklist

- [ ] CHK-020 [P0] All acceptance criteria met except the review row and the first-publish row. AC-003 closed on the draft PR's `bots-systemd` job (Q168). Open: AC-006 closes on child 010's publish from `main` (Q166).
- [x] CHK-021 [P0] Manual testing complete: eight PASS rows in `evidence/scenario-runs.md`.
- [x] CHK-022 [P1] Edge cases tested: empty request text, a missing release target, no results in the report.
- [x] CHK-023 [P1] Error scenarios validated: a tampered binary, no terminal, a held label, a malformed `injectionWarnings` list.
<!-- /ANCHOR:testing -->

<!-- ANCHOR:security -->
## Security

- [x] CHK-030 [P0] No hardcoded secrets: the run logs show `LLMGATEWAY_API_KEY=<redacted>`.
- [x] CHK-031 [P0] Input validation: a downloaded binary installs only after its SHA-256 and contract match; a record's `injectionWarnings` is validated on read.
- [x] CHK-032 [P1] Authority: every systemd call is `systemctl --user`; BOT-181 printed `0` non-user calls.
<!-- /ANCHOR:security -->

<!-- ANCHOR:docs -->
## Documentation

- [x] CHK-040 [P1] Spec, plan and tasks name the same six items and the same two holds.
- [x] CHK-041 [P1] Code comments keep the durable why and carry no artifact ids.
- [x] CHK-042 [P2] `runtime/lib/README.md`, `runtime/tests/README.md` and `scripts/README.md` list the new files.
<!-- /ANCHOR:docs -->

<!-- ANCHOR:file-org -->
## File Organization

- [x] CHK-050 [P1] Temp files stayed in the session scratchpad and the gitignored `.skilled/skills/.state/vibe-runs/008-scen/`.
- [x] CHK-051 [P1] `scratch/` holds only `.gitkeep`.
<!-- /ANCHOR:file-org -->

<!-- ANCHOR:summary -->
## Verification Summary

| Category | Total | Verified |
|----------|-------|----------|
| P0 Items | 7 | 6/7 |
| P1 Items | 10 | 10/10 |
| P2 Items | 1 | 1/1 |

**Verification Date**: 2026-12-06
<!-- /ANCHOR:summary -->

---
