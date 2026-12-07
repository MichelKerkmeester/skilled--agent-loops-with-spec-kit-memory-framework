# Review Iteration 008

## Dispatcher

- Mode: review
- Target agent: deep-review
- Resolved route: Resolved route: mode=review target_agent=deep-review
- Session: fanout-vibe-1-1795942815799-kltu0c, generation 1, lineageMode new
- Review target: `specs/system-skilled-bots/003-openbot-parity-build` (spec-folder)
- Frontier node: F-1-006 (depth 1 of 3), dimension maintainability
- Operator review focus: cross-phase records two phases both write, docs that name a verb, flag, field or file the code lacks, and tests that assert a stale shape. This iteration addressed the focus on the test side: the four CLI suites are the tests that assert the CLI's shape, so their structure and their markers are what a stale-shape assertion would hide behind.

## Files Reviewed

- `.skilled/bin/bots.cjs:1-14`
- `.skilled/skills/system-skilled-bots/scripts/bot-check.cjs:1-8`
- `.skilled/skills/system-skilled-bots/runtime/tests/cli-run.vitest.ts:1-12`
- `.skilled/skills/system-skilled-bots/runtime/tests/cli-chat.vitest.ts:1-12`
- `.skilled/skills/system-skilled-bots/runtime/tests/cli-channel.vitest.ts:1-12`
- `.skilled/skills/system-skilled-bots/runtime/tests/cli-ui.vitest.ts:1-12`
- `.skilled/skills/system-skilled-bots/runtime/tests/` (section-header census across the suite)

## Findings - New

### P0 Findings

None.

### P1 Findings

None.

### P2 Findings

None. This iteration found no defect in the maintainability dimension of frontier node F-1-006.

## Traceability Checks

| Protocol | Status | Evidence |
|----------|--------|----------|
| `spec_code` | pass | The SKILLED header, section, commented-out-code and marker rules checked against the six files frontier node F-1-006 scopes: every file carries the divider header and a `// MODULE:` name, both source files carry contiguous numbered ALL-CAPS sections, and no file holds commented-out code or a `TODO`/`FIXME`/`XXX` marker. |
| `checklist_evidence` | notApplicable | This iteration reviewed the CLI and its suites against the style checklist, not a phase checklist. |

## Integration Evidence

- `bots.cjs` header: shebang at line 1, `'use strict';` at line 2, divider and `// MODULE: Bots CLI` at lines 3 to 5, prose block from line 6. The shebang and the strict directive ahead of the header are the Node entry-point convention, not a missing header.
- `bot-check.cjs` header: shebang at line 1, divider and `// MODULE: Bot Definition Checker` at lines 2 to 4.
- The four CLI suites each carry `// MODULE: CLI <Verb> Verb Tests` at line 2.
- `bots.cjs` sections run 1 to 14 with no gap: IMPORTS, CONSTANTS, ARGUMENT PARSING, RUNTIME LOADING, QUEUE, CHAT VERBS, MEMORY VERB, CHANNEL VERBS, SECRET VERBS, SCHEDULE VERB, STATUS, MAIN, ENTRY POINT, EXPORTS.
- `bot-check.cjs` sections run 1 to 4 with no gap: INVARIANTS, LOADING, AUDIT, CLI.

## Edge Cases

- The four CLI suites carry no numbered ALL-CAPS sections. A census of the whole suite shows this is the suite convention rather than a defect in these four: 20 of the 24 `*.vitest.ts` files carry none, and the three that do (`channel-transports.vitest.ts` 13, `activity.vitest.ts` 5, `skill-proposal.vitest.ts` 3) are the long ones. Reporting the four would have been a phantom finding against a convention the suite does not hold.
- `bots.cjs` is 2,225 non-blank lines across 14 sections. No file-length rule exists in the checklist, so length alone is not a finding; the section split is what keeps it navigable.

## Confirmed-Clean Surfaces

- All six scoped files carry the required divider header and a `// MODULE:` name.
- Both source files carry contiguous numbered ALL-CAPS sections with no gap.
- No scoped file holds a commented-out code line.
- No scoped file holds a `TODO`, `FIXME` or `XXX` marker, so no deferred work is parked in the CLI or its suites.
- The four CLI suites follow the suite's own section convention.

## Ruled Out

- "`bots.cjs` is missing its module header": ruled out. The header sits at lines 3 to 5, behind the shebang and the strict directive.
- "The four CLI suites are missing their section headers": ruled out as a defect. Twenty of the twenty-four suite files carry none, so the four follow the convention rather than break it.
- "A scoped file parks deferred work in a marker": ruled out. The marker count is zero in all six files.

## Next Focus

- Dimension: cross-reference
- Focus area: the eight seeded rows neither bound node reached — F006 (`crates/bots-tui/design/mockups.md`), F014 (the crate's Rust rules), F015 and F019 (the hub router's vocabulary and word order), F016, F017 and F018 (the three failing probes) and F020 (the shipped trigger index)
- Reason: both bound nodes now have all four canonical dimensions covered, so the next pass is the cross-reference fallback the review contract names for a run with no dimension left
- Rotation status: F-1-001 all four dimensions covered; F-1-006 all four dimensions covered; cross-reference next
- Blocked/productive carry-forward: productive — the census over the whole suite is what turned a would-be finding into a ruled-out convention
- Required evidence: each seeded row's cited file and the code or index it names

Review verdict: CONDITIONAL
