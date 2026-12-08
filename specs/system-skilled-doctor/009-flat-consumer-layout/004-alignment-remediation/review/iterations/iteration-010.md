# Review Iteration 10 — security (final iteration)

## Dispatcher

- Mode: review
- Iteration: 10 of 10 (JSONL-derived: 9 existing `type:"iteration"` records + 1, matching the dispatched number; no mismatch to report)
- Dimension rendered: `security`
- Dimension reviewed: `security`, as the closing lens on a target whose four configured dimensions are already complete. Strategy §12 named cross-reference closure for iterations 9-10, while the dispatch header renders `security`; precedence follows the header here because no coverage can be lost in either direction — all four dimensions are recorded complete and both named the same closure work. Same mismatch pattern as iterations 3, 5 and 6, resolved per-iteration as those were.
- Structural investigative prompt: none this iteration. No `Every N iterations` cadence line appeared in the dispatch, and iteration 10 is not a multiple of 5.
- Review target: `.skilled/commands/doctor/scripts/overlay-engine.cjs` (9,487 lines)
- Review scope files: the engine plus `.skilled/commands/doctor/scripts/tests/overlay-engine-fixtures.cjs`

## Files Reviewed

- `.skilled/commands/doctor/scripts/overlay-engine.cjs:6170-6195` — the capture state write, re-read against current content
- `.skilled/commands/doctor/scripts/overlay-engine.cjs:4360-4380` — `isCaptureRestricted`, re-read against current content
- `.skilled/commands/doctor/scripts/overlay-engine.cjs:5915-5968` — the apply write path, the regeneration gate and the verification gate
- `.skilled/commands/doctor/scripts/overlay-engine.cjs:4130-4245` — `runCommand`, `verifyGenerated`, `regenerate`, the regeneration and verification section
- `.skilled/commands/doctor/scripts/overlay-engine.cjs:818-862` — `loadManifest`
- `.skilled/commands/doctor/scripts/overlay-engine.cjs:118-132` — the flag table and the adopt extension allowlist
- `.skilled/skills/system-skilled-doctor/references/overlays.md:70-80` — the state-write and `REGEN` invariant, re-read as the `playbook_capability` evidence for both capture rows
- `.skilled/skills/system-skilled-doctor/references/overlays.md:484-494` — the manifest trust-boundary sentence and the state-writer prohibition
- `specs/system-skilled-doctor/009-flat-consumer-layout/004-alignment-remediation/review/deep-review-findings-registry.json` — active-finding continuity
- `.skilled/skills/sk-code/sk-code-review/references/review-core.md` — shared severity and evidence doctrine, loaded before any severity call

## Findings — New

Zero new findings this iteration. No new P0, no new P1, no new P2. The budget went to re-confirming four active P1 rows against current content, to one escalation question the final iteration is the last place to ask, and to one previously unread security direction.

### P0 Findings

None.

### P1 Findings

None new. Four rows remain active and were each re-verified live this iteration; carrying a row forward never downgrades it, so the verdict below stays at the ACTIVE mapping.

The escalation question, asked and declined with evidence. `R6-P1-001` (capture drops `regeneratePending`) has a security consequence sharper than the row records: `apply` computes `isRegenerated = written > 0 || options.isRegenerateForced === true || state.regeneratePending === true` [SOURCE: .skilled/commands/doctor/scripts/overlay-engine.cjs:5920], and the manifest's read-only generator checks run only under that gate — `const generatedProblems = isRegenerated ? verifyGenerated(manifest, root) : [];` [SOURCE: .skilled/commands/doctor/scripts/overlay-engine.cjs:5963]. When the gate is false the whole `verifyGenerated` loop is skipped, and the run returns `EXIT_OK`; when the gate is true and a check fails, the same function returns `EXIT_CONFLICT` [SOURCE: .skilled/commands/doctor/scripts/overlay-engine.cjs:5968]. So a capture that clears the pending flag converts a call that would have blocked into a silent pass. That reach is real but it does not reach P0: the checks the gate skips are the project's own generators, a verify step "only fails when its command can fail" [SOURCE: .skilled/skills/system-skilled-doctor/references/overlays.md:486], and the outcome is unreported stale generated content rather than destructive data loss or an exploitable path. The row keeps `P1`; the consequence is recorded here so a later reader does not need to re-derive it.

### P2 Findings

None new.

## Traceability Checks

