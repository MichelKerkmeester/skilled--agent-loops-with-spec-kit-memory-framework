# Review Iteration 003

## Dispatcher
- Route: `mode=review`, `target_agent=deep-review`; lineage session `fanout-codex-1795942815799-kltu0c`.
- Target: `specs/system-skilled-bots/003-openbot-parity-build`; focus: traceability on frontier node `F-1-005`.
- Operator review focus addressed by comparing the refusal contract, the real checker-to-installer path, and the tests that exercise the routine-floor refusal. The F001/F002-linked checklist and scenario records were checked for whether they disclose the mismatch or claim a clean result.

## Files Reviewed
- `.skilled/skills/system-skilled-bots/runtime/lib/installer.ts:585-615`
- `.skilled/skills/system-skilled-bots/runtime/scripts/bot-check.cjs:299-301`
- `.skilled/bin/bots.cjs:573-579,1758-1759`
- `.skilled/skills/system-skilled-bots/runtime/tests/installer.vitest.ts:178,415-442`
- `.skilled/skills/system-skilled-bots/runtime/tests/bot-check.vitest.ts:139`
- Context only, outside the fixed scope list: `specs/system-skilled-bots/003-openbot-parity-build/contracts/refusals.md:91`; `specs/system-skilled-bots/003-openbot-parity-build/013-manual-testing-scenarios/tasks.md:106,146,161,165,244-246`; `specs/system-skilled-bots/003-openbot-parity-build/013-manual-testing-scenarios/scratch/contract-recheck.md:17,19`; `specs/system-skilled-bots/003-openbot-parity-build/013-manual-testing-scenarios/scratch/results.csv:37,39`; `specs/system-skilled-bots/003-openbot-parity-build/013-manual-testing-scenarios/scratch/transcripts/BOT-038.txt:16,23,26-29`.

## Findings - New

### P0 Findings
None.

### P1 Findings
1. **Routine-floor installs expose the wrapper reason instead of the registered refusal (F001, F002)** -- `.skilled/skills/system-skilled-bots/runtime/lib/installer.ts:592` -- Active from iteration 1 and confirmed again in this traceability pass. The contract registers `routine-floor-15-minutes` for the install refusal [SOURCE: `specs/system-skilled-bots/003-openbot-parity-build/contracts/refusals.md:91`], and the real checker emits that invariant [SOURCE: `.skilled/skills/system-skilled-bots/runtime/scripts/bot-check.cjs:299-301`]. The installer wraps the nonzero checker result as `checker-failed`, retaining the specific checker output only in `detail` [SOURCE: `.skilled/skills/system-skilled-bots/runtime/lib/installer.ts:592-595`]; the CLI prints the wrapper reason [SOURCE: `.skilled/bin/bots.cjs:573-579,1758-1759`]. This confirms seeded F001 and F002 as the same behavior, not two defects.
Finding class: cross-consumer
Scope proof: `installer.ts`, `bot-check.cjs`, `.skilled/bin/bots.cjs`, and `installer.vitest.ts` are in the fixed scope list; the contract and phase-013 records are context-only evidence.
Affected surface hints: `bots schedule install` stderr; installer refusal result; callers branching on refusal reason.
Case: Install a bot whose cron fires more often than every 15 minutes while the real checker is enabled.
```json
{"type":"contract_mismatch","claim":"The real-checker floor failure reaches bots schedule install as top-level reason checker-failed, while the registered install refusal is routine-floor-15-minutes.","evidenceRefs":[".skilled/skills/system-skilled-bots/runtime/lib/installer.ts:592-595",".skilled/skills/system-skilled-bots/runtime/scripts/bot-check.cjs:299-301",".skilled/bin/bots.cjs:573-579",".skilled/bin/bots.cjs:1758-1759","specs/system-skilled-bots/003-openbot-parity-build/contracts/refusals.md:91"],"counterevidenceSought":["The direct floor guard returns routine-floor-15-minutes when reached, and the installer test exercises that guard with the default checker stub."],"alternativeExplanation":"The generic checker-failed reason may be intentional for unrelated checker errors, and detail retains the floor id; neither makes the registered id the public top-level reason on the real-checker path.","finalSeverity":"P1","confidence":0.84,"downgradeTrigger":"Downgrade to P2 if the CLI contract guarantees only that the refusal id appears somewhere in detail and no caller relies on the top-level reason."}
```

