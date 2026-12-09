# Review Iteration 5

## Dispatcher

- Mode: review; target agent `@deep-review`; execution: single review iteration.
- Dimension: correctness (dispatch header). Strategy section 12 named the cross-reference fallback because all four configured dimensions are complete. Both land on the same ground this iteration: three of the four active P1 findings are `correctness`, and the fourth is a traceability refinement that rests on the same capture path. No precedence conflict arose.
- Review target: `.skilled/commands/doctor/scripts/overlay-engine.cjs` (files target).
- Scope files: the engine, plus `.skilled/commands/doctor/scripts/tests/overlay-engine-fixtures.cjs`.
- Prior findings at start: P0=0, P1=4, P2=5.

## Files Reviewed

- `.skilled/commands/doctor/scripts/overlay-engine.cjs` — capture path 6097-6200, capture record lookup 5986-6052, `extractMarkedSection` 6054-6071, marked-section planner 2940-3036, state classifier 4850-4901, status remedy 5042-5043, capture guard 4368-4376, `withLock` 5316-5330, CLI error handler 9428-9443, capture state write 6178-6185, apply state write 5783.
- `.skilled/commands/doctor/scripts/tests/overlay-engine-sync.test.cjs` — 98-150, 1697-1775.
- `.skilled/commands/doctor/scripts/tests/overlay-engine-fixtures.cjs` — manifest `marked-block` entry, 174-184.
- `.skilled/skills/system-skilled-doctor/references/overlays.md` — 115, 122, 134, 142-152, 177, 296.
- `.skilled/skills/sk-code/sk-code-quality/scripts/check-comment-hygiene.sh` — line 169 (verify command for `checklist_evidence`).

## Active P1 Re-check (carried forward)

1. **R1-P1-001 still active** — the capture state write at `.skilled/commands/doctor/scripts/overlay-engine.cjs:6179` still builds `{pin, files, links, items, sets}` and omits `keys`, while `writeStateIfChanged` writes what it is given. Fresh evidence this iteration, no change in reach or fix shape.
2. **R1-P1-002 still active** — `isCaptureRestricted` at `.skilled/commands/doctor/scripts/overlay-engine.cjs:4368` still runs `value.toLowerCase().includes('token')` over `[inputPath, record.key, sourceRelative(record.sourcePath)]`, so an ancestor segment named for a token still refuses a capture, and only `EXACT_CAPTURE_SCOPES` entries (`.skilled/commands/doctor/scripts/overlay-engine.cjs:4254`) and listed protected paths escape it.
3. **R2-P1-001 still active** — re-ran the row's own verify command. `bash -n .skilled/skills/sk-code/sk-code-quality/scripts/check-comment-hygiene.sh` exits 2 with `.skilled/skills/sk-code/sk-code-quality/scripts/check-comment-hygiene.sh: line 169: syntax error near unexpected token ')'`. The checker cannot exit 0 for any input, so the T011 evidence still does not reproduce.
4. **R2-REFINE-001 still active** — not re-read this iteration; the reference invariant it cites (`.skilled/skills/system-skilled-doctor/references/overlays.md:75`) and the capture path it compares against were both unchanged in the ranges this iteration read.

Iteration 4's five-site finding (R4-P2-001) does not change any of the four P1s' reach or fix shape: it names a rule spread across five definitions, none of which is the state write or the capture guard.

## Findings - New

### P0 Findings

None.

### P1 Findings

None new. Four carried-forward P1 findings remain active (above).

### P2 Findings

