# Review Iteration 004

- Run: `2026-12-08T17:29:46.897Z`
- Lineage: generation 1, mode `new`
- Dimension: **maintainability**
- Target: `.skilled/commands/doctor/scripts/overlay-engine.cjs` (files target)
- Scope files: the engine, `.skilled/commands/doctor/scripts/tests/overlay-engine-fixtures.cjs`

## Dispatcher

Iteration 4 of 10. The dispatch header rendered `Dimension: maintainability`, which matches strategy §12 (`Next Focus`) for the first time in this run; iterations 2 and 3 each carried a header/strategy dimension mismatch that had to be adjudicated. Focus was taken from strategy §12 and is the last unreviewed dimension.

Focus area as specified by §12: read the three secret-name guard implementations as one set, and judge whether a shared predicate is the correct fix or whether the three acceptance criteria are genuinely different.

## Files Reviewed

- `.skilled/commands/doctor/scripts/overlay-engine.cjs:100-160` — the constant block, including the adopt extension allowlist at 126.
- `.skilled/commands/doctor/scripts/overlay-engine.cjs:4254-4420` — `isEnvName` (4266), `isTokenName` (4271), the `protectedPaths` validator's env refusal (4325), `isProtectedReadPath` (4340), `isListedProtectedPath` (4352), `isCaptureRestricted` (4368), `protectedPathProblem` (4383).
- `.skilled/commands/doctor/scripts/overlay-engine.cjs:8040-8075` — `adoptOverlap`, `isRefusedAdoptName` (8056).
- `.skilled/commands/doctor/scripts/overlay-engine.cjs:8170-8200` — the adopt call site that runs the refusal over every path in the adopted set (8180).
- `.skilled/commands/doctor/scripts/overlay-engine.cjs:9454-9487` — the export surface.
- `.skilled/commands/doctor/scripts/tests/overlay-engine-fixtures.cjs:1-60, 190-224` — the in-scope fixture helper, first and last section.
- `.skilled/commands/doctor/scripts/tests/overlay-engine-sync.test.cjs:548-600` — the only table that asserts the read-side guards together.
- `.skilled/commands/doctor/scripts/tests/overlay-engine-strict-writes.test.cjs:317, 331` — the only token-named adopt test.
- `.skilled/skills/system-skilled-doctor/references/overlays.md:178-205` — the Secret Files section.
- `.skilled/commands/doctor/overlay.md:55-80` — the argument table for `--capture` and `--adopt`.

## Findings — New

### P0 Findings

None.

### P1 Findings

None raised this iteration. Four P1 findings stay active from iterations 1-2 (`R1-P1-001`, `R1-P1-002`, `R2-P1-001`, `R2-REFINE-001`); none is re-raised here.

### P2 Findings

