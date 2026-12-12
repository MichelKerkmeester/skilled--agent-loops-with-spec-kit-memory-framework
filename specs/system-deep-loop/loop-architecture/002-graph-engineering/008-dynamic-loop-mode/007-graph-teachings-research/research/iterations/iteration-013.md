# Iteration 13: W2 — Command Automation for the Loop Row, loop.md and Findings Counts

## Focus

Wave 2 steering is binding, and the reducer named **W2**: how can `/deep:loop` draft the goal `Loop:` row and `loop.md` from the situation, and fill `--p0`, `--p1` and `--fixed` from the executor's output, with fewer operator steps? The anchors are iteration 11 finding 9's observed `COUNTS` friction and iteration 12 finding 4's copyable `next` output [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/007-graph-teachings-research/research/iterations/iteration-011.md:39] [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/007-graph-teachings-research/research/iterations/iteration-012.md:25].

The selected interpretation of "draft from the situation" is the command's own draft step in `.skilled/commands/deep/assets/deep-loop.yaml`, not a new runner subcommand. Iteration 10 already blocked a `loop.cjs draft`/`init` generator at 60 to 80 lines [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/007-graph-teachings-research/research/deep-research-strategy.md:136-139], so this iteration prices only changes to the workflow steps and two contract sentences. W4, W5, W6 and W8 are deferred; the Q10 rejection list stays settled.

## Actions Taken

1. Read the run config, state, strategy, wave-1 synthesis, wave-2 steering and iterations 11 and 12 before choosing a focus.
2. Read the current command router, the workflow YAML and the loop contract to locate the exact draft, dispatch and record steps.
3. Read the two `006-live-trials` artifacts that carry counts: the run-2 `loop.md` and its first two state rows, without editing them.
4. Mined the four sources steering names for W2: `context/graph-engineering-master` (WORKFLOWS and SKILL), `context/agent-swarms` templates, the two blog posts, and `reference/03-graph-primitives-and-snippets.md`.
5. Compared iteration 11's counts claim against the trial rows, classified the contradiction, and costed the exact YAML change.

## Findings

### W2 — Draft automation

1. **The template teaching is prefilled content plus one copyable first action, not a generator.** The agent-swarms templates each ship "a suggested first prompt the user can fire with one click" and "a guided lesson with checkpoints that auto-tick as the user completes them" [SOURCE: /Users/michelkerkmeester/MEGA/Development/Skilled/specs/system-deep-loop/loop-architecture/002-graph-engineering/context/agent-swarms/src/lib/realTemplates.ts:2-9]. The loop already has the auto-tick: `check` validates the packet and exits `1` with an errors array before any round [SOURCE: .skilled/commands/deep/assets/deep-loop.yaml:10-15] [SOURCE: .skilled/skills/system-deep-loop/deep-loop/references/loop-contract.md:114-120]. What it lacks is the prefilled first action. A bracketed skeleton is the authoring unit the fleet post names: "swap the bracketed parts, and paste" [SOURCE: /Users/michelkerkmeester/MEGA/Development/Skilled/specs/system-deep-loop/loop-architecture/002-graph-engineering/context/blog-posts/Graph Engineering with Claude: How to Stop Running a Line and Start Running a Fleet.md:242]. So the draft step should hand one filled shape, not parse the situation into a table.

2. **Three intake questions map one-to-one onto the row; `graph-engineering-master` asks exactly three and waits.** Its anchor block says "Ask me three things, then wait for my answers", then proposes a route and waits for approval, and closes every session with "one line I can paste back next time to resume" [SOURCE: /Users/michelkerkmeester/MEGA/Development/Skilled/specs/system-deep-loop/loop-architecture/002-graph-engineering/context/graph-engineering-master/WORKFLOWS.md:23] [SOURCE: /Users/michelkerkmeester/MEGA/Development/Skilled/specs/system-deep-loop/loop-architecture/002-graph-engineering/context/graph-engineering-master/WORKFLOWS.md:46]. Its other blocks are self-contained and run in order [SOURCE: /Users/michelkerkmeester/MEGA/Development/Skilled/specs/system-deep-loop/loop-architecture/002-graph-engineering/context/graph-engineering-master/WORKFLOWS.md:8]. The loop's three questions are: what proves the item done (evidence bar plus its one verify command), what must exist first (`after`), and who runs it and what may it change (`executor` plus `mutates`). The same answers choose the shape and the `Loop:` row; the contract's own example supplies the default cap of three [SOURCE: .skilled/skills/system-deep-loop/deep-loop/references/loop-contract.md:20-22]. Replacing the two vague requirements at `deep-loop.yaml:7-9` with that intake costs 5 to 7 YAML lines and zero runner lines.

