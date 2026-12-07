# Iteration 3: memory, skills and skill proposals against OpenBot automatic learning

## Focus
Frontier node F-1-006. The iteration asked which gaps remain between OpenBot memory and automatic learning and the skilled bots memory, skills and skill proposal logic, and which improvements a small team would notice first. Scope read: `memory.ts`, `skills.ts`, `skill-proposal.ts` and OpenBot's `docs/automatic-learning.md`.

## Actions Taken
1. Read OpenBot's automatic-learning document for the review surface, the provenance it shows, the batch controls and the analysis model.
2. Read `memory.ts` for the file bounds, the entry shape and the append and forget rules.
3. Read `skills.ts` for the per-skill and total byte budgets and the pin model.
4. Read `skill-proposal.ts` for what a proposal records and what the generated draft actually contains.
5. Read the 013 verdict rows for the memory and skill scenarios to see which bounds the operator already exercised.

## Findings
1. Memory is a hard-capped file that refuses rather than evicts: `MEMORY_LIMITS` is 60 entries, 3600 bytes and 400 characters per entry, and the module states a file past either bound is refused and never rewritten, so once a bot's memory fills every new `remember` is refused and the operator must forget entries by hand. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/memory.ts:25] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/memory.ts:24]
2. Memory entries carry no run provenance: `MemoryEntryInput` is `type`, `date`, `actor`, `source` and `text`, where `source` is a free string rather than a run id, so a stored fact cannot be traced back to the run that produced it, while OpenBot's skill review shows the conversations and recordings a proposal came from. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/memory.ts:41] [SOURCE: specs/system-skilled-bots/context/OpenBot-main/docs/automatic-learning.md:78]
3. A skill proposal is built from exactly one run: `ProposalRecord` holds a single `runId` and `buildDraft` takes one `runId` and one `runFolder`, so a proposal cannot synthesise across several runs the way OpenBot's analysis runs over many conversations and recordings. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/skill-proposal.ts:43] [SOURCE: specs/system-skilled-bots/context/OpenBot-main/docs/automatic-learning.md:29]
4. The generated draft is a stub the operator must rewrite: `buildDraft` writes a description reading "Proposed from run <id> of bot <id>. Rewrite this line before the skill goes live." and a body that only says to use the skill when a run repeats what that run did, so the proposal carries no distilled procedure. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/skill-proposal.ts:124]
5. Approving a proposal does not install it: the CLI help states the operator moves a confirmed draft into `.skilled/skills/<name>/` themselves, so the approve step ends in a manual file move and nothing verifies that the moved skill loads. [SOURCE: .skilled/bin/bots.cjs:73]
6. There is no batch review or auto-approve: OpenBot offers "Learn now" and an "Approve new skills automatically" pass every 15 minutes, while skilled bots answers one proposal item at a time through `bots answer` with the three item kinds `decision`, `memory-proposal` and `skill-proposal`. [SOURCE: specs/system-skilled-bots/context/OpenBot-main/docs/automatic-learning.md:79] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/needs-you.ts:35]
7. Skills are capped at 16 KiB each and 20 KiB in total: `SKILL_MAX_BYTES` is 16384 and `SKILLS_TOTAL_MAX_BYTES` is 20480, so three 8 KiB skills already exceed the total and the operator must prune before a fourth can load. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/skills.ts:29]
8. The 013 run confirms the bounds are enforced and that the checker's budget diagnostics were the weak point: BOT-050 records both bounds refused with their exits and the file unchanged, and the first-pass BOT-057 row stands as FAIL because the checker printed `skills-unknown` where the scenario expected `skills-too-large` and `skills-over-budget`. [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/013-manual-testing-scenarios/scratch/verdicts-rest.csv:6] [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/013-manual-testing-scenarios/scratch/verdicts-rest.csv:13]

## Ruled Out
- Treating the memory cap as a defect: the module states the refusal is deliberate, so the opportunity is an eviction or promotion policy, not a larger cap.
- Reading the memory block label as a gap: the block is explicitly labelled untrusted data that cannot change a run's posture, which is stronger than OpenBot's equivalent and is a strength to keep.

## Dead Ends
- Looking for a cross-run analysis entry point in `skill-proposal.ts`: every exported function takes one `runId`, so no cross-run path exists to extend.

## Edge Cases
- Ambiguous input: none. The node named four files and all four were readable.
- Contradictory evidence: none. The 013 verdict rows agree with the module headers about the enforced bounds.
- Missing dependencies: none.
- Partial success: none.

## Sources Consulted
- `.skilled/skills/system-skilled-bots/runtime/lib/memory.ts:24`
- `.skilled/skills/system-skilled-bots/runtime/lib/memory.ts:25`
- `.skilled/skills/system-skilled-bots/runtime/lib/memory.ts:41`
- `.skilled/skills/system-skilled-bots/runtime/lib/skills.ts:29`
- `.skilled/skills/system-skilled-bots/runtime/lib/skill-proposal.ts:43`
- `.skilled/skills/system-skilled-bots/runtime/lib/skill-proposal.ts:124`
- `.skilled/skills/system-skilled-bots/runtime/lib/needs-you.ts:35`
- `.skilled/bin/bots.cjs:73`
- `specs/system-skilled-bots/context/OpenBot-main/docs/automatic-learning.md:29`
- `specs/system-skilled-bots/context/OpenBot-main/docs/automatic-learning.md:78`
- `specs/system-skilled-bots/context/OpenBot-main/docs/automatic-learning.md:79`
- `specs/system-skilled-bots/003-openbot-parity-build/013-manual-testing-scenarios/scratch/verdicts-rest.csv:6`
- `specs/system-skilled-bots/003-openbot-parity-build/013-manual-testing-scenarios/scratch/verdicts-rest.csv:13`

## Assessment
- New information ratio: 0.94
- Questions addressed: Which gaps remain between OpenBot memory and automatic learning and the skilled bots memory, skills and skill proposal logic, and which improvements would a small team notice first?
- Questions answered: Which gaps remain between OpenBot memory and automatic learning and the skilled bots memory, skills and skill proposal logic, and which improvements would a small team notice first?

## Reflection
- What worked and why: reading OpenBot's review surface before the skilled bots modules made the provenance and batch-control gaps visible as missing fields and missing verbs rather than as vague differences.
- What did not work and why: the memory module has no eviction path at all, so the cap finding had to rest on the refusal rule rather than on a missing computation.
- What I would do differently: read `skill-proposal.ts` before `skills.ts`, because the draft builder explains why the byte budgets matter so little in practice.

## Recommended Next Focus
Frontier node F-2-007: what single machine-readable error envelope every bots verb should emit under `--json`, and which exit code each refusal reason should map to so a script can branch without parsing prose.
