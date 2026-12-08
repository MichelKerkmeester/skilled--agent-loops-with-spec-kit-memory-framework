# Review Iteration 001 — Inventory Pass + Correctness

BINDING: target=.skilled/commands/doctor/scripts/overlay-engine.cjs
BINDING: maxIterations=10
BINDING: convergence=0.10
BINDING: mode=review
BINDING: dimensions=correctness,security,traceability,maintainability
BINDING: specFolder=specs/system-skilled-doctor/009-flat-consumer-layout/004-alignment-remediation

## Dispatcher

- Route: `mode=review`, `target_agent=deep-review`, `execution=single_review_iteration`.
- Iteration derived from the state log: zero `type:"iteration"` records present, so this is iteration 1. The dispatch prompt's number (1) agrees.
- The state log holds a `config` record, two `dispatch_failure` events and one `containment_violation` event from earlier attempts at iteration 1; no iteration record, no delta file, and no narrative existed. This iteration is the first completed pass.
- Run id: `2026-12-08T17:29:46.897Z`. Lineage: `new`, generation 1.

## Files Reviewed

Inventory pass first, then a focused correctness pass inside the declared scope.

- `.skilled/commands/doctor/scripts/overlay-engine.cjs` — 9,487 lines. Header and contract (1-100), constants and remedy helpers (92-146), containment and removal helpers (300-570), state load/write (865-1030), edit application (1788-1880, 2407-2445), link text and layout-link apply (2620-2660, 3544-3600, 3633-3762), protected-path guards (4266-4420), unnamed/engine-made links (4905-4960), lock machinery (5110-5350), recorded-item bookkeeping and apply state writes (5756-5805, 5908-5975), stage copy and repin (7400-7620), write-check glob and shell helpers (7875-7960).
- `.skilled/commands/doctor/scripts/tests/overlay-engine-fixtures.cjs` — module header and workspace builder (1-80).
- Cross-reference (context only, not a finding target): `specs/system-skilled-doctor/009-flat-consumer-layout/004-alignment-remediation/spec.md` lines 33, 105-106, 141.

### Mode Inventory (the inventory pass this iteration also owes)

`parseArguments` (9351) → `main` (9408) dispatches eight subcommands, exported at 9454:

| Subcommand | Entry | Core state transition |
| --- | --- | --- |
| `status` | `commandStatus` (5634) | read-only: `analyze` (4957) → `printProblems`/`stateSummary` |
| `apply` | `commandApply` (5977) → `applyUnderLock` (5873) | plan → write → `writeStateIfChanged` at 5924 (pre-regeneration) and 5959 (final) |
| `apply --capture` | `commandCapture` (6197) → `captureUnderLock` (6097) | live bytes → overlay source, then `writeStateIfChanged` at 6179 |
| `--guard` | `commandGuard` (6305) | read-only ownership refusal |
| `apply --adopt` | `commandAdopt` (8236) → `adoptUnderLock` (8098) | append manifest entry, then `apply` |
| `pre-commit` | `commandPreCommit` (8791) | read-only staged-path refusal under `strictWrites` |
| `apply --relayout` | `commandRelayout` (9338) → `relayoutUnderLock` (9176) | move sources, rewrite manifest, back up |
| `repin` | `commandRepin` (7813) → `repinRun` (7595) | backup → `repinWrites` → `writePin`; `--rollback` (7778) restores |

The engine's own stated invariants, which this pass tested against: a vendor file is never overwritten when upstream changed it; applying twice writes nothing the second time [SOURCE: .skilled/commands/doctor/scripts/overlay-engine.cjs:16].

## Findings - New

### P0 Findings

None. No exploitable path, auth gap or unrecoverable data loss was confirmed within budget.

### P1 Findings

