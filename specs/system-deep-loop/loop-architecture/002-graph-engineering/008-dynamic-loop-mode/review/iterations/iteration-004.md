# Iteration 4: Traceability (spec_code, checklist_evidence)

## Dispatcher

- Iteration 4 of 10, native executor, session 2026-12-11T05:00:06Z, generation 1, lineageMode new.
- JSONL-derived iteration number: 3 prior `type:"iteration"` records, so 4. Matches the dispatch.

## Dimension

traceability: spec.md, plan.md, tasks.md and implementation-summary.md claims in phases 002-005 and 008 checked against loop.cjs, loop-contract.md, the `/deep:loop` workflow, the playbook, the feature catalog and the hub registry wiring. The phases are Level 1, so no `acceptance-criteria.md` exists; the REQ tables and the tasks Verify lines are the checklist evidence.

## Files Reviewed

- .skilled/skills/system-deep-loop/deep-loop/references/loop-contract.md (full)
- .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:404-455, 715-800
- .skilled/commands/deep/assets/deep-loop.yaml:40-75
- .skilled/skills/system-deep-loop/changelog/v2.3.0.1.md (full)
- .skilled/skills/system-deep-loop/manual-testing-playbook/manual-testing-playbook.md:25-70, 150-246
- .skilled/skills/system-deep-loop/mode-registry.json, hub-router.json, command-metadata.json, leaf-manifest.json, description.json (loop entries)
- .skilled/skills/system-deep-loop/feature-catalog/deep-loop-mode-classification/deep-loop-mode-classification.md
- .skilled/bin/lib/compiled-routing/009-parent-hub-rollout/002-system-deep-loop/fixtures/canary-cases.v1.json
- Context (packet docs): 008-dynamic-loop-mode/spec.md, 002/003/004/005/008 spec.md REQ tables, 008 tasks.md, plan.md, implementation-summary.md, goal.md

## Findings - New

### P0 Findings

None.

### P1 Findings

None.

### P2 Findings

1. **Parent phase map and child spec status still read Pending/Draft for shipped phases** -- specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/spec.md:94 -- The parent phase map lists phases 2 through 8 as `Pending` (spec.md:94-101), the parent metadata says `Draft` (spec.md:38), and children 001-006 say `Draft` (for example 002-contract/spec.md:23), while 007 and 008 say `Complete`, goal.md:116-121 marks every criterion Done, and the hub shipped the mode at 2.3.0.0 and 2.3.0.1 (SKILL.md:3). The completion metadata across the packet disagrees.
Finding class: completion-metadata drift
Scope proof: read only the status rows of the parent and eight child spec.md files; no code claim depends on them
Affected surface hints: parent spec.md phase map and metadata table, child spec.md Status rows 001-006
Case: an operator resuming the packet reads the parent phase map, sees phase 2 `002-contract/` as Pending, and re-opens a phase whose runner and contract already shipped.

2. **Contract record synopsis omits the count flags the runner requires** -- .skilled/skills/system-deep-loop/deep-loop/references/loop-contract.md:96 -- The bracketed `record` synopsis lists `--area`, `--verify-cmd`, `--exit`, the repair flags and `--note`, but not `--p0`, `--p1` or `--fixed`. loop.cjs:733-737 refuses a verified rotation repeat-item record without all three, and the workflow's record_command passes them (deep-loop.yaml:53). The next sentence of the same paragraph names the requirement, so the gap is in the synopsis only.
Finding class: documentation drift (descriptive)
Scope proof: loop.cjs parseRunnerArgs accepts the three flags (loop.cjs:404) and validateRecordOptions enforces them (loop.cjs:733-737)
Affected surface hints: loop-contract.md Record work synopsis; deep-loop SKILL.md step 4 if it copies the synopsis
Case: a caller who builds a verified rotation repeat-item record from the synopsis alone gets exit 1 with "verified rotation record requires --p0, --p1 and --fixed".

3. **Playbook coverage note names hub version 2.3.0.0 after the 2.3.0.1 scenario changes** -- .skilled/skills/system-deep-loop/manual-testing-playbook/manual-testing-playbook.md:36 -- The coverage note says the playbook covers the hub "at version `2.3.0.0`", while the hub is 2.3.0.1 (SKILL.md:3, mode-registry.json:3) and 2.3.0.1 changed LM-001 and LM-004 (changelog/v2.3.0.1.md:26). The 008 implementation summary discloses this as left as is (008-teachings-build/implementation-summary.md:140); disclosure does not make the note current.
Finding class: documentation drift (descriptive)
Scope proof: one line; the scenario table rows at manual-testing-playbook.md:159-162 already describe the 2.3.0.1 behavior
Affected surface hints: manual-testing-playbook.md coverage note
Case: a reviewer pinning a playbook run to a hub version reads 2.3.0.0 and records the LM-001 list-with-repeat refusal against a release that did not have it.