### P2 Findings
2. **Retention can delete a same-tail run folder outside the intended Skilled tree** -- `.skilled/skills/system-skilled-bots/runtime/lib/status-index.ts:482` -- Active from iteration 2; this traceability pass found no evidence that changes its status. The record accepts a non-empty `evidence.runFolder` [SOURCE: `.skilled/skills/system-skilled-bots/runtime/lib/run-record.ts:321-326`], and the retention guard validates a suffix rather than the canonical tree [SOURCE: `.skilled/skills/system-skilled-bots/runtime/lib/status-index.ts:479-497`].
Finding class: class-of-bug
Scope proof: `run-record.ts`, `status-index.ts`, and `state-root.ts` are in the fixed scope list; the code finding remains limited to those in-scope paths.
Affected surface hints: `bots status --rebuild`; run-folder retention; local run-record ingestion.
Case: During rebuild, a valid record names an existing external directory whose parent ends with `.skilled/skills/.state/system-skilled-bots/<identity>/runs`; the suffix checks pass and retention recursively removes it.

## Traceability Checks
- `spec_code`: fail. Contract line 91 names `routine-floor-15-minutes`, while the actual install path exposes `checker-failed` at `installer.ts:592-595` and CLI lines 573-579, 1758-1759.
- `seeded_findings`: pass for the F-1-005 slice. Both F001 and F002 are confirmed by the same real-checker path; the floor-specific unit test with a successful checker stub does not refute them (`installer.vitest.ts:178,437-442`).
- `checklist_evidence`: partial. The F001/F002-linked claims are supported and disclose the defect: T018 records the intended routine-floor scenario (`tasks.md:106`); T046 permits a filed defect (`:161`); T047 explicitly records the two remaining failures (`:165`); T050's BOT-036/BOT-038 rows state that the product output differs and the scenario is expected to fail (`contract-recheck.md:17,19`); CHK-025 is consistent with the registered refusal id (`tasks.md:246`). Only these linked rows were checked, so this is not a target-wide audit of every checked list item.
- Test shape: the real-checker test expects `checker-failed` for a different malformed definition (`installer.vitest.ts:415-419`), while the floor test uses the success stub and reaches the later direct guard (`:178,437-442`). This leaves the existing P1 without a real-checker regression assertion; it is not a separate finding.

## Integration Evidence
- `.skilled/skills/system-skilled-bots/runtime/scripts/bot-check.cjs:299-301` emits the floor invariant; `installer.ts:592-595` wraps its failure; `.skilled/bin/bots.cjs:573-579,1758-1759` formats the installer refusal for CLI output.
- `installer.vitest.ts:437-442` exercises the direct floor guard with the default checker stub, while `:415-419` exercises a real checker failure with another invariant.

## Edge Cases
- The direct floor check at `installer.ts:614-615` can return the registered reason when reached; the real checker fails earlier on this case.
- The phase-013 evidence preserves BOT-036/BOT-038 as product defects rather than silently claiming success. Its checked rows still warrant only a partial checklist-protocol result because other checklist entries were not reviewed in this frontier pass.
- The fixed review-scope list omits `slot-lister.ts` and `contracts/refusals.md`, although F-1-005 names them. The contract was read as context only; no finding expands the code scope to the omitted path.

## Confirmed-Clean Surfaces
- The checked phase-013 BOT-036/BOT-038 rows state the observed mismatch and defect filing instead of claiming that the product returned the registered install refusal.
- The direct floor guard returns the named refusal when it is reached; the confirmed mismatch is specifically the earlier real-checker wrapper path.

## Ruled Out
- The floor-specific unit test is not counterevidence to COD-001: its successful checker stub bypasses the real-checker failure path.
- No separate defect was confirmed in the scenario's expected refusal name; the contract itself registers that name.

## Next Focus
- dimension: maintainability
- focus area: assess whether refusal mapping and its tests are easy to keep aligned across the installer and CLI surfaces in F-1-005
- reason: traceability is covered for this node; the linked contract and checklists expose the existing mismatch without adding a separate issue
- rotation status: next uncovered dimension for F-1-005
- blocked/productive carry-forward: productive: follow refusal results through installer, CLI, and focused tests; blocked: `slot-lister.ts` and `contracts/refusals.md` remain outside the fixed scope list
- required evidence: in-scope line references for any duplicated or divergent refusal mapping and a specific maintenance consequence

## SCOPE VIOLATIONS
- A temporary `.sk-doc-route-prompt.txt` scratch file was created and removed inside this lineage during initial routing. It was outside the persona's artifact whitelist; it is absent now, and no file outside the lineage was written.
- One rejected patch attempt used an absolute path, but apply_patch refused it before changing files; the retry uses the repository-relative lineage path.

Review verdict: CONDITIONAL
