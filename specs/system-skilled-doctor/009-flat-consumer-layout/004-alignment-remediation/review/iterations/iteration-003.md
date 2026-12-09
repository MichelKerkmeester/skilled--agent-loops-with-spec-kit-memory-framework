# Deep Review — Iteration 003

## Dispatcher

- Mode: `review`
- Target agent: `@deep-review` (single iteration, LEAF)
- Run: `2026-12-08T17:29:46.897Z`
- Target: `.skilled/commands/doctor/scripts/overlay-engine.cjs`
- Scope files: `.skilled/commands/doctor/scripts/overlay-engine.cjs`, `.skilled/commands/doctor/scripts/tests/overlay-engine-fixtures.cjs`
- Phase: 3 of 10

## Dimension

**security** — the trust boundaries of the capture path, per the strategy's `## 12. NEXT FOCUS`: `isCaptureRestricted` and `protectedPathsFor` as one guard family, and whether a captured live file can carry a credential into the overlay source through a route the read-side guard would refuse.

**Dispatch metadata mismatch (edge case).** The rendered dispatch header names `Dimension: traceability`, while `deep-review-strategy.md` section 12 names `security`. `traceability` was already completed in iteration 2 (`deep-review-state.jsonl`, iteration 2 `dimensions:["traceability"]`, and strategy section 6). This iteration follows the strategy, matching the precedence iteration 2 recorded for the same class of mismatch. Resulting coverage order: correctness, traceability, security, maintainability.

## Files Reviewed

- `.skilled/commands/doctor/scripts/overlay-engine.cjs:118-135` — `TOKEN_NAME_ADOPT_EXTENSIONS` and its stated intent
- `.skilled/commands/doctor/scripts/overlay-engine.cjs:260-313` — `pathExists`, `isFile`, `isDirectory`, `isWithin`
- `.skilled/commands/doctor/scripts/overlay-engine.cjs:337-410` — `resolveRemoveRootPath`, `collectRemovalPaths`
- `.skilled/commands/doctor/scripts/overlay-engine.cjs:412-440` — `writeFile`, `writeFileAtomic`
- `.skilled/commands/doctor/scripts/overlay-engine.cjs:620-646` — `canonicalPath`, `canonicalPathWithoutLeaf`
- `.skilled/commands/doctor/scripts/overlay-engine.cjs:2579-2612` — `linkLeavingTree`
- `.skilled/commands/doctor/scripts/overlay-engine.cjs:2679-2703` — `planLeavingTree`, `linkLeavingTreeProblem`
- `.skilled/commands/doctor/scripts/overlay-engine.cjs:3435-3441` — plan-time link-escape problem push
- `.skilled/commands/doctor/scripts/overlay-engine.cjs:3998-4041` — `judgeWritesThroughPendingLinks`
- `.skilled/commands/doctor/scripts/overlay-engine.cjs:4254-4406` — `EXACT_CAPTURE_SCOPES`, `isEnvName`, `isTokenName`, `exactManifestPaths`, `protectedPathsFor`, `isProtectedReadPath`, `isListedProtectedPath`, `isCaptureRestricted`, `protectedPathProblem`
- `.skilled/commands/doctor/scripts/overlay-engine.cjs:4744-4797` — `assertSafeToPlan`
- `.skilled/commands/doctor/scripts/overlay-engine.cjs:5992-6052` — `captureCandidates`, `captureRecordForPath`
- `.skilled/commands/doctor/scripts/overlay-engine.cjs:6090-6200` — `captureUnderLock`, `commandCapture`
- `.skilled/commands/doctor/scripts/overlay-engine.cjs:8040-8238` — `adoptOverlap`, `isRefusedAdoptName`, `adoptUnderLock`
- `.skilled/commands/doctor/scripts/tests/overlay-engine-fixtures.cjs:1-90` — workspace builder contract
- `.skilled/commands/doctor/scripts/tests/overlay-engine-sync.test.cjs:395-417` — existing capture-refusal coverage
- `.skilled/commands/doctor/scripts/tests/overlay-engine-fixes.test.cjs:534-592` — existing `protectedPaths` coverage
- `.skilled/skills/system-skilled-doctor/references/overlays.md:183-202` — the documented secret-file rule
- `.skilled/commands/doctor/overlay.md:68, 104` — the documented `--capture` contract

## Findings — New