1. **One secret-name rule is re-derived in five places, and the third acceptance criterion is neither exported nor pinned by the shared guard table** -- `.skilled/commands/doctor/scripts/overlay-engine.cjs:4340` -- The documented rule is single (`overlays.md:185`: a file whose name contains `token` is read only when the manifest names its exact path) and names two shapes (`overlays.md:187`, `:188`). The engine decides what "named exactly" means at five separate sites: the `protectedPaths` validator's env refusal [SOURCE: .skilled/commands/doctor/scripts/overlay-engine.cjs:4325]; `isProtectedReadPath`, which consults an exact absolute-path set [SOURCE: .skilled/commands/doctor/scripts/overlay-engine.cjs:4340]; `isListedProtectedPath`, which re-derives entry-relative membership for capture records [SOURCE: .skilled/commands/doctor/scripts/overlay-engine.cjs:4352]; `isCaptureRestricted`, which substitutes an `isExactRecord` boolean for that set and widens the name test to a case-folded substring over the whole path [SOURCE: .skilled/commands/doctor/scripts/overlay-engine.cjs:4368]; and `isRefusedAdoptName`, which substitutes a seven-extension allowlist [SOURCE: .skilled/commands/doctor/scripts/overlay-engine.cjs:8056]. The third criterion's data — `.md`, `.css`, `.ts`, `.js`, `.cjs`, `.mjs`, `.svelte` [SOURCE: .skilled/commands/doctor/scripts/overlay-engine.cjs:126] — appears in no reference and in no test. Only two of the five sites are asserted together, by one table [SOURCE: .skilled/commands/doctor/scripts/tests/overlay-engine-sync.test.cjs:564]; `isRefusedAdoptName` is absent from the export list, so that table cannot reach it [SOURCE: .skilled/commands/doctor/scripts/overlay-engine.cjs:9469]. The maintainability cost is not duplication on its own: it is that a rule change has five edit sites, one silent drift already shipped (the whole-path substring that `R1-P1-002` reports as a correctness bug), and the only criterion with no test is the one whose data nothing documents.
   Finding class: class-of-bug
   Scope proof: the five definitions and the validator are all inside the declared target file; the pinning table and the export list are read as consumers of the same rule; no claim here depends on a path outside the engine, the fixtures file, the sync table or the two doc surfaces.
   Affected surface hints: `isProtectedReadPath`, `isCaptureRestricted`, `isRefusedAdoptName`, `isListedProtectedPath`, `protectedPathsFor`, `TOKEN_NAME_ADOPT_EXTENSIONS`, the export list, the sync guard table.
   Case: a maintainer adds `.tsx` to the adopt allowlist at `:126` so React component overlays can be adopted. Nothing fails and nothing warns: the read-side guards still refuse the same `token`-named `.tsx` file, the shared table never sees the constant, and the two doc surfaces still describe a two-shape rule. The first signal is a user report that adopt accepted a file the overlay cannot read.
   ```json
   {"type":"maintainability","claim":"the secret-name rule is re-derived at five engine sites with three different acceptance criteria, and the criterion backed by undocumented policy data (the adopt extension allowlist) is unexported and unpinned by the shared guard table","evidenceRefs":[".skilled/commands/doctor/scripts/overlay-engine.cjs:126",".skilled/commands/doctor/scripts/overlay-engine.cjs:4325",".skilled/commands/doctor/scripts/overlay-engine.cjs:4340",".skilled/commands/doctor/scripts/overlay-engine.cjs:4352",".skilled/commands/doctor/scripts/overlay-engine.cjs:4368",".skilled/commands/doctor/scripts/overlay-engine.cjs:8056",".skilled/commands/doctor/scripts/overlay-engine.cjs:9469",".skilled/commands/doctor/scripts/tests/overlay-engine-sync.test.cjs:564",".skilled/skills/system-skilled-doctor/references/overlays.md:185",".skilled/commands/doctor/overlay.md:68"],"counterevidenceSought":"read the export list for a third guard export, grepped the whole test tree for the allowlist constant, read the one token-named adopt test to see which branch it exercises, and read both doc surfaces for an enumeration of the allowlist","alternativeExplanation":"the five sites are genuinely different policies rather than one rule implemented five ways, so co-locating them would couple unrelated decisions","finalSeverity":"P2","confidence":0.86,"downgradeTrigger":"evidence that the adopt allowlist is generated from or asserted against a shared policy table elsewhere, or a doc surface that enumerates it"}
   ```

## Traceability Checks

| Protocol | Status | Evidence | Summary |
|---|---|---|---|
| `playbook_capability` | partial | `references/overlays.md:185`, `:187`, `:188`; `overlay.md:68`, `:69`; `overlay-engine.cjs:126`, `:8056`; `overlay-engine-sync.test.cjs:564` | The reference states one rule and two naming shapes; the engine implements three criteria and a fourth membership helper, and the third criterion's allowlist is documented in neither surface. The `--capture` and `--adopt` rows document the flags without stating that either can refuse a protected name. |

Core protocols (`spec_code`, `checklist_evidence`) were not re-run this iteration; their last recorded results stand at `pass` (iteration 1) and `partial` (iteration 2).

## Integration Evidence

Exact surfaces checked, all named by path:

- `.skilled/skills/system-skilled-doctor/references/overlays.md:185-190` — the rule and its two naming shapes.
- `.skilled/commands/doctor/overlay.md:68-69` — the `--capture` and `--adopt` rows; neither names a refusal condition.
- `.skilled/commands/doctor/scripts/tests/overlay-engine-sync.test.cjs:564-587` — the guard table; covers `isProtectedReadPath` and `isCaptureRestricted` only.
- `.skilled/commands/doctor/scripts/tests/overlay-engine-strict-writes.test.cjs:317-331` — the only token-named adopt test; its `protectedPaths` member `design-tokens.md` is an admitted extension, so it exercises the allowlist's accepting branch.
- `.skilled/commands/doctor/scripts/overlay-engine.cjs:9454-9487` — the export list; `isCaptureRestricted` and `isProtectedReadPath` are exported, `isRefusedAdoptName` is not.

