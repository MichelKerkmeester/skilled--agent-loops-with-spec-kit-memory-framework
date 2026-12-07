---
title: "Goal: Phase 15: deep-review"
description: "The durable directive this packet executes against and the criteria that decide when it is done."
trigger_phrases:
  - "packet goal"
  - "durable directive"
  - "completion criteria"
  - "goal binding"
importance_tier: "important"
contextType: "planning"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/003-openbot-parity-build/015-deep-review"
    last_updated_at: "2026-11-29T12:00:00Z"
    last_updated_by: "015-am1"
    recent_action: "Added D11 and amended D1 for operator decision Q034"
    next_safe_action: "Execute against the completion criteria"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "w3-014-deep-review"
      parent_session_id: null
    completion_pct: 100
    open_questions: []
    answered_questions: []
---
# Goal: Phase 15: deep-review

<!-- SPECKIT_TEMPLATE_SOURCE: goal | v2.2 -->
<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->
<!-- GOAL_AUTHORING: .skilled/skills/sk-doc/sk-create-goal/SKILL.md -->

---

<!-- ANCHOR:directive -->
## 1. DURABLE DIRECTIVE

**Objective:** Close the OpenBot parity build on a reviewed surface rather than fourteen separately validated ones, by running one expanded deep review over the code and docs phases 001 to 014 built, fixing every P0 and P1 it reports, and re-running the affected tests, as phase 15 of the parent goal's OpenBot parity build.

### Decisions

Frozen choices. Changing one is an amendment.

The ids below are this packet's own, not the build's. `../contracts/decisions.md` numbers its own D1 to D9, where D3 is the missing-executor fallback, D4 is 013's failure policy and D7 is this phase's scenario re-run. A document that means the build's decision cites that file. The design docs write `goal D3` when they mean the stop rule.

| ID | Decision |
|----|----------|
| D1 | The review starts only after phase 014 is clean: every row in its `acceptance-criteria.md` is `Met`, or `Waived` by a recorded decision as AC-005 and AC-009 are by the operator's decision Q033, and `validate.sh --strict` prints `RESULT: PASSED` for that folder, so the review reads a checked surface rather than an assumed one [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/decision-record.md, Q033 and Q034]. |
| D2 | The five named dimensions ride on the four canonical ids, because a fan-out lineage reviews the canonical four only, and that mapping is what makes each named dimension covered [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/015-deep-review/spec.md, section "Review dimensions"]. |
| D3 | The run stops on the stop rule, not on the iteration ceiling. Hitting `maxIterations` 7 without a false-positive STOP is a legal stop, and the run records which of the two it took [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/015-deep-review/spec.md:172]. |
| D4 | A review lineage runs read-only and the fix pass is a separate step, so no lineage edits the surface it audits. Every lineage carries `AI_SESSION_CHILD=1` and the child-dispatch preamble [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/015-deep-review/spec.md:256]. |
| D5 | The fix pass changes no file outside the surfaces the review named, and a fix that needs a new surface is deferred as a finding rather than widening the diff [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/015-deep-review/spec.md:192]. |
| D6 | A P2 finding does not block the close. The verdict reads PASS with advisories and the finding stays open in the report [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/015-deep-review/spec.md:204]. |
| D7 | The suite floor is the count the setup run records in `review/preflight.json` as `suiteBaseline`, and REQ-006 is met only when the same command exits 0 with at least that recorded count passing. The 35-file, 381-test block in `spec.md` §2 Measured Behavior is the pre-build measurement and not the floor, because phases 001 to 014 add test files [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/015-deep-review/spec.md, section "Measured Behavior"]. |
| D8 | Every row of the three review inputs becomes a seeded finding before any lineage spawns, so a product failure 013 or 014 filed is a finding the review must answer rather than one it might rediscover. A missing input is recorded with its reason and does not stop the run [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/015-deep-review/spec.md:184]. |
| D9 | After the last fix, every 013 scenario whose owning phase a fix touched is re-run and recorded, so a fix that breaks an operator flow 013 already proved is caught before the close rather than after it. A `FAIL` becomes a new finding and blocks the close [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/015-deep-review/spec.md:194]. |
| D10 | A fix-ledger row reads `pass` only when its `Revert proof` cell shows the regression test failing with the fix reverted. The regression test imports the module the fix changed, or runs `bots.cjs` when that is the module [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/015-deep-review/design/records.md, section 6]. |
| D11 | Every P0 and P1 in the merged registry, seeded ones included, is read once by a Fable medium single-pass verifier before any fix worker is dispatched, and each fix commit is read once by a Fable medium reviewer before its ledger row may read `pass`. Fable never runs a review lineage or a fix, so the five CLI lineages and the Vibe fix workers stay as planned [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/decision-record.md, Q034]. |