### P0 Findings

None.

### P1 Findings

None new this iteration. Three P1 findings remain active from prior iterations: R1-P1-001, R1-P1-002, R2-P1-001.

### P2 Findings

1. **`protectedPaths` validation accepts a backslash path and a null byte that its sibling relative-path validator refuses** -- .skilled/commands/doctor/scripts/overlay-engine.cjs:4319 -- `protectedPathsFor` decides "inside the entry" with `path.posix.normalize` plus `path.isAbsolute`, so a value such as `..\..\secrets\github-token.txt` is not normalised at all on POSIX (`posix.normalize` does not read `\` as a separator), `path.isAbsolute` reports it relative, and none of the three dot-segment tests fire. The value is accepted and returned. `exactManifestPaths` then resolves it into the exact-path set that `isProtectedReadPath` consults to bypass the token guard, so the set gains a token path outside the overlay root. The same function accepts a null byte. The sibling validator for the same "is this a safe relative path" question, `resolveRemoveRootPath` at `.skilled/commands/doctor/scripts/overlay-engine.cjs:341` and `:342`, rejects both explicitly, as does `isUnderRootSkilled`'s caller set. Two validators, one rule, two answers.
   Finding class: class-of-bug
   Scope proof: one concept ("a manifest-supplied relative path that must stay inside its root") has two validators in one file — `resolveRemoveRootPath` (.skilled/commands/doctor/scripts/overlay-engine.cjs:337) rejects null bytes and win32 absolutes; `protectedPathsFor` (.skilled/commands/doctor/scripts/overlay-engine.cjs:4308) rejects neither and additionally misses backslash traversal. `protectedPaths` is the only documented escape hatch for the token guard, so this list, not a generic path field, is the one whose validation is security-adjacent.
   Affected surface hints: `protectedPathsFor`, `exactManifestPaths`, `isProtectedReadPath`, `isListedProtectedPath`, `resolveRemoveRootPath`
   Case: a manifest on a Windows host lists `protectedPaths: ["..\\..\\secrets\\github-token.txt"]`. `protectedPathsFor` accepts it; `exactManifestPaths` resolves it outside the overlay folder and adds it to the exact set that `isProtectedReadPath` uses to permit token-named reads.
   Evidence: [SOURCE: .skilled/commands/doctor/scripts/overlay-engine.cjs:4319] computes `isInside` from the posix-normalised value; [SOURCE: .skilled/commands/doctor/scripts/overlay-engine.cjs:4292] resolves each accepted value into the exact set; [SOURCE: .skilled/commands/doctor/scripts/overlay-engine.cjs:4342] lets any exact-set path past the token guard; [SOURCE: .skilled/commands/doctor/scripts/overlay-engine.cjs:341] and [SOURCE: .skilled/commands/doctor/scripts/overlay-engine.cjs:342] show the sibling validator rejecting a null byte and a win32 absolute.
   Reach, stated honestly: the *parsing* gap is proven; the *security consequence* is not, because the read walk that consults the exact set is confined to `path.resolve(ctx.overlayRoot, entry.source)` (.skilled/commands/doctor/scripts/overlay-engine.cjs:4788), so it never visits the injected outside path and the bypass entry is currently inert. The finding is therefore hardening — `P2`, not `P1` — with `downgradeTrigger` and promotion trigger both recorded below.
   Claim adjudication: `{"type":"hardening","claim":"protectedPathsFor accepts a backslash-traversal value and a null byte that resolveRemoveRootPath refuses, admitting an out-of-root token path into the exact-set token bypass","evidenceRefs":["overlay-engine.cjs:4319","overlay-engine.cjs:4292","overlay-engine.cjs:4342","overlay-engine.cjs:341","overlay-engine.cjs:342","overlay-engine.cjs:4788"],"counterevidenceSought":"checked whether path.resolve is ever applied to the accepted value outside the overlay root, whether any consumer walks the exact set, and whether a later validator re-checks protectedPaths","alternativeExplanation":"the walk confinement makes the gap unreachable, so the acceptance is inert and the code is consistency-hardening rather than a live escape","finalSeverity":"P2","confidence":0.82,"downgradeTrigger":"a later validator that re-checks protectedPaths values against the overlay root, or evidence that path.resolve is never reached for these values","promotionTrigger":"a consumer that reads or unlinks a path taken from the exact set, which would make the bypass live"}`

### Refinements (carried findings, not new)

- **R1-P1-002** (capture token guard matches ancestor path segments) — this iteration compared all three implementations of the one documented rule and now settles the shape of the drift. The read guard keys on the **basename** (`isTokenName`, .skilled/commands/doctor/scripts/overlay-engine.cjs:4272), the adopt guard keys on the **basename plus an extension allowlist** (`isRefusedAdoptName`, .skilled/commands/doctor/scripts/overlay-engine.cjs:8058), and the capture guard keys on the **whole path string** (`value.toLowerCase().includes('token')`, .skilled/commands/doctor/scripts/overlay-engine.cjs:4374). One rule, three acceptance criteria; capture is the outlier. This raises confidence in R1-P1-002 from 0.7 to 0.85 and sharpens its scope proof: the defect is not that capture is stricter, but that capture is the only sibling that tests a whole path where the concept it enforces is a file name.

## Traceability Checks

| Protocol | Level | Status | Evidence |
|---|---|---|---|
| `playbook_capability` | overlay | partial | The reference states one rule — a token-named file "is read only when the manifest names its exact path" (.skilled/skills/system-skilled-doctor/references/overlays.md:185) and enumerates the two naming shapes that count as exact (.skilled/skills/system-skilled-doctor/references/overlays.md:187, :188) — while the engine implements three acceptance criteria, the third being an extension allowlist whose seven members are documented nowhere. The command reference documents `--capture` without naming the state write it performs (.skilled/commands/doctor/overlay.md:68). |

`spec_code` and `checklist_evidence` were not re-run this iteration; both already have a recorded result in this run (iteration 1 pass, iteration 2 partial). `skill_agent`, `agent_cross_runtime` and `feature_catalog_code` were not run.

## Integration Evidence

Not applicable. No integration surface — command routing, MCP/code tool, caller agent or runtime mirror — was reviewed this iteration; the declared target is a single engine file.

## Edge Cases

1. **Dimension mismatch between the dispatch header and the strategy.** The header rendered `traceability`; strategy section 12 named `security`. The strategy was followed, matching the precedence iteration 2 recorded for the same class of mismatch. If that precedence is wrong, iteration 3 duplicated a completed dimension and `security` is still unreviewed — the next iteration's Next Focus compensates either way by naming `maintainability`, not `security`.
2. **`isCaptureRestricted` reads `entry.scope` without a null-entry guard at the `EXACT_CAPTURE_SCOPES` read.** `record.entry` is dereferenced at `.skilled/commands/doctor/scripts/overlay-engine.cjs:4369` behind a `Boolean(record.entry && ...)` short-circuit, and again unguarded at `.skilled/commands/doctor/scripts/overlay-engine.cjs:6121` (`record.entry.scope === 'json-entry'`). Every construction site in `captureRecordForPath` sets `entry`, so the unguarded read is unreachable today. Recorded as an edge case, not a finding: no reach can be named.
3. **Scope boundary.** `.skilled/commands/doctor/scripts/tests/overlay-engine-fixtures.cjs` was read only for its workspace-builder contract (header, `createWorkspace`); it holds no finding this iteration. The two test files cited above were read as context evidence for existing coverage, not as review targets.

## Confirmed-Clean Surfaces

- **Capture cannot reach a `.env` file by any of the three routes tested.** The guard tests all three path values and `isEnvName` is unconditional (no exact-path escape) at `.skilled/commands/doctor/scripts/overlay-engine.cjs:4373`; a symlinked leaf is refused before the guard by `isFile`'s `lstatSync` at `.skilled/commands/doctor/scripts/overlay-engine.cjs:270` (used at `:6135`), so a link to a `.env` never reaches the read; and a `.env` inside a walked folder blocks the entry at plan time via `assertSafeToPlan` at `.skilled/commands/doctor/scripts/overlay-engine.cjs:4789`. Covered by the existing assertions at `.skilled/commands/doctor/scripts/tests/overlay-engine-sync.test.cjs:406-408`.
- **`protectedPaths` cannot name a `.env` file.** Refused at `.skilled/commands/doctor/scripts/overlay-engine.cjs:4325-4329`, with a `Next:` line, so the token bypass cannot be widened to the env class.
- **`--adopt` applies its guard uniformly to every file it takes.** `.skilled/commands/doctor/scripts/overlay-engine.cjs:8179-8187` walks every file of a folder and refuses the whole adopt on the first refused name, and the `protectedPaths` list it writes at `:8216-8219` is derived from the same tree, so `protectedPaths` can only ever list names that already passed the extension allowlist. The extension allowlist is narrow (`.md`, `.css`, `.ts`, `.js`, `.cjs`, `.mjs`, `.svelte`, `.skilled/commands/doctor/scripts/overlay-engine.cjs:126`) and its intent is stated at `:124-125`.
- **`record.sourcePath` cannot escape the overlay folder.** `assertSafeToPlan` throws on any `source`/`base`/`fragment` outside its root (`:4756-4761`), and `captureUnderLock` runs `analyze` at `:6150` before its write at `:6176`, so an escaping manifest never reaches the write.

## Ruled Out

- **Reading outside the tree through an ancestor symlink on the capture path.** The asymmetry looked real: `planLeavingTree`/`linkLeavingTree` guard every apply write (`.skilled/commands/doctor/scripts/overlay-engine.cjs:2679-2694`, `:4018-4025`) and the plane documents "a link that leads outside the tree is never read through" (`:3994-3995`), while `captureUnderLock` calls only the name-based `isCaptureRestricted`. Ruled out: the plan for such an entry already carries a link-escape problem, pushed at `.skilled/commands/doctor/scripts/overlay-engine.cjs:3435-3436`, so `analyze` at `:6150` cannot yield the `live-edited` state that `:6160` requires before the read at `:6171`.
- **Capturing through a symlinked leaf to reach a credential file.** Ruled out by `isFile`'s `lstatSync` at `.skilled/commands/doctor/scripts/overlay-engine.cjs:270`, which reports a symlink leaf as not a regular file; `:6135-6141` refuses with a `Next:` line. Even if the leaf were a regular file, `canonicalPath` at `:6142` resolves the ancestors and the guard is re-run on the resolved path at `:6143`.
- **`--adopt` accepting a token-named file that the capture guard refuses.** Ruled out as a live asymmetry: both routes key on the same basename predicate and adopt's extension allowlist is narrow and documented in intent at `.skilled/commands/doctor/scripts/overlay-engine.cjs:124-125`. The remaining drift is the reference's failure to enumerate the allowlist, carried as `playbook_capability` evidence rather than a code finding.
- **A truncated overlay copy from a non-atomic capture write silently destroying the live edit.** Considered because `:6176` uses `fs.writeFileSync` where the state file (`:1020`) and the manifest (`:6969`, `:8088`, `:9076`, `:9142`) use `writeFileAtomic`. Ruled out as a finding: `fs.writeFileSync` throws rather than short-writing, the state write follows the overlay write at `:6179`, so a failed capture leaves the recorded hash unchanged; the next `analyze` then classifies the destination as a conflict, not as overlay-edited, and blocks. Apply writes its destinations through the same non-atomic `writeFile` (`.skilled/commands/doctor/scripts/overlay-engine.cjs:412-414`, used at `:3472`), so this is the engine's file-content convention rather than a capture-path deviation.
- **R1-P1-001 / the state write contract.** Not re-entered; settled in iteration 2.

## Next Focus

- Dimension: maintainability
- Focus area: the duplicate-implementation drift this iteration exposed — one documented rule implemented three times (`isProtectedReadPath` at 4340, `isCaptureRestricted` at 4368, `isRefusedAdoptName` at 8056) with three acceptance criteria — plus the reference's failure to enumerate the adopt extension allowlist.
- Reason: `maintainability` is the last unreviewed dimension, and iteration 3 produced the concrete evidence that makes it a bounded read rather than a style sweep.
- Rotation status: correctness (iteration 1), traceability (iteration 2) and security (this iteration) reviewed; maintainability remains.
- Blocked carry-forward: none.
- Productive carry-forward: reading a guard family beside its sibling implementations (iterations 1 and 3) and running a checklist's own verify command (iteration 2) both settle findings cheaply.
- Required evidence: the three guard implementations read as one set; the enumeration gap in `.skilled/skills/system-skilled-doctor/references/overlays.md:185-200` and `.skilled/commands/doctor/overlay.md:68`; whether a shared predicate is the correct fix or whether the three classes are genuinely different.
- Recovery note: not applicable; this iteration completed normally.

Review verdict: CONDITIONAL