No command, YAML workflow, skill or runtime mirror was treated as covered without being read. No repo-wide suite was run this iteration, so no test result is claimed.

## Edge Cases

1. **Untested-branch scope.** Grep found no test reference to `TOKEN_NAME_ADOPT_EXTENSIONS`, and the only token-named adopt test uses `.md`. That proves no test names the allowlist; it does not prove no end-to-end adopt test reaches the refusal branch through a non-`.md` token name. The finding claims the narrower, verified statement.
2. **Drift versus design.** Whether `isCaptureRestricted`'s whole-path substring is a separate criterion or a drifted copy of `isTokenName` cannot be settled from the code alone; the reference describes a file *name*, and the function tests a path. `R1-P1-002` already carries the correctness consequence, so this iteration records the structural shape only and does not re-litigate the severity.
3. **Fixtures file returned nothing.** The in-scope fixture helper was read for maintainability (not only correctness as in iteration 1) and produced no candidate. Recorded below as a confirmed-clean surface rather than as an unreviewed gap.
4. **Dimension exhaustion.** All four configured dimensions are now covered, so the next iteration falls to the cross-reference fallback named in the agent contract. This is recorded in `## Next Focus` rather than left implicit.

## Confirmed-Clean Surfaces

- `.skilled/commands/doctor/scripts/tests/overlay-engine-fixtures.cjs` (224 lines): one engine-path resolution point with an env override (23-27), one workspace builder, one manifest writer, one runner. No policy constant duplicated from the engine, no dead export, and the export list at 209-220 matches every helper the suites use.
- `isEnvName` / `isTokenName` [SOURCE: .skilled/commands/doctor/scripts/overlay-engine.cjs:4266] [SOURCE: .skilled/commands/doctor/scripts/overlay-engine.cjs:4271]: one definition each, consumed by every site in the family; the drift in finding 1 is in the *acceptance criteria*, not in these predicates.

## Ruled Out

- **A second write convention as a maintainability finding.** `writeFileAtomic` versus `fs.writeFileSync`/`writeFile` was investigated and ruled out as a finding in iteration 3 (strategy §10). Not re-entered; the exhaustion list binds this iteration.
- **Helper duplication between the fixtures file and the engine** (`sha256`, `writeFile`): the fixtures copy is deliberate isolation for a test harness and carries no policy content, so it names no real change cost.
- **`isTokenName` itself as the drift site.** The doc's "name contains `token`" and the predicate's basename substring test agree; the widenings live in the callers.

## SCOPE VIOLATIONS

None. No reviewed file was modified. Every write in this iteration landed in the review packet: this narrative, the strategy file, the per-iteration delta, and the append gateway's own run-directory writes.

## Next Focus

- Dimension: none remaining — cross-reference analysis fallback.
- Focus area: re-check the four active P1 findings against current file content (`R1-P1-001` at the state write, `R1-P1-002` at the capture guard, `R2-P1-001` at the checklist evidence, `R2-REFINE-001` at the reference invariant) and confirm whether the five-site rule spread in this iteration's finding changes any of their reach or fix shape.
- Reason: all four configured dimensions are covered, and the agent contract directs a cross-reference fallback when no dimension remains. The active P1 set has not been re-read since iteration 2 and is what holds the verdict at CONDITIONAL.
- Rotation status: correctness (1), traceability (2), security (3), maintainability (4) — complete.
- Blocked carry-forward: none.
- Productive carry-forward: reading a guard family as one set (iterations 1, 3, 4) and grepping the test tree for the constant behind a rule (this iteration) both settle structure cheaply.
- Required evidence: current line content for each active P1's anchor, plus the export list and the strategy §10 exhaustion list before re-entering any direction.
- Recovery note: not applicable; this iteration completed normally.

Review verdict: CONDITIONAL