3. **The draft order should be evidence bar, then verify, then executor and mutates.** The pipeline course states the one rule that makes a loop a loop: "the verifier is written before the action, and the loop cannot pass it" [SOURCE: /Users/michelkerkmeester/MEGA/Development/Skilled/specs/system-deep-loop/loop-architecture/002-graph-engineering/context/blog-posts/LOOP ⭢ GRAPH ⭢ HARNESS: build the whole pipeline in one sitting.md:44]. Iteration 11 finding 8 showed the trial's failure was a gate chosen after the bar and unable to fail on it [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/007-graph-teachings-research/research/iterations/iteration-011.md:37]. `check` validates that cells contain text and that the shape agrees with `after` and `repeat:` [SOURCE: .skilled/skills/system-deep-loop/deep-loop/references/loop-contract.md:26-32], but it cannot hear a gate that tests the wrong thing. Writing the verify before the action is therefore the authoring-time complement to iteration 12's runnable-cell rule, and it is one ordering sentence in the draft step.

### W2 — Findings counts

4. **The counts ride two different lines, so iteration 11's "read the COUNTS line and pass the three flags" is too coarse.** The review row's declared verify asserts only `^COUNTS p0=[0-9]+ p1=[0-9]+$` [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/006-live-trials/scratch/trials/run-2-review-rotation/loop.md:5], and its state row carries `p0: 0, p1: 3, fixed: 0` [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/006-live-trials/scratch/trials/run-2-review-rotation/loop-state.jsonl:1]. The fix row carries `p0: 0, p1: 0, fixed: 3` with the note "fixer reported FIXED 3" [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/006-live-trials/scratch/trials/run-2-review-rotation/loop-state.jsonl:2]. `fixed` is not on the COUNTS line; the review's counts and the fix's count come from two different executor outputs. The command rule must be per item kind: a review item reads `COUNTS p0=<n> p1=<n>` from the findings file, a fix item reads `FIXED <n>` from the fix report. [INFERENCE: based on the two state rows and `loop.md:5-6`; iteration 11 finding 9 conflated them]

5. **`deep-loop.yaml` line 51's "Use 0 for each count that is absent" is the silent-zero defect at the command layer.** The step currently says "Set p0_count, p1_count and fixed_count from the executor's observed result. Use 0 for each count that is absent." [SOURCE: .skilled/commands/deep/assets/deep-loop.yaml:51]. A fix executor that omits `FIXED n` then records `fixed: 0` even though the passing test suite proves nothing about the round's findings [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/006-live-trials/scratch/trials/run-2-review-rotation/loop.md:6]. That default feeds `roundFindings` a zero the executor never reported, which is the same silent evidence gap wave 1 found in the runner's missing-counts handling [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/007-graph-teachings-research/research/synthesis-wave-1.md:57]. The rule must separate "not applicable" from "missing": `fixed: 0` is correct on a review row, but a missing applicable line stops the round with `BLOCKED` and no record. Cost is 4 to 6 YAML lines replacing line 51, plus 2 contract lines that name the two lines.

6. **`next` is already the copyable dispatch; the one missing instruction is "record the exact string".** `next` returns `verify` for every ready item [SOURCE: .skilled/skills/system-deep-loop/deep-loop/references/loop-contract.md:88], and the dispatch step already says to run `item.verify` [SOURCE: .skilled/commands/deep/assets/deep-loop.yaml:49]. Adding "record the string `next` printed; do not retype, extend or wrap it" makes iteration 12's runnable-cell rule mechanically true, because equality then compares a copy instead of a translation [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/007-graph-teachings-research/research/iterations/iteration-012.md:25]. One YAML line, zero runner lines.

7. **A `record --from-findings <file>` flag is rejected in favour of the workflow parse.** It would add a file parser and a second read of the findings file inside `validateRecordOptions`, for values the workflow already holds when it runs the verify [SOURCE: .skilled/skills/system-deep-loop/deep-loop/references/loop-contract.md:94] [SOURCE: .skilled/commands/deep/assets/deep-loop.yaml:51-52]. Cost is about 10 to 15 runner lines plus tests against 4 to 6 YAML lines with no new parser and no new file contract. The runner keeps its three flags; the workflow fills them.

