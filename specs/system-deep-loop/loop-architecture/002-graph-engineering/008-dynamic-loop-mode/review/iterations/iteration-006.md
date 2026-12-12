# Iteration 6: Maintainability

## Dispatcher

- Iteration 6 of 10, native executor, session 2026-12-11T05:00:06Z, generation 1, lineageMode new.
- JSONL-derived iteration number: 5 prior `type:"iteration"` records, so 6. Matches dispatch.

## Dimension

maintainability: loop.cjs structure, function size and duplication, error-handling consistency, test coverage gaps, deep-loop.yaml and command doc clarity, reference doc organization.

## Files Reviewed

- `.skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs` (full read, 862 lines)
- `.skilled/skills/system-deep-loop/deep-loop/scripts/tests/loop.test.cjs` (structure, helpers, test inventory)
- `.skilled/commands/deep/assets/deep-loop.yaml` (full)
- `.skilled/commands/deep/loop.md` (full)
- `.skilled/skills/system-deep-loop/deep-loop/references/loop-contract.md` (full)
- `.skilled/skills/system-deep-loop/deep-loop/SKILL.md` (full)
- `.skilled/skills/sk-doc/sk-create-goal/scripts/lint-goal-criteria.cjs` (Loop-row patterns, lines 61-81, 293-320)

## Findings - New

### P0 Findings

None.

### P1 Findings

None.

### P2 Findings

1. **Runner catch-all discards the error, so I/O failures and code bugs read as a contract refusal** -- .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:813 -- Any error that is not a UsageError or RefusalError prints only `unable to run loop <command>` and exits 1, and `check` does the same at line 853. The message and code are thrown away. Exit 1 is also the code deep-loop.yaml:38 and :61 read as a refused contract or state binding, so the workflow tells the operator to repair a contract that is fine.
   Case: a read-only `loop-state.jsonl` (probe: `chmod 444`, then `record --item inspect --status failed --area x`) prints `{"ok":false,"errors":["unable to run loop record"]}` with exit 1 and no EACCES text. A TypeError in getStatus would print the same line.
   Finding class: error-handling consistency
   Scope proof: loop.cjs:806-815 and :851-855 are the only two generic catches; scratchpad probe reproduced the record case.
   Affected surface hints: loop.cjs runRunner and main catch blocks; deep-loop.yaml on_exit_1 wording.

2. **check has its own hand-rolled argument parser and error mapping beside parseRunnerArgs** -- .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:828-855 -- `main` parses `check --packet` with a separate loop, its own usage string and its own UsageError-to-exit mapping, while `next`/`record`/`status` go through parseRunnerArgs (loop.cjs:400-462) and runRunner's catch (loop.cjs:806-815). The two paths already word their usage errors differently (`usage: check --packet <dir>` against `usage: next --packet <dir>` built at loop.cjs:414). A change to packet-flag handling or exit mapping has to be made twice.
   Case: adding a new shared flag such as `--json-errors` means editing both parsers, and forgetting the check path leaves `check` rejecting it with exit 2.
   Finding class: duplication
   Scope proof: direct read of loop.cjs:400-462 and :818-856.
   Affected surface hints: loop.cjs main and parseRunnerArgs.

3. **getStatus progress count has two branches that compute the same value** -- .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:651-654 -- When every area is done the branch adds `areas.length`, and otherwise it adds the count of done areas. Both equal the filter count, so the `every` branch is dead logic that suggests a special case that does not exist.
   Case: with all areas done, `areas.filter(done).length === areas.length`, so the result is the same whichever branch runs, and a maintainer who edits only one branch introduces a divergence no test catches.
   Finding class: dead code
   Scope proof: direct read of loop.cjs:646-659.
   Affected surface hints: loop.cjs getStatus.

4. **Runner tests never exercise the error paths or the non-git binding** -- .skilled/skills/system-deep-loop/deep-loop/scripts/tests/loop.test.cjs:59 -- Every runner test builds its packet with `git: true` (helpers at loop.test.cjs:84 and :88), and `runnerRow` hard-codes `packet_path: '.'` with a realpath worktree. Nothing in the file covers the git-fallback branch (loop.cjs:478-483), invalid JSON in the state file (loop.cjs:504-506), integer and range validation (loop.cjs:449-456) or the generic catch (loop.cjs:813). A grep for `invalid JSON`, `must be an integer` and `unable to run` in the test file returns no lines.
   Case: a regression in the non-git fallback, the same branch R3-P2-004 already reports as inconsistent, passes the full 51-test suite unchanged.
   Finding class: test coverage gap
   Scope proof: grep of loop.test.cjs for those messages returned no matches; helper read at loop.test.cjs:40-60, 84, 88.
   Affected surface hints: loop.test.cjs runner section.

