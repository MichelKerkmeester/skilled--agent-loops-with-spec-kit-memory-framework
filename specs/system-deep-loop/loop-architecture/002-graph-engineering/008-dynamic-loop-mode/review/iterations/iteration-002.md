# Iteration 002 - Correctness: workflow YAML, command doc and goal Loop-row lint parity

## Dispatcher

- Iteration 2 of 10, run 2, session 2026-12-11T05:00:06Z, generation 1, lineageMode new.
- Executor: native @deep-review LEAF. No sub-agents dispatched.
- JSONL-derived iteration number is 2 (one prior `type:"iteration"` record), matching dispatch.

## Dimension

correctness (continued): `.skilled/commands/deep/assets/deep-loop.yaml` and `.skilled/commands/deep/loop.md` against `loop.cjs` (finding_counts rule, stop handling, record/status calls, shell quoting of free-text args), then `lint-goal-criteria.cjs` Loop-row parity with `loop.cjs` `CAP_PATTERN` and `LOOP_EXIT_PATTERN`.

## Files Reviewed

- `.skilled/commands/deep/assets/deep-loop.yaml` (full, 75 lines)
- `.skilled/commands/deep/loop.md` (full, 61 lines)
- `.claude/commands/deep/loop.md`, `.cursor/commands/deep-loop.md` (symlinks, byte-identical to canonical), `.codex/prompts/deep-loop.md`, `.pi/prompts/deep-loop.md` (generated pointers to canonical)
- `.skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs` (lines 12-14, 85-146, 400-460, 525-810)
- `.skilled/skills/system-deep-loop/deep-loop/references/loop-contract.md` (lines 1-40, 80-96)
- `.skilled/skills/sk-doc/sk-create-goal/scripts/lint-goal-criteria.cjs` (lines 55-81, 255-325)
- `.skilled/skills/sk-doc/sk-create-goal/references/authoring-standards.md` (line 56, 72)
- `.skilled/skills/sk-doc/sk-create-goal/scripts/tests/lint-goal-criteria.test.cjs` (Loop-row cases, grep)

Empirical probes ran `loop.cjs check` and `lint-goal-criteria.cjs` against seven throwaway packets in the session scratchpad (outside the repo). No review target was modified.

## Findings - New

### P0 Findings

None.

### P1 Findings

1. **R2-P1-001 The runner and the goal lint accept different Loop-row cap wording, in both directions, so a row the contract calls valid fails one gate or the other** -- .skilled/skills/sk-doc/sk-create-goal/scripts/lint-goal-criteria.cjs:70 -- `loop.cjs` reads the cap as any number immediately before `rounds|rotations|cycles|passes|generations` in the Loop row (`CAP_PATTERN`, loop.cjs:12; applied at loop.cjs:128), and loop-contract.md:20 states exactly that rule. The goal lint instead requires a qualifier (`at most`, `no more than`, `up to`, `maximum of`, `cap at/of`), a trailing `at most`, `round N is the last`, or the bare phrase `round cap` / `generation cap` (lint-goal-criteria.cjs:70-75), accepts extra units the runner rejects (`re-runs`, `re-reviews`, lint-goal-criteria.cjs:69) and number words the runner rejects (`twenty`, `thirty-*`, lint-goal-criteria.cjs:68), and accepts the cap on any line of the Decisions or Completion sections (lint-goal-criteria.cjs:316) while the runner reads only the Loop row. authoring-standards.md:56 tells goal authors the lint wants "a number before `rounds`, `rotations`, `cycles`, `passes` or `generations`", which is the runner's rule, not the lint's. The `LOOP_EXIT_PATTERN` regexes are byte-identical (loop.cjs:14, lint-goal-criteria.cjs:78), so the exit half is at parity; only the cap half diverges.
   Finding class: cross-tool contract parity gap (accepted contract drift that a real author acts on).
   Scope proof: probe results (check / lint): `Cap: 3 rounds` -> check ok cap 3 / lint `loop_cap ... missing round cap`, exit 1; `Cap: at most 3 re-runs` -> check exit 1 "must include a cap" / lint clean; `Round cap 3` -> check exit 1 / lint clean; `Cap: at most twenty rounds` -> check exit 1 / lint clean; `Round 3 is the last` -> check exit 1 / lint clean; `Cap: at most 3 rotations` -> both clean.
   Affected surface hints: lint-goal-criteria.cjs `NUMBER_WORD`, `LOOP_UNIT`, `LOOP_CAP_PATTERNS`, `readLoopCapFindings` (cap-anywhere scan); loop.cjs `CAP_PATTERN`/`NUMBER_WORDS`; loop-contract.md:20; authoring-standards.md:56; lint-goal-criteria.test.cjs (Loop-row cases at 359-379 all use the `at most` form, so no test covers a runner-valid row without a qualifier).
   Case: a goal Decisions row `Loop: list. Cap: 3 rounds. No-progress exit: stop and report.`, written per loop-contract.md:20 and authoring-standards.md:56, passes `loop.cjs check` but the goal lint reports a blocking `loop_cap` finding and exits 1.