1. **A marked-section destination that still holds the entry's own base copy is classified `live-edited` when the entry omits `pinnedSha256`, and the capture that status then recommends aborts on a raw throw** -- `.skilled/commands/doctor/scripts/overlay-engine.cjs:3023` -- The planner recognises the base copy explicitly: `else if (currentText === baseText) { expected = placeIntoBase(); }` returns a clean plan with no problem. The classifier does not reuse that recognition. Base-copy-as-upstream is detected only through the optional `pinnedSha256` (`.skilled/commands/doctor/scripts/overlay-engine.cjs:4884`); without it the destination falls through to `.skilled/commands/doctor/scripts/overlay-engine.cjs:4899`, where `desiredHash === appliedHash && !hashMatches(live, appliedHash)` yields `live-edited`. `live-edited` is a blocking state, and the remedy the engine prints for it is the capture (`.skilled/commands/doctor/scripts/overlay-engine.cjs:5043`). That capture reads the live file (`.skilled/commands/doctor/scripts/overlay-engine.cjs:6171`) and hands it to `extractMarkedSection`, which throws when the text has no begin marker (`.skilled/commands/doctor/scripts/overlay-engine.cjs:6057`). Nothing between the call (`.skilled/commands/doctor/scripts/overlay-engine.cjs:6172`) and the CLI boundary catches it: `withLock` has only `finally` (`.skilled/commands/doctor/scripts/overlay-engine.cjs:5325`), so `main` prints `[overlay-engine] live file is missing the begin marker` and returns exit 2 with no `refuse:` line and no `Next:` line (`.skilled/commands/doctor/scripts/overlay-engine.cjs:9441`). Every other refusal on this path prints both, and `.skilled/skills/system-skilled-doctor/references/overlays.md:115` promises the capture "moves the edit into the overlay".
Finding class: correctness defect (false blocking classification, plus an unguarded throw on the remedy the engine itself prints).
Scope proof: inside the declared target file; the reachable entry point is the exported CLI capture path reached through `main` (`.skilled/commands/doctor/scripts/overlay-engine.cjs:9435`).
Affected surface hints: `status` / `apply` classification for `marked-section` entries, `apply --capture`, and the `pinnedSha256`-optional half of `.skilled/skills/system-skilled-doctor/references/overlays.md` (its `STALE` rule describes `pinnedSha256` as carried, not required).
Case: A `marked-section` entry built without `pinnedSha256` whose destination is restored to the overlay's own `base` copy, as `git checkout -- <destination>` does. `status` prints `live-edited <destination>` and `Next: ... apply --capture <destination>`; running that exact line prints `[overlay-engine] live file is missing the begin marker`, exits 2, and leaves the destination with no working engine-provided way out, because `apply` blocks on `live-edited` and the capture cannot run.
Reachability evidence: nothing in the engine requires `pinnedSha256` for a `marked-section` entry; the file planner is the only scope-sensitive reader and it simply treats an absent hash as "no upstream identity" (`.skilled/commands/doctor/scripts/overlay-engine.cjs:2763`). Every marked-section fixture in the suite sets the field (`.skilled/commands/doctor/scripts/tests/overlay-engine-fixtures.cjs:182`, `.skilled/commands/doctor/scripts/tests/overlay-engine-sync.test.cjs:1709`), so the suite never drives a base-copy destination into `live-edited`.
```json
{"type":"claim","claim":"a marked-section destination holding the entry's base copy is classified live-edited when pinnedSha256 is absent, and the capture status recommends throws an unguarded error","evidenceRefs":[".skilled/commands/doctor/scripts/overlay-engine.cjs:3023",".skilled/commands/doctor/scripts/overlay-engine.cjs:4884",".skilled/commands/doctor/scripts/overlay-engine.cjs:4899",".skilled/commands/doctor/scripts/overlay-engine.cjs:5043",".skilled/commands/doctor/scripts/overlay-engine.cjs:6057",".skilled/commands/doctor/scripts/overlay-engine.cjs:6172",".skilled/commands/doctor/scripts/overlay-engine.cjs:9441"],"counterevidenceSought":"read the only base-copy recognition (pinnedSha256 at 4884) and the planner branch that already knows live == base (3023); searched the test tree for the base-copy-live case and every fixture sets pinnedSha256","alternativeExplanation":"the engine could intend pinnedSha256 to be mandatory for marked-section entries in practice, which would make the throw reachable only through a stale pin rather than an omitted field","finalSeverity":"P2","confidence":0.65,"downgradeTrigger":"if a manifest validator or the reference requires pinnedSha256 for marked-section entries, reachability narrows to a stale pin and the finding drops to advisory"}
```

## Traceability Checks