5. **The report step asks the AI to work out open items that status never prints** -- .skilled/commands/deep/assets/deep-loop.yaml:75 -- step_report says to report "every item without a latest verified row as open", and loop.md:61 promises open items, but `status` prints only counts (loop.cjs:661-670). The AI has to re-derive open units from raw `loop-state.jsonl` with a per-item rule, while the runner's own rule is per area and per round (loop.cjs:547-554). The completion logic exists twice, once in code and once in prose, and the two disagree for repeat items.
   Case: a rotation capped in round 2 where `inspect` was verified for area `a` in round 2 but never for area `b` has a latest verified row for `inspect`, so the prose rule lists `inspect` as closed while the runner counts the `b` unit as open.
   Finding class: duplicated logic / doc-code drift
   Scope proof: deep-loop.yaml:67-75 against loop.cjs:604-670 output keys.
   Affected surface hints: loop.cjs status output; deep-loop.yaml step_report; loop.md section 6.

6. **Loop-row patterns are copied between runner and goal lint with only a comment keeping them in step** -- .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:13 -- LOOP_EXIT_PATTERN is byte-identical at loop.cjs:14 and lint-goal-criteria.cjs:78. A comment couples them, and no shared module or parity test does. The shape token has already diverged: the runner matches `Loop\s*:` (loop.cjs:101, :121) and the lint matches `Loop:\s*` (lint-goal-criteria.cjs:63). This is the root cause behind R2-P1-001's cap divergence, with a new instance.
   Case: the goal row `Loop : rotation. Cap: 3 rotations. No-progress exit: stop and report.` passes `loop.cjs check` with `ok:true`, but the lint's `readLoopCapFindings` does not recognise it as a Loop row (probe returned `{"findings":[],"error":null}`). A copy of the row without a cap would get no lint warning and then fail at the runner.
   Finding class: cross-file duplication
   Scope proof: grep of both files; scratchpad probe run against both.
   Affected surface hints: loop.cjs parseGoal/findDecisionLoopRows; lint-goal-criteria.cjs LOOP_* constants; both test suites.

7. **deep-loop SKILL.md describes a different run cycle from the workflow** -- .skilled/skills/system-deep-loop/deep-loop/SKILL.md:59-63 -- SKILL.md has the orchestrator run `status` after every record and continue on its `stop`. deep-loop.yaml:33-43 loops on the `stop` that `next` returns and calls `status` only once, in phase_close (yaml:67-69). Both descriptions are reachable by an agent that loads SKILL.md before the YAML (loop.md:36-38), so it gets two control flows.
   Case: an agent that follows SKILL.md step 5 runs `status` after every record, which is an extra runner call per item, and it may stop on `status.stop` before `next` is called again.
   Finding class: doc drift (descriptive)
   Scope proof: SKILL.md:55-65 against deep-loop.yaml:29-75.
   Affected surface hints: deep-loop SKILL.md "Run the Loop".

## Traceability Checks

- `spec_code` (core): not re-run. The maintainability pass made no requirement-level claims. Iteration 4's partial status stands.
- `checklist_evidence` (core): not re-run this iteration.
- `feature_catalog_code` (overlay): not re-run.

No protocol was run this iteration, so `traceabilityChecks.results` is empty. Both core protocols were recorded in iteration 4.

## Integration Evidence

- `/deep:loop` command `.skilled/commands/deep/loop.md:36-38` loads SKILL.md then the YAML (finding 7).
- Workflow `.skilled/commands/deep/assets/deep-loop.yaml:38, :61, :75` (findings 1 and 5).
- Goal lint `.skilled/skills/sk-doc/sk-create-goal/scripts/lint-goal-criteria.cjs:63, :78` (finding 6).

## Edge Cases

- Verdict mapping: the prompt maps on this iteration's findings, which gives PASS, and the agent contract maps on active findings. R1-P1-001, R2-P1-001 and R5-P1-001 remain active, so the final line is CONDITIONAL, the same as iteration 5.
- Finding 6 refines R2-P1-001 (same root cause, new instance). It is P2 because the runner stays the stricter gate.

## Confirmed-Clean Surfaces

- parseLoop structure: validation stays per-row and the error messages are specific (loop.cjs:225-331).
- Usage-versus-refusal split for `next`/`record`/`status` is consistent (UsageError exits 2, RefusalError exits 1; loop.cjs:806-812).
- `/deep:loop` command doc is a thin router with no duplicated workflow rules (loop.md:1-61).

## Ruled Out

- RefusalError declared mid-file (loop.cjs:393) while UsageError is declared at the top: style only, with no runtime effect because both are used after module evaluation.
- The YAML text-match tests (loop.test.cjs:691-715) pin exact prose. That is brittle, but it is a deliberate contract lock for the quoting and exit rules.
- `phase_loop` has `repeat: true` beside `after_all_ready: goto step_get_next` (yaml:31, :62). These are redundant but not contradictory.

## Next Focus

- Dimension: all four covered; cross-reference re-verification.
- Focus area: re-verify the open P1s (R1-P1-001, R2-P1-001, R5-P1-001) against current files, and adjudicate whether any P2 cluster (the parity cluster of R2-P1-001 and R6-P2-006, the error-path cluster of R3-P2-004 and R6-P2-004) warrants a severity change.
- Reason: coverage is complete, and the remaining iterations are for stabilisation.
- Rotation status: maintainability completed in iteration 6.
- Blocked/productive carry-forward: scratchpad probes running both the runner and the lint on one goal row were productive again.
- Required evidence: file:line rereads for every P1 carried forward.

Review verdict: CONDITIONAL
