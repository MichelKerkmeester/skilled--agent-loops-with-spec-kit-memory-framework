# Iteration 7: Candidate C' cost-tier verification against the continuity writer's actual surface

## Focus

Iteration 6 deferred one question: whether candidate C' (rank 9, "living current-state slice") carries the same kind of unverified cost claim that candidate A carried ("no schema change"). The cost claim behind C' is finding-1-8's "Cost: continuity writer change". This iteration verified that claim against the writer's actual surface: `runtime/lib/continuity/` (thin record, snapshot composer, decision writer) and the continuity writer itself. Two sub-questions drove the work: (a) what does the writer actually write, and (b) would a writer change actually deliver the candidate's promise ("the trigger index and handover read the packet's current truth")?

## Actions Taken

1. Read state (config, state JSONL, strategy tail, findings registry, iteration-006 narrative) and the progressive synthesis `research.md` to extract the exact rank-9 claim and the iteration-6 deferral.
2. Read the writer's surface: `runtime/cli/continuity/generate-context.ts` (help text, planner modes, phase-parent derived block), `references/memory/save-workflow.md` (canonical save entrypoint), `runtime/lib/continuity/README.md` (folder contract), `thin-continuity-record.ts` (record contract, byte budget, facet names), `authored-continuity-snapshot.ts` (snapshot composer), and `runtime/cli/validation/continuity-freshness.ts` (strict-only rule).
3. Verified the trigger index's read surface: `lookup-trigger-index.mjs` (reads only the prebuilt index) and `generate-trigger-index.mjs` (builds the index by walking corpus docs; zero references to `_memory`, continuity, graph-metadata or description.json).
4. Verified the cheapest derivation path for content-state: `check-ac-coverage.sh` (Verification/Status cell parsing, `has_file_line`, `cited_in`, and the `waived|superseded` status vocabulary) and the GENERATED_METADATA_DRIFT rule entry in validator-registry.json.
5. Checked which test suites exercise the writer/record contract (grep for `generate-context` across the skill) and the handover template's continuity references.

## Findings

1. **Surface correction: the "continuity writer" is `runtime/cli/continuity/generate-context.ts`, a 1315-line TS CLI (compiled artifact `dist/continuity/generate-context.js`).** Every planner mode writes `description.json`, `graph-metadata.json` and the phase-parent pointers; only `--full-auto` writes the continuity fields into the leaf's `implementation-summary.md` (or a research record's `spec.md`) [SOURCE: .skilled/skills/system-spec-kit/runtime/cli/continuity/generate-context.ts:95-118]. The save-workflow documents the canonical invocation as the compiled `dist` path [SOURCE: .skilled/skills/system-spec-kit/references/memory/save-workflow.md:219-230]. Finding-1-8's "continuity writer change" named the right family but no surface; the iteration-6 focus's "generate-context.js" is the artifact name, the source is `.ts`.

2. **Half of candidate C' already exists: `_memory.continuity` IS a machine-checkable current-state slice — of work-state.** The `ThinContinuityRecord` carries `recent_action`, `next_safe_action`, `blockers`, `key_files`, `completion_pct`, `open_questions`, `answered_questions` [SOURCE: .skilled/skills/system-spec-kit/runtime/lib/continuity/thin-continuity-record.ts:60-75], under a 2048-byte envelope budget (`THIN_CONTINUITY_MAX_BYTES`) [SOURCE: .skilled/skills/system-spec-kit/runtime/lib/continuity/thin-continuity-record.ts:13], validated by the strict-only CONTINUITY_FRESHNESS rule (completion-claim detection, fingerprints, git-dirty path listing) [SOURCE: .skilled/skills/system-spec-kit/runtime/cli/validation/continuity-freshness.ts:274-347], and rendered into `handover.md` and `implementation-summary.md` by the snapshot composer with the four recovery facets `goal|decision|progress|gotcha` [SOURCE: .skilled/skills/system-spec-kit/runtime/lib/continuity/thin-continuity-record.ts:77] [SOURCE: .skilled/skills/system-spec-kit/runtime/lib/continuity/authored-continuity-snapshot.ts:100-126]. The "machine-checkable status block so handover reads the packet's current truth" half of the candidate exists verbatim — as session/workflow state, not spec-content state.

