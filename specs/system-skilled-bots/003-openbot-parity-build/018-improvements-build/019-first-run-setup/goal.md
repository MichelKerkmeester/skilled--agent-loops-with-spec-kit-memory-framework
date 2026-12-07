---
title: "Goal: Phase 19: first-run-setup"
description: "The durable directive this packet executes against and the criteria that decide when it is done."
trigger_phrases:
  - "first run setup goal"
importance_tier: "important"
contextType: "planning"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/003-openbot-parity-build/018-improvements-build/019-first-run-setup"
    last_updated_at: "2026-12-02T12:00:00Z"
    last_updated_by: "018-019-orchestrator"
    recent_action: "Closed the unit, every criterion holds"
    next_safe_action: "Merge the unit"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "018-plan-goal-019"
      parent_session_id: null
    completion_pct: 100
    open_questions: []
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: goal | v2.2 -->
# Goal: Phase 19: first-run-setup

<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->
<!-- GOAL_AUTHORING: .skilled/skills/sk-doc/sk-create-goal/SKILL.md -->

---

<!-- ANCHOR:directive -->
## 1. DURABLE DIRECTIVE

**Objective:** One guided command puts skilled bots to work in a repo, from dependencies and state to a first bot, the drain job, the screen and the channels, with a check form, an undo and a pointer from Skilled's own install route, as phase 19 of the 018 improvements build.

### Decisions

Frozen choices. Changing one is an amendment.

