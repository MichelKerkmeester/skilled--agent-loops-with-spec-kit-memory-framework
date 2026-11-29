# Rebuttals

One heading per finding the last run of each command settled by disposition, as handed off to 015 or rebutted. Every other finding in those two runs was fixed in the docs after the run.

## L4-1

- Status: handed_off
- Severity: P1
- Phase: 009
- File: .skilled/skills/system-skilled-bots/runtime/lib/README.md:69
- Reason: Handed to 015 because runtime/lib/README.md is the code root's own README and this phase writes nothing under runtime/lib/, so 015 fixes it: the runner row's run order lacks the completed switch and the skills step.
- Evidence: the local-doc-alignment run 20261128T234011Z findings.json carries L4-1 and its re-aggregated report.md counts it handed off

## L4-2

- Status: handed_off
- Severity: P1
- Phase: 011
- File: .skilled/skills/system-skilled-bots/runtime/lib/README.md:74
- Reason: Handed to 015 because runtime/lib/README.md is the code root's own README and this phase writes nothing under runtime/lib/, so 015 fixes it: the delivery row still says desktop is the one channel.
- Evidence: the local-doc-alignment run 20261128T234011Z findings.json carries L4-2 and its re-aggregated report.md counts it handed off

## L4-3

- Status: handed_off
- Severity: P1
- Phase: 007
- File: .skilled/skills/system-skilled-bots/runtime/lib/README.md:47
- Reason: Handed to 015 because runtime/lib/README.md is the code root's own README and this phase writes nothing under runtime/lib/, so 015 fixes it: the FILES table and topology have no apps.ts or contract.ts row.
- Evidence: the local-doc-alignment run 20261128T234011Z findings.json carries L4-3 and its re-aggregated report.md counts it handed off

## L4-4

- Status: handed_off
- Severity: P2
- Phase: 011
- File: .skilled/skills/system-skilled-bots/runtime/lib/README.md:15
- Reason: Handed to 015 because runtime/lib/README.md is the code root's own README and this phase writes nothing under runtime/lib/, so 015 fixes it: the overview still counts 32 modules.
- Evidence: the local-doc-alignment run 20261128T234011Z findings.json carries L4-4 and its re-aggregated report.md counts it handed off

## L1-2

- Status: handed_off
- Severity: P1
- Phase: 003
- File: .skilled/crates/bots-tui/design/mockups.md:321
- Reason: Handed to 015 because the crate mockups.md frame must stay byte-equal to its spec-folder source, which the CI design guard diffs and this phase keeps unchanged, so 015 changes the frame and its source together.
- Evidence: the local-doc-alignment run 20261128T234011Z findings.json carries L1-2 and its re-aggregated report.md counts it handed off

## L1-3

- Status: handed_off
- Severity: P2
- Phase: 010
- File: .skilled/crates/bots-tui/design/chat-mockups.md:15
- Reason: Handed to 015 because the crate chat-mockups.md must stay byte-equal to its spec-folder source, which the CI design guard diffs and this phase keeps unchanged, so 015 changes the fixture and its source together.
- Evidence: the local-doc-alignment run 20261128T234011Z findings.json carries L1-3 and its re-aggregated report.md counts it handed off

## L2-4

- Status: rebutted
- Severity: P2
- Phase: 014
- File: .skilled/skills/sk-git/assets/worktree-checklist.md:57
- Reason: the file is an sk-git asset that no bots doc names, and this phase writes only the bots docs its spec lists, so the finding is outside the phase scope.
- Evidence: the local-doc-alignment run 20261128T234011Z findings.json carries L2-4 and its re-aggregated report.md counts it rebutted

## F1

- Status: handed_off
- Severity: P2
- Phase: 006
- File: .skilled/skills/system-skilled-bots/runtime/lib/approval-ladder.ts:9
- Reason: Handed to 015 because a phase label in a code comment of approval-ladder.ts is code, so 015 fixes it.
- Evidence: the local-skilled-alignment run 20261128T234011Z findings.json carries F1 and its re-aggregated report.md counts it handed off

## F2

- Status: handed_off
- Severity: P2
- Phase: 006
- File: .skilled/skills/system-skilled-bots/runtime/lib/approval-ladder.ts:32
- Reason: Handed to 015 because a phase label in a code comment of approval-ladder.ts is code, so 015 fixes it.
- Evidence: the local-skilled-alignment run 20261128T234011Z findings.json carries F2 and its re-aggregated report.md counts it handed off

## F3

- Status: handed_off
- Severity: P2
- Phase: 001
- File: .skilled/skills/system-skilled-bots/runtime/tests/cli-run.vitest.ts:759
- Reason: Handed to 015 because a phase label in a test comment of cli-run.vitest.ts is test code, so 015 fixes it.
- Evidence: the local-skilled-alignment run 20261128T234011Z findings.json carries F3 and its re-aggregated report.md counts it handed off

## F4

- Status: handed_off
- Severity: P2
- Phase: 006
- File: .skilled/bin/bots.cjs:253
- Reason: Handed to 015 because the grant-scope refusal message in bots.cjs is code that three test assertions pin, so 015 changes the message and its tests together.
- Evidence: the local-skilled-alignment run 20261128T234011Z findings.json carries F4 and its re-aggregated report.md counts it handed off

## F5

- Status: handed_off
- Severity: P2
- Phase: 011
- File: .skilled/skills/system-skilled-bots/runtime/lib/channel.ts:720
- Reason: Handed to 015 because the REPLIES doc comment in channel.ts is code, so 015 fixes it.
- Evidence: the local-skilled-alignment run 20261128T234011Z findings.json carries F5 and its re-aggregated report.md counts it handed off

## F6

- Status: handed_off
- Severity: P2
- Phase: 008
- File: .skilled/bin/bots.cjs:1627
- Reason: Handed to 015 because the echo-off prompt in bots.cjs stores a Ctrl-C or Ctrl-D byte typed after other characters, which is a code defect, so 015 fixes it.
- Evidence: the local-skilled-alignment run 20261128T234011Z findings.json carries F6 and its re-aggregated report.md counts it handed off

## E-01

- Status: handed_off
- Severity: P2
- Phase: 007
- File: .skilled/skills/system-skilled-bots/runtime/lib/README.md:15
- Reason: Handed to 015 because runtime/lib/README.md is the code root's own README and this phase writes nothing under runtime/lib/, so 015 fixes it: the overview count and the missing apps.ts and contract.ts rows.
- Evidence: the local-skilled-alignment run 20261128T234011Z findings.json carries E-01 and its re-aggregated report.md counts it handed off

## C-1

- Status: rebutted
- Severity: P2
- Phase: 014
- File: .skilled/skills/system-skilled-bots/changelog/v1.0.0.0.md:1
- Reason: release notes and changelog entries are written at release, the doc command skips changelogs by design and this phase's spec lists no changelog file, so the finding is outside the phase scope.
- Evidence: the local-skilled-alignment run 20261128T234011Z findings.json carries C-1 and its re-aggregated report.md counts it rebutted

## E-04

- Status: rebutted
- Severity: P2
- Phase: 014
- File: .skilled/skills/system-skilled-bots/manual-testing-playbook/schedule-lifecycle/schedule-install-held-and-removed.md:39
- Reason: the playbook corpus is fixed at 58 scenarios by the manual testing phase, so a new scenario is outside this phase.
- Evidence: the local-skilled-alignment run 20261128T234011Z findings.json carries E-04 and its re-aggregated report.md counts it rebutted

## B-01

- Status: rebutted
- Severity: P1
- Phase: 014
- File: .skilled/skills/system-spec-kit/runtime/data/trigger-index.json:1
- Reason: the trigger index is system-spec-kit's committed artifact, rebuilt by its own chore commit, and this phase's spec lists no file of it, so the finding is outside the phase scope.
- Evidence: the local-skilled-alignment run 20261128T234011Z findings.json carries B-01 and its re-aggregated report.md counts it rebutted
