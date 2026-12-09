# Review Iteration 008

## Dispatcher

- Mode: review
- Iteration: 8 of 10
- Dimension: maintainability (re-entry; all four configured dimensions have been complete since iteration 4)
- Review target: `.skilled/commands/doctor/scripts/overlay-engine.cjs` (9,487 lines)
- Scope file: `.skilled/commands/doctor/scripts/tests/overlay-engine-fixtures.cjs` (not re-read; clean since iteration 4)
- Prior findings: P0=0, P1=5, P2=7
- Focus chosen: maintainability of the strict-write / audit region (sections 17-18 of the engine), plus closure of the blocked carry-forward the strategy has carried across iterations 6 and 7

BINDING: target=.skilled/commands/doctor/scripts/overlay-engine.cjs
BINDING: maxIterations=10
BINDING: convergence=0.1
BINDING: mode=review
BINDING: dimensions=correctness,security,traceability,maintainability
BINDING: specFolder=specs/system-skilled-doctor/009-flat-consumer-layout/004-alignment-remediation

## Files Reviewed

- `.skilled/commands/doctor/scripts/overlay-engine.cjs:6140-6200` -- the capture state literal, read as the required evidence the strategy named (three of the five P1 rows point at it)
- `.skilled/commands/doctor/scripts/overlay-engine.cjs:6305-6346` -- `commandGuard`
- `.skilled/commands/doctor/scripts/overlay-engine.cjs:7852-8010` -- strict-write section contract comment, `writeCheckSettings`, `isVendoredKey`, `strictWriteRefusal`
- `.skilled/commands/doctor/scripts/overlay-engine.cjs:8090-8135` -- `adoptUnderLock` settings and candidate selection
- `.skilled/commands/doctor/scripts/overlay-engine.cjs:8270-8330` -- `stagedUnownedChanges`
- `.skilled/commands/doctor/scripts/overlay-engine.cjs:8400-8426` -- the second blocked carry-forward site (`:8440`)
- `.skilled/commands/doctor/scripts/overlay-engine.cjs:8434-8500` -- `unownedVendoredJudge`, `missingUnownedPaths`, `missingPathsNote`, `auditVendoredTree`
- `.skilled/commands/doctor/scripts/overlay-engine.cjs:8791-8820` -- `commandPreCommit`
- `.skilled/commands/doctor/scripts/overlay-engine.cjs:8970-8990` -- the first blocked carry-forward site (`:8978`), inside `copyForBackup`
- `.skilled/commands/doctor/scripts/overlay-engine.cjs:4255-4275` -- `isEnvName` and `isTokenName`

## Findings - New

### P0 Findings

None.

### P1 Findings

None.

### P2 Findings

1. **The doc contract for `auditVendoredTree` is stranded above `unownedVendoredJudge`, so the one function that advertises `isAvailable` is documented and the helper is documented twice** -- `.skilled/commands/doctor/scripts/overlay-engine.cjs:8416-8426` -- Two JSDoc blocks sit back to back at `:8416-8426` and `:8427-8433` above a single declaration. The first describes a function returning `{isAvailable, findings}` "sorted by path"; the function it actually sits above, `unownedVendoredJudge`, returns `{settings, isJudged}`. The only function in the file that returns the advertised shape is `auditVendoredTree` at `:8478`, which now carries no comment at all. The advertised contract is also load-bearing: `isAvailable: false` is what makes `status` print `AUDIT    skipped: no upstream checkout at the pin` [SOURCE: .skilled/commands/doctor/scripts/overlay-engine.cjs:5732], and that rule is now documented nowhere near the code that decides it.
Case: A maintainer opens `unownedVendoredJudge` to change the predicate that decides which unowned vendored paths `status --audit` judges. The first comment block tells them the function returns `{isAvailable, findings}` and has nothing to say about a predicate; they have to read past it to the second block, then find the real contract 50 lines below in a function that has no comment. Changing the predicate without knowing that `{a `audit` call reports itself skipped when the pin names no usable checkout`} is what `isAvailable` encodes is exactly how the audit's skip path gets broken unnoticed.
Finding class: documentation_quality
Scope proof: Both comment blocks and the undocumented function are inside the declared review target (`overlay-engine.cjs`); the only cross-file reference is the `status --audit` wording inside the target's own `missingPathsNote` at `:8475`.
Affected surface hints: overlay-engine.cjs:8416-8426, overview-engine.cjs:8478-8537 (`auditVendoredTree` return sites at 8481, 8486, 8537), overlay-engine.cjs:5732 (`status` consumer), overlay-engine.cjs:8475 (`status --audit` cross-reference in the missing-paths note).

