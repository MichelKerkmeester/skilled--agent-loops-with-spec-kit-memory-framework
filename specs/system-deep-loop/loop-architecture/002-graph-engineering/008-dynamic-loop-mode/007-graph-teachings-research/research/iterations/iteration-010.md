# Iteration 10: Q9 — Operator Authoring, Compact Status and Resume

## Focus

Q9: How do the sources let an operator author and run a loop with less effort: generated loop tables, templates, compact status with open items, resume? (G9; blog posts, agent-swarms and graph-engineering-master repos, reference/04)

The question has four sub-questions: how a table gets generated, what an authoring template is worth, what a compact run view must contain, and what resume costs. All four are answered below against the current command, workflow, contract and runner. The run's coverage preference picks `graph-engineering-master` (one earlier citation) and `reference/04` (two) as the fresh sources, with one bounded pass over the blog corpus and the agent-swarms docs. The iteration also re-attests Q2's exact strategy text, whose substance iteration 3 settled and `research.md` section 7 records.

## Actions Taken

1. Read the run state (`deep-research-config.json`, nine iteration records, `deep-research-strategy.md`) and confirmed iteration 10 of 10, Q9 as Next Focus, and the `iteration_start` row already present for run 10.
2. Read iteration 9 in full for the Q8 handoff (delete inert declarations; share one verdict payload; leadership order Q9 then Q10) and its note that Q2 needs re-attestation, not re-research.
3. Read the command router (`.skilled/commands/deep/loop.md`, 61 lines) and the workflow (`.skilled/commands/deep/assets/deep-loop.yaml`, 74 lines) to see what the operator is promised: a drafted row and table, and a close report of stop, reason and open items.
4. Read the loop contract (122 lines): the six-column table, the three shape examples, the status fields and the stop order.
5. Read `loop.cjs:600-789`: the findings fold, `getStatus`, `getReadyItems`, `validateRecordOptions` and the `status`/`next` output paths.
6. Read `graph-engineering-master`'s `WORKFLOWS.md:1-80` (nine paste-ready blocks, a one-line resume handoff), `README.md:1-60` and `graph-engineering/SKILL.md:1-60` (teaching mode and visual artifacts).
7. Grepped `agent-swarms` docs for status/resume/progress and read the runs-table lines in `docs.debugging.tsx:59-60`.
8. Grepped the blog corpus for resume, progress-file, checklist and template language; read the three strongest lines in place: the graph's three questions, the harness's resume duty, and the loop skeleton/checklist rule.
9. Grepped `reference/04` for resume and checkpoint evidence and read its GraphARC capability table (ordinary resume landed, interrupt resume partial) and its LangGraph checkpointer section.
10. Read `research.md` in full to re-attest Q2 and to append this iteration's synthesis.

## Findings

1. **The run view must answer three questions; `status` answers two, and the missing one is exactly the resume pointer.** The blog states the bar: at any moment the graph should answer what has already happened, why this route was taken, and where execution can safely resume [SOURCE: /Users/michelkerkmeester/MEGA/Development/Skilled/specs/system-deep-loop/loop-architecture/002-graph-engineering/context/blog-posts/New/Graph Engineering: from 1 prompt to 100 agents running in one system (full 8-step course).md:130]. `status` prints `shape`, `cap`, `round`, `items_done`, `items_total`, `stop` and `reason` [SOURCE: .skilled/skills/system-deep-loop/deep-loop/references/loop-contract.md:102] — what happened and why — but nothing names what is still open. The fold already walks every unit to count done work [SOURCE: .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:661-678], then returns only the counts [SOURCE: .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:680-689]; `next` returns an empty `ready` whenever the stop is not `continue` [SOURCE: .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:700-701]. The command already promises the missing list: its summary says it reports "the runner's stop value, reason and open items" [SOURCE: .skilled/commands/deep/loop.md:61], and the workflow's close step says "Report stop, reason and every item without a latest verified row as open." [SOURCE: .skilled/commands/deep/assets/deep-loop.yaml:70] [SOURCE: .skilled/commands/deep/assets/deep-loop.yaml:74]. So the AI reconstructs the list by hand from the table and the rows. **Recommendation:** extend `getStatus` to also return `open` — the item ids, each with `area` for a repeat unit, as the complement of the existing doneUnits walk — and let `status` print it (the spread at the output path already carries new fields), plus one contract sentence. **Cost:** ~10-15 code lines, 1 contract line, 2 test lines. **Rating:** UX high, automation high, reliability medium, effectiveness medium. **Verdict:** adopt-now.