## Traceability Checks

- spec_code (partial): 008 REQ-001..005 proofs rerun and all print their expected values: verify rule 1 and `git diff --check` 0 (loop-contract.md:30), counts rule 0/1 (deep-loop.yaml:52), `does not allow after edges` 0 in loop.cjs, no `diff-read`/`diff_read`/`diffRead` in loop.cjs, yaml, contract, tests, command doc, SKILL.md, README or playbook (grep rc=1), child-loop sentence 1 (loop-contract.md:114). 004 REQ-002: `compiled-route.cjs --hub system-deep-loop` routes the canary prompt to workflowMode loop, packet deep-loop, policy hash d8196a58. 005 REQ-001/002: playbook loop.cjs counts 1/5/7/5/2; feature-catalog has `/deep:loop` lines (feature-catalog.md:45, loop-mode/loop-mode.md:12). Registry wiring agrees across mode-registry.json (loop entry, packet deep-loop, command /deep:loop), hub-router.json:31-45, command-metadata.json:99-119, leaf-manifest.json:3-8, description.json:3. Stays partial because of the open R1/R2/R3 runner and workflow gaps plus R4-P2-002.
- checklist_evidence (pass): 008 tasks.md T004-T010 Verify lines rerun from the current state: runner suite tests 51 pass 51 fail 0; goal-lint directory suite tests 47 pass 47 fail 0 (matches implementation-summary.md:126; the single lint file alone is 23); `node .skilled/commands/doctor/scripts/parent-skill-check.cjs .skilled/skills/system-deep-loop` exit 0 with "all hard invariants passed, 0 warnings". 003 REQ-003 is backed by loop.test.cjs:730. The four playbook bash blocks were not rerun this iteration.
- feature_catalog_code (pass): deep-loop-mode-classification.md:16,26 states three workflowMode packets with loop as runtimeLoopType null and backendKind custom, matching mode-registry.json.
- playbook_capability (partial): LM-001..LM-004 index rows match the 2.3.0.1 changelog; coverage note version stale (R4-P2-003).

## Integration Evidence

- Command: `.skilled/commands/deep/assets/deep-loop.yaml` record_command and area_argument (lines 50-56).
- Tool: `.skilled/bin/compiled-route.cjs --hub system-deep-loop --prompt "build a dynamic loop for the open bots work in this packet"`.
- Gate: `.skilled/commands/doctor/scripts/parent-skill-check.cjs`.

## Edge Cases

- Ambiguity: the strategy non-goals exclude spec-folder docs, but this iteration's dimension names spec.md/plan.md/tasks.md claims. Chose to use packet docs as traceability evidence and file only completion-metadata drift against them (R4-P2-001), not wording.
- Strategy known context says "goal lint 47/47"; the single lint test file gives 23. The 47 is the whole tests directory; no contradiction.
- Level 1 phases have no acceptance-criteria.md; checklist_evidence used REQ tables and tasks Verify lines.

## Confirmed-Clean Surfaces

- deep-loop.yaml repeat-item area handling: area_argument (yaml:55) and constraint (yaml:51) supply `--area` for repeat items.
- Changelog v2.3.0.1 bullets (lines 21-26) each match the shipped code or doc.
- Registry and router wiring for the loop mode, and the loop canary fixture.

## Ruled Out

- `--diff-read` remnants anywhere in the loop surfaces: none.
- Feature catalog missing the loop mode: present.
- Goal-lint test count mismatch between implementation summary and strategy: both are the directory run.

## Verdict

No new P0 or P1 this iteration. Active carried-forward P1s R1-P1-001 and R2-P1-001 keep the verdict CONDITIONAL.

## Next Focus

- Dimension: maintainability.
- Focus area: loop.cjs structure (checkPacket, getStatus, readState), loop.test.cjs coverage shape, loop-contract.md and SKILL.md duplication, deep-loop.yaml rule density, lint-goal-criteria.cjs Loop-row code.
- Reason: correctness, security and traceability are covered.
- Rotation status: maintainability last of four; later iterations revisit open P1s.
- Blocked/productive carry-forward: rerunning REQ proof commands was productive; packet-doc wording is out of scope.
- Required evidence: file:line per maintainability claim.

Review verdict: CONDITIONAL