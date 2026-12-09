# Iteration 3: Fix 3 scope hygiene for spec-folder re-review

## Focus

This iteration answers the strategy question about excluding packet-owned round records from later review scope and adding a first-round sweep for sibling documents that describe changed screens or code.

## Actions Taken

- Read the spec-folder and fan-out branches of deep-review scope discovery.
- Traced how the fan-out runner receives and persists the resolved scope list.
- Compared an initial archived scope snapshot with a later one, then sampled the audit and the implementation summary around rounds twenty through twenty-two.
- Read the current deep-review scope boundary and its manual scope-discovery scenario.

## Findings

1. The scope rules live in the deep-review YAML workflow. For a spec-folder target, step_scope_discovery validates a goal file manifest when one exists. Without one, it gathers implementation files named in canonical packet docs and their associated tests. In either path, the final list includes the packet's canonical docs plus selected implementation and test files. The default has no rule for sibling describers and no round-specific record filter. In fan-out, the root resolves the same list and binds it to each lineage. The runner validates that list and carries it into the lineage config, so Fix 3 can change scope discovery without changing the runner. [SOURCE: .skilled/commands/deep/assets/deep-review.yaml:428-440] [SOURCE: .skilled/commands/deep/assets/deep-review.yaml:745-777] [SOURCE: .skilled/skills/system-deep-loop/runtime/scripts/fanout-run.cjs:299-320] [SOURCE: .skilled/skills/system-deep-loop/runtime/scripts/fanout-run.cjs:2858-2871] [SOURCE: .skilled/skills/system-deep-loop/runtime/scripts/fanout-run.cjs:5642-5650]

2. The audited run supports a bounded first-round sweep, but not the counterfactual that it would have found every issue. The first sampled scope file has 29 lines and includes acceptance-criteria.md and implementation-summary.md. It does not match the later-known user guide or terminal screen reference. A later sampled scope file includes those two documents at lines 83 and 84. The audit says they first entered scope in round twenty after a fix touched them, then rounds twenty-one through twenty-four found pre-redesign drift in both. Those records show that a round-one sweep could have put the docs in scope earlier. They do not prove which findings reviewers would have produced then. [SOURCE: /Users/michelkerkmeester/worktrees/public/661-openbot-chat-ux-redesign/specs/system-skilled-bots/004-continuous-improvement/004-chat-ux-redesign/004-open-items-fixes/review-archive/20261207T233742Z/lineages/vibe-1/review-scope-files.txt:4-5] [SOURCE: /Users/michelkerkmeester/worktrees/public/661-openbot-chat-ux-redesign/specs/system-skilled-bots/004-continuous-improvement/004-chat-ux-redesign/004-open-items-fixes/review-archive/20261209T013228Z/lineages/ocgo-1/review-scope-files.txt:83-84] [SOURCE: /private/tmp/claude-501/s/108652585039/scratchpad/review-loop-audit.md:31-46] [SOURCE: /Users/michelkerkmeester/worktrees/public/661-openbot-chat-ux-redesign/specs/system-skilled-bots/004-continuous-improvement/004-chat-ux-redesign/004-open-items-fixes/implementation-summary.md:291-310]

3. Adapt the exclusion rule to remove volatile round records, not whole requirement files. The current scope intentionally includes canonical packet docs. The audited packet embeds round-by-round evidence in acceptance-criteria.md and implementation-summary.md. It also carries continuity records. The audit counted 46 of 102 raw active P0/P1 rows against packet docs, including findings about prior rounds' own summaries. A blanket exclusion of all three documents from later rounds could also hide a changed acceptance condition or false completion evidence. The safer rule is to keep requirement-bearing text reviewable and move volatile round histories into review-owned records, or support explicit record-section exclusions while the terminal gate still checks the file path. The current line-list scope contract does not express excluded sections. [SOURCE: /private/tmp/claude-501/s/108652585039/scratchpad/review-loop-audit.md:33-43] [SOURCE: .skilled/commands/deep/assets/deep-review.yaml:750-755] [SOURCE: /Users/michelkerkmeester/worktrees/public/661-openbot-chat-ux-redesign/specs/system-skilled-bots/004-continuous-improvement/004-chat-ux-redesign/004-open-items-fixes/acceptance-criteria.md:59] [SOURCE: /Users/michelkerkmeester/worktrees/public/661-openbot-chat-ux-redesign/specs/system-skilled-bots/004-continuous-improvement/004-chat-ux-redesign/004-open-items-fixes/implementation-summary.md:313-324]

4. Adopt a narrow sibling-describer sweep on the first review only. Seed its search terms from changed paths, public symbols, screen names and visible labels already named in the canonical packet docs. Search an allowlisted documentation surface, then add matching files to the root scope list before fan-out. The audit's late user-guide and terminal-screen findings are concrete examples of files this may have caught earlier. Generic terms such as chat or screen can pull in unrelated history, while exact identifiers can miss prose that uses a synonym. Record the search terms and candidates so reviewers can see why each file entered scope. Fix 3 overall should adapt: adopt this bounded first-pass search, then exclude only volatile round records from later rounds. Confidence: 0.84. [SOURCE: .skilled/commands/deep/assets/deep-review.yaml:745-777] [SOURCE: .skilled/skills/system-deep-loop/deep-review/SKILL.md:102-105] [SOURCE: .skilled/skills/system-deep-loop/deep-review/manual-testing-playbook/initialization-and-state-setup/scope-discovery-and-dimension-ordering.md:47-54] [SOURCE: /private/tmp/claude-501/s/108652585039/scratchpad/review-loop-audit.md:31-46]

A Fix 3 patch would update .skilled/commands/deep/assets/deep-review.yaml for spec-folder discovery and fan-out root resolution. It would also update .skilled/skills/system-deep-loop/deep-review/SKILL.md because its current boundary says not to widen scope beyond the declared target. Extend the scope-discovery manual scenario to check the first-pass sibling list and later-round exclusions. The scope behavior already belongs in the YAML instructions, so this pass does not justify a new resolver module. [SOURCE: .skilled/commands/deep/assets/deep-review.yaml:428-440] [SOURCE: .skilled/commands/deep/assets/deep-review.yaml:745-777] [SOURCE: .skilled/skills/system-deep-loop/deep-review/SKILL.md:102-105] [SOURCE: .skilled/skills/system-deep-loop/deep-review/manual-testing-playbook/initialization-and-state-setup/scope-discovery-and-dimension-ordering.md:47-54]

The five proposed fixes also leave separate work. The audit reports duplicate AC-003 rows and a 7.7 GB archive. It also records reviewer coverage variation. Fix 1 should preserve the existing coverage gates, but the list does not include finding deduplication or archive retention. [SOURCE: /private/tmp/claude-501/s/108652585039/scratchpad/review-loop-audit.md:49-55] [SOURCE: /private/tmp/claude-501/s/108652585039/scratchpad/review-loop-audit.md:67-70]

## Questions Answered

- This iteration answered the Fix 3 scope question by locating the resolver and checking both proposed rules against the archived run.

## Questions Remaining

- Fix 4, fanout-run.cjs reaping a reviewer lineage that has written its review report and logged its terminal stop: what does the runner do today on close, stall and timeout, how would a grace-period reap be designed safely, and how should the merge classify a reaped lineage?
- Fix 5, the severity rule that a wrong doc sentence is P2 unless it is a step or expected value someone will run: what do the current severity tables say, would the rule have changed the audited run outcome, and what do all five fixes together still miss?

## Recommended Next Focus

Fix 4, fanout-run.cjs reaping a reviewer lineage that has written its review report and logged its terminal stop: inspect close, stall and timeout behavior, design a safe grace-period reap and determine how merge should classify a reaped lineage.

## Ruled Out

- Recursive enumeration of every archived lineage artifact was too noisy to inspect. Direct scope snapshots and selected summary sections supplied usable evidence.

## Dead Ends

None. The audit and current code both provide enough evidence to answer Fix 3.

## Edge Cases

- Ambiguous input: packet-owned round write-ups could mean whole canonical files or only volatile round records. I chose the narrower record-level interpretation because the files also carry requirements and completion evidence.
- Contradictory evidence: none.
- Missing dependencies: none.
- Partial success: none.

## Sources Consulted

- [SOURCE: .skilled/commands/deep/assets/deep-review.yaml:428-440,745-777]
- [SOURCE: .skilled/skills/system-deep-loop/runtime/scripts/fanout-run.cjs:299-320,2858-2871,5642-5650]
- [SOURCE: .skilled/skills/system-deep-loop/deep-review/SKILL.md:102-105]
- [SOURCE: .skilled/skills/system-deep-loop/deep-review/manual-testing-playbook/initialization-and-state-setup/scope-discovery-and-dimension-ordering.md:47-54]
- [SOURCE: /private/tmp/claude-501/s/108652585039/scratchpad/review-loop-audit.md:31-46,49-55,60-70]
- [SOURCE: /Users/michelkerkmeester/worktrees/public/661-openbot-chat-ux-redesign/specs/system-skilled-bots/004-continuous-improvement/004-chat-ux-redesign/004-open-items-fixes/implementation-summary.md:291-310,313-324]
- [SOURCE: /Users/michelkerkmeester/worktrees/public/661-openbot-chat-ux-redesign/specs/system-skilled-bots/004-continuous-improvement/004-chat-ux-redesign/004-open-items-fixes/acceptance-criteria.md:59]
- [SOURCE: /Users/michelkerkmeester/worktrees/public/661-openbot-chat-ux-redesign/specs/system-skilled-bots/004-continuous-improvement/004-chat-ux-redesign/004-open-items-fixes/review-archive/20261207T233742Z/lineages/vibe-1/review-scope-files.txt:4-5]
- [SOURCE: /Users/michelkerkmeester/worktrees/public/661-openbot-chat-ux-redesign/specs/system-skilled-bots/004-continuous-improvement/004-chat-ux-redesign/004-open-items-fixes/review-archive/20261209T013228Z/lineages/ocgo-1/review-scope-files.txt:83-84]

## Assessment

- New information ratio: 0.63.
- One of the four findings is fully new, and three add partial information. None is redundant. The weighted calculation is (1 + 0.5 × 3) / 4 = 0.625, recorded as 0.63.
- Questions addressed: Fix 3 scope discovery and scope hygiene.
- Questions answered: Fix 3.
- Questions remaining: Fix 4 and Fix 5.

## Reflection

- What worked and why: Comparing the workflow contract with the archived path lists showed the default scope rule and the real late-entry pattern.
- What did not work and why: A recursive listing of all archived lineage artifacts produced too much output to inspect. Direct snapshots were more useful.
- What I would do differently: Inspect the runner's close behavior first, then its timeout and stall handling. Trace the merge status mapping after that.

## Scope Violations

None. Only the packet's allowed research outputs are written.

## Status

complete
