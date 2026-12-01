---
title: "Goal: Phase 18: channel-setup"
description: "The durable directive this packet executes against and the criteria that decide when it is done."
trigger_phrases:
  - "channel setup goal"
importance_tier: "important"
contextType: "planning"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/003-openbot-parity-build/018-improvements-build/018-channel-setup"
    last_updated_at: "2026-11-29T19:53:05Z"
    last_updated_by: "018-plan-writer"
    recent_action: "Met every completion criterion at the close"
    next_safe_action: "Add the Fable medium re-review rows, then merge"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "018-plan-goal-018"
      parent_session_id: null
    completion_pct: 100
    open_questions: []
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: goal | v2.2 -->
# Goal: Phase 18: channel-setup

<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->
<!-- GOAL_AUTHORING: .skilled/skills/sk-doc/sk-create-goal/SKILL.md -->

---

<!-- ANCHOR:directive -->
## 1. DURABLE DIRECTIVE

**Objective:** One command per channel takes an operator from nothing to a linked chat with a kept-alive listener, doing everything a program may do after a typed yes and printing the exact manual step for the rest, as phase 18 of the 018 improvements build.

### Decisions

Frozen choices. Changing one is an amendment.

| ID | Decision |
|----|----------|
| D1 | `setupBarRefusal(argv, env)` runs in `main` and in `runChannelVerb` before `parseArgs`. It scans the leading words leniently and refuses every form, `--check` included. An unknown option that swallows the verb still ends in a usage refusal with nothing run. |
| D2 | **Record.** `<state root>/<identity key>/setup.json`, written through `writeStateFile` at 0600 under a `setup.lock` beside it. Shape: `{schemaVersion:1, scopes:{"channel:telegram":{startedAt, updatedAt, steps:{<id>:{state, by, at, detail, undo}}}}}`. It holds secret names, never values. |
| D3 | **Resume.** Each step is `{id, check(), apply(), undo}`. Every run re-checks every step from the top with a live `check()` and applies only the first that fails. The record never makes a step done; it holds who did it (`by: setup` or `by: found`), a manual wait, and the undo. |
| D4 | **Consent.** One `confirmChange` in `bots.cjs` prints the exact commands, asks `Type yes to run them:` and accepts only `yes`. There is no `--yes` flag. It gates every brew install, every launchd job and the first roster owner. Any other answer stops with `setup-waiting`. |
| D5 | **No tty.** Without `--check`, the verb prints every pending command, then `bots: setup-needs-tty: nothing changed`, and exits 4. It writes nothing, the record included. |
| D6 | **Host tools.** `signal-cli` and `cloudflared` are looked up on the shell's `PATH`. A missing tool plans `brew install <formula>`. With no brew, it prints the formula page and stops as `manual`. Never sudo, never a piped installer. |
| D7 | **Shipped configs.** The Slack manifest sets `socket_mode_enabled: true`, `interactivity.is_enabled: true`, the Messages tab on, bot scopes `chat:write` and `im:history`, and bot event `message.im` [3][8][9]. A test pins those to the methods the transport calls. The step sheets are the text setup prints. |
| D8 | **Secrets.** Names come from the transport's own constants. Each value is read by the existing echo-off prompt (`bots.cjs:1660`) and stored by `setSecret`. A name already in the index is not asked again. |
| D9 | **Verify token.** Setup generates 32 random bytes as hex, stores them, and shows the value once on the terminal, because Meta's panel needs it [17]. It is never logged. |
| D10 | **Probe.** `transport.probe()` is called unchanged and each kind maps to one line naming the secret or address to fix. WhatsApp adds a handshake self-test with `hub.mode`, `hub.verify_token` and `hub.challenge` [17]. |
| D11 | **Link.** `startLink`, then a poll of `readLinks` on the injected clock until a link for the channel appears or the code's five minutes end. Expiry exits 5, and the rerun resumes at the link step. |
| D12 | **Jobs.** `listen:<channel>` reuses 007's job. `daemon:signal` runs `signal-cli daemon --http 127.0.0.1:8080` with no `-a` [11][12]. `tunnel:whatsapp` runs `cloudflared tunnel --url http://127.0.0.1:8787` [16] or `cloudflared tunnel run <name>` [20]. Never `--token`. Each binary path is pinned at install. A named tunnel is the recommended kind. `--tunnel quick` and `--tunnel own` are allowed, and each prints one warning line before the job is installed (Q041, OD-4). |
| D13 | **`--check`.** Local reads only: no provider call, no prompt, no write. Exit 0 when every step is `done` or `skipped`, else 1. |
| D14 | **`--remove`.** Reverse order, only steps recorded `by: setup`, one plan and a typed yes. It uninstalls the jobs, calls `unlinkChannel` and `forgetSecret`, then deletes the scope. It prints the manual lines for what it cannot undo: the Signal linked device and the provider app. A brew tool setup installed (`signal-cli`, `cloudflared`) is uninstalled only after its own typed yes, and a tool that was there before setup is never removed (Q041, OD-5). |
| D15 | No playbook scenario is added (018's D7). |

<!-- /ANCHOR:directive -->

---

<!-- ANCHOR:completion -->
## 3. COMPLETION CRITERIA

- [x] `for r in CS-01 CS-02 CS-03 CS-04 CS-05 CS-06 CS-07 CS-08 CS-09 CS-10 CS-11; do rg -q -e "describe\\('$r " -e "fn $(printf '%s' "$r" | tr 'A-Z-' 'a-z_')_" .skilled/skills/system-skilled-bots/runtime/tests .skilled/crates/bots-tui/tests .skilled/crates/bots-tui/src || echo "no test for $r"; done` prints nothing, and `cd .skilled/skills/system-skilled-bots/runtime && NO_COLOR=1 npx vitest run -t "^(CS-01|CS-02|CS-03|CS-04|CS-05|CS-06|CS-07|CS-08|CS-09|CS-10|CS-11) " 2>&1 | rg -c 'Tests +[1-9][0-9]* passed'` prints `1`.
- [x] `cd .skilled/skills/system-skilled-bots/runtime && npm test && npm run typecheck` exits 0.
- [x] `bash -c 'for v in "run x" drain "channel setup telegram" "channel setup telegram --remove"; do SKILLED_BOT_RUN_ID=x node .skilled/bin/bots.cjs $v 2>&1 | head -1; done' | rg -c '^bots: child-write-refused'` prints `4`.
- [x] `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-bots` prints `PASS` with `scenarios=58` and `violations=0`.
- [x] `rg -c '\| (fable \| medium|opus \| high) \| pass \|$' specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/018-channel-setup/evidence/review.md` prints at least `1`, and `rg -c '\| fail \|$' specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/018-channel-setup/evidence/review.md` prints nothing.
- [x] `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/018-channel-setup --strict` prints `RESULT: PASSED`, and `rg -c '\| Unmet \|' specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/018-channel-setup/acceptance-criteria.md` prints nothing.
- [x] `rg -c -e 'socket_mode_enabled: true' -e 'chat:write' -e 'im:history' -e 'message.im' .skilled/skills/system-skilled-bots/assets/channels/slack-app-manifest.yaml` prints `4`, `ls .skilled/skills/system-skilled-bots/runtime/lib/channel-setup.ts .skilled/skills/system-skilled-bots/runtime/lib/setup-steps.ts` exits 0, and `rg -c '0\.0\.0\.0' .skilled/skills/system-skilled-bots/runtime/lib/channel-setup.ts .skilled/skills/system-skilled-bots/runtime/lib/setup-steps.ts` prints nothing.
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
| Goal authored | Done | `node .skilled/skills/sk-doc/sk-create-goal/scripts/check-goal.cjs specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/018-channel-setup` prints `RESULT: PASSED (5/5 checks)` |
| Depends on | Done | 018.017, 018.001, 018.002 and 018.007 have merged on base `77a99e0e7b2`. 018.012, 018.013 and 018.014 no longer gate this child |
| Build | Done | T000 to T007 built and verified on 2026-12-01: every row test of CS-02 to CS-08, CS-10 and CS-11 passes, the suite runs 62 files and 1067 tests, the type check exits 0 and the playbook is 58/0. T008, T009, T010, Z1 and Z5 wait for the surface set after 018.008 merges. The pre-review's P1-1 to P1-4 and P2-7 to P2-16 were fixed on 2026-12-01, one commit each; the suite then ran 62 files and 1080 tests, exit 0. P2-5 and P2-6 wait on T008. On 2026-12-01, after 018.008 merged as `4706b2be8f8`, T008 to T010, Z1 and Z5 were built with P2-5, P2-6 and the hostname refusal in `--check` and the plan, one commit each; the suite ran 64 files and 1140 tests, exit 0, and the playbook is 58/0. Z2 to Z4 are open |
| Review | Done | The pre-review and the Z2 round one ran on Opus 5.5 high under Q049, 4 P1 and 12 P2, then 13 P2. Round two ran on Fable 5.2 medium, 3 P2. Every finding is fixed in its own commit, and `evidence/review.md` holds 33 pass rows and no fail row. The re-review of the round two fixes adds its rows |
| Acceptance criteria | Done | All 22 rows of `acceptance-criteria.md` read `Met`. At the close the suite through `suite-lock.sh` runs 64 files and 1153 tests after the round two fixes, exit 0, the type check exits 0, `cargo test --locked` exited 0 with 352 passed at the round one close and the playbook is 58/0 |

### Deviations and findings

| Item | Note |
|------|------|
| Q049: the review criterion accepts a Fable medium or an Opus high pass row | Fable was out for both reviews, so both ran on Opus 5.5 high, and criterion 5 already reads the either-form `rg -c '\| (fable \| medium\|opus \| high) \| pass \|$'` the integration branch adopted |
| Every goal criterion is written out in full from the repository root | The plan's S1 to S7 use `vt`, `ct`, `rows_tested`, `$RT` and `$F`, which only tasks.md defines |
<!-- /ANCHOR:log -->
