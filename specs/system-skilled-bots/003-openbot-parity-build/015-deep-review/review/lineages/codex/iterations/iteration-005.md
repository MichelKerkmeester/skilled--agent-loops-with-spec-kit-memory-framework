# Review Iteration 005

## Dispatcher
- Route: `mode=review`, `target_agent=deep-review`; lineage session `fanout-codex-1795942815799-kltu0c`.
- Target: `specs/system-skilled-bots/003-openbot-parity-build`; focus: traceability fallback on frontier node `F-1-005` after the canonical dimensions were covered.
- Recovery approach: broadened the checklist audit from the two seeded scenario rows to the full 33-row phase-013 contract recheck, then compared the linked phase-002 acceptance criterion with the real checker/installer path.
- Operator review focus addressed by checking the documented verb claim, the current `Met` mark, the scenario recheck record, and the expected-versus-observed refusal in the results.

## Files Reviewed
- `.skilled/skills/system-skilled-bots/runtime/lib/installer.ts:592-595,619-621`
- `.skilled/skills/system-skilled-bots/scripts/bot-check.cjs:299-301`
- `.skilled/skills/system-skilled-bots/runtime/tests/installer.vitest.ts:437-442`
- `specs/system-skilled-bots/003-openbot-parity-build/002-routine-layer/acceptance-criteria.md:60`
- `specs/system-skilled-bots/003-openbot-parity-build/013-manual-testing-scenarios/tasks.md:146,161,165,244-246`
- `specs/system-skilled-bots/003-openbot-parity-build/013-manual-testing-scenarios/scratch/contract-recheck.md:3,5,17,19,33,37`
- `specs/system-skilled-bots/003-openbot-parity-build/013-manual-testing-scenarios/scratch/failures.md:9-10`
- `specs/system-skilled-bots/003-openbot-parity-build/013-manual-testing-scenarios/scratch/results.csv:37,39`
- `.skilled/skills/system-skilled-bots/manual-testing-playbook` was searched for `pbots check`; the search returned no matches.

## Findings - New

### P0 Findings
None.

### P1 Findings
1. **Routine-floor installs expose the wrapper reason instead of the registered refusal (F001, F002)** -- `.skilled/skills/system-skilled-bots/runtime/lib/installer.ts:592` -- Active from iteration 1 and refined with the phase-002 acceptance record. AC-005 is marked `Met` and says the checker and installer each refuse `routine-floor-15-minutes` for a `*/5` cron [SOURCE: `specs/system-skilled-bots/003-openbot-parity-build/002-routine-layer/acceptance-criteria.md:60`]. The real checker emits the floor failure [SOURCE: `.skilled/skills/system-skilled-bots/scripts/bot-check.cjs:299-301`], but the installer returns `checker-failed` before its direct guard can return the registered reason [SOURCE: `.skilled/skills/system-skilled-bots/runtime/lib/installer.ts:592-595,619-621`]. The acceptance verification exercises the later guard with the successful checker stub [SOURCE: `.skilled/skills/system-skilled-bots/runtime/tests/installer.vitest.ts:437-442`], so the `Met` mark does not cover the real-checker path. This is the same F001/F002 behavior, not a separate defect.
Finding class: cross-consumer
Scope proof: `installer.ts`, the checker, and the installer test are in the fixed code scope list; the acceptance criterion and phase-013 records are context-only evidence.
Affected surface hints: `bots schedule install` stderr; installer refusal result; the phase-002 AC-005 completion claim and its test evidence.
Case: Install a bot whose cron fires more often than every 15 minutes while the real checker is enabled.
```json
{"type":"contract_mismatch","claim":"The real-checker floor failure reaches bots schedule install as top-level reason checker-failed even though AC-005 is marked Met for the named refusal routine-floor-15-minutes; the test evidence only exercises the later direct guard with the checker stubbed.","evidenceRefs":[".skilled/skills/system-skilled-bots/runtime/lib/installer.ts:592-595",".skilled/skills/system-skilled-bots/runtime/lib/installer.ts:619-621",".skilled/skills/system-skilled-bots/scripts/bot-check.cjs:299-301",".skilled/skills/system-skilled-bots/runtime/tests/installer.vitest.ts:437-442","specs/system-skilled-bots/003-openbot-parity-build/002-routine-layer/acceptance-criteria.md:60","specs/system-skilled-bots/003-openbot-parity-build/contracts/refusals.md:91"],"counterevidenceSought":["The shared checkRoutineFloor helper and later direct installer guard return routine-floor-15-minutes; the routine-floor unit test reaches that guard under the successful checker stub.","Phase-013 rows explicitly record BOT-036 and BOT-038 as expected product failures rather than claiming those installs passed."],"alternativeExplanation":"AC-005 may have been intended to assert only the direct guard under a stubbed checker, but its Given/When/Then states that the installer refuses the case generally and its Met status does not disclose that limitation.","finalSeverity":"P1","confidence":0.86,"downgradeTrigger":"Downgrade to P2 if AC-005 is explicitly scoped to the stubbed direct-guard path and the public CLI contract does not require the top-level reason."}
```