2. **Resume is already free in this design; the gap is naming it, not building it.** The harness blog draws the boundary: a raw model cannot "persist progress, resume after failure" — that is the harness loop's job [SOURCE: /Users/michelkerkmeester/MEGA/Development/Skilled/specs/system-deep-loop/loop-architecture/002-graph-engineering/context/blog-posts/Harness, Loop, or Graph? Building Reliable Agent Systems at the Right Layer.md:17]. The graph references show what a resume mechanism costs: GraphARC's ordinary checkpoint resume landed but interrupt-style resume remains partial [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/reference/04-reference-implementations.md:321-322], and LangGraph needs a checkpointer plus a `thread_id` to associate state with a run [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/reference/04-reference-implementations.md:450-466]. Our log is append-only and fully folded on every read [SOURCE: .skilled/skills/system-deep-loop/deep-loop/references/loop-contract.md:66] [SOURCE: .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:773], so a crash or a new session needs no repair file: run `status`, then `next`, and continue. **Recommendation:** two contract lines — "To resume after a crash or in a new session, run `status`, then `next`; the log needs no repair." Reject a `resume` subcommand, a checkpoint file and a run/thread id: each adds a second read model for a failure the append-only log already survives. **Cost:** 2 doc lines, 0 code. **Rating:** UX high, automation medium, reliability high, effectiveness medium. **Verdict:** adopt-now (doc wording); reject the machinery.

3. **Authoring should start from the shape example; a table generator is the expensive way to the same result.** `graph-engineering-master` ships nine self-contained paste-ready blocks, one per task, and each block "eats the last one's output" [SOURCE: /Users/michelkerkmeester/MEGA/Development/Skilled/specs/system-deep-loop/loop-architecture/002-graph-engineering/context/graph-engineering-master/WORKFLOWS.md:7-9]. The loop blog's lesson is the same one level down: once the skeleton is correct, a new task is a new specific checklist, not a redesign [SOURCE: /Users/michelkerkmeester/MEGA/Development/Skilled/specs/system-deep-loop/loop-architecture/002-graph-engineering/context/blog-posts/How to Build a Self-Correcting AI Loop That Catches Its Own Mistakes Before You See Them.md:150], and the checklist should be written before the builder prompt [SOURCE: /Users/michelkerkmeester/MEGA/Development/Skilled/specs/system-deep-loop/loop-architecture/002-graph-engineering/context/blog-posts/How to Build a Self-Correcting AI Loop That Catches Its Own Mistakes Before You See Them.md:166]. Our contract already ships the three checklists as List, Rotation and Graph examples [SOURCE: .skilled/skills/system-deep-loop/deep-loop/references/loop-contract.md:34-62], and `check` already returns the parsed contract as a normalized JSON table with `items` and `repeat` [SOURCE: .skilled/skills/system-deep-loop/deep-loop/references/loop-contract.md:114-120]. What is missing is the instruction to start from the example: the workflow's draft step is free prose with requirements [SOURCE: .skilled/commands/deep/assets/deep-loop.yaml:5-9]. **Recommendation:** one or two lines in `step_draft_packet` — "start from the matching shape example in loop-contract.md, replace ids and cells, keep the six columns in order". Reject a `loop.cjs draft`/`init` subcommand: roughly 60-80 lines, a second writer and parsing surface, and it duplicates examples the contract already owns. **Cost:** 1-2 YAML lines, 0 code. **Rating:** UX high, automation low, reliability medium, effectiveness medium. **Verdict:** adopt-now (instruction); reject the generator.