1. **`capture` writes the state file from a partial object and silently drops the recorded `setKeyOnItem` keys and the `regeneratePending` flag** -- .skilled/commands/doctor/scripts/overlay-engine.cjs:6179 -- `captureUnderLock` calls `writeStateIfChanged` with `pin`, `files`, `links`, `items` and `sets` only [SOURCE: .skilled/commands/doctor/scripts/overlay-engine.cjs:6179]. The `keys` map this engine maintains is never passed, and `writeStateIfChanged` omits an empty map from the body entirely (`Object.keys(sortedKeys).length > 0` guards the field) [SOURCE: .skilled/commands/doctor/scripts/overlay-engine.cjs:1013]. `loadState` reads a missing `keys` field as "the engine wrote none" [SOURCE: .skilled/commands/doctor/scripts/overlay-engine.cjs:956], and `restoreDroppedKeys` is driven from exactly that map [SOURCE: .skilled/commands/doctor/scripts/overlay-engine.cjs:2331]. The sibling call sites do pass it: `stateAfterWrites` returns `{items, sets, keys}` from `listedRecords` [SOURCE: .skilled/commands/doctor/scripts/overlay-engine.cjs:5756] and both apply sites spread it [SOURCE: .skilled/commands/doctor/scripts/overlay-engine.cjs:5924]. `regeneratePending` is dropped the same way, and `applyUnderLock` treats a missing flag as "no regeneration outstanding" (`state.regeneratePending === true`) [SOURCE: .skilled/commands/doctor/scripts/overlay-engine.cjs:5920].
   Case: a tree whose manifest has an entry set with a `setKeyOnItem` operation; `apply` writes the key and records it under `keys`; the operator runs `apply --capture <dest>` to save a live edit; the written state file no longer carries `keys`, so the next analysis sees `recordedKeys` empty and `restoreDroppedKeys` cannot retract a key the overlay has since stopped setting.
   Finding class: cross-consumer
   Scope proof: `grep -n "writeStateIfChanged("` returns exactly three call sites (5924, 5959, 6179). 5924 and 5959 pass `stateAfterWrites(...)`, which always carries `keys`; 6179 is the only one that builds the object by hand, and it lists `sets` but not `keys`.
   Affected surface hints: ["captureUnderLock", "writeStateIfChanged", "restoreDroppedKeys", "setKeyOnItem"]
   Claim adjudication:
   ```json
   {"type":"correction","claim":"capture writes state without the keys map, so recorded setKeyOnItem keys are lost and restoreDroppedKeys can never retract one","evidenceRefs":["overlay-engine.cjs:6179","overlay-engine.cjs:6183","overlay-engine.cjs:1013","overlay-engine.cjs:956","overlay-engine.cjs:2331","overlay-engine.cjs:5756","overlay-engine.cjs:5924"],"counterevidenceSought":"searched for a post-write repair of keys, for writeStateIfChanged defaulting keys from disk, and for another capture-path state write","counterevidenceSoughtResult":"writeStateIfChanged builds the body from the argument only and reads the file solely to compare bytes (1002-1021); captureUnderLock is the whole capture tail (6165-6195); no repair exists","alternativeExplanation":"capture may intentionally clear the key records because a live hand edit invalidates what the engine wrote","alternativeExplanationAdjudication":"the apply path keeps items and sets across exactly the same situation (6179 passes both), so capture already treats a hand edit as not invalidating recorded writes; dropping only keys is inconsistent rather than deliberate","finalSeverity":"P1","confidence":0.88,"downgradeTrigger":"a test or comment showing capture must forget setKeyOnItem records, or a repair of keys before the next analysis reads them"}
   ```

