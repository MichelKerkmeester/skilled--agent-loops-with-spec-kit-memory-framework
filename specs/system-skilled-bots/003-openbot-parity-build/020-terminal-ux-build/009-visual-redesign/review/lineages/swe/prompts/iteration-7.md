DEEP-REVIEW
Resolved route: mode=review; target_agent=@deep-review; execution=single_review_iteration; state_source=externalized_files; do_not_switch_mode=true

## GATE 3 PRE-RESOLVED — AUTONOMOUS NON-INTERACTIVE DISPATCH (do not halt)

# Deep-Review Iteration Prompt Pack

## STATE

STATE SUMMARY (auto-generated):
Iteration: 7 of 10
Dimension: review-focus (sibling collisions + parent decisions)
Prior Findings: P0=0 P1=0 P2=8
Dimension Coverage: correctness, security, traceability, maintainability (4/4)
Traceability: core=partial overlay=pending
Resource Map Coverage: resource-map.md not present; skipping coverage gate.
Coverage Age: 0
Last 2 ratios: 0.143 -> 1.0
Stuck count: 0
Provisional Verdict: PENDING hasAdvisories=false

Review Iteration: 7 of 10
Mode: review
Dimension: review-focus (sibling collisions + parent decisions)
Review Target: specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign
Review Scope Files: 58 files (spec packet docs, design/, research/, .skilled/crates/bots-tui src+tests)
Prior Findings: P0=0 P1=0 P2=8

## PIVOT LINEAGE

none yet

Swept or saturated review directions that MUST NOT be re-entered:
correctness/doc-internal-consistency, security/tooling-hardening and traceability/citation-resolution directions swept in iterations 1-3; maintainability + frame-spec consistency swept in iterations 4-5

## SHARED DOCTRINE

Load `.skilled/skills/sk-code/sk-code-review/references/review-core.md` before final severity calls.

## REVIEW DIMENSIONS

correctness, security, traceability, maintainability, maintainability

Operator review focus (cover it in addition to the dimension of this iteration, and say in the narrative how you addressed it): Review the terminal redesign design package before the operator approves it. Cover: (1) every VR row is buildable against the bots-tui crate as it is, with the reads, files, tests and key limits it names; (2) the 58 target frames in design/mockups (read the .txt and open the PNGs) agree with visual-spec.md rules, sizes and each other; (3) the conversation text, approval, composer, status and footer read like Claude Code (research/claude-code-shapes.md) with Orca's sidebar, and nothing copies an Anthropic mark; (4) Orca citations against specs/system-skilled-bots/context/orca-main (MIT), lifted parts named for THIRD_PARTY_NOTICES; (5) the Orca phone terminal: grids, key bytes, taps, keyboard; (6) collisions with siblings 001 to 008 of 020 and the parent decisions; (7) acceptance rows and goal criteria can fail. No code is built yet, so judge the plan, not missing code.

## TRACEABILITY PROTOCOLS

- **Core**: spec_code, checklist_evidence
- **Overlay**: skill_agent, agent_cross_runtime, feature_catalog_code, playbook_capability

## QUALITY GATES

evidence, scope, coverage

## VERDICTS

`FAIL | CONDITIONAL | PASS`, PASS may set `hasAdvisories=true` when only P2 remain.

## STATE FILES

- Config: specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/review/lineages/swe/deep-review-config.json
- State Log: specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/review/lineages/swe/deep-review-state.jsonl
- Findings Registry: specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/review/lineages/swe/deep-review-findings-registry.json
- Strategy: specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/review/lineages/swe/deep-review-strategy.md
- Write iteration narrative to: specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/review/lineages/swe/iterations/iteration-007.md
- Write per-iteration delta file to: specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/review/lineages/swe/deltas/iter-007.jsonl

## CONSTRAINTS

- LEAF agent, no sub-dispatch. Max 24 tool calls total.
- Review target READ-ONLY.
- Final line MUST be exactly `Review verdict: PASS|CONDITIONAL|FAIL`.
