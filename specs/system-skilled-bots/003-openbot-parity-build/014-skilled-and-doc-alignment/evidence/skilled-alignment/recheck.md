# Alignment recheck

| Bucket | Count |
|---|---:|
| resolved | 2 |
| still_open | 0 |
| new | 0 |
| needs_review | 10 |
| disposed | 25 |

## battery_rows: resolved

None.

## battery_rows: still_open

None.

## battery_rows: new

None.

## findings: resolved

- C-05 (P2) .skilled/skills/system-skilled-bots/runtime/tests/fixtures/README.md: new text present and old text absent
- C-09 (P2) .skilled/skills/system-skilled-bots/runtime/README.md: new text present and old text absent

## findings: still_open

None.

## findings: needs_review

- B-01 (P1) .skilled/skills/system-skilled-bots/README.md: judgment finding: needs a reviewer
- F-04 (P1) .skilled/skills/system-skilled-bots/hub-router.json: judgment finding: needs a reviewer
- PRB-01 (P1) -: judgment finding: needs a reviewer
- PRB-05 (P1) -: judgment finding: needs a reviewer
- PRB-06 (P1) -: judgment finding: needs a reviewer
- PRB-07 (P1) -: judgment finding: needs a reviewer
- D-03 (P1) .skilled/skills/system-skilled-bots/command-metadata.json: file changed differently
- C-12 (P2) .env.example: judgment finding: needs a reviewer
- F-05 (P2) .skilled/skills/system-skilled-bots/bots-run/references/run-queue-and-answer.md: judgment finding: needs a reviewer
- C-10 (P2) .skilled/skills/system-skilled-bots/benchmark/reports/2026-11-28--manual-testing-playbook--openbot-parity/README.md: judgment finding: needs a reviewer

## findings: disposed

