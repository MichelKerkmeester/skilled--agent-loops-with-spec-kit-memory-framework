---
title: "Goal: Phase 13: grants-and-skills"
description: "The durable directive this packet executes against and the criteria that decide when it is done."
trigger_phrases:
  - "grants and skills goal"
importance_tier: "important"
contextType: "planning"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/003-openbot-parity-build/018-improvements-build/013-grants-and-skills"
    last_updated_at: "2026-11-29T18:41:07Z"
    last_updated_by: "018-plan-writer"
    recent_action: "Closed the unit at Z4"
    next_safe_action: "Merge into system-skilled-bots once the operator rules on the unrated vocabulary class"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "018-plan-goal-013"
      parent_session_id: null
    completion_pct: 100
    open_questions: []
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: goal | v2.2 -->
# Goal: Phase 13: grants-and-skills

<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->
<!-- GOAL_AUTHORING: .skilled/skills/sk-doc/sk-create-goal/SKILL.md -->

---

<!-- ANCHOR:directive -->
## 1. DURABLE DIRECTIVE

**Objective:** An approved skill lands as a loadable skill, and the operator can give one bot a standing grant for one action kind that always expires and can be listed and revoked, as phase 13 of the 018 improvements build.

### Decisions

Frozen choices. Changing one is an amendment.

| ID | Decision |
|----|----------|
| D1 | On approval the draft is written to its skill folder, the loader reads it, and an over-budget draft is refused by name. The draft body holds the run's recorded steps. |
| D2 | IO-31 opens with a decision record that T001 writes from the recorded answer, "Bot + kind, with expiry" (Q040). It does not ask the operator again. The answer overrides the scope `006-approval-grants/spec.md:204` recorded as too wide. |
| D3 | A grant covers one bot and one action kind, for any target. Every grant carries an expiry, and there is no grant without one. The cap is 24 hours. The cap is the orchestrator's default, not the operator's, so the record marks it revisable. |
| D4 | A grant store under the state root, a ladder rung that reads it, `bots answer <item-id> <text> --scope always --expires <hours>` to give one, `bots grants list [--json]` and `bots grants revoke <grant-id>`, both refused inside a bot run, and the grant as row 2 of the approval prompt's numbered list, which names the kind, the bot and the expiry and opens a confirm line, with no letter key, as UI-30 of the parity interaction spec of `016.004` lays out. These names and the refusals `grant-expiry-required` and `grant-expiry-over-cap` are the orchestrator's defaults, revisable in the record. |

<!-- /ANCHOR:directive -->

---

<!-- ANCHOR:completion -->
## 3. COMPLETION CRITERIA

- [x] `for r in IO-29 IO-31 UI-30; do rg -q -e "describe\\('$r " -e "fn $(printf '%s' "$r" | tr 'A-Z-' 'a-z_')_" .skilled/skills/system-skilled-bots/runtime/tests .skilled/crates/bots-tui/tests .skilled/crates/bots-tui/src || echo "no test for $r"; done` prints nothing, and `cd .skilled/skills/system-skilled-bots/runtime && NO_COLOR=1 npx vitest run -t "^(IO-29|IO-31) " 2>&1 | rg -c 'Tests +[1-9][0-9]* passed'` prints `1`, and `rg -c -i '^\| \*\*Scope\*\* \|' specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/013-grants-and-skills/decision-record.md` prints `1`.
- [x] `cd .skilled/skills/system-skilled-bots/runtime && npm test && npm run typecheck` exits 0.
- [x] `cargo fmt --check --manifest-path .skilled/crates/bots-tui/Cargo.toml && cargo clippy --locked --manifest-path .skilled/crates/bots-tui/Cargo.toml --all-targets -- -D warnings && cargo test --locked --manifest-path .skilled/crates/bots-tui/Cargo.toml` exits 0.
- [x] `bash -c 'for v in "run x" drain "grants list" "grants revoke x" "grants revoke" "answer x yes --scope always"; do SKILLED_BOT_RUN_ID=x node .skilled/bin/bots.cjs $v 2>&1 | head -1; done' | rg -c '^bots: child-write-refused'` prints `6`.
- [x] `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-bots` prints `PASS` with `scenarios=58` and `violations=0`.
- [x] `rg -c '\| (fable \| medium|opus \| high) \| pass \|$' specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/013-grants-and-skills/evidence/review.md` prints at least `1`, and `rg -c '\| fail \|$' specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/013-grants-and-skills/evidence/review.md` prints nothing.
- [x] `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/013-grants-and-skills --strict` prints `RESULT: PASSED`, and `rg -c '\| Unmet \|' specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/013-grants-and-skills/acceptance-criteria.md` prints nothing.
<!-- /ANCHOR:completion -->

---

<!-- ANCHOR:log -->
## 4. LOG

Everything below is VOLATILE. It is not part of the directive, it is not copied
into the objective, and it is expected to grow. Progress, evidence, deviations
and findings belong here.

### Progress

| Item | State | Evidence |
|------|-------|----------|
| Goal authored | Done | `node .skilled/skills/sk-doc/sk-create-goal/scripts/check-goal.cjs specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/013-grants-and-skills` prints `RESULT: PASSED (5/5 checks)` |
| Depends on | Done | 018.017, 018.001 and 018.008 are in the base `384f58ee723`. 018.009, 018.011 and 018.012 came into this branch as `a44220b6c97`, `00e6af785bf` and `7f182738118` before the tasks they gate. 016.004 merged as `7abc37ddf0d`, and its key map reads Approved |
| Build | Done | T000 to T007 and Z1 to Z5 are committed, and the round eight Fable 5.2 medium review of `bf64c449624` passed. The suite passes 67 files and 1354 tests, the crate passes 466 tests and the playbook validator prints `PASS` with `scenarios=58` and `violations=0` |
| Acceptance criteria | Met | All sixteen rows of `acceptance-criteria.md` read `Met`. The merge still waits on the operator's ruling on the unrated vocabulary class, which ADR-001 records and no acceptance row requires |

### Deviations and findings

| Item | Note |
|------|------|
| REQ-003's check joins S1 | A child goal holds three to seven criteria |
| Every goal criterion is written out in full from the repository root | The plan's S1 to S7 use `vt`, `ct`, `rows_tested`, `$RT` and `$F`, which only tasks.md defines, so a goal line using them would fail with `command not found` |
| The review criterion takes the Q049 either form | Criterion 6 accepts a Fable medium or an Opus high pass row, as operator decision Q049 allows. Every review of this unit ran on Fable 5.2 medium |
<!-- /ANCHOR:log -->