<!-- /ANCHOR:directive -->

---

<!-- ANCHOR:completion -->
## 3. COMPLETION CRITERIA

- [x] `node -e "const c=require('./specs/system-skilled-bots/003-openbot-parity-build/015-deep-review/review/deep-review-config.json'); console.log(c.antiConvergence.depthMode, c.reviewDimensions.join(','), c.convergenceThreshold, c.stuckThreshold)"` prints `expansive correctness,security,traceability,maintainability 0.1 2`.
- [x] `node -e "const s=require('./specs/system-skilled-bots/003-openbot-parity-build/015-deep-review/review/orchestration-summary.json'); console.log(s.total_cli_lineages, s.orphaned_lineages.length)"` prints `5 0`.
- [x] `rg -c '^## (Executive Summary|Planning Trigger|Active Finding Registry|Remediation Workstreams|Spec Seed|Plan Seed|Traceability Status|Deferred Items|Audit Appendix)$' specs/system-skilled-bots/003-openbot-parity-build/015-deep-review/review/review-report.md` prints `9`, and `rg -c '^Review verdict: ' specs/system-skilled-bots/003-openbot-parity-build/015-deep-review/review/review-report.md` prints `1`.
- [x] `node -e "const r=require('./specs/system-skilled-bots/003-openbot-parity-build/015-deep-review/review/deep-review-findings-registry.json'); console.log(r.findingsBySeverity.P0)"` prints `0`, `rg -c '^\| F[0-9]' specs/system-skilled-bots/003-openbot-parity-build/015-deep-review/review/fix-ledger.md` prints the same number as `node -e "const r=require('./specs/system-skilled-bots/003-openbot-parity-build/015-deep-review/review/deep-review-findings-registry.json'); console.log(r.openFindings.length)"`, and `node -e "const s=require('./specs/system-skilled-bots/003-openbot-parity-build/015-deep-review/review/seeded-findings.json'); console.log(s.seededCount===s.rows.length, s.sources.length===3)"` prints `true true`.
- [x] `node -e "const r=require('./specs/system-skilled-bots/003-openbot-parity-build/015-deep-review/review/deep-review-findings-registry.json'); console.log(r.findingsBySeverity.P1)"` prints `0`, `rg -c '^\| F[0-9].*\| (pass|deferred) \|$' specs/system-skilled-bots/003-openbot-parity-build/015-deep-review/review/fix-ledger.md` prints the same number as `rg -c '^\| F[0-9]' specs/system-skilled-bots/003-openbot-parity-build/015-deep-review/review/fix-ledger.md`, `rg -c '^\| F[0-9].*printed .FAIL.*\| pass \|$' specs/system-skilled-bots/003-openbot-parity-build/015-deep-review/review/fix-ledger.md` prints the same number as `rg -c '^\| F[0-9].*\| pass \|$' specs/system-skilled-bots/003-openbot-parity-build/015-deep-review/review/fix-ledger.md`, and `node -e "const s=require('./specs/system-skilled-bots/003-openbot-parity-build/015-deep-review/review/scenario-rerun.json'); console.log(s.rerunCount===s.scenarios.length, s.failedCount===s.scenarios.filter(x=>x.result==='FAIL').length)"` prints `true true`.
- [x] `cd .skilled/skills/system-skilled-bots/runtime && npm test` exits 0 and prints at least the `suiteBaseline.tests` count `node -e "const p=require('./specs/system-skilled-bots/003-openbot-parity-build/015-deep-review/review/preflight.json'); console.log(p.suiteBaseline.tests)"` prints.
- [x] `git status --porcelain | rg -v '^.. (\.skilled/bin/bots\.cjs|\.skilled/skills/system-skilled-bots/|.skilled/crates/bots-tui/|\.skilled/skills/system-deep-loop/runtime/lib/deep-loop/executor-audit\.ts|\.skilled/skills/system-deep-loop/runtime/tests/(unit/)?(executor-audit|dispatch-receipts)|\.github/workflows/bots-runtime\.yml|specs/system-skilled-bots/003-openbot-parity-build/)' | wc -l` prints `0`, `rg -c 'P0|P1' specs/system-skilled-bots/003-openbot-parity-build/015-deep-review/implementation-summary.md` prints at least `1` and `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh specs/system-skilled-bots/003-openbot-parity-build/015-deep-review --strict` prints `RESULT: PASSED`.
<!-- /ANCHOR:completion -->

---

<!-- ANCHOR:log -->
## 4. LOG

Everything below is VOLATILE. It is not part of the directive, it is not copied
into the objective, and it is expected to grow. Progress, evidence, deviations
and findings belong here.

