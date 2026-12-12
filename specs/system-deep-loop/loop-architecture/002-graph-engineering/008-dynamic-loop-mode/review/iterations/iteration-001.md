# Iteration 001 - Correctness: loop.cjs runner against loop-contract.md

## Dispatcher

- Iteration 1 of 10, run 1, session 2026-12-11T05:00:06Z, generation 1, lineageMode new.
- Executor: native @deep-review LEAF. No sub-agents dispatched.

## Dimension

correctness: inventory pass plus `loop.cjs` runner logic (check, next, record, status; stop order blocked, done, no_progress, capped, continue; shape rules; verified-record guards) against `references/loop-contract.md` and the tests.

## Files Reviewed

- `.skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs` (full, 862 lines)
- `.skilled/skills/system-deep-loop/deep-loop/references/loop-contract.md` (full, 126 lines)
- `.skilled/skills/system-deep-loop/deep-loop/scripts/tests/loop.test.cjs` (test list plus lines 391-560; suite run: 0 fail)
- `.skilled/skills/system-deep-loop/deep-loop/SKILL.md` (shape-rule lines only, via grep)

Empirical probes ran `loop.cjs` against throwaway packets in the session scratchpad (outside the repo); no review target was modified.

## Findings - New

### P0 Findings

None.

### P1 Findings

1. **Rotation stop ignores non-repeat items that depend on a repeat item, so `status` reports `done` while a declared item never ran** -- .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:625 -- In a rotation, `getStatus` decides `done`, `no_progress` and `capped` from `completedRounds`/`roundFindings` alone (loop.cjs:625-636); it never checks that non-repeat items are verified. `getReadyItems` reads a non-repeat item's repeat dependency in `currentArea` of the current round (loop.cjs:685-700). When the dependency is the last repeat item of the per-area sequence, finishing it in one area moves `currentArea` to the next area (or, after the last area, completes the round and moves to the next round's first area), so the dependency is never done in the area being read and the item is never offered. A clean round then stops `done`; a dirty one runs to `capped`. `status` even prints `items_done` below `items_total` alongside `stop: done`. The contract allows this table ("Any shape may use `after` edges", loop-contract.md:34; "Non-repeat items wait for their dependencies", loop-contract.md:92) and the child-loop verify `grep -q '"stop":"done"'` (loop-contract.md:114) would pass the parent row on it.
   Finding class: state-transition / completion-gate gap.
   Scope proof: probe packet with rows `inspect` (repeat) and `publish | inspect | ... | yes` plus `repeat: inspect over src, tests`; after two clean verified `inspect` records, `status` printed `{"round":2,"items_done":2,"items_total":3,"stop":"done"}` and `next` printed `ready: []`; `publish` was never returned by `next` at any point.
   Affected surface hints: loop.cjs `getStatus` rotation branch (625-636), `getReadyItems` dependency-area choice (685-700), loop-contract.md stop order (106-112), tests (no case for a non-repeat item after the final repeat item; loop.test.cjs:536 covers only the mid-sequence case).
   Case: rotation loop.md with a mutating non-repeat `publish` whose `after` is the only repeat item, areas `src, tests`, both areas recorded verified with zero findings.

```json
{"type":"correctness","claim":"In a rotation, a non-repeat item whose after names the final repeat item is never offered by next, and status reports done (or capped) without it being verified.","evidenceRefs":[".skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:625",".skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:637",".skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:699",".skilled/skills/system-deep-loop/deep-loop/references/loop-contract.md:34",".skilled/skills/system-deep-loop/deep-loop/references/loop-contract.md:109"],"counterevidenceSought":"Searched contract and SKILL.md for a rule that non-repeat items in a rotation must precede repeat items or must not depend on them; none found. loop.test.cjs:536 shows the authors intended non-repeat items to interleave with repeat items. Reproduced by direct run.","alternativeExplanation":"The contract text for done (loop-contract.md:109) only mentions the last completed rotation's findings, so the behavior matches that sentence literally; the contract may intend rotations to hold only repeat items plus setup items.","finalSeverity":"P1","confidence":0.85,"downgradeTrigger":"The contract is amended to forbid non-repeat rotation items that depend on repeat items and check rejects such tables, or the owner states rotation done intentionally ignores trailing items."}
```

### P2 Findings

1. **`check` accepts duplicate repeat ids and areas that the contract says must appear once** -- .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:180 -- `parseRepeatLine` splits items and areas but never deduplicates or rejects repeats (loop.cjs:180-188), and `parseLoop` only checks that each id exists (loop.cjs:321-326). loop-contract.md:32 states "each item id and each area name must appear once", then documents that a duplicate can make `status` report `done` after one unit ran. The rule is stated as a must but not enforced.
   Finding class: validation gap against a documented rule.
   Scope proof: probe `repeat: inspect, inspect over src, src` -> `check` printed `ok: true` exit 0; one verified record then gave `status` `items_done 2, items_total 4, stop done`.
   Affected surface hints: loop.cjs `parseRepeatLine`, loop-contract.md:32, loop.test.cjs (no duplicate-repeat case).
   Case: loop.md with `repeat: inspect, inspect over src, src` passes check and reaches done after a single record.

