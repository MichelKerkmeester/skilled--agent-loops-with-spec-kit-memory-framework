---
title: "Goal: Phase 8: other-recommendations"
description: "The durable directive this packet executes against and the criteria that decide when it is done."
trigger_phrases:
  - "other recommendations goal"
importance_tier: "important"
contextType: "planning"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/004-continuous-improvement/003-open-items-closeout/008-other-recommendations"
    last_updated_at: "2026-12-06T07:30:00Z"
    last_updated_by: "008-runtime-lane"
    recent_action: "Built 4.1, 4.3, 4.4, 4.6, 4.8 and 4.9 and ran BOT-180 to BOT-183"
    next_safe_action: "Coordinator review, then the operator decides the first release publish"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "[SESSION-ID]"
      parent_session_id: null
    completion_pct: 90
    open_questions: []
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: goal | v2.2 -->
# Goal: Phase 8: other-recommendations

<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->
<!-- GOAL_AUTHORING: .skilled/skills/sk-doc/sk-create-goal/SKILL.md -->

---

<!-- ANCHOR:directive -->
## 1. DURABLE DIRECTIVE

**Objective:** Close Fable's section 4 items in the bots runtime lane: hold every screen payload to its contract, ship the screen without cargo, report which features have passing tests, record hijack attempts in request text, and run schedules on Linux.

### Decisions

Frozen choices. Changing one is an amendment.

| ID | Decision |
|----|----------|
| D1 | No install, no release publish, no push and no merge in this lane; the first real publish waits for the operator's yes |
| D2 | No file under `runtime/bots-tui` is edited; the crate halves of 4.1 and 4.7 are named for the coordinator |
| D3 | The injection scan is audit only and refuses nothing |
| D4 | Tests never call the real `launchctl` or `systemctl`; the systemd backend is proved by golden units, a stand-in `systemctl` and a Linux CI job |
| D5 | 4.5 is child 009's and 4.2 is confirmed, not rebuilt |
| D6 | A download installs nothing that `gh attestation verify` does not tie to the release workflow; a missing gh refuses and no flag skips it |

<!-- /ANCHOR:directive -->

---

<!-- ANCHOR:completion -->
## 3. COMPLETION CRITERIA

- [x] `npm test` and `npm run typecheck` in `.skilled/skills/system-skilled-bots/runtime`, run through `suite-lock.sh`, both exit 0.
- [x] `evidence/scenario-runs.md` in this phase holds a PASS stub row and a PASS external row for each of BOT-180 to BOT-183.
- [x] The playbook validator run with `--package system-skilled-bots` prints `violations=0`.
- [x] `evidence/release-dry-run.txt` shows a verified install and a `ui-checksum-mismatch` refusal with nothing installed.
- [x] `validate.sh` on this phase with `--strict` prints `RESULT: PASSED`, and every row of its `acceptance-criteria.md` reads Met except the review row and the first-publish row.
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
| 4.1, 4.3, 4.4, 4.6, 4.8, 4.9 | Done | Red runs in `evidence/red/`, the new suites green |
| 4.2 | Confirmed | `tests/queue-property.vitest.ts` passes in the gate |
| Scenario runs | Done | `evidence/scenario-runs.md`, 8 PASS after one body fix |
| First release publish | Held | Q166 said yes; it runs in child 010 after the main merge |
| Review r2 (PASS 0/0/3) | Done | `--source-ref refs/heads/main`, a 60-second gh timeout and the program-word-only ExecStart rewrite in CI; reds in `evidence/r2/` |
| Review r1 (REVISE 0/1/7) | Done | All eight findings fixed with reds in `evidence/r1/`; BOT-181 and BOT-182 rerun PASS on stub and pi |
| Linux CI row AC-003 | Done | Q168: the `bots-systemd` job passed on draft PR #122 at `d01cffff07f`, https://github.com/MichelKerkmeester/skilled_harness-for-spec-driven-loops/actions/runs/47629740487/job/146019285567 |

### Deviations and findings

| Item | Note |
|------|------|
| Typed-yes reader | `readTerminalLine` now waits out `EAGAIN`, which also fixes the build offer's yes |
| 4.1 crate sample | `chat-list.json` in the crate lags the runtime by three fields, named in `payload-shapes.json` |
| Attestation staging | gh verifies a file, so the bytes are written once to a private 0600 copy in a fresh temp folder, never at the install path and never executable, before the verify |
| External scenario bodies | The first external runs of BOT-181 to BOT-183 parked on a decision because the body gave the model nothing to answer |
<!-- /ANCHOR:log -->