### Progress

| Item | State | Evidence |
|------|-------|----------|
| Goal authored | Done | `node .skilled/skills/sk-doc/sk-create-goal/scripts/check-goal.cjs specs/system-skilled-bots/003-openbot-parity-build/015-deep-review` prints `RESULT: PASSED (5/5 checks)` |
| Packet validates | Done | `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh specs/system-skilled-bots/003-openbot-parity-build/015-deep-review --strict` prints `RESULT: PASSED` |
| Phase 014 precondition | Done | AC-001 reads `Met`: `validate.sh --strict` prints `RESULT: PASSED` on 014 and its own criteria count 13 of 13 |
| Review packet | Done | `review/` holds the config, the registry, the ledger, the report and the scenario re-run |
| Design artifacts | Done | `design/records.md`, `design/state-machines.md`, `design/refusals.md`, `design/mockups.md` and `design/fixtures/` exist, and the check block in `design/fixtures/README.md` prints `expansive correctness,security,traceability,maintainability 0.1 2`, `5 4 true`, `5 0`, `0 0 4`, `3 2 2`, `9 0`, `4`, `4`, `1`, `3`, `3`, `9`, `1`, `4 true true true` |
| Suite baseline | Done | `suiteBaseline` 800 in `review/preflight.json`, and the final run prints `Tests 829 passed (829)` |
| Fix pass | Done | 28 pass rows and 123 deferred in `review/fix-ledger.md`, and the registry reads P0 0 and P1 0 |
| Acceptance criteria | Done | 14 of 14 rows in `acceptance-criteria.md` read `Met` |
| Fable verify | Done | 44 verdict rows in `review/fable-verification.json` |
| Scenario re-run | Done | 23 PASS and 0 FAIL in `review/scenario-rerun.json` |
| Verdict | Done | `Review verdict: CONDITIONAL` |

### Deviations and findings