2. **Contract field table says `findings` is present on every rotation record, but the runner writes `null` for failed, repaired and non-repeat rotation records** -- .skilled/skills/system-deep-loop/deep-loop/references/loop-contract.md:80 -- The row builder sets `findings` only when a count flag was passed (loop.cjs:787-791); `record` requires counts only for verified repeat-item rotation records (loop.cjs:734-738), and loop.test.cjs:644 asserts failed and repaired rotation records may omit them. loop-contract.md:96 describes the narrower rule correctly, so the table at line 80 contradicts the same file.
   Finding class: documentation drift in a state-log schema description.
   Scope proof: direct read of loop.cjs:734-738 and 787-791 against loop-contract.md:80 and :96.
   Affected surface hints: loop-contract.md field table; any consumer that parses `loop-state.jsonl` from the table.
   Case: `record --item inspect --status failed --area src` in a rotation writes `"findings":null`, which the table says cannot happen.

3. **deep-loop SKILL.md still states the old per-shape `after` rules the shape-rule consolidation removed** -- .skilled/skills/system-deep-loop/deep-loop/SKILL.md:52 -- SKILL.md:52 says "A list has no dependencies or repeat line ... A graph has at least one dependency and no repeat line", while loop-contract.md:34 says "Any shape may use `after` edges" and loop.cjs:370-374 enforces only the repeat-line rule (tests loop.test.cjs:275 and :290 accept list-with-after and graph-without-after).
   Finding class: documentation drift (author guidance).
   Scope proof: grep of SKILL.md against the contract and the shape check in checkPacket.
   Affected surface hints: deep-loop SKILL.md authoring steps; possibly README/command doc wording (not yet checked).
   Case: an author following SKILL.md:52 adds an artificial dependency to a graph or strips needed `after` edges from a list, though check accepts both.

## Traceability Checks

- `spec_code` (partial): loop-contract.md stop order (106-112) matches loop.cjs:622-640 in order and wording; verified guard (98) matches loop.cjs:739-741; repaired guard matches 742-744; area binding matches 722-732; binding/refusal of foreign rows matches 507-509; exit codes 0/1/2 match 804-815 and 844-855. Gaps: P1-001 (rotation done vs non-repeat items), P2-001 (duplicate rule), P2-002 (field table).
- `checklist_evidence` (notApplicable this iteration): checklist rows live in the packet docs, not in this iteration's runner focus; deferred to the traceability iteration.

## Integration Evidence

None this iteration; no command, workflow, mirror or caller surface was reviewed beyond the SKILL.md shape line.

## Edge Cases

- State log has two pre-existing non-iteration rows (config and a graph_convergence event); JSONL-derived iteration number is 1, matching dispatch.
- Zero cap (`0 rounds`) reports `capped` before any work; loop.test.cjs:430 asserts this deliberately, so not filed.
- `record` is not gated on `next` readiness or on `stop` (a failed record after `done` flips status to `blocked`); the contract never promises gating, so ruled out as a defect.
- Runner arg values beginning with `--` are refused (loop.cjs:416), so a `--note` starting with `--` cannot be recorded; out-of-contract input, not filed.

## Confirmed-Clean Surfaces

- Stop precedence blocked > done > no_progress > capped > continue (loop.cjs:622-640).
- Single-writer rule in `next` (loop.cjs:712-713) and per-area area walk (685-687), consistent with tests 481 and 491.
- Verified guard requires `--verify-cmd` and `--exit 0`; rotation repeat verified requires all three counts.
- Cycle detection, unknown-after rejection, column order/separator checks in parseLoop.
- Trailing-newline repair before append (517-523).
- Test suite run: 0 failures.

## Ruled Out

- Off-by-one in `completedRounds`: loop counts only contiguous complete rounds from 1; correct.
- Blocked detection across rounds for repeat items: uses latest row per item+area across rounds; a later `repaired` row clears it; consistent with contract line 108.
- Cap parsing first-match behavior: documented in loop-contract.md:20.

## Next Focus

- Dimension: correctness (continued) then security.
- Focus area: `.skilled/commands/deep/assets/deep-loop.yaml` and `.skilled/commands/deep/loop.md` correctness against the runner (finding_counts rule, stop handling, shell-quoting of free-text args), then goal lint `lint-goal-criteria.cjs` Loop-row parity with loop.cjs `LOOP_EXIT_PATTERN`/`CAP_PATTERN`.
- Reason: runner logic is covered; the workflow is the main caller of `record`/`status` and its handling of the P1-001 state matters.
- Rotation status: D1 runner done; D1 workflow/lint pending.
- Blocked/productive carry-forward: empirical scratchpad probes were productive.
- Required evidence: file:line in deep-loop.yaml for each stop branch and record call.

Review verdict: CONDITIONAL