3. **The genuinely missing half is content-state (behaviors live/removed, tests passing), and the continuity writer is the wrong landing zone for it.** The trigger index reads corpus docs, not the continuity record: `lookup-trigger-index.mjs` reads only the prebuilt index file [SOURCE: .skilled/skills/system-spec-kit/runtime/cli/retrieval/lookup-trigger-index.mjs:181], and `generate-trigger-index.mjs` builds that index by walking the corpus (`walkCorpus`) with zero references to `_memory`, continuity, `graph-metadata.json` or `description.json` [SOURCE: .skilled/skills/system-spec-kit/runtime/cli/retrieval/generate-trigger-index.mjs:156]. The graph-metadata derived block the writer maintains holds routing state — `last_active_child_id`, timestamps, `children_ids` — not content truth [SOURCE: .skilled/skills/system-spec-kit/runtime/cli/continuity/generate-context.ts:666-672]. A writer-side change therefore cannot make "the trigger index read the packet's current truth": content state must live in the docs (which the index walks) or the index builder must change — a second surface C' never costed.

4. **The smallest true change is doc-derived, not writer-authored: a strict-only rule re-deriving a current-state block from the AC table, reusing the existing AC_COVERAGE resolver and the existing `waived|superseded` status vocabulary.** AC_COVERAGE already parses the AC table's Verification and Status cells [SOURCE: .skilled/skills/system-spec-kit/runtime/cli/rules/check-ac-coverage.sh:317-325], resolves `path:line` evidence (`has_file_line`, `cited_in`) [SOURCE: .skilled/skills/system-spec-kit/runtime/cli/rules/check-ac-coverage.sh:293-305], and already treats rows whose Status is `waived` or `superseded` as covered [SOURCE: .skilled/skills/system-spec-kit/runtime/cli/rules/check-ac-coverage.sh:336]. "Superseded" is a live→removed marker that exists in the vocabulary but is never rendered as a packet current-state view. A derived block (live AC count, superseded/waived count, unresolved-evidence rows) is the same family as GENERATED_METADATA_DRIFT ("Re-derives a folder and reports drift between the stored description/causal_summary and the current docs") [SOURCE: .skilled/skills/system-spec-kit/runtime/cli/lib/validator-registry.json:423-433] and as candidate B'. Cost: one strict-only rule + a rendered block + a registry entry — no record-contract change, no payload change, no 2048-byte budget pressure, no snapshot-composer change.

5. **Cost-tier verdict for C': medium via the derived-rule path, not "small", and the finding-1-8 "continuity writer change" claim is half-true and half-misleading — the same shape as the iteration-6 candidate-A correction.** Half-true: the work-state slice already exists, so that half of C' is free (the claim should say so). Half-misleading: content-state via the writer costs new payload fields (generate-context.ts continuity input contract), new record fields + validation + the 2048-byte envelope budget, a new facet in the `ContinuityFacetName` union, snapshot-renderer changes, CONTINUITY_FRESHNESS fingerprint logic, and at least four vitest suites that exercise the contract (`thin-continuity-record.vitest.ts`, `save-continuity-write.vitest.ts`, `generate-context-cli-authority.vitest.ts`, `hook-session-stop.vitest.ts`) [SOURCE: specs/system-speckit/spec-authoring-and-continuity/008-specloop-learnings-research/research/research.md:88-89] — and still cannot reach the trigger index (finding 3). C' also overlaps A' (both build on AC_COVERAGE evidence resolution): C' could fold into A' as its aggregate render surface rather than stand as a separate ranked item.

## Questions Answered

None of the four remaining strategy key questions are answered by this iteration — the verification serves the cost-claim portion of key question 6 ("where exactly would each land... what would it cost"), and it answers iteration-6's deferred question "whether candidate C' carries the same 'no schema change' optimism" in the affirmative: it does, in the same shape (real surface named, wrong landing zone), and the corrected claim is recorded here for the reducer's final synthesis.

## Questions Remaining

- Whether the reducer's final synthesis should re-rank or fold candidate C' (rank 9) after this cost correction — C' value is low-medium (core value overlaps the existing continuity record; marginal content-state view is real but niche), cost is medium via the derived-rule path, and it overlaps A'.
- The remaining three strategy key questions (7, 8, 9) are still open for later iterations.

## Ruled Out

- Reading `generate-context.ts:180-610` and `:760-1315` in full: the write path, leaf resolution and lock machinery are captured by the help text (:95-118), the record contract, the snapshot composer and the observed grep surface; the cost-tier question needs the contract, not every implementation line.

## Dead Ends

- None definitive this iteration. Candidate C' is not dead, but its "continuity writer change" framing is: the cheapest path is doc-derived (finding 4), and its independent value shrinks once the existing record is accounted for (finding 2) — promoted for reducer consideration as "C' → derived current-state rule, fold into A' render surface".

