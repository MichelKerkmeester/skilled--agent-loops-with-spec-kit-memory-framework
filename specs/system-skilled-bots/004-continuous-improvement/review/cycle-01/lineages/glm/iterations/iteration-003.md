# Review Iteration 003 — Traceability + Maintainability

## Dispatcher

- Lineage: fanout-glm-1796339596530-y6lz3k (generation 1, lineageMode new), iteration 3 of 3 — the last iteration under the cap, so the core traceability protocols (`spec_code`, `checklist_evidence`) were finished here per the last-iteration rule.
- Dimensions: traceability + maintainability
- Operator review focus (addressed this iteration): whether the review's findings can be anchored to governing requirements (they cannot — see the scaffold finding), and the maintainability of the setup record's lock-refusal path. Findings tied to file:line; no style findings.
- Execution: performed in-process by this lineage's own executor (cli-pi, glm-5.3-flash); no nested dispatch.

## Files Reviewed

- [SOURCE: specs/system-skilled-bots/004-continuous-improvement/spec.md:36] problem statement, [SOURCE: specs/system-skilled-bots/004-continuous-improvement/spec.md:83] REQ-001, [SOURCE: specs/system-skilled-bots/004-continuous-improvement/spec.md:89] REQ-002 (packet docs, traceability context)
- [SOURCE: specs/system-skilled-bots/004-continuous-improvement/acceptance-criteria.md:56] AC-001 row, [SOURCE: specs/system-skilled-bots/004-continuous-improvement/acceptance-criteria.md:82] closure statement, [SOURCE: specs/system-skilled-bots/004-continuous-improvement/acceptance-criteria.md:10] packet pointer
- [SOURCE: specs/system-skilled-bots/004-continuous-improvement/implementation-summary.md:47] completion metadata (scaffold state)
- [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/setup-steps.ts:258] the lock-refusal classification and [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel.ts:523] the throwing side (context evidence for the coupling)
- [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/setup-steps.ts:90] SETUP_EXIT codes (exit codes per outcome, closure check)

## Findings by Severity

### P0 Findings

None.

### P1 Findings

None.

### P2 Findings

1. **Setup lock refusal is classified by matching another module's error message text** -- [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/setup-steps.ts:258] -- `updateSetupScope` maps a lock timeout to the `setup-busy` refusal with `error.message.startsWith('channel-busy')`, while the thrower builds that message as prose in another module (`channel-busy: <lock file> is held`, [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel.ts:523]). Two modules are coupled by sentence, not by a typed cause.
   Case: reword the message at channel.ts:523 (any unrelated edit to its text, e.g. "lock busy: …") and the mapping silently stops matching — `updateSetupScope` rethrows, a concurrent second `bots setup` of one identity past the wait surfaces as an unhandled error (exit 1, raw message) instead of the `setup-busy` refusal that names the lock file, which the locked-write contract promises ([SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/setup-steps.ts:226]).
   Finding class: class-of-bug
   Scope proof: grep of runtime/lib shows exactly one producer of the `channel-busy` message (channel.ts:523) and exactly one prose-matching consumer (setup-steps.ts:258); every other lock consumer either propagates the throw deliberately (channel-approval.ts:183) or does not inspect the text.
   Affected surface hints: bots setup concurrent-run refusal path; channel lock messaging
   Original rating context: none (rated P2 directly)

2. **The governing spec packet is an unfilled scaffold, so review outcomes have no acceptance criteria to attach to** -- [SOURCE: specs/system-skilled-bots/004-continuous-improvement/spec.md:83] -- Every requirement, scope, success-criteria and edge-case cell in spec.md is a template placeholder (`[YOUR_VALUE_HERE: …]`, REQ-001/REQ-002 included), and the acceptance checklist's only row is the placeholder AC-001 marked `Unmet` with no verification ([SOURCE: specs/system-skilled-bots/004-continuous-improvement/acceptance-criteria.md:56]). The packet's own rule makes `Unmet` block closure ([SOURCE: specs/system-skilled-bots/004-continuous-improvement/acceptance-criteria.md:30]), and its continuity metadata confirms scaffold state (`completion_pct: 0`, `last_updated_by: "scaffold"` at [SOURCE: specs/system-skilled-bots/004-continuous-improvement/acceptance-criteria.md:12-21]). The continuity pointer also names a path shape the folder does not have (`scaffold/004-continuous-improvement` vs the actual `specs/system-skilled-bots/004-continuous-improvement`, [SOURCE: specs/system-skilled-bots/004-continuous-improvement/acceptance-criteria.md:10]).
   Case: a remediation task from this review is planned through `/speckit:plan` against this packet — the planner reads REQ-001 "[YOUR_VALUE_HERE: Requirement description]" and AC-001's placeholder Given/When/Then, so the fix work has no testable requirement or acceptance row to land evidence on, and the packet cannot close.
   Finding class: cross-consumer
   Scope proof: the six reviewed code files are real, shipped implementation, while every governing document in the packet is template text (`YOUR_VALUE_HERE` counts: spec.md 20+, tasks.md 4, implementation-summary.md 6, acceptance-criteria.md metadata rows); no requirement names any reviewed file.
   Affected surface hints: speckit planning flow for this packet; review-to-remediation handoff
   Original rating context: none (rated P2 directly)
   downgradeTrigger: becomes P1 the moment remediation planning starts against this packet, because planned work would have no testable requirement or acceptance row.

