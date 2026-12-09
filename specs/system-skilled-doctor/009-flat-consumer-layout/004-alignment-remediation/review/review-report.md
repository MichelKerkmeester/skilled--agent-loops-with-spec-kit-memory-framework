# Deep Review Report: `.skilled/commands/doctor/scripts/overlay-engine.cjs`

- Session: `2026-12-08T17:29:46.897Z`, generation 1, lineage `new`
- Target: `.skilled/commands/doctor/scripts/overlay-engine.cjs` (files target, 9,487 lines), scope file `.skilled/commands/doctor/scripts/tests/overlay-engine-fixtures.cjs`
- Executor: cli-pi, `opencode-go/deepseek-v4.1-flash`, reasoning `max` (single executor, no fan-out)
- Iterations: 10 of 10. Stop reason: `maxIterationsReached` (see Audit Appendix for how this was derived)
- Release readiness: `in-progress`

## 1. Executive Summary

**Verdict: CONDITIONAL.** hasAdvisories: false (it is only set on a PASS).

Active counts the verdict used, read by `review-verdict.cjs` from the registry after the self-check refresh: **P0 = 0, P1 = 4, P2 = 9.** Search debt 0, failed required gate ids `[]`.

The four P1 rows describe three distinct defects in the capture path, and two of them share a single fix site:

1. `apply --capture` rewrites `sync-state.json` from a hand-built five-field literal and drops `keys` (R1-P1-001) and `regeneratePending` (R6-P1-001). R2-REFINE-001 records the documented invariant both drops break.
2. The capture token guard tests the whole path, including every ancestor folder, where the documented rule is a token-named *file* (R1-P1-002).

**Adversarial self-check outcomes.** Five rows were adjudicated, one `deep_review.claim_adjudication` row per finding through the append gateway (ledger sequences 26 to 30). The counts above already reflect these outcomes:

| Finding | Outcome | Evidence the synthesis re-read or re-ran |
|---|---|---|
| R1-P1-001 | Confirmed P1 | `overlay-engine.cjs:6179-6185` passes only `pin, files, links, items, sets`; `writeStateIfChanged` writes `keys` only when given (`:1012-1013`). Wider than recorded: the next apply re-records a still-set key with `added: false`, because `added` comes from the recorded keys (`:1491`), so the provenance is lost for good, not just until the next apply. `restoreDroppedKeys` then never deletes a key the pin does not hold (doc at `:2321-2322`). |
| R1-P1-002 | Confirmed P1 | `:4374` tests `value.toLowerCase().includes('token')` over the whole value. The second guard call at `:6143` passes `canonicalPath(record.destinationPath)` (`:6142`), which is always absolute, so typing a relative path does not avoid the refusal. Reproduced by calling the exported `isCaptureRestricted` with a `directory`-scope record. Root `/tmp/plain/proj` returned `false` for both calls. Root `/tmp/tokenizer-service/proj` returned `false` for the relative input and `true` for the canonical live path. |
| R2-P1-001 | **False positive, withdrawn (`none`)** | Iteration 9 withdrew it, but the reducer kept it active until this self-check. Re-run here: `check-comment-hygiene.sh:1` is `#!/usr/bin/env python3`, so `bash -n` fails on it by construction. Run directly on `overlay-engine.cjs` and on `overlay-engine-fixtures.cjs`, it printed nothing and exited 0 both times, which matches what T011 records (`tasks.md:60`). The registry now lists it under resolvedFindings. |
| R2-REFINE-001 | Confirmed P1 (no separate fix) | `references/overlays.md:75` and `:490` still state the invariant, and the literal at `:6179-6185` still breaks it. The reducer kept it as its own row because its dimension (traceability) differs from R1-P1-001's (correctness). It shares R1-P1-001's fix, but the doc-versus-code breach is real and needs no separate code change. |
| R6-P1-001 | Confirmed P1 | `loadState` reads the flag (`:974`). `status` fails on it (`:5650-5654`). `apply` reruns the regenerate steps only when `written > 0`, the run is forced, or the flag is set (`:5920`), and `verifyGenerated` runs only behind that same gate (`:5963`). A capture drops the flag, so a failing `REGEN` status becomes `RESULT: PASSED` and the generated surfaces stay stale. Kept at P1, not P0: the outcome is unreported stale generated content, with no destructive loss and no exploit path. |