| ID | Decision |
|----|----------|
| D1 | `setup` is dispatched in `main` before `loadRuntime()`, as `ui` is. It uses 018's bar and `confirmChange`. |
| D2 | **Two stages.** Stage one is `setup-bootstrap.cjs` and needs no dependency: the Node range from the runtime's `engines`, `npm` on `PATH`, and `tsx` resolvable from both runtime roots. Stage two loads the runtime and runs on 018's engine. |
| D3 | **Dependencies.** `npm ci --prefix` on the deep-loop runtime, then the bots runtime, in the tree's real path. The consent text names that path, says so when it is outside the repo, and says npm runs package install scripts. |
| D4 | **State root.** `ensureIdentityState` creates it at 0700 with no question, because it is the tool's own owner-only state. |
| D5 | **Config.** Setup shows the exact JSON and asks. It writes `defaultIsolation: "worktree"` (the template's own value, `bot-template.txt:29`), `skilledTree` only when the tree is linked or the checkout is a linked worktree, and `identity` only when no remote resolves (Q041, OD-8). An existing file gains only missing keys; an existing key is kept and reported. |
| D6 | **First bot.** Only when no `bots/*/BOT.md` exists. It lists 005's recipes, defaults to `nightly-report`, asks each parameter, and shows the file list before the yes. With no gallery it copies `bot-template.txt`. |
| D7 | **Checker.** `bot-check.cjs` runs through the installer's checker seam. `FAIL` lines print as written, and a failed check stops before any job. |
| D8 | **Drain job.** One yes covers `bots schedule install drain` and `bots enable drain`, because a first install is held disabled (`installer.ts:1051`). |
| D9 | **Commit trigger.** Offered only when a bot's trigger is `git-hook`. Per OD-6 it sets the key and prints `/doctor:git setup`. |
| D10 | **Screen.** Per OD-2: `cargo build --release --locked` after a yes. Missing cargo plans `brew install rust`. A vendored tree has no crate and reads `unavailable`. `bots ui` with no binary offers the same build at a tty and keeps `ui-not-built` at exit 4 without one. Inside a bot run the offer is skipped, and `bots ui` with no binary exits 4 with `ui-not-built`. |
| D11 | **Channels.** One question per channel: yes, no or later. Yes calls 018's `setupChannel`. No records `skipped`, so the check stops counting it. |
| D12 | **Check.** Local reads only. The document's `next` is one command. `/doctor:bots` renders the same document after the checker. |
| D13 | **Remove.** Reverse order, only what setup did. A file goes only if its sha256 still matches what setup wrote. The state root, records, memory and other secrets are never touched; one manual line names the state root. A brew tool setup installed (`rust`) is uninstalled only after its own typed yes, and a tool that was there before setup is never removed (Q041, OD-5). |
| D14 | Setup never runs a bot and never enables a bot's schedule (OD-9). It ends by printing the next commands. |
| D15 | **Reach.** `/doctor:install` gains step 6, `/doctor:bots --root <dir>`. `/doctor:bots` gains a read-only leg that runs `setup --check --json` and names `node .skilled/bin/bots.cjs setup`. No doctor route runs setup. |

<!-- /ANCHOR:directive -->

---

<!-- ANCHOR:completion -->
## 3. COMPLETION CRITERIA

- [x] `for r in FS-01 FS-02 FS-03 FS-04 FS-05 FS-06 FS-07 FS-08 FS-09 FS-10 FS-11; do rg -q -e "describe\\('$r " -e "fn $(printf '%s' "$r" | tr 'A-Z-' 'a-z_')_" .skilled/skills/system-skilled-bots/runtime/tests .skilled/crates/bots-tui/tests .skilled/crates/bots-tui/src || echo "no test for $r"; done` prints nothing, and `cd .skilled/skills/system-skilled-bots/runtime && NO_COLOR=1 npx vitest run -t "^(FS-01|FS-02|FS-03|FS-04|FS-05|FS-06|FS-07|FS-08|FS-09|FS-10|FS-11) " 2>&1 | rg -c 'Tests +[1-9][0-9]* passed'` prints `1`, and `out=$(cargo test --locked --manifest-path .skilled/crates/bots-tui/Cargo.toml fs_09_ 2>&1) && printf '%s\n' "$out" | rg -c 'test result: ok\. [1-9][0-9]* passed'` prints at least `1`.
- [x] `cd .skilled/skills/system-skilled-bots/runtime && npm test && npm run typecheck` exits 0.
- [x] `cargo fmt --check --manifest-path .skilled/crates/bots-tui/Cargo.toml && cargo clippy --locked --manifest-path .skilled/crates/bots-tui/Cargo.toml --all-targets -- -D warnings && cargo test --locked --manifest-path .skilled/crates/bots-tui/Cargo.toml` exits 0.
- [x] `bash -c 'for v in "run x" drain setup "setup --remove"; do SKILLED_BOT_RUN_ID=x node .skilled/bin/bots.cjs $v 2>&1 | head -1; done' | rg -c '^bots: child-write-refused'` prints `4`.
- [x] `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-bots` prints `PASS` with `scenarios=58` and `violations=0`, and `rg -c -F '6) /doctor:bots --root <dir>' .skilled/commands/doctor/assets/doctor-install-presentation.txt` prints `1`, `node --test .skilled/commands/doctor/scripts/tests/doctor-install-contract.test.cjs` exits 0, `rg -c -F 'bots.cjs setup --check --json' .skilled/commands/doctor/_routes.yaml` prints `1` and `rg -c -F 'node .skilled/bin/bots.cjs setup' .skilled/commands/doctor/assets/doctor-bots-presentation.txt` prints at least `1`.
- [x] `rg -c '\| (fable \| medium|opus \| high) \| pass \|$' specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/019-first-run-setup/evidence/review.md` prints at least `1`, and `rg -c '\| fail \|$' specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/019-first-run-setup/evidence/review.md` prints nothing.
- [x] `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/019-first-run-setup --strict` prints `RESULT: PASSED`, and `rg -c '\| Unmet \|' specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/019-first-run-setup/acceptance-criteria.md` prints nothing.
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
| Goal authored | Done | `node .skilled/skills/sk-doc/sk-create-goal/scripts/check-goal.cjs specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/019-first-run-setup` prints `RESULT: PASSED (5/5 checks)` |
| Depends on | Done | T000 found 017, 002, 005, 006, 009, 015 and 018 `Complete` on the base `7df3d5a1474`. The main line came in by the merges `6ea1189a742`, `811950ffaf9` and `ce58a78e8d9` |
| Build | Done | T000 to T010, Z5 and Z1 to Z4 are done. The round two Fable 5.2 medium review of `d3da5446e3d` passed. The suite passes 71 files and 1573 tests, the crate passes 10 suites and 467 tests, and the playbook validator prints `PASS` with `scenarios=58` |
| Acceptance criteria | Met | All 24 rows of `acceptance-criteria.md` read `Met` |

### Deviations and findings

| Item | Note |
|------|------|
| Every goal criterion is written out in full from the repository root | The plan's S1 to S7 use `vt`, `ct`, `rows_tested`, `$RT` and `$F`, which only tasks.md defines |
| The REQ-015 and REQ-016 checks join the playbook criterion | A child goal holds three to seven criteria, and S1 to S7 already make seven |
<!-- /ANCHOR:log -->