```json
{"id":"R2-P1-001","type":"correctness","claim":"loop.cjs check and lint-goal-criteria.cjs disagree on which Loop-row cap phrases are valid: a contract-valid row such as 'Cap: 3 rounds' is a blocking lint finding, and lint-valid rows such as 'at most 3 re-runs', 'Round cap 3', 'at most twenty rounds' and 'Round 3 is the last' fail check.","evidenceRefs":[".skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:12",".skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:128",".skilled/skills/system-deep-loop/deep-loop/references/loop-contract.md:20",".skilled/skills/sk-doc/sk-create-goal/scripts/lint-goal-criteria.cjs:68",".skilled/skills/sk-doc/sk-create-goal/scripts/lint-goal-criteria.cjs:70",".skilled/skills/sk-doc/sk-create-goal/scripts/lint-goal-criteria.cjs:316",".skilled/skills/sk-doc/sk-create-goal/references/authoring-standards.md:56"],"counterevidenceSought":"Checked whether either doc tells authors to always use the 'at most N <unit>' form that both tools accept: the examples in loop-contract.md:22 and authoring-standards.md:56 use it, but neither states it as the requirement; both state the runner's looser rule. Checked the lint tests for a deliberate qualifier requirement on Loop rows: the general loop rule at authoring-standards.md:72 predates the Loop row and the Loop-row tests only use the shared form. Reproduced both directions by direct run.","alternativeExplanation":"The lint's qualifier requirement was designed for free-text review loops and the Loop row reuses it on purpose; authors who copy the documented example pass both gates, and every mismatch fails loudly, so the cost is an extra fix cycle rather than a silent wrong result.","finalSeverity":"P1","confidence":0.8,"downgradeTrigger":"The owner states the 'at most N <unit>' form as the single required Loop-row cap syntax in loop-contract.md and authoring-standards.md (making the looser runner rule undocumented tolerance), or the two patterns are unified."}
```

Compact skeptic/referee: the skeptic case is that every divergence fails loudly with a named error, so nothing ships wrong. The referee keeps P1 because doctrine review-core.md §2 Documentation Drift holds drift in an accepted contract a real caller acts on at P1: authoring-standards.md:56 describes the lint's acceptance rule and an author following it gets a blocking exit 1, and the `/deep:loop` workflow (deep-loop.yaml:13-15) gates on the runner's rule while goal authoring gates on the lint's, so a goal cannot be written to the documented rule and pass both.

### P2 Findings

1. **R2-P2-001 The finding_counts rule asks for a failed row with a note, but the record template has no `--note` slot and the failed status rule only covers a nonzero verify** -- .skilled/commands/deep/assets/deep-loop.yaml:52 -- `finding_counts` (deep-loop.yaml:52) says a missing COUNTS or FIXED line is recorded "as failed with a note naming the missing line, never as 0". The `record_command` template (deep-loop.yaml:53) has no `--note` argument and always carries `--p0 {p0_count} --p1 {p1_count} --fixed {fixed_count}`, which have no value in exactly that case; the `quoting_rule` (deep-loop.yaml:54) lists the verify command, area and repair values as the free-text values to single-quote but not the note; and `status_rules.failed` (deep-loop.yaml:59) says failed is for "verification remains nonzero", while a missing count line usually arrives with verify exit 0. The runner does accept `--note` (loop.cjs:404, 436) and a failed row with `--exit 0` (validateRecordOptions guards only verified and repaired, loop.cjs:734-744), so the rule is implementable; the template just does not express it.
   Finding class: workflow-instruction gap (template does not carry a documented branch).
   Scope proof: direct read of deep-loop.yaml:52-60 against loop.cjs:404-459 and 734-797; loop-contract.md:96 lists `[--note <text>]` in the record synopsis.
   Affected surface hints: deep-loop.yaml `record_command`, `quoting_rule`, `status_rules.failed`; loop-contract.md:96 record synopsis (also omits `--p0/--p1/--fixed` from the bracketed usage while describing them in prose).
   Case: a rotation repeat item whose executor exits with verify 0 but prints no COUNTS line; an AI filling the template literally either emits empty `--p0 --p1` (usage error, exit 2) or fills 0, and the failed-status rule tells it failed applies only to a nonzero verify.

