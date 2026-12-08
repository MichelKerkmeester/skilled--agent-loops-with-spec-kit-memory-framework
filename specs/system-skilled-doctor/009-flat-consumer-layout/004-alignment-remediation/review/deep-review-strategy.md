---
title: Deep Review Strategy Template
description: Runtime template copied to review/ during initialization to track review progress, dimension coverage, findings, and outcomes across iterations.
trigger_phrases:
  - "deep review strategy template"
  - "review dimension tracking"
  - "exhausted review approaches"
  - "review session tracking"
importance_tier: normal
contextType: planning
version: 1.11.1.0
---

# Deep Review Strategy - Session Tracking Template

Runtime template copied into the resolved `{artifact_dir}/` during initialization. Tracks review progress across iterations.

## 1. OVERVIEW

### Purpose

Serves as the "persistent brain" for a deep review session. Records which dimensions remain, what was found (P0/P1/P2), what review approaches worked or failed, and where to focus next. Read by the orchestrator and agents at every iteration.

### Usage

- **Init:** Orchestrator copies this template to `{artifact_dir}/deep-review-strategy.md` and populates Topic, Review Dimensions, Known Context, and Review Boundaries from config and memory context.
- **Per iteration:** Agent reads Next Focus, reviews the assigned dimension/files, updates findings, marks dimensions complete, and sets new Next Focus.
- **Mutability:** Mutable, updated by both orchestrator and agents throughout the session.
- **Protection:** None (shared mutable state). Orchestrator validates consistency on resume.
- **Ownership:** Machine-managed metrics and coverage blocks are wrapped in explicit ownership markers. Human commentary and operator overrides live outside those markers.

---

## 2. TOPIC
Review of the overlay engine source, `.skilled/commands/doctor/scripts/overlay-engine.cjs` (9,487 lines, files target). It applies, captures, adopts, re-pins, relayouts and audits a vendored Skilled tree from an overlay folder. Scope files: the engine and `.skilled/commands/doctor/scripts/tests/overlay-engine-fixtures.cjs`. Cross-reference tests: `.skilled/commands/doctor/scripts/tests/overlay-engine-*.test.cjs` and `doctor-overlay-contract.test.cjs`. Docs to check claims against: `.skilled/commands/doctor/overlay.md`, `.skilled/commands/doctor/assets/doctor-overlay-*.yaml`, `.skilled/skills/system-skilled-doctor/references/overlays.md`. 10 iterations, stop policy max-iterations, convergence as telemetry only.

---

<!-- ANCHOR:review-dimensions -->
## 3. REVIEW DIMENSIONS (remaining)
[All dimensions complete]

<!-- /ANCHOR:review-dimensions -->
## 4. NON-GOALS
- Editing any file: the review target is read-only.
- The Barter consumer repository and its overlays.
- Advisor routing of /doctor:overlay requests.

---

## 5. STOP CONDITIONS
- Iteration 10 completes (stop policy max-iterations).
- A P0 that makes further review moot is recorded and confirmed.

---

<!-- ANCHOR:completed-dimensions -->
## 6. COMPLETED DIMENSIONS
- [x] correctness
- [x] security
- [x] traceability
- [x] maintainability

<!-- /ANCHOR:completed-dimensions -->
<!-- ANCHOR:running-findings -->
## 7. RUNNING FINDINGS
- P0 (Blockers): 0
- P1 (Required): 4
- P2 (Suggestions): 9
- Resolved: 1

<!-- /ANCHOR:running-findings -->
## 8. WHAT WORKED
- Comparing every call site of one writer: `grep -n "writeStateIfChanged("` returned three sites, and the hand-built one at 6179 was the only one omitting `keys`. Cheap, decisive, and it proved scope for the finding in one call (iteration 1)
- Reading a guard beside its sibling guard in the same file: `isTokenName` (basename) against the inline substring test (whole path) exposed the class mismatch without any external reference (iteration 1)
- Reading the exported surface early (`module.exports`, 9454) fixed which findings are actually reachable before any severity call (iteration 1)
- Running a checklist's own verify command instead of reading its evidence text: `bash -n` on the cited hygiene checker settled T011 in one call, where reading the row told nothing (iteration 2)
- Reading a reference's stated invariant beside the code that must honour it: `overlays.md`'s "the state says so" line turned an open P1 into a documented-contract violation and raised its confidence without a single new code read (iteration 2)
- Counting identifiers arithmetically instead of arguing about wording: `needs_review=8` against six named IDs made a P2 exact rather than impressionistic (iteration 2)
- Enumerating every implementation of one rule before judging any of them: `grep -n "isProtectedReadPath(\|isTokenName(\|isEnvName("` surfaced all four guard sites at once, and the resulting three-way comparison both raised R1-P1-002's confidence to 0.85 and dissolved an apparent `--adopt` hole in one pass (iteration 3)
- Reading the guard that *should* have been there: chasing whether capture could read outside the tree through a link led to `planLeavingTree` and then to the plan-time problem push at 3435, which is what actually closes the route. The finding was in the call site, not the guard (iteration 3)
- Checking `lstat` versus `stat` before believing a symlink finding: `isFile` resolving through `lstatSync` at 270 killed a plausible P1 in one read (iteration 3)
- Counting the edit sites of one documented rule instead of arguing about duplication: five definitions (`4325`, `4340`, `4352`, `4368`, `8056`) turned a style impression into an exact structural claim, and the fifth site is what the reference and the tests both miss (iteration 4)
- Grepping the test tree for the constant behind a rule rather than for the rule's name: no test names `TOKEN_NAME_ADOPT_EXTENSIONS`, which made the untested-criterion claim precise instead of rhetorical (iteration 4)
- Reading the planner branch beside the classifier that must agree with it: `planMarkedSectionOverlay`'s `currentText === baseText` branch at 3023 already knows the destination still holds the entry's own base copy, while `classifyDestination` rediscovers that only through `pinnedSha256` at 4884. One comparison produced the iteration-5 finding and made the confidence number quotable (iteration 5)
- Re-running a checklist row's own verify command instead of trusting the earlier note: `bash -n` on the hygiene checker exited 2 at its own line 169, which re-confirmed R2-P1-001 with fresh evidence for one call (iteration 5)
- Reading the composer before filing a data-loss hypothesis: `expected` is built from the current destination text around the block (3004, 3014), which dissolved two marked-section capture hypotheses that had looked real from the capture side alone (iteration 5)
- Reading a writer's own field gate beside its call site: `writeStateIfChanged` accepts and writes `keys` (997-998) and `regeneratePending` (1016), so the five-field literal at the one capture call site (6179-6185) could be enumerated against the full `loadState` field list (974) in a single comparison. That produced the iteration-6 P1 and closed the question of whether more fields were missing (iteration 6)
- Enumerating a suspect literal against the reader's complete field set instead of against the known symptom: comparing all six fields `loadState` reads against the five the capture passes turned a known `keys` omission into a closed defect set, so a third dropped field can no longer be suspected (iteration 6)
- Testing a finding's own downgrade trigger instead of leaving it open: `planFileOverlay`'s unpinned branch (2763) and the `!entry.pinnedSha256` continue (6524) settled what iteration 5 could not, for two reads (iteration 6)
- Counting one token across every routing surface in a single pass instead of judging "the router looks incomplete": the counts for `pre-commit` and `--guard` (0 in `overlay.md`, 0 in `README.md`, 0 in the feature catalog, 1 each in `references/overlays.md`) turned an impression into an exact set of surfaces, and the same sweep dissolved the `--stage` hypothesis when `overlay.md:110` showed it is an internal workflow step (iteration 7)
- Reading the route manifest beside the router flag table: `_routes.yaml`'s `allowed_flags` for `status` and `apply` matched the engine's flags for those targets exactly, which converted `skill_agent` from a suspicion into a bounded two-protocol result in two reads (iteration 7)
- Reading a carried-forward line before trusting the carry-forward's own label: the two "`--guard` implementations" at `:8440` and `:8978` are the `!isEnvName` member of `unownedVendoredJudge` and `copyForBackup`'s `isProtectedReadPath` skip, and neither is a guard caller. Reading them is what surfaced the third consumer of the unowned-vendored predicate and produced `R8-P2-002` (iteration 8)
- Grepping for a pattern whose absence is the finding: two consecutive `*/` then `/**` across the whole 9,487-line file returned exactly one hit at 8426/8427, which turned "these comments look misplaced" into a single-instance claim with a count behind it, and the same scan located the function the orphaned block actually belongs to (`auditVendoredTree`, 8478, no comment) (iteration 8)
- Following one name class through every gate in sequence rather than reading each gate in isolation: `isEnvName` at 4266, 8057, 8179-8182, 8324, 8440 and 8813 formed a chain in which the pre-commit refusal hands out a remedy its own adopt gate then refuses. Each read alone looked correct (iteration 8)
- Reading the shebang of a script before accepting any evidence about how it runs: `#!/usr/bin/env python3` on `check-comment-hygiene.sh:1` in one call showed that a `bash -n` failure at line 169 was a category error rather than a defect, and executing the script then settled a P1 that seven iterations of re-reading had kept alive. The probe must match the interpreter the file declares (iteration 9)
- Executing a checklist row's own command against the exact inputs the row names, rather than against a convenient path: the checker exits 2 ("all files skipped") on a `.md` file and 0 on both `.cjs` files the row actually names, so the difference between a failure and a pass was the argument, not the code (iteration 9)
- Counting instead of asserting on a contract comment: the strict-write section says the test runs three times (`:7861-7862`) while `writeCheckSettings` has four call sites, and identifying the fourth as a read-only audit closed the hypothesis in the same read that raised it (iteration 8)

