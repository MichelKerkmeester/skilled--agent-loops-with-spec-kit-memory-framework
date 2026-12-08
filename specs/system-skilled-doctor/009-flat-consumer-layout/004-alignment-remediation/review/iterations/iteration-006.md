# Review Iteration 6

## Dispatcher

- Route: `Resolved route: mode=review target_agent=deep-review`, execution=single_review_iteration, native executor (cli-pi).
- Iteration 6 of 10. Run `2026-12-08T17:29:46.897Z`, session `2026-12-08T17:29:46.897Z`, generation 1, lineageMode `new`.
- Review target: `.skilled/commands/doctor/scripts/overlay-engine.cjs` (files target). Scope file: `.skilled/commands/doctor/scripts/tests/overlay-engine-fixtures.cjs`.
- Declared dimension in the dispatch header: `security`. Declared focus in strategy section 12: cross-reference closure. Both were honoured: see `## Edge Cases` item 1 for which one governed.
- Prior state: 0 P0, 4 P1, 6 P2 open. Dimension coverage 4/4 complete before this iteration.

## Files Reviewed

- `.skilled/commands/doctor/scripts/overlay-engine.cjs` — 988-1018 (`writeStateIfChanged`), 2748-2772 (`planFileOverlay` base-copy branch), 4290-4300 (`exactManifestPaths` tail), 4308-4352 (`protectedPathsFor`), 4341-4344 (`isProtectedReadPath`), 4355-4379 (`isCaptureRestricted`), 5645-5700 (`classifyStatus` REGEN + isInSync), 5900-5928 (`apply` regenerate gate), 6140-6188 (`captureUnderLock`), 8956-8984 (`copyForBackup`), 9225-9265 and 9280-9330 (`relayout` backup, its reporting and its undo line).
- `.skilled/skills/system-skilled-doctor/references/overlays.md` — :63 (`sync-state.json` record contract), :75 (`apply` state write and REGEN), :131 (`REGEN` row), :199 (protectedPaths refusal sentence), :486 (generated surfaces).
- `.skilled/commands/doctor/overlay.md` — :35, :38, :47, :68, :104 (`--capture` router rows).

## Findings — New

### P0 Findings

None.

### P1 Findings

