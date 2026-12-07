# Review Iteration 004

## Dispatcher
- Route: `mode=review`, `target_agent=deep-review`; lineage session `fanout-codex-1795942815799-kltu0c`.
- Target: `specs/system-skilled-bots/003-openbot-parity-build`; focus: maintainability on frontier node `F-1-005`.
- Operator review focus addressed by tracing Phase 001 and Phase 002 file ownership for the activity, status, and install surfaces, then checking whether the resulting module boundaries and tests keep the routine-floor refusal easy to maintain.

## Files Reviewed
- `.skilled/skills/system-skilled-bots/runtime/lib/status.ts:23-59`
- `.skilled/skills/system-skilled-bots/runtime/lib/activity.ts:5-20,26-38`
- `.skilled/skills/system-skilled-bots/runtime/lib/installer.ts:592-621`
- `.skilled/skills/system-skilled-bots/runtime/lib/routine.ts:244-251`
- `.skilled/skills/system-skilled-bots/scripts/bot-check.cjs:297-301`
- `.skilled/skills/system-skilled-bots/runtime/tests/installer.vitest.ts:415-442`
- Context only, outside the fixed code scope list: `specs/system-skilled-bots/003-openbot-parity-build/001-activity-and-actor/tasks.md:54-55,71-72`; `specs/system-skilled-bots/003-openbot-parity-build/002-routine-layer/tasks.md:82-84`; the targeted path search in `014-skilled-and-doc-alignment/tasks.md` returned no references to these F-1-005 files.

## Findings - New

### P0 Findings
None.

### P1 Findings
1. **Routine-floor installs expose the wrapper reason instead of the registered refusal (F001, F002)** -- `.skilled/skills/system-skilled-bots/runtime/lib/installer.ts:592` -- Active from iteration 1. The maintainability pass confirms that the code shares `checkRoutineFloor`, but the checker result is wrapped before the installer reaches its direct guard. This remains the same contract-mismatch finding, not a separate duplication finding.
Finding class: cross-consumer
Scope proof: `installer.ts`, `routine.ts`, `bot-check.cjs`, `.skilled/bin/bots.cjs`, and the focused installer tests are in the fixed scope list; phase task records are context only.
Affected surface hints: `bots schedule install` stderr; installer refusal result; tests guarding the refusal mapping.
Case: Install a bot whose cron fires more often than every 15 minutes while the real checker is enabled.
```json
{"type":"contract_mismatch","claim":"The real-checker floor failure reaches bots schedule install as top-level reason checker-failed, while the registered install refusal is routine-floor-15-minutes.","evidenceRefs":[".skilled/skills/system-skilled-bots/runtime/lib/installer.ts:592-595",".skilled/skills/system-skilled-bots/runtime/lib/installer.ts:619-621",".skilled/skills/system-skilled-bots/runtime/lib/routine.ts:247-251",".skilled/skills/system-skilled-bots/runtime/scripts/bot-check.cjs:299-301"],"counterevidenceSought":["The checker and installer both call the shared checkRoutineFloor helper; the later direct guard returns the named reason."],"alternativeExplanation":"A shared floor helper limits rule drift, but the earlier generic checker wrapper still changes the public reason on the real-checker path.","finalSeverity":"P1","confidence":0.84,"downgradeTrigger":"Downgrade to P2 if the CLI contract guarantees only that the refusal id appears somewhere in detail and no caller relies on the top-level reason."}
```

### P2 Findings
2. **Retention can delete a same-tail run folder outside the intended Skilled tree** -- `.skilled/skills/system-skilled-bots/runtime/lib/status-index.ts:482` -- Active from iteration 2; the maintainability pass did not alter its status.
Finding class: class-of-bug
Scope proof: `status-index.ts`, `run-record.ts`, and `state-root.ts` are in the fixed code scope list.
Affected surface hints: `bots status --rebuild`; run-folder retention; local run-record ingestion.
Case: During rebuild, a valid record names an existing external directory whose parent ends with `.skilled/skills/.state/system-skilled-bots/<identity>/runs`; the suffix checks pass and retention recursively removes it.

## Traceability Checks
- The maintainability pass found no additional cross-phase contract mismatch. The existing `spec_code` failure remains COD-001 from iteration 3.
- `checklist_evidence` remains partial: the F001/F002-linked phase-013 records disclose the defect, but a target-wide checklist audit was not part of this node's maintainability pass.
- The seeded F001/F002 call path remains confirmed by current checker and installer code; see iterations 1 and 3 for the full comparison with the refusal contract and scenario evidence.

## Integration Evidence
- `status.ts:27-30,54-59` consumes `buildActivity` at runtime and imports activity contracts as types; `activity.ts:20` imports only `status-index` types, so the helper remains on a one-way, side-effect-free module boundary.
- Phase 001 tasks add the activity grouping and gatherer (`tasks.md:54-55,71-72`); Phase 002's status task explicitly carries the installed schedule description “in place of 001's null” (`tasks.md:83`).
- `bot-check.cjs:299-301` and `installer.ts:620` call the same `checkRoutineFloor` helper (`routine.ts:247-251`), but `installer.ts:592-595` returns first on a failed real checker result.

## Edge Cases
- Phase 001 and Phase 002 both touch `status.ts`; Phase 002 explicitly extends the Phase 001 activity seam, so the overlap is sequenced and documented rather than an unresolved simultaneous write.
- Phase 001 and Phase 002 both touch `installer.ts`, but the reviewed tasks cover separate operator-pinning and routine-floor changes. The targeted Phase 014 task search found no references to these F-1-005 file paths; that negative result is bounded to those named paths.
- The shared floor helper avoids two independent floor definitions. Its caller order remains the correctness issue already recorded as COD-001.
- The fixed review-scope list still omits `slot-lister.ts` and `contracts/refusals.md`; this pass made no code finding on either omitted path.

## Confirmed-Clean Surfaces
- `activity.ts` owns the group ids and their derived type, reads no files, and uses only type imports from `status-index.ts` (`activity.ts:11-20,26-38`).
- The checker and installer call the shared `checkRoutineFloor` implementation (`bot-check.cjs:299-301`; `installer.ts:619-621`; `routine.ts:247-251`).
- Phase 002's status extension names the Phase 001 null behavior it replaces; no incompatible duplicate write contract was found in those task records (`002-routine-layer/tasks.md:83`).

## Ruled Out
- No unintended phase collision was confirmed in the reviewed overlap: Phase 002 explicitly extends the Phase 001 `status.ts` activity seam.
- No runtime import cycle was found across `status.ts`, `activity.ts`, and `status-index.ts` in the reviewed module boundary.
- No independent maintainability finding was split from COD-001; the wrapper behavior and its missing real-checker floor assertion are the same issue.

## Next Focus
- dimension: traceability (cross-reference fallback; canonical dimensions are covered for F-1-005)
- focus area: complete the remaining `checklist_evidence` protocol for the linked routine-floor and scenario claims, and carry the partial status honestly if evidence remains bounded
- reason: maintainability found no separate issue; the core checklist protocol remains the only recorded traceability gap
- rotation status: cross-reference analysis fallback because no uncovered canonical dimension remains in this node
- blocked/productive carry-forward: productive: inspect the remaining checklist claims linked to the parity routine-flow path; blocked: do not expand code findings to the omitted `slot-lister.ts` or contract doc
- required evidence: direct line references for each checked claim inspected and a clear pass/partial judgment for the protocol

Review verdict: CONDITIONAL