2. **The capture guard matches `token` against the whole path, so a checkout under any folder whose name contains `token` cannot capture anything** -- .skilled/commands/doctor/scripts/overlay-engine.cjs:4373 -- `isCaptureRestricted` tests `value.toLowerCase().includes('token')` over three values, the first being `inputPath` "as the caller named it" [SOURCE: .skilled/commands/doctor/scripts/overlay-engine.cjs:4373]. An absolute argument therefore brings every ancestor directory into the match. The engine's own definition of a token-named path is the basename only: `isTokenName` is `path.basename(filePath).toLowerCase().includes('token')` [SOURCE: .skilled/commands/doctor/scripts/overlay-engine.cjs:4271], and the read-side guard `isProtectedReadPath` uses it [SOURCE: .skilled/commands/doctor/scripts/overlay-engine.cjs:4340]. The documented class is a "token-named path" [SOURCE: .skilled/commands/doctor/scripts/overlay-engine.cjs:4354].
   Case: a project checked out at `/Users/me/tokenizer-service/`, with a `directory`-scope overlay entry and no `protectedPaths`: `apply --capture src/app.js` is refused with exit 2 because the ancestor segment `tokenizer-service` contains `token`, even though `isProtectedReadPath` allows reading the same destination and `apply` writes it without complaint.
   Finding class: class-of-bug
   Scope proof: two predicates for one concept in the same file — `isTokenName` (4271, basename) and the inline substring test (4373, whole value). Every other consumer of the token concept routes through `isTokenName`: `isProtectedReadPath` (4340), `protectedPathsFor` refusing `.env` only (4330). 4373 is the only whole-path test.
   Affected surface hints: ["isCaptureRestricted", "isTokenName", "isProtectedReadPath", "captureUnderLock"]
   Claim adjudication:
   ```json
   {"type":"correction","claim":"capture refuses a destination whenever any path segment above it contains 'token', which is wider than the read-side guard and wider than the documented 'token-named path' class","evidenceRefs":["overlay-engine.cjs:4368","overlay-engine.cjs:4373","overlay-engine.cjs:4271","overlay-engine.cjs:4340","overlay-engine.cjs:4354","overlay-engine.cjs:6115"],"counterevidenceSought":"checked whether inputPath is normalized to a root-relative key before the guard, and whether the exact-record escape covers the case","counterevidenceSoughtResult":"inputPath reaches the guard as the caller typed it (6115); the exact-record escape requires a file/marked-section scope or a protectedPaths listing, so a plain directory entry has no escape","alternativeExplanation":"refusing on an ancestor name is deliberate defence in depth for a secrets directory such as secrets/token","alternativeExplanationAdjudication":"a directory entry that names such a path through protectedPaths is already allowed, so the substring test adds no coverage the listing does not; it only widens the refusal to names that are not token-named","finalSeverity":"P1","confidence":0.7,"downgradeTrigger":"a test asserting an absolute inputPath under a token-containing ancestor is meant to be refused, or evidence that inputPath is always root-relative here"}
   ```

### P2 Findings

1. **Containment checks compare case-sensitively while the rest of the engine folds case, so a case-mismatched manifest path is refused with an escape diagnosis** -- .skilled/commands/doctor/scripts/overlay-engine.cjs:310 -- `isWithin` compares `path.relative` output without folding, and `relativeKey` throws `destination escapes the sync root` on that basis [SOURCE: .skilled/commands/doctor/scripts/overlay-engine.cjs:322]. `sourceRelative` throws `overlay source escapes <label>` the same way [SOURCE: .skilled/commands/doctor/scripts/overlay-engine.cjs:1024]. The engine deliberately folds case for name comparison everywhere else, because one overlay folder moves between disks [SOURCE: .skilled/commands/doctor/scripts/overlay-engine.cjs:4494].
   Case: on the macOS default case-insensitive volume, a manifest entry spelled `destination: "skilled/Tools/x.js"` against the real `skilled/tools/` reaches `relativeKey`, which reports an escape of the sync root instead of the case mismatch that actually blocks it.
   Finding class: instance-only
   Scope proof: `isCaseInsensitiveDir` (4424) is used by `pathFold` (317), `layoutPathKey` (4494), `engineLinkText` (2628) and `isOwnedShapeForLink` (3599); the three containment functions (310, 322, 1024) are the only path-comparison sites that do not consult it, so the fix is bounded to those three.
   Affected surface hints: ["isWithin", "relativeKey", "sourceRelative", "isCaseInsensitiveDir"]
   Claim adjudication: not required at P2. Failure is fail-closed and the reach is a spelling the manifest itself supplies.

2. **`loadState` validates the `files` destination keys strictly and the `links`/`items`/`sets`/`keys` keys not at all** -- .skilled/commands/doctor/scripts/overlay-engine.cjs:950 -- the `files` loop rejects an absolute key, a backslash, any `..`/`.`/empty segment and a non-hex hash [SOURCE: .skilled/commands/doctor/scripts/overlay-engine.cjs:950], while the records loop above it validates only each record's `path` steps and, for `keys`, `identityKey`/`key` types [SOURCE: .skilled/commands/doctor/scripts/overlay-engine.cjs:946]. No loop validates the map keys of `links`, `items`, `sets` or `keys`, and those keys are later resolved against the tree root (`path.join(root, match)` in `engineLinkText` [SOURCE: .skilled/commands/doctor/scripts/overlay-engine.cjs:2632]) and normalized into the layout record set [SOURCE: .skilled/commands/doctor/scripts/overlay-engine.cjs:4925].
   Case: a hand-edited or transplanted `sync-state.json` carrying `"links": {"../../elsewhere": "x"}` loads without complaint, and the unsafe key is only surfaced by downstream callers that happen to resolve it safely.
   Finding class: class-of-bug
   Scope proof: one function, one file-shape guard, four maps; the `files` branch is the model the other four do not follow. Same-file, no cross-consumer spread.
   Affected surface hints: ["loadState", "engineLinkText", "unnamedRecordedLinks"]
   Claim adjudication: not required at P2. No caller currently unlinks a `links` key, so this is defence-in-depth consistency, not an active escape.