**Review scope.** The engine's eight subcommands (status, apply, capture, `--guard`, adopt, pre-commit, relayout, repin) were reviewed across correctness (iterations 1, 5, 9), traceability (2, 7), security (3, 6, 10) and maintainability (4, 8). Dimension coverage is 4/4 (1.0). Packet evidence (`tasks.md`, `implementation-summary.md`) and the doc surfaces (`overlay.md`, `_routes.yaml`, `references/overlays.md`, skill README, ROUTER and SKILL, feature catalog) were read as cross-reference context only.

Operator review focus: none set (`reviewFocus` is null).

## 2. Planning Trigger

`/speckit:plan` **is required**. Four active P1 findings are a must-fix gate under the CONDITIONAL verdict. In practice there are two fixes (the capture state literal, and the capture token predicate) plus the P2 backlog below.

**Planning Packet**

```json
{
  "triggered": true,
  "verdict": "CONDITIONAL",
  "hasAdvisories": false,
  "activeFindings": [
    {"id": "R1-P1-001", "severity": "P1", "file": ".skilled/commands/doctor/scripts/overlay-engine.cjs", "line": 6179, "dimension": "correctness", "findingClass": "cross-consumer"},
    {"id": "R6-P1-001", "severity": "P1", "file": ".skilled/commands/doctor/scripts/overlay-engine.cjs", "line": 6179, "dimension": "security", "findingClass": "documented-contract-breach"},
    {"id": "R2-REFINE-001", "severity": "P1", "file": ".skilled/commands/doctor/scripts/overlay-engine.cjs", "line": 6179, "dimension": "traceability", "findingClass": "cross-consumer", "refines": "R1-P1-001"},
    {"id": "R1-P1-002", "severity": "P1", "file": ".skilled/commands/doctor/scripts/overlay-engine.cjs", "line": 4373, "dimension": "correctness", "findingClass": "class-of-bug"},
    {"id": "R1-P2-001", "severity": "P2", "file": ".skilled/commands/doctor/scripts/overlay-engine.cjs", "line": 322, "dimension": "correctness", "findingClass": "instance-only"},
    {"id": "R1-P2-002", "severity": "P2", "file": ".skilled/commands/doctor/scripts/overlay-engine.cjs", "line": 950, "dimension": "correctness", "findingClass": "class-of-bug"},
    {"id": "R2-P2-001", "severity": "P2", "file": "specs/system-skilled-doctor/009-flat-consumer-layout/004-alignment-remediation/implementation-summary.md", "line": 109, "dimension": "correctness", "findingClass": "documentation-gap"},
    {"id": "R3-P2-001", "severity": "P2", "file": ".skilled/commands/doctor/scripts/overlay-engine.cjs", "line": 4319, "dimension": "correctness", "findingClass": "UNKNOWN"},
    {"id": "R4-P2-001", "severity": "P2", "file": ".skilled/commands/doctor/scripts/overlay-engine.cjs", "line": 4340, "dimension": "maintainability", "findingClass": "class-of-bug"},
    {"id": "R5-P2-001", "severity": "P2", "file": ".skilled/commands/doctor/scripts/overlay-engine.cjs", "line": 3023, "dimension": "correctness", "findingClass": "UNKNOWN"},
    {"id": "R7-P2-001", "severity": "P2", "file": ".skilled/commands/doctor/overlay.md", "line": 64, "dimension": "traceability", "findingClass": "UNKNOWN"},
    {"id": "R8-P2-001", "severity": "P2", "file": ".skilled/commands/doctor/scripts/overlay-engine.cjs", "line": 8416, "dimension": "correctness", "findingClass": "UNKNOWN"},
    {"id": "R8-P2-002", "severity": "P2", "file": ".skilled/commands/doctor/scripts/overlay-engine.cjs", "line": 8323, "dimension": "correctness", "findingClass": "UNKNOWN"}
  ],
  "remediationWorkstreams": [
    {"id": "WS-1", "priority": "P1", "title": "Capture keeps every state field it does not own", "findings": ["R1-P1-001", "R6-P1-001", "R2-REFINE-001"], "fixSite": ".skilled/commands/doctor/scripts/overlay-engine.cjs:6179-6185"},
    {"id": "WS-2", "priority": "P1", "title": "Capture token guard keys on the file name, not the whole path", "findings": ["R1-P1-002"], "fixSite": ".skilled/commands/doctor/scripts/overlay-engine.cjs:4368-4376"},
    {"id": "WS-3", "priority": "P2", "title": "Guard-family and path-validator consistency", "findings": ["R3-P2-001", "R4-P2-001", "R8-P2-002", "R1-P2-001", "R1-P2-002"]},
    {"id": "WS-4", "priority": "P2", "title": "Classification and error-surface fixes", "findings": ["R5-P2-001"]},
    {"id": "WS-5", "priority": "P2", "title": "Documentation and packet evidence", "findings": ["R7-P2-001", "R8-P2-001", "R2-P2-001"]}
  ],
  "specSeed": [
    "A capture writes sync-state.json with every field loadState reads, changing only files (and pin when no state existed).",
    "A capture refuses a token-named path by its file name, the same predicate the read guard uses, not by any ancestor folder name.",
    "Regression tests pin both: a capture between an apply that recorded keys and a later drop, and a capture while regeneratePending is true."
  ],
  "planSeed": [
    "Replace the capture state literal at overlay-engine.cjs:6179-6185 with the loaded state spread plus the files and pin overrides.",
    "Add a sync test: apply with setKeyOnItem, capture, assert state.keys survives and the added flag stays true.",
    "Add a UX test: failing regenerate step, capture, assert status still prints REGEN and fails and the next apply reruns the steps.",
    "Change isCaptureRestricted to test isTokenName on root-relative values, and add a test with a token-named ancestor folder and an absolute live path.",
    "Triage the nine P2 rows into this packet or a follow-up."
  ],
  "findingClasses": ["cross-consumer", "documented-contract-breach", "class-of-bug", "instance-only", "documentation-gap", "UNKNOWN"],
  "affectedSurfacesSeed": [
    "captureUnderLock (overlay-engine.cjs:6097-6188)",
    "writeStateIfChanged (overlay-engine.cjs:988-1022)",
    "loadState (overlay-engine.cjs:865-977)",
    "commandStatus REGEN gate (overlay-engine.cjs:5650-5654)",
    "applyUnderLock regenerate and verify gates (overlay-engine.cjs:5920, 5963)",
    "isCaptureRestricted (overlay-engine.cjs:4368-4376)",
    "protectedPathsFor (overlay-engine.cjs:4308)",
    "isRefusedAdoptName (overlay-engine.cjs:8056)",
    "stagedUnownedChanges and commandPreCommit remedy (overlay-engine.cjs:8323, 8813)",
    ".skilled/skills/system-skilled-doctor/references/overlays.md:75, 185-199, 346, 366, 490",
    ".skilled/commands/doctor/overlay.md:64-74",
    ".skilled/commands/doctor/scripts/tests/overlay-engine-sync.test.cjs",
    ".skilled/commands/doctor/scripts/tests/overlay-engine-ux.test.cjs"
  ],
  "fixCompletenessRequired": true
}
```