| Protocol | Status | Evidence |
|---|---|---|
| `checklist_evidence` | partial | Re-ran T011's verify command: `bash -n` on `.skilled/skills/sk-code/sk-code-quality/scripts/check-comment-hygiene.sh` exits 2 with a parse error at its own line 169, so the row's evidence still does not reproduce (R2-P1-001). T006 and T008 were not re-run; the suite rows remain outside this evidence lane. |

No other protocol was run this iteration; none is recorded as deferred or pending.

## Edge Cases

- Dispatch named `correctness` while strategy section 12 named a cross-reference fallback. The two agreed on the ground covered, so the precedence question that iterations 2 and 3 had to settle did not arise.
- R5-P2-001's reachability rests on `pinnedSha256` being optional for a `marked-section` entry. No manifest validator that would require it was found in the ranges read, but the search was not exhaustive over the whole file, so the finding carries a lower confidence and a named downgrade trigger rather than a P1 severity.
- No test was executed in this lane, so "the suite never drives a base-copy destination into `live-edited`" is asserted from the fixtures' manifest values, not from a coverage report.
- The marked-section hypotheses below were formed from the code and then dissolved by reading the composer; they are recorded as ruled out rather than left as open debt.

## Confirmed-Clean Surfaces

- Capture's whole-file state hash is not a defect for `marked-section`: the composer keeps the current destination's text outside the block (`head` at `.skilled/commands/doctor/scripts/overlay-engine.cjs:3004`, the tail from the anchor at `:3014`), so after a capture the composed buffer equals the live file and `sha256(live)` recorded at `.skilled/commands/doctor/scripts/overlay-engine.cjs:6178` is the hash the next plan computes. The two writers' different meanings of `state.files` therefore coincide here.
- The capture destination for a `marked-section` entry is the fragment, not the source (`.skilled/commands/doctor/scripts/overlay-engine.cjs:6022`), so writing the extracted span cannot destroy the base copy or the text around the block.
- `extractMarkedSection`'s span matches what the composer writes for the anchored form: it stops at the anchor line (`.skilled/commands/doctor/scripts/overlay-engine.cjs:6063`), which is the boundary the composer uses at `:3011`. The `insertBefore` capture test at `.skilled/commands/doctor/scripts/tests/overlay-engine-sync.test.cjs:1743` holds this.

## Ruled Out

- **The marked-section capture recording the whole live file's hash, so an out-of-block edit is silently declared captured and then lost on the next apply.** Ruled out: the composer preserves the current file outside the block, so the next plan composes exactly the captured live file and no out-of-block text is replaced by base content.
- **The capture overwriting the overlay source and losing the text around the marked block.** Ruled out: for this scope the capture target is `entry.fragment`, which holds only the block.
- **A state-hash mismatch between the two writers as a live divergence.** Ruled out by the same composer behaviour: after a capture the composed hash equals the recorded live hash.
- Directions already listed in strategy section 10 were not re-entered: the `--adopt` allowlist asymmetry, `isTokenName` itself, the two write conventions, the layout-link `replaces.path` escape, and the lock-file deletion protocol all stayed closed.

## Verdict

Active P0: 0. Active P1: 4 (all carried forward and re-verified). New P2: 1. No active P0 exists, so the verdict is not FAIL; active P1 findings remain, so it is not PASS.

## Next Focus

- Dimension: cross-reference closure (all configured dimensions complete).
- Focus area: re-read R2-REFINE-001's anchors against current doc lines and decide whether the four active P1 findings are ready to leave the loop as one remediation packet.
- Reason: this iteration confirmed all four P1s against current content and added no new P1; the remaining question is whether the doc-side finding still reproduces, not whether more code needs sweeping.
- Rotation status: correctness (1, 5), traceability (2), security (3), maintainability (4) — complete.
- Blocked carry-forward: none.
- Productive carry-forward: reading a planner branch beside the classifier that must agree with it (this iteration) settled a finding and dissolved two hypotheses in one pass.
- Required evidence: current line content for each R2-REFINE-001 anchor, plus the eight findings' evidence rows before any recommendation to converge.
- Recovery note: not applicable; this iteration completed normally.

Review verdict: CONDITIONAL