- B-02 (P1) .skilled/skills/system-spec-kit/runtime/data/trigger-index.json: handed_off: the trigger index is system-spec-kit's committed artifact, rebuilt by its own chore commit, and this phase's spec lists no file of it. The top orchestrator runs the trigger-index rebuild after the merge, and 015 confirms it
- B-07 (P1) .skilled/skills/system-skilled-bots/manual-testing-playbook/manual-testing-playbook.md: handed_off: the playbook corpus is fixed at 58 scenarios by the manual testing phase, so a new scenario is outside this phase. It is a playbook coverage gap, so 015 records it as a follow-up: schedule install --full-access has no scenario
- C-07 (P1) .skilled/skills/system-skilled-bots/changelog: rebutted: release notes and changelog entries are written at release, the doc command skips changelogs by design and this phase's spec lists no changelog file, so the finding is outside the phase scope
- C-08 (P1) .skilled/changelog/skilled/v4.2.0.0.md: rebutted: release notes and changelog entries are written at release, the doc command skips changelogs by design and this phase's spec lists no changelog file, so the finding is outside the phase scope
- D-01 (P1) .skilled/skills/system-skilled-bots/graph-metadata.json: handed_off: the advisor scorer floors a prompt that opens with show or list to 0.25 (system-skill-advisor/runtime/lib/scorer/text.ts:147 and fusion.ts:408) unless the prompt names the skill id or matches a read-only command keyword (fusion.ts:627), and the /bots:status hand row in projection.ts:845 carries three keywords, so the same words without the opening verb route to the status mode and the fix is scorer code
- D-02 (P1) .skilled/skills/system-skilled-bots/hub-router.json: handed_off: the probe phrase routes now, but a bot id between the keyword words still breaks the match: run the release-notes bot goes to sk-doc/sk-create-changelog at 0.21 over the hub at 0.180, run the triage bot scores 0.2314 and schedule the triage bot gets the hub with no mode, and matching a variable id between keyword words needs advisor scorer code
- D-04 (P1) .skilled/skills/system-skilled-bots/SKILL.md: rebutted: no mode runs bots secret by design, because set reads the value from a prompt with echo off, and the hub README and the hub ROUTER.md fallback both send a secret request to the operator's terminal
- PRB-02 (P1) -: handed_off: the advisor scorer floors a prompt that opens with show or list to 0.25 (system-skill-advisor/runtime/lib/scorer/text.ts:147 and fusion.ts:408) unless the prompt names the skill id or matches a read-only command keyword (fusion.ts:627), and the /bots:status hand row in projection.ts:845 carries three keywords, so the same words without the opening verb route to the status mode and the fix is scorer code
- PRB-03 (P1) -: handed_off: the advisor scorer floors a prompt that opens with show or list to 0.25 (system-skill-advisor/runtime/lib/scorer/text.ts:147 and fusion.ts:408) unless the prompt names the skill id or matches a read-only command keyword (fusion.ts:627), and the /bots:status hand row in projection.ts:845 carries three keywords, so the same words without the opening verb route to the status mode and the fix is scorer code
- PRB-04 (P1) -: handed_off: the advisor scorer floors a prompt that opens with show or list to 0.25 (system-skill-advisor/runtime/lib/scorer/text.ts:147 and fusion.ts:408) unless the prompt names the skill id or matches a read-only command keyword (fusion.ts:627), and the /bots:status hand row in projection.ts:845 carries three keywords, so the same words without the opening verb route to the status mode and the fix is scorer code
- PRB-08 (P1) -: rebutted: no mode runs bots secret by design, because set reads the value from a prompt with echo off, and the hub README and the hub ROUTER.md fallback both send a secret request to the operator's terminal
- A-01 (P2) .skilled/skills/system-skilled-bots/runtime/tests/runner.vitest.ts: handed_off: seven test files carry no module header, which is test code
- A-02 (P2) .skilled/skills/system-skilled-bots/scripts/bot-check.cjs: handed_off: bot-check.cjs reports an unparseable connector config as info and the installer preflight passes it, which is checker code
- F-01 (P2) .skilled/crates/bots-tui/src/lib.rs: handed_off: no crate source file carries the Rust module header and neither crate root declares a safety attribute, which is crate code
- F-06 (P2) .skilled/commands/assets/local-skilled-alignment/surface-map.yaml: rebutted: the surface map is the alignment command's own operator-local asset outside this checkout's committed files, so its coverage is outside this phase
- B-03 (P2) .skilled/skills/system-skilled-bots/runtime/lib/README.md: handed_off: runtime/lib/README.md is the code root's own README and this phase writes nothing under runtime/lib/, so 015 fixes it: the overview still counts 32 modules
- B-04 (P2) .skilled/skills/system-skilled-bots/runtime/lib/README.md: handed_off: runtime/lib/README.md is the code root's own README and this phase writes nothing under runtime/lib/, so 015 fixes it: the FILES table has no apps.ts or contract.ts row
- B-05 (P2) .skilled/skills/system-skilled-bots/runtime/lib/README.md: handed_off: runtime/lib/README.md is the code root's own README and this phase writes nothing under runtime/lib/, so 015 fixes it: the runner row lacks the completed switch and the skills step
- B-06 (P2) .skilled/skills/system-skilled-bots/runtime/lib/README.md: handed_off: runtime/lib/README.md is the code root's own README and this phase writes nothing under runtime/lib/, so 015 fixes it: the delivery row still says desktop is the one channel
- B-08 (P2) .skilled/skills/system-skilled-bots/manual-testing-playbook/manual-testing-playbook.md: handed_off: the playbook corpus is fixed at 58 scenarios by the manual testing phase, so a new scenario is outside this phase. It is a playbook coverage gap, so 015 records it as a follow-up: bots channel unlink has no scenario
- F-02 (P2) .skilled/skills/system-skilled-bots/manual-testing-playbook/manual-testing-playbook.md: handed_off: the playbook corpus is fixed at 58 scenarios by the manual testing phase, so a new scenario is outside this phase. It is a playbook coverage gap, so 015 records it as a follow-up: bots chat --conversation has no scenario
- F-03 (P2) .skilled/skills/system-skilled-bots/manual-testing-playbook/manual-testing-playbook.md: handed_off: the playbook corpus is fixed at 58 scenarios by the manual testing phase, so a new scenario is outside this phase. It is a playbook coverage gap, so 015 records it as a follow-up: the bots ui display surface has no scenario
- C-06 (P2) .skilled/skills/system-skilled-bots/runtime/lib/README.md: handed_off: runtime/lib/README.md is the code root's own README and this phase writes nothing under runtime/lib/, so 015 fixes it: two code spans name state-root paths
- C-11 (P2) .skilled/skills/system-deep-loop/benchmark/reports/2026-11-28--manual-testing-playbook--executor-audit/README.md: rebutted: the file is a system-deep-loop benchmark report that no bots doc names, and this phase writes only the bots docs its spec lists, so the finding is outside the phase scope
- D-05 (P2) .skilled/commands/assets/local-skilled-alignment/surface-map.yaml: rebutted: the surface map is the alignment command's own operator-local asset outside this checkout's committed files, so its coverage is outside this phase