4. **The grammar simplification is also the cheapest authoring win: two declarations leave the minimal list.** Iteration 9 established that the cap and the no-progress exit are inert for list and graph — required for every shape but read only inside the rotation branch [SOURCE: .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:644-659] — and priced the parser change [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/007-graph-teachings-research/research/iterations/iteration-009.md:28]. Q9 adds the operator unit: every declaration is a phrase the author must compose and the checker must cross-check, so deleting the two dead ones shortens the minimal list contract to `Loop: list.` with unchanged behavior. This is the same edit as Q7 finding 5 and Q8 finding 4, not a new one. **Cost:** 0 beyond that edit (~4 parser lines, 1 contract sentence). **Rating:** UX high, automation neutral, reliability medium, effectiveness low. **Verdict:** adopt-now, counted once.

5. **Reject a loop dashboard or visual status page; one status line is the whole view.** `graph-engineering-master`'s teaching mode generates diagrams and HTML because its concepts are shapes a learner must see [SOURCE: /Users/michelkerkmeester/MEGA/Development/Skilled/specs/system-deep-loop/loop-architecture/002-graph-engineering/context/graph-engineering-master/graph-engineering/SKILL.md:33], and `agent-swarms` shows a runs table with model, tokens, cost, status and timestamp because it must scan many runs [SOURCE: /Users/michelkerkmeester/MEGA/Development/Skilled/specs/system-deep-loop/loop-architecture/002-graph-engineering/context/agent-swarms/src/routes/docs.debugging.tsx:59-60]. Our loop has one packet-local log and one serial run, and its whole state is already one JSON line [SOURCE: .skilled/skills/system-deep-loop/deep-loop/references/loop-contract.md:102]. A dashboard would be a second read model with no failure behind it; `status` plus the new `open` list answers the three questions at zero new files. **Cost:** 0. **Rating:** n/a (rejection). **Verdict:** reject; adopt the one-line status instead.

### Recommendation summary

| Recommendation | Rough cost | UX | Automation | Reliability | Effectiveness | Verdict |
|---|---|---|---|---|---|---|
| Add `open` (ids + area) to `status` | ~10-15 code, 1 contract line, 2 test lines | high | high | medium | medium | adopt-now |
| Name `status`→`next` as the resume path; no checkpoint store | 2 doc lines | high | medium | high | medium | adopt-now (doc); reject a `resume` subcommand |
| Start the draft from the matching contract example | 1-2 YAML lines | high | low | medium | medium | adopt-now; reject a `draft`/`init` generator |
| Delete cap and no-progress for list/graph (same Q7/Q8 edit) | 0 new | high | neutral | medium | low | adopt-now, counted once |
| Loop dashboard or visual status page | 0 | n/a | n/a | n/a | n/a | reject |

**Q9 answer in one line:** the sources ask for a run view that says what happened, why, and where to resume — our `status` has the first two and can get the third by printing the `open` list it already computes; resume is then just `status` then `next`, the author starts from the contract's shape example instead of a generator, and the two dead declarations leave the grammar.

## Ruled Out

