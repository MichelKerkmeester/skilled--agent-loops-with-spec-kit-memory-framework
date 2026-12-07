# Review Iteration 006

## Dispatcher
- Route: `mode=review`, `target_agent=deep-review`; lineage session `fanout-codex-1795942815799-kltu0c`.
- Target: `specs/system-skilled-bots/003-openbot-parity-build`; focus: traceability fallback on frontier node `F-1-005` after the canonical dimensions were covered.
- Operator review focus addressed by comparing status-index and schedule refusals across implementation, tests, and documentation, and by checking the routine-floor refusal wording in the scoped manual playbook against the real checker path.
- Recovery approach: reviewed the remaining status and schedule refusal mappings named by the prior strategy focus; extended COD-001 with the scoped playbook evidence while treating the matching CLI and status paths as ruled out.

## Files Reviewed
- `.skilled/skills/system-skilled-bots/runtime/lib/status.ts:375,442-466,489,777-782`
- `.skilled/skills/system-skilled-bots/runtime/lib/status-index.ts:252-271,663-749`
- `.skilled/skills/system-skilled-bots/runtime/tests/status-index.vitest.ts:82-102,379`
- `.skilled/skills/system-skilled-bots/runtime/tests/status.vitest.ts:515-525`
- `.skilled/bin/bots.cjs:1757-1761,1775-1777,2091-2095`
- `.skilled/skills/system-skilled-bots/runtime/tests/cli-run.vitest.ts:707-708,728`
- `.skilled/skills/system-skilled-bots/runtime/lib/installer.ts:592-595,619-621`
- `.skilled/skills/system-skilled-bots/scripts/bot-check.cjs:299-301`
- `.skilled/skills/system-skilled-bots/runtime/tests/installer.vitest.ts:437-442,460`
- `.skilled/skills/system-skilled-bots/manual-testing-playbook/manual-testing-playbook.md:612`
- `.skilled/skills/system-skilled-bots/feature-catalog/scheduling/launchd-installer.md:38`
- `specs/system-skilled-bots/003-openbot-parity-build/contracts/refusals.md:70,91` (context only; outside the fixed review-scope list)

## Findings - New
No new distinct finding was added. COD-001 is refined with a scoped manual-playbook claim; COD-002 remains active.

## Findings by Severity

### P0 Findings
None.

### P1 Findings
1. **Routine-floor installs expose the wrapper reason instead of the registered refusal (F001, F002)** -- `.skilled/skills/system-skilled-bots/runtime/lib/installer.ts:592-595` -- Active from iteration 1 and refined with the phase-002 acceptance evidence in iteration 5. The scoped manual-testing playbook also says the one-minute cron is refused by install as `routine-floor-15-minutes` with exit 4 [SOURCE: `.skilled/skills/system-skilled-bots/manual-testing-playbook/manual-testing-playbook.md:612`]. The real checker reports the floor failure [SOURCE: `.skilled/skills/system-skilled-bots/scripts/bot-check.cjs:299-301`], but the installer returns `checker-failed` before its later direct guard can return the registered reason [SOURCE: `.skilled/skills/system-skilled-bots/runtime/lib/installer.ts:592-595,619-621`]. The CLI passes that refusal reason through its generic installer refusal path [SOURCE: `.skilled/bin/bots.cjs:1757-1761,1775-1777`]. This is the existing F001/F002 mismatch, not another defect.
Finding class: cross-consumer
Scope proof: The installer, checker, CLI, focused tests, manual playbook, and feature catalog are in the fixed scope list; `contracts/refusals.md` is context-only evidence.
Affected surface hints: `bots schedule install` refusal result and stderr; manual playbook claim; phase-002 AC-005 completion evidence.
Case: Install a bot whose cron fires more often than every 15 minutes while the real checker is enabled.
```json
{"type":"contract_mismatch","claim":"The real-checker floor path returns top-level checker-failed for schedule install while the scoped manual playbook names routine-floor-15-minutes as the install refusal; the direct guard and its successful-checker test do not exercise the earlier checker failure.","evidenceRefs":[".skilled/skills/system-skilled-bots/runtime/lib/installer.ts:592-595",".skilled/skills/system-skilled-bots/runtime/lib/installer.ts:619-621",".skilled/skills/system-skilled-bots/scripts/bot-check.cjs:299-301",".skilled/bin/bots.cjs:1757-1761,1775-1777",".skilled/skills/system-skilled-bots/runtime/tests/installer.vitest.ts:437-442",".skilled/skills/system-skilled-bots/manual-testing-playbook/manual-testing-playbook.md:612","specs/system-skilled-bots/003-openbot-parity-build/002-routine-layer/acceptance-criteria.md:60","specs/system-skilled-bots/003-openbot-parity-build/contracts/refusals.md:91"],"counterevidenceSought":["The direct installer guard returns routine-floor-15-minutes, and the unit test exercises it under the successful checker stub.","The checker failure detail can carry the named floor failure, and the CLI still exits with the refusal exit code; the claim is limited to the top-level refusal reason and its contract shape."],"alternativeExplanation":"The playbook may use the registered invariant name to describe the failure detail rather than promise the top-level reason; however, the refusal contract lists routine-floor-15-minutes as the install refusal and the installer returns checker-failed first on the real-checker path.","finalSeverity":"P1","confidence":0.84,"downgradeTrigger":"Downgrade to P2 if the public refusal contract is confirmed to require only that the floor id appear in detail and not as the top-level install refusal."}
```