## Traceability Checks

- `spec_code` (partial): deep-loop.yaml stop handling matches the runner: `next` exit 1 is BLOCKED and not read as a stop (yaml:38, loop.cjs:752-755); `stop != continue` goes to close (yaml:41-43, loop.cjs:682 empties ready); `record` nonzero is BLOCKED (yaml:61); `status` fields match loop.cjs:661-670 minus `completedRounds` (yaml:70, loop.cjs:761). Area argument only for non-null area matches loop.cjs:722-732. Verified guard (yaml:58) matches loop.cjs:739-741. Gaps: R2-P1-001 (cap parity), R2-P2-001 (note/failed template).
- `agent_cross_runtime` (pass): `.claude/commands/deep/loop.md` and `.cursor/commands/deep-loop.md` are symlinks to the canonical command and compare byte-identical; `.codex/prompts/deep-loop.md:1-6` and `.pi/prompts/deep-loop.md:1-6` are generated pointers to `.skilled/commands/deep/loop.md`.

## Integration Evidence

- Command `/deep:loop` (`.skilled/commands/deep/loop.md`) routes to `.skilled/commands/deep/assets/deep-loop.yaml` (loop.md:28, 38, 47-48); workflow calls `loop.cjs check|next|record|status` (yaml:13, 35, 53, 69).
- sk-create-goal goal lint (`lint-goal-criteria.cjs`) is the second gate on the same Loop row; parity probed directly.

## Edge Cases

- `continue` with an empty `ready` list would make phase_loop spin with no dispatch (yaml:41-44 has no empty-ready guard). Searched for a reachable state: rotation rounds complete on repeat units only (loop.cjs:552-554), and non-rotation dependencies resolve on verified rows, so no reachable state found; recorded as a missing defensive guard, not a finding.
- After a `repaired` row the item is ready again (latest row not verified, loop.cjs:599-602), so the workflow re-dispatches the executor rather than only rerunning verify; the contract does not say which, not filed.
- Runner `passes?` matches `passe`/`passes`, never singular `pass` (`one pass` fails check and lint alike); both document only `passes`, so parity holds and nothing is filed.
- The PIPESTATUS reads in the first probe batch printed blank; exit codes were re-read individually (lint `Cap: 3 rounds` exit 1, check `at most 3 re-runs` exit 1).

## Confirmed-Clean Surfaces

- `LOOP_EXIT_PATTERN` identical in runner and lint.
- Runtime mirrors of the command (four surfaces).
- deep-loop.yaml stop branches, exit-code handling and verified/repaired rules against the runner.
- Quoting rule for verify, area and repair values (single quotes, `'\''` escape) is correct shell practice.

## Ruled Out

- Workflow treating a `next` refusal line as a stop value: yaml:38 forbids it explicitly.
- Workflow continuing after a refused `record`: yaml:61 stops BLOCKED.
- Command mirror drift: symlinks and generated pointers.

## Next Focus

- Dimension: security.
- Focus area: `loop.cjs` trust boundaries (`--packet` path resolution and `resolveBinding`, state-file writes, refusal of foreign rows), the AI running `loop.md` verify cells as shell commands (untrusted packet content executed by the workflow, deep-loop.yaml:50 and loop-contract.md:30), and the quoting rule's coverage of every free-text argument including `--note`.
- Reason: correctness of runner and workflow is now covered; the verify cell is executed text and the runner writes files from a caller-supplied path.
- Rotation status: correctness done (runner, workflow, lint); security next, then traceability and maintainability.
- Blocked/productive carry-forward: scratchpad probes stay productive.
- Required evidence: file:line in loop.cjs for path resolution and write targets; workflow lines where verify text reaches a shell.

Review verdict: CONDITIONAL