- **A `resume` subcommand or checkpoint store.** The log is append-only and folded on every read, so a crash needs no repair; a checkpoint file would be a second read model (and GraphARC's own interrupt resume is still partial).
- **A `loop.cjs draft`/`init` generator.** ~60-80 lines, a second writer and parsing surface, duplicating the contract's three examples; the workflow already drafts and `check` already returns the normalized table.
- **A loop dashboard or HTML status page.** One serial run and one JSON status line; the dashboard answers a many-run question the loop does not have.
- **Printing `open` from `next` at every stop.** `next` deliberately returns no ready items once stopped; the closure view belongs to `status`, and one field is cheaper than changing two payloads.

## Dead Ends

- **`agent-swarms` dashboard and debugging docs as a compact-status source.** The runs table exists to scan many parallel runs (model, tokens, cost, timestamp); it offers no resume or compact-status teaching for a single serial loop.
- **`graph-engineering-master` as an executable status/resume artifact.** It is a documentary skill and workflow package; only its paste-ready block structure and its one-line resume handoff transfer.

## Edge Cases

- **Ambiguous input:** none. Q9 named four sub-questions and each is answered in order; nothing in the dispatch conflicted with the strategy.
- **Contradictory evidence:** `graph-engineering-master`'s teaching mode says to generate visual artifacts [SOURCE: /Users/michelkerkmeester/MEGA/Development/Skilled/specs/system-deep-loop/loop-architecture/002-graph-engineering/context/graph-engineering-master/graph-engineering/SKILL.md:33], while finding 5 rejects a loop dashboard. Resolution: the teaching artifact serves a learner who must see a concept's shape; the loop's operator needs a decision line, and the failure a dashboard would prevent (not knowing what to do next) is already covered by `status` plus `open`.
- **Missing dependencies:** none. Context-repository files were read with absolute-path `sed`/`rg` because the Read tool refuses the external directory; that is iteration 2's recorded read-path constraint, not a finding.
- **Partial success:** none. All named sources were readable and every finding carries a citation.

## SCOPE VIOLATIONS

None. No file outside the allowed iteration artifacts and `research.md` was written; the command, workflow, contract, runner and all context repositories were read only.

## Sources Consulted

- `specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/007-graph-teachings-research/research/deep-research-config.json:1-117` — topic, budgets, lineage session id.
- `specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/007-graph-teachings-research/research/deep-research-state.jsonl` — nine iteration records; iteration 10 is next.
- `specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/007-graph-teachings-research/research/deep-research-strategy.md:38-47,99-368,475` — question text, exhausted approaches, Next Focus.
- `specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/007-graph-teachings-research/research/iterations/iteration-009.md:1-113` — Q8 handoff and Q2 re-attestation note.
- `specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/007-graph-teachings-research/research/research.md:62,68-74` — Q2 settled and its substance.
- `.skilled/commands/deep/loop.md:52-61` — presentation boundary and close-report promise.
- `.skilled/commands/deep/assets/deep-loop.yaml:5-9,63-74` — draft step, status outputs and open-items report.
- `.skilled/skills/system-deep-loop/deep-loop/references/loop-contract.md:26-32,34-62,66,102,104-110,114-120` — table format, examples, log ownership, status fields, stop order, check output.
- `.skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:644-659,661-689,700-701,773-777` — rotation-only stop reads, doneUnits walk, ready-at-stop, state read and status print.
- `specs/system-deep-loop/loop-architecture/002-graph-engineering/reference/04-reference-implementations.md:321-322,450-466` — GraphARC resume status; LangGraph checkpointer and thread id.
- `/Users/michelkerkmeester/MEGA/Development/Skilled/specs/system-deep-loop/loop-architecture/002-graph-engineering/context/graph-engineering-master/WORKFLOWS.md:7-9,45-46` — nine paste-ready blocks; one-line paste-back resume.
- `/Users/michelkerkmeester/MEGA/Development/Skilled/specs/system-deep-loop/loop-architecture/002-graph-engineering/context/graph-engineering-master/graph-engineering/SKILL.md:33` — teaching mode generates visual artifacts.
- `/Users/michelkerkmeester/MEGA/Development/Skilled/specs/system-deep-loop/loop-architecture/002-graph-engineering/context/blog-posts/New/Graph Engineering: from 1 prompt to 100 agents running in one system (full 8-step course).md:130` — the three questions a run view must answer.
- `/Users/michelkerkmeester/MEGA/Development/Skilled/specs/system-deep-loop/loop-architecture/002-graph-engineering/context/blog-posts/Harness, Loop, or Graph? Building Reliable Agent Systems at the Right Layer.md:17` — persist progress and resume are harness duties.
- `/Users/michelkerkmeester/MEGA/Development/Skilled/specs/system-deep-loop/loop-architecture/002-graph-engineering/context/blog-posts/How to Build a Self-Correcting AI Loop That Catches Its Own Mistakes Before You See Them.md:150,166` — reuse the skeleton; write the checklist first.
- `/Users/michelkerkmeester/MEGA/Development/Skilled/specs/system-deep-loop/loop-architecture/002-graph-engineering/context/agent-swarms/src/routes/docs.debugging.tsx:59-60` — runs table for scanning many runs.

## Assessment

- New information ratio: 0.90 — 3 of 5 findings are fully new (the missing where-to-resume answer and its cheap `open` field, the copy-the-example authoring rule, and the dashboard rejection) and 2 are partially new (the resume wording extends iteration 6's replay rejection; the grammar simplification restates Q7/Q8 with a UX unit), scoring (3 + 0.5×2)/5 = 0.80, plus the +0.10 simplicity bonus for closing Q9 with zero new files and one added output field.
- Questions addressed: Q9; Q2 re-attested.
- Questions answered: Q9; Q2's exact strategy text, whose substance iteration 3 settled and `research.md` section 7 records.
- Findings: 5 (3 new, 2 partially new).

## Reflection

- **What worked and why:** reading the command workflow and the status fold together. The workflow already promises "open items" and the runner already walks every unit to count done work, so the gap was an intent/code mismatch, not a missing feature; the fix is one output field, not a new layer. The GEM/blog comparison then supplied the bar for that field — what happened, why, where to resume.
- **What did not work and why:** no blog post describes a compact status for a serial runner; the closest statement is the graph's three questions, which had to be mapped down to the loop. The agent-swarms dashboards are a many-run artifact and gave no transferable status teaching.
- **What I would do differently:** check the command's promised outputs against the runner's actual payloads at the start of any UX iteration. That one comparison would have found the missing `open` list before reading the source corpus.

## Questions Answered

- **Q9 — How do the sources let an operator author and run a loop with less effort: generated loop tables, templates, compact status with open items, resume?** Answered. The run view bar is what happened, why, and where to resume; `status` can print the `open` list it already computes (~10-15 lines), which makes `status` the resume line; resume needs no checkpoint store because the log is append-only and folded on every read; authoring starts from the contract's shape example (1-2 workflow lines) rather than a generator; and deleting the two dead declarations shortens the minimal list contract. A dashboard and a `draft`/`init` subcommand are rejected with the cheaper alternative named.
- **Q2 — Should list, rotation and graph collapse into one shape with optional after and repeat, and how do the sources express prerequisites and rotations?** Re-attested, no new research. The substance was settled in iteration 3: `after` is legal on every shape, the shape word survives only as a rotation/repeat cross-check, and the three examples remain [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/007-graph-teachings-research/research/research.md:62] [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/007-graph-teachings-research/research/research.md:68-74].

## Questions Remaining

- Q10: Which heavy teachings should we reject outright, with what cheaper alternative, and when does the loops-versus-graphs guidance say a graph is not needed at all? This iteration is the last scheduled one (10 of 10); Q10 remains open unless the run is extended.

## Recommended Next Focus

Q10: Which heavy teachings should we reject outright, with what cheaper alternative, and when does the loops-versus-graphs guidance say a graph is not needed at all? (all; studies 004 and 006, reference/01 and 02, context-index.md, handover.md). Q9 leaves Q10 a clean closing brief: the loop's UX additions are one output field and two doc lines, so the final pass should reject the heavy machinery by name and use the loops-versus-graphs threshold to say when the loop itself is the right tool.