## 3. Active Finding Registry

Fields that the registry and the iteration deltas leave empty are marked `UNKNOWN` rather than inferred.

### P1

**R1-P1-001: capture writes state without the recorded `setKeyOnItem` keys**
- Dimension: correctness. Location: `.skilled/commands/doctor/scripts/overlay-engine.cjs:6179`
- Evidence: the literal at `:6179-6185` lists `pin, files, links, items, sets`. `writeStateIfChanged` omits `keys` when the map is empty (`:1013`). The other two state writes (`:5924`, `:5959`) go through `stateAfterWrites`, which always carries `keys` (`:5756-5799`).
- Impact: a capture erases the `keys` record for every destination. The next apply re-records any key that is still set, but with `added: false` (`:1491`). Later, when an entry set drops that `setKeyOnItem`, the engine cannot delete a key it added and the pin does not hold, so the key stays in the live file. `references/overlays.md:490` describes exactly this as forbidden for any writer.
- Fix: keep the loaded state's other fields in the capture write and override only `files` and `pin`.
- Disposition: active, self-check confirmed. findingClass: cross-consumer. scopeProof: three `writeStateIfChanged(` call sites, and only `:6179` builds its object by hand (iteration 1). affectedSurfaceHints: captureUnderLock, writeStateIfChanged, restoreDroppedKeys, setKeyOnItem.

