# Review Iteration 004

## Dispatcher

- Mode: review (deep-review loop, fan-out lineage `devin`)
- Session: fanout-devin-1795942815799-kltu0c, generation 1, lineageMode new
- Iteration: 4 of 24
- Frontier node: F-1-004 (depth 1), the channel modules, their inventory doc and the playbook that gates them
- Dimension: maintainability
- Operator review focus: docs that name a verb, flag, field or file the code lacks, and every seeded row confirmed or refuted with its F id.
- Sources read this iteration: `README.md` channel rows, `check_readme_references.py` (resolution contract), the manual-testing playbook index (channels section, review protocol) and `conversations/channel-link-and-reply.md`.

## Files Reviewed

- `.skilled/skills/system-skilled-bots/runtime/lib/README.md:81-92`
- `.skilled/skills/sk-doc/sk-create-readme/scripts/check_readme_references.py:15-80, 236-260`
- `.skilled/skills/system-skilled-bots/manual-testing-playbook/manual-testing-playbook.md:63-73, 934-949`
- `.skilled/skills/system-skilled-bots/manual-testing-playbook/conversations/channel-link-and-reply.md:3, 27-33, 96-98`

## Findings - New

### P0 Findings

None.

### P1 Findings

1. **The shipped `bots channel unlink` verb has no scenario anywhere in the playbook** -- `.skilled/skills/system-skilled-bots/manual-testing-playbook/manual-testing-playbook.md:934` -- the channels section holds one scenario (BOT-058, the queue and `unknown` state), and the link scenario covers linking, the roster refusal and a numbered reply but never the revocation path (`conversations/channel-link-and-reply.md:3,27-33`). The verb exists and does real work: `bots.cjs:91,339,1268` parses it, `unlinkChannel` switches the channel off and removes every link of that channel (`channel-link.ts:437-476`). Confirms seeded F022 (B-08).
   Finding class: instance-only
   Scope proof: `grep -rn "channel unlink" manual-testing-playbook/` returns no hit; the 13 `unlink` matches in the folder are the "unlinked" state, not the verb.
   Affected surface hints: ["manual-testing-playbook channels section", "channel-link unlinkChannel", "bots channel unlink verb"]
   Case: `unlinkChannel` stops removing links after a refactor, and a release still passes the playbook because no scenario runs the verb, so a revoked chat keeps answering.

### P2 Findings

1. **Two state-root-relative code spans are written as if they were repository paths** -- `.skilled/skills/system-skilled-bots/runtime/lib/README.md:82` -- the `channel-link.ts` row writes `operators.json` and the `channel-queue.ts` row writes `channels/queue/`, both of which live under the resolved state root (`state-root.ts:207-233`). The README's own reference checker resolves a code span only from the README folder, the nearest `package.json` parent and the repository root (`check_readme_references.py:60-62`), so neither token can resolve where it is written. Confirms seeded F011 (C-06) in part: the README side is proven; the checker's treatment is not run here.
   Finding class: instance-only
   Scope proof: the two tokens are the only state-root paths written bare in the channel rows; every other path in those rows is a sibling module name that resolves from the README folder.
   Affected surface hints: ["runtime/lib/README.md channel rows", "check_readme_references.py resolution"]
   Case: the S5 readme-references check runs over this README and reports `operators.json` and `channels/queue/` as unresolved, so a doc that is correct about the state layout fails the check that guards it.

## Traceability Checks

- `checklist_evidence` — partial. This iteration settles the last seeded row it could reach without the checker's runtime behaviour: F022 confirmed at P1. F011 is confirmed on the README side and left partial on the checker side. Rows F012-F021 and F023-F024 remain unreached; they name the crate rules, the hub vocabulary, the trigger index, the probe results and three more playbook gaps, and they belong to the next frontier work rather than this node's channel scope.
- `spec_code` — pass. The verb F022 names is implemented on three code paths (`bots.cjs:339,1268`, `channel-link.ts:437-476`), so the gap is coverage, not implementation.

## Integration Evidence

- `.skilled/commands/deep/assets/deep-review.yaml` `step_dispatch_iteration` binds this iteration's FRONTIER block from `frontier-admit.cjs block --node-id F-1-004 --dimension maintainability`.
- `.skilled/skills/system-skilled-bots/manual-testing-playbook/manual-testing-playbook.md` is the release gate the seeded row names; it is read-only for this lineage.

## Edge Cases

- F011 is split: the README half is proven by the file's own text and the checker's documented resolution set, and the checker half would need the tool run over the file, which this lineage does not do. The finding is recorded at P2 with that limit stated rather than raised to P1 on inference.
- The playbook's §5 protocol does not state "every verb needs a scenario", so F022's severity rests on the revocation path being security-relevant rather than on an explicit coverage rule. That is stated in the finding so a reader can re-grade it.

## Confirmed-Clean Surfaces

- The channel rows' import lists match the modules: `channel.ts` imports `state-root.ts` only, `channel-link.ts` imports `actor.ts`, `channel.ts`, `state-root.ts`, and the three chat transports import the same eight modules the README names.
- Every channel module opens with a MODULE banner and a purpose paragraph, and each public function carries a doc comment that states its refusal names; the pattern is uniform across the nine files read this run.

## Ruled Out

- The README's "one concern per file" claim — ruled out as a defect: each of the nine channel modules owns one concern (contract, link, approval index, queue, five transports), and the split is stated in the module banners.
- The duplicated Slack button cap (`channel-approval.ts:644` mirroring `channel-queue.ts:38`) — ruled out as a defect: the module header states the approval index may not import the queue, so the constant is duplicated by design and both values are 75.

## Next Focus

- Dimension: traceability (cross-cutting)
- Focus area: the remaining seeded rows outside the channel node — F012 (test MODULE headers), F013 (bot-check apps preflight), F014 (crate Rust rules), F015/F019 (hub vocabulary and aliases), F016-F018 (probe results), F020 (trigger index staleness), F021/F023/F024 (playbook gaps)
- Reason: F-1-004's four dimensions are now covered; the frontier's channel question is answered, and the seeded rows that remain sit outside its scope
- Rotation status: all four dimensions covered on F-1-004; next iteration rotates to the seeded-row backlog
- Blocked/productive carry-forward: productive — grep for an absent verb plus a read of the section that should hold it settles a coverage row cheaply
- Required evidence: file:line for each row; for F014 the Rust rules file must be read before any crate claim

Review verdict: CONDITIONAL