`playbook_capability` — `partial`. Re-run against current content, because this is the protocol the two capture rows rest on. The reference still states the invariant the capture path breaks: "`apply` records the state right after it writes the destinations, before any `regenerate` step runs. When a step fails, the state says so, and the next `apply` runs the steps again" [SOURCE: .skilled/skills/system-skilled-doctor/references/overlays.md:75], and still forbids a writer from dropping the item and value records: "A script must not write `sync-state.json`: one that writes it as version 1 drops the records of the items and values the `json-entry` overlays wrote" [SOURCE: .skilled/skills/system-skilled-doctor/references/overlays.md:490]. Both promises remain live against the same literal: the capture still writes exactly `pin`, `files`, `links`, `items`, `sets` [SOURCE: .skilled/commands/doctor/scripts/overlay-engine.cjs:6179-6185], while `loadState` reads `keys` and `regeneratePending` as first-class fields [SOURCE: .skilled/commands/doctor/scripts/overlay-engine.cjs:974] and `writeState` re-emits `regeneratePending` when true [SOURCE: .skilled/commands/doctor/scripts/overlay-engine.cjs:1016]. Status stays `partial`: the drift is confirmed at the code, but the same protocol's other obligations (the secret-file rule and the adopt extension allowlist enumerations recorded in iterations 3, 4 and 6) are unchanged and unremediated, so raising it to `pass` would be false.

`spec_code` — not re-run this iteration. Its iteration-1 row (`copyTreeForStage` link-follow behaviour) is unchanged and was not touched by this iteration's reads; recorded here rather than re-asserted.

`checklist_evidence` — not re-run this iteration. Iteration 9's correction stands and was not disturbed: `check-comment-hygiene.sh` declares `#!/usr/bin/env python3` at line 1 and exits 0 on both T011 code files. `R2-P1-001` remains withdrawn.

`skill_agent`, `agent_cross_runtime`, `feature_catalog_code` — not run this iteration; iteration 7's statuses stand.

## Integration Evidence

- Manifest trust boundary, checked as the security surface for this iteration. `loadManifest` reads `overlay-manifest.json` from the overlay folder inside the tree [SOURCE: .skilled/commands/doctor/scripts/overlay-engine.cjs:824] and `overlayRoot` is `path.join(absoluteRoot, ...overlayLabel.split('/'))` [SOURCE: .skilled/commands/doctor/scripts/overlay-engine.cjs:806], so the command source is a project-local authored file, not an upstream artifact. The reference names that boundary to the operator: "Each command runs at the tree root, so review the list rather than copying one from a folder you do not trust" [SOURCE: .skilled/skills/system-skilled-doctor/references/overlays.md:486]. Named surface: `.skilled/skills/system-skilled-doctor/references/overlays.md`.
- Command execution mechanism. `runCommand` destructures `argv` into `bin` and `args` and calls `spawnSync(executable, args, { cwd: root, encoding: 'utf8' })` with no `shell` option, remapping only `node` to `process.execPath` [SOURCE: .skilled/commands/doctor/scripts/overlay-engine.cjs:4157-4161]. Both `regenerate` [SOURCE: .skilled/commands/doctor/scripts/overlay-engine.cjs:4227] and `verifyGenerated` [SOURCE: .skilled/commands/doctor/scripts/overlay-engine.cjs:4170] pass `step.argv` and `check.argv` through that one helper, so no manifest string reaches a shell. Named surface: `node:child_process`'s `spawnSync` via the engine's single `runCommand` helper.

## Edge Cases

1. **The findings registry lags one iteration on a withdrawal.** The registry still carries five P1 rows including `R2-P1-001`, which iteration 9 withdrew as a false positive, while the run's own record holds four. This is not divergence: the registry is reducer-owned and refreshed workflow-side by `runtime/scripts/reduce-state.cjs`, not by this leaf, and writing it here would violate the write scope and the reducer's canonical ownership. Resolution: the delta for this iteration records the four-row active set explicitly, and the discrepancy is named here so the reducer's next pass reconciles against a stated fact rather than a silent gap. Consequence if the reducer never absorbs it: the run's terminal status reads `CONDITIONAL` on five rows where four is correct — a count error, not a verdict error, because either count is above zero.

2. **The dispatch's STATE SUMMARY renders `P1=5` while section 12 of the strategy, written after iteration 9, narrates four.** Same cause as edge case 1: the summary is generated from the registry, the strategy from the run's record. Treated as one edge case, not two independent discrepancies.

3. **A dimension mismatch that could not cost coverage.** The header renders `security` where strategy §12 named cross-reference closure. Iterations 3, 5 and 6 recorded the same mismatch and resolved it per-iteration. Here the two agree on the ground covered — closure verification over already-complete dimensions — and all four dimensions are complete, so neither precedence choice can leave a dimension unreviewed. The header was followed and the choice recorded rather than left implicit.

4. **The verdict mapping.** The dispatch's Iteration Final-Line Contract maps PASS to "no P0 or P1 findings **this iteration**", which would yield PASS here, while the agent contract maps over findings **ACTIVE** at this iteration, which yields CONDITIONAL. Precedence follows iterations 5-9 and the agent contract: carrying a row forward does not downgrade it, so four active P1 rows force `CONDITIONAL`. Recorded because the two wordings genuinely disagree and a reader comparing the dispatch text to this line would otherwise read a defect.