1. **A capture clears the pending-regeneration record, turning a documented `status` failure into a silent pass** — `.skilled/commands/doctor/scripts/overlay-engine.cjs:6179` — Description: `captureUnderLock` rewrites `sync-state.json` through a hand-built literal that copies five fields and no others. `loadState` reads `regeneratePending` at :974, `writeStateIfChanged` writes it only when the caller passes it at :1016, and both readers of the flag live elsewhere: `status` derives the `REGEN` line and its failure from `state.regeneratePending === true` at :5650-:5654, and `apply` decides whether to rerun the regenerate steps from `written > 0 || isRegenerateForced || state.regeneratePending === true` at :5920. A capture passes neither `regeneratePending` nor `keys`, never runs a regenerate step, and returns at :6188. So the single documented repair path — "when a step fails, the state says so, and the next `apply` runs the steps again even when every destination is already in sync… Until then `status` prints a `REGEN` line and fails" [SOURCE: .skilled/skills/system-skilled-doctor/references/overlays.md:75] — is erased by a command the doc presents as ordinary maintenance [SOURCE: .skilled/commands/doctor/overlay.md:68]. After the capture, `status` prints `RESULT: PASSED`, and the next `apply` prints `0 changed` and reruns nothing, which is exactly what the reference says must not happen [SOURCE: .skilled/skills/system-skilled-doctor/references/overlays.md:486]. The generated surfaces stay stale with no line anywhere saying so.
   Finding class: correctness_defect (documented-contract breach, fail-open)
   Scope proof: declared review target; the entry point is the exported `apply --capture` path documented at `.skilled/commands/doctor/overlay.md:68` and reached through `commandCapture` at `.skilled/commands/doctor/scripts/overlay-engine.cjs:6195`. Every claim rests on a line inside that file, plus the two reference lines that state the broken contract.
   Affected surface hints: `captureUnderLock` state literal (:6179-:6185), `writeStateIfChanged` (:988-:1016), `loadState.regeneratePending` (:974), `classifyStatus` REGEN + isInSync (:5650-:5654, :5692), `apply` regenerate gate (:5920-:5926), `references/overlays.md`:75/:131/:486
   Case: an `apply` writes its destinations, records the state, and a `regenerate` step then fails, so `sync-state.json` holds `regeneratePending: true` and `status` prints `REGEN pending: <ids>` and exits non-zero. The operator repairs the destination by hand — the workflow the reference recommends — and runs `node .skilled/commands/doctor/scripts/overlay-engine.cjs apply --capture <path>`. The capture rewrites the state without the flag. The operator runs `status`: it prints `RESULT: PASSED` with no `REGEN` line. The next `apply` prints `0 changed` and runs no regenerate step, so the generated surfaces stay as stale as the failed step left them, permanently and silently.

   Claim adjudication:
   ```json
   {
     "type": "correctness_defect",
     "claim": "captureUnderLock's hand-built state literal omits regeneratePending, so a capture erases the recorded proof that a regenerate step failed, and both consumers of that flag (status's REGEN line and failure, apply's rerun gate) then report a clean tree while the regeneration is still owed",
     "evidenceRefs": [
       ".skilled/commands/doctor/scripts/overlay-engine.cjs:6179",
       ".skilled/commands/doctor/scripts/overlay-engine.cjs:6185",
       ".skilled/commands/doctor/scripts/overlay-engine.cjs:974",
       ".skilled/commands/doctor/scripts/overlay-engine.cjs:1016",
       ".skilled/commands/doctor/scripts/overlay-engine.cjs:5650",
       ".skilled/commands/doctor/scripts/overlay-engine.cjs:5654",
       ".skilled/commands/doctor/scripts/overlay-engine.cjs:5692",
       ".skilled/commands/doctor/scripts/overlay-engine.cjs:5920",
       ".skilled/commands/doctor/scripts/overlay-engine.cjs:5926",
       ".skilled/skills/system-skilled-doctor/references/overlays.md:75",
       ".skilled/skills/system-skilled-doctor/references/overlays.md:131",
       ".skilled/skills/system-skilled-doctor/references/overlays.md:486"
     ],
     "counterevidenceSought": "looked for a second writer or a re-derivation of the flag (only :5924 and :5959 pass it, both in apply); checked whether a capture runs the regenerate steps itself (it returns at :6188 without touching them); checked whether status recomputes pending-ness from the destinations instead of the flag (it does not, and its own comment at :5647-:5649 says the flag is the only sign); checked whether the flag is derivable from anything else in the state (it is not)",
     "alternativeExplanation": "a capture is an implicit acknowledgement that the generated surfaces will be rebuilt by the next run, so clearing the flag is intended — but nothing makes a later `0 changed` apply rebuild them, and the reference states the opposite in two places, so the intended-repair reading cannot hold",
     "finalSeverity": "P1",
     "confidence": 0.86,
     "downgradeTrigger": "evidence that apply re-runs the regenerate steps on a `0 changed` run for another reason (for example `isRegenerateForced` defaulting on), or that capture refuses while `regeneratePending` is true, or that status derives the REGEN line from something other than the state flag"
   }
   - Same-fix note: the defect and `R1-P1-001` are two dropped fields of the same literal at :6179-:6185, so one remediation (`...state` instead of the hand-built list, keeping the intentional overrides `pin` and `files`) repairs both. The consequences differ — `keys` loses drop-restore for `setKeyOnItem` keys, `regeneratePending` loses a failing gate — so they stay two rows in one packet rather than one merged row.

### P2 Findings

None new. Six P2 findings remain active from iterations 1-5.

## Traceability Checks

- `playbook_capability` (overlay, soft): **partial**. Three reference promises were read against their implementations this iteration. (a) The `keys` record contract [SOURCE: .skilled/skills/system-skilled-doctor/references/overlays.md:63] is still broken by the capture literal at :6179-:6185 (`R1-P1-001` re-confirmed, unchanged). (b) The REGEN contract [SOURCE: .skilled/skills/system-skilled-doctor/references/overlays.md:75] and its two supporting places [SOURCE: .skilled/skills/system-skilled-doctor/references/overlays.md:131] [SOURCE: .skilled/skills/system-skilled-doctor/references/overlays.md:486] are broken by the same literal for a second field, recorded as `R6-P1-001` this iteration. (c) The refusal sentence "A `protectedPaths` value that points outside the entry, an absolute path, an empty value or a `.env` name is refused before anything is read" [SOURCE: .skilled/skills/system-skilled-doctor/references/overlays.md:199] is stronger than the check: `protectedPathsFor` tests `path.isAbsolute`, which is platform-dependent, and `path.posix.normalize`, which does not read a backslash as a separator [SOURCE: .skilled/commands/doctor/scripts/overlay-engine.cjs:4319-4322], so the documented refusal does not hold for a Windows-spelled absolute or traversal value. This sharpens `R3-P2-001`'s doc side without changing its severity.
- `spec_code` and `checklist_evidence` were not re-run this iteration and are not recorded as pending; their standing results (iteration 1 `pass`; iterations 2 and 5 `partial`) are unchanged.

## Integration Evidence

- `--capture` as a router row: `.skilled/commands/doctor/overlay.md:68` states what the flag does and names no state write; `:35` and `:47` state its argument rules; `:104` states the plan/confirm flow. None of the four rows mentions `sync-state.json`, so the reference is the only surface describing the write this finding is about. Checked as context for scope, not as a code finding against the router.

## Edge Cases

1. **Dispatch dimension and strategy focus disagreed.** The header said `security`; section 12 said cross-reference closure; the state summary itself reported dimension coverage 4/4. Precedence followed iterations 3 and 5: strategy section 12 governs when a dimension is already complete, and `security` (completed in iteration 3) was re-read here as a lens rather than as a fresh rotation. Consequence if that precedence is wrong: no dimension goes unreviewed, because all four are already complete; the cost would be one iteration spent on closure instead of a fifth pass over a finished dimension.
2. **`R5-P2-001`'s downgrade trigger was tested and did not fire.** The trigger was "if a manifest validator or the reference requires `pinnedSha256` for marked-section entries". `planFileOverlay` takes the unpinned branch unconditionally when the entry carries no `pinnedSha256` [SOURCE: .skilled/commands/doctor/scripts/overlay-engine.cjs:2763], `PINNED_UPSTREAM_SCOPES` is consulted only under an explicit `!entry.pinnedSha256` continue [SOURCE: .skilled/commands/doctor/scripts/overlay-engine.cjs:6524], and the reference treats the hash as optional throughout [SOURCE: .skilled/skills/system-skilled-doctor/references/overlays.md:436]. The field is optional, the finding's reachability stands, and its severity is unchanged at P2. The question iteration 5 could not settle ("no manifest validator to settle whether `pinnedSha256` is optional") is closed.
3. **Sibling-field scope check on the new P1.** `captureUnderLock`'s literal was compared against every field `loadState` reads [SOURCE: .skilled/commands/doctor/scripts/overlay-engine.cjs:974]. Fields it preserves: `pin`, `files`, `links`, `items`, `sets`. Fields it drops: `keys` (`R1-P1-001`) and `regeneratePending` (this iteration). No third field exists, so the literal's defect set is now closed rather than suspected to be larger.
4. **Third independent confirmation of `R2-P1-001` was not attempted.** The hygiene checker was not re-run this iteration (budget went to the state-write seam). The finding keeps iteration 2's and iteration 5's evidence and is unaffected.

## Confirmed-Clean Surfaces

- `copyForBackup`'s skip of protected paths in the relayout/re-pin backup is fully reported: the skip list reaches the backup description at `.skilled/commands/doctor/scripts/overlay-engine.cjs:9282-9284` and a dedicated `undo:` line at `:9326-9327`, so a backup that left credential-named files out says so twice. No silent-gap finding.
- `isCaptureRestricted` fails closed. `EXACT_CAPTURE_SCOPES` is `file` and `marked-section` only [SOURCE: .skilled/commands/doctor/scripts/overlay-engine.cjs:4254], and for every other scope the whole-path `includes('token')` test can over-block but never under-block, because it tests a superset of the basename test that guards reads [SOURCE: .skilled/commands/doctor/scripts/overlay-engine.cjs:4368-4376]. `R1-P1-002` is an availability defect, not a security hole, and was re-confirmed as such.
- `writeStateIfChanged` itself is correct and field-complete: it accepts and sorts `keys` [SOURCE: .skilled/commands/doctor/scripts/overlay-engine.cjs:997-998] and writes every field it is handed [SOURCE: .skilled/commands/doctor/scripts/overlay-engine.cjs:1016]. The defect is at its one incomplete call site, not in the writer.

## Ruled Out

- **A relayout/re-pin backup silently losing credential-named files.** The skip is reported twice, at `.skilled/commands/doctor/scripts/overlay-engine.cjs:9282-9284` and `:9326-9327`, and the files it skips are exactly those the run would refuse to read, so nothing is read that was not allowed to be read.
- **`path.isAbsolute`/`path.posix.normalize` in `protectedPathsFor` as a live escape.** Re-read this iteration and it remains what iteration 3 recorded: `R3-P2-001`, P2, with the promotion trigger unchanged. It is not re-filed as a security finding, because the value only reaches the exact-path token bypass, and no consumer walks that set.
- **`pinnedSha256` being mandatory, which would have downgraded `R5-P2-001`.** Closed against the code, per Edge Case 2.
- **A third dropped state field in the capture literal.** Closed against the full `loadState` field list, per Edge Case 3.

## SCOPE VIOLATIONS

None. No file outside the allowed-write list was created, modified, renamed or deleted this iteration.

## Next Focus

- Dimension: cross-reference closure (all configured dimensions complete; `security` re-read as a lens).
- Focus area: decide whether the four active P1 findings leave the loop as one remediation packet, now that the capture literal's defect set is closed at two fields.
- Reason: this iteration added a second P1 against the same five-line literal, so the packet's highest-value item is a one-line change with two symptom rows; the open question is no longer "what else is wrong on this path" but "is the packet complete enough to hand over".
- Rotation status: correctness (1, 5), traceability (2), security (3, 6 re-confirm), maintainability (4) — complete.
- Blocked carry-forward: none.
- Productive carry-forward: reading a writer's own field gate (`writeStateIfChanged`) beside its call site turned a suspected live escape into a confirmed dropped-flag defect in one comparison, and closing the field set removed the risk of a later duplicate finding.
- Required evidence: current line content for `R1-P1-002`'s guard and `R2-P1-001`'s cited checker line before any convergence recommendation.
- Recovery note: not applicable; the iteration completed normally.

Review verdict: CONDITIONAL