### Negative teaching (reference/03)

The reference's admission section is the heavy version of a check the loop already has: registry, policy, budget, depth, reachability and acyclicity run fail-closed before materialization [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/reference/03-graph-primitives-and-snippets.md:279-311]. The loop's small slice is `check` before round one, which is exactly the "admit before materialize" step the draft needs [SOURCE: .skilled/commands/deep/assets/deep-loop.yaml:10-15]. The registry, budget and depth checks have no failure behind them here, consistent with the Q10 rejection list.

## Questions Answered

- **W2:** How can `/deep:loop` draft the goal `Loop:` row and `loop.md` from the situation and fill the findings counts from executor output, with fewer operator steps? **Answer: three intake questions plus a prefilled skeleton in `step_draft_packet`, written evidence bar → verify → executor/mutates, with the cap stated as a default of three; and a per-item counts rule that reads `COUNTS p0=<n> p1=<n>` for review rows and `FIXED <n>` for fix rows, never defaulting an applicable count to zero. Total adopt-now cost is about 10 to 15 YAML lines plus 2 contract lines, zero runner lines and zero new files. Reject `record --from-findings` and the blocked draft/init generator.**

## Questions Remaining

- **W4:** Deletion pass, starting from `--diff-read` (iteration 11 finding 11) and `repaired` (finding 7).
- **W5:** Exact one-retry design and its true line cost, now also covering a fix row that reports `FIXED 0`.
- **W6:** Digest warn-versus-exclude, and the cheaper double-dispatch alternative.
- **W8:** Unmined sources in study 004, `handover.md`, `reference/01`, `reference/03` and `007-expansive-depth-mode`.
- **Q10:** Content is settled; the strategy box remains open because of a question-text mismatch artifact from iteration 1.

## Ruled Out

- **A `record --from-findings <file>` flag.** 10 to 15 runner lines plus tests for a parse the workflow can do in 4 to 6 YAML lines with no new parser.
- **A `loop.cjs draft`/`init` generator.** Already blocked at 60 to 80 lines; the prefilled skeleton plus `check` covers the same steps for a fraction of the cost.
- **Defaulting an absent counts value to zero.** It turns a missing executor report into a clean round, which is the silent-done defect the rotation cap rules exist to prevent.

## Dead Ends

- **A table generator or `check`-time draft.** `check` already returns the normalized table [SOURCE: .skilled/skills/system-deep-loop/deep-loop/references/loop-contract.md:114-120], so a generator would be a second parser with no new output.
- **Copying the reference's admission stack.** Registry, policy, budget and depth checks need a registry and a budget the loop does not have; only "check before materialize" transfers, and it already exists.

## Edge Cases

- **Contradictory evidence:** iteration 11 finding 9 says the state rows carry p0, p1 and fixed values "corresponding" to the COUNTS line [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/007-graph-teachings-research/research/iterations/iteration-011.md:39]; the trial rows show `fixed: 3` on the fix row with the note "fixer reported FIXED 3", so `fixed` comes from the fix report, not the COUNTS line [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/006-live-trials/scratch/trials/run-2-review-rotation/loop-state.jsonl:2]. Resolution: the COUNTS line supplies p0 and p1 for a review row, `FIXED <n>` supplies `fixed` for a fix row, and the command needs both rules. Finding 9's cost estimate stands; its data source was too coarse.
- **Ambiguous input:** "fill the findings counts from executor output" could name only the review executor. Selected reading: both executors, because the fix row is the one that reports `fixed`.
- **Missing dependency:** none. All reads succeeded.
- **Partial success:** none.

## Sources Consulted

