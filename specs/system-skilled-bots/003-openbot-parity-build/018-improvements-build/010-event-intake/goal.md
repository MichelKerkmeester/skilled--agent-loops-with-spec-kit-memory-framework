---
title: "Goal: Phase 10: event-intake"
description: "The durable directive this packet executes against and the criteria that decide when it is done."
trigger_phrases:
  - "event intake goal"
importance_tier: "important"
contextType: "planning"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/003-openbot-parity-build/018-improvements-build/010-event-intake"
    last_updated_at: "2026-11-29T18:41:05Z"
    last_updated_by: "018-plan-writer"
    recent_action: "Authored the durable directive"
    next_safe_action: "Execute against the completion criteria"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "018-plan-goal-010"
      parent_session_id: null
    completion_pct: 100
    open_questions: []
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: goal | v2.2 -->
# Goal: Phase 10: event-intake

<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->
<!-- GOAL_AUTHORING: .skilled/skills/sk-doc/sk-create-goal/SKILL.md -->

---

<!-- ANCHOR:directive -->
## 1. DURABLE DIRECTIVE

**Objective:** An operator-side loopback intake verifies, dedupes and filters ClickUp, GitHub and Linear events and enqueues the matching bot, as phase 10 of the 018 improvements build.

### Decisions

Frozen choices. Changing one is an amendment.

| ID | Decision |
|----|----------|
| D1 | The listener binds 127.0.0.1 only. A public bind is out. |
| D2 | The intake is never a bot. `intake` joins `CHILD_REFUSED_VERBS`, and the bar is checked before the verb's own argument checks. |
| D3 | One adapter row per provider: event name, event id, signature header, signed timestamp with tolerance, body limit. The signature is checked over raw bytes. |
| D4 | Linear's tolerance is 60 seconds. ClickUp's seen marker is the replay defence, because its event name and id both come from the signed body. GitHub's and Linear's delivery id and event name are unsigned headers, so GitHub's seen marker stops an honest redelivery and nothing more, and Linear's 60 second signed timestamp bounds its replay window. Amended by Q050. |
| D5 | ClickUp's key is `<webhook_id>:<history_item_id>`. T001 reads GitHub's redelivery doc before the GitHub key is fixed. |
| D6 | The intake answers 2xx for a duplicate, a filtered event and a paused or disabled bot. |
| D7 | Prompt text goes through `renderEventFields` and the untrusted label. |
| D8 | `GET /healthz` answers 200. `bots schedule install intake` reuses 007's kept-alive job. |
| D9 | A prune removes only markers of sources that sign a timestamp, older than `retention.seenMarkerDays`. |
| D10 | The verb is `bots intake listen <provider> [--port <n>] [--secret <name>]`. `<provider>` is `clickup`, `github` or `linear`. |
| D11 | The signing secret is a vault name, read through the vault when the listener starts. Its value never appears in argv, in the `intake` job plist or in a log line. |

<!-- /ANCHOR:directive -->

---

<!-- ANCHOR:completion -->
## 3. COMPLETION CRITERIA

- [x] `for r in WF-09 WF-18; do rg -q -e "describe\\('$r " -e "fn $(printf '%s' "$r" | tr 'A-Z-' 'a-z_')_" .skilled/skills/system-skilled-bots/runtime/tests .skilled/crates/bots-tui/tests .skilled/crates/bots-tui/src || echo "no test for $r"; done` prints nothing, and `cd .skilled/skills/system-skilled-bots/runtime && NO_COLOR=1 npx vitest run -t "^(WF-09|WF-18) " 2>&1 | rg -c 'Tests +[1-9][0-9]* passed'` prints `1`.
- [x] `cd .skilled/skills/system-skilled-bots/runtime && npm test && npm run typecheck` exits 0.
- [x] `bash -c 'for v in "run x" drain "intake listen clickup" "intake listen" "intake listen --bogus"; do SKILLED_BOT_RUN_ID=x node .skilled/bin/bots.cjs $v 2>&1 | head -1; done' | rg -c '^bots: child-write-refused'` prints `5`.
- [x] `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-bots` prints `PASS` with `scenarios=58` and `violations=0`.
- [x] `rg -c '\| (fable \| medium|opus \| high) \| pass \|$' specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/010-event-intake/evidence/review.md` prints at least `1`, and `rg -c '\| fail \|$' specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/010-event-intake/evidence/review.md` prints nothing.
- [x] `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/010-event-intake --strict` prints `RESULT: PASSED`, and `rg -c '\| Unmet \|' specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/010-event-intake/acceptance-criteria.md` prints nothing.
- [x] `rg -c "127\.0\.0\.1" .skilled/skills/system-skilled-bots/runtime/lib/event-intake.ts` prints at least `1`, and `rg -c "0\.0\.0\.0" .skilled/skills/system-skilled-bots/runtime/lib/event-intake.ts` prints nothing.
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
| Goal authored | Done | `node .skilled/skills/sk-doc/sk-create-goal/scripts/check-goal.cjs specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/010-event-intake` prints `RESULT: PASSED (5/5 checks)` |
| Depends on | Done | 018.017, 018.001, 018.006, 018.007 and 018.008 had merged at the base `384f58ee723`. 018.018 merged as `b60c56cd2d2` and 009 as `1d91fd48f0e`, which freed every parked brief |
| Build | Done | T000 to T009 and Z1 to Z5 are built. T009 is the per-install intake port the operator chose on 2026-12-01. The round one review passed with 11 P2, each fixed in its own commit and recorded in `evidence/review.md` |
| Acceptance criteria | Met | All 15 rows read `Met` with the evidence observed at the close on `a951160350e` and rechecked after the per-install port and the round two fixes on `4816bbce270`, and each completion criterion above was run and passed |

### Deviations and findings

| Item | Note |
|------|------|
| Every goal criterion is written out in full from the repository root | The plan's S1 to S7 use `vt`, `ct`, `rows_tested`, `$RT` and `$F`, which only tasks.md defines, so a goal line using them would fail with `command not found` |
| Q050, D4 amended and GitHub gated | The operator ruled "Amend D4, gate GitHub" on 2026-12-01 after the pre-review found GitHub's and Linear's delivery id and event name are unsigned headers. D4 now names the replay defence per provider, and `github` may not join `EVENT_SOURCES` until its dedupe key includes a digest of the signed body. The coordinator records Q050 in the parent decision record at the merge |
<!-- /ANCHOR:log -->