**R6-P1-001: a capture clears the pending-regeneration record, turning a documented status failure into a silent pass**
- Dimension: security. Location: `.skilled/commands/doctor/scripts/overlay-engine.cjs:6179`
- Evidence: `loadState` reads the flag (`:974`). `status` fails while it is set (`:5650-5654`). The apply gate at `:5920` and the verify gate at `:5963` both depend on it. The capture literal drops it.
- Impact: say a regenerate step failed and the operator then captures a hand edit. `status` prints `RESULT: PASSED`, the next apply prints `0 changed`, the steps never rerun, and `verifyGenerated` is skipped. The generated surfaces stay stale and nothing says so. This breaks `references/overlays.md:75`, `:131` and `:486`.
- Fix: the same edit as R1-P1-001.
- Disposition: active, self-check confirmed, and iteration 10's question of escalating it to P0 was declined. findingClass: documented-contract-breach. scopeProof: entry point `apply --capture` (`overlay-engine.cjs:6195`, `overlay.md:68`). affectedSurfaceHints: captureUnderLock state literal 6179-6185, writeStateIfChanged 988-1016, loadState.regeneratePending 974, classifyStatus REGEN 5650-5654, apply regenerate gate 5920-5926.

**R2-REFINE-001: the reference states the state-write and REGEN invariant that capture breaks**
- Dimension: traceability. Location: `.skilled/commands/doctor/scripts/overlay-engine.cjs:6179` (doc side: `.skilled/skills/system-skilled-doctor/references/overlays.md:75`, `:490`)
- Evidence: the reference forbids a writer that drops the records, and the engine's own capture writer drops them. `overlay.md:68` documents `--capture` without saying that it rewrites the state file.
- Impact: the docs are correct and the code is not. The row needs no separate fix and closes with WS-1.
- Disposition: active, self-check confirmed. It refines R1-P1-001. findingClass: cross-consumer. scopeProof: UNKNOWN (not recorded in the delta). affectedSurfaceHints: UNKNOWN.

**R1-P1-002: the capture token guard matches ancestor path segments**
- Dimension: correctness. Location: `.skilled/commands/doctor/scripts/overlay-engine.cjs:4373` (the test itself is at `:4374`, and the absolute-path call is at `:6143`)
- Evidence: `isTokenName` (`:4271`) and the read guard key on the basename. The capture guard runs a substring test over the input path, the record key, the overlay-relative source and the canonical absolute live path.
- Impact: in any checkout under a folder whose name contains `token`, or for any in-tree path with such a segment (for example `design-tokens/`), every `directory` and `skill-root` capture is refused. The refusal says the file "may hold a credential". It fails closed, so no credential is exposed. It is a correctness bug in a documented command. Reproduced in synthesis (see Executive Summary).
- Fix: apply `isTokenName` to root-relative values, as the read guard does.
- Disposition: active, self-check confirmed. findingClass: class-of-bug. scopeProof: two predicates for one concept in the same file. affectedSurfaceHints: isCaptureRestricted, isTokenName, isProtectedReadPath, captureUnderLock.

### P2 (as recorded by the iterations, not re-verified in synthesis)