### P2 Findings
2. **Retention can delete a same-tail run folder outside the intended Skilled tree** -- `.skilled/skills/system-skilled-bots/runtime/lib/status-index.ts:482` -- Active from iteration 2; this traceability fallback did not change its status.
Finding class: class-of-bug
Scope proof: `status-index.ts`, `run-record.ts`, and `state-root.ts` are in the fixed code scope list.
Affected surface hints: `bots status --rebuild`; run-folder retention; local run-record ingestion.
Case: During rebuild, a valid record names an existing external directory whose parent ends with `.skilled/skills/.state/system-skilled-bots/<identity>/runs`; the suffix checks pass and retention recursively removes it.

## Traceability Checks
- `spec_code`: fail. The real checker and installer expose different public refusal names for the same floor failure; COD-001 remains active.
- `seeded_findings`: pass. F001 and F002 remain confirmed as the same checker-to-installer path.
- `checklist_evidence`: fail. Phase-002 AC-005 is marked `Met` despite its broad claim being false on the real-checker path; the verification filter uses the successful checker stub and reaches only the later direct floor guard (`acceptance-criteria.md:60`; `installer.vitest.ts:437-442`; `installer.ts:592-595`). This is incorporated into COD-001 rather than split into a duplicate finding.
- The phase-013 scenario recheck itself is supported: all 33 rows have a populated Fix column or `none`; its header separates mismatches from fixes, and its introduction says `product differs` rows are expected product failures rather than scenario defects (`contract-recheck.md:3,5`). The two F001/F002 rows are filed under the defect exception allowed by T046 and recorded as FAIL in the results (`tasks.md:161,165`; `failures.md:9-10`; `results.csv:37,39`).
- CHK-025's missing-verb check is supported for the manual-testing playbook: the scoped exact search found no `pbots check` occurrence. The phase-013 record therefore does not clear the separate false `Met` mark in AC-005.

## Integration Evidence
- `.skilled/skills/system-skilled-bots/scripts/bot-check.cjs:299-301` emits the named floor failure; `installer.ts:592-595` wraps it; `installer.ts:619-621` contains the later direct guard.
- `installer.vitest.ts:437-442` uses the default checker stub for the floor case; AC-005's verification at `002-routine-layer/acceptance-criteria.md:60` relies on this filter.
- Phase-013 records permit the remaining BOT-036/BOT-038 failures as filed product defects (`tasks.md:161,165`; `failures.md:9-10`).

## Edge Cases
- The floor-specific unit test is valid for the direct guard, but does not test the preceding real-checker failure branch.
- “Stale” in the phase-013 recheck table is the mismatch count column; each row's separate Fix column records the correction. The `product differs` notes preserve scenarios whose expected contract output is correct even though the product is not.
- AC-005's `Met` status remains unsupported even though the manual scenario corpus honestly records the product defect; these are separate records of the same path.
- The fixed review-scope list omits `slot-lister.ts` and `contracts/refusals.md`; they remain context-only and do not expand the code-finding scope.

## Confirmed-Clean Surfaces
- The 33 phase-013 contract-recheck rows distinguish corrected scenario mismatches from expected product failures; BOT-036/BOT-038 are recorded as defects rather than passes.
- The manual-testing-playbook search found no unsupported `pbots check` verb occurrence.

## Ruled Out
- No separate phase-013 false-pass finding was confirmed: T046/T047 and the results explicitly preserve BOT-036/BOT-038 as product failures.
- The AC-005 completion problem is not a second code defect; it is evidence and status attached to COD-001.

## Next Focus
- dimension: traceability (cross-reference fallback; canonical dimensions are covered for F-1-005)
- focus area: inspect the remaining refusal mappings in the status and schedule paths against their named contract rows; retain the hard-gate failure for COD-001
- reason: the full scenario recheck confirms the phase-013 record is honest, while AC-005 remains incorrectly marked Met on the real-checker path
- rotation status: recovery continues because the stop decision remains blocked by traceability quality gates
- blocked/productive carry-forward: productive: compare each in-scope status/schedule refusal branch with its relevant contract row and tests; blocked: do not treat the stub-only AC-005 test as real-checker coverage
- required evidence: current code and test line references paired with each contract row; record ruled-out mappings without inferring missing evidence

Review verdict: CONDITIONAL
