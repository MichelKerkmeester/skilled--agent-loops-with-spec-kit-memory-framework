# Rebuttals

One heading per finding the last run of each command settled by disposition, as handed off to 015 or rebutted. Every other finding in those two runs was fixed in the docs after the run. The handed-off rows are the intake of 015, and the playbook coverage gaps among them are follow-ups because the corpus is fixed at 58 scenarios for this build. Earlier runs' handoffs that the last runs did not raise again are listed in implementation-summary.md.

## L4-1

- Status: handed_off
- Severity: P2
- Phase: 011
- File: .skilled/skills/system-skilled-bots/runtime/lib/README.md:15
- Reason: Handed to 015 because runtime/lib/README.md is the code root's own README and this phase writes nothing under runtime/lib/, so 015 fixes it: the overview still counts 32 modules.
- Evidence: the local-doc-alignment run 20261129T020827Z findings.json carries L4-1 and its re-aggregated report.md counts it handed off

## L4-2

- Status: handed_off
- Severity: P1
- Phase: 007
- File: .skilled/skills/system-skilled-bots/runtime/lib/README.md:47
- Reason: Handed to 015 because runtime/lib/README.md is the code root's own README and this phase writes nothing under runtime/lib/, so 015 fixes it: the FILES table has no apps.ts or contract.ts row.
- Evidence: the local-doc-alignment run 20261129T020827Z findings.json carries L4-2 and its re-aggregated report.md counts it handed off

## L4-3

- Status: handed_off
- Severity: P1
- Phase: 011
- File: .skilled/skills/system-skilled-bots/runtime/lib/README.md:74
- Reason: Handed to 015 because runtime/lib/README.md is the code root's own README and this phase writes nothing under runtime/lib/, so 015 fixes it: the delivery row still says desktop is the one channel.
- Evidence: the local-doc-alignment run 20261129T020827Z findings.json carries L4-3 and its re-aggregated report.md counts it handed off

## L1-1

- Status: handed_off
- Severity: P2
- Phase: 003
- File: .skilled/crates/bots-tui/design/mockups.md:50
- Reason: Handed to 015 because the crate mockups.md frame must stay byte-equal to its spec-folder source, which the CI design guard diffs and this phase keeps unchanged, so 015 changes the frame and its source together.
- Evidence: the local-doc-alignment run 20261129T020827Z findings.json carries L1-1 and its re-aggregated report.md counts it handed off

## B-03

- Status: handed_off
- Severity: P2
- Phase: 011
- File: .skilled/skills/system-skilled-bots/runtime/lib/README.md:15
- Reason: Handed to 015 because runtime/lib/README.md is the code root's own README and this phase writes nothing under runtime/lib/, so 015 fixes it: the overview still counts 32 modules.
- Evidence: the local-skilled-alignment run 20261129T020827Z findings.json carries B-03 and its re-aggregated report.md counts it handed off

## B-04

- Status: handed_off
- Severity: P2
- Phase: 007
- File: .skilled/skills/system-skilled-bots/runtime/lib/README.md:45
- Reason: Handed to 015 because runtime/lib/README.md is the code root's own README and this phase writes nothing under runtime/lib/, so 015 fixes it: the FILES table has no apps.ts or contract.ts row.
- Evidence: the local-skilled-alignment run 20261129T020827Z findings.json carries B-04 and its re-aggregated report.md counts it handed off

## B-05

- Status: handed_off
- Severity: P2
- Phase: 009
- File: .skilled/skills/system-skilled-bots/runtime/lib/README.md:69
- Reason: Handed to 015 because runtime/lib/README.md is the code root's own README and this phase writes nothing under runtime/lib/, so 015 fixes it: the runner row lacks the completed switch and the skills step.
- Evidence: the local-skilled-alignment run 20261129T020827Z findings.json carries B-05 and its re-aggregated report.md counts it handed off

## B-06

- Status: handed_off
- Severity: P2
- Phase: 011
- File: .skilled/skills/system-skilled-bots/runtime/lib/README.md:74
- Reason: Handed to 015 because runtime/lib/README.md is the code root's own README and this phase writes nothing under runtime/lib/, so 015 fixes it: the delivery row still says desktop is the one channel.
- Evidence: the local-skilled-alignment run 20261129T020827Z findings.json carries B-06 and its re-aggregated report.md counts it handed off

## C-06

- Status: handed_off
- Severity: P2
- Phase: 011
- File: .skilled/skills/system-skilled-bots/runtime/lib/README.md:80
- Reason: Handed to 015 because runtime/lib/README.md is the code root's own README and this phase writes nothing under runtime/lib/, so 015 fixes it: two code spans name state-root paths.
- Evidence: the local-skilled-alignment run 20261129T020827Z findings.json carries C-06 and its re-aggregated report.md counts it handed off

## A-01

- Status: handed_off
- Severity: P2
- Phase: 002
- File: .skilled/skills/system-skilled-bots/runtime/tests/runner.vitest.ts:1
- Reason: Handed to 015 because seven test files carry no module header, which is test code.
- Evidence: the local-skilled-alignment run 20261129T020827Z findings.json carries A-01 and its re-aggregated report.md counts it handed off

## A-02

- Status: handed_off
- Severity: P2
- Phase: 007
- File: .skilled/skills/system-skilled-bots/scripts/bot-check.cjs:266
- Reason: Handed to 015 because bot-check.cjs reports an unparseable connector config as info and the installer preflight passes it, which is checker code.
- Evidence: the local-skilled-alignment run 20261129T020827Z findings.json carries A-02 and its re-aggregated report.md counts it handed off

## F-01

- Status: handed_off
- Severity: P2
- Phase: 003
- File: .skilled/crates/bots-tui/src/lib.rs:1
- Reason: Handed to 015 because no crate source file carries the Rust module header and neither crate root declares a safety attribute, which is crate code.
- Evidence: the local-skilled-alignment run 20261129T020827Z findings.json carries F-01 and its re-aggregated report.md counts it handed off

## D-01

- Status: handed_off
- Severity: P1
- Phase: 002
- File: .skilled/skills/system-skilled-bots/graph-metadata.json:44
- Reason: Handed to 015 because the advisor scorer floors a prompt that opens with show or list to 0.25 (system-skill-advisor/runtime/lib/scorer/text.ts:147 and fusion.ts:408) unless the prompt names the skill id or matches a read-only command keyword (fusion.ts:627), and the /bots:status hand row in projection.ts:845 carries three keywords, so the same words without the opening verb route to the status mode and the fix is scorer code.
- Evidence: the local-skilled-alignment run 20261129T020827Z findings.json carries D-01 and its re-aggregated report.md counts it handed off

## PRB-02

- Status: handed_off
- Severity: P1
- Phase: 011
- File: none
- Reason: Handed to 015 because the advisor scorer floors a prompt that opens with show or list to 0.25 (system-skill-advisor/runtime/lib/scorer/text.ts:147 and fusion.ts:408) unless the prompt names the skill id or matches a read-only command keyword (fusion.ts:627), and the /bots:status hand row in projection.ts:845 carries three keywords, so the same words without the opening verb route to the status mode and the fix is scorer code.
- Evidence: the local-skilled-alignment run 20261129T020827Z findings.json carries PRB-02 and its re-aggregated report.md counts it handed off

## PRB-03

- Status: handed_off
- Severity: P1
- Phase: 001
- File: none
- Reason: Handed to 015 because the advisor scorer floors a prompt that opens with show or list to 0.25 (system-skill-advisor/runtime/lib/scorer/text.ts:147 and fusion.ts:408) unless the prompt names the skill id or matches a read-only command keyword (fusion.ts:627), and the /bots:status hand row in projection.ts:845 carries three keywords, so the same words without the opening verb route to the status mode and the fix is scorer code.
- Evidence: the local-skilled-alignment run 20261129T020827Z findings.json carries PRB-03 and its re-aggregated report.md counts it handed off

## PRB-04

- Status: handed_off
- Severity: P1
- Phase: 002
- File: none
- Reason: Handed to 015 because the advisor scorer floors a prompt that opens with show or list to 0.25 (system-skill-advisor/runtime/lib/scorer/text.ts:147 and fusion.ts:408) unless the prompt names the skill id or matches a read-only command keyword (fusion.ts:627), and the /bots:status hand row in projection.ts:845 carries three keywords, so the same words without the opening verb route to the status mode and the fix is scorer code.
- Evidence: the local-skilled-alignment run 20261129T020827Z findings.json carries PRB-04 and its re-aggregated report.md counts it handed off

## D-02

- Status: handed_off
- Severity: P1
- Phase: 010
- File: .skilled/skills/system-skilled-bots/hub-router.json:59
- Reason: Handed to 015 because the probe phrase routes now, but a bot id between the keyword words still breaks the match: run the release-notes bot goes to sk-doc/sk-create-changelog at 0.21 over the hub at 0.180, run the triage bot scores 0.2314 and schedule the triage bot gets the hub with no mode, and matching a variable id between keyword words needs advisor scorer code.
- Evidence: the local-skilled-alignment run 20261129T020827Z findings.json carries D-02 and its re-aggregated report.md counts it handed off

## PRB-08

- Status: rebutted
- Severity: P1
- Phase: 014
- File: none
- Reason: no mode runs bots secret by design, because set reads the value from a prompt with echo off, and the hub README and the hub ROUTER.md fallback both send a secret request to the operator's terminal.
- Evidence: the local-skilled-alignment run 20261129T020827Z findings.json carries PRB-08 and its re-aggregated report.md counts it rebutted

## D-04

- Status: rebutted
- Severity: P1
- Phase: 014
- File: .skilled/skills/system-skilled-bots/SKILL.md:27
- Reason: no mode runs bots secret by design, because set reads the value from a prompt with echo off, and the hub README and the hub ROUTER.md fallback both send a secret request to the operator's terminal.
- Evidence: the local-skilled-alignment run 20261129T020827Z findings.json carries D-04 and its re-aggregated report.md counts it rebutted

## B-02

- Status: handed_off
- Severity: P1
- Phase: 014
- File: .skilled/skills/system-spec-kit/runtime/data/trigger-index.json:1
- Reason: Handed to 015 because the trigger index is system-spec-kit's committed artifact, rebuilt by its own chore commit, and this phase's spec lists no file of it. The top orchestrator runs the trigger-index rebuild after the merge, and 015 confirms it.
- Evidence: the local-skilled-alignment run 20261129T020827Z findings.json carries B-02 and its re-aggregated report.md counts it handed off

## B-07

- Status: handed_off
- Severity: P1
- Phase: 001
- File: .skilled/skills/system-skilled-bots/manual-testing-playbook/manual-testing-playbook.md:1
- Reason: Handed to 015 because the playbook corpus is fixed at 58 scenarios by the manual testing phase, so a new scenario is outside this phase. It is a playbook coverage gap, so 015 records it as a follow-up: schedule install --full-access has no scenario.
- Evidence: the local-skilled-alignment run 20261129T020827Z findings.json carries B-07 and its re-aggregated report.md counts it handed off

## B-08

- Status: handed_off
- Severity: P2
- Phase: 011
- File: .skilled/skills/system-skilled-bots/manual-testing-playbook/manual-testing-playbook.md:1
- Reason: Handed to 015 because the playbook corpus is fixed at 58 scenarios by the manual testing phase, so a new scenario is outside this phase. It is a playbook coverage gap, so 015 records it as a follow-up: bots channel unlink has no scenario.
- Evidence: the local-skilled-alignment run 20261129T020827Z findings.json carries B-08 and its re-aggregated report.md counts it handed off

## F-02

- Status: handed_off
- Severity: P2
- Phase: 010
- File: .skilled/skills/system-skilled-bots/manual-testing-playbook/manual-testing-playbook.md:1
- Reason: Handed to 015 because the playbook corpus is fixed at 58 scenarios by the manual testing phase, so a new scenario is outside this phase. It is a playbook coverage gap, so 015 records it as a follow-up: bots chat --conversation has no scenario.
- Evidence: the local-skilled-alignment run 20261129T020827Z findings.json carries F-02 and its re-aggregated report.md counts it handed off

## F-03

- Status: handed_off
- Severity: P2
- Phase: 003
- File: .skilled/skills/system-skilled-bots/manual-testing-playbook/manual-testing-playbook.md:1
- Reason: Handed to 015 because the playbook corpus is fixed at 58 scenarios by the manual testing phase, so a new scenario is outside this phase. It is a playbook coverage gap, so 015 records it as a follow-up: the bots ui display surface has no scenario.
- Evidence: the local-skilled-alignment run 20261129T020827Z findings.json carries F-03 and its re-aggregated report.md counts it handed off

## C-07

- Status: rebutted
- Severity: P1
- Phase: 014
- File: .skilled/skills/system-skilled-bots/changelog:1
- Reason: release notes and changelog entries are written at release, the doc command skips changelogs by design and this phase's spec lists no changelog file, so the finding is outside the phase scope.
- Evidence: the local-skilled-alignment run 20261129T020827Z findings.json carries C-07 and its re-aggregated report.md counts it rebutted

## C-08

- Status: rebutted
- Severity: P1
- Phase: 014
- File: .skilled/changelog/skilled/v4.2.0.0.md:1
- Reason: release notes and changelog entries are written at release, the doc command skips changelogs by design and this phase's spec lists no changelog file, so the finding is outside the phase scope.
- Evidence: the local-skilled-alignment run 20261129T020827Z findings.json carries C-08 and its re-aggregated report.md counts it rebutted

## F-06

- Status: rebutted
- Severity: P2
- Phase: 014
- File: .skilled/commands/assets/local-skilled-alignment/surface-map.yaml:44
- Reason: the surface map is the alignment command's own operator-local asset outside this checkout's committed files, so its coverage is outside this phase.
- Evidence: the local-skilled-alignment run 20261129T020827Z findings.json carries F-06 and its re-aggregated report.md counts it rebutted

## D-05

- Status: rebutted
- Severity: P2
- Phase: 014
- File: .skilled/commands/assets/local-skilled-alignment/surface-map.yaml:276
- Reason: the surface map is the alignment command's own operator-local asset outside this checkout's committed files, so its coverage is outside this phase.
- Evidence: the local-skilled-alignment run 20261129T020827Z findings.json carries D-05 and its re-aggregated report.md counts it rebutted

## C-11

- Status: rebutted
- Severity: P2
- Phase: 014
- File: .skilled/skills/system-deep-loop/benchmark/reports/2026-11-28--manual-testing-playbook--executor-audit/README.md:21
- Reason: the file is a system-deep-loop benchmark report that no bots doc names, and this phase writes only the bots docs its spec lists, so the finding is outside the phase scope.
- Evidence: the local-skilled-alignment run 20261129T020827Z findings.json carries C-11 and its re-aggregated report.md counts it rebutted
