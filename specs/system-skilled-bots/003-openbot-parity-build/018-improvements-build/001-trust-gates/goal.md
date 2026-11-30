---
title: "Goal: Phase 1: trust-gates"
description: "The durable directive this packet executes against and the criteria that decide when it is done."
trigger_phrases:
  - "trust gates goal"
importance_tier: "important"
contextType: "planning"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/003-openbot-parity-build/018-improvements-build/001-trust-gates"
    last_updated_at: "2026-11-29T18:40:56Z"
    last_updated_by: "018-plan-writer"
    recent_action: "Authored the durable directive"
    next_safe_action: "Execute against the completion criteria"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "018-plan-goal-001"
      parent_session_id: null
    completion_pct: 0
    open_questions: []
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: goal | v2.2 -->
# Goal: Phase 1: trust-gates

<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->
<!-- GOAL_AUTHORING: .skilled/skills/sk-doc/sk-create-goal/SKILL.md -->

---

<!-- ANCHOR:directive -->
## 1. DURABLE DIRECTIVE

**Objective:** Only a roster actor starts a run from a chat, event text reaches a bot as untrusted data, and the approval overlay shows the whole question, as phase 1 of the 018 improvements build.

### Decisions

Frozen choices. Changing one is an amendment.

| ID | Decision |
|----|----------|
| D1 | `mayStartFromChat` in `channel-link.ts` decides whether a linked chat may start a run. Every `enqueueFromCheckout(` call in the four chat transports, Telegram, Slack, WhatsApp and Signal, calls it first. A refusal queues nothing and sends `M24`, or `M17` when the host has no roster. `channel-terminal.ts:357` also calls `enqueueFromCheckout(`, and it is not gated, because its actor is the OS user, which is the operator. Amended 2026-11-30 by the operator's answer recorded as Q044 in the parent decision-record: a refused run start sends the start-specific `M24` instead of `M14`, which stays for answers, and a host with no roster sends `M17`. |
| D2 | `unlinkChannel` removes the channel's pending link code. A lockout stays. |
| D3 | Roster writes hold the lock that `links.json` writes hold. |
| D4 | `REQUEST_UNTRUSTED_LABEL` in `dispatch.ts` wraps the request text of every queued request whose `source` is not `answer`. Its wording copies the second sentence of `MEMORY_LABEL`. |
| D5 | `renderEventFields(fields, allowList)` in `request-record.ts` is the only way an event field reaches a prompt. |
| D6 | Superseded on 2026-11-30 by section 7 of `016.004`'s `design/interaction-spec.md`, which finds that the prompt's context binds no movement key today, so UI-04 adds `PgUp` and `PgDn`. The prompt builds UI-05, UI-03 and UI-04 in that order and binds only the keys `016.004`'s `design/key-map.md` lists for them: `Up`, `Down` and `Enter` in list mode, `1` to `9` in both shapes, `t` on a choice item too, plus `PgUp` and `PgDn`. The crate unit opens on that map's Approved row. |

<!-- /ANCHOR:directive -->

---


<!-- ANCHOR:completion -->
## 3. COMPLETION CRITERIA

- [ ] `for r in IO-02 WF-01; do rg -q -e "describe\\('$r " -e "fn $(printf '%s' "$r" | tr 'A-Z-' 'a-z_')_" .skilled/skills/system-skilled-bots/runtime/tests .skilled/crates/bots-tui/tests .skilled/crates/bots-tui/src || echo "no test for $r"; done` prints nothing, and `cd .skilled/skills/system-skilled-bots/runtime && NO_COLOR=1 npx vitest run -t "^(IO-02|WF-01) " 2>&1 | rg -c 'Tests +[1-9][0-9]* passed'` prints `1`, and `for t in io_01_ ui_05_ ui_03_ ui_04_; do out=$(cargo test --locked --manifest-path .skilled/crates/bots-tui/Cargo.toml "$t" 2>&1) && printf '%s\n' "$out" | rg -c 'test result: ok\. [1-9][0-9]* passed' || echo "fail $t"; done` prints one number of at least `1` per prefix and no `fail` line.
- [ ] `cd .skilled/skills/system-skilled-bots/runtime && npm test && npm run typecheck` exits 0.
- [ ] `cargo fmt --check --manifest-path .skilled/crates/bots-tui/Cargo.toml && cargo clippy --locked --manifest-path .skilled/crates/bots-tui/Cargo.toml --all-targets -- -D warnings && cargo test --locked --manifest-path .skilled/crates/bots-tui/Cargo.toml` exits 0.
- [ ] `bash -c 'for v in "run x" drain; do SKILLED_BOT_RUN_ID=x node .skilled/bin/bots.cjs $v 2>&1 | head -1; done' | rg -c '^bots: child-write-refused'` prints `2`.
- [ ] `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-bots` prints `PASS` with `scenarios=58` and `violations=0`.
- [ ] `rg -c '\| fable \| medium \| pass \|$' specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/001-trust-gates/evidence/review.md` prints at least `1`, and `rg -c '\| fail \|$' specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/001-trust-gates/evidence/review.md` prints nothing.
- [ ] `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/001-trust-gates --strict` prints `RESULT: PASSED`, and `rg -c '\| Unmet \|' specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/001-trust-gates/acceptance-criteria.md` prints nothing.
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
| Goal authored | Done | `node .skilled/skills/sk-doc/sk-create-goal/scripts/check-goal.cjs specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/001-trust-gates` prints `RESULT: PASSED (5/5 checks)` |
| Depends on | Pending | 018.017 has not merged. 016.004 merged as `7abc37ddf0d`, and its key map reads Approved by an AUTO-DECISION the operator is to confirm. 017 merged as `e96dc2fa237`. |
| Build | Pending | Nothing is built at `d90d0bcfd1f`. The row checks fail today. The regression gates pass today and must still pass |
| Acceptance criteria | Pending | Every row of `acceptance-criteria.md` reads `Unmet` |

### Deviations and findings

| Item | Note |
|------|------|
| `ct io_01_` is joined to S1 | A child goal holds three to seven criteria (`check-goal.cjs` `criteria-count`), and the plan listed eight |
| D6 is superseded on 2026-11-30 | Section 7 of `016.004`'s `design/interaction-spec.md`, under "Where the rules differ from the 018 plan", gives this child UI-05, UI-03 and UI-04, which add prompt keys. Their tests join the crate loop of criterion 1 |
| Every goal criterion is written out in full from the repository root | The plan's S1 to S7 use `vt`, `ct`, `rows_tested`, `$RT` and `$F`, which only tasks.md defines, so a goal line using them would fail with `command not found` |
<!-- /ANCHOR:log -->