| Item | Note |
|------|------|
| Parent goal | `specs/system-skilled-bots/003-openbot-parity-build/goal.md:79` binds this phase through its row `015-deep-review/goal.md`, which this file supplies. No parent decision or criterion changes, so the parent goal needs no amendment and no resend. |
| Seven criteria carry fourteen acceptance rows | Criteria 1 to 7 cover AC-002 to AC-012 and SC-001 to SC-005. AC-001 is the phase 014 precondition, owned by that folder and `Unmet` until 014 closes, so it rides in D1 rather than in a criterion. Criterion 1 carries AC-002 and AC-007 together because both read the same config file, and criterion 7 carries AC-009, AC-010 and SC-005 because all three answer the close. AC-011 and AC-012 are the two rows D8 and D9 added. AC-013 and AC-014 are the two rows D11 added, and they ride in D11 rather than in a criterion because the goal sits at its seven-criterion cap. |
| D8 and D9 are additions, not amendments | The plan-depth research added two requirements the original seven decisions did not cover: the seeded intake and the scenario re-run. D1 to D7 keep their wording and their citations, and the two new decisions carry the two new requirements. A builder reading the directive sees nine frozen choices and no contradiction between them. |
| The probe record is a file, not a log line | D3 makes the fallback the normal path, so the run has to show which five binaries it tried and which one ran twice. `review/preflight.json` is that record, its shape is `design/records.md` section 11, and `design/fixtures/preflight.json` shows a host with four present so the fallback is proven rather than assumed. |
| Criterion 7 is self-referential | Its validator command reads this packet, so the goal file is part of what it checks. That is SC-005's own wording, and the run that satisfies it is the one that closes the packet. |
| Suite baseline is the spec's measurement | This goal did not run `npm test`. The 381-test figure is quoted from `spec.md` §2 Measured Behavior, and the 35-file count was confirmed against the tests folder. The floor is not that figure: T002 records the post-013 count in `review/preflight.json` and every later gate compares against the record. |
| Review target and scope source, taken by the assistant on 2026-11-26 under the operator's do-not-ask directive | F-002 offered two scope sources and the first was taken: a file list built from `contracts/runtime-architecture.md` section 1 plus `.skilled/crates/bots-tui/` and `.skilled/bin/bots.cjs`. The positional target is the parent packet and `--spec-folder` stays this folder, so the run reports into 015 while it reads the whole build. `plan.md` §8.4, `design/records.md` section 2 and T019 carry it, and a scope that holds no module phases 001 to 011 add refuses `review-scope-stale` |
| Suite floor, taken by the assistant on 2026-11-26 under the operator's do-not-ask directive | O-017 offered two fixes and the first was taken: the floor is set at 015's setup from the post-013 run. T002 records the `Test Files` and `Tests` counts in `review/preflight.json` as `suiteBaseline`, and REQ-006, SC-004, AC-006, D7, CHK-021 and both suite refusals read that record instead of a number written before phase 001 landed |
| The remaining findings were applied as written, by the assistant on 2026-11-26 under the operator's do-not-ask directive | F-001 makes a `SKIP` whose reason is a missing verb or field a `CONDITIONAL` verdict, in `design/refusals.md` section 3, `design/state-machines.md` section 5, the verdict rule in `spec.md` and AC-012. F-066 makes T018 an orchestrator-run plain-shell step with no executor. F-067 keys the seeded intake on `Status: handed_off`, adds the clean-tree readiness line and diffs against the recorded base commit. F-068 derives the fix-wave groups from `contracts/runtime-architecture.md`, adds groups J to N, adds `contracts/` to Files to Change with the one-worker rule, resets AC-001 and replaces the two hard-coded counts with relations. F-077 makes T002 record the number it measured. None of the five offered an alternative |
| Scaffold tokens outside this goal's write scope | `implementation-summary.md` still carries unfilled value tokens, which the implementation run fills when it writes that file. `validate.sh --strict` reports them as a warning on a Draft packet, not as an error. |
| The revert proof, amended on 2026-11-27 | `design/records.md` section 6 and the ledger fixture gained a `Revert proof` column before `Status`. D10 records the rule, and criterion 5 now carries the CHK-012 check from `tasks.md`, so the goal stays at seven criteria. The `(pass|deferred)` count still reads the last cell. |
| The review scope, amended on 2026-11-28 by operator decision Q028 | The operator chose "Amend 015 to include them" for the two files the build changed outside the skill: `.skilled/skills/system-deep-loop/runtime/lib/deep-loop/executor-audit.ts`, which phases 007 and 008 changed, and `.github/workflows/bots-runtime.yml`, which phase 003 and the crate move changed. T019 and AC-002 require both in `review/fanout-review-scope.txt`, group O holds them for the fix waves and the diff filter in T014, AC-009 and criterion 7 admits both plus the `executor-audit` and `dispatch-receipts` suites under `.skilled/skills/system-deep-loop/runtime/tests/`. No decision changes and the goal stays at seven criteria. The parent `decision-record.md` holds Q028 |
| The review checks, amended on 2026-11-29 by operator decision Q034 | D11 adds the Fable medium verify of every P0 and P1 before the fix waves and the Fable medium review of each fix commit. D1 now accepts a 014 row `Waived` by a recorded decision, because 014 closed with AC-005 and AC-009 `Waived` under Q033. D8 keeps its three inputs: rows of the build review store reach this phase through the top orchestrator's bridge at triage under Q027, which the operator re-confirmed on 2026-11-29. This is a child-only amendment: no parent decision, criterion or binding row changes, so the parent goal needs no amendment and no resend. The goal stays at seven criteria, and D11's proof is AC-013 and AC-014. The parent `decision-record.md` holds Q034 |
| Fan-out roster, operator option A | OpenCode was dropped for quota and its share went to Vibe with `--count=2`, so five lineages ran: vibe-1, vibe-2, pi, devin and codex. The merged run converged in vibe-1, vibe-2, pi and devin. |
| Codex blockedStop, operator option B | All six of the codex lineage's `graph_convergence` rows read `dimensionCoverage` 0, so the verdict is capped at `CONDITIONAL`. The operator accepted the stop rather than re-running the lineage. |
| F013, operator decision "Fail on unreadable only" | The checker now fails an unreadable UTCP config, fixed in `63ca779515f`. The missing-config half stays deferred, citing `007-per-bot-apps/spec.md:280`. |
| The advisor scorer, operator decision "Widen 015 to the scorer" | The advisor runtime joined the fix surface, so AC-009 and T014 add `.skilled/skills/system-skilled-advisor/runtime/` to their filter. The coordinator records Q036 at the parent. |
| F152, routed to 015 from the 017 plan review | F152 entered in FIX-REVIEW round 3 as a P2 and was fixed in `ee89bf39e03`. The old text remains in two earlier phases' design history, which the unit rules say not to edit, so that note stays open. |
| Orchestrator deviations | The fix ledger rows, the registry statuses and `scenario-rerun.json` were generated by orchestrator scripts from the run data, because they record verify output the orchestrator observed, and T018's scenario runs were orchestrator-run plain-shell steps with no executor. In `2104eda012d` the orchestrator corrected one comment sentence in `lanes/explicit.ts` after the worker returned with no code change, and the F023 deferral reason was corrected after the F120 follow-up touched `lib/conversation.ts`. |
<!-- /ANCHOR:log -->