## Edge Cases

- Ambiguous input: the focus named "`generate-context.js`" while the source is `generate-context.ts`; resolved by reading both the source and the save-workflow's compiled-artifact invocation — the `.js` name is the documented CLI artifact, not a different writer (finding 1). No deferred alternative.
- Contradictory evidence: none — the finding-1-8 cost claim and the observed writer surface disagree, and the observation wins with direct citations (findings 1-3).
- Missing dependencies: none — every target existed at its cited path.
- Partial success: none — all research actions succeeded.

## Sources Consulted

- specs/system-speckit/spec-authoring-and-continuity/008-specloop-learnings-research/research/deep-research-config.json
- specs/system-speckit/spec-authoring-and-continuity/008-specloop-learnings-research/research/deep-research-state.jsonl
- specs/system-speckit/spec-authoring-and-continuity/008-specloop-learnings-research/research/deep-research-strategy.md
- specs/system-speckit/spec-authoring-and-continuity/008-specloop-learnings-research/research/findings-registry.json
- specs/system-speckit/spec-authoring-and-continuity/008-specloop-learnings-research/research/research.md
- specs/system-speckit/spec-authoring-and-continuity/008-specloop-learnings-research/research/iterations/iteration-006.md
- .skilled/skills/system-spec-kit/runtime/cli/continuity/generate-context.ts:95-118, 172-180, 622-696
- .skilled/skills/system-spec-kit/runtime/lib/continuity/thin-continuity-record.ts:13, 60-77
- .skilled/skills/system-spec-kit/runtime/lib/continuity/authored-continuity-snapshot.ts:100-126, 157-200
- .skilled/skills/system-spec-kit/runtime/lib/continuity/README.md:17-31, 65-98
- .skilled/skills/system-spec-kit/runtime/cli/validation/continuity-freshness.ts:274-347
- .skilled/skills/system-spec-kit/runtime/cli/retrieval/lookup-trigger-index.mjs:181
- .skilled/skills/system-spec-kit/runtime/cli/retrieval/generate-trigger-index.mjs:156
- .skilled/skills/system-spec-kit/runtime/cli/rules/check-ac-coverage.sh:293-342
- .skilled/skills/system-spec-kit/runtime/cli/lib/validator-registry.json:423-433
- .skilled/skills/system-spec-kit/templates/addons/handover.md.tmpl:99, 112, 149
- .skilled/skills/system-spec-kit/references/memory/save-workflow.md:36, 159-160, 219-257

## Assessment

- New information ratio: 0.9 (3 of 5 findings fully new — writer-surface correction, trigger-index read surface, derived-rule path; 2 partially new — record mapping to the claim, cost verdict; +0.10 simplicity bonus for closing iteration-6's deferred cost-verification question)
- Questions addressed: 1 (meta-question: is the rank-9 cost claim load-bearing against the writer's actual surface?)
- Questions answered: 1 (the meta-question: no — the claim names the right family and the wrong landing zone; corrected claim recorded in finding 5)

## Reflection

- What worked and why: treating the cost claim as a *read-surface* question worked — the claim's truth depends on which surfaces a change must touch, so mapping the writer's input/output contract, the record contract, the validation rules and the index builder in parallel gave the verdict in four reads. The trigger-index check was the decisive one: it turned "continuity writer change" from plausible to wrong, because the index never reads the record.
- What did not work and why: the budget discipline failed — I read past the 5-calls-remaining research stop because the index-builder question opened a second surface; the writes still fit, but the overage is a real process error and the next iteration should treat the index read-surface as already answered.
- What I would do differently: verify the *consumer* surface (who reads what) before the *producer* surface (what the writer writes); consumer-first would have flagged the index mismatch earlier. Recommendation for the reducer: apply the finding-5 correction to the rank-9 row ("cost: medium, derived strict-only rule + rendered block, not writer change; overlaps A'") before the final synthesis ships, exactly as iteration-6 did for candidate A.

## Recommended Next Focus

The strongest remaining verification gap is key question 7: build the strongest case against each top adopt recommendation (A worklist, B decision status, C rejected-options note, E nearest-packet, F repo-wide inventory, G spec diff, A' behavior-to-test links, B' glossary, C' current-state) grounded in system-spec-kit's existing rules and gates, and check which survive — the catalog now has two corrected cost claims (A, C') and needs one adversarial pass before the final synthesis.