## Confirmed-Clean Surfaces

- `isCaptureRestricted`'s precedence is unchanged and still fails closed on env names before the token test [SOURCE: .skilled/commands/doctor/scripts/overlay-engine.cjs:4371-4375]. The finding against it (`R1-P1-002`) is about over-blocking, not about letting a credential path through, so the clean direction is worth stating as clean.
- The regeneration gate itself is correct in the direction it was written for: a run that wrote nothing, forced nothing and holds no pending flag correctly skips both the steps and the checks, and a run that holds the flag re-enters them [SOURCE: .skilled/commands/doctor/scripts/overlay-engine.cjs:5920]. The defect is upstream of the gate, at the writer that clears the flag by omission.
- `regenerate`'s failure path returns `EXIT_CONFLICT` and prints the three-line remedy before that return [SOURCE: .skilled/commands/doctor/scripts/overlay-engine.cjs:5938-5946], so a step that runs and fails is never silent. Only the skipped-check path is silent, and only when the gate is false.
- `snapshotOutputs` and the `rewrittenBy` trace read every watched path around every step [SOURCE: .skilled/commands/doctor/scripts/overlay-engine.cjs:4209-4218], so the attribution data the apply path relies on is present for every step that actually ran.
- `.skilled/commands/doctor/scripts/tests/overlay-engine-fixtures.cjs` — unchanged by this iteration and not re-read; iteration 4 read it in full and recorded it clean. No claim is made about it beyond that.

## Ruled Out

- **Manifest-supplied `regenerate` / `verifyGenerated` commands as an arbitrary-command-execution finding.** Considered as the one security direction §10 had never entered. Ruled out on two independent grounds, each sufficient: the execution path is shell-free — `spawnSync(executable, args, ...)` with a pre-split argv and no `shell` option, at one helper both callers share [SOURCE: .skilled/commands/doctor/scripts/overlay-engine.cjs:4157-4161] — so no string concatenation reaches an interpreter; and the command source is a project-local authored file whose trust boundary the reference states to the operator [SOURCE: .skilled/skills/system-skilled-doctor/references/overlays.md:486]. Recording a project's own manifest executing the project's own commands as a finding would be reporting the design, not a defect. Moved to strategy §10.
- **Escalating `R6-P1-001` to P0 on the skipped-verification reach.** Declined with the full path read end to end, documented above in the P1 section. The gate bypass is real; the impact ceiling is unreported stale generated content, which is the P1 band's "must-fix gate issue", not the P0 band's destructive data loss.
- **A third dropped state field in the capture literal.** Not re-entered; §10 closure from iteration 6 holds and the literal still carries exactly five fields.
- All other directions in strategy §10 were left closed and were not re-entered: the `--adopt` allowlist asymmetry, `isTokenName` itself, the two write conventions, the layout-link `replaces.path` escape, the lock-file deletion protocol, `pruneEmptyDirs`, the `repin --stage` router omission, the relayout backup skip, the two marked-section data-loss hypotheses, `agent_cross_runtime` drift, and `protectedPathsFor` as a live escape.

## Next Focus

None. This is iteration 10 of 10 and the run stops at the iteration ceiling with the stop policy `fail-closed`, so no further iteration is admitted.

Carry-forward for the synthesis step rather than for a next iteration:

- Dimension: cross-reference closure, handed to terminal synthesis.
- Focus area: the ranked remediation packet iteration 9 wrote, unchanged in shape and rank — `R1-P1-001` (capture drops `keys`, fix at `:6179-6185`), `R6-P1-001` (capture drops `regeneratePending`, same literal, now with the verification-gate consequence documented above), `R2-REFINE-001` (the documented invariant both break, `overlays.md:75` and `:490`), `R1-P1-002` (whole-path token test at `:4374`).
- Rotation status: correctness (1, 5), traceability (2, 7), security (3, 6, 10), maintainability (4, 8). All four complete.
- Blocked carry-forward: none.
- Productive carry-forward: the two rows that share one literal should be fixed together and the fix should be pinned by a state-file assertion, which iteration 9 established does not exist today.
- Recovery note: not applicable; the iteration completed normally.
- Owed by the reducer, not by another iteration: absorb the `R2-P1-001` withdrawal recorded in iteration 9 so the registry's P1 count matches the run's four-row active set (edge case 1).

## Verdict

Four P1 rows remain active, each re-verified against current content this iteration, and no P0 exists. Under the agent contract's ACTIVE mapping the verdict is `CONDITIONAL`.

## Next Dimension

None. All four configured dimensions are complete and the iteration ceiling is reached.

Review verdict: CONDITIONAL
