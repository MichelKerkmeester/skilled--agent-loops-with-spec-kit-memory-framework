# Iteration 8: Strongest case against each top adopt recommendation (A, B, C, E, F)

## Focus

Key Question 7: build the strongest case against each top adopt recommendation (A pending-decision worklist, B decision status, C rejected-options note, E nearest-packet primitive, F repo-wide inventory on miss), grounded in system-spec-kit's existing rules, gates and past packets, and determine which recommendations survive. This is the adversarial pass the analyst strategy asked for before final synthesis: every claim a recommendation makes about a gap must be checked against the surface that already owns that gap.

## Actions Taken

1. Read `decision-record.md.tmpl` in full — the operator-decisions table header (`ID | Decided | Why | Supersedes | Carried by`), the appendix mandate, and the FILL guidance.
2. Grepped `scan-orphans` across the kit — surfaced the shipped CLI (`match-decision-table.ts`), its documented role (operator-decision-capture.md:39), and its tests.
3. Read the operator-decision-capture catalog flow (capture / sweeps / save / nudge) — the save-time scan-orphans run, the verbatim appendix writer behavior, and the pending-answer nudge.
4. Grepped folder-routing.md and memory-system.md for the routing authority and the no-hit contract; grepped `decision|operator` in validator-registry.json (zero hits); read decision-record-writer.ts for the row fields; grepped past packets for decision-capture / lookup-trigger-index lineage.

## Findings

1. **A's unrecorded-answers half is already shipped.** `match-decision-table --scan-orphans` lists each session whose answers are still pending ([SOURCE: .skilled/skills/system-spec-kit/feature-catalog/ux-hooks/operator-decision-capture.md:39]), is a real CLI mode ([SOURCE: .skilled/skills/system-spec-kit/runtime/cli/continuity/match-decision-table.ts:52]) with tested output ("1 session-alpha", "no session queues with pending records"; [SOURCE: .skilled/skills/system-spec-kit/runtime/cli/tests/match-decision-table.vitest.ts:292-316]), and every save runs it ([SOURCE: .skilled/skills/system-spec-kit/feature-catalog/ux-hooks/operator-decision-capture.md:39]). The pending-answer nudge additionally reports a rising count at turn end across runtimes ([SOURCE: .skilled/skills/system-spec-kit/feature-catalog/ux-hooks/operator-decision-capture.md:47]). A new "worklist command" re-surfaces state the kit already lists; the strongest case against A is that half its named value exists under another name.

2. **The carrier-task join key EXISTS — iteration 6's "no documented join key" is wrong at the schema level.** The writer's `OperatorDecisionEntry` carries `carriedBy: string` — "What carries the decision: requirements, files or anchors" ([SOURCE: .skilled/skills/system-spec-kit/runtime/lib/continuity/decision-record-writer.ts:33-38]) — and `formatDecisionRow` writes it into the table's "Carried by" column ([SOURCE: .skilled/skills/system-spec-kit/runtime/lib/continuity/decision-record-writer.ts:218-221]), which the template names in its header ([SOURCE: .skilled/skills/system-spec-kit/templates/addons/decision-record.md.tmpl:137-138]). The residual uncertainty is *reliability* of the model-written value (the writer writes what the capture hands it; input-normalizer validates the payload, not the referent), not existence of the key.

3. **Zero validator rules touch decision-record rows.** Grep `decision|operator` across validator-registry.json returns no matches ([SOURCE: .skilled/skills/system-spec-kit/runtime/cli/lib/validator-registry.json]). A's carrier-task join and B's closure warning would both be the *first* machine check of a model-written table — the referent resolution (does carriedBy name a real REQ/AC/tasks row) is machinery the kit has only built for acceptance criteria (AC_COVERAGE), never for decision records. That is the real cost center both A and B share, and it is a rule cost, not a command cost.