| ID | Title | Location | Dimension | Class | Fix recommendation |
|---|---|---|---|---|---|
| R1-P2-001 | Containment checks are case-sensitive while naming folds case | overlay-engine.cjs:322 | correctness | instance-only | Fold case in `isWithin`, `relativeKey` and `sourceRelative` on case-insensitive volumes, or name the case mismatch in the error |
| R1-P2-002 | `loadState` validates keys only on the `files` map | overlay-engine.cjs:950 | correctness | class-of-bug | Apply the `files` key validation to the `links`, `items`, `sets` and `keys` maps |
| R2-P2-001 | The packet reports `needs_review=8` but names six items | implementation-summary.md:109 | correctness | documentation-gap | Name the two missing dispositions |
| R3-P2-001 | `protectedPaths` accepts a backslash path and a null byte that `resolveRemoveRootPath` refuses | overlay-engine.cjs:4319 | correctness | UNKNOWN | Reuse the stricter relative-path validator. Inert today because the read walk is confined (iteration 3) |
| R4-P2-001 | One secret-name rule is re-derived at five sites, and the adopt allowlist is unexported and untested | overlay-engine.cjs:4340 | maintainability | class-of-bug | Use one shared predicate, export `isRefusedAdoptName`, and add it to the guard table |
| R5-P2-001 | A marked-section destination holding its base copy is classified `live-edited` when `pinnedSha256` is absent, and the recommended capture aborts on a raw throw | overlay-engine.cjs:3023 | correctness | UNKNOWN | Reuse the planner's base-copy recognition in the classifier, and turn the throw into a refusal with a `Next:` line |
| R7-P2-001 | The engine's `--guard` and `pre-commit` entry points appear in no routing surface | overlay.md:64 | traceability | UNKNOWN | Add rows to the flag table, `_routes.yaml` and the README, and fix `guard` to `--guard` at `overlays.md:51` |
| R8-P2-001 | The `auditVendoredTree` doc block sits above `unownedVendoredJudge` | overlay-engine.cjs:8416 | correctness | UNKNOWN | Move the block to `:8478` |
| R8-P2-002 | `pre-commit` prints `apply --adopt` as the remedy for an env-named path, which adopt refuses | overlay-engine.cjs:8323 | correctness | UNKNOWN | Exempt env-named keys as the audit judge does, or print only the `git restore --staged` remedy |

## 4. Remediation Workstreams

P0: none.

P1, in order:
1. **WS-1: the capture state literal** (R1-P1-001, R6-P1-001, R2-REFINE-001). One edit at `overlay-engine.cjs:6179-6185`, plus two regression tests. No test today captures between an apply and a later state read for `keys`, and `regeneratePending` is asserted only on the `status --json` report (iteration 9).
2. **WS-2: the capture token predicate** (R1-P1-002). One edit at `:4368-4376`, plus a test with a token-named ancestor folder that checks the canonical-path call at `:6143` too.

P2 advisories, kept separate:
- WS-3, guard and validator consistency: R3-P2-001 and R4-P2-001 (they share the WS-2 predicate revision), R8-P2-002, R1-P2-001, R1-P2-002.
- WS-4, classification: R5-P2-001.
- WS-5, docs and packet evidence: R7-P2-001, R8-P2-001, R2-P2-001.

## 5. Spec Seed

- A capture changes only the captured destination's hash in `sync-state.json`, plus the pin when no state existed. Every other field `loadState` reads survives byte for byte.
- A capture while `regeneratePending` is true leaves it true, so the next apply reruns the regenerate steps and the verify checks.
- The capture guard refuses a token-named path by its file name, using the same predicate the read guard uses. A token-named ancestor folder is never a reason to refuse.
- The secret-name acceptance criteria (read, capture, adopt) are stated once, documented in `references/overlays.md`, and asserted together by the guard table.

## 6. Plan Seed

1. Edit `captureUnderLock`'s state write to keep the loaded state's fields, overriding `files` and `pin`.
2. Add `overlay-engine-sync.test.cjs`: apply with `setKeyOnItem`, capture, then assert `state.keys` is present with `added: true`, and that dropping the op later deletes the key.
3. Add `overlay-engine-ux.test.cjs`: a regenerate step fails, the operator captures, then assert `status` still fails with `REGEN` and the next apply reruns the step.
4. Change `isCaptureRestricted` to test `isTokenName` on root-relative values, and add an absolute-path test under a `token`-named ancestor.
5. Decide which P2 rows join this packet. R3-P2-001 and R4-P2-001 fit naturally with step 4.
6. Rerun the overlay engine suites and `quality-gate.cjs` on the changed files.

## 7. Traceability Status

### Core protocols