## Traceability Checks

| Protocol | Status | Applicable | Evidence |
| --- | --- | --- | --- |
| `spec_code` | pass | true | The packet's changed-files table says `copyTreeForStage` copies the in-tree target of each copied link [SOURCE: specs/system-skilled-doctor/009-flat-consumer-layout/004-alignment-remediation/spec.md:105]. The implementation matches: `followLink` resolves each copied link's target against the source root, rejects any resolution outside the tree, and queues the reached top-level entry for a whole copy [SOURCE: .skilled/commands/doctor/scripts/overlay-engine.cjs:7503]. The queue is drained by the outer loop, which copies a folder kept by kind from its contents and a file or link kept by kind whole [SOURCE: .skilled/commands/doctor/scripts/overlay-engine.cjs:7537]. |
| `checklist_evidence` | not run | — | Not executed this iteration; left out rather than recorded as pending. The `tasks.md` Verification Checklist read is the first item of iteration 2. |
| overlay protocols | not run | — | `skill_agent`, `agent_cross_runtime`, `feature_catalog_code`, `playbook_capability` were not executed. This iteration reviewed an engine source file, and none of the four had evidence gathered inside the budget. |

`spec_code` note on its boundary: the table also names a sibling test file [SOURCE: specs/system-skilled-doctor/009-flat-consumer-layout/004-alignment-remediation/spec.md:106] that is outside this iteration's review scope, so the assertion that the new stage-versus-live tests cover the sibling `repin-runs/` case is unverified here.

## Integration Evidence

Exact surfaces named, not categories:

- `.skilled/commands/doctor/scripts/overlay-engine.cjs` exports (`module.exports` at 9454) — the entry points this review's findings are reachable through: `isCaptureRestricted` is exported at 9469 and reached from `commandCapture` (6197) and `commandApply --capture`.
- Runtime mirror: no mirror of this script was read or modified; the file under review is the only engine copy consulted.

## Edge Cases

- **Prior failed dispatches.** The state log carries two `dispatch_failure` events and a `containment_violation` that preserved an untracked `decision-record.md` [SOURCE: specs/system-skilled-doctor/009-flat-consumer-layout/004-alignment-remediation/review/deep-review-state.jsonl:3]. None of those is an iteration record, so the iteration number is JSONL-derived (1) and agrees with the dispatch. The preserved file was not touched: it is outside this run's write authority.
- **Unverified, deliberately not promoted to a finding.** `pruneEmptyDirs` removes any folder that readdir reports empty, with no `isUnshippedFolder` gate [SOURCE: .skilled/commands/doctor/scripts/overlay-engine.cjs:517], while the cache branch beside it is gated. If a vendored entry ships an intentionally empty folder, apply would recreate it and the prune would delete it, so status could never converge. I did not read the caller, so the case is not proven and is not reported as an active finding. Iteration 2 should read the `pruneEmptyDirs` call sites before either raising or ruling this out.
- **`applyEdits` assumes non-overlapping ranges** [SOURCE: .skilled/commands/doctor/scripts/overlay-engine.cjs:1788]. Applying descending by `start` corrupts output if two planned edits touch one span. Every `planOperation` producer on the read path emitted disjoint edits in the cases I inspected, but the plan builders were not exhaustively read.
- **`withLaterKeysMerged` dereferences `later.match[identityKey]` unguarded** [SOURCE: .skilled/commands/doctor/scripts/overlay-engine.cjs:1852]. It is safe only while a `setKeyOnItem` always carries `match`; if manifest validation permits one without, this throws TypeError instead of a named refusal. Not proven either way inside budget.

## Confirmed-Clean Surfaces

Checked and found correct; no finding raised.

- **`resolveRemoveRootPath`** (337) refuses null bytes, absolute paths (both dialects), backslashes, `..` segments and root-resolving paths, then walks symlink parents and requires each to resolve back inside the tree, explicitly allowing a symlinked leaf because the plan deletes the link unopened.
- **`collectRemovalPaths`/`removePath`** (394, 452) use `lstat`, so a symlink is unlinked rather than followed, and a real directory is removed recursively only after `isDirectory()` is established from `lstat` — a link to a directory never walks.
- **`isLockOwnerGone`/`removeLeftover`/`acquireLock`** (5118-5300) implement a takeover that is race-safe by construction: the shared path is never deleted directly, the set-aside file is deleted only when it still matches the bytes judged stale, a non-stale file is linked back before the claim is dropped, and a lock written after the read makes the create fail into a refusal naming the new holder.
- **`loadState`'s `files` validation** (950) rejects absolute keys, backslashes, dot segments, empty segments and non-hex hashes, and every refusal carries a `git restore --source=HEAD` remedy that names the state path.
- **`applyJsonOperations`** (2407) re-parses between operations so a later operation addresses the document an earlier one produced, and refuses to return an edit whose result does not parse.
- **`globToRegExp`** (7875) escapes every regex metacharacter its non-glob branch emits (`.` `+` `?` `^` `$` `{` `}` `(` `)` `|` `[` `]` `\`) and handles `**/`, `**` and `*` distinctly.
- **`withLock`** (5316) releases in a `finally` and `release` unlinks only when the on-disk owner line is still this run's own.

## Ruled Out

- **Layout-link `replaces.path` escaping the tree.** `replacedLinkState` joins `replaced.path` onto the root with no validation [SOURCE: .skilled/commands/doctor/scripts/overlay-engine.cjs:3567], which reads like an escape. Ruled out: `applyLayoutLink` calls `assertParentInTree(link.replaces && link.replaces.path)` before any unlink [SOURCE: .skilled/commands/doctor/scripts/overlay-engine.cjs:3703], and that guard refuses a parent that cannot be resolved or that resolves outside `canonicalPath(root)`. The plan-time read is `lstat` only.
- **Symlinked-parent escape through a `remove` path.** Ruled out by `resolveRemoveRootPath`'s parent walk, which fails closed on an unresolvable parent and on a parent that resolves outside the real root.
- **Lock-file deletion deleting a live run's lock.** Ruled out by the rename-aside plus byte-compare protocol in `removeLeftover`; the takeover marker is the only shared artifact, and it is cleared by age with an inode-and-mtime match.
- **`sh`-unsafe remedy lines.** Ruled out: `shellPath` single-quotes anything outside `[A-Za-z0-9._/-]` and escapes embedded single quotes.
- **A syntax break at the reported line-440/450 boundary.** Ruled out: those lines are the closing braces of `writeFileAtomic` and `ensureSymlink`, not an extra brace.

## Next Focus

- Dimension: traceability
- Focus area: the `setKeyOnItem` / `restoreDroppedKeys` contract as a whole, plus the `checklist_evidence` core protocol.
- Reason: finding 1 is a state-round-trip defect whose blast radius depends on which commands are supposed to preserve `keys`. Reading the operation contract for `setKeyOnItem` and the `tasks.md` Verification Checklist settles both the finding's reach and the outstanding core protocol.
- Rotation status: correctness reviewed (this iteration); next unchecked dimension in config order is security, so traceability is taken first because the open P1 depends on it.
- Blocked carry-forward: none.
- Productive carry-forward: path-containment and state-shape reads both yielded evidence; continue at the `planOperation` operation vocabulary.
- Required evidence: `tasks.md` Verification Checklist rows; the `setKeyOnItem` operation shape in `planOperation` (1423); a `pruneEmptyDirs` call-site read to settle the deferred edge case.
- Recovery note: not applicable; this iteration converged normally.

## SCOPE VIOLATIONS

None. No path outside the allowed write list was created, modified, renamed or deleted.

## Verdict

- Binary gates: evidence pass (every active finding carries `file:line`), scope pass (all findings inside the declared target), coverage pass for the one dimension attempted.
- No active P0. Two active P1 and two active P2.
- `hasAdvisories` is not set to a passing state: P1 findings remain open.
- Files written: `review/iterations/iteration-001.md`, `review/deltas/iter-001.jsonl`, `review/deep-review-strategy.md` (in place), and the append-gateway ledger record.

Review verdict: CONDITIONAL
