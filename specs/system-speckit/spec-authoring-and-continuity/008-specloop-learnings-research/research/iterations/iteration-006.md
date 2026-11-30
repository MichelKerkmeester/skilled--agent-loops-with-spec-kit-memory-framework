# Iteration 6: Final-deliverable integrity audit

## Focus

All five key questions are resolved (strategy Section 3, all checked; registry shows 0 open questions; convergence 0.9). With no open questions and a max-iterations stop policy, this iteration took the lowest-coverage area: the integrity of the **final deliverable itself**. The topic contract asks for "ranked, concrete, evidence-cited improvements" plus a grounded do-not-adopt list; the synthesis (`research/research.md`) carries both a ranked adoption list (items 1-10) and a final "Not to adopt" section (Classes A-D). Two open risks existed: (a) the ranked list and the rejection classes could contradict each other, and (b) several load-bearing citations behind the final catalog had never been independently re-read (a resolved tag only proves path+line exist, not that the line says what the finding claims). This iteration audited both.

## Actions Taken

1. Read strategy tail (Next Focus: "[All tracked questions are resolved]"), the progressive synthesis `research/research.md` (full catalog), and the packet `spec.md` (open questions section).
2. Read `runtime/cli/lib/validator-registry.json:330-445` to re-verify the SPEC_DOC_INTEGRITY / TEMPLATE_SOURCE / strict-only generated-metadata citations that ground the Class A rejections and the iteration-5 correction.
3. Read `runtime/cli/rules/check-spec-doc-integrity.sh:80-119` to re-verify the `.md`-only extraction claim that grounds candidate B' (checked glossary) as collision-free.
4. Read `feature-catalog/ux-hooks/operator-decision-capture.md` (full) to re-verify the iteration-2 grounding behind ranked items 1-3 (worklist, decision status, rejected-options note).

## Findings

1. **Contradiction in the final deliverable: export is both ranked (item 10) and rejected (Class B).** The ranked adoption list carries "10. **D/D' — export rendering** (rank last)" [SOURCE: specs/system-speckit/spec-authoring-and-continuity/008-specloop-learnings-research/research/research.md:63], but the final "Not to adopt" section formally rejects "export/read-only HTML rendering (low value; the `published()` strip implies the raw spec is not owner-consumable)" [SOURCE: specs/system-speckit/spec-authoring-and-continuity/008-specloop-learnings-research/research/research.md:82]. The item-10 framing is stale: candidate D was "rank last" from iteration 1, then iteration 5 hardened it to a Class B rejection. The final "Not to adopt" section is authoritative (it is the consolidated answer to Key Question 5); the ranked list must drop D/D' or mark it "rejected — see Class B". Severity P1: a consumer of the deliverable would read item 10 as an adoptable candidate.

2. **Verified: the SPEC_DOC_INTEGRITY / TEMPLATE_SOURCE / strict-only citations resolve and say what iteration 5 claimed.** `validator-registry.json:344-352` is SPEC_DOC_INTEGRITY with `severity: "error"` and description "Verifies inline markdown references resolve within spec docs"; `:354-360` is TEMPLATE_SOURCE with `severity: "error"`; `:402-433` is the strict-only cluster — CONTINUITY_FRESHNESS (402-409, `strict_only: true`), GENERATED_METADATA_INTEGRITY (411-421, `strict_only: true`), GENERATED_METADATA_DRIFT (423-433, `strict_only: true`, "Re-derives a folder and reports drift between the stored description/causal_summary and the current docs"). The iteration-5 correction (the rejection reasons name real rules, not a paraphrased "clean-document" term) is grounded line-for-line. [SOURCE: .skilled/skills/system-spec-kit/runtime/cli/lib/validator-registry.json:344-360, 402-433]