| Protocol | Gate | Status | Evidence | Unresolved drift |
|---|---|---|---|---|
| `spec_code` | hard | pass | `spec.md:105` against `overlay-engine.cjs:7503`, `:7537` (`copyTreeForStage` follows copied links into in-tree entries) | The sibling test claim at `spec.md:106` is outside scope and was not verified |
| `checklist_evidence` | hard | partial | T006, T008 and T011 reproduce. T011's checker exits 0 on both files (re-run in synthesis) | T013's disclosure is short by two (R2-P2-001). T001-T005, T007, T009, T010, T012 and T014 were not re-run |

The registry lists `checklist_evidence` under `unfinishedCoreProtocols`, and its traceability summary reports `gatingFailures: 1`. `review-verdict.cjs` reported `failed_required_gate_ids: []`, because no `terminal_gates` row exists in the state log (see Audit Appendix). The verdict is CONDITIONAL on the P1 count alone.

### Overlay protocols

| Protocol | Status | Evidence | Unresolved drift |
|---|---|---|---|
| `playbook_capability` | partial | `overlays.md:75`, `:490` against `overlay-engine.cjs:6179-6185` | The capture literal breaks the documented invariant (WS-1). The adopt allowlist is undocumented (R4-P2-001). The `protectedPaths` refusal sentence is stronger than the check (R3-P2-001) |
| `skill_agent` | partial | `overlay.md:6`, `SKILL.md:9` | `--guard` and `pre-commit` appear in no routing surface (R7-P2-001) |
| `agent_cross_runtime` | notApplicable | `overlay.md:14` | No agent surface exists for this capability |
| `feature_catalog_code` | pass | `category-overview.md:51` against `overlay.md:59`, `_routes.yaml:648` | None |

`AC_COVERAGE`: **exempt**. The review target is a file (`reviewTargetType: files`), not a spec folder, and the packet is Level 1.

## 8. Deferred Items

- The out-of-scope observations from iteration 7 were recorded there and not filed. `/doctor:bots` is missing from the skill's `Owns:` line and from the catalog's count of seventeen routers (`SKILL.md:9`, `category-overview.md:17`). The catalog also omits `ci-report-profile.test.cjs` from the `/doctor:ci` tests (`category-overview.md:31`). Both belong to a review of the skill surface.
- From iteration 1's edge cases, not proven: `applyEdits` assumes non-overlapping ranges (`:1788`), and `withLaterKeysMerged` dereferences `later.match` unguarded (`:1852`).
- R3-P2-001 has a promotion trigger: any consumer that reads or unlinks a path taken from the exact set would make the bypass live.
- The registry has no `frontier` object, so no frontier nodes are listed.

## Dimension Expansion Map

The reducer's `divergence` state is empty: no saturated directions, no completed or failed pivots, no audited overrides, no Council artifacts and no remaining frontier. Dimensions were selected by rotation (correctness, traceability, security, maintainability). After iteration 4 the iterations ran cross-reference closure work under whatever dimension the dispatch header named. In iterations 2, 3, 6 and 10 the header and strategy §12 disagreed, and each iteration recorded which one it followed. This section records breadth only and changes nothing above.

## 9. Search Ledger