4. **B duplicates state tasks.md and the continuity record already carry.** Decided = row existence + the Decided text; applied = the carrier task's state in tasks.md and the work-state slice `_memory.continuity` (completion_pct, recent_action) already tracked by the writer. A status column creates two-source drift of exactly the kind the strict-only generated-metadata rules exist to prevent ([SOURCE: .skilled/skills/system-spec-kit/runtime/cli/lib/validator-registry.json:423-433], GENERATED_METADATA_DRIFT family per iteration 7), and it imports a mini state machine into a record whose role is closure — the same pattern that grounded the proposal-state-machine rejection (iteration 5, Class C: no proposal state machine; document-time warn is the fit). The strongest case against B: applied-state is already owned elsewhere; the only honest new piece is the closure warning, which is A's join-reliability question again.

5. **C's data already exists in the record.** The writer "adds the exact question, options and answer to the `operator-answers-verbatim` anchor" ([SOURCE: .skilled/skills/system-spec-kit/feature-catalog/ux-hooks/operator-decision-capture.md:41]) and the template mandates "The options are included so the record preserves the full offered choice set" ([SOURCE: .skilled/skills/system-spec-kit/templates/addons/decision-record.md.tmpl:146]); the "Why" column captures the stated reason ([SOURCE: .skilled/skills/system-spec-kit/templates/addons/decision-record.md.tmpl:135]). A rejected option is the offered set minus Decided — traceable, though not *labeled*. Iteration 2's "a rejected option leaves no trace" is partially stale; the honest gap is an explicit rejection label in template FILL wording (still small), not a new note section. As free text, a rejected-options note is unenforceable by any rule, which makes the "new section" version the weakest kind of documentation change.

6. **E's two named use cases already have owners.** Explicit-target priority is authoritative by design ([SOURCE: .skilled/skills/system-spec-kit/references/structure/folder-routing.md:55]), and the no-target fallback is already "check continuity signals → ask the user → suggest phase-aware path" ([SOURCE: .skilled/skills/system-spec-kit/references/structure/folder-routing.md:260-266]) — that is the interactive miss path. Non-interactive leaf dispatch is already bound: the child-dispatch exemption pre-resolves Gate 3 via the lineage directory ([SOURCE: AGENTS.md:85]). A CWD walk-up re-introduces CWD-inference ambiguity — the exact ground of the Class C rejection of CWD-as-authority (iteration 5) — with lower stakes as a fallback, and its residual machine-caller use case is F's territory.

7. **F collides with the documented no-hit contract.** "The required behavior on a no-hit is to say so. A caller that degrades to an approximate answer, or that reports a broken invocation as an empty result, is wrong in a way this document cannot catch" ([SOURCE: .skilled/skills/system-spec-kit/references/memory/memory-system.md:229]). Rendering the corpus inventory on a Gate 1 miss degrades a clean no-hit into a candidate list and changes the documented miss signal (exit 1 + empty output) that other tooling may parse. Past packet 002-retrieval-lessons-research treated the lookup contract as the thing to check before claiming a gap ([SOURCE: specs/hooks-plugins-extensions/retrieval-integrations/001-sweet-search-integration/002-retrieval-lessons-research/spec.md:127]). Discovery on miss is already an interactive problem owned by Gate 3's folder question, and the inventory data already exists in the corpus walker ([SOURCE: .skilled/skills/system-spec-kit/runtime/cli/spec/repo-era.mjs:96-142]).

8. **Survival verdict and ranking impact.** A survives in reduced form: its shipped half is scan-orphans, and the real open item is carriedBy reliability (a rule cost), not a new command — its rank-1 justification must be rewritten. B does not survive as a schema addition; its closure-warning idea merges into A's join-reliability question and should be folded there. C survives only as template wording, because the data already exists. E survives exactly as iteration 3 scoped it — bounded fallback, never promoted. F does not survive as a miss-behavior change; a separate explicit inventory command (e.g. `lookup --list-packets`) would be the honest form if the machine-caller need is real.

## Questions Answered

- What does the strongest case against each top adopt recommendation look like, grounded in system-spec-kit's existing rules, gates and past packets, and which recommendations survive it? — Answered: cases built against A-F with rule/gate/past-packet grounding; survival verdicts in finding 8.

## Questions Remaining

