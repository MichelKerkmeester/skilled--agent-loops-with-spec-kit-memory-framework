# Iteration 2: Goal Lint for Unbounded Review Criteria

## Focus

Fix 2, a lint rule in sk-create-goal lint-goal-criteria.cjs that rejects an "until 0 P1" criterion with no round cap and no stall exit: can the lint detect it reliably, what would it false-positive on, and where else (acceptance-criteria templates, authoring standards) must the rule live?

This iteration follows the strategy's Fix 2 focus. Fixes 3 through 5 remain for later iterations.

## Actions Taken

- Read the run config, state log, strategy and findings registry. The state log has one completed iteration record, so this is iteration 2 of 5.
- Read the goal criteria linter, its tests, goal-authoring standards, goal and acceptance-criteria templates, and the user-facing skill documentation.
- Ran `node .skilled/skills/sk-doc/sk-create-goal/scripts/lint-goal-criteria.cjs --root '/Users/michelkerkmeester/worktrees/public/661-openbot-chat-ux-redesign' 'specs/system-skilled-bots/004-continuous-improvement/004-chat-ux-redesign/004-open-items-fixes'`. It reported one goal, seven criteria, four rule-4 findings, zero rule-5 findings and zero errors; exit status was 0. It emitted no termination finding.

- Gateway recovery: the first process-substitution input returned `Unexpected end of JSON input` (exit 1). The retry piped the exact first delta line to `--event-json /dev/stdin`; the gateway returned `ok: true`, receipt sequence 7, and `projectionRefreshed: true` (exit 0). This used an input stream instead of a physical temp file to keep writes within the artifact boundary.

## Findings

1. **The audited case can evade a literal criterion-only match.** D5 places the explicit “until” loop in the Decisions section. Its completion criterion describes fixing each round and requiring the newest round to show zero active P0/P1, while AC-006 says the review runs again after the first review and records 24 rounds. The linter's section helper can read Decisions, but its goal reader returns only Completion Criteria items. A detector limited to the criterion text and exact “until 0 P1” wording would miss this split expression. [SOURCE: /private/tmp/claude-501/s/108652585039/scratchpad/review-loop-audit.md:7] [SOURCE: /Users/michelkerkmeester/worktrees/public/661-openbot-chat-ux-redesign/specs/system-skilled-bots/004-continuous-improvement/004-chat-ux-redesign/004-open-items-fixes/goal.md:48] [SOURCE: /Users/michelkerkmeester/worktrees/public/661-openbot-chat-ux-redesign/specs/system-skilled-bots/004-continuous-improvement/004-chat-ux-redesign/004-open-items-fixes/goal.md:63] [SOURCE: /Users/michelkerkmeester/worktrees/public/661-openbot-chat-ux-redesign/specs/system-skilled-bots/004-continuous-improvement/004-chat-ux-redesign/004-open-items-fixes/acceptance-criteria.md:59] [SOURCE: .skilled/skills/sk-doc/sk-create-goal/scripts/lint-goal-criteria.cjs:75-113] [SOURCE: .skilled/skills/sk-doc/sk-create-goal/scripts/lint-goal-criteria.cjs:172-218]

2. **A narrow pattern can catch explicit unsafe language, but it cannot read every valid English formulation.** The current parser collects one bullet line per criterion, then runs the existing checks on each line. A new pattern could recognize combinations such as “repeat/rerun review until zero active P1” and require both a maximum number of review rounds and an explicit no-progress exit. It should scan durable Decisions and Completion Criteria, while ignoring the volatile log. Test paraphrases such as “continue after each fix,” “latest pass is clean,” and “stop when the P1 count does not fall.” Quoted examples, a separate criterion that supplies the cap, and instructions to document an unsafe loop are likely false positives unless the rule accounts for context. [SOURCE: .skilled/skills/sk-doc/sk-create-goal/scripts/lint-goal-criteria.cjs:116-120] [SOURCE: .skilled/skills/sk-doc/sk-create-goal/scripts/lint-goal-criteria.cjs:178-218] [SOURCE: .skilled/skills/sk-doc/sk-create-goal/scripts/lint-goal-criteria.cjs:291-322] [SOURCE: .skilled/skills/sk-doc/sk-create-goal/scripts/tests/lint-goal-criteria.test.cjs:145-207]

3. **The current lint cannot reject anything.** Its main function returns 0 after printing findings, and the module comment says the lint is advisory. The skill README and scripts README repeat that ordinary findings leave the command successful. To make “reject” real, the new rule needs a blocking result or a separate hard-check path, and the create-goal instructions must say that the result blocks handoff. Adding another advisory row alone would repeat the audited failure. [SOURCE: .skilled/skills/sk-doc/sk-create-goal/scripts/lint-goal-criteria.cjs:573-603] [SOURCE: .skilled/skills/sk-doc/sk-create-goal/scripts/README.md:20-27] [SOURCE: .skilled/skills/sk-doc/sk-create-goal/README.md:154]

4. **Put the invariant in the authoring guidance as well as the detector.** The goal standard says each criterion must be one observable result and self-contained, but has no rule for iterative convergence. The acceptance-criteria template asks for one requirement per row and an observable command, which is where the audited repeat-until-zero requirement first entered the closure contract. Add a conditional rule for iterative review/remediation there, and make the goal authoring standard state that such criteria need an outer round cap and a stall exit. Update the linter tests plus the sk-create-goal SKILL.md, README and scripts README to describe the new blocking behavior. The three goal-kind templates point authors to the shared authoring standard, and parity tests keep their fixed text synchronized, so changing those templates is unnecessary unless the shared fixed block itself changes. [SOURCE: .skilled/skills/sk-doc/sk-create-goal/references/authoring-standards.md:58-66] [SOURCE: .skilled/skills/system-spec-kit/templates/addons/acceptance-criteria.md.tmpl:53-60] [SOURCE: .skilled/skills/sk-doc/sk-create-goal/assets/goal-top-level-template.md:30-31] [SOURCE: .skilled/skills/sk-doc/sk-create-goal/scripts/tests/template-parity.test.cjs:20-30] [SOURCE: .skilled/skills/sk-doc/sk-create-goal/SKILL.md:72] [SOURCE: .skilled/skills/sk-doc/sk-create-goal/README.md:154] [SOURCE: .skilled/skills/sk-doc/sk-create-goal/scripts/README.md:20-27]

5. **Do not mistake per-run iterations for a bound on reruns.** The audit reports 25 generations even though the root config's maxIterations was 6; that is an inner-loop limit, not a generation cap. A second goal also places a 10-iteration /deep:review run beside an instruction to rerun until no P0/P1, illustrating why a plain number match would be unsafe. Apply the rule only to an operational review/remediation loop, require the bound to name rounds or generations, and require a no-progress outcome that preserves unresolved findings as follow-ups. A broad scan of every mention of “until,” “zero” or “P1” would overflag discussion, examples and non-loop outcomes. [SOURCE: /private/tmp/claude-501/s/108652585039/scratchpad/review-loop-audit.md:11-13] [SOURCE: specs/system-speckit/runtime-and-release/001-system-speckit-v4/019-memory-decommission-branch-landing/goal.md:58]

## Ruled Out

- Treating a per-lineage `maxIterations` value as the cap on repeated review generations.

## Dead Ends

- None. The linter's existing advisory behavior is a real implementation boundary, not a failed research source.

## Edge Cases

- Ambiguous input: none in the selected Fix 2 question.
- Contradictory evidence: none.
- Missing dependencies: none.
- Partial success: none.

## Questions Answered

Fix 2, a lint rule in sk-create-goal lint-goal-criteria.cjs that rejects an "until 0 P1" criterion with no round cap and no stall exit: can the lint detect it reliably, what would it false-positive on, and where else (acceptance-criteria templates, authoring standards) must the rule live?

**Answer:** Detection is feasible for explicit high-confidence loop wording, but a criterion-only regex would miss the audited wording split between Decisions and Completion Criteria. It also would not reject the goal while the linter remains advisory.

## Questions Remaining

- Fix 3: exclude a round's own write-ups from the next scope and sweep sibling docs on the first review.
- Fix 4: safely reap reviewer processes after a terminal stop and report.
- Fix 5: calibrate doc-drift severity and identify gaps shared by all five fixes.

## Sources Consulted

- .skilled/skills/sk-doc/sk-create-goal/scripts/lint-goal-criteria.cjs
- .skilled/skills/sk-doc/sk-create-goal/scripts/tests/lint-goal-criteria.test.cjs
- .skilled/skills/sk-doc/sk-create-goal/references/authoring-standards.md
- .skilled/skills/system-spec-kit/templates/addons/acceptance-criteria.md.tmpl
- .skilled/skills/sk-doc/sk-create-goal/SKILL.md and its README files
- /private/tmp/claude-501/s/108652585039/scratchpad/review-loop-audit.md
- Audited goal.md and acceptance-criteria.md in the 661 worktree
- specs/system-speckit/runtime-and-release/001-system-speckit-v4/019-memory-decommission-branch-landing/goal.md

## Assessment

- New information ratio: 0.8.
- Questions addressed: Fix 2.
- Questions answered: Fix 2.
- Recommendation: **ADAPT**, confidence **0.84**. Use a high-confidence detector over durable goal decisions and criteria, distinguish outer review rounds from per-run iterations, and make this rule block the goal-authoring handoff. Put the normative rule in authoring-standards §4 and add conditional guidance to the acceptance-criteria template.

## Reflection

- What worked and why: reading the parser beside the audited D5/AC-006 wording exposed a concrete scope miss that a broad description of the lint rules would hide.
- What did not work and why: a pure regex cannot reliably resolve loop intent when the cap and stall condition are distributed across sections or written as paraphrases.
- What I would do differently: next time, build a small positive/negative wording corpus from real goal criteria before choosing the rule's hard-failure threshold.

## Recommended Next Focus

Fix 3, the two scope rules: inspect deep-review scope discovery, determine how to exclude packet-owned round write-ups from later review scope, and test the first-round sibling-describer sweep against the audit's late-entering docs.