3. **Verified: the `.md`-only extraction claim holds, so candidate B' (checked glossary) provably cannot collide with SPEC_DOC_INTEGRITY.** Both extractor paths require a `.md` target: the reference-definition regex at `check-spec-doc-integrity.sh:93` (`[label]: ./path.md` form, `\.md` in target) and the inline-link regex at `:104` (`\[[^]]+\]\(<?[^)>]+\.md([^)>]*)?>?\)`). A glossary `[term](definition-id)` link carries no `.md` and is not followed, so a dangling-link validator for definitions would not be double-reported or misresolved by the existing rule. Residual nuance: an id that *contains* ".md" would be followed, so the glossary id syntax should forbid `.md`-shaped ids — a naming rule, not a blocker. [SOURCE: .skilled/skills/system-spec-kit/runtime/cli/rules/check-spec-doc-integrity.sh:93,104]

4. **Verified: ranked items 1-3 ground correctly against the capture feature, and the capture doc is a third independent source for the seven-runtime claim.** `operator-decision-capture.md` confirms the one-directional flow (answer → per-session queue → `decision-record.md` row at save, lines 19, 41), the absence of pending/decided/applied state and of any task-application link (the writer upserts rows; nothing ties a row to a task), and the bare-count nudge (line 47). The doc also names its runtime adapters: Claude, Pi, OpenCode, Devin, DSH, Vibe, Codex — seven runtimes, matching session-handover-loop.md:30 and changelog v2.12.22.0.md:34-35 with the same "vibe vs hermes" naming variance iteration 5 already flagged. [SOURCE: .skilled/skills/system-spec-kit/feature-catalog/ux-hooks/operator-decision-capture.md:19,41,47]

5. **Cost correction on ranked item 1 (candidate A, pending-decision worklist): the "no schema change" claim is optimistic on its second half.** The unrecorded-answers half (a) is already half-built: `match-decision-table.ts --scan-orphans` "lists each session whose answers are still pending, so the operator hears about answers from a session that ended without a save" [SOURCE: .skilled/skills/system-spec-kit/feature-catalog/ux-hooks/operator-decision-capture.md:39,74]. A worklist command is then a read-only *surface* over existing state, not a new capability — cheaper than "cheapest" implies, but also lower novelty. The carrier-task half (b) has no documented join key: the writer matches rows by `sourceKey`/Q id and by question+answer text, and nothing links a decision row to a tasks.md row [SOURCE: .skilled/skills/system-spec-kit/feature-catalog/ux-hooks/operator-decision-capture.md:41]. "No schema change" therefore needs either a defined join (e.g., a REQ/AC id in the decision row) or the worklist degrades to listing rows for manual matching. Severity P1: this is the top-ranked adoption item; its cost claim should be corrected before the reducer's final synthesis ships.

6. **Deliverable completeness after reconciliation: 9 adoptable candidates, 12 rejected mechanisms, all topic contract terms covered.** With D/D' moved from rank 10 to the Class B rejection, the adoption list is A, B, C (iteration 2), E, F, G (iteration 3), A', B', C' (iterations 1+4). The 12 do-not-adopt items all sit in Classes A-D (5 + 3 + 2 + 2), and the spec.md open question "What can Skilled's system-spec-kit learn from specloop to improve itself, and what should it not adopt?" [SOURCE: specs/system-speckit/spec-authoring-and-continuity/008-specloop-learnings-research/spec.md:122] is answered by the synthesis. The packet spec remains a Level-1 scaffold (unfilled template rows) — the research artifacts, not the scaffold, are the deliverable, which the spec's own Research Context note already states [SOURCE: specs/system-speckit/spec-authoring-and-continuity/008-specloop-learnings-research/spec.md:124].

## Questions Answered

None — all five strategy key questions were already resolved in iterations 1-5. This iteration answered the *meta-question* of whether the deliverable is internally consistent and its citations load-bearing (it is not fully: finding 1; mostly: findings 2-6).

## Questions Remaining

- Whether the reducer's final synthesis should re-rank items 1-3 after the candidate-A cost correction (reducer-owned decision, recorded here for its use).
- Whether candidate C' (living current-state slice, rank 9) carries the same "no schema change" optimism as candidate A did; it cites a continuity-writer change, which is a real schema/code change — its cost tier should be checked against the continuity writer's `generate-context.js` surface before final synthesis (deferred: not load-bearing for any question, and the write budget belongs to the deliverable audit).

## Ruled Out

- Re-reading specloop source to re-derive any rejected mechanism: already BLOCKED in strategy Section 9 (iteration 5); the collision surfaces were the open work and are now verified (findings 2-3).
- Re-verifying the seven-runtime claim in session-handover-loop.md:30 and changelog v2.12.22.0.md:34-35 directly: finding 4 provides a third independent source with the same count, making a re-read of the first two redundant.

## Dead Ends

None definitive this iteration. Candidate item 10 (D/D') is effectively dead as an adoption candidate — promoted for reducer confirmation as "export → Class B rejection, remove from ranked list".

## Edge Cases

- Ambiguous input: none — the focus (deliverable integrity) was the only remaining productive direction; strategy "Next Focus" was empty and no key questions remained.
- Contradictory evidence: one contradiction found and resolved — ranked item 10 (D/D' export, "rank last") vs final Class B rejection of export. Both sides cited (findings 1); resolution: the consolidated "Not to adopt" section is authoritative because it is the direct answer to Key Question 5 and is grounded in registry rules verified in finding 2.
- Missing dependencies: none — all four verification targets existed at their cited paths.
- Partial success: none — all four research actions succeeded.

## Sources Consulted

- specs/system-speckit/spec-authoring-and-continuity/008-specloop-learnings-research/research/deep-research-config.json
- specs/system-speckit/spec-authoring-and-continuity/008-specloop-learnings-research/research/deep-research-state.jsonl
- specs/system-speckit/spec-authoring-and-continuity/008-specloop-learnings-research/research/deep-research-strategy.md
- specs/system-speckit/spec-authoring-and-continuity/008-specloop-learnings-research/research/findings-registry.json
- specs/system-speckit/spec-authoring-and-continuity/008-specloop-learnings-research/research/research.md
- specs/system-speckit/spec-authoring-and-continuity/008-specloop-learnings-research/spec.md
- .skilled/skills/system-spec-kit/runtime/cli/lib/validator-registry.json:330-445
- .skilled/skills/system-spec-kit/runtime/cli/rules/check-spec-doc-integrity.sh:80-119
- .skilled/skills/system-spec-kit/feature-catalog/ux-hooks/operator-decision-capture.md

## Assessment

- New information ratio: 0.67 (2 of 6 findings fully new — the export contradiction and the candidate-A cost correction; 4 partially new confirmations/synthesis)
- Questions addressed: 1 (meta-question: is the deliverable consistent and its evidence load-bearing?)
- Questions answered: 1 (the meta-question: no — finding 1 and finding 5 require corrections before final synthesis)

## Reflection

- What worked and why: treating the deliverable as the research target worked because the contradiction was only visible by reading the synthesis *as a whole* — the ranked list and the rejection section were written by different iterations and never reconciled. The citation re-reads worked because they targeted exactly the claims that had been cited from memory of prior reads (registry ranges, extractor regexes) rather than re-deriving anything.
- What did not work and why: nothing failed; the only deliberate skip (re-reading the two seven-runtime sources) was covered by the third independent source in finding 4.
- What I would do differently: the export item should have been reconciled at iteration 5 when the rejection classes were first written — the ranked list in research.md is updated progressively, so each iteration that *changes* a candidate's status should also update its rank entry in the same edit. Recommendation for the reducer's final synthesis: reconcile the ranked list against the rejection classes as a closing step (exactly what this iteration did for export), and apply the candidate-A cost correction before shipping the catalog.

## Recommended Next Focus

Verify the cost tier of ranked item 9 (candidate C', living current-state slice) against the continuity writer's actual surface (`runtime/lib/continuity/` and `generate-context.js`), since finding 5 showed the cheapest-ranked item carried an unverified "no schema change" claim — the same check applied to the remaining rank-9 claim would close the last unverified cost assertion in the catalog.