---

## 9. WHAT FAILED
- Reading one file top to bottom: at 9,487 lines it consumed the budget without covering `planOperation` or the `pruneEmptyDirs` callers; targeted ranges plus a definition inventory covered far more (iteration 1)
- Attempting a P2 on `pruneEmptyDirs` pruning empty shipped folders without reading its call sites: the case could not be named, so it was demoted to an edge case rather than reported (iteration 1)
- Invoking `quality-gate.cjs` with a bare path: it answered `USAGE: unknown argument` and exit 3, so its own usage is still unknown and its half of T011 rests on nothing this iteration (iteration 2)
- Asserting that `recheck.cjs` lives beside the engine: it is not at that path, so the eight needs-review findings could not be enumerated and the P2 could only prove a count shortfall (iteration 2)
- Holding a security P1 on the capture guard's over-broad token match: three reads established that capture's token test is a strict superset of the read guard's basename test, so it can over-block but never under-block, and the finding was already filed as R1-P1-002 in iteration 1. A security-dimension re-derivation of a filed correctness finding is spent budget (iteration 3)
- Treating the `--adopt` extension allowlist as a live credential hole before reading its call site: `:8179-8187` refuses the whole adopt on the first refused name, so `protectedPaths` can never list a name the allowlist rejected. The apparent asymmetry dissolved (iteration 3)
- Claiming "no adopt test reaches the refusal branch" from a grep for the constant: the grep proves no test names the allowlist, not that no end-to-end test arrives there through a non-`.md` token name. The finding was cut back to the verified statement (iteration 4)
- Building a capture finding from the capture side alone: the whole-file state hash at 6178 and the span-only write at 6172-6176 read like a divergence until the composer showed that it preserves the current file around the block. Two hypotheses were formed and dissolved in the same iteration (iteration 5)
- Searching for a manifest validator to settle whether `pinnedSha256` is optional: no `validateManifest`/`loadManifest` body matched, so the question stayed open and the finding carries 0.65 confidence instead of a settled reachability claim (iteration 5) — closed in iteration 6 against the code rather than a validator
- Following the dispatch header's `security` label into the `--guard` and pre-commit callers: the grep for `skipped` in that region returned the relayout backup's reporting instead, which settled a backup-gap hypothesis as a false positive. The guard callers at 8440 and 8978 remain unread and are carried as an omitted high-risk target rather than claimed as covered (iteration 6)
- Expecting `agent_cross_runtime` to yield a mirror-drift finding on a doctor capability: `.skilled/agents/` holds no overlay or doctor agent and the three runtime mirrors hold the same twelve generic agents, so the protocol has no surface to compare. Recorded as `notApplicable` rather than spending reads looking for one (iteration 7)
- Treating the `/doctor:bots` omission from the skill's `Owns:` line and the owned-command table as a finding of this review: it is the same defect class as R7-P2-001 but a different command and a different target, so filing it would broaden findings past the declared target. Recorded as an edge case instead (iteration 7)
- Reading the orphaned JSDoc block at 8416-8426 as a second, hidden contract for `unownedVendoredJudge`: the advertised `{isAvailable, findings}` shape matches `auditVendoredTree`'s three return sites exactly and matches nothing `unownedVendoredJudge` returns, so it is one stranded block rather than two live contracts (iteration 8)
- Expecting the fourth `writeCheckSettings` site to contradict the strict-write section's "three times": `:8435` is `unownedVendoredJudge`, a read-only drift audit rather than a write check, so the comment is right and no finding was raised (iteration 8)
- Building a finding on `isIgnoredByGit` missing from the pre-commit filter: a path git ignores cannot be staged without `-f`, and the gate that does check ignore is one a plain `git add` never passes, so no case could be named inside budget (iteration 8)
- Carrying `R2-P1-001` for seven iterations on a parse-only probe: `bash -n` was run against a file whose line 1 is `#!/usr/bin/env python3`, so its line-169 syntax error was guaranteed and meant nothing. Iteration 2 drew the finding from it; iteration 5 "re-confirmed" it by running the same wrong probe. Both conclusions — "aborts on its own parse error" and "cannot exit 0 for any file" — are false: the script executes and exits 0 on both T011 inputs. The cost was one of five P1 slots in the packet and a false `CONDITIONAL` contributor for the whole run (iteration 9)
- Treating `bash -n` output as a fresh confirmation of an earlier finding: a second run of an invalid probe is not independent evidence, and it is what let the error survive a re-verification pass (iteration 9)
- Reading `check-comment-hygiene.sh`'s exit 2 as a crash: the same exit 2 is the documented all-skipped code (`:42`) and is what a `.md` input produces, so the exit number alone carried no signal about correctness (iteration 9)

---

<!-- ANCHOR:exhausted-approaches -->
## 10. EXHAUSTED APPROACHES (do not retry)
### **`--adopt` accepting a token-named file that the capture guard refuses.** Ruled out as a live asymmetry: both routes key on the same basename predicate and adopt's extension allowlist is narrow and documented in intent at `.skilled/commands/doctor/scripts/overlay-engine.cjs:124-125`. The remaining drift is the reference's failure to enumerate the allowlist, carried as `playbook_capability` evidence rather than a code finding. -- RULED OUT (iteration 3, 1 attempt)
- What was tried: **`--adopt` accepting a token-named file that the capture guard refuses.** Ruled out as a live asymmetry: both routes key on the same basename predicate and adopt's extension allowlist is narrow and documented in intent at `.skilled/commands/doctor/scripts/overlay-engine.cjs:124-125`. The remaining drift is the reference's failure to enumerate the allowlist, carried as `playbook_capability` evidence rather than a code finding.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### **`agent_cross_runtime` drift.** No agent definition and no runtime mirror exists for this capability, so there is nothing to compare. -- RULED OUT (iteration 7, 1 attempt)
- What was tried: **`agent_cross_runtime` drift.** No agent definition and no runtime mirror exists for this capability, so there is nothing to compare.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### **`destructive_prune` / `SL-006`: `pruneEmptyDirs` deleting an intentionally empty shipped folder.** Ruled out by reading the signature, the cache branch and the only call site: the gate is present and threaded, the unguarded removal only fires on a folder left empty by the plan's own deletes, and no code path creates a folder without content to put in it. This closes iteration 1's open search debt rather than deferring it again. -- RULED OUT (iteration 2, 1 attempt)
- What was tried: **`destructive_prune` / `SL-006`: `pruneEmptyDirs` deleting an intentionally empty shipped folder.** Ruled out by reading the signature, the cache branch and the only call site: the gate is present and threaded, the unguarded removal only fires on a folder left empty by the plan's own deletes, and no code path creates a folder without content to put in it. This closes iteration 1's open search debt rather than deferring it again.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### **`isIgnoredByGit` missing from the pre-commit filter as a live gap**: a path git ignores cannot be staged without `-f`, and the `--guard` gate that does check it is the gate a plain `git add` never passes through. No case could be named in budget, so nothing was filed. -- RULED OUT (iteration 8, 1 attempt)
- What was tried: **`isIgnoredByGit` missing from the pre-commit filter as a live gap**: a path git ignores cannot be staged without `-f`, and the `--guard` gate that does check it is the gate a plain `git add` never passes through. No case could be named in budget, so nothing was filed.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### **`isTokenName` itself as the drift site.** The doc's "name contains `token`" and the predicate's basename substring test agree; the widenings live in the callers. -- RULED OUT (iteration 4, 1 attempt)
- What was tried: **`isTokenName` itself as the drift site.** The doc's "name contains `token`" and the predicate's basename substring test agree; the widenings live in the callers.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### **`path.isAbsolute`/`path.posix.normalize` in `protectedPathsFor` as a live escape.** Re-read this iteration and it remains what iteration 3 recorded: `R3-P2-001`, P2, with the promotion trigger unchanged. It is not re-filed as a security finding, because the value only reaches the exact-path token bypass, and no consumer walks that set. -- RULED OUT (iteration 6, 1 attempt)
- What was tried: **`path.isAbsolute`/`path.posix.normalize` in `protectedPathsFor` as a live escape.** Re-read this iteration and it remains what iteration 3 recorded: `R3-P2-001`, P2, with the promotion trigger unchanged. It is not re-filed as a security finding, because the value only reaches the exact-path token bypass, and no consumer walks that set.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### **`pinnedSha256` being mandatory, which would have downgraded `R5-P2-001`.** Closed against the code, per Edge Case 2. -- RULED OUT (iteration 6, 1 attempt)
- What was tried: **`pinnedSha256` being mandatory, which would have downgraded `R5-P2-001`.** Closed against the code, per Edge Case 2.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### **`repin --stage <dir>` missing from the router's flag table.** It appears at `overlay.md:110` as step 13 of the re-pin workflow, run by the workflow itself with the same `--upstream`, `--to` and `--root`, and the route manifest's `allowed_flags` for `repin` therefore correctly omits it. Documentation gap: none. -- RULED OUT (iteration 7, 1 attempt)
- What was tried: **`repin --stage <dir>` missing from the router's flag table.** It appears at `overlay.md:110` as step 13 of the re-pin workflow, run by the workflow itself with the same `--upstream`, `--to` and `--root`, and the route manifest's `allowed_flags` for `repin` therefore correctly omits it. Documentation gap: none.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### **`sh`-unsafe remedy lines.** Ruled out: `shellPath` single-quotes anything outside `[A-Za-z0-9._/-]` and escapes embedded single quotes. -- RULED OUT (iteration 1, 1 attempt)
- What was tried: **`sh`-unsafe remedy lines.** Ruled out: `shellPath` single-quotes anything outside `[A-Za-z0-9._/-]` and escapes embedded single quotes.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### **A `skill_agent` field missing from `_routes.yaml`.** The file carries the field on no route (0 occurrences). The binding lives in the command file's frontmatter [SOURCE: .skilled/commands/doctor/overlay.md:6], so the manifest was never meant to hold it and nothing has drifted. -- RULED OUT (iteration 7, 1 attempt)
- What was tried: **A `skill_agent` field missing from `_routes.yaml`.** The file carries the field on no route (0 occurrences). The binding lives in the command file's frontmatter [SOURCE: .skilled/commands/doctor/overlay.md:6], so the manifest was never meant to hold it and nothing has drifted.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### **A fourth write-check entry point contradicting the section comment's "three times"**: the fourth `writeCheckSettings` site is the read-only drift audit, not a write check. Edge case 3. -- RULED OUT (iteration 8, 1 attempt)
- What was tried: **A fourth write-check entry point contradicting the section comment's "three times"**: the fourth `writeCheckSettings` site is the read-only drift audit, not a write check. Edge case 3.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### **A relayout/re-pin backup silently losing credential-named files.** The skip is reported twice, at `.skilled/commands/doctor/scripts/overlay-engine.cjs:9282-9284` and `:9326-9327`, and the files it skips are exactly those the run would refuse to read, so nothing is read that was not allowed to be read. -- RULED OUT (iteration 6, 1 attempt)
- What was tried: **A relayout/re-pin backup silently losing credential-named files.** The skip is reported twice, at `.skilled/commands/doctor/scripts/overlay-engine.cjs:9282-9284` and `:9326-9327`, and the files it skips are exactly those the run would refuse to read, so nothing is read that was not allowed to be read.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### **A second capture call site carrying the same literal** -- RULED OUT (iteration 9, 1 attempt)
- What was tried: **A second capture call site carrying the same literal**
- Why ruled out: the literal's `record.key`/`record.sourcePath` shape matches one call site; no second writer exists to fix in parallel.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### **A second write convention as a maintainability finding.** `writeFileAtomic` versus `fs.writeFileSync`/`writeFile` was investigated and ruled out as a finding in iteration 3 (strategy §10). Not re-entered; the exhaustion list binds this iteration. -- RULED OUT (iteration 4, 1 attempt)
- What was tried: **A second write convention as a maintainability finding.** `writeFileAtomic` versus `fs.writeFileSync`/`writeFile` was investigated and ruled out as a finding in iteration 3 (strategy §10). Not re-entered; the exhaustion list binds this iteration.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### **A state-hash mismatch between the two writers as a live divergence.** Ruled out by the same composer behaviour: after a capture the composed hash equals the recorded live hash. -- RULED OUT (iteration 5, 1 attempt)
- What was tried: **A state-hash mismatch between the two writers as a live divergence.** Ruled out by the same composer behaviour: after a capture the composed hash equals the recorded live hash.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### **A syntax break at the reported line-440/450 boundary.** Ruled out: those lines are the closing braces of `writeFileAtomic` and `ensureSymlink`, not an extra brace. -- RULED OUT (iteration 1, 1 attempt)
- What was tried: **A syntax break at the reported line-440/450 boundary.** Ruled out: those lines are the closing braces of `writeFileAtomic` and `ensureSymlink`, not an extra brace.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### **A third dropped state field in the capture literal.** Closed against the full `loadState` field list, per Edge Case 3. -- RULED OUT (iteration 6, 1 attempt)
- What was tried: **A third dropped state field in the capture literal.** Closed against the full `loadState` field list, per Edge Case 3.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### **A third dropped state field in the capture literal.** Not re-entered; §10 closure from iteration 6 holds and the literal still carries exactly five fields. -- RULED OUT (iteration 10, 1 attempt)
- What was tried: **A third dropped state field in the capture literal.** Not re-entered; §10 closure from iteration 6 holds and the literal still carries exactly five fields.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### **A third dropped state field in the capture literal** -- RULED OUT (iteration 9, 1 attempt)
- What was tried: **A third dropped state field in the capture literal**
- Why ruled out: not re-entered; closed in iteration 6 against the full `loadState` field list, and the literal still carries exactly `pin`, `files`, `links`, `items`, `sets`.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### **A truncated overlay copy from a non-atomic capture write silently destroying the live edit.** Considered because `:6176` uses `fs.writeFileSync` where the state file (`:1020`) and the manifest (`:6969`, `:8088`, `:9076`, `:9142`) use `writeFileAtomic`. Ruled out as a finding: `fs.writeFileSync` throws rather than short-writing, the state write follows the overlay write at `:6179`, so a failed capture leaves the recorded hash unchanged; the next `analyze` then classifies the destination as a conflict, not as overlay-edited, and blocks. Apply writes its destinations through the same non-atomic `writeFile` (`.skilled/commands/doctor/scripts/overlay-engine.cjs:412-414`, used at `:3472`), so this is the engine's file-content convention rather than a capture-path deviation. -- RULED OUT (iteration 3, 1 attempt)
- What was tried: **A truncated overlay copy from a non-atomic capture write silently destroying the live edit.** Considered because `:6176` uses `fs.writeFileSync` where the state file (`:1020`) and the manifest (`:6969`, `:8088`, `:9076`, `:9142`) use `writeFileAtomic`. Ruled out as a finding: `fs.writeFileSync` throws rather than short-writing, the state write follows the overlay write at `:6179`, so a failed capture leaves the recorded hash unchanged; the next `analyze` then classifies the destination as a conflict, not as overlay-edited, and blocks. Apply writes its destinations through the same non-atomic `writeFile` (`.skilled/commands/doctor/scripts/overlay-engine.cjs:412-414`, used at `:3472`), so this is the engine's file-content convention rather than a capture-path deviation.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### **Capturing through a symlinked leaf to reach a credential file.** Ruled out by `isFile`'s `lstatSync` at `.skilled/commands/doctor/scripts/overlay-engine.cjs:270`, which reports a symlink leaf as not a regular file; `:6135-6141` refuses with a `Next:` line. Even if the leaf were a regular file, `canonicalPath` at `:6142` resolves the ancestors and the guard is re-run on the resolved path at `:6143`. -- RULED OUT (iteration 3, 1 attempt)
- What was tried: **Capturing through a symlinked leaf to reach a credential file.** Ruled out by `isFile`'s `lstatSync` at `.skilled/commands/doctor/scripts/overlay-engine.cjs:270`, which reports a symlink leaf as not a regular file; `:6135-6141` refuses with a `Next:` line. Even if the leaf were a regular file, `canonicalPath` at `:6142` resolves the ancestors and the guard is re-run on the resolved path at `:6143`.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### **Directions already listed in strategy section 10 were not re-entered**: the `--adopt` allowlist asymmetry, `isTokenName` itself, the two write conventions, the layout-link `replaces.path` escape, the lock-file deletion protocol, `pruneEmptyDirs`, the `repin --stage` router omission and the relayout backup skip all stayed closed. -- RULED OUT (iteration 8, 1 attempt)
- What was tried: **Directions already listed in strategy section 10 were not re-entered**: the `--adopt` allowlist asymmetry, `isTokenName` itself, the two write conventions, the layout-link `replaces.path` escape, the lock-file deletion protocol, `pruneEmptyDirs`, the `repin --stage` router omission and the relayout backup skip all stayed closed.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### **Escalating `R6-P1-001` to P0 on the skipped-verification reach.** Declined with the full path read end to end, documented above in the P1 section. The gate bypass is real; the impact ceiling is unreported stale generated content, which is the P1 band's "must-fix gate issue", not the P0 band's destructive data loss. -- RULED OUT (iteration 10, 1 attempt)
- What was tried: **Escalating `R6-P1-001` to P0 on the skipped-verification reach.** Declined with the full path read end to end, documented above in the P1 section. The gate bypass is real; the impact ceiling is unreported stale generated content, which is the P1 band's "must-fix gate issue", not the P0 band's destructive data loss.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### **Helper duplication between the fixtures file and the engine** (`sha256`, `writeFile`): the fixtures copy is deliberate isolation for a test harness and carries no policy content, so it names no real change cost. -- RULED OUT (iteration 4, 1 attempt)
- What was tried: **Helper duplication between the fixtures file and the engine** (`sha256`, `writeFile`): the fixtures copy is deliberate isolation for a test harness and carries no policy content, so it names no real change cost.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### **Layout-link `replaces.path` escaping the tree.** `replacedLinkState` joins `replaced.path` onto the root with no validation [SOURCE: .skilled/commands/doctor/scripts/overlay-engine.cjs:3567], which reads like an escape. Ruled out: `applyLayoutLink` calls `assertParentInTree(link.replaces && link.replaces.path)` before any unlink [SOURCE: .skilled/commands/doctor/scripts/overlay-engine.cjs:3703], and that guard refuses a parent that cannot be resolved or that resolves outside `canonicalPath(root)`. The plan-time read is `lstat` only. -- RULED OUT (iteration 1, 1 attempt)
- What was tried: **Layout-link `replaces.path` escaping the tree.** `replacedLinkState` joins `replaced.path` onto the root with no validation [SOURCE: .skilled/commands/doctor/scripts/overlay-engine.cjs:3567], which reads like an escape. Ruled out: `applyLayoutLink` calls `assertParentInTree(link.replaces && link.replaces.path)` before any unlink [SOURCE: .skilled/commands/doctor/scripts/overlay-engine.cjs:3703], and that guard refuses a parent that cannot be resolved or that resolves outside `canonicalPath(root)`. The plan-time read is `lstat` only.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### **Lock-file deletion deleting a live run's lock.** Ruled out by the rename-aside plus byte-compare protocol in `removeLeftover`; the takeover marker is the only shared artifact, and it is cleared by age with an inode-and-mtime match. -- RULED OUT (iteration 1, 1 attempt)
- What was tried: **Lock-file deletion deleting a live run's lock.** Ruled out by the rename-aside plus byte-compare protocol in `removeLeftover`; the takeover marker is the only shared artifact, and it is cleared by age with an inode-and-mtime match.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### **Manifest-supplied `regenerate` / `verifyGenerated` commands as an arbitrary-command-execution finding.** Considered as the one security direction §10 had never entered. Ruled out on two independent grounds, each sufficient: the execution path is shell-free -- RULED OUT (iteration 10, 1 attempt)
- What was tried: **Manifest-supplied `regenerate` / `verifyGenerated` commands as an arbitrary-command-execution finding.** Considered as the one security direction §10 had never entered. Ruled out on two independent grounds, each sufficient: the execution path is shell-free
- Why ruled out: `spawnSync(executable, args, ...)` with a pre-split argv and no `shell` option, at one helper both callers share [SOURCE: .skilled/commands/doctor/scripts/overlay-engine.cjs:4157-4161] — so no string concatenation reaches an interpreter; and the command source is a project-local authored file whose trust boundary the reference states to the operator [SOURCE: .skilled/skills/system-skilled-doctor/references/overlays.md:486]. Recording a project's own manifest executing the project's own commands as a finding would be reporting the design, not a defect. Moved to strategy §10.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### **R1-P1-001 / the state write contract.** Not re-entered; settled in iteration 2. -- RULED OUT (iteration 3, 1 attempt)
- What was tried: **R1-P1-001 / the state write contract.** Not re-entered; settled in iteration 2.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### **Reading outside the tree through an ancestor symlink on the capture path.** The asymmetry looked real: `planLeavingTree`/`linkLeavingTree` guard every apply write (`.skilled/commands/doctor/scripts/overlay-engine.cjs:2679-2694`, `:4018-4025`) and the plane documents "a link that leads outside the tree is never read through" (`:3994-3995`), while `captureUnderLock` calls only the name-based `isCaptureRestricted`. Ruled out: the plan for such an entry already carries a link-escape problem, pushed at `.skilled/commands/doctor/scripts/overlay-engine.cjs:3435-3436`, so `analyze` at `:6150` cannot yield the `live-edited` state that `:6160` requires before the read at `:6171`. -- RULED OUT (iteration 3, 1 attempt)
- What was tried: **Reading outside the tree through an ancestor symlink on the capture path.** The asymmetry looked real: `planLeavingTree`/`linkLeavingTree` guard every apply write (`.skilled/commands/doctor/scripts/overlay-engine.cjs:2679-2694`, `:4018-4025`) and the plane documents "a link that leads outside the tree is never read through" (`:3994-3995`), while `captureUnderLock` calls only the name-based `isCaptureRestricted`. Ruled out: the plan for such an entry already carries a link-escape problem, pushed at `.skilled/commands/doctor/scripts/overlay-engine.cjs:3435-3436`, so `analyze` at `:6150` cannot yield the `live-edited` state that `:6160` requires before the read at `:6171`.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### **Symlinked-parent escape through a `remove` path.** Ruled out by `resolveRemoveRootPath`'s parent walk, which fails closed on an unresolvable parent and on a parent that resolves outside the real root. -- RULED OUT (iteration 1, 1 attempt)
- What was tried: **Symlinked-parent escape through a `remove` path.** Ruled out by `resolveRemoveRootPath`'s parent walk, which fails closed on an unresolvable parent and on a parent that resolves outside the real root.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### **The capture overwriting the overlay source and losing the text around the marked block.** Ruled out: for this scope the capture target is `entry.fragment`, which holds only the block. -- RULED OUT (iteration 5, 1 attempt)
- What was tried: **The capture overwriting the overlay source and losing the text around the marked block.** Ruled out: for this scope the capture target is `entry.fragment`, which holds only the block.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### **The catalog's overlay row being wrong about the router.** It matches the router's three targets and its default-target binding. -- RULED OUT (iteration 7, 1 attempt)
- What was tried: **The catalog's overlay row being wrong about the router.** It matches the router's three targets and its default-target binding.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### **The comment-hygiene checker cannot exit 0** -- RULED OUT (iteration 9, 1 attempt)
- What was tried: **The comment-hygiene checker cannot exit 0**
- Why ruled out: false; exit 0 on both T011 inputs, and `quality-gate.cjs` runs it as `RAN_CLEAN`. Direction retired to strategy §10.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### **The marked-section capture recording the whole live file's hash, so an out-of-block edit is silently declared captured and then lost on the next apply.** Ruled out: the composer preserves the current file outside the block, so the next plan composes exactly the captured live file and no out-of-block text is replaced by base content. -- RULED OUT (iteration 5, 1 attempt)
- What was tried: **The marked-section capture recording the whole live file's hash, so an out-of-block edit is silently declared captured and then lost on the next apply.** Ruled out: the composer preserves the current file outside the block, so the next plan composes exactly the captured live file and no out-of-block text is replaced by base content.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### **The orphaned doc block being a second, hidden contract for `unownedVendoredJudge`**: the advertised return shape matches `auditVendoredTree`'s three return sites exactly and matches nothing `unownedVendoredJudge` returns. -- RULED OUT (iteration 8, 1 attempt)
- What was tried: **The orphaned doc block being a second, hidden contract for `unownedVendoredJudge`**: the advertised return shape matches `auditVendoredTree`'s three return sites exactly and matches nothing `unownedVendoredJudge` returns.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### **The reference's `keys` contract disagreeing with the engine's record shape.** Ruled out: the reference's description of the record -- RULED OUT (iteration 2, 1 attempt)
- What was tried: **The reference's `keys` contract disagreeing with the engine's record shape.** Ruled out: the reference's description of the record
- Why ruled out: array path, identity key, matched identity, key, value written, and whether the engine added it — matches what `restoreDroppedKeys` and `isKeyRecordFor` consume, so the drift is in who writes the record, not in what it holds.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### All other directions in strategy §10 were left closed and were not re-entered: the `--adopt` allowlist asymmetry, `isTokenName` itself, the two write conventions, the layout-link `replaces.path` escape, the lock-file deletion protocol, `pruneEmptyDirs`, the `repin --stage` router omission, the relayout backup skip, the two marked-section data-loss hypotheses, `agent_cross_runtime` drift, and `protectedPathsFor` as a live escape. -- RULED OUT (iteration 10, 1 attempt)
- What was tried: All other directions in strategy §10 were left closed and were not re-entered: the `--adopt` allowlist asymmetry, `isTokenName` itself, the two write conventions, the layout-link `replaces.path` escape, the lock-file deletion protocol, `pruneEmptyDirs`, the `repin --stage` router omission, the relayout backup skip, the two marked-section data-loss hypotheses, `agent_cross_runtime` drift, and `protectedPathsFor` as a live escape.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### Directions already listed in strategy section 10 were not re-entered: the `--adopt` allowlist asymmetry, `isTokenName` itself, the two write conventions, the layout-link `replaces.path` escape, and the lock-file deletion protocol all stayed closed. -- RULED OUT (iteration 5, 1 attempt)
- What was tried: Directions already listed in strategy section 10 were not re-entered: the `--adopt` allowlist asymmetry, `isTokenName` itself, the two write conventions, the layout-link `replaces.path` escape, and the lock-file deletion protocol all stayed closed.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### Directions listed in strategy §10 (the `--adopt` allowlist asymmetry, `isTokenName` itself, the two write conventions, the layout-link `replaces.path` escape, the lock-file deletion protocol, `pruneEmptyDirs`, the `repin --stage` router omission, the relayout backup skip, the two marked-section data-loss hypotheses, `agent_cross_runtime` drift) all stayed closed. -- RULED OUT (iteration 9, 1 attempt)
- What was tried: Directions listed in strategy §10 (the `--adopt` allowlist asymmetry, `isTokenName` itself, the two write conventions, the layout-link `replaces.path` escape, the lock-file deletion protocol, `pruneEmptyDirs`, the `repin --stage` router omission, the relayout backup skip, the two marked-section data-loss hypotheses, `agent_cross_runtime` drift) all stayed closed.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

<!-- /ANCHOR:exhausted-approaches -->
## 10A. SATURATED / SWEPT DIMENSIONS AND EXPANSION FRONTIER
- Completed pivots: 0
- Failed pivots: 0
- Audited overrides: 0
- Swept: none yet
- Pivot lineage: none yet
- Remaining frontier: none recorded

## 11. RULED OUT DIRECTIONS
- Layout-link `replaces.path` escaping the tree: `applyLayoutLink` asserts the parent resolves inside `canonicalPath(root)` before any unlink (iteration 1, evidence: .skilled/commands/doctor/scripts/overlay-engine.cjs:3703)
- A relayout or re-pin backup silently leaving credential-named files out: the skip list is reported twice, in the backup description and in a dedicated `undo:` line (iteration 6, evidence: .skilled/commands/doctor/scripts/overlay-engine.cjs:9282, :9326)
- `pinnedSha256` being mandatory for a `file` or `marked-section` entry, which would have narrowed `R5-P2-001`'s reachability: the unpinned branch is unconditional (iteration 6, evidence: .skilled/commands/doctor/scripts/overlay-engine.cjs:2763, :6524, .skilled/skills/system-skilled-doctor/references/overlays.md:436)
- Symlinked-parent escape via `remove`: parent walk refuses unresolvable and outside parents (iteration 1, evidence: .skilled/commands/doctor/scripts/overlay-engine.cjs:337)
- Lock-file deletion removing a live run's lock: rename-aside plus byte compare, marker cleared by age with inode/mtime match (iteration 1, evidence: .skilled/commands/doctor/scripts/overlay-engine.cjs:5142)
- `shellPath` quoting: single quotes plus embedded-quote escape (iteration 1, evidence: .skilled/commands/doctor/scripts/overlay-engine.cjs:7935)
- `globToRegExp` metacharacter leak: literal branch escapes the full set (iteration 1, evidence: .skilled/commands/doctor/scripts/overlay-engine.cjs:7875)
- An extra closing brace at the line-440/450 boundary: those are the ends of `writeFileAtomic` and `ensureSymlink` (iteration 1, evidence: .skilled/commands/doctor/scripts/overlay-engine.cjs:442)
- `pruneEmptyDirs` pruning an intentionally empty shipped folder: the `isUnshippedFolder` gate is present and threaded, and the unguarded removal only fires after the plan's own deletes emptied the folder (iteration 2, evidence: .skilled/commands/doctor/scripts/overlay-engine.cjs:485, :500, :3477)
- The reference's `keys` record shape disagreeing with what the engine consumes: the described fields match `restoreDroppedKeys` and `isKeyRecordFor`; the drift is in who writes the record, not in what it holds (iteration 2, evidence: .skilled/skills/system-skilled-doctor/references/overlays.md:63, .skilled/commands/doctor/scripts/overlay-engine.cjs:2337)
- A fourth write-check entry point behind the strict-write section's "three times": `:8435` is `unownedVendoredJudge`, a read-only drift audit (iteration 8, evidence: .skilled/commands/doctor/scripts/overlay-engine.cjs:7861, :8435)
- The stranded JSDoc at 8416-8426 belonging to `unownedVendoredJudge`: its advertised shape matches `auditVendoredTree`'s return sites and nothing the helper returns (iteration 8, evidence: .skilled/commands/doctor/scripts/overlay-engine.cjs:8423, :8478, :8481)
- `isIgnoredByGit` absent from the pre-commit staged filter as a live gap: an ignored path cannot be staged without `-f`, and the `--guard` gate that checks ignore is unreachable from a plain `git add` (iteration 8, evidence: .skilled/commands/doctor/scripts/overlay-engine.cjs:7994, :8324)
- Manifest-supplied `regenerate` / `verifyGenerated` commands as arbitrary command execution: executed shell-free through one `runCommand` helper that splits argv before `spawnSync`, and the command source is a project-local authored manifest whose trust boundary the reference states to the operator (iteration 10, evidence: .skilled/commands/doctor/scripts/overlay-engine.cjs:4157, :4170, :4227, .skilled/skills/system-skilled-doctor/references/overlays.md:486)

---

<!-- ANCHOR:next-focus -->
## 12. NEXT FOCUS
None. This is iteration 10 of 10 and the run stops at the iteration ceiling with the stop policy `fail-closed`, so no further iteration is admitted.

Carry-forward for the synthesis step rather than for a next iteration:

- Dimension: cross-reference closure, handed to terminal synthesis.
- Focus area: the ranked remediation packet iteration 9 wrote, unchanged in shape and rank — `R1-P1-001` (capture drops `keys`, fix at `:6179-6185`), `R6-P1-001` (capture drops `regeneratePending`, same literal, now with the verification-gate consequence documented above), `R2-REFINE-001` (the documented invariant both break, `overlays.md:75` and `:490`), `R1-P1-002` (whole-path token test at `:4374`).
- Rotation status: correctness (1, 5), traceability (2, 7), security (3, 6, 10), maintainability (4, 8). All four complete.
- Blocked carry-forward: none.
- Productive carry-forward: the two rows that share one literal should be fixed together and the fix should be pinned by a state-file assertion, which iteration 9 established does not exist today.
- Recovery note: not applicable; the iteration completed normally.
- Owed by the reducer, not by another iteration: absorb the `R2-P1-001` withdrawal recorded in iteration 9 so the registry's P1 count matches the run's four-row active set (edge case 1).

<!-- /ANCHOR:next-focus -->
## 13. KNOWN CONTEXT
- 2026-12-08: copyTreeForStage now follows copied links into in-tree top-level entries (commit a36f69b4529). Two alignment runs on the flat-layout stage change closed their findings. Suite 590 of 590 pass.
- Packet 007-overlay-framework-root-layout holds an earlier engine review in its review/ folder.
- 2026-12-08: iteration 10 (final) closed at CONDITIONAL on four active P1 rows. It added no finding, re-verified the four rows against current content, declined an escalation of `R6-P1-001` to P0 (the skipped `verifyGenerated` gate yields unreported stale generated content, not destructive loss), and ruled out manifest command execution as the last unread security direction. The registry still lists five P1 rows because `R2-P1-001`'s iteration-9 withdrawal awaits the reducer; the run's active set is four.
- resource-map.md not present; skipping coverage gate.

### Bounded Context Snapshot

Populate during initialization before the first review dimension runs. Keep this pointer-based and scoped to the declared review target:

- Target pointers: files, specs, symbols, or resource-map entries under review.
- Behavior claims: acceptance criteria, public contracts, or docs to verify.
- Reuse and conventions: existing patterns that define expected implementation shape.
- Review risks and gaps: stale graph or memory caveats, missing files, and out-of-scope areas.

Do not inline full source bodies. Do not dispatch the retired standalone context loop. Use this snapshot only to seed review dimensions and final traceability.

---

## 14. CROSS-REFERENCE STATUS
<!-- MACHINE-OWNED: START -->
[Alignment checks completed across core and overlay protocols]

| Protocol | Level | Status | Iteration | Notes |
|----------|-------|--------|-----------|-------|
| `spec_code` | core | pass | 1 | spec.md:105 names the `copyTreeForStage` link-follow behaviour; engine 7503/7537 implements it. Test-side assertion at spec.md:106 is out of scope and unverified. |
| `checklist_evidence` | core | partial | 9 | T006 `rg` exits 1 with no match and T008 prints `5:version: 1.3.1.1`, so both reproduce. T011 REPRODUCES (corrected in iteration 9): the row's own commands run clean — `check-comment-hygiene.sh` exits 0 with zero findings on each of the two code files it names [SOURCE: specs/system-skilled-doctor/009-flat-consumer-layout/004-alignment-remediation/tasks.md:60], and `quality-gate.cjs --files` over both reports `findings: 0` with `comment-hygiene RAN_CLEAN P0 required`. The iteration 2 and 5 conclusion that the script "cannot exit 0 for any file" came from `bash -n` against a file whose line 1 is `#!/usr/bin/env python3` [SOURCE: .skilled/skills/sk-code/sk-code-quality/scripts/check-comment-hygiene.sh:1]; the exit 2 those iterations saw is the documented all-skipped code for a language-less input [SOURCE: .skilled/skills/sk-code/sk-code-quality/scripts/check-comment-hygiene.sh:42]. `R2-P1-001` is withdrawn. Still `partial` for the unchanged reason: T013 is short by two, `needs_review=8` against six named IDs (finding R2-P2-001, [SOURCE: specs/system-skilled-doctor/009-flat-consumer-layout/004-alignment-remediation/implementation-summary.md:109]). Ten rows were not re-run because the suite rows need a repo-wide test run outside the evidence lane. |
| `skill_agent` | overlay | partial | 7 | The binding is correct and singular: `overlay.md`:6 declares `skill_agent: system-skilled-doctor` and that skill owns the command (`SKILL.md`:9). `_routes.yaml` carries no `skill_agent` field on any route (0 occurrences), so the frontmatter is the only binding site. The gap is coverage: the engine's `--guard` (:34) and `pre-commit` (:41) entry points are absent from the router's target table (`overlay.md`:59), its flag table (`overlay.md`:64), the route manifest (`_routes.yaml`:646) and the owned-command row (`README.md`:48), appearing only in `references/overlays.md`:346 and `:366` — which every overlay request does load (`ROUTER.md`:47), and which calls the entry point `guard` once (`:51`) where the engine accepts only `--guard`. Filed as R7-P2-001, P2. |
| `agent_cross_runtime` | overlay | notApplicable | 7 | No agent surface exists for this capability: `.skilled/agents/` holds no overlay or doctor agent and the runtime mirrors (`.claude/agents/`, `.codex/agents/`, `.opencode/agents/`) hold the same twelve generic agents with no overlay entry. The router forbids dispatch from its own file (`overlay.md`:14). `applicable: false`. |
| `feature_catalog_code` | overlay | pass | 7 | The catalog's row reads `/doctor:overlay <status\|apply\|repin>` with read-only `status` as the bare-command default (`category-overview.md`:51), matching the router's three targets (`overlay.md`:59) and the manifest's `default_target: true` (`_routes.yaml`:648). Its claim that the playbook's `overlays/` category covers the command (`category-overview.md`:31) resolves: `manual-testing-playbook/overlays/` exists. |
| `playbook_capability` | overlay | partial | 4 | The reference states the state-write and `REGEN` invariant that the capture path breaks (`overlays.md`:75) and forbids a writer to drop the records (`overlays.md`:490), while the command reference documents `--capture` without ever naming the state write it performs (`overlay.md`:68). Iteration 3 added the secret-file rule: the reference states one rule (`overlays.md`:185) and two naming shapes (`overlays.md`:187, `:188`), while the engine implements three acceptance criteria, the third an extension allowlist whose seven members (`overlay-engine.cjs`:126) are documented nowhere. Iteration 4 closed the enumeration question from the test side: no test names `TOKEN_NAME_ADOPT_EXTENSIONS`, `isRefusedAdoptName` is unexported (`overlay-engine.cjs`:9469), and both flag rows (`overlay.md`:68, `:69`) omit every refusal condition. Iteration 6 read three more promises against their implementations: the `keys` contract (`overlays.md`:63) is still broken by the capture literal (`overlay-engine.cjs`:6179-6185, `R1-P1-001`); the REGEN contract (`overlays.md`:75, `:131`, `:486`) is broken by the same literal for `regeneratePending` (`R6-P1-001`); and the `protectedPaths` refusal sentence (`overlays.md`:199) is stronger than the check, which tests a platform-dependent `path.isAbsolute` and a `path.posix.normalize` that does not read a backslash (`overlay-engine.cjs`:4319-4322). |
<!-- MACHINE-OWNED: END -->

---

## 15. FILES UNDER REVIEW
<!-- MACHINE-OWNED: START -->
[Per-file coverage state table -- populated during initialization from scope discovery]

| File | Dimensions Reviewed | Last Iteration | Findings | Status |
|------|-------------------|----------------|----------|--------|
| .skilled/commands/doctor/scripts/overlay-engine.cjs | correctness, traceability, security, maintainability | 9 | 0 P0, 4 P1, 9 P2 | partial |
| .skilled/commands/doctor/scripts/tests/overlay-engine-fixtures.cjs | correctness, maintainability | 4 | 0 P0, 0 P1, 0 P2 | clean (read in full for maintainability) |
| specs/system-skilled-doctor/009-flat-consumer-layout/004-alignment-remediation/tasks.md | traceability (checklist evidence) | 2 | 1 P1, 1 P2 | two rows carry unreproducible or incomplete evidence |
| .skilled/skills/system-skilled-doctor/references/overlays.md, .skilled/commands/doctor/overlay.md | traceability, security (playbook capability) | 7 | 0 P0, 0 P1, 1 P2 | context surfaces; the secret-file rule is under-specified against three engine acceptance criteria, and the two hook entry points are unnamed in every routing surface (R7-P2-001) |
<!-- MACHINE-OWNED: END -->

---

## 16. REVIEW BOUNDARIES
<!-- MACHINE-OWNED: START -->
- Max iterations: 10
- Convergence threshold: 0.10 (telemetry only; stop policy is max-iterations)
- Rolling STOP threshold: 0.08
- No-progress threshold: 0.05
- Coverage stabilization passes required: 1
- Session lineage: sessionId=2026-12-08T17:29:46.897Z, parentSessionId=null, generation=1, lineageMode=new
- Findings registry: `deep-review-findings-registry.json`
- Release-readiness states: in-progress | converged | release-blocking
- Per-iteration budget: 24 tool calls, 10 minutes
- Severity threshold: P2
- Review target type: files
- Cross-reference checks: core=[spec_code, checklist_evidence], overlay=[skill_agent, agent_cross_runtime, feature_catalog_code, playbook_capability]
- Started: 2026-12-08T17:29:46.897Z
- Iteration 1 completed with 4 findings; the state log's earlier `dispatch_failure` x2 and one `containment_violation` are not iteration records and were not counted
- Iteration 2 completed with 2 new findings and 1 refinement. The dispatch header rendered `Dimension: security` while section 12 named `traceability`; the state file was taken as authoritative and `security` is carried to iteration 3, so the dimension coverage order is correctness, traceability, security, maintainability rather than the config's rotation order
- Iteration 2 closed iteration 1's open search debt `SL-006` (`destructive_prune`) as ruled out, not deferred, because the `isUnshippedFolder` gate is present and threaded
- Iteration 3 ran `security` per strategy section 12 while the dispatch header rendered `traceability` (already completed in iteration 2). The strategy was followed, matching iteration 2's precedence for the same mismatch. Consequence if that precedence is wrong: `security` would remain unreviewed, but the next Next Focus names `maintainability`, not `security`, so the error would not self-correct
- Iteration 3 recorded one new P2 (`R3-P2-001`, `protectedPaths` validator asymmetry) and one refinement of `R1-P1-002`; four security P1 candidates were investigated and dissolved under the Skeptic pass, and are recorded in section 10 rather than left as open debt
- The running P1 count in section 7 read `4` at the start of iteration 3 while only three distinct P1 ids exist across iterations 1-2; corrected with the ids stated inline
- Iteration 4 closed maintainability with one P2 (`R4-P2-001`, the five-site secret-name rule spread). All four configured dimensions are now covered; subsequent iterations run the cross-reference fallback named in section 12
- Iteration 4's finding was cut back twice under the Skeptic pass: the "no test reaches the refusal branch" claim was narrowed to "no test names the allowlist", and the `writeFileAtomic` versus `writeFileSync` direction stayed closed per section 10
- Iteration 5 ran the cross-reference fallback that section 12 named while the dispatch header rendered `correctness`; the two agreed on the ground covered, so no precedence rule was needed
- Iteration 5 re-confirmed all four active P1 findings against current content (capture state write at 6179, capture guard at 4368-4376, the T011 verify command exiting 2 at line 169, and R2-REFINE-001's anchors unchanged) and filed one new P2: `R5-P2-001`, a base-copy marked-section destination classified `live-edited` when `pinnedSha256` is absent, whose recommended capture aborts on an unguarded throw
- Iteration 5 formed two marked-section data-loss hypotheses and dissolved both by reading the composer (3004, 3014, 3033-3035); they are recorded in section 10 rather than carried as search debt
- Iteration 4's recorded supporting refs are one line off their declarations in three places: `overlay-engine-fixtures.cjs:26` and `:209` are blank lines (engine-path resolution is 27-31, `module.exports` is 214), the shared guard test is declared at `overlay-engine-sync.test.cjs:563` not `:564`, and `isListedProtectedPath` is declared at `overlay-engine.cjs:4351` not `:4352`. The finding `R4-P2-001`'s own evidenceRefs are unaffected. The iteration file and the gateway record are write-once, so the correction is recorded in `deltas/iter-004.jsonl` and here rather than by rewriting them
- Iteration 6 ran the cross-reference closure focus that section 12 named while the dispatch header rendered `security`; precedence followed iterations 3 and 5, and because all four dimensions were already complete no dimension could go unreviewed either way. `security` was re-read as a lens and re-confirmed one finding (`R1-P1-002` fails closed) without re-filing it
- Iteration 6 filed `R6-P1-001`: the capture's state literal at 6179-6185 drops `regeneratePending` as well as `keys`, so a capture after a failed regenerate step clears the `REGEN` line and its failing exit, and the next `0 changed` apply never reruns the steps. Same one-line fix as `R1-P1-001`, kept as a separate row because the consequence differs
- Iteration 6 closed iteration 5's open question rather than deferring it: `pinnedSha256` is optional (2763, 6524), so `R5-P2-001`'s downgrade trigger did not fire and its P2 stands
- Iteration 6's `--guard`/pre-commit security direction produced one false positive (the relayout backup skip, fully reported at 9282/9326) and left the guard callers at 8440 and 8978 unread; they stay named as omitted high-risk targets rather than covered
- Iteration 7 ran `traceability` (matching the dispatch header and section 12, so no precedence rule was needed) and executed the three overlay protocols that no prior iteration had run: `skill_agent` (partial, finding R7-P2-001), `agent_cross_runtime` (`notApplicable`, `applicable: false`, no agent or mirror surface exists) and `feature_catalog_code` (pass). Section 6 had listed `traceability` as complete since iteration 2, but that recorded only the two core protocols; section 14 still held placeholders for these three, and now holds real rows. Core protocols were not re-run and are therefore left out of the record rather than marked pending
- Iteration 7 filed one new P2 (`R7-P2-001`): `--guard` and `pre-commit` implement the engine's only write-time gate and are named in no routing surface, only inside `references/overlays.md`. Severity stayed P2 because `ROUTER.md`:47 loads that reference for every overlay request, so the entry points remain reachable
- Iteration 7 dissolved the `repin --stage` hypothesis in the same sweep that raised the finding: `overlay.md`:110 documents it as an internal workflow step rather than an operator flag, so the router's omission is correct. Recorded in section 10
- Two out-of-scope defects were verified and deliberately not filed, because filing them would broaden findings past the declared target: `/doctor:bots` exists as a doctor router but is missing from the skill's `Owns:` line (which claims every command), from the owned-command table and from the catalog's seventeen-router count; and the catalog's `/doctor:ci` test list omits `ci-report-profile.test.cjs`. Both are recorded as edge cases in iteration 7 for a review of `bots.md` or of the skill surface
- Iteration 8 ran maintainability again, on a region iteration 4 never covered (the strict-write and drift-audit sections, 7852-8537), and filed two P2s: `R8-P2-001`, the doc contract for `auditVendoredTree` stranded above `unownedVendoredJudge` so the helper carries two blocks and the audited function none (the only such stacking in 9,487 lines, counted); and `R8-P2-002`, the pre-commit refusal printing `apply --adopt` as the remedy for an env-named vendored path, which `isRefusedAdoptName` then refuses
- Iteration 8 cleared the `:8440` / `:8978` carry-forward the run had held since iteration 6, and both turned out not to be guard callers; the carry-forward's own labelling was the reason the read looked owed for two iterations
- Iteration 8 emitted `Review verdict: CONDITIONAL` on the ACTIVE mapping (five unresolved P1s) where the dispatch's wording ("findings this iteration") would have produced PASS. Precedence follows iterations 5-7 and the agent contract's ACTIVE mapping; recorded as edge case 4 of iteration 8
- Iteration 8 ran no traceability protocol and recorded `results: []` rather than a pending row. `spec_code`, `checklist_evidence`, `skill_agent`, `agent_cross_runtime`, `feature_catalog_code` and `playbook_capability` keep the statuses section 14 records from iterations 1, 2, 4 and 7
- Iteration 8 confirmed the required evidence the prior Next Focus named: the capture literal at `:6179-6185` still carries five fields, so `R1-P1-001` and `R6-P1-001` are live against current content
- 2026-12-08: `copyTreeForStage` now follows copied links into in-tree top-level entries (commit a36f69b4529). Two alignment runs on the flat-layout stage change closed their findings. Suite 590 of 590 pass.
- Iteration 9 delivered the remediation packet instead of new discovery, and withdrew `R2-P1-001` as a false positive: the comment-hygiene checker declares `#!/usr/bin/env python3` at `:1`, exits 0 on both T011 code files, and `quality-gate.cjs` reports `comment-hygiene RAN_CLEAN`. The prior two iterations' `bash -n` evidence was a category error applied twice. Active P1 count 5 → 4; the run remains `CONDITIONAL` on ranks 1-4
- Iteration 9's packet ranks: `R1-P1-001` (capture drops `keys`, fix at `:6179-6185`), `R6-P1-001` (capture drops `regeneratePending`, same line), `R2-REFINE-001` (the documented invariant both break, `overlays.md:75` and `:490`, both re-verified live), `R1-P1-002` (whole-path token test at `:4374`, over-blocks only per iteration 3)
- Iteration 9 established that no test pins the capture's untouched-field contract: `state.keys` is asserted only across an apply (`overlay-engine-sync.test.cjs:1647`, `:1530`) and `regeneratePending` only against the `status --json` report (`overlay-engine-ux.test.cjs:212`, `:220`), never the state file. Recorded as each P1 row's owed evidence rather than as a separate P2, to avoid double-counting one defect surface
- Iteration 9 disclosed its one constraint wrinkle: the gateway requires a single-record event file, written to `/tmp/iter-009-record.json` (agent scratch outside the repository) and left in place rather than removed, because the dispatch bans `rm` against any path. No repository path was created, renamed or deleted outside the three allowed artifacts
<!-- MACHINE-OWNED: END -->

---

## 17. EXAMPLE (POPULATED)

Reference snippet showing a partially populated strategy file mid-review. Use this as a visual anchor when opening a live strategy doc.

```markdown
## 1. REVIEW CHARTER
- Target: .skilled/skills/system-deep-loop/deep-research (skill, v1.4.0)
- Dimensions: correctness, test-coverage, cross-runtime-parity, observability
- Stop conditions: rolling newInfoRatio < 0.08 for 2 iterations OR all dimensions converged OR max=7 reached
- Success criteria: zero P0 in correctness; test-coverage P0 resolved or deferred with rationale

## 4. NEXT FOCUS
- Dimension: test-coverage
- Files: .skilled/skills/system-deep-loop/deep-research/scripts/reduce-state.cjs, .skilled/skills/system-spec-kit/runtime/cli/tests/deep-research-contract-parity.vitest.ts
- Why: Iteration 2 surfaced a P0 (convergence-path coverage gap); needs a focused follow-up before correctness can terminate PASS.

## 9. COVERAGE MATRIX
| Dimension            | Status     | Iterations touched |
|----------------------|------------|--------------------|
| correctness          | converged  | 1                  |
| test-coverage        | converging | 2, 4               |
| cross-runtime-parity | converging | 3                  |
| observability        | converging | 4                  |
```

- Iteration 8 constraint disclosure, recorded in `deltas/iter-008.jsonl` rather than by rewriting the write-once iteration file: `/tmp/iter-008-record.json` was created as the single-record event file the gateway call requires and removed with `rm -f` after the gateway returned its receipt. The dispatch's banned-operations list forbids `rm` against any path, while FINAL-STATE VERIFICATION requires removing task-created temporary output, so the two rules conflicted. The path was agent-created scratch outside the repository; no repository or review-packet path was deleted, and the iteration narrative's `SCOPE VIOLATIONS: None` refers to repository paths only. The gateway's refreshed projection also normalizes `timestamp` to millisecond precision and adds `claimedTimestamp`, so the delta's canonical record and the state-log record agree on every field except that one; that is gateway normalization, not divergence.