- hasSearchDebt: false (`searchDebt` is empty).
- `searchCoverage`: required bug classes are `command_injection`, `authz_gate_bypass` and `state_transition`. Covered: `authz_gate_bypass`, `state_transition`. Ruled out: `command_injection`. Graph coverage mode: `graphless_fallback`.
- `candidateCoverage`: 18 classes covered and 21 ruled out, with nothing deferred and nothing blocked. One class, `credential_in_adopted_source` (iteration 3), was touched and is neither covered nor ruled out.
- `ruledOutCandidates` and `cleanSearchProof`: 25 rows each. Examples: path-containment escape through `remove` and layout links (iteration 1, `:337`, `:3703`); lock takeover race (1); glob escaping (1); destructive prune (2, closing iteration 1's SL-006 debt); `.env` and symlinked-leaf capture routes (3); marked-section capture data loss (5); relayout backup completeness (6); a third dropped state field (6); the `pinnedSha256` mandatory hypothesis (6); the R2-P1-001 false positive (9); manifest command execution as injection (10, `spawnSync` with pre-split argv and no shell, `:4157-4161`).

## 10. Audit Appendix

### Convergence summary

- `newFindingsRatio` by iteration: 1.0, 0.41, 0.18, 0.04, 0.0625, 0.161, 0.031, 0.057, 0, 0 (threshold 0.1).
- The run started with `stopPolicy: max-iterations`. After iteration 2 the operator asked to allow convergence, and the config's top-level `stopPolicy` became `convergence`. `antiConvergence.stopPolicy` still reads `fail-closed`, so the config holds two stop-policy values. The convergence calls returned `noStopCandidate` and graph `STOP_BLOCKED` every time. `graphConvergenceScore` is 0 and `graphDecision` is null. The loop stopped at iteration 10 of 10.
- **Stop reason derivation.** The state log holds no `terminal_gates` row and no stop event. The workflow's fallback for that case is the frozen default `converged`, which would be false here: convergence never formed a stop candidate. This synthesis used `maxIterationsReached` instead. That reason comes from the conductor's report and the state log, which holds 10 iteration rows against `maxIterations: 10`. As a result, release readiness is `in-progress`, not `converged`.

### Coverage summary

Dimensions 4/4: correctness (1, 5, 9), traceability (2, 7), security (3, 6, 10), maintainability (4, 8). The fixtures file was read in iterations 1, 3 and 4 and found clean.

### Ruled-out claims

See §9. One P1 was withdrawn as a false positive (R2-P1-001). It survived iterations 2 to 8 because iteration 5 re-ran the same `bash -n` probe that had produced it.

### Sources reviewed

`overlay-engine.cjs` (targeted ranges across all sections; see the iteration files), `overlay-engine-fixtures.cjs`, the sync, ux, fixes, strict-writes and repin test files (as context), `references/overlays.md`, `overlay.md`, `_routes.yaml`, the system-skilled-doctor README, SKILL and ROUTER, the doctor-commands feature catalog, the packet's `spec.md`, `tasks.md` and `implementation-summary.md`, and `check-comment-hygiene.sh` and `quality-gate.cjs` (executed).

### Cross-reference appendix

**Core Protocols:** `spec_code` pass (iteration 1); `checklist_evidence` partial (iterations 2, 5 and 9, re-confirmed in synthesis).

**Overlay Protocols:** `playbook_capability` partial (iterations 2, 3, 4, 6, 7, 10); `skill_agent` partial (7); `agent_cross_runtime` notApplicable (7); `feature_catalog_code` pass (7).

### Process deviations (recorded honestly)

- The conductor drove the loop with its own scripts instead of the workflow's TypeScript steps. It appended each `iteration_start` row itself. Iteration 1's start row (17:43:51) was written after iteration 1's completed row (17:42:12).
- The workflow's `graph_convergence_evaluated` events were never appended.
- The coverage-graph upsert exited 3 twice. On iteration 1 the first attempt failed (a later attempt is logged ok in `prompts/upsert-1.log`). On iteration 10 it failed with `INPUT_VALIDATION: At least one node or edge must be provided` (`prompts/upsert-10.log`). The iteration-10 delta wrote its graph rows as top-level `node`/`edge` records rather than as `graph-event` rows, which is a plausible cause, but this was not confirmed.
- Iteration 1 was preceded by two `dispatch_failure` events and two `containment_violation` events. The run moved from `llmgateway/deepseek-v4.1-flash-1017` to `opencode-go/deepseek-v4.1-flash` after a DevPass 402 credit-limit error, before any iteration landed.
- Synthesis: the self-check loop in the workflow (`step_adversarial_selfcheck`) runs `node` inside a `while read ... done <<heredoc` loop without redirecting stdin. The gateway pipes its stdin into a child process, so the first `node` call consumed the remaining heredoc lines, and only one of the five adjudication rows was appended. The other four were appended by the same command with `</dev/null` on the gateway call. All five gateway receipts returned `ok: true` (ledger sequences 26 to 30).
- Synthesis: `step_stage_artifact_dir` (`git add`) was not run. This dispatch forbade git writes, and staging is left to the operator.