- For the top three adopt recommendations so far, where exactly would each land in system-spec-kit (validator-registry.json rule entry, template file, continuity writer), what is the smallest change, and what would it cost to build and maintain? (partially worked in iteration 7; the carriedBy reliability question from finding 2 is the residual)
- Which specloop mechanisms in tests/test_cli.py and ui/src/lib/controller.ts (stale-proposal handling, review queue states, conflict or concurrency rules) have not yet been compared with system-spec-kit, and do any change the ranking?
- What is the final ranked list of improvements, each with value, cost, evidence path and a do-not-adopt counterpart, and which ranking claims rest on inference rather than observed evidence?

## Ruled Out

- Re-reading tests/test_cli.py or ui/src/lib/controller.ts this iteration: they belong to Key Question 8, which is the next focus; the counter-case evidence for A-F did not require them.
- Re-verifying the AC_COVERAGE resolver internals: iteration 4 and 7 already mapped the resolver surface; finding 3's zero-hit registry grep is the new evidence and needed no re-read.

## Edge Cases

- Contradictory evidence: iteration 6's "no documented join key" (research.md iteration-6 section) vs decision-record-writer.ts's `carriedBy` field and template "Carried by" column. Resolved in favor of the writer: the key exists at the schema level; the residual is value reliability, stated as such rather than overclaimed.
- Ambiguous input: none — the Next Focus named A-F explicitly.
- Missing dependencies: none.
- Partial success: none.

## Sources Consulted

- .skilled/skills/system-spec-kit/feature-catalog/ux-hooks/operator-decision-capture.md:37-47, 71-77
- .skilled/skills/system-spec-kit/runtime/cli/continuity/match-decision-table.ts:49-55, 394-395
- .skilled/skills/system-spec-kit/runtime/cli/tests/match-decision-table.vitest.ts:289-316
- .skilled/skills/system-spec-kit/runtime/lib/continuity/decision-record-writer.ts:30-38, 102-103, 218-221
- .skilled/skills/system-spec-kit/templates/addons/decision-record.md.tmpl:133-147
- .skilled/skills/system-spec-kit/runtime/cli/lib/validator-registry.json (grep `decision|operator`: zero hits; :423-433 cited from iteration 7)
- .skilled/skills/system-spec-kit/references/structure/folder-routing.md:24-58, 260-266
- .skilled/skills/system-spec-kit/references/memory/memory-system.md:229
- .skilled/skills/system-spec-kit/runtime/cli/spec/repo-era.mjs:96-142
- AGENTS.md:85
- specs/hooks-plugins-extensions/retrieval-integrations/001-sweet-search-integration/002-retrieval-lessons-research/spec.md:127

## Assessment

- New information ratio: 0.81 (5 of 8 findings fully new, 3 partially new)
- Questions addressed: 1 (Key Question 7)
- Questions answered: 1 (Key Question 7)

## Reflection

- What worked and why: reading the *writer and template* as the ground truth for the A/B/C claims worked because those are the artifacts the recommendations would change — the counter-case is strongest exactly where the current surface already implements the claimed gap (scan-orphans for A, verbatim options for C, carriedBy for A's join). The zero-hit registry grep was the decisive negative: it turned "small change" cost claims into "first rule over a model-written table" cost claims.
- What did not work and why: nothing failed; the only tension was that iteration 6's join-key claim had been cited from memory of the catalog flow rather than the writer — re-reading the writer corrected it, which is the pattern this run has now hit three times (findings 5, 7, 2).
- What I would do differently: the survival verdict for B would benefit from one read of the input-normalizer's operatorDecisions validation to confirm whether carriedBy is required or optional — deferred to the Q8/Q9 synthesis rather than spent here.

## Recommended Next Focus

Key Question 8: read tests/test_cli.py and ui/src/lib/controller.ts stale-proposal handling, review queue states and conflict/concurrency rules — the last uncompared specloop surface — and check whether any of them change the ranking (especially whether specloop's apply-after-accept ordering maps onto B's closure-warning idea or onto the carriedBy-reliability question). After that, only the final ranked list (Key Question 9) remains, which must absorb this iteration's verdict: A reduced, B folded into A's join question, C reduced to template wording, E unchanged as bounded fallback, F re-formed as an explicit inventory command or dropped.