## Traceability Checks

- `spec_code`: **notApplicable** (applicable: false) — the governing spec holds no filled requirement naming the reviewed target, so there is no spec claim to align against. Evidence: [SOURCE: specs/system-skilled-bots/004-continuous-improvement/spec.md:36], [SOURCE: specs/system-skilled-bots/004-continuous-improvement/spec.md:83]. The gap itself is recorded as finding 2.
- `checklist_evidence`: **notApplicable** (applicable: false) — the acceptance checklist holds one placeholder row (`AC-001`, Unmet, no verification cell content), so there is no criterion against which implementation evidence could be recorded. Evidence: [SOURCE: specs/system-skilled-bots/004-continuous-improvement/acceptance-criteria.md:56], [SOURCE: specs/system-skilled-bots/004-continuous-improvement/acceptance-criteria.md:82].
- Overlays: `skill_agent`, `agent_cross_runtime`, `feature_catalog_code`, `playbook_capability` — not run this iteration; the review target is six implementation files with no catalog, agent-mirror or playbook surface inside the declared scope, and no packet doc names one.
- Exit codes per outcome (focus closure): `SETUP_EXIT` (done 0, failed 1, needsTty 4, waiting 5, [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/setup-steps.ts:90]) is consistent with the runner's table (usage 2, refused 4, awaitingDecision 5 at [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/run-context.ts:39]) — a setup `needsTty` refusal and a runtime refusal share exit 4, a setup wait shares 5 with an awaiting-decision run.

## Integration Evidence

- Review packet → governing spec: specs/system-skilled-bots/004-continuous-improvement spec.md, acceptance-criteria.md, tasks.md, implementation-summary.md were read as the packet docs this lineage is anchored to; none names a reviewed file, and that absence is the substance of finding 2.
- setup-steps.ts → channel.ts lock: the refusal-classification coupling was verified from both sides (setup-steps.ts:258 consumer, channel.ts:523 producer).

## Edge Cases

- **Ambiguity — protocol applicability:** whether an empty governing spec makes `spec_code` "notApplicable" or "fail" is a judgment call; the safest in-scope reading was chosen (nothing to check ⇒ not applicable), with the gap recorded as an explicit finding so the packet state is not silently read as clean.
- **Partial success:** the maintainability pass could not cover the remaining unreviewed bots.cjs verbs (status/activity/runs/routines/refresh internals, channel and intake verb bodies, scheduleVerb internals) within this iteration's budget; they are named in Deferred Items for the merge report.

## Ruled Out

- **SETUP_EXIT / EXIT_CODES drift** — disproven: the two tables agree on the shared semantics (0 done/completed, 1 failure, 4 refusal/needs-tty, 5 waiting/awaiting-decision); no verb exits outside both tables.
- **Packet pointer mismatch as a path-traversal or resolution defect** — the pointer is continuity metadata read by the save workflow, not a code path; recorded as part of finding 2's evidence, not a separate defect.

## Next Focus

- Dimension: none — the cap (3 iterations) is reached; the stop gate and synthesis follow.
- Focus area: for any successor review: the unreviewed bots.cjs verb bodies listed under Deferred Items, and remediation of findings GLM-I1-P2-001/002 and GLM-I3-P2-003/004.
- Reason: stopPolicy max-iterations; convergence before the cap was telemetry only, per the dispatch.
- Rotation status: correctness, security, traceability and maintainability each received review coverage; the run closes at the cap.
- Blocked/productive carry-forward: none blocked.
- Required evidence: complete (protocol results recorded above).

Review verdict: PASS
