# Alignment recheck

| Bucket | Count |
|---|---:|
| resolved | 5 |
| still_open | 0 |
| new | 0 |
| needs_review | 13 |
| disposed | 10 |

## battery_rows: resolved

None.

## battery_rows: still_open

None.

## battery_rows: new

None.

## findings: resolved

- D-02 (P1) .skilled/skills/system-skilled-bots/bots-status/ROUTER.md: new text present and old text absent
- B-04 (P2) .skilled/skills/system-skilled-bots/scripts/fixtures/README.md: new text present and old text absent
- B-05 (P2) .skilled/skills/system-skilled-bots/feature-catalog/feature-catalog.md: new text present and old text absent
- C-2 (P2) .skilled/skills/system-skilled-bots/scripts/fixtures/README.md: new text present and old text absent
- D-04 (P2) .skilled/skills/system-skilled-bots/ROUTER.md: new text present and old text absent

## findings: still_open

None.

## findings: needs_review

- D-01 (P1) .skilled/skills/system-skilled-bots/graph-metadata.json: judgment finding: needs a reviewer
- PRB-01 (P1) -: judgment finding: needs a reviewer
- PRB-02 (P1) -: judgment finding: needs a reviewer
- PRB-03 (P1) -: judgment finding: needs a reviewer
- PRB-04 (P1) -: judgment finding: needs a reviewer
- D-03 (P1) .skilled/skills/system-skill-advisor/runtime/scripts/command-bridges/command-bridges.generated.json: judgment finding: needs a reviewer
- C-3 (P2) .env.example: judgment finding: needs a reviewer
- C-4 (P2) .env.example: judgment finding: needs a reviewer
- E-02 (P2) .skilled/skills/system-skilled-bots/feature-catalog/scheduling/launchd-installer.md: judgment finding: needs a reviewer
- B-03 (P2) .skilled/skills/system-skilled-bots/manual-testing-playbook/manual-testing-playbook.md: judgment finding: needs a reviewer
- C-5 (P2) README.md: judgment finding: needs a reviewer
- E-03 (P2) .skilled/skills/system-skilled-bots/bots-schedule/README.md: judgment finding: needs a reviewer
- D-05 (P2) .skilled/skills/system-skilled-bots/ROUTER.md: judgment finding: needs a reviewer

## findings: disposed

- B-01 (P1) .skilled/skills/system-spec-kit/runtime/data/trigger-index.json: rebutted: the trigger index is system-spec-kit's committed artifact, rebuilt by its own chore commit, and this phase's spec lists no file of it, so the finding is outside the phase scope
- F1 (P2) .skilled/skills/system-skilled-bots/runtime/lib/approval-ladder.ts: handed_off: a phase label in a code comment of approval-ladder.ts is code, so 015 fixes it
- F2 (P2) .skilled/skills/system-skilled-bots/runtime/lib/approval-ladder.ts: handed_off: a phase label in a code comment of approval-ladder.ts is code, so 015 fixes it
- F3 (P2) .skilled/skills/system-skilled-bots/runtime/tests/cli-run.vitest.ts: handed_off: a phase label in a test comment of cli-run.vitest.ts is test code, so 015 fixes it
- F4 (P2) .skilled/bin/bots.cjs: handed_off: the grant-scope refusal message in bots.cjs is code that three test assertions pin, so 015 changes the message and its tests together
- F5 (P2) .skilled/skills/system-skilled-bots/runtime/lib/channel.ts: handed_off: the REPLIES doc comment in channel.ts is code, so 015 fixes it
- F6 (P2) .skilled/bin/bots.cjs: handed_off: the echo-off prompt in bots.cjs stores a Ctrl-C or Ctrl-D byte typed after other characters, which is a code defect, so 015 fixes it
- E-04 (P2) .skilled/skills/system-skilled-bots/manual-testing-playbook/schedule-lifecycle/schedule-install-held-and-removed.md: rebutted: the playbook corpus is fixed at 58 scenarios by the manual testing phase, so a new scenario is outside this phase
- E-01 (P2) .skilled/skills/system-skilled-bots/runtime/lib/README.md: handed_off: runtime/lib/README.md is the code root's own README and this phase writes nothing under runtime/lib/, so 015 fixes it: the overview count and the missing apps.ts and contract.ts rows
- C-1 (P2) .skilled/skills/system-skilled-bots/changelog/v1.0.0.0.md: rebutted: release notes and changelog entries are written at release, the doc command skips changelogs by design and this phase's spec lists no changelog file, so the finding is outside the phase scope