2. **`pre-commit` prints `apply --adopt` as the remedy for a staged change to an env-named vendored path, and `adopt` refuses exactly that name class** -- `.skilled/commands/doctor/scripts/overlay-engine.cjs:8323-8324` -- The staged-change filter exempts a key only when it is managed or generated; it does not exempt the env-name class. So an env-named vendored key with a staged edit reaches `commandPreCommit`'s refusal loop and is handed the printed remedy `apply --adopt <key>` at `:8813`. `adoptUnderLock` then walks the same name through `isRefusedAdoptName`, which returns true for `isEnvName` [SOURCE: .skilled/commands/doctor/scripts/overlay-engine.cjs:8056-8058], and refuses the whole adopt at `:8179-8182` with `<name> is a protected path and cannot be an overlay`. The sibling consumer of the same predicate, the audit judge, does exempt the class [SOURCE: .skilled/commands/doctor/scripts/overlay-engine.cjs:8439-8440], so the two readers of "an unowned vendored path" disagree on this key set and the refusal message inherits the disagreement.
Case: With `"strictWrites": true` and a pin that ships a conventional template name the guard refuses -- `.env.sample`, `.env.template` or `.envrc`, all of which satisfy "basename starts with `.env`" while `isEnvName`'s only exemption is the literal `.env.example` [SOURCE: .skilled/commands/doctor/scripts/overlay-engine.cjs:4264-4269] -- a staged edit to that path is refused by `pre-commit`, which instructs the operator to run `apply --adopt` on it. Running the printed command exits 2 with `refuse: ... is a protected path and cannot be an overlay`, so the one remedy the engine names for the refusal is a command the engine guarantees to reject; only the alternative `git restore --staged` on the following line works.
Finding class: policy_drift
Scope proof: The filter, the printed remedy, the adopt refusal and the diverging audit judge are all inside the declared review target; no finding is raised against the router or the reference, and this row does not restate `R4-P2-001`'s five-site spread claim.
Affected surface hints: overlay-engine.cjs:8323-8324 (filter), :8813 (remedy line), :8056-8058 and :8179-8182 (adopt refusal), :4264-4269 (name predicate), :8439-8440 (audit judge that does exempt), docs side of the same refusal not in scope this iteration: `references/overlays.md:346`, `:366`.

## Traceability Checks

No protocol was run this iteration. The dimension was maintainability and every read stayed inside the declared code target, so no `spec_code`, `checklist_evidence`, `skill_agent`, `agent_cross_runtime`, `feature_catalog_code` or `playbook_capability` evidence was gathered. Iteration 7 resolved all six (two `pass`, three `partial`, one `notApplicable`) and none of this iteration's evidence raises or lowers one of them. Recorded as an empty `results` list rather than as `pending`, per the dispatch instruction not to record protocols that were not run.

## Integration Evidence

Two engine entry points whose behaviour this iteration reviewed, both verified by direct read rather than referenced:

- `--guard` reaches `commandGuard` [SOURCE: .skilled/commands/doctor/scripts/overlay-engine.cjs:9430] and `:9387` builds the guard option; the refusal path it consults is `strictWriteRefusal` at `:6339`. That gate does not exempt env-named keys, matching `pre-commit` and diverging from the audit judge.
- `pre-commit` reaches `commandPreCommit` [SOURCE: .skilled/commands/doctor/scripts/overlay-engine.cjs:9433], whose refusal loop emits the dead-end remedy in finding 2.

Blocked carry-forward cleared: the strategy has carried "the `--guard` implementations at `:8440` and `:8978` remain unread across two iterations" since iteration 6. Both are now read, and neither is a guard caller. `:8440` is the `!isEnvName(key)` member of `unownedVendoredJudge`'s predicate, and `:8978` is `copyForBackup`'s `isProtectedReadPath` skip. The naming in the carry-forward was itself imprecise, and that imprecision is what made the read look owed.

## Edge Cases

1. **Required evidence confirmed unchanged.** The capture state literal at `:6179-6185` still passes exactly five fields (`pin`, `files`, `links`, `items`, `sets`), so `R1-P1-001` (`keys`) and `R6-P1-001` (`regeneratePending`) remain live against current content. No new read was spent on `writeStateIfChanged`'s field list; iteration 6 enumerated it against `loadState` and closed the "third dropped field" question.
2. **`R4-P2-001` boundary.** Finding 2 sits next to the already-filed five-site secret-name spread. It is filed separately because the claim is different: `R4-P2-001` says one rule is re-derived at five sites and its allowlist is undocumented, while finding 2 says two consumers of that rule disagree over the same key set and the disagreement surfaces as a remedy the engine then refuses. Neither row's evidence proves the other.
3. **Doc-contract count claim, checked rather than asserted.** The strict-write section comment says "the same test runs three times: at the edit (`--guard`), at the commit (`pre-commit`) and when a path is brought under an overlay (`apply --adopt`)" [SOURCE: .skilled/commands/doctor/scripts/overlay-engine.cjs:7861-7862], while `writeCheckSettings` has four call sites (`:7992`, `:8108`, `:8292`, `:8435`). The fourth is `unownedVendoredJudge`, which is a read-only drift audit and not a write check, so the comment's three is correct and no finding was raised. Recorded rather than dropped because the arithmetic did not support a finding and a later iteration should not re-derive it.
4. **Iteration-verdict mapping disagreement.** The dispatch's mapping reads "PASS if no P0 or P1 findings this iteration"; the agent contract's mapping runs over findings ACTIVE at the iteration. Five P1 findings are active and unresolved (`R1-P1-001`, `R1-P1-002`, `R2-P1-001`, `R2-REFINE-001`, `R6-P1-001`), so the contract's ACTIVE reading is followed and the verdict line reads CONDITIONAL, matching iterations 5-7. The dispatch's narrower wording would have produced PASS here; the release decision is recomputed from the findings registry either way.
5. **Untrusted-content guard.** No directive-like text was found in either reviewed file. The engine's own comments state contracts; none instructs a reviewing agent.
6. **Line-number integrity.** Every line cited in this iteration was read in this iteration's own output, except `:5732` (the `status` consumer), `:8475`, `:9387` and `:9430-9433`, which were returned by the same greps that produced the cited lines and were quoted from those results.

## Confirmed-Clean Surfaces

- `unownedVendoredJudge`'s predicate itself is correct for its purpose: it reuses `writeCheckSettings` and `managedPathTest` rather than re-deriving the vendored-root or generated-glob rules, and its `isEnvName` exemption is the right call for a reader that may want to stat but not read.
- `strictWriteRefusal`'s ordering is deliberate and holds: it returns early for a non-strict manifest, for a path outside the root, for a non-vendored key, for a directory, for a generated key and for a git-ignored path before it consults the managed test, and the managed branch's comment at `:8000-8004` explains the remaining case accurately.
- `stagedUnownedChanges` compares the staged blob to upstream's and drops a staged copy identical to upstream [SOURCE: .skilled/commands/doctor/scripts/overlay-engine.cjs:8329-8330], so a re-staged upstream file is not reported as drift.
- `missingPathsNote` truncates at five with an "and N more" tail (`:8468-8476`), so a badly drifted tree cannot flood the status output.
- `adoptUnderLock`'s name refusal fires before any manifest write or copy, and it refuses the whole adopt rather than skipping the offending file [SOURCE: .skilled/commands/doctor/scripts/overlay-engine.cjs:8179-8187], which is what keeps finding 2 a dead-end remedy rather than a silent partial adopt.

## Ruled Out

- **A fourth write-check entry point contradicting the section comment's "three times"**: the fourth `writeCheckSettings` site is the read-only drift audit, not a write check. Edge case 3.
- **`isIgnoredByGit` missing from the pre-commit filter as a live gap**: a path git ignores cannot be staged without `-f`, and the `--guard` gate that does check it is the gate a plain `git add` never passes through. No case could be named in budget, so nothing was filed.
- **The orphaned doc block being a second, hidden contract for `unownedVendoredJudge`**: the advertised return shape matches `auditVendoredTree`'s three return sites exactly and matches nothing `unownedVendoredJudge` returns.
- **Directions already listed in strategy section 10 were not re-entered**: the `--adopt` allowlist asymmetry, `isTokenName` itself, the two write conventions, the layout-link `replaces.path` escape, the lock-file deletion protocol, `pruneEmptyDirs`, the `repin --stage` router omission and the relayout backup skip all stayed closed.

## SCOPE VIOLATIONS

None. No path outside the allowed-write list was created, modified, renamed or deleted. No fix was implemented for either finding; both are report-only.

## Next Focus

- Dimension: cross-reference closure (all four configured dimensions complete; all six traceability protocols resolved in iteration 7)
- Focus area: name the remediation packet for the five active P1 rows and now nine P2 rows, and state what evidence each row still owes. `R1-P1-001` and `R6-P1-001` share one fix at `:6179-6185`; `R8-P2-001` and `R8-P2-002` are both one-line edits in the same region.
- Reason: two iterations remain (9 and 10). With the last blocked carry-forward cleared, nothing in the run is waiting on an unread file, so the only defensible use of the remaining budget is packet shape and rank, not further discovery.
- Rotation status: correctness (1, 5), traceability (2, 7), security (3, 6), maintainability (4, 8). All complete; iteration 8 re-entered maintainability on a region iteration 4 did not cover.
- Blocked carry-forward: none. The `:8440` / `:8978` carry-forward is cleared (see Integration Evidence).
- Productive carry-forward: reading a suspected call site before naming it in a carry-forward. Both "guard" sites turned out not to be guard callers, and reading them was what made finding 2 visible — the audit judge at `:8440` is the third consumer that disagrees. A carry-forward that names a line without naming what it does can hide a divergence for two iterations.
- Required evidence for iteration 9: current line content for the five P1 rows before the packet is written, and a decision on whether `R2-P1-001` (the checklist's own verify command failing to parse) is an engine-adjacent fix or a packet-documentation fix.
- Recovery note: not applicable; the iteration completed normally.

Review verdict: CONDITIONAL