### P2 Findings
2. **Retention can delete a same-tail run folder outside the intended Skilled tree** -- `.skilled/skills/system-skilled-bots/runtime/lib/status-index.ts:482` -- Active from iteration 2; this refusal-mapping pass did not change its status.
Finding class: class-of-bug
Scope proof: `status-index.ts`, `run-record.ts`, and `state-root.ts` are in the fixed code scope list.
Affected surface hints: `bots status --rebuild`; run-folder retention; local run-record ingestion.
Case: During rebuild, a valid record names an existing external directory whose parent ends with `.skilled/skills/.state/system-skilled-bots/<identity>/runs`; the suffix checks pass and retention recursively removes it.

## Traceability Checks
- `spec_code`: fail. The real-checker install branch returns `checker-failed` before the registered `routine-floor-15-minutes` guard; the scoped manual playbook names the latter for install.
- `seeded_findings`: pass. F001 and F002 remain confirmed as the same checker-to-installer path.
- `checklist_evidence`: fail. AC-005 remains marked `Met` despite the real-checker path; the floor-specific test uses a successful checker stub, and the manual playbook repeats the named install refusal expectation (`002-routine-layer/acceptance-criteria.md:60`; `installer.vitest.ts:437-442`; `manual-testing-playbook.md:612`).
- Status-index mappings were checked and no additional mismatch was confirmed: missing indexes trigger a build, unreadable/binding/build failures retain their named reason and `--rebuild` hint, and the CLI recovery test exercises a damaged index (`status.ts:442-466,489`; `status-index.ts:252-271,663-749`; `status-index.vitest.ts:82-102,379`; `status.vitest.ts:515-525`).
- The full-access TTY refusal was checked and matches: the parser refuses before runtime load, the CLI test asserts exit 2 and no install record, and the feature catalog and refusal table name the same message (`bots.cjs:2091-2095`; `cli-run.vitest.ts:707-708`; `launchd-installer.md:38`; `contracts/refusals.md:70`).

## Integration Evidence
- `.skilled/bin/bots.cjs:1757-1761,1775-1777` prints the installer refusal reason and selects the refusal exit code for `schedule install`.
- `.skilled/skills/system-skilled-bots/runtime/tests/cli-run.vitest.ts:707-708` and `.skilled/bin/bots.cjs:2091-2095` confirm the separate full-access TTY path is consistent.
- `.skilled/skills/system-skilled-bots/runtime/tests/status.vitest.ts:515-525` confirms a damaged status index reports its path and the `--rebuild` repair.
- `contracts/refusals.md:70,91` was read for named-contract context only; its path is excluded from the fixed review-scope list.

## Edge Cases
- The real checker detail may include `routine-floor-15-minutes`, but the installer result and public CLI prefix use the top-level reason `checker-failed`; the finding is bounded to that reason mapping.
- The direct floor guard and its stub-backed unit test are valid for that guard, but do not exercise the preceding real-checker failure branch.
- Status rebuild and the full-access TTY refusal have named behavior in code and matching tests; neither produced an additional finding.
- `steer.md` was absent at the iteration boundary, and no operator ruling changed the fixed scope.

## Confirmed-Clean Surfaces
- Status-index `index-missing`, `index-unreadable`, `index-binding-failed`, and `index-build-failed` handling is paired with rebuild hints and focused tests.
- `--full-access` without a TTY yields the documented message, exit 2, and no install record.

## Ruled Out
- No independent status-index refusal-mapping defect was confirmed in the reviewed read, rebuild, and damaged-index paths.
- No full-access TTY documentation/code/test mismatch was confirmed.
- The manual playbook’s routine-floor wording adds evidence to COD-001; it does not establish a separate code path or finding.

## Next Focus
- dimension: traceability (cross-reference fallback; canonical dimensions are covered for F-1-005)
- focus area: compare phase-013/014 documentation, acceptance rows, tests, and file-touch records for unsupported verbs, flags, fields, or repeated cross-phase ownership; keep COD-001’s traceability gate active
- reason: the status and full-access schedule mappings are consistent, while COD-001 still has a real-checker reason mismatch and a false `Met` record
- rotation status: recovery continues because the legal-stop traceability gate remains blocked
- blocked/productive carry-forward: productive: compare 013/014 claims with in-scope parser, schema, caller, tests, and write records; blocked: do not broaden code findings beyond the fixed scope or treat a stubbed test as real-checker coverage
- required evidence: paired code/test and phase-013/014 line references for every candidate mismatch; record exact ruled-out names without inferring missing evidence

Review verdict: CONDITIONAL