- `specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/007-graph-teachings-research/research/steering-wave-2.md:33,40,45`
- `specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/007-graph-teachings-research/research/synthesis-wave-1.md:57,103-121`
- `specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/007-graph-teachings-research/research/iterations/iteration-011.md:37,39,122-133`
- `specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/007-graph-teachings-research/research/iterations/iteration-012.md:25,99-103`
- `specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/007-graph-teachings-research/research/deep-research-strategy.md:49,136-139`
- `.skilled/commands/deep/assets/deep-loop.yaml:5-9,10-15,43-61,49,51,52,63-74`
- `.skilled/skills/system-deep-loop/deep-loop/references/loop-contract.md:20-32,88,92-96,104-110,114-120`
- `specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/006-live-trials/scratch/trials/run-2-review-rotation/loop.md:5-6`
- `specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/006-live-trials/scratch/trials/run-2-review-rotation/loop-state.jsonl:1-2`
- `specs/system-deep-loop/loop-architecture/002-graph-engineering/reference/03-graph-primitives-and-snippets.md:279-311`
- `/Users/michelkerkmeester/MEGA/Development/Skilled/specs/system-deep-loop/loop-architecture/002-graph-engineering/context/agent-swarms/src/lib/realTemplates.ts:2-9`
- `/Users/michelkerkmeester/MEGA/Development/Skilled/specs/system-deep-loop/loop-architecture/002-graph-engineering/context/graph-engineering-master/WORKFLOWS.md:8,23,46`
- `/Users/michelkerkmeester/MEGA/Development/Skilled/specs/system-deep-loop/loop-architecture/002-graph-engineering/context/blog-posts/Graph Engineering with Claude: How to Stop Running a Line and Start Running a Fleet.md:242`
- `/Users/michelkerkmeester/MEGA/Development/Skilled/specs/system-deep-loop/loop-architecture/002-graph-engineering/context/blog-posts/LOOP ⭢ GRAPH ⭢ HARNESS: build the whole pipeline in one sitting.md:44`

## Assessment

- New information ratio: 0.81 (7 findings: 3 fully new, 4 partially new; plus the simplicity bonus for resolving the counts-source contradiction and closing W2)
- Questions addressed: W2
- Questions answered: W2
- Findings: 7

## Reflection

- **What worked and why:** comparing the declared verify cell with the recorded state row exposed the two-line counts source in one pass. The `note` field on the fix row carried "FIXED 3", which is the fact iteration 11's summary omitted; without it the obvious (wrong) automation is to parse the COUNTS line for all three flags.
- **What did not work and why:** iteration 11's cost estimate was read as a data-flow description. It priced the work correctly but flattened two executor outputs into one, so the first draft of the YAML rule would have produced `fixed: 0` on every fix row.
- **What I would do differently:** read the state row's `note` before its counts. The note names the executor's own report format, which is the contract the workflow must parse.

## Recommendations (wave 2, costed)

Ratings are operator UX / automation / reliability / effectiveness. Costs are rough lines or files.

| Change | Where | Cost | Rating | Verdict |
|--------|-------|------|--------|---------|
| Three-question intake plus prefilled skeleton; draft evidence bar → verify → executor/mutates; state the cap default of three | `deep-loop.yaml` `step_draft_packet` | +5-7 YAML lines, 0 runner lines, 0 files | H/H/M/M | adopt-now |
| Per-item counts rule: review reads `COUNTS p0= p1=`, fix reads `FIXED n`; never default an applicable count; missing line stops `BLOCKED` | `deep-loop.yaml` `finding_counts`, `loop-contract.md` record section | 4-6 YAML lines + 2 contract lines, 0 runner lines | H/H/H/M | adopt-now |
| Record the exact `item.verify` string `next` printed | `deep-loop.yaml` dispatch constraints | +1 YAML line | M/M/M/M | adopt-now |
| One paste-ready resume line in the close report | `deep-loop.yaml` `step_report` | +1-2 YAML lines | H/M/L/M | adopt-later; `status` open items is the load-bearing half |
| `record --from-findings <file>` | `loop.cjs` `validateRecordOptions` | 10-15 runner lines + tests | M/M/M/L | reject for now |

Adopt-now total: about 10 to 15 YAML lines and 2 contract lines, zero runner lines and zero new files.

## Recommended Next Focus

Settle **W5** next: specify the one evidence-bearing retry exactly, using the trial's `failed` → `repaired` → `verified` sequence and the new per-item counts rule. A fix row that reports `FIXED 0` is the case the retry must handle without turning into a second `blocked` or a false `done`. Then run **W4** starting from `--diff-read` (delete) and `repaired` (keep), and reserve W6 and W8 for the final iterations.

## SCOPE VIOLATIONS

None. No file outside the iteration, delta and `research.md` write scope was created, edited or deleted; the trial folder and the context repositories were read